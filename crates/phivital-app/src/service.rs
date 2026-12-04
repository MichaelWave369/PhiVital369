use crate::{nonce, now, worker::OwnedWorker};
use axum::{
    body::{to_bytes, Body},
    extract::{Request, State},
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::any,
    Router,
};
use phivital_adapters::{HostCollector, HostReadings};
use phivital_core::*;
use phivital_engine::{
    circulation::Mesh,
    policy::{proposal, Action, Permit, Policy, Proposal, Receipt},
    Engine, Snapshot,
};
use phivital_ledger::{Event, Ledger};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

pub struct App {
    engine: Engine,
    ledger: Ledger,
    policy: Policy,
    mesh: Mesh,
    last_lab: Option<phivital_lab::LabResult>,
    worker: Option<OwnedWorker>,
    host: HostCollector,
    host_readings: Option<HostReadings>,
    last_diagnoses: BTreeMap<String, String>,
    last_host: u64,
    last_worker: u64,
    last_synthetic: u64,
    sequence: u64,
    run_number: u64,
    pub last_error: Option<String>,
}
impl App {
    fn open(data: &Path, cap: u64) -> Result<Self> {
        let ledger = Ledger::open(&data.join("health.jsonl"), cap)?;
        let engine = phivital_ledger::replay(&ledger.records)?;
        let seq = engine
            .observations()
            .iter()
            .filter(|a| a.trust != Trust::SelfReported)
            .map(|a| a.observation.sequence)
            .max()
            .unwrap_or(0)
            .max(ledger.records.len() as u64)
            .saturating_add(1);
        let mesh = ledger
            .records
            .iter()
            .rev()
            .find(|r| r.event.kind == "circulation_snapshot")
            .and_then(|r| serde_json::from_value(r.event.payload.clone()).ok())
            .unwrap_or_else(Mesh::demo);
        let last_lab = ledger
            .records
            .iter()
            .rev()
            .find(|r| r.event.kind == "simulation_completed")
            .and_then(|r| {
                r.event
                    .payload
                    .get("scenario")
                    .and_then(Value::as_str)
                    .zip(r.event.payload.get("seed").and_then(Value::as_u64))
            })
            .and_then(|(name, seed)| phivital_lab::run(name, seed).ok())
            .map(|r| r.result);
        Ok(Self {
            engine,
            ledger,
            policy: Policy::default(),
            mesh,
            last_lab,
            worker: None,
            host: HostCollector::default(),
            host_readings: None,
            last_diagnoses: BTreeMap::new(),
            last_host: 0,
            last_worker: 0,
            last_synthetic: 0,
            sequence: seq,
            run_number: seq,
            last_error: None,
        })
    }
    fn register(&mut self, e: Entity) -> Result<()> {
        let mut candidate = self.engine.clone();
        candidate.register(e.clone())?;
        self.ledger.append(Event::new(
            Layer::Observation,
            "entity_registered",
            now(),
            "registry",
            &e,
        )?)?;
        self.engine = candidate;
        Ok(())
    }
    fn ingest(&mut self, observations: Vec<Observation>, trust: Trust, at: u64) -> Result<()> {
        if observations.is_empty() || observations.len() > 64 {
            return Err("ingestion requires 1..64 observations".into());
        }
        let mut candidate = self.engine.clone();
        let mut events = Vec::new();
        for o in observations {
            let evidence = candidate.ingest(o.clone(), trust)?;
            let normalized = candidate
                .observations()
                .back()
                .ok_or("accepted observation missing")?
                .clone();
            events.push(Event::new(
                Layer::Observation,
                "telemetry",
                at,
                "ingestion",
                normalized,
            )?);
            events.push(Event::new(
                Layer::Evidence,
                "measurement_witness",
                at,
                "evidence-index",
                evidence,
            )?);
        }
        self.ledger.append_batch(events)?;
        self.engine = candidate;
        self.record_incidents(at)?;
        Ok(())
    }
    fn record_incidents(&mut self, at: u64) -> Result<()> {
        let s = self.engine.snapshot(at);
        let mut current = BTreeMap::new();
        let mut events = Vec::new();
        for d in s.entities.iter().flat_map(|e| &e.diagnoses) {
            let state = format!("{:?}:{}", d.severity, d.sufficiency);
            current.insert(d.id.clone(), state.clone());
            if self.last_diagnoses.get(&d.id) != Some(&state) {
                events.push(Event::new(
                    Layer::Inference,
                    "incident_transition",
                    at,
                    "diagnostic-engine",
                    d,
                )?);
            }
        }
        for id in self.last_diagnoses.keys() {
            if !current.contains_key(id) {
                events.push(Event::new(
                    Layer::Inference,
                    "incident_resolved",
                    at,
                    "diagnostic-engine",
                    json!({"id":id,"basis":"fresh qualifying observations"}),
                )?);
            }
        }
        for chunk in events.chunks(128) {
            self.ledger.append_batch(chunk.to_vec())?;
        }
        self.last_diagnoses = current;
        Ok(())
    }
    fn simulate(&mut self, name: &str, seed: u64) -> Result<Value> {
        let run = phivital_lab::run(name, seed)?;
        if !run.result.ground_truth_matched {
            return Err("scenario failed declared ground truth".into());
        }
        self.run_number += 1;
        let number = self.run_number;
        let at = now();
        let offset = at.saturating_sub(run.result.at_ms);
        let mut entities = run.engine.entities.clone();
        for e in entities.values_mut() {
            e.parent_session = self.engine.entities.get(&e.id).map(|e| e.session.clone());
            e.session = format!("simulation-{number}");
            self.register(e.clone())?;
        }
        let mut observations = Vec::new();
        for a in run.inputs {
            let mut o = a.observation;
            o.session = entities[&o.entity].session.clone();
            o.id = format!("{}-r{number}", o.id);
            o.evidence_id = format!("{}-r{number}", o.evidence_id);
            o.timestamp_ms = o.timestamp_ms.saturating_add(offset);
            observations.push((o, a.trust));
        }
        // Keep trust attached to each channel; forged input stays self-reported.
        let mut batch = Vec::new();
        let mut channel = Trust::Simulator;
        for (o, t) in observations {
            if (t != channel || batch.len() == 64) && !batch.is_empty() {
                self.ingest(std::mem::take(&mut batch), channel, at)?;
            }
            channel = t;
            batch.push(o);
        }
        if !batch.is_empty() {
            self.ingest(batch, channel, at)?;
        }
        let mut candidate = self.engine.clone();
        if let Ok(b) = candidate.recalibrate("vessel-lab", "circulatory.latency") {
            self.ledger.append(Event::new(
                Layer::Decision,
                "baseline_recalibrated",
                at,
                "simulation-operator",
                &b,
            )?)?;
            self.engine = candidate;
        }
        self.sequence = self
            .sequence
            .max(
                self.engine
                    .observations()
                    .iter()
                    .filter(|a| a.trust != Trust::SelfReported)
                    .map(|a| a.observation.sequence)
                    .max()
                    .unwrap_or(0),
            )
            .saturating_add(1);
        self.mesh = run.result.mesh.clone();
        self.last_lab = Some(run.result);
        self.ledger.append(Event::new(
            Layer::Observation,
            "circulation_snapshot",
            at,
            "simulation-transport",
            &self.mesh,
        )?)?;
        self.ledger.append(Event::new(
            Layer::Decision,
            "simulation_completed",
            at,
            "lab",
            json!({"scenario":name,"seed":seed,"run":number,"evidence_class":"SIMULATED"}),
        )?)?;
        Ok(json!({"scenario":name,"seed":seed,"ground_truth_matched":true,"run":number}))
    }
    fn start_worker(&mut self) -> Result<Value> {
        if self.worker.is_some() {
            return Err("owned worker already exists".into());
        }
        let scope = format!("owned-{}", &nonce()?[..16]);
        let worker = OwnedWorker::spawn(scope.clone(), 1)?;
        let mut e = Entity::demo("owned-worker", false);
        e.kind = EntityKind::BackgroundWorker;
        e.parent_session = self.engine.entities.get(&e.id).map(|e| e.session.clone());
        e.session = format!("worker-{}-1", &scope[6..]);
        self.register(e)?;
        self.worker = Some(worker);
        Ok(json!({"scope":scope,"authority":"DISPOSABLE_CHILD_ONLY"}))
    }
    fn tick(&mut self) -> Result<()> {
        let at = now();
        self.sequence += 1;
        if self.last_lab.is_some() && at.saturating_sub(self.last_synthetic) >= 5000 {
            self.last_synthetic = at;
            let mut latest = BTreeMap::new();
            for a in self.engine.observations() {
                let o = &a.observation;
                if a.trust == Trust::Simulator
                    && self
                        .engine
                        .entities
                        .get(&o.entity)
                        .is_some_and(|e| e.session == o.session)
                {
                    latest.insert(
                        format!(
                            "{}:{}:{}:{}",
                            o.entity, o.vital, o.metric, o.provenance.source
                        ),
                        o.clone(),
                    );
                }
            }
            let mut obs = Vec::new();
            for (_, mut o) in latest {
                o.timestamp_ms = at;
                o.sequence = self.sequence;
                o.interval_ms = 5000;
                o.id = format!(
                    "synthetic-{}-{}-{}-{}",
                    o.entity, o.vital, o.provenance.source, self.sequence
                );
                o.evidence_id = format!("ev-{}", o.id);
                obs.push(o);
            }
            for chunk in obs.chunks(64) {
                self.ingest(chunk.to_vec(), Trust::Simulator, at)?;
            }
        }
        if at.saturating_sub(self.last_host) >= 5000 {
            self.last_host = at;
            if !self.engine.entities.contains_key("host-observer") {
                let mut e = Entity::demo("host-observer", false);
                e.kind = EntityKind::BackgroundWorker;
                e.activity = Activity::Idle;
                self.register(e)?;
            }
            let e = self.engine.entities["host-observer"].clone();
            let (readings, obs) = self.host.observations(&e, self.sequence, at);
            self.host_readings = Some(readings);
            self.ingest(obs, Trust::Observer, at)?;
        }
        if at.saturating_sub(self.last_worker) >= 1000 {
            self.last_worker = at;
            let observation = if let Some(w) = &mut self.worker {
                w.poll();
                let mut entity = self
                    .engine
                    .entities
                    .get("owned-worker")
                    .ok_or("worker registration lost")?
                    .clone();
                let mode = match w.witness.state.as_str() {
                    "SUSPENDED" => Activity::Suspended,
                    "STOPPED" => Activity::Stopped,
                    _ => Activity::Active,
                };
                entity.activity = mode;
                let mut o = Observation::sample(&entity, &registry()[0], self.sequence, at);
                o.id = format!("worker-pulse-{}", self.sequence);
                o.evidence_id = format!("ev-worker-pulse-{}", self.sequence);
                o.value = Some(w.witness.tick.saturating_sub(w.last_progress) as f64);
                w.last_progress = w.witness.tick;
                o.evidence_class = EvidenceClass::RuntimeVerified;
                o.provenance = Provenance::local("worker-observer", "child-output-counter-v1");
                Some((entity, o))
            } else {
                None
            };
            if let Some((e, o)) = observation {
                if self.engine.entities[&e.id].activity != e.activity {
                    self.register(e)?;
                }
                self.ingest(vec![o], Trust::Observer, at)?;
            }
        }
        Ok(())
    }
    fn snapshot(&self) -> Value {
        let mut pulses = self
            .engine
            .observations()
            .iter()
            .rev()
            .filter(|a| {
                a.observation.vital == "cognitive.execution" && a.observation.metric == "primary"
            })
            .take(192)
            .map(|a| a.observation.clone())
            .collect::<Vec<_>>();
        pulses.reverse();
        json!({"snapshot":self.engine.snapshot(now()),"pulse_events":pulses,"mesh":self.mesh,"host":self.host_readings,"worker":self.worker.as_ref().map(|w|json!({"scope":w.scope,"generation":w.generation,"witness":w.witness})),"ledger":{"records":self.ledger.records.len(),"bytes":self.ledger.bytes(),"remaining_bytes":self.ledger.remaining_bytes(),"head":self.ledger.records.last().map(|r|&r.hash),"interrupted_tail_recovered":self.ledger.recovered_tail.is_some(),"authenticity":"NOT_ESTABLISHED"},"mode":"MONITOR_ONLY_UNLESS_SEPARATELY_AUTHORIZED","last_error":self.last_error,"simulation":self.last_lab.as_ref().map(|r|json!({"scenario":r.scenario,"seed":r.seed,"ground_truth_matched":r.ground_truth_matched})),"permits":self.policy.permits(),"recovery_receipts":self.policy.receipts.values().collect::<Vec<_>>()})
    }
    fn authorize(&mut self, scope: &str, action: Action) -> Result<Permit> {
        if self.worker.as_ref().is_none_or(|w| w.scope != scope) {
            return Err("only owned disposable worker may be authorized".into());
        }
        let at = now();
        let p = Permit {
            id: format!("permit-{}", &nonce()?[..24]),
            scope: scope.into(),
            issued_ms: at,
            expires_ms: at + 30000,
            actions: vec![action],
            max_interventions: 1,
            cooldown_ms: 3000,
            provenance: Provenance::local("operator", "explicit-local-api-approval"),
        };
        // Audit must be durable before permission exists.
        self.ledger.append(Event::new(
            Layer::Permission,
            "scoped_permission",
            at,
            "operator",
            &p,
        )?)?;
        self.policy.authorize(p.clone())?;
        Ok(p)
    }
    fn recover(&mut self, p: Proposal, permit: Option<&str>, dry: bool) -> Result<Receipt> {
        if !dry && self.ledger.remaining_bytes() < 16384 {
            return Err("insufficient audit space; recovery denied before action".into());
        }
        let at = now();
        let owned = self.worker.as_ref().is_some_and(|w| w.scope == p.scope);
        if p.action == Action::HumanReview {
            let receipt = Receipt {
                id: format!("{}:review", p.id),
                proposal: p,
                permit: None,
                outcome: "DEFERRED_HUMAN_REVIEW".into(),
                reason: "LOCAL_ESCALATION_ONLY_NO_EXTERNAL_MESSAGE".into(),
                at_ms: at,
                before: None,
                after: None,
                provenance: Provenance::local("recovery-planner", "local-human-escalation-v1"),
            };
            self.ledger.append(Event::new(
                Layer::Decision,
                "human_review_requested",
                at,
                "operator",
                &receipt,
            )?)?;
            self.policy
                .receipts
                .insert(receipt.id.clone(), receipt.clone());
            return Ok(receipt);
        }
        let mut receipt = self.policy.evaluate(p.clone(), permit, at, dry, owned)?;
        // The receipt is logged before any effect; cap exhaustion therefore denies execution.
        self.ledger.append(Event::new(
            Layer::Decision,
            "recovery_decision",
            at,
            "policy",
            &receipt,
        )?)?;
        if receipt.outcome == "AUTHORIZED_PENDING_VERIFICATION" {
            let worker = self.worker.as_mut().ok_or("owned worker missing")?;
            match worker.intervene(p.action, &p.id) {
                Ok((before, after, verified)) => {
                    if !verified {
                        worker.contain();
                    }
                    receipt = self.policy.finish(receipt, verified, before, after);
                }
                Err(e) => {
                    worker.contain();
                    receipt = self.policy.finish(receipt, false, 0, 0);
                    receipt.reason = e;
                }
            }
            if p.action == Action::Restart {
                let mut e = self.engine.entities["owned-worker"].clone();
                e.parent_session = Some(e.session.clone());
                e.session = format!("worker-{}-{}", &worker.scope[6..], worker.generation);
                e.activity = Activity::Recovering;
                self.register(e)?;
            }
            self.ledger.append(Event::new(
                Layer::Evidence,
                "recovery_witness",
                now(),
                "worker-observer",
                &receipt,
            )?)?;
            self.ledger.append(Event::new(
                Layer::Decision,
                "recovery_outcome",
                now(),
                "recovery-controller",
                &receipt,
            )?)?;
        }
        Ok(receipt)
    }
}

#[derive(Clone)]
struct WebState {
    app: Arc<Mutex<App>>,
    token: Arc<String>,
    ingest_token: Arc<String>,
    port: u16,
    shutdown: Arc<AtomicBool>,
}
fn response(status: StatusCode, value: Value) -> Response {
    (status, axum::Json(value)).into_response()
}
async fn endpoint(State(state): State<WebState>, req: Request) -> Response {
    let path = req.uri().path().to_owned();
    let method = req.method().clone();
    let host = req
        .headers()
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let expected = [
        format!("127.0.0.1:{}", state.port),
        format!("localhost:{}", state.port),
    ];
    if !expected.contains(&host.to_owned()) {
        return response(StatusCode::FORBIDDEN, json!({"error":"HOST_REJECTED"}));
    }
    if req.headers().get("origin").is_some_and(|h| {
        !expected
            .iter()
            .any(|s| h.as_bytes() == format!("http://{s}").as_bytes())
    }) || req
        .headers()
        .get("sec-fetch-site")
        .is_some_and(|h| h == "cross-site")
    {
        return response(StatusCode::FORBIDDEN, json!({"error":"ORIGIN_REJECTED"}));
    }
    let api = path.starts_with("/api/") || path == "/metrics";
    if api {
        let given = req
            .headers()
            .get("x-phivital-token")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("");
        if !constant_eq(given, state.token.as_str()) {
            if !constant_eq(given, state.ingest_token.as_str()) {
                return response(
                    StatusCode::UNAUTHORIZED,
                    json!({"error":"LOCAL_ACCESS_KEY_REQUIRED"}),
                );
            }
            let allowed = method == axum::http::Method::POST
                && matches!(
                    path.as_str(),
                    "/api/v1/observations" | "/api/v1/adapters" | "/api/v1/otlp/v1/metrics"
                )
                || method == axum::http::Method::GET && path == "/api/v1/registry";
            if !allowed {
                return response(
                    StatusCode::FORBIDDEN,
                    json!({"error":"INGEST_ONLY_CREDENTIAL"}),
                );
            }
        }
    }
    let mut result = if !api {
        if method != axum::http::Method::GET {
            response(
                StatusCode::METHOD_NOT_ALLOWED,
                json!({"error":"GET required"}),
            )
        } else {
            match path.as_str() {
                "/" => static_response(
                    include_str!("../../../web/index.html"),
                    "text/html; charset=utf-8",
                ),
                "/app.js" => static_response(
                    include_str!("../../../web/app.js"),
                    "text/javascript; charset=utf-8",
                ),
                "/style.css" => static_response(
                    include_str!("../../../web/style.css"),
                    "text/css; charset=utf-8",
                ),
                _ => response(StatusCode::NOT_FOUND, json!({"error":"NOT_FOUND"})),
            }
        }
    } else if method == axum::http::Method::GET {
        let guard = state.app.lock();
        match guard {
            Err(_) => response(
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error":"STATE_UNAVAILABLE"}),
            ),
            Ok(app) => match path.as_str() {
                "/api/v1/snapshot" => response(StatusCode::OK, app.snapshot()),
                "/api/v1/report" => static_response(
                    &crate::report::markdown(&app.engine.snapshot(now()), &app.ledger.records),
                    "text/markdown; charset=utf-8",
                ),
                "/api/v1/registry" => response(
                    StatusCode::OK,
                    json!({"vitals":registry(),"conditions":phivital_engine::condition_registry(),"actions":phivital_engine::policy::actions()}),
                ),
                "/api/v1/scenarios" => response(StatusCode::OK, json!(phivital_lab::scenarios())),
                "/api/v1/history" => response(
                    StatusCode::OK,
                    json!(app
                        .ledger
                        .records
                        .iter()
                        .rev()
                        .take(256)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()),
                ),
                "/api/v1/export" => match app.ledger.export_bytes() {
                    Ok(b) => (
                        [
                            ("content-type", "application/x-ndjson"),
                            (
                                "content-disposition",
                                "attachment; filename=phivital-health.jsonl",
                            ),
                        ],
                        b,
                    )
                        .into_response(),
                    Err(e) => response(StatusCode::INTERNAL_SERVER_ERROR, json!({"error":e})),
                },
                "/api/v1/benchmark" => response(StatusCode::OK, phivital_lab::benchmark()),
                "/api/v1/baselines" => {
                    response(StatusCode::OK, json!(app.engine.baseline_history()))
                }
                "/metrics" => static_response(
                    &phivital_adapters::prometheus(&app.engine.snapshot(now())),
                    "text/plain; version=0.0.4",
                ),
                _ => response(StatusCode::NOT_FOUND, json!({"error":"NOT_FOUND"})),
            },
        }
    } else if method == axum::http::Method::POST {
        if req
            .headers()
            .get("content-type")
            .and_then(|h| h.to_str().ok())
            .is_none_or(|s| !s.starts_with("application/json"))
        {
            return response(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                json!({"error":"application/json required"}),
            );
        }
        let bytes = match tokio::time::timeout(
            Duration::from_secs(3),
            to_bytes(req.into_body(), MAX_MESSAGE),
        )
        .await
        {
            Ok(Ok(b)) => b,
            _ => {
                return response(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    json!({"error":"BODY_LIMIT_OR_TIMEOUT"}),
                )
            }
        };
        let input: Value = match serde_json::from_slice(&bytes) {
            Ok(v) => v,
            Err(e) => return response(StatusCode::BAD_REQUEST, json!({"error":e.to_string()})),
        };
        if path == "/api/v1/service/stop" {
            state.shutdown.store(true, Ordering::Relaxed);
            return response(StatusCode::OK, json!({"stopping":true}));
        }
        match state.app.lock() {
            Err(_) => response(
                StatusCode::INTERNAL_SERVER_ERROR,
                json!({"error":"STATE_UNAVAILABLE"}),
            ),
            Ok(mut app) => match mutate(&mut app, &path, input, &bytes) {
                Ok(v) => response(StatusCode::OK, v),
                Err(e) => response(StatusCode::BAD_REQUEST, json!({"error":e})),
            },
        }
    } else {
        response(
            StatusCode::METHOD_NOT_ALLOWED,
            json!({"error":"METHOD_NOT_ALLOWED"}),
        )
    };
    let headers = result.headers_mut();
    headers.insert("content-security-policy",HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'"));
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert("cache-control", HeaderValue::from_static("no-store"));
    result
}
fn static_response(body: &str, content_type: &str) -> Response {
    let mut r = Response::new(Body::from(body.to_owned()));
    r.headers_mut().insert(
        "content-type",
        HeaderValue::from_str(content_type).expect("fixed header"),
    );
    r
}
fn constant_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes().zip(b.bytes()).fold(0u8, |n, (a, b)| n | (a ^ b)) == 0
}
fn field<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("{name} required"))
}
fn mutate(app: &mut App, path: &str, input: Value, bytes: &[u8]) -> Result<Value> {
    match path {
        "/api/v1/entities" => {
            let e: Entity = serde_json::from_value(input).map_err(|e| e.to_string())?;
            if !e.id.starts_with("external-") {
                return Err(
                    "API entity IDs must start with external-; internal identities are reserved"
                        .into(),
                );
            }
            app.register(e)?;
            Ok(json!({"registered":true}))
        }
        "/api/v1/observations" => {
            let mut o: Observation = serde_json::from_value(input).map_err(|e| e.to_string())?;
            if !o.entity.starts_with("external-") {
                return Err("external ingestion cannot address internal entities".into());
            }
            o.provenance.source = "external-api".into();
            app.ingest(vec![o], Trust::SelfReported, now())?;
            Ok(json!({"accepted":1,"trust":"SELF_REPORTED"}))
        }
        "/api/v1/otlp/v1/metrics" => {
            let mut obs = phivital_adapters::decode_otlp(bytes)?;
            for o in &mut obs {
                if !o.entity.starts_with("external-") {
                    return Err("OTLP requires external- entity".into());
                }
                o.provenance.source = "external-otlp".into();
            }
            let n = obs.len();
            app.ingest(obs, Trust::SelfReported, now())?;
            Ok(json!({"accepted":n,"partialSuccess":{}}))
        }
        "/api/v1/adapters" => {
            let mut env = phivital_adapters::decode_contract(bytes)?;
            if !env.observation.entity.starts_with("external-") {
                return Err("adapter requires external- entity".into());
            }
            env.observation.provenance.source = format!("adapter-{}", env.adapter);
            app.ingest(vec![env.observation], Trust::SelfReported, now())?;
            Ok(json!({"contract_verified":true,"external_runtime_verified":false}))
        }
        "/api/v1/simulate" => app.simulate(
            field(&input, "scenario")?,
            input.get("seed").and_then(Value::as_u64).unwrap_or(369),
        ),
        "/api/v1/workers/start" => app.start_worker(),
        "/api/v1/workers/stall" => {
            app.worker
                .as_mut()
                .ok_or("owned worker missing")?
                .stall(&format!("stall-{}", &nonce()?[..16]))?;
            Ok(json!({"injected":"OWNED_WORKER_STALL"}))
        }
        "/api/v1/recovery/propose" => {
            let action: Action =
                serde_json::from_value(input.get("action").cloned().ok_or("action required")?)
                    .map_err(|e| e.to_string())?;
            let scope = field(&input, "scope")?;
            let p = proposal(scope, action, &format!("proposal-{}", &nonce()?[..20]));
            app.ledger.append(Event::new(
                Layer::Inference,
                "recovery_proposal",
                now(),
                "planner",
                &p,
            )?)?;
            Ok(json!(p))
        }
        "/api/v1/recovery/authorize" => {
            let action: Action =
                serde_json::from_value(input.get("action").cloned().ok_or("action required")?)
                    .map_err(|e| e.to_string())?;
            Ok(json!(app.authorize(field(&input, "scope")?, action)?))
        }
        "/api/v1/recovery/dry-run" | "/api/v1/recovery/execute" => {
            let p: Proposal =
                serde_json::from_value(input.get("proposal").cloned().ok_or("proposal required")?)
                    .map_err(|e| e.to_string())?;
            let permit = input.get("permit").and_then(Value::as_str);
            Ok(json!(app.recover(p, permit, path.ends_with("dry-run"))?))
        }
        "/api/v1/baselines/recalibrate" => {
            let mut candidate = app.engine.clone();
            let b = candidate.recalibrate(field(&input, "entity")?, field(&input, "vital")?)?;
            app.ledger.append(Event::new(
                Layer::Decision,
                "baseline_recalibrated",
                now(),
                "operator",
                &b,
            )?)?;
            app.engine = candidate;
            Ok(json!(b))
        }
        "/api/v1/baselines/reset" => {
            let entity = field(&input, "entity")?;
            let vital = field(&input, "vital")?;
            let mut candidate = app.engine.clone();
            candidate.reset_baseline(entity, vital)?;
            app.ledger.append(Event::new(
                Layer::Decision,
                "baseline_reset",
                now(),
                "operator",
                json!({"entity":entity,"vital":vital,"reason":"explicit-local-reset"}),
            )?)?;
            app.engine = candidate;
            Ok(json!({"reset":true,"prior_versions_preserved":true}))
        }
        "/api/v1/replay" => {
            let at = input
                .get("at_ms")
                .and_then(Value::as_u64)
                .unwrap_or_else(|| {
                    app.ledger
                        .records
                        .iter()
                        .map(|r| r.event.at_ms)
                        .max()
                        .unwrap_or(0)
                });
            let records: Vec<_> = app
                .ledger
                .records
                .iter()
                .filter(|r| r.event.at_ms <= at)
                .cloned()
                .collect();
            let e = phivital_ledger::replay(&records)?;
            let s: Snapshot = e.snapshot(at);
            Ok(json!({"snapshot":s,"permissions_reactivated":false,"at_ms":at}))
        }
        _ => Err("unknown mutation endpoint".into()),
    }
}
pub async fn serve(data: &Path, port: u16, cap: u64, demo: bool) -> Result<()> {
    let mut app = App::open(data, cap)?;
    if demo {
        if !app.engine.entities.contains_key("arc-369") {
            app.simulate("healthy_active", 369)?;
        }
        app.start_worker()?;
    }
    let token = std::env::var("PHIVITAL_TOKEN").unwrap_or(nonce()?);
    if token.len() < 32
        || token.len() > 128
        || !token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(
            "PHIVITAL_TOKEN must be 32..128 ASCII alphanumeric or hyphen characters".into(),
        );
    }
    let ingest_token = std::env::var("PHIVITAL_INGEST_TOKEN").unwrap_or(nonce()?);
    if ingest_token.len() < 32
        || ingest_token.len() > 128
        || !ingest_token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || constant_eq(&ingest_token, &token)
    {
        return Err("PHIVITAL_INGEST_TOKEN must be a distinct 32..128-character credential".into());
    }
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    println!("PhiVital369 Observatory · local release candidate\nhttp://127.0.0.1:{port}/#key={token}\nIngestion-only key (optional producers): {ingest_token}\nMonitor-only · physical authority NONE · Ctrl+C to stop");
    let shutdown = Arc::new(AtomicBool::new(false));
    let state = WebState {
        app: Arc::new(Mutex::new(app)),
        token: Arc::new(token),
        ingest_token: Arc::new(ingest_token),
        port,
        shutdown: shutdown.clone(),
    };
    let tickstate = state.app.clone();
    let ticks = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(200)).await;
            let state = tickstate.clone();
            let _ = tokio::task::spawn_blocking(move || {
                if let Ok(mut app) = state.lock() {
                    if let Err(e) = app.tick() {
                        app.last_error = Some(e);
                    }
                }
            })
            .await;
        }
    });
    let router = Router::new()
        .fallback(any(endpoint))
        .with_state(state)
        .layer(tower::limit::ConcurrencyLimitLayer::new(16))
        .layer(tower_http::timeout::TimeoutLayer::new(Duration::from_secs(
            30,
        )));
    let result=axum::serve(listener,router).with_graceful_shutdown(async move{tokio::select!{_=tokio::signal::ctrl_c()=>{},_=async{while !shutdown.load(Ordering::Relaxed){tokio::time::sleep(Duration::from_millis(50)).await;}}=>{}}}).await.map_err(|e|e.to_string());
    ticks.abort();
    result
}

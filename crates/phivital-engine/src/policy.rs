use phivital_core::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Action {
    BoundedRetry,
    Backoff,
    ReduceWorkload,
    CreateCheckpoint,
    RestoreCheckpoint,
    Reconnect,
    QuarantineInput,
    Suspend,
    Restart,
    ReleaseResources,
    Shutdown,
    HumanReview,
}
pub fn actions() -> Vec<Action> {
    vec![
        Action::BoundedRetry,
        Action::Backoff,
        Action::ReduceWorkload,
        Action::CreateCheckpoint,
        Action::RestoreCheckpoint,
        Action::Reconnect,
        Action::QuarantineInput,
        Action::Suspend,
        Action::Restart,
        Action::ReleaseResources,
        Action::Shutdown,
        Action::HumanReview,
    ]
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permit {
    pub id: String,
    pub scope: String,
    pub issued_ms: u64,
    pub expires_ms: u64,
    pub actions: Vec<Action>,
    pub max_interventions: u32,
    pub cooldown_ms: u64,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Proposal {
    pub id: String,
    pub scope: String,
    pub action: Action,
    pub reason: String,
    pub precondition: String,
    pub postcondition: String,
    pub advisory_only: bool,
    pub provenance: Provenance,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    pub id: String,
    pub proposal: Proposal,
    pub permit: Option<String>,
    pub outcome: String,
    pub reason: String,
    pub at_ms: u64,
    pub before: Option<u64>,
    pub after: Option<u64>,
    pub provenance: Provenance,
}
#[derive(Default)]
pub struct Policy {
    permits: BTreeMap<String, Permit>,
    usage: BTreeMap<String, (u32, u64)>,
    pub receipts: BTreeMap<String, Receipt>,
}
impl Policy {
    pub fn authorize(&mut self, p: Permit) -> Result<()> {
        identifier(&p.id)?;
        identifier(&p.scope)?;
        p.provenance.validate()?;
        if self.permits.len() >= 64
            || self.permits.contains_key(&p.id)
            || p.expires_ms <= p.issued_ms
            || p.expires_ms - p.issued_ms > 300000
            || p.max_interventions == 0
            || p.max_interventions > 3
            || p.actions.is_empty()
            || p.actions.len() > 12
            || p.provenance.source != "operator"
        {
            return Err("invalid, duplicate or excessive authorization".into());
        }
        self.permits.insert(p.id.clone(), p);
        Ok(())
    }
    pub fn permits(&self) -> Vec<Permit> {
        self.permits.values().cloned().collect()
    }
    pub fn evaluate(
        &mut self,
        p: Proposal,
        permit: Option<&str>,
        now: u64,
        dry_run: bool,
        owned: bool,
    ) -> Result<Receipt> {
        identifier(&p.id)?;
        identifier(&p.scope)?;
        p.provenance.validate()?;
        if p.reason.len() > 256 || p.precondition.len() > 256 || p.postcondition.len() > 256 {
            return Err("proposal too large".into());
        }
        // A dry run has a different receipt identity; it cannot consume a real action.
        let id = format!("{}:{}", p.id, if dry_run { "dry" } else { "execute" });
        if let Some(r) = self.receipts.get(&id) {
            if r.proposal != p || r.permit.as_deref() != permit {
                return Err(
                    "idempotency identity reused with different proposal or permission".into(),
                );
            }
            return Ok(r.clone());
        }
        if self.receipts.len() >= 1024 {
            return Err("receipt capacity reached".into());
        }
        let mut reason = "MONITOR_ONLY";
        let allowed = if p.advisory_only {
            reason = "PHYSICAL_ADVISORY_ONLY";
            false
        } else if !owned {
            reason = "SCOPE_NOT_OWNED";
            false
        } else if let Some(permit) = permit.and_then(|id| self.permits.get(id)) {
            let (count, last) = self.usage.get(&permit.id).copied().unwrap_or((0, 0));
            if permit.scope != p.scope {
                reason = "SCOPE_MISMATCH";
                false
            } else if now < permit.issued_ms || now >= permit.expires_ms {
                reason = "EXPIRED_OR_CLOCK_INVALID";
                false
            } else if !permit.actions.contains(&p.action) {
                reason = "ACTION_NOT_ALLOWLISTED";
                false
            } else if count >= permit.max_interventions {
                reason = "INTERVENTION_LIMIT";
                false
            } else if count > 0 && now.saturating_sub(last) < permit.cooldown_ms {
                reason = "COOLDOWN";
                false
            } else {
                reason = "SCOPED_AUTHORIZATION";
                true
            }
        } else {
            false
        };
        let outcome = if dry_run {
            "DRY_RUN"
        } else if allowed {
            "AUTHORIZED_PENDING_VERIFICATION"
        } else {
            "DENIED"
        };
        if allowed && !dry_run {
            let permit = permit.expect("allowed requires permit");
            let entry = self.usage.entry(permit.into()).or_default();
            entry.0 += 1;
            entry.1 = now;
        }
        let r = Receipt {
            id: id.clone(),
            proposal: p,
            permit: permit.map(str::to_owned),
            outcome: outcome.into(),
            reason: reason.into(),
            at_ms: now,
            before: None,
            after: None,
            provenance: Provenance::local("policy", "separate-authority-v1"),
        };
        self.receipts.insert(id, r.clone());
        Ok(r)
    }
    pub fn finish(&mut self, mut r: Receipt, verified: bool, before: u64, after: u64) -> Receipt {
        r.before = Some(before);
        r.after = Some(after);
        r.outcome = if verified {
            "VERIFIED"
        } else {
            "FAILED_CONTAINED"
        }
        .into();
        r.provenance = Provenance::local("worker-observer", "independent-child-output-v1");
        self.receipts.insert(r.id.clone(), r.clone());
        r
    }
}
pub fn proposal(scope: &str, action: Action, id: &str) -> Proposal {
    Proposal {
        id: id.into(),
        scope: scope.into(),
        action,
        reason: "Operator-requested owned disposable-worker recovery".into(),
        precondition: "Worker handle belongs to this service instance".into(),
        postcondition: "Independent worker output or exit status confirms requested transition"
            .into(),
        advisory_only: false,
        provenance: Provenance::local("recovery-planner", "bounded-proposal-v1"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn permit() -> Permit {
        Permit {
            id: "p1".into(),
            scope: "worker-1".into(),
            issued_ms: 1000,
            expires_ms: 6000,
            actions: vec![Action::Restart],
            max_interventions: 2,
            cooldown_ms: 1000,
            provenance: Provenance::local("operator", "explicit-local-approval"),
        }
    }
    #[test]
    fn deny_by_default_and_diagnosis_is_not_permission() {
        let mut p = Policy::default();
        assert_eq!(
            p.evaluate(
                proposal("worker-1", Action::Restart, "a"),
                None,
                2000,
                false,
                true
            )
            .unwrap()
            .outcome,
            "DENIED"
        );
    }
    #[test]
    fn expiry_scope_allowlist_and_physical_boundaries() {
        for (scope, action, now, owned, physical) in [
            ("other", Action::Restart, 2000, true, false),
            ("worker-1", Action::Shutdown, 2000, true, false),
            ("worker-1", Action::Restart, 6000, true, false),
            ("worker-1", Action::Restart, 2000, false, false),
            ("worker-1", Action::Restart, 2000, true, true),
        ] {
            let mut p = Policy::default();
            p.authorize(permit()).unwrap();
            let mut q = proposal(scope, action, "a");
            q.advisory_only = physical;
            assert_eq!(
                p.evaluate(q, Some("p1"), now, false, owned)
                    .unwrap()
                    .outcome,
                "DENIED"
            );
        }
    }
    #[test]
    fn idempotency_cooldown_limits_and_dry_run() {
        let mut p = Policy::default();
        p.authorize(permit()).unwrap();
        let q = proposal("worker-1", Action::Restart, "a");
        assert_eq!(
            p.evaluate(q.clone(), Some("p1"), 2000, true, true)
                .unwrap()
                .outcome,
            "DRY_RUN"
        );
        let r = p
            .evaluate(q.clone(), Some("p1"), 2000, false, true)
            .unwrap();
        assert_eq!(r.outcome, "AUTHORIZED_PENDING_VERIFICATION");
        assert_eq!(
            p.evaluate(q, Some("p1"), 2000, false, true).unwrap().id,
            r.id
        );
        assert_eq!(
            p.evaluate(
                proposal("worker-1", Action::Restart, "b"),
                Some("p1"),
                2100,
                false,
                true
            )
            .unwrap()
            .reason,
            "COOLDOWN"
        );
        assert_eq!(
            p.evaluate(
                proposal("worker-1", Action::Restart, "c"),
                Some("p1"),
                3100,
                false,
                true
            )
            .unwrap()
            .outcome,
            "AUTHORIZED_PENDING_VERIFICATION"
        );
        assert_eq!(
            p.evaluate(
                proposal("worker-1", Action::Restart, "d"),
                Some("p1"),
                4200,
                false,
                true
            )
            .unwrap()
            .reason,
            "INTERVENTION_LIMIT"
        );
    }
    #[test]
    fn all_actions_have_data_only_proposals() {
        for (i, a) in actions().into_iter().enumerate() {
            let mut p = Policy::default();
            assert_eq!(
                p.evaluate(
                    proposal("worker-1", a, &format!("p{i}")),
                    None,
                    2000,
                    false,
                    true
                )
                .unwrap()
                .outcome,
                "DENIED"
            );
        }
    }
}

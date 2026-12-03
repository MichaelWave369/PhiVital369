use phivital_engine::Snapshot;
use phivital_ledger::Record;

/// Portable human-readable companion to the lossless machine-readable ledger.
pub fn markdown(snapshot: &Snapshot, records: &[Record]) -> String {
    let mut out=format!("# PhiVital369 health record\n\nEvaluation time: {} ms since Unix epoch.\n\nOverall health: `{:?}`. Retained records: {}.\n\nMeasurements describe operational conditions; no subjective-experience or hardware-certification claim.\n\n",snapshot.at_ms,snapshot.health,records.len());
    for e in &snapshot.entities {
        out.push_str(&format!("## {}\n\nSession: `{}`. Version: `{}`. Parent: `{}`.\n\nHealth: `{:?}`. Activity: `{:?}`. Workload: `{:?}`.\n\n| Vital family | Value | Unit | Health | Quality | Evidence class |\n|---|---:|---|---|---|---|\n",e.entity.id,e.entity.session,e.entity.version,e.entity.parent_session.as_deref().unwrap_or("none"),e.health,e.entity.activity,e.entity.workload));
        for r in &e.vitals {
            out.push_str(&format!(
                "| {} | {} | {} | {:?} | {:?} | {:?} |\n",
                r.vital.name,
                r.value
                    .map_or_else(|| "unknown / not applicable".into(), |v| v.to_string()),
                r.vital.metrics[0].unit,
                r.health,
                r.quality,
                r.evidence_class
            ));
        }
        out.push_str("\n### Diagnostic inferences\n\n");
        if e.diagnoses.is_empty() {
            out.push_str("No active diagnosis in the retained evidence.\n\n");
        }
        for d in &e.diagnoses {
            out.push_str(&format!(
                "- `{}` / `{}`: {:?}; {}. Supporting: {}. Contrary: {}.\n",
                d.condition,
                d.subsystem,
                d.severity,
                d.sufficiency,
                d.supporting.join(", "),
                if d.contradicting.is_empty() {
                    "none".into()
                } else {
                    d.contradicting.join(", ")
                }
            ));
        }
        out.push('\n');
    }
    out.push_str("## Audit and limits\n\nObservations, evidence, inferences, permissions and decisions retain separate provenance in the accompanying NDJSON export. Historical permissions are not reactivated by import or replay. The hash chain provides tamper evidence relative to a retained head, not authenticity or immutable storage.\n\n");
    out.push_str(&format!(
        "Ledger head: `{}`.\n",
        records.last().map_or("empty", |r| r.hash.as_str())
    ));
    out
}

"""Regenerate deterministic public schemas/fixtures from the compiled Rust registry."""
from pathlib import Path
import hashlib
import json
import os
import subprocess

ROOT = Path(__file__).resolve().parents[1]
BIN = Path(os.environ.get("PHIVITAL_BIN", ROOT / "target/debug" / ("phivital.exe" if os.name == "nt" else "phivital")))


def run(*args):
    return subprocess.check_output([str(BIN), *args], text=True, timeout=60)


def write(name, value):
    path = ROOT / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


registry = json.loads(run("inspect"))
identifier = {"type": "string", "pattern": "^[A-Za-z0-9_.:\\-]{1,96}$", "maxLength": 96}
uint = {"type": "integer", "minimum": 0, "maximum": 18446744073709551615}
props = {
    "schema_version": {"const": 1},
    **{key: identifier for key in ["id", "evidence_id", "entity", "session", "vital", "metric"]},
    "value": {"type": ["number", "null"]},
    "unit": {"type": "string", "maxLength": 20},
    "timestamp_ms": uint,
    "interval_ms": {"type": "integer", "minimum": 1, "maximum": 86400000},
    "sequence": uint,
    "quality": {"enum": ["GOOD", "MISSING", "STALE", "CONFLICTING", "UNSUPPORTED", "UNVERIFIED", "INVALID", "CLOCK_DISCONTINUITY"]},
    "evidence_class": {"enum": ["SIMULATED", "SELF_REPORTED", "OBSERVED", "BENCH_MEASURED", "RUNTIME_VERIFIED", "UNKNOWN"]},
    "provenance": {"type": "object", "additionalProperties": False, "required": ["source", "method", "reference"], "properties": {"source": identifier, "method": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[^\\x00-\\x1f\\x7f]*$"}, "reference": {"type": "string", "maxLength": 256, "pattern": "^[^\\x00-\\x1f\\x7f]*$"}}},
    "uncertainty": {"type": ["number", "null"], "minimum": 0},
    "applicable": {"type": "boolean"},
}
variants = []
for vital in registry:
    for metric in vital["metrics"]:
        variants.append({"properties": {"vital": {"const": vital["id"]}, "metric": {"const": metric["name"]}, "unit": {"const": metric["unit"]}, "value": {"type": ["number", "null"], "minimum": metric["minimum"], "maximum": metric["maximum"]}}})
schema = {"$schema": "https://json-schema.org/draft/2020-12/schema", "$id": "https://phivital369.local/schemas/observation-v1.schema.json", "title": "PhiVital observation v1 (data only)", "type": "object", "additionalProperties": False, "required": list(props), "properties": props, "oneOf": variants, "allOf": [
    {"if": {"properties": {"quality": {"const": "GOOD"}}}, "then": {"properties": {"value": {"type": "number"}}}},
    {"if": {"properties": {"quality": {"enum": ["MISSING", "UNSUPPORTED"]}}}, "then": {"properties": {"value": {"type": "null"}}}},
    {"if": {"properties": {"applicable": {"const": False}}}, "then": {"properties": {"value": {"type": "null"}}}},
]}
write("schemas/observation-v1.schema.json", schema)
write("schemas/vital-registry-v1.json", {"schema_version": 1, "vitals": registry})
report = json.loads(run("simulate", "healthy_active", "369"))
samples = [r["observations"][0] for e in report["snapshot"]["entities"] if e["entity"]["embodied"] for r in e["vitals"]]
write("fixtures/all-27-vitals-v1.json", samples)
adapters = ["phios", "phikernel", "phigenesis", "phimemory9", "agentora", "phisemantics", "phidote", "phigpu", "phb-joyvein", "vibe", "generic-process", "generic-provider"]
write("integrations/contracts-v1.json", [{"schema_version": 1, "adapter": name, "observation": samples[0]} for name in adapters])
write("benchmarks/threshold-vs-adaptive-v1.json", json.loads(run("benchmark")))
write("simulations/scenarios-v1.json", [{"id": name, "seed": 369} for name in ["healthy_active", "healthy_idle", "waiting", "suspended", "stalled", "looping", "context_loss", "memory_corruption", "identity_break", "exhaustion", "dependency_outage", "partition", "delayed", "duplicate", "out_of_order", "conflicting", "clock_rollback", "forged", "untrusted_payload", "oversized", "baseline_poisoning", "unauthorized_recovery", "expired_authorization", "repeated_recovery_failure", "observer_failure", "interrupted_persistence", "cascading", "thermal", "reflex_loss"]])
goldens = {}
for name in ["healthy_active", "healthy_idle", "thermal", "forged", "partition"]:
    goldens[name] = hashlib.sha256(run("simulate", name, "369").encode()).hexdigest()
write("fixtures/golden-replay-v1.json", {"format": "SHA256 of UTF-8 CLI JSON plus LF", "seed": 369, "hashes": goldens})
write("schemas/adapter-v1.schema.json", {"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object", "additionalProperties": False, "required": ["schema_version", "adapter", "observation"], "properties": {"schema_version": {"const": 1}, "adapter": {"enum": adapters}, "observation": schema}})
print("Generated 27 vital fixtures, scalar contracts, 12 adapter fixtures and golden replay hashes.")

"""Real executable/API/worker/persistence acceptance; standard-library harness."""
from __future__ import annotations
import copy
import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import unittest
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("PHIVITAL_BIN", ROOT / "target/debug" / ("phivital.exe" if os.name == "nt" else "phivital")))
KEY = "phivital-test-key-369-0000000000000000"
INGEST_KEY = "phivital-ingest-test-369-00000000000000"


def cli(*args, check=True):
    result=subprocess.run([str(BINARY), *map(str,args)],capture_output=True,text=True,check=False,timeout=60)
    if check and result.returncode:
        raise AssertionError(f"CLI failed ({result.returncode}): {args}\n{result.stderr}")
    return result


class Service:
    def __init__(self, directory=None, demo=False):
        self.temp = tempfile.TemporaryDirectory() if directory is None else None
        self.directory = Path(directory or self.temp.name)
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            self.port = sock.getsockname()[1]
        self.base = f"http://127.0.0.1:{self.port}"
        self.log = tempfile.TemporaryFile(mode="w+")
        self.proc = subprocess.Popen([str(BINARY), "demo" if demo else "serve", "--data", str(self.directory), "--port", str(self.port)], stdout=self.log, stderr=self.log, env={**os.environ, "PHIVITAL_TOKEN": KEY, "PHIVITAL_INGEST_TOKEN":INGEST_KEY})
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                self.log.seek(0)
                raise AssertionError("Service exited: " + self.log.read())
            try:
                self.request("snapshot")
                return
            except (OSError, urllib.error.URLError):
                time.sleep(0.1)
        self.close()
        raise AssertionError("Service startup timed out")

    def request(self, path, body=None, headers=None, raw=None):
        req = urllib.request.Request(self.base + (path if path.startswith("/") else "/api/v1/" + path), data=raw if raw is not None else None if body is None else json.dumps(body).encode(), headers={"x-phivital-token": KEY, **({} if body is None and raw is None else {"content-type": "application/json"}), **(headers or {})})
        with urllib.request.urlopen(req, timeout=45) as response:
            data = response.read()
            return json.loads(data) if response.headers.get_content_type() == "application/json" else data.decode()

    def close(self):
        if self.proc.poll() is None:
            try:
                self.request("service/stop", {})
                self.proc.wait(timeout=10)
            except Exception:
                self.proc.kill()
                self.proc.wait(timeout=5)
        self.log.close()
        if self.temp:
            self.temp.cleanup()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()


class SystemAcceptance(unittest.TestCase):
    def test_golden_replay_reports(self):
        golden=json.loads((ROOT/"fixtures/golden-replay-v1.json").read_text())
        for name,digest in golden["hashes"].items():
            self.assertEqual(hashlib.sha256(cli("simulate",name,str(golden["seed"])).stdout.encode()).hexdigest(),digest,name)

    def test_all_27_contracts_match_versioned_schema(self):
        import jsonschema
        registry = json.loads(cli("inspect").stdout)
        self.assertEqual(len(registry), 27)
        run = json.loads(cli("simulate", "healthy_active", "369").stdout)
        schema = json.loads((ROOT / "schemas/observation-v1.schema.json").read_text())
        for entity in run["snapshot"]["entities"]:
            for reading in entity["vitals"]:
                for obs in reading["observations"]:
                    jsonschema.validate(obs, schema)
                    bad = copy.deepcopy(obs)
                    bad["unit"] = "wrong"
                    with self.assertRaises(jsonschema.ValidationError):
                        jsonschema.validate(bad, schema)

    def test_auth_origin_limits_and_reserved_identity(self):
        with Service() as s:
            for headers, status in [({"x-phivital-token": "bad"}, 401), ({"Origin": "https://example.org"}, 403), ({"Host": "evil.invalid"}, 403)]:
                with self.assertRaises(urllib.error.HTTPError) as error:
                    s.request("snapshot", headers=headers)
                self.assertEqual(error.exception.code, status)
            with self.assertRaises(urllib.error.HTTPError) as error:
                s.request("observations", raw=b"x" * 65537)
            self.assertEqual(error.exception.code, 413)
            with self.assertRaises(urllib.error.HTTPError):
                s.request("entities", {"id": "owned-worker"})
            for path,body in [("recovery/authorize",{"scope":"owned-fake","action":"RESTART"}),("snapshot",None),("entities",{"id":"external-forged"}),("service/stop",{})]:
                with self.assertRaises(urllib.error.HTTPError) as error:
                    s.request(path,body,headers={"x-phivital-token":INGEST_KEY})
                self.assertEqual(error.exception.code,403)
            self.assertEqual(len(s.request("registry",headers={"x-phivital-token":INGEST_KEY})["vitals"]),27)
            for asset in ["/", "/app.js", "/style.css"]:
                self.assertTrue(s.request(asset))

    def test_self_report_cannot_claim_observer_evidence(self):
        run = json.loads(cli("simulate", "healthy_active").stdout)
        entity = copy.deepcopy(run["snapshot"]["entities"][0]["entity"])
        entity["id"] = "external-acceptance"
        observation = copy.deepcopy(run["snapshot"]["entities"][0]["vitals"][0]["observations"][0])
        observation.update(entity=entity["id"], id="ext-1", evidence_id="ext-ev-1", timestamp_ms=int(time.time() * 1000), evidence_class="RUNTIME_VERIFIED")
        with Service() as s:
            s.request("entities", entity)
            s.request("observations", observation,headers={"x-phivital-token":INGEST_KEY})
            with self.assertRaises(urllib.error.HTTPError):
                s.request("observations", observation)
            snapshot = s.request("snapshot")
            external = next(e for e in snapshot["snapshot"]["entities"] if e["entity"]["id"] == entity["id"])
            reading = external["vitals"][0]
            self.assertEqual(reading["evidence_class"], "SELF_REPORTED")
            self.assertEqual(reading["quality"], "UNVERIFIED")

    def test_real_owned_worker_denial_dry_run_restart_and_idempotency(self):
        with Service() as s:
            scope = s.request("workers/start", {})["scope"]
            s.request("workers/stall", {})
            # Progress is sampled once per second. The first sample can still
            # contain ticks emitted before STALL, so await the observed fault
            # instead of assuming the host's scheduling phase after one sleep.
            deadline = time.monotonic() + 8
            while True:
                snapshot = s.request("snapshot")
                self.assertIsNone(snapshot["last_error"])
                worker = next(e for e in snapshot["snapshot"]["entities"] if e["entity"]["id"] == "owned-worker")
                stalled = any(d["condition"] == "execution_stall" for d in worker["diagnoses"])
                if stalled or time.monotonic() >= deadline:
                    break
                time.sleep(0.1)
            self.assertTrue(stalled, worker["diagnoses"])
            p = s.request("recovery/propose", {"scope": scope, "action": "RESTART"})
            self.assertEqual(s.request("recovery/execute", {"proposal": p})["outcome"], "DENIED")
            p = s.request("recovery/propose", {"scope": scope, "action": "RESTART"})
            permit = s.request("recovery/authorize", {"scope": scope, "action": "RESTART"})
            self.assertEqual(s.request("recovery/dry-run", {"proposal": p, "permit": permit["id"]})["outcome"], "DRY_RUN")
            receipt = s.request("recovery/execute", {"proposal": p, "permit": permit["id"]})
            self.assertEqual(receipt["outcome"], "VERIFIED")
            generation = s.request("snapshot")["worker"]["generation"]
            self.assertEqual(s.request("recovery/execute", {"proposal": p, "permit": permit["id"]})["outcome"], "VERIFIED")
            self.assertEqual(s.request("snapshot")["worker"]["generation"], generation)
            mutated = {**p, "action": "SHUTDOWN"}
            with self.assertRaises(urllib.error.HTTPError):
                s.request("recovery/execute", {"proposal": mutated, "permit": permit["id"]})
            kinds = {r["event"]["kind"] for r in s.request("history")}
            self.assertTrue({"scoped_permission", "recovery_decision", "recovery_witness", "recovery_outcome"} <= kinds)

    def test_owned_worker_actions_and_local_escalation(self):
        with Service() as s:
            scope = s.request("workers/start", {})["scope"]
            for action in ["CREATE_CHECKPOINT", "RESTORE_CHECKPOINT", "BACKOFF", "REDUCE_WORKLOAD", "QUARANTINE_INPUT", "RELEASE_RESOURCES", "SUSPEND", "BOUNDED_RETRY", "RECONNECT", "SHUTDOWN", "RESTART"]:
                with self.subTest(action=action):
                    p = s.request("recovery/propose", {"scope": scope, "action": action})
                    permit = s.request("recovery/authorize", {"scope": scope, "action": action})
                    receipt = s.request("recovery/execute", {"proposal": p, "permit": permit["id"]})
                    self.assertEqual(receipt["outcome"], "VERIFIED", receipt)
            p = s.request("recovery/propose", {"scope": scope, "action": "HUMAN_REVIEW"})
            self.assertEqual(s.request("recovery/execute", {"proposal": p})["outcome"], "DEFERRED_HUMAN_REVIEW")
            self.assertEqual(s.request("snapshot")["worker"]["witness"]["state"], "RUNNING")

    def test_cold_start_export_import_replay_and_tail_recovery(self):
        with tempfile.TemporaryDirectory() as directory:
            data = Path(directory) / "store"
            with Service(data, demo=True) as s:
                s.request("simulate", {"scenario": "partition", "seed": 369})
                records = s.request("snapshot")["ledger"]["records"]
                self.assertIn("# PhiVital369 health record",s.request("report"))
            verified = json.loads(cli("verify", "--data", data).stdout)
            self.assertGreaterEqual(verified["verified_records"], records)
            replay1 = json.loads(cli("replay", "--data", data).stdout)
            replay2 = json.loads(cli("replay", "--data", data).stdout)
            self.assertEqual(replay1, replay2)
            export = Path(directory) / "backup.jsonl"
            cli("export", export, "--data", data)
            restored = Path(directory) / "restored"
            cli("import", export, "--data", restored)
            self.assertEqual(replay1, json.loads(cli("replay", "--data", restored).stdout))
            with (data / "health.jsonl").open("ab") as handle:
                handle.write(b'{"interrupted":')
            with Service(data) as s:
                snapshot = s.request("snapshot")
                self.assertTrue(snapshot["ledger"]["interrupted_tail_recovered"])
                self.assertFalse(snapshot["permits"])
                self.assertFalse(snapshot["mesh"]["modules"]["relay"])
            self.assertTrue(list(data.glob("*.interrupted-*")))

    def test_baseline_reset_recalibration_and_replay(self):
        with Service(demo=True) as s:
            before = s.request("baselines")
            self.assertTrue(before)
            s.request("baselines/reset", {"entity": "vessel-lab", "vital": "circulatory.latency"})
            after = s.request("baselines/recalibrate", {"entity": "vessel-lab", "vital": "circulatory.latency"})
            self.assertEqual(after["version"], before[-1]["version"] + 1)
            self.assertFalse(s.request("replay", {})["permissions_reactivated"])

    def test_demo_stream_advances_without_ingestion_errors(self):
        with Service(demo=True) as s:
            before=s.request("snapshot")
            time.sleep(5.6)
            after=s.request("snapshot")
            self.assertIsNone(after["last_error"])
            self.assertGreater(len(after["pulse_events"]),len(before["pulse_events"]))
            self.assertGreater(after["ledger"]["records"],before["ledger"]["records"])

    def test_seeded_scenarios_and_benchmark_negative_results(self):
        with Service() as s:
            scenarios = s.request("scenarios")
            self.assertEqual(len(scenarios), 29)
            for name in ["healthy_idle", "thermal", "forged", "conflicting", "reflex_loss"]:
                result = json.loads(cli("simulate", name, "369").stdout)
                self.assertTrue(result["ground_truth_matched"])
            report = s.request("benchmark")
            self.assertGreater(report["adaptive"]["false_negative"], 0)
            self.assertGreater(report["adaptive"]["false_positive"], 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)

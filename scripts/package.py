"""Deterministic per-platform candidate ZIP, internal SHA256 manifest and smoke check."""
from pathlib import Path
import hashlib
import json
import os
import platform
import subprocess
import tempfile
import time
import zipfile

ROOT = Path(__file__).resolve().parents[1]
binary = Path(os.environ.get("PHIVITAL_BIN", ROOT / "target/release" / ("phivital.exe" if os.name == "nt" else "phivital")))
assert binary.is_file(), f"Build the release executable first: {binary}"
subprocess.run([str(binary), "doctor"], check=True, stdout=subprocess.DEVNULL, timeout=20)
version = "0.1.0-rc.1"
system = platform.system().lower()
machine = platform.machine().lower()
destination = ROOT / "dist" / f"PhiVital369-{version}-{system}-{machine}.zip"
destination.parent.mkdir(exist_ok=True)
files = {binary.name: binary.read_bytes()}
for name in ["LICENSE", "README.md", "SECURITY.md", "ARCHITECTURE.md", "MISSION_STATUS.md", "CHANGELOG.md"]:
    files[name] = (ROOT / name).read_bytes()
for folder in ["docs", "schemas", "fixtures", "integrations", "specifications", "benchmarks", "simulations"]:
    for file in sorted((ROOT / folder).rglob("*")):
        if file.is_file() and file.relative_to(ROOT).as_posix()!="docs/receipts/local-package.log":
            files[file.relative_to(ROOT).as_posix()] = file.read_bytes()
files["Launch-PhiVital.sh"] = b'#!/usr/bin/env sh\nset -eu\ncd -- "$(dirname -- "$0")"\nif [ "${1:-}" = --smoke-test ]; then exec ./phivital doctor; fi\nexec ./phivital demo --data ./data\n'
files["Launch-PhiVital.cmd"] = b'@echo off\r\ncd /d "%~dp0"\r\nif "%~1"=="--smoke-test" (phivital.exe doctor) else (phivital.exe demo --data data)\r\nif errorlevel 1 pause\r\n'
files["SHA256SUMS.txt"] = "".join(f"{hashlib.sha256(content).hexdigest()}  {name}\n" for name, content in sorted(files.items())).encode()
epoch = int(os.environ.get("SOURCE_DATE_EPOCH", "1796334000"))
stamp = time.gmtime(max(epoch, 315532800))[:6]
with zipfile.ZipFile(destination, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for name, content in sorted(files.items()):
        info = zipfile.ZipInfo(name, stamp)
        executable = name == binary.name or name.endswith(".sh")
        info.external_attr = (0o100755 if executable else 0o100644) << 16
        info.compress_type = zipfile.ZIP_DEFLATED
        archive.writestr(info, content)
with tempfile.TemporaryDirectory() as temp:
    with zipfile.ZipFile(destination) as archive:
        assert archive.testzip() is None
        archive.extractall(temp)
    base = Path(temp)
    for line in (base / "SHA256SUMS.txt").read_text().splitlines():
        digest, name = line.split("  ", 1)
        assert hashlib.sha256((base / name).read_bytes()).hexdigest() == digest
    executable = base / binary.name
    executable.chmod(0o755)
    subprocess.run([str(executable), "doctor"], check=True, stdout=subprocess.DEVNULL, timeout=20)
receipt = {"version": version, "platform": system, "machine": machine, "artifact": destination.name, "bytes": destination.stat().st_size, "sha256": hashlib.sha256(destination.read_bytes()).hexdigest(), "file_count": len(files), "manifest_verified": True, "extracted_binary_smoke": "PASS", "production_release": False}
destination.with_suffix(".json").write_text(json.dumps(receipt, indent=2) + "\n")
print(json.dumps(receipt, indent=2))

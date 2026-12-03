"""Collect installed Cargo dependency license notices without embedding host paths."""
from pathlib import Path
import json
import subprocess

root=Path(__file__).resolve().parents[1]
metadata=json.loads(subprocess.check_output(["cargo","metadata","--locked","--format-version","1"],text=True,cwd=root))
lines=["PhiVital369 third-party Cargo dependency notices\n", "Generated from the locked dependency metadata. Companion repository source is not included.\n"]
register=[]
for package in sorted(metadata["packages"],key=lambda p:(p["name"],p["version"])):
    if package["source"] is None:
        continue
    register.append({key:package[key] for key in ["name","version","license","source"]})
    base=Path(package["manifest_path"]).parent
    files=[p for p in base.iterdir() if p.is_file() and p.name.upper().startswith(("LICENSE","LICENCE","COPYRIGHT","NOTICE","UNLICENSE"))]
    lines.append(f"\n{'='*72}\n{package['name']} {package['version']} · {package['license']}\n")
    for path in sorted(files):
        lines.append(f"\n--- {path.name} ---\n{path.read_text(encoding='utf-8',errors='replace')}\n")
    if not files:
        lines.append("License declaration in the original crate manifest; inspect its published source for full terms.\n")
(root/"docs/THIRD_PARTY_NOTICES.txt").write_text("".join(lines),encoding="utf-8",newline="\n")
(root/"docs/receipts/dependencies.json").write_text(json.dumps(register,indent=2)+"\n",newline="\n")
print(f"Collected notices for {len(register)} locked Cargo dependencies.")

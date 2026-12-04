from pathlib import Path
import json
import re

root = Path(__file__).resolve().parents[1]
required = ["README.md", "ROADMAP.md", "MISSION_STATUS.md", "CHANGELOG.md", "ARCHITECTURE.md", "SECURITY.md", "CONTRIBUTING.md", "docs/VALIDATION_MATRIX.md", "docs/INTEGRATION_READINESS.md", "docs/KNOWN_LIMITATIONS.md", "docs/HANDOFF.md", "docs/research/ecosystem-inventory.md", "docs/research/architectural-crosswalk.md", "docs/research/source-provenance.md", "docs/research/open-questions.md", "specifications/computational-physiology-v1.md"]
for name in required:
    assert (root / name).is_file(), name
    assert (root / name).stat().st_size > 100, name
for path in list((root / "schemas").glob("*.json")) + list((root / "fixtures").glob("*.json")):
    json.loads(path.read_text())
for path in [root / n for n in required]:
    for target in re.findall(r"\]\(([^)]+)\)", path.read_text()):
        if "://" not in target and not target.startswith("#"):
            assert (path.parent / target.split("#")[0]).exists(), (path, target)
assert len(json.loads((root / "schemas/vital-registry-v1.json").read_text())["vitals"]) == 27
assert len(json.loads((root / "integrations/contracts-v1.json").read_text())) == 12
print("Documentation and contract inventory verified.")

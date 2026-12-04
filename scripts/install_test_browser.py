"""Optional Linux CI/test prerequisite from Google's pinned official distribution."""
from pathlib import Path
import os
import tempfile
import urllib.request
import zipfile

version = "158.0.8127.107"
root = Path(tempfile.gettempdir()) / f"phivital-browser-{version}"
binary = root / "chrome-headless-shell-linux64/chrome-headless-shell"
if not binary.exists():
    root.mkdir(parents=True, exist_ok=True)
    archive = root / "browser.zip"
    url = f"https://storage.googleapis.com/chrome-for-testing-public/{version}/linux64/chrome-headless-shell-linux64.zip"
    urllib.request.urlretrieve(url, archive)
    with zipfile.ZipFile(archive) as z:
        assert sum(i.file_size for i in z.infolist()) < 1024**3
        for info in z.infolist():
            assert not Path(info.filename).is_absolute() and ".." not in Path(info.filename).parts
        z.extractall(root)
        for info in z.infolist():
            path = root / info.filename
            if path.is_file():
                path.chmod((info.external_attr >> 16) & 0o777 or 0o644)
assert binary.is_file()
if os.environ.get("GITHUB_ENV"):
    with open(os.environ["GITHUB_ENV"], "a") as handle:
        handle.write(f"CHROMIUM_PATH={binary}\n")
print(f"CHROMIUM_PATH={binary}")

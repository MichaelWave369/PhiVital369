# Candidate packaging and launch

Build prerequisites: pinned Rust 1.91.1 and a native linker. Windows needs the Rust
MSVC build tools; Linux needs a C linker; macOS needs command-line developer tools.
Python and Node are development/test dependencies only. No paid service, GPU,
model download or runtime package manager is needed by the resulting executable.

```sh
cargo build --release --locked
python scripts/package.py
```

Windows: `powershell -NoProfile -File scripts/build.ps1`; packaging uses the same
Python command. Each native CI job builds its own platform artifact. A Linux ZIP
is not a Windows executable. No cross-compilation or untested hardware support is
implied by the common source tree.

The ZIP contains the platform binary, documentation, schemas, sample contracts,
fixtures, a platform launcher and SHA256SUMS. The raw self-referential package log is excluded; archive digests are stored beside the ZIP. Entries use a fixed timestamp and
stable ordering. `SOURCE_DATE_EPOCH` can select another fixed timestamp. This makes
packaging reproducible for identical input bytes; bit-identical binaries across
different linkers/hosts are not claimed. Artifact receipts include a SHA-256 digest.

Extract, then run `Launch-PhiVital.cmd` on Windows or
`sh Launch-PhiVital.sh` on Linux. Open the full URL printed by the application.
The random access key is generated automatically. Scripts have `--smoke-test`
support for package checks. The source-tree Windows launcher accepts `-SmokeTest`.

After a successful build, `cargo build --release --locked --offline` verifies that
the cached dependencies suffice. The application itself makes no external requests.
Keep the service on loopback. Stop with Ctrl+C; an authenticated local service-stop
endpoint also performs graceful cleanup. No privileged service is installed.

For source reconstruction, use the development branch at the exact reviewed head
and its lockfiles. Candidate archives are review artifacts, not a registry release,
public website, updater or production certification.


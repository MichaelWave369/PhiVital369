# Troubleshooting

**Cargo unavailable:** install Rust once from its official distribution. No launcher
installs software or changes machine-wide privileges automatically. Windows requires
the native MSVC linker/build tools. Reopen the terminal after installing prerequisites.

**Port already used:** stop the earlier local instance or use `--port 8370`. The
service never falls back to a public bind address. Use the URL printed by that instance.

**Local access required:** open the full terminal URL including `#key=...`, or paste
the local key into the access form. Keys change per start unless deliberately configured.
Do not share a key publicly. A stale browser tab may need the new startup URL.

**Ledger already has a writer:** the service owns the store. Stop it before direct
CLI status/replay/import/export. Browser export works while the service runs.

**Unknown readings:** the needed collector is absent, stale, conflicting or unverified.
Digital-only physical families are not applicable. The host observer supplies only
aggregate resource/own-process metrics; it cannot fill context or identity checks.

**Synthetic data becomes stale:** a stopped simulator, disabled observer or full
ledger should remain visible as a quality problem. Do not replace missing data with
zero. A replay can evaluate historical readings at their recorded time.

**Retention cap reached:** export, stop, preserve the old store and choose a new
`--data` directory, or explicitly configure a larger bounded cap. No history is
silently deleted. Recovery refuses when audit space is insufficient.

**Interrupted write:** incomplete trailing bytes are preserved in an interrupted-tail
file before recovery. Complete corrupt records fail closed; restore a verified backup
into a fresh directory. Hash verification does not establish authenticity.

**Recovery denied:** check owned scope, selected action, expiry, count, cooldown and
proposal identity. Diagnoses do not grant permissions. An approval expires after
30 seconds and is never restored after restart. Failed postconditions contain the
owned child; the host's unrelated processes are not recovery targets.

**GPU unavailable:** this is an explicit supported absence. `phivital gpu` only uses
an already installed NVIDIA utility. No driver installation or control is performed.

**Browser tests cannot launch Chromium:** use a supported installed binary via
`CHROMIUM_PATH`, or install the pinned Playwright browser in a development environment.
That browser is a test dependency, not an application requirement. Preserve failures;
do not mark browser or mobile checks passed unless actually executed.


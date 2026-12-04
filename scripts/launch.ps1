param([switch]$SmokeTest, [switch]$Offline)
$ErrorActionPreference = 'Stop'
$Root = Split-Path $PSScriptRoot -Parent
Set-Location $Root
$Binary = Join-Path $Root 'target\release\phivital.exe'
if (-not (Test-Path $Binary)) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install Rust from https://rustup.rs/ once, then launch again.' }
    & (Join-Path $PSScriptRoot 'build.ps1') -Offline:$Offline
}
if ($SmokeTest) { & $Binary doctor } else { & $Binary demo --data (Join-Path $Root 'data') }
exit $LASTEXITCODE

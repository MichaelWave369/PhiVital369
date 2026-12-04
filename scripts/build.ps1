param([switch]$Offline)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$Arguments = @('build', '--release', '--locked')
if ($Offline) { $Arguments += '--offline' }
& cargo @Arguments
if ($LASTEXITCODE -ne 0) { throw 'Rust release build failed.' }
& .\target\release\phivital.exe doctor
if ($LASTEXITCODE -ne 0) { throw 'Packaged application smoke check failed.' }

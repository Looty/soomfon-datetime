# Builds the release exe and puts it into the .sdPlugin folder.
$ErrorActionPreference = 'Stop'
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'target'
cargo build --release --manifest-path (Join-Path $PSScriptRoot 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release\soomfon-datetime.exe') (Join-Path $PSScriptRoot 'com.soomfondatetime.sdPlugin') -Force

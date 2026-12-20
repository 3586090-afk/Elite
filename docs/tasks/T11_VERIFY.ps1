# T11 verify: instruments, sound, release checks (ASCII only)
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot\..\..
cargo fmt --check
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
cargo run -q -p elite_app -- --sound laser
if (-not (Test-Path laser.wav)) { throw "laser.wav missing" }
cargo run -q -p elite_app -- --dock-test
Write-Host "T11 ACCEPT"

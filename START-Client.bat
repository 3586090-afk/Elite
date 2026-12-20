@echo off
cd /d "%~dp0"
cargo run --release -p elite_client
pause

@echo off
cd /d "%~dp0elite_src\Elite-main"
cargo build --release -p elite_app
start "Elite wire backend" target\release\elite_app.exe --wire
timeout /t 1 /nobreak >nul
cd /d "%~dp0"
godot\Godot_v4.4.1-stable_win64.exe --path frontier

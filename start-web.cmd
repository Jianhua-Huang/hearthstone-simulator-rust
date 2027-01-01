@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
    set "PATH=%LOCALAPPDATA%\hs-r2-rust\bin;%PATH%"
    set "CARGO_TARGET_DIR=%LOCALAPPDATA%\hs-r2-rust\r2-target"
    set "CARGO_HOME=%LOCALAPPDATA%\hs-r2-rust\cargo-home"
)
echo http://127.0.0.1:8765/
cargo run --release --locked --features web --bin web -- 8765
if errorlevel 1 pause

@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
    set "PATH=%LOCALAPPDATA%\hs-r2-rust\bin;%PATH%"
    set "CARGO_TARGET_DIR=%LOCALAPPDATA%\hs-r2-rust\r2-target"
    set "CARGO_HOME=%LOCALAPPDATA%\hs-r2-rust\cargo-home"
)
if "%~1"=="" (
    cargo run --release --locked --features web --bin web -- 8765
) else (
    set "CARGO_TARGET_DIR=%LOCALAPPDATA%\hs-r2-rust\lan-target"
    cargo run --release --locked --features web --bin web -- 80 "%~1"
)
if errorlevel 1 pause

@echo off
rem Puts Ruin's plugin into your game. Double-click it, or: setup.bat path\to\your\game   (--help has its options)
rem It finds Rust, or installs it from rustup.rs when you say yes. The rest is in setup\src, the same on every system.
setlocal

set "ASK=1"
for %%A in (%*) do if /i "%%~A"=="--yes" set "ASK="
for %%A in (%*) do if /i "%%~A"=="-y" set "ASK="
if not defined CARGO_HOME set "CARGO_HOME=%USERPROFILE%\.cargo"
where cargo >nul 2>nul || set "PATH=%CARGO_HOME%\bin;%PATH%"
where cargo >nul 2>nul && goto setup

echo Ruin is built with Rust, which isn't on this computer yet.
if not defined ASK goto install
choice /m "Install it from https://rustup.rs"
if errorlevel 2 (
    echo Nothing was installed. Once you have Rust, run this again.
    goto failed
)

:install
set "MACHINE=x86_64"
if /i "%PROCESSOR_ARCHITECTURE%"=="ARM64" set "MACHINE=aarch64"
set "RUSTUP=%TEMP%\ruin-setup-%RANDOM%"
mkdir "%RUSTUP%" || goto failed
curl.exe --proto =https --tlsv1.2 --fail --location --output "%RUSTUP%\rustup-init.exe" "https://win.rustup.rs/%MACHINE%" || goto failed
rem It asks what to install, and gets the Visual C++ build tools too where they're missing.
if defined ASK (
    "%RUSTUP%\rustup-init.exe" --profile minimal
) else (
    "%RUSTUP%\rustup-init.exe" --profile minimal -y
)
where cargo >nul 2>nul || goto failed

:setup
cargo run --quiet --manifest-path "%~dp0setup\Cargo.toml" -- %* || goto failed
if "%~1"=="" pause
exit /b 0

:failed
echo.
echo Ruin isn't set up. If Rust said it found no link.exe, install "Desktop development with C++" with the Visual Studio Installer.
if "%~1"=="" pause
exit /b 1

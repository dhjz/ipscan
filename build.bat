@echo off
setlocal EnableDelayedExpansion

cd /d "%~dp0"

if not defined RUSTUP_HOME set "RUSTUP_HOME=D:\rust\.rustup"
if not defined CARGO_HOME set "CARGO_HOME=D:\rust\.cargo"
set "PATH=%CARGO_HOME%\bin;D:\rust\w64devkit\bin;%PATH%"

set "MODE=%~1"
if "%MODE%"=="" (
    echo IPScan ^(Rust + CPUI 0.4.3^) Build Menu:
    echo   1: cargo run ^(debug^)
    echo   2: release build ^(dist\ipscan.exe^)
    echo   3: cargo test
    echo   0: exit
    choice /c 1230 /n /m "Select [1/2/3/0]: "
    if errorlevel 4 exit /b 0
    if errorlevel 3 set "MODE=2"
    if errorlevel 2 set "MODE=2"
    if errorlevel 1 set "MODE=2"
)

:: if "%MODE%"=="1" (
::     cargo run
::     if errorlevel 1 goto :fail
::     goto :done
:: )

if "%MODE%"=="2" (
    if not exist "%~dp0dist" mkdir "%~dp0dist"
    cargo build --release
    if errorlevel 1 goto :fail
    copy /y "%~dp0target\release\ipscan.exe" "%~dp0dist\ipscan.exe" >nul
    echo Built: dist\ipscan.exe
    goto :done
)

:: if "%MODE%"=="3" (
::     cargo test
::     if errorlevel 1 goto :fail
::     goto :done
:: )

echo Unknown mode: %MODE%
exit /b 1

:fail
echo [ERROR] Build failed!
if "%~1"=="" pause
exit /b 1

:done
if "%~1"=="" pause
endlocal

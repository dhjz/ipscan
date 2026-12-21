@echo off
setlocal EnableDelayedExpansion

cd /d "%~dp0"

if not defined RUSTUP_HOME set "RUSTUP_HOME=D:\rust\.rustup"
if not defined CARGO_HOME set "CARGO_HOME=D:\rust\.cargo"
set "PATH=%CARGO_HOME%\bin;D:\rust\w64devkit\bin;%PATH%"

set "VER=1.0.0"
for /f "tokens=3 delims= " %%v in ('findstr /r /c:"^version = " "%~dp0Cargo.toml"') do (
    set "VER=%%~v"
    goto :got_ver
)
:got_ver

set "MODE=%~1"
if "%MODE%"=="" (
    echo IPScan ^(Rust + CPUI 0.4.3^) Select build mode ^(version %VER%^):
    echo   0: Run ^(debug^)
    echo   1: Release ^(dist\ipscan.exe^)
    echo   2: Release + Zip Package ^(dist\IPScan.%VER%.win_x64.zip^)
    echo   3: Test ^(cargo test^)
    choice /c 0123 /n /m "Enter choice [0/1/2/3]: "
    if errorlevel 4 (
        set "MODE=3"
    ) else if errorlevel 3 (
        set "MODE=2"
    ) else if errorlevel 2 (
        set "MODE=1"
    ) else (
        set "MODE=0"
    )
)

if "%MODE%"=="0" goto :do_run
if "%MODE%"=="3" goto :do_test

if not exist "%~dp0dist" mkdir "%~dp0dist"

if "%MODE%"=="1" goto :do_release
if "%MODE%"=="2" goto :do_package
echo [ERROR] Invalid mode: %MODE%
if "%~1"=="" pause
exit /b 1

:do_run
echo [IPScan] Running debug build...
cargo run
if errorlevel 1 goto :fail
if "%~1"=="" pause
goto :eof

:do_test
echo [IPScan] Running tests...
cargo test
if errorlevel 1 goto :fail
goto :done

:do_release
call :build_release
if errorlevel 1 goto :fail
goto :done

:do_package
call :build_release
if errorlevel 1 goto :fail
set "ZIP=%~dp0dist\IPScan.%VER%.win_x64.zip"
echo [IPScan] Packaging "!ZIP!"...
powershell -NoProfile -Command "Compress-Archive -Path '%~dp0dist\ipscan.exe' -DestinationPath '!ZIP!' -Force"
if errorlevel 1 goto :fail
call :write_manifest "IPScan.%VER%.win_x64.zip" "!ZIP!"
if errorlevel 1 goto :fail
goto :done

:build_release
echo [IPScan] Building release binary...
cargo build --release
if errorlevel 1 exit /b %errorlevel%
copy /y "%~dp0target\release\ipscan.exe" "%~dp0dist\ipscan.exe" >nul
echo [IPScan] Output: "%~dp0dist\ipscan.exe"
exit /b %errorlevel%

:write_manifest
set "PKG_NAME=%~1"
set "PKG_PATH=%~2"
set "MANIFEST=%~dp0dist\latest.json"
echo [IPScan] Updating "!MANIFEST!"...
powershell -NoProfile -Command "$mPath='%MANIFEST%'; $ver='%VER%'; $name='%PKG_NAME%'; $size=(Get-Item '%PKG_PATH%').Length; $out=[ordered]@{ version=$ver; notes=\"IPScan $ver (Rust + CPUI 0.4.3)\"; packages=[ordered]@{ standard=[ordered]@{ name=$name; url=\"https://github.com/dhjz/IPscan/releases/latest/download/$name\"; size=[int64]$size } } }; $json=$out | ConvertTo-Json -Depth 4; [System.IO.File]::WriteAllText($mPath, $json, (New-Object System.Text.UTF8Encoding($false)))"
exit /b %errorlevel%

:fail
echo [ERROR] Build failed!
if "%~1"=="" pause
exit /b 1

:done
echo Done! Output in "%~dp0dist\"
if "%~1"=="" pause
endlocal

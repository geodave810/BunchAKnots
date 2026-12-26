@echo off
rem Builds the web version of Bunch-a-Knots on this computer.
rem
rem Needs Rust (https://rustup.rs). The first time, it also adds Rust's
rem WebAssembly target and installs Trunk, the tool that turns the program
rem into a web page; that takes a few minutes. After that it's quicker.
rem
rem The finished web version is in knots-app\dist, and zipped as
rem BunchAKnots-web-(version).zip. Copy everything in knots-app\dist (or unzip the zip)
rem into the folder on your web site.
setlocal
cd /d "%~dp0"

rem The version number, from Cargo.toml, goes in the zip name.
for /f "tokens=2 delims== " %%v in ('findstr /b /c:"version = " Cargo.toml') do set VER=%%~v
set ZIP=BunchAKnots-web-%VER%.zip

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Get it from https://rustup.rs and run this again.
  goto :fail
)

echo Checking Rust's WebAssembly target...
rustup target add wasm32-unknown-unknown
if errorlevel 1 goto :fail

where trunk >nul 2>nul
if errorlevel 1 (
  echo Installing Trunk - first time only, this takes a few minutes...
  cargo install trunk --locked
  if errorlevel 1 goto :fail
)

echo Building the web version...
pushd knots-app
trunk build --release --public-url ./
if errorlevel 1 (
  popd
  goto :fail
)
popd

copy /y LICENSE knots-app\dist\LICENSE.txt >nul

echo Zipping it...
if exist %ZIP% del %ZIP%
powershell -NoProfile -Command "Compress-Archive -Path 'knots-app\dist\*' -DestinationPath '%ZIP%'"
if errorlevel 1 goto :fail

echo.
echo Done. The web version is in knots-app\dist, and zipped as %ZIP%.
echo Copy everything in knots-app\dist (or unzip the zip) into the folder on your web site.
pause
exit /b 0

:fail
echo.
echo The build stopped because of an error (see above).
pause
exit /b 1

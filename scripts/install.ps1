# hush-media installer for Windows (PowerShell)
# Builds the app from source and installs it per-user, with a Start Menu shortcut.
param([switch]$SkipBuild)

$ErrorActionPreference = "Stop"
Write-Host "== hush-media installer ==" -ForegroundColor Cyan

function Test-Command($name) { [bool](Get-Command $name -ErrorAction SilentlyContinue) }

if (-not (Test-Command "cargo")) {
  throw "Rust غير مثبّت. ثبّت من https://rustup.rs ثم أعد التشغيل."
}
if (-not (Test-Command "git")) { Write-Warning "git غير موجود — سيتم تخطي التحقق من التحديثات." }

# WebView2 is required by the Windows webview backend.
$wvPath = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-BEDE-8C55C6A5E3B3}"
$wvLocal = "HKCU:\SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-BEDE-8C55C6A5E3B3}"
if (-not (Test-Path $wvPath) -and -not (Test-Path $wvLocal)) {
  Write-Host "جارٍ تثبيت WebView2 Runtime..."
  $bootstrapper = Join-Path $env:TEMP "MicrosoftEdgeWebView2RuntimeInstaller.exe"
  Invoke-WebRequest -Uri "https://go.microsoft.com/fwlink/p/?LinkId=2124703" -OutFile $bootstrapper -UseBasicParsing
  Start-Process -FilePath $bootstrapper -ArgumentList "/silent", "/install" -Wait
}

if (-not $SkipBuild) {
  if (-not (Test-Command "cargo-tauri")) {
    Write-Host "جارٍ تثبيت Tauri CLI..."
    cargo install tauri-cli --version "^2" --locked
  }
  Write-Host "جارٍ بناء التطبيق (قد يستغرق عدة دقائق)..."
  cargo tauri build
}

$exe = Get-ChildItem -Path (Join-Path (Get-Location) "target\release") -Filter "hush-media.exe" -Recurse |
  Select-Object -First 1
if (-not $exe) { throw "لم يتم العثور على hush-media.exe — تأكد من نجاح البناء." }

$installDir = Join-Path $env:LOCALAPPDATA "hush-media"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item -Path $exe.FullName -Destination (Join-Path $installDir "hush-media.exe") -Force

$shell = New-Object -ComObject WScript.Shell
$menuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
New-Item -ItemType Directory -Force -Path $menuDir | Out-Null
$sc = $shell.CreateShortcut((Join-Path $menuDir "hush-media.lnk"))
$sc.TargetPath = Join-Path $installDir "hush-media.exe"
$sc.WorkingDirectory = $installDir
$sc.IconLocation = Join-Path $installDir "hush-media.exe"
$sc.Description = "Lightweight social-only browser"
$sc.Save()

$desktop = [Environment]::GetFolderPath("Desktop")
if ($desktop -and (Test-Path $desktop)) {
  $ds = $shell.CreateShortcut((Join-Path $desktop "hush-media.lnk"))
  $ds.TargetPath = Join-Path $installDir "hush-media.exe"
  $ds.IconLocation = Join-Path $installDir "hush-media.exe"
  $ds.Save()
}

Write-Host "تم التثبيت في: $installDir" -ForegroundColor Green
Write-Host "يمكنك تشغيل hush-media من قائمة ابدأ." -ForegroundColor Green

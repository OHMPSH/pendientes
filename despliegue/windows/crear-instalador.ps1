# Genera el instalador de Pendientes (app + motor) para Windows.
# Resultado: target\release\bundle\nsis\Pendientes_<versión>_x64-setup.exe
#
# Uso:  powershell -ExecutionPolicy Bypass -File despliegue\windows\crear-instalador.ps1

$ErrorActionPreference = "Stop"
$raiz = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$copia = Join-Path $raiz "app\src-tauri\instalador\bin"

Push-Location $raiz
try {
    cargo build --release -p motor
    if ($LASTEXITCODE -ne 0) { throw "No se pudo compilar el motor." }

    # Tauri pide el nombre con la plataforma; al instalar queda como motor.exe junto a la app.
    New-Item -ItemType Directory -Force $copia | Out-Null
    Copy-Item "target\release\motor.exe" (Join-Path $copia "motor-x86_64-pc-windows-msvc.exe") -Force

    Set-Location app
    npx tauri build --config src-tauri/tauri.instalador.conf.json
    if ($LASTEXITCODE -ne 0) { throw "No se pudo generar el instalador." }
} finally {
    Pop-Location
}
& (Join-Path $PSScriptRoot "limpiar-compilaciones.ps1")
Get-ChildItem (Join-Path $raiz "target\release\bundle\nsis\*-setup.exe") | Select-Object FullName, Length, LastWriteTime

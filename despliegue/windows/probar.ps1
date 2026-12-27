# Abre Pendientes en modo de prueba, sin instalar: usa una copia de tus datos y de tu Excel,
# no manda avisos al celular y se actualiza sola al cambiar el código.
#
# Uso:  powershell -ExecutionPolicy Bypass -File despliegue\windows\probar.ps1 [-Nuevos]
#       -Nuevos vuelve a copiar tus datos actuales.
param([switch]$Nuevos)

$ErrorActionPreference = "Stop"
$raiz = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$prueba = Join-Path $raiz "target\prueba"
$config = Join-Path $env:APPDATA "Pendientes"
$datos = Join-Path $env:LOCALAPPDATA "Pendientes"

if ($Nuevos -or -not (Test-Path (Join-Path $prueba "config.toml"))) {
    New-Item -ItemType Directory -Force $prueba | Out-Null
    Remove-Item (Join-Path $prueba "pendientes.db*") -Force
    Copy-Item (Join-Path $datos "pendientes.db*") $prueba -Exclude "*respaldo*"
    Copy-Item (Join-Path $config "reglas.toml") $prueba -Force

    # Sin rutas propias, y con el Excel copiado.
    $texto = [IO.File]::ReadAllText((Join-Path $config "config.toml"))
    $excel = [regex]::Match($texto, "(?m)^\s*ruta\s*=\s*['""]([^'""]+)['""]").Groups[1].Value
    if (-not $excel) { throw "No encontré la ruta del Excel en config.toml." }
    $copia = Join-Path $prueba "Vacantes.xlsx"
    Copy-Item $excel $copia -Force
    $texto = [regex]::Replace($texto, "(?m)^\s*ruta\s*=.*$", "ruta = '$copia'")
    $texto = [regex]::Replace($texto, "(?m)^\s*(base_datos|reglas|respaldos\s*=\s*['""]).*$", "")
    [IO.File]::WriteAllText((Join-Path $prueba "config.toml"), $texto)
}

$env:PENDIENTES_PRUEBA = $prueba
Push-Location $raiz
try {
    # «Revisar ahora» usa el motor que está junto a la app.
    cargo build -p motor
    if ($LASTEXITCODE -ne 0) { throw "No se pudo compilar el motor." }
    Set-Location app
    npx tauri dev --config src-tauri/tauri.prueba.conf.json
} finally {
    Pop-Location
}
& (Join-Path $PSScriptRoot "limpiar-compilaciones.ps1")

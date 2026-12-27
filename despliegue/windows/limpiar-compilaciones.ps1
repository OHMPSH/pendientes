# Borra las compilaciones de prueba de Pendientes que llevan más de 24 horas sin cambiar.
# Solo toca target\debug, y solo lo que cargo vuelve a crear si hace falta.
# Uso: limpiar-compilaciones.ps1 [-Horas 24] [-Simular]
param(
    [ValidateRange(1, 720)][int]$Horas = 24,
    [switch]$Simular
)
$ErrorActionPreference = "Stop"
$raiz = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$debug = Join-Path $raiz "target\debug"

if (Get-Process cargo, rustc, zig, cargo-zigbuild -ErrorAction SilentlyContinue) {
    Write-Host "Hay una compilación en marcha: no se limpia."
    return
}

$limite = (Get-Date).AddHours(-$Horas)
$bytes = 0
$cuantas = 0
foreach ($sub in "build\pendientes-core", "build\motor", "build\pendientes-app", "incremental") {
    $base = Join-Path $debug $sub
    if (-not (Test-Path -LiteralPath $base)) { continue }
    foreach ($carpeta in Get-ChildItem -LiteralPath $base -Directory -Force) {
        # Nunca seguir enlaces a otras carpetas.
        if ($carpeta.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }
        $archivos = @(Get-ChildItem -LiteralPath $carpeta.FullName -Recurse -File -Force)
        if (@($archivos | Where-Object { $_.LastWriteTime -ge $limite }).Count -gt 0) { continue }
        if ($archivos.Count -eq 0 -and $carpeta.LastWriteTime -ge $limite) { continue }
        $bytes += ($archivos | Measure-Object Length -Sum).Sum
        $cuantas++
        if (-not $Simular) {
            # Un archivo en uso no debe detener el instalador: se intenta en la próxima.
            Remove-Item -LiteralPath $carpeta.FullName -Recurse -Force -Confirm:$false -ErrorAction Continue
        }
    }
}
$verbo = if ($Simular) { "Se borrarían" } else { "Borradas" }
Write-Host ("{0} {1} compilaciones viejas ({2:N1} GB)." -f $verbo, $cuantas, ($bytes / 1GB))

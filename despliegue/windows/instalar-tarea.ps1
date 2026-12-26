# Registra la tarea "Pendientes - revisar correo" en el Programador de tareas de Windows.
# Corre `motor run` cada media hora de 7:05 a 23:05 y un minuto después de iniciar sesión.
# No requiere administrador: la tarea es del usuario actual y solo corre con la sesión abierta
# (así las notificaciones aparecen en tu escritorio).
#
# Uso:  powershell -ExecutionPolicy Bypass -File despliegue\windows\instalar-tarea.ps1
#       (opcional) -Motor "C:\ruta\motor.exe"   -Quitar para eliminar la tarea

param(
    [string]$Motor = (Join-Path $PSScriptRoot "..\..\target\release\motor.exe"),
    [switch]$Quitar
)

$nombre = "Pendientes - revisar correo"

if ($Quitar) {
    Unregister-ScheduledTask -TaskName $nombre -Confirm:$false
    Write-Host "Tarea eliminada."
    return
}

$Motor = (Resolve-Path $Motor).Path
$accion = New-ScheduledTaskAction -Execute $Motor -Argument "run"

# Diario a las 7:05, repitiendo cada media hora durante 16 horas (última a las 23:05): cinco
# minutos después que la Raspberry, para encontrar ya lo nuevo.
$diario = New-ScheduledTaskTrigger -Daily -At "07:05"
$repeticion = New-ScheduledTaskTrigger -Once -At "07:05" `
    -RepetitionInterval (New-TimeSpan -Minutes 30) -RepetitionDuration (New-TimeSpan -Hours 16)
$diario.Repetition = $repeticion.Repetition

$alIniciar = New-ScheduledTaskTrigger -AtLogOn -User "$env:USERDOMAIN\$env:USERNAME"
$alIniciar.Delay = "PT1M"

$ajustes = New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew `
    -ExecutionTimeLimit (New-TimeSpan -Minutes 10)

Register-ScheduledTask -TaskName $nombre -Action $accion -Trigger $diario, $alIniciar `
    -Settings $ajustes -Description "Revisa Gmail y actualiza el Excel de postulaciones (Pendientes)." -Force | Out-Null

Write-Host "Tarea registrada: $nombre -> $Motor run"

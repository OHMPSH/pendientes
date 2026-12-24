; Carpeta del programa.
; Tauri propone %LOCALAPPDATA%\Pendientes, que es donde el motor guarda la base, el Excel
; y los respaldos. El programa va aparte, en %LOCALAPPDATA%\Programs\Pendientes.
; Si eliges otra carpeta en el instalador, se respeta.

!macro SEPARAR_DE_LOS_DATOS
  ${If} $INSTDIR == "$LOCALAPPDATA\Pendientes"
    StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Pendientes"
  ${EndIf}
!macroend

; Antes de mostrar la primera página, para que se vea la carpeta correcta.
!define MUI_CUSTOMFUNCTION_GUIINIT SepararDeLosDatos
Function SepararDeLosDatos
  !insertmacro SEPARAR_DE_LOS_DATOS
FunctionEnd

; Otra vez al copiar: cubre la instalación silenciosa y a quien elija la carpeta de datos.
!macro NSIS_HOOK_PREINSTALL
  !insertmacro SEPARAR_DE_LOS_DATOS
  SetOutPath $INSTDIR
!macroend

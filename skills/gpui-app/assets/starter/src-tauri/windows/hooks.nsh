; An update starts while the app is still quitting, and Tauri's installer trips over
; that in two ways. When the app ends just as it is told to close, that counts as a
; failure and the installer gives up. And Windows holds the program file for a moment
; after the app has ended, which stops it with "Error opening file for writing".
; So the old program is removed here first, which works once the app is really gone.

; Tries to remove the program, ten times a second.
!macro RemoveProgram tries
  ${For} $R0 1 ${tries}
    Delete "$INSTDIR\${MAINBINARYNAME}.exe"
    ${IfNot} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ${ExitFor}
    ${EndIf}
    Sleep 100
  ${Next}
  ClearErrors
!macroend

!macro FreeProgram
  ; An app that updates itself is given time to quit. Otherwise somebody runs the
  ; installer by hand, and is asked soon whether the app may be closed.
  ${If} $UpdateMode = 1
    !insertmacro RemoveProgram 100
  ${Else}
    !insertmacro RemoveProgram 5
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    !insertmacro RemoveProgram 100
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro FreeProgram
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro FreeProgram
!macroend

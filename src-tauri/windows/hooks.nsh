; ! An install over an older version may first run that version's uninstaller, which takes away the
; start with the system: read when the installer opens, written back if it is gone once the new
; version is there. An uninstall alone still removes it. The entry of another file (a portable copy)
; comes back as it was.
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define MUI_CUSTOMFUNCTION_GUIINIT ReadStartEntry
Var StartEntry ; the command of another file, or INSTALLED for the version that is there

; ! The template's "Delete the application data" removes `<bundle id>` folders only;
; the app keeps its data in the folders `src-tauri/src/env.rs` names: the release
; one and a dev build's.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\kick-miner"
    RmDir /r "$APPDATA\kick-miner-dev"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ReadRegStr $R9 HKCU "${RUN_KEY}" "${PRODUCTNAME}"

  ${If} $R9 == ""
  ${AndIf} $StartEntry != ""
    ${If} $StartEntry == "INSTALLED"
      StrCpy $StartEntry '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${EndIf}

    WriteRegStr HKCU "${RUN_KEY}" "${PRODUCTNAME}" $StartEntry
  ${EndIf}
!macroend

; ! At the script's own level, its variables known. An update that failed starts again the version
; that is there: nothing else would, and the accounts would stay stopped.
!macro NSIS_HOOK_PREFINISHPAGE
  ; $INSTDIR still is the folder of the version that is there: the person may pick another one next.
  Function ReadStartEntry
    ReadRegStr $StartEntry HKCU "${RUN_KEY}" "${PRODUCTNAME}"

    ${If} $StartEntry == '"$INSTDIR\${MAINBINARYNAME}.exe"'
    ${OrIf} $StartEntry == "$INSTDIR\${MAINBINARYNAME}.exe "
      StrCpy $StartEntry "INSTALLED"
    ${EndIf}
  FunctionEnd

  Function .onInstFailed
    ${If} $UpdateMode = 1
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
    ${EndIf}
  FunctionEnd
!macroend

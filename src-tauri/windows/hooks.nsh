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

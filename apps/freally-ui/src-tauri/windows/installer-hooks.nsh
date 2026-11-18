; Freally File Manager — NSIS installer hooks.
;
; After an install, write the Explorer entries ("Copy / Move / Hash /
; Paste with Freally File Manager", the right-drag menu) for the user, as
; Settings says, so they work before the app is first opened. Before an
; uninstall, remove them, so Explorer is never left pointing at a folder
; that is gone. Both run as the installing user (the entries are
; per-user, under HKCU).
;
; Explorer keeps freally_shellext.dll loaded while it runs, so it can be
; neither overwritten (an update) nor deleted (an uninstall) in place.
; Windows lets a loaded file be renamed: the old one is moved aside and
; removed at the next restart.

!macro FREALLY_MOVE_SHELLEXT_ASIDE
  IfFileExists "$INSTDIR\freally_shellext.dll" 0 +4
    Delete "$INSTDIR\freally_shellext.dll.old"
    Rename "$INSTDIR\freally_shellext.dll" "$INSTDIR\freally_shellext.dll.old"
    Delete /REBOOTOK "$INSTDIR\freally_shellext.dll.old"
!macroend

; Roadmap 17.5s: the program was freally-ui.exe until 1.1.0, the name
; Freally Sourcerer also ships (an installer ends a running app by its
; program's name, so each app's install closed the other's windows). An
; update from 1.0.x stops the old program, and its windowless copy handler,
; only where they run from this install folder (by path, never by name:
; Sourcerer's own is left alone), and removes it. The app's first start then
; points the copy handler's AppPath and its Run entry at the new program
; (`explorer_hook::write_engine`, also run by --register-shell below).
!macro FREALLY_REMOVE_OLD_PROGRAM
  IfFileExists "$INSTDIR\freally-ui.exe" 0 freally_no_old_program
    nsExec::Exec `powershell -NoProfile -NonInteractive -WindowStyle Hidden -Command "Get-Process -Name freally-ui -ErrorAction SilentlyContinue | Where-Object { $$_.Path -eq '$INSTDIR\freally-ui.exe' } | Stop-Process -Force"`
    Pop $0
    Sleep 500
    Delete "$INSTDIR\freally-ui.exe"
    Delete /REBOOTOK "$INSTDIR\freally-ui.exe"
  freally_no_old_program:
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro FREALLY_MOVE_SHELLEXT_ASIDE
  !insertmacro FREALLY_REMOVE_OLD_PROGRAM
!macroend

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\freally-file-manager.exe" --register-shell'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\freally-file-manager.exe" --unregister-shell'
  Pop $0
  !insertmacro FREALLY_MOVE_SHELLEXT_ASIDE
!macroend

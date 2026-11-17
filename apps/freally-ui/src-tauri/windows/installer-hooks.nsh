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

!macro NSIS_HOOK_PREINSTALL
  !insertmacro FREALLY_MOVE_SHELLEXT_ASIDE
!macroend

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\freally-ui.exe" --register-shell'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\freally-ui.exe" --unregister-shell'
  Pop $0
  !insertmacro FREALLY_MOVE_SHELLEXT_ASIDE
!macroend

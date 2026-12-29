; HyprlandCypher standalone uninstaller
; Build: makensis /DVERSION=0.1.0 /DOUTFILE=<abs path>\Uninstall.exe installer\nsis\Uninstall.nsi
; Registered in Apps & features through HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\HyprlandCypher

Unicode true

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "StrFunc.nsh"

${StrStr}

!ifndef VERSION
  !define VERSION "0.1.0"
!endif

!ifndef OUTFILE
  !define OUTFILE "..\..\dist\Uninstall.exe"
!endif

!define APP_NAME "HyprlandCypher"
!define APP_PUBLISHER "CypherDev121"
!define APP_URL "https://github.com/CypherDev121/HyprlandCypher"
!define UNINST_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HyprlandCypher"
!define RUN_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APP_NAME} Uninstall"
Caption "${APP_NAME} ${VERSION} Uninstall"
OutFile "${OUTFILE}"
BrandingText "${APP_NAME} ${VERSION}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show

!define MUI_WELCOMEPAGE_TITLE "Uninstall ${APP_NAME}"
!define MUI_WELCOMEPAGE_TEXT "This wizard will remove ${APP_NAME} ${VERSION} from your computer.$\r$\n$\r$\nThe uninstaller stops ${APP_NAME}, restores the default Windows desktop (explorer.exe), removes shortcuts, autostart and PATH entries, and deletes the program files.$\r$\n$\r$\nYou can choose to keep your configuration and themes in %APPDATA%\${APP_NAME}.$\r$\n$\r$\nClick Next to continue."
!define MUI_PAGE_HEADER_TEXT "Uninstalling ${APP_NAME}"
!define MUI_PAGE_HEADER_SUBTEXT "Please wait while ${APP_NAME} is removed from your computer."
!define MUI_INSTFILESPAGE_FINISHHEADER_TEXT "${APP_NAME} was removed"
!define MUI_INSTFILESPAGE_FINISHHEADER_SUBTEXT "The uninstall is complete."
!define MUI_INSTFILESPAGE_ABORTHEADER_TEXT "Uninstall aborted"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "FileDescription" "${APP_NAME} Uninstaller"
VIAddVersionKey /LANG=1033 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "MIT License - Copyright (c) 2026 ${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"

InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "Software\${APP_NAME}" "InstallDir"

; Broadcast WM_SETTINGCHANGE so Explorer and new shells pick up the PATH change.
!macro BroadcastEnvChange
  System::Call 'user32::SendMessageTimeoutW(i 0xffff, i 0x001A, i 0, w "Environment", i 0x2, i 3000, *i .r0)'
!macroend

Function .onInit
  SetShellVarContext current
FunctionEnd

; NOTE: never name this section "Uninstall": NSIS reserves that name for
; WriteUninstaller-generated uninstallers.
Section "Remove ${APP_NAME}"
  ; ------------------------------------------------------------------
  ; 0. Optional self-relaunch from %TEMP% so the install folder can be
  ;    fully deleted. The installer passes /NO_RELAUNCH and waits instead.
  ; ------------------------------------------------------------------
  ${GetParameters} $R8
  ${StrStr} $R9 $R8 "/NO_RELAUNCH"
  StrCmp $R9 "" 0 no_relaunch
    StrCmp $EXEPATH "$INSTDIR\Uninstall.exe" 0 no_relaunch
      Delete "$TEMP\HyprlandCypher-Uninstall.exe"
      CopyFiles /SILENT "$EXEPATH" "$TEMP"
      Rename "$TEMP\Uninstall.exe" "$TEMP\HyprlandCypher-Uninstall.exe"
      IfSilent 0 relaunch_gui
        Exec '"$TEMP\HyprlandCypher-Uninstall.exe" /S'
        Quit
      relaunch_gui:
        Exec '"$TEMP\HyprlandCypher-Uninstall.exe"'
        Quit
  no_relaunch:

  ; ------------------------------------------------------------------
  ; 1. Stop the daemon.
  ; ------------------------------------------------------------------
  DetailPrint "Stopping ${APP_NAME}..."
  nsExec::ExecToLog 'taskkill /F /IM HyprlandCypher.exe'
  Pop $0

  ; ------------------------------------------------------------------
  ; 2. Make sure the default Windows desktop (explorer.exe) is running.
  ; ------------------------------------------------------------------
  DetailPrint "Checking the default Windows desktop..."
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq explorer.exe" /NH'
  Pop $0
  Pop $1
  ${StrStr} $R2 $1 "explorer.exe"
  StrCmp $R2 "" explorer_missing explorer_ok
  explorer_missing:
    DetailPrint "Starting explorer.exe..."
    nsExec::ExecToLog 'cmd /c start "" explorer.exe'
    Sleep 1000
  explorer_ok:

  ; ------------------------------------------------------------------
  ; 3. Ask whether to keep the user configuration (silent mode keeps it).
  ; ------------------------------------------------------------------
  IfSilent keep_config
  MessageBox MB_YESNO|MB_ICONQUESTION "Keep your ${APP_NAME} configuration and themes in %APPDATA%\${APP_NAME}?$\r$\n$\r$\nYes = keep your settings.$\r$\nNo = delete your settings." IDYES keep_config
    DetailPrint "Removing user configuration..."
    RMDir /r "$APPDATA\${APP_NAME}"
  keep_config:

  ; ------------------------------------------------------------------
  ; 4. Shortcuts and registry entries.
  ; ------------------------------------------------------------------
  DetailPrint "Removing shortcuts..."
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  DetailPrint "Removing registry entries..."
  DeleteRegValue HKCU "${RUN_REG_KEY}" "${APP_NAME}"
  DeleteRegKey HKCU "${UNINST_REG_KEY}"
  DeleteRegKey HKCU "Software\${APP_NAME}"

  ; ------------------------------------------------------------------
  ; 5. Remove $INSTDIR from the user PATH (HKCU\Environment\Path).
  ; ------------------------------------------------------------------
  ReadRegStr $2 HKCU "Environment" "Path"
  StrCmp $2 "" path_done
  StrCpy $8 ""            ; rebuilt PATH
  StrCpy $2 "$2;"
  path_loop:
    StrCmp $2 "" path_store
    StrCpy $0 $2 1
    StrCmp $0 ";" 0 path_token
      StrCpy $2 $2 "" 1
      Goto path_loop
    path_token:
    ${StrStr} $1 $2 ";"
    StrCmp $1 "" path_store
    StrLen $4 $2
    StrLen $5 $1
    IntOp $6 $4 - $5      ; length of the current token
    StrCpy $3 $2 $6
    StrCpy $2 $2 "" $5    ; advance past the ';'
    StrCmp $3 "" path_loop
    StrCmp $3 "$INSTDIR" 0 path_keep
      Goto path_loop
    path_keep:
    StrCmp $8 "" 0 path_append
      StrCpy $8 "$3"
      Goto path_loop
    path_append:
      StrCpy $8 "$8;$3"
      Goto path_loop
  path_store:
    StrCmp $8 "" 0 path_write
      DetailPrint "Removing ${APP_NAME} from the user PATH..."
      DeleteRegValue HKCU "Environment" "Path"
      Goto path_broadcast
    path_write:
      DetailPrint "Updating the user PATH..."
      WriteRegExpandStr HKCU "Environment" "Path" "$8"
    path_broadcast:
      !insertmacro BroadcastEnvChange
  path_done:

  ; ------------------------------------------------------------------
  ; 6. Remove program files.
  ; ------------------------------------------------------------------
  DetailPrint "Removing program files..."
  RMDir /r "$INSTDIR"
  ; If the exe is still locked (in-place mode), schedule removal on reboot.
  Delete /REBOOTOK "$INSTDIR\Uninstall.exe"
  RMDir /REBOOTOK "$INSTDIR"

  DetailPrint "${APP_NAME} was removed."
SectionEnd

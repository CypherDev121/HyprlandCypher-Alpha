; HyprlandCypher Windows installer
; Build: makensis /DVERSION=0.1.0 /DSOURCE_DIR=<abs staging dir> /DOUTFILE=<abs path>\HyprlandCypher-Setup.exe installer\nsis\HyprlandCypher.nsi
; Per-user install (no administrator prompt). English UI.

Unicode true

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "HyprPath.nsh"

!ifndef VERSION
  !define VERSION "0.1.0"
!endif

!ifndef SOURCE_DIR
  !define SOURCE_DIR "..\..\dist\staging"
!endif

!ifndef OUTFILE
  !define OUTFILE "..\..\dist\HyprlandCypher-Setup.exe"
!endif

!if /FileExists "${SOURCE_DIR}\HyprlandCypher.exe"
!else
  !error "SOURCE_DIR does not contain HyprlandCypher.exe (${SOURCE_DIR}). Build the Rust core first."
!endif

!if /FileExists "${SOURCE_DIR}\Uninstall.exe"
!else
  !error "SOURCE_DIR does not contain Uninstall.exe (${SOURCE_DIR}). Build Uninstall.nsi first."
!endif

!define APP_NAME "HyprlandCypher"
!define APP_EXE "HyprlandCypher.exe"
!define APP_PUBLISHER "CypherDev121"
!define APP_URL "https://github.com/CypherDev121/HyprlandCypher"
!define UNINST_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HyprlandCypher"
!define RUN_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

Name "${APP_NAME}"
Caption "${APP_NAME} ${VERSION} Setup"
OutFile "${OUTFILE}"
BrandingText "${APP_NAME} ${VERSION}"
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "Software\${APP_NAME}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "FileDescription" "${APP_NAME} Setup"
VIAddVersionKey /LANG=1033 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "MIT License - Copyright (c) 2026 ${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"

!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Welcome to the ${APP_NAME} ${VERSION} Setup"
!define MUI_WELCOMEPAGE_TEXT "${APP_NAME} is a fully customizable Hyprland-style desktop environment for Windows: dynamic tiling, glassmorphism UI, modular widgets, 70+ languages.$\r$\n$\r$\nThis wizard installs ${APP_NAME} for the current user only. No administrator rights are needed.$\r$\n$\r$\nClick Next to continue."
!define MUI_DIRECTORYPAGE_TEXT_TOP "Choose the folder where ${APP_NAME} is installed. Click Install to start the installation."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!define MUI_FINISHPAGE_LINK "Project page on GitHub"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

; Broadcast WM_SETTINGCHANGE so Explorer and new shells pick up the PATH change.
!macro BroadcastEnvChange
  System::Call 'user32::SendMessageTimeoutW(i 0xffff, i 0x001A, i 0, w "Environment", i 0x2, i 3000, *i .r0)'
!macroend

Function .onInit
  SetShellVarContext current
FunctionEnd

; ====================================================================
; Required core files (hidden section, always installed).
; ====================================================================
Section "-Core"
  ; Remove a previous version silently and wait for it.
  IfFileExists "$INSTDIR\Uninstall.exe" 0 no_previous
    DetailPrint "Removing the previous version..."
    ExecWait '"$INSTDIR\Uninstall.exe" /S /NO_RELAUNCH _?=$INSTDIR'
  no_previous:

  SetOutPath "$INSTDIR"
  File /r "${SOURCE_DIR}\*.*"

  ; Copy the example configuration only if the user has none.
  IfFileExists "$APPDATA\${APP_NAME}\config.toml" config_exists
    CreateDirectory "$APPDATA\${APP_NAME}"
    CopyFiles /SILENT "$INSTDIR\config\hyprland.toml" "$APPDATA\${APP_NAME}"
    Rename "$APPDATA\${APP_NAME}\hyprland.toml" "$APPDATA\${APP_NAME}\config.toml"
  config_exists:

  ; Application registration.
  WriteRegStr HKCU "Software\${APP_NAME}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\${APP_NAME}" "Version" "${VERSION}"

  ; Programs and Features entry.
  WriteRegStr HKCU "${UNINST_REG_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINST_REG_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_REG_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINST_REG_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${UNINST_REG_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST_REG_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegStr HKCU "${UNINST_REG_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_REG_KEY}" "HelpLink" "${APP_URL}"
  WriteRegStr HKCU "${UNINST_REG_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegDWORD HKCU "${UNINST_REG_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_REG_KEY}" "NoRepair" 1

  ; Estimated installed size in KB (core binary, UI, themes and locales).
  WriteRegDWORD HKCU "${UNINST_REG_KEY}" "EstimatedSize" 12288
SectionEnd

; ====================================================================
; Optional components.
; ====================================================================
Section "Desktop shortcut" SecDesktop
  SetOutPath "$INSTDIR"
  CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
SectionEnd

Section "Start Menu shortcut" SecStartMenu
  SetOutPath "$INSTDIR"
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Start with Windows" SecAutostart
  WriteRegStr HKCU "${RUN_REG_KEY}" "${APP_NAME}" '"$INSTDIR\${APP_EXE}" daemon'
SectionEnd

Section "Add to PATH (CLI)" SecPath
  ReadRegStr $2 HKCU "Environment" "Path"

  ; Skip the update when $INSTDIR is already listed or when the existing value
  ; or the new value would reach ${HYPR_PATH_MAX} characters (NSIS strings stop at
  ; 1024 chars): never truncate an existing user PATH.
  !insertmacro HyprPathHasEntry "$2" $3
  StrCmp $3 "1" path_found
  StrCmp $2 "" path_write_empty
  StrLen $4 $2
  StrLen $5 $INSTDIR
  IntOp $4 $4 + $5
  IntOp $4 $4 + 1
  IntCmp $4 ${HYPR_PATH_MAX} path_append path_append path_too_long
  path_append:
    WriteRegExpandStr HKCU "Environment" "Path" "$2;$INSTDIR"
    Goto path_written
  path_write_empty:
    WriteRegExpandStr HKCU "Environment" "Path" "$INSTDIR"
  path_written:
    !insertmacro BroadcastEnvChange
    Goto path_found
  path_too_long:
    DetailPrint "User PATH is too long to edit safely; skipped."
  path_found:
SectionEnd

; ====================================================================
; Component descriptions.
; ====================================================================
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "Create a ${APP_NAME} shortcut on the desktop."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecStartMenu} "Create ${APP_NAME} and Uninstall shortcuts in the Start Menu."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecAutostart} "Start ${APP_NAME} automatically when you sign in to Windows."
  !insertmacro MUI_DESCRIPTION_TEXT ${SecPath} "Add the ${APP_NAME} folder to your user PATH so the hyprlandcypher command works in any terminal."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

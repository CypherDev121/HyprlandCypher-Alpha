# HyprlandCypher NSIS installer

Two NSIS 3 scripts, English UI, per-user install (no administrator rights), plus the shared `HyprPath.nsh` PATH helpers:

| Script | Output | Purpose |
| --- | --- | --- |
| `Uninstall.nsi` | `dist/Uninstall.exe` | Standalone uninstaller. Stops `HyprlandCypher.exe`, restores `explorer.exe`, removes shortcuts, autostart, PATH entry and registry keys, and asks whether to keep `%APPDATA%\HyprlandCypher`. |
| `HyprlandCypher.nsi` | `dist/HyprlandCypher-Setup.exe` | Installer. Copies the staging folder to `%LOCALAPPDATA%\Programs\HyprlandCypher`, registers the app in Apps & features, and offers Desktop shortcut, Start Menu shortcut, Start with Windows and PATH components. |

## Staging folder

`HyprlandCypher.nsi` expects `/DSOURCE_DIR` to contain:

```
HyprlandCypher.exe
Uninstall.exe
ui/index.html
ui/assets/...
themes/*.json
locales/*.json
config/hyprland.toml
LICENSE.txt
```

## Build commands

Install NSIS first (`choco install nsis` or `winget install NSIS.NSIS`). Then:

```bat
makensis /DVERSION=0.1.0 /DOUTFILE=%CD%\dist\Uninstall.exe installer\nsis\Uninstall.nsi
makensis /DVERSION=0.1.0 /DSOURCE_DIR=%CD%\dist\staging /DOUTFILE=%CD%\dist\HyprlandCypher-Setup.exe installer\nsis\HyprlandCypher.nsi
```

Or use the helper script from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1 -Version 0.1.0 -SourceDir dist\staging -DistDir dist
```

`build-installer.ps1` builds `Uninstall.exe` first, copies it into the staging folder, then builds `HyprlandCypher-Setup.exe`.

## Uninstall behaviour

- Installer calls the previous `Uninstall.exe /S /NO_RELAUNCH _?=$INSTDIR` before copying files.
- Uninstaller called by the user from Explorer re-launches itself from `%TEMP%` so the install folder can be deleted completely.
- Silent uninstall (`/S`) keeps the configuration in `%APPDATA%\HyprlandCypher` (no prompt in silent mode).
- Uninstaller entry: `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\HyprlandCypher`.
- Autostart entry: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `HyprlandCypher`.
- PATH entry: `HKCU\Environment` value `Path`; a `WM_SETTINGCHANGE` broadcast is sent after every change.
- PATH edits use `HyprPath.nsh`: only the exact install folder token is added or removed
  (an optional trailing backslash is accepted), other entries are kept in order, the
  value is deleted when no entry is left, and a PATH that does not list the app is never
  rewritten. PATH values at or above `HYPR_PATH_MAX` (1000 characters), or that would
  reach it after adding the install folder, are left untouched instead of being truncated.

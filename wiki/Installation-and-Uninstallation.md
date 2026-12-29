# Installation and Uninstallation

## Requirements

- Windows 10 or Windows 11, 64-bit (x64).
- Microsoft Edge (WebView2 runtime) to show the desktop UI. It is installed by default on
  Windows 10 and 11.
- About 60 MB of disk space.
- No administrator rights are needed. HyprlandCypher installs for the current user only.

## Install with the installer

1. Download these files from the [latest release](https://github.com/CypherDev121/HyprlandCypher/releases/latest):
   - `HyprlandCypher-Setup.exe`
   - `SHA256SUMS.txt` (optional, for verification)
2. (Optional) Verify the download. See [VirusTotal Verification](VirusTotal-Verification).
3. Run `HyprlandCypher-Setup.exe`.
4. Choose the folder. The default is `%LOCALAPPDATA%\Programs\HyprlandCypher`.
5. Select the options you want on the options page:

   | Option | Default | Effect |
   | --- | --- | --- |
   | Desktop shortcut | On | Creates a shortcut on the desktop. |
   | Start Menu shortcut | On | Adds HyprlandCypher to the Start Menu. |
   | Start with Windows | Off | Adds a value to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. |
   | Add to PATH | On | Adds the install folder to the user `PATH` so `HyprlandCypher` works in a terminal. |

6. Click **Install**, then **Finish** to start HyprlandCypher.

What the installer copies:

```
%LOCALAPPDATA%\Programs\HyprlandCypher\
  HyprlandCypher.exe        daemon and CLI
  Uninstall.exe             uninstaller
  ui\                       built Svelte interface
  themes\                   theme presets (JSON)
  locales\                  language files (JSON)
  config\hyprland.toml      example configuration
```

On first run, the daemon writes a default configuration to
`%APPDATA%\HyprlandCypher\config.toml` if the file does not exist. Your configuration is
never stored in the install folder, so updates and uninstalls do not touch it unexpectedly.

## Silent install

The installer is a standard NSIS installer:

```powershell
HyprlandCypher-Setup.exe /S
```

You can also choose the folder:

```powershell
HyprlandCypher-Setup.exe /S /D=C:\Tools\HyprlandCypher
```

`/D` must be the last argument and must not contain quotes.

## Start, stop, and first run

- Start from the Start Menu, the desktop shortcut, or a terminal: `HyprlandCypher`.
- The daemon starts on `127.0.0.1:47820`, serves the UI, and opens it in an Edge app
  window (`HyprlandCypher.exe open` opens it again later).
- Stop it with `HyprlandCypher.exe stop` or from the system tray / task manager.
- The Windows taskbar and desktop stay active. HyprlandCypher does not replace
  `explorer.exe`.

## Uninstall

Use one of these methods:

1. **Settings > Apps > Installed apps > HyprlandCypher > Uninstall**.
2. **Control Panel > Programs and Features > HyprlandCypher > Uninstall**.
3. Run `Uninstall.exe` from the install folder.
4. Silent uninstall from a terminal:

   ```powershell
   "%LOCALAPPDATA%\Programs\HyprlandCypher\Uninstall.exe" /S
   ```

The uninstaller:

- Stops `HyprlandCypher.exe` if it is running.
- Starts `explorer.exe` if it is not running, so the default Windows desktop is restored.
- Removes the Start Menu shortcut, the desktop shortcut, the autostart value, and the
  install folder.
- Removes the install folder from the user `PATH` and broadcasts the change.
- Removes the uninstall registry key
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\HyprlandCypher` and
  `HKCU\Software\HyprlandCypher`.
- Asks whether to keep or delete your configuration in `%APPDATA%\HyprlandCypher`.
  In silent mode (`/S`) the configuration is kept.

## Build from source

You need: Rust (stable, with the MSVC or GNU toolchain), Bun, and NSIS 3 (for the
installer).

```bash
# 1. Install frontend dependencies and build the UI
bun install
bun run --cwd ui-svelte build

# 2. Run the checks
bun test
bun run validate:locales
bun run audit:xss

# 3. Build the Rust daemon and CLI
cargo build --release --manifest-path core-rs/Cargo.toml

# 4. Put files together (staging folder)
mkdir -p dist/staging/ui
cp core-rs/target/release/HyprlandCypher.exe dist/staging/
cp -r ui-svelte/dist/* dist/staging/ui/
cp -r themes locales config dist/staging/

# 5. Build the uninstaller and the installer (NSIS)
makensis /DVERSION=0.1.0 /DOUTFILE=..\..\dist\Uninstall.exe installer/nsis/Uninstall.nsi
makensis /DVERSION=0.1.0 /DSOURCE_DIR=..\..\dist\staging /DOUTFILE=..\..\dist\HyprlandCypher-Setup.exe installer/nsis/HyprlandCypher.nsi
```

On Windows with MSYS2/MinGW you can also use `bash scripts/build-windows.sh` for the same
steps. The GitHub Actions workflow `.github/workflows/release.yml` runs this pipeline on a
tag.

## Troubleshooting

| Problem | Solution |
| --- | --- |
| `HyprlandCypher` is not found in a terminal | Open a new terminal after install, or add `%LOCALAPPDATA%\Programs\HyprlandCypher` to `PATH` yourself. |
| Port 47820 is in use | Start with `HyprlandCypher.exe daemon --port 47900` and set `[server] port = 47900` in the config. |
| The UI window is blank | Check that `ui\index.html` exists in the install folder and that the daemon is running (`HyprlandCypher.exe status`). |
| Config changes do nothing | Check for a TOML error with `HyprlandCypher.exe reload`; the daemon rejects invalid values and keeps the old config. |
| Tiling moves the wrong windows | Add the window name to `float_rules` or a `[[workspace_rules]]` entry. See [Hyprland Config](Hyprland-Config). |

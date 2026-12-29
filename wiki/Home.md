# HyprlandCypher Wiki

HyprlandCypher is a fully customizable **Hyprland-style desktop environment for Windows**.
It brings the look and feel of Hyprland on Arch Linux to Windows: a floating glassmorphism
top bar made of pills, dynamic tiling, lavender accents, and built-in widgets.

- Repository: <https://github.com/CypherDev121/HyprlandCypher>
- Version: 0.1.0
- License: MIT

## Features

- **Dynamic tiling** for Windows desktop windows with two layouts: `dwindle` and `master`.
- **Floating top bar** split into pills: metrics on the left, workspaces and dock in the
  center, quick controls on the right.
- **Glassmorphism UI** (Acrylic/Mica style blur, transparency, thin gradient borders) built
  with Svelte, TypeScript, and SCSS design tokens.
- **Widgets you can turn on or off one by one**: Fastfetch-style system info, a minimal
  clock, a Cava-style audio visualizer, a btop-style system monitor, and a Matrix rain view.
- **Launcher** with keyboard search (Wofi/Rofi style), notification center, and a visual
  settings panel.
- **70+ languages** with right-to-left support.
- **Theme presets**: Cyber Lavender (default), Obsidian Dark, Catppuccin Mocha, Tokyo Night,
  Nord, Gruvbox Dark, Rosé Pine, Dracula, One Dark, Kanagawa, Everforest, Solarized Dark.
- **Hot reload**: the daemon watches the TOML configuration and applies changes at once.
- **Clean cohabitation with `explorer.exe`**: the daemon does not replace the Windows shell
  and restores the default desktop when it stops or when you uninstall it.
- **Security first**: strict Content Security Policy, escaping of all dynamic text, a strict
  IPC command whitelist, loopback-only server.
- **Windows installer and uninstaller** (NSIS) and optional VirusTotal verification.

## Architecture in one minute

| Folder | Role |
| --- | --- |
| `core-rs/` | Rust daemon, window tiling, system metrics, audio level capture, config watcher, IPC server, CLI. Builds `HyprlandCypher.exe`. |
| `shared-ts/` | TypeScript types, IPC client, command whitelist, input sanitizers, schema validators, i18n tools, tests. |
| `ui-svelte/` | Svelte 5 interface: top bar, widgets, launcher, notifications, settings. |
| `styles-scss/` | SCSS tokens, glassmorphism mixins, animations, compiled CSS. |
| `locales/` | One JSON file per language. |
| `themes/` | Theme preset files (JSON). |
| `installer/nsis/` | NSIS scripts for `HyprlandCypher-Setup.exe` and `Uninstall.exe`. |
| `wiki/` | This wiki. |
| `.github/workflows/` | CI, Windows build, checksums, VirusTotal scan, GitHub Release. |

The Rust daemon listens on `127.0.0.1:47820` and serves the UI and the IPC API. The CLI
uses the same API. See [CLI Reference](CLI-Reference).

## Quick start

1. Download `HyprlandCypher-Setup.exe` from the
   [latest release](https://github.com/CypherDev121/HyprlandCypher/releases/latest).
2. Run the installer. Choose the shortcuts, autostart, and PATH options you want.
3. Start **HyprlandCypher** from the Start Menu. The daemon starts and opens the desktop UI.
4. Press `Alt+Space` to open the launcher, `Alt+Shift+L` to switch tiling layout, and
   `Alt+Shift+R` to reload the configuration.
5. Open the settings panel (gear icon, right pill) to change the theme, language, gaps, and
   widgets.

## Wiki pages

| Page | Content |
| --- | --- |
| [Installation and Uninstallation](Installation-and-Uninstallation) | Requirements, installer options, silent install, uninstall, build from source. |
| [Hyprland Config](Hyprland-Config) | Full TOML reference, hot reload, keybindings, tiling, window rules, scratchpads, widgets. |
| [Security and XSS](Security-and-XSS) | Threat model, CSP, escaping rules, IPC whitelist, audit tooling. |
| [VirusTotal Verification](VirusTotal-Verification) | Release scanning, `SHA256SUMS.txt`, local verification, `VT_API_KEY` setup. |
| [Translations (70+ Languages)](Translations-70-Languages) | Locale schema, adding a language, RTL, validation, language codes. |
| [CLI Reference](CLI-Reference) | Every command, option, example, exit code, and environment variable. |

## Getting help

- Check the pages above, then open an issue:
  <https://github.com/CypherDev121/HyprlandCypher/issues>
- Security problems: see [SECURITY.md](https://github.com/CypherDev121/HyprlandCypher/blob/main/SECURITY.md).

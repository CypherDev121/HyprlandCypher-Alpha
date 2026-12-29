# HyprlandCypher

**Fully customizable Hyprland-style desktop environment for Windows** featuring dynamic tiling, glassmorphism UI, modular widgets, 70+ languages, strict XSS hardening, and a clean Windows installer/uninstaller.

HyprlandCypher brings the Arch Linux / Hyprland "rice" feeling to Windows: a floating top bar split into glass pills, thin lavender borders, dynamic tiling (`dwindle` and `master`), virtual workspaces, scratchpads, global hotkeys and self-contained desktop widgets (system info, clock, audio visualizer, system monitor, matrix rain).

> **Status:** v0.1.0, first public release. Windows 10/11 x64.

---

## Features

- **Dynamic tiling engine** (`dwindle` and `master` layouts), per-window float rules, workspace rules, sticky scratchpads. The tiler only moves normal application windows and never touches the Windows shell.
- **Glassmorphism UI** (Svelte 5 + SCSS design system): three floating pill groups on the top bar, quick controls, dock, and overlays.
- **12 theme presets** (SCSS + JSON, hot-reloaded, CSS custom properties for every token): Cyber Lavender (default), Obsidian Dark (`#0A0A0C` / `#16181D`), Catppuccin Mocha, Tokyo Night, Nord, Gruvbox Dark, Rosé Pine, Dracula, One Dark, Kanagawa, Everforest, Solarized Dark.
- **Modular widgets**, each one can be disabled individually: Fastfetch-style system info (with custom image), minimalist clock, Cava-style audio visualizer, btop/htop-style monitor, Matrix rain.
- **92 languages** (`locales/*.json`), including right-to-left layouts (Arabic, Hebrew, Persian, Urdu, Pashto).
- **Wofi/Rofi-style application launcher**, notification center and visual settings panel.
- **Companion CLI** in the same executable (`HyprlandCypher.exe`).
- **Hot-reloaded TOML configuration** at `%APPDATA%\HyprlandCypher\config.toml`.
- **Clean Windows installer** (`HyprlandCypher-Setup.exe`) and **uninstaller** (`Uninstall.exe`) per-user, no administrator rights needed.
- **Lightweight**: no WMI, no PowerShell, no background web view; the daemon samples metrics once per second, pauses work when no UI is connected, and every widget runs only when enabled.
- **Security first**: strict CSP, no `{@html}`/`innerHTML`/`eval`, sanitized colors and text, loopback-only API with a 24-command whitelist, SHA-256 checksums and optional VirusTotal verification in CI.

---

## Download and install

1. Download `HyprlandCypher-Setup.exe` (and `SHA256SUMS.txt`) from [Releases](https://github.com/CypherDev121/HyprlandCypher/releases).
2. Run the installer. It installs to `%LOCALAPPDATA%\Programs\HyprlandCypher` (per-user) and offers:
   - Desktop shortcut
   - Start Menu shortcut
   - Start with Windows (HKCU Run key)
   - Add to user `PATH` (for the `HyprlandCypher` CLI)
3. Start **HyprlandCypher** from the Start Menu or desktop. The daemon starts, the UI opens in an Edge/Chrome app window at `http://127.0.0.1:47820/`.
4. Silent install: `HyprlandCypher-Setup.exe /S`.

To remove it, use **Settings → Apps → HyprlandCypher → Uninstall** or run `Uninstall.exe` from the install folder. The uninstaller stops the daemon, makes sure `explorer.exe` is running, removes shortcuts, autostart, PATH entry and registry keys, and asks whether to keep your `%APPDATA%\HyprlandCypher` configuration.

Verify downloads:

```powershell
(cd dist) ; Get-FileHash HyprlandCypher.exe, Uninstall.exe, HyprlandCypher-Setup.exe -Algorithm SHA256
```

```bash
sha256sum -c SHA256SUMS.txt
```

---

## Build from source

Requirements: Rust (stable, Windows MSVC target), [Bun](https://bun.sh) 1.2+, NSIS 3 (for the installer).

```bash
bun install
bun run test                 # shared-ts unit tests
bun run validate:locales     # 70+ locales, key parity, no markup
bun run audit:xss            # XSS hardening audit
bun run --cwd ui-svelte build

cargo test  --manifest-path core-rs/Cargo.toml
cargo build --release --manifest-path core-rs/Cargo.toml   # core-rs/target/release/HyprlandCypher.exe
```

Assemble the staging folder and build the installer:

```bash
mkdir -p dist/staging/ui dist/staging/themes dist/staging/locales dist/staging/config
cp core-rs/target/release/HyprlandCypher.exe dist/staging/
cp -r ui-svelte/dist/. dist/staging/ui/
cp themes/*.json dist/staging/themes/
cp locales/*.json dist/staging/locales/
cp config/hyprland.toml dist/staging/config/
cp installer/nsis/LICENSE.txt dist/staging/LICENSE.txt

makensis /DVERSION=0.1.0 /DOUTFILE=%CD%\dist\Uninstall.exe installer\nsis\Uninstall.nsi
cp dist/Uninstall.exe dist/staging/
makensis /DVERSION=0.1.0 /DSOURCE_DIR=%CD%\dist\staging /DOUTFILE=%CD%\dist\HyprlandCypher-Setup.exe installer\nsis\HyprlandCypher.nsi
(cd dist && sha256sum HyprlandCypher.exe Uninstall.exe HyprlandCypher-Setup.exe > SHA256SUMS.txt)
```

The GitHub Actions workflows in `.github/workflows/` automate the same steps (tests, audits, Windows build, checksums, optional VirusTotal scan and release publishing).

---

## Repository layout

| Path | Language | Role |
| --- | --- | --- |
| `core-rs/` | Rust | Daemon, Windows API orchestration (tiling, windows, hotkeys, workspaces), metrics + audio capture, config watcher/hot reload, i18n loader, IPC, loopback HTTP/SSE server, CLI → `HyprlandCypher.exe` |
| `shared-ts/` | TypeScript | Shared types, IPC client, command whitelist, schema validation, sanitizers, i18n helper, widget registry, locale validator and XSS audit scripts, unit tests |
| `ui-svelte/` | Svelte + TypeScript | Top bar pills, dock, launcher, notification center, settings panel, widgets (Fastfetch, Clock, Cava, btop, Matrix) |
| `styles-scss/` | SCSS → CSS | Design tokens, glassmorphism mixins, animations and the 12 theme presets |
| `locales/` | JSON | 92 language packs (37 keys each) |
| `themes/` | JSON | 12 theme presets validated at load time |
| `installer/nsis/` | NSIS | `HyprlandCypher-Setup.exe` installer and `Uninstall.exe` uninstaller (English UI) |
| `wiki/` | Markdown | English wiki pages and sync scripts |
| `.github/workflows/` | YAML | CI and release pipelines |

See [`docs/IPC-PROTOCOL.md`](docs/IPC-PROTOCOL.md) for the full IPC contract.

---

## Quick CLI reference

```text
HyprlandCypher.exe                       Start the daemon (default command)
HyprlandCypher.exe daemon [--port N] [--config PATH]
HyprlandCypher.exe status | stop | reload | open
HyprlandCypher.exe theme list | theme set <id>
HyprlandCypher.exe locale list | locale set <code>
HyprlandCypher.exe layout set dwindle|master
HyprlandCypher.exe widget list | widget toggle <name> on|off
HyprlandCypher.exe notify "<title>" "<body>" [--level info|warn|error]
HyprlandCypher.exe tile | windows | workspace <id>
HyprlandCypher.exe config path | config init
```

Environment variables: `HYPRLANDCYPHER_CONFIG`, `HYPRLANDCYPHER_PORT`, `HYPRLANDCYPHER_UI_DIR`, `HYPRLANDCYPHER_THEMES_DIR`, `HYPRLANDCYPHER_LOCALES_DIR`, `HYPRLANDCYPHER_CONFIG_DIR`.

Default hotkeys (configurable in `config.toml`):

| Hotkey | Action |
| --- | --- |
| `Alt+Shift+R` | Reload configuration |
| `Alt+Shift+L` | Cycle layout (dwindle ↔ master) |
| `Alt+Shift+T` | Toggle tiling on/off |
| `Alt+Space` | Open the HyprlandCypher UI |
| `Alt+0`…`Alt+9` | Switch workspace |

Full reference: [Wiki → CLI Reference](https://github.com/CypherDev121/HyprlandCypher/wiki/CLI-Reference) and [Wiki → Hyprland Config](https://github.com/CypherDev121/HyprlandCypher/wiki/Hyprland-Config).

---

## Configuration

`%APPDATA%\HyprlandCypher\config.toml` is created on first start. A commented example lives in [`config/hyprland.toml`](config/hyprland.toml). Example:

```toml
theme = "cyber-lavender"
locale = "en"
float_rules = ["Settings", "Task Manager", "Calculator"]

[gaps]
inner = 8
outer = 12

[tiling]
enabled = true
mode = "dwindle"      # or "master"
master_ratio = 0.6
gap = 8
poll_ms = 150

[hotkeys]
reload = "ALT+SHIFT+R"
launcher = "ALT+SPACE"
cycle_layout = "ALT+SHIFT+L"
toggle_tiling = "ALT+SHIFT+T"
workspace_prefix = "ALT+"

[widgets]
fastfetch = true
clock = true
cava = true
btop = true
matrix = false
```

Changes to the file are detected within one second and applied without restarting the daemon.

---

## Security

- **No dynamic HTML injection.** `ui-svelte/src` and `shared-ts/src` never use `{@html}`, `innerHTML`, `eval`, `new Function`, `document.write` or inline scripts. `bun run audit:xss` enforces this in CI.
- **Strict Content Security Policy** on the served HTML and every API response: `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'`.
- **Sanitization at every boundary.** Themes, config, translations, window titles, notifications and launcher entries are validated and clamped on the Rust side and validated again with TypeScript validators on the UI side. Image inputs accept only base64 PNG/JPEG/WebP data URLs.
- **Loopback-only, CSRF-guarded API.** The daemon binds `127.0.0.1` only, rejects unexpected `Host` headers, requires `Content-Type: application/json` + `X-HyprlandCypher: 1` on `POST`, and only executes the 24 commands of the whitelist.
- **No secrets in the repository.** `VT_API_KEY` is read only from the GitHub Actions secret. Never hardcode keys.
- **Checksums and optional VirusTotal scan** for every release (`SHA256SUMS.txt`).

Details: [SECURITY.md](SECURITY.md) and [Wiki → Security and XSS](https://github.com/CypherDev121/HyprlandCypher/wiki/Security-and-XSS).

---

## Translations

92 locales live in `locales/<code>.json` with the same 37 keys as `locales/en.json`. To add or fix a language, copy `en.json`, translate the `strings` values, set `meta` (`code`, `name`, `nativeName`, `rtl`) and run:

```bash
bun run validate:locales
```

See [Wiki → Translations (70+ Languages)](https://github.com/CypherDev121/HyprlandCypher/wiki/Translations-70-Languages).

---

## Documentation (Wiki)

- [Home](wiki/Home.md)
- [Installation and Uninstallation](wiki/Installation-and-Uninstallation.md)
- [Hyprland Config](wiki/Hyprland-Config.md)
- [Security and XSS](wiki/Security-and-XSS.md)
- [VirusTotal Verification](wiki/VirusTotal-Verification.md)
- [Translations (70+ Languages)](wiki/Translations-70-Languages.md)
- [CLI Reference](wiki/CLI-Reference.md)

Publish the wiki with `bash scripts/sync-wiki.sh` (or `scripts/sync-wiki.ps1` on PowerShell).

---

## Known limitations

- The UI is rendered by Edge/Chrome in app mode (WebView2 engine); acrylic blur of the bar itself depends on the browser's rendering of `backdrop-filter` and on what is behind the window.
- GPU usage and temperatures use Windows performance counters; when a driver does not expose them, the metric shows as unavailable.
- The audio visualizer reads the default output device peak meter (WASAPI `IAudioMeterInformation`), not a full FFT capture.
- Tiling applies to normal top-level windows only; elevated windows cannot be moved by a non-elevated daemon.
- Translations for less common languages are best-effort and welcome native-speaker review.

---

## License

MIT © 2026 CypherDev121. See [LICENSE](LICENSE).

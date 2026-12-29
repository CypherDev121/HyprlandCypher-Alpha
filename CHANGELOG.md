# Changelog

All notable changes to HyprlandCypher are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- Installer and uninstaller no longer corrupt `HKCU\Environment\Path`. They now use
  shared `HyprPath.nsh` helpers that add or remove only the exact install folder, keep
  every other entry in order, delete the value when no entry is left, never rewrite
  a PATH that does not list the app, and skip PATH values that are too long for NSIS
  strings instead of truncating them.
- Silent uninstaller now exits with code 0 instead of 2.

### Notes

- Users of the initial v0.1.0 uninstaller whose `HKCU\Environment\Path` was corrupted
  should delete that value (or repair it) once. The new Setup also runs an older
  installed uninstaller before upgrading, so repair PATH first if you still have it.

## [0.1.0] - 2026-12-29

### Added

- Rust daemon and CLI (`HyprlandCypher.exe`) with a loopback IPC server on `127.0.0.1:47820`.
- Dynamic tiling for Windows desktop windows with `dwindle` and `master` layouts, gap and
  master-ratio settings.
- Window rules: float rules, workspace rules, and scratchpads with global hotkeys.
- Global hotkeys for config reload, launcher, layout cycle, tiling toggle, and workspaces.
- System metrics capture: CPU, RAM, GPU usage, temperature, battery, and network.
- Audio level capture on the default output device for the visualizer.
- TOML configuration with a file watcher and hot reload, validated on every load.
- Svelte 5 desktop UI: floating top bar in pills, workspaces and dock, quick controls.
- Widgets that can be turned on or off: Fastfetch-style system info, clock, Cava-style
  audio visualizer, btop-style system monitor, and Matrix rain.
- Application launcher with keyboard search, notification center, and visual settings panel.
- SCSS design system with glassmorphism mixins and 12 theme presets, including Cyber
  Lavender and Obsidian Dark.
- 70+ languages with right-to-left support and a locale validation tool.
- Shared TypeScript library: IPC client, typed protocol, command whitelist, sanitizers,
  schema validators, and tests.
- Strict XSS hardening: Content Security Policy, escaping helpers, input validation, and an
  XSS audit script used in CI.
- Windows installer (`HyprlandCypher-Setup.exe`) and uninstaller (`Uninstall.exe`) built
  with NSIS, with per-user install, shortcuts, autostart, PATH option, and config kept or
  removed on uninstall.
- GitHub Actions CI and release workflow with Windows build, tests, checksums
  (`SHA256SUMS.txt`), optional VirusTotal scan using `VT_API_KEY`, and GitHub Release.
- English wiki with seven pages plus sync scripts for the GitHub wiki.

[0.1.0]: https://github.com/CypherDev121/HyprlandCypher/releases/tag/v0.1.0

# CLI Reference

`HyprlandCypher.exe` is both the desktop daemon and its command-line client. All commands
are also available through the IPC API described in
[IPC-PROTOCOL.md](https://github.com/CypherDev121/HyprlandCypher/blob/main/docs/IPC-PROTOCOL.md).
All CLI messages are in English and plain text (safe to parse line by line).

```
HyprlandCypher.exe [OPTIONS] [COMMAND]
```

Running the program with no command starts the daemon (`daemon` subcommand).

## Global options

| Option | Description |
| --- | --- |
| `-h`, `--help` | Show help. |
| `-V`, `--version` | Print `HyprlandCypher <version>`. |

## Environment variables

| Variable | Default | Description |
| --- | --- | --- |
| `HYPRLANDCYPHER_CONFIG` | `%APPDATA%\HyprlandCypher\config.toml` | Path of the TOML configuration file. |
| `HYPRLANDCYPHER_PORT` | `47820` (or `[server] port`) | Loopback port of the daemon. |
| `HYPRLANDCYPHER_UI_DIR` | `<exe folder>\ui` | Folder of the built UI. |

Command-line options take priority over environment variables, and environment variables
take priority over the configuration file.

## Commands

### `daemon`

Start the daemon in the foreground. It serves the UI on `127.0.0.1:<port>`, starts the
config watcher, the tiling engine, global hotkeys, the metrics thread, and the audio level
thread.

```
HyprlandCypher.exe daemon [--port <PORT>] [--config <PATH>]
```

| Option | Description |
| --- | --- |
| `--port <PORT>` | Listen port (1024 - 65535). |
| `--config <PATH>` | Configuration file to load. |

Exit codes: `0` clean stop (`stop`, `daemon.quit`, Ctrl+C); `1` startup error (port in
use, invalid config, missing UI files); `2` usage error.

### `open`

Open the desktop UI in an Edge/WebView2 app window. Start the daemon first if it is not
running.

```
HyprlandCypher.exe open [--port <PORT>]
```

### `status`

Print the daemon state: version, PID, port, uptime, active theme, locale, tiling state,
workspace.

```
HyprlandCypher.exe status [--port <PORT>]
```

Exit code `0` when the daemon answers, `1` when it is not reachable.

### `stop`

Ask the daemon to stop cleanly. Windows are left where they are and the default desktop is
not modified.

```
HyprlandCypher.exe stop [--port <PORT>]
```

### `reload`

Reload the configuration and theme files from disk.

```
HyprlandCypher.exe reload [--port <PORT>]
```

Exit code `0` on success, `1` if the daemon is not running or the new configuration is
invalid (the old one stays active).

### `config`

Configuration helpers.

| Subcommand | Description |
| --- | --- |
| `config path` | Print the configuration file path in use. |
| `config init` | Write a default configuration file if none exists. Prints the path. `--force` overwrites. |

### `theme`

| Subcommand | Description |
| --- | --- |
| `theme list` | List installed themes: `id<TAB>name<TAB>mode`, with `*` before the active one. |
| `theme set <id>` | Set the active theme and save it to the configuration. |

### `locale`

| Subcommand | Description |
| --- | --- |
| `locale list` | List installed locales: `code<TAB>nativeName<TAB>rtl`. |
| `locale set <code>` | Set the active language and save it to the configuration. |

### `layout`

```
HyprlandCypher.exe layout set <dwindle|master>
```

Change the tiling layout. Any other value is rejected with exit code `2`.

### `widget`

| Subcommand | Description |
| --- | --- |
| `widget list` | List widgets and their state: `name<TAB>on|off`. |
| `widget toggle <name> <on|off>` | Enable or disable one widget (`fastfetch`, `clock`, `cava`, `btop`, `matrix`). |

### `tile`

Run one tiling pass now and print the number of windows tiled. Tiling must be enabled in
the config.

```
HyprlandCypher.exe tile [--port <PORT>]
```

### `windows`

List the tiled windows: `id<TAB>workspace<TAB>process<TAB>title`. Window titles are printed
as plain text with control characters removed.

### `workspace`

```
HyprlandCypher.exe workspace <ID>
```

Switch to workspace `<ID>` (1 - 10). The active workspace's windows are shown and the
others are hidden.

### `notify`

```
HyprlandCypher.exe notify <TITLE> <BODY> [--level info|warn|error]
```

Send a notification to the notification center. The text is escaped by the UI before
display.

## Common options on client commands

| Option | Description |
| --- | --- |
| `--port <PORT>` | Daemon port to contact (default from environment/config). |
| `--json` | Print the raw IPC JSON response instead of text. |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | Runtime error: daemon not running, connection refused, invalid config, internal error. |
| `2` | Usage error: unknown command, missing argument, invalid value. |
| `3` | Daemon answered with an error code (`UNKNOWN_COMMAND`, `INVALID_ARGS`, `NOT_FOUND`, `RATE_LIMITED`). |

## Examples

```powershell
# Start the daemon on another port
HyprlandCypher.exe daemon --port 47900

# Check if it runs
HyprlandCypher.exe status

# Themes and languages
HyprlandCypher.exe theme list
HyprlandCypher.exe theme set tokyo-night
HyprlandCypher.exe locale set fr
HyprlandCypher.exe locale set ja

# Tiling
HyprlandCypher.exe layout set master
HyprlandCypher.exe windows
HyprlandCypher.exe workspace 2

# Widgets
HyprlandCypher.exe widget toggle matrix on
HyprlandCypher.exe widget list

# Notifications and config
HyprlandCypher.exe notify "Build" "Release finished" --level info
HyprlandCypher.exe config path
HyprlandCypher.exe reload

# Stop
HyprlandCypher.exe stop
```

## Scripting example (PowerShell)

```powershell
$ErrorActionPreference = "Stop"
HyprlandCypher.exe status --json | ConvertFrom-Json | Select-Object version, uptimeSecs
HyprlandCypher.exe theme set nord
if ($LASTEXITCODE -ne 0) { throw "theme failed" }
```

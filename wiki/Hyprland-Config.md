# Hyprland Config

HyprlandCypher reads one TOML file:

```
%APPDATA%\HyprlandCypher\config.toml
```

To use another path, set the `HYPRLANDCYPHER_CONFIG` environment variable or start the
daemon with `--config PATH`. Create a default file with `HyprlandCypher.exe config init`, and
print the active path with `HyprlandCypher.exe config path`.

The daemon watches this file. When you save a valid change, it applies the change and
pushes it to the UI at once (**hot reload**). If the file has an error, the daemon logs the
error, keeps the previous configuration, and the UI shows a warning notification. You can
also force a reload with `Alt+Shift+R` or `HyprlandCypher.exe reload`.

The default configuration is in `config/hyprland.toml` in the repository.

## Complete example

```toml
theme = "cyber-lavender"
locale = "en"

[bar]
height = 44          # bar height in pixels
top = 8              # distance from the top screen edge
margin = 10          # distance from the left and right screen edges
monitor = "primary"  # "primary" or a monitor name

[gaps]
inner = 8            # space between tiled windows
outer = 12           # space between windows and screen edges

[border]
width = 2            # border width in pixels of the active window
active_color = "#C9A7FF"

[tiling]
enabled = true             # false keeps the Windows default window placement
mode = "dwindle"           # "dwindle" or "master"
master_ratio = 0.6         # part of the screen used by the master window (master mode)
gap = 8                    # gap between tiled windows in pixels
poll_ms = 150              # window scan interval in milliseconds (minimum 50)

float_rules = ["Settings", "Task Manager", "Calculator", "CalculatorApp"]

[[workspace_rules]]
process = "explorer"
workspace = 1

[[scratchpads]]
hotkey = "ALT+`"
process = "notepad"

[hotkeys]
reload = "ALT+SHIFT+R"
launcher = "ALT+SPACE"
cycle_layout = "ALT+SHIFT+L"
toggle_tiling = "ALT+SHIFT+T"
workspace_prefix = "ALT+"   # ALT+1 ... ALT+9 switch workspace

[widgets]
fastfetch = true   # Fastfetch-style system info
clock = true       # minimal clock
cava = true        # Cava-style audio visualizer
btop = true        # btop-style system monitor
matrix = false     # Matrix rain

[widgets_config]
image = ""              # path or data URL for the Fastfetch logo
cava_sensitivity = 1.4  # bar response multiplier (0.5 - 4.0)
matrix_density = 60     # number of rain columns (20 - 200)
btop_interval_ms = 1000 # monitor refresh interval (250 - 5000)

[server]
port = 47820        # loopback IPC port (1024 - 65535)

[notifications]
max = 20            # notifications kept in the history (1 - 100)
```

## Top-level keys

| Key | Type | Default | Allowed values |
| --- | --- | --- | --- |
| `theme` | string | `"cyber-lavender"` | ID of a file in `themes/` |
| `locale` | string | `"en"` | Code of a file in `locales/` |
| `float_rules` | array of strings | see example | Window title or process name that is never tiled |
| `workspace_rules` | array of tables | `[]` | `process`, `workspace` |
| `scratchpads` | array of tables | `[]` | `hotkey`, `process` |
| `hotkeys` | table | see example | Key combinations, see below |
| `widgets` | table | all on except `matrix` | `fastfetch`, `clock`, `cava`, `btop`, `matrix` (booleans) |
| `widgets_config` | table | see example | `image`, `cava_sensitivity`, `matrix_density`, `btop_interval_ms` |
| `bar` | table | see example | `height` (24 - 96), `top` (0 - 200), `margin` (0 - 200), `monitor` |
| `gaps` | table | `inner = 8`, `outer = 12` | integers 0 - 100 |
| `border` | table | `width = 2`, `active_color = "#C9A7FF"` | `width` 0 - 8, color as `#RRGGBB` |
| `tiling` | table | see example | `enabled`, `mode`, `master_ratio` (0.3 - 0.8), `gap` (0 - 100), `poll_ms` (50 - 5000) |
| `server` | table | `port = 47820` | `port` 1024 - 65535 |
| `notifications` | table | `max = 20` | `max` 1 - 100 |

The daemon validates every value. Out-of-range numbers are clamped to the limits shown, and
unknown keys are ignored. A syntax error makes the reload fail and keeps the previous
configuration.

## Keybindings

Hotkeys are global Windows hotkeys (they work while another window is focused).

| Setting | Default | Action |
| --- | --- | --- |
| `hotkeys.reload` | `ALT+SHIFT+R` | Reload the configuration and themes. |
| `hotkeys.launcher` | `ALT+SPACE` | Open or close the application launcher. |
| `hotkeys.cycle_layout` | `ALT+SHIFT+L` | Switch between `dwindle` and `master`. |
| `hotkeys.toggle_tiling` | `ALT+SHIFT+T` | Turn tiling on or off. |
| `hotkeys.workspace_prefix` | `ALT+` | With `1` to `9`, switch to that workspace. |

Format: modifiers and one key joined by `+`, for example `ALT+SHIFT+R`, `CTRL+ALT+L`,
`ALT+F1`, `ALT+``. Modifiers: `ALT`, `CTRL`, `SHIFT`, `WIN`. Windows keeps some
combinations for itself (for example `WIN+L`); if a hotkey cannot be registered, the daemon
logs a warning and keeps the other hotkeys.

Each `[[scratchpads]]` entry also registers its own `hotkey`. Pressing it shows or hides
the matching window (for example a small Notepad pad).

## Tiling layouts

Tiling arranges the normal application windows on the current workspace inside the work
area (screen minus taskbar and bar, minus `gaps.outer`).

### Dwindle

Dwindle splits the space again each time a window opens. The first window takes the full
area. The next window takes the right half, the next one splits the larger remaining
region, and so on, alternating the split direction. Windows keep their arrangement when
the number of windows changes.

### Master

Master mode keeps one **master** window on the left with `tiling.master_ratio` of the
width (60% by default). All other windows stack in a column on the right with `tiling.gap`
between them. The first window (or the focused one when there is only one) is the master.

### Window rules

- **Float rules**: a window whose title or process name contains an entry of `float_rules`
  (case-insensitive) is not moved or resized. Dialogs and tool windows are always floating.
- **Workspace rules**: when a window process matches a `[[workspace_rules]]` entry, it is
  placed on that workspace. Windows on another workspace are hidden, so each workspace
  shows only its own windows. Use the hotkeys (`Alt+1` ... `Alt+9`) or
  `HyprlandCypher.exe workspace <id>` to change workspace.
- The daemon never tiles the desktop, the taskbar, its own UI window, or windows without a
  title. Windows are moved with the normal Windows API, so `explorer.exe` keeps working.

Tiling can be paused at any time with `Alt+Shift+T`. `HyprlandCypher.exe tile` runs one
tiling pass on demand. Stopping the daemon leaves all windows where they are; no window
is hidden or moved after exit.

## Widgets

Every widget is independent and can be turned off to save CPU and memory:

| Widget | Key | Description |
| --- | --- | --- |
| System info | `fastfetch` | Fastfetch-style panel: OS, CPU, memory, GPU, battery, network, uptime, plus a custom image. |
| Clock | `clock` | Minimal clock and date in the bar and in a small overlay. |
| Audio visualizer | `cava` | Cava-style bars driven by the real output level of the default audio device (`cava_sensitivity`). |
| System monitor | `btop` | btop-style CPU/RAM/network graphs, refreshed every `btop_interval_ms`. |
| Matrix rain | `matrix` | Decorative Matrix rain canvas with `matrix_density` columns. |

Turn a widget on or off from the settings panel or with
`HyprlandCypher.exe widget toggle matrix on`.

## Themes

Themes are JSON files in `themes/`. Set the active theme with `theme = "<id>"` in the
config, from the settings panel, or with `HyprlandCypher.exe theme set <id>`. List the
installed themes with `HyprlandCypher.exe theme list`.

Bundled themes:

| ID | Name |
| --- | --- |
| `cyber-lavender` | Cyber Lavender (default) |
| `obsidian-dark` | Obsidian Dark (`#0A0A0C` / `#16181D`) |
| `catppuccin-mocha` | Catppuccin Mocha |
| `tokyo-night` | Tokyo Night |
| `nord` | Nord |
| `gruvbox-dark` | Gruvbox Dark |
| `rose-pine` | Rosé Pine |
| `dracula` | Dracula |
| `onedark` | One Dark |
| `kanagawa` | Kanagawa |
| `everforest` | Everforest |
| `solarized-dark` | Solarized Dark |

A theme file has this shape:

```json
{
  "id": "my-theme",
  "name": "My Theme",
  "author": "you",
  "mode": "dark",
  "colors": {
    "bg": "#0E0F14", "bgAlt": "#15161D", "surface": "#1B1D26", "surfaceAlt": "#232633",
    "text": "#EDEBF5", "textMuted": "#9A98AD", "accent": "#C9A7FF", "accentAlt": "#8BE9FD",
    "border": "#2D2A3E", "borderActive": "#C9A7FF",
    "danger": "#FF6B81", "warning": "#FFD166", "success": "#7EE787", "info": "#8BE9FD"
  },
  "glass": { "blur": 18, "opacity": 0.72, "saturate": 1.4 },
  "radius": { "pill": 22, "window": 14 },
  "borderWidth": 2,
  "gaps": { "inner": 8, "outer": 12 }
}
```

Colors must be `#RRGGBB` hex values. Theme names are always escaped before display.

## UI size and glass

- `bar.height`, `bar.top`, `bar.margin` place the floating bar.
- `gaps.inner` and `gaps.outer` control window spacing.
- `glass.opacity` in a theme controls the translucency of the pills; `glass.blur` sets the
  Acrylic/Mica blur strength.
- The `settings.opacity` slider in the UI changes the glass opacity for the current
  session.

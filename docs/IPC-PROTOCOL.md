# HyprlandCypher IPC Protocol (v1)

The Rust daemon (`HyprlandCypher.exe daemon`) listens on `127.0.0.1:47820` (loopback only).
The Svelte UI, the CLI and the shared TypeScript library use the same protocol.

## HTTP endpoints

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/` | Serves `ui/index.html` with strict CSP headers. |
| `GET` | `/assets/*` | Static UI assets (read only, path traversal blocked). |
| `GET` | `/api/v1/state` | Full daemon state snapshot (JSON). |
| `GET` | `/api/v1/events` | Server-Sent Events stream (`event: state`, `event: metrics`, `event: notification`, `event: theme`, `event: config`). |
| `POST` | `/api/v1/command` | Executes one whitelisted command. Body: `{"command":"<name>","args":{...}}`. |

The daemon refuses any request whose `Host` header is not `127.0.0.1:<port>` or `localhost:<port>`.
`POST` requests must use `Content-Type: application/json` and send `X-HyprlandCypher: 1`.
Required headers are a CSRF safeguard for the loopback server.

## Response envelope

```json
{ "ok": true, "data": { } }
{ "ok": false, "error": { "code": "INVALID_ARGS", "message": "..." } }
```

Error codes: `UNKNOWN_COMMAND`, `INVALID_ARGS`, `NOT_FOUND`, `RATE_LIMITED`, `INTERNAL`.

## Command whitelist

No command outside this list is accepted.

| Command | Args | Data returned |
| --- | --- | --- |
| `state.get` | `{}` | State snapshot. |
| `daemon.status` | `{}` | `{ version, uptimeSecs, pid, port }` |
| `daemon.quit` | `{}` | `{ stopping: true }` |
| `config.reload` | `{}` | `{ reloaded: true }` |
| `theme.list` | `{}` | `{ themes: Theme[] }` |
| `theme.set` | `{ "id": string }` | `{ theme: Theme }` |
| `locale.list` | `{}` | `{ locales: LocaleMeta[] }` |
| `locale.set` | `{ "code": string }` | `{ locale: string }` |
| `layout.set` | `{ "mode": "dwindle" \| "master" }` | `{ layout: LayoutConfig }` |
| `layout.cycle` | `{}` | `{ layout: LayoutConfig }` |
| `tiling.toggle` | `{}` | `{ enabled: boolean }` |
| `tile.now` | `{}` | `{ tiled: number }` |
| `window.list` | `{}` | `{ windows: WindowInfo[] }` |
| `window.focus` | `{ "id": number }` | `{ focused: number }` |
| `window.close` | `{ "id": number }` | `{ closed: number }` |
| `workspace.switch` | `{ "id": number }` | `{ workspace: number }` |
| `scratchpad.toggle` | `{ "slot": number }` | `{ visible: boolean }` |
| `widget.toggle` | `{ "name": WidgetName, "enabled": boolean }` | `{ widgets: Record<string, boolean> }` |
| `widget.setImage` | `{ "dataUrl": string }` | `{ image: string }` |
| `notify` | `{ "title": string, "body": string, "level"?: "info"\|"warn"\|"error" }` | `{ id: string }` |
| `notification.clear` | `{}` | `{ cleared: true }` |
| `launcher.query` | `{ "query": string }` | `{ results: LauncherEntry[] }` |
| `launcher.launch` | `{ "id": string }` | `{ launched: boolean }` |
| `audio.levels` | `{}` | `{ bands: number[] }` |

## State snapshot

```ts
interface StateSnapshot {
  version: string;
  theme: Theme;
  themes: Theme[];
  locale: string;
  locales: LocaleMeta[];
  strings: Record<string, string>;
  config: Config;
  widgets: Record<WidgetName, boolean>;
  layout: LayoutConfig;
  workspaces: WorkspaceInfo[];
  activeWorkspace: number;
  windows: WindowInfo[];
  metrics: Metrics;
  notifications: NotificationItem[];
  launcher: LauncherEntry[];
  image: string | null;
  uptimeSecs: number;
}
```

## Data model

```ts
type WidgetName = 'fastfetch' | 'clock' | 'cava' | 'btop' | 'matrix';
type LayoutMode = 'dwindle' | 'master';

interface Theme {
  id: string; name: string; author: string;
  mode: 'dark' | 'light';
  colors: {
    bg: string; bgAlt: string; surface: string; surfaceAlt: string;
    text: string; textMuted: string; accent: string; accentAlt: string;
    border: string; borderActive: string;
    danger: string; warning: string; success: string; info: string;
  };
  glass: { blur: number; opacity: number; saturate: number };
  radius: { pill: number; window: number };
  borderWidth: number;
  gaps: { inner: number; outer: number };
}

interface LocaleMeta { code: string; name: string; nativeName: string; rtl: boolean; }
interface Config {
  theme: string; locale: string;
  bar: { height: number; top: number; margin: number; monitor: string };
  gaps: { inner: number; outer: number };
  border: { width: number; activeColor: string };
  tiling: { enabled: boolean; mode: LayoutMode; masterRatio: number; gap: number; pollMs: number };
  floatRules: string[];
  workspaceRules: { process: string; workspace: number }[];
  scratchpads: { hotkey: string; process: string }[];
  hotkeys: { reload: string; launcher: string; cycleLayout: string; toggleTiling: string; workspacePrefix: string };
  widgets: Record<WidgetName, boolean>;
  widgetsConfig: { image: string | null; cavaSensitivity: number; matrixDensity: number; btopIntervalMs: number };
  server: { port: number };
  notifications: { max: number };
}
interface WindowInfo { id: number; title: string; process: string; workspace: number; floating: boolean; focused: boolean; rect: { x: number; y: number; w: number; h: number }; }
interface WorkspaceInfo { id: number; name: string; active: boolean; windows: number; }
interface Metrics { cpu: number; ram: { usedMb: number; totalMb: number; percent: number }; gpu: number | null; tempC: number | null; battery: { percent: number; charging: boolean } | null; net: { rxKbps: number; txKbps: number }; audioBands: number[]; timestamp: number; }
interface NotificationItem { id: string; title: string; body: string; level: 'info'|'warn'|'error'; time: number; read: boolean; }
interface LauncherEntry { id: string; name: string; exec: string; icon: string; category: string; }
interface LayoutConfig { enabled: boolean; mode: LayoutMode; masterRatio: number; gap: number; }
```

## Text safety

Every dynamic string that reaches the DOM (window titles, notifications, theme names,
translations, launcher entries) must pass through `escapeHtml` / `sanitizeText` from
`shared-ts/src/sanitize.ts`, or be rendered through normal Svelte text interpolation
(which escapes by default). `{@html}`, `innerHTML`, `eval`, `new Function`, `document.write`
on dynamic data are forbidden and rejected by `shared-ts/scripts/xss-audit.ts`.

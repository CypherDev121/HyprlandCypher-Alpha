/**
 * Shared data model for HyprlandCypher (IPC protocol v1).
 * Keep in sync with docs/IPC-PROTOCOL.md and core-rs/src/types.rs.
 */

export type WidgetName = 'fastfetch' | 'clock' | 'cava' | 'btop' | 'matrix';
export type LayoutMode = 'dwindle' | 'master';
export type NotificationLevel = 'info' | 'warn' | 'error';
export type ThemeMode = 'dark' | 'light';

export const WIDGET_NAMES: readonly WidgetName[] = ['fastfetch', 'clock', 'cava', 'btop', 'matrix'] as const;
export const LAYOUT_MODES: readonly LayoutMode[] = ['dwindle', 'master'] as const;
export const NOTIFICATION_LEVELS: readonly NotificationLevel[] = ['info', 'warn', 'error'] as const;

export const THEME_COLOR_KEYS = [
  'bg',
  'bgAlt',
  'surface',
  'surfaceAlt',
  'text',
  'textMuted',
  'accent',
  'accentAlt',
  'border',
  'borderActive',
  'danger',
  'warning',
  'success',
  'info',
] as const;

export type ThemeColorKey = (typeof THEME_COLOR_KEYS)[number];
export type ThemeColors = Record<ThemeColorKey, string>;

export interface ThemeGlass {
  blur: number;
  opacity: number;
  saturate: number;
}

export interface ThemeRadius {
  pill: number;
  window: number;
}

export interface Theme {
  id: string;
  name: string;
  author: string;
  mode: ThemeMode;
  colors: ThemeColors;
  glass: ThemeGlass;
  radius: ThemeRadius;
  borderWidth: number;
  gaps: { inner: number; outer: number };
}

export interface LocaleMeta {
  code: string;
  name: string;
  nativeName: string;
  rtl: boolean;
}

export interface LocaleFile {
  meta: LocaleMeta;
  strings: Record<string, string>;
}

export interface BarConfig {
  height: number;
  top: number;
  margin: number;
  monitor: string;
}

export interface GapsConfig {
  inner: number;
  outer: number;
}

export interface BorderConfig {
  width: number;
  activeColor: string;
}

export interface TilingConfig {
  enabled: boolean;
  mode: LayoutMode;
  masterRatio: number;
  gap: number;
  pollMs: number;
}

export interface WorkspaceRule {
  process: string;
  workspace: number;
}

export interface ScratchpadRule {
  hotkey: string;
  process: string;
}

export interface HotkeysConfig {
  reload: string;
  launcher: string;
  cycleLayout: string;
  toggleTiling: string;
  workspacePrefix: string;
}

export interface WidgetsConfig {
  image: string | null;
  cavaSensitivity: number;
  matrixDensity: number;
  btopIntervalMs: number;
}

export interface ServerConfig {
  port: number;
}

export interface NotificationsConfig {
  max: number;
}

export interface Config {
  theme: string;
  locale: string;
  bar: BarConfig;
  gaps: GapsConfig;
  border: BorderConfig;
  tiling: TilingConfig;
  floatRules: string[];
  workspaceRules: WorkspaceRule[];
  scratchpads: ScratchpadRule[];
  hotkeys: HotkeysConfig;
  widgets: Record<WidgetName, boolean>;
  widgetsConfig: WidgetsConfig;
  server: ServerConfig;
  notifications: NotificationsConfig;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface WindowInfo {
  id: number;
  title: string;
  process: string;
  workspace: number;
  floating: boolean;
  focused: boolean;
  rect: Rect;
}

export interface WorkspaceInfo {
  id: number;
  name: string;
  active: boolean;
  windows: number;
}

export interface RamMetrics {
  usedMb: number;
  totalMb: number;
  percent: number;
}

export interface BatteryMetrics {
  percent: number;
  charging: boolean;
}

export interface NetMetrics {
  rxKbps: number;
  txKbps: number;
}

export interface Metrics {
  cpu: number;
  ram: RamMetrics;
  gpu: number | null;
  tempC: number | null;
  battery: BatteryMetrics | null;
  net: NetMetrics;
  audioBands: number[];
  timestamp: number;
}

export interface NotificationItem {
  id: string;
  title: string;
  body: string;
  level: NotificationLevel;
  time: number;
  read: boolean;
}

export interface LauncherEntry {
  id: string;
  name: string;
  exec: string;
  icon: string;
  category: string;
}

export interface LayoutConfig {
  enabled: boolean;
  mode: LayoutMode;
  masterRatio: number;
  gap: number;
}

export interface StateSnapshot {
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

export interface ApiError {
  code: ApiErrorCode;
  message: string;
}

export type ApiErrorCode =
  | 'UNKNOWN_COMMAND'
  | 'INVALID_ARGS'
  | 'NOT_FOUND'
  | 'RATE_LIMITED'
  | 'INTERNAL'
  | 'INVALID_RESPONSE'
  | 'NETWORK';

export type ApiResponse<T = unknown> = { ok: true; data: T } | { ok: false; error: ApiError };

export type EventName = 'state' | 'metrics' | 'notification' | 'theme' | 'config';
export const EVENT_NAMES: readonly EventName[] = ['state', 'metrics', 'notification', 'theme', 'config'] as const;

export type CommandName =
  | 'state.get'
  | 'daemon.status'
  | 'daemon.quit'
  | 'config.reload'
  | 'theme.list'
  | 'theme.set'
  | 'locale.list'
  | 'locale.set'
  | 'layout.set'
  | 'layout.cycle'
  | 'tiling.toggle'
  | 'tile.now'
  | 'window.list'
  | 'window.focus'
  | 'window.close'
  | 'workspace.switch'
  | 'scratchpad.toggle'
  | 'widget.toggle'
  | 'widget.setImage'
  | 'notify'
  | 'notification.clear'
  | 'launcher.query'
  | 'launcher.launch'
  | 'audio.levels';

export const DEFAULT_THEME: Theme = {
  id: 'cyber-lavender',
  name: 'Cyber Lavender',
  author: 'CypherDev121',
  mode: 'dark',
  colors: {
    bg: '#0B0A12',
    bgAlt: '#12101C',
    surface: '#181527',
    surfaceAlt: '#221D38',
    text: '#EDE9FF',
    textMuted: '#A9A1C9',
    accent: '#C9A7FF',
    accentAlt: '#8B6BFF',
    border: '#3B335C',
    borderActive: '#C9A7FF',
    danger: '#FF6B8B',
    warning: '#FFC66D',
    success: '#7DE2A8',
    info: '#7CC7FF',
  },
  glass: { blur: 22, opacity: 0.62, saturate: 1.5 },
  radius: { pill: 999, window: 18 },
  borderWidth: 1,
  gaps: { inner: 8, outer: 12 },
};

export function defaultWidgets(): Record<WidgetName, boolean> {
  return { fastfetch: true, clock: true, cava: true, btop: true, matrix: false };
}

export function defaultConfig(): Config {
  return {
    theme: 'cyber-lavender',
    locale: 'en',
    bar: { height: 44, top: 8, margin: 10, monitor: 'primary' },
    gaps: { inner: 8, outer: 12 },
    border: { width: 2, activeColor: '#C9A7FF' },
    tiling: { enabled: true, mode: 'dwindle', masterRatio: 0.6, gap: 8, pollMs: 150 },
    floatRules: ['Settings', 'Task Manager', 'Calculator', 'CalculatorApp'],
    workspaceRules: [{ process: 'explorer', workspace: 1 }],
    scratchpads: [{ hotkey: 'ALT+`', process: 'notepad' }],
    hotkeys: {
      reload: 'ALT+SHIFT+R',
      launcher: 'ALT+SPACE',
      cycleLayout: 'ALT+SHIFT+L',
      toggleTiling: 'ALT+SHIFT+T',
      workspacePrefix: 'ALT+',
    },
    widgets: defaultWidgets(),
    widgetsConfig: { image: null, cavaSensitivity: 1.4, matrixDensity: 60, btopIntervalMs: 1000 },
    server: { port: 47820 },
    notifications: { max: 20 },
  };
}

export function defaultMetrics(): Metrics {
  return {
    cpu: 0,
    ram: { usedMb: 0, totalMb: 0, percent: 0 },
    gpu: null,
    tempC: null,
    battery: null,
    net: { rxKbps: 0, txKbps: 0 },
    audioBands: [],
    timestamp: 0,
  };
}

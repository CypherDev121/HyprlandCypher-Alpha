/**
 * Central HyprlandCypher UI store.
 * Talks to the Rust daemon through the typed IPC client and falls back to a
 * built-in demo state when the daemon is offline (static preview, first paint).
 */
import {
  createIpcClient,
  sanitizeColor,
  sanitizeDataUrl,
  sanitizeLocaleCode,
  sanitizeText,
  sanitizeThemeId,
  DEFAULT_THEME,
  defaultConfig,
  defaultMetrics,
  defaultWidgets,
  WIDGET_NAMES,
} from '@hyprlandcypher/shared';
import type {
  CommandName,
  Config,
  LauncherEntry,
  LayoutConfig,
  LayoutMode,
  LocaleMeta,
  Metrics,
  NotificationItem,
  StateSnapshot,
  Theme,
  WidgetName,
  WindowInfo,
  WorkspaceInfo,
} from '@hyprlandcypher/shared';

import enLocale from '../../../../locales/en.json';
import cyberLavender from '../../../../themes/cyber-lavender.json';
import obsidianDark from '../../../../themes/obsidian-dark.json';
import catppuccinMocha from '../../../../themes/catppuccin-mocha.json';
import tokyoNight from '../../../../themes/tokyo-night.json';
import nord from '../../../../themes/nord.json';
import gruvboxDark from '../../../../themes/gruvbox-dark.json';
import rosePine from '../../../../themes/rose-pine.json';
import dracula from '../../../../themes/dracula.json';
import onedark from '../../../../themes/onedark.json';
import kanagawa from '../../../../themes/kanagawa.json';
import everforest from '../../../../themes/everforest.json';
import solarizedDark from '../../../../themes/solarized-dark.json';

export type OverlayName = 'launcher' | 'notifications' | 'settings' | null;

const BASE_STRINGS = enLocale.strings as Record<string, string>;

const DEMO_THEMES: Theme[] = [
  cyberLavender,
  obsidianDark,
  catppuccinMocha,
  tokyoNight,
  nord,
  gruvboxDark,
  rosePine,
  dracula,
  onedark,
  kanagawa,
  everforest,
  solarizedDark,
] as Theme[];

const DEMO_LOCALES: LocaleMeta[] = [
  { code: 'en', name: 'English', nativeName: 'English', rtl: false },
  { code: 'fr', name: 'French', nativeName: 'Français', rtl: false },
  { code: 'es', name: 'Spanish', nativeName: 'Español', rtl: false },
  { code: 'de', name: 'German', nativeName: 'Deutsch', rtl: false },
  { code: 'it', name: 'Italian', nativeName: 'Italiano', rtl: false },
  { code: 'pt', name: 'Portuguese', nativeName: 'Português', rtl: false },
  { code: 'pt-BR', name: 'Portuguese (Brazil)', nativeName: 'Português (Brasil)', rtl: false },
  { code: 'nl', name: 'Dutch', nativeName: 'Nederlands', rtl: false },
  { code: 'sv', name: 'Swedish', nativeName: 'Svenska', rtl: false },
  { code: 'no', name: 'Norwegian', nativeName: 'Norsk', rtl: false },
  { code: 'da', name: 'Danish', nativeName: 'Dansk', rtl: false },
  { code: 'fi', name: 'Finnish', nativeName: 'Suomi', rtl: false },
  { code: 'pl', name: 'Polish', nativeName: 'Polski', rtl: false },
  { code: 'cs', name: 'Czech', nativeName: 'Čeština', rtl: false },
  { code: 'ro', name: 'Romanian', nativeName: 'Română', rtl: false },
  { code: 'hu', name: 'Hungarian', nativeName: 'Magyar', rtl: false },
  { code: 'el', name: 'Greek', nativeName: 'Ελληνικά', rtl: false },
  { code: 'tr', name: 'Turkish', nativeName: 'Türkçe', rtl: false },
  { code: 'ru', name: 'Russian', nativeName: 'Русский', rtl: false },
  { code: 'uk', name: 'Ukrainian', nativeName: 'Українська', rtl: false },
  { code: 'ar', name: 'Arabic', nativeName: 'العربية', rtl: true },
  { code: 'he', name: 'Hebrew', nativeName: 'עברית', rtl: true },
  { code: 'fa', name: 'Persian', nativeName: 'فارسی', rtl: true },
  { code: 'hi', name: 'Hindi', nativeName: 'हिन्दी', rtl: false },
  { code: 'ja', name: 'Japanese', nativeName: '日本語', rtl: false },
  { code: 'ko', name: 'Korean', nativeName: '한국어', rtl: false },
  { code: 'zh-CN', name: 'Chinese (Simplified)', nativeName: '简体中文', rtl: false },
  { code: 'zh-TW', name: 'Chinese (Traditional)', nativeName: '繁體中文', rtl: false },
  { code: 'vi', name: 'Vietnamese', nativeName: 'Tiếng Việt', rtl: false },
  { code: 'id', name: 'Indonesian', nativeName: 'Bahasa Indonesia', rtl: false },
  { code: 'th', name: 'Thai', nativeName: 'ไทย', rtl: false },
];

const DEMO_LAUNCHER: LauncherEntry[] = [
  { id: 'terminal', name: 'Terminal', exec: 'wt.exe', icon: 'terminal', category: 'System' },
  { id: 'browser', name: 'Browser', exec: 'msedge.exe', icon: 'browser', category: 'Internet' },
  { id: 'files', name: 'Files', exec: 'explorer.exe', icon: 'files', category: 'System' },
  { id: 'settings', name: 'Settings', exec: 'HyprlandCypher.exe settings', icon: 'settings', category: 'System' },
  { id: 'notes', name: 'Notes', exec: 'notepad.exe', icon: 'notes', category: 'Office' },
  { id: 'calculator', name: 'Calculator', exec: 'calc.exe', icon: 'calculator', category: 'Utilities' },
];

const DEMO_NOTIFICATIONS: NotificationItem[] = [
  {
    id: 'demo-1',
    title: 'HyprlandCypher',
    body: 'Demo mode: start the daemon to control tiling and widgets live.',
    level: 'info',
    time: Date.now() - 42_000,
    read: false,
  },
  {
    id: 'demo-2',
    title: 'Config reloaded',
    body: 'config.toml was changed and hot-reloaded.',
    level: 'info',
    time: Date.now() - 600_000,
    read: false,
  },
  {
    id: 'demo-3',
    title: 'Battery',
    body: 'Battery is below 20%. Plug in the charger.',
    level: 'warn',
    time: Date.now() - 1_800_000,
    read: true,
  },
];

const DEMO_WINDOWS: WindowInfo[] = [
  { id: 101, title: 'Terminal', process: 'WindowsTerminal.exe', workspace: 1, floating: false, focused: true, rect: { x: 54, y: 72, w: 920, h: 520 } },
  { id: 102, title: 'Browser', process: 'msedge.exe', workspace: 1, floating: false, focused: false, rect: { x: 982, y: 72, w: 884, h: 620 } },
  { id: 103, title: 'Files', process: 'explorer.exe', workspace: 2, floating: false, focused: false, rect: { x: 54, y: 72, w: 1812, h: 620 } },
];

const DEMO_WORKSPACES: WorkspaceInfo[] = [
  { id: 1, name: '1', active: true, windows: 2 },
  { id: 2, name: '2', active: false, windows: 1 },
  { id: 3, name: '3', active: false, windows: 0 },
  { id: 4, name: '4', active: false, windows: 0 },
  { id: 5, name: '5', active: false, windows: 0 },
];

export const app = $state({
  online: false,
  version: '0.1.0',
  theme: DEFAULT_THEME as Theme,
  themes: DEMO_THEMES,
  locale: 'en',
  locales: DEMO_LOCALES,
  strings: BASE_STRINGS,
  config: defaultConfig() as Config,
  widgets: defaultWidgets() as Record<WidgetName, boolean>,
  layout: { enabled: true, mode: 'dwindle', masterRatio: 0.6, gap: 8 } as LayoutConfig,
  workspaces: DEMO_WORKSPACES,
  activeWorkspace: 1,
  windows: DEMO_WINDOWS,
  metrics: defaultMetrics() as Metrics,
  notifications: DEMO_NOTIFICATIONS,
  launcher: DEMO_LAUNCHER,
  image: null as string | null,
  uptimeSecs: 0,
  overlay: null as OverlayName,
  lastError: '',
  history: {
    cpu: [] as number[],
    ram: [] as number[],
    gpu: [] as number[],
    net: [] as number[],
  },
});

export function t(key: string): string {
  const value = app.strings[key];
  return typeof value === 'string' && value.length > 0 ? value : (BASE_STRINGS[key] ?? key);
}

// IPC client: same origin when served by the daemon, default loopback otherwise.
const isHttpOrigin = typeof window !== 'undefined' && (window.location.protocol === 'http:' || window.location.protocol === 'https:');
const client = createIpcClient(isHttpOrigin ? { baseUrl: window.location.origin } : {});

let eventUnsubscribe: (() => void) | null = null;
let tickTimer: ReturnType<typeof setInterval> | null = null;
let initStarted = false;

// ---------------------------------------------------------------------------
// Theme and direction
// ---------------------------------------------------------------------------

export function applyTheme(theme: Theme): void {
  const root = document.documentElement;
  const c = theme.colors;
  const set = (name: string, value: string) => root.style.setProperty(name, value);
  set('--hypr-bg', sanitizeColor(c.bg, '#0B0912'));
  set('--hypr-bg-alt', sanitizeColor(c.bgAlt, '#141020'));
  set('--hypr-surface', sanitizeColor(c.surface, '#1A152B'));
  set('--hypr-surface-alt', sanitizeColor(c.surfaceAlt, '#241C3A'));
  set('--hypr-text', sanitizeColor(c.text, '#F4F0FF'));
  set('--hypr-text-muted', sanitizeColor(c.textMuted, '#A79BC4'));
  set('--hypr-accent', sanitizeColor(c.accent, '#C9A7FF'));
  set('--hypr-accent-alt', sanitizeColor(c.accentAlt, '#8B5CF6'));
  set('--hypr-border', sanitizeColor(c.border, '#3A2E5C'));
  set('--hypr-border-active', sanitizeColor(c.borderActive, '#C9A7FF'));
  set('--hypr-danger', sanitizeColor(c.danger, '#FF6B8B'));
  set('--hypr-warning', sanitizeColor(c.warning, '#FFC46B'));
  set('--hypr-success', sanitizeColor(c.success, '#6BE6A8'));
  set('--hypr-info', sanitizeColor(c.info, '#6BC8FF'));
  const blur = clampNumber(theme.glass?.blur, 0, 80, 22);
  const opacity = clampNumber(theme.glass?.opacity, 0.2, 1, 0.6);
  const saturate = clampNumber(theme.glass?.saturate, 0.5, 3, 1.5);
  set('--hypr-glass-blur', `${blur}px`);
  set('--hypr-glass-opacity', String(opacity));
  set('--hypr-glass-saturate', String(saturate));
  set('--hypr-radius-pill', `${clampNumber(theme.radius?.pill, 0, 999, 999)}px`);
  set('--hypr-radius-window', `${clampNumber(theme.radius?.window, 0, 64, 16)}px`);
  set('--hypr-border-width', `${clampNumber(theme.borderWidth, 1, 8, 2)}px`);
  set('--hypr-gap-inner', `${clampNumber(theme.gaps?.inner, 0, 64, 8)}px`);
  set('--hypr-gap-outer', `${clampNumber(theme.gaps?.outer, 0, 128, 12)}px`);
  root.dataset.theme = sanitizeThemeId(theme.id) ?? 'cyber-lavender';
  root.style.colorScheme = theme.mode === 'light' ? 'light' : 'dark';
}

function applyDirection(rtl: boolean): void {
  document.documentElement.dir = rtl ? 'rtl' : 'ltr';
}

function clampNumber(value: unknown, min: number, max: number, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback;
  return Math.min(max, Math.max(min, value));
}

// ---------------------------------------------------------------------------
// State hydration
// ---------------------------------------------------------------------------

function hydrate(snapshot: StateSnapshot): void {
  app.version = snapshot.version;
  app.theme = snapshot.theme;
  if (Array.isArray(snapshot.themes) && snapshot.themes.length > 0) app.themes = snapshot.themes;
  app.locale = snapshot.locale;
  if (Array.isArray(snapshot.locales) && snapshot.locales.length > 0) app.locales = snapshot.locales;
  app.strings = snapshot.strings;
  app.config = snapshot.config;
  app.widgets = snapshot.widgets;
  app.layout = snapshot.layout;
  app.workspaces = snapshot.workspaces;
  app.activeWorkspace = snapshot.activeWorkspace;
  app.windows = snapshot.windows;
  app.metrics = snapshot.metrics;
  app.notifications = snapshot.notifications;
  app.launcher = snapshot.launcher;
  app.image = snapshot.image;
  app.uptimeSecs = snapshot.uptimeSecs;
  applyTheme(app.theme);
  const meta = app.locales.find((item) => item.code === app.locale);
  applyDirection(Boolean(meta?.rtl));
}

function pushHistory(metrics: Metrics): void {
  const cap = 64;
  const h = app.history;
  h.cpu = [...h.cpu, clampNumber(metrics.cpu, 0, 100, 0)].slice(-cap);
  h.ram = [...h.ram, clampNumber(metrics.ram?.percent, 0, 100, 0)].slice(-cap);
  h.gpu = [...h.gpu, clampNumber(metrics.gpu ?? 0, 0, 100, 0)].slice(-cap);
  h.net = [...h.net, clampNumber(metrics.net?.rxKbps ?? 0, 0, 100_000, 0)].slice(-cap);
}

// ---------------------------------------------------------------------------
// Command helpers
// ---------------------------------------------------------------------------

async function send(name: CommandName, args: Record<string, unknown> = {}): Promise<unknown | null> {
  if (!app.online) return null;
  const result = await client.command(name, args);
  if (!result.ok) {
    app.lastError = sanitizeText(result.error.message, 160);
    return null;
  }
  app.lastError = '';
  return result.data;
}

export async function refreshState(): Promise<void> {
  if (!app.online) return;
  try {
    const snapshot = await client.getState();
    hydrate(snapshot);
  } catch {
    app.lastError = 'Daemon unreachable';
  }
}

export async function setTheme(id: string): Promise<void> {
  const safeId = sanitizeThemeId(id);
  if (!safeId) return;
  const local = app.themes.find((theme) => theme.id === safeId);
  if (app.online) {
    const data = await send('theme.set', { id: safeId });
    const theme = (data as { theme?: Theme } | null)?.theme ?? local;
    if (theme) {
      app.theme = theme;
      applyTheme(theme);
    }
    return;
  }
  if (local) {
    app.theme = local;
    applyTheme(local);
  }
}

export async function cycleTheme(): Promise<void> {
  const themes = app.themes;
  if (themes.length === 0) return;
  const index = themes.findIndex((theme) => theme.id === app.theme.id);
  const next = themes[(index + 1 + themes.length) % themes.length];
  await setTheme(next.id);
}

export async function setLocale(code: string): Promise<void> {
  const safeCode = sanitizeLocaleCode(code);
  if (!safeCode) return;
  app.locale = safeCode;
  const meta = app.locales.find((item) => item.code === safeCode);
  applyDirection(Boolean(meta?.rtl));
  if (app.online) {
    await send('locale.set', { code: safeCode });
    await refreshState();
  }
}

export async function setLayout(mode: LayoutMode): Promise<void> {
  if (mode !== 'dwindle' && mode !== 'master') return;
  app.layout = { ...app.layout, mode };
  if (app.online) {
    await send('layout.set', { mode });
    await refreshState();
  }
}

export async function cycleLayout(): Promise<void> {
  await setLayout(app.layout.mode === 'dwindle' ? 'master' : 'dwindle');
}

export async function toggleTiling(): Promise<void> {
  app.layout = { ...app.layout, enabled: !app.layout.enabled };
  if (app.online) {
    await send('tiling.toggle');
    await refreshState();
  }
}

export async function toggleWidget(name: WidgetName, enabled: boolean): Promise<void> {
  if (!(WIDGET_NAMES as readonly string[]).includes(name)) return;
  app.widgets = { ...app.widgets, [name]: enabled };
  if (app.online) {
    await send('widget.toggle', { name, enabled });
    await refreshState();
  }
}

export async function clearNotifications(): Promise<void> {
  app.notifications = [];
  if (app.online) {
    await send('notification.clear');
  }
}

export async function launchEntry(id: string): Promise<void> {
  const safeId = sanitizeText(id, 100);
  if (!safeId) return;
  app.overlay = null;
  if (app.online) {
    await send('launcher.launch', { id: safeId });
  }
}

export async function switchWorkspace(id: number): Promise<void> {
  if (!Number.isInteger(id) || id < 1 || id > 64) return;
  app.activeWorkspace = id;
  app.workspaces = app.workspaces.map((ws) => ({ ...ws, active: ws.id === id }));
  if (app.online) {
    await send('workspace.switch', { id });
    await refreshState();
  }
}

export async function reloadConfig(): Promise<void> {
  if (app.online) {
    await send('config.reload');
    await refreshState();
  }
}

export async function setImage(dataUrl: string | null): Promise<void> {
  if (dataUrl === null || dataUrl === '') {
    app.image = null;
    app.config.widgetsConfig.image = null;
    return;
  }
  const safe = sanitizeDataUrl(dataUrl);
  if (!safe) return;
  app.image = safe;
  app.config.widgetsConfig.image = safe;
  if (app.online) {
    await send('widget.setImage', { dataUrl: safe });
  }
}

// Local-only visual sliders (gap and glass opacity preview).
export function previewGap(px: number): void {
  const value = clampNumber(px, 0, 32, 8);
  app.config.gaps.inner = value;
  app.config.tiling.gap = value;
  document.documentElement.style.setProperty('--hypr-gap-inner', `${value}px`);
}

export function previewOpacity(value: number): void {
  const opacity = clampNumber(value, 0.2, 1, 0.6);
  app.theme.glass.opacity = opacity;
  document.documentElement.style.setProperty('--hypr-glass-opacity', String(opacity));
}

export function setOverlay(name: OverlayName): void {
  app.overlay = app.overlay === name ? null : name;
}

export function closeOverlay(): void {
  app.overlay = null;
}

// ---------------------------------------------------------------------------
// Demo metrics ticker (offline fallback)
// ---------------------------------------------------------------------------

function demoTick(t: number): void {
  const wobble = (seed: number) => Math.sin(t / seed) * 0.5 + 0.5;
  const cpu = clampNumber(16 + 20 * wobble(7) + 8 * wobble(1.7) + (Math.random() * 4 - 2), 2, 99, 16);
  const ramPercent = clampNumber(54 + 6 * Math.sin(t / 23), 10, 95, 54);
  const totalMb = 32768;
  const gpu = clampNumber(10 + 38 * wobble(5.2) + (Math.random() * 3 - 1.5), 0, 99, 10);
  const tempC = clampNumber(48 + 7 * Math.sin(t / 11) + (Math.random() * 2 - 1), 30, 95, 48);
  const rx = Math.max(0, Math.round(280 + 620 * wobble(3.3) + (Math.random() * 60 - 30)));
  const tx = Math.max(0, Math.round(70 + 180 * wobble(4.1) + (Math.random() * 30 - 15)));
  const bands: number[] = [];
  for (let i = 0; i < 32; i++) {
    const fullness = 0.25 + 0.75 * wobble(1.2 + i * 0.11);
    bands.push(clampNumber(Math.abs(Math.sin(t * 1.3 + i * 0.42)) * fullness + Math.random() * 0.12, 0, 1, 0));
  }
  app.metrics = {
    cpu: round1(cpu),
    ram: { usedMb: Math.round((totalMb * ramPercent) / 100), totalMb, percent: round1(ramPercent) },
    gpu: round1(gpu),
    tempC: round1(tempC),
    battery: { percent: 86, charging: false },
    net: { rxKbps: rx, txKbps: tx },
    audioBands: bands,
    timestamp: Date.now(),
  };
  pushHistory(app.metrics);
}

function round1(value: number): number {
  return Math.round(value * 10) / 10;
}

function tick(): void {
  if (typeof document !== 'undefined' && document.hidden) return;
  const now = Math.floor(Date.now() / 1000);
  app.uptimeSecs += 1;
  if (!app.online) {
    demoTick(now);
  }
}

// ---------------------------------------------------------------------------
// Lifecycle
// ---------------------------------------------------------------------------

export async function initDaemon(): Promise<void> {
  if (initStarted) return;
  initStarted = true;
  applyTheme(app.theme);
  applyDirection(false);

  try {
    const snapshot = await client.getState();
    app.online = true;
    hydrate(snapshot);
    pushHistory(snapshot.metrics);
    eventUnsubscribe = client.subscribe({
      state: (payload) => {
        const snapshotPayload = payload as StateSnapshot;
        if (snapshotPayload && typeof snapshotPayload === 'object' && 'theme' in snapshotPayload) {
          hydrate(snapshotPayload);
        }
      },
      metrics: (payload) => {
        const metrics = payload as Metrics;
        if (metrics && typeof metrics === 'object' && typeof metrics.timestamp === 'number') {
          app.metrics = metrics;
          pushHistory(metrics);
        }
      },
      notification: (payload) => {
        const item = payload as NotificationItem;
        if (item && typeof item === 'object' && typeof item.title === 'string') {
          app.notifications = [...app.notifications, item].slice(-50);
        }
      },
      theme: (payload) => {
        const data = payload as Theme | { theme?: Theme };
        const theme = (data as { theme?: Theme }).theme ?? (data as Theme);
        if (theme && typeof theme === 'object' && theme.colors) {
          app.theme = theme;
          applyTheme(theme);
        }
      },
      config: () => {
        void refreshState();
      },
    });
  } catch {
    app.online = false;
    demoTick(Math.floor(Date.now() / 1000));
  }

  tickTimer = setInterval(tick, 1000);
}

export function disposeDaemon(): void {
  if (eventUnsubscribe) {
    eventUnsubscribe();
    eventUnsubscribe = null;
  }
  if (tickTimer !== null) {
    clearInterval(tickTimer);
    tickTimer = null;
  }
  initStarted = false;
}

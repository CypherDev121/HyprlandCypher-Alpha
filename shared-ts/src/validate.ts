/**
 * Runtime validators for untrusted JSON (themes, config, locales, state snapshots, responses).
 * Every validator returns a fresh object made only of checked, sanitized values.
 */

import {
  LAYOUT_MODES,
  NOTIFICATION_LEVELS,
  THEME_COLOR_KEYS,
  WIDGET_NAMES,
  defaultConfig,
  defaultMetrics,
  defaultWidgets,
  type ApiResponse,
  type CommandName,
  type Config,
  type LauncherEntry,
  type LocaleFile,
  type LocaleMeta,
  type Metrics,
  type NotificationItem,
  type StateSnapshot,
  type Theme,
  type ThemeColors,
  type WidgetName,
  type WindowInfo,
  type WorkspaceInfo,
} from './types.ts';
import { isSafeTranslationValue, sanitizeColor, sanitizeLocaleCode, sanitizeText, sanitizeThemeId, sanitizeUrl } from './sanitize.ts';

export type ValidationErrorCode = 'INVALID_TYPE' | 'INVALID_VALUE' | 'MISSING_FIELD' | 'OUT_OF_RANGE' | 'TOO_LARGE';

export class ValidationError extends Error {
  readonly code: ValidationErrorCode;
  constructor(code: ValidationErrorCode, message: string) {
    super(message);
    this.name = 'ValidationError';
    this.code = code;
  }
}

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function expectRecord(value: unknown, field: string): Record<string, unknown> {
  if (!isRecord(value)) throw new ValidationError('INVALID_TYPE', `"${field}" must be an object`);
  return value;
}

function recordOr(value: unknown, field: string): Record<string, unknown> {
  return isRecord(value) ? value : expectRecord(undefined, field);
}

function clampNumber(value: unknown, field: string, min: number, max: number, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback;
  const clamped = Math.min(max, Math.max(min, value));
  return clamped;
}

function numberInRange(value: unknown, field: string, min: number, max: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    throw new ValidationError('INVALID_TYPE', `"${field}" must be a number`);
  }
  if (value < min || value > max) {
    throw new ValidationError('OUT_OF_RANGE', `"${field}" must be between ${min} and ${max}`);
  }
  return value;
}

function boolField(value: unknown, field: string, fallback: boolean): boolean {
  return typeof value === 'boolean' ? value : fallback;
}

function shortText(value: unknown, field: string, fallback: string, maxLen = 80): string {
  if (typeof value !== 'string') return fallback;
  const clean = sanitizeText(value, maxLen);
  return clean.length > 0 ? clean : fallback;
}

// ---------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------

export function validateThemeColors(raw: unknown): ThemeColors {
  const src = isRecord(raw) ? raw : {};
  const colors = {} as ThemeColors;
  for (const key of THEME_COLOR_KEYS) {
    colors[key] = sanitizeColor(src[key]);
  }
  return colors;
}

export function validateTheme(raw: unknown): Theme {
  const src = expectRecord(raw, 'theme');
  const id = sanitizeThemeId(src.id);
  if (!id) throw new ValidationError('INVALID_VALUE', '"id" must match ^[a-z0-9-]{1,40}$');
  const name = sanitizeText(src.name, 60);
  if (!name) throw new ValidationError('MISSING_FIELD', '"name" is required');
  const colors = validateThemeColors(src.colors);
  const glass = isRecord(src.glass) ? src.glass : {};
  const radius = isRecord(src.radius) ? src.radius : {};
  const gaps = isRecord(src.gaps) ? src.gaps : {};
  return {
    id,
    name,
    author: shortText(src.author, 'author', 'Unknown', 60),
    mode: src.mode === 'light' ? 'light' : 'dark',
    colors,
    glass: {
      blur: clampNumber(glass.blur, 'glass.blur', 0, 64, 20),
      opacity: clampNumber(glass.opacity, 'glass.opacity', 0, 1, 0.62),
      saturate: clampNumber(glass.saturate, 'glass.saturate', 0, 4, 1.5),
    },
    radius: {
      pill: clampNumber(radius.pill, 'radius.pill', 0, 999, 999),
      window: clampNumber(radius.window, 'radius.window', 0, 48, 18),
    },
    borderWidth: clampNumber(src.borderWidth, 'borderWidth', 0, 8, 1),
    gaps: {
      inner: clampNumber(gaps.inner, 'gaps.inner', 0, 64, 8),
      outer: clampNumber(gaps.outer, 'gaps.outer', 0, 64, 12),
    },
  };
}

// ---------------------------------------------------------------------------
// Config
// ---------------------------------------------------------------------------

function stringArray(value: unknown, maxItems = 200, maxLen = 120): string[] {
  if (!Array.isArray(value)) return [];
  const out: string[] = [];
  for (const item of value.slice(0, maxItems)) {
    if (typeof item === 'string' && !/[<>]/.test(item)) {
      const clean = sanitizeText(item, maxLen);
      if (clean) out.push(clean);
    }
  }
  return out;
}

/** Accept a base64 PNG/JPEG/WebP data URL, an http(s) URL or a plain local path. */
function sanitizeImageValue(raw: string): string | null {
  if (raw.length === 0) return null;
  if (/^data:image\/(?:png|jpeg|webp);base64,[A-Za-z0-9+/]+={0,2}$/.test(raw)) return raw;
  const url = sanitizeUrl(raw);
  if (url.length > 0) return url;
  if (/^[A-Za-z0-9 _./\\:-]{1,260}$/.test(raw) && !raw.includes('..')) return raw;
  return null;
}

function clampedConfig(raw: unknown): Config {
  const base = defaultConfig();
  const src = isRecord(raw) ? raw : {};
  const bar = isRecord(src.bar) ? src.bar : {};
  const gaps = isRecord(src.gaps) ? src.gaps : {};
  const border = isRecord(src.border) ? src.border : {};
  const tiling = isRecord(src.tiling) ? src.tiling : {};
  const hotkeys = isRecord(src.hotkeys) ? src.hotkeys : {};
  const widgets = isRecord(src.widgets) ? src.widgets : {};
  const wc = isRecord(src.widgetsConfig) ? src.widgetsConfig : {};
  const server = isRecord(src.server) ? src.server : {};
  const notifications = isRecord(src.notifications) ? src.notifications : {};

  const widgetFlags = defaultWidgets();
  for (const name of WIDGET_NAMES) {
    if (typeof widgets[name] === 'boolean') widgetFlags[name] = widgets[name] as boolean;
  }

  const mode = typeof tiling.mode === 'string' && (LAYOUT_MODES as readonly string[]).includes(tiling.mode)
    ? (tiling.mode as Config['tiling']['mode'])
    : base.tiling.mode;

  const workspaceRules = Array.isArray(src.workspaceRules)
    ? src.workspaceRules
        .slice(0, 200)
        .filter(isRecord)
        .map((rule) => ({
          process: shortText(rule.process, 'process', ''),
          workspace: Math.round(clampNumber(rule.workspace, 'workspace', 1, 99, 1)),
        }))
        .filter((rule) => rule.process.length > 0)
    : base.workspaceRules;

  const scratchpads = Array.isArray(src.scratchpads)
    ? src.scratchpads
        .slice(0, 200)
        .filter(isRecord)
        .map((rule) => ({
          hotkey: shortText(rule.hotkey, 'hotkey', '', 40),
          process: shortText(rule.process, 'process', '', 120),
        }))
        .filter((rule) => rule.hotkey.length > 0 && rule.process.length > 0)
    : base.scratchpads;

  const imageRaw = typeof wc.image === 'string' ? sanitizeText(wc.image, 2_000_000) : '';
  const image = sanitizeImageValue(imageRaw);

  return {
    theme: sanitizeThemeId(src.theme) ?? base.theme,
    locale: sanitizeLocaleCode(src.locale) ?? base.locale,
    bar: {
      height: Math.round(clampNumber(bar.height, 'bar.height', 32, 96, base.bar.height)),
      top: Math.round(clampNumber(bar.top, 'bar.top', 0, 200, base.bar.top)),
      margin: Math.round(clampNumber(bar.margin, 'bar.margin', 0, 200, base.bar.margin)),
      monitor: shortText(bar.monitor, 'monitor', base.bar.monitor, 40),
    },
    gaps: {
      inner: Math.round(clampNumber(gaps.inner, 'gaps.inner', 0, 64, base.gaps.inner)),
      outer: Math.round(clampNumber(gaps.outer, 'gaps.outer', 0, 64, base.gaps.outer)),
    },
    border: {
      width: Math.round(clampNumber(border.width, 'border.width', 0, 8, base.border.width)),
      activeColor: sanitizeColor(border.activeColor, base.border.activeColor),
    },
    tiling: {
      enabled: boolField(tiling.enabled, 'tiling.enabled', base.tiling.enabled),
      mode,
      masterRatio: clampNumber(tiling.masterRatio, 'tiling.masterRatio', 0.2, 0.9, base.tiling.masterRatio),
      gap: Math.round(clampNumber(tiling.gap, 'tiling.gap', 0, 64, base.tiling.gap)),
      pollMs: Math.round(clampNumber(tiling.pollMs, 'tiling.pollMs', 50, 5000, base.tiling.pollMs)),
    },
    floatRules: Array.isArray(src.floatRules) ? stringArray(src.floatRules) : base.floatRules,
    workspaceRules,
    scratchpads,
    hotkeys: {
      reload: shortText(hotkeys.reload, 'hotkeys.reload', base.hotkeys.reload, 60),
      launcher: shortText(hotkeys.launcher, 'hotkeys.launcher', base.hotkeys.launcher, 60),
      cycleLayout: shortText(hotkeys.cycleLayout, 'hotkeys.cycleLayout', base.hotkeys.cycleLayout, 60),
      toggleTiling: shortText(hotkeys.toggleTiling, 'hotkeys.toggleTiling', base.hotkeys.toggleTiling, 60),
      workspacePrefix: shortText(hotkeys.workspacePrefix, 'hotkeys.workspacePrefix', base.hotkeys.workspacePrefix, 60),
    },
    widgets: widgetFlags,
    widgetsConfig: {
      image,
      cavaSensitivity: clampNumber(wc.cavaSensitivity, 'cavaSensitivity', 0.1, 8, base.widgetsConfig.cavaSensitivity),
      matrixDensity: Math.round(clampNumber(wc.matrixDensity, 'matrixDensity', 10, 200, base.widgetsConfig.matrixDensity)),
      btopIntervalMs: Math.round(clampNumber(wc.btopIntervalMs, 'btopIntervalMs', 200, 10_000, base.widgetsConfig.btopIntervalMs)),
    },
    server: {
      port: Math.round(clampNumber(server.port, 'server.port', 1024, 65535, base.server.port)),
    },
    notifications: {
      max: Math.round(clampNumber(notifications.max, 'notifications.max', 1, 100, base.notifications.max)),
    },
  };
}

/** Validate an untrusted config object; invalid values are clamped or replaced by defaults. */
export function validateConfig(raw: unknown, _fallbacks: Partial<Config> = {}): Config {
  return clampedConfig(raw);
}

// ---------------------------------------------------------------------------
// Locale files
// ---------------------------------------------------------------------------

export function validateLocaleFile(raw: unknown): LocaleFile {
  const src = expectRecord(raw, 'locale');
  const metaRaw = expectRecord(src.meta, 'meta');
  const code = sanitizeLocaleCode(metaRaw.code);
  if (!code) throw new ValidationError('INVALID_VALUE', '"meta.code" must be a locale code');
  const name = sanitizeText(metaRaw.name, 80);
  const nativeName = sanitizeText(metaRaw.nativeName, 80);
  if (!name || !nativeName) throw new ValidationError('MISSING_FIELD', '"meta.name" and "meta.nativeName" are required');
  if (typeof metaRaw.rtl !== 'boolean') throw new ValidationError('INVALID_TYPE', '"meta.rtl" must be a boolean');
  const meta: LocaleMeta = { code, name, nativeName, rtl: metaRaw.rtl };

  const stringsRaw = expectRecord(src.strings, 'strings');
  const keys = Object.keys(stringsRaw);
  if (keys.length > 500) throw new ValidationError('TOO_LARGE', 'Too many translation keys (max 500)');
  const strings: Record<string, string> = {};
  for (const key of keys) {
    if (!/^[a-zA-Z0-9._-]{1,80}$/.test(key)) throw new ValidationError('INVALID_VALUE', `Invalid key "${key.slice(0, 40)}"`);
    const value = stringsRaw[key];
    if (!isSafeTranslationValue(value)) {
      throw new ValidationError('INVALID_VALUE', `Invalid translation for "${key}"`);
    }
    strings[key] = (value as string).trim();
  }
  if (Object.keys(strings).length === 0) throw new ValidationError('MISSING_FIELD', '"strings" must not be empty');
  return { meta, strings };
}

// ---------------------------------------------------------------------------
// Runtime state
// ---------------------------------------------------------------------------

function validateWindow(raw: Record<string, unknown>): WindowInfo {
  const rect = isRecord(raw.rect) ? raw.rect : {};
  return {
    id: typeof raw.id === 'number' && Number.isFinite(raw.id) ? Math.trunc(raw.id) : 0,
    title: sanitizeText(raw.title, 300),
    process: sanitizeText(raw.process, 120),
    workspace: Math.trunc(clampNumber(raw.workspace, 'workspace', 1, 99, 1)),
    floating: raw.floating === true,
    focused: raw.focused === true,
    rect: {
      x: Math.round(clampNumber(rect.x, 'x', -100_000, 100_000, 0)),
      y: Math.round(clampNumber(rect.y, 'y', -100_000, 100_000, 0)),
      w: Math.round(clampNumber(rect.w, 'w', 0, 100_000, 0)),
      h: Math.round(clampNumber(rect.h, 'h', 0,100_000, 0)),
    },
  };
}

function validateWorkspace(raw: Record<string, unknown>, index: number): WorkspaceInfo {
  return {
    id: Math.trunc(clampNumber(raw.id, 'id', 1, 99, index + 1)),
    name: shortText(raw.name, 'name', String(index + 1), 40),
    active: raw.active === true,
    windows: Math.trunc(clampNumber(raw.windows, 'windows', 0, 10_000, 0)),
  };
}

function validateMetrics(raw: unknown): Metrics {
  if (!isRecord(raw)) return defaultMetrics();
  const ram = isRecord(raw.ram) ? raw.ram : {};
  const net = isRecord(raw.net) ? raw.net : {};
  const battery = isRecord(raw.battery)
    ? {
        percent: Math.round(clampNumber(raw.battery.percent, 'battery.percent', 0, 100, 0)),
        charging: raw.battery.charging === true,
      }
    : null;
  const bands = Array.isArray(raw.audioBands)
    ? raw.audioBands.slice(0, 32).map((band) => clampNumber(band, 'band', 0, 1, 0))
    : [];
  return {
    cpu: clampNumber(raw.cpu, 'cpu', 0, 100, 0),
    ram: {
      usedMb: Math.max(0, clampNumber(ram.usedMb, 'ram.usedMb', 0, 10_000_000, 0)),
      totalMb: Math.max(0, clampNumber(ram.totalMb, 'ram.totalMb', 0, 10_000_000, 0)),
      percent: clampNumber(ram.percent, 'ram.percent', 0, 100, 0),
    },
    gpu: raw.gpu === null || raw.gpu === undefined ? null : clampNumber(raw.gpu, 'gpu', 0, 100, 0),
    tempC: raw.tempC === null || raw.tempC === undefined ? null : clampNumber(raw.tempC, 'tempC', -100, 200, 0),
    battery,
    net: {
      rxKbps: Math.max(0, clampNumber(net.rxKbps, 'net.rxKbps', 0, 10_000_000, 0)),
      txKbps: Math.max(0, clampNumber(net.txKbps, 'net.txKbps', 0, 10_000_000, 0)),
    },
    audioBands: bands,
    timestamp: Math.max(0, clampNumber(raw.timestamp, 'timestamp', 0, Number.MAX_SAFE_INTEGER, 0)),
  };
}

function validateNotification(raw: Record<string, unknown>): NotificationItem {
  return {
    id: shortText(raw.id, 'id', '0', 64),
    title: sanitizeText(raw.title, 200),
    body: sanitizeText(raw.body, 2000),
    level: typeof raw.level === 'string' && (NOTIFICATION_LEVELS as readonly string[]).includes(raw.level)
      ? (raw.level as NotificationItem['level'])
      : 'info',
    time: Math.max(0, clampNumber(raw.time, 'time', 0, Number.MAX_SAFE_INTEGER, 0)),
    read: raw.read === true,
  };
}

function validateLauncherEntry(raw: Record<string, unknown>, index: number): LauncherEntry {
  return {
    id: shortText(raw.id, 'id', `app-${index}`, 100),
    name: sanitizeText(raw.name, 100),
    exec: sanitizeText(raw.exec, 300),
    icon: sanitizeText(raw.icon, 60),
    category: sanitizeText(raw.category, 60),
  };
}

export function validateStateSnapshot(raw: unknown): StateSnapshot {
  const src = expectRecord(raw, 'state');
  const config = clampedConfig(src.config);
  const themes = Array.isArray(src.themes)
    ? src.themes.slice(0, 100).flatMap((item) => {
        try {
          return [validateTheme(item)];
        } catch {
          return [];
        }
      })
    : [];
  let theme: Theme;
  try {
    theme = validateTheme(src.theme);
  } catch {
    theme = themes[0] ?? validateTheme({ id: 'cyber-lavender', name: 'Cyber Lavender', colors: {} });
  }
  const locales = Array.isArray(src.locales)
    ? src.locales.slice(0, 300).flatMap((item) => {
        if (!isRecord(item)) return [];
        const code = sanitizeLocaleCode(item.code);
        if (!code) return [];
        return [{
          code,
          name: shortText(item.name, 'name', code, 80),
          nativeName: shortText(item.nativeName, 'nativeName', code, 80),
          rtl: item.rtl === true,
        }];
      })
    : [];
  const strings: Record<string, string> = {};
  if (isRecord(src.strings)) {
    for (const [key, value] of Object.entries(src.strings).slice(0, 500)) {
      if (isSafeTranslationValue(value)) strings[key] = (value as string).trim();
    }
  }
  const widgets = defaultWidgets();
  if (isRecord(src.widgets)) {
    for (const name of WIDGET_NAMES) {
      if (typeof src.widgets[name] === 'boolean') widgets[name] = src.widgets[name] as boolean;
    }
  }
  const layoutRaw = isRecord(src.layout) ? src.layout : {};
  const windows = Array.isArray(src.windows)
    ? src.windows.slice(0, 500).filter(isRecord).map(validateWindow)
    : [];
  const workspaces = Array.isArray(src.workspaces)
    ? src.workspaces.slice(0, 99).filter(isRecord).map(validateWorkspace)
    : [];
  const notifications = Array.isArray(src.notifications)
    ? src.notifications.slice(0, 200).filter(isRecord).map(validateNotification)
    : [];
  const launcher = Array.isArray(src.launcher)
    ? src.launcher.slice(0, 500).filter(isRecord).map(validateLauncherEntry)
    : [];
  const image = typeof src.image === 'string' && /^data:image\/(?:png|jpeg|webp);base64,[A-Za-z0-9+/]+={0,2}$/.test(src.image) ? src.image : null;

  return {
    version: shortText(src.version, 'version', '0.1.0', 20),
    theme,
    themes: themes.length > 0 ? themes : [theme],
    locale: sanitizeLocaleCode(src.locale) ?? 'en',
    locales,
    strings,
    config,
    widgets,
    layout: {
      enabled: boolField(layoutRaw.enabled, 'layout.enabled', config.tiling.enabled),
      mode: typeof layoutRaw.mode === 'string' && (LAYOUT_MODES as readonly string[]).includes(layoutRaw.mode)
        ? (layoutRaw.mode as LayoutConfigMode)
        : config.tiling.mode,
      masterRatio: clampNumber(layoutRaw.masterRatio, 'layout.masterRatio', 0.2, 0.9, config.tiling.masterRatio),
      gap: Math.round(clampNumber(layoutRaw.gap, 'layout.gap', 0, 64, config.tiling.gap)),
    },
    workspaces,
    activeWorkspace: Math.trunc(clampNumber(src.activeWorkspace, 'activeWorkspace', 1, 99, 1)),
    windows,
    metrics: validateMetrics(src.metrics),
    notifications,
    launcher,
    image,
    uptimeSecs: Math.max(0, clampNumber(src.uptimeSecs, 'uptimeSecs', 0, Number.MAX_SAFE_INTEGER, 0)),
  };
}

type LayoutConfigMode = Config['tiling']['mode'];

// ---------------------------------------------------------------------------
// Command responses
// ---------------------------------------------------------------------------

export function validateCommandResponse(command: CommandName, raw: unknown): ApiResponse<unknown> {
  if (!isRecord(raw)) {
    return { ok: false, error: { code: 'INVALID_RESPONSE', message: 'Response must be a JSON object' } };
  }
  if (raw.ok === true) {
    const data = raw.data;
    if (command === 'state.get') {
      return { ok: true, data: validateStateSnapshot(data) };
    }
    return { ok: true, data };
  }
  if (raw.ok === false && isRecord(raw.error)) {
    const code = typeof raw.error.code === 'string' ? raw.error.code : 'INTERNAL';
    const message = sanitizeText(raw.error.message, 300) || 'Request failed';
    const allowed = ['UNKNOWN_COMMAND', 'INVALID_ARGS', 'NOT_FOUND', 'RATE_LIMITED', 'INTERNAL'] as const;
    const safeCode = (allowed as readonly string[]).includes(code) ? (code as (typeof allowed)[number]) : 'INTERNAL';
    return { ok: false, error: { code: safeCode, message } };
  }
  return { ok: false, error: { code: 'INVALID_RESPONSE', message: 'Malformed response envelope' } };
}

export type { WidgetName };

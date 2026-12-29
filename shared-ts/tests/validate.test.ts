import { describe, expect, it } from 'bun:test';
import {
  ValidationError,
  isRecord,
  validateCommandResponse,
  validateConfig,
  validateLocaleFile,
  validateStateSnapshot,
  validateTheme,
} from '../src/validate.ts';
import { DEFAULT_THEME, defaultConfig } from '../src/types.ts';
import { resolve } from 'node:path';

const themePath = resolve(import.meta.dir, '..', '..', 'themes', 'cyber-lavender.json');
const enPath = resolve(import.meta.dir, '..', '..', 'locales', 'en.json');

describe('isRecord', () => {
  it('accepts plain objects only', () => {
    expect(isRecord({})).toBe(true);
    expect(isRecord([])).toBe(false);
    expect(isRecord(null)).toBe(false);
    expect(isRecord('x')).toBe(false);
  });
});

describe('validateTheme', () => {
  it('accepts the default theme', () => {
    const theme = validateTheme(DEFAULT_THEME);
    expect(theme.id).toBe('cyber-lavender');
    expect(theme.colors.accent).toBe('#C9A7FF');
    expect(theme.glass.opacity).toBe(0.62);
  });

  it('falls back on malicious colors instead of passing them through', () => {
    const theme = validateTheme({
      ...DEFAULT_THEME,
      colors: { ...DEFAULT_THEME.colors, accent: 'red;background:url(x)', bg: 'expression(alert(1))' },
    });
    expect(theme.colors.accent).toBe('#C9A7FF');
    expect(theme.colors.bg).toBe('#C9A7FF');
  });

  it('clamps numeric fields and sanitizes text', () => {
    const theme = validateTheme({
      ...DEFAULT_THEME,
      name: '  My   Theme\u0000 ',
      glass: { blur: 900, opacity: 5, saturate: -2 },
      radius: { pill: -10, window: 1000 },
      borderWidth: 99,
    });
    expect(theme.name).toBe('My Theme');
    expect(theme.glass.blur).toBe(64);
    expect(theme.glass.opacity).toBe(1);
    expect(theme.glass.saturate).toBe(0);
    expect(theme.radius.pill).toBe(0);
    expect(theme.radius.window).toBe(48);
    expect(theme.borderWidth).toBe(8);
  });

  it('rejects missing or invalid ids and names', () => {
    expect(() => validateTheme({ ...DEFAULT_THEME, id: 'Bad Id' })).toThrow(ValidationError);
    expect(() => validateTheme({ ...DEFAULT_THEME, id: '../x' })).toThrow(ValidationError);
    expect(() => validateTheme({ ...DEFAULT_THEME, name: '   ' })).toThrow(ValidationError);
    expect(() => validateTheme('nope')).toThrow(ValidationError);
    expect(() => validateTheme(null)).toThrow(ValidationError);
  });
});

describe('validateConfig', () => {
  it('returns defaults for empty input', () => {
    const config = validateConfig({});
    expect(config).toEqual(defaultConfig());
  });

  it('clamps out-of-range values and rejects bad enums', () => {
    const config = validateConfig({
      theme: 'Bad Theme!',
      locale: 'english',
      bar: { height: 5000, top: -5, margin: 999, monitor: '' },
      border: { width: 100, activeColor: 'url(x)' },
      tiling: { enabled: 'yes', mode: 'spiral', masterRatio: 10, gap: -1, pollMs: 1 },
      gaps: { inner: 999, outer: -50 },
      widgets: { clock: false, matrix: 'on', evil: true },
      server: { port: 1 },
      notifications: { max: 0 },
      workspaceRules: [{ process: 'explorer', workspace: 500 }, 'junk', { process: '  ', workspace: 2 }],
      floatRules: ['Settings', 42, '<b>x</b>'],
      widgetsConfig: { cavaSensitivity: 100, matrixDensity: 1, btopIntervalMs: 999999, image: 'data:image/png;base64,AAAA' },
    });
    expect(config.theme).toBe('cyber-lavender');
    expect(config.locale).toBe('en');
    expect(config.bar.height).toBe(96);
    expect(config.bar.top).toBe(0);
    expect(config.bar.margin).toBe(200);
    expect(config.bar.monitor).toBe('primary');
    expect(config.border.width).toBe(8);
    expect(config.border.activeColor).toBe('#C9A7FF');
    expect(config.tiling.enabled).toBe(true);
    expect(config.tiling.mode).toBe('dwindle');
    expect(config.tiling.masterRatio).toBe(0.9);
    expect(config.tiling.gap).toBe(0);
    expect(config.tiling.pollMs).toBe(50);
    expect(config.gaps.inner).toBe(64);
    expect(config.gaps.outer).toBe(0);
    expect(config.widgets.clock).toBe(false);
    expect(config.widgets.matrix).toBe(false);
    expect(config.server.port).toBe(1024);
    expect(config.notifications.max).toBe(1);
    expect(config.workspaceRules).toEqual([{ process: 'explorer', workspace: 99 }]);
    expect(config.floatRules).toEqual(['Settings']);
    expect(config.widgetsConfig.cavaSensitivity).toBe(8);
    expect(config.widgetsConfig.matrixDensity).toBe(10);
    expect(config.widgetsConfig.btopIntervalMs).toBe(10_000);
    expect(config.widgetsConfig.image).toBe('data:image/png;base64,AAAA');
  });

  it('removes unsafe image values', () => {
    expect(validateConfig({ widgetsConfig: { image: 'javascript:alert(1)' } }).widgetsConfig.image).toBeNull();
    expect(validateConfig({ widgetsConfig: { image: 'data:text/html;base64,PHNjcmlwdD4=' } }).widgetsConfig.image).toBeNull();
    expect(validateConfig({ widgetsConfig: { image: 'https://example.com/a.png' } }).widgetsConfig.image).toBe('https://example.com/a.png');
    expect(validateConfig({ widgetsConfig: { image: 'C:/Users/me/avatar.png' } }).widgetsConfig.image).toBe('C:/Users/me/avatar.png');
    expect(validateConfig({ widgetsConfig: { image: '../secret.png' } }).widgetsConfig.image).toBeNull();
    expect(validateConfig({ widgetsConfig: { image: '' } }).widgetsConfig.image).toBeNull();
  });

  it('limits array sizes', () => {
    const many = Array.from({ length: 5000 }, (_, i) => `app-${i}`);
    const config = validateConfig({ floatRules: many });
    expect(config.floatRules.length).toBeLessThanOrEqual(200);
  });
});

describe('validateLocaleFile', () => {
  it('accepts the real en.json file', async () => {
    const raw = await Bun.file(enPath).json();
    const locale = validateLocaleFile(raw);
    expect(locale.meta.code).toBe('en');
    expect(locale.meta.rtl).toBe(false);
    expect(locale.strings['app.name']).toBe('HyprlandCypher');
    expect(Object.keys(locale.strings).length).toBeGreaterThan(30);
  });

  it('rejects markup values, bad keys and missing fields', () => {
    const base = { meta: { code: 'fr', name: 'French', nativeName: 'Français', rtl: false }, strings: { 'app.name': 'HyprlandCypher' } };
    expect(validateLocaleFile(base).meta.code).toBe('fr');
    expect(() => validateLocaleFile({ ...base, strings: { 'app.name': '<b>x</b>' } })).toThrow(ValidationError);
    expect(() => validateLocaleFile({ ...base, strings: { 'bad key!': 'x' } })).toThrow(ValidationError);
    expect(() => validateLocaleFile({ ...base, strings: {} })).toThrow(ValidationError);
    expect(() => validateLocaleFile({ ...base, meta: { ...base.meta, rtl: 'no' } })).toThrow(ValidationError);
    expect(() => validateLocaleFile({ ...base, meta: { ...base.meta, code: 'french' } })).toThrow(ValidationError);
  });

  it('rejects more than 500 keys', () => {
    const strings: Record<string, string> = {};
    for (let i = 0; i < 501; i += 1) strings[`k${i}`] = 'v';
    const base = { meta: { code: 'fr', name: 'French', nativeName: 'Français', rtl: false }, strings };
    expect(() => validateLocaleFile(base)).toThrow(ValidationError);
  });
});

describe('validateStateSnapshot', () => {
  it('sanitizes an untrusted snapshot', () => {
    const snapshot = validateStateSnapshot({
      version: '0.1.0',
      theme: { id: 'nord', name: 'Nord', colors: { accent: 'url(x)' } },
      themes: [{ id: 'nord', name: 'Nord', colors: {} }, { bad: true }],
      locale: 'xx-BAD-TOKEN',
      locales: [{ code: 'en', name: 'English', nativeName: 'English', rtl: false }, { code: '<x>' }],
      strings: { 'app.name': 'HyprlandCypher', evil: '<script>' },
      widgets: { clock: false, cava: true },
      windows: [{ id: 5, title: '<img onerror=x>', process: 'notepad', workspace: 999, floating: 1, rect: { x: 1, y: 2, w: 3, h: 4 } }],
      workspaces: [{ id: 1, name: 'one', active: true, windows: 2 }],
      metrics: { cpu: 250, ram: { usedMb: 100, totalMb: 200, percent: 50 }, gpu: null, tempC: 55, battery: { percent: 80, charging: true }, net: { rxKbps: 1, txKbps: 2 }, audioBands: [0.1, 9], timestamp: 5 },
      notifications: [{ id: 'n1', title: 'Hi', body: 'There', level: 'weird', time: 1, read: false }],
      launcher: [{ id: 'a', name: 'App', exec: 'app.exe', icon: 'x', category: 'Utility' }],
      image: 'data:image/svg+xml;base64,PHN2Zz4=',
      uptimeSecs: 12,
    });
    expect(snapshot.locale).toBe('en');
    expect(snapshot.strings['app.name']).toBe('HyprlandCypher');
    expect('evil' in snapshot.strings).toBe(false);
    expect(snapshot.theme.colors.accent).toBe('#C9A7FF');
    expect(snapshot.themes).toHaveLength(1);
    expect(snapshot.locales).toHaveLength(1);
    expect(snapshot.widgets.clock).toBe(false);
    expect(snapshot.widgets.matrix).toBe(false);
    expect(snapshot.windows[0]?.workspace).toBe(99);
    expect(snapshot.windows[0]?.floating).toBe(false);
    expect(snapshot.metrics.cpu).toBe(100);
    expect(snapshot.metrics.audioBands).toEqual([0.1, 1]);
    expect(snapshot.notifications[0]?.level).toBe('info');
    expect(snapshot.image).toBeNull();
  });

  it('throws on non-object input', () => {
    expect(() => validateStateSnapshot('x')).toThrow(ValidationError);
  });
});

describe('validateCommandResponse', () => {
  it('validates envelopes', () => {
    expect(validateCommandResponse('state.get', { ok: true, data: { version: '0.1.0' } })).toMatchObject({ ok: true });
    expect(validateCommandResponse('daemon.status', { ok: true, data: { pid: 1 } })).toEqual({ ok: true, data: { pid: 1 } });
    expect(validateCommandResponse('theme.set', { ok: false, error: { code: 'NOT_FOUND', message: 'missing' } })).toEqual({
      ok: false,
      error: { code: 'NOT_FOUND', message: 'missing' },
    });
    expect(validateCommandResponse('theme.set', { ok: false, error: { code: 'HACK', message: '<b>x</b>' } })).toEqual({
      ok: false,
      error: { code: 'INTERNAL', message: '<b>x</b>' },
    });
    expect(validateCommandResponse('theme.set', 'nope')).toMatchObject({ ok: false });
    expect(validateCommandResponse('theme.set', { ok: true, data: null, extra: true })).toEqual({ ok: true, data: null });
  });
});

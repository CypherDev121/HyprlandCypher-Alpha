import { describe, expect, it } from 'bun:test';
import {
  API_BASE,
  COMMAND_NAMES,
  COMMAND_WHITELIST,
  CSP_POLICY,
  DEFAULT_PORT,
  isAllowedCommand,
  validateCommand,
} from '../src/protocol.ts';

const PNG_DATA_URL = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUg==';

const VALID_ARGS: Record<string, Record<string, unknown>> = {
  'state.get': {},
  'daemon.status': {},
  'daemon.quit': {},
  'config.reload': {},
  'theme.list': {},
  'theme.set': { id: 'cyber-lavender' },
  'locale.list': {},
  'locale.set': { code: 'pt-BR' },
  'layout.set': { mode: 'dwindle' },
  'layout.cycle': {},
  'tiling.toggle': {},
  'tile.now': {},
  'window.list': {},
  'window.focus': { id: 1234 },
  'window.close': { id: 1234 },
  'workspace.switch': { id: 2 },
  'scratchpad.toggle': { slot: 1 },
  'widget.toggle': { name: 'clock', enabled: true },
  'widget.setImage': { dataUrl: PNG_DATA_URL },
  notify: { title: 'Build done', body: 'All tests passed', level: 'info' },
  'notification.clear': {},
  'launcher.query': { query: 'fire' },
  'launcher.launch': { id: 'firefox' },
  'audio.levels': {},
};

describe('protocol constants', () => {
  it('has the documented whitelist size and helpers', () => {
    expect(COMMAND_NAMES).toHaveLength(24);
    expect(COMMAND_WHITELIST.size).toBe(24);
    expect(API_BASE).toBe('/api/v1');
    expect(DEFAULT_PORT).toBe(47820);
    expect(isAllowedCommand('theme.set')).toBe(true);
    expect(isAllowedCommand('shell.exec')).toBe(false);
    expect(isAllowedCommand('__proto__')).toBe(false);
    expect(isAllowedCommand(123)).toBe(false);
  });

  it('defines a strict CSP', () => {
    expect(CSP_POLICY).toContain("default-src 'self'");
    expect(CSP_POLICY).toContain("object-src 'none'");
    expect(CSP_POLICY).toContain("base-uri 'none'");
    expect(CSP_POLICY).not.toContain('unsafe-eval');
    expect(CSP_POLICY).not.toContain('*');
  });
});

describe('validateCommand', () => {
  it('accepts valid arguments for every whitelisted command', () => {
    for (const name of COMMAND_NAMES) {
      const result = validateCommand(name, VALID_ARGS[name]);
      expect(result.ok).toBe(true);
    }
  });

  it('rejects unknown commands', () => {
    const result = validateCommand('shell.exec', { cmd: 'calc' });
    expect(result.ok).toBe(false);
    if (!result.ok) expect(result.code).toBe('UNKNOWN_COMMAND');
    expect(validateCommand('constructor', {}).ok).toBe(false);
    expect(validateCommand(undefined, {}).ok).toBe(false);
  });

  it('rejects non-object arguments', () => {
    expect(validateCommand('state.get', []).ok).toBe(false);
    expect(validateCommand('state.get', 'x').ok).toBe(false);
    expect(validateCommand('state.get', null).ok).toBe(false);
  });

  it('rejects commands that take no arguments when extra keys are sent', () => {
    const result = validateCommand('state.get', { evil: true });
    expect(result.ok).toBe(false);
    if (!result.ok) expect(result.code).toBe('INVALID_ARGS');
  });

  it('rejects extra keys on commands with arguments', () => {
    expect(validateCommand('theme.set', { id: 'nord', extra: 1 }).ok).toBe(false);
    expect(validateCommand('notify', { title: 'a', body: 'b', html: '<b>x</b>' }).ok).toBe(false);
  });

  it('rejects markup and control payloads in text fields', () => {
    expect(validateCommand('notify', { title: '<script>alert(1)</script>', body: 'x' }).ok).toBe(false);
    expect(validateCommand('notify', { title: 'ok', body: '<img onerror=x>' }).ok).toBe(false);
    expect(validateCommand('notify', { title: 'ok\u0000', body: 'x' }).ok).toBe(false);
    expect(validateCommand('notify', { title: '', body: 'x' }).ok).toBe(false);
    expect(validateCommand('launcher.query', { query: '<b>' }).ok).toBe(false);
  });

  it('accepts an optional notification level and defaults it to info', () => {
    const result = validateCommand('notify', { title: 'Hi', body: 'There' });
    expect(result.ok).toBe(true);
    if (result.ok) expect(result.args.level).toBe('info');
    expect(validateCommand('notify', { title: 'Hi', body: 'There', level: 'fatal' }).ok).toBe(false);
  });

  it('enforces length limits', () => {
    expect(validateCommand('notify', { title: 'a'.repeat(201), body: 'b' }).ok).toBe(false);
    expect(validateCommand('notify', { title: 'a', body: 'b'.repeat(2001) }).ok).toBe(false);
    expect(validateCommand('launcher.query', { query: 'a'.repeat(101) }).ok).toBe(false);
  });

  it('validates theme ids and locale codes', () => {
    expect(validateCommand('theme.set', { id: 'nord' }).ok).toBe(true);
    expect(validateCommand('theme.set', { id: 'Nord' }).ok).toBe(false);
    expect(validateCommand('theme.set', { id: '../x' }).ok).toBe(false);
    expect(validateCommand('theme.set', { id: 'a'.repeat(41) }).ok).toBe(false);
    expect(validateCommand('locale.set', { code: 'fr' }).ok).toBe(true);
    expect(validateCommand('locale.set', { code: 'zh-CN' }).ok).toBe(true);
    expect(validateCommand('locale.set', { code: 'french' }).ok).toBe(false);
    expect(validateCommand('locale.set', { code: 'fr;rm' }).ok).toBe(false);
  });

  it('validates layout modes and widget names', () => {
    expect(validateCommand('layout.set', { mode: 'master' }).ok).toBe(true);
    expect(validateCommand('layout.set', { mode: 'tile' }).ok).toBe(false);
    expect(validateCommand('widget.toggle', { name: 'matrix', enabled: false }).ok).toBe(true);
    expect(validateCommand('widget.toggle', { name: 'evil', enabled: true }).ok).toBe(false);
    expect(validateCommand('widget.toggle', { name: 'clock', enabled: 'yes' }).ok).toBe(false);
  });

  it('validates integer ids and scratchpad slots', () => {
    expect(validateCommand('window.focus', { id: 0 }).ok).toBe(false);
    expect(validateCommand('window.focus', { id: -5 }).ok).toBe(false);
    expect(validateCommand('window.focus', { id: 1.5 }).ok).toBe(false);
    expect(validateCommand('window.focus', { id: '12' }).ok).toBe(false);
    expect(validateCommand('window.close', { id: Number.MAX_SAFE_INTEGER + 1 }).ok).toBe(false);
    expect(validateCommand('scratchpad.toggle', { slot: 0 }).ok).toBe(false);
    expect(validateCommand('scratchpad.toggle', { slot: 10 }).ok).toBe(false);
    expect(validateCommand('scratchpad.toggle', { slot: 9 }).ok).toBe(true);
  });

  it('validates the image data URL', () => {
    expect(validateCommand('widget.setImage', { dataUrl: PNG_DATA_URL }).ok).toBe(true);
    expect(validateCommand('widget.setImage', { dataUrl: 'data:image/svg+xml;base64,PHN2Zz4=' }).ok).toBe(false);
    expect(validateCommand('widget.setImage', { dataUrl: 'https://evil.example/x.png' }).ok).toBe(false);
    expect(validateCommand('widget.setImage', { dataUrl: `data:image/png;base64,${'A'.repeat(2_000_001)}` }).ok).toBe(false);
  });

  it('rejects dangerous launcher ids', () => {
    expect(validateCommand('launcher.launch', { id: 'calc' }).ok).toBe(true);
    expect(validateCommand('launcher.launch', { id: '<script>' }).ok).toBe(false);
    expect(validateCommand('launcher.launch', { id: 'a'.repeat(101) }).ok).toBe(false);
    expect(validateCommand('launcher.launch', { id: '' }).ok).toBe(false);
  });
});

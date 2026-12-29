/**
 * IPC protocol v1 constants and command whitelist.
 * The same whitelist is enforced by the Rust daemon (core-rs/src/ipc.rs).
 */

import {
  LAYOUT_MODES,
  NOTIFICATION_LEVELS,
  WIDGET_NAMES,
  type CommandName,
  type LayoutMode,
  type NotificationLevel,
  type WidgetName,
} from './types.ts';
import { sanitizeDataUrl, sanitizeLocaleCode, sanitizeThemeId } from './sanitize.ts';

export const API_BASE = '/api/v1';
export const DEFAULT_PORT = 47820;
export const DEFAULT_HOST = '127.0.0.1';
export const CLIENT_HEADER = 'X-HyprlandCypher';
export const CLIENT_HEADER_VALUE = '1';

export const CSP_POLICY =
  "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'";

export const COMMAND_NAMES: readonly CommandName[] = [
  'state.get',
  'daemon.status',
  'daemon.quit',
  'config.reload',
  'theme.list',
  'theme.set',
  'locale.list',
  'locale.set',
  'layout.set',
  'layout.cycle',
  'tiling.toggle',
  'tile.now',
  'window.list',
  'window.focus',
  'window.close',
  'workspace.switch',
  'scratchpad.toggle',
  'widget.toggle',
  'widget.setImage',
  'notify',
  'notification.clear',
  'launcher.query',
  'launcher.launch',
  'audio.levels',
] as const;

export const COMMAND_WHITELIST: ReadonlySet<string> = new Set(COMMAND_NAMES);

export const LIMITS = {
  title: 200,
  body: 2000,
  query: 100,
  id: 100,
  dataUrl: 2_000_000,
  slotMin: 1,
  slotMax: 9,
  maxId: Number.MAX_SAFE_INTEGER,
} as const;

export type CommandValidation =
  | { ok: true; command: CommandName; args: Record<string, unknown> }
  | { ok: false; code: 'UNKNOWN_COMMAND' | 'INVALID_ARGS'; message: string };

type Args = Record<string, unknown>;
type ArgValidator = (args: Args) => { ok: true; args: Args } | { ok: false; message: string };

export function isAllowedCommand(name: unknown): name is CommandName {
  return typeof name === 'string' && COMMAND_WHITELIST.has(name);
}

function fail(message: string): { ok: false; message: string } {
  return { ok: false, message };
}

function isPlainObject(value: unknown): value is Args {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function keysAre(args: Args, allowed: readonly string[], required: readonly string[]): string | null {
  for (const key of Object.keys(args)) {
    if (!allowed.includes(key)) return `Unexpected argument "${key.slice(0, 40)}"`;
  }
  for (const key of required) {
    if (!(key in args)) return `Missing argument "${key}"`;
  }
  return null;
}

/** Reject markup characters in free text and cap the length. */
function checkText(value: unknown, field: string, maxLen: number, allowEmpty = false): string | null {
  if (typeof value !== 'string') return `"${field}" must be a string`;
  const text = value.trim();
  if (!allowEmpty && text.length === 0) return `"${field}" must not be empty`;
  if (text.length > maxLen) return `"${field}" is too long (max ${maxLen})`;
  if (/[<>]/.test(text)) return `"${field}" must not contain markup characters`;
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]/.test(text)) return `"${field}" contains control characters`;
  return null;
}

function checkId(value: unknown, field = 'id'): string | null {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 1 || value > LIMITS.maxId) {
    return `"${field}" must be a positive integer`;
  }
  return null;
}

function noArgs(): ArgValidator {
  return (args) => {
    const err = keysAre(args, [], []);
    return err ? fail(err) : { ok: true, args: {} };
  };
}

function single(field: string, check: (value: unknown) => string | null, normalize?: (value: unknown) => unknown): ArgValidator {
  return (args) => {
    const err = keysAre(args, [field], [field]);
    if (err) return fail(err);
    const valueErr = check(args[field]);
    if (valueErr) return fail(valueErr);
    return { ok: true, args: { [field]: normalize ? normalize(args[field]) : args[field] } };
  };
}

const ARG_VALIDATORS: Record<CommandName, ArgValidator> = {
  'state.get': noArgs(),
  'daemon.status': noArgs(),
  'daemon.quit': noArgs(),
  'config.reload': noArgs(),
  'theme.list': noArgs(),
  'theme.set': single('id', (v) => (sanitizeThemeId(v) ? null : '"id" must match ^[a-z0-9-]{1,40}$'), (v) => sanitizeThemeId(v)),
  'locale.list': noArgs(),
  'locale.set': single('code', (v) => (sanitizeLocaleCode(v) ? null : '"code" must be a locale code like en or pt-BR'), (v) => sanitizeLocaleCode(v)),
  'layout.set': single('mode', (v) => (typeof v === 'string' && (LAYOUT_MODES as readonly string[]).includes(v) ? null : '"mode" must be "dwindle" or "master"'), (v) => v as LayoutMode),
  'layout.cycle': noArgs(),
  'tiling.toggle': noArgs(),
  'tile.now': noArgs(),
  'window.list': noArgs(),
  'window.focus': single('id', (v) => checkId(v)),
  'window.close': single('id', (v) => checkId(v)),
  'workspace.switch': single('id', (v) => checkId(v)),
  'scratchpad.toggle': single('slot', (v) => checkId(v, 'slot') ?? (typeof v === 'number' && (v < LIMITS.slotMin || v > LIMITS.slotMax) ? `"slot" must be between ${LIMITS.slotMin} and ${LIMITS.slotMax}` : null)),
  'widget.toggle': (args) => {
    const err = keysAre(args, ['name', 'enabled'], ['name', 'enabled']);
    if (err) return fail(err);
    if (typeof args.name !== 'string' || !(WIDGET_NAMES as readonly string[]).includes(args.name)) {
      return fail(`"name" must be one of: ${WIDGET_NAMES.join(', ')}`);
    }
    if (typeof args.enabled !== 'boolean') return fail('"enabled" must be a boolean');
    return { ok: true, args: { name: args.name as WidgetName, enabled: args.enabled } };
  },
  'widget.setImage': single(
    'dataUrl',
    (v) => (sanitizeDataUrl(v, LIMITS.dataUrl) ? null : '"dataUrl" must be a base64 image/png, image/jpeg or image/webp data URL under 2,000,000 characters'),
    (v) => sanitizeDataUrl(v, LIMITS.dataUrl),
  ),
  notify: (args) => {
    const err = keysAre(args, ['title', 'body', 'level'], ['title', 'body']);
    if (err) return fail(err);
    const titleErr = checkText(args.title, 'title', LIMITS.title);
    if (titleErr) return fail(titleErr);
    const bodyErr = checkText(args.body, 'body', LIMITS.body, true);
    if (bodyErr) return fail(bodyErr);
    let level: NotificationLevel = 'info';
    if (args.level !== undefined) {
      if (typeof args.level !== 'string' || !(NOTIFICATION_LEVELS as readonly string[]).includes(args.level)) {
        return fail('"level" must be one of: info, warn, error');
      }
      level = args.level as NotificationLevel;
    }
    return { ok: true, args: { title: (args.title as string).trim(), body: (args.body as string).trim(), level } };
  },
  'notification.clear': noArgs(),
  'launcher.query': single('query', (v) => checkText(v, 'query', LIMITS.query, true), (v) => (v as string).trim()),
  'launcher.launch': single('id', (v) => checkText(v, 'id', LIMITS.id)),
  'audio.levels': noArgs(),
};

export function validateCommand(name: unknown, rawArgs: unknown = {}): CommandValidation {
  if (!isAllowedCommand(name)) {
    return { ok: false, code: 'UNKNOWN_COMMAND', message: 'Command is not in the whitelist' };
  }
  if (!isPlainObject(rawArgs)) {
    return { ok: false, code: 'INVALID_ARGS', message: 'Arguments must be a JSON object' };
  }
  const result = ARG_VALIDATORS[name](rawArgs);
  if (!result.ok) {
    return { ok: false, code: 'INVALID_ARGS', message: result.message };
  }
  return { ok: true, command: name, args: result.args };
}

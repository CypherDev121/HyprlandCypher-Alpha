/**
 * Text sanitization helpers. Every untrusted value (window titles, notifications,
 * themes, translations) must go through one of these before it is shown.
 */

const HTML_ENTITIES: Record<string, string> = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
  '`': '&#96;',
  '=': '&#61;',
};

export function escapeHtml(input: unknown): string {
  const text = typeof input === 'string' ? input : String(input ?? '');
  return text.replace(/[&<>"'`=]/g, (ch) => HTML_ENTITIES[ch] ?? ch);
}

/** Remove control characters (except \n and \t), trim, collapse spaces and cap length. */
export function sanitizeText(input: unknown, maxLen = 500): string {
  const text = typeof input === 'string' ? input : String(input ?? '');
  const limit = Math.max(1, Math.trunc(maxLen));
  // eslint-disable-next-line no-control-regex
  const cleaned = text.replace(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]/g, '');
  const singleLine = cleaned.replace(/[ \t]+/g, ' ').replace(/\n{3,}/g, '\n\n').trim();
  return singleLine.length > limit ? singleLine.slice(0, limit) : singleLine;
}

/** True when a string is safe to use as a translated UI label. */
export function isSafeTranslationValue(input: unknown, maxLen = 500): boolean {
  if (typeof input !== 'string') return false;
  const value = input.trim();
  if (value.length === 0 || value.length > maxLen) return false;
  if (/[<>]/.test(value)) return false;
  if (/(?:java|vb)script\s*:/i.test(value)) return false;
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]/.test(value)) return false;
  return true;
}

const HEX_COLOR = /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/;
const RGB_COLOR = /^rgba?\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*(?:,\s*(?:0|1|0?\.\d{1,3})\s*)?\)$/;

/** Accept only #RGB/#RRGGBB/#RRGGBBAA or rgb()/rgba() with numeric arguments. */
export function sanitizeColor(input: unknown, fallback = '#C9A7FF'): string {
  if (typeof input !== 'string') return fallback;
  const value = input.trim();
  if (HEX_COLOR.test(value) || RGB_COLOR.test(value)) return value;
  return fallback;
}

/** Accept only http and https URLs; anything else becomes an empty string. */
export function sanitizeUrl(input: unknown): string {
  if (typeof input !== 'string') return '';
  const value = input.trim();
  if (value.length === 0 || value.length > 2048) return '';
  try {
    const parsed = new URL(value);
    if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return '';
    return parsed.toString();
  } catch {
    return '';
  }
}

const LOCALE_CODE = /^[a-zA-Z]{2,3}(?:-[A-Za-z0-9]{2,8})?$/;
const THEME_ID = /^[a-z0-9-]{1,40}$/;
const DATA_URL = /^data:image\/(?:png|jpeg|webp);base64,[A-Za-z0-9+/]+={0,2}$/;

export function sanitizeLocaleCode(input: unknown): string | null {
  if (typeof input !== 'string') return null;
  const value = input.trim();
  return LOCALE_CODE.test(value) ? value : null;
}

export function sanitizeThemeId(input: unknown): string | null {
  if (typeof input !== 'string') return null;
  const value = input.trim();
  return THEME_ID.test(value) ? value : null;
}

/** Accept only base64 PNG/JPEG/WebP data URLs up to maxChars characters. */
export function sanitizeDataUrl(input: unknown, maxChars = 2_000_000): string | null {
  if (typeof input !== 'string') return null;
  const value = input.trim();
  if (value.length === 0 || value.length > maxChars) return null;
  return DATA_URL.test(value) ? value : null;
}

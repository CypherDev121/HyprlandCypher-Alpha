/**
 * Tiny i18n helper with sanitized values and an English fallback chain.
 */

import { isSafeTranslationValue } from './sanitize.ts';

export interface I18n {
  t(key: string, fallback?: string): string;
  has(key: string): boolean;
}

export function createI18n(strings: Record<string, string>, fallbackStrings: Record<string, string> = {}): I18n {
  function pick(source: Record<string, string>, key: string): string | null {
    const value = source[key];
    if (typeof value !== 'string') return null;
    const trimmed = value.trim();
    return isSafeTranslationValue(trimmed) ? trimmed : null;
  }

  function t(key: string, fallback?: string): string {
    return (
      pick(strings, key) ??
      pick(fallbackStrings, key) ??
      (typeof fallback === 'string' && isSafeTranslationValue(fallback) ? fallback.trim() : null) ??
      key
    );
  }

  function has(key: string): boolean {
    return pick(strings, key) !== null;
  }

  return { t, has };
}

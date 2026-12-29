import { describe, expect, it } from 'bun:test';
import {
  escapeHtml,
  isSafeTranslationValue,
  sanitizeColor,
  sanitizeDataUrl,
  sanitizeLocaleCode,
  sanitizeText,
  sanitizeThemeId,
  sanitizeUrl,
} from '../src/sanitize.ts';

describe('escapeHtml', () => {
  it('escapes the five HTML characters plus backtick and equals', () => {
    expect(escapeHtml(`<img src="x" onerror='alert(1)' \`=\`>`)).toBe(
      '&lt;img src&#61;&quot;x&quot; onerror&#61;&#39;alert(1)&#39; &#96;&#61;&#96;&gt;',
    );
  });

  it('escapes ampersands first', () => {
    expect(escapeHtml('&lt;')).toBe('&amp;lt;');
  });

  it('handles non-strings without throwing', () => {
    expect(escapeHtml(null)).toBe('');
    expect(escapeHtml(42)).toBe('42');
  });
});

describe('sanitizeText', () => {
  it('trims, collapses whitespace and removes control characters', () => {
    expect(sanitizeText('  hello\t\tworld\u0000\u0007  ')).toBe('hello world');
  });

  it('caps the length', () => {
    expect(sanitizeText('a'.repeat(50), 10)).toHaveLength(10);
  });

  it('keeps newlines but not runs of more than two', () => {
    expect(sanitizeText('a\n\n\n\nb')).toBe('a\n\nb');
  });
});

describe('isSafeTranslationValue', () => {
  it('accepts plain text', () => {
    expect(isSafeTranslationValue('System Info')).toBe(true);
  });
  it('rejects markup, javascript URLs and empty values', () => {
    expect(isSafeTranslationValue('<b>bold</b>')).toBe(false);
    expect(isSafeTranslationValue('javascript:alert(1)')).toBe(false);
    expect(isSafeTranslationValue('   ')).toBe(false);
    expect(isSafeTranslationValue('a'.repeat(600))).toBe(false);
    expect(isSafeTranslationValue(123)).toBe(false);
  });
});

describe('sanitizeColor', () => {
  it('accepts hex and rgb/rgba', () => {
    expect(sanitizeColor('#C9A7FF')).toBe('#C9A7FF');
    expect(sanitizeColor('#abc')).toBe('#abc');
    expect(sanitizeColor('#11223344')).toBe('#11223344');
    expect(sanitizeColor('rgba(10, 20, 30, 0.5)')).toBe('rgba(10, 20, 30, 0.5)');
  });
  it('rejects injection payloads and falls back', () => {
    expect(sanitizeColor('red; background:url(evil)')).toBe('#C9A7FF');
    expect(sanitizeColor('url(javascript:alert(1))')).toBe('#C9A7FF');
    expect(sanitizeColor('rgb(1,2,3); x')).toBe('#C9A7FF');
    expect(sanitizeColor(null)).toBe('#C9A7FF');
    expect(sanitizeColor('bad', '#000000')).toBe('#000000');
  });
});

describe('sanitizeUrl', () => {
  it('allows http and https only', () => {
    expect(sanitizeUrl('https://example.com/a')).toBe('https://example.com/a');
    expect(sanitizeUrl('http://example.com')).toBe('http://example.com/');
  });
  it('rejects javascript, data and file URLs', () => {
    expect(sanitizeUrl('javascript:alert(1)')).toBe('');
    expect(sanitizeUrl('data:text/html,<script>')).toBe('');
    expect(sanitizeUrl('file:///C:/Windows')).toBe('');
    expect(sanitizeUrl('not a url')).toBe('');
  });
});

describe('id sanitizers', () => {
  it('validates locale codes', () => {
    expect(sanitizeLocaleCode('en')).toBe('en');
    expect(sanitizeLocaleCode('pt-BR')).toBe('pt-BR');
    expect(sanitizeLocaleCode(' zh-CN ')).toBe('zh-CN');
    expect(sanitizeLocaleCode('english')).toBeNull();
    expect(sanitizeLocaleCode('en;drop')).toBeNull();
    expect(sanitizeLocaleCode('<script>')).toBeNull();
  });
  it('validates theme ids', () => {
    expect(sanitizeThemeId('cyber-lavender')).toBe('cyber-lavender');
    expect(sanitizeThemeId('obsidian-dark')).toBe('obsidian-dark');
    expect(sanitizeThemeId('../etc')).toBeNull();
    expect(sanitizeThemeId('Cyber Lavender')).toBeNull();
    expect(sanitizeThemeId('a'.repeat(41))).toBeNull();
  });
});

describe('sanitizeDataUrl', () => {
  it('accepts base64 png, jpeg and webp', () => {
    expect(sanitizeDataUrl('data:image/png;base64,iVBORw0KGgo=')).toBe('data:image/png;base64,iVBORw0KGgo=');
    expect(sanitizeDataUrl('data:image/webp;base64,AAAA')).toBe('data:image/webp;base64,AAAA');
  });
  it('rejects svg, html, scripts and oversized payloads', () => {
    expect(sanitizeDataUrl('data:image/svg+xml;base64,PHN2Zz4=')).toBeNull();
    expect(sanitizeDataUrl('data:text/html;base64,PHNjcmlwdD4=')).toBeNull();
    expect(sanitizeDataUrl('data:image/png;base64,AAAA"><script>')).toBeNull();
    expect(sanitizeDataUrl(`data:image/png;base64,${'A'.repeat(200)}`, 100)).toBeNull();
    expect(sanitizeDataUrl(null)).toBeNull();
  });
});

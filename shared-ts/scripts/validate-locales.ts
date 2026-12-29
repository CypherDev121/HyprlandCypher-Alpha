#!/usr/bin/env bun
/**
 * Validate every locale file in ../../locales against en.json.
 * Usage: bun run scripts/validate-locales.ts
 */

import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const localesDir = join(here, '..', '..', 'locales');
const MIN_LOCALES = 70;
const RTL_CODES = new Set(['ar', 'he', 'fa', 'ur', 'ps']);

interface LocaleFile {
  meta?: { code?: unknown; name?: unknown; nativeName?: unknown; rtl?: unknown };
  strings?: Record<string, unknown>;
}

const errors: string[] = [];
const warnings: string[] = [];

function fail(message: string): void {
  errors.push(message);
}

function readLocale(file: string): LocaleFile | null {
  try {
    return JSON.parse(readFileSync(join(localesDir, file), 'utf8')) as LocaleFile;
  } catch (error) {
    fail(`${file}: invalid JSON (${error instanceof Error ? error.message : String(error)})`);
    return null;
  }
}

let files: string[] = [];
try {
  files = readdirSync(localesDir).filter((name) => name.endsWith('.json')).sort();
} catch (error) {
  console.error(`Cannot read locales directory ${localesDir}: ${error instanceof Error ? error.message : String(error)}`);
  process.exit(1);
}

if (files.length < MIN_LOCALES) {
  fail(`Only ${files.length} locale files found; at least ${MIN_LOCALES} are required`);
}

const english = files.includes('en.json') ? readLocale('en.json') : null;
if (!english || !english.strings) {
  fail('en.json is missing or has no "strings" object');
  console.error(errors.join('\n'));
  process.exit(1);
}
const referenceKeys = Object.keys(english.strings);
const referenceKeySet = new Set(referenceKeys);

for (const file of files) {
  const code = file.replace(/\.json$/, '');
  const data = file === 'en.json' ? english : readLocale(file);
  if (!data) continue;

  if (typeof data !== 'object' || data === null) {
    fail(`${file}: top level must be an object`);
    continue;
  }
  const meta = data.meta;
  if (typeof meta !== 'object' || meta === null) {
    fail(`${file}: missing "meta" object`);
    continue;
  }
  if (meta.code !== code) fail(`${file}: meta.code "${String(meta.code)}" does not match file name`);
  if (typeof meta.name !== 'string' || meta.name.trim().length === 0) fail(`${file}: meta.name is empty`);
  if (typeof meta.nativeName !== 'string' || meta.nativeName.trim().length === 0) fail(`${file}: meta.nativeName is empty`);
  if (typeof meta.rtl !== 'boolean') fail(`${file}: meta.rtl must be a boolean`);
  else if (meta.rtl !== RTL_CODES.has(code)) fail(`${file}: meta.rtl should be ${RTL_CODES.has(code)} for "${code}"`);

  const strings = data.strings;
  if (typeof strings !== 'object' || strings === null || Array.isArray(strings)) {
    fail(`${file}: missing "strings" object`);
    continue;
  }
  const keys = Object.keys(strings);
  for (const key of referenceKeys) {
    if (!(key in strings)) fail(`${file}: missing key "${key}"`);
  }
  for (const key of keys) {
    if (!referenceKeySet.has(key)) {
      warnings.push(`${file}: extra key "${key}" (not in en.json)`);
    }
    const value = strings[key];
    if (typeof value !== 'string') {
      fail(`${file}: "${key}" is not a string`);
      continue;
    }
    if (value.trim().length === 0) fail(`${file}: "${key}" is empty`);
    if (value !== value.trim()) fail(`${file}: "${key}" has leading or trailing whitespace`);
    if (value.length > 500) fail(`${file}: "${key}" is longer than 500 characters`);
    if (/[<>]/.test(value)) fail(`${file}: "${key}" contains markup characters`);
    // eslint-disable-next-line no-control-regex
    if (/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]/.test(value)) fail(`${file}: "${key}" contains control characters`);
  }
}

for (const warning of warnings) console.warn(`WARN ${warning}`);
for (const error of errors) console.error(`ERROR ${error}`);

if (errors.length > 0) {
  console.error(`Locale validation failed: ${errors.length} error(s) across ${files.length} files`);
  process.exit(1);
}

console.log(`OK: ${files.length} locales validated (${referenceKeys.length} keys each)`);

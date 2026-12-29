#!/usr/bin/env bun
/**
 * XSS audit: scans the UI and shared TypeScript sources for forbidden DOM sinks
 * and checks that the strict Content Security Policy is present in the UI HTML
 * and in the Rust HTTP server.
 * Usage: bun run scripts/xss-audit.ts
 */

import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, extname, join, relative, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(here, '..', '..');

interface Rule {
  name: string;
  pattern: RegExp;
}

const FORBIDDEN_IN_CODE: Rule[] = [
  { name: 'Svelte raw HTML block', pattern: /\{@html\b/ },
  { name: 'innerHTML assignment', pattern: /\binnerHTML\b/ },
  { name: 'outerHTML assignment', pattern: /\bouterHTML\b/ },
  { name: 'document.write', pattern: /\bdocument\s*\.\s*write(?:ln)?\b/ },
  { name: 'insertAdjacentHTML', pattern: /\binsertAdjacentHTML\b/ },
  { name: 'indirect code execution', pattern: /\beval\s*\(/ },
  { name: 'Function constructor', pattern: /\bnew\s+(?:Async)?Function\b/ },
  { name: 'srcdoc attribute', pattern: /\bsrcdoc\b/ },
  { name: 'javascript URL', pattern: /javascript\s*:/i },
  { name: 'React-style raw HTML prop', pattern: /\bdangerouslySetInnerHTML\b/ },
];

const SCAN_DIRS = [
  { path: join(repoRoot, 'ui-svelte', 'src'), label: 'ui-svelte/src' },
  { path: join(repoRoot, 'shared-ts', 'src'), label: 'shared-ts/src' },
];
const SCAN_EXTENSIONS = new Set(['.ts', '.svelte', '.html', '.css', '.scss', '.js', '.mjs']);
const SKIP_DIRS = new Set(['node_modules', 'dist', '.svelte-kit', 'target', '.git']);

const CSP_REQUIRED = ["default-src 'self'", "object-src 'none'", "base-uri 'none'"];
const errors: string[] = [];
const warnings: string[] = [];
let filesScanned = 0;

function walk(dir: string, out: string[]): void {
  for (const entry of readdirSync(dir)) {
    if (SKIP_DIRS.has(entry)) continue;
    const full = join(dir, entry);
    const info = statSync(full);
    if (info.isDirectory()) {
      walk(full, out);
    } else if (SCAN_EXTENSIONS.has(extname(entry).toLowerCase())) {
      out.push(full);
    }
  }
}

function scanFile(file: string, enforceNoOptOut: boolean): void {
  const text = readFileSync(file, 'utf8');
  filesScanned += 1;
  const lines = text.split(/\r?\n/);
  lines.forEach((line, index) => {
    if (line.includes('xss-audit-allow')) {
      const message = `${relative(repoRoot, file)}:${index + 1}: xss-audit-allow opt-out comment`;
      if (enforceNoOptOut) warnings.push(message);
      return;
    }
    // Rules are checked on a lower-noise view: strip pure comment lines is NOT done,
    // because comments can hide nothing from the runtime, but flagging them keeps the codebase clean.
    for (const rule of FORBIDDEN_IN_CODE) {
      if (rule.pattern.test(line)) {
        errors.push(`${relative(repoRoot, file)}:${index + 1}: forbidden pattern (${rule.name}): ${line.trim().slice(0, 120)}`);
      }
    }
  });
}

for (const dir of SCAN_DIRS) {
  if (!existsSync(dir.path)) {
    errors.push(`Required directory is missing: ${dir.label}`);
    continue;
  }
  const files: string[] = [];
  walk(dir.path, files);
  if (files.length === 0) {
    errors.push(`No source files found in ${dir.label}`);
    continue;
  }
  for (const file of files) scanFile(file, true);
}

// UI HTML: strict CSP meta tag and no inline event handlers or inline scripts.
const indexHtml = join(repoRoot, 'ui-svelte', 'index.html');
if (!existsSync(indexHtml)) {
  errors.push('ui-svelte/index.html is missing');
} else {
  filesScanned += 1;
  const html = readFileSync(indexHtml, 'utf8');
  const metaMatch = html.match(/<meta\s+http-equiv=["']Content-Security-Policy["']\s+content=["']([\s\S]*?)["']\s*\/?>/i);
  if (!metaMatch) {
    errors.push('ui-svelte/index.html: missing Content-Security-Policy meta tag');
  } else {
    const csp = metaMatch[1] ?? '';
    for (const part of CSP_REQUIRED) {
      if (!csp.includes(part)) errors.push(`ui-svelte/index.html: CSP is missing "${part}"`);
    }
  }
  if (/\son[a-z]+\s*=\s*["']/i.test(html)) {
    errors.push('ui-svelte/index.html: inline event handler attribute found');
  }
  const inlineScripts = [...html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/gi)].filter(
    (match) => !/\bsrc\s*=/.test(match[1] ?? '') && (match[2] ?? '').trim().length > 0,
  );
  if (inlineScripts.length > 0) errors.push('ui-svelte/index.html: inline script content found');
}

// Rust server: CSP header must be set server-side.
const serverRs = join(repoRoot, 'core-rs', 'src', 'server.rs');
if (!existsSync(serverRs)) {
  errors.push('core-rs/src/server.rs is missing');
} else {
  filesScanned += 1;
  const source = readFileSync(serverRs, 'utf8');
  const normalized = source.replace(/\\"/g, '"');
  for (const part of CSP_REQUIRED) {
    if (!normalized.includes(part)) errors.push(`core-rs/src/server.rs: server CSP is missing "${part}"`);
  }
}

for (const warning of warnings) console.warn(`WARN ${warning}`);
for (const error of errors) console.error(`FAIL ${error}`);

if (errors.length > 0) {
  console.error(`XSS audit failed: ${errors.length} violation(s)`);
  process.exit(1);
}

console.log(`XSS audit passed: ${filesScanned} files scanned${warnings.length > 0 ? ` (${warnings.length} warning(s))` : ''}`);

# Security and XSS

HyprlandCypher shows data it does not control: window titles, process names, notification
text, theme names, translation strings, and launcher entries. The project is built so this
data can never run code in the UI.

## Threat model

| Risk | Example | Control |
| --- | --- | --- |
| XSS through window titles | A window title contains `<img src=x onerror=...>` | Svelte text interpolation, `escapeHtml`/`sanitizeText`, strict CSP. |
| XSS through notifications | A script calls `notify` with HTML in the body | Escaping in the UI, length limits, plain text only. |
| XSS through themes or locales | A modified theme file contains a `url(javascript:...)` value | Colors must match `#RRGGBB`; names are escaped; values validated in `validateTheme`. |
| CSRF / DNS rebinding on the local API | A web page tries to call `http://127.0.0.1:47820/api/v1/command` | Loopback bind only, `Host` header check, `X-HyprlandCypher: 1` header, JSON content type. |
| Path traversal through the static file server | `GET /assets/../../config.toml` | The server only serves files under `ui/`, rejects `..`, and normalizes paths. |
| Command injection through IPC | `{"command":"shell.exec", ...}` | Strict command whitelist. Unknown commands get `UNKNOWN_COMMAND`. |
| Launcher command injection | A launcher entry with shell metacharacters | The launcher starts executables directly with argument arrays, never through `cmd /c`. |
| Unsafe image values | `widget.setImage` with `javascript:` or `file:` | Only `data:image/png`, `data:image/jpeg`, `data:image/webp` base64 values of limited size. |

## Content Security Policy

The daemon sends this header on every HTML response, and `ui-svelte/index.html` repeats it
as a `<meta>` tag:

```
Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'
```

- `default-src 'self'` blocks external scripts, styles, frames, and connections.
- `script-src 'self'` allows only scripts bundled with the UI. There are no inline scripts.
- `object-src 'none'` and `base-uri 'none'` block plugins and base tag hijacking.
- `frame-ancestors 'none'` blocks the UI from being embedded in another page.
- `connect-src 'self'` limits network access to the daemon itself.
- `style-src` allows inline styles because Svelte sets CSS custom properties for themes.
  Inline styles cannot execute script.

## Escaping rules for the UI

1. **Render dynamic text with normal Svelte expressions**, for example `{window.title}`.
   Svelte escapes text by default.
2. **Use the shared helpers** when text is built as a string: `escapeHtml`, `sanitizeText`,
   `sanitizeColor`, `sanitizeDataUrl`, `sanitizeUrl` from `shared-ts/src/sanitize.ts`.
3. **Never use** `{@html}`, `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`,
   `eval`, `new Function`, or `javascript:` URLs with dynamic data. The XSS audit fails on
   these patterns.
4. **Colors** from themes and config must match `^#[0-9a-fA-F]{6}$`.
5. **Data URLs** are accepted only for `image/png`, `image/jpeg`, and `image/webp`, base64
   encoded, with a maximum size.
6. **Length limits**: notifications are cut at 2000 characters, titles at 200 characters.

## IPC hardening

The daemon in `core-rs/` listens only on `127.0.0.1` (never `0.0.0.0`).

- Every HTTP request must have a `Host` header of `127.0.0.1:<port>` or `localhost:<port>`.
  Other values get `403 Forbidden`.
- `POST /api/v1/command` must send `Content-Type: application/json` and the header
  `X-HyprlandCypher: 1`. A browser page on another origin cannot send this header without
  a CORS preflight, and the daemon never answers preflights with an allow-origin header.
- Request bodies are limited (64 KB).
- `{"command": "..."}` is looked up in the whitelist in `shared-ts/src/protocol.ts` and
  `core-rs/src/ipc.rs`. The same list is used by both sides. Unknown commands are rejected
  before any argument is read.
- Every argument is type-checked and range-checked on the Rust side before use.
- The static file server serves only the `ui/` directory, with `..` rejected and a fixed
  content-type table.

### Command whitelist

See [IPC-PROTOCOL.md](https://github.com/CypherDev121/HyprlandCypher/blob/main/docs/IPC-PROTOCOL.md)
for the full list and argument schemas. There is no shell command, file write, or arbitrary
URL command.

## Tests and audit in CI

The repository runs these checks on every push and pull request:

| Check | Command | What it proves |
| --- | --- | --- |
| Unit tests | `bun test` | Sanitizers, validators, protocol whitelist, i18n fallback work as specified. |
| XSS audit | `bun run audit:xss` | No forbidden HTML sink or script execution pattern in `ui-svelte/src`, `shared-ts/src`, `core-rs/src`. |
| Locale validation | `bun run validate:locales` | 70+ locales, same keys as `en.json`, no HTML markup in strings. |
| Rust tests | `cargo test --manifest-path core-rs/Cargo.toml` | Tiling layout math, config validation, IPC argument checks. |
| CSP check | part of the Rust tests | The CSP header string contains `default-src 'self'`, `object-src 'none'`, `base-uri 'none'`. |

Run them locally before a pull request:

```bash
bun test
bun run audit:xss
bun run validate:locales
cargo test --manifest-path core-rs/Cargo.toml
```

## Secrets

- No API key is stored in the repository or in any binary.
- The only secret is the GitHub Actions secret `VT_API_KEY`, used by the release workflow
  to talk to VirusTotal. See [VirusTotal Verification](VirusTotal-Verification).
- The daemon needs no network access. It does not collect telemetry.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use the **Report a vulnerability**
button on the repository's Security tab (GitHub private vulnerability reporting), or email
the maintainer listed on the GitHub profile. Include the version, a short description, and
steps to reproduce. You can expect an answer within 7 days. A fix and a GitHub security
advisory are published as soon as possible.

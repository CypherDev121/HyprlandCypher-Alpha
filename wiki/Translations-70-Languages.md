# Translations (70+ Languages)

HyprlandCypher ships with more than 70 languages. Every language is one JSON file in
`locales/`. The daemon loads the files at startup and when the folder changes; the UI shows
the strings of the selected `locale`.

## File format

```json
{
  "meta": {
    "code": "fr",
    "name": "French",
    "nativeName": "Français",
    "rtl": false
  },
  "strings": {
    "app.name": "HyprlandCypher",
    "bar.launcher": "Lanceur",
    "common.close": "Fermer",
    "settings.language": "Langue"
  }
}
```

- `meta.code`: the locale code, identical to the file name (`fr.json` -> `fr`,
  `pt-BR.json` -> `pt-BR`).
- `meta.name`: English name of the language.
- `meta.nativeName`: name of the language in the language itself.
- `meta.rtl`: `true` for right-to-left languages (Arabic, Hebrew, Persian, Urdu). The UI
  sets `dir="rtl"` on the page when this is true.
- `strings`: a map from key to translated text. The keys must be exactly the same as in
  `locales/en.json`.

Rules for the strings:

- Plain text only. No HTML tags (`<`, `>`), no scripts, no `{@html}`. The validator rejects
  any string that contains `<` or `>`.
- Keep the meaning short: these strings appear in a small floating bar.
- Do not translate the product name `HyprlandCypher`.
- Technical names such as `CPU`, `RAM`, `GPU`, `Dwindle`, `Master` may stay as they are when
  the language has no common translation.
- If a key is missing, the UI falls back to English at run time, but the validator fails
  so that missing keys are fixed before a release.

### Keys (current set)

`app.name`, `bar.workspaces`, `bar.launcher`, `bar.settings`, `bar.notifications`,
`bar.noNotifications`, `bar.media`, `widget.fastfetch`, `widget.clock`, `widget.cava`,
`widget.btop`, `widget.matrix`, `layout.dwindle`, `layout.master`, `settings.title`,
`settings.language`, `settings.theme`, `settings.layout`, `settings.widgets`,
`settings.gaps`, `settings.opacity`, `launcher.placeholder`, `launcher.empty`,
`common.close`, `common.save`, `common.cancel`, `common.reload`, `status.running`,
`status.stopped`, `status.tilingOn`, `status.tilingOff`, `metrics.cpu`, `metrics.ram`,
`metrics.gpu`, `metrics.temp`, `metrics.battery`, `metrics.network`.

The source of truth is always `locales/en.json`.

## Add or update a language

1. Copy `locales/en.json` to `locales/<code>.json`, for example `locales/pt-BR.json`.
2. Fill `meta` (code, English name, native name, rtl) and translate every entry of
   `strings`.
3. Save the file as UTF-8 without BOM.
4. Run the validator:

   ```bash
   bun run validate:locales
   ```

5. Start or reload the daemon, then select the language in the settings panel or with
   `HyprlandCypher.exe locale set <code>`.

The validator checks:

- at least 70 locale files exist;
- every file is valid JSON with `meta` and `strings`;
- every key from `en.json` is present, and there are no extra keys;
- no string is empty, and no string contains `<` or `>`;
- `meta.code` matches the file name, `meta.rtl` is a boolean;
- `meta.name` and `meta.nativeName` are not empty;
- the `en` locale is present and has the complete key set.

Exit code 0 means all files pass; exit code 1 prints the file and the key of each problem.

## Language codes

The languages shipped in `locales/` (the folder and `HyprlandCypher.exe locale list` are the
authoritative list):

| Code | Language | Code | Language |
| --- | --- | --- | --- |
| `en` | English | `am` | Amharic |
| `fr` | French | `ha` | Hausa |
| `es` | Spanish | `ig` | Igbo |
| `de` | German | `yo` | Yoruba |
| `it` | Italian | `zu` | Zulu |
| `pt` | Portuguese | `xh` | Xhosa |
| `pt-BR` | Portuguese (Brazil) | `ar` | Arabic (RTL) |
| `nl` | Dutch | `he` | Hebrew (RTL) |
| `sv` | Swedish | `fa` | Persian (RTL) |
| `no` | Norwegian | `ur` | Urdu (RTL) |
| `da` | Danish | `hi` | Hindi |
| `fi` | Finnish | `bn` | Bengali |
| `is` | Icelandic | `pa` | Punjabi |
| `pl` | Polish | `gu` | Gujarati |
| `cs` | Czech | `mr` | Marathi |
| `sk` | Slovak | `ta` | Tamil |
| `hu` | Hungarian | `te` | Telugu |
| `ro` | Romanian | `kn` | Kannada |
| `bg` | Bulgarian | `ml` | Malayalam |
| `el` | Greek | `si` | Sinhala |
| `tr` | Turkish | `ne` | Nepali |
| `ru` | Russian | `th` | Thai |
| `uk` | Ukrainian | `vi` | Vietnamese |
| `be` | Belarusian | `id` | Indonesian |
| `sr` | Serbian | `ms` | Malay |
| `hr` | Croatian | `tl` | Filipino |
| `sl` | Slovenian | `ja` | Japanese |
| `bs` | Bosnian | `ko` | Korean |
| `mk` | Macedonian | `zh-CN` | Chinese (Simplified) |
| `sq` | Albanian | `zh-TW` | Chinese (Traditional) |
| `lt` | Lithuanian | `kk` | Kazakh |
| `lv` | Latvian | `uz` | Uzbek |
| `et` | Estonian | `az` | Azerbaijani |
| `ca` | Catalan | `ka` | Georgian |
| `gl` | Galician | `hy` | Armenian |
| `eu` | Basque | `mn` | Mongolian |
| `cy` | Welsh | `km` | Khmer |
| `ga` | Irish | `lo` | Lao |
| `gd` | Scottish Gaelic | `my` | Burmese |
| `mt` | Maltese | `af` | Afrikaans |
| `lb` | Luxembourgish | `sw` | Swahili |
| `fo` | Faroese | | |

## Right-to-left languages

- `meta.rtl` is `true` for `ar`, `he`, `fa`, and `ur`.
- The settings panel and launcher mirror their layout in RTL mode.
- Numbers and Latin technical words (CPU, RAM) keep their usual direction inside RTL text.

## Missing translations and fallback

If the selected locale misses a key at run time (for example a hand-edited file), the UI
uses the English text for that key and shows the other keys in the selected language.

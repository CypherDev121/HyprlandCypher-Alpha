# VirusTotal Verification

Release files are unsigned (there is no code-signing certificate). To make releases easier
to trust, every release publishes SHA-256 checksums and, when the maintainer configured a
VirusTotal API key, a VirusTotal analysis.

## Release files

Each GitHub Release contains:

| File | Content |
| --- | --- |
| `HyprlandCypher.exe` | Daemon and CLI. |
| `Uninstall.exe` | Standalone uninstaller. |
| `HyprlandCypher-Setup.exe` | NSIS installer (contains the three files above plus UI, themes, locales). |
| `SHA256SUMS.txt` | SHA-256 checksum of every release file. |

## How SHA256SUMS.txt is made

The release workflow runs after the Windows build:

```bash
cd dist
sha256sum HyprlandCypher.exe Uninstall.exe HyprlandCypher-Setup.exe > SHA256SUMS.txt
```

The text file has one line per file: `<64 hex digits>  <file name>`, in the format used by
`sha256sum -c`.

## Verify a download locally

On Windows PowerShell:

```powershell
Get-FileHash .\HyprlandCypher-Setup.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Compare the hash with the line for `HyprlandCypher-Setup.exe`. To check every file at once
with Git Bash or WSL:

```bash
sha256sum -c SHA256SUMS.txt
```

On macOS:

```bash
shasum -a 256 HyprlandCypher-Setup.exe
```

If a hash does not match, do not run the file. Download it again from
<https://github.com/CypherDev121/HyprlandCypher/releases>.

## How VirusTotal scanning works

The release workflow (`.github/workflows/release.yml`) has a step **VirusTotal scan**:

1. It computes the SHA-256 of each release file.
2. For each hash it calls the VirusTotal API v3:

   ```http
   GET https://www.virustotal.com/api/v3/files/{sha256}
   x-apikey: <VT_API_KEY>
   ```

3. If VirusTotal already knows the file (`200 OK`), the step reads the analysis stats
   (`malicious`, `suspicious`, `undetected`) and writes them to the job summary and the
   release notes.
4. If the file is unknown (`404`), the step uploads it with:

   ```http
   POST https://www.virustotal.com/api/v3/files
   x-apikey: <VT_API_KEY>
   Content-Type: multipart/form-data
   file=@HyprlandCypher-Setup.exe
   ```

   Then it reads the analysis ID and adds the public VirusTotal link
   (`https://www.virustotal.com/gui/file/{sha256}`) to the release notes.
5. If the secret `VT_API_KEY` is empty or missing, the step prints a notice and is skipped.
   The release is still published with `SHA256SUMS.txt`.

The API key is stored only in the GitHub Actions secret `VT_API_KEY`. It is never written
to a file in the repository, never printed, and never added to a release asset.

## Configure VT_API_KEY (maintainers)

1. Create a free account at <https://www.virustotal.com> and copy the API key from your
   profile (API key page).
2. Add it as a repository secret:

   ```bash
   gh secret set VT_API_KEY
   ```

   Paste the key when asked (or pipe it: `gh secret set VT_API_KEY < key.txt`).
3. Run the release workflow again or push a new tag. The scan step now runs.

Forks of the repository use their own key. Pull requests from forks do not get secrets, so
the VirusTotal step is skipped there.

## What to do about a detection

Heuristics engines sometimes flag small Rust executables or NSIS installers that have no
digital signature ("Trojan.Generic", "Unsafe", "Wacatac" and similar names are common false
positives).

1. Check the file hash against `SHA256SUMS.txt` and against the hash in the release notes.
   If both match, you have the exact file that was built by GitHub Actions.
2. Look at the VirusTotal details page: a single generic engine with no behavior detail is
   usually a false positive. Many engines with the same family name is a sign to be careful.
3. You can inspect the file:
   - Strings: `strings HyprlandCypher.exe | less`
   - The workflow that built it: `.github/workflows/release.yml`
   - Build it yourself from source with the steps in
     [Installation and Uninstallation](Installation-and-Uninstallation).
4. If you find a real problem, report it privately (see [Security and XSS](Security-and-XSS)).
5. Maintainers can submit the false positive to the vendor through the VirusTotal
   "False positive" button on the detection tab, or add a Microsoft false-positive report at
   <https://www.microsoft.com/wdsi/filesubmission>.

## Unsigned binary warning from Windows SmartScreen

Windows may show "Windows protected your PC" when you run the installer because it has no
code-signing certificate. Click **More info > Run anyway** after you verified the checksum.

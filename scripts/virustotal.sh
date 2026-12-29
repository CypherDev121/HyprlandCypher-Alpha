#!/usr/bin/env bash
# VirusTotal verification helper for HyprlandCypher release assets.
#
# Usage: scripts/virustotal.sh <file> [<file> ...]
#
# The API key is read from the VT_API_KEY environment variable. It is never
# printed, never written to disk and never committed. Without VT_API_KEY the
# script prints SKIPPED and exits 0 so local builds and forks keep working.
#
# For each file:
#   1. Compute its SHA-256.
#   2. GET /api/v3/files/<sha256>:
#        - 200: the file is already known. Print the detection stats (PASS/reported).
#        - 404: upload the file with POST /api/v3/files (REPORTED).
#        - 429: wait and retry (max 2 retries).
#   3. Never fail the release for API or parse problems: print a WARN line instead.

set -euo pipefail

usage() {
  echo "Usage: $0 <file> [<file> ...]" >&2
}

if [ "$#" -lt 1 ]; then
  usage
  exit 2
fi

VT_API_BASE="${VT_API_BASE:-https://www.virustotal.com/api/v3}"

hash_file() {
  local file="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$file" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$file" | awk '{print $1}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 "$file" | awk '{print $NF}'
  else
    echo "ERROR: no sha256 tool found (sha256sum, shasum or openssl)" >&2
    return 1
  fi
}

print_stats() {
  local body_file="$1"
  if command -v python3 >/dev/null 2>&1; then
    python3 - "$body_file" <<'PY' 2>/dev/null || echo "stats unavailable"
import json, sys
try:
    with open(sys.argv[1], "r", encoding="utf-8") as fh:
        data = json.load(fh)
    stats = data.get("data", {}).get("attributes", {}).get("last_analysis_stats", {}) or {}
    print(
        "malicious=%s suspicious=%s undetected=%s harmless=%s"
        % (
            stats.get("malicious", 0),
            stats.get("suspicious", 0),
            stats.get("undetected", 0),
            stats.get("harmless", 0),
        )
    )
except Exception:
    print("stats unavailable")
PY
  elif command -v grep >/dev/null 2>&1; then
    grep -o '"last_analysis_stats":{[^}]*}' "$body_file" | head -n 1 || echo "stats unavailable"
  else
    echo "stats unavailable"
  fi
}

# Request helper: prints the HTTP status code, writes the body to $2.
# Extra arguments are passed to curl (for example -F file=@...).
vt_request() {
  local method="$1" url="$2" out="$3"
  shift 3
  curl -sS -o "$out" -w '%{http_code}' -X "$method" \
    -H "x-apikey: ${VT_API_KEY}" \
    -H "Accept: application/json" \
    "$@" "$url" 2>/dev/null || echo "000"
}

if [ -z "${VT_API_KEY:-}" ]; then
  for file in "$@"; do
    if [ -f "$file" ]; then
      sum="$(hash_file "$file" || echo unknown)"
      echo "SKIPPED: $(basename "$file") (VT_API_KEY is not set) sha256=${sum}"
    else
      echo "MISSING: ${file}" >&2
    fi
  done
  exit 0
fi

status=0

for file in "$@"; do
  if [ ! -f "$file" ]; then
    echo "MISSING: ${file}" >&2
    status=1
    continue
  fi

  base="$(basename "$file")"
  sum="$(hash_file "$file")"
  body="$(mktemp)"
  trap 'rm -f "${body}"' RETURN

  http="$(vt_request GET "${VT_API_BASE}/files/${sum}" "$body")"

  if [ "$http" = "429" ]; then
    echo "Rate limited by VirusTotal (HTTP 429), waiting 20s before retry..."
    sleep 20
    http="$(vt_request GET "${VT_API_BASE}/files/${sum}" "$body")"
  fi

  case "$http" in
    200)
      stats="$(print_stats "$body")"
      echo "PASS: ${base} is known to VirusTotal (sha256=${sum}, ${stats})"
      ;;
    404)
      uploaded=0
      tries=0
      while [ "$tries" -le 2 ]; do
        http="$(vt_request POST "${VT_API_BASE}/files" "$body" -F "file=@${file}")"
        if [ "$http" = "200" ] || [ "$http" = "201" ]; then
          uploaded=1
          break
        fi
        if [ "$http" = "429" ]; then
          echo "Rate limited by VirusTotal on upload (HTTP 429), waiting 20s..."
          sleep 20
          tries=$((tries + 1))
          continue
        fi
        break
      done
      if [ "$uploaded" = "1" ]; then
        echo "REPORTED: ${base} was uploaded to VirusTotal for analysis (sha256=${sum})"
        echo "          Result: ${VT_API_BASE}/files/${sum}"
      else
        echo "WARN: ${base} could not be uploaded to VirusTotal (HTTP ${http}). sha256=${sum}"
      fi
      ;;
    000|"")
      echo "WARN: VirusTotal is unreachable for ${base} (network error). sha256=${sum}"
      ;;
    *)
      echo "WARN: VirusTotal lookup failed for ${base} (HTTP ${http}). sha256=${sum}"
      ;;
  esac

  rm -f "$body"
done

exit "$status"

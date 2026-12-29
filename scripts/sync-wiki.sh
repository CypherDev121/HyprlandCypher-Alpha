#!/usr/bin/env bash
# Sync the English wiki pages in wiki/*.md to the GitHub wiki repository.
# Usage: scripts/sync-wiki.sh [--dry-run]
# Set WIKI_REMOTE to override the remote (default: https://github.com/CypherDev121/HyprlandCypher.wiki.git).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WIKI_DIR="$REPO_ROOT/wiki"
WIKI_REMOTE="${WIKI_REMOTE:-https://github.com/CypherDev121/HyprlandCypher.wiki.git}"
DRY_RUN=0

for arg in "$@"; do
  case "$arg" in
    --dry-run) DRY_RUN=1 ;;
    -h|--help)
      echo "Usage: $0 [--dry-run]"
      echo "Copies wiki/*.md to $WIKI_REMOTE and pushes the result."
      exit 0
      ;;
    *)
      echo "error: unknown option: $arg" >&2
      exit 2
      ;;
  esac
done

command -v git >/dev/null 2>&1 || { echo "error: git is required" >&2; exit 1; }

shopt -s nullglob
pages=("$WIKI_DIR"/*.md)
if [ "${#pages[@]}" -eq 0 ]; then
  echo "error: no Markdown pages found in $WIKI_DIR" >&2
  exit 1
fi

# Refuse to sync from a dirty wiki folder: the wiki must match the commit.
if git -C "$REPO_ROOT" rev-parse --git-dir >/dev/null 2>&1; then
  if [ -n "$(git -C "$REPO_ROOT" status --porcelain -- wiki)" ]; then
    echo "error: uncommitted changes in wiki/. Commit or stash them before syncing." >&2
    git -C "$REPO_ROOT" status --short -- wiki >&2
    exit 1
  fi
fi

echo "Wiki pages to sync (${#pages[@]}):"
for page in "${pages[@]}"; do
  echo "  - $(basename "$page")"
done

if [ "$DRY_RUN" -eq 1 ]; then
  echo "Dry run: nothing was pushed."
  exit 0
fi

# The wiki git repository only exists after the first page was created in the GitHub web UI.
if ! git ls-remote "$WIKI_REMOTE" >/dev/null 2>&1; then
  echo "error: cannot reach $WIKI_REMOTE" >&2
  echo "Check your network access, and make sure the wiki has at least one page" >&2
  echo "(open https://github.com/CypherDev121/HyprlandCypher/wiki and create Home)." >&2
  if command -v gh >/dev/null 2>&1; then
    echo "If authentication is missing, run: gh auth setup-git" >&2
  fi
  exit 1
fi

TMP_DIR="$(mktemp -d)"
cleanup() { rm -rf "$TMP_DIR"; }
trap cleanup EXIT

echo "Cloning $WIKI_REMOTE ..."
if ! git clone --depth 1 "$WIKI_REMOTE" "$TMP_DIR/wiki" 2>/dev/null; then
  # Empty wiki repository: start a fresh clone.
  mkdir -p "$TMP_DIR/wiki"
  git -C "$TMP_DIR/wiki" init -q -b master
  git -C "$TMP_DIR/wiki" remote add origin "$WIKI_REMOTE"
fi

find "$TMP_DIR/wiki" -maxdepth 1 -type f -name '*.md' -delete
cp "${pages[@]}" "$TMP_DIR/wiki/"

git -C "$TMP_DIR/wiki" add -A
if git -C "$TMP_DIR/wiki" diff --cached --quiet; then
  echo "Wiki is already up to date."
  exit 0
fi

git -C "$TMP_DIR/wiki" -c user.name="${GIT_AUTHOR_NAME:-HyprlandCypher Wiki Sync}" \
  -c user.email="${GIT_AUTHOR_EMAIL:-cypherdev121@users.noreply.github.com}" \
  commit -q -m "Sync wiki from repository (${#pages[@]} pages)"

echo "Pushing to $WIKI_REMOTE ..."
if ! git -C "$TMP_DIR/wiki" push -q origin HEAD 2>"$TMP_DIR/push.err"; then
  cat "$TMP_DIR/push.err" >&2
  echo "error: push failed." >&2
  if command -v gh >/dev/null 2>&1; then
    echo "Try: gh auth setup-git, then run this script again." >&2
  fi
  exit 1
fi

echo "Wiki synced: ${#pages[@]} pages published."

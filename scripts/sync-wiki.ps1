# Sync the English wiki pages in wiki/*.md to the GitHub wiki repository.
# Usage: PowerShell -File scripts/sync-wiki.ps1 [-DryRun]
# Set $env:WIKI_REMOTE to override the remote.
param(
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$WikiDir = Join-Path $RepoRoot "wiki"
$WikiRemote = if ($env:WIKI_REMOTE) { $env:WIKI_REMOTE } else { "https://github.com/CypherDev121/HyprlandCypher.wiki.git" }

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Error "git is required"
    exit 1
}

$Pages = @(Get-ChildItem -Path $WikiDir -Filter "*.md" -File | Sort-Object Name)
if ($Pages.Count -eq 0) {
    Write-Error "No Markdown pages found in $WikiDir"
    exit 1
}

# Refuse to sync from a dirty wiki folder: the wiki must match the commit.
if (Test-Path (Join-Path $RepoRoot ".git")) {
    $dirty = git -C $RepoRoot status --porcelain -- wiki 2>$null
    if ($dirty) {
        Write-Host "error: uncommitted changes in wiki/. Commit or stash them before syncing." -ForegroundColor Red
        $dirty | ForEach-Object { Write-Host "  $_" }
        exit 1
    }
}

Write-Host "Wiki pages to sync ($($Pages.Count)):"
$Pages | ForEach-Object { Write-Host "  - $($_.Name)" }

if ($DryRun) {
    Write-Host "Dry run: nothing was pushed."
    exit 0
}

# The wiki git repository only exists after the first page was created in the GitHub web UI.
git ls-remote $WikiRemote *> $null
if ($LASTEXITCODE -ne 0) {
    Write-Host "error: cannot reach $WikiRemote" -ForegroundColor Red
    Write-Host "Check your network access, and make sure the wiki has at least one page"
    Write-Host "(open https://github.com/CypherDev121/HyprlandCypher/wiki and create Home)."
    if (Get-Command gh -ErrorAction SilentlyContinue) {
        Write-Host "If authentication is missing, run: gh auth setup-git"
    }
    exit 1
}

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ("hypr-wiki-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TmpDir | Out-Null
$CloneDir = Join-Path $TmpDir "wiki"

try {
    Write-Host "Cloning $WikiRemote ..."
    git clone --quiet --depth 1 $WikiRemote $CloneDir 2>$null
    if ($LASTEXITCODE -ne 0) {
        # Empty wiki repository: start a fresh clone.
        New-Item -ItemType Directory -Path $CloneDir | Out-Null
        git -C $CloneDir init -q -b master
        git -C $CloneDir remote add origin $WikiRemote
    }

    Get-ChildItem -Path $CloneDir -Filter "*.md" -File -ErrorAction SilentlyContinue | Remove-Item -Force
    $Pages | ForEach-Object { Copy-Item $_.FullName -Destination $CloneDir -Force }

    git -C $CloneDir add -A
    git -C $CloneDir diff --cached --quiet
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Wiki is already up to date."
        exit 0
    }

    $authorName = if ($env:GIT_AUTHOR_NAME) { $env:GIT_AUTHOR_NAME } else { "HyprlandCypher Wiki Sync" }
    $authorEmail = if ($env:GIT_AUTHOR_EMAIL) { $env:GIT_AUTHOR_EMAIL } else { "cypherdev121@users.noreply.github.com" }
    git -C $CloneDir -c "user.name=$authorName" -c "user.email=$authorEmail" commit -q -m "Sync wiki from repository ($($Pages.Count) pages)"

    Write-Host "Pushing to $WikiRemote ..."
    git -C $CloneDir push -q origin HEAD
    if ($LASTEXITCODE -ne 0) {
        Write-Host "error: push failed." -ForegroundColor Red
        if (Get-Command gh -ErrorAction SilentlyContinue) {
            Write-Host "Try: gh auth setup-git, then run this script again."
        }
        exit 1
    }

    Write-Host "Wiki synced: $($Pages.Count) pages published."
}
finally {
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
}

# Build HyprlandCypher Uninstall.exe and HyprlandCypher-Setup.exe with NSIS.
# Usage (from the repository root):
#   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1 -Version 0.1.0 -SourceDir dist\staging -DistDir dist
param(
  [string]$Version = "0.1.0",
  [string]$SourceDir = "dist\staging",
  [string]$DistDir = "dist",
  [string]$NsisDir = "installer\nsis"
)

$ErrorActionPreference = "Stop"

function Resolve-FullPath([string]$Path) {
  if ([System.IO.Path]::IsPathRooted($Path)) { return [System.IO.Path]::GetFullPath($Path) }
  return [System.IO.Path]::GetFullPath((Join-Path (Get-Location) $Path))
}

$makensis = Get-Command "makensis" -ErrorAction SilentlyContinue
if (-not $makensis) {
  $candidates = @(
    "$env:ProgramFiles\NSIS\makensis.exe",
    "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
  )
  foreach ($c in $candidates) {
    if (Test-Path $c) { $makensis = @{ Source = $c }; break }
  }
}
if (-not $makensis) {
  Write-Error "makensis was not found. Install NSIS 3 (choco install nsis, or winget install NSIS.NSIS) and run this script again."
  exit 1
}
$makensisExe = $makensis.Source
if (-not (Test-Path $makensisExe)) {
  $found = (Get-Command "makensis").Source
  $makensisExe = $found
}

$root      = Resolve-FullPath "."
$source    = Resolve-FullPath $SourceDir
$dist      = Resolve-FullPath $DistDir
$nsis      = Resolve-FullPath $NsisDir
$uninstNsi = Join-Path $nsis "Uninstall.nsi"
$setupNsi  = Join-Path $nsis "HyprlandCypher.nsi"
$uninstExe = Join-Path $dist "Uninstall.exe"
$setupExe  = Join-Path $dist "HyprlandCypher-Setup.exe"

foreach ($f in @($uninstNsi, $setupNsi)) {
  if (-not (Test-Path $f)) { Write-Error "Missing NSIS script: $f"; exit 1 }
}
if (-not (Test-Path $source)) {
  Write-Error "Staging folder not found: $source. Build HyprlandCypher.exe, the UI, themes and locales into it first."
  exit 1
}
if (-not (Test-Path (Join-Path $source "HyprlandCypher.exe"))) {
  Write-Error "Staging folder has no HyprlandCypher.exe: $source"
  exit 1
}
New-Item -ItemType Directory -Force -Path $dist | Out-Null

Write-Host "==> Building Uninstall.exe"
& $makensisExe "/DVERSION=$Version" "/DOUTFILE=$uninstExe" "$uninstNsi"
if ($LASTEXITCODE -ne 0) { Write-Error "makensis failed for Uninstall.nsi (exit $LASTEXITCODE)"; exit $LASTEXITCODE }
if (-not (Test-Path $uninstExe)) { Write-Error "Uninstall.exe was not created"; exit 1 }

Write-Host "==> Copying Uninstall.exe into the staging folder"
Copy-Item -Force $uninstExe (Join-Path $source "Uninstall.exe")

Write-Host "==> Building HyprlandCypher-Setup.exe"
& $makensisExe "/DVERSION=$Version" "/DSOURCE_DIR=$source" "/DOUTFILE=$setupExe" "$setupNsi"
if ($LASTEXITCODE -ne 0) { Write-Error "makensis failed for HyprlandCypher.nsi (exit $LASTEXITCODE)"; exit $LASTEXITCODE }
if (-not (Test-Path $setupExe)) { Write-Error "HyprlandCypher-Setup.exe was not created"; exit 1 }

Write-Host "Done:"
Write-Host "  $uninstExe"
Write-Host "  $setupExe"

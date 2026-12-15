# Builds the workspace and publishes this checkout's gallery launcher.
#
# Every driver launches `<repo>\target\gallery\herogpui-gallery.exe`, a COPY of
# the image cargo wrote for THIS checkout, with a stamp beside it
# (`herogpui-gallery.stamp.json`: repo root, git HEAD, a hash of the working
# tree, build time). A copy, not a link: with a shared CARGO_TARGET_DIR another
# checkout's build overwrites the cargo image, and a link would then silently
# serve that other checkout's code. The drivers refuse a launcher whose
# `--build-info` names a different source tree or whose stamp no longer matches
# the tree (see `Assert-GalleryLauncher` in control.ps1).
#
# `smoke.ps1` and `capture2.ps1` launch the gallery dozens of times, and Windows
# keeps an image locked for a moment after its process dies, so a build or copy
# started right after one of them can fail with `Access is denied`. Locked
# images are moved aside rather than deleted.
#
# Only processes running this checkout's launcher are stopped; other checkouts'
# runs are left alone.
param([switch]$Quiet)

. (Join-Path $PSScriptRoot "control.ps1")

$ErrorActionPreference = 'Stop'
$repo = Get-GalleryRepo
$launcher = Get-GalleryLauncher -Repo $repo
$stamp = Get-GalleryStampPath -Repo $repo

Push-Location $repo
try {
    # `target_directory` honors CARGO_TARGET_DIR and `.cargo/config.toml`.
    $metadata = cargo metadata --format-version 1 --no-deps | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0 -or -not $metadata.target_directory) {
        Write-Host "cargo metadata failed; cannot find the target directory" -ForegroundColor Red
        exit 1
    }
    $exe = Join-Path $metadata.target_directory "debug\herogpui-gallery.exe"
    $moved = Join-Path $metadata.target_directory "debug\herogpui-gallery.locked.exe"

    Stop-GalleryLauncher -Repo $repo

    # Opening the image for read/write can succeed while *deleting* it still fails --
    # cargo needs DELETE access, and a closed process (or an antivirus scan) can hold
    # exactly that. So do not probe: move the old image out of the way. Renaming
    # works where deleting does not, and cargo then writes a fresh one.
    Remove-Item $moved -Force -ErrorAction SilentlyContinue
    if (Test-Path $exe) {
        for ($i = 0; $i -lt 20; $i++) {
            try { Rename-Item $exe $moved -Force -ErrorAction Stop; break }
            catch { Start-Sleep -Milliseconds 300 }
        }
        if (Test-Path $exe) {
            Write-Host "could not move herogpui-gallery.exe aside; the build will likely fail" -ForegroundColor Yellow
        }
    }

    # Stamp the tree as it was when the build started: an edit made while cargo
    # runs then reads as stale instead of being blessed.
    $tree = Get-GalleryTreeState -Repo $repo
    cargo build --workspace
    $code = $LASTEXITCODE
    Remove-Item $moved -Force -ErrorAction SilentlyContinue
    if ($code -ne 0) {
        Write-Host "build failed ($code) -- do not trust screenshots taken after this" -ForegroundColor Red
        exit $code
    }
    if (-not (Test-Path $exe)) {
        Write-Host "build ok but cargo wrote no $exe" -ForegroundColor Red
        exit 1
    }

    [void][System.IO.Directory]::CreateDirectory((Split-Path $launcher -Parent))
    Remove-Item $stamp -Force -ErrorAction SilentlyContinue
    # Same move-aside rule for the launcher itself.
    $launcherMoved = "$launcher.locked"
    Remove-Item $launcherMoved -Force -ErrorAction SilentlyContinue
    if (Test-Path $launcher) {
        for ($i = 0; $i -lt 20; $i++) {
            try { Rename-Item $launcher $launcherMoved -Force -ErrorAction Stop; break }
            catch { Start-Sleep -Milliseconds 300 }
        }
    }
    Copy-Item $exe $launcher -Force
    Remove-Item $launcherMoved -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path $launcher)) {
        Write-Host "build ok but $launcher is missing -- captures would launch nothing" -ForegroundColor Red
        exit 1
    }

    # The copy must come from this checkout: with a shared target another
    # checkout may have written the image between cargo and the copy.
    $infoText = (& $launcher --build-info 2>$null | Select-Object -First 1)
    $problem = Test-GalleryBuildInfo -InfoText "$infoText" -Repo $repo
    if ($problem) {
        Remove-Item $launcher -Force -ErrorAction SilentlyContinue
        Write-Host "build ok but the image is not this checkout's: $problem" -ForegroundColor Red
        exit 1
    }
    Write-GalleryStamp -Repo $repo -Tree $tree -Launcher $launcher
    if (-not $Quiet) {
        Write-Host "build ok: $launcher" -ForegroundColor Green
        Write-Host "  source: $(($infoText | ConvertFrom-Json).source_dir)  head: $($tree.head)"
    }
} finally {
    Pop-Location
}

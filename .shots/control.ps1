# Shared file protocol for batch and smoke drivers. Requires PowerShell 7.
# Publish complete UTF-8 requests atomically; never expose a truncated command
# which contains a new sequence number and the previous page's defaults.
function Write-GalleryControl {
    param(
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][string[]]$Lines
    )
    $ErrorActionPreference = 'Stop'
    $temporary = "$Path.$([Guid]::NewGuid().ToString('N')).tmp"
    $ack = [System.IO.Path]::ChangeExtension($Path, '.ack')
    $errorPath = [System.IO.Path]::ChangeExtension($Path, '.error')
    try {
        [System.IO.File]::WriteAllText(
            $temporary,
            ($Lines -join "`n"),
            [System.Text.UTF8Encoding]::new($false)
        )
        Remove-Item $ack, $errorPath -ErrorAction SilentlyContinue
        [System.IO.File]::Move($temporary, $Path, $true)
    } finally {
        Remove-Item $temporary -ErrorAction SilentlyContinue
    }
}

function Wait-GalleryControl {
    param(
        [Parameter(Mandatory)][System.Diagnostics.Process]$Process,
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][string]$Sequence,
        [int]$TimeoutMs = 3600
    )
    $ack = [System.IO.Path]::ChangeExtension($Path, '.ack')
    $errorPath = [System.IO.Path]::ChangeExtension($Path, '.error')
    $elapsed = [System.Diagnostics.Stopwatch]::StartNew()
    while ($elapsed.ElapsedMilliseconds -lt $TimeoutMs) {
        if ($Process.HasExited) {
            return @{ ok = $false; error = 'gallery exited before acknowledging' }
        }
        $reported = @(Get-Content $errorPath -ErrorAction SilentlyContinue)
        if ($reported.Count -gt 0 -and $reported[0] -ceq "seq=$Sequence") {
            return @{ ok = $false; error = ($reported -join ' ') }
        }
        $seen = Get-Content $ack -Raw -ErrorAction SilentlyContinue
        if ($seen -and $seen.Trim() -ceq $Sequence) {
            return @{ ok = $true; error = '' }
        }
        Start-Sleep -Milliseconds 50
    }
    return @{ ok = $false; error = "no rendered-frame acknowledgement for $Sequence" }
}

# -- per-checkout launcher ---------------------------------------------------
# Every driver launches `<repo>\target\gallery\herogpui-gallery.exe`, a COPY of
# the image `rebuild.ps1` built from this checkout (a hard link into a shared
# CARGO_TARGET_DIR would follow the next build from any other checkout). The
# stamp beside it records which tree the copy was built from, and the binary's
# own `--build-info` says which source directory it was compiled in; a driver
# refuses to run a launcher that fails either check.

function Get-GalleryRepo {
    # `.shots` sits directly under the repository root.
    return [System.IO.Path]::GetFullPath((Split-Path $PSScriptRoot -Parent)).TrimEnd('\', '/')
}

function Get-GalleryLauncher {
    param([string]$Repo = (Get-GalleryRepo))
    return Join-Path $Repo 'target\gallery\herogpui-gallery.exe'
}

function Get-GalleryStampPath {
    param([string]$Repo = (Get-GalleryRepo))
    return Join-Path $Repo 'target\gallery\herogpui-gallery.stamp.json'
}

function ConvertTo-GalleryPathKey([string]$Path) {
    return [System.IO.Path]::GetFullPath($Path).TrimEnd('\', '/').Replace('/', '\').ToLowerInvariant()
}

# The state of the tree that determines the gallery binary: HEAD, plus a hash of
# the working-tree diff against HEAD and of every untracked file (name and
# content) under the build inputs.
function Get-GalleryTreeState {
    param([string]$Repo = (Get-GalleryRepo))
    $paths = @('crates', 'gallery', 'examples', 'Cargo.toml', 'Cargo.lock')
    $head = & git -C $Repo rev-parse HEAD 2>$null
    if ($LASTEXITCODE -ne 0 -or -not $head) { throw "cannot read git HEAD in $Repo" }
    $diff = (& git -C $Repo -c core.safecrlf=false diff HEAD --no-color -- @paths 2>$null) -join "`n"
    $untracked = @(& git -C $Repo ls-files --others --exclude-standard -- @paths 2>$null | Sort-Object)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $builder = [System.Text.StringBuilder]::new()
        [void]$builder.Append($diff).Append("`n--untracked--`n")
        foreach ($file in $untracked) {
            $full = Join-Path $Repo $file
            $contentHash = if (Test-Path -LiteralPath $full -PathType Leaf) {
                (Get-FileHash -LiteralPath $full -Algorithm SHA256).Hash
            } else { 'missing' }
            [void]$builder.Append($file).Append(' ').Append($contentHash).Append("`n")
        }
        $bytes = [System.Text.Encoding]::UTF8.GetBytes($builder.ToString())
        $digest = -join ($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString('x2') })
    } finally { $sha.Dispose() }
    return @{ head = "$head".Trim(); diff_sha256 = $digest }
}

function Write-GalleryStamp {
    param([string]$Repo = (Get-GalleryRepo), [Parameter(Mandatory)][hashtable]$Tree, [Parameter(Mandatory)][string]$Launcher)
    $stamp = [ordered]@{
        repo        = $Repo
        head        = $Tree.head
        diff_sha256 = $Tree.diff_sha256
        exe_length  = (Get-Item -LiteralPath $Launcher).Length
        built_at    = [DateTime]::UtcNow.ToString('o')
    }
    $path = Get-GalleryStampPath -Repo $Repo
    [System.IO.File]::WriteAllText($path, ($stamp | ConvertTo-Json), [System.Text.UTF8Encoding]::new($false))
}

# Returns an error string, or $null when `--build-info` names `<repo>\gallery`.
function Test-GalleryBuildInfo {
    param([string]$InfoText, [string]$Repo = (Get-GalleryRepo))
    try { $info = $InfoText | ConvertFrom-Json -ErrorAction Stop }
    catch { return "the launcher's --build-info is not JSON (a binary older than the flag?): run .shots/rebuild.ps1" }
    if (-not $info.source_dir) { return "the launcher's --build-info has no source_dir: run .shots/rebuild.ps1" }
    $want = Join-Path $Repo 'gallery'
    if ((ConvertTo-GalleryPathKey $info.source_dir) -ne (ConvertTo-GalleryPathKey $want)) {
        return "the launcher was built from a different checkout: it reports source $($info.source_dir), this checkout is $want. Run .shots/rebuild.ps1"
    }
    return $null
}

# Returns @{ fatal = <string|$null>; stale = <string|$null> }. A stamp for another
# repository path is fatal; a missing, unreadable or out-of-date stamp is stale
# (overridable with -AllowStale).
function Test-GalleryStamp {
    param([object]$Stamp, [string]$Repo = (Get-GalleryRepo), [hashtable]$Tree, [long]$ExeLength = -1)
    if ($null -eq $Stamp) {
        return @{ fatal = $null; stale = 'no build stamp beside the launcher; run .shots/rebuild.ps1' }
    }
    if (-not $Stamp.repo -or (ConvertTo-GalleryPathKey $Stamp.repo) -ne (ConvertTo-GalleryPathKey $Repo)) {
        return @{ fatal = "the build stamp belongs to another checkout ($($Stamp.repo)), not $Repo. Run .shots/rebuild.ps1"; stale = $null }
    }
    if ($Stamp.head -ne $Tree.head) {
        return @{ fatal = $null; stale = "the launcher is stale: built at $($Stamp.head), HEAD is now $($Tree.head). Run .shots/rebuild.ps1" }
    }
    if ($Stamp.diff_sha256 -ne $Tree.diff_sha256) {
        return @{ fatal = $null; stale = 'the launcher is stale: the working tree changed since it was built (crates/, gallery/, examples/, Cargo.toml or Cargo.lock). Run .shots/rebuild.ps1' }
    }
    if ($ExeLength -ge 0 -and $Stamp.exe_length -ne $ExeLength) {
        return @{ fatal = $null; stale = 'the launcher image does not match its build stamp. Run .shots/rebuild.ps1' }
    }
    return @{ fatal = $null; stale = $null }
}

# Throws for a fatal verdict or, without -AllowStale, a stale one; with it, warns.
function Resolve-GalleryStampVerdict {
    param([hashtable]$Verdict, [switch]$AllowStale)
    if ($Verdict.fatal) { throw $Verdict.fatal }
    if ($Verdict.stale) {
        if (-not $AllowStale) { throw "$($Verdict.stale) (or pass -AllowStale to run it anyway)" }
        Write-Warning "-AllowStale: $($Verdict.stale)"
    }
}

# Verifies the launcher and returns its path; throws when it must not be used.
# `-AllowStale` downgrades a stale or missing stamp to a warning. A launcher
# built from another checkout is never accepted.
function Assert-GalleryLauncher {
    param([switch]$AllowStale, [string]$Repo = (Get-GalleryRepo))
    $launcher = Get-GalleryLauncher -Repo $Repo
    if (-not (Test-Path -LiteralPath $launcher)) {
        throw "gallery launcher not found: $launcher -- run .shots/rebuild.ps1"
    }
    $infoText = (& $launcher --build-info 2>$null | Select-Object -First 1)
    $problem = Test-GalleryBuildInfo -InfoText "$infoText" -Repo $Repo
    if ($problem) { throw $problem }
    $stamp = $null
    $stampPath = Get-GalleryStampPath -Repo $Repo
    if (Test-Path -LiteralPath $stampPath) {
        try { $stamp = Get-Content -LiteralPath $stampPath -Raw | ConvertFrom-Json -ErrorAction Stop } catch { $stamp = $null }
    }
    $verdict = Test-GalleryStamp -Stamp $stamp -Repo $Repo -Tree (Get-GalleryTreeState -Repo $Repo) `
        -ExeLength (Get-Item -LiteralPath $launcher).Length
    Resolve-GalleryStampVerdict -Verdict $verdict -AllowStale:$AllowStale
    return $launcher
}

# Stops only processes running THIS checkout's launcher image. Never by name.
function Stop-GalleryLauncher {
    param([string]$Repo = (Get-GalleryRepo))
    $launcher = ConvertTo-GalleryPathKey (Get-GalleryLauncher -Repo $Repo)
    foreach ($process in @(Get-Process -ErrorAction SilentlyContinue)) {
        $image = $null
        try { $image = $process.Path } catch { }
        if ($image -and (ConvertTo-GalleryPathKey $image) -eq $launcher) {
            try { $process.Kill(); [void]$process.WaitForExit(5000) } catch { }
        }
    }
}

# -- in-process input ---------------------------------------------------------
# Posted Win32 input carries no modifier state and cannot name a control. A
# step list that uses `@id` targets or a modifier chord is sent through the
# gallery's own `input=` control request instead.

function Test-GalleryNeedsControlInput {
    param([string]$Do)
    foreach ($token in ($Do -split '\s+')) {
        if ($token -eq '') { continue }
        $kind, $arg = $token.Split(':', 2)
        if ($kind -in @('scroll', 'scroll-x')) { return $true }
        if ($arg -and $arg.StartsWith('@')) { return $true }
        if ($kind -eq 'key' -and $arg -match '^(ctrl|control|shift|alt|cmd|super|win|secondary|function|fn)[-+].') { return $true }
    }
    return $false
}

# Converts a driver step list to a control `input=` value. Bitmap coordinates
# are window-relative physical pixels; the gallery wants client points.
function ConvertTo-GalleryInput {
    param([string]$Do, [double]$OffX = 0, [double]$OffY = 0, [double]$Scale = 1.0, [int]$WheelX = 600, [int]$WheelY = 400)
    $point = {
        param([string]$pair)
        $xy = $pair.Split(',')
        if ($xy.Count -ne 2) { throw "expected x,y: $pair" }
        $x = ([double]$xy[0] - $OffX) / $Scale
        $y = ([double]$xy[1] - $OffY) / $Scale
        return ('{0},{1}' -f $x.ToString('0.##', [cultureinfo]::InvariantCulture), $y.ToString('0.##', [cultureinfo]::InvariantCulture))
    }
    $out = [System.Collections.Generic.List[string]]::new()
    foreach ($token in ($Do -split '\s+')) {
        if ($token -eq '') { continue }
        $kind, $arg = $token.Split(':', 2)
        if ($arg -and $arg.StartsWith('@')) {
            if ($kind -in @('click', 'move', 'down', 'up', 'scroll', 'scroll-x')) { $out.Add($token); continue }
            throw "step '$token' does not take an @id target"
        }
        switch ($kind) {
            { $_ -in @('click', 'move', 'down', 'up') } { $out.Add("${kind}:$(& $point $arg)") }
            { $_ -in @('scroll', 'scroll-x') } {
                $at, $delta = $arg.Substring(0, $arg.LastIndexOf(',')), $arg.Substring($arg.LastIndexOf(',') + 1)
                $out.Add("${kind}:$(& $point $at),$delta")
            }
            'dblclick' { $p = & $point $arg; $out.Add("click:$p"); $out.Add('wait:60'); $out.Add("click:$p") }
            'drag' {
                $ends = $arg.Split('>')
                $a = $ends[0].Split(','); $b = $ends[1].Split(',')
                $out.Add("down:$(& $point $ends[0])")
                for ($s = 1; $s -le 8; $s++) {
                    $ix = [double]$a[0] + ([double]$b[0] - [double]$a[0]) * $s / 8
                    $iy = [double]$a[1] + ([double]$b[1] - [double]$a[1]) * $s / 8
                    $out.Add("drag:$(& $point "$ix,$iy")")
                }
                $out.Add("up:$(& $point $ends[1])")
            }
            'key' {
                $spec, $times = $arg.Split('*', 2)
                $n = if ($times) { [int]$times } else { 1 }
                # Posted input spells chords `ctrl+a`; the gallery parses `ctrl-a`.
                $spec = $spec -replace '^((?:(?:ctrl|control|shift|alt|cmd|super|win|secondary|function|fn)[-+])+)', { $_.Value.Replace('+', '-') }
                for ($i = 0; $i -lt $n; $i++) { $out.Add("key:$spec") }
            }
            'type' { $out.Add($token) }
            'wheel' {
                $n = [int]$arg
                if ($n -ne 0) { $out.Add("scroll:$(& $point "$WheelX,$WheelY"),$(-120 * $n)") }
            }
            'wait' { $out.Add($token) }
            default { throw "unknown step '$token'" }
        }
    }
    return ($out -join ' ')
}

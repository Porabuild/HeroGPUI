# Exercises the file protocol without a GUI or a gallery build.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'control.ps1')

function Assert-Control([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

$directory = Join-Path ([System.IO.Path]::GetTempPath()) "herogpui-control-test-$([Guid]::NewGuid().ToString('N'))"
[void][System.IO.Directory]::CreateDirectory($directory)
$control = Join-Path $directory 'control.txt'
$ack = [System.IO.Path]::ChangeExtension($control, '.ack')
$errorPath = [System.IO.Path]::ChangeExtension($control, '.error')
$process = [System.Diagnostics.Process]::GetCurrentProcess()
try {
    [System.IO.File]::WriteAllText($ack, 'old')
    [System.IO.File]::WriteAllText($errorPath, 'old error')
    Write-GalleryControl -Path $control -Lines @('seq=1', 'page=Button', 'section=État')
    Assert-Control ([System.IO.File]::ReadAllText($control) -eq "seq=1`npage=Button`nsection=État") 'publish must retain the complete UTF-8 request'
    $bytes = [System.IO.File]::ReadAllBytes($control)
    Assert-Control ($bytes[0] -eq [byte][char]'s') 'publish must not add a UTF-8 BOM'
    Assert-Control (-not (Test-Path $ack) -and -not (Test-Path $errorPath)) 'new requests must retire previous result files'
    Assert-Control (@(Get-ChildItem $directory -Filter '*.tmp').Count -eq 0) 'publish must leave no temporary files'

    [System.IO.File]::WriteAllText($ack, 'other')
    $result = Wait-GalleryControl -Process $process -Path $control -Sequence '1' -TimeoutMs 100
    Assert-Control (-not $result.ok) 'a different sequence cannot acknowledge this request'
    [System.IO.File]::WriteAllText($ack, '1')
    $result = Wait-GalleryControl -Process $process -Path $control -Sequence '1'
    Assert-Control $result.ok 'the matching sequence must acknowledge the request'
    [System.IO.File]::WriteAllText($errorPath, "seq=1`nerror=unknown page")
    $result = Wait-GalleryControl -Process $process -Path $control -Sequence '1'
    Assert-Control (-not $result.ok -and $result.error.Contains('unknown page')) 'a matching error must surface even if a stale acknowledgement exists'

    [System.IO.File]::WriteAllText($ack, 'RUN-A')
    [System.IO.File]::WriteAllText($errorPath, "seq=RUN-A`nerror=wrong case")
    $result = Wait-GalleryControl -Process $process -Path $control -Sequence 'run-a' -TimeoutMs 100
    Assert-Control (-not $result.ok -and -not $result.error.Contains('wrong case')) 'sequences must match case for acknowledgements and errors'

    # Exercise the real drivers' cleanup blocks after a publication failure.
    # Skip their Win32 bootstrap so this failure path also runs without a GUI.
    foreach ($driver in @('batch.ps1', 'smoke.ps1')) {
        $tokens = $null; $parseErrors = $null
        $ast = [System.Management.Automation.Language.Parser]::ParseFile(
            (Join-Path $PSScriptRoot $driver), [ref]$tokens, [ref]$parseErrors)
        Assert-Control ($parseErrors.Count -eq 0) "$driver must parse"
        $loop = if ($driver -eq 'batch.ps1') { 'foreach ($step in $Steps)' } else { 'if ($PerProcess)' }
        $lifecycle = $ast.Find({
            param($node)
            $node -is [System.Management.Automation.Language.TryStatementAst] -and
                $node.Body.Extent.Text.Contains($loop)
        }, $true)
        Assert-Control ($null -ne $lifecycle -and $null -ne $lifecycle.Finally) "$driver must own its loop in try/finally"
        $body = $lifecycle.Body.Extent.Text
        $entry = if ($driver -eq 'batch.ps1') { '$failed = @()' } else { 'if ($PerProcess)' }
        $offset = $body.IndexOf($entry)
        Assert-Control ($offset -gt 0) "$driver must contain the loop setup"
        $failurePath = [scriptblock]::Create('try {' + $body.Substring($offset) + ' finally ' + $lifecycle.Finally.Extent.Text)
        $caseDirectory = Join-Path $directory $driver
        [void][System.IO.Directory]::CreateDirectory($caseDirectory)
        & {
            $control = Join-Path $caseDirectory 'blocked.txt'
            $ack = [System.IO.Path]::ChangeExtension($control, '.ack')
            $errorPath = [System.IO.Path]::ChangeExtension($control, '.error')
            [void][System.IO.Directory]::CreateDirectory($control)
            $psi = [System.Diagnostics.ProcessStartInfo]::new((Join-Path $PSHOME $(if ($IsWindows) { 'pwsh.exe' } else { 'pwsh' })))
            $psi.UseShellExecute = $false
            foreach ($argument in @('-NoProfile', '-NonInteractive', '-Command', 'Start-Sleep -Seconds 30')) {
                [void]$psi.ArgumentList.Add($argument)
            }
            $p = [System.Diagnostics.Process]::new()
            $p.StartInfo = $psi
            [void]$p.Start()
            $observer = [System.Diagnostics.Process]::GetProcessById($p.Id)
            $started = $true
            $Steps = @(@{page='Button'})
            $pages = @('Button')
            $PerProcess = $false; $NoShot = $true; $Quiet = $true
            $session = $null
            $sw = [System.Diagnostics.Stopwatch]::StartNew()
            function Start-Gallery { return @{proc=$p; err=[System.Threading.Tasks.Task]::FromResult('')} }
            $priorControl = $env:HEROGPUI_CONTROL
            $rejected = $false
            try {
                try { & $failurePath }
                catch {
                    # `File::Move` onto the directory this case puts in the way is
                    # rejected differently per platform: Unix raises IOException,
                    # Windows an UnauthorizedAccessException, which does not derive
                    # from it. Both mean the publication was refused.
                    $inner = $_.Exception.InnerException
                    Assert-Control (($inner -is [System.IO.IOException]) -or ($inner -is [System.UnauthorizedAccessException])) "$driver must fail because publication was rejected: $_"
                    $rejected = $true
                }
                Assert-Control $rejected "$driver must surface publication failure"
                Assert-Control $observer.HasExited "$driver must stop the child after publication failure"
                Assert-Control (-not (Test-Path $control) -and -not (Test-Path $ack) -and -not (Test-Path $errorPath)) "$driver must remove control results after stopping the child"
                Assert-Control ($env:HEROGPUI_CONTROL -ceq $priorControl) "$driver must preserve its caller's environment"
            } finally {
                if (-not $observer.HasExited) { $observer.Kill(); $observer.WaitForExit() }
                $observer.Dispose()
                $p.Dispose()
            }
        }
    }

    if ($IsWindows) {
        $before = [System.IO.File]::ReadAllText($control)
        $locked = [System.IO.File]::Open($control, 'Open', 'Read', 'None')
        $rejected = $false
        try {
            try {
                Write-GalleryControl -Path $control -Lines @('seq=2', 'page=Select')
            } catch {
                $rejected = $true
            }
        } finally {
            $locked.Dispose()
        }
        Assert-Control $rejected 'a locked destination must reject publication'
        Assert-Control ([System.IO.File]::ReadAllText($control) -eq $before) 'failed publication must preserve the previous request'
        Assert-Control (@(Get-ChildItem $directory -Filter '*.tmp').Count -eq 0) 'failed publication must remove its temporary file'
    }
    # -- launcher resolver, build-info and stamp checks ------------------------
    $repoRoot = Get-GalleryRepo
    Assert-Control ((Get-GalleryLauncher) -eq (Join-Path $repoRoot 'target\gallery\herogpui-gallery.exe')) 'the launcher is per checkout, under <repo>\target\gallery'
    Assert-Control ((Get-GalleryLauncher) -notlike 'E:\work\HeroGPUI\target\debug*') 'the launcher must not be the fixed main-checkout path'

    $info = '{"source_dir":"' + (Join-Path $repoRoot 'gallery').Replace('\', '\\') + '","version":"1","debug_assertions":true}'
    Assert-Control ($null -eq (Test-GalleryBuildInfo -InfoText $info -Repo $repoRoot)) 'build-info naming this checkout must pass'
    $upper = $info.Replace((Join-Path $repoRoot 'gallery').Replace('\', '\\'), (Join-Path $repoRoot 'gallery').ToUpperInvariant().Replace('\', '/'))
    Assert-Control ($null -eq (Test-GalleryBuildInfo -InfoText $upper -Repo $repoRoot)) 'source_dir compares case-insensitively and normalized'
    $other = '{"source_dir":"C:\\somewhere\\else\\gallery"}'
    $problem = Test-GalleryBuildInfo -InfoText $other -Repo $repoRoot
    Assert-Control ($problem -and $problem.Contains('somewhere') -and $problem.Contains((Join-Path $repoRoot 'gallery'))) 'a foreign source_dir must be refused naming both paths'
    Assert-Control ($null -ne (Test-GalleryBuildInfo -InfoText 'not json' -Repo $repoRoot)) 'unreadable build-info must be refused'

    # A throwaway git repository stands in for a checkout.
    $fake = Join-Path $directory 'checkout'
    [void][System.IO.Directory]::CreateDirectory((Join-Path $fake 'gallery'))
    [void][System.IO.Directory]::CreateDirectory((Join-Path $fake 'docs'))
    [System.IO.File]::WriteAllText((Join-Path $fake 'gallery\a.rs'), "fn a() {}`n")
    [System.IO.File]::WriteAllText((Join-Path $fake 'Cargo.toml'), "[workspace]`n")
    [System.IO.File]::WriteAllText((Join-Path $fake 'docs\note.md'), "note`n")
    & git -C $fake init -q 2>$null
    & git -C $fake -c user.name=t -c user.email=t@example.com add -A 2>$null
    & git -C $fake -c user.name=t -c user.email=t@example.com commit -q -m base 2>$null
    $clean = Get-GalleryTreeState -Repo $fake
    $fresh = @{ repo = $fake; head = $clean.head; diff_sha256 = $clean.diff_sha256; exe_length = 10 }
    $verdict = Test-GalleryStamp -Stamp ([pscustomobject]$fresh) -Repo $fake -Tree $clean -ExeLength 10
    Assert-Control (-not $verdict.fatal -and -not $verdict.stale) 'a stamp of the current tree must pass'
    Assert-Control ((Get-GalleryTreeState -Repo $fake).diff_sha256 -eq $clean.diff_sha256) 'the tree hash must be stable'

    # Known negative: a stamp written for another repository path is refused.
    $moved = $fresh.Clone(); $moved.repo = Join-Path $directory 'another-checkout'
    $foreign = [pscustomobject]$moved
    $verdict = Test-GalleryStamp -Stamp $foreign -Repo $fake -Tree $clean -ExeLength 10
    Assert-Control ($verdict.fatal -and $verdict.fatal.Contains('another checkout')) 'a stamp from another repo path must be refused'
    $threw = $false
    try { Resolve-GalleryStampVerdict -Verdict $verdict -AllowStale } catch { $threw = $true }
    Assert-Control $threw '-AllowStale must not override a foreign stamp'

    # Known negative: changing a tracked source marks the launcher stale.
    [System.IO.File]::WriteAllText((Join-Path $fake 'gallery\a.rs'), "fn a() { 1; }`n")
    $changed = Get-GalleryTreeState -Repo $fake
    Assert-Control ($changed.diff_sha256 -ne $clean.diff_sha256) 'editing a tracked source must change the tree hash'
    $verdict = Test-GalleryStamp -Stamp ([pscustomobject]$fresh) -Repo $fake -Tree $changed -ExeLength 10
    Assert-Control ($verdict.stale -and $verdict.stale.Contains('stale') -and $verdict.stale.Contains('rebuild.ps1')) 'a changed tree must be refused as stale'
    $threw = $false
    try { Resolve-GalleryStampVerdict -Verdict $verdict } catch { $threw = $_.Exception.Message.Contains('-AllowStale') }
    Assert-Control $threw 'a stale launcher must be refused unless -AllowStale is given'
    $warnings = Resolve-GalleryStampVerdict -Verdict $verdict -AllowStale 3>&1
    Assert-Control (("$warnings") -match 'AllowStale' -and ("$warnings") -match 'stale') '-AllowStale must warn instead of refusing'
    [System.IO.File]::WriteAllText((Join-Path $fake 'gallery\a.rs'), "fn a() {}`n")
    Assert-Control ((Get-GalleryTreeState -Repo $fake).diff_sha256 -eq $clean.diff_sha256) 'reverting the edit must restore the hash'

    # An untracked build input, or a content edit of one, is stale too; a file
    # outside the build inputs is not.
    [System.IO.File]::WriteAllText((Join-Path $fake 'gallery\new.rs'), "fn n() {}`n")
    $untracked = Get-GalleryTreeState -Repo $fake
    Assert-Control ($untracked.diff_sha256 -ne $clean.diff_sha256) 'a new untracked source must change the tree hash'
    [System.IO.File]::WriteAllText((Join-Path $fake 'gallery\new.rs'), "fn n() { 2; }`n")
    Assert-Control ((Get-GalleryTreeState -Repo $fake).diff_sha256 -ne $untracked.diff_sha256) 'editing an untracked source must change the tree hash'
    Remove-Item (Join-Path $fake 'gallery\new.rs')
    [System.IO.File]::WriteAllText((Join-Path $fake 'docs\note.md'), "edited`n")
    Assert-Control ((Get-GalleryTreeState -Repo $fake).diff_sha256 -eq $clean.diff_sha256) 'docs outside the build inputs must not make the launcher stale'
    $verdict = Test-GalleryStamp -Stamp $null -Repo $fake -Tree $clean
    Assert-Control ($verdict.stale -and $verdict.stale.Contains('no build stamp')) 'a missing stamp must be refused as stale'

    # A launcher that is not there says how to build it.
    $threw = $false
    try { [void](Assert-GalleryLauncher -Repo $fake) } catch { $threw = $_.Exception.Message.Contains('rebuild.ps1') }
    Assert-Control $threw 'a missing launcher must point at rebuild.ps1'

    # Only this checkout's processes are stopped, never by name.
    $scripts = Get-ChildItem $PSScriptRoot -Filter '*.ps1' | Where-Object Name -ne 'test-control.ps1'
    foreach ($script in $scripts) {
        $text = [System.IO.File]::ReadAllText($script.FullName)
        Assert-Control ($text -notmatch 'Get-Process\s+-Name' -and $text -notmatch 'taskkill') "$($script.Name) must not kill processes by name"
        Assert-Control ($text -notmatch 'E:\\work\\HeroGPUI\\target') "$($script.Name) must not hard-code the main checkout's binary"
    }

    # `@id` targets and chords select the in-process path; plain steps stay posted.
    Assert-Control (Test-GalleryNeedsControlInput 'click:@trigger') '@id steps need in-process input'
    Assert-Control (Test-GalleryNeedsControlInput 'click:1,2 key:shift+tab') 'a modifier chord needs in-process input'
    Assert-Control (Test-GalleryNeedsControlInput 'key:ctrl-a') 'a dash chord needs in-process input'
    Assert-Control (Test-GalleryNeedsControlInput 'scroll:100,200,-120') 'scroll steps need in-process input'
    Assert-Control (Test-GalleryNeedsControlInput 'scroll-x:100,200,-120') 'scroll-x steps need in-process input'
    Assert-Control (-not (Test-GalleryNeedsControlInput 'click:1,2 key:tab key:down*3 type:hi wait:50')) 'plain steps stay posted'
    $converted = ConvertTo-GalleryInput -Do 'click:@a/b key:shift+tab key:ctrl+a*2 scroll:@l,-5 wheel:1' -Scale 1
    Assert-Control ($converted -eq 'click:@a/b key:shift-tab key:ctrl-a key:ctrl-a scroll:@l,-5 scroll:600,400,-120') "unexpected conversion: $converted"
    Assert-Control (Test-GalleryNeedsControlInput 'click:@role=Button&name=Show_suggestions') 'semantic selectors need in-process input'
    $selector = ConvertTo-GalleryInput -Do 'click:@role=Button&name=Show_suggestions scroll:@role=List&nth=2,-5' -Scale 1
    Assert-Control ($selector -eq 'click:@role=Button&name=Show_suggestions scroll:@role=List&nth=2,-5') "selectors must pass through unchanged: $selector"
    $scaled = ConvertTo-GalleryInput -Do 'click:158,121' -OffX 8 -OffY 31 -Scale 1.5
    Assert-Control ($scaled -eq 'click:100,60') "client pixels must become points: $scaled"
    $threw = $false
    try { [void](ConvertTo-GalleryInput -Do 'key:@x') } catch { $threw = $true }
    Assert-Control $threw 'an @id on a step that takes none must be refused'

    Write-Host 'Control protocol tests passed.'
} finally {
    Remove-Item $directory -Recurse -Force
    $process.Dispose()
}

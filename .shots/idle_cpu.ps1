# Idle CPU of one or more gallery builds, without touching the user's screen.
#
#   pwsh .shots/idle_cpu.ps1 -Exe old.exe,new.exe -Page Spinner,Skeleton -Runs 5
#
# Each build sits untouched on each page while this reads its CPU time and peak
# memory. Runs of the builds alternate, so a busy machine affects all of them.
#
# The gallery is a console program, so starting it directly opens a console that
# takes focus, and GPUI refuses an off-screen start position on Windows, so its
# window opens mid-screen before a driver can move it. This starts it on a
# separate Windows desktop that is never switched to: its windows cannot appear
# on the user's screen or take their focus, and they still render.
#
# GPUI limits an inactive window to 30 frames a second, which hides the cost of
# an uncapped animation. So the window is active on its own desktop, as it is
# when someone uses the app; `-Inactive` measures the limited case.
#
# Use release builds. The cost depends on the display's refresh rate, which is
# printed with the result. Exit 1 when a build does not run, or when it is not
# rendering (no CPU at all), so a dead window never reads as a fast one.
param(
    [Parameter(Mandatory)][string[]]$Exe,
    [string[]]$Page = @('Introduction', 'Spinner', 'Skeleton', 'Progress Bar'),
    [ValidateRange(1, 50)][int]$Runs = 5,
    [int]$Milliseconds = 3000,
    [int]$SettleMilliseconds = 1800,
    [switch]$Inactive
)
$ErrorActionPreference = 'Stop'

Add-Type @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class HiddenDesktop {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct STARTUPINFO {
        public int cb; public string reserved, desktop, title;
        public int x, y, w, h, cx, cy, fill, flags; public short show, reserved2;
        public IntPtr reserved3, input, output, error;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct PROCESS_INFORMATION { public IntPtr process, thread; public int pid, tid; }
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, int flags, uint access, IntPtr security);
    [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcessW(string app, IntPtr command, IntPtr process, IntPtr thread, bool inherit,
        uint flags, IntPtr environment, string directory, ref STARTUPINFO startup, out PROCESS_INFORMATION info);
    const uint GENERIC_ALL = 0x10000000, CREATE_NO_WINDOW = 0x08000000;
    static IntPtr desktop;
    static string name;
    public static void Open() {
        name = "herogpui-idle-" + Guid.NewGuid().ToString("N");
        desktop = CreateDesktopW(name, IntPtr.Zero, IntPtr.Zero, 0, GENERIC_ALL, IntPtr.Zero);
        if (desktop == IntPtr.Zero) throw new Win32Exception();
    }
    public static int Start(string exe) {
        var startup = new STARTUPINFO { desktop = name };
        startup.cb = Marshal.SizeOf(startup);
        PROCESS_INFORMATION info;
        if (!CreateProcessW(exe, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, false, CREATE_NO_WINDOW, IntPtr.Zero, null, ref startup, out info))
            throw new Win32Exception();
        CloseHandle(info.thread); CloseHandle(info.process);
        return info.pid;
    }
    public static void Close() { if (desktop != IntPtr.Zero) { CloseDesktop(desktop); desktop = IntPtr.Zero; } }
}
'@

$builds = @($Exe | ForEach-Object { (Resolve-Path -LiteralPath $_).Path })
$saved = @{}
foreach ($name in 'HEROGPUI_PAGE', 'HEROGPUI_UNFOCUSED') { $saved[$name] = [Environment]::GetEnvironmentVariable($name) }
$rows = [System.Collections.Generic.List[object]]::new()
[HiddenDesktop]::Open()
try {
    $env:HEROGPUI_UNFOCUSED = if ($Inactive) { '1' } else { $null }
    foreach ($run in 1..$Runs) {
        foreach ($title in $Page) {
            $env:HEROGPUI_PAGE = $title
            $order = @($builds); if ($run % 2 -eq 0) { [array]::Reverse($order) }
            foreach ($build in $order) {
                $p = [Diagnostics.Process]::GetProcessById([HiddenDesktop]::Start($build))
                try {
                    [void]$p.Handle # keeps the exit state readable
                    Start-Sleep -Milliseconds $SettleMilliseconds
                    $p.Refresh()
                    if ($p.HasExited) { throw "$build exited on page $title" }
                    $before = $p.TotalProcessorTime.TotalMilliseconds
                    $clock = [Diagnostics.Stopwatch]::StartNew()
                    Start-Sleep -Milliseconds $Milliseconds
                    $p.Refresh()
                    $cpu = ($p.TotalProcessorTime.TotalMilliseconds - $before) / $clock.Elapsed.TotalMilliseconds * 1000
                    $rows.Add([pscustomobject]@{ Page = $title; Build = Split-Path -Leaf $build; Cpu = $cpu; Startup = $before; MB = $p.PeakWorkingSet64 / 1MB })
                } finally {
                    if (-not $p.HasExited) { $p.Kill(); $p.WaitForExit() }
                    $p.Dispose()
                }
            }
        }
    }
} finally {
    [HiddenDesktop]::Close()
    foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name]) }
}

function Get-Median([double[]]$Values) { $s = @($Values | Sort-Object); $s[[int][math]::Floor($s.Count / 2)] }
"display refresh rate: $((Get-CimInstance Win32_VideoController | ForEach-Object CurrentRefreshRate | Where-Object { $_ }) -join ', ') Hz"
$rows | Group-Object Page, Build | ForEach-Object {
    $range = $_.Group.Cpu | Measure-Object -Minimum -Maximum
    '{0,-44} CPU ms/s {1,6:n1} ({2:n1}-{3:n1})  peak {4:n0} MB  n={5}' -f $_.Name, (Get-Median $_.Group.Cpu), $range.Minimum, $range.Maximum, (Get-Median $_.Group.MB), $_.Count
}
if ($rows | Where-Object Startup -EQ 0) { Write-Error 'a build used no CPU while starting, so it did not render' }

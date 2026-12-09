<#
.SYNOPSIS
Opt-in GUI/hotkey check and measurements on Windows; uses an isolated configuration.

.DESCRIPTION
Counterpart of check-x11.py. Starts its own tray with a temporary XDG_CONFIG_HOME, a
temporary HERDCTRL_REGISTRY_ROOT key and HERDCTRL_NO_UPDATE_CHECK=1, triggers the hotkey
Control+Alt+Shift+F10 with keybd_event while its own focus window is active, and checks that
the test window the zone launched lies in the zone. Then it measures the time until the editor
window is visible and its WorkingSet64 over -Runs runs. It stops only processes it started
(the tray through its stop event). Compatible with Windows PowerShell 5.1.

Run it on an interactive desktop. The hotkey is global; do not type while it runs.
Window visibility is a startup proxy, not first-rendered-frame acceptance.

-TerminalProbe (K30/R13) additionally starts zones with "Run in terminal" through wt.exe
(when its alias exists) and cmd.exe, plain and with a ';' in the script, and records which
process owns the terminal window and whether it is a descendant of the tray.

-StoreProbe (S5/K16) checks start and placement of packaged apps with an isolated configuration:
Notepad (Microsoft.WindowsNotepad_8wekyb3d8bbwe!App) closed -> started and placed; Notepad
already open -> the existing window is arranged and no second one opens; Calculator (UWP) as a
measurement only. THIS OPENS REAL WINDOWS on the desktop, so it also needs -ConfirmRealWindows.
Before each app it records the process IDs that already run under its AppUserModelID; if the
app is already open (for example the user's own Notepad), its cases are skipped and that window
is never moved or closed. Afterwards it ends only packaged-app processes whose ID was not running
before. The hotkeys Control+Alt+Shift+F10/F11/F12 are global; do not type while it runs.
Do not open Notepad or Calculator while it runs: any such process the probe did not see
before counts as its own and is closed at the end (unsaved text would be lost).
#>
param(
    [string]$Binary = 'target\release\herdctrl.exe',
    [int]$Runs = 5,
    [string]$Output,
    [switch]$TerminalProbe,
    [switch]$StoreProbe,
    [switch]$ConfirmRealWindows
)

$ErrorActionPreference = 'Stop'
if ($Runs -lt 1) { throw '-Runs must be positive' }
if ($env:OS -ne 'Windows_NT') { throw 'This check runs on Windows only.' }
if ($StoreProbe -and -not $ConfirmRealWindows) {
    throw '-StoreProbe opens real windows (Notepad, Calculator) on this desktop. Run it only with the user''s explicit approval and add -ConfirmRealWindows.'
}
if ($StoreProbe) {
    Write-Warning '-StoreProbe opens real Notepad and Calculator windows and moves them. Do not type while it runs. Do not open Notepad or Calculator meanwhile: new processes of these apps are closed at the end.'
}

Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class HerdNative {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc p, IntPtr l);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int attr, out RECT r, int size);

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    public class Win {
        public long Hwnd;
        public uint Pid;
        public string Title;
        public string Class;
    }

    // Visible top-level windows.
    public static List<Win> Windows() {
        List<Win> list = new List<Win>();
        EnumWindows(delegate (IntPtr h, IntPtr l) {
            if (!IsWindowVisible(h)) return true;
            uint pid;
            GetWindowThreadProcessId(h, out pid);
            StringBuilder t = new StringBuilder(256);
            StringBuilder c = new StringBuilder(256);
            GetWindowText(h, t, 256);
            GetClassName(h, c, 256);
            Win w = new Win();
            w.Hwnd = h.ToInt64();
            w.Pid = pid;
            w.Title = t.ToString();
            w.Class = c.ToString();
            list.Add(w);
            return true;
        }, IntPtr.Zero);
        return list;
    }

    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr p, EnumProc cb, IntPtr l);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern int GetApplicationUserModelId(IntPtr h, ref uint len, StringBuilder s);

    // AppUserModelID of a process, or null (not packaged, gone, or no access).
    public static string Aumid(uint pid) {
        IntPtr h = OpenProcess(0x1000, false, pid);   // PROCESS_QUERY_LIMITED_INFORMATION
        if (h == IntPtr.Zero) return null;
        try {
            uint len = 256;
            StringBuilder s = new StringBuilder(256);
            return GetApplicationUserModelId(h, ref len, s) == 0 ? s.ToString() : null;
        } finally { CloseHandle(h); }
    }

    // Process IDs of the child windows of a window (the CoreWindow inside an ApplicationFrameWindow).
    public static List<uint> ChildPids(long hwnd) {
        List<uint> list = new List<uint>();
        EnumChildWindows(new IntPtr(hwnd), delegate (IntPtr h, IntPtr l) {
            uint pid;
            GetWindowThreadProcessId(h, out pid);
            list.Add(pid);
            return true;
        }, IntPtr.Zero);
        return list;
    }

    public static void Dpi() { try { SetProcessDPIAware(); } catch (Exception) { } }

    // DWMWA_EXTENDED_FRAME_BOUNDS = 9: left, top, right, bottom in physical pixels, or null.
    public static int[] FrameBounds(long hwnd) {
        RECT r;
        int hr = DwmGetWindowAttribute(new IntPtr(hwnd), 9, out r, Marshal.SizeOf(typeof(RECT)));
        if (hr != 0) return null;
        return new int[] { r.Left, r.Top, r.Right, r.Bottom };
    }

    public static void Key(byte vk, bool up) { keybd_event(vk, 0, up ? 2u : 0u, UIntPtr.Zero); }

    // FNV-1a 64 over the UTF-8 bytes, 16 lowercase hex digits (lock and stop-event names).
    public static string Fnv16(string s) {
        ulong h = 14695981039346656037UL;
        foreach (byte b in Encoding.UTF8.GetBytes(s)) {
            unchecked { h ^= b; h *= 1099511628211UL; }
        }
        return h.ToString("x16");
    }
}
'@

[HerdNative]::Dpi()
if ([HerdNative]::Fnv16('/home/u/.config/herdctrl/layouts.json') -ne 'b7fc927f20e81cf5') {
    throw 'FNV self-check failed'
}

$binary = (Resolve-Path -LiteralPath $Binary).Path
$psExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$screen = [System.Windows.Forms.Screen]::PrimaryScreen
$work = $screen.WorkingArea
$monitor = $screen.DeviceName
if ($monitor.StartsWith('\\.\')) { $monitor = $monitor.Substring(4) }
$hotkey = 'Control+Alt+Shift+F10'
$zoneBounds = @{ x = 0; y = 0; width = 0.5; height = 0.5 }
$tolerance = 8

$root = Join-Path $env:TEMP ('herdctrl-win-' + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$savedEnv = @{}
foreach ($name in 'XDG_CONFIG_HOME', 'HERDCTRL_NO_UPDATE_CHECK', 'HERDCTRL_REGISTRY_ROOT', 'APPDATA') {
    $savedEnv[$name] = [Environment]::GetEnvironmentVariable($name, 'Process')
}
$registryRoots = @()
$started = New-Object System.Collections.ArrayList   # processes this script started

# ---- helpers -------------------------------------------------------------------------

function Wait-For([scriptblock]$Test, [string]$What, [double]$TimeoutSec = 8, [switch]$NoThrow) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSec)
    while ([DateTime]::UtcNow -lt $deadline) {
        $value = & $Test
        if ($value) { return $value }
        Start-Sleep -Milliseconds 20
    }
    if ($NoThrow) { return $null }
    throw "Timed out waiting for $What"
}

function Get-ProcessTable {
    $table = @{}
    foreach ($p in Get-CimInstance Win32_Process) {
        $table[[int]$p.ProcessId] = @{ Parent = [int]$p.ParentProcessId; Name = $p.Name; Path = $p.ExecutablePath; Created = $p.CreationDate }
    }
    return $table
}

function Test-Descendant([hashtable]$Table, [int]$ProcessId, [int]$Ancestor) {
    $current = $ProcessId
    for ($depth = 0; $depth -lt 32; $depth++) {
        if (-not $Table.ContainsKey($current)) { return $false }
        $parent = $Table[$current].Parent
        # A parent ID can be reused after the parent exited: the parent must still be alive
        # and must not be younger than its child.
        if (-not $Table.ContainsKey($parent)) { return $false }
        $childCreated = $Table[$current].Created
        $parentCreated = $Table[$parent].Created
        if ($null -eq $childCreated -or $null -eq $parentCreated -or $parentCreated -gt $childCreated) { return $false }
        if ($parent -eq $Ancestor) { return $true }
        if ($parent -le 0 -or $parent -eq $current) { return $false }
        $current = $parent
    }
    return $false
}

function Set-Isolation([string]$ConfigHome, [string]$RegistryRoot, [string]$AppData) {
    $env:XDG_CONFIG_HOME = $ConfigHome
    $env:HERDCTRL_NO_UPDATE_CHECK = '1'
    $env:HERDCTRL_REGISTRY_ROOT = $RegistryRoot
    if ($AppData) { $env:APPDATA = $AppData }
    if ($script:registryRoots -notcontains $RegistryRoot) { $script:registryRoots += $RegistryRoot }
}

function Restore-Environment {
    foreach ($name in $savedEnv.Keys) {
        [Environment]::SetEnvironmentVariable($name, $savedEnv[$name], 'Process')
    }
}

function Start-Own([string]$File, [string[]]$Arguments, [string]$LogName) {
    $log = Join-Path $root $LogName
    $splat = @{
        FilePath = $File; PassThru = $true
        RedirectStandardOutput = "$log.out"; RedirectStandardError = "$log.err"
    }
    if ($Arguments) { $splat.ArgumentList = $Arguments }
    $p = Start-Process @splat
    [void]$script:started.Add($p)
    return $p
}

function Show-Logs {
    foreach ($file in Get-ChildItem -LiteralPath $root -Filter '*.err' -ErrorAction SilentlyContinue) {
        $text = Get-Content -LiteralPath $file.FullName -Raw
        if ($text) { [Console]::Error.WriteLine("--- $($file.Name) ---`n$text") }
    }
}

function Write-Layout([string]$ConfigHome, $Views) {
    $dir = Join-Path $ConfigHome 'herdctrl'
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    $json = ConvertTo-Json -InputObject @{ views = @($Views) } -Depth 8
    [IO.File]::WriteAllText((Join-Path $dir 'layouts.json'), $json, (New-Object Text.UTF8Encoding($false)))
    # Same string the tray hashes: base + \herdctrl\layouts.json, no doubled separator.
    return $ConfigHome.TrimEnd('\', '/') + '\herdctrl\layouts.json'
}

function Start-IsolatedTray([string]$ConfigHome, [string]$Name, [string]$LayoutPath) {
    $eventName = 'Local\herdctrl-tray-' + [HerdNative]::Fnv16($LayoutPath)
    $tray = Start-Own $binary @('--tray') "tray-$Name"
    $handle = Wait-For {
        if ($tray.HasExited) { throw "Tray exited with $($tray.ExitCode)" }
        try { [System.Threading.EventWaitHandle]::OpenExisting($eventName) } catch { $null }
    } "the tray stop event $eventName" 15
    Start-Sleep -Milliseconds 1500   # hotkeys are registered right after the event exists
    return @{ Process = $tray; Event = $handle; EventName = $eventName }
}

function Stop-IsolatedTray($Tray) {
    $p = $Tray.Process
    $stopMs = $null
    if (-not $p.HasExited) {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        [void]$Tray.Event.Set()
        if ($p.WaitForExit(5000)) {
            $stopMs = [math]::Round($clock.Elapsed.TotalMilliseconds, 2)
        } else {
            Stop-Process -Id $p.Id -Force   # our own tray, fallback only
        }
    }
    $Tray.Event.Dispose()
    return $stopMs
}

function Send-Hotkey([byte]$Key) {
    $modifiers = 0x11, 0x12, 0x10   # Control, Alt, Shift
    try {
        foreach ($m in $modifiers) { [HerdNative]::Key($m, $false) }
        Start-Sleep -Milliseconds 30
        [HerdNative]::Key($Key, $false)
        Start-Sleep -Milliseconds 30
        [HerdNative]::Key($Key, $true)
    } finally {
        foreach ($m in $modifiers) { [HerdNative]::Key($m, $true) }
    }
}

function Get-ExpectedRect {
    $w = [int][math]::Round($work.Width * $zoneBounds.width)
    $h = [int][math]::Round($work.Height * $zoneBounds.height)
    return @{ Left = $work.Left; Top = $work.Top; Right = $work.Left + $w; Bottom = $work.Top + $h }
}

function Test-InZone($Frame) {
    if (-not $Frame) { return $false }
    $e = Get-ExpectedRect
    return ([math]::Abs($Frame[0] - $e.Left) -le $tolerance) -and ([math]::Abs($Frame[1] - $e.Top) -le $tolerance) -and
        ([math]::Abs($Frame[2] - $e.Right) -le $tolerance) -and ([math]::Abs($Frame[3] - $e.Bottom) -le $tolerance)
}

function Read-Marker([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return $null }
    $lines = @(Get-Content -LiteralPath $Path)
    if ($lines.Count -lt 2) { return $null }
    return @{ Pid = [int]$lines[0]; Hwnd = [long]$lines[1] }
}

function Stop-Marked([string]$StopFile, $Marker, [int]$TrayId) {
    if (-not $Marker) { return }
    New-Item -ItemType File -Path $StopFile -Force | Out-Null
    $exited = Wait-For { -not (Get-Process -Id $Marker.Pid -ErrorAction SilentlyContinue) } 'test window exit' 5 -NoThrow
    if (-not $exited -and $TrayId -gt 0 -and (Test-Descendant (Get-ProcessTable) $Marker.Pid $TrayId)) {
        Stop-Process -Id $Marker.Pid -Force
    }
}

# A WinForms window in powershell -STA: writes "pid, hwnd" to the marker once shown, closes
# when the stop file appears (or after three minutes).
$formScript = Join-Path $root 'test-window.ps1'
[IO.File]::WriteAllText($formScript, @'
param([string]$Marker, [string]$Stop, [string]$Title)
Add-Type -AssemblyName System.Windows.Forms
$form = New-Object System.Windows.Forms.Form
$form.Text = $Title
$form.StartPosition = 'Manual'
$form.Location = New-Object System.Drawing.Point(200, 200)
$form.Size = New-Object System.Drawing.Size(420, 300)
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 200
$started = [DateTime]::UtcNow
$timer.Add_Tick({
    if ((Test-Path -LiteralPath $Stop) -or ([DateTime]::UtcNow - $started).TotalSeconds -gt 180) { $form.Close() }
})
$form.Add_Shown({
    $tmp = $Marker + '.tmp'
    [IO.File]::WriteAllLines($tmp, @([string]$PID, [string]$form.Handle.ToInt64()))
    Move-Item -LiteralPath $tmp -Destination $Marker -Force
    $form.Activate()
    $timer.Start()
})
[void]$form.ShowDialog()
'@)

function New-WindowCommand([string]$Marker, [string]$Stop, [string]$Title) {
    return '"' + $psExe + '" -NoProfile -STA -WindowStyle Hidden -ExecutionPolicy Bypass -File "' + $formScript +
        '" -Marker "' + $Marker + '" -Stop "' + $Stop + '" -Title "' + $Title + '"'
}

function Start-FocusWindow {
    $marker = Join-Path $root 'focus-marker'
    $stop = Join-Path $root 'focus-stop'
    $p = Start-Own $psExe @('-NoProfile', '-STA', '-WindowStyle', 'Hidden', '-ExecutionPolicy', 'Bypass', '-File', "`"$formScript`"",
        '-Marker', "`"$marker`"", '-Stop', "`"$stop`"", '-Title', '"HerdCtrl acceptance focus"') 'focus'
    $info = Wait-For { Read-Marker $marker } 'the focus window'
    return @{ Process = $p; Marker = $info; Stop = $stop }
}

# ---- main check ----------------------------------------------------------------------

$report = [ordered]@{}
$failed = $null
$tray = $null
$focus = $null
$testMarker = $null
$testStop = Join-Path $root 'test-stop'
try {
    $registryRoot = 'Software\HerdCtrlTest\' + [Guid]::NewGuid().ToString('N')
    $configHome = Join-Path $root 'config'
    New-Item -ItemType Directory -Path $configHome | Out-Null
    Set-Isolation $configHome $registryRoot $null

    $markerPath = Join-Path $root 'test-marker'
    $layout = Write-Layout $configHome @(@{
        name = 'Windows acceptance'; hotkey = $hotkey
        zones = @(@{
            name = 'Test window'; monitor = $monitor; delay_ms = 0; bounds = $zoneBounds
            command = (New-WindowCommand $markerPath $testStop 'HerdCtrl acceptance window')
        })
    })

    $focus = Start-FocusWindow
    $tray = Start-IsolatedTray $configHome 'main' $layout
    [void][HerdNative]::SetForegroundWindow([IntPtr]$focus.Marker.Hwnd)
    Start-Sleep -Milliseconds 300
    $report['focus_window_foreground'] = ([HerdNative]::GetForegroundWindow().ToInt64() -eq $focus.Marker.Hwnd)

    # Trigger globally with the other window focused; retry only if nothing launched yet.
    for ($attempt = 1; $attempt -le 3 -and -not $testMarker; $attempt++) {
        Send-Hotkey 0x79   # F10
        $testMarker = Wait-For { Read-Marker $markerPath } 'the test window launched by the hotkey' 8 -NoThrow
    }
    if (-not $testMarker) { throw 'Timed out waiting for the global hotkey to launch the zone command' }
    $frame = $null
    $placed = Wait-For {
        $script:frame = [HerdNative]::FrameBounds($testMarker.Hwnd)
        Test-InZone $script:frame
    } 'the test window to lie in its zone' 10 -NoThrow
    if (-not $placed) {
        $e = Get-ExpectedRect
        throw ("Test window not in the zone. Frame: $($frame -join ',') expected: $($e.Left),$($e.Top),$($e.Right),$($e.Bottom)")
    }
    $report['global_hotkey_with_other_app_focused'] = 'passed'
    $report['test_window_in_zone'] = 'passed'
    $report['test_window_frame'] = $frame
    $report['zone_rect'] = (Get-ExpectedRect)
    $trayProcess = $tray.Process
    $trayProcess.Refresh()
    $report['tray_working_set_kib'] = [int]($trayProcess.WorkingSet64 / 1024)
    Stop-Marked $testStop $testMarker $trayProcess.Id

    # Editor start time and memory. The running tray owns the lock, so no editor starts another.
    $samples = @()
    for ($index = 0; $index -le $Runs; $index++) {   # run 0 is a warm-up
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $editor = Start-Own $binary @() "editor-$index"
        try {
            [void](Wait-For {
                if ($editor.HasExited) { throw "Editor exited with $($editor.ExitCode)" }
                @([HerdNative]::Windows() | Where-Object { $_.Pid -eq $editor.Id }).Count -gt 0
            } 'the visible HerdCtrl window' 15)
            $elapsed = $clock.Elapsed.TotalMilliseconds
            Start-Sleep -Seconds 1
            $editor.Refresh()
            if ($index -gt 0) {
                $samples += [ordered]@{
                    visible_window_ms = [math]::Round($elapsed, 2)
                    working_set_kib = [int]($editor.WorkingSet64 / 1024)
                }
            }
        } finally {
            if (-not $editor.HasExited) {
                [void]$editor.CloseMainWindow()
                if (-not $editor.WaitForExit(3000)) { Stop-Process -Id $editor.Id -Force }
            }
        }
    }
    $sorted = @($samples | ForEach-Object { $_.visible_window_ms } | Sort-Object)
    $mid = [int][math]::Floor($sorted.Count / 2)
    if ($sorted.Count % 2) { $median = $sorted[$mid] } else { $median = ($sorted[$mid - 1] + $sorted[$mid]) / 2 }
    $report['samples'] = $samples
    $report['median_visible_window_ms'] = $median
    $report['max_working_set_kib'] = ($samples | ForEach-Object { $_.working_set_kib } | Measure-Object -Maximum).Maximum
    if ($tray.Process.HasExited) { throw 'The tray exited while the editor ran' }
    $report['tray_survived_editor_runs'] = 'passed'
    $report['tray_stop_event_ms'] = Stop-IsolatedTray $tray
    $tray = $null
    if ($null -eq $report['tray_stop_event_ms']) { throw 'The tray did not stop through its event within 5 s' }
} catch {
    $failed = $_
    Show-Logs
} finally {
    Restore-Environment
}

# ---- terminal probe (K30/R13) --------------------------------------------------------

function Invoke-TerminalProbe {
    $results = @()
    # default: the launcher's own default terminal (conhost.exe), zone without an application.
    # wt.exe: the zone is bound to a Start menu shortcut to wt.exe (in an isolated APPDATA), so
    # wt.exe is explicitly the zone's terminal application. This is a measurement, not an acceptance.
    $variants = @(@{ Name = 'default'; AppData = $null; AppId = $null })
    $wtAlias = Get-ChildItem -LiteralPath (Join-Path ([Environment]::GetEnvironmentVariable('LOCALAPPDATA', 'Process')) 'Microsoft\WindowsApps') -Filter 'wt.exe' -Force -ErrorAction SilentlyContinue
    if ($wtAlias) {
        $appData = Join-Path $root 'probe-appdata-wt'
        $programs = Join-Path $appData 'Microsoft\Windows\Start Menu\Programs'
        New-Item -ItemType Directory -Path $programs -Force | Out-Null
        $shell = New-Object -ComObject WScript.Shell
        $link = $shell.CreateShortcut((Join-Path $programs 'wt probe.lnk'))
        $link.TargetPath = $wtAlias.FullName
        $link.Save()
        # The launcher's application id is the shortcut path below Programs, lower case, without .lnk.
        $variants = @(@{ Name = 'wt.exe'; AppData = $appData; AppId = 'wt probe' }) + $variants
    }
    else { $results += [ordered]@{ terminal = 'wt.exe'; skipped = 'no wt.exe app execution alias for this user' } }
    $scripts = @(
        @{ Label = 'plain'; Key = 0x79; Hotkey = 'Control+Alt+Shift+F10'; Text = 'echo herdctrl-probe & ping -n 8 127.0.0.1 > nul' },
        @{ Label = 'semicolon'; Key = 0x7A; Hotkey = 'Control+Alt+Shift+F11'; Text = 'echo herdctrl-a ; echo herdctrl-b & ping -n 8 127.0.0.1 > nul' }
    )
    foreach ($variant in $variants) {
        $config = Join-Path $root ('probe-config-' + $variant.Name)
        New-Item -ItemType Directory -Path $config -Force | Out-Null
        $regRoot = 'Software\HerdCtrlTest\' + [Guid]::NewGuid().ToString('N')
        Set-Isolation $config $regRoot $variant.AppData
        $views = @()
        foreach ($s in $scripts) {
            if ($variant.AppId) {
                $zone = @{ name = 'Terminal'; monitor = $monitor; application = @{ id = $variant.AppId; name = $variant.AppId }; terminal_command = $s.Text; delay_ms = 0; bounds = $zoneBounds }
            } else {
                $zone = @{ name = 'Terminal'; monitor = $monitor; command = $s.Text; run_in_terminal = $true; delay_ms = 0; bounds = $zoneBounds }
            }
            $views += @{ name = "Terminal probe $($s.Label)"; hotkey = $s.Hotkey; zones = @($zone) }
        }
        $layoutPath = Write-Layout $config $views
        $probeTray = $null
        try {
            $probeTray = Start-IsolatedTray $config ('probe-' + $variant.Name) $layoutPath
            foreach ($s in $scripts) {
                $before = @{}
                foreach ($w in [HerdNative]::Windows()) { $before[$w.Hwnd] = $true }
                Send-Hotkey $s.Key
                # Owner and ancestry are recorded when a window first appears: the probe
                # command exits after a few seconds and takes its process with it.
                $seen = @{}
                $deadline = [DateTime]::UtcNow.AddSeconds(12)
                while ([DateTime]::UtcNow -lt $deadline) {
                    foreach ($w in [HerdNative]::Windows()) {
                        if ($before.ContainsKey($w.Hwnd) -or -not $w.Title) { continue }
                        if (-not $seen.ContainsKey($w.Hwnd)) {
                            $table = Get-ProcessTable
                            $exe = $null
                            $isChild = $false
                            if ($table.ContainsKey([int]$w.Pid)) {
                                $exe = $table[[int]$w.Pid].Path
                                $isChild = Test-Descendant $table ([int]$w.Pid) $probeTray.Process.Id
                            }
                            $seen[$w.Hwnd] = [ordered]@{
                                hwnd = $w.Hwnd; pid = [int]$w.Pid; exe = $exe; window_class = $w.Class; title = $w.Title
                                descendant_of_tray = $isChild; in_zone = $false; frame = $null
                            }
                        }
                        $frame = [HerdNative]::FrameBounds($w.Hwnd)
                        if ($frame) {
                            $seen[$w.Hwnd].frame = $frame
                            if (Test-InZone $frame) { $seen[$w.Hwnd].in_zone = $true }
                        }
                    }
                    Start-Sleep -Milliseconds 250
                }
                $windows = @($seen.Values)
                foreach ($w in $windows) {
                    # Clean up only descendants of this probe's tray. Windows hosted by a
                    # process the tray did not start (for example a Windows Terminal that
                    # was already running) are left alone; the probe command exits by itself.
                    $leaf = if ($w.exe) { Split-Path -Leaf $w.exe } else { '' }
                    if ($w.descendant_of_tray -and $leaf -notin 'explorer.exe', 'powershell.exe') { Stop-Process -Id $w.pid -Force -ErrorAction SilentlyContinue }
                }
                $results += [ordered]@{
                    terminal = $variant.Name; script = $s.Label; command = $s.Text
                    new_windows = $windows
                    any_in_zone = (@($windows | Where-Object { $_.in_zone }).Count -gt 0)
                    any_owned_by_tray_descendant = (@($windows | Where-Object { $_.descendant_of_tray }).Count -gt 0)
                }
                Start-Sleep -Seconds 1
            }
        } finally {
            if ($probeTray) { [void](Stop-IsolatedTray $probeTray) }
        }
    }
    return $results
}

if ($TerminalProbe) {
    try {
        $report['terminal_probe'] = @(Invoke-TerminalProbe)
        # Acceptance only for the launcher's default terminal; the wt.exe variants are measurements.
        $bad = @($report['terminal_probe'] | Where-Object { $_.terminal -eq 'default' -and $_.script -and -not ($_.any_in_zone -and $_.any_owned_by_tray_descendant) })
        if ($bad.Count -gt 0) {
            try { throw "Default terminal probe failed (needs a window in the zone owned by a tray descendant): $(($bad | ForEach-Object { $_.script }) -join ', ')" }
            catch { $failed = $_ }
        }
    }
    catch { $report['terminal_probe_error'] = $_.Exception.Message }
    finally { Restore-Environment }
}

# ---- store probe (S5/K16) ------------------------------------------------------------

function Get-ZoneRect($Bounds) {
    $w = [int][math]::Round($work.Width * $Bounds.width)
    $h = [int][math]::Round($work.Height * $Bounds.height)
    $l = $work.Left + [int][math]::Round($work.Width * $Bounds.x)
    $t = $work.Top + [int][math]::Round($work.Height * $Bounds.y)
    return @($l, $t, ($l + $w), ($t + $h))
}

function Test-InRect($Frame, $Rect) {
    if (-not $Frame) { return $false }
    for ($i = 0; $i -lt 4; $i++) {
        if ([math]::Abs($Frame[$i] - $Rect[$i]) -gt $tolerance) { return $false }
    }
    return $true
}

# IDs of the processes that currently run under this AppUserModelID.
function Get-AumidPids([string]$Aumid) {
    $ids = @()
    foreach ($p in [Diagnostics.Process]::GetProcesses()) {
        try { if ([HerdNative]::Aumid([uint32]$p.Id) -eq $Aumid) { $ids += $p.Id } }
        catch { }
        finally { $p.Dispose() }
    }
    return $ids
}

# Visible windows of the app: owned by one of its processes, or an ApplicationFrameWindow
# whose CoreWindow child is. Windows are matched by process, never by title.
function Get-AumidWindows([string]$Aumid) {
    $cache = @{}
    $found = @()
    foreach ($w in [HerdNative]::Windows()) {
        $ids = @([uint32]$w.Pid)
        if ($w.Class -eq 'ApplicationFrameWindow') { $ids += @([HerdNative]::ChildPids($w.Hwnd)) }
        foreach ($id in $ids) {
            $key = [string]$id
            if (-not $cache.ContainsKey($key)) { $cache[$key] = [HerdNative]::Aumid([uint32]$id) }
            if ($cache[$key] -eq $Aumid) { $found += $w; break }
        }
    }
    return $found
}

# Waits until a window of the app lies in the zone; returns what was last observed.
function Wait-AumidWindow([string]$Aumid, $Bounds, [double]$TimeoutSec) {
    $rect = Get-ZoneRect $Bounds
    $obs = @{ Hwnd = 0L; Frame = $null; InZone = $false; WindowCount = 0 }
    [void](Wait-For {
        $ws = @(Get-AumidWindows $Aumid)
        $obs.WindowCount = $ws.Count
        foreach ($w in $ws) {
            $frame = [HerdNative]::FrameBounds($w.Hwnd)
            if (-not $frame) { continue }
            $obs.Hwnd = $w.Hwnd
            $obs.Frame = $frame
            $obs.InZone = (Test-InRect $frame $rect)
            if ($obs.InZone) { return $true }
        }
        return $false
    } 'a packaged app window in its zone' $TimeoutSec -NoThrow)
    return $obs
}

function Invoke-StoreProbe {
    $notepad = 'Microsoft.WindowsNotepad_8wekyb3d8bbwe!App'
    $calculator = 'Microsoft.WindowsCalculator_8wekyb3d8bbwe!App'
    $leftTop = @{ x = 0; y = 0; width = 0.5; height = 0.5 }
    $rightBottom = @{ x = 0.5; y = 0.5; width = 0.5; height = 0.5 }
    $results = [ordered]@{}
    $installed = @{}
    try { foreach ($a in Get-StartApps) { $installed[$a.AppID] = $a.Name } } catch { }

    # Baseline first: only processes that were not running before may be closed afterwards.
    $baseline = @{}
    foreach ($id in $notepad, $calculator) {
        if ($installed.ContainsKey($id)) { $baseline[$id] = @(Get-AumidPids $id) }
    }
    $results['baseline_pids'] = @{ notepad = $baseline[$notepad]; calculator = $baseline[$calculator] }

    $config = Join-Path $root 'probe-config-store'
    New-Item -ItemType Directory -Path $config -Force | Out-Null
    Set-Isolation $config ('Software\HerdCtrlTest\' + [Guid]::NewGuid().ToString('N')) $null
    $views = @(
        @{ name = 'Store probe notepad'; hotkey = 'Control+Alt+Shift+F10'; zones = @(@{ name = 'Notepad'; monitor = $monitor; application = @{ id = $notepad; name = 'Notepad' }; delay_ms = 0; bounds = $leftTop }) },
        @{ name = 'Store probe notepad again'; hotkey = 'Control+Alt+Shift+F11'; zones = @(@{ name = 'Notepad'; monitor = $monitor; application = @{ id = $notepad; name = 'Notepad' }; delay_ms = 0; bounds = $rightBottom }) },
        @{ name = 'Store probe calculator'; hotkey = 'Control+Alt+Shift+F12'; zones = @(@{ name = 'Calculator'; monitor = $monitor; application = @{ id = $calculator; name = 'Calculator' }; delay_ms = 0; bounds = $leftTop }) }
    )
    $layoutPath = Write-Layout $config $views
    $probeTray = $null
    try {
        $probeTray = Start-IsolatedTray $config 'probe-store' $layoutPath

        # Editor closed -> started and placed (acceptance).
        $case = [ordered]@{}
        if (-not $installed.ContainsKey($notepad)) { $case['skipped'] = 'Notepad is not installed for this user' }
        elseif ($baseline[$notepad].Count -gt 0) { $case['skipped'] = 'Notepad was already running; it is never moved or closed by the probe' }
        else {
            Send-Hotkey 0x79   # F10
            $obs = Wait-AumidWindow $notepad $leftTop 20
            $case['window_found'] = ($obs.WindowCount -gt 0)
            $case['in_zone'] = $obs.InZone
            $case['frame'] = $obs.Frame
            $case['zone_rect'] = Get-ZoneRect $leftTop
            $case['new_pids'] = @(Get-AumidPids $notepad | Where-Object { $baseline[$notepad] -notcontains $_ })
            $case['passed'] = ($obs.InZone -and $case['new_pids'].Count -gt 0)
            $closedObs = $obs

            # Editor already open (opened by the case above) -> the same window is arranged.
            $again = [ordered]@{}
            if ($case['passed']) {
                $before = $obs.WindowCount
                Send-Hotkey 0x7A   # F11
                $obs2 = Wait-AumidWindow $notepad $rightBottom 10
                $again['in_second_zone'] = $obs2.InZone
                $again['frame'] = $obs2.Frame
                $again['zone_rect'] = Get-ZoneRect $rightBottom
                $again['same_window'] = ($obs2.Hwnd -eq $closedObs.Hwnd)
                $again['window_count_before'] = $before
                $again['window_count_after'] = @(Get-AumidWindows $notepad).Count
                $again['passed'] = ($obs2.InZone -and $again['same_window'] -and $again['window_count_after'] -eq $before)
            } else { $again['skipped'] = 'the closed case did not open Notepad' }
            $results['notepad_already_open'] = $again
        }
        $results['notepad_closed'] = $case

        # Calculator (UWP): a measurement of whether the ApplicationFrameHost frame can be placed.
        $calc = [ordered]@{ measurement = $true }
        if (-not $installed.ContainsKey($calculator)) { $calc['skipped'] = 'Calculator is not installed for this user' }
        elseif ($baseline[$calculator].Count -gt 0) { $calc['skipped'] = 'Calculator was already running; it is never moved or closed by the probe' }
        else {
            Send-Hotkey 0x7B   # F12
            $obs = Wait-AumidWindow $calculator $leftTop 20
            $calc['window_found'] = ($obs.WindowCount -gt 0)
            $calc['in_zone'] = $obs.InZone
            $calc['frame'] = $obs.Frame
            $calc['zone_rect'] = Get-ZoneRect $leftTop
        }
        $results['calculator_uwp'] = $calc
    } finally {
        if ($probeTray) { [void](Stop-IsolatedTray $probeTray) }
        # Close only what was not running before the probe (never the user's own windows).
        foreach ($id in $baseline.Keys) {
            foreach ($procId in @(Get-AumidPids $id | Where-Object { $baseline[$id] -notcontains $_ })) {
                Stop-Process -Id $procId -Force -ErrorAction SilentlyContinue
            }
        }
    }
    return $results
}

if ($StoreProbe) {
    try {
        $report['store_probe'] = Invoke-StoreProbe
        # Acceptance: Notepad cases (when not skipped). Calculator is a measurement.
        $storeBad = @()
        $closed = $report['store_probe']['notepad_closed']
        if ($closed -and -not $closed['skipped'] -and -not $closed['passed']) { $storeBad += 'notepad_closed' }
        $open = $report['store_probe']['notepad_already_open']
        if ($open -and -not $open['skipped'] -and -not $open['passed']) { $storeBad += 'notepad_already_open' }
        if ($storeBad.Count -gt 0 -and -not $failed) {
            try { throw "Store probe failed: $($storeBad -join ', ')" } catch { $failed = $_ }
        }
    }
    catch { $report['store_probe_error'] = $_.Exception.Message }
    finally { Restore-Environment }
}

# ---- cleanup: only what this script started or created ---------------------------------

try {
    if ($tray) { [void](Stop-IsolatedTray $tray) }
    Stop-Marked $testStop $testMarker $(if ($tray) { $tray.Process.Id } else { 0 })
    if ($focus) {
        New-Item -ItemType File -Path $focus.Stop -Force | Out-Null
        if (-not $focus.Process.WaitForExit(5000)) { Stop-Process -Id $focus.Process.Id -Force -ErrorAction SilentlyContinue }
    }
    foreach ($p in $started) {
        if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue }
    }
} finally {
    Restore-Environment
    foreach ($r in $registryRoots) {
        if ($r -like 'Software\HerdCtrlTest\*') { Remove-Item -LiteralPath "HKCU:\$r" -Recurse -Force -ErrorAction SilentlyContinue }
    }
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}

if ($failed) {
    [Console]::Error.WriteLine($failed.Exception.Message)
    if ($Output) {
        $report['error'] = $failed.Exception.Message
        ConvertTo-Json -InputObject $report -Depth 8 | Set-Content -LiteralPath $Output -Encoding UTF8
    }
    exit 1
}

$head = [ordered]@{
    binary = $binary
    binary_bytes = (Get-Item -LiteralPath $binary).Length
    session = 'windows'
    os = [Environment]::OSVersion.VersionString
    primary_monitor = $monitor
    work_area = @($work.Left, $work.Top, $work.Width, $work.Height)
}
foreach ($key in $report.Keys) { $head[$key] = $report[$key] }
$head['limitations'] = 'Visibility is not first rendered frame. Working set sampled after 1 s; not peak. Synthesized keys need an interactive desktop. A single (virtual) display does not verify multi-monitor or mixed-DPI behavior.'
$rendered = ConvertTo-Json -InputObject $head -Depth 8
if ($Output) { Set-Content -LiteralPath $Output -Value $rendered -Encoding UTF8 }
Write-Output $rendered

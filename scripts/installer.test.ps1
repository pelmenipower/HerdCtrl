# Offline tests for install.ps1 (Windows PowerShell 5.1).
#
# Nothing here touches the real user: every run gets its own LOCALAPPDATA, APPDATA, TEMP and
# XDG_CONFIG_HOME below a temp directory, the release comes from a local directory
# (HERDCTRL_RELEASE_SOURCE), and every HKCU access (Run, StartupApproved, Environment/PATH) goes to
# HKCU\Software\HerdCtrlTest\<id> (HERDCTRL_REGISTRY_ROOT). The test key is deleted at the end.
# The tray is a stand-in program that waits on the stop event; the real tray is never used.
#
# Run: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/installer.test.ps1
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).ProviderPath
$Installer = Join-Path $Repo 'install.ps1'
$RealExe = Join-Path $Repo 'target\release\herdctrl.exe'
$IcoFile = Join-Path $Repo 'assets\HerdCtrl-Iconset\herdctrl.ico'
$PowerShell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'

# ---- isolation guards (before anything runs) -----------------------------------------

$RunId = [guid]::NewGuid().ToString('N').Substring(0, 12)
$CreatedBase = $false
$RegBase = $env:HERDCTRL_REGISTRY_ROOT
if ($RegBase) {
    $RegBase = $RegBase.Trim('\')
    if ($RegBase -notmatch '^Software\\HerdCtrl(Test|CI)\\') {
        throw "HERDCTRL_REGISTRY_ROOT must be below Software\HerdCtrlTest\ or Software\HerdCtrlCI\ (got: $RegBase)"
    }
} else {
    $RegBase = "Software\HerdCtrlTest\$RunId"
    $CreatedBase = $true
}
$OwnReg = "$RegBase\installer-$RunId"
[void][Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($OwnReg)

$fso = New-Object -ComObject Scripting.FileSystemObject
$tempBase = $fso.GetFolder([IO.Path]::GetTempPath().TrimEnd('\')).Path
$Root = Join-Path $tempBase "herdctrl-installer-test-$RunId"
[void](New-Item -ItemType Directory -Force -Path $Root)
$Fixtures = Join-Path $Root 'fixtures'
[void](New-Item -ItemType Directory -Force -Path $Fixtures)

if (-not (Test-Path -LiteralPath $RealExe)) { throw "fixture executable missing: $RealExe (run: cargo build --release --locked)" }

# ---- the real user's state, compared before and after --------------------------------

function Get-RealState {
    $lines = @()
    $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
    if ($k) {
        $path = $k.GetValue('Path', $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $kind = ''
        if ($null -ne $path) { $kind = $k.GetValueKind('Path') }
        $lines += "PATH[$kind]=$path"
        $k.Close()
    }
    $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Run')
    if ($k) {
        foreach ($n in ($k.GetValueNames() | Sort-Object)) { $lines += "RUN $n=$($k.GetValue($n, $null, 'DoNotExpandEnvironmentNames'))" }
        $k.Close()
    }
    $link = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\HerdCtrl.lnk'
    if (Test-Path -LiteralPath $link) { $lines += "LINK $((Get-Item -LiteralPath $link).LastWriteTimeUtc.Ticks)" } else { $lines += 'LINK none' }
    $dir = Join-Path $env:LOCALAPPDATA 'Programs\HerdCtrl'
    if (Test-Path -LiteralPath $dir) {
        foreach ($f in @(Get-ChildItem -LiteralPath $dir -Force -Recurse)) { $lines += "FILE $($f.FullName) $($f.Length) $($f.LastWriteTimeUtc.Ticks)" }
    } else { $lines += 'DIR none' }
    return ($lines -join "`n")
}
$RealBefore = Get-RealState

# ---- tiny test framework -------------------------------------------------------------

$script:Failures = @()
$script:Passed = 0
$script:CurrentCase = ''

function Check([bool]$Condition, [string]$Message) {
    if ($Condition) { $script:Passed++ } else {
        $script:Failures += "[$($script:CurrentCase)] $Message"
        [Console]::Error.WriteLine("  FAIL: $Message")
    }
}

function Run-Case([string]$Name, [scriptblock]$Body) {
    $script:CurrentCase = $Name
    [Console]::Out.WriteLine("== $Name")
    try { & $Body } catch {
        $script:Failures += "[$Name] exception: $($_.Exception.Message)"
        [Console]::Error.WriteLine("  EXCEPTION: $($_.Exception.Message)")
        [Console]::Error.WriteLine($_.ScriptStackTrace)
    }
    Stop-TestProcesses
}

function Wait-Until([scriptblock]$Condition, [int]$Seconds = 10) {
    $end = [DateTime]::UtcNow.AddSeconds($Seconds)
    while ([DateTime]::UtcNow -lt $end) {
        if (& $Condition) { return $true }
        Start-Sleep -Milliseconds 100
    }
    return [bool](& $Condition)
}

function Read-Shared([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return '' }
    $fs = New-Object IO.FileStream($Path, 'Open', 'Read', 'ReadWrite, Delete')
    try { $sr = New-Object IO.StreamReader($fs); return $sr.ReadToEnd() } finally { $fs.Dispose() }
}

function Stop-TestProcesses {
    foreach ($p in @(Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase) })) {
        if ($p.ProcessId -eq $PID) { continue }
        try { Stop-Process -Id $p.ProcessId -Force -ErrorAction Stop } catch { }
    }
}

# ---- independent FNV (the test must not borrow the installer's) ----------------------

Add-Type -TypeDefinition @'
using System.Text;
public static class TestFnv {
    public static string Hash(string s) {
        unchecked {
            ulong h = 14695981039346656037UL;
            foreach (byte b in Encoding.UTF8.GetBytes(s)) { h ^= b; h *= 1099511628211UL; }
            return h.ToString("x16");
        }
    }
}
'@

# ---- the stand-in program ------------------------------------------------------------

$DummySource = @'
using System;
using System.IO;
using System.Threading;
public static class P {
    static void Log(string text) {
        string path = Environment.GetEnvironmentVariable("HERDCTRL_DUMMY_LOG");
        if (path == null) return;
        try { File.AppendAllText(path, text + "\r\n"); } catch { }
    }
    public static int Main(string[] a) {
        if (a.Length > 0 && a[0] == "--version") { Console.WriteLine("herdctrl @VER@"); return 0; }
        if (a.Length > 0 && a[0] == "--tray") {
            string name = Environment.GetEnvironmentVariable("HERDCTRL_DUMMY_EVENT");
            EventWaitHandle ev = new EventWaitHandle(false, EventResetMode.ManualReset, name);
            ev.Reset();
            Log("start @VER@");
            if (Environment.GetEnvironmentVariable("HERDCTRL_DUMMY_IGNORE") == "1") { Thread.Sleep(Timeout.Infinite); }
            ev.WaitOne();
            Log("event-exit @VER@");
            return 0;
        }
        Log("editor @VER@");
        Thread.Sleep(Timeout.Infinite);
        return 0;
    }
}
'@
$DummyCache = @{}
function Get-Dummy([string]$Version) {
    if ($DummyCache.ContainsKey($Version)) { return $DummyCache[$Version] }
    $out = Join-Path $Fixtures "herdctrl-$Version.exe"
    $provider = New-Object Microsoft.CSharp.CSharpCodeProvider
    $options = New-Object System.CodeDom.Compiler.CompilerParameters
    $options.GenerateExecutable = $true
    $options.OutputAssembly = $out
    $result = $provider.CompileAssemblyFromSource($options, $DummySource.Replace('@VER@', $Version))
    if ($result.Errors.HasErrors) { throw "dummy compile failed: $($result.Errors[0].ErrorText)" }
    $DummyCache[$Version] = $out
    return $out
}

# ---- cases, releases, process runner -------------------------------------------------

function New-Case([string]$Name) {
    $dir = Join-Path $Root $Name
    $c = @{
        Name = $Name; Dir = $dir; Local = "$dir\local"; AppData = "$dir\roaming"; Tmp = "$dir\tmp"
        Config = "$dir\config"; Release = "$dir\release"; Log = "$dir\dummy.log"; Reg = "$OwnReg\$Name"; Runs = 0
    }
    foreach ($d in $c.Local, $c.AppData, $c.Tmp, $c.Config, $c.Release) { [void](New-Item -ItemType Directory -Force -Path $d) }
    $c.InstallDir = "$($c.Local)\Programs\HerdCtrl"
    $c.Exe = "$($c.InstallDir)\herdctrl.exe"
    $c.Link = "$($c.AppData)\Microsoft\Windows\Start Menu\Programs\HerdCtrl.lnk"
    $c.Event = 'Local\herdctrl-tray-' + [TestFnv]::Hash("$($c.Config)\herdctrl\layouts.json")
    $c.RunKey = "$($c.Reg)\Software\Microsoft\Windows\CurrentVersion\Run"
    $c.ApprovedKey = "$($c.Reg)\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
    $c.EnvKey = "$($c.Reg)\Environment"
    [void][Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($c.Reg)
    return $c
}

function Get-ChildEnv($c, [hashtable]$Extra) {
    foreach ($p in $c.Local, $c.AppData, $c.Tmp, $c.Config, $c.Release) {
        if (-not $p.StartsWith($Root, [StringComparison]::OrdinalIgnoreCase)) { throw "refusing to use a directory outside the test root: $p" }
    }
    if (-not $c.Reg.StartsWith('Software\HerdCtrl')) { throw "refusing to use registry root $($c.Reg)" }
    $map = @{
        LOCALAPPDATA = $c.Local; APPDATA = $c.AppData; TEMP = $c.Tmp; TMP = $c.Tmp; XDG_CONFIG_HOME = $c.Config
        HERDCTRL_RELEASE_SOURCE = $c.Release; HERDCTRL_REGISTRY_ROOT = $c.Reg
        HERDCTRL_DUMMY_EVENT = $c.Event; HERDCTRL_DUMMY_LOG = $c.Log; HERDCTRL_NO_UPDATE_CHECK = '1'
    }
    if ($Extra) { foreach ($k in $Extra.Keys) { $map[$k] = $Extra[$k] } }
    return $map
}

function Quote([string]$Text) {
    if ($Text -match '^-[A-Za-z]+$') { return $Text }
    return '"' + $Text + '"'
}

# Runs powershell.exe (5.1) through cmd.exe with file redirection, so a tray that the installer
# starts cannot keep a pipe open for us.
function Invoke-Ps($c, [string]$Arguments, [hashtable]$Extra) {
    $c.Runs++
    $out = Join-Path $c.Dir "out-$($c.Runs).txt"
    $err = Join-Path $c.Dir "err-$($c.Runs).txt"
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = Join-Path $env:SystemRoot 'System32\cmd.exe'
    $psi.Arguments = "/d /s /c `"`"$PowerShell`" -NoProfile -NonInteractive -ExecutionPolicy Bypass $Arguments > `"$out`" 2> `"$err`"`""
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.WorkingDirectory = $c.Dir
    $map = Get-ChildEnv $c $Extra
    foreach ($k in $map.Keys) { $psi.EnvironmentVariables[$k] = [string]$map[$k] }
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $p = [Diagnostics.Process]::Start($psi)
    if (-not $p.WaitForExit(180000)) { try { $p.Kill() } catch { }; throw "powershell timed out: $Arguments" }
    $watch.Stop()
    return [pscustomobject]@{ Code = $p.ExitCode; Out = (Read-Shared $out); Err = (Read-Shared $err); Seconds = $watch.Elapsed.TotalSeconds }
}

function Invoke-Installer($c, [string[]]$Arguments, [hashtable]$Extra) {
    $list = @($Arguments | ForEach-Object { Quote $_ })
    $line = "-File $(Quote $Installer) " + ($list -join ' ')
    return Invoke-Ps $c $line $Extra
}

function Start-Dummy($c, [string]$Exe, [string[]]$Arguments, [hashtable]$Extra) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $Exe
    $psi.Arguments = ($Arguments -join ' ')
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.WorkingDirectory = $c.Dir
    $map = Get-ChildEnv $c $Extra
    foreach ($k in $map.Keys) { $psi.EnvironmentVariables[$k] = [string]$map[$k] }
    return [Diagnostics.Process]::Start($psi)
}

function New-PackageZip([string]$Path, [string]$Version, [string]$Exe, [string]$DirName, [bool]$WithInstaller) {
    if (-not $DirName) { $DirName = "herdctrl-v$Version-windows-x86_64" }
    $fs = [IO.File]::Create($Path)
    $za = New-Object IO.Compression.ZipArchive($fs, [IO.Compression.ZipArchiveMode]::Create)
    try {
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($za, $Exe, "$DirName/herdctrl.exe")
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($za, $IcoFile, "$DirName/herdctrl.ico")
        if ($WithInstaller) { [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($za, $Installer, "$DirName/install.ps1") }
    } finally { $za.Dispose(); $fs.Dispose() }
}

function New-Release($c, [string]$Version, [string]$Exe, [bool]$BadSum = $false, [bool]$Latest = $true, [string]$DirName = '') {
    $d = Join-Path $c.Release "v$Version"
    [void](New-Item -ItemType Directory -Force -Path $d)
    $name = "herdctrl-v$Version-windows-x86_64.zip"
    New-PackageZip (Join-Path $d $name) $Version $Exe $DirName $true
    Copy-Item -LiteralPath $Installer -Destination (Join-Path $d 'install.ps1') -Force
    $lines = @()
    foreach ($f in $name, 'install.ps1') {
        $h = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $d $f)).Hash.ToLowerInvariant()
        if ($BadSum -and $f -eq $name) { $h = '0' * 64 }
        $lines += "$h  $f"
    }
    [IO.File]::WriteAllText((Join-Path $d 'SHA256SUMS'), (($lines -join "`n") + "`n"))
    if ($Latest) { [IO.File]::WriteAllText((Join-Path $c.Release 'latest'), "$Version`n") }
}

# ---- registry helpers ----------------------------------------------------------------

function Get-RegRaw([string]$Sub, [string]$Name) {
    $k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($Sub)
    if (-not $k) { return $null }
    try {
        $v = $k.GetValue($Name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($null -eq $v) { return $null }
        return [pscustomobject]@{ Value = $v; Kind = [string]$k.GetValueKind($Name) }
    } finally { $k.Close() }
}

function Set-RegRaw([string]$Sub, [string]$Name, $Value, [Microsoft.Win32.RegistryValueKind]$Kind) {
    $k = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($Sub)
    try { $k.SetValue($Name, $Value, $Kind) } finally { $k.Close() }
}

function Write-Stamp($c, [string]$Version) {
    [void](New-Item -ItemType Directory -Force -Path $c.InstallDir)
    [IO.File]::WriteAllText((Join-Path $c.InstallDir 'installed-version'), "$Version`n")
}

function Read-Stamp($c) {
    $f = Join-Path $c.InstallDir 'installed-version'
    if (Test-Path -LiteralPath $f) { return ([IO.File]::ReadAllText($f)).Trim() }
    return $null
}

function Get-Hash([string]$Path) { return (Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash }

function Get-ExeVersion([string]$Exe) {
    $out = & $Exe --version 2>&1 | Out-String
    return $out.Trim()
}

function Assert-NothingInstalled($c) {
    Check (-not (Test-Path -LiteralPath $c.Exe)) 'no herdctrl.exe installed'
    Check ($null -eq (Read-Stamp $c)) 'no stamp written'
    Check (-not (Test-Path -LiteralPath $c.Link)) 'no Start menu shortcut'
    Check ($null -eq (Get-RegRaw $c.EnvKey 'Path')) 'PATH untouched'
    Check ($null -eq (Get-RegRaw $c.RunKey 'HerdCtrl')) 'no autostart entry'
}

# ---- cases ---------------------------------------------------------------------------

try {
    Run-Case 'ascii-and-vectors' {
        foreach ($f in $Installer, $PSCommandPath) {
            $bytes = [IO.File]::ReadAllBytes($f)
            $bad = @($bytes | Where-Object { $_ -ge 0x80 }).Count
            Check ($bad -eq 0) "$([IO.Path]::GetFileName($f)) is pure ASCII ($bad bytes >= 0x80)"
        }
        $c = New-Case 'vectors'
        $r = Invoke-Ps $c "-Command `". '$Installer'; Get-Fnv '/home/u/.config/herdctrl/layouts.json'; Get-Fnv 'C:\Users\u\AppData\Local\herdctrl\layouts.json'`""
        $lines = @($r.Out -split "`r?`n" | Where-Object { $_ })
        Check ($lines.Count -ge 2 -and $lines[0] -eq 'b7fc927f20e81cf5') 'FNV vector for the Linux path'
        Check ($lines.Count -ge 2 -and $lines[1] -eq 'ccdc360177fa2db2') 'FNV vector for the Windows path'
        $cases = @(
            @{ Xdg = ''; Local = 'C:\Users\u\AppData\Local'; Want = 'C:\Users\u\AppData\Local\herdctrl\layouts.json' },
            @{ Xdg = 'D:\cfg\'; Local = 'C:\L'; Want = 'D:\cfg\herdctrl\layouts.json' },
            @{ Xdg = 'rel\x'; Local = 'C:\L'; Want = 'C:\L\herdctrl\layouts.json' },
            @{ Xdg = '\\srv\share'; Local = 'C:\L'; Want = '\\srv\share\herdctrl\layouts.json' },
            @{ Xdg = '\rooted-without-drive'; Local = 'C:\L'; Want = 'C:\L\herdctrl\layouts.json' }
        )
        foreach ($t in $cases) {
            $r = Invoke-Ps $c "-Command `". '$Installer'; Get-ConfigPath`"" @{ XDG_CONFIG_HOME = $t.Xdg; LOCALAPPDATA = $t.Local }
            Check ($r.Out.Trim() -eq $t.Want) "config path for XDG '$($t.Xdg)': got '$($r.Out.Trim())'"
        }
    }

    Run-Case 'fresh-install' {
        $c = New-Case 'fresh'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0) "exit 0 (got $($r.Code)): $($r.Err)"
        Check ($r.Out -match 'HerdCtrl 0\.2\.0 is installed in') 'success message'
        Check ($r.Out -match 'Start HerdCtrl from the Start menu') 'start hint without a running tray'
        foreach ($f in 'herdctrl.exe', 'herdctrl-update.ps1', 'herdctrl-update.cmd', 'herdctrl.ico', 'installed-version') {
            Check (Test-Path -LiteralPath (Join-Path $c.InstallDir $f)) "installed $f"
        }
        Check ((Read-Stamp $c) -eq '0.2.0') 'stamp is 0.2.0'
        Check ((Get-ExeVersion $c.Exe) -eq 'herdctrl 0.2.0') 'installed program reports 0.2.0'
        Check ((Get-Hash (Join-Path $c.InstallDir 'herdctrl-update.ps1')) -eq (Get-Hash $Installer)) 'updater is a copy of the installer'
        Check ((Get-Content -Raw -LiteralPath (Join-Path $c.InstallDir 'herdctrl-update.cmd')) -match 'herdctrl-update\.ps1') 'shim calls the updater'
        Check (Test-Path -LiteralPath $c.Link) 'Start menu shortcut exists'
        $path = Get-RegRaw $c.EnvKey 'Path'
        Check ($path -and $path.Value -eq $c.InstallDir -and $path.Kind -eq 'ExpandString') 'PATH holds the install directory as REG_EXPAND_SZ'
        Check ($null -eq (Get-RegRaw $c.RunKey 'HerdCtrl')) 'autostart is never created'
        Check (@(Get-ChildItem -LiteralPath $c.InstallDir -Filter '*.tmp').Count -eq 0 -and -not (Test-Path (Join-Path $c.InstallDir 'herdctrl.new.exe'))) 'no leftovers'
        Check (-not (Test-Path -LiteralPath (Join-Path $c.Tmp 'herdctrl-install-*'))) 'work directory removed'
    }

    Run-Case 'check' {
        $c = New-Case 'check'
        [IO.File]::WriteAllText((Join-Path $c.Release 'latest'), "0.2.0`n")
        $r = Invoke-Installer $c @('-Check')
        Check ($r.Code -eq 10 -and $r.Out -match 'Installed: unknown') "unknown install: exit 10 (got $($r.Code)) $($r.Out)"
        Write-Stamp $c '0.1.0'
        $r = Invoke-Installer $c @('-Check')
        Check ($r.Code -eq 10 -and $r.Out -match 'Installed: 0\.1\.0 - Latest: 0\.2\.0 -> Update available') "older install: exit 10 $($r.Out)"
        Write-Stamp $c '0.2.0'
        $r = Invoke-Installer $c @('-Check')
        Check ($r.Code -eq 0 -and $r.Out -match 'HerdCtrl 0\.2\.0 is up to date') "same version: exit 0 $($r.Out)"
        $r = Invoke-Installer $c @('-Check', '-Version', '0.3.0')
        Check ($r.Code -eq 10) 'explicit newer version: exit 10'
        Check (-not (Test-Path -LiteralPath $c.Exe)) '-Check installs nothing'
        Check ($null -eq (Get-RegRaw $c.EnvKey 'Path') -and -not (Test-Path -LiteralPath $c.Link)) '-Check touches neither PATH nor Start menu'
        Remove-Item -LiteralPath (Join-Path $c.Release 'latest') -Force
        $r = Invoke-Installer $c @('-Check')
        Check ($r.Code -eq 1 -and $r.Err -match 'could not determine the latest release') 'missing latest: exit 1'
    }

    Run-Case 'same-version' {
        $c = New-Case 'same'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0) 'first install'
        $hash = Get-Hash $c.Exe
        $time = (Get-Item -LiteralPath $c.Exe).LastWriteTimeUtc
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0 -and $r.Out -match 'HerdCtrl 0\.2\.0 is already installed\. Nothing to do\.') "nothing to do: $($r.Out)"
        Check ((Get-Hash $c.Exe) -eq $hash -and (Get-Item -LiteralPath $c.Exe).LastWriteTimeUtc -eq $time) 'executable untouched'
        $r = Invoke-Installer $c @('-Reinstall')
        Check ($r.Code -eq 0 -and $r.Out -match 'HerdCtrl 0\.2\.0 is installed in') '-Reinstall runs again'
        $path = Get-RegRaw $c.EnvKey 'Path'
        Check ($path.Value -eq $c.InstallDir) 'PATH entry not duplicated'
        Check (@(Get-ChildItem -LiteralPath $c.InstallDir -Filter 'herdctrl.old*.exe').Count -eq 0) 'no old executable left behind'
    }

    Run-Case 'update-repoints-autostart' {
        $c = New-Case 'update'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install 0.2.0'
        Set-RegRaw $c.RunKey 'HerdCtrl' '"C:\old place\herdctrl.exe" --tray' 'String'
        Set-RegRaw $c.ApprovedKey 'HerdCtrl' ([byte[]](2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)) 'Binary'
        New-Release $c '0.3.0' (Get-Dummy '0.3.0')
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0) "update exit 0 (got $($r.Code)) $($r.Err)"
        $run = Get-RegRaw $c.RunKey 'HerdCtrl'
        Check ($run.Value -ieq ('"' + $c.Exe + '" --tray') -and $run.Kind -eq 'String') "autostart repointed: $($run.Value)"
        Check ($r.Out -match 'Start at login now uses') 'repoint is announced'
        Check ($null -ne (Get-RegRaw $c.ApprovedKey 'HerdCtrl')) 'StartupApproved left alone'
        Check ((Read-Stamp $c) -eq '0.3.0' -and (Get-ExeVersion $c.Exe) -eq 'herdctrl 0.3.0') 'updated to 0.3.0'
        Check ((Get-RegRaw $c.EnvKey 'Path').Value -eq $c.InstallDir) 'PATH entry not duplicated'
        # foreign entries stay
        foreach ($foreign in '"C:\tools\other.exe" --tray', 'cmd /c "C:\x\herdctrl.exe" --tray', 'C:\Program Files\x\herdctrl.exe --tray') {
            Set-RegRaw $c.RunKey 'HerdCtrl' $foreign 'String'
            New-Release $c '0.3.0' (Get-Dummy '0.3.0')
            $r = Invoke-Installer $c @('-Reinstall')
            Check ($r.Code -eq 0 -and (Get-RegRaw $c.RunKey 'HerdCtrl').Value -eq $foreign) "foreign autostart left alone: $foreign"
        }
        # the same-version path repoints too
        Set-RegRaw $c.RunKey 'HerdCtrl' '"C:\old\herdctrl.exe" --tray' 'String'
        $r = Invoke-Installer $c @()
        Check ($r.Out -match 'Nothing to do' -and (Get-RegRaw $c.RunKey 'HerdCtrl').Value -ieq ('"' + $c.Exe + '" --tray')) 'current version still repoints autostart'
    }

    Run-Case 'explicit-version-and-archive' {
        $c = New-Case 'versions'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0') $false $false
        New-Release $c '0.3.0' (Get-Dummy '0.3.0')
        $r = Invoke-Installer $c @('-Version', 'v0.2.0')
        Check ($r.Code -eq 0 -and (Read-Stamp $c) -eq '0.2.0') "-Version 0.2.0 installs 0.2.0 (exit $($r.Code)) $($r.Err)"
        $r = Invoke-Installer $c @('-Version', '0.0.5')
        Check ($r.Code -eq 1 -and $r.Err -match 'predates the installer') '-Version below the minimum: exit 1'

        $c2 = New-Case 'archive'
        $zip = Join-Path $c2.Dir 'herdctrl-v0.2.0-windows-x86_64.zip'
        New-PackageZip $zip '0.2.0' (Get-Dummy '0.2.0') '' $true
        $r = Invoke-Installer $c2 @('-Archive', $zip)
        Check ($r.Code -eq 0 -and (Read-Stamp $c2) -eq '0.2.0') "-Archive installs without a release source (exit $($r.Code)) $($r.Err)"
        Check ($r.Out -notmatch 'Downloading') '-Archive does not download'

        $c3 = New-Case 'archive-bad'
        $noInst = Join-Path $c3.Dir 'noinstaller.zip'
        New-PackageZip $noInst '0.2.0' (Get-Dummy '0.2.0') '' $false
        $r = Invoke-Installer $c3 @('-Archive', $noInst)
        Check ($r.Code -eq 1 -and $r.Err -match 'no install\.ps1') 'archive without installer rejected'
        Assert-NothingInstalled $c3
        $wrong = Join-Path $c3.Dir 'wrong.zip'
        New-PackageZip $wrong '0.2.0' (Get-Dummy '0.2.0') 'herdctrl-oops' $true
        $r = Invoke-Installer $c3 @('-Archive', $wrong)
        Check ($r.Code -eq 1 -and $r.Err -match 'exactly one herdctrl-vX\.Y\.Z-windows-x86_64 directory') 'wrong directory name rejected'
        $r = Invoke-Installer $c3 @('-Archive', (Join-Path $c3.Dir 'missing.zip'))
        Check ($r.Code -eq 1 -and $r.Err -match 'archive not found') 'missing archive: exit 1'
        Assert-NothingInstalled $c3

        # the real fixture program
        $c4 = New-Case 'real-exe'
        $real = Get-ExeVersion $RealExe
        Check ($real -match '^herdctrl [0-9]+\.[0-9]+\.[0-9]+$') "real executable reports a version: $real"
        $ver = $real -replace '^herdctrl ', ''
        $zip = Join-Path $c4.Dir "herdctrl-v$ver-windows-x86_64.zip"
        New-PackageZip $zip $ver $RealExe '' $true
        $r = Invoke-Installer $c4 @('-Archive', $zip)
        Check ($r.Code -eq 0 -and (Read-Stamp $c4) -eq $ver) "real herdctrl.exe installs from an archive (exit $($r.Code)) $($r.Err)"
        Check ((Get-Hash $c4.Exe) -eq (Get-Hash $RealExe)) 'installed bytes equal the build'
    }

    Run-Case 'checksum-mismatch' {
        $c = New-Case 'badsum'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0') $true
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 1 -and $r.Err -match 'checksum mismatch for herdctrl-v0\.2\.0-windows-x86_64\.zip\. Nothing was installed\.') "mismatch: exit 1 $($r.Err)"
        Assert-NothingInstalled $c
        Check (-not (Test-Path -LiteralPath $c.InstallDir)) 'no install directory created'
        # a missing line is refused too
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        [IO.File]::WriteAllText((Join-Path $c.Release 'v0.2.0\SHA256SUMS'), "$('a' * 64)  something-else.zip`n")
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 1 -and $r.Err -match 'no unique checksum') 'missing checksum line refused'
        Assert-NothingInstalled $c
    }

    Run-Case 'smoke-test-failure' {
        $c = New-Case 'smoke'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install 0.2.0'
        $hash = Get-Hash $c.Exe
        # A program that reports the wrong version
        New-Release $c '0.3.0' (Get-Dummy '9.9.9')
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 1 -and $r.Err -match 'does not start' -and $r.Err -match 'Nothing was changed') "wrong version: exit 1 $($r.Err)"
        Check ((Get-Hash $c.Exe) -eq $hash -and (Read-Stamp $c) -eq '0.2.0') 'old installation kept'
        Check (-not (Test-Path -LiteralPath (Join-Path $c.InstallDir 'herdctrl.new.exe'))) 'staged file removed'
        # A file that is no program at all
        $junk = Join-Path $c.Dir 'junk.exe'
        [IO.File]::WriteAllText($junk, 'MZ this is not a program')
        New-Release $c '0.3.0' $junk
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 1 -and $r.Err -match 'does not start') "junk program: exit 1 $($r.Err)"
        Check ((Get-Hash $c.Exe) -eq $hash -and (Read-Stamp $c) -eq '0.2.0') 'old installation kept (junk)'
        # not a PE file
        $text = Join-Path $c.Dir 'text.exe'
        [IO.File]::WriteAllText($text, 'hello')
        New-Release $c '0.3.0' $text
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 1 -and $r.Err -match 'not a Windows program') 'non-PE refused'
        # fresh install with a bad program leaves nothing
        $c2 = New-Case 'smoke-fresh'
        New-Release $c2 '0.2.0' $junk
        $r = Invoke-Installer $c2 @()
        Check ($r.Code -eq 1) 'fresh install with a broken program fails'
        Assert-NothingInstalled $c2
        Check (-not (Test-Path -LiteralPath $c2.InstallDir)) 'empty install directory removed'
    }

    Run-Case 'tray-stop-by-event' {
        $c = New-Case 'tray'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install 0.2.0'
        $tray = Start-Dummy $c $c.Exe @('--tray')
        Check (Wait-Until { (Read-Shared $c.Log) -match 'start 0\.2\.0' }) 'stand-in tray is waiting on the event'
        # a tray of another program is not ours to stop
        $other = Join-Path $c.Dir 'other'
        [void](New-Item -ItemType Directory -Force -Path $other)
        Copy-Item -LiteralPath (Get-Dummy '0.2.0') -Destination (Join-Path $other 'herdctrl.exe')
        $foreign = Start-Dummy $c (Join-Path $other 'herdctrl.exe') @('--tray') @{ HERDCTRL_DUMMY_EVENT = "Local\herdctrl-test-other-$RunId" }
        New-Release $c '0.3.0' (Get-Dummy '0.3.0')
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0) "update exit 0 (got $($r.Code)) $($r.Err)"
        Check ($tray.WaitForExit(0)) 'the old tray exited'
        Check ((Read-Shared $c.Log) -match 'event-exit 0\.2\.0') 'the old tray left through the stop event, not a kill'
        Check ($r.Seconds -lt 60) 'installer did not hang'
        Check (Wait-Until { (Read-Shared $c.Log) -match 'start 0\.3\.0' }) 'the tray was restarted with the new version'
        Check ($r.Out -notmatch 'Start HerdCtrl from the Start menu') 'no start hint when a tray was running'
        Check (-not $foreign.HasExited) 'a tray of another executable is left alone'
        Check ((Read-Stamp $c) -eq '0.3.0') 'stamp updated'
    }

    Run-Case 'tray-fallback-kill' {
        $c = New-Case 'trayslow'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        $ignore = @{ HERDCTRL_DUMMY_IGNORE = '1' }
        Check ((Invoke-Installer $c @() $ignore).Code -eq 0) 'install 0.2.0'
        $tray = Start-Dummy $c $c.Exe @('--tray') $ignore
        Check (Wait-Until { (Read-Shared $c.Log) -match 'start 0\.2\.0' }) 'stand-in tray started'
        New-Release $c '0.3.0' (Get-Dummy '0.3.0')
        $r = Invoke-Installer $c @() $ignore
        Check ($r.Code -eq 0) "update exit 0 (got $($r.Code)) $($r.Err)"
        Check ($tray.WaitForExit(0)) 'the tray that ignores the event was stopped'
        Check ($r.Seconds -ge 5) "installer waited 5 s before killing ($([int]$r.Seconds) s)"
        Check ((Read-Shared $c.Log) -notmatch 'event-exit') 'it did not leave through the event'
        Check ((Read-Stamp $c) -eq '0.3.0') 'update completed'
    }

    Run-Case 'editor-does-not-block-swap' {
        $c = New-Case 'editor'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install 0.2.0'
        $editor = Start-Dummy $c $c.Exe @()
        Check (Wait-Until { (Read-Shared $c.Log) -match 'editor 0\.2\.0' }) 'stand-in editor runs'
        New-Release $c '0.3.0' (Get-Dummy '0.3.0')
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0) "update with a running editor: exit 0 (got $($r.Code)) $($r.Err)"
        Check ($r.Out -match 'The HerdCtrl editor is open; it uses the new version after a restart\.') 'editor is reported'
        Check ((Get-ExeVersion $c.Exe) -eq 'herdctrl 0.3.0') 'new executable in place'
        Check (-not $editor.HasExited) 'the editor keeps running'
        $editor.Kill()
        $editor.WaitForExit()
        $r = Invoke-Installer $c @('-Reinstall')
        Check ($r.Code -eq 0) 'reinstall after closing the editor'
        Check (@(Get-ChildItem -LiteralPath $c.InstallDir -Filter 'herdctrl.old*.exe').Count -eq 0) 'the renamed old executable is cleaned up'
    }

    Run-Case 'path-keeps-type-and-foreign-entries' {
        $c = New-Case 'path'
        $seed = '%USERPROFILE%\bin;C:\Foo'
        Set-RegRaw $c.EnvKey 'Path' $seed 'ExpandString'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install'
        $path = Get-RegRaw $c.EnvKey 'Path'
        Check ($path.Kind -eq 'ExpandString') 'PATH stays REG_EXPAND_SZ'
        Check ($path.Value -eq "$seed;$($c.InstallDir)") "foreign %VAR% entries kept unexpanded: $($path.Value)"
        $r = Invoke-Installer $c @('-Reinstall')
        Check ((Get-RegRaw $c.EnvKey 'Path').Value -eq "$seed;$($c.InstallDir)") 'second run does not add the entry again'
        Check ((Invoke-Installer $c @('-Uninstall')).Code -eq 0) 'uninstall'
        $path = Get-RegRaw $c.EnvKey 'Path'
        Check ($path.Value -eq $seed -and $path.Kind -eq 'ExpandString') "PATH back to the original: $($path.Value)"
    }

    Run-Case 'uninstall-and-purge' {
        $c = New-Case 'uninstall'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install'
        $layouts = Join-Path $c.Config 'herdctrl\layouts.json'
        [void](New-Item -ItemType Directory -Force -Path (Split-Path -Parent $layouts))
        [IO.File]::WriteAllText($layouts, '{}')
        Set-RegRaw $c.RunKey 'HerdCtrl' ('"' + $c.Exe + '" --tray') 'String'
        Set-RegRaw $c.ApprovedKey 'HerdCtrl' ([byte[]](2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)) 'Binary'
        $tray = Start-Dummy $c $c.Exe @('--tray')
        Check (Wait-Until { (Read-Shared $c.Log) -match 'start 0\.2\.0' }) 'stand-in tray started'
        $r = Invoke-Installer $c @('-Uninstall')
        Check ($r.Code -eq 0 -and $r.Out -match 'were kept') "uninstall exit 0 (got $($r.Code)) $($r.Err)"
        Check ($tray.WaitForExit(0) -and (Read-Shared $c.Log) -match 'event-exit') 'uninstall stops the tray through the event'
        Check (-not (Test-Path -LiteralPath $c.InstallDir)) 'install directory removed'
        Check (-not (Test-Path -LiteralPath $c.Link)) 'Start menu shortcut removed'
        Check ($null -eq (Get-RegRaw $c.RunKey 'HerdCtrl') -and $null -eq (Get-RegRaw $c.ApprovedKey 'HerdCtrl')) 'autostart entry removed'
        $path = Get-RegRaw $c.EnvKey 'Path'
        Check ($null -eq $path -or -not $path.Value.Contains($c.InstallDir)) 'PATH entry removed'
        Check (Test-Path -LiteralPath $layouts) 'the configuration is kept'

        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'reinstall'
        $r = Invoke-Installer $c @('-Uninstall', '-Purge')
        Check ($r.Code -eq 0 -and $r.Out -match 'including its configuration') '-Purge exit 0'
        Check (-not (Test-Path -LiteralPath (Join-Path $c.Config 'herdctrl'))) '-Purge removes the configuration'

        # a foreign autostart entry survives
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        Check ((Invoke-Installer $c @()).Code -eq 0) 'install again'
        Set-RegRaw $c.RunKey 'HerdCtrl' '"C:\tools\other.exe" --tray' 'String'
        $r = Invoke-Installer $c @('-Uninstall')
        Check ((Get-RegRaw $c.RunKey 'HerdCtrl').Value -eq '"C:\tools\other.exe" --tray' -and $r.Out -match 'Left the Start at login entry alone') 'foreign autostart kept'
        # uninstalling with nothing installed is fine
        $r = Invoke-Installer $c @('-Uninstall')
        Check ($r.Code -eq 0) 'uninstall without an installation succeeds'
    }

    Run-Case 'usage' {
        $c = New-Case 'usage'
        $bad = @(
            @('-Version', '1.2'), @('-Version', ''), @('-Archive', ''), @('-Version', '0.2.0', '-Archive', 'x.zip'),
            @('-Check', '-Archive', 'x.zip'), @('-Check', '-Reinstall'), @('-Check', '-Uninstall'), @('-Purge'),
            @('-Uninstall', '-Reinstall'), @('-Uninstall', '-Version', '0.2.0'), @('-Frobnicate')
        )
        foreach ($a in $bad) {
            $r = Invoke-Installer $c $a
            Check ($r.Code -eq 2 -and $r.Err -match 'Run with -Help for usage') "usage error (exit 2) for: $($a -join ' ') [got $($r.Code)] $($r.Err)"
        }
        $r = Invoke-Installer $c @('-Help')
        Check ($r.Code -eq 0 -and $r.Out -match 'Usage: install\.ps1' -and $r.Out -match 'Exit codes') '-Help'
        Assert-NothingInstalled $c
    }

    Run-Case 'second-installer-refused' {
        $c = New-Case 'lock'
        New-Release $c '0.2.0' (Get-Dummy '0.2.0')
        $lock = [IO.File]::Open((Join-Path $c.Tmp 'herdctrl-install.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
        try {
            $r = Invoke-Installer $c @()
            Check ($r.Code -eq 1 -and $r.Err -match 'Another HerdCtrl installer is running') "refused while locked: $($r.Err)"
            Assert-NothingInstalled $c
            $r = Invoke-Installer $c @('-Check')
            Check ($r.Code -eq 10) '-Check does not take the lock'
        } finally { $lock.Dispose() }
        $r = Invoke-Installer $c @()
        Check ($r.Code -eq 0) 'works once the lock is free'
    }
} finally {
    Stop-TestProcesses
    $RealAfter = Get-RealState
    try { [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree($OwnReg, $false) } catch { }
    if ($CreatedBase) { try { [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKeyTree($RegBase, $false) } catch { } }
    if ($CreatedBase) {
        # Remove the empty Software\HerdCtrlTest container too, but never one that still holds other keys.
        $parent = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\HerdCtrlTest')
        if ($parent) {
            $empty = ($parent.SubKeyCount -eq 0 -and $parent.ValueCount -eq 0)
            $parent.Close()
            if ($empty) { try { [Microsoft.Win32.Registry]::CurrentUser.DeleteSubKey('Software\HerdCtrlTest', $false) } catch { } }
        }
    }
    for ($i = 0; $i -lt 10; $i++) {
        try { Remove-Item -LiteralPath $Root -Recurse -Force -ErrorAction Stop; break } catch { Start-Sleep -Milliseconds 500 }
    }
}

$untouched = ($RealBefore -ceq $RealAfter)
if (-not $untouched) {
    $script:Failures += '[isolation] the real user PATH, Run key, Start menu or Programs directory changed during the test'
    [Console]::Error.WriteLine("BEFORE:`n$RealBefore`nAFTER:`n$RealAfter")
}
$keyLeft = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($OwnReg)
if ($keyLeft) { $keyLeft.Close(); $script:Failures += '[cleanup] the test registry key was not deleted' }

[Console]::Out.WriteLine('')
[Console]::Out.WriteLine("$($script:Passed) checks passed, $($script:Failures.Count) failed. Real user state unchanged: $untouched")
if ($script:Failures.Count -gt 0) {
    foreach ($f in $script:Failures) { [Console]::Error.WriteLine("FAILED $f") }
    exit 1
}
exit 0

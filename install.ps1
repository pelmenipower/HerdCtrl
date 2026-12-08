# HerdCtrl installer and updater: Windows 10/11 x86_64, per user, no administrator rights.
#   irm https://github.com/pelmenipower/HerdCtrl/releases/latest/download/install.ps1 | iex
# With options: & ([scriptblock]::Create((irm <url>))) -Check
# Installed as %LOCALAPPDATA%\Programs\HerdCtrl\herdctrl-update.ps1. See docs/manual.md.
# Windows PowerShell 5.1 compatible. Keep this file ASCII: 5.1 reads BOM-less scripts as ANSI.
param(
    [string]$Version = '',
    [string]$Archive = '',
    [switch]$Check,
    [switch]$Reinstall,
    [switch]$Uninstall,
    [switch]$Purge,
    [switch]$Help,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Rest
)

# Through "irm | iex" this runs in the caller's session: the preferences are restored at the end.
$SavedErrorActionPreference = $ErrorActionPreference
$SavedProgressPreference = $ProgressPreference
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$RepoUrl = 'https://github.com/pelmenipower/HerdCtrl'
# First release with a Windows build. The maintainer confirms the number at release time.
$MinVersion = '0.2.0'
$VersionRe = '^[0-9]+\.[0-9]+\.[0-9]+$'

$OptVersion = $Version
$OptArchive = $Archive
$HasVersion = $PSBoundParameters.ContainsKey('Version')
$HasArchive = $PSBoundParameters.ContainsKey('Archive')
$script:Work = ''
$script:LockStream = $null
$script:Installed = 'unknown'
$script:Target = ''
$script:Pkg = ''
$script:UnpackedVersion = ''
$script:Trays = @()
$script:Editors = @()
$script:Killed = $false
$script:TrayPending = $false
$script:ExitCode = 0

function Say([string]$Text) { [Console]::Out.WriteLine($Text) }
function Warn([string]$Text) { [Console]::Error.WriteLine($Text) }

function Stop-Installer([string]$Message, [int]$Code = 1) {
    $e = New-Object System.InvalidOperationException($Message)
    $e.Data['HerdCtrlExit'] = $Code
    throw $e
}

function Stop-Usage([string]$Message) {
    $e = New-Object System.InvalidOperationException($Message)
    $e.Data['HerdCtrlExit'] = 2
    $e.Data['HerdCtrlUsage'] = $true
    throw $e
}

function Show-Usage {
    Say @'
Usage: install.ps1 [options]

Installs or updates HerdCtrl for the current user (%LOCALAPPDATA%\Programs\HerdCtrl).

  -Version X.Y.Z    install this release instead of the latest
  -Archive PATH     install a local herdctrl-vX.Y.Z-windows-x86_64.zip (no checksum check)
  -Check            report installed and latest version; exit 10 if an update is available
  -Reinstall        install even if this version is already installed
  -Uninstall        remove HerdCtrl (the configuration is kept)
  -Purge            with -Uninstall: also remove the configuration
  -Help             show this help

Exit codes: 0 success or nothing to do, 1 error, 2 usage error, 10 update available (-Check).
'@
}

# ---- native helpers ------------------------------------------------------------------

function Initialize-Native {
    if ('HerdCtrl.Native' -as [type]) { return }
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
namespace HerdCtrl {
    public static class Native {
        [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
        public static extern IntPtr SendMessageTimeout(IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam,
            uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern uint GetLongPathName(string shortPath, StringBuilder longPath, uint size);
        public static string LongPath(string path) {
            StringBuilder sb = new StringBuilder(1024);
            uint n = GetLongPathName(path, sb, (uint)sb.Capacity);
            return (n > 0 && n < sb.Capacity) ? sb.ToString() : path;
        }
        // FNV-1a 64 over the UTF-8 bytes, as in the tray (PowerShell integers would overflow).
        public static string Fnv(string text) {
            byte[] bytes = Encoding.UTF8.GetBytes(text);
            unchecked {
                ulong hash = 14695981039346656037UL;
                foreach (byte b in bytes) { hash ^= b; hash *= 1099511628211UL; }
                return hash.ToString("x16");
            }
        }
    }
}
'@
}

function Get-Fnv([string]$Text) {
    Initialize-Native
    return [HerdCtrl.Native]::Fnv($Text)
}

function Get-LongPath([string]$Path) {
    Initialize-Native
    return [HerdCtrl.Native]::LongPath($Path)
}

function Send-EnvironmentChange {
    Initialize-Native
    $result = [UIntPtr]::Zero
    # HWND_BROADCAST, WM_SETTINGCHANGE, SMTO_ABORTIFHUNG, 5 s
    [void][HerdCtrl.Native]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$result)
}

# ---- paths ---------------------------------------------------------------------------

# Same rule as the Rust code: XDG_CONFIG_HOME counts only as an absolute path with a drive or UNC root.
function Get-ConfigPath {
    $base = $env:XDG_CONFIG_HOME
    $usable = $false
    if ($base) {
        try { $usable = [IO.Path]::IsPathRooted($base) -and ($base -match '^([A-Za-z]:[\\/]|\\\\)') } catch { $usable = $false }
    }
    if (-not $usable) { $base = $env:LOCALAPPDATA }
    if (-not $base) { Stop-Installer 'LOCALAPPDATA is not set.' }
    if ($base -match '[\\/]$') { return $base + 'herdctrl\layouts.json' }
    return $base + '\herdctrl\layouts.json'
}

function Get-ConfigDir {
    $path = Get-ConfigPath
    return $path.Substring(0, $path.Length - '\layouts.json'.Length)
}

function Get-StopEventName { return 'Local\herdctrl-tray-' + (Get-Fnv (Get-ConfigPath)) }

function Set-Paths {
    if (-not $env:LOCALAPPDATA) { Stop-Installer 'LOCALAPPDATA is not set.' }
    $script:InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\HerdCtrl'
    $script:Exe = Join-Path $script:InstallDir 'herdctrl.exe'
    $script:Link = $null
    if ($env:APPDATA) { $script:Link = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\HerdCtrl.lnk' }
}

# ---- registry (HKCU only; HERDCTRL_REGISTRY_ROOT moves every key below a test key) ----

function Get-RegSub([string]$Sub) {
    $root = $env:HERDCTRL_REGISTRY_ROOT
    if ($root) {
        $root = $root.Trim('\')
        if ($root) { return $root + '\' + $Sub }
    }
    return $Sub
}

$RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run'
$ApprovedKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run'
$EnvKey = 'Environment'

function Get-RegString([string]$Sub, [string]$Name) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey((Get-RegSub $Sub))
    if (-not $key) { return $null }
    try {
        $value = $key.GetValue($Name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        if ($value -is [string]) { return $value }
        return $null
    } finally { $key.Close() }
}

function Set-RegValue([string]$Sub, [string]$Name, [string]$Value, [Microsoft.Win32.RegistryValueKind]$Kind) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey((Get-RegSub $Sub))
    try { $key.SetValue($Name, $Value, $Kind) } finally { $key.Close() }
}

# The kind of an existing value (String or ExpandString), else ExpandString.
function Get-RegKind([string]$Sub, [string]$Name) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey((Get-RegSub $Sub))
    if (-not $key) { return [Microsoft.Win32.RegistryValueKind]::ExpandString }
    try {
        $kind = $key.GetValueKind($Name)
        if ($kind -eq [Microsoft.Win32.RegistryValueKind]::String) { return $kind }
        return [Microsoft.Win32.RegistryValueKind]::ExpandString
    } catch {
        return [Microsoft.Win32.RegistryValueKind]::ExpandString
    } finally { $key.Close() }
}

function Remove-RegValue([string]$Sub, [string]$Name) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey((Get-RegSub $Sub), $true)
    if (-not $key) { return }
    try { $key.DeleteValue($Name, $false) } finally { $key.Close() }
}

# ---- user PATH (REG_EXPAND_SZ; %VAR% entries stay unexpanded) -------------------------

function Test-SamePath([string]$A, [string]$B) {
    return [string]::Equals($A.TrimEnd('\'), $B.TrimEnd('\'), [StringComparison]::OrdinalIgnoreCase)
}

function Get-UserPath {
    $value = Get-RegString $EnvKey 'Path'
    if ($null -eq $value) { return '' }
    return $value
}

function Add-ToUserPath {
    $current = Get-UserPath
    $same = @($current -split ';' | Where-Object { $_ -ne '' -and (Test-SamePath $_ $script:InstallDir) })
    if ($same.Count -gt 0) { return $false }
    if ($current.Trim() -eq '') { $new = $script:InstallDir } else { $new = $current.TrimEnd(';') + ';' + $script:InstallDir }
    Set-RegValue $EnvKey 'Path' $new (Get-RegKind $EnvKey 'Path')
    Send-EnvironmentChange
    return $true
}

function Remove-FromUserPath {
    $current = Get-UserPath
    $parts = @($current -split ';' | Where-Object { $_ -ne '' })
    $kept = @($parts | Where-Object { -not (Test-SamePath $_ $script:InstallDir) })
    if ($kept.Count -eq $parts.Count) { return }
    Set-RegValue $EnvKey 'Path' ($kept -join ';') (Get-RegKind $EnvKey 'Path')
    Send-EnvironmentChange
}

# ---- versions, stamp -----------------------------------------------------------------

function Test-VersionGt([string]$A, [string]$B) {
    $x = $A.Split('.')
    $y = $B.Split('.')
    for ($i = 0; $i -lt 3; $i++) {
        $p = [int64]$x[$i]
        $q = [int64]$y[$i]
        if ($p -gt $q) { return $true }
        if ($p -lt $q) { return $false }
    }
    return $false
}

function Read-Stamp {
    $script:Installed = 'unknown'
    $file = Join-Path $script:InstallDir 'installed-version'
    if (Test-Path -LiteralPath $file -PathType Leaf) {
        $line = ''
        try { $line = [IO.File]::ReadAllLines($file) | Select-Object -First 1 } catch { $line = '' }
        if ($line) { $line = $line.Trim() }
        if ($line -match $VersionRe) { $script:Installed = $line }
    }
}

# ---- download and checksums ----------------------------------------------------------

function Get-LatestVersion {
    $source = $env:HERDCTRL_RELEASE_SOURCE
    if ($source) {
        $file = Join-Path $source 'latest'
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { Stop-Installer 'could not determine the latest release (no latest file in HERDCTRL_RELEASE_SOURCE).' }
        $text = ([IO.File]::ReadAllText($file)).Trim()
        if ($text -notmatch $VersionRe) { Stop-Installer "could not determine the latest release (got: $text)." }
        return $text
    }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $location = ''
    try {
        $response = Invoke-WebRequest -UseBasicParsing -Uri "$RepoUrl/releases/latest" -MaximumRedirection 0 -TimeoutSec 30
        $location = [string]$response.Headers['Location']
    } catch {
        $response = $_.Exception.Response
        if ($response -and $response.Headers) { $location = [string]$response.Headers['Location'] }
    }
    if ($location -match '^https://github\.com/pelmenipower/HerdCtrl/releases/tag/v([0-9]+\.[0-9]+\.[0-9]+)$') {
        return $Matches[1]
    }
    if (-not $location) { $location = 'no redirect' }
    Stop-Installer "could not determine the latest release (GitHub answered: $location)."
}

function Get-Asset([string]$Name) {
    $dest = Join-Path $script:Work $Name
    $source = $env:HERDCTRL_RELEASE_SOURCE
    try {
        if ($source) {
            Copy-Item -LiteralPath (Join-Path $source ("v$($script:Target)\$Name")) -Destination $dest -Force
        } else {
            [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
            Invoke-WebRequest -UseBasicParsing -Uri "$RepoUrl/releases/download/v$($script:Target)/$Name" -OutFile $dest -TimeoutSec 600
        }
    } catch {
        Stop-Installer "could not download $Name."
    }
}

function Get-ExpectedSum([string]$Name) {
    $hits = @()
    foreach ($line in [IO.File]::ReadAllLines((Join-Path $script:Work 'SHA256SUMS'))) {
        if ($line -match '^(\S+)\s+\*?(.+?)\s*$' -and $Matches[2] -ceq $Name) { $hits += $Matches[1] }
    }
    if ($hits.Count -ne 1) { return $null }
    return $hits[0]
}

function Test-Asset([string]$Name) {
    $expected = Get-ExpectedSum $Name
    if (-not $expected) { Stop-Installer "no unique checksum for $Name in SHA256SUMS. Nothing was installed." }
    if ($expected -notmatch '^[a-fA-F0-9]{64}$') { Stop-Installer "invalid checksum for $Name in SHA256SUMS. Nothing was installed." }
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $script:Work $Name)).Hash
    if ($actual -ne $expected.ToUpperInvariant()) { Stop-Installer "checksum mismatch for $Name. Nothing was installed." }
}

function Test-Signature {
    if (-not (Get-Command cosign -ErrorAction SilentlyContinue)) {
        Say 'cosign not found: checksum only (see docs/manual.md#verify-a-download)'
        return
    }
    Get-Asset 'SHA256SUMS.sigstore.json'
    $ok = $false
    try {
        & cosign verify-blob --bundle (Join-Path $script:Work 'SHA256SUMS.sigstore.json') `
            --certificate-identity "$RepoUrl/.github/workflows/release.yml@refs/tags/v$($script:Target)" `
            --certificate-oidc-issuer https://token.actions.githubusercontent.com `
            (Join-Path $script:Work 'SHA256SUMS') *> $null
        $ok = ($LASTEXITCODE -eq 0)
    } catch { $ok = $false }
    if (-not $ok) { Stop-Installer 'the signature of SHA256SUMS does not verify. Nothing was installed.' }
    Say 'Signature verified (Sigstore)'
}

# ---- archive handling ----------------------------------------------------------------

function Test-PeFile([string]$Path) {
    try {
        $fs = [IO.File]::OpenRead($Path)
        try { return ($fs.ReadByte() -eq 0x4D -and $fs.ReadByte() -eq 0x5A) } finally { $fs.Dispose() }
    } catch { return $false }
}

# Unpacks <zip> into the work directory; sets Pkg and UnpackedVersion.
function Expand-Package([string]$Zip) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $stage = Join-Path $script:Work 'stage'
    [void](New-Item -ItemType Directory -Force -Path $stage)
    $unsafe = $false
    $failed = $false
    try {
        $za = [IO.Compression.ZipFile]::OpenRead($Zip)
        try {
            foreach ($entry in $za.Entries) {
                $name = $entry.FullName.Replace('\', '/')
                if ($name.StartsWith('/') -or $name.Contains(':') -or $name -match '(^|/)\.\.(/|$)') { $unsafe = $true }
            }
        } finally { $za.Dispose() }
        if (-not $unsafe) { [IO.Compression.ZipFile]::ExtractToDirectory($Zip, $stage) }
    } catch { $failed = $true }
    if ($failed) { Stop-Installer 'could not unpack the archive.' }
    if ($unsafe) { Stop-Installer 'the archive contains unsafe paths.' }
    $entries = @(Get-ChildItem -LiteralPath $stage -Force)
    $shape = 'the archive must contain exactly one herdctrl-vX.Y.Z-windows-x86_64 directory.'
    if ($entries.Count -ne 1 -or -not $entries[0].PSIsContainer -or ($entries[0].Attributes -band [IO.FileAttributes]::ReparsePoint)) { Stop-Installer $shape }
    if ($entries[0].Name -notmatch '^herdctrl-v([0-9]+\.[0-9]+\.[0-9]+)-windows-x86_64$') { Stop-Installer $shape }
    $script:UnpackedVersion = $Matches[1]
    $script:Pkg = $entries[0].FullName
    if (-not (Test-Path -LiteralPath (Join-Path $script:Pkg 'install.ps1') -PathType Leaf)) {
        Stop-Installer 'this archive has no install.ps1 inside.'
    }
    foreach ($file in 'herdctrl.exe', 'install.ps1', 'herdctrl.ico') {
        if (-not (Test-Path -LiteralPath (Join-Path $script:Pkg $file) -PathType Leaf)) { Stop-Installer "the archive is missing $file." }
    }
    if (-not (Test-PeFile (Join-Path $script:Pkg 'herdctrl.exe'))) { Stop-Installer 'herdctrl.exe in the archive is not a Windows program.' }
}

# ---- processes -----------------------------------------------------------------------

# Fills Trays/Editors with HerdCtrl processes that run the installed executable.
function Find-Procs {
    $script:Trays = @()
    $script:Editors = @()
    if (-not (Test-Path -LiteralPath $script:Exe -PathType Leaf)) { return }
    $mine = Get-LongPath ([IO.Path]::GetFullPath($script:Exe))
    foreach ($p in @(Get-CimInstance Win32_Process -Filter "Name='herdctrl.exe'")) {
        if ($p.ProcessId -eq $PID -or -not $p.ExecutablePath) { continue }
        if (-not [string]::Equals($p.ExecutablePath, $mine, [StringComparison]::OrdinalIgnoreCase)) { continue }
        if ($p.CommandLine -match '\s--tray(\s|$)') { $script:Trays += [int]$p.ProcessId } else { $script:Editors += [int]$p.ProcessId }
    }
}

function Wait-Gone([int]$ProcessId, [int]$Milliseconds) {
    try { $p = [Diagnostics.Process]::GetProcessById($ProcessId) } catch { return $true }
    try { return $p.WaitForExit($Milliseconds) } finally { $p.Dispose() }
}

function Stop-Trays {
    $script:Killed = $false
    if ($script:Trays.Count -eq 0) { return }
    $handle = $null
    try {
        $handle = [Threading.EventWaitHandle]::OpenExisting((Get-StopEventName))
        [void]$handle.Set()
    } catch { $handle = $null }
    foreach ($id in $script:Trays) {
        $waitMs = 0
        if ($handle) { $waitMs = 5000 }
        if (Wait-Gone $id $waitMs) { continue }
        try { Stop-Process -Id $id -Force -ErrorAction Stop } catch { }
        $script:Killed = $true
        if (-not (Wait-Gone $id 5000)) {
            if ($handle) { $handle.Close() }
            Stop-Installer "the tray (PID $id) does not stop. Quit it from its menu and run the installer again."
        }
    }
    if ($handle) { $handle.Close() }
}

function Start-Tray {
    try {
        $info = New-Object System.Diagnostics.ProcessStartInfo
        $info.FileName = $script:Exe
        $info.Arguments = '--tray'
        $info.WorkingDirectory = $env:LOCALAPPDATA
        $info.UseShellExecute = $true
        $info.WindowStyle = [Diagnostics.ProcessWindowStyle]::Hidden
        [void][Diagnostics.Process]::Start($info)
    } catch { }
    for ($i = 0; $i -lt 30; $i++) {
        Find-Procs
        if ($script:Trays.Count -gt 0) { return }
        Start-Sleep -Milliseconds 100
    }
    Warn 'The tray did not start. Start HerdCtrl from the Start menu.'
}

# ---- files ---------------------------------------------------------------------------

# Copy through a temp name and rename, so a half-written file never sits at the final name.
function Put-File([string]$Source, [string]$Destination) {
    $dir = Split-Path -Parent $Destination
    [void](New-Item -ItemType Directory -Force -Path $dir)
    $tmp = $Destination + '.tmp'
    try {
        Copy-Item -LiteralPath $Source -Destination $tmp -Force
        Move-Item -LiteralPath $tmp -Destination $Destination -Force
    } catch {
        Remove-Item -LiteralPath $tmp -Force -ErrorAction SilentlyContinue
        Stop-Installer "could not write $Destination."
    }
}

function Remove-Quietly([string]$Path) {
    try { Remove-Item -LiteralPath $Path -Force -ErrorAction Stop } catch { }
}

function Remove-OldExes {
    if (-not (Test-Path -LiteralPath $script:InstallDir -PathType Container)) { return }
    foreach ($f in @(Get-ChildItem -LiteralPath $script:InstallDir -Filter 'herdctrl.old*.exe' -Force -ErrorAction SilentlyContinue)) {
        Remove-Quietly $f.FullName
    }
    Remove-Quietly (Join-Path $script:InstallDir 'herdctrl.new.exe')
}

# The running executable cannot be overwritten but can be renamed (B7). On any failure the old
# state is restored.
function Switch-Executable([string]$Staged) {
    $old = Join-Path $script:InstallDir 'herdctrl.old.exe'
    $hadOld = Test-Path -LiteralPath $script:Exe -PathType Leaf
    $moved = $false
    try {
        if ($hadOld) {
            if (Test-Path -LiteralPath $old) {
                try { Remove-Item -LiteralPath $old -Force -ErrorAction Stop } catch {
                    $old = Join-Path $script:InstallDir ('herdctrl.old-' + [guid]::NewGuid().ToString('N').Substring(0, 8) + '.exe')
                }
            }
            Move-Item -LiteralPath $script:Exe -Destination $old -Force
            $moved = $true
        }
        Move-Item -LiteralPath $Staged -Destination $script:Exe -Force
    } catch {
        if ($moved -and -not (Test-Path -LiteralPath $script:Exe)) {
            try { Move-Item -LiteralPath $old -Destination $script:Exe -Force } catch { }
        }
        Remove-Quietly $Staged
        Stop-Installer 'could not replace herdctrl.exe. Nothing was changed.'
    }
    if ($moved) { Remove-Quietly $old }
}

function Test-StagedExe([string]$Staged) {
    $out = ''
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    # The pipe makes PowerShell wait for the (GUI subsystem) program and capture its output.
    try { $out = & $Staged --version 2>&1 | Out-String } catch { $out = '' }
    finally { $ErrorActionPreference = $previous }
    $text = "$out"
    if ($text.Trim() -ne "herdctrl $($script:Target)") {
        Remove-Quietly $Staged
        Stop-Installer "the new program does not start (expected ""herdctrl $($script:Target)""). Nothing was changed."
    }
}

function Write-Shim {
    $shim = Join-Path $script:Work 'herdctrl-update.cmd'
    $text = "@echo off`r`npowershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File ""%~dp0herdctrl-update.ps1"" %*`r`nexit /b %ERRORLEVEL%`r`n"
    [IO.File]::WriteAllText($shim, $text, (New-Object System.Text.ASCIIEncoding))
    Put-File $shim (Join-Path $script:InstallDir 'herdctrl-update.cmd')
}

function New-StartMenuLink {
    if (-not $script:Link) { return }
    $shell = $null
    try {
        [void](New-Item -ItemType Directory -Force -Path (Split-Path -Parent $script:Link))
        $shell = New-Object -ComObject WScript.Shell
        $lnk = $shell.CreateShortcut($script:Link)
        $lnk.TargetPath = $script:Exe
        $lnk.WorkingDirectory = $script:InstallDir
        $lnk.IconLocation = (Join-Path $script:InstallDir 'herdctrl.ico')
        $lnk.Description = 'HerdCtrl'
        $lnk.Save()
    } catch {
        Warn 'Could not create the Start menu shortcut.'
    } finally {
        if ($shell) { [void][Runtime.InteropServices.Marshal]::ReleaseComObject($shell) }
    }
}

# ---- autostart: only repointed, never created ----------------------------------------

function Update-Autostart {
    $value = Get-RegString $RunKey 'HerdCtrl'
    if (-not $value -or -not $value.EndsWith(' --tray')) { return }
    $prog = $value.Substring(0, $value.Length - ' --tray'.Length)
    if ($prog.Length -ge 2 -and $prog.StartsWith('"') -and $prog.EndsWith('"')) {
        $prog = $prog.Substring(1, $prog.Length - 2)
    } elseif ($prog -match '\s') {
        return
    }
    if (-not [string]::Equals((Split-Path -Leaf $prog), 'herdctrl.exe', [StringComparison]::OrdinalIgnoreCase)) { return }
    $wanted = '"' + $script:Exe + '" --tray'
    if ([string]::Equals($value, $wanted, [StringComparison]::OrdinalIgnoreCase)) { return }
    Set-RegValue $RunKey 'HerdCtrl' $wanted ([Microsoft.Win32.RegistryValueKind]::String)
    Say "Start at login now uses $($script:Exe)."
}

# ---- commands ------------------------------------------------------------------------

function Invoke-Check {
    if ($OptVersion) { $latest = $OptVersion } else { $latest = Get-LatestVersion }
    Read-Stamp
    if ($script:Installed -eq 'unknown') {
        Say "Installed: unknown (installed by hand or before $MinVersion) - Latest: $latest -> Run the installer to update."
        $script:ExitCode = 10
        return
    }
    if (Test-VersionGt $latest $script:Installed) {
        Say "Installed: $($script:Installed) - Latest: $latest -> Update available. Run: herdctrl-update"
        $script:ExitCode = 10
        return
    }
    Say "HerdCtrl $($script:Installed) is up to date"
}

function Test-Current {
    if ($script:Installed -eq 'unknown') { return $false }
    if ($OptVersion) { return ($script:Installed -eq $script:Target) }
    return (-not (Test-VersionGt $script:Target $script:Installed))
}

function Initialize-Work {
    if ($script:Work) { return }
    $tmp = $env:TEMP
    if (-not $tmp) { $tmp = [IO.Path]::GetTempPath() }
    $script:Work = Join-Path $tmp ('herdctrl-install-' + [guid]::NewGuid().ToString('N'))
    [void](New-Item -ItemType Directory -Force -Path $script:Work)
}

function Enter-InstallLock {
    $tmp = $env:TEMP
    if (-not $tmp) { $tmp = [IO.Path]::GetTempPath() }
    try {
        $script:LockStream = [IO.File]::Open((Join-Path $tmp 'herdctrl-install.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
    } catch [System.IO.IOException] {
        Stop-Installer 'Another HerdCtrl installer is running.'
    }
}

function Invoke-Install {
    Read-Stamp
    $preStamp = $script:Installed
    if (-not $OptArchive) {
        if ($OptVersion) { $script:Target = $OptVersion } else { $script:Target = Get-LatestVersion }
        if (Test-VersionGt $MinVersion $script:Target) {
            Stop-Installer "HerdCtrl $($script:Target) predates the installer; install $MinVersion or newer."
        }
        if (-not $Reinstall -and (Test-Current)) {
            Update-Autostart
            Say "HerdCtrl $($script:Installed) is already installed. Nothing to do."
            return
        }
    } elseif (-not (Test-Path -LiteralPath $OptArchive -PathType Leaf)) {
        Stop-Installer "archive not found: $OptArchive"
    }

    Initialize-Work
    if (-not $OptArchive) {
        Get-Asset 'SHA256SUMS'
        Test-Signature
        Say "Downloading HerdCtrl $($script:Target)..."
        $zip = "herdctrl-v$($script:Target)-windows-x86_64.zip"
        Get-Asset $zip
        Test-Asset $zip
        Expand-Package (Join-Path $script:Work $zip)
        if ($script:UnpackedVersion -ne $script:Target) {
            Stop-Installer "the archive contains HerdCtrl $($script:UnpackedVersion), expected $($script:Target). Nothing was installed."
        }
    } else {
        Expand-Package (Resolve-Path -LiteralPath $OptArchive).ProviderPath
        $script:Target = $script:UnpackedVersion
    }

    # Smoke test with the new program only; the installed one is never executed.
    $madeDir = -not (Test-Path -LiteralPath $script:InstallDir -PathType Container)
    [void](New-Item -ItemType Directory -Force -Path $script:InstallDir)
    Remove-OldExes
    $staged = Join-Path $script:InstallDir 'herdctrl.new.exe'
    try {
        Copy-Item -LiteralPath (Join-Path $script:Pkg 'herdctrl.exe') -Destination $staged -Force
    } catch {
        Remove-Quietly $staged
        Stop-Installer "could not write $staged."
    }
    try { Test-StagedExe $staged } catch {
        if ($madeDir) { try { Remove-Item -LiteralPath $script:InstallDir -Force -ErrorAction Stop } catch { } }
        throw
    }

    Find-Procs
    $editorOpen = $script:Editors.Count
    $hadTray = $script:Trays.Count
    $restart = $false
    $pathChanged = $false
    try {
        if ($hadTray -gt 0) {
            $script:TrayPending = $true
            Stop-Trays
            $restart = $true
        }
        Switch-Executable $staged
        Put-File (Join-Path $script:Pkg 'install.ps1') (Join-Path $script:InstallDir 'herdctrl-update.ps1')
        Write-Shim
        Put-File (Join-Path $script:Pkg 'herdctrl.ico') (Join-Path $script:InstallDir 'herdctrl.ico')
        Update-Autostart
        $pathChanged = Add-ToUserPath
        New-StartMenuLink
        $stamp = Join-Path $script:Work 'stamp'
        [IO.File]::WriteAllText($stamp, "$($script:Target)`n", (New-Object System.Text.ASCIIEncoding))
        Put-File $stamp (Join-Path $script:InstallDir 'installed-version')
        $script:TrayPending = $false
    } finally {
        if ($script:TrayPending) {
            $script:TrayPending = $false
            Warn 'The installation failed; restarting the tray.'
            Find-Procs
            if ($script:Trays.Count -eq 0 -and (Test-Path -LiteralPath $script:Exe -PathType Leaf)) { Start-Tray }
        }
    }

    if ($restart) {
        Start-Tray
    } elseif ($hadTray -eq 0) {
        Say 'Start HerdCtrl from the Start menu.'
    }
    if ($editorOpen -gt 0) {
        Say 'The HerdCtrl editor is open; it uses the new version after a restart.'
    }
    Say "HerdCtrl $($script:Target) is installed in $($script:InstallDir)."
    Say 'Update later with: herdctrl-update (check with: herdctrl-update -Check)'
    if ($pathChanged) { Say 'Open a new terminal to use herdctrl-update.' }
}

function Invoke-Uninstall {
    Find-Procs
    if ($script:Trays.Count -gt 0) { Stop-Trays }

    foreach ($name in 'herdctrl.exe', 'herdctrl.new.exe', 'herdctrl-update.ps1', 'herdctrl-update.cmd', 'herdctrl.ico', 'installed-version') {
        $path = Join-Path $script:InstallDir $name
        if (-not (Test-Path -LiteralPath $path)) { continue }
        try { Remove-Item -LiteralPath $path -Force -ErrorAction Stop } catch {
            # A running image cannot be deleted but can be renamed out of the way.
            if ($name -eq 'herdctrl.exe') {
                try { Move-Item -LiteralPath $path -Destination (Join-Path $script:InstallDir 'herdctrl.old.exe') -Force } catch { }
            }
        }
    }
    Remove-OldExes
    $left = @(Get-ChildItem -LiteralPath $script:InstallDir -Force -ErrorAction SilentlyContinue)
    if ($left.Count -eq 0) {
        Remove-Quietly $script:InstallDir
    } else {
        Warn "Left $($script:InstallDir): it still holds $($left.Count) file(s) in use or not from HerdCtrl."
    }
    if ($script:Link) { Remove-Quietly $script:Link }
    Remove-FromUserPath

    $run = Get-RegString $RunKey 'HerdCtrl'
    if ($run) {
        if ([string]::Equals($run, ('"' + $script:Exe + '" --tray'), [StringComparison]::OrdinalIgnoreCase)) {
            Remove-RegValue $RunKey 'HerdCtrl'
            Remove-RegValue $ApprovedKey 'HerdCtrl'
        } else {
            Say 'Left the Start at login entry alone: it starts another HerdCtrl.'
        }
    }

    if ($Purge) {
        $dir = Get-ConfigDir
        if ([IO.Path]::IsPathRooted($dir) -and (Test-Path -LiteralPath $dir)) { Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue }
        Say 'HerdCtrl was uninstalled, including its configuration.'
    } else {
        Say "HerdCtrl was uninstalled. Your layouts in $(Get-ConfigDir) were kept; remove them with -Purge."
    }
}

function Test-Arguments {
    if ($Rest -and $Rest.Count -gt 0) { Stop-Usage "unknown option: $($Rest[0])" }
    if ($HasVersion -and -not $OptVersion) { Stop-Usage '-Version needs a value' }
    if ($HasArchive -and -not $OptArchive) { Stop-Usage '-Archive needs a value' }
    if ($OptVersion.StartsWith('v')) { $script:OptVersion = $OptVersion.Substring(1) }
    if ($OptVersion -and $OptArchive) { Stop-Usage '-Version and -Archive cannot be combined' }
    if ($Check -and $OptArchive) { Stop-Usage '-Check and -Archive cannot be combined' }
    if ($Check -and $Reinstall) { Stop-Usage '-Check and -Reinstall cannot be combined' }
    if ($Check -and $Uninstall) { Stop-Usage '-Check and -Uninstall cannot be combined' }
    if ($Purge -and -not $Uninstall) { Stop-Usage '-Purge needs -Uninstall' }
    if ($Uninstall -and ($OptVersion -or $OptArchive -or $Reinstall)) { Stop-Usage '-Uninstall only accepts -Purge' }
    if ($OptVersion -and $OptVersion -notmatch $VersionRe) { Stop-Usage "-Version must look like X.Y.Z (got: $OptVersion)" }
}

function Invoke-Main {
    try {
        if ($Help) {
            Show-Usage
            return
        }
        Test-Arguments
        if (-not [Environment]::Is64BitOperatingSystem) { Stop-Installer 'HerdCtrl supports Windows x86_64 only.' }
        Set-Paths
        if ($Check) {
            Invoke-Check
            return
        }
        Enter-InstallLock
        if ($Uninstall) { Invoke-Uninstall } else { Invoke-Install }
    } catch {
        $ex = $_.Exception
        if ($ex.Data.Contains('HerdCtrlExit')) {
            if ($ex.Data.Contains('HerdCtrlUsage')) {
                Warn "HerdCtrl: $($ex.Message)"
                Warn 'Run with -Help for usage.'
            } else {
                Warn "HerdCtrl: $($ex.Message)"
            }
            $script:ExitCode = [int]$ex.Data['HerdCtrlExit']
        } else {
            Warn "HerdCtrl: unexpected error: $($ex.Message)"
            $script:ExitCode = 1
        }
    } finally {
        if ($script:LockStream) { $script:LockStream.Dispose() }
        if ($script:Work -and (Test-Path -LiteralPath $script:Work)) {
            Remove-Item -LiteralPath $script:Work -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

# Dot-sourcing (tests) only defines the functions.
if ($MyInvocation.InvocationName -eq '.') { return }

Invoke-Main
$ErrorActionPreference = $SavedErrorActionPreference
$ProgressPreference = $SavedProgressPreference
# "exit" would close the user's shell when the script runs through iex.
if ($PSCommandPath) {
    exit $script:ExitCode
} elseif ($script:ExitCode -ne 0) {
    $global:LASTEXITCODE = $script:ExitCode
}

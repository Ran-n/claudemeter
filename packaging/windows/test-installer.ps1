<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.888284
+ Revised: 	2026/12/10 14:56:25.016731
#>

# Installs, reinstalls (also over a running copy) and uninstalls the Windows installer silently,
# checking each step, and that uninstalling a running copy is refused until it quits.
#
#   powershell -File packaging\windows\test-installer.ps1 [-Installer <setup.exe>]
#
# Installs into a scratch folder under target\, refuses to run beside a real installation, and
# fails if the uninstaller leaves files, shortcuts or the installed-app record behind. Your own
# start-at-logon entry, if any, is put back afterwards. The running copy uses a scratch home.
param(
    [string]$Installer
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'common.ps1')

$version = Get-AppVersion
if (-not $Installer) { $Installer = Join-Path $RepoRoot "dist\claudemeter-$version-windows-x86_64-setup.exe" }
$Installer = (Resolve-Path $Installer).Path
$buildRoot = Join-Path $RepoRoot 'target'
$scratch = Join-Path $buildRoot 'installer-test'
$installDir = Join-Path $scratch 'claudemeter'
$exePath = Join-Path $installDir 'claudemeter.exe'
$uninstaller = Join-Path $installDir 'unins000.exe'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$shortcuts = Get-Shortcuts
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')

Add-Type -Namespace Win32 -Name Mutex -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr OpenMutexW(uint access, bool inherit, string name);
[DllImport("kernel32.dll")]
public static extern bool CloseHandle(System.IntPtr handle);
'@

function Assert-That([bool]$condition, [string]$message) {
    if (-not $condition) { throw "installer test failed: $message" }
}

function Remove-Scratch {
    $full = [IO.Path]::GetFullPath($scratch)
    $root = [IO.Path]::GetFullPath($buildRoot).TrimEnd('\') + '\'
    if (-not $full.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
        throw "refusing to delete ${full}: it is outside ${root}"
    }
    if (Test-Path $full) { Remove-Item -Recurse -Force -Confirm:$false $full }
}

function Invoke-Setup([string[]]$arguments) {
    $process = Start-Process -FilePath $Installer -ArgumentList $arguments -Wait -PassThru
    Assert-That ($process.ExitCode -eq 0) "setup exited with $($process.ExitCode)"
}

function Invoke-Uninstall {
    (Start-Process -FilePath $uninstaller -ArgumentList $silent -Wait -PassThru).ExitCode
}

function Get-ShortcutTarget([string]$path) {
    (New-Object -ComObject WScript.Shell).CreateShortcut($path).TargetPath
}

# Whether the app's running mark (the mutex the installer checks) exists.
function Test-RunningMark {
    # SYNCHRONIZE access is enough to see that it exists.
    $handle = [Win32.Mutex]::OpenMutexW(0x00100000, $false, 'claudemeter-running')
    if ($handle -eq [IntPtr]::Zero) { return $false }
    [Win32.Mutex]::CloseHandle($handle) | Out-Null
    $true
}

# Starts the installed program in the tray on a scratch home (its own settings; a set home leaves
# the logon entry alone), and waits until it marks itself running.
function Start-Installed {
    $previous = $env:CLAUDEMETER_HOME
    $env:CLAUDEMETER_HOME = Join-Path $scratch 'home'
    try { $process = Start-Process -FilePath $exePath -ArgumentList '--minimized' -PassThru }
    finally { $env:CLAUDEMETER_HOME = $previous }
    $deadline = (Get-Date).AddSeconds(20)
    while (-not (Test-RunningMark) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (Test-RunningMark) 'the installed program never marked itself running'
    $process
}

function Stop-Installed($process) {
    if ($process -and -not $process.HasExited) {
        $process.Kill()
        $process.WaitForExit(10000) | Out-Null
    }
}

function Test-Installed {
    Assert-That (Test-Path $exePath) "$exePath is missing"
    $record = Get-ItemProperty $UninstallKey
    Assert-That ($record.DisplayName -eq 'claudemeter') "the record is named '$($record.DisplayName)'"
    foreach ($shortcut in $shortcuts.Values) {
        Assert-That (Test-Path $shortcut) "$shortcut is missing"
        $target = Get-ShortcutTarget $shortcut
        Assert-That ($target -ieq $exePath) "$shortcut points at $target"
    }
    $printed = (& $exePath --version | Out-String).Trim()
    Assert-That ($printed -eq "claudemeter $($record.DisplayVersion)") "--version printed '$printed', the record says $($record.DisplayVersion)"
    Assert-That ($record.DisplayVersion -eq $version) "the record says $($record.DisplayVersion), the manifest $version"
    # The program's own details, as Explorer shows them.
    $details = (Get-Item $exePath).VersionInfo
    Assert-That ($details.ProductVersion -eq $version) "the program's details say $($details.ProductVersion), the manifest $version"
    Assert-That ($details.CompanyName -eq 'Breren') "the program's details name '$($details.CompanyName)' as the company"
}

# A real installation would be overwritten and then removed: never test beside one.
Assert-That (-not (Test-Path $UninstallKey)) 'claudemeter is installed on this account; uninstall it first'
foreach ($shortcut in $shortcuts.Values) {
    Assert-That (-not (Test-Path $shortcut)) "$shortcut already exists; remove it first"
}
Assert-That (-not (Test-RunningMark)) 'claudemeter is running on this account; quit it first'

Remove-Scratch
New-Item -ItemType Directory -Force $scratch | Out-Null
$common = $silent + @("/DIR=`"$installDir`"", '/TASKS=desktopicon')
# Your own start-at-logon entry: the uninstall below removes the value, so it is put back after.
$savedRun = (Get-ItemProperty $runKey).'claudemeter'
$running = $null
try {
    Invoke-Setup ($common + "/LOG=`"$scratch\install.log`"")
    Test-Installed
    Write-Output 'install: ok'

    Invoke-Setup ($common + "/LOG=`"$scratch\reinstall.log`"")
    Test-Installed
    Write-Output 'reinstall: ok'

    # Setup closes a running copy itself (CloseApplications=force) and replaces its program.
    $running = Start-Installed
    Invoke-Setup ($common + "/LOG=`"$scratch\over-running.log`"")
    Assert-That ($running.WaitForExit(10000)) 'setup left the running copy running'
    Test-Installed
    Write-Output 'reinstall over a running copy: ok'

    # Uninstall refuses while the program runs, and leaves everything in place.
    $running = Start-Installed
    Assert-That ((Invoke-Uninstall) -ne 0) 'the uninstaller went ahead while the program was running'
    Test-Installed
    Stop-Installed $running
    Write-Output 'uninstall refused while running: ok'

    # What an interrupted update can leave beside the program goes with the uninstall too.
    foreach ($suffix in '.old', '.new', '.probe') { Set-Content -Path "$exePath$suffix" -Value 'left by an update' }
    # The entry the app writes when start at logon is switched on, for this installed copy.
    Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value "`"$installDir\claudemeter.exe`" --minimized"
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The uninstaller finishes by deleting itself from a copy that runs on after it exits.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    Assert-That (-not (Test-Path $UninstallKey)) 'the installed-app record was left'
    $left = (Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'claudemeter'
    Assert-That (-not $left) 'the start-at-logon entry was left'
    foreach ($shortcut in $shortcuts.Values) { Assert-That (-not (Test-Path $shortcut)) "$shortcut was left" }
    Write-Output 'uninstall: ok'

    # A portable copy's entry has the same name: uninstalling the installed copy leaves it.
    Invoke-Setup ($common + "/LOG=`"$scratch\portable-entry.log`"")
    Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value '"D:\elsewhere\claudemeter.exe" --minimized'
    $code = Invoke-Uninstall
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The work is done by a copy that runs on after it exits: wait for it before looking.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    $kept = (Get-ItemProperty $runKey).'claudemeter'
    Assert-That ($kept -eq '"D:\elsewhere\claudemeter.exe" --minimized') "a portable copy's start-at-logon entry was changed: $kept"
    Remove-ItemProperty -Path $runKey -Name 'claudemeter'
    Write-Output 'uninstall leaves a portable copy''s logon entry: ok'
}
finally {
    Stop-Installed $running
    # A failure part-way leaves a real record and shortcuts: take them away again.
    if (Test-Path $uninstaller) {
        Invoke-Uninstall | Out-Null
        Start-Sleep -Seconds 2
    }
    # Your entry as it was: put back, or, if you had none, the test's own taken away.
    if ($null -ne $savedRun) { Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value $savedRun }
    elseif ((Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'claudemeter') {
        Remove-ItemProperty -Path $runKey -Name 'claudemeter'
    }
    Remove-Scratch
}
Write-Output "installer test passed: $Installer"

<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.888284
+ Revised: 	2026/12/09 17:10:31.888284
#>

# Installs, reinstalls and uninstalls the Windows installer silently, checking each step.
#
#   powershell -File packaging\windows\test-installer.ps1 [-Installer <setup.exe>]
#
# Installs into a scratch folder under target\, refuses to run beside a real installation, and
# fails if the uninstaller leaves files, shortcuts or the installed-app record behind.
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
$shortcuts = Get-Shortcuts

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

function Get-ShortcutTarget([string]$path) {
    (New-Object -ComObject WScript.Shell).CreateShortcut($path).TargetPath
}

function Test-Installed {
    $exe = Join-Path $installDir 'claudemeter.exe'
    Assert-That (Test-Path $exe) "$exe is missing"
    $record = Get-ItemProperty $UninstallKey
    Assert-That ($record.DisplayName -eq 'claudemeter') "the record is named '$($record.DisplayName)'"
    foreach ($shortcut in $shortcuts.Values) {
        Assert-That (Test-Path $shortcut) "$shortcut is missing"
        $target = Get-ShortcutTarget $shortcut
        Assert-That ($target -ieq $exe) "$shortcut points at $target"
    }
    $printed = (& $exe --version | Out-String).Trim()
    Assert-That ($printed -eq "claudemeter $($record.DisplayVersion)") "--version printed '$printed', the record says $($record.DisplayVersion)"
    Assert-That ($record.DisplayVersion -eq $version) "the record says $($record.DisplayVersion), the manifest $version"
}

# A real installation would be overwritten and then removed: never test beside one.
Assert-That (-not (Test-Path $UninstallKey)) 'claudemeter is installed on this account; uninstall it first'
foreach ($shortcut in $shortcuts.Values) {
    Assert-That (-not (Test-Path $shortcut)) "$shortcut already exists; remove it first"
}

Remove-Scratch
New-Item -ItemType Directory -Force $scratch | Out-Null
$common = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/DIR=`"$installDir`"", '/TASKS=desktopicon')
try {
    Invoke-Setup ($common + "/LOG=`"$scratch\install.log`"")
    Test-Installed
    Write-Output 'install: ok'

    Invoke-Setup ($common + "/LOG=`"$scratch\reinstall.log`"")
    Test-Installed
    Write-Output 'reinstall: ok'

    # The entry the app writes when start at logon is switched on.
    $runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
    Set-ItemProperty -Path $runKey -Name 'claudemeter' -Value 'installer test'
    $uninstaller = Join-Path $installDir 'unins000.exe'
    $process = Start-Process -FilePath $uninstaller -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
    Assert-That ($process.ExitCode -eq 0) "the uninstaller exited with $($process.ExitCode)"
    # The uninstaller finishes by deleting itself from a copy that runs on after it exits.
    $deadline = (Get-Date).AddSeconds(20)
    while ((Test-Path $installDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    Assert-That (-not (Test-Path $installDir)) "files were left in $installDir"
    Assert-That (-not (Test-Path $UninstallKey)) 'the installed-app record was left'
    $left = (Get-ItemProperty $runKey).PSObject.Properties.Name -contains 'claudemeter'
    Assert-That (-not $left) 'the start-at-logon entry was left'
    foreach ($shortcut in $shortcuts.Values) { Assert-That (-not (Test-Path $shortcut)) "$shortcut was left" }
    Write-Output 'uninstall: ok'
}
finally {
    # A failure part-way leaves a real record and shortcuts: take them away again.
    $leftover = Join-Path $installDir 'unins000.exe'
    if (Test-Path $leftover) {
        Start-Process -FilePath $leftover -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait | Out-Null
        Start-Sleep -Seconds 2
    }
    Remove-Scratch
}
Write-Output "installer test passed: $Installer"

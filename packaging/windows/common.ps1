<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.836861
+ Revised: 	2026/12/09 17:10:31.836861
#>

# Shared by build-installer.ps1 and test-installer.ps1.

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
# Must equal AppId in claudemeter.iss and APP_ID in crates/model/update/src/registration.rs.
$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{EFEE1958-81B0-4EFF-A902-A4AD91C02B5E}_is1'

function Get-AppVersion {
    $manifest = Get-Content (Join-Path $RepoRoot 'Cargo.toml') -Raw
    $section = [regex]::Match($manifest, '(?ms)^\[workspace\.package\](.*?)^\[').Groups[1].Value
    $match = [regex]::Match($section, '(?m)^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) { throw 'no version under [workspace.package] in Cargo.toml' }
    $match.Groups[1].Value
}

function Find-InnoCompiler {
    $command = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
        (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
        (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path $candidate)) { return $candidate }
    }
    throw 'Inno Setup 6 was not found. Install it with: winget install JRSoftware.InnoSetup (or choco install innosetup)'
}

function Get-Shortcuts {
    @{
        StartMenu = Join-Path ([Environment]::GetFolderPath('Programs')) 'claudemeter.lnk'
        Desktop   = Join-Path ([Environment]::GetFolderPath('Desktop')) 'claudemeter.lnk'
    }
}

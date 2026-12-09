; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/09 17:10:31.784538
;+ Revised: 	2026/12/09 17:10:31.784538
; ------------------------------------------------------------------------------

; claudemeter installer: per user, no elevation, into %LOCALAPPDATA%\Programs\claudemeter, so the
; in-app updater can replace the program. Built by build-installer.ps1, which passes
; /DAppVersion, /DSourceExe and /DOutputDir.

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\claudemeter.exe
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
; Never change: a newer installer upgrades in place, and the app updates this record
; (crates/model/update/src/registration.rs checks the two agree).
AppId={{EFEE1958-81B0-4EFF-A902-A4AD91C02B5E}
AppName=claudemeter
AppVersion={#AppVersion}
; The plain name: "claudemeter version X" would go stale after an in-app update.
AppVerName=claudemeter
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/claudemeter
AppSupportURL=https://github.com/Ran-n/claudemeter/issues
AppUpdatesURL=https://github.com/Ran-n/claudemeter/releases
DefaultDirName={localappdata}\Programs\claudemeter
DefaultGroupName=claudemeter
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename=claudemeter-{#AppVersion}-windows-x86_64-setup
SetupIconFile=..\..\assets\icon\claudemeter.ico
UninstallDisplayIcon={app}\claudemeter.exe
UninstallDisplayName=claudemeter
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#AppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The same binary as the portable download, under the plain name.
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "claudemeter.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\claudemeter"; Filename: "{app}\claudemeter.exe"
Name: "{autodesktop}\claudemeter"; Filename: "{app}\claudemeter.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\claudemeter.exe"; Description: "{cm:LaunchProgram,claudemeter}"; Flags: nowait postinstall skipifsilent

[Registry]
; The app's own start-at-logon entry, when it was switched on: nothing is written at install.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "claudemeter"; ValueType: none; Flags: dontcreatekey uninsdeletevalue

; Uninstalling removes only what was installed, and the start-at-logon entry: settings and logs stay in the user's data folder.

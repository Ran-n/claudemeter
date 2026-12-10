; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/09 17:10:31.784538
;+ Revised: 	2026/12/10 14:16:18.571233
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
; Windows' file version takes only numbers: X.Y.Z without a pre-release suffix.
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif
; Must equal RUNNING_MUTEX in crates/platform/desktop/src/running_mark.rs.
#define RunningMutex "claudemeter-running"
; Must equal RUN_KEY in crates/platform/desktop/src/autostart/windows.rs.
#define RunKey "Software\Microsoft\Windows\CurrentVersion\Run"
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
; Setup closes a running copy itself (Restart Manager, forced: the tray app has no window to ask).
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#NumericVersion}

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

[UninstallDelete]
; What an update leaves beside the program (crates/platform/desktop/src/swap.rs): the old program
; set aside until the next restart, and a staged copy or write test from an interrupted update.
Type: files; Name: "{app}\claudemeter.exe.old"
Type: files; Name: "{app}\claudemeter.exe.new"
Type: files; Name: "{app}\claudemeter.exe.probe"

; Uninstalling removes only what was installed, and this copy's start-at-logon entry (see [Code]):
; settings and logs stay in the user's data folder.

[CustomMessages]
english.StillRunning=claudemeter is running. Quit it from its tray icon (Quit), then click OK to go on, or Cancel to stop.
spanish.StillRunning=claudemeter está en marcha. Ciérralo desde su icono de la bandeja (Salir) y pulsa Aceptar para seguir, o Cancelar para parar.

[Code]
// Uninstall can't remove a running program, and Restart Manager only helps Setup: ask the user
// to quit first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
begin
  Result := True;
  while CheckForMutexes('{#RunningMutex}') do
  begin
    if SuppressibleMsgBox(CustomMessage('StillRunning'), mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
  end;
end;

// The app's start-at-logon entry shares its name with a portable copy's: it is removed only when
// it starts this installed program.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command: String;
begin
  if CurUninstallStep <> usUninstall then
    Exit;
  if RegQueryStringValue(HKEY_CURRENT_USER, '{#RunKey}', 'claudemeter', Command)
    and (Pos(Lowercase(ExpandConstant('{app}\claudemeter.exe')), Lowercase(Command)) > 0) then
  begin
    if not RegDeleteValue(HKEY_CURRENT_USER, '{#RunKey}', 'claudemeter') then
      Log('The start-at-logon entry could not be removed.');
  end;
end;

; Inno Setup script for Akari Tune.
; Build: iscc /DAppVersion=0.1.0 packaging\windows\akari-tune.iss
; Output: dist\AkariTuneSetup.exe

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{5BBFD52A-8E94-4165-9B7C-F2C24C0D31A1}
AppName=Akari Tune
AppVersion={#AppVersion}
AppVerName=Akari Tune {#AppVersion}
AppPublisher=Akari
AppPublisherURL=https://github.com/isleap9/akari-tune
AppSupportURL=https://github.com/isleap9/akari-tune/issues
AppUpdatesURL=https://github.com/isleap9/akari-tune/releases
; Per-user install: no admin rights or UAC prompt needed.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\Akari Tune
DefaultGroupName=Akari Tune
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\AkariTune.exe
UninstallDisplayName=Akari Tune
SetupIconFile=..\..\assets\AkariLogo.ico
OutputDir=..\..\dist
OutputBaseFilename=AkariTuneSetup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\release\akari-tune.exe"; DestDir: "{app}"; DestName: "AkariTune.exe"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Akari Tune"; Filename: "{app}\AkariTune.exe"
Name: "{autodesktop}\Akari Tune"; Filename: "{app}\AkariTune.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\AkariTune.exe"; Description: "{cm:LaunchProgram,Akari Tune}"; Flags: nowait postinstall skipifsilent

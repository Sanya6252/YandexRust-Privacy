#define AppName "YandexRust Privacy — Servo Test"
#define AppVersion "0.1.0-test"
#define AppExeName "servo-engine-probe.exe"
#ifndef RepoRoot
  #define RepoRoot "."
#endif

[Setup]
AppId={{A48DB8B8-F799-4BCE-933A-0C4D91C32C81}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=YandexRust Privacy contributors
DefaultDirName={autopf}\YandexRust Privacy Servo Test
DefaultGroupName=YandexRust Privacy Servo Test
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
OutputDir={#RepoRoot}\servo-experiment\output
OutputBaseFilename=YandexRust-Privacy-Servo-Test-Setup-x64
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "Создать ярлык на рабочем столе"; GroupDescription: "Дополнительные параметры:"; Flags: unchecked

[Files]
Source: "{#RepoRoot}\servo-experiment\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoRoot}\servo-experiment\vc_redist.x64.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall

[Icons]
Name: "{autoprograms}\YandexRust Privacy (Servo Test)"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\YandexRust Privacy (Servo Test)"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{tmp}\vc_redist.x64.exe"; Parameters: "/install /quiet /norestart"; StatusMsg: "Установка Microsoft Visual C++ Runtime..."; Flags: waituntilterminated; Check: not IsVCRedistInstalled
Filename: "{app}\{#AppExeName}"; Description: "Запустить тестовую сборку"; Flags: nowait postinstall skipifsilent

[Code]
function IsVCRedistInstalled: Boolean;
var
  Installed: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64,
    'SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64',
    'Installed', Installed) and (Installed = 1);
end;

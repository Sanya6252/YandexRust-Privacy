#define AppName "YandexRust Privacy — ServoShell Test"
#define AppVersion "0.1.0-test"
#define AppExeName "YandexRust-Privacy.exe"
#ifndef RepoRoot
  #define RepoRoot "."
#endif

[Setup]
AppId={{8FBD7739-E1A8-41DC-A2D7-3B65DB3248E1}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=YandexRust Privacy contributors
DefaultDirName={autopf}\YandexRust Privacy ServoShell Test
DefaultGroupName=YandexRust Privacy
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
OutputDir={#RepoRoot}\servoshell-experiment\output
OutputBaseFilename=YandexRust-Privacy-ServoShell-Test-Setup-x64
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
Source: "{#RepoRoot}\servoshell-experiment\output\YandexRust-Privacy.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoRoot}\servoshell-experiment\output\vc_redist.x64.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall

[Icons]
Name: "{autoprograms}\YandexRust Privacy"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\YandexRust Privacy"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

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

; Low-memory WebView2 test installer
#define AppName "YandexRust Privacy — WebView2 Test"
#define AppVersion "0.5.0-test"
#define AppExeName "YandexRust-Privacy.exe"

[Setup]
AppId={{6C8A41F1-05D9-4B67-ABEA-184A1B8D9301}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=YandexRust Privacy Project
DefaultDirName={localappdata}\Programs\YandexRust Privacy WebView2 Test
DefaultGroupName=YandexRust Privacy
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
OutputDir=.
OutputBaseFilename=YandexRust-Privacy-WebView2-Test-Setup-x64
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
DisableProgramGroupPage=yes
SetupLogging=yes

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "Создать ярлык на рабочем столе"; GroupDescription: "Дополнительные задачи:"; Flags: unchecked

[Files]
Source: "..\target\release\yandexrust-privacy.exe"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\YandexRust Privacy WebView2 Test"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\YandexRust Privacy WebView2 Test"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Запустить тестовую сборку"; Flags: nowait postinstall skipifsilent

; Inno Setup installer for YandexRust Privacy
[Setup]
AppId={{B1A4D9C2-6F31-4A8B-9D52-1E7A6C3F9021}
AppName=YandexRust Privacy
AppVersion=0.1.0
AppPublisher=YandexRust Privacy Project
DefaultDirName={autopf}\YandexRust Privacy
DefaultGroupName=YandexRust Privacy
DisableProgramGroupPage=yes
OutputDir=installer
OutputBaseFilename=YandexRust-Privacy-Setup-x64
Compression=lzma
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
UninstallDisplayIcon={app}\YandexRust-Privacy.exe

[Files]
Source: "target\release\yandexrust-privacy.exe"; DestDir: "{app}"; DestName: "YandexRust-Privacy.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\YandexRust Privacy"; Filename: "{app}\YandexRust-Privacy.exe"
Name: "{autodesktop}\YandexRust Privacy"; Filename: "{app}\YandexRust-Privacy.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Создать ярлык на рабочем столе"; GroupDescription: "Дополнительные задачи:"; Flags: checkedonce

[Run]
Filename: "{app}\YandexRust-Privacy.exe"; Description: "Запустить YandexRust Privacy"; Flags: postinstall nowait skipifsilent

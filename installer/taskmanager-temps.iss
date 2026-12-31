; Gerenciador de Tarefas com Temperaturas - instalador Inno Setup
; Gerar: iscc.exe /DMyAppVersion=<versao> installer\taskmanager-temps.iss
; O executavel publicado deve estar em installer\app\taskmanager-temps.exe

#ifndef MyAppVersion
#define MyAppVersion "0.10.0"
#endif
#ifndef MyOutputBaseFilename
#define MyOutputBaseFilename "taskmanager-temps-setup"
#endif
#ifndef MyAppExeSource
#define MyAppExeSource "app\taskmanager-temps.exe"
#endif

[Setup]
AppId={{7C4E2A91-5B3D-4E8F-A6C2-1D9B0E3F5A72}
AppName=Gerenciador de Tarefas com Temperaturas
AppVersion={#MyAppVersion}
AppPublisher=Markus
AppPublisherURL=https://github.com/markus-aiassistant-gustassou/taskmanager-temps
AppSupportURL=https://github.com/markus-aiassistant-gustassou/taskmanager-temps/issues
AppUpdatesURL=https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases
DefaultDirName={autopf}\Gerenciador de Temperaturas
DisableProgramGroupPage=yes
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=dist
OutputBaseFilename={#MyOutputBaseFilename}
Compression=lzma2
SolidCompression=yes
SetupIconFile=..\gt-app\assets\icone.ico
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\taskmanager-temps.exe
Uninstallable=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na Área de Trabalho"; GroupDescription: "Atalhos:"; Flags: checkedonce

[Files]
Source: "{#MyAppExeSource}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\licenses\MPL-2.0.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\licenses\GPL-2.0.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\licenses\PawnIO-NOTICE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Gerenciador de Tarefas com Temperaturas"; Filename: "{app}\taskmanager-temps.exe"
Name: "{autodesktop}\Gerenciador de Tarefas com Temperaturas"; Filename: "{app}\taskmanager-temps.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\taskmanager-temps.exe"; Description: "Abrir o Gerenciador de Tarefas com Temperaturas"; Flags: nowait postinstall

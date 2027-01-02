; Gerenciador de Tarefas com Temperaturas - instalador Inno Setup
; Gerar: iscc.exe /DMyAppVersion=<versao> installer\taskmanager-temps.iss
; O executavel publicado deve estar em installer\app\taskmanager-temps.exe

#ifndef MyAppVersion
#define MyAppVersion "0.21.2"
#endif
#ifndef MyOutputBaseFilename
#define MyOutputBaseFilename "taskmanager-temps-setup"
#endif
#ifndef MyAppExeSource
#define MyAppExeSource "app\taskmanager-temps.exe"
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "chinesesimplified"; MessagesFile: "idiomas\ChineseSimplified.isl"

[CustomMessages]
english.AppName=Task Manager with Temperatures
brazilianportuguese.AppName=Gerenciador de Tarefas com Temperaturas
spanish.AppName=Administrador de tareas con temperaturas
chinesesimplified.AppName=任务管理器与温度
english.AppShortcut=Task Manager with Temperatures
brazilianportuguese.AppShortcut=Gerenciador de Tarefas com Temperaturas
spanish.AppShortcut=Administrador de tareas con temperaturas
chinesesimplified.AppShortcut=任务管理器与温度
english.DesktopIcon=Create a desktop shortcut
brazilianportuguese.DesktopIcon=Criar atalho na Área de Trabalho
spanish.DesktopIcon=Crear un acceso directo en el escritorio
chinesesimplified.DesktopIcon=创建桌面快捷方式
english.ShortcutsGroup=Shortcuts:
brazilianportuguese.ShortcutsGroup=Atalhos:
spanish.ShortcutsGroup=Accesos directos:
chinesesimplified.ShortcutsGroup=快捷方式：
english.LaunchApp=Open Task Manager with Temperatures
brazilianportuguese.LaunchApp=Abrir o Gerenciador de Tarefas com Temperaturas
spanish.LaunchApp=Abrir el Administrador de tareas con temperaturas
chinesesimplified.LaunchApp=打开任务管理器与温度

[Setup]
AppId={{7C4E2A91-5B3D-4E8F-A6C2-1D9B0E3F5A72}
AppName={cm:AppName}
AppVersion={#MyAppVersion}
AppPublisher=Markus
AppPublisherURL=https://github.com/markus-aiassistant-gustassou/taskmanager-temps
AppSupportURL=https://github.com/markus-aiassistant-gustassou/taskmanager-temps/issues
AppUpdatesURL=https://github.com/markus-aiassistant-gustassou/taskmanager-temps/releases
DefaultDirName={autopf}\Gerenciador de Temperaturas
DisableProgramGroupPage=yes
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
ShowLanguageDialog=yes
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
Name: "desktopicon"; Description: "{cm:DesktopIcon}"; GroupDescription: "{cm:ShortcutsGroup}"; Flags: checkedonce

[Files]
Source: "{#MyAppExeSource}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\licenses\MPL-2.0.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\licenses\GPL-2.0.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\licenses\LGPL-2.1.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\licenses\PawnIO-NOTICE.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{cm:AppShortcut}"; Filename: "{app}\taskmanager-temps.exe"
Name: "{autodesktop}\{cm:AppShortcut}"; Filename: "{app}\taskmanager-temps.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\taskmanager-temps.exe"; Description: "{cm:LaunchApp}"; Flags: nowait postinstall

[UninstallRun]
Filename: "{app}\taskmanager-temps.exe"; Parameters: "--limpar-integracao"; Flags: runhidden waituntilterminated; RunOnceId: "RemoverIntegracao"

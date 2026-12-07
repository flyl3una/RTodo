; RTodo native Windows installer (Inno Setup 6.3+)
;
; 构建前先编译：
;   cargo build --release -p rtodo-app --target x86_64-pc-windows-msvc
; 然后：
;   ISCC.exe /DAppVersion=0.2.0 /DAppArch=x86_64 ^
;     /DSourceExe=target\x86_64-pc-windows-msvc\release\rtodo.exe ^
;     /DOutputDir=dist /DOutputBaseFilename=RTodo-0.2.0-windows-x86_64-setup ^
;     packaging\windows\rtodo.iss
;
; 完整流程请使用 scripts\package-windows.ps1。

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppArch
  #define AppArch "x86_64"
#endif
#ifndef SourceExe
  #define SourceExe "..\..\target\release\rtodo.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif
#ifndef OutputBaseFilename
  #define OutputBaseFilename "RTodo-Setup"
#endif

[Setup]
AppId=com.rtodo.app
AppName=RTodo
AppVersion={#AppVersion}
AppVerName=RTodo {#AppVersion}
AppPublisher=RTodo Team
AppPublisherURL=https://github.com/rtodo
AppSupportURL=https://github.com/rtodo
AppUpdatesURL=https://github.com/rtodo
DefaultDirName={localappdata}\Programs\RTodo
DefaultGroupName=RTodo
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
CloseApplications=yes
RestartApplications=no
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
Compression=lzma2
SolidCompression=yes
SetupIconFile=..\..\assets\icons\icon.ico
UninstallDisplayIcon={app}\rtodo.exe
WizardStyle=modern
#if AppArch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "zhcn"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; DestName: "PACKAGING.md"; Flags: ignoreversion

[Icons]
Name: "{group}\RTodo"; Filename: "{app}\rtodo.exe"
Name: "{group}\{cm:UninstallProgram,RTodo}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\RTodo"; Filename: "{app}\rtodo.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\rtodo.exe"; Description: "{cm:LaunchProgram,RTodo}"; Flags: nowait postinstall skipifsilent

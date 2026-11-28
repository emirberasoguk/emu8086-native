[Setup]
AppName=emu8086
AppVersion=4.8.0
AppPublisher=Emir Bera Soguk
DefaultDirName={autopf}\emu8086
DefaultGroupName=emu8086
OutputBaseFilename=emu8086-4.8.0-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional icons:"

[Files]
Source: "..\..\target\release\emu8086.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\release\emu8086-lsp.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\emu8086"; Filename: "{app}\emu8086.exe"
Name: "{autodesktop}\emu8086"; Filename: "{app}\emu8086.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\emu8086.exe"; Description: "Launch emu8086"; Flags: nowait postinstall skipifsilent

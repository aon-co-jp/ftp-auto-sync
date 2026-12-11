; Inno Setup 6 — Rust 版(コマンド版)のインストーラー。管理者権限なしで入る(ユーザー単位)。
; 事前に `cd rust && cargo build --release` を実行すること。
#define MyAppName "Ftp-Auto-Sync (Rust CLI)"
#define MyAppVersion "0.1.0"
#define MyAppExeName "ftp-auto-sync.exe"

[Setup]
AppId={{3C1A7E52-5B0D-4C86-9E21-7D4F6A8B1C93}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher=ftp-auto-sync contributors
DefaultDirName={autopf}\FTPAutoSyncCli
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\release
OutputBaseFilename=Ftp-Auto-Sync-Cli_Setup_{#MyAppVersion}
Compression=lzma2/max
SolidCompression=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "..\rust\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\config.example.json"; DestDir: "{app}"; Flags: ignoreversion

[UninstallDelete]
Type: dirifempty; Name: "{app}"

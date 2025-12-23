[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=d9911
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
PrivilegesRequired=lowest
ArchitecturesAllowed={#AppArch}
#if AppArch != "x86compatible"
ArchitecturesInstallIn64BitMode={#AppArch}
#endif
AppMutex=Local\{#AppId}
CloseApplications=no
RestartApplications=no
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile={#IconFile}
UninstallDisplayIcon={app}\{#ExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=auto
DisableProgramGroupPage=yes
[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"; LicenseFile: "{#TermsDir}\en.txt"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"; LicenseFile: "{#TermsDir}\es.txt"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"; LicenseFile: "{#TermsDir}\pt.txt"
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"; LicenseFile: "{#TermsDir}\pt.txt"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"; LicenseFile: "{#TermsDir}\de.txt"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"; LicenseFile: "{#TermsDir}\fr.txt"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"; LicenseFile: "{#TermsDir}\ja.txt"
Name: "uk"; MessagesFile: "compiler:Languages\Ukrainian.isl"; LicenseFile: "{#TermsDir}\uk.txt"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"; LicenseFile: "{#TermsDir}\ru.txt"
; Older versions of Inno Setup lack these two; such users see English.
#if FileExists(AddBackslash(CompilerPath) + "Languages\Korean.isl")
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"; LicenseFile: "{#TermsDir}\ko.txt"
#endif
#if FileExists(AddBackslash(CompilerPath) + "Languages\ChineseSimplified.isl")
Name: "zh"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"; LicenseFile: "{#TermsDir}\zh.txt"
#endif

[Files]
; The terms are accepted on the installer page, so the application does not ask again.
; A silent installation shows no page, so then the application asks if the terms are new.
Source: "{#TermsDir}\version.txt"; DestDir: "{localappdata}\{#AppName}"; DestName: "accepted-terms"; Flags: ignoreversion; Check: not WizardSilent
Source: "{#BundleDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#ExeName}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#ExeName}"; Tasks: desktopicon
[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
[Run]
Filename: "{app}\{#ExeName}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent
; The application updates itself with /SILENT /UPDATE=yes and is opened again.
Filename: "{app}\{#ExeName}"; Flags: nowait; Check: IsUpdate
[Code]
function IsUpdate: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|no}') = 'yes';
end;

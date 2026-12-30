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
; A person sees every step: language, greeting, what will be installed, terms, folder, result.
ShowLanguageDialog=yes
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
WizardImageFile={#PictureDir}\wizard.bmp,{#PictureDir}\wizard-2x.bmp
WizardSmallImageFile={#PictureDir}\wizard-small.bmp,{#PictureDir}\wizard-small-2x.bmp
[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"; LicenseFile: "{#TermsDir}\en.txt"; InfoBeforeFile: "{#NoticeDir}\en-before.txt"; InfoAfterFile: "{#NoticeDir}\en-after.txt"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"; LicenseFile: "{#TermsDir}\es.txt"; InfoBeforeFile: "{#NoticeDir}\es-before.txt"; InfoAfterFile: "{#NoticeDir}\es-after.txt"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"; LicenseFile: "{#TermsDir}\pt.txt"; InfoBeforeFile: "{#NoticeDir}\pt-before.txt"; InfoAfterFile: "{#NoticeDir}\pt-after.txt"
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"; LicenseFile: "{#TermsDir}\pt.txt"; InfoBeforeFile: "{#NoticeDir}\pt-before.txt"; InfoAfterFile: "{#NoticeDir}\pt-after.txt"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"; LicenseFile: "{#TermsDir}\de.txt"; InfoBeforeFile: "{#NoticeDir}\de-before.txt"; InfoAfterFile: "{#NoticeDir}\de-after.txt"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"; LicenseFile: "{#TermsDir}\fr.txt"; InfoBeforeFile: "{#NoticeDir}\fr-before.txt"; InfoAfterFile: "{#NoticeDir}\fr-after.txt"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"; LicenseFile: "{#TermsDir}\ja.txt"; InfoBeforeFile: "{#NoticeDir}\ja-before.txt"; InfoAfterFile: "{#NoticeDir}\ja-after.txt"
Name: "uk"; MessagesFile: "compiler:Languages\Ukrainian.isl"; LicenseFile: "{#TermsDir}\uk.txt"; InfoBeforeFile: "{#NoticeDir}\uk-before.txt"; InfoAfterFile: "{#NoticeDir}\uk-after.txt"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"; LicenseFile: "{#TermsDir}\ru.txt"; InfoBeforeFile: "{#NoticeDir}\ru-before.txt"; InfoAfterFile: "{#NoticeDir}\ru-after.txt"
; Older versions of Inno Setup lack these two; such users see English.
#if FileExists(AddBackslash(CompilerPath) + "Languages\Korean.isl")
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"; LicenseFile: "{#TermsDir}\ko.txt"; InfoBeforeFile: "{#NoticeDir}\ko-before.txt"; InfoAfterFile: "{#NoticeDir}\ko-after.txt"
#endif
#if FileExists(AddBackslash(CompilerPath) + "Languages\ChineseSimplified.isl")
Name: "zh"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"; LicenseFile: "{#TermsDir}\zh.txt"; InfoBeforeFile: "{#NoticeDir}\zh-before.txt"; InfoAfterFile: "{#NoticeDir}\zh-after.txt"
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

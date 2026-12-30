Unicode true
!include "release-version.nsh"
RequestExecutionLevel user
SetCompressor zlib
Name "AtlasPlay"
OutFile "AtlasPlay-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\AtlasPlay"
BrandingText "AtlasPlay   /   ${ATLAS_VERSION}   /   Windows x64"
VIProductVersion "${ATLAS_VERSION}"
VIAddVersionKey "ProductName" "AtlasPlay"
VIAddVersionKey "FileDescription" "AtlasPlay setup for ETS2 and ATS"
VIAddVersionKey "FileVersion" "${ATLAS_VERSION}"
VIAddVersionKey "ProductVersion" "${ATLAS_VERSION}"
VIAddVersionKey "LegalCopyright" "WestPlay contributors and AtlasPlay modifications, GPL-3.0-or-later"
!include "MUI2.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"
Var AtlasParent

!include "source/AtlasPlay/app/installer/hooks.nsh"
!define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\AtlasPlay"
!define MUI_ICON "source/AtlasPlay/app/icons/icon.ico"
!define MUI_UNICON "source/AtlasPlay/app/icons/icon.ico"
!define MUI_ABORTWARNING
!define MUI_BGCOLOR "0D192B"
!define MUI_TEXTCOLOR "F5F8FC"
!define MUI_WELCOMEFINISHPAGE_BITMAP "source/AtlasPlay/app/installer/atlas-side.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH "FitControl"
!define MUI_INSTFILESPAGE_COLORS "FFD29F 0D192B"
!define MUI_WELCOMEPAGE_TITLE "Install AtlasPlay"
!define MUI_WELCOMEPAGE_TEXT "Install your dashboard for Euro Truck Simulator 2 and American Truck Simulator.$\r$\n$\r$\nLet any map build finish. Close AtlasPlay and your games before installing.$\r$\n$\r$\nYou can update your existing installation. Your settings and saved maps stay on this PC."
!define MUI_PAGE_CUSTOMFUNCTION_PRE AtlasManualOnly
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\AtlasPlay.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch AtlasPlay"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\START-HERE.txt"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Open the quick guide"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_TITLE "AtlasPlay is installed"
!define MUI_FINISHPAGE_TEXT "Open AtlasPlay to set up your game or update its dashboard. Keep AtlasPlay running while you drive."
!define MUI_PAGE_CUSTOMFUNCTION_PRE AtlasManualOnly
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Remove the game integration in AtlasPlay before uninstalling. Close AtlasPlay and your games. Your personal data will be kept."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function AtlasManualOnly
  ${If} $AtlasParent != ""
    Abort
  ${EndIf}
FunctionEnd

; Setup starts with the same user account. Wait for the launcher to shut down
; and release its files. Never terminate a game or an existing app.
Function AtlasWaitForExit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/ATLASPID=" $AtlasParent
  ${If} ${Errors}
    StrCpy $AtlasParent ""
    ClearErrors
    Return
  ${EndIf}
  ${If} $AtlasParent == ""
    Return
  ${EndIf}
  StrCpy $0 $AtlasParent
  System::Call 'kernel32::OpenProcess(i 0x00100000, i 0, i r0) p.r1'
  ${If} $1 != 0
    System::Call 'kernel32::WaitForSingleObject(p r1, i 45000) i.r2'
    System::Call 'kernel32::CloseHandle(p r1)'
    ${If} $2 != 0
      MessageBox MB_ICONEXCLAMATION|MB_OK "AtlasPlay is still closing. Please close it and retry the update."
      Abort
    ${EndIf}
  ${EndIf}
  SetAutoClose true
FunctionEnd

Function .onInstSuccess
  ${If} $AtlasParent != ""
    SetOutPath "$INSTDIR"
    ClearErrors
    Exec '"$INSTDIR\AtlasPlay.exe"'
    ${If} ${Errors}
      MessageBox MB_ICONINFORMATION|MB_OK "The update is installed. Open AtlasPlay from the Start menu."
    ${EndIf}
  ${EndIf}
FunctionEnd

Function .onInit
  ${Unless} ${RunningX64}
    MessageBox MB_ICONSTOP "AtlasPlay needs 64-bit Windows." /SD IDOK
    Abort
  ${EndUnless}
  SetRegView 64
  Call AtlasWaitForExit
  Call WestPlayFindWebView2
  ${If} $WestPlayWebView2 == ""
    MessageBox MB_ICONEXCLAMATION|MB_YESNO "AtlasPlay needs the Microsoft Edge WebView2 Runtime. Install or repair it, then run this setup again.$\r$\n$\r$\nOpen Microsoft's WebView2 download page?" /SD IDNO IDNO +2
    ExecShell "open" "${WESTPLAY_WEBVIEW2_PAGE}"
    Abort
  ${EndIf}
FunctionEnd

Section "AtlasPlay"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  !include "cleanup-old-ui.nsh"
  File /r "stage/*.*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortCut "$DESKTOP\AtlasPlay.lnk" "$INSTDIR\AtlasPlay.exe"
  CreateShortCut "$SMPROGRAMS\AtlasPlay.lnk" "$INSTDIR\AtlasPlay.exe"
  Delete "$SMPROGRAMS\AtlasPlay - Basic setup.lnk"
  Delete "$INSTDIR\ui\westplay.png"
  Delete "$INSTDIR\ui\icons\chrome.svg"
  Delete "$INSTDIR\westplay-maps.exe"
  WriteRegStr HKCU "${UninstallKey}" "DisplayName" "AtlasPlay"
  WriteRegStr HKCU "${UninstallKey}" "DisplayVersion" "${ATLAS_VERSION}"
  WriteRegStr HKCU "${UninstallKey}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UninstallKey}" "DisplayIcon" "$INSTDIR\AtlasPlay.exe"
  WriteRegStr HKCU "${UninstallKey}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UninstallKey}" "NoModify" 1
  WriteRegDWORD HKCU "${UninstallKey}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  Delete "$DESKTOP\AtlasPlay.lnk"
  Delete "$SMPROGRAMS\AtlasPlay.lnk"
  Delete "$SMPROGRAMS\AtlasPlay - Basic setup.lnk"
  !include "uninstall-files.nsh"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UninstallKey}"
SectionEnd

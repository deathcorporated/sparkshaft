Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
Name "Sparkshaft"
OutFile "${SETUP_FILE}"
InstallDir "$LOCALAPPDATA\Programs\Sparkshaft"
RequestExecutionLevel user
SetCompressor /SOLID lzma
CRCCheck on
VIProductVersion "0.14.1.3"
VIAddVersionKey "ProductName" "Sparkshaft"
VIAddVersionKey "FileDescription" "Sparkshaft Windows x64 Setup"
VIAddVersionKey "FileVersion" "0.14.1-hotfix.3"
VIAddVersionKey "LegalCopyright" "Sparkshaft contributors (GPL-3.0-only)"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Sparkshaft"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\sparkshaft.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Sparkshaft"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${PAYLOAD}\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Sparkshaft requires a 64-bit version of Windows."
    Abort
  ${EndIf}
FunctionEnd

Section "Sparkshaft" secMain
  SetShellVarContext current
  SetOverwrite on
  !include "${MANIFEST_DIR}\install-files.nsh"
  SetOutPath "$INSTDIR"
  CreateDirectory "$SMPROGRAMS\Sparkshaft"
  CreateShortCut "$SMPROGRAMS\Sparkshaft\Sparkshaft.lnk" "$INSTDIR\sparkshaft.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "Sparkshaft"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "0.14.1-hotfix.3"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Sparkshaft contributors"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\sparkshaft.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '$\"$INSTDIR\uninstall.exe$\"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  !include "${MANIFEST_DIR}\uninstall-files.nsh"
  Delete "$SMPROGRAMS\Sparkshaft\Sparkshaft.lnk"
  RMDir "$SMPROGRAMS\Sparkshaft"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  ; Saved games are intentionally outside the installation and are never deleted.
SectionEnd

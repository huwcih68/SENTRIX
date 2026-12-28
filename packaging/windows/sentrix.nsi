Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SENTRIX"
!define MUI_ICON "..\..\assets\logo.ico"
!define MUI_UNICON "..\..\assets\logo.ico"
Name "SENTRIX"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\SENTRIX"
RequestExecutionLevel user
SetCompressor zlib
ManifestDPIAware true
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "SENTRIX"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "SENTRIX desktop installer"
VIAddVersionKey "LegalCopyright" "SENTRIX contributors"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Vietnamese"

Function .onInit
    ${IfNot} ${RunningX64}
        MessageBox MB_ICONSTOP "SENTRIX requires 64-bit Windows."
        Abort
    ${EndIf}
FunctionEnd

Section "SENTRIX"
    SetShellVarContext current
    SetOutPath "$INSTDIR"
    File /r "${BUNDLE}\*.*"
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortcut "$DESKTOP\SENTRIX.lnk" "$INSTDIR\sentrix-app.exe"
    CreateShortcut "$SMPROGRAMS\SENTRIX.lnk" "$INSTDIR\sentrix-app.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "SENTRIX"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\sentrix-app.exe"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
    SetShellVarContext current
    Delete "$INSTDIR\sentrix-app.exe"
    IfFileExists "$INSTDIR\sentrix-app.exe" 0 +3
        MessageBox MB_ICONSTOP "Close SENTRIX before uninstalling."
        Abort
    !include "${DELETE_MANIFEST}"
    Delete "$INSTDIR\Uninstall.exe"
    Delete "$DESKTOP\SENTRIX.lnk"
    Delete "$SMPROGRAMS\SENTRIX.lnk"
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
    RMDir "$INSTDIR"
SectionEnd

; Windows installer. Built by scripts/package-windows.sh, which passes VERSION, APP_EXE and OUT_FILE.
; Installs for the current user only, so it never asks for administrator rights.
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"

!define APP "151W"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"

Name "${APP}"
OutFile "${OUT_FILE}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
; The same folder and registry key as the old 0.1.0 version, so this one replaces it.
InstallDir "$LOCALAPPDATA\${APP}"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "it31wasdrexm"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP}.exe"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

; The app plays in the background, so ask it to quit: that stops Soloist too and waits for both.
; The old 0.1.0 does not know --quit and closes together with its window.
!macro QUIT_APP
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "DisplayVersion"
  ${If} $0 == "0.1.0"
    nsExec::Exec 'taskkill /IM "${APP}.exe"'
    Pop $0
    ${If} $0 == 0
      Sleep 3000
    ${EndIf}
  ${ElseIf} ${FileExists} "$INSTDIR\${APP}.exe"
    ExecWait '"$INSTDIR\${APP}.exe" --quit'
    ; The process can hold its file for a moment after it stops answering.
    Sleep 1000
  ${EndIf}
!macroend

Section
  !insertmacro QUIT_APP
  SetOutPath "$INSTDIR"
  File "/oname=${APP}.exe" "${APP_EXE}"
  File "/oname=text-font-license.txt" "${FONT_LICENSE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${APP}.exe"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP}.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "it31wasdrexm"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0

  ; The app runs the installer with /S to update itself: open the new version afterwards.
  ${If} ${Silent}
    Exec '"$INSTDIR\${APP}.exe"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro QUIT_APP
  Delete "$INSTDIR\${APP}.exe"
  Delete "$INSTDIR\text-font-license.txt"
  Delete "$INSTDIR\uninstall.exe"
  ; Not recursive: the user could have chosen a folder with other files.
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  ; Settings, pins and the login stay: after a reinstall everything is as before.
SectionEnd

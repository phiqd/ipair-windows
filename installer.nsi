; Bộ cài iPair cho Windows: cài cho riêng người dùng đang đăng nhập, không cần quyền quản trị.
; Đóng gói: makensis -DVER=1.0.0 -DBIN=<thư mục có iPair.exe và WebView2Loader.dll> installer.nsi
Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
!include MUI2.nsh
!include WinVer.nsh
!include x64.nsh
!include LogicLib.nsh
!include FileFunc.nsh

!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\iPair"
Name "iPair"
OutFile "iPair_Setup_${VER}.exe"
InstallDir "$LOCALAPPDATA\Programs\iPair"
RequestExecutionLevel user
BrandingText " "
VIProductVersion "${VER}.0"
VIAddVersionKey ProductName "iPair"
VIAddVersionKey FileDescription "iPair Setup"
VIAddVersionKey FileVersion "${VER}"
VIAddVersionKey ProductVersion "${VER}"
VIAddVersionKey LegalCopyright "iPair"

!define MUI_ICON "assets\iPair.ico"
!define MUI_UNICON "assets\iPair.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "assets\side.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_FINISHPAGE_RUN "$INSTDIR\iPair.exe"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Vietnamese"

LangString tooOld ${LANG_ENGLISH} "iPair needs Windows 10 or later (64-bit)."
LangString tooOld ${LANG_VIETNAMESE} "iPair cần Windows 10 trở lên (64-bit)."

; Đóng app nếu đang mở, để ghi đè được file
!macro CloseApp
  nsExec::Exec 'taskkill /IM iPair.exe'
  Pop $0
  ${If} $0 == 0
    Sleep 1200
    nsExec::Exec 'taskkill /F /IM iPair.exe'
    Pop $0
    Sleep 300
  ${EndIf}
!macroend

Function .onInit
  ${IfNot} ${AtLeastWin10}
  ${OrIfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "$(tooOld)" /SD IDOK
    Quit
  ${EndIf}
FunctionEnd

Section
  !insertmacro CloseApp
  SetOutPath "$INSTDIR"
  File "${BIN}\iPair.exe"
  File "${BIN}\WebView2Loader.dll"
  File "${BIN}\licenses.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\iPair.lnk" "$INSTDIR\iPair.exe"
  CreateShortcut "$DESKTOP\iPair.lnk" "$INSTDIR\iPair.exe"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "iPair"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VER}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "iPair"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\iPair.exe"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNKEY}" "EstimatedSize" $0
SectionEnd

Section Uninstall
  !insertmacro CloseApp
  Delete "$SMPROGRAMS\iPair.lnk"
  Delete "$DESKTOP\iPair.lnk"
  Delete "$INSTDIR\iPair.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\licenses.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  RMDir /r "$LOCALAPPDATA\iPair\WebView"
  Delete "$LOCALAPPDATA\iPair\iPair.log"
  RMDir "$LOCALAPPDATA\iPair"
  DeleteRegKey HKCU "${UNKEY}"
SectionEnd

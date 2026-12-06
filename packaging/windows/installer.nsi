; LV Studio installer (NSIS). Built by the release workflow:
;   makensis /DVERSION=0.1.0 /DBINARY=path\lv-studio.exe /DOUTFILE=out\LV-Studio-Windows-x64-setup.exe installer.nsi
; Per-user install: no administrator rights, nothing outside the user's profile.

Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif

Name "LV Studio"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\LV Studio"
InstallDirRegKey HKCU "Software\LV Studio" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "..\icons\lv-studio.ico"
!define MUI_UNICON "..\icons\lv-studio.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\lv-studio.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Start LV Studio"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "LV Studio"
VIAddVersionKey "FileDescription" "LV Studio installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"

Section "LV Studio" SecMain
  SetOutPath "$INSTDIR"
  File "${BINARY}"
  File "..\icons\lv-studio.ico"
  File /oname=LICENSE.txt "..\..\LICENSE"
  SetOutPath "$INSTDIR\examples"
  File "..\..\examples\printer.lvstudio"
  File "..\..\examples\thermostat.lvstudio"
  File "..\..\examples\widget-gallery.lvstudio"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\LV Studio"
  CreateShortcut "$SMPROGRAMS\LV Studio\LV Studio.lnk" "$INSTDIR\lv-studio.exe" "" "$INSTDIR\lv-studio.ico"
  CreateShortcut "$SMPROGRAMS\LV Studio\Uninstall LV Studio.lnk" "$INSTDIR\Uninstall.exe"

  ; open .lvstudio files with LV Studio (per user)
  WriteRegStr HKCU "Software\Classes\.lvstudio" "" "LVStudio.Project"
  WriteRegStr HKCU "Software\Classes\LVStudio.Project" "" "LV Studio project"
  WriteRegStr HKCU "Software\Classes\LVStudio.Project\DefaultIcon" "" "$INSTDIR\lv-studio.ico"
  WriteRegStr HKCU "Software\Classes\LVStudio.Project\shell\open\command" "" '"$INSTDIR\lv-studio.exe" "%1"'
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'

  WriteRegStr HKCU "Software\LV Studio" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "DisplayName" "LV Studio"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "Publisher" "LV Studio contributors"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "DisplayIcon" "$INSTDIR\lv-studio.ico"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "URLInfoAbout" "https://georgewoodall82.github.io/lv-studio/"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\lv-studio.exe"
  Delete "$INSTDIR\lv-studio.ico"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\examples\*.lvstudio"
  RMDir "$INSTDIR\examples"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\LV Studio\*.lnk"
  RMDir "$SMPROGRAMS\LV Studio"
  DeleteRegKey HKCU "Software\Classes\LVStudio.Project"
  DeleteRegKey HKCU "Software\Classes\.lvstudio"
  DeleteRegKey HKCU "Software\LV Studio"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LV Studio"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd

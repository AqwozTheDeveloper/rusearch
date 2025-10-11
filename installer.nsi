; Rusearch Windows Installer Script (NSIS)
; Bu script Windows installer (.exe) oluşturur

!define APPNAME "Rusearch"
!define COMPANYNAME "AqwozTheDeveloper"
!define DESCRIPTION "Fast Application Launcher"
!define VERSIONMAJOR 1
!define VERSIONMINOR 0
!define VERSIONBUILD 0
!define HELPURL "https://github.com/AqwozTheDeveloper/rusearch"
!define UPDATEURL "https://github.com/AqwozTheDeveloper/rusearch/releases"
!define ABOUTURL "https://github.com/AqwozTheDeveloper/rusearch"
!define INSTALLSIZE 5000

RequestExecutionLevel admin ; Require admin rights for global hotkeys

InstallDir "$PROGRAMFILES\${APPNAME}"
Name "${APPNAME}"
outFile "rusearch-installer-v${VERSIONMAJOR}.${VERSIONMINOR}.${VERSIONBUILD}.exe"

!include LogicLib.nsh

; Modern UI
!include "MUI2.nsh"

!define MUI_ABORTWARNING
; !define MUI_ICON "icon.ico"  ; Icon dosyası yok, kaldırıldı
; !define MUI_UNICON "icon.ico"  ; Icon dosyası yok, kaldırıldı

; Installer pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Languages
!insertmacro MUI_LANGUAGE "English"

; Installer sections
Section "install" SecInstall
    SetOutPath $INSTDIR
    
    ; Copy main executable
    File "target\release\rusearch.exe"
    
    ; Copy plugins directory
    File /r "target\release\plugins"
    
    ; Copy themes directory
    File /r "target\release\themes"
    
    ; Create uninstaller
    WriteUninstaller "$INSTDIR\uninstall.exe"
    
    ; Registry entries for uninstaller
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayName" "${APPNAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "UninstallString" "$INSTDIR\uninstall.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayIcon" "$INSTDIR\rusearch.exe"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "Publisher" "${COMPANYNAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "HelpLink" "${HELPURL}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "URLUpdateInfo" "${UPDATEURL}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "URLInfoAbout" "${ABOUTURL}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "DisplayVersion" "${VERSIONMAJOR}.${VERSIONMINOR}.${VERSIONBUILD}"
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "VersionMajor" ${VERSIONMAJOR}
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "VersionMinor" ${VERSIONMINOR}
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "NoRepair" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}" "EstimatedSize" ${INSTALLSIZE}
    
    ; Create Start Menu shortcuts
    CreateDirectory "$SMPROGRAMS\${APPNAME}"
    CreateShortCut "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk" "$INSTDIR\rusearch.exe" "" "$INSTDIR\rusearch.exe" 0
    CreateShortCut "$SMPROGRAMS\${APPNAME}\Uninstall.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\uninstall.exe" 0
    
    ; Create Desktop shortcut
    CreateShortCut "$DESKTOP\${APPNAME}.lnk" "$INSTDIR\rusearch.exe" "" "$INSTDIR\rusearch.exe" 0
    
    ; Add to startup folder (more reliable than registry)
    CreateShortCut "$SMSTARTUP\${APPNAME}.lnk" "$INSTDIR\rusearch.exe" "" "$INSTDIR\rusearch.exe" 0
    
    ; Set file associations (optional)
    ; WriteRegStr HKCR ".rusearch" "" "${APPNAME}File"
    ; WriteRegStr HKCR "${APPNAME}File" "" "${APPNAME} File"
    ; WriteRegStr HKCR "${APPNAME}File\DefaultIcon" "" "$INSTDIR\rusearch.exe,0"
    ; WriteRegStr HKCR "${APPNAME}File\shell\open\command" "" "$INSTDIR\rusearch.exe \"%1\""
SectionEnd

; Uninstaller section
Section "uninstall" SecUninstall
    ; Remove files
    Delete "$INSTDIR\rusearch.exe"
    RMDir /r "$INSTDIR\plugins"
    RMDir /r "$INSTDIR\themes"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
    
    ; Remove Start Menu shortcuts
    Delete "$SMPROGRAMS\${APPNAME}\${APPNAME}.lnk"
    Delete "$SMPROGRAMS\${APPNAME}\Uninstall.lnk"
    RMDir "$SMPROGRAMS\${APPNAME}"
    
    ; Remove Desktop shortcut
    Delete "$DESKTOP\${APPNAME}.lnk"
    
    ; Remove startup shortcut
    Delete "$SMSTARTUP\${APPNAME}.lnk"
    
    ; Remove registry entries
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APPNAME}"
    
    ; Remove startup entry if exists
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APPNAME}"
    
    ; Remove file associations
    DeleteRegKey HKCR ".rusearch"
    DeleteRegKey HKCR "${APPNAME}File"
SectionEnd

; Function to check if running
Function .onInit
    ; Check if already running
    System::Call 'kernel32::CreateMutex(i 0, i 0, t "rusearch-installer") i .r1 ?e'
    Pop $R0
    StrCmp $R0 0 +3
    MessageBox MB_OK|MB_ICONEXCLAMATION "Rusearch installer is already running."
    Abort
FunctionEnd

; Function to run after installation
Function .onInstSuccess
    MessageBox MB_YESNO "Installation completed successfully!$\n$\nWould you like to run Rusearch now?" IDYES RunApp IDNO NoRun
    RunApp:
        Exec "$INSTDIR\rusearch.exe"
    NoRun:
FunctionEnd

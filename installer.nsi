; Rusearch Windows Installer Script
; Modern, kullanıcı dostu installer

!define APP_NAME "Rusearch"
!define APP_VERSION "1.0.0"
!define APP_PUBLISHER "Rusearch Team"
!define APP_URL "https://github.com/AqwozTheDeveloper/rusearch"
!define APP_EXECUTABLE "rusearch.exe"
!define APP_DESCRIPTION "Fast and lightweight application launcher for Windows"

; Modern UI
!include "MUI2.nsh"

; Installer ayarları
Name "${APP_NAME}"
OutFile "rusearch-installer-v${APP_VERSION}.exe"
InstallDir "$PROGRAMFILES\${APP_NAME}"
InstallDirRegKey HKLM "Software\${APP_NAME}" "Install_Dir"
RequestExecutionLevel admin

; Modern UI ayarları
!define MUI_ABORTWARNING
; !define MUI_ICON "icon.ico"
; !define MUI_UNICON "icon.ico"

; Installer sayfaları
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "LICENSE.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller sayfaları
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Dil ayarları
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Turkish"

; Dil dosyaları
LangString WELCOME_TITLE ${LANG_ENGLISH} "Welcome to ${APP_NAME} Setup"
LangString WELCOME_TITLE ${LANG_TURKISH} "${APP_NAME} Kurulumuna Hoş Geldiniz"

LangString WELCOME_TEXT ${LANG_ENGLISH} "This wizard will guide you through the installation of ${APP_NAME}.\r\n\r\n${APP_NAME} is a fast and lightweight application launcher for Windows, built with Rust and GTK.\r\n\r\nClick Next to continue."
LangString WELCOME_TEXT ${LANG_TURKISH} "Bu sihirbaz size ${APP_NAME} kurulumunda rehberlik edecek.\r\n\r\n${APP_NAME}, Rust ve GTK ile geliştirilmiş Windows için hızlı ve hafif bir uygulama başlatıcısıdır.\r\n\r\nDevam etmek için İleri'ye tıklayın."

LangString LICENSE_TITLE ${LANG_ENGLISH} "License Agreement"
LangString LICENSE_TITLE ${LANG_TURKISH} "Lisans Sözleşmesi"

LangString LICENSE_TEXT ${LANG_ENGLISH} "Please review the license terms before installing ${APP_NAME}."
LangString LICENSE_TEXT ${LANG_TURKISH} "Lütfen ${APP_NAME} kurmadan önce lisans koşullarını gözden geçirin."

LangString DIRECTORY_TITLE ${LANG_ENGLISH} "Choose Install Location"
LangString DIRECTORY_TITLE ${LANG_TURKISH} "Kurulum Konumunu Seçin"

LangString DIRECTORY_TEXT ${LANG_ENGLISH} "Choose the folder in which to install ${APP_NAME}."
LangString DIRECTORY_TEXT ${LANG_TURKISH} "${APP_NAME} kurulacağı klasörü seçin."

LangString INSTALLING_TITLE ${LANG_ENGLISH} "Installing ${APP_NAME}"
LangString INSTALLING_TITLE ${LANG_TURKISH} "${APP_NAME} Kuruluyor"

LangString INSTALLING_TEXT ${LANG_ENGLISH} "Please wait while ${APP_NAME} is being installed."
LangString INSTALLING_TEXT ${LANG_TURKISH} "Lütfen ${APP_NAME} kurulurken bekleyin."

LangString FINISH_TITLE ${LANG_ENGLISH} "Installation Complete"
LangString FINISH_TITLE ${LANG_TURKISH} "Kurulum Tamamlandı"

LangString FINISH_TEXT ${LANG_ENGLISH} "${APP_NAME} has been successfully installed on your computer.\r\n\r\nYou can now launch ${APP_NAME} using the following hotkeys:\r\n• Alt+Space\r\n• Ctrl+Alt+K\r\n• Alt+Q\r\n• Ctrl+Shift+P\r\n\r\nClick Finish to close this wizard."
LangString FINISH_TEXT ${LANG_TURKISH} "${APP_NAME} bilgisayarınıza başarıyla kuruldu.\r\n\r\nArtık ${APP_NAME}'i aşağıdaki hotkey'ler ile başlatabilirsiniz:\r\n• Alt+Space\r\n• Ctrl+Alt+K\r\n• Alt+Q\r\n• Ctrl+Shift+P\r\n\r\nBu sihirbazı kapatmak için Son'a tıklayın."

LangString UNINSTALL_TITLE ${LANG_ENGLISH} "Uninstall ${APP_NAME}"
LangString UNINSTALL_TITLE ${LANG_TURKISH} "${APP_NAME} Kaldır"

LangString UNINSTALL_TEXT ${LANG_ENGLISH} "Are you sure you want to completely remove ${APP_NAME} and all of its components?"
LangString UNINSTALL_TEXT ${LANG_TURKISH} "${APP_NAME} ve tüm bileşenlerini tamamen kaldırmak istediğinizden emin misiniz?"

; Installer bölümü
Section "MainApplication" SecMain
    SectionIn RO
    
    ; Dosyaları kopyala
    SetOutPath "$INSTDIR"
    File "target\release\${APP_EXECUTABLE}"
    File "LICENSE.txt"
    File "README.md"
    
    ; Pluginleri kopyala
    SetOutPath "$INSTDIR\plugins"
    File /r "target\release\plugins\*"
    
    ; Temaları kopyala
    SetOutPath "$INSTDIR\themes"
    File /r "target\release\themes\*"
    
    ; Registry ayarları
    WriteRegStr HKLM "Software\${APP_NAME}" "Install_Dir" "$INSTDIR"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayIcon" '"$INSTDIR\${APP_EXECUTABLE}"'
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "URLInfoAbout" "${APP_URL}"
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "NoModify" 1
    WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "NoRepair" 1
    
    ; Uninstaller oluştur
    WriteUninstaller "$INSTDIR\uninstall.exe"
    
    ; Start Menu kısayolları
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXECUTABLE}" "" "$INSTDIR\${APP_EXECUTABLE}" 0
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall.lnk" "$INSTDIR\uninstall.exe" "" "$INSTDIR\uninstall.exe" 0
    
    ; Desktop kısayolu
    CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXECUTABLE}" "" "$INSTDIR\${APP_EXECUTABLE}" 0
    
    ; Auto-startup seçeneği
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}" '"$INSTDIR\${APP_EXECUTABLE}"'
    
    ; Dosya ilişkilendirmeleri
    WriteRegStr HKCR "Applications\${APP_EXECUTABLE}\shell\open\command" "" '"$INSTDIR\${APP_EXECUTABLE}" "%1"'
    
    ; Başarı mesajı
    MessageBox MB_OK "$(FINISH_TEXT)"
SectionEnd

; Uninstaller bölümü
Section "Uninstall"
    ; Çalışan uygulamayı kapat
    ExecWait "taskkill /F /IM ${APP_EXECUTABLE}"
    
    ; Dosyaları sil
    Delete "$INSTDIR\${APP_EXECUTABLE}"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\uninstall.exe"
    
    ; Pluginleri sil
    RMDir /r "$INSTDIR\plugins"
    
    ; Temaları sil
    RMDir /r "$INSTDIR\themes"
    
    ; Klasörü sil
    RMDir "$INSTDIR"
    
    ; Registry temizliği
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
    DeleteRegKey HKLM "Software\${APP_NAME}"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Run\${APP_NAME}"
    DeleteRegKey HKCR "Applications\${APP_EXECUTABLE}"
    
    ; Start Menu kısayollarını sil
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Uninstall.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    
    ; Desktop kısayolunu sil
    Delete "$DESKTOP\${APP_NAME}.lnk"
    
    ; Kullanıcı ayarlarını sil
    RMDir /r "$APPDATA\rusearch"
    
    ; Başarı mesajı
    MessageBox MB_OK "${APP_NAME} has been successfully removed from your computer."
SectionEnd

; Modern UI ayarları
!define MUI_WELCOMEPAGE_TITLE "$(WELCOME_TITLE)"
!define MUI_WELCOMEPAGE_TEXT "$(WELCOME_TEXT)"
!define MUI_LICENSEPAGE_TEXT_TOP "$(LICENSE_TITLE)"
!define MUI_LICENSEPAGE_TEXT_BOTTOM "$(LICENSE_TEXT)"
!define MUI_DIRECTORYPAGE_TEXT_TOP "$(DIRECTORY_TITLE)"
!define MUI_DIRECTORYPAGE_TEXT_DESTINATION "$(DIRECTORY_TEXT)"
!define MUI_INSTFILESPAGE_FINISHHEADER_TEXT "$(FINISH_TITLE)"
!define MUI_INSTFILESPAGE_FINISHHEADER_SUBTEXT "$(FINISH_TEXT)"
!define MUI_UNINSTALLPAGE_TEXT_TOP "$(UNINSTALL_TITLE)"
!define MUI_UNINSTALLPAGE_TEXT_BOTTOM "$(UNINSTALL_TEXT)"

; Installer özellikleri
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXECUTABLE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.md"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "View README"

; Dil seçimi
!define MUI_LANGDLL_REGISTRY_ROOT "HKLM"
!define MUI_LANGDLL_REGISTRY_KEY "Software\${APP_NAME}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

; Installer başlangıcı
Function .onInit
    ; Dil seçimi göster
    !insertmacro MUI_LANGDLL_DISPLAY
FunctionEnd

; Uninstaller başlangıcı
Function un.onInit
    ; Dil seçimi göster
    !insertmacro MUI_UNGETLANGUAGE
FunctionEnd

; Installer sonu
Function .onInstSuccess
    ; Başarı mesajı
    MessageBox MB_YESNO "Would you like to launch ${APP_NAME} now?" IDYES LaunchApp IDNO NoLaunch
    LaunchApp:
        Exec "$INSTDIR\${APP_EXECUTABLE}"
    NoLaunch:
FunctionEnd

; Modern UI sonu
!insertmacro MUI_RESERVEFILE_LANGDLL

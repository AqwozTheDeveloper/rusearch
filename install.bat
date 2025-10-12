@echo off
title Rusearch Installer v1.0.0
color 0A

echo.
echo =========================================================
echo                                                         
echo ██████╗ ██╗   ██╗███████╗███████╗ █████╗ ██████╗  ██████╗██╗  ██╗
echo ██╔══██╗██║   ██║██╔════╝██╔════╝██╔══██╗██╔══██╗██╔════╝██║  ██║
echo ██████╔╝██║   ██║███████╗█████╗  ███████║██████╔╝██║     ███████║
echo ██╔══██╗██║   ██║╚════██║██╔══╝  ██╔══██║██╔══██╗██║     ██╔══██║
echo ██║  ██║╚██████╔╝███████║███████╗██║  ██║██║  ██║╚██████╗██║  ██║
echo ╚═╝  ╚═╝ ╚═════╝ ╚══════╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝╚═╝  ╚═╝
                                                                 
echo                                                         
echo            🚀 Fast Application Launcher v1.0.0              
echo                                                         
echo =========================================================
echo.

echo [INFO] Rusearch Installation Starting...
echo.

REM Admin kontrolü
net session >nul 2>&1
if %errorLevel% == 0 (
    echo [SUCCESS] Running as Administrator
) else (
    echo [ERROR] This installer must be run as Administrator!
    echo [WARNING] Please right-click and "Run as administrator"
    pause
    exit /b 1
)

REM Mevcut kurulumu kontrol et
if exist "%PROGRAMFILES%\Rusearch\rusearch.exe" (
    echo [WARNING] Rusearch is already installed.
    set /p choice="Do you want to reinstall? (y/n): "
    if /i not "%choice%"=="y" (
        echo [INFO] Installation cancelled.
        pause
        exit /b 0
    )
)

REM Çalışan uygulamayı kapat
echo [INFO] Closing running Rusearch applications...
taskkill /F /IM rusearch.exe >nul 2>&1

REM Kurulum dizinini oluştur
echo [INFO] Creating installation directory...
set "INSTALL_PATH=%PROGRAMFILES%\Rusearch"
if not exist "%INSTALL_PATH%" mkdir "%INSTALL_PATH%"

REM Dosyaları kopyala
echo [INFO] Copying files...

REM Ana uygulama
copy "target\release\rusearch.exe" "%INSTALL_PATH%\" >nul
copy "LICENSE.txt" "%INSTALL_PATH%\" >nul
copy "README.md" "%INSTALL_PATH%\" >nul

REM Pluginler
if exist "target\release\plugins" (
    xcopy "target\release\plugins" "%INSTALL_PATH%\plugins\" /E /I /Q >nul
    echo [SUCCESS] Plugins copied
)

REM Temalar
if exist "target\release\themes" (
    xcopy "target\release\themes" "%INSTALL_PATH%\themes\" /E /I /Q >nul
    echo [SUCCESS] Themes copied
)

REM Registry ayarları
echo [INFO] Setting up registry...

REM Uninstall bilgileri
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "DisplayName" /t REG_SZ /d "Rusearch" /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "DisplayVersion" /t REG_SZ /d "1.0.0" /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "Publisher" /t REG_SZ /d "Rusearch Team" /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "InstallLocation" /t REG_SZ /d "%INSTALL_PATH%" /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "UninstallString" /t REG_SZ /d "powershell -ExecutionPolicy Bypass -File \"%INSTALL_PATH%\uninstall.ps1\"" /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "DisplayIcon" /t REG_SZ /d "%INSTALL_PATH%\rusearch.exe" /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "NoModify" /t REG_DWORD /d 1 /f >nul
reg add "HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Rusearch" /v "NoRepair" /t REG_DWORD /d 1 /f >nul

REM Auto-startup
reg add "HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run" /v "Rusearch" /t REG_SZ /d "\"%INSTALL_PATH%\rusearch.exe\"" /f >nul
echo [SUCCESS] Auto-startup enabled

REM Start Menu kısayolları
echo [INFO] Creating Start Menu shortcuts...
set "START_MENU=%APPDATA%\Microsoft\Windows\Start Menu\Programs\Rusearch"
if not exist "%START_MENU%" mkdir "%START_MENU%"

REM Ana kısayol
powershell -Command "$WshShell = New-Object -comObject WScript.Shell; $Shortcut = $WshShell.CreateShortcut('%START_MENU%\Rusearch.lnk'); $Shortcut.TargetPath = '%INSTALL_PATH%\rusearch.exe'; $Shortcut.WorkingDirectory = '%INSTALL_PATH%'; $Shortcut.Description = 'Fast Application Launcher'; $Shortcut.Save()" >nul

REM Uninstall kısayolu
powershell -Command "$WshShell = New-Object -comObject WScript.Shell; $UninstallShortcut = $WshShell.CreateShortcut('%START_MENU%\Uninstall.lnk'); $UninstallShortcut.TargetPath = 'powershell.exe'; $UninstallShortcut.Arguments = '-ExecutionPolicy Bypass -File \"%INSTALL_PATH%\uninstall.ps1\"'; $UninstallShortcut.WorkingDirectory = '%INSTALL_PATH%'; $UninstallShortcut.Description = 'Uninstall Rusearch'; $UninstallShortcut.Save()" >nul

REM Desktop kısayolu
echo [INFO] Creating Desktop shortcut...
powershell -Command "$WshShell = New-Object -comObject WScript.Shell; $DesktopShortcut = $WshShell.CreateShortcut('%USERPROFILE%\Desktop\Rusearch.lnk'); $DesktopShortcut.TargetPath = '%INSTALL_PATH%\rusearch.exe'; $DesktopShortcut.WorkingDirectory = '%INSTALL_PATH%'; $DesktopShortcut.Description = 'Fast Application Launcher'; $DesktopShortcut.Save()" >nul

REM Uninstall script'ini kopyala
copy "uninstall.ps1" "%INSTALL_PATH%\" >nul

echo.
echo [SUCCESS] Rusearch installed successfully!
echo.
echo [INFO] Installation Info:
echo    • Install Directory: %INSTALL_PATH%
echo    • Auto-startup: Enabled
echo    • Start Menu: %START_MENU%
echo    • Desktop Shortcut: Created
echo.
echo [INFO] Hotkeys:
echo    • Alt+Space
echo    • Ctrl+Alt+K
echo    • Alt+Q
echo    • Ctrl+Shift+P
echo.

set /p launch="Do you want to launch Rusearch now? (y/n): "
if /i "%launch%"=="y" (
    echo [INFO] Launching Rusearch...
    start "" "%INSTALL_PATH%\rusearch.exe"
)

echo.
echo [SUCCESS] Installation completed!
echo.
echo [INFO] Thank you!
pause

# Rusearch Windows Installer Script
# PowerShell tabanlı basit installer

param(
    [switch]$Uninstall,
    [switch]$Silent,
    [string]$InstallPath = "$env:PROGRAMFILES\Rusearch"
)

$AppName = "Rusearch"
$AppVersion = "1.0.0"
$AppExecutable = "rusearch.exe"

# Renkli çıktı fonksiyonları
function Write-Success($message) { Write-Host $message -ForegroundColor Green }
function Write-Error($message) { Write-Host $message -ForegroundColor Red }
function Write-Warning($message) { Write-Host $message -ForegroundColor Yellow }
function Write-Info($message) { Write-Host $message -ForegroundColor Cyan }

# Logo göster
function Show-Logo {
    Clear-Host
    Write-Host "========================================================================" -ForegroundColor Magenta
    Write-Host "                                                         " -ForegroundColor Magenta
    Write-Host "    ██████╗ ██╗   ██╗███████╗███████╗ █████╗ ██████╗  ██████╗██╗  ██╗" -ForegroundColor Magenta
    Write-Host "    ██╔══██╗██║   ██║██╔════╝██╔════╝██╔══██╗██╔══██╗██╔════╝██║  ██║║" -ForegroundColor Magenta
    Write-Host "    ██████╔╝██║   ██║███████╗█████╗  ███████║██████╔╝██║     ███████║║" -ForegroundColor Magenta
    Write-Host "    ██╔══██╗██║   ██║╚════██║██╔══╝  ██╔══██║██╔══██╗██║     ██╔══██║╝" -ForegroundColor Magenta
    Write-Host "    ██║  ██║╚██████╔╝███████║███████╗██║  ██║██║  ██║╚██████╗██║  ██║ " -ForegroundColor Magenta
    Write-Host "    ╚═╝  ╚═╝ ╚═════╝ ╚══════╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝ ╚═════╝╚═╝  ╚═╝ " -ForegroundColor Magenta
    Write-Host "                                                         " -ForegroundColor Magenta
    Write-Host "              🚀 Fast Application Launcher v$AppVersion              " -ForegroundColor Magenta
    Write-Host "                                                         " -ForegroundColor Magenta
    Write-Host "========================================================================" -ForegroundColor Magenta
    Write-Host ""
}

# Kurulum fonksiyonu
function Install-Rusearch {
    Show-Logo
    Write-Info "Rusearch Installation Starting..."
    Write-Host ""
    
    # Admin kontrolü
    if (-NOT ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole] "Administrator")) {
        Write-Error "This script must be run as Administrator!"
        Write-Warning "Please run PowerShell as Administrator."
        if (-not $Silent) {
            Read-Host "Press Enter to continue"
        }
        exit 1
    }
    
    # Mevcut kurulumu kontrol et
    if (Test-Path "$InstallPath\$AppExecutable") {
        Write-Warning "Rusearch is already installed."
        $choice = Read-Host "Do you want to reinstall? (y/n)"
        if ($choice -ne "y" -and $choice -ne "Y") {
            Write-Info "Installation cancelled."
            exit 0
        }
    }
    
    # Çalışan uygulamayı kapat
    Write-Info "Closing running Rusearch applications..."
    Get-Process -Name "rusearch" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    
    # Kurulum dizinini oluştur
    Write-Info "Creating installation directory: $InstallPath"
    New-Item -ItemType Directory -Path $InstallPath -Force | Out-Null
    
    # Dosyaları kopyala
    Write-Info "Copying files..."
    
    # Ana uygulama
    Copy-Item "target\release\$AppExecutable" "$InstallPath\" -Force
    Copy-Item "LICENSE.txt" "$InstallPath\" -Force
    Copy-Item "README.md" "$InstallPath\" -Force
    
    # Pluginler
    if (Test-Path "target\release\plugins") {
        Copy-Item "target\release\plugins" "$InstallPath\" -Recurse -Force
        Write-Success "Plugins copied"
    }
    
    # Temalar
    if (Test-Path "target\release\themes") {
        Copy-Item "target\release\themes" "$InstallPath\" -Recurse -Force
        Write-Success "Themes copied"
    }
    
    # Registry ayarları
    Write-Info "Setting up registry..."
    
    # Uninstall bilgileri
    $regPath = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$AppName"
    New-Item -Path $regPath -Force | Out-Null
    Set-ItemProperty -Path $regPath -Name "DisplayName" -Value $AppName
    Set-ItemProperty -Path $regPath -Name "DisplayVersion" -Value $AppVersion
    Set-ItemProperty -Path $regPath -Name "Publisher" -Value "Rusearch Team"
    Set-ItemProperty -Path $regPath -Name "InstallLocation" -Value $InstallPath
    Set-ItemProperty -Path $regPath -Name "UninstallString" -Value "powershell -ExecutionPolicy Bypass -File `"$InstallPath\uninstall.ps1`""
    Set-ItemProperty -Path $regPath -Name "DisplayIcon" -Value "$InstallPath\$AppExecutable"
    Set-ItemProperty -Path $regPath -Name "NoModify" -Value 1
    Set-ItemProperty -Path $regPath -Name "NoRepair" -Value 1
    
    # Auto-startup
    Set-ItemProperty -Path "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run" -Name $AppName -Value "`"$InstallPath\$AppExecutable`""
    Write-Success "Auto-startup enabled"
    
    # Start Menu kısayolları
    Write-Info "Creating Start Menu shortcuts..."
    $startMenuPath = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\$AppName"
    New-Item -ItemType Directory -Path $startMenuPath -Force | Out-Null
    
    # Ana kısayol
    $WshShell = New-Object -comObject WScript.Shell
    $Shortcut = $WshShell.CreateShortcut("$startMenuPath\$AppName.lnk")
    $Shortcut.TargetPath = "$InstallPath\$AppExecutable"
    $Shortcut.WorkingDirectory = $InstallPath
    $Shortcut.Description = "Fast Application Launcher"
    $Shortcut.Save()
    
    # Uninstall kısayolu
    $UninstallShortcut = $WshShell.CreateShortcut("$startMenuPath\Uninstall.lnk")
    $UninstallShortcut.TargetPath = "powershell.exe"
    $UninstallShortcut.Arguments = "-ExecutionPolicy Bypass -File `"$InstallPath\uninstall.ps1`""
    $UninstallShortcut.WorkingDirectory = $InstallPath
    $UninstallShortcut.Description = "Uninstall $AppName"
    $UninstallShortcut.Save()
    
    # Desktop kısayolu
    Write-Info "Creating Desktop shortcut..."
    $DesktopShortcut = $WshShell.CreateShortcut("$env:USERPROFILE\Desktop\$AppName.lnk")
    $DesktopShortcut.TargetPath = "$InstallPath\$AppExecutable"
    $DesktopShortcut.WorkingDirectory = $InstallPath
    $DesktopShortcut.Description = "Fast Application Launcher"
    $DesktopShortcut.Save()
    
    # Uninstall script'ini kopyala
    Copy-Item "uninstall.ps1" "$InstallPath\" -Force
    
    Write-Host ""
    Write-Success "Rusearch installed successfully!"
    Write-Host ""
    Write-Info "Installation Info:"
    Write-Host "   • Install Directory: $InstallPath"
    Write-Host "   • Auto-startup: Enabled"
    Write-Host "   • Start Menu: $startMenuPath"
    Write-Host "   • Desktop Shortcut: Created"
    Write-Host ""
    Write-Info "Hotkeys:"
    Write-Host "   • Alt+Space"
    Write-Host "   • Ctrl+Alt+K"
    Write-Host "   • Alt+Q"
    Write-Host "   • Ctrl+Shift+P"
    Write-Host ""
    
    $launch = Read-Host "Do you want to launch Rusearch now? (y/n)"
    if ($launch -eq "y" -or $launch -eq "Y") {
        Write-Info "Launching Rusearch..."
        Start-Process "$InstallPath\$AppExecutable"
    }
    
    Write-Success "Installation completed!"
}

# Kaldırma fonksiyonu
function Uninstall-Rusearch {
    Show-Logo
    Write-Warning "Uninstalling Rusearch..."
    Write-Host ""
    
    # Admin kontrolü
    if (-NOT ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole] "Administrator")) {
        Write-Error "This script must be run as Administrator!"
        Write-Warning "Please run PowerShell as Administrator."
        if (-not $Silent) {
            Read-Host "Press Enter to continue"
        }
        exit 1
    }
    
    # Çalışan uygulamayı kapat
    Write-Info "Closing running Rusearch applications..."
    Get-Process -Name "rusearch" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    
    # Registry temizliği
    Write-Info "Cleaning registry..."
    Remove-ItemProperty -Path "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run" -Name $AppName -ErrorAction SilentlyContinue
    Remove-Item -Path "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$AppName" -Recurse -Force -ErrorAction SilentlyContinue
    
    # Start Menu kısayollarını sil
    Write-Info "Removing Start Menu shortcuts..."
    $startMenuPath = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\$AppName"
    Remove-Item -Path $startMenuPath -Recurse -Force -ErrorAction SilentlyContinue
    
    # Desktop kısayolunu sil
    Write-Info "Removing Desktop shortcut..."
    Remove-Item -Path "$env:USERPROFILE\Desktop\$AppName.lnk" -Force -ErrorAction SilentlyContinue
    
    # Kurulum dizinini sil
    Write-Info "Removing installation directory..."
    if (Test-Path $InstallPath) {
        Remove-Item -Path $InstallPath -Recurse -Force
        Write-Success "Installation directory removed"
    }
    
    # Kullanıcı ayarlarını sil
    Write-Info "Removing user settings..."
    $userDataPath = "$env:APPDATA\rusearch"
    if (Test-Path $userDataPath) {
        Remove-Item -Path $userDataPath -Recurse -Force
        Write-Success "User settings removed"
    }
    
    Write-Host ""
    Write-Success "Rusearch uninstalled successfully!"
    Write-Host ""
    Write-Info "Removed Items:"
    Write-Host "   • Application files"
    Write-Host "   • Registry settings"
    Write-Host "   • Start Menu shortcuts"
    Write-Host "   • Desktop shortcut"
    Write-Host "   • Auto-startup"
    Write-Host "   • User settings"
    Write-Host ""
    Write-Success "Uninstallation completed!"
}

# Ana script
if ($Uninstall) {
    Uninstall-Rusearch
}
else {
    Install-Rusearch
}

Write-Host ""
Write-Info "Thank you!"
if (-not $Silent) {
    Read-Host "Press Enter to exit"
}
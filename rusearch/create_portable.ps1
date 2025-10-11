# Rusearch Portable Package Creator
# Bu script portable versiyon için zip paketi oluşturur

Write-Host "Rusearch Portable Package Creator" -ForegroundColor Cyan
Write-Host "=================================" -ForegroundColor Cyan

# Build the application
Write-Host "Building application..." -ForegroundColor Yellow
cargo build --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

# Create portable directory
$portableDir = "rusearch-portable"
$targetDir = "target\release"

if (Test-Path $portableDir) {
    Remove-Item $portableDir -Recurse -Force
}

New-Item -ItemType Directory -Path $portableDir | Out-Null

Write-Host "Creating portable package..." -ForegroundColor Yellow

# Copy executable
Copy-Item "$targetDir\rusearch.exe" "$portableDir\"

# Copy plugins directory
if (Test-Path "$targetDir\plugins") {
    Copy-Item "$targetDir\plugins" "$portableDir\" -Recurse
    Write-Host "Plugins copied" -ForegroundColor Green
} else {
    Write-Host "Plugins directory not found" -ForegroundColor Yellow
}

# Copy themes directory
if (Test-Path "$targetDir\themes") {
    Copy-Item "$targetDir\themes" "$portableDir\" -Recurse
    Write-Host "Themes copied" -ForegroundColor Green
} else {
    Write-Host "Themes directory not found" -ForegroundColor Yellow
}

# Create README
$readme = @"
# Rusearch Portable

Bu portable versiyon kurulum gerektirmez. Sadece çalıştırın!

## Kullanım

1. rusearch.exe dosyasını çalıştırın
2. Hotkey'ler: Alt+Space, Ctrl+Alt+K, Alt+Q, Ctrl+Shift+P
3. Ayarlar için sağ üstteki butonuna tıklayın

## Özellikler

- Hızlı uygulama arama
- 5 farklı tema
- 4 hazır plugin (Calculator, Web Search, System Tools, YouTube Search)
- Global hotkey desteği
- Tam özelleştirilebilir ayarlar

## Pluginler

- Calculator: "calc 5+5" yazın
- Web Search: "google rust" yazın
- System Tools: Sistem araçlarına erişim
- YouTube Search: YouTube'da arama

## Temalar

- Default (Purple Gradient)
- Dark Mode
- Modern Dark
- Custom Blue Theme
- Custom Green Theme

## Sorun Giderme

Eğer hotkey'ler çalışmıyorsa:
1. Uygulamayı yönetici olarak çalıştırın
2. Ayarlardan farklı hotkey deneyin

Sorun devam ederse: https://github.com/your-repo/rusearch
"@

$readme | Out-File -FilePath "$portableDir\README.txt" -Encoding UTF8

# Create batch file for easy startup
$batchContent = @"
@echo off
echo Starting Rusearch...
rusearch.exe
pause
"@

$batchContent | Out-File -FilePath "$portableDir\Start Rusearch.bat" -Encoding ASCII

# Create zip package
$zipName = "rusearch-portable-v1.0.0.zip"
if (Test-Path $zipName) {
    Remove-Item $zipName -Force
}

Write-Host "Creating ZIP package..." -ForegroundColor Yellow
Compress-Archive -Path "$portableDir\*" -DestinationPath $zipName

Write-Host "Portable package created: $zipName" -ForegroundColor Green
Write-Host "Package contents:" -ForegroundColor Cyan
Get-ChildItem $portableDir | ForEach-Object { Write-Host "  - $($_.Name)" -ForegroundColor White }

Write-Host ""
Write-Host "Portable package ready for distribution!" -ForegroundColor Green
Write-Host "Share the ZIP file with users - no installation required!" -ForegroundColor Cyan
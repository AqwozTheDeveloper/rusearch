# IF SEARCHING IN GOOGLE OR OPENING A APP DOESN'T WORK JUST RESTARD THE RUSEARCH! SINCE ITS IN BETA VERSION THERE MAY BE SOME BUGS!

# 🚀 Rusearch

**Fast and lightweight application launcher for Windows, built with Rust and GTK**

Rusearch is a powerful, keyboard-driven application launcher that helps you find and launch applications instantly. Similar to Spotlight (macOS) or Albert (Linux), but built specifically for Windows with native performance.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange?style=for-the-badge&logo=rust)
![GTK](https://img.shields.io/badge/GTK-4.0-green?style=for-the-badge&logo=gtk)
![Windows](https://img.shields.io/badge/Windows-10%2B-blue?style=for-the-badge&logo=windows)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

## ✨ Features

- ⚡ **Lightning Fast**: Written in Rust for maximum performance
- 🔍 **Fuzzy Search**: Find apps quickly with intelligent substring matching
- 🌐 **Web Search**: Search the web directly if no apps match
- 🎨 **Customizable Themes**: Personalize the look and feel with CSS themes
- 🔌 **Plugin System**: Extend functionality with custom plugins
- 🔄 **Plugin Refresh**: Reload plugins without restarting the application
- ⌨️ **Global Hotkeys**: Access from anywhere with customizable keyboard shortcuts
- 💾 **Auto-caching**: Smart app detection with automatic refresh
- 🎯 **Minimal UI**: Clean, distraction-free interface
- 🚀 **Portable**: No installation required
- 🏠 **Windows Installer**: One-click installation

## 📦 Download

### 🎯 Portable Version (Recommended)

- **No installation required!**
- Extract zip and run `rusearch.exe`
- All plugins and themes included

[![Download Portable](https://img.shields.io/badge/Download-Portable-green?style=for-the-badge)](https://github.com/AqwozTheDeveloper/rusearch/releases)

### 🏠 Windows Installer

- One-click installation
- Start Menu shortcuts
- Desktop shortcut
- Automatic uninstaller

[![Download Installer](https://img.shields.io/badge/Download-Installer-blue?style=for-the-badge)](https://github.com/AqwozTheDeveloper/rusearch/releases)

## 🚀 Quick Start

### Prerequisites

- Windows 10/11
- GTK3 Runtime (automatically included in release builds)

### Installation

1. Download the latest release from [Releases](https://github.com/AqwozTheDeveloper/rusearch/releases)
2. Extract `rusearch.exe` to your preferred location
3. Run `rusearch.exe` (Administrator rights required for global hotkeys)

### Usage

1. **Launch**: Press one of these hotkey combinations:
   - `Ctrl + Alt + K` (default)
   - `Alt + Space`
   - `Alt + Q`
   - `Ctrl + Shift + P`
2. **Search**: Type to find applications
3. **Navigate**: Use arrow keys to select
4. **Execute**: Press Enter to launch
5. **Close**: Press Escape or click outside

## ⌨️ Hotkeys

| Hotkey         | Description            |
| -------------- | ---------------------- |
| `Alt+Space`    | Open/close main window |
| `Ctrl+Alt+K`   | Open/close main window |
| `Alt+Q`        | Open/close main window |
| `Ctrl+Shift+P` | Open/close main window |
| `ESC`          | Close window           |
| `Enter`        | Execute selected item  |

## 🔌 Pluginler

### 🔢 Calculator

Matematiksel işlemler yapın:

```
calc 5+5
calc 10*2
calc (5+3)*2
```

### 🔍 Web Search

Google'da arama yapın:

```
google rust programming
search how to code
g python tutorial
```

### 🛠️ System Tools

Sistem araçlarına erişim:

```
shutdown
restart
task manager
```

### 📺 YouTube Search

YouTube'da arama yapın:

```
youtube rust tutorial
yt music playlist
```

## 🎨 Temalar

### Yerleşik Temalar

- **🟣 Default (Purple Gradient)** - Varsayılan mor gradyan tema
- **🌙 Dark Mode** - Koyu tema
- **🖤 Modern Dark** - Modern koyu tema
- **🔵 Custom Blue Theme** - Özel mavi tema
- **🟢 Custom Green Theme** - Özel yeşil tema

### Tema Değiştirme

1. **`Alt+Space`** ile uygulamayı aç
2. **⚙️ Ayarlar** butonuna tıkla
3. **🎨 Themes** sekmesine git
4. **İstediğin temayı seç**

## ⚙️ Ayarlar

### Genel Ayarlar

- **🐛 Debug Terminal** - Console çıktısını göster
- **🔔 System Tray Icon** - Sistem tepsisi ikonu
- **🚀 Auto Startup** - Windows başlangıcında çalıştır
- **🎯 Hide on Focus Lost** - Focus kaybında gizle

### Hotkey Ayarları

- **⌨️ Hotkeys** sekmesinden hotkey değiştir
- **🎯 Start Capture** ile özel hotkey kaydet

### Plugin Yönetimi

- **📦 Plugins** sekmesinden pluginleri aç/kapat
- **➕ Install** ile GitHub'dan yeni plugin kur

## 🎨 Custom Tema Oluşturma

### 1. Tema JSON Dosyası Oluştur

`my-theme.json` dosyası oluştur:

```json
{
  "id": "my-theme",
  "name": "My Custom Theme",
  "version": "1.0.0",
  "author": "Your Name",
  "css": "window {\n  background: linear-gradient(135deg, #ff6b6b 0%, #4ecdc4 100%);\n  border-radius: 20px;\n}\nbox {\n  background-color: rgba(255, 107, 107, 0.95);\n  border-radius: 15px;\n  padding: 8px;\n}\nentry {\n  color: #ffffff;\n  background: #4ecdc4;\n  border: 2px solid #45b7aa;\n  border-radius: 12px;\n  padding: 14px 18px;\n  font-size: 18px;\n  font-weight: 500;\n  min-height: 50px;\n}\nentry:focus {\n  border: 2px solid #7dd3c7;\n  background: #5dd1c3;\n}\nbutton {\n  background: #45b7aa;\n  color: white;\n  border: none;\n  border-radius: 8px;\n  padding: 8px 16px;\n  font-weight: 500;\n}\nbutton:hover {\n  background: #7dd3c7;\n}\nrow {\n  background: #4ecdc4;\n  border-radius: 8px;\n  padding: 12px;\n  margin: 4px 8px;\n  border: 1px solid #45b7aa;\n}\nrow:hover {\n  background: #5dd1c3;\n  border: 1px solid #7dd3c7;\n}\nrow:selected {\n  background: linear-gradient(135deg, #45b7aa 0%, #7dd3c7 100%);\n}\nrow:selected label {\n  color: white;\n}\nlabel {\n  color: #ffffff;\n}"
}
```

### 2. CSS Özellikleri

#### Ana Bileşenler:

- **`window`** - Ana pencere arka planı
- **`box`** - İçerik kutusu
- **`entry`** - Arama kutusu
- **`button`** - Butonlar
- **`row`** - Sonuç satırları
- **`label`** - Metin etiketleri

#### CSS Örnekleri:

**Gradient Arka Plan:**

```css
window {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
}
```

**Koyu Tema:**

```css
window {
  background: #1a1a2e;
}
box {
  background-color: rgba(30, 30, 46, 0.95);
}
entry {
  background: #2d2d44;
  color: #e0e0e0;
}
```

**Renkli Tema:**

```css
window {
  background: linear-gradient(135deg, #ff6b6b 0%, #4ecdc4 100%);
}
entry {
  background: #4ecdc4;
  border: 2px solid #45b7aa;
}
```

### 3. Tema Kurulumu

#### Yöntem 1: Ayarlar Üzerinden

1. **⚙️ Ayarlar** → **🎨 Themes** sekmesi
2. **⬇️ Download** butonuna tıkla
3. **JSON dosyasının URL'sini gir**
4. **Tema otomatik kurulur**

#### Yöntem 2: Manuel Kurulum

1. **JSON dosyasını** `%APPDATA%/rusearch/themes/` klasörüne kopyala
2. **Uygulamayı yeniden başlat**
3. **Ayarlardan temayı seç**

### 4. Tema Paylaşımı

#### GitHub'da Paylaş:

1. **Repository oluştur**
2. **`theme.json` dosyasını yükle**
3. **Raw URL'yi al**
4. **Ayarlardan URL ile kur**

#### Örnek Tema Repository:

```
my-rusearch-themes/
├── README.md
├── dark-purple.json
├── neon-green.json
└── sunset-orange.json
```

## 🔧 Geliştirici Kurulumu

### Gereksinimler

- **Rust** 1.70+
- **GTK** 4.0+
- **Windows** 10+

### Kaynak Koddan Derleme

```bash
# Repository'yi klonla
git clone https://github.com/your-repo/rusearch.git
cd rusearch

# Bağımlılıkları yükle
cargo build --release

# Çalıştır
cargo run --release
```

### Build Script

Plugin ve tema dosyaları otomatik olarak `target/release` klasörüne kopyalanır.

### Portable Paket Oluşturma

```bash
# PowerShell script'ini çalıştır
powershell -ExecutionPolicy Bypass -File create_portable.ps1
```

### Windows Installer Oluşturma

```bash
# NSIS ile installer derle
"C:\Program Files (x86)\NSIS\makensis.exe" installer.nsi
```

## 📁 Proje Yapısı

```
rusearch/
├── src/
│   ├── main.rs              # Ana uygulama
│   ├── plugins.rs           # Plugin sistemi
│   ├── themes.rs            # Tema sistemi
│   ├── settings.rs          # Ayarlar
│   ├── settings_ui.rs       # Ayarlar UI
│   ├── css_manager.rs       # CSS yöneticisi
│   ├── windows_hotkey.rs    # Windows hotkey
│   ├── plugins/             # Hazır pluginler
│   │   ├── calculator/
│   │   ├── web-search/
│   │   ├── system-tools/
│   │   └── youtube-search/
│   └── themes/              # Özel temalar
│       ├── custom-blue.json
│       └── custom-green.json
├── build.rs                 # Build script
├── create_portable.ps1      # Portable paket script'i
├── installer.nsi            # NSIS installer script'i
├── LICENSE.txt              # MIT License
└── README.md                # Bu dosya
```

## 🤝 Katkıda Bulunma

1. **Fork** yap
2. **Feature branch** oluştur (`git checkout -b feature/amazing-feature`)
3. **Commit** yap (`git commit -m 'Add amazing feature'`)
4. **Push** yap (`git push origin feature/amazing-feature`)
5. **Pull Request** aç

### Plugin Geliştirme

1. **`src/plugins/my-plugin/`** klasörü oluştur
2. **`manifest.json`** dosyası yaz
3. **Pull Request** aç

### Tema Geliştirme

1. **Tema JSON dosyası** oluştur
2. **CSS stilleri** yaz
3. **Pull Request** aç

## 📝 Changelog

### v1.0.0 (2025-01-11)

- ✨ İlk sürüm
- 🔍 Uygulama arama
- 🎨 5 tema
- 🔌 4 plugin
- ⌨️ Global hotkey desteği
- ⚙️ Ayarlar sistemi
- 📦 Portable versiyon
- 🏠 Windows installer

## 📄 Lisans

Bu proje MIT lisansı altında lisanslanmıştır. Detaylar için [LICENSE.txt](LICENSE.txt) dosyasına bakın.

## 🙏 Teşekkürler

- **Rust** ekibine harika dil için
- **GTK** ekibine UI framework için
- **NSIS** ekibine installer için
- **Tüm katkıda bulunanlara**

## 📞 İletişim

- **GitHub Issues:** [Sorun bildir](https://github.com/your-repo/rusearch/issues)
- **GitHub Discussions:** [Tartışma](https://github.com/your-repo/rusearch/discussions)
- **Email:** your-email@example.com

---

**⭐ Bu projeyi beğendiysen yıldız ver!**

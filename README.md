# 🚀 Rusearch

**Fast and lightweight application launcher for Windows, built with Rust and GTK**

Rusearch is a powerful, keyboard-driven application launcher that helps you find and launch applications instantly. Similar to Spotlight (macOS) or Albert (Linux), but built specifically for Windows with native performance.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange?style=for-the-badge&logo=rust)
![GTK](https://img.shields.io/badge/GTK-4.0-green?style=for-the-badge&logo=gtk)
![Windows](https://img.shields.io/badge/Windows-10%2B-blue?style=for-the-badge&logo=windows)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

---

# 🇺🇸 English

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

## 🔌 Plugins

### 🔢 Calculator

Perform mathematical operations:

```
calc 5+5
calc 10*2
calc (5+3)*2
```

### 🔍 Web Search

Search on Google:

```
google rust programming
search how to code
g python tutorial
```

### 🛠️ System Tools

Access system tools:

```
shutdown
restart
task manager
```

### 📺 YouTube Search

Search on YouTube:

```
youtube rust tutorial
yt music playlist
```

## 🎨 Themes

### Built-in Themes

- **🟣 Default (Purple Gradient)** - Default purple gradient theme
- **🌙 Dark Mode** - Dark theme
- **🖤 Modern Dark** - Modern dark theme
- **🔵 Custom Blue Theme** - Custom blue theme
- **🟢 Custom Green Theme** - Custom green theme

### Changing Themes

1. Open application with **`Alt+Space`**
2. Click **⚙️ Settings** button
3. Go to **🎨 Themes** tab
4. **Select your desired theme**

## ⚙️ Settings

### General Settings

- **🐛 Debug Terminal** - Show console output
- **🔔 System Tray Icon** - System tray icon
- **🚀 Auto Startup** - Run at Windows startup
- **🎯 Hide on Focus Lost** - Hide when focus is lost

### Hotkey Settings

- **⌨️ Hotkeys** tab to change hotkeys
- **🎯 Start Capture** to record custom hotkeys

### Plugin Management

- **📦 Plugins** tab to enable/disable plugins
- **➕ Install** to install new plugins from GitHub

## 🔌 Plugin Development Guide

### 1. Plugin Structure

Each plugin contains a `manifest.json` file in a folder:

```
my-plugin/
├── manifest.json
└── (optional other files)
```

### 2. Manifest.json Format

```json
{
  "id": "my-plugin",
  "name": "My Custom Plugin",
  "version": "1.0.0",
  "author": "Your Name",
  "description": "Plugin description",
  "keywords": ["keyword1", "keyword2", "keyword3"],
  "actions": [
    {
      "id": "action1",
      "name": "Action Name",
      "description": "Action description",
      "command": "command-to-execute",
      "keywords": ["trigger1", "trigger2"]
    }
  ]
}
```

### 3. Plugin Types

#### A) Simple Command Plugins

Plugins that execute system commands:

```json
{
  "id": "system-commands",
  "name": "System Commands",
  "version": "1.0.0",
  "author": "Developer",
  "description": "System commands",
  "keywords": ["sys", "system", "cmd"],
  "actions": [
    {
      "id": "shutdown",
      "name": "Shutdown Computer",
      "description": "Shutdown the computer",
      "command": "shutdown /s /t 0",
      "keywords": ["shutdown", "off", "power"]
    },
    {
      "id": "restart",
      "name": "Restart Computer",
      "description": "Restart the computer",
      "command": "shutdown /r /t 0",
      "keywords": ["restart", "reboot", "reset"]
    }
  ]
}
```

#### B) Web Search Plugins

Plugins that search on websites:

```json
{
  "id": "web-search",
  "name": "Web Search",
  "version": "1.0.0",
  "author": "Developer",
  "description": "Web search",
  "keywords": ["web", "search", "google"],
  "actions": [
    {
      "id": "google-search",
      "name": "Google Search",
      "description": "Search on Google",
      "command": "https://www.google.com/search?q={query}",
      "keywords": ["google", "g", "search"]
    },
    {
      "id": "youtube-search",
      "name": "YouTube Search",
      "description": "Search on YouTube",
      "command": "https://www.youtube.com/results?search_query={query}",
      "keywords": ["youtube", "yt", "video"]
    }
  ]
}
```

#### C) Application Launcher Plugins

Plugins that launch specific applications:

```json
{
  "id": "dev-tools",
  "name": "Development Tools",
  "version": "1.0.0",
  "author": "Developer",
  "description": "Development tools",
  "keywords": ["dev", "code", "programming"],
  "actions": [
    {
      "id": "vscode",
      "name": "Visual Studio Code",
      "description": "Open VS Code",
      "command": "code",
      "keywords": ["vscode", "code", "editor"]
    },
    {
      "id": "notepad",
      "name": "Notepad++",
      "description": "Open Notepad++",
      "command": "notepad++",
      "keywords": ["notepad", "npp", "text"]
    }
  ]
}
```

### 4. Plugin Installation

#### Method 1: Manual Installation

1. **Copy plugin folder** to `%APPDATA%/rusearch/plugins/`
2. **Restart application**
3. **Enable plugin** from settings

#### Method 2: Install from GitHub

1. **Publish plugin** on GitHub
2. **Get raw URL** (e.g., `https://raw.githubusercontent.com/user/repo/main/plugin/manifest.json`)
3. **Use Settings → Plugins → Install** to enter URL

### 5. Plugin Development Tips

#### Keyword Strategy:

- Use **short and memorable** keywords
- Add **multiple language** keywords
- Use **abbreviations** (e.g., "calc" → "calculator")

#### Command Formats:

- **System commands**: `shutdown /s /t 0`
- **Web URLs**: `https://site.com/search?q={query}`
- **Application paths**: `notepad.exe` or full path
- **PowerShell commands**: `powershell -Command "Get-Process"`

## 🎨 Theme Development Guide

### 1. Create Theme JSON File

Create `my-theme.json` file:

```json
{
  "id": "my-theme",
  "name": "My Custom Theme",
  "version": "1.0.0",
  "author": "Your Name",
  "description": "Custom theme description",
  "css": "window {\n  background: linear-gradient(135deg, #ff6b6b 0%, #4ecdc4 100%);\n  border-radius: 20px;\n}\nbox {\n  background-color: rgba(255, 107, 107, 0.95);\n  border-radius: 15px;\n  padding: 8px;\n}\nentry {\n  color: #ffffff;\n  background: #4ecdc4;\n  border: 2px solid #45b7aa;\n  border-radius: 12px;\n  padding: 14px 18px;\n  font-size: 18px;\n  font-weight: 500;\n  min-height: 50px;\n}\nentry:focus {\n  border: 2px solid #7dd3c7;\n  background: #5dd1c3;\n}\nbutton {\n  background: #45b7aa;\n  color: white;\n  border: none;\n  border-radius: 8px;\n  padding: 8px 16px;\n  font-weight: 500;\n}\nbutton:hover {\n  background: #7dd3c7;\n}\nrow {\n  background: #4ecdc4;\n  border-radius: 8px;\n  padding: 12px;\n  margin: 4px 8px;\n  border: 1px solid #45b7aa;\n}\nrow:hover {\n  background: #5dd1c3;\n  border: 1px solid #7dd3c7;\n}\nrow:selected {\n  background: linear-gradient(135deg, #45b7aa 0%, #7dd3c7 100%);\n}\nrow:selected label {\n  color: white;\n}\nlabel {\n  color: #ffffff;\n}"
}
```

### 2. CSS Properties

#### Main Components:

- **`window`** - Main window background
- **`box`** - Content box
- **`entry`** - Search box
- **`button`** - Buttons
- **`row`** - Result rows
- **`label`** - Text labels

#### CSS Examples:

**Gradient Background:**

```css
window {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
}
```

**Dark Theme:**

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

**Colorful Theme:**

```css
window {
  background: linear-gradient(135deg, #ff6b6b 0%, #4ecdc4 100%);
}
entry {
  background: #4ecdc4;
  border: 2px solid #45b7aa;
}
```

### 3. Theme Installation

#### Method 1: Through Settings

1. **⚙️ Settings** → **🎨 Themes** tab
2. Click **⬇️ Download** button
3. **Enter JSON file URL**
4. **Theme installs automatically**

#### Method 2: Manual Installation

1. **Copy JSON file** to `%APPDATA%/rusearch/themes/` folder
2. **Restart application**
3. **Select theme** from settings

### 4. Theme Sharing

#### Share on GitHub:

1. **Create repository**
2. **Upload `theme.json` file**
3. **Get raw URL**
4. **Install via URL** from settings

#### Example Theme Repository:

```
my-rusearch-themes/
├── README.md
├── dark-purple.json
├── neon-green.json
└── sunset-orange.json
```

---

# 🇹🇷 Türkçe

## ✨ Özellikler

- ⚡ **Şimşek Hızında**: Maksimum performans için Rust ile yazılmış
- 🔍 **Bulanık Arama**: Akıllı alt dize eşleştirme ile uygulamaları hızlıca bulun
- 🌐 **Web Arama**: Eşleşen uygulama yoksa doğrudan web'de arama yapın
- 🎨 **Özelleştirilebilir Temalar**: CSS temaları ile görünümü kişiselleştirin
- 🔌 **Plugin Sistemi**: Özel pluginler ile işlevselliği genişletin
- 🔄 **Plugin Yenileme**: Uygulamayı yeniden başlatmadan pluginleri yeniden yükleyin
- ⌨️ **Global Hotkey**: Özelleştirilebilir klavye kısayolları ile her yerden erişin
- 💾 **Otomatik Önbellekleme**: Otomatik yenileme ile akıllı uygulama algılama
- 🎯 **Minimal UI**: Temiz, dikkat dağıtmayan arayüz
- 🚀 **Taşınabilir**: Kurulum gerektirmez
- 🏠 **Windows Installer**: Tek tıkla kurulum

## 📦 İndirme

### 🎯 Taşınabilir Sürüm (Önerilen)

- **Kurulum gerektirmez!**
- Zip'i çıkarın ve `rusearch.exe`'yi çalıştırın
- Tüm pluginler ve temalar dahil

[![İndir Taşınabilir](https://img.shields.io/badge/İndir-Taşınabilir-green?style=for-the-badge)](https://github.com/AqwozTheDeveloper/rusearch/releases)

### 🏠 Windows Installer

- Tek tıkla kurulum
- Başlat menüsü kısayolları
- Masaüstü kısayolu
- Otomatik kaldırıcı

[![İndir Installer](https://img.shields.io/badge/İndir-Installer-blue?style=for-the-badge)](https://github.com/AqwozTheDeveloper/rusearch/releases)

## 🚀 Hızlı Başlangıç

### Ön Gereksinimler

- Windows 10/11
- GTK3 Runtime (sürüm yapılarında otomatik dahil)

### Kurulum

1. [Releases](https://github.com/AqwozTheDeveloper/rusearch/releases) sayfasından en son sürümü indirin
2. `rusearch.exe`'yi tercih ettiğiniz konuma çıkarın
3. `rusearch.exe`'yi çalıştırın (Global hotkey için Administrator yetkisi gerekli)

### Kullanım

1. **Başlatma**: Bu hotkey kombinasyonlarından birini basın:
   - `Ctrl + Alt + K` (varsayılan)
   - `Alt + Space`
   - `Alt + Q`
   - `Ctrl + Shift + P`
2. **Arama**: Uygulamaları bulmak için yazın
3. **Gezinme**: Seçmek için ok tuşlarını kullanın
4. **Çalıştırma**: Başlatmak için Enter'a basın
5. **Kapatma**: Kapatmak için Escape'e basın veya dışarı tıklayın

## ⌨️ Hotkey'ler

| Hotkey         | Açıklama               |
| -------------- | ---------------------- |
| `Alt+Space`    | Ana pencereyi aç/kapat |
| `Ctrl+Alt+K`   | Ana pencereyi aç/kapat |
| `Alt+Q`        | Ana pencereyi aç/kapat |
| `Ctrl+Shift+P` | Ana pencereyi aç/kapat |
| `ESC`          | Pencereyi kapat        |
| `Enter`        | Seçili öğeyi çalıştır  |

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

## 🔌 Plugin Geliştirme Rehberi

### 1. Plugin Yapısı

Her plugin bir klasör içinde `manifest.json` dosyası içerir:

```
my-plugin/
├── manifest.json
└── (isteğe bağlı diğer dosyalar)
```

### 2. Manifest.json Formatı

```json
{
  "id": "my-plugin",
  "name": "My Custom Plugin",
  "version": "1.0.0",
  "author": "Your Name",
  "description": "Plugin açıklaması",
  "keywords": ["keyword1", "keyword2", "keyword3"],
  "actions": [
    {
      "id": "action1",
      "name": "Action Name",
      "description": "Action açıklaması",
      "command": "command-to-execute",
      "keywords": ["trigger1", "trigger2"]
    }
  ]
}
```

### 3. Plugin Türleri

#### A) Basit Komut Pluginleri

Sistem komutlarını çalıştıran pluginler:

```json
{
  "id": "system-commands",
  "name": "System Commands",
  "version": "1.0.0",
  "author": "Developer",
  "description": "Sistem komutları",
  "keywords": ["sys", "system", "cmd"],
  "actions": [
    {
      "id": "shutdown",
      "name": "Shutdown Computer",
      "description": "Bilgisayarı kapat",
      "command": "shutdown /s /t 0",
      "keywords": ["shutdown", "kapat", "off"]
    },
    {
      "id": "restart",
      "name": "Restart Computer",
      "description": "Bilgisayarı yeniden başlat",
      "command": "shutdown /r /t 0",
      "keywords": ["restart", "yeniden", "reboot"]
    }
  ]
}
```

#### B) Web Arama Pluginleri

Web sitelerinde arama yapan pluginler:

```json
{
  "id": "web-search",
  "name": "Web Search",
  "version": "1.0.0",
  "author": "Developer",
  "description": "Web arama",
  "keywords": ["web", "search", "google"],
  "actions": [
    {
      "id": "google-search",
      "name": "Google Search",
      "description": "Google'da ara",
      "command": "https://www.google.com/search?q={query}",
      "keywords": ["google", "g", "search"]
    },
    {
      "id": "youtube-search",
      "name": "YouTube Search",
      "description": "YouTube'da ara",
      "command": "https://www.youtube.com/results?search_query={query}",
      "keywords": ["youtube", "yt", "video"]
    }
  ]
}
```

#### C) Uygulama Başlatma Pluginleri

Belirli uygulamaları başlatan pluginler:

```json
{
  "id": "dev-tools",
  "name": "Development Tools",
  "version": "1.0.0",
  "author": "Developer",
  "description": "Geliştirme araçları",
  "keywords": ["dev", "code", "programming"],
  "actions": [
    {
      "id": "vscode",
      "name": "Visual Studio Code",
      "description": "VS Code'u aç",
      "command": "code",
      "keywords": ["vscode", "code", "editor"]
    },
    {
      "id": "notepad",
      "name": "Notepad++",
      "description": "Notepad++ aç",
      "command": "notepad++",
      "keywords": ["notepad", "npp", "text"]
    }
  ]
}
```

### 4. Plugin Kurulumu

#### Yöntem 1: Manuel Kurulum

1. **Plugin klasörünü** `%APPDATA%/rusearch/plugins/` klasörüne kopyala
2. **Uygulamayı yeniden başlat**
3. **Ayarlardan plugin'i etkinleştir**

#### Yöntem 2: GitHub'dan Kurulum

1. **Plugin'i GitHub'da yayınla**
2. **Raw URL'yi al** (örn: `https://raw.githubusercontent.com/user/repo/main/plugin/manifest.json`)
3. **Ayarlar → Plugins → Install** ile URL'yi gir

### 5. Plugin Geliştirme İpuçları

#### Keyword Stratejisi:

- **Kısa ve akılda kalıcı** keyword'ler kullan
- **Türkçe ve İngilizce** keyword'ler ekle
- **Kısaltmalar** kullan (örn: "calc" → "calculator")

#### Command Formatları:

- **Sistem komutları**: `shutdown /s /t 0`
- **Web URL'leri**: `https://site.com/search?q={query}`
- **Uygulama yolları**: `notepad.exe` veya tam yol
- **PowerShell komutları**: `powershell -Command "Get-Process"`

#### Örnek Plugin Koleksiyonu:

```
my-plugins/
├── system-tools/
│   └── manifest.json
├── web-search/
│   └── manifest.json
├── dev-tools/
│   └── manifest.json
└── entertainment/
    └── manifest.json
```

## 🎨 Tema Geliştirme Rehberi

### 1. Tema JSON Dosyası Oluştur

`my-theme.json` dosyası oluştur:

```json
{
  "id": "my-theme",
  "name": "My Custom Theme",
  "version": "1.0.0",
  "author": "Your Name",
  "description": "Özel tema açıklaması",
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

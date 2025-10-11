# 🚀 Rusearch  
**Fast and lightweight application launcher for Windows, built with Rust and GTK**  
**Rust ve GTK ile oluşturulmuş, Windows için hızlı ve hafif bir uygulama başlatıcısı**

---

> ⚠️ **If searching in Google or opening an app doesn't work, just restart Rusearch!**  
> Since it's in beta, there may be some bugs.  
>  
> ⚠️ **Eğer Google’da arama veya uygulama açma çalışmıyorsa, Rusearch’i yeniden başlat!**  
> Beta sürümde olduğundan bazı hatalar olabilir.

---

![Rust](https://img.shields.io/badge/Rust-1.70+-orange?style=for-the-badge&logo=rust)
![GTK](https://img.shields.io/badge/GTK-4.0-green?style=for-the-badge&logo=gtk)
![Windows](https://img.shields.io/badge/Windows-10%2B-blue?style=for-the-badge&logo=windows)
![License](https://img.shields.io/badge/License-MIT-green?style=for-the-badge)

---

## ✨ Features  
## ✨ Özellikler

- ⚡ **Lightning Fast** – Written in Rust for maximum performance  
- ⚡ **Yıldırım Hızında** – Maksimum performans için Rust ile yazıldı  
- 🔍 **Fuzzy Search** – Find apps quickly with intelligent substring matching  
- 🔍 **Akıllı Arama** – Uygulamaları akıllı eşleştirme ile hızlıca bul  
- 🌐 **Web Search** – Search Google directly if no app matches  
- 🌐 **Web Arama** – Eşleşen uygulama yoksa doğrudan Google’da ara  
- 🎨 **Customizable Themes** – Personalize with CSS themes  
- 🎨 **Tema Desteği** – CSS temalarıyla görünümü özelleştir  
- 🔌 **Plugin System** – Extend functionality easily  
- 🔌 **Eklenti Sistemi** – Kolayca yeni özellikler ekle  
- ⌨️ **Global Hotkeys** – Open anywhere  
- ⌨️ **Küresel Kısayollar** – Her yerden açılabilir  

---

## 📦 Download  
## 📦 İndir

### 🎯 Portable Version (Recommended)  
### 🎯 Taşınabilir Sürüm (Önerilen)

- No installation required  
- Kurulum gerektirmez  
- Extract zip and run `rusearch.exe`  
- Zip’i çıkar ve `rusearch.exe` dosyasını çalıştır  

[![Download Portable](https://img.shields.io/badge/Download-Portable-green?style=for-the-badge)](https://github.com/AqwozTheDeveloper/rusearch/releases)

---

### 🏠 Windows Installer  
### 🏠 Windows Kurulum Sürümü

- One-click installation  
- Tek tıkla kurulum  
- Start Menu + Desktop shortcut  
- Başlat menüsü ve masaüstü kısayolu  

[![Download Installer](https://img.shields.io/badge/Download-Installer-blue?style=for-the-badge)](https://github.com/AqwozTheDeveloper/rusearch/releases)

---

## 🚀 Quick Start  
## 🚀 Hızlı Başlangıç

### Prerequisites  
### Gereksinimler

- Windows 10/11  
- GTK3 Runtime (included)  

### Installation  
### Kurulum

1. Download latest release from [Releases](https://github.com/AqwozTheDeveloper/rusearch/releases)  
2. Extract and run `rusearch.exe`  
3. Administrator rights required for hotkeys  
   
1. [Releases](https://github.com/AqwozTheDeveloper/rusearch/releases) sayfasından son sürümü indir  
2. Dosyayı çıkar ve `rusearch.exe` dosyasını çalıştır  
3. Kısayollar için yönetici izni gerekebilir  

---

## ⌨️ Hotkeys  
## ⌨️ Kısayollar

| Hotkey         | Description            | Açıklama               |
| -------------- | ---------------------- | ---------------------- |
| `Alt+Space`    | Open/close window      | Pencereyi aç/kapat     |
| `Ctrl+Alt+K`   | Open/close window      | Pencereyi aç/kapat     |
| `Alt+Q`        | Open/close window      | Pencereyi aç/kapat     |
| `ESC`          | Close window           | Pencereyi kapat        |
| `Enter`        | Launch selected app    | Seçili uygulamayı aç   |

---

## 🔌 Plugins  
## 🔌 Eklentiler

### 🔢 Calculator  
Calculate expressions  
Matematiksel işlemleri yap:

```
calc 5+5
calc (10*2)
```

### 🔍 Web Search  
Search Google easily  
Google’da arama yap:

```
google rust tutorial
search how to code
```

### 🛠️ System Tools  
System commands  
Sistem araçları:

```
shutdown
restart
task manager
```

### 📺 YouTube Search  
Search on YouTube  
YouTube’da arama yap:

```
youtube rust tutorial
yt music playlist
```

---

## 🎨 Themes  
## 🎨 Temalar

### Built-in Themes  
### Yerleşik Temalar

- 🟣 Default (Purple Gradient)  
- 🌙 Dark Mode  
- 🖤 Modern Dark  
- 🔵 Custom Blue  
- 🟢 Custom Green  

### Theme Switching  
### Tema Değiştirme

1. Open app (`Alt+Space`)  
2. Go to **⚙️ Settings → 🎨 Themes**  
3. Select your theme  

1. Uygulamayı aç (`Alt+Space`)  
2. **⚙️ Ayarlar → 🎨 Temalar** sekmesine git  
3. İstediğin temayı seç  

---

## ⚙️ Settings  
## ⚙️ Ayarlar

- 🐛 Debug Terminal — Show console output  
- 🔔 System Tray Icon — Show in tray  
- 🚀 Auto Startup — Run on Windows start  
- 🎯 Hide on Focus Lost — Hide when unfocused  

- 🐛 Hata Konsolu — Terminal çıktısını göster  
- 🔔 Sistem Tepsisi — Tepsi simgesi göster  
- 🚀 Otomatik Başlat — Windows açılışında başlat  
- 🎯 Odak Kaybında Gizle — Pencere odak dışına çıkınca gizle  

---

## 🔧 Developer Setup  
## 🔧 Geliştirici Kurulumu

### Requirements  
### Gereksinimler

- Rust 1.70+  
- GTK 4.0+  
- Windows 10+  

### Build from Source  
### Kaynak Koddan Derleme

```bash
git clone https://github.com/AqwozTheDeveloper/rusearch.git
cd rusearch
cargo build --release
cargo run --release
```

---

## 📁 Project Structure  
## 📁 Proje Yapısı

```
rusearch/
├── src/
│   ├── main.rs
│   ├── plugins.rs
│   ├── themes.rs
│   ├── settings.rs
│   ├── plugins/
│   │   ├── calculator/
│   │   ├── web-search/
│   │   ├── system-tools/
│   │   └── youtube-search/
│   └── themes/
│       ├── custom-blue.json
│       └── custom-green.json
├── build.rs
├── installer.nsi
├── LICENSE.txt
└── README.md
```

---

## 🤝 Contributing  
## 🤝 Katkıda Bulunma

1. Fork the repo  
2. Create a feature branch  
3. Commit and push  
4. Open a pull request  

1. Depoyu forklayın  
2. Yeni bir özellik dalı oluşturun  
3. Commit atın ve gönderin  
4. Pull request açın  

---

## 📝 Changelog  
## 📝 Değişiklik Günlüğü

### v1.0.0 (2025-01-11)

- Initial release  
- First beta with themes and plugins  
- İlk sürüm (tema ve eklenti desteğiyle)  

---

## 📄 License  
## 📄 Lisans

Licensed under the **MIT License**.  
Bu proje **MIT Lisansı** altındadır.

---

## 🙏 Thanks  
## 🙏 Teşekkürler

- Rust ekibine — dil için  
- GTK ekibine — arayüz framework'ü için  
- NSIS ekibine — installer sistemi için  
- Ve tüm katkıda bulunanlara ❤️  

---

**⭐ If you like this project, give it a star!**  
**⭐ Projeyi beğendiysen bir yıldız bırak!**

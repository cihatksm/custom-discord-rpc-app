# Custom Discord RPC — React Native Windows Uygulaması

Discord Rich Presence'ı kolayca yönetmek için masaüstü uygulaması.  
**Tüm Discord RPC ayarları kullanıcı tarafından kişiselleştirilebilir.**

---

## 🚀 Kurulum

### Ön Gereksinimler
- **Node.js** 18+
- **Visual Studio 2022** (şu workload'larla):
  - .NET Desktop Development
  - Desktop development with C++
  - Universal Windows Platform development
- **Windows 10 SDK** (10.0.19041.0 veya üzeri)
- **Discord** masaüstü uygulaması (açık olmalı)

### Adımlar

```bash
# 1. app klasörüne girin
cd app

# 2. Bağımlılıkları yükleyin
npm install

# 3. Windows native projesini oluşturun
npx react-native-windows-init --overwrite

# 4. Uygulamayı başlatın
npx react-native run-windows
```

> **Not:** `react-native-windows-init` komutu Visual Studio `.sln` ve `.vcxproj` dosyalarını oluşturur. Bu olmadan Windows'da çalışmaz.

---

## ⚙️ Özelleştirilebilir Alanlar

Ayarlar sekmesinden aşağıdaki tüm alanları değiştirebilirsiniz:

| Alan | Açıklama |
|------|----------|
| **Client ID** | Discord Developer Portal'dan aldığınız uygulama ID'si |
| **Oyun Adı** | Discord profilinizde gösterilecek isim |
| **Büyük Resim Key** | Developer Portal → Rich Presence → Art Assets altındaki resim adı |
| **Ana Açıklama** | Büyük resmin altındaki ilk metin satırı |
| **URL** | Detay satırına tıklanınca gidilecek link |
| **Durum** | İkinci açıklama satırı |
| **Durum URL** | Durum satırına tıklanınca gidilecek link |
| **Başlangıç Tarihi** | "X zamandır oynuyor" sayacının başlangıcı |
| **Butonlar** | En fazla 2 adet tıklanabilir buton (label + URL) |

---

## 🔌 Nasıl Çalışır?

1. Discord'u açın ve **Ayarlar → Oyun Etkinliği** sayfasında "Oyun etkinliğini göster"in **açık** olduğundan emin olun
2. Uygulamayı başlatın
3. **Ayarlar** sekmesinden bilgilerinizi kişiselleştirin ve **Kaydet**'e basın
4. **Ana Sayfa** sekmesinden **Discord'a Bağlan**'a tıklayın
5. Discord profilinizde Rich Presence görünecektir!

---

## 🛠 Teknik Detaylar

- **Framework:** React Native 0.73 + react-native-windows
- **Discord RPC:** Node.js bağımlılığı olmadan, yerleşik WebSocket ile doğrudan RPC protokolü
- **Veri Saklama:** AsyncStorage ile tüm ayarlar kalıcı olarak kaydedilir
- **Port Tarama:** Discord'un RPC portu (6463–6472) otomatik taranır

---

## 📁 Proje Yapısı

```
app/
├── App.tsx                    # Ana uygulama (navigasyon)
├── index.js                   # Giriş noktası
├── package.json               # Bağımlılıklar
├── src/
│   ├── config/
│   │   └── defaults.ts        # Varsayılan ayarlar
│   ├── types/
│   │   └── config.ts          # TypeScript tip tanımları
│   ├── services/
│   │   ├── ConfigStorage.ts   # AsyncStorage ile ayar saklama
│   │   └── DiscordRPC.ts      # Discord RPC WebSocket servisi
│   ├── components/
│   │   ├── StatusCard.tsx      # Bağlantı durum kartı
│   │   ├── ActivityForm.tsx    # Aktivite düzenleme formu
│   │   └── ButtonEditor.tsx   # Buton ekleme/düzenleme
│   └── screens/
│       ├── HomeScreen.tsx      # Ana ekran (bağlan/kes)
│       └── SettingsScreen.tsx  # Ayarlar ekranı
└── windows/                   # npx react-native-windows-init ile oluşur
```

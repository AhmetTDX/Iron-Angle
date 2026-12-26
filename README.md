# Iron Angle

**Iron Angle**, Rust ve **GPUI (`0.3.0`, DirectX 11)** ile geliştirilmiş, **zırh açısı ve mermi sektirme (armor angling & ricochet)** mekaniklerine odaklanan 2.5D üstten bakışlı çevrimiçi tank arenası oyunudur.

## Özellikler
- **Gerçekçi Zırh & Sektirme Balistiği:**
  - 4 ayrı zırh yüzeyi: **Ön `105mm`**, **Yan `60mm`**, **Arka `32mm`** (arka isabetler `1.25x` kritik hasar).
  - Efektif zırh kalınlığı: $T_{\text{eff}} = \frac{T}{\cos(\theta)}$.
  - **Elmas Açı (35°–42°):** Ön zırhın efektif kalınlığı AP mermi delişini (`128mm`) geçer ve mermiyi sektirir.
  - **Oto-Sektirme (`64°+`):** Sıyırma açılarında mermi kıvılcımlarla fiziksel olarak seker; siper köşelerinden *sidescraping* ve duvarlardan `66°+` sekme atışları yapılabilir.
- **Oyun Modları:** **1v1 Düello**, **2v2 Takım** (takım seçimi + dost ateşi koruması), **Herkes Tek (FFA)** (6 kişiye kadar canlı skor tablosu ve son kalan kazanır).
- **Online Çok Oyunculu (UDP + TCP):**
  - `7777` portunda aynı anda hem **yerel UDP** (ücretsiz **playit.gg** UDP tünelleriyle tam uyumlu) hem **TCP WebSocket** desteği.
  - 6 haneli oda kodu ile **Oda Kur** / **Odaya Katıl**, boş slotları botla doldurma (`Kolay / Orta / Zor`), maç ortası bağlantı kopmasında bota devir.
- **2.5D GPUI Masaüstü İstemcisi:**
  - DirectX 11 tabanlı 2.5D derinlikli siperler, palet izleri, kıvılcım/duman efektleri, canlı **Zırh Açı Radarı**, izleyici kamerası (`Q`/`E`), tam ekran (`F11`) ve kopyala/yapıştır destekli Türkçe lobi.

## Proje Yapısı
```text
iron-angle-rs/
├── crates/
│   ├── game-core/    # Saf 60Hz simülasyon, balistik, bot AI ve ağ protokolü
│   ├── game-server/  # Tokio UDP + WebSocket çok oyunculu oda sunucusu
│   └── game-client/  # Yerel Windows GPUI 2.5D masaüstü istemcisi
```

## Kurulum & Çalıştırma

### Gereksinimler (Windows)
- [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- Visual Studio 2022 C++ Build Tools + Windows 10/11 SDK

### Derleme ve Çalıştırma
```powershell
# Testleri çalıştır
cargo test --workspace

# Optimize Release istemciyi başlat
cargo run --release -p game-client

# İsteğe bağlı bağımsız sunucu
cargo run --release -p game-server -- --bind 0.0.0.0:7777
```

## Kontroller
| Tuş | İşlev |
| --- | --- |
| `W` / `S` | İleri / Geri |
| `A` / `D` | Gövdeyi döndür (açı ver) |
| `Fare` | Kule nişan |
| `Sol Tık` / `Space` | Ateş |
| `T` | Taktik açı & sekme oku katmanı |
| `Q` / `E` | İzleyici kamerası değiştir (ölünce) |
| `F11` / `Alt+Enter` | Tam ekran aç/kapat |
| `R` | Yeni tur |

+++
title = "Crate haritası"
description = "Çalışma alanındaki crate'ler ve birbirlerine nasıl bağımlı oldukları."
weight = 1
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

CamCraft bir Cargo çalışma alanıdır. Her crate tek bir konuyu üstlenir.

| Crate | Paket | Görev |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Ağlar, dilimleme, 2D bölgeler, ağ onarımı |
| `crates/cl` | `camcraft-cl` | Kesici konumu (CL) hareket akışı |
| `crates/tools` | `camcraft-tools` | Alet kütüphanesi ve alet yasaları |
| `crates/motion` | `camcraft-motion` | Takım yolu üreteçleri: 2D, 3D, delme, çok eksenli, tornalama |
| `crates/sim` | `camcraft-sim` | Ham parça simülasyonu ve doğrulayıcı |
| `crates/simview` | `camcraft-simview` | Bağımsız `camcraft-sim` ikili dosyası: `cl`, bir CLFile'ın kesimini bir ham parça kutusu içinde yapar; `check`, son işlemciden çıkmış 3 eksenli bir G kodu dosyasını bir makine dosyasına, bir son işlemciye ve ham parçaya göre değerlendirir. `window` özelliği, bu denetimi programın yanında gösteren `camcraft-sim-window` ikili dosyasını ekler |
| `crates/post` | `camcraft-post` | `.cps` son işlemci motoru ve bağımsız `post` ikili dosyası |
| `crates/kernel` | `camcraft-kernel` | B-rep çekirdek ek yeri: ince bir `Kernel` trait'i (ilkel cisimler, boole işlemleri, öteleme, geçiş yüzeyleri, ölçme) ve aday motorları karşılaştıran test düzeneği |
| `crates/gcode` | `camcraft-gcode` | 3 eksenli frezeleme G kodunu (RS-274/NGC, ISO 6983) CL takım yollarına dönüştüren ayrıştırıcı |
| `crates/nclint` | `camcraft-nclint` | Son işlemciden çıkan G kodunu kumanda lehçesi kurallarına (kumanda kılavuzlarına atıf yapan JSON verisi) göre denetler; türlendirilmiş lint komutları ve `nclint` CLI ikili dosyası |
| `crates/pathkernel` | `camcraft-pathkernel` | Tek bir 2D yol planlayıcısının aşama türleri (bölge, kılavuz eğriler, yük denetimi, sıralama, bağlantı, giriş ve çıkış) ve bunların yasaları |
| `crates/gpu` | `camcraft-gpu` | Ekransız GPU hesaplama ek yeri: aygıt politikası, yetenek yoklaması, CPU'ya geri dönüş |
| `crates/i18n` | `camcraft-i18n` | Arayüz dilleri: katalog, ayrıştırıcısı ve `tr!` arama ek yeri |
| `crates/ui-kit` | `camcraft-ui-kit` | Kabuğun tasarım sistemi: tema belirteçleri ve dosyaları, kontrast denetimleri, `ui-kit-gallery` ikili dosyası |
| `crates/app` | `camcraft-app` | Flecs ECS dünyası üzerinde belge modeli, geri al/yinele destekli komutlar, operasyonlar, son işleme, `camcraft-cli` ikili dosyası ve MCP sunucusu |
| `crates/ui` | `camcraft-ui` | egui masaüstü arayüzü |
| `xtask` | `xtask` | Proje araç altyapısı: test kapıları, paketleme ve sürüm adımları |

`assets/` klasörü son işlemcileri (`assets/posts/*.cps`), makine tanımlarını (`assets/machines/*.mch`), UI simgelerini, yazı tiplerini ve temaları içerir. `testdata/` klasörü test modellerini içerir.

## Katmanlama

Katmanlama katıdır: **ui → app → flecs**. UI panelleri, bileşen öğeleri ve iletişim kutuları ECS dünyasına asla doğrudan dokunmaz; komutları kuyruğa alır ve yalnızca app katmanındaki komutlar ile sistemler ham Flecs çağrıları yapar. ECS bileşenleri tek bir yerde, `crates/app/src/schema.rs` dosyasında bildirilir ve başlangıçta her ikili dosya için kaydedilir.

## Kodun yapısı

- Kaynak dosyaları yaklaşık 400 satırın altında kalır; büyüyen bir dosya, alan sınırı boyunca bölünür. Son işlemci betikleri bunun dışındadır: bir `.cps` dosyası, son işlemci motorunun bütün olarak çalıştırdığı tek bir betiktir.
- Her modül tek satırlık bir köken açıklamasıyla başlar: neyi gerçekleştirdiği ve herkesin erişimine açık hangi yayından yola çıkılarak yazıldığı.
- Çekirdek kodda platforma özgü varsayım yoktur: aynı kaynak Windows, Linux ve macOS üzerinde derlenir.

## Asla çökme, parçaya asla istenmeden dalma

Projenin ilk kuralı: çıktı ya doğrudur ya da bir tanılama iletisiyle reddedilir. `unwrap()`, `expect()` ve `panic!()` testler dışında kullanılmaz; hatalar ele alınır veya yukarıya iletilir. Bozuk girdi (sıfır alanlı üçgenler, hasarlı STEP dosyaları, anlamsız toleranslar) çökme veya takılma değil, temiz bir hata verir. Bir çarpışma denetiminin veya simülasyonun güvensiz olarak işaretlediği her şey son işlemeyi engeller.

## Temiz oda

CamCraft, kullanıcının gördüğü davranışı (operasyon türleri, parametreler, iş akışı) açık belgelerden, G kodu standartlarından (RS-274, ISO 6983) ve talaşlı imalat el kitaplarından yararlanarak yeniden gerçekleştirir. Hiçbir satıcının kodu, metni, simgeleri, alet kütüphaneleri veya son işlemcileri okunmaz ya da kopyalanmaz; yeni takım yolu algoritmaları yayımlanmış teknik literatürden yola çıkılarak yazılır. Protokolün tamamı `AGENTS.md` dosyasındadır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

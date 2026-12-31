> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraft'ı başlatma: seçenekler ve ortam değişkenleri

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Tüm başlatma seçeneklerini ve tüm ortam değişkenlerini yazdırmak için `camcraft-ui --help` komutunu çalıştırın. Hiçbir pencere açılmaz. `camcraft-ui --version` sürümü yazdırır.

Bir seçenek `--option value` veya `--option=value` biçiminde yazılabilir. Bir seçenek, karşılık gelen ortam değişkeninden önceliklidir. Programın tanımadığı bir seçenek, o seçeneğin adını belirten bir hata verir. Bu durumda program başlamaz.

## Seçenekler

| Seçenek | Değer | Ortam değişkeni | Varsayılan | Ne yapar |
|---|---|---|---|---|
| `--help`, `-h` | yok | yok | kapalı | Yardım metnini yazdırır ve çıkar. |
| `--version` | yok | yok | kapalı | Sürümü yazdırır ve çıkar. |
| `--headless` | yok | yok | kapalı | Penceresiz çalıştırır: 3D görünümün kısa bir öz denetimi. Bir dosya verilirse çalıştırma o dosyayı açar ve örneğin yerine onu çizer; açılmayan bir dosya çalıştırmayı başarısız kılar. |
| `--ui` | `<name>` | yok | `egui` | Arayüzü seçer. Yalnızca `egui` vardır. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` veya `gl` | `CAMCRAFT_GPU_BACKEND` | otomatik | Önce bu grafik sistemini dener. |
| `--gpu` | bağdaştırıcı adının bir bölümü | `CAMCRAFT_GPU` | otomatik | Adında bu metin geçen grafik kartını kullanır. |
| `--mcp-port` | port numarası | `CAMCRAFT_MCP_PORT` | kapalı | Yapay zeka aracıları için MCP sunucusunu bu yerel portta açar. |
| `--mcp-idle-timeout` | tam saniye (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Canlı MCP istemcileri ve kimliği doğrulanmış UI bağlantısı istemcileri için boşta kalma süresi. `0`, boşta kalma nedeniyle süre dolmasını ve oturum devretme sınırını devre dışı bırakır. Belirteçsiz (token kullanmayan) bir `--mcp-port` oturumu, başka bir istemci bağlandığında 30 dakikadan sonra (veya daha uzunsa bu süreden sonra) yerini bırakır. Temiz bir kapatmadan önce ileti göndermiş, kuyruktaki bir istemci hâlâ bekliyor sayılır. UI bağlantısının hello iletisi için beş saniyelik son süre yine geçerlidir. |
| `--no-activate` | yok | yok | kapalı | Pencereyi gösterir ancak ön plan penceresi yapmaz. Odağın bulunduğu pencere odağı korur. |
| `--minimized` | yok | yok | kapalı | Pencere simge durumuna küçültülmüş olarak başlar. Odağı almaz ve başka hiçbir pencerenin üstünü kapatmaz. Bu seçenek `--no-activate` seçeneğini de etkinleştirir. |
| `--read-only` | yok | yok | kapalı | Proje dosyasını salt okunur açar. Save dosyanın üzerine yazmaz: kendi kopyanızı yazan Save As iletişim kutusunu açar. Başlık çubuğunda salt okunur olduğu belirtilir. Değişiklik yapılabilir. Bir model dosyası her zamanki gibi içe aktarılır. |

## Seçeneği olmayan ortam değişkenleri

| Değişken | Varsayılan | Ne yapar |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Günlüğün ne kadar ayrıntı yazacağı. `RUST_LOG` yedek değişkendir. |
| `CAMCRAFT_CONFIG_DIR` | kullanıcı ayarları klasörü | Son kullanılan dosyalar listesinin klasörü. |
| `CAMCRAFT_MACHINES` | kullanıcı verileri klasörü | Kullanıcı tezgah dosyalarının klasörü. |
| `CAMCRAFT_FIXTURES` | kullanıcı verileri klasörü | Kullanıcı bağlama aparatı kitaplığının klasörü. |
| `CAMCRAFT_THEMES` | programın yanındaki `assets/themes` | Tema dosyalarının bulunduğu klasör. |

Seçenek tablosu `crates/ui/src/cli_options.rs` dosyasındadır. Yardım metni de seçenek denetimi de bu tabloyu okur.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=tr&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=tr&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).

+++
title = "Windows sorun giderme"
description = "Başka bir grafik arka ucunu deneyin, donan bir bilgisayarı kontrol edin ve işe yarar bir sorun raporu hazırlayın."
weight = 6
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## Uygulama açılmıyor veya hemen kapanıyor

Başka bir grafik arka ucunu deneyin: bu, CamCraft'ın penceresini çizmek için kullandığı yoldur. CamCraft'ı kapatın, Windows kısayoluna sağ tıklayın, **Properties** öğesini seçin ve **Target** alanını düzenleyin. Yürütülebilir dosyanın yolunu tırnak içinde bırakın ve seçeneği kapanış tırnağından sonra ekleyin. Örneğin, yolu kendi kurulumunuzunkiyle değiştirerek:

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

**Apply** düğmesine tıklayın ve bu kısayolu başlatın. Her seferinde tek bir arka uç deneyin:

- `--gpu-backend vulkan`, Vulkan'ı kullanır. Tümleşik bir AMD bağdaştırıcısında CamCraft zaten Direct3D 12'den önce Vulkan'ı dener. Otomatik seçimde ekran kararırsa bu seçenekle başlayın.
- `--gpu-backend dx12`, Windows'un yerel grafik arayüzü olan Direct3D 12'yi kullanır. Harici bir ekran kartı ve hibrit bir dizüstü bilgisayar yine önce bu arka ucu dener.
- `--gpu-backend gl`, bir sürücü diğer arka uçlarla sorun yaşadığında yardımcı olabilecek başka bir grafik arayüzü olan OpenGL'i kullanır.

Bu seçenekler bir sürücüyü onarmaz ve bir arka ucun bilgisayarınızda çalışacağını garanti etmez. Hangilerinin başarıyla başladığını not edin. Otomatik seçime dönmek için seçeneği kaldırın. Adı belirtilen bir hata mesajı için [Sorun giderme](@/guide/reference/troubleshooting.md) sayfasına bakın.

## Tüm bilgisayar donuyor veya ekranda “karlanma” görülüyor

Donmuş bir masaüstü veya bozulmuş bir görüntü, CamCraft 3D görünümünü çizerken tetiklenen bir grafik sürücüsü veya donanım kilitlenmesine işaret edebilir. Bu, yalnızca CamCraft penceresinin kapanmasından farklıdır. Belirti tek başına arızalı parçayı belirleyemez. Bildirilen bir vakada, tümleşik Radeon grafikli bir masaüstü Ryzen 5 söz konusuydu; bu, benzer her bilgisayarda aynı sorunun olduğunu göstermez.

Test etmeden önce çalışmanızı kaydedin. Aşağıdaki kontrolleri sırayla, her seferinde tek bir şeyi değiştirerek deneyin:

1. Grafik donanımınıza ve Windows sürümünüze uyan en yeni uygun grafik sürücüsünü [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) veya [NVIDIA](https://www.nvidia.com/en-us/drivers/) sitesinden yükleyin. Yeniden başlatıp tekrar deneyin.
2. Tümleşik grafikler bilgisayarın ana RAM'ini paylaşır. BIOS'unuzda **XMP** veya **EXPO** bellek profili etkinse, standart RAM ayarlarıyla test etmek için onu kapatmayı deneyin. Geri yükleyebilmek için özgün ayarı not edin. Anakart **UMA Frame Buffer Size** seçeneğini sunuyorsa, olağan **Auto** ayarı başlangıç noktasıdır. Elle 2–4 GB ayırmayı yalnızca kart üreticisi bunu destekliyorsa ve yeterli RAM'iniz varsa deneyin; kullanılabilir seçenekler ve uygun boyutlar takılı RAM'e bağlıdır. Bu, teşhis amaçlı bir denemedir, donmaya karşı kanıtlanmış bir çözüm değildir. Grafik için RAM ayırır ve Windows'a daha az bellek bırakır. Bkz. [AMD'nin UMA kılavuzu](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. BIOS güncellemesi için bilgisayar veya anakart üreticisinin destek sayfasını kontrol edin. Tam modeliniz için o üreticinin talimatlarını izleyin ve güncelleme boyunca gücün kesilmemesini sağlayın.
4. CPU ve grafik sıcaklıklarını donanım üreticisinin sınır değerleriyle karşılaştırın. Sıcaklıklar bu sınırların üzerine çıkarsa testi durdurun. Soğutmayı kontrol edin ve bilgisayar kararsız kalmaya devam ederse donanım desteği alın.

## Bilgisayarın kendisini test etme

Önce çalışmanızı kaydedin ve diğer uygulamaları kapatın. Stres testleri kararsız bir bilgisayarı dondurabilir veya yeniden başlatabilir. Bu araçların kişisel kullanım için ücretsiz sürümleri vardır; teşhis seçenekleri olarak anılmışlardır, CamCraft tarafından onaylanmış değildirler:

| Araç | Neyi kontrol eder |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | USB sürücüden önyükleme yaptıktan sonra RAM'i test eder. USB kurulum talimatlarını izleyin; test imajını yazmak, seçilen USB sürücüyü siler. |
| [OCCT](https://www.ocbase.com/occt) | Sıcaklık izleme ile CPU, RAM ve grafik kararlılığını test eder. Her seferinde tek bir test çalıştırın. |
| [HWiNFO64](https://www.hwinfo.com/) | CPU ve grafik sıcaklıkları dahil donanım sensörlerini gösterir; kendisi bunlara stres testi uygulamaz. |

Bir testin başarıyla geçilmesi, her parçanın veya sürücünün sağlam olduğunu kanıtlamaz. Donan bir bilgisayarı aynı teste tekrar tekrar zorlamak yerine hataları ve sıcaklıkları not edin.

## Bize ne göndermelisiniz

CamCraft **sürümünü**, Windows sürümünüzü, hangi arka ucu denediğinizi ve hatanın oluştuğu adımı tam olarak belirtin. Yalnızca CamCraft'ın mı kapandığını yoksa tüm bilgisayarın mı yanıt vermez hale geldiğini söyleyin. Hata metnini ve paylaşabiliyorsanız sorunu yeniden oluşturan küçük bir projeyi ekleyin.

**Windows+R** tuşlarına basın, `dxdiag` yazın, **Enter** tuşuna basın ve ardından **Save All Information** öğesini seçin. Rapor, grafik donanımınızı ve sürücülerinizi açıklar. **PC name** bilgisini de içerir. Paylaşmadan önce raporu okuyun ve yayımlanmasını istemediğiniz kişisel bilgileri kaldırın.

CamCraft bir günlük dosyası tutar (`%APPDATA%\camcraft\camcraft.log`) ve aynı teşhis bilgilerini kendisini başlatan terminale de yazar. Her başlatma dosyaya ekleme yapar. Dosyayı bulmak için **Windows+R** tuşlarına basın, `%APPDATA%\camcraft` yazın ve **Enter** tuşuna basın.

Farklı bir grafik arka ucunu denemek için **Command Prompt** (`cmd.exe`) penceresini açın ve yürütülebilir dosyanızın yolunu kullanarak aşağıdakini çalıştırın:

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Sorunu yeniden oluşturun ve CamCraft'ı kapatın. Günlüğü paylaşmadan önce kişisel bilgi içerip içermediğini inceleyin. Tüm bilgisayarın donması, son mesajların yazılmasını engelleyebilir.

Raporu ve varsa günlüğü bir [GitHub issue](https://github.com/NeoTech/Camcraft/issues) açarak veya [CamCraft Discord](https://discord.gg/bBWjkAgX5) üzerinden gönderin. Oradaki bildirimler herkese açık olabilir.

## ARM üzerinde Windows ve sanal makineler

Windows sürümü bir x64 derlemesidir. ARM üzerindeki Windows 11 onu x64 öykünmesiyle çalıştırır; bu da ek yük getirir. Sanal makineler ayrıca Windows'a sundukları grafik bağdaştırıcılarına ve sürücülere bağlıdır.

Bildirilen bir Parallels ARM sanal makinesi, CamCraft'ı bir yazılım işleyicisi kullanarak çalıştırdı; bu işleyici çizimi CPU üzerinde yapar ve daha yavaştı. Bu, o kurulumdan bildirilen bir sonuçtur; diğer sanal makineler veya ARM bilgisayarlar için bir uyumluluk garantisi değildir. Raporunuza sanal makine ürününü, Windows sürümünü ve grafik bağdaştırıcısını ekleyin.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

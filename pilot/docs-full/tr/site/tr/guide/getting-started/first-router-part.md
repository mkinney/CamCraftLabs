+++
title = "İlk router parçanız"
description = "Sienci AltMill 4x4 (grblHAL) üzerinde levha malzemeden bir parça programlayın ve RichAuto DSP A11 atölye router'ları için çıktı hazırlayın."
weight = 5
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu kılavuz, levha malzemeye yönelik bir CNC router işini, ham parça kurulumundan kontrol edilmiş bir `.nc` dosyasına kadar CamCraft'ın **Sienci AltMill 4x4** makine profili ve yerleşik **grblHAL** post'u (`assets/posts/grblhal.cps`) ile adım adım anlatır; ayrıca el tipi **RichAuto DSP A11** router'ları için atölye notları içerir.

Depodaki eşlik eden proje: `examples/first-router-part.camproj` (`200 × 160 × 12 mm` levha ham parçanın üzerinde ortalanmış `140 × 100 × 12 mm` braket plakası). Projeyi uygulamada **Open** ile açabilir veya [CLI kılavuzu](@/guide/automate/cli.md) aracılığıyla arayüz olmadan çalıştırabilirsiniz:

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Adım adım anlatım: 2D teknik resimden router programına

Aşağıdaki bölümler, eşlik eden projedeki parçayı ayrıntılı olarak anlatır. Aynı adımlar, 2D teknik resimden kesimi yapılan her levha parça için genellenebilir:

1. **Levhayı ve makineyi hazırlayın.** Router makinenizi yükleyin (örneğin **Tormach 24R** veya **Sienci AltMill 4x4**), **Stock** sayfasında levhanızın kalınlığına ve ölçülerine uyan bir **Box** ham parça ayarlayın ve 2D DXF profilinizi ham parçanın üst yüzeyine içe aktarın.
2. **Dış hat kesimini tutma köprüleriyle yapın.** Dış profil zincirine bir **2D Contour** operasyonu ekleyin, düz bir parmak freze seçin (örneğin `EM-0400-2FL`) ve parçanın son pasoda levhaya bağlı kalması için **Passes** sekmesinde **Tab count**, **Tab width** ve **Tab height** değerlerini ayarlayın. `Tab count` değeri `0` değerinden büyük olduğunda tutma köprüleri etkindir; ayrı bir açma/kapama düğmesi yoktur. **Generate** düğmesine tıklayın ve görünüm penceresinde alet yolunu inceleyin.
3. **Post işlemi ve boş kesim.** Router kumandanız için G kodu dosyasını yazmak üzere **Post** düğmesine tıklayın. Malzemeyi kesmeden önce altlık tahtasının üzerinde mutlaka kuru bir boş kesim yapın.

## Tezgah, levha ham parça ve G54 köşesi

1. **Router profilini ve postu seçin.** Tezgah seçiciyi açın ve **Sienci AltMill 4x4** seçeneğini seçin (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, mil `1200–24000 RPM`). Post işlemciyi **grblHAL** (`grblhal.cps`) olarak ayarlayın. CamCraft'ın router tezgahlarını `mill` tezgah türü altında nasıl modellediği için [Tezgahlar](@/guide/check-and-post/machines.md) sayfasına bakın.
2. **Levha ham parçayı tanımlayın (`Setup > Stock`).** `140 × 100 × 12 mm` modelinin çevresinde `200 × 160 × 12 mm` boyutunda bir `Box` ham parça kullanın. Böylece dört kenarın tamamında, MDF altlık tahtanızın üstünde çevre bağlama pabuçları, pirinç vidalar veya çift taraflı bant için `30 mm` genişliğinde bir sabitleme kenarı kalır.
3. **Bağlama pabuçları bir kesimin yakınındaysa onları modelleyin.** CamCraft'ta router için henüz özel bir altlık tahtası, vakum tablası veya bağlama pabucu oluşturucu yoktur; fiziksel bağlama pabuçlarını bağlama aparatı olarak modelleyin ([İş parçası bağlama](@/guide/set-up/workholding.md) sayfasına bakın) veya geri çekme yüksekliğini bağlantı elemanı başlarının güvenli biçimde üzerinde tutun.
4. **Köşede bir iş parçası sıfır noktası ayarlayın (`G54`).** **Setup > Origin** bölümünde `G54` noktasını levha ham parçanın **ön sol üst köşesine** yerleştirin (belge koordinatlarında `X = -100`, `Y = -80`, `Z = 12`). Post edilen G kodunda (`G54`) her X/Y koordinatı `0..200 mm × 0..160 mm` aralığında pozitif kalır. Kesme derinlikleri levhanın üst yüzüne göre negatiftir: kontur `-12 mm` değerine ulaşır, matkap ise boydan boya çıkış için `-14.803 mm` değerine ulaşır (tam çapın `1 mm` ötesine, artı `118°` matkap ucu için `1.803 mm`, `12 mm` ham parçanın altında). Bu, levhanın üzerine oturan bir köşe Z dokunma plakası veya sıfırlama pulu ile uyumludur. WCS yönlendirmesi hakkında daha fazla bilgi için [Birimler ve koordinatlar](@/guide/reference/units-and-coordinates.md) sayfasına bakın.

## Alet seçimi (düz parmak freze ve matkap)

**Setup > Tools** bölümünü açın ve katalogdan iki kesici ekleyin:

- **Düz parmak freze (`EM-0600-4FL`):** `6 mm` çap, `0 mm` köşe radyüsü, `15 mm` kesici ağız boyu, `8 mm` sap çapı, `9500 RPM`, `1800 mm/min` ilerleme hızı. Düz uç, cep tabanının ve dış profilin kesimini aynı aletle yapar. Profil kesmeden önce kullanılabilir kesici ağız boyunu her zaman levha kalınlığıyla karşılaştırın: burada `15 mm` kesici ağız boyu `12 mm` levhayı payla geçer; oysa `18 mm` bir levha, daha kalın olan `8 mm` sapı kesilmemiş ham parça cidarına bastırır ve erişim reddine yol açar.
- **Matkap (`DR-0600`):** dört adet `Ø6.2 mm` köşe montaj deliği için `6 mm` helisel matkap (`18 mm` kesici ağız boyu, `7500 RPM`, `620 mm/min` ilerleme hızı). Helisel matkap, frezeleme kesimleri parçayı serbest bırakmadan önce boydan boya delikleri açar.

Kuru ahşap, MDF veya kontrplakta, post işlemcinin bol soğutma sıvısını (`M8`) açmaması için her operasyonda **Coolant = Off** ayarlayın. [Aletler](@/guide/set-up/tools.md) ve [Bağlamalar](@/guide/set-up/setups.md) sayfalarına bakın.

## Kesim sırası ve operasyonlar

Çevredeki levhanın en son kesime kadar parçayı rijit biçimde tutmaya devam etmesi için operasyonları içten dışa doğru sıralayın ([Operasyon sırası](@/guide/check-and-post/order-of-operations.md) ve [2D operasyonlar](@/guide/operations/operations-2d.md) sayfalarına bakın):

1. **`Drill1` (Drill sekmesi > Drill).** Levha henüz tamamen bütünken dört boydan boya deliği listeye almak için `router-part` üzerinde **Detect holes** düğmesine tıklayın. **Cycle** ayarını `Auto` olarak bırakın (`4 mm` gagalamalı delik delme adımı ayarlandığında `grblhal.cps`, talaş kırmalı `G73` gagalamalı delik delme çıktısı verir), **Clearance** (güvenlik mesafesi) ayarını `Top of stock + 15 mm`, **Retract** (geri çekme) ayarını `Top of stock + 5 mm` ve **Coolant = Off** olarak bırakın. Algılanan boydan boya delikler, `12 mm` ham parçanın altında tam çapın ötesine `1 mm` çıkışı (artı `118°` matkap ucu için `1.803 mm`) içerir: post edilen matkap dip derinliği `G54` içinde `-14.803 mm` olur (ilk delik için `G73 X53 Y50 Z-14.803 R0 Q4 F115`). Matkabı çalıştırmadan önce bu derinliği kontrol edin.
2. **`2D Pocket1` (2D sekmesi > Pocket).** `EM-0600-4FL` aletini kullanarak `50 × 30 × 4 mm` boyutundaki merkezi cebin taban yüzeyini seçin. `Waterline` stratejisini, **Entry = Helix** giriş ayarını (`1.2 mm` helis yarıçapı), `3 mm` yanal adımı, `2 mm` talaş derinliğini, `400 mm/min` dalma ilerlemesini ve **Coolant = Off** (soğutma sıvısı kapalı) ayarını kullanın.
3. **`2D Contour1` (2D sekmesi > Contour — en son, tutma köprüleriyle).** `Drill` -> `Pocket` -> `Contour` sırasının yalnızca bir manuel alet değişimi (`T1 M6` -> `T2 M6`) gerektirmesi için aynı `EM-0600-4FL` düz parmak frezeyi kullanarak `router-part` parçasının dış alt kenar zincirlerini seçin:
   - **Side = Outside** ayarını ve kesici düzeltmesi için **In computer** (`G40`) seçeneğini koruyun.
   - **Top** ayarını `Top of stock (0 mm)`, **Bottom** ayarını `Bottom of stock (0 mm)` ve **Stepdown** ayarını `4 mm` olarak belirleyin (üç derinlik pasosu: `-4`, `-8`, `-12 mm`).
   - **Passes** sekmesinde tutma köprülerini ayarlayın: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Son tam derinlik pasosunda kesici, çevredeki dört adet `8 mm` tutma köprüsünün üzerinden geçer; böylece bitmiş braket koparak kesici uca kapılmak yerine levhaya bağlı kalır.

## Simülasyon yapın, güvenlik mesafelerini kontrol edin ve `.nc` dosyasına post edin

**Simulate** düğmesine tıklayın, `Drill1` -> `2D Pocket1` -> `2D Contour1` boyunca ilerleyerek inceleyin ve **Deviate** görünümünü kontrol edin:

- Fazla kesme (gouge) sayısının `0` olduğunu doğrulayın ve çevredeki dört tutma köprüsünün dıştaki levha artığına bağlı kaldığını teyit edin.
- Keskin `90°` cep köşelerinin içinde küçük `3 mm` iç köşe yuvarlatmaları kesilmeden kalır (bu, `6 mm` çaplı yuvarlak parmak frezenin bıraktığı fazla malzemedir, fazla kesme (gouge) değildir).
- Hem kontur (`G54` içinde `-12 mm` Z) hem de matkabın boydan boya çıkışı (`-14.803 mm` Z: tam çapın `1 mm` ötesine, artı `12 mm` ham parçanın altında `1.803 mm` matkap ucu) için güvenlik mesafesini kontrol edin. Altlık tahtasının bu dalmaya izin verdiğini ve tüm vidaların ve diğer bağlantı elemanlarının, tam kesme derinlikleri boyunca matkap ve kontur yollarından uzak kaldığını doğrulayın.

`first-router-part.nc` dosyasını yazmak için (**grblHAL** seçiliyken) **Post** düğmesine tıklayın. Geçerli bir program `grblhal.cps` dosyasının metrik başlığıyla başlar, her `T<n> M6` öncesinde `G53 G0 Z0` ile yukarı kalkar, `G54` komutunu, `Drill1` için `G73` gagalamalı delik delmeyi, `2D Pocket1` için helisel girişi, `2D Contour1` için tutma köprülü çevre pasolarını çalıştırır ve `G53 G0 Z0` / `M30` ile düzgün biçimde biter (ve hiçbir `G43`, `G49` veya `%` satırı üretmez):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Sık karşılaşılan router retleri

Bir `.nc` dosyası yazılmadan önce birkaç güvenlik denetimi router işlerini korur ([Post işlemi ve doğrulama](@/guide/check-and-post/posting.md) ile [Ret başvurusu](@/guide/reference/refusals.md) sayfalarına bakın):

- **`G41` / `G42` kesici düzeltmesi:** `grblhal.cps`, Control (kumanda) veya Wear (aşınma) düzeltmesini reddeder ve mesajda bunu adıyla belirtir (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). **In computer** seçeneğini seçili bırakın.
- **Rijit kılavuz çekme (`G84`):** `grblhal.cps`, `G84` kılavuz çekme döngülerini reddeder (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Eksik güvenlik mesafesi veya geri çekme yükseklikleri / `AfterOperation::Home`:** `grblhal.cps`, güvenlik mesafesi veya geri çekme düzlemi belirtilmemiş bir operasyonu reddeder ve bir operasyondan sonraki `Home` eylemini de reddeder.
- **Mil devir sayısı sınırları:** `24000` üzerindeki (veya negatif/sonlu olmayan) RPM değerleri, `Sienci AltMill 4x4` mil aralığına göre reddedilir.
- **grblHAL'de problama:** problama operasyonları `grblhal.cps` tarafından reddedilir.
- **Sap erişimi ve tabla / bağlama aparatı çarpışmaları:** sapı kesici çapından daha kalın olan bir aletle yapılan ve kullanılabilir `flute_len` değerini aşan derin kesimler veya bağlama aparatlarıyla ya da Z sınırlarıyla çarpışan alet yolları doğrulamadan geçemez ve post işlemini engeller.

## RichAuto DSP A11 kullanan atölye routerları

CamCraft, **RichAuto DSP A11** için özel `richauto.cps` post işlemcisiyle birlikte gelir. Bu post metrik `.mmg` dosyaları yazar. Laguna ve Grizzly tezgah profilleri henüz sunulmuyor; routerınız için bir tezgah dosyası yapılandırın ve kontrol edin. Yukarıdaki grblHAL programı bir RichAuto programı değildir.

RichAuto postu varsayılan olarak program başına bir alet kullanır. Bir program içinde manuel alet değişimi için `ReadT` post seçeneği, Read T olarak ayarlanmış bir el kumandası ve manuel alet değişimlerini belirten bir tezgah dosyası gerekir. Herkese açık RichAuto DSP A11 OEM kullanım kılavuzlarındaki şu kumanda hazırlama uygulamalarını izleyin:

- **USB bellek biçimlendirme (`FAT16` / `FAT32`) ve `8.3` dosya adları:** USB belleği **`FAT32`** (veya `FAT16`) olarak biçimlendirin (genellikle en güvenilir olanlar `2–8 GB` belleklerdir; exFAT veya NTFS kullanmayın) ve her dosyayı boşluksuz, büyük harfli ASCII karakterlerle, katı **`8.3`** kuralına uygun olarak adlandırın (örneğin `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). USB bağlantı kopmaları kesim ortasında hareketi durdurmasın diye, birkaç yüz kilobayttan büyük programları başlat tuşuna basmadan önce `U-Disk` üzerinden dahili DSP belleğine (`512 MB`) kopyalayın.
- **`G Code Setup` ayarlarını doğrulayın (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - **`AbsCntr = Off`** ayarlayın; böylece `I`/`J` değerleri mutlak merkez koordinatları olarak yorumlanmak yerine artımlı yay merkezleri (`I`/`J`, `G91.1` ile uyumlu) kullanılır. Mutlak yorumlama, küçük yayları geniş dairelere dönüştürerek bozar.
  - Ham parçayı kesmeden önce `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` ve `Ign G40` ayarlarını routerınızın kablolamasına göre kontrol edin.
- **Z dokunma pulunuzu kalibre edin (`C.A.D Thickness`):** Alüminyum veya pirinç dokunma pulunun yüksekliğini kumpasla milimetre cinsinden ölçün ve tam olarak bu değeri **`MENU -> Machine Setup -> C.A.D Thickness`** bölümüne kaydedin. X ve Y eksenlerini levhanızın ön sol köşesine (`G54` `(0, 0)`) jog ile götürün ve X/Y iş parçası orijinini ayarlamak için **`XY→0`** tuşuna basın. **`ORIGIN/OK`** mevcut iş parçası orijinine geri döner; orijini ayarlamaz. [RichAuto A11 OEM kılavuzu, bölüm 2.3 ve 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf) kaynağına bakın. Pulu kesici ucun altında levha yüzeyine düz olarak yerleştirin (gerekiyorsa topraklama klipsini takın) ve Z eksenini otomatik sıfırlamak için **`ON/OFF + MENU`** tuşlarına basın (veya kağıtla yoklayarak Z eksenini elle sıfırlayın).
- **Varsayılan post ayarlarıyla her kesici uç için bir `.mmg` dosyası kullanın.** CamCraft'ta diğer aletin operasyonlarını bastırın, RichAuto DSP A11 postunu seçin ve her kesici için bir **tek aletli** dosya post edin: `DR-0600` için `DRILL1.MMG`, ardından `EM-0600-4FL` için `MILL1.MMG`. İş parçasının üzerinde bir **boş kesim** yapmadan önce, programı ve el kumandası ayarlarını amaçlanan iş parçası orijini ve güvenlik mesafesi açısından kontrol edin. Tek bir program içinde manuel alet değişimi koşulları yukarıda belirtilmiştir.

## Ekran görüntüsü kontrol listesi

Arayüz penceresi olmadan (headless) arayüz görüntüsü alma özelliği mevcuttur. Aşağıdaki kılavuz görsellerinin henüz alınması ve kontrol edilmesi gerekiyor:

- Ham parça kutusu (`200 × 160 × 12 mm`), braket modeli ve ön sol `G54` orijini
- Merkezi cebin içinde `2D Pocket1` helisel rampası ve eş merkezli waterline pasoları
- Son pasoda dört adet `8 mm` tutma köprüsünü gösteren `2D Contour1` çevre yolu
- Bitmiş, tutma köprülü braketin `Simulate` + `Deviate` malzeme kaldırma görünümü

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

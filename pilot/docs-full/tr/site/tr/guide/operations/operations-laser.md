+++
title = "Lazer kesimi"
description = "Laser Profile operasyonu: kerf, kesim yönü, giriş ve çıkış yolları, tutma köprüleri, güç, gerektirdiği lazer kesici ve en sık karşılaşacağınız retler."
weight = 8
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki **Laser** grubunun tek türü olan **Lazer profil** için başvuru sayfasıdır. Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okumak](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm (inç belgesinde inç), ilerlemeler mm/min (in/min), süreler saniye, güç ise lazer kaynağının maksimumunun yüzdesi olarak verilir.

Mavi, operasyon hareketini; gri, iş parçasını gösterir. Şema, üretilmiş bir NC yolu değildir ve ölçekli değildir.

## Makine, alet ve post işlemci

**Lazer kesici.** Laser Profile, makinesi bir lazer kesici olan bir kurulum gerektirir (makine türü `laser`, bkz. [Makineler](@/guide/check-and-post/machines.md)).

**Lazer kafası.** Alet bir **Laser head** olup çapı kerf genişliğidir. Başlangıç kataloğunda `LZ-KERF-020` (0.2 mm kerf) bulunur. Başka bir alet türü reddedilir ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (lazer profili başka bir aleti değil, lazer kafasını bağlar - çapı kerf genişliğidir)).

**Grbl 1.1 Laser post işlemcisi.** Programla gelen `Grbl laser cutter (template)` makine şablonu (**Laser cutting** makine modu) `Grbl 1.1 Laser` post işlemcisini belirtir ve bir lazer kesiciye atanan tek post işlemci budur. Her kesim için delme noktasına bir hızlı hareket, sabit güçte bir delme (`M3` ve delme süresi kadar `G4` bekleme süresi; delme süresi 0 ise bekleme yoktur), ardından dinamik güçte kesim (`M4`) ve sonraki hızlı hareketten önce `M5` yazar. S sözcüğü güçtür: `maxPower` post seçeneğini değiştirmediğiniz sürece tam güç S1000 değeridir. Program başlığı, çalıştırmadan önce kumandada `$32=1` (lazer modu) ayarını yapmanızı ve `$30` ayarını bu değere getirmenizi söyler.

Post işlemci şunları adını belirterek reddeder: lazer gücü olmayan bir bölüm (frezeleme, plazma veya su jeti yolu), lazer kesici olmayan bir makine, devir sayısı, soğutma sıvısı, **In control** düzeltme (G41/G42), Z değiştiren bir kesim, hazır döngü ve belirtilen eksen hareket mesafesinin dışında bir kesim. Lazer kesicide farklı bir post işlemci, adı belirtilerek reddedilir. Ham parça simülasyonu lazerle malzeme kaldırmayı değerlendirmez.

## Lazer profil

{{ <icon name="op-laser-profile" /> }} ![Işının önce deliği içindeki bir delme noktasından, ardından plaka ana hattını firedeki bir delme noktasından kesişinin üstten görünümü.](../../../operation-paths.svg#LaserProfile)

**Amaç:** lazer ışınıyla düz sacdan parça kesmek: her kontur için bir boydan boya kesim; kerf fire tarafına ötelenir, giriş yolları firede başlar ve delikler, parçayı serbest bırakan dış hattan önce kesilir. Kesim, [Waterjet Profile](@/guide/operations/operations-waterjet.md) ile aynı kurallara uyar.

**Seçimler:** Geometry sekmesinde, kesilecek kapalı konturlar ve açık yollar. Seçim yapılmazsa modelin boydan boya silüetini keser. Yerleştirilmiş bir DXF profilinin tamamı da kaynak olarak kullanılabilir: eskizin her zinciri yerleşimine göre okunur, kerf fire tarafında durur (dış hattın dışında, deliğin içinde) ve önce delikler kesilir. Geçerli olmayan bir halka, adı belirtilerek reddedilir. Bir DXF profilinden seçilen zincirler ise yine adı belirtilerek reddedilir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Kerf genişliği | Lazer kafası: lazer kafasının çapı |
| Geometri | Düzeltme | Bilgisayarda (ötelenmiş yol); veya kumandada (G41/G42) |
| Geometri | Yön | Dış CW, delikler CCW; veya Ters: dış CCW, delikler CW |
| Geometri | Açık yol tarafı | Merkez çizgisi üzerinde |
| Geometri | Yayları doğru parçaları olarak gönder | kapalı (açıkken doğru toleransı 0.01) |
| Yükseklikler | Güvenlik mesafesi (ışın kapalı) / Sacın üstü / Sacın altı | kurulumdan |
| Paso sayısı | Tutma köprüleriyle tut | kapalı |
| Giriş hareketi / Çıkış hareketi | Giriş/çıkış yolu şekli | Yay |
| Giriş hareketi / Çıkış hareketi | Giriş yolu uzunluğu / Çıkış yolu uzunluğu | 2 / 1 |
| İlerleme hızları | Kesim ilerlemesi | 600 |
| İlerleme hızları | Güç | 50 % |
| İlerleme hızları | Delme süresi | 0.5 |

**Kerf.** Yol, ışın merkezidir: her kesme hareketi parçadan fire tarafında kerfin yarısı kadar uzakta durur. Sacın üst yüzeyinde tek bir boydan boya kesim yapılır; derinlik kademesi yoktur.

**Tutma köprüleri.** **Hold with tabs**, parçayı sacda tutan **Tab width** genişliğinde kesilmemiş boşluklar bırakır. **Automatic tabs**, her dış konturun çevresine, keskin köşelerden uzak olacak şekilde, belirli sayıda köprüyü ya da her aralıkta bir köprüyü eşit olarak yerleştirir. Aralık verildiğinde iki köprü arasındaki hiçbir kesim bu aralıktan uzun olmaz: bir köprünün bir köşeden uzaklaştırılması gerekirse CamCraft bir köprü daha ekler. Bir köprü konumu, kendi X, Y noktasına en yakın konturu tutar. Bir kontur geçersiz kılması, noktasına en yakın kontura kendi otomatik köprülerini verir ya da hiç köprü vermez. **Suppress an automatic tab** (Passes sekmesi), verdiğiniz bir noktaya en yakın otomatik köprüyü, köprü genişliği artı kerf yarıçapı içinde kalıyorsa, çıkarır; diğer köprüler yerlerini korur. Hiçbir otomatik köprüyü belirtmeyen bir nokta ya da aynı köprüyü belirten iki nokta adı belirtilerek reddedilir. MCP `edit_operation`, listeyi `{"tabs": {"suppress": [[x, y]]}}` ile ayarlar. **Automatic tabs start offset** (Passes sekmesi), her konturun ilk otomatik köprüsünü en uzun kenarının ortasından kesim boyunca bu kadar kaydırır; diğerleri onu izler, sayı aynı kalır ve kaydırma konturun çevresinde başa döner. 0 (varsayılan), köprüleri her zaman oldukları yere yerleştirir. MCP `edit_operation` bunu `{"tabs": {"start_offset": 10}}` ile ayarlar.

**Köşe ilmekleri ve aşırı kesim.** [Plasma Profile](@/guide/operations/operations-plasma.md) operasyonunda olduğu gibi, kesimi belirtilen bir açı kadar veya daha fazla döndüren bir dış köşe, firede üçgen veya yay ilmeği alabilir; **aşırı kesim** ise her kapalı konturu başlangıç noktasının ötesine kadar kesmeye devam eder. Bunlar MCP üzerinden ayarlanır (`corner_loops` ve `overcut`), **In control** düzeltme ile reddedilir ve kerf ile birlikte parçaya ve komşularına göre değerlendirilir. Yeri olmayan bir ilmek kısaltılır ya da adı belirtilerek reddedilir.

**Güç.** Güç, kaynağın maksimumunun yüzdesidir: 0 değerinden büyük ve en fazla 100. Girilen güç bu aralığın dışındaysa sayfa bunu bildirir ve komut bu gücü reddeder.

**İlerlemeler.** Gücü ve ilerlemeyi, malzeme ve sac kalınlığı için kaynağın kesim verilerinden alarak belirtin. Varsayılan değerler yalnızca bir başlangıçtır.

**Sık görülen retler:** "laser profile: no contour to cut" (lazer profili: kesilecek kontur yok); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (lazer profili: güç sıfırdan büyük olmalı ve kaynağın maksimumunun yüzde yüzünü aşmamalıdır); "laser profile: the kerf width must be a positive number (it is ...)" (lazer profili: kerf genişliği pozitif bir sayı olmalıdır); "laser profile: the sheet's bottom (...) stands above its top (...)" (lazer profili: sacın alt yüzeyi üst yüzeyinin üzerinde).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

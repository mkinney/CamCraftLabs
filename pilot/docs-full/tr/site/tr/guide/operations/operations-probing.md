+++
title = "Tarama"
description = "Probe operasyonu: neleri bulduğu, ayarları ve varsayılan değerleri, programa ne yazdığı ve tarama ucunu koruyan önlemler."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridinin **Drilling** grubundaki **Probe** için başvuru sayfasıdır. Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okuma](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm (inç belgesinde inç), ilerlemeler mm/min (in/min) olarak verilir.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

## Probe

<!-- catalog:examples:start -->
**Örnek vakalar**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Bir yüzeye yaklaşan, ölçen ve geri çekilen bir tarama sisteminin görünümü.](../../../operation-paths.svg#Probe)

**Amaç:** milde takılı dokunmalı tarama sistemiyle parçayı makine üzerinde ölçmek ve ardından ya bulduğu değerden bir iş parçası sıfır noktası ayarlamak ya da parçayı modele göre kontrol etmek. Hiçbir kesim yapmaz ve ham parçadan malzeme kaldırmaz.

**Alet.** Dokunmalı tarama sistemi; başka her şey reddedilir: "a probe operation mounts a touch probe, not a ..." (tarama operasyonuna dokunmalı tarama sistemi takılır, ... değil). Tarama ucu bilyesinin çapı, aletin çapıdır.

**Seçimler.** Geometry sekmesinde seçilen tek bir geometrik unsur operasyonun başlangıç değerlerini belirler; seçim modu, yönleri ve beklenen teması yazar ve tek bir geri alma bunu geri alır:

- düz bir yüzey: dışa doğru normaline karşı bir **Face** dokunması;
- düz bir kenar: altındaki yan yüzeyde bir **Edge** dokunması;
- bir köşe: bir **Outside corner**, bir X dokunması ve bir Y dokunması;
- yuvarlak dikey bir cidar veya ağız kenarı: bir **Bore centre** veya **Boss centre**.

Tarama sisteminin güvenilir biçimde dokunamayacağı şeyler reddedilir: "the picked face is not planar - a face touch needs a flat face" (seçilen yüzey düzlemsel değil - yüzey dokunması düz bir yüzey gerektirir); "the picked face looks down - the stylus only descends in Z; probe it from a side" (seçilen yüzey aşağı bakıyor - tarama ucu Z ekseninde yalnızca aşağı doğru dokunur; onu yandan tarayın); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (seçilen yüzey X, Y ve Z yönlerinden sapıyor - tarama sistemi bir eksen boyunca dokunur); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (seçilen cidar dikey değil (koni, yuvarlatma veya eğik cidar) - delik veya çıkıntı merkezi dikey yuvarlak bir cidarda bulunur).

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Bulunacak öğe | Yüzey (Kenar, Dış köşe, Delik merkezi, Çıkıntı merkezi, Dikdörtgen çıkıntı / perde, Dikdörtgen cep / yiv) |
| Geometri | Dokunma yönü | -Z (köşe: X ve Y dokunma yönleri, Y için +Y) |
| Geometri | Yarıçap (delik / çıkıntı) | 10 |
| Geometri | X yönünde uzunluk / Y yönünde genişlik (dikdörtgen) | 0 / 0 (0 o ekseni atlar) |
| Geometri | Beklenen temas X / Y / Z | 0, 0, 0 (seçim bunu ayarlar) |
| Yükseklikler | Güvenlik mesafesi (güvenli düzlem) | Ham parça üstünün 25 yukarısı |
| Paso sayısı | Yaklaşma güvenlik mesafesi | 5 |
| Paso sayısı | Tarama mesafesi | 1 |
| Paso sayısı | Geri çekilme | 1 |
| Paso sayısı | Kenarın altındaki derinlik / Köşeden içeri mesafe | 3 / 5 |
| İlerleme hızları | Arama ilerleme hızı / Ölçme ilerleme hızı | 300 / 30 |
| Tezgah | Sonuç | Set G54 (Report and stop, Set G54 ila G59) |
| Tezgah | Tolerans | 0.5 |

Her dokunma; hızlı bir arama, bir geri çekilme ve yavaş bir ölçme taramasından oluşur; merkez, karşılıklı cidar dokunmalarının ortalamasıdır. Bir **dikdörtgen çıkıntıya** (veya perdeye) dışarıdan içeriye doğru, X boyunca iki ve Y boyunca iki dokunma yapılır; bir **dikdörtgen cebe** (veya yive) merkezinden girilir ve dışarıya doğru dokunulur. 0 boyutu o ekseni atlar; bu nedenle bir perde veya yiv yalnızca tek eksende taranır. Dikdörtgen, taranan her eksende boyut hatasını da verir: iki tetiklenme arasındaki mesafeden nominal mesafe çıkarılır (tarama ucu bilyesinin etkisi birbirini götürür). Pozitif değer, daha büyük bir unsur demektir. Boyut hatası yalnızca raporlanır; **Tolerance** merkeze uygulanır. **Probe distance** bir hedef değil, beklenen temasın ötesindeki arama sınırıdır: tarama sistemi dokunduğu yerde durur ve o sınıra kadar hiçbir tetiklenme olmazsa alarm verir.

**Ne yazar.** Post işlemci her dokunmayı bir tarama (skip) hareketi olarak, geri çekilmeyi tarama ucunun tetiklendiği yerden başlayan artımlı bir hareket olarak ve dokunmalar arasındaki hareketleri beklenmedik bir temasta duran korumalı hareketler olarak yazar. Ardından sonuç gelir: **Set G54..G59** ile bulunan konum o iş parçası sıfır noktasına yazılır; **Report and stop** ile hiçbir şey ayarlanmaz. Her iki durumda da, modelden **Tolerance** değerinden daha uzakta bulunan bir konum programı bir mesajla durdurur ve hiçbir şey bulamayan bir dokunma alarm verir.

**Bir Tormach (PathPilot) programının bildirdiği değerler.** Tüm değerler programın birimindedir (G20 programında inç, G21 programında mm). Her değerin durum ekranında birimi belirten bir `DEBUG` satırı vardır; program bunun için durmaz.

| Parametre | Bulunacak öğe | Değer |
|---|---|---|
| `#190`, `#191` | her mod | bulunan her eksenin sapması, X, Y, Z sırasıyla: bulunan konum eksi beklenen konum. Delik veya çıkıntı, merkez hatasını X'te (`#190`) ve Y'de (`#191`) verir |
| `#192` | Delik merkezi, Çıkıntı merkezi, X ve Y'de taranan bir dikdörtgen | X çapı (veya boyutu) hatası: X temasları arasında ölçülen çap eksi **Radius** değerinin iki katı; dikdörtgende ise ölçülen uzunluk eksi **Length in X** |
| `#193` | Delik merkezi, Çıkıntı merkezi, X ve Y'de taranan bir dikdörtgen | Y çapı (veya boyutu) hatası, Y temasları için aynısı |

Pozitif bir çap hatası, nominal ölçüsünden büyük bir delik veya çıkıntı demektir. Çap, karşılıklı iki tetikleme arasındaki mesafe artı tarama ucu bilyasının çapı (delik) veya eksi bu çaptır (çıkıntı). Bilya çapı, tarama sistemi aletinin çapıdır. Çap hatası yalnızca raporlanır: ona tolerans uygulanmaz ve hiçbir zaman bir iş parçası sıfır noktasını değiştirmez. Dikdörtgenin boyut hatası, karşılıklı iki teması için aynı değerdir ve onun `DEBUG` satırında da `DIA ERROR` yazar. Yalnızca bir eksende taranan bir dikdörtgenin (ince duvar veya yiv) bulunan tek bir ekseni vardır: sapması `#190`, boyut hatası ise `#191` olur.

Fanuc, Haas, Sinumerik, Mazak, Doosan DNM ve Tormach post işlemcileri tarama sistemi hareketlerini yazar. Heidenhain ve Carvera post işlemcileri tarama sistemiyle ölçümü reddeder. Tarama sistemi hareketi yazamayan bir post betiği, adı belirtilerek reddedilir ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (tarama: bu post betiği onProbeMove tanımlamıyor; tarama (atlama) hareketi yazamadığı için tarama sistemi operasyonu reddedildi)). Tormach post işlemcisi bir deliğin, bir çıkıntının ve bir dikdörtgenin boyut hatalarını raporlar. Diğer post işlemcileri yalnızca merkezi ayarlar veya kontrol eder.

**Korumalar.**

- Her tarama ucu hareketi modele göre değerlendirilir: beklenen temastan önce veya sonra herhangi bir yerde parçaya kendi yarıçapından daha yakın bir mesafeye gelen bir bilya, malzemenin içinden sürülen bir tarama ucu demektir; parçayı oyma (istenmeyen kesme) olarak işaretlenir ve post işlemi engellenir. Modellenmişse, tarama ucunun yukarısında yer alan tarama sistemi gövdesi de değerlendirilir.
- 2 mm'nin üzerindeki bir tarama sistemi mesafesi işaretlenir ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (belirtilen harekette tarama sistemi mesafesi: arama, beklenen temasın o kadar ötesine, yani tarama ucunun güvenle aşabileceği mesafenin ötesine geçebilir (post işlemi engellenmez))).

**Sık görülen ret mesajları:** "the back-off must not exceed the approach clearance" (geri çekilme, yaklaşma güvenlik mesafesini aşmamalıdır); "probe feeds must be positive and the measuring feed no faster than the seek" (tarama sistemi ilerleme hızları pozitif olmalı ve ölçme ilerlemesi arama ilerlemesinden hızlı olmamalıdır); "an edge is probed along X or Y, not Z" (bir kenar Z boyunca değil, X veya Y boyunca taranır); "a corner takes one X touch and one Y touch" (bir köşe, bir X teması ve bir Y teması alır); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (belirtilen yarıçaptaki delikte tarama ucu bilyası ve geri çekilmesi için yer yok); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (dikdörtgen çıkıntı veya cep için X'te veya Y'de bir boyut gerekir (sıfır değeri bir ekseni atlar)); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (X'te belirtilen genişlikteki cepte tarama ucu bilyası ve geri çekilmesi için yer yok); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (güvenli düzlem Z, taranan özelliğin üstünü tarama ucu bilyası ve yaklaşma kadar aşmıyor); "the probe tolerance must be positive" (tarama sistemi toleransı pozitif olmalıdır); "the work offset to set must be one of G54..G59" (ayarlanacak iş parçası sıfır noktası, izin verilen aralıktakilerden biri olmalıdır).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

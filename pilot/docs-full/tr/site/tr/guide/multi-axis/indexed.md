+++
title = "İndeksli işleme: 3+1 ve 3+2"
description = "Döner ekseni sabit bir açıya döndürün, ardından sıradan 3 eksenli operasyonlarla kesim yapın."
weight = 2
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

İndeksli işlemede alet kesim yaparken döner eksenler hareketsiz kalır. Alet veya parça tüm operasyon boyunca tek bir yönelimde tutulur; böylece kesimin kendisi sıradan 3 eksenli bir iştir. Bunu tek bir bağlamada bir parçanın birkaç yüzeyi için, eğik bir yüzeye erişmek için ve derin unsurlarda daha kısa aletler kullanmak için kullanın.

CamCraft'ta her iki tür için tek bir denetim vardır: düzlemsel bir operasyondaki **Tilted plane (3+2)** grubu. Bu ayrı bir makine modu değildir.

## Ayarlama

1. İhtiyacınız olan döner eksene sahip bir makine dosyası bağlayın ([birlikte gelenler listesine](@/guide/multi-axis/_index.md) bakın).
2. Düzlemsel bir operasyon ekleyin. Şunlar eğmeyi kabul eder: Satıh Frezeleme, 2D Kontur, 2D Cep, Yiv, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Pah ve Circular. Delme, 3D ve çok eksenli operasyonlar, tornalama, Dönüşlü Frezeleme Yiv, Tarama Sistemi ve Plasma eğme taşımaz.
3. Operasyonun özelliklerinde **Tilted plane (3+2)** kutusunu işaretleyin. **Tool axis A** ve **Tool axis B** değerlerini (derece) ve **Plane origin** X, Y ve Z değerlerini (kesim düzleminin sabitlendiği nokta, dünya koordinatlarında mm) ayarlayın. Komut oluşturulurken A -90..90, B ise -180..180 ile sınırlıdır; bunların dışındaki her değer reddedilir. C makineye bırakılır.
4. Operasyonun her hareketi bu tek duruşu korur. Operasyonun seçimleri, ofsetleri ve sınırları, düzlemin kendi X ve Y eksenleriyle eğik düzlemde okunur.

Her operasyon kendi eğmesini taşır; bu nedenle tek bir bağlama birkaç indeks barındırabilir: her operasyonda farklı bir eğme ayarlayın. Eğmeyi değiştirmek, geri alınabilen sıradan bir parametre düzenlemesidir.

**3+1**, tek A tablalı bir makinede (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`) A'nın ayarlandığı ve B'nin sıfır olduğu bir eğmedir. **3+2**, iki döner ekseni olan bir makinede (`tilthead.mch`) hem A'yı hem B'yi ayarlar.

## Her indekste iş parçası sıfır noktası

Döner tablalı bir makinede iş parçası sıfır noktası bağlama koordinat sistemine yerleştirilir ve indeksli post işlemci tablayı döner eksenin merkez çizgisi etrafında döndürür. `tormach.cps` ve `haas.cps` eğik yollarını indekslenmiş koordinat sisteminde yazar; bu nedenle iş parçası sıfır noktasının Y0 ve Z0 değerleri A eksen çizgisi üzerinde olmalıdır; her ikisi de bunu ilk indekste bir notla belirtir. İndeks salınımı kontrolü de aynı varsayımı yapar: WCS orijini döner eksenin çizgisi üzerindedir. WCS orijini başka bir yerde olan bir bağlama (iş sıfırı ham parçanın üst yüzeyinde olan bir ilk taraf), orijinin dönme merkezinden ne kadar uzakta olduğunu belirtir ve kontrol oradan ölçer ([İndeks salınımı](@/guide/multi-axis/checks.md#index-swing)).

Bir indeksin nasıl post edileceği post işlemciye bağlıdır:

- `tormach.cps`, bir kesitin başında, tezgahın güvenli Z konumuna geri çekmeden sonra A'yı tek başına `G0 A..` olarak yazar. İndekslenmiş bir yüzde, kesme hareketine A kelimesi yazmaz. Şunları reddeder: B veya C eğmesi, belirtilen eksen hareket mesafesini aşan bir A, eğme altında bir yay (eğik takım yolu kirişlerden oluşur), A'yı döndüren ve düz bir `G0` / `G1` olmayan bir hareket ve X etrafında A ekseni olmayan bir tezgahta eğme. Bir operasyon içinde dönen A, `G93` ile yazılır (bkz. [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` A'yı aynı şekilde yazar: bir kesitin başında, tezgahın güvenli Z konumuna `G53 G0 Z` ve ardından tek başına `G0 A..` olarak; **Use rotary brake codes** seçeneği açıksa öncesine `M11`, sonrasına `M10` ekler. Programın sonunda A'yı tekrar 0 konumuna döndürür. Şunları reddeder: B veya C eğmesi, belirtilen eksen hareket mesafesini aşan bir A, indekslenmiş bir A üzerinde veya A'yı döndüren bir yay, sabit döngü ya da tarama sistemi hareketi, A için hız belirtmeyen bir tezgahta bir operasyon içinde dönen A ve X etrafında A ekseni olmayan bir tezgahta eğme. Bir operasyon içinde dönen A, `G93` ile yazılır (bkz. [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md)).
- `machine.rtcp` değeri true olduğunda `fanuc.cps` ve `doosan-dnm.cps`, `G43.4` kodunu etkinleştirir ve açıları yazar (bkz. [Tezgahlar, kinematik ve TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps`, ölçülmüş pivot verileriyle indeksli AC tabla-tabla işlemeyi destekler. Eşzamanlı döner eksen hareketini reddeder. Örnek beşik tablayı ancak uydurma ölçülerini ölçülmüş değerlerle değiştirdikten sonra kullanın.
- Diğer post işlemciler eğmeyi reddeder.

## 3+2 bağlamasında DXF

İkinci bir bağlama, modelden alınan ham parçayı kullanıp onu bir parça hizalamasıyla (örneğin A -90) döndürdüğünde, ham parçanın eski üst yüzü yan tarafa gelir. O bağlamaya `import_dxf` ile yapılan aktarım, profili bağlamanın kendi üst düzlemine yerleştirir: yükseklik, döndürülmüş ham parçanın bağlama koordinat sistemindeki en yüksek Z değeridir; bu, `get_job` çıktısında gösterilen ham parça üstüdür. Düzlem, bağlama koordinat sisteminde yatay olmalıdır, bu nedenle döndürme yalnızca Z etrafındadır. XY orijini ve Z etrafındaki döndürme, ham parçanın hizalamadan önceki değerleridir, dolayısıyla hizalama profili kaydırmaz. Eğikliğini açıklayan bir hizalama olmadan eğik duran bir model ham parça ve sonlu bir üstü olmayan bir ham parça reddedilir ve mesajda adıyla belirtilir. Ham parçanın düz bir üstü yoksa `import_svg`, `insert_text` ve `insert_outline_text` aynı nedeni bildirir. Dik duran bir ham parça ve her düz 3 eksenli bağlama yerleşimini korur.

## Neler denetlenir

- Post sırasındaki tezgah denetimi: eğilebilen döner ekseni belirtilmemiş bir tezgahta eğme, bir döner eksenin hareket aralığı dışında kalan bir açı ve tezgahın tek döner ekseninin ulaşamadığı bir konum ayrı ayrı adıyla bildirilir ve post işlemini engeller.
- Kumanda tarafındaki alet yarıçapı düzeltmesi, eğik bir 2D kontur operasyonunda uygulanmaz: **In computer** seçeneğini seçin.
- Eğik hareketler boyunca alet sapının ve alet tutucunun parçaya ve bağlama aparatlarına karşı denetimi.
- İndeks dönüş süpürmesi: bkz. [Denetimler](@/guide/multi-axis/checks.md).

![Dikdörtgen bir iş parçası üzerinde aşırı kesme uyarıları gösteren, güvenli olmayan CamCraft indeksli yüzey frezeleme örneği](../../../images/guide/op-indexed-3plus2.png)

**Güvenli olmayan örnek. Post etmeyin ve işlemeyin.** Ekran görüntüsü, `examples/guide-multiaxis.camproj` dosyasındaki `Indexed Face1` için daha eski bir takım yolunu gösterir. Kesicinin korunan finiş yüzeyine girdiği **30 aşırı kesme uyarısı** ve **1 ilk hızlı geçiş çok alçak uyarısı** gösterir. Alet değişiminden sonra ilk hızlı geçiş, ham parçanın herhangi bir yerinden geçebilir. Ekran görüntüsünde en yüksek köşe, düzlem orijininden eğik alet ekseni boyunca 11.114 mm uzaklıktadır, güvenlik mesafesi yüksekliği ise o eksen boyunca yalnızca 10 mm'dir.

Kaydedilen operasyon artık güvenlik mesafesi yüksekliğini 34 mm, Top Z değerini 30 mm olarak ayarlar ve talaş derinliği 1.5 mm'dir. Operasyonun yükseklik referansında ham parçanın en yüksek köşesi 31.114 mm'dedir. İlk kesim en fazla 1.114 mm ham parça malzemesi kaldırır ve güvenlik mesafesi yüksekliği o köşenin üzerindedir. Yeniden oluşturulan takım yolunda, korunan finiş yüzeyini kestiği yerlerde hâlâ **51 aşırı kesme uyarısı** vardır. Bu uyarılar durduğu sürece Post projeyi reddeder.

İşleme yapılacak bir bağlamada güvenlik mesafesi yüksekliğini ham parçanın ve tüm bağlama aparatlarının üzerinde ayarlayın. Eğik düzlemi ve orijinini hedeflenen yüzle hizalayın, ardından kesicinin korunan bitmiş modele girmemesi için kesim derinliğini ve kesme sınırlamasını düzeltin. Takım yolunu yeniden oluşturun ve post etmeden veya işlemeden önce aşırı kesme veya çarpışma uyarısı olmadığını doğrulayın. Ham parça simülasyonunun "not judged" (değerlendirilmedi) olarak bildirdiği eğik konumlu bir program, güvenlik denetiminden geçmiş değildir. Bkz. [Denetimler](@/guide/multi-axis/checks.md).

## Reçete: üç yüzü işlenen bir blok, 3+1

A tablalı bir tezgahta (örneğin Tormach microARC 4 dosyası).

1. Bloğu döner eksene bağlayın ve iş parçası sıfır noktasını döner eksenin merkez çizgisine yerleştirin.
2. Operasyon 1: üst tarafta 2D cep veya satıh frezeleme, eğme yok (A0).
3. Operasyon 2: onu kopyalayın, **Tilted plane (3+2)** kutusunu işaretleyin, A = 90, B = 0 yapın ve düzlem orijinini o yüzün üzerindeki noktaya ayarlayın.
4. Operasyon 3: aynısı, A = -90 ile.
5. Her operasyonu çalıştırın, ardından Post işlemini yapın.

Tek A eksenli bir tablada bu eğik düzlem ayarı -90 ile 90 derece arasındaki A açılarına ulaşır. Karşı yüze ulaşmak için **Flip over X** parça hizalamalı ikinci bir bağlama kullanın. Bu hizalanmış bağlamada eğik düzlemsiz düzlemsel operasyonlar kullanın; bağlama hizalamasını eğik düzlemle birleştirmek reddedilir.

## Reçete: açılı bir delik, 3+2

CamCraft'ın Delme operasyonunda eğme yoktur, bu nedenle düşeyden sapan bir delik daire şeklinde bir kesimle işlenir: eğilebilir kafalı bir tezgahta bir **Circular** operasyonu (belirtilen bir merkez ve yarıçap etrafında dairesel bir cep) ekleyin, **Tilted plane (3+2)** kutusunu işaretleyin, alet ekseni delik boyunca uzanacak şekilde A ve B'yi ayarlayın, düzlem orijinini deliğin giriş noktasına yerleştirin ve derinliği ayarlayın. Açılı delme döngüsü uygulanmamıştır.

## Uygulanmayanlar

- Eğik delme döngüleri.
- Eğik bir programın ham parça simülasyonunda değerlendirilmesi: eğik konumlu bir program, alet düşey duruyormuş gibi değerlendirilmez, adıyla "not judged" (değerlendirilmedi) olarak bildirilir. Yukarıdaki erişim ve sap denetimleri yine de çalışır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

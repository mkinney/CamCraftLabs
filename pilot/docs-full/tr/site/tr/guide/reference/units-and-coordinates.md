+++
title = "Birimler ve koordinatlar"
description = "Her sayının hangi birimde olduğu ve her koordinatın hangi koordinat sisteminden ölçüldüğü."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Birim ve koordinat hatalarının çoğu, iki sayının ortak bir birimi veya sıfır noktası olmadığı halde olduğunu varsaymaktan kaynaklanır. Bu sayfa, CamCraft'taki her sayı türü için neyle ve nereden ölçüldüğünü listeler.

## Belge birimi ve program birimi

CamCraft içinde her uzunluk her zaman milimetredir. **Belge birimi** (Setup > Stock sayfasındaki **Units** ayarıyla seçilen milimetre veya inç) yalnızca bir mercektir: uzunlukların ve ilerlemelerin nasıl gösterilip yazıldığını ve mesajların bunları nasıl belirttiğini değiştirir. İnç olarak yazılan bir değer girildiği anda milimetreye dönüştürülür ve merceği geri değiştirdiğinizde kayıtlı geometri ile parametreler değişmez.

**Programın birimi**, post işlemcinin yazdığı birimdir ve belgenin birimidir: her post işlemciye bu seçim bildirilir, makine dosyasındaki seçim ise asla bildirilmez.

- Çoğu post işlemci milimetre veya inç program yazar. Belgeyi inç olarak ayarlayın ve programı inç olarak oluşturun.
- Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM ve Sodick LN2W post işlemcileri yalnızca milimetre yazar ve inç birimli bir belgeyi adını belirterek reddeder.
- **Post** sayfasındaki program sonu birimi seçimi ("Program's unit", "Inch (G20)", "mm (G21)") yalnızca, bunu destekleyen bir post işlemcinin program sonundan önce hangi birim kodunu yazacağını belirler; böylece kumanda diğer birimde bırakılmaz. Varsayılan seçenek, programın kendi birimini yürürlükte bırakır.

İlk programınızı çalıştırmadan önce birim kodunu ve birkaç koordinatı kontrol edin.

<a id="imported-models"></a>

## İçe aktarılan modeller

- **STEP**, uzunluk birimini dosyada bildirir. CamCraft bunu herhangi bir geometri oluşturulmadan önce okur: milimetre, metre ve diğer SI ön ekli birimler ile inç gibi dönüşüme dayalı birimler içe aktarma sırasında milimetreye ölçeklenir. Durum satırındaki içe aktarma özeti birimi belirtir, örneğin `length unit: in (stated by the file)`. Bağlamları birbiriyle çelişen veya birimini CamCraft'ın dönüştüremediği bir dosya için tahmin yürütülmez; dosya adı belirtilerek reddedilir.
- **Uzunluk birimi bildirmeyen bir STEP dosyası** hiçbir zaman tahmin edilen bir birimle okunmaz. Masaüstü uygulaması, modelin hangi birimde çizildiğini sorar: **Millimeters (mm)** veya **Inches (in)**. Ardından dosyayı o birimde içe aktarır ve özette `stated at import` yazar. **Cancel** hiçbir şeyi içe aktarmaz. Soru, o dosyanın bir sonraki içe aktarılışında yeniden sorulur. Bir betik veya MCP istemcisi birimi `units` ile (`"mm"` veya `"in"`) belirtir; bu olmadan içe aktarma reddedilir. Böyle bir dosyadan alınan alet tutucu veya bağlama aparatı reddedilir: dosyayı birimiyle birlikte yeniden dışa aktarın.
- **STL** ve **OBJ** birim taşımaz. Okuyucular ölçekleme uygulamaz; bu nedenle sayıları olduğu gibi, yani milimetre olarak alınır. Dolayısıyla inç olarak dışa aktarılan bir model 25.4 kat küçük gelir.
- **DXF ve SVG profilleri**, bir bağlamanın ham parçasının üst yüzünde duran 2D çizimlerdir (MCP üzerinden `import_dxf` ve `import_svg`, betiklerde `cam.importDxf` ve `cam.importSvg`). DXF, birimini `$INSUNITS` içinde bildirir. SVG, boyutunu `<svg>` öğesinin `width` ve `height` değerlerinde bildirir: mm, cm, in, pt, pc veya px (inç başına 96 px); çizim birimleri için de `viewBox` kullanılır. İkisini de bildirmeyen bir çizim, siz bir çizim biriminin birimini (mm veya in) verene kadar adı belirtilerek reddedilir; birim asla tahmin edilmez. SVG'nin Y ekseni aşağı yönlüdür, bu yüzden CamCraft onu ters çevirir: çizim, Inkscape veya Illustrator'da göründüğü gibi görünür. Dairesel yaylar yay olarak kalır; Bezier eğrileri ve diğer elipsler 0.005 mm içinde kalan kısa doğrulara dönüşür. İçe aktarma, grup dönüşümlerini uygular ve üst düzey grup etiketlerini veya kimliklerini eskiz katmanları olarak kullanır. `10MM` gibi bir boyutun birim son eki, büyük/küçük harf ayrımı yapılmadan okunur. Fiziksel boyutu olmayan bir SVG için içe aktarma seçeneklerinde `units: "mm"` veya `units: "in"` verin. Boyutu belirtilmiş bir SVG için `units` vermeyin. İçe aktarma; metinleri, görüntüleri, kırpma yollarını, maskeleri ve işaretçileri atlar ve bunların sayısını yanıtta bildirir. Dışa aktarmadan önce editörde metinleri yollara dönüştürün. Dolgu ve çizgi (stroke) okunmaz: çizgi kalınlığı olan bir şekil, çizginin dış hattı olarak değil, merkez çizgisi olarak içe aktarılır. Dış hattı kesmek için editörde çizgiyi yola dönüştürün. Stil sayfası yalnızca boyama ve metin kuralları içerebilir. Bir şekli gizleyen, taşıyan veya yeniden boyutlandıran bir kural, bir animasyon öğesi ya da bir DOCTYPE varlığına başvuru içeren dosya, adı belirtilerek reddedilir: içe aktarma, editörün farklı boyutta gösterdiği veya hiç göstermediği bir şeklin kesimini asla yapmaz.
- **Her içe aktarmadan sonra boyutu kontrol edin.** Stock sayfası modellerin boyutunu ve kapladığı sınırları bildirir. Bildiğiniz bir ölçüyü karşılaştırın; örneğin 2 in'lik bir plaka 50.8 mm (veya belge inç olarak ayarlıysa 2.0000 in) okunmalıdır. 25.4 kat farklı bir sonuç, dosyanın biriminin varsayılan birim olmadığı anlamına gelir.
- **STEP facet budget**, tek bir STEP içe aktarmasının mozaikleme (tessellation) sırasında üretebileceği en fazla üçgen sayısıdır (model sayfasındaki alan; betiklerde `cam.import` komutunun `facetBudget` argümanı). Bu bir birim değil, kalite sınırıdır; ancak çok düşük ayarlanan bir bütçe kaba bir model verir. İzin verilen aralığın dışındaki bir değer adı belirtilerek reddedilir ve bütçe, yalnızca varsayılandan farklıysa modelle birlikte kaydedilir.

## Aletler, alet kütüphaneleri, makineler ve tutucular

- Bir **alet kütüphanesi** dosyasında (`format: camcraft-tools`) isteğe bağlı, üst düzey bir `units` alanı bulunur. Okuyucular yalnızca `mm` değerini kabul eder (veya `units` hiç olmayabilir) ve başka her şeyi reddeder ("lengths are mm"). Belge birimi ne olursa olsun, dosyadaki her sayı milimetredir.
- **Makine dosyası** (`.mch`) kendi uzunluk birimini `kinematics.default.units.length` içinde belirtir: `mm` ya da `inch` / `inches`. Dosyada inç belirtildiğinde, okuyucu yükleme sırasında her mesafeyi ve dakikadaki her mesafe değerini 25.4 ile çarpar; böylece eksen hareket mesafeleri, güvenli geri çekme ve benzeri sayılar dosyanın biriminde belirtilir ve milimetre olarak kullanılır. Makine özellik sayfası sayıları dosyada belirtildiği gibi gösterir. `units.angle` derecedir. mm veya inç dışındaki bir uzunluk birimi dosyanın reddedilmesine yol açar.
- **Alet tutucular ve bağlama aparatları** ağdır, bu nedenle model kuralına uyarlar: bir STEP dosyası aksini belirtmedikçe ağdaki sayılar milimetredir. Birim belirtmeyen bir STEP dosyası orada reddedilir. Araç ve MCP komutlarına verilen uzunluklar belge birimiyle değil, milimetre cinsindendir.

## Çerçeveler ve koordinatlar

1. **Model çerçevesi.** İçe aktarılan geometrinin koordinatları (milimetre cinsinden, STEP birimi uygulandıktan sonra).
2. **Bağlama çerçevesi.** Her bağlama parçayı farklı tutabilir: bağlamanın parça hizalaması, model çerçevesinden bağlamaya yapılan rijit dönüşümdür; hangi yüzün tabla üzerinde olduğunu veya hangi kenarın X boyunca uzandığını belirler. Bağlamanın ham parçası, WCS'si ve bağlama aparatları bu çerçeveye yerleştirilir.
3. **WCS (iş koordinat sistemi).** Her bağlamanın tam olarak bir tane WCS'si vardır: bir orijin ve eksenler. Onu ayarlayan seçimlerin tümü (görünüm penceresindeki özelliklerden orijin, X, Y, Z rolleri veya bağlantı noktası ızgarası) aynı geri alınabilir komutu kuyruğa ekler. "from the work offset" (iş parçası sıfır noktasından) yükseklikleri de aynı WCS'yi okur.
4. **İş parçası sıfır noktası sözcüğü.** `G54` ile `G59` arası, yalnızca post işlemcinin bağlamanın WCS'si için yazdığı etikettir. Bunu değiştirmek hiçbir şeyi hareket ettirmez; kayıtlı bir orijin seçmez. Etiketsiz bir bağlama `G54` yazar. İki bağlamanın aynı sözcüğü farklı yerleşimlerle yazdığı tek dosyalık bir program reddedilir, çünkü kumanda her sözcük için tek bir kayıt tutar.
5. **Makine çerçevesi.** Kumandanın kendi koordinatları. Program WCS cinsindendir: post işlemci dünya koordinatlarından WCS orijinini çıkarır, kumanda da çalışma sırasında kayıtlı `G54` değerini geri ekler. Makine sıfırı, aleti değdirerek kumandada ne ayarladıysanız odur.

Post işlemci ötelemeyi taşır; bunu destekleyen post işlemcilerde ve operasyonlarda Z etrafında döndürülmüş bir iş parçası sıfır noktasını da taşır (XY'ye işlenmiş olarak veya kumandanın kendi döndürmesiyle). Eğik bir iş parçası sıfır noktası, adı belirtilerek reddedilir. Z etrafında döndürme, doğrulanmadığı yerlerde de reddedilir; örneğin problama, EDM, tornalama, döner eksen, çok eksenli ve 3+2 eğik işlemlerde. Bu durumlarda bağlamanın parça hizalamasını kullanın.

**Z sıfırı neden önemlidir.** Post işlemcinin yazdığı her Z, WCS orijinine görelidir. Orijin ham parçanın üst yüzeyindeyse 5 mm derinlik `Z-5` olarak yazılır; tabla üzerindeyse aynı kesim pozitif bir Z olarak yazılır. Kumandada sıfırlamayı, aleti WCS orijinini koyduğunuz yere değdirerek yapın; aksi takdirde program aradaki fark kadar kayar.

## Ham parça

Ham parça, WCS gibi bağlamanın çerçevesine yerleştirilen bir kutu, silindir veya modelden oluşturulan katıdır. WCS orijini programın yazıldığı sıfır noktasıdır, ham parça ise yalnızca malzemedir; biri diğerini tanımlamaz. Bağlamanın eksenleriyle hizalı duran bir kutu veya silindirde, parçayı döndürmek ham parçanın her taraftaki ek ölçüsünü korur, böylece üst taraf üstte kalır. İkinci bir bağlama ise bunun yerine önceki bağlamanın bıraktığı malzemeyi alabilir.

## Döner eksenler ve torna tezgahları

- Açılar her yerde derecedir: makine dosyaları, döner eksen hareket mesafeleri ve program sözcükleri.
- Bir döner eksenin `axis` vektörü eksenin doğrultusunu verir, vektörün işareti de yönünü belirler: `[1, 0, 0]`, pozitif bir A'nın aleti parçaya göre +X etrafında sağ el kuralı yönünde döndürdüğü anlamına gelir. Ters yöne dönen bir makine `[-1, 0, 0]` belirtir ve Tormach post işlemcisi bu makine için A sözcüklerinin işaretini tersine çevirir.
- Torna post işlemcileri (Fanuc Lathe, Tormach lathe) X için **çap** değerini kullanır: X sözcüğü, G18 (ZX) düzleminde, iş mili ekseninden ölçülen yarıçapın iki katıdır.

## Sık yapılan hatalar

- Bir ajana tutucu ofseti için yanlış birim bildiren bir şema veya betik, tutucuyu 25.4 kat hatalı yerleştirirdi: belge ne gösterirse göstersin, araç ve MCP sayıları milimetredir.
- İnç birimli bir STL veya OBJ'nin boyut kontrolü yapılmadan içe aktarılması (25.4 kat küçük).
- Z sıfırını yanlış yerden ölçmek veya kumandanın `G55` değeri alet değdirilerek hiç ayarlanmamışken bir bağlamayı `G55` olarak etiketlemek.
- Dosyada `inch` yazarken makine dosyasının sayılarını milimetre olarak okumak.
- Torna X sözcüğünü yarıçap olarak okumak.
- Bir ret mesajındaki sayıyı yanlış birimde okumak: mesajın belirttiği birimi kontrol edin.

Ayrıca bkz. [Bağlamalar](@/guide/set-up/setups.md) ve [Post işlemi](@/guide/check-and-post/posting.md).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

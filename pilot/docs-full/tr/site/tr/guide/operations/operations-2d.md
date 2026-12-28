+++
title = "2D frezeleme operasyonları"
description = "Her 2D frezeleme ve delik türü için bir bölüm: ne işe yaradığı, temel ayarları ve varsayılan değerleri, neleri seçtiği ve karşılaşma olasılığınız en yüksek olan ret durumları."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridinin **Milling 2D** ve **Drilling** gruplarındaki türlerin başvuru sayfasıdır (tarama sistemi operasyonu için bkz. [Tarama sistemiyle ölçme](@/guide/operations/operations-probing.md)). Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okuma](@/guide/reference/refusals.md) bölümüne bakın.

Uzunluklar mm (inç belgesinde inç), ilerlemeler mm/min (in/min) cinsindendir. Aşağıdaki varsayılanlar, yeni oluşturulan bir operasyonun başlangıç değerleridir: ilerleme 1200, dalma ilerlemesi 300, aynı yönlü frezeleme açık, güvenlik mesafesi yüksekliği ham parça üstünden 25 yukarıda, üst sınır modelin en üst seviyesinde, alt sınır modelin en alt seviyesinde, talaş derinliği 5, yanal adım 3 ve bir türde varsa, ham parça üstünden 10 yukarıda bir geri çekme düzlemi. Türü değiştirilen bir operasyon, mevcut sayılarını korur. Cep, 2D Adaptif ve 2D Ofset, bir aletle oluşturulduğunda giriş helisini 0.4 x alet yarıçapı olarak boyutlandırır.

Her tür kendi aletini kontrol eder. Satıh frezeleme, Kontur, Cep, Adaptif, Ofset, Yiv, Dönüşlü frezeleme yivi, Dairesel ve Delik büyütme, düz uçlu veya köşe radyüslü parmak freze ile kesim yapar; **Floor radius** değeri olan bir Yiv (yuvarlak tabanlı yiv) küresel uçlu parmak freze ile kesim yapar; İz sürme ve Gravür herhangi bir frezeyi veya konik bir aleti kabul eder; V-Carve yalnızca pah frezesi (V uçlu) kabul eder; Yiv serbest kesme yalnızca T kanal, kama kanalı, kırlangıç kuyruğu veya lolipop frezesi kabul eder. Yanlış bir alet, adı belirtilerek reddedilir ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."); uygun aleti olmayan bir belgede ise alet kitaplığına bir alet eklemeniz söylenir.

Birden çok kenardan bir özellik seçimi oluşturmak için Ctrl+tıklama kullanın. CamCraft, ilk kenar tek başına bir bölge tanımlayamasa bile onu kabul eder; **Generate** tamamlanan seçimi kontrol eder. Etkin durumdaki bir sınırlama (Boundary) satırı, araç çubuğunun seçim modu ne olursa olsun yüzleri ve kenarları kabul eder. Açık sınırlaması, aralarındaki alanı işleme bölgesinde tutan ayrı zincirler içerebilir. Kesişen, birbirine değen veya belirsiz zincirler reddedilir; Kontur yine tek bir açık sınırlama zinciri boyunca ilerler. Include ve Exclude sınırlamaları kapalı kalmalıdır. Bir Include veya Exclude sınırlaması, kapalı bir zincir veya yerleştirilmiş bir DXF eskizinin bütün bir katmanı da olabilir. Orada açık bir zincir, adı belirtilerek reddedilir ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Bir sınırlama ya yolu sınırlar ya da reddedilir. 2D Cep gibi bir boşaltma operasyonunda, tamamen daha önce işlenmiş alanın içinde kalan bir Include "adds no area, so it limits nothing" (alan eklemez, bu yüzden hiçbir şeyi sınırlamaz) ve üretim sırasında adı belirtilerek reddedilir: kesimi o döngünün içinde tutmak için onu bunun yerine **Boundary** olarak ayarlayın. Operasyonun alet ekseni boyunca bakıldığında kenarından görülen bir sınırlama orada hiçbir alanı sınırlamaz ve ayarladığınızda reddedilir. Bu kuraldan önce kaydedilmiş bir alet yolu bir kez **Stale** olarak görünür ve yeniden üretilir.

**Geometry > Boundary > Tool** altında **Inside boundary offset**, seçilen kenarı veya yüz döngüsünü alet sınırlaması uygulanmadan önce kaydırır: pozitif değer alanı dışa doğru büyütür, negatif değer küçültür. **Outside boundary offset** yalnızca açık bir sınırlamanın ham parça tarafındaki sınırını kaydırır; seçilen kenar yerinde kalır. Örneğin Outside boundary offset -2 mm, parça tarafındaki kenarı kaydırmadan boş kesim pasolarını 2 mm içeri çeker. Kapalı bir alanın dış tarafı yoktur, bu nedenle o ayarın orada etkisi olmaz. Kesişen veya belirsiz sınırlamalar yine reddedilir; ofset eklemek yerine seçimleri düzeltin.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

<a id="dxf-profiles"></a>

## DXF profilleri

Bir DXF profili bir bağlamanın ham parçasına aittir; katı model değildir. Bkz. [DXF profili yerleştirme](@/guide/set-up/setups.md#place-a-dxf-profile). Bir 2D operasyon, profili kaynağı olarak gösterebilir. **2D Kontur, 2D Pah, İz sürme, Gravür, Yiv, Dönüşlü frezeleme yivi, 2D Cep, 2D Adaptif ve 2D Ofset, seçilen zincirlerden veya katmanlardan üretilir.** Satıh frezeleme dahil diğer 2D türleri, adlarını belirterek reddeder ve alet yolu bırakmaz. 2D Kontur, 2D Pah, İz sürme ve Gravür bütün bir profilden de üretilir. Pah, kapalı çizilmiş zincirler gerektirir: açık bir çizim malzeme tarafını belirtmez. Parçanın açık bir kenarına pah kırmak için bunun yerine o kenarı model üzerinde seçin; açık bir model kenarı tarafını altındaki cidardan alır. Kontur, İz sürme ve Gravür, kendi kısıtlamalarıyla açık zincirleri de destekler. Bütün bir profil, 2D Cep, Adaptif ve Ofset kaynağı olarak reddedilir. Bunun yerine istediğiniz kapalı zincirleri veya bir katmanı seçin. Yiv ve Dönüşlü frezeleme yivi, profilin tamamını değil, seçilmiş tek bir yiv ana hattı veya merkez çizgisi gerektirir. Bir operasyon tek bir zincir için kesim yapar: bir katmanın her yivi için ayrı bir operasyon oluşturun. Merkez çizgisi düz veya eğri olabilir (çizgiler ve teğet yaylar, aşağıda Yiv bölümüne bakın). Kapalı bir zincir her zaman yiv ana hattı olarak okunur, asla merkez çizgisi olarak okunmaz. Frezeleme grubunun dışındaki Tel Kontur, tel ve ham parça kontrollerine bağlı olarak seçilmiş tek bir kapalı zinciri destekler. Bir profilin model üstü veya altı yoktur: ham parça veya sabit yükseklik referansları kullanın. Profiller üzerinde eğik 3+2 operasyonları reddedilir.

[2D Pah](#2d-chamfer) için, çizilmiş bir zincir, korunacak bir parçaya pah kırma izni vermez. Tüm seçimi kapsayan örtüşme kontrolü, aşağıda açıklanan eğri ve ızgara toleransıyla birlikte örneklenmiş bölgeleri kullanır. Özgün eğriler için kesin bir kesişim testi değildir. Özdeş zincirler ve bir sınırlamayı paylaşan iç içe zincirler de reddedilir. Bu kontroller, Auto dahil her uç ofsetinde ve malzeme tarafında üretimden önce uygulanır. Ayrı, tamamen iç içe, kenardan değen ve noktadan değen örneklenmiş bölgeler, aşağıdaki taraf, alet ve ofset boşluğu kontrollerine bağlı olarak uygun kalır. Analitik olarak iç içe olan ve aralarındaki mesafe örnekleme hatasından küçük olan eğrilerin örneklenmiş sınırlamaları kesişebilir ve bu eğriler reddedilebilir. Çok küçük ızgara örnekleme hataları da gerçek bir teması çakışan sınırlama reddine dönüştürebilir; bu, her gerçek temasın veya iç içe eğrinin üretileceğinin garantisi değildir.

## Taban ek ölçüsü

**Face**, **2D Kontur** veya **2D Cep** için **Heights** altında, son kesim seviyesini ayarlamak üzere **Taban ek ölçüsü** değerini girin. Pozitif değer, **Bottom Z** veya **Cut Z** üzerinde malzeme bırakır. Negatif değer, parça, ham parça ve bağlama aparatı kontrolleri izin verdiği yerde bu yüksekliğin altında kesim yapar. Sıfır, olağan kesim seviyelerini korur. Radyal cidar ek ölçüsünü yine **Stock to leave** ayarlar. CamCraft, operasyonun **Top Z** değerinde veya üzerinde olan bir son seviyeyi reddeder. Sıfırdan farklı bir **Face** ek ölçüsü için **Stage down to Cut Z** seçeneğini açın ve **Top Z** ile **Stepdown** değerlerini girin. **Top Z**, CamCraft'e son kesim için açık bir sınır verir. **Top Z** değeri olmayan tek düzlemli bir **Face** operasyonunda **Taban ek ölçüsü** değerini sıfırda bırakın.

Kayıtlı **Taban ek ölçüsü** değeri olmayan eski projeler ve kesim reçeteleri sıfır ile yüklenir. Sıfırdan farklı herhangi bir ek ölçü içeren bir kitaplık, kesim reçetesi sürüm 2'yi kullanır. Daha eski bir CamCraft, içindeki herhangi bir reçetede sıfırdan farklı bir ek ölçü bulunduğu sürece kitaplığın tamamını reddeder. Yalnızca sıfır ek ölçüler içeren bir kitaplık sürüm 1'i kullanır.

## Satıh Frezeleme

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Ham parçanın üstü boyunca paralel yüzey frezeleme pasolarının üstten görünüşü.](../../../operation-paths.svg#Face)

**Amaç:** parçanın üzerindeki ham parça malzemesini kaldırmak; genellikle ilk operasyondur. Yeni bir satıh frezeleme, ham parça üstünden parça üstüne kadar kademeli olarak kesim yapar. Başlangıç ve çıkış **Automatic** durumundadır. Açık **Geometry** grubunda, **Pick start** veya **Pick exit** ile parçaya ya da ham parçaya tıklamak noktayı yazar; üretici bu noktayı yüzün bir köşesine oturtur. **Type X Y**, otomatik köşeden başlar. Boşaltılacak alan parçanın içindeki bir bölge değil de ham parça üstünün tamamı olduğunda, cep yerine bunu seçin.

**Seçimler:** gerekmez. Varsayılan olarak ham parçanın ana hattının tamamına satıh frezeleme uygular; seçimler onu daha küçük bir alanla sınırlar.

Bir yüz seçtiğinizde, görünüm penceresindeki yükseklik göstergesi **Cut** altında bir **Picked face** satırı gösterir: yüzün yüksekliği ve üzerindeki ham parça. Satır hiçbir yüksekliği değiştirmez. Seçim bir düzlem vermiyorsa satır nedenini ve bunun yerine neyin seçileceğini belirtir. Örneğin, bir "open body" (açık gövde) ağında bir delik vardır: ağı onarın veya kapalı bir gövdenin bir yüzünü seçin. Dar bir görünümde satır iki satıra yayılır veya yalnızca yüksekliği ya da nedeni gösterir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Kesim Z | model üstü + 0 (parça yüklü değilken ham parça üstü + 0) |
| Yükseklikler | Kesim Z'ye kademeli inme (Üst Z, Talaş derinliği) | açık: Üst Z boş (ham parça üstünden), Talaş derinliği 0.5 mm |
| Yükseklikler | Taban ek ölçüsü | 0 |
| Paso sayısı | Yanal adım (Y aralığı) | 3 |
| Paso sayısı | Delikler | Kaldırıp üzerinden geç (veya Boş kesimle karşıya geç, adaların üzerinden kaldırarak geç; Kaldırmadan düz kesime devam et) |
| Paso sayısı | Paso başlangıcı | Auto, kullanılmaz: sıralar kenardan kenara ilerler, bu nedenle içten veya dıştan sıralaması yoktur |

**Passes** sekmesinde, yüzey frezeleme sıraları arasındaki dönüşleri yuvarlatmak için **Arc turns at row ends** seçeneğini açın. **Arc radius = half the row spacing** ile dönüş, sığdığı yerde yarım daire olur. Daha küçük bir **Arc radius** ayarlamak için o onay kutusunun işaretini kaldırın. Yer olan yerde CamCraft, iki çeyrek yayı yüzey frezeleme alanının dışında düz bir hareketle birleştirir.

**Do not touch** ayarı, sınırlama bölümünde **Geometry > Boundary > Boundaries** altındadır. **Pick protected** seçeneğini seçin, model yüzlerini veya kenar zincirlerini seçin, ardından **Done** ve **Apply** seçeneklerini seçin. **Clearance**, tam alet montajının (kesici ağızlar, sap ve tutucu) çevresine güvenlik mesafesi ekler. Her seviyede güvenli yer kalıyorsa yüzey frezeleme sıraları korunan öğelere varmadan durur; oradaki malzemenin yüzeyi işlenmeden kalır. Korunan bir öğe bir veya daha fazla alt yüzey frezeleme seviyesini engellediğinde ve bu yüzden satıh frezeleme **Cut Z** seviyesinin üstünde duracak olduğunda, CamCraft yalnızca bir notla yetinip erken durmak yerine operasyonu, öğelerin adını veren bir mesajla (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) reddeder. Hiçbir seviyede güvenli yüzey frezeleme yeri yoksa CamCraft `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains` mesajıyla reddeder. Operasyon seçiliyken korunan öğeler vurgulu kalır.

**En geniş yanal adım.** Face (satıh frezeleme), aletinin tek sırada temizlediğinden daha geniş bir yanal adımı reddeder: iki sıra arasında bir nervür kalırdı. Parmak freze kendi çapı kadar temizler. Köşe radyüslü freze (bull-nose) düz kısmı kadar, yani çaptan iki köşe radyüsü çıkarıldığında kalan kadar temizler: 1 mm köşe radyüsü olan 10 mm bir köşe radyüslü freze en fazla 8 mm alır. Değiştirilebilir uçlu bir satıh frezeleme aleti, kesiminin üst kısmındaki daha geniş çap kadar değil, uçtaki kesme çapından (DC) iki burun radyüsü çıkarıldığında kalan kadar temizler: DC 50 ve 0.8 mm burun radyüslü, 45 derecelik bir freze en fazla 48.4 mm alır. Yeni bir Face operasyonu her alet için 3 mm ile başlar; bu nedenle 2 mm bir parmak freze için daha küçük bir yanal adım ayarlayın. Yalnızca tek sıra süren bir satıh frezeleme yanal adımı okumaz.

**Düz kısmın erişemediği yerler.** Köşe radyüslü freze (bull-nose) veya yanaşma açısı olan bir freze, düz kısmının erişemediği yerlerde Cut Z (kesim Z) seviyesinin üstünde malzeme bırakır: bir cidar boyunca, düz kısımdan daha geniş olup tek sırada işlenen bir satıh frezeleme alanının kenarları boyunca ve üzerinden köprülenerek geçilen bir deliğin yanında. Bu durumda operasyon eksik (incomplete) olarak görünür ve notu boyutu verir: bir şeridin genişliği, bir köşe sırtının yüksekliği ve genişliği veya deliklerin yanındaki alan. Düz parmak freze böyle bir sırt bırakmaz.

**Sık görülen ret mesajları:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (yanal adım, aletin erişemediği şeritler bırakıyor); "staged facing needs a positive stepdown" (kademeli yüzey frezeleme pozitif bir talaş derinliği gerektirir); "Top Z (first cut level) is below Cut Z" (ilk kesim seviyesi Cut Z'nin altında); "clearance plane not above the first cut level" (güvenlik mesafesi düzlemi ilk kesim seviyesinin üstünde değil); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (korunan öğelerden uzak kalarak Cut Z'ye kadar satıh frezeleme yapılamıyor).

<a id="2d-contour"></a>

## 2D Kontur

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Bir cidar boyunca izlenen tek bir ofsetlenmiş profilin üstten görünümü.](../../../operation-paths.svg#Contour)

**Kullanım amacı:** bir dizi seviyede izlenen, içten veya dıştan tek bir cidar: profiller, çıkıntılar ve delikler. Yalnızca cidarın kesilmesi gerektiğinde bunu cep operasyonuna tercih edin.

**Seçimler:** cidar için yüzler veya kapalı kenar zincirleri; açık bir zincir, açık sınırlama olarak eklenebilir.

**Contour sayfası.** 2D Kontur sekmeli değil, tek sütunlu bir sayfaya sahiptir. Üstteki durum şeridi tek bir durum sözcüğü gösterir: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** veya **Blocked**. Bunun altında, ayarları içeren altı katlanabilir grup vardır: **Tool and cutting data** (alet ve kesim verileri), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** ve **Accuracy and output**. Katlanmış bir grup, değerlerinin tek satırlık özetini gösterir; sorunlu bir grup ise bir uyarı işareti gösterir. Her yükseklik satırı (**Clearance** (güvenlik mesafesi), **Retract** (geri çekme), **Top**, **Bottom**) altında sonucunu, bağlamanın iş parçası sıfır noktasındaki Z değeri olarak gösterir; iş parçası sıfır noktasına göre bir Z değeri verilemeyen durumlarda (döndürülmüş, ters çevrilmiş veya parça iş milinde olan bir WCS) dünya Z değerini gösterir ve nedenini belirtir. **Generate**, **Apply** ve **Close** sayfanın altındadır; **Rename**, **Clear toolpath**, **Discard edits** ve **Delete operation** ise sayfanın diğer seçenekler menüsündedir.

**Finish in this operation** (Passes grubu), kaba pasodan sonra bir finiş kesim dizisi uygular. Kapalıyken operasyonda finiş kaydı yoktur. Açıkken 0.25 mm değerinde bir **Finish allowance** (`A`) (finiş pasoların **Stock to leave** `S` değerinin üzerindeki kısımdan kaldırdığı radyal malzeme), **Finishing passes** (`N`) 1 (1 ile 64 arası) ve **Spring passes** 0 (0 ile 4 arası) ile başlar.

- **Radyal bantlar:** kaba bant `S + A` konumunda keser, her finiş paso `i` (`1..=N`) `S + A * ((N - i) / N)` konumunda keser; böylece son finiş paso `S` konumuna gelir ve her yaylanma pasosu bu son cidar yolunu `S` konumunda yineler. Cidarda ve tabanda nihai **Stock to leave** (`S`) kalır. Örneğin, `S = 0` mm, `A = 0.30` mm, `N = 2` ve `1` yaylanma pasosu, bant ek ölçülerini `0.30, 0.15, 0, 0` mm olarak verir: kaba bant `0.30` mm bırakır, finiş paso 1 `0.15` mm bırakır, finiş paso 2 `0` mm (`S`) değerine kadar keser ve yaylanma pasosu bu `0` mm cidar yolunu yineler. `S = 0.10` mm ve aynı `A`, `N` ve yaylanma pasosu ile her bant `0.10` mm daha büyüktür (`0.40, 0.25, 0.10, 0.10`) ve parça üzerinde bırakılacak malzeme olarak `0.10` mm kalır; finiş ek ölçüsü `A`, parçada en son kalan malzeme değil, kaba bant ile `S` arasındaki malzemedir.
- **Finiş ilerlemesi:** **Override finish feed** (Tool grubu: alet) etkinleştirildiğinde geçerli **Feed** ilerleme değerini **Finish feed** alanına kopyalar ve ardından onu sonraki **Feed** değişikliklerinden bağımsız tutar; işaret kaldırıldığında finiş pasolar ve yaylanma pasoları yeniden **Feed** değerini devralır. Dizi kapalıyken bu geçersiz kılma operasyonda kalır.
- **Giriş/çıkış hareketleri, geri çekmeler ve retler:** her bant operasyonun giriş/çıkış hareketi ayarlarını yeniden kullanır ve radyal bantlar arasında güvenlik mesafesi düzlemine geri çekme yapar. Mevcut kesici düzeltmesi (G41/G42) kısıtlamaları geçerlidir ve sonraki bir bant temiz biçimde kesim yapılarak işlenemiyorsa operasyon, adı belirtilerek reddedilir.
- **Ayrı bir operasyon ne zaman kullanılır:** finiş paso farklı bir alet veya giriş stratejisi gerektirdiğinde ayrı kaba ve finiş operasyonları kullanın; cep alanı boşaltma için de alan boşaltma yolunu yinelemek yerine ayrı bir **2D Cep** finiş pasosu kullanın. Apply, değerleri MCP ile aynı geri alınabilir düzenleme üzerinden gönderir ve hatalı bir değer, adı belirtilerek reddedilir.

Yerleştirilmiş bir DXF profilinde her açık eskiz zincirinin **Per-chain overrides** altında bir **Centerline**, **Left** veya **Right** seçimi vardır. Left ve Right, alet merkezini zincirden bir kesici yarıçapı artı **Stock to leave** kadar uzağa koyar. Zincire ait, içe aktarma sırasındaki ilk temel öğe zincirin yönünü belirler. Doğrudan öğeler, açılmış INSERT öğelerinden önce gelir; bir bloğun kendi öğeleri iç içe INSERT öğelerinden önce gelir. Aynalama bu seçimden önce uygulanır. Temel öğe yönleri karışık olduğunda çizilmiş tek bir yön yoktur; bu nedenle bildirilen uç noktaları ve önizlemeyi kontrol edin. Left ve Right bu yönü **Reverse** uygulandıktan sonra kullanır; operasyonun tırmanma (climb) ayarını değiştirmek seçilen fiziksel tarafı değil, kesim yönünü değiştirir. Centerline, zincir üzerinde mevcut ilerleyişi korur. Açıkça yapılan bir Left/Right seçimi, o zincir için operasyonun Side ayarından önceliklidir. Kapalı eskiz zincirleri Auto, Inside ve Outside seçimlerini korur.

Geometriyi yeniden seçmek veya kaynağı değiştirmek, artık seçili olmayan zincirlerin devralınan Left/Right seçimlerini kaldırır; Undo, kaynağı ve seçimlerini birlikte geri getirir. Eski, etkin olmayan Inside/Outside veya Reverse satırlarının etkisi yoktur. Açıkça verilen bir Left/Right satırı, seçili bir açık zincirin adını belirtmelidir; aksi takdirde proje açıldıktan sonra da dahil olmak üzere, adı belirtilerek reddedilir. Seçili profil okunamazsa CamCraft seçimlerini sessizce silmek yerine korur ve okuma hatasını bildirir.

MCP, `set_operation_geometry` içinde aynı ayarı kullanır: bir `sketch_chain` seçimi, isteğe bağlı `"reverse":true` ile birlikte `"side":"left"` veya `"side":"right"` taşıyabilir. Açık merkez çizgisi için `side` alanını atlayın veya `null` verin. Açık bir eskiz zinciri için `list_features`, dünya koordinatlarında `drawn_start` ve `drawn_end` döndürür. `drawn_start` noktasından `drawn_end` noktasına doğru bakarak Left/Right seçin, ardından Reverse uygulayın. Kapalı bir zincirde her iki alan da null olur. Eski `start` ve `end` alanları, mevcut istemciler ve ayarlanmamış merkez çizgisinin değişmeyen hareketi için kurallı sıralarını korur; bunlar çizim yönünü belirtmez. Açık bir zincirde Inside/Outside ve kapalı bir zincirde Left/Right, zincir adı belirtilerek reddedilir. Bu zincire özel seçimler, **Boundaries** malzeme tarafı ayarlarını değiştirmez ve 2D Pah operasyonuna uygulanmaz.

Kendine temas eden, kendi üzerinden geri dönen veya katlanmış bir ofseti olan, tarafı seçilmiş bir eskiz zinciri, zincir adı belirtilerek reddedilir. Ana ilerleyişi, dalması, giriş/çıkış hareketleri ve bunların uzatmaları, kesim derinliğinde seçili kapalı cidarlardan ve tarafı seçilmiş açık cidarlardan kesici yarıçapı artı **Stock to leave** kadar uzak kalmalıdır. Sıyırma toleransı, 0.01 mm ile bu ofsetin yarısından küçük olanıdır; gerçek temas yine reddedilir. O cidarın başka bir kolunu kesip geçen bir giriş/çıkış hareketi, yalnızca ham parça içeren işlerde bile reddedilir. Kapalı zincir yolları da, kesime taşındığında kaynak üst yüksekliği dahil, tarafı seçilmiş açık cidarlara göre kontrol edilir. Ret mesajı cidarı ve kesilen zinciri adıyla belirtir veya birkaç kapalı döngü tek pasoda kesiliyorsa bunun bir grup olduğunu söyler. Ayarlanmamış açık merkez çizgileri cidar değildir ve istenen hareketlerini korur, ancak son kesimleri aynı operasyondaki tarafı seçilmiş bir cidardan da uzak kalmalıdır. Kasıtlı bir kesişme için ayrı bir merkez çizgisi operasyonu kullanın. Tarafı seçilmiş açık zincir yoksa mevcut davranış değişmez. Ayarlanmamış merkez çizgileri mevcut ret mesajlarını da korur. Köprüler ile kaynak başlangıç/çıkış noktası seçimleri de bu ilerleyiş için reddedilir. Açık zincirler için mevcut kumanda/aşınma düzeltmesi kontrolleri yine geçerlidir; giriş/çıkış hareketleri, derinlik seviyeleri, girişler ve bağlantı hareketleri mevcut davranışlarını korur. Post işleminden önce önizlemeyi ve oluşturulan takım yolunu inceleyin.

Eklenen bu cidar denetimleri tam eğri mesafesini değil, kiriş yaklaşımlarını kullanır. CL yayları 0.001 mm kiriş yüksekliği (sagitta) ister; DXF zincir örnekleri, operasyon toleransına bağlı olarak 0.0001-0.0005 mm ister. Her örnekleyici bir yayı en fazla 1024 segmente böler. İstenen bu hata değerleri sağlandığında gerçek güvenlik mesafesi, sıyırma için tanınan payın ötesinde, örneklenen sonuçtan yaklaşık 0.0015 mm daha az olabilir. Çok büyük bir yayda örnekleyicinin sınırları kirişlerin doğruluğunu düşürebilir. Denetim o zaman daha fazla güvenlik mesafesi ister, böylece bu sınır yine geçerli kalır. Düşey (XZ veya YZ) bir giriş yayı, malzemenin hemen üstünde, kendi kiriş hatasının iki katı içinde reddedilebilir. Taraflı bir açık zincirin kirişleri, kendi takip yolunu denetleyemeyecek kadar sapıyorsa zincir adı belirtilerek reddedilir. O eğriyi daha kısa yaylara bölün. Kapalı bir zincir yalnızca bu nedenle reddedilmez; ancak taraflı bir kesim ona yaklaştığında reddedilir.

Bir kaynak çizimde içe aktarılan geometriyi, katmanları veya çizim sırasını değiştirmek, Left/Right zinciri olan bir operasyonun güncelliğini yitirmesine neden olur. Buna seçmediğiniz zincirler ve tüm zincir kimliklerini koruyan değişiklikler de dahildir. Operasyonu yeniden oluşturun.

**Do not touch** ile ön izleme yine nominal takip yolunu gösterir. Oluşturma sırasındaki kararla uyuşmak için korunan öğeleri okur; Generate, korunan alanlar kırptıktan sonra kalan kesme yolunu denetler. Eğik bir iş parçası sıfır noktası bulunan bir bağlamada ön izleme, Generate'in reddettiği bir takip yolunu gösterebilir.

| Grup | Ayar | Varsayılan |
|---|---|---|
| Geometri | Taraf | Otomatik (İç, Dış); Otomatik, seçilen halkalara bakarak İç sonucuna varabilir ve bunu bildirir |
| Yükseklikler | Geri çekme (pasolar arasında) | ham parça üstü + 10 |
| Yükseklikler | Talaş derinliği | 5 |
| Yükseklikler | Taban ek ölçüsü | 0 |
| Paso sayısı | Finiş payı | 0 |
| Paso sayısı | Tutma köprüsü sayısı / genişliği / yüksekliği | 0 / 5 / 1 |
| Giriş hareketi / Çıkış hareketi | Giriş/çıkış yolu | Doğrusal, uzunluk 8 (Yok, Yay, Teğet, Dik) |
| Giriş hareketi / Çıkış hareketi | Giriş | Dalma, helis yarıçapı 1 |
| Doğruluk ve çıktı | Tolerans | 0.01 |

Bir tutma köprüsü kesimden daha yüksek olmamalıdır. Tutma köprüleri açıkken, kesim derinliğini (Top Z eksi Bottom Z) aşan bir köprü yüksekliği adı belirtilerek reddedilir, örneğin "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)"; böylece köprü üzerinden atlama hareketi hiçbir zaman güvenlik mesafesi düzleminin üstüne çıkamaz.

**Tutma köprüsü konumları.** Varsayılan olarak tutma köprüleri her kapalı halkanın çevresine eşit aralıklarla dağıtılır. Her köprüyü işin gerektirdiği yere koymak için konumunu model X/Y noktası olarak belirtin: MCP'de `edit_operation` ile `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` kullanın (sayı, konum sayısına eşit olmalıdır); proje dosyası bunları `picks.tabs` altında saklar ve böyle bir dosya sürüm 104 olarak kaydedilir; böylece eski bir CamCraft, köprüleri eşit aralıklarla dağıtmak yerine dosyayı reddeder. Contour sayfası şimdilik yalnızca köprü sayısını gösterir. Her konum kendisine en yakın kapalı halkaya aittir - cidarın üzerinde veya yanında, alet yolundan en fazla bir buçuk alet çapı artı finiş payı uzaklıkta seçin - ve bir köprü orada ortalanır. Köprü sayısıyla köprü verilecek her halka - köprü üstünün altında kesilen her halka, tüm model konturunda her derinlik bandının halkaları - en az bir konum gerektirir: konumu olmayan bir halka kendi parçasını serbest bırakabilir; bu nedenle kontur reddedilir ve reddin gösterdiği konum o halkayı işaretler. Yalnızca hiçbir köprünün sığmadığı bir halka, köprü sayısında olduğu gibi, köprü üstünün altında bütün olarak kalır. Ret mesajı bir köprüyü listedeki numarasıyla belirtir. Köprü, sayıyla verilen köprüyle aynı kurala uyar: genişliği artı alet çapı kadar kısım köprü üstünün altında kesilmeden bırakılır; bir köşe veya giriş yolu genişliği korumak için gerektirdiğinde bu kısım daha geniş olur, köprü asla kaydırılmaz. Kurala uymayan bir konum adı belirtilerek reddedilir ve hiçbir şey kesilmez: hiçbir halkanın üzerinde veya yakınında olmayan bir konum, üst üste binen veya birleşerek tek köprüye dönüşen iki köprü, halkasından uzun bir köprü, köprü üstünün altında kesilmeyen bir halka, başka bir kesimin içine girdiği bir köprü. Belirtilen konumlarla birlikte verilen bir başlangıç noktası, eğik (3+2) bir kontur, bir DXF eskiz kaynağı, açık kenar dizileri ve **Do not touch** öğeleri şimdilik belirtilen konumları reddeder; konumların görünüm penceresinde seçilmesi ve Contour sayfasındaki bir liste bir sonraki aşamada gelecektir.

**Seçilen halkada Side Auto**, parçayı halkanın kendi seviyesinde okur. Seçimlerin yükseklik aralığının üstünün hemen altına ve altının hemen üstüne bakar ve hangi tarafta malzeme olduğunu belirler. Bu nedenle, delik tabanı yukarıdan bakıldığında parçanın dış hattını doldursa bile, kör bir deliğin ağzı içten kesilir. İki seviye birbiriyle uyuşmazsa veya her iki tarafta da malzeme varsa Auto, adını belirterek reddeder: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Bu durumda Side ayarını kendiniz yapın. Hiçbir seviyede iki tarafın hiçbirinde malzeme görünmüyorsa (sac parça), parçanın dış hattı belirleyici olur.

Seçilen tarafı her seviyede parça malzemesinin içinde kalan bir halka da reddedilir; böylece yalnızca üst düzlemde boş kesim yapılmaz. Örneğin, bir delik cidarında Outside: mesaj halkayı, parça üstünü ve çözümü belirtir: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Tüm model Contour operasyonu değişmemiştir. Tüm model Contour operasyonunun iki dış hattın süpürmeleri arasında ham parça malzemesi bıraktığı yerlerde bir not, yeri ve yüksekliği belirtir ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Alet yolu aynıdır; o ham parça malzemesini bir cep operasyonuyla temizleyin veya cidarın ayakta kalabileceğini kontrol edin.

Parça üzerinde seçilen açık bir kenar dizisi, boşluk tarafında, alet yarıçapı artı finiş payı kadar kaydırılarak kesilir. Bunun yerine ham parça üzerinde seçilen bir dizi için kaydırma yönünü **Side** belirler: Inside ham parçaya doğru, Outside ise ondan uzağa gider. Auto parçadan uzağa gider; bunun için parçanın hangi tarafta olduğunun her seviyede belli olması gerekir. Belirsiz bir taraf reddedilir. Post işleminden önce oluşturulan yolu inceleyin. CamCraft, boşluk tarafı değişen veya kaydırılmış yolu korunacak parçayı kesen açık diziyi reddeder. Yanında parça malzemesi bulunmayan, parça kaynaklı bir dizide alet merkez çizgisi üzerinde ilerlemeyi sürdürür ve yol notları bunu belirtir.

Boşluğa doğru dönen köşeleri yuvarlatmak için **Passes** sekmesinde **Arc turns at corners** seçeneğini açın. Parçaya doğru dönen köşeler keskin kalır ve yol notları bunları belirtir. **Arc radius = tool radius** otomatik ayardır. Bir **Arc radius** değeri girmek için bu seçeneğin işaretini kaldırın.

İç taraftaki bir **Ramp** girişi, giriş yolu ve halka boyunca giriş açısıyla alçalır. Ayarlanmamış bir giriş açısı, bağlantı açısından bağımsız olarak 3 derece demektir. Bu rampa için yeterli yer yoksa yol, yerine kullanılan yöntemi bildirir ve dalma ilerlemesini kullanır. Oluşturulan giriş notlarını okuyun.

Dış konturda **Ramp**, her seviyeye giriş yolu ve halka boyunca da alçalır. **Helix** helisel bir yörünge değil, aynı rampayı kullanır; bir yol notu bu değişimi bir kez açıklar. Varsayılan **Plunge** değişmemiştir. Seviyede tutma köprüleri bulunduğunda veya giriş yolu ile halka rampa açısı için çok kısa olduğunda, yol bunun yerine giriş yolunda sıyırarak dalar ve nedenini belirtir. Bu notları ve oluşturulan alçalma hareketini inceleyin. Bu, aynı derinlikteki her halka arasında bir rampa olacağını garanti etmez.

Dış konturdaki bir **Arc** girişi, cidarın yanında, ilk kesim yönünde biten bir yay üzerinde aşağı iner. Hızlı hareket, diğer girişlerde olduğu gibi, ham parça üstünün üzerindeki **Plunge height** yüksekliğinde (varsayılan olarak 2 mm) durur. Alet daha sonra dalma ilerlemesiyle yayın başlangıcına iner. Dik ilk kısmı da dahil olmak üzere yayın tamamı kesme ilerlemesiyle işlenir. Yayı yavaşlatmak için **Entry feeds > Ramp / helix / arc feed** değerini ayarlayın.

Eğri veya yay biçimli bir giriş yolu üzerindeki rampa, alçalma oraya sığdığında giriş yolunun boşluktaki bölümünde kalır; yalnızca giriş yolu boş veya çok kısa olduğunda halka üzerinde ilerler. Rampanın yay bölümleri çok sayıda kısa düz kiriş olarak değil, operasyon toleransında helisel yaylar olarak yazılır; rampa açısı her ikisinde de korunur. Bu, cidarın üzerine geçerek devam eden önceki rampanın yerini alır.

Kumanda veya aşınma düzeltmesiyle (**Accuracy and output > Cutter compensation > Compensation** altında **In control (G41/G42)** veya **Wear (G41/G42)**), Ramp ve Helix girişleri (**Entry > Type**) veya seviye geçişleri (**Linking > Level to level**) adı belirtilerek reddedilir (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Rampa, G41/G42 devreye girmeden önce giriş yolu ve halka boyunca alçaldığından, kumandanın alet yarıçapı veya aşınma kaydı bu alçalmaya uygulanmaz ve bitmiş cidarın içine kesim yapılabilir. **Plunge** veya **Arc** girişi ve geçişi kullanın ya da **In computer** düzeltmesine geçin; bir yol elde etmek için düzeltme denetimini kaldırmayın.

**Açık konturda kumanda ve aşınma düzeltmesi.** **In control** ve **Wear**, malzeme tarafı bilinen açık bir konturda da çalışır: Left veya Right olarak ayarlanmış bir eskiz zinciri, Inside veya Outside kapsamalı açık bir sınırlama ve bir parça üzerinde, yanında malzeme bulunacak şekilde seçilmiş açık bir kenar dizisi. Açık bir merkez çizgisinin, ofset alınacak bir cidarı yoktur ve reddedilmeye devam eder; ret mesajı onu adıyla belirtir: ayarlanmamış bir eskiz zinciri, merkez çizgisi üzerindeki (containment On) açık bir sınırlama veya yanında parça malzemesi olmayan bir dizi. Bunlar için **In computer** seçin. G41/G42 giriş yolunda devreye girer ve G40 çıkış yolunda iptal eder; bu nedenle yaklaşma ve uzaklaşma yollarının yere ihtiyacı vardır: en az alet yarıçapı uzunluğunda bir Perpendicular veya Linear yaklaşma/uzaklaşma yolu ya da Arc veya Tangential yaklaşma/uzaklaşma yolunda, her biri en az alet yarıçapı kadar olan **Before lead-in** ve **After lead-out** uzatmaları (**Lead in / Lead out > Extensions**). Linear yaklaşma/uzaklaşma yolu açık uçların ötesine, malzemenin olmadığı boşlukta uzanır; böylece dar bir açık yive yine paralel hatlardan girilip çıkılabilir. Tutma köprüleri, köşe yumuşatmaları, **Overlap past the start**, alet aşağıda tutulan bağlantılar (keep-down), Ramp ve Helix girişleri ile eğik (3+2) bağlamalar kumanda veya aşınma düzeltmesi altında reddedilmeye devam eder; **Do not touch** ile yapılan bir kırpma ve kumanda modunda freze için fazla dar olan bir iç köşe veya yay da reddedilir.

<div class="guide-pair">

![İş parçasının köşesine doğrudan dalan, giriş yolu olmayan 2D kontur takım yolu](../../../images/guide/op-2d-lead-before.png) *Önce: Lead ayarı None olduğunda doğrudan konturun üzerine dalma yapılır.*

![Cidara teğet olarak kıvrılan altı milimetrelik yay giriş yoluna sahip 2D kontur takım yolu](../../../images/guide/op-2d-lead-after.png) *Sonra: Yay giriş yolu, boş ham parça tarafından teğet olarak girer.*

</div>

**Sık görülen ret mesajları:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (delik aletten dar; Side ayarını Outside yapın veya daha küçük bir alet seçin); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (belirtilen noktadaki boşlukta kesim yapılamıyor: boşluk alet çapından dar); "a Contour's open boundary must be an open chain" (bir konturun açık sınırlaması açık bir zincir olmalıdır); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (bu düzeltme, belirtilen giriş veya seviye geçişiyle birlikte kullanılamaz).

2D Kontur, **Do not touch** yüzlerini ve kenarlarını kabul eder (Geometry grubu, **Boundaries**). Aletin tamamı kesimlerde, yaklaşma ve uzaklaşma yollarında, bağlantılarda ve dalmalarda bunlardan uzak kalır. Bunlardan uzak kalamayan bir kesim reddedilir ve mesaj onu adıyla belirtir.

**Finiş sırası.** **Finish in this operation** açıkken (Passes grubu) kontur operasyonu; seçilen kapalı halkalarda, seçilen açık dizilerde ve tüm model ile ham parça kaynaklarında bir finiş sırası keser. Kaba bant, finiş payı (Stock to leave) artı **Finish allowance** kadar malzeme bırakacak şekilde keser. Ardından finiş pasoları eşit kademelerle finiş payına (Stock to leave) kadar yaklaşır ve her yaylanma (spring) pasosu finiş payında (Stock to leave) keser. Taban her bantta finiş payında (Stock to leave) kalır. Kaba bant **Feed** ile keser; finiş ve yaylanma bantları **Finish feed** ile, geçersiz kılma değeri ayarlanmamışsa Feed ile keser; yaklaşma ve uzaklaşma ilerlemeleri de kendi bantlarının ilerlemesini izler. Her bant, kendi yaklaşma/uzaklaşma yolları ve derinlik seviyeleriyle yeniden planlanır ve alet bantlar arasında güvenlik mesafesi düzlemine yükselir. Bir radyal bant, tüm halkaları, dizileri ve derinlik seviyeleriyle tamamen kesilmeden sonraki bant başlamaz. Kesilemeyen bir bant operasyonun reddedilmesine neden olur; mesaj operasyonun adını, bandı ve bandın cidara uzaklığını belirtir, örneğin `rough band 1 of 2 at 6.0000 mm from the wall`.

Tek bir seçim listesi, kapalı halkaları açık dizilerle birlikte içerebilir. Bu durumda her radyal bant önce halkalarını, ardından dizilerini keser ve alet ikisi arasında güvenlik mesafesi düzlemine yükselir. Tutma köprüleri, **Do not touch** öğeleri, Control (kumanda) veya Wear (aşınma) düzeltmesi, 3+2 eğme ve DXF eskiz kaynağı finiş sırasıyla birlikte reddedilir, ret mesajı bunları adıyla belirtir ve bunlar tek paso olarak da kesilmez.

**Açık bir dizide başlangıç noktası.** Parçanın veya ham parçanın açık bir dizisinde seçtiğiniz başlangıç noktası, dizinin kesimin başladığı ucunda alınır. Bu nokta takım yolunun değil, dizinin bir noktasıdır. Diğer uçta, dizi boyunca veya iki uca da ait olabilecek bir başlangıçta yapılan seçim reddedilir; ret mesajı bunu adıyla belirtir ve seçilmesi gereken ucu bildirir.

**Okunamayan parçalar reddedilir.** Parçanın bir derinlik kesiti okunamadığında kontur operasyonu artık bir kesim veya "the part is solid below it" (parça bunun altında doludur) bildirmez. Tüm model, parça, kaçınma ve seçim yolları, kesitin okunamadığını (örneğin açık veya manifold olmayan bir kabuk) belirterek ve öğeyi adıyla vererek reddeder. Normalleştirildiğinde hiçbir şeye dönüşen bir dış ana hat artık boş alan olarak kabul edilmez. Modeli onarın veya yeniden içe aktarın, ardından tekrar oluşturun.

**Merkezden kesmeyen aletler.** Merkezden kesmeyen bir alet, yalnızca tüm diskinin bildirilen bağlama ham parçasının dışında kaldığı yerde bir giriş yolunda veya seviyeden seviyeye dalar. CamCraft bunu, ham parçanın ağ hatası kadar büyütülmüş, güvenli tarafta kalan bir örtüsüne karşı doğrular (yuvarlak bir çubukta bu örtü, ağ kirişleri arasındaki gerçek yuvarlağı da içerir). Bildirilmiş bir ham parça yoksa veya disk örtüyle çakışıyorsa dalma reddedilir ve mesaj bunu adıyla belirtir; ağ doğruluğu bilinmeyen bir ham parça için de aynısı geçerlidir.

**İlerleme başlangıç yüksekliği.** Lead in / Lead out sekmesindeki, dalmanın hızlı hareketten ilerlemeye geçtiği yeri belirleyen **Feed start** grubu yalnızca 2D Kontur ve 2D Cep tarafından okunur. Diğer tüm operasyon türleri, belirtilmiş bir yüksekliği reddeder ve mesaj bunu adıyla belirtir (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** her türde kabul edilmeye devam eder. Önceki bir sürümde başka bir türde belirtilmiş yükseklikle kaydedilen bir proje, yükseklik Auto olarak okunmuş şekilde ve operasyonun adını veren bir yükleme notuyla açılır.

## 2D Cep

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Bir cebin içini boşaltan pasoların üstten görünümü.](../../../operation-paths.svg#Pocket)

**Kullanım amacı:** kapalı bir alanın içini, adaları ayakta bırakarak bir tabana kadar boşaltmak (cep). Model sayfasındaki **Detect pockets / slots** cepleri bulur ve her satır için bir tane oluşturur.

**Seçimler:** bir taban yüzü veya kapalı bir kenar zinciri; dahil etme veya hariç tutma sınırlaması için açık zincir reddedilir.

Bir DXF profilinde kapalı zincirleri veya profilin bir katmanını seçin. Aynı profilde, seçilmiş başka bir zincirin içinde kalan zincir bir adadır. Farklı profillerin zincirleri birbirinde asla ada oluşturmaz. Bir profilin seçilen ve başka bir profilin adasının çevresini saran döngüsü, o adayı da boşaltır. Açık zincirler ve kısmen çakışan zincirler, onları seçtiğinizde reddedilir ve mesaj onları adıyla belirtir. DXF zincirleri üzerindeki bir cep eğme kabul etmez. Eğmeyi temizleyin. DXF profilinin model yükseklikleri olmadığından yükseklikleri ham parçaya göre ayarlayın. 2D Adaptive ve 2D Offset aynı seçimleri kabul eder.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Paso sayısı | Strateji | Auto (Zigzag, Waterline, Offset rings); Auto, yuvarlak bir ana hat için Waterline'ı, diğer durumlarda Zigzag'ı kullanır |
| Paso sayısı | Yanal adım | 3 |
| Paso sayısı | Finiş payı | 0 |
| Paso sayısı | Optimum yük (D'nin yüzdesi) | yaklaşık 14.6 (Offset rings tarafından kullanılır) |
| Paso sayısı | Paso başlangıcı | Auto (Inside, Outside); Waterline ve Offset rings tarafından kullanılır |
| Yükseklikler | Talaş derinliği | 5 |
| Yükseklikler | Taban ek ölçüsü | 0 |
| Giriş hareketi / Çıkış hareketi | Giriş | Helix, yarıçap 1 (Plunge (dalma), Ramp, Arc) |

**Post edilemeyecek kadar küçük adım.** Paso aralığı (yanal adım veya **Optimal load** değerinin verdiği adım) en az 0.001 mm olmalıdır; bu, post edilen bir koordinatın gösterebileceği en küçük adımdır. Daha küçük bir adım, aynı sözcüğe yuvarlanan hareketler post ederdi; bu nedenle herhangi bir geometri oluşturulmadan önce reddedilir ve mesaj onu adıyla belirtir ("stepover ... mm is below the 0.001 mm posting lattice" (yanal adım post çözünürlüğünün altında) veya "optimal-load step ..." (optimum yük adımı)).

**Rampa açısı olmayan Ramp.** Rampa açısı ayarlanmamış bir **Ramp** girişi, ilk kesim boyunca 3 derece ile iner, asla daha dik inmez. Bu rampanın sığmadığı yerde onun yerine bir helis kullanılır ve takım yolu notu bunu belirtir. Helis de sığmıyorsa operasyon reddedilir ve mesaj bunu adıyla belirtir ("entry refused: no ramp at the default ramp angle and no helix fits" (giriş reddedildi: varsayılan rampa açısında rampa yok ve hiçbir helis sığmıyor)); daha küçük bir helis yarıçapı veya başka bir giriş deneyin. Giriş, rampanın yerine asla dolu ham parçaya dalma yapmaz.

![Passes parametre paneli ve görünüm alanında çok seviyeli cep takım yolu ile seçili 2D cep operasyonu](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Kaba paso aralığı bırakan, dört buçuk milimetrelik geniş yanal adımlı 2D zikzak cep takım yolu](../../../images/guide/op-2d-stepover-before.png) *Önce: daha geniş yanal adım (4.5 mm) pasoları birbirinden daha uzağa yerleştirir.*

![Sık taban pasolarını dolduran, bir nokta sekiz milimetrelik ince yanal adımlı 2D zikzak cep takım yolu](../../../images/guide/op-2d-stepover-after.png) *Sonra: daha küçük yanal adım (1.8 mm) pasoları taban boyunca sık yerleştirir.*

</div>

<div class="guide-pair">

![Doğrudan cep tabanına dikey dalma girişi kullanan 2D cep waterline takım yolu](../../../images/guide/op-2d-entry-before.png) *Önce: Dalma girişi Z boyunca dümdüz dalar.*

![Her cep derinliğine kademeli olarak rampayla inen helisel spiral giriş kullanan 2D cep waterline takım yolu](../../../images/guide/op-2d-entry-after.png) *Sonra: Helis girişi, programlanan yarıçap boyunca spiral çizerek iner.*

</div>

**Pass starts at** (Passes sekmesi), her halka seviyesinin nereden başlayacağını belirler. 2D Offset üzerindeki seçenekle aynıdır:

- **Auto**, halkaları alanın ortasından dışa doğru keser. Alanda bir ada varsa ve alanın dış kenarı her yandan ham parçanın dışında kalıyorsa, Auto **Outside** gibi dış kenardan başlar. Böylece boydan boya bir kesim, ada ile ham parça kenarı arasındaki ham parça şeridini kesip serbest bırakmaz.
- **Outside**, alanın dış kenarından başlar ve içe doğru ilerler. Outside kapsamasında dış kenar, ham parça kenarıdır.
- **Inside**, ada veya parça cidarından başlar ve dışa doğru ilerler.

Yalnızca halka stratejilerinin (Waterline, Offset rings) bir halka sırası vardır. Bir parçanın çevresindeki halka pasolarında, derinlikte kalamayan bir halka bağlantısı **Between passes** düzlemine (**Lead in / Lead out > Linking > Between passes**) kalkar: **Clearance plane** güvenlik mesafesi yüksekliğine, **Retract plane** veya **Keep down** ise geri çekme düzlemine kalkar; düzlemin adı gruplanmış kaldırma notunda belirtilir. Waterline veya Offset rings üzerinde **Inside** veya **Outside** ile birlikte **Helix**, **Ramp** veya **Plunge** seçildiğinde bu giriş korunur ve **Arc** öneren tek bir tavsiye uyarısı (`entry_not_recommended`) verilir. Zigzag sıraları ve artık işleme kendi sıralarını ve önceki bağlantılarını korur. Bunlarda Inside veya Outside ayarlarsanız, takım yolu notları seçeneğin kullanılmadığını belirtir.

**Do not touch**, artık işleme dahil 2D Cep için de geçerlidir. **Geometry > Boundary > Boundaries** üzerinde **Pick protected** seçeneğini seçin ve model yüzeylerini veya kenar zincirlerini seçin. **Done** seçeneğini seçin, **Clearance** değerini ayarlayın ve **Apply** seçeneğini seçin. Koruma bölgesi; kesimlerde, girişlerde, aşağıda kalma bağlantılarında, hızlı hareket bağlantılarında ve güvenlik mesafesi yüksekliğine yapılan son kaldırmada aletin kesici ağızlarını, sapını ve takım tutucuyu korur. Güvenlik mesafesi, **Stock to leave** değerine ek bir açıklık ekler. Güvenli yeri olmayan bir kesim reddedilir ve mesajda adı belirtilir; korunan öğelerin çevresinde kalan ham parça malzemesini kontrol edin. MCP aracı `set_operation_do_not_touch` aynı korumayı ayarlar.

Hiçbir pasonun erişemediği, planlanmış bir köşe boşluğu tamamlanmış bir kesim değildir. Operasyon notları sınırlama köşesini belirtir: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Kaçırılan her köşe, birkaç seviye boyunca tekrarlansa bile bir kez belirtilir. Malzeme o köşede kalır. Takım yolunu kontrol edin ve gerektiği gibi aleti, sınırlamayı veya boşluk seçimini değiştirin; post işleminden önce yeniden oluşturun ve doğrulayın.

**Entry positions (pre-drilled)** (Lead in / Lead out sekmesi): anahtarın üzerine gelindiğinde görünen metin, delik o seviyeye kadar alete yer bırakıyorsa aletin, bu kurulumdaki önceki bir delme operasyonundan kalan önceden delinmiş delikten doğrudan aşağı dalma yaptığını belirtir; diğer seviyelerde bunun üstündeki Entry (giriş) yöntemi korunur.

**Düzenleme anında alet sığma uyarısı:** bir 2D Cep operasyonunun aletinin, Generate komutunun keseceği tam bölgenin içinde (alet yarıçapı ve **Stock to leave** çıkarıldıktan sonra) hiçbir konumu yoksa CamCraft, oluşturma sırasındaki bir reddi beklemek yerine düzenleme anında uyarır. Aynı öneri, uygulamada operasyonun **Geometry** sekmesinde ve MCP `add_operation`, `edit_operation`, `set_tool` ve `set_operation_area` yanıtlarında üst düzey bir `warning` alanı olarak görünür (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Düzenleme yine de başarılı olur ve geri alınabilir kalır. Alet sığıyorsa (örneğin boşluktan kesen **Outside** sınırlamasıyla), artık işleme açıksa veya oluşturucu bölgesi düzenleme anında kurulamıyorsa (eğik bir 3+2 çerçevesi, döndürülmüş bir WCS veya bir eskiz konturu gibi) uyarı verilmez; böylece geçerli bir cep hiçbir zaman kaba bir tahmine dayanarak uyarılmaz.

**Yaygın retler:** "pocket is narrower than the tool" (cep aletten dar) (bir parçanın çevresindeki ham parça kaynaklı bir bant için ret mesajı; ham parça bandını, alet çapını, cidar başına finiş payını ve dikdörtgen bir bantta minimum kenar genişliğini belirtir, ayrıca daha küçük bir alet, daha geniş bir ham parça payı veya bir 2D Kontur önerir); "stepover leaves bands the tool cannot reach" (yanal adım, aletin erişemediği bantlar bırakıyor); "projects to a line from above and bounds no area" (üstten bakıldığında bir çizgiye izdüşer ve hiçbir alanı sınırlamaz) mesajı veren bir seçim.

Cep, 2D Adaptive ve 2D Offset operasyonları, bir bandın cidarları olarak parçanın iki açık kenarını da kullanabilir. Ham parça ana hattı bandın uçlarını kapatır. Her iki cidar da aynı yükseklikte yatay olmalı ve birbirini kesmeden yan yana uzanmalıdır. **Extend past**, bandı genişletmeden açık uçlarını cidarlar boyunca uzatır. Uzatma sıfır olduğunda alet merkezi, ham parça kenarından bir yarıçap içeride durur; en az bir yarıçaplık uzatma bu kenarı aşar. Açık ve kapalı karışık seçimler, belirsiz bantlar ve On veya Outside alet sınırlaması reddedilir.

U biçimli bir kör yiv, taban yüzeyini veya üç ağız kenarının tümünü kullanabilir. İki yan cidar ve kapalı uç yivi tanımlar; ham parça ana hattı yivin açık ağzını kapatır. **Extend past**, bu ağzı ham parça kenarının ötesine açar. Eksik bir cidar, eşit olmayan cidar yükseklikleri veya belirsiz bir ağız reddedilir.

**Arc turns at corners and links**, cep ailesi operasyonlarının köşelerini yuvarlatır. İsteğe bağlı **Arc radius** değeri, belirtilmediğinde alet yarıçapına eşittir. Belirtilen bir yarıçap en az 0.01 mm olmalı ve alet yarıçapından büyük olmamalıdır. Takım yolu notları, yuvarlatmanın köşede bıraktığı malzemeyi bildirir. Adaptive'in dönüşlü frezeleme (Trochoidal) yöntemi bu seçeneği reddeder, çünkü döngüleri yay hareketini zaten sağlar.

**Passes** üzerindeki **Rest machining**, daha küçük bir aletin önceki kaba talaş işleminin bıraktığını kesmesini sağlar. Etkinleştirin, **Rest stock from > Previous operations** seçeneğini seçin, ardından **Apply**. CamCraft, bu kurulumun önceki operasyonlarının bıraktığı ham parça malzemesini her kesim derinliğinde okur; girilen önceki alet ölçülerini gizler. **Rest allowance**, artık alanını önceki kesimle örtüşecek şekilde büyütür. Örneğin, bir cebe 12 mm'lik bir kesiciyle kaba talaş uygulayın, sonra kalan köşeleri temizlemek için arkasına 6 mm'lik bir Cep operasyonu yerleştirin. Programı sırayla oluşturun. Önceki operasyonlar bu derinliklerde hiçbir şey temizlememişse cebin tamamı kesilir; hiçbir şey kalmamışsa oluşturma "no rest material" (artık malzeme yok) bildirir.

Artık işleme Waterline, Offset rings ve Zigzag stratejilerini destekler; Auto, Waterline kullanır. Eski Pocket Adaptive stratejisi reddedilir. Eksik veya güncelliğini yitirmiş önceki takım yolları reddedilir ve mesajda adları belirtilir: "generate the program in order" (programı sırayla oluşturun) veya "regenerate the program in order" (programı sırayla yeniden oluşturun). Kayıtlı bir kesimi olan, bastırılmış önceki bir operasyon da redde yol açar; bastırmasını kaldırın veya **Entered tool** seçeneğini seçin; bu seçenek önceki kesimleri okumak yerine yazdığınız alet ölçülerine güvenir. Önceki operasyonlara dayalı artık işleme, eğik bir Cep operasyonunda reddedilir; eğmeyi kaldırın veya Entered tool kullanın. Önceden delinmiş giriş ile artık işleme birlikte kullanılamaz; bunlardan birini kapatın.

**Tabandan geçen bir delik ada değildir.** Bir cebin seçilen tabanından açılan delik, ada olarak ayakta bırakılmaz, üzerinden kesilir: boydan boya bir deliğin üstündeki düz havşa, düz havşaya sığan bir aletle cep olarak işlenir ve tabanında boydan boya delikler bulunan bir yivde, yivi enine kesen nervürler kalmaz. **Detect pockets / slots** (ve MCP aracı `detect_pockets`) yalnızca tabanın üzerinde malzeme duran iç halkaları ada olarak sayar ve diğerlerini `holes` olarak listeler.

**Açık bir cep, açık kenarının ötesine kadar kesilir.** Seçilen bir taban üzerindeki 2D Cep, ötesinde parça malzemesi bulunmayan her açık kenarı geçer: alet merkezi kenarın yarım alet yarıçapı ötesine gider, böylece kesici kenarı bir buçuk yarıçap aşar ve kenar boyunca ince bir kabuk veya bir cidarın kenarla buluştuğu köşelerde malzeme bırakmaz. **Stock to leave** yalnızca cidarlara uygulanır, açık kenara uygulanmaz. Kapalı bir cepte değişiklik yoktur; **Boundaries** ile kendiniz çizdiğiniz bir alanda da yoktur. Aletten biraz daha geniş olan açık bir çentik kesilir; aletten dar bir çentik reddedilir ve mesajda adı belirtilir (yaklaşık 84 derecenin altında keskin bir iç köşesi olan, seçilmiş açık bir taban da öyle). 3D Cep, seçilen yüzeylerinde aynı kuralı uygular.

<a id="pre-drilled-entry"></a>

### Önceden delinmiş giriş

**Entry positions (pre-drilled)** açıkken 2D Cep, 2D Adaptive, 3D Cep ve Yiv operasyonları, aynı kurulumda kendilerinden önce gelen bir Matkap operasyonunun açtığı delikten doğrudan aşağı dalma yapar. Diğer operasyon türlerinin tümü bu anahtarı reddeder ve mesajda adını belirtir. Delik yalnızca kanıtlandığında kullanılır (giriş için):

- delinen delik en az alet çapı artı her yanda 0.1 mm'dir;
- programda bu operasyondan önce gelen operasyonların bıraktığı ham parça, alet diskinin altında, giriş yapılan seviyeye kadar açıktır;
- matkap ucunun konisi yalnızca diskten daha geniş olduğu yerde sayılır.

Kanıtlanmamış bir delik hiçbir zaman boşluk olarak kabul edilmez. Kanıtlanmış bir delik yoksa (önde Matkap operasyonu yok, matkap çok dar, delik seviyenin üstünde bitiyor, alet merkezden kesen türde değil, 3+2 konumu), seçtiğiniz Entry (giriş) yöntemi geçerli kalır ve takım yolundaki bir not nedenini belirtir.

- **2D Pocket:** cep operasyonunda, kanıtlanmış deliklerden, kesimin içinden başlayıp dışarı doğru ilerleyebileceği delik kullanılır; her seviye bu delikten aşağı dalma yapar.
- **Slot:** yiv boyunca ilerleme, deliğe en yakın noktasından ikiye bölünür: kuyruk kısmının kesimi ileri yönde yapılır, ardından delikten yeni bir girişten sonra baş kısmı ters yönde kesilir. Yuvarlak tabanlı bir yiv (0'ın üzerinde bir **Floor radius**) henüz delikleri okumaz ve bunu adıyla belirtir.
- **2D Adaptive:** Spiral planı, alet diskini kendi deliği olarak alıp delikten büyür ve her seviye helis ve rampa olmadan bu delikten aşağı dalma yapar. Bunun için son kesim seviyesine kadar açık olduğu kanıtlanmış bir delik, kesici merkezi alanının en az 0.05 mm içinde bir merkez, merkezden kesen bir alet ve **Pass starts at** ayarının Auto olması gerekir. Artık işleme, dönüşlü frezeleme (Trochoidal) yöntemi ve **Do not touch** öğeleri henüz delikleri okumaz ve her biri bunu bir notla belirtir.
- **3D Pocket:** cep operasyonunun düz kademelemesinde her seviye; seviye düzlemine kadar açık olan, merkezi o seviyenin kesici merkezi alanı içinde bulunan ve bu alanın içindeki tek bir kirişin, planlanmış bir pasoyu kesmeden plana ulaştığı bir delikten aşağı dalma yapar. **Pass starts at** Inside veya Outside ayarı ve bir HSM planının hizmet verdiği seviyeler kendi girişlerini korur.

**Elle yazılan giriş noktası (2D Pocket).** Hiçbir Drill operasyonunun açmadığı bir delik, MCP `edit_operation` üzerinden `links.approach.predrilled_point` ile (`x`, `y`, `diameter`, `bottom_z` ve `hole_exists`) elle belirtilebilir. Nokta yalnızca deliğin gerçekten orada olduğunu söyleyen açık `hole_exists: true` seçimiyle ve yalnızca ön delikli girişi açık olan bir 2D Pocket (cep) operasyonunda kabul edilir. Bu seçim olmadan, başka bir operasyon türünde veya kullanılamayan bir sayıyla, adı belirtilerek reddedilir. Oluşturma sırasında nokta şu durumlarda sayısal değerlerle birlikte reddedilir: çap, alet çapına her iki tarafta 0.1 mm eklenmiş değerden küçükse; merkezi cebin kestiği bölgenin dışındaysa; `bottom_z` en derin kesimin üstündeyse; cep 3+2 konumlandırılmışsa veya dalma sütunu bir **Do not touch** yasak bölgesine giriyorsa. Kontrolleri geçen nokta, önceki Drill operasyonlarının deliklerine katılır; takım yolunda noktayı adıyla belirten ve hiçbir operasyon onu kanıtlamadığı için sizin seçiminize dayandığını söyleyen bir not bulunur. Noktayı düzenlemek takım yolunu güncelliğini yitirmiş duruma getirir.

## 2D Adaptive

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Küçük radyal kavramalı, döngülü cep pasolarının üstten görünümü.](../../../operation-paths.svg#Adaptive2D)

**Kullanım:** alet üzerinde sabit bir yanal yükle cebe kaba talaş işlemi; böylece alet, sabit bir yanal adımın izin verdiğinden daha derinde ve daha hızlı çalışabilir. Sert malzemelerde veya derin kaba talaşta Pocket yerine bunu seçin; aralığın yüke göre belirlendiği Pocket mekanizmasıdır.

**Seçimler:** Pocket (cep) ile aynı. DXF profilinde 2D Pocket seçimleri ve retleri geçerlidir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Paso sayısı | Optimum yük (D'nin yüzdesi) | yaklaşık 14.6 |
| Paso sayısı | Finiş payı | 0 |
| Yükseklikler | Talaş derinliği | 5 |
| Giriş hareketi / Çıkış hareketi | Giriş | Helis, yarıçap 1 |

Adaptive ve Offset halkaları pasolarını bir yanal adımla değil, **Optimal load** x alet çapı ile aralıklandırır. 2D Adaptive için ya da Adaptive veya Offset halkalarındaki bir 2D veya 3D Pocket (cep) için `stepover` belirten bir MCP veya betik çağrısı adı belirtilerek reddedilir: `optimal_load` değerini ayarlayın (yanal adım / alet çapı, en fazla 0.5) ve `stepover` değerini vermeyin. Daha önceki bir çağrının kaydettiği yanal adım reddedilmez.

Helis girişi, ardından gelen ilk turun planlayıcının yük sınırı içinde kalacağı kadar az eğimli tutulur. Daha dik bir helis adımı bu sınırda tutulur ve takım yolu bunu bildirir ("adaptive: helix pitch held at ... mm"). Sınır, bir helisin post edebileceğinden daha fazla tur gerektirdiğinde cep adı belirtilerek reddedilir; rampa veya dalma girişi ya da daha derin bir seviye kullanın.

2D ve 3D Adaptive operasyonlarının dönüşlü frezeleme (Trochoidal) temizleme pasoları kavrama sınırına göre denetlenir. Bir temizleme pasosu sınırdan fazlasını alıyorsa paso kendiliğinden derinlik kademeleriyle iner ve takım yolu adlandırılmış bir bilgilendirme uyarısı gösterir.

**Entry positions (pre-drilled)** açıkken Spiral planı, kurulumdaki daha önceki bir Drill operasyonunun kanıtlanmış bir deliğinden başlayabilir; bkz. [Ön delikli giriş](#pre-drilled-entry).

**Method**, Spiral veya Trochoidal seçer. Trochoidal (dönüşlü frezeleme), adaların çevresindeki paralel kollar da dahil olmak üzere cebin orta hatlarını izler, ardından köşeleri temizler. **Method = Trochoidal** seçildiğinde şu ek kumanda öğeleri görünür:

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Paso sayısı | Maks. kavrama | 90 derece; bu sınırı korumak için ileri adım küçülür |
| Paso sayısı | Döngü genişliği | Tüm boş alan; isteğe bağlı olarak döngü merkezlerinin taradığı bandı sınırlayın |
| Paso sayısı | Geri dönüş | Auto: güvenlik mesafesi izin verirse 0.3 mm mikro kaldırma, aksi halde Retract (geri çekme) |
| Paso sayısı | Mikro kaldırma yüksekliği | Microlift seçildiğinde 0.3 mm |
| İlerleme hızları | Dönüş ilerleme hızı | Kesme ilerleme hızı; isteğe bağlı olarak başka bir ilerleme hızı belirtin |

Maks. kavrama 0 değerinden büyük ve en fazla 180 derece olmalıdır. Belirtilen döngü genişliği pozitif olmalıdır; kullanılabilir kanal gerçek genişliğini sınırlar. Güvenlik mesafesi düzleminin üstüne çıkan bir mikro kaldırma reddedilir. Dönüşün daha yükseğe çıkması gerekiyorsa Retract (geri çekme) seçin. Bu kumanda öğeleri Spiral için geçerli değildir.

**Pass starts at** (Passes sekmesi) her seviyenin nereden başlayacağını belirler. 2D Offset üzerindeki seçenekle aynıdır:

- **Auto**, 2D Adaptive operasyonunun her zaman kestiği kesim planıdır.
- **Outside** alanın dış kenarından başlar ve içeri doğru ilerler. Alan, malzemesiz boşlukta bir giriş için yer kalacak şekilde ham parça kenarının ötesine uzanıyorsa adaptif plan bandı bu boşluktan içeri doğru keser ve parça cidarında biter. Uzanmıyorsa (örneğin aletin ham parçaya değdiği yerde duran bir Outside kapsaması veya kapalı bir cep), Offset halkaları alanı dış kenarından içeri doğru keser ve operasyonun notları bunu belirtir.
- **Inside**, adasız bir cebin ortasından başlar ve cidarına doğru büyür (adaptif plan). İçinde adalar veya bir parça bulunan bir alan, ada veya parça cidarından dışarı doğru Offset halkalarıyla kesilir ve notlar bunu belirtir.

Dönüşlü frezeleme (Trochoidal) yönteminde halka sırası yoktur: Inside ve Outside seçeneklerini reddeder.

**Do not touch** (Geometry sekmesi, **Boundaries**): her iki yöntemde de 2D Offset ile aynıdır. 2D Adaptive tüm seviyeler için tek bir alan planlar; bu nedenle yasak bölgesi, tabandan güvenlik mesafesi yüksekliğine kadar her seviyeyi kapsar. Kesimin üstünden daha alçak olan korumalı bir öğenin yanında, yasak bölgeyi seviye seviye uygulayan 2D Offset operasyonundan daha fazla ham parça malzemesi bırakır.

**Sık görülen retler:** Pocket (cep) ile aynı. **Method = Trochoidal** (dönüşlü frezeleme) ile Auto dışında bir **Pass starts at** değeri.

## 2D Offset

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Bir cebin içindeki eşmerkezli öteleme pasolarının üstten görünümü.](../../../operation-paths.svg#Offset2D)

**Kullanım:** sabit bir yanal adımla, sınırdan içeri doğru eşmerkezli halkalar halinde cebe kaba talaş işlemi. Sabit bir yük yerine eşit bir öteleme deseni istendiğinde Adaptive yerine bunu seçin.

**Seçimler:** Pocket (cep) ile aynı. **Ayarlar:** Yanal adım 3, Talaş derinliği 5, Finiş payı 0, Giriş Helis yarıçapı 1.

DXF profilinde 2D Offset, 2D Pocket (cep) ile aynı seçimleri alır.

**0.26.0 sürümünde bilinen sorun:** 2D Offset üzerinde **Inside** ve **Outside**, amaçlanan düz seviye halkaları yerine rampalı doğrusal kesimler ve kaldırmalar üretebilir. Post işleminden önce bu takım yollarını inceleyin; bu durum işi etkiliyorsa **Auto** kullanın. Bu sürüm notu, düzeltmeleri içeren bir derleme yayımlanana kadar geçerlidir.

**Pass starts at** (Passes sekmesi) her seviyenin nereden başlayacağını belirler:

- **Auto**, kapalı bir cebin halkalarını alanın ortasından dışarı doğru keser. 2D Offset operasyonunun her zaman uyguladığı kesim sırası budur. Bir parçanın çevresinde **Auto**, Inside veya Outside seçer (aşağıya bakın).
- **Outside** alanın dış kenarından başlar ve içeri doğru ilerler. Her halka, bir önceki halkadan bir yanal adım içeridedir. Parça cidarı en son gelir. Outside kapsamasında dış kenar, ham parça kenarıdır: her seviye ham parçanın dışından başlar ve parça cidarında biter. Ham parçada tam genişlikli yivleri önlemek için bunu kullanın.
- **Inside** parça veya ada cidarından başlar ve dışarı doğru ilerler. Her halka cidarları izler ve dış kenar en son gelir.
- İki lobun öteleme halkalarının birleştiği yerde halkalar artık birleşme noktasında tam genişlikli bir paso kesimi yapmaz.
- Bazı kesimler yine de tam alet genişliğinde talaş alır. Bu durumda takım yolu, durumu adıyla belirten bir **Pass start** uyarısı gösterir:
  - Kapalı bir cepte **Outside**: ilk halka cep cidarı boyunca ilerler.
  - Outside kapsamasında **Inside**: ilk halka parça cidarı boyunca ilerler.
  - Bir adanın çevresinde **Inside**: ilk halka ada cidarı boyunca ilerler.
  - Alet artı bir yanal adımdan daha dar bir yer veya başlangıç kenarının ulaşmadığı ham parça.
- Bir deliğin içindeki malzeme (içi boş bir çıkıntının deliği, halka biçimli bir parçanın içindeki ham parça) kendi kenarından başlar. **Inside** ile başlanacağı bir delik olmadığından, **Auto** seçeneğinin yaptığı gibi ortadan dışarı doğru kesilir ve bir not bunu belirtir.
- Başlangıç tarafından gelen halkalar kesilmemiş malzeme bırakacaksa bu alanda bunun yerine **Auto** sırasıyla kesim yapılır ve bir **Pass start** uyarısı, halkaların ne kadar alan bırakacağını bildirir.

Alan bir parçanın çevresinden dolaşıyorsa (Outside kapsaması), Auto, Inside ve Outside aynı halkaları keser. Halkalar parçanın ötelemeleridir ve alet merkezinin erişebildiği alana göre kırpılır. Parçanın iki tarafından gelen halkaların birleştiği yerde, daha küçük adımlı dolgu halkaları aralarındaki bandı keser. Seçim yalnızca başlangıç tarafını ve halka sırasını değiştirir:

- **Inside** önce parça cidarında kesim yapar ve dışarı doğru ilerler.
- **Outside** aynı halkaları ters sırada keser: kesime önce dış kenardan başlanır, parça cidarı en sondur. Hiçbir halka parça cidarında durmaz.
- **Auto**, ham parça biliniyorsa ve alanın dış kenarı çepeçevre malzemesiz boşluktaysa Outside seçer. Diğer her durumda Inside seçer.

Tam alet genişliğindeki her kesim takım yolunda adıyla belirtilir. Post işleminden önce bu notları okuyun.

**Start** ve **Exit** (Entry and exit grubu) her seviyenin nereden giriş ve çıkış yapacağını belirler. **Type X Y** düğmesine tıklayıp model X ve Y değerlerini yazın ya da **Pick start** veya **Pick exit** düğmesine tıklayıp ardından görüntü alanına tıklayın.

- Her seviyenin ilk halkası, başlangıç noktasına en yakın noktasından başlar. Dalma, helis veya rampa orada aşağı iner. Arc girişi ham parçanın dışında, malzemesiz boşlukta aşağı iner ve yayı halkayla orada buluşur. **Pass starts at** hangi halkanın ilk olacağını seçer.
- Her seviyenin son halkası, çıkış noktasına en yakın noktasına kadar devam eder ve alet orada kalkar.
- Bir nokta, halkasından en fazla 1.5 alet çapı uzakta olabilir. Daha uzaktaki bir nokta veya oraya sığmayan bir giriş reddedilir ve mesaj reddedilen öğeyi adıyla belirtir. Nokta taşınmaz.
- Eğik (3+2) bir 2D Offset bu noktaları kabul etmez.

**Approach distance** (**Lead in / Lead out** sekmesi, **Approach** grubu), **Pass starts at** ayarı **Inside** veya **Outside** olduğunda geçerlidir. Bu, aletin ilk kesime doğru ilerlemeden önce boşlukta, malzemeye değmeden kesim derinliğine indiği noktanın ham parça kenarının dışındaki uzaklığıdır. Varsayılan değer 2 mm'dir ve sıfıra izin verilir. Auto için bu satır gizlenir. 2D Cep ve 2D Adaptive'de de aynı satır vardır. Bir düzenleme tek bir geri alma adımıdır ve proje dosyası değeri saklar. Aracılar (agent) bunu `edit_operation` veya `add_operation` ile `links.approach.approach_distance` olarak ayarlar. Negatif bir değer, öğeyi adıyla belirten şu mesajla reddedilir: "the approach distance outside the stock must be zero or a positive length in mm" (ham parça dışındaki yaklaşma mesafesi sıfır veya mm cinsinden pozitif bir uzunluk olmalıdır).

**Düzlem içi halka bağlantıları ve adı belirtilen kaldırmalar:** bir parçanın çevresindeki Waterline ve Offset rings pasolarında (2D Offset, 2D Cep ve 2D Adaptive halka yedeğinde), **Pass starts at** ayarı **Inside**, **Outside** veya **Auto** ise halkalar derinlikte kalır ve kesim düzleminde bağlanır. **Inside** ve **Outside** ayarlarında, ham parça kenarının eğri bir parça cidarına yakın olduğu yerlerde CamCraft, küçücük cidar bölümleri ayırmak yerine parça cidarını tek bir cidar olarak okur (her iki taraftaki yay düzleştirme farklarını kapsayan 10 um'lik bir sınırlama toleransı kullanır); böylece parçanın üzerinden küçücük bölümlere kaldırma yapılması ve orada malzemeye dalma önlenir. CamCraft ya boşluktan veya önceden kesilmiş malzemeden geçen düz bir ilerleme kirişini ya da alanın kenarı boyunca **Max stay-down distance** içinde kalan ve tam alet genişliğinde kesim yapmayan bir yürüyüşü kanıtlar. Alet yalnızca hiçbir düzlem içi bağlantı kanıtlanamadığında kaldırılır ve **Lead in / Lead out > Linking > Between passes** ayarına uyulur: **Between passes** ayarı **Clearance plane** ise güvenlik mesafesi yüksekliğine, **Between passes** ayarı **Retract plane** veya **Keep down** ise geri çekme düzlemine kaldırılır. Kaldırmalar nedene ve düzleme göre gruplanır. Her grup; düzlemi (`the tool lifted to the clearance height` veya `the tool lifted to the retract plane`), kaldırma sayısını, ilk kaldırma konumunu ve nedeni (temiz alandan çıkılması, bir Do not touch bağlama aparatına çarpılması, planlanan bir kesimin üzerinden geçilmesi, kesilmemiş ham parçanın tam alet genişliğinde kesilmesi, en büyük aşağıda kalma mesafesinin aşılması veya onaylanmış alan bulunmaması) belirten bir not ekler. Kapalı cepler, Zigzag sıraları ve Adaptive spiralleri önceki bağlantılarını korur.

**Boşlukta yay girişi:** bir parçanın çevresindeki halka pasolarında **Pass starts at** ayarı **Inside** veya **Outside** (ya da çözümlendikten sonra **Auto**) iken **Entry > Type = Arc** seçilirse bir **Arc** girişi elde edilir: alet, ham parça kutusunun dışında, alet yarıçapı artı **Approach distance** kadar uzakta boşlukta dalar, ilerleme hızıyla kesim derinliğine iner ve kesim düzleminde teğet bir G17 yayı ile ilk halkaya geçer. **Arc radius** varsayılan olarak alet çapıdır (`Auto`) ve **Arc sweep** varsayılan olarak 90 derecedir (`Auto`, en fazla 90 derece); anma yarıçapı sığmazsa CamCraft art arda en fazla dört kez yarıya indirmeyi dener ve daha küçük bir yarıçap kullandığında bir not ekler. Anma yarıçapı ve bu dört küçük yarıçap en fazla beş deneme demektir. **Outside** ayarında **Arc** ile boşlukta hiçbir giriş sığmazsa, takım yolu oluşturma helise veya rampaya geri dönmek yerine öğeyi adıyla belirten bir mesajla (`entry refused: no air room for an Outside entry...`) reddeder; malzemenin üzerine yapılan bir kaldırmadan sonraki yeniden girişte önce boşluktan bir giriş hareketi, ardından o derinlikte zaten kesilmiş tabana dalma denenir ve ikisi de sığmazsa öğeyi adıyla belirten bir mesajla reddedilir. Boşluktaki yer, ham parçanın alet ekseni boyunca görülen tüm siluetine göre belirlenir; bu nedenle model ham parçanın ince bir flanşı da hesaba katılır: 2D Offset ve halkalarına geri dönen bir 2D Adaptive asla bu flanşın içinden aşağı inmez. Boşluktan gelen hiçbir giriş hareketinin flanşı aşıp parçaya ulaşamadığı yerde seviye, öğeyi adıyla belirten bir mesajla reddedilir ("no air room for an Outside entry"). Gövdeden daha geniş tek taraflı bir flanş **Outside** için reddedilir ve böyle bir flanşın yakınında **Auto** ayarındaki bir 2D Offset de Inside'a geri dönmeden reddeder. **Inside** ayarında **Arc** ile boşlukta hiçbir giriş sığmazsa CamCraft, adı belirtilen bir Helix veya Ramp yedek girişi kullanır (uyarı niteliğinde `entry_stand_in` uyarısı) ya da ikisi de sığmazsa öğeyi adıyla belirten bir mesajla reddeder.

**Yedek dalma uyarısı:** 2D Cep ve diğer düzlemsel seviye dizilerinde, seçilen giriş (helis, rampa veya yay) bir seviyeye sığmazsa onun yerine dalma ilerlemesiyle eksenel bir dalma yapılır. Operasyon bu durumda, seviyeleri sayan ve ilk hareketi belirten tek bir uyarı niteliğinde uyarı (MCP üzerinden `stand_in_dive`) taşır; takım yolu notları her dalmanın nerede yapıldığını belirtir. Önceden bunu yalnızca notlar söylüyordu. Kesim yine de doğrulandığı için post işlemi engellenmez. Seçilen girişin sığması için daha küçük bir helis yarıçapı, rampa açısı veya yay yarıçapı ya da daha geniş bir alan kullanın; yedek girişi koruyacaksanız da dalma kesimi yapabilen bir alet kullanın.

**2D Offset'te Arc'a otomatik geçiş:** **Entry > Type** hâlâ varsayılan **Helix** iken **Pass starts at** ayarını **Auto**'dan **Inside** veya **Outside**'a değiştirirseniz, **Apply** veya **Generate** seçtiğinizde **Entry** otomatik olarak **Arc** olur (tek bir geri alma adımı hem **Auto**'yu hem de **Helix**'i geri getirir). Aynı geçiş, `"entry"` verilmediğinde MCP `add_operation` ve `edit_operation` için de uygulanır. CamCraft şu durumlarda seçtiğiniz girişi korur: aynı MCP çağrısında `"entry"` açıkça ayarlandığında, bir kesim reçetesi uygulandığında, **Plunge** veya **Ramp** önceden seçilmiş olduğunda, **Auto**'ya geri döndüğünüzde veya **Inside** ya da **Outside**'a geçtikten sonra **Helix**'i yeniden seçtiğinizde.

**Açıkça seçilen Helix, Ramp veya Plunge girişi:** dört giriş tipinin tümü (**Plunge**, **Ramp**, **Helix** ve **Arc**) **Lead in / Lead out > Entry > Type** üzerinde seçilebilir kalır. **Pass starts at** ayarı **Inside** veya **Outside** iken **Helix**, **Ramp** veya **Plunge** seçimini korursanız CamCraft seçilen girişi seçildiği gibi çalıştırır (çıkmaz durumda rampaya otomatik geri dönüş yoktur), **2D Offset**'in **Lead in / Lead out** sayfasında **Type** alanının hemen altında Arc önerisini gösterir ve oluşturma sırasında engelleyici olmayan tek bir uyarı verir (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Kesim doğrulandıktan sonra bu uyarı yüzünden post işlemi engellenmez.

**Do not touch** (Geometry sekmesi, **Boundaries**): tüm alet takımı (kesici ağızlar, sap ve takım tutucu) boyunca her kesimden, dalmadan, rampadan, helisten, aşağıda kalma hareketinden ve hızlı hareket bağlantısından korunacak yüzeyleri veya kenar zincirlerini seçin. **Clearance**, **Stock to leave** değerine ek olarak fazladan bir 3D güvenlik mesafesi belirler. Operasyon seçiliyken korunan yüzeyler ve kenarlar görüntü penceresinde vurgulu kalır.

**Uyumluluğu bozan dosya değişikliği:** korumalı operasyonlar proje biçimi sürüm 73'ü gerektirir. Yalnızca sürüm 72 veya daha eskisini destekleyen eski bir yapı, daha yeni dosyayı reddeder. Dosyayı açıp korumayı yok sayamaz. Eski projeler hiçbir korumalı seçim olmadan yüklenir. Eski bir yapıya dönmeniz gerekiyorsa eski bir kopya saklayın.

**Sık görülen ret nedenleri:** Cep ile aynı; ayrıca operasyonun işleme seçiminde veya Include sınırlamasında zaten bulunan bir öğeyi seçmek ya da korunan bir öğenin çevresinde güvenli kesim için yer bırakmamak.

## Yiv

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Yivin uç noktaları arasındaki düz pasoların üstten görünümü.](../../../operation-paths.svg#Slot)

**Kullanım amacı:** iki nokta arasında, belirli genişlikte düz bir yiv. Yiv elle yazılır veya seçilen uygun yiv geometrisinden alınır; **Detect pockets / slots**, tanınan bir yivin merkez çizgisi boyunca bir tane oluşturabilir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometri | Yiv genişliği | 4 |
| Geometri | A ötesine uzat / B ötesine uzat | 0 / 0 |
| Geometri | Taban yarıçapı | 0 (düz taban) |
| Paso sayısı | Yanal adım / Finiş payı | 3 / 0 |
| Paso sayısı | Paso başlangıcı | Auto (sabit) |
| Yükseklikler | Talaş derinliği | 5 |
| Giriş hareketi / Çıkış hareketi | Giriş | Dalma, helis yarıçapı 1 |

Yiv operasyonu her derinlikte tek bir kesintisiz paso keser. Kesme genişliği alet çapına eşit olduğunda merkez çizgisini izler. Daha geniş bir kesim sıraları birleştirir ve cidarlar boyunca bir turla sona erer.

**Bir DXF profilinden eğri merkez çizgisi.** Çizgilerden ve teğet yaylardan oluşan tek bir açık zincir seçin. Yivin uçları zincirin uçlarından alınır ve yazılan genişlik geçerli kalır. Yiv ve Dönüşlü frezeleme yivi operasyonları zinciri izler; işleme alanı, genişliğin zincir boyunca süpürdüğü kanaldır. Şunlar, öğeyi adıyla belirten bir mesajla reddedilir: zincirde keskin bir köşe ("the picked centerline has a sharp corner"), yiv genişliğinin yarısından daha dar yarıçaplı bir yay ("the picked centerline bends at a radius of ...") ve aletten daha dar bir yiv. Eğri bir merkez çizgisinde uç uzatmaları, yuvarlak taban, başlangıç veya çıkış seçimleri, önceden delinmiş giriş ve sıra uçlarında yay dönüşleri henüz kullanılamaz. Bir kıvrımda Dönüşlü frezeleme yivi, kanalın tamamını dolduran döngüleri reddedebilir ("the centre line turns too tightly for loops this wide"): döngü genişliğini kanaldan biraz daha küçük ayarlayın.

Yiv sıralarının birleştiği köşeleri yuvarlatmak için **Passes** üzerinde **Arc turns at row ends** seçeneğini açın. **Arc radius = tool radius** otomatik ayardır. Bir **Arc radius** girmek için bu seçeneğin işaretini kaldırın. Tek sıralı bir yivde yuvarlatılacak dönüş yoktur. Daha geniş yivlerde, yuvarlatma nedeniyle kalan malzeme için takım yolu notlarını okuyun.

Satıh frezeleme, 2D Kontur ve Yiv operasyonlarında yay dönüşleri varsayılan olarak kapalıdır. Açıkça girilen bir yarıçap en az 0.01 mm ve en fazla alet yarıçapı kadar olmalıdır.

A ve B alanları Geometry sekmesinde kendilerine ait **Manual** bölümünde yer alır; yiv genişliği ve uzatma satırları bu bölümün dışında kalır. Operasyonda Geometry sekmesi açıkken, hiçbir şey seçili değilse ve Properties görünüyorsa, görünüm penceresi A ve B noktalarını çarpı işaretleriyle gösterir ve aralarındaki çizgiyi çizer. İşaretler, siz Apply'ı seçmeden önce de her düzenlemeyi izler. Bunlar yalnızca görüntüleme amaçlıdır; geri alınabilen parametre değişikliği, onaylanan düzenlemedir.

**Düzenleme sırasında genişlik ve ek ölçü kontrolü:** **Slot width**, **Stock to leave** veya **Floor radius** değiştirildiğinde, düzenlemeyi onayladığınız anda (uygulamada **Apply** ile ve MCP `edit_operation` üzerinden) alet geçmesi kontrol edilir; alet için geçme mümkün değilse belge değiştirilmeden bırakılır. Kullanılabilir alan `width - 2 * stock_to_leave` kadardır; alet çapının bu alana eşit olduğu tam genişlikte bir merkez hattı kesimine izin verilir, daha geniş her alet ise adı belirtilerek reddedilir (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less` veya `width - 2 * stock_to_leave <= 0` olduğunda `no tool fits - make the stock to leave smaller`). Mevcut dar bir yivde ilerleme hızları veya yükseklikler gibi ilgisiz alanları düzenlemek yine başarılı olur, böylece eski operasyonlar düzenlenebilir kalır.

**Sık görülen retler:** "slot is narrower than the tool" (yiv aletten dar); "slot width must be positive" (yiv genişliği pozitif olmalıdır); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (alet yivden geniş: daha küçük bir alet seçin).

**Floor radius**, küresel uçlu parmak freze ile kesilen, yuvarlak tabanlı bir yiv (radyüslü bir kanal) oluşturur. Sıfır, düz taban demektir. Bottom Z, yuvarlak tabanın en alt noktasıdır: kürenin ucu bu noktaya merkez hattında ulaşır ve küre merkezi bunun bir küre yarıçapı üzerindedir. Küre yarıçapına eşit bir taban yarıçapı, her derinlikte merkez hattı boyunca tek bir paso verir. Daha büyük bir taban yarıçapı, aralarındaki mesafe **Stepover** değerini aşmayan sıralar verir. Sıralardan biri her zaman merkez hattı üzerindedir ve iki yandaki sıralar birbirinin ayna görüntüsüdür. Her sıra, kürenin tabana değdiği derinliğe kadar kesilir ve alet sıralar arasında güvenlik mesafesi yüksekliğine kalkar. Daha küçük bir yanal adım, tabanda daha alçak tırtıklar bırakır. **Stock to leave**, tabana dik ölçülmek üzere duvarlarda ve yuvarlak tabanda kalır.

İki uçta, her sıra tam derinliğinde yuvarlak uç duvarına kadar ilerler. Bu nedenle yuvarlak enine kesit uç duvarına kadar devam eder: tabanın ucu döndürülmüş (küresel) bir şekil değildir. Parça küresel bir uç gerektiriyorsa bir 3D operasyon kullanın.

Şunlar adı belirtilerek reddedilir: düz tabanda küresel uçlu parmak freze (taban köşeleri kesilmeden kalır), yuvarlak tabanda düz uçlu veya köşe radyüslü parmak freze, küre yarıçapından küçük bir taban yarıçapı, yiv genişliğinin yarısından küçük bir taban yarıçapı ve yuvarlak tabanı için fazla sığ bir yiv.

**Entry positions (pre-drilled)** açıkken Yiv operasyonu, aynı kurulumda kendisinden önce gelen bir Matkap operasyonunun açık olduğunu kanıtladığı bir delikten dalma yapar; aksi halde istediğiniz giriş yöntemi geçerli kalır ve bir not nedenini belirtir. Bkz. [Önceden delinmiş giriş](#pre-drilled-entry).

**Extend past A** ve **Extend past B**, pasoyu yivin uzunluğu boyunca her ucun ötesine uzatır. Değerler sonlu olmalı ve negatif olmamalıdır. Uzatmalar yine parça kontrollerinden geçer. Korunan malzemenin içine giren bir uzatma, post işlemini engeller.

## Dönüşlü frezeleme ile yiv

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Bir yiv boyunca ilerleyen, üst üste binen döngülerin üstten görünümü.](../../../operation-paths.svg#TrochoidalSlot)

**Kullanım amacı:** aletten daha geniş bir yivi, aletin kavramasını düşük tutan küçük döngüsel pasolarla boşaltmak. Sert malzemede veya tam genişlikte bir yiv kesimi aleti aşırı yükleyecekse, Yiv operasyonu yerine bunu seçin.

**Geometri:** Yiv operasyonundaki gibi elle girilir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | A / B | (-20, 0) / (20, 0) |
| Geometri | Yiv genişliği | 16 |
| Geometri | Döngü genişliği | Tüm kullanılabilir alan (genişlik eksi alet) |
| Yükseklikler | Talaş derinliği | 5 |
| Paso sayısı | İleri adım | 1 |
| Paso sayısı | Maks. kavrama | 90 derece |
| Paso sayısı | Geri dönüş | Microlift, yükseklik 0.3 (veya geri çekme) |
| Paso sayısı | Yumuşatma yarıçapı | 1 |
| Paso sayısı | Paso başlangıcı | Auto (sabit) |
| İlerleme hızları | Dönüş ilerleme hızı | 2 x kesme ilerleme hızı |

Her derinlikte alet bir giriş deliği açar ve yiv boyunca üst üste binen döngüler keser. Microlift dönüşü, az önce kestiği yayı biraz daha yüksek bir Z değerinde geri izler. Kesim bu sırayla ilerler, böylece her döngü bir önceki kesimin boşalttığı malzemeden başlar.

**En uzun ileri adım.** İki döngü arasında cidarda küçük bir tepecik kalır; giriş deliğinden ilk döngüye kadar olan aralık ise daha da geniştir: geniş bir kanalda bir alet yarıçapından daha geniştir. Operasyon, tepecikleri alet çapının 6.7 % değerinden (10 mm bir alet için 0.67 mm) yüksek olan bir ileri adımı reddeder ve uygun olan en uzun adımı belirtir. Bir alet yarıçapı kadar bir adım dar bir kanala uygundur; geniş bir kanal daha kısa bir adım gerektirir ve çok geniş bir kanalda hiçbir ileri adım uygun olmaz - ret mesajı daha büyük bir alet ya da bir Pocket (cep) veya Adaptive operasyonu önerir. Varsayılan 90 derecelik takım kavraması sınırı, daha uzun bir adımı kısaltır. Ayrı bir finiş paso konturu yapmak zahmete değecekse bir not tepeciği belirtir.

**Sık görülen retler:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanal, aletin döngü yapması için fazla dar - kesimini düz bir Slot (yiv) operasyonu olarak yapın); "a loop width of ... leaves the channel" (döngü genişliği kanalın dışına çıkıyor); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (ileri adım, aletin erişemediği bantlar bırakıyor; bu alet ve kanal için tepecik yasası en fazla belirtilen adıma kadar sağlanır; çok geniş bir kanalda hiçbir ileri adım bunu sağlamaz - kesimi daha büyük bir alet ya da bir Pocket (cep) veya Adaptive operasyonu yapar); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (microlift, dönüşü güvenlik mesafesi düzleminin üzerinde ilerleme hızıyla hareket ettirirdi - daha yükseğe çıkmak için Retract (geri çekme) dönüşünü kullanın).

<a id="slot-undercut"></a>

## Yiv serbest kesme

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Kesicinin duvarın dışında aşağı inişini, tavanın altında yana doğru ilerleyişini ve geri çıkışını gösteren kesit görünümü.](../../../operation-paths.svg#SlotUndercut)

**Kullanım amacı:** bir yivin, altta ağzındakinden daha geniş olan kısmı: T yivi, kama yuvası, kırlangıç kuyruğu, yuvarlak bir serbest kesme kanalı. Kesicinin kafası boynundan daha geniştir, bu yüzden yivin içine yukarıdan inemez. Duvarın dışında aşağı iner, derinlikte yana doğru ilerleme hızıyla yivin içine girer, her pasoyu orada keser, aynı yoldan ilerleme hızıyla geri çıkar ve ancak ondan sonra yukarı kalkar.

**Alet:** T yivi, kama yuvası, kırlangıç kuyruğu veya lolipop kesici. Alet kütüphanesinde çap kafanın çapıdır, ağız boyu kafanın yüksekliğidir, sap çapı ve uzunluğu ise boynunkilerdir. Kırlangıç kuyruğu kesicinin uç açısı, alt yüzeyi ile yan yüzü arasındaki açıdır (60 derecelik bir kırlangıç kuyruğu için 60). Lolipop kesicinin ağız boyu, boynun küreden ayrıldığı yere kadardır.

**Geometri:** elle girilir. A ve B, yivin merkez çizgisinin uçlarıdır. 0 bombe düz bir yivdir; başka herhangi bir değer merkez çizgisini A'dan B'ye bir yay yapar (yay açısının dörtte birinin tanjantı, saat yönünün tersine pozitif).

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | A / B | (-20, 0) / (20, 0) |
| Geometri | Bombe | 0 (düz) |
| Geometri | Serbest kesme genişliği | 20 |
| Geometri | Giriş yaklaşma mesafesi | 15 |
| Geometri | Boyun yivi genişliği | 0 (boynun üzerinde hiçbir şey yok) |
| Yükseklikler | Alt Z | serbest kesmenin tabanı (kesicinin ucu) |
| Paso sayısı | Yanal adım | 3 |

Serbest kesme genişliği, kesicinin en geniş noktasında ölçülür: T yivi veya kama yuvası kesicisinin çevre kenarı, kırlangıç kuyruğu kesicinin uç köşesi, lolipop kesicinin ekvatoru. İlk paso merkez çizgisinde ilerler. Sonrasındaki her paso çifti, serbest kesmeyi yanal adım kadar genişletir.

**En geniş yanal adım.** Slot Undercut (yiv serbest kesme), iki paso arasında bir şerit bırakan yanal adımı reddeder. T kanal veya kama kanalı frezesi, tabanındaki düz kısım kadar, yani kafa çapından iki köşe radyüsü çıkarıldığında kalan kadar temizler; bu nedenle 1 mm köşe radyüslü 10 mm bir freze en fazla 8 mm alır. Kırlangıç kuyruğu frezesi, kafasının dar ucu kadar temizler: kafa yüksekliği 5 mm olan 20 mm, 60 derecelik bir kırlangıç kuyruğu frezesi en fazla 14.226 mm alır. Lolipop frezesi en fazla bilye çapı kadar alır; bilye tabanda sırtlar bırakır ve bu sırtlar yüksek olduğunda bir not bunları belirtir. Şerit kalamayacak kadar dar bir yiv her yanal adımı kabul eder.

Giriş yaklaşma mesafesi, A noktasından yivin çizgisi boyunca geriye doğru, kesicinin aşağı inip yukarı çıktığı noktaya kadar olan mesafedir. Bu noktayı ham parçanın dışına veya önceki bir operasyonun kestiği bir cebin içine yerleştirin.

Önce bir Yiv operasyonuyla boyun için yivi kesin ve genişliğini boyun yivi genişliği olarak girin. Üstü açık olan bir kırlangıç kuyruğu veya kama yuvası için boyun yivi gerekmez.

**Post işlemini engelleyen kontroller:** malzeme kesicinin kafasının içinde veya üzerinde dururken yapılan bir Z hareketi ("moves the undercut cutter in Z with material in or over its head"); kafanın üzerindeki malzemenin içinde kalan boyun veya takım tutucu ("shank/ holder ... collides with the uncut stock"); eksik veya fazla dar bir boyun yivi buna yol açar; parçanın içine giren kafa veya boyun.

**Sık görülen ret mesajları:** "entry slot ... mm is too narrow for the ... mm cutter neck" (giriş yivi kesici boynu için fazla dar); "undercut width ... mm is narrower than the ... mm cutter head" (serbest kesme genişliği kesici kafasından dar); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (yanal adım, aletin erişemediği şeritler bırakıyor); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut - yiv serbest kesme; T kanal, kama kanalı, kırlangıç kuyruğu veya lolipop frezesiyle kesim yapar).

**Simülasyon:** ham parça görünümü kafanın ve boynun gerçek şeklini kaldırır, böylece serbest kesme tavanının altında görünür. Post işleminden önce çalışan program kontrolü ham parçayı yukarıdan okur ve bir serbest kesmenin ham parçasını olduğu gibi bırakır; serbest kesmeyi bunun yerine yukarıdaki kontroller değerlendirir.

## İz sürme

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Seçilen bir zinciri izleyen merkez hattı yolunun üstten görünümü.](../../../operation-paths.svg#Trace)

**Kullanım amacı:** aletin merkezini seçilen kenarlar boyunca bir derinlikte tam olarak yürütmek: kanallar, çizgi markalama, bir zincir boyunca kesme. Alet ofseti uygulanmaz, bu nedenle herhangi bir freze veya konik bir alet kullanılabilir.

**Seçimler:** açık veya kapalı kenar zincirleri. **Ayarlar:** Heights sekmesinde Top Z, Bottom Z ve talaş derinliği 5, Feeds sekmesinde ilerleme hızları. Passes sekmesi yoktur. **Sık görülen ret:** kullanılabilir hiçbir şey seçilmediğinde "empty trace region" (boş iz sürme bölgesi).

3D parça olmadan ham parçayı markalamak için ham parçanın üzerine bir eskiz yerleştirin ve profili, tek tek zincirleri veya bir katmanı seçin. İz sürme ve Gravür operasyonları açık ve kapalı zincirleri izler ve dairesel yayları korur. Alet ayrı çizgiler arasında yukarı kalkar. Doğrulama, markalamayı ham parçaya göre kontrol eder ve kesim güvenli değilse post işlemini engelleyebilir.

**Geometry > Boundary > Boundaries** altındaki **Do not touch**, model yüzeylerini veya kenar zincirlerini korur. **Pick protected** seçeneğini seçin, seçimi bitirin ve **Apply** düğmesine basın. İz sürme, kesim hareketlerini korunan öğelerin çevresinde böler ve girişleri, yukarı kalkışları ve hızlı hareket bağlantılarını tüm alet montajına göre kontrol eder. **Clearance** ek mesafe bırakır; tamamen engellenen bir kesim adı belirtilerek reddedilir. Ret mesajı yalnızca ilkini değil, aletin karşılaştığı her korunan öğeyi adıyla belirtir; böylece hepsini tek seferde düzeltebilirsiniz. Aynı öğeyi hem işleme hem de koruma seçimine koymayın.

Trace, model X ve Y değerleriyle yazılan (2D Kontur ile aynı satırlar) veya MCP `edit_operation` üzerinden ayarlanan bir **Start point** ve bir **Exit point** alır. Başlangıç noktasına en yakın döngü, noktanın döngüyle buluştuğu yerden başlanarak ilk olarak izlenir; çıkış noktasına en yakın döngü en son izlenir ve çıkış noktasının döngüyle buluştuğu yerde durur. Seçim yalnızca kapalı döngülerin başlangıç noktalarını ve döngülerin sırasını değiştirir, dolayısıyla kesim, seçim yapılmadığındaki ile aynıdır. Bir seçim şu durumlarda reddedilir ve mesajda adı belirtilir: erişim dışında olduğunda (bir döngüden 1.5 alet çapından daha uzakta), iki yere aynı uzaklıkta olduğunda, tek bir kapalı döngü hem başlangıcı hem de çıkışı barındıramadığında ve eğik bir Trace veya eskizden seçim yapılmış bir Trace üzerinde.

## Engrave

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![İşaretleme merkez çizgisini izleyen bir gravür takım yolunun üstten görünüşü.](../../../operation-paths.svg#Engrave)

**Kullanım:** Trace ile aynı merkez çizgisi takibi; V uçlu bir aletle metin ve işaret kazımak için bu adı taşır. İş işaretleme ise Engrave, işlevsel bir kanal ise Trace seçin; takım yolu aynıdır.

**Seçimler ve ayarlar:** Trace ile aynıdır.

**Geometry > Boundary > Boundaries** üzerindeki **Do not touch** Engrave için de geçerlidir. Korunacak model yüzeylerini veya kenar zincirlerini seçin ve **Clearance** değerini Trace işlemindeki gibi ayarlayın. Takım yolu bunların çevresinde boşluklar bırakır ve girişler, kaldırmalar ve hızlı hareket bağlantıları dahil, kesici ağızları, sapı ve tutucuyu onlardan uzak tutar. Güvenli yeri olmayan bir kesim reddedilir. Seçimleri onaylamak için **Apply** seçeneğini seçin.

Engrave, Trace işlemindeki **Start point** ve **Exit point** seçeneklerini, aynı 1.5 alet çapı erişimiyle ve aynı retlerle alır: başlangıç noktasına en yakın döngü, noktanın döngüyle buluştuğu yerden başlanarak ilk kesilir ve çıkış noktasına en yakın döngü en son kesilir. Bir seçim şu durumların her birinde göz ardı edilmez, reddedilir ve mesajda adı belirtilir: **Do not touch** öğeleriyle birlikte kullanıldığında, eskiz çizgisi Engrave işleminde yapıldığında veya eğik (3+2) Engrave işleminde yapıldığında. Seçim yapılmazsa takım yolu değişmez.

<a id="typed-text"></a>

### Yazılan metin

Bir parça numarası veya etiket kazımak için metni Engrave sayfasında yazın. **Source** listesinde **New text…** seçeneğini seçin. Source satırının altında bir form açılır: metin, büyük harf yüksekliği, harf aralığı, ham parça X ve Y değerleri ve açı. **Pick on stock**, ham parçanın üstündeki bir noktadan X ve Y değerlerini doldurur. **Engrave this text**, metni ham parçanın üstüne bir profil olarak yerleştirir ve tek bir geri alma adımında bu operasyonun Source değeri yapar.

Form, Stock sayfasının reddettiği girdilerin aynısını reddeder ve her birini adıyla belirtir: boş bir metin, glifi olmayan bir karakter (küçük harfler de dahil), sınırların dışında bir yükseklik veya aralık ya da ham parça olmaması. Reddedilen metin, düzeltmeniz için formda kalır.

Source olarak yazılan bir metin varken **Update text**, o profili tek bir geri alma adımında değiştirir. Yeni bir konum, profilin taşınmasıdır; yeni bir metin, yükseklik veya aralık ise profili aynı adla yeniden oluşturur. Profil, normal bir ham parça profilidir: **Stock → Profiles** altında listelenir ve başka bir operasyon da onu kullanabilir. Bir güncelleme, profili onu kullanan her operasyon için değiştirir ve bu operasyonların yeniden üretilmesi gerekir. **Close text** formu kapatır; **Edit text** yeniden açar. Form, bu oturumda oluşturulan bir metnin değerlerini bilir; bir proje yeniden açıldıktan sonra yeni bir metin oluşturmak için **New text…** seçeneğini seçin.

## V-Carve

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Seçilen bir ana hattın merkez çizgisini izleyen V uçlu alet ucunun üstten görünüşü.](../../../operation-paths.svg#VCarve)

**Kullanım:** harfleri, logoları ve diğer kapalı şekilleri V uçlu bir aletin konisiyle oymak. Uç, seçilen her ana hattın merkez çizgisini izler ve şeklin o yerdeki genişliğinin gerektirdiği kadar derine iner; böylece koni iki cidara birlikte temas eder. Şeklin yalnızca bir çizgisi değil de genişliği olduğunda, Engrave yerine bunu seçin.

Merkez çizgisi, **medial eksen**dir: ana hattın içine sığan ve cidarlarına temas eden dairelerin merkezleri. Bu dairelerin yerel yarıçapı ve V uçlu aletin toplam uç açısı, Top Z altındaki uç derinliğini belirler. Örneğin, düz ve 2 mm genişliğinde bir çizgide 90 derecelik bir V uçlu alet yaklaşık 1 mm derinlik gerektirir (takım yolu cidarda küçük bir ek ölçü bırakır); daha dar bir çizgide uç yüzeye doğru yükselir. **Heights** üzerindeki **Bottom Z** bu derinliği sınırlar. Bottom Z, Top Z değerinin yalnızca 0.5 mm altındaysa, **Passes** üzerindeki **Flat clearing** etkinleştirilmedikçe bu çizgide temizlenmemiş bir taban kalır. Kapalı ana hatlar ve bir V uçlu alet seçin; aşağıdaki alet ve eksik yükseklik retleri neyin düzeltilmesi gerektiğini belirtir.

**Alet:** bir pah frezesi (V uçlu alet). Uç açısı koniyi belirler ve kesici ağız boyu en derin kesimi karşılamalıdır.

**Seçimler:** kapalı ana hatlar. V uçlu alet, kesimi bunların içinde yapar.

Kaynak olarak tüm model kullanıldığında V uçlu alet, modelin Top Z seviyesindeki ana hattının içinde kesim yapar. Bunun için yalnızca harflerden oluşan bir model kullanın; harflerdeki her delik (O harfinde olduğu gibi) modelin altına kadar açık olmalıdır. Harfleri içine kazınmış olan veya ana hattın yanında daha alçak bir düz yüzü bulunan bir parça reddedilir: oyma işlemi parçanın bitmiş üst yüzünü keserdi. Bunun yerine kazımanın kenarlarını seçin.

Kaynak olarak ham parça kullanıldığında V uçlu alet, ham parçanın ana hattının içinde kesim yapar. Böyle bir parça içeren bir ham parça da, oyma parçaya ulaşacak kadar derine indiğinde reddedilir. Bottom üzerinde eğimli veya yuvarlak bir yüzü olan bir parça için de aynısı geçerlidir. İleti parçanın adını belirtir. Yalnızca parçanın üzerindeki ham parçayı oymak için Bottom değerini parçanın üzerine ayarlayın.

Ham parça üzerinde, örneğin üst yüzünde yapılan bir seçim, seçilen alan böyle bir parçanın üst yüzünü kapladığında aynı kurala uyar; bu, ham parçanın yanında seçilen bir parça için de geçerlidir. Kazımanın kenarları ve kabartma harflerin çevresindeki zemin oyulur. Bottom değerini kazımanın tabanına veya zemine ayarlayın: daha derin bir Bottom reddedilir. V uçlu alet, kazımanın cidarlarını da takip edebilmelidir. Bir cidar V uçlu aletin yan yüzeyinden daha yatık olduğunda veya seçilen girintide dik bir yüz bulunduğunda V-Carve reddedilir ve ileti kesim derinliğini verir. Daha geniş açılı bir V uçlu alet, daha yatık bir cidarı takip edebilir. Parçanın kazımanın içine doğru uzanan bir köşesinde iki cidar birleşiyorsa, bu cidarlar yan yüzeyden daha dik olmalıdır. Top değerini, seçilen ana hattın yanındaki parçanın yüksekliğine ayarlayın: parça orada Top seviyesinden yüksekse V uçlu aletin yan yüzeyi onu keser ve V-Carve reddedilir.

Modelin veya ham parça içindeki bir parçanın ağı, hangi tarafının dışarısı olduğunu göstermelidir. Üçgen yüzeyleri her iki yönde sarılmış olan veya açık kabuklu bir gövde, içindeki bir kazıma gözden kaçabileceği için reddedilir. Ağdaki 0.005 mm'den geniş bir boşluk açık kabuk oluşturur. Bottom üzerinde kapalı bir iç boşluğu olan bir model de reddedilir. Ağı onarın veya modeli yeniden dışa aktarın ya da kazımanın kenarlarını seçin. Ham parça üzerinde, böyle bir parçanın üst yüzünü kaplayan bir seçim için de aynısı geçerlidir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Top Z | model üstü (başlangıç derinliği) |
| Yükseklikler | Alt Z | Top Z altında 2 (ucun en büyük derinliği) |
| Yükseklikler | Talaş derinliği | 5 |
| Paso sayısı | Flat clearing | kapalı |
| Paso sayısı | Floor stepover | 0.25 (yalnızca flat clearing açıkken gösterilir) |

Şeklin en büyük derinlikteki koniden daha geniş olduğu yerlerde uç Bottom Z değerinde durur. Bu durumda Flat clearing, o tabanı taban yanal adımıyla keserek düzlem haline getirir; kapalı olduğunda, geniş yerlerde koninin ulaşamadığı malzeme kalır.

**En geniş taban yanal adımı.** Düz taban boşaltma, tam derinlikte bir nervür bırakabilecek taban yanal adımını reddeder. Sınır, koninin en büyük derinlikte yaptığı kesim genişliğinin yarısıdır: 2 mm derinlikteki 90 derecelik bir V uçlu alet en fazla 1.990 mm alır. Sivri uç her yanal adımda küçük sırtlar bırakır; bu sırtlar yüksek olduğunda bir not bunları belirtir.

**Sık görülen ret mesajları:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve, kesimi V uçlu bir aletin konisiyle yapar; bir pah frezesi gerektirir); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (koninin kesici ağız boyu bu V-Carve işleminin en büyük derinliğine yetmiyor); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (taban yanal adımı, aletin erişemediği şeritler bırakıyor); "V-Carve needs Top of Part Z: set the height" (V-Carve için parça üstü Z gerekir: yüksekliği ayarlayın); "this model has a flat floor ... mm under Top beside that outline" (bu modelde o ana hattın yanında, Top altında düz bir taban var); "this model closes a hole of that outline under Top" (bu model, o ana hattın bir deliğini Top altında kapatıyor); "the model has a body with facets that are wound both ways" (modelde üçgen yüzeyleri her iki yönde sarılmış bir gövde var), "with an open shell" (açık kabuklu), "with an edge that more than two facets share" (ikiden fazla üçgen yüzeyin paylaştığı bir kenarı olan), "with no volume" (hacmi olmayan) veya "that is wound inside-out" (içi dışına dönük sarılmış) (Bottom of Part Z üzerindeki kapalı bir iç boşluk da: Bottom değerini onun üzerine ayarlayın); "the picked recess has a steep finished face that the V-bit cannot follow" (seçilen girintide V uçlu aletin takip edemeyeceği dik bir bitmiş yüz var); "this part stands over Top of Part Z beside the picked area" (bu parça, seçilen alanın yanında Top of Part Z seviyesinin üzerine çıkıyor).

<a id="2d-chamfer"></a>

## 2D Pah

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Pah yüzeyi boyunca yatan pah aleti konisinin kesit görünüşü.](../../../operation-paths.svg#Chamfer2D)

**Kullanım:** bir üst kenarı pah frezesiyle tek pasoda kırmak: aletin konisi pah yüzeyine yaslanır. 2D kenarlarda belirtilen genişlikte bir pah için çapak alma (Deburr) yerine bunu seçin.

**Seçimler:** üst kenarına pah kırılacak kenarlar veya yüzeyler. Konisi açıya uyan konik (pah) bir alet gerekir.

Uç ofseti sıfır olan, kapalı döngüler üzerindeki dik bir 2D Pah operasyonu, operasyon sayfasında ve MCP üzerinden bir **Start point** ve bir **Exit point** alır. Her döngü yine kendi yönünde tam bir tur olarak kesilir; döngüye seçilen birleşme noktasından girilir ve oradan çıkılır. İki seçim farklı döngülere denk geldiğinde, başlangıç döngüsü ilk, çıkış döngüsü son kesilir. Tek bir döngüde iki ayrı birleşme noktası, açık veya karışık yollar, eskiz girdisi, eğik bir alet ve uç ofseti reddedilir ve mesajda adı belirtilir.

Ham parçası olan dik bir kurulumda, yerleştirilmiş bir DXF profili veya seçilen kapalı eskiz zincirleri, parça modeli olmadan operasyonu yönlendirebilir. **Auto**, her profil içindeki iç içeliği okur: dış döngüler çıkıntı kenarları, delikler ise delik kenarlarıdır. **Inside** ve **Outside**, belirtilen malzeme tarafını kullanır. Seçilen her zincir kapalı olmalı ve 0.000001 mm ızgarada boş olmayan bir bölgeyi korumalıdır. Açık veya ızgarada çöken bir zincir, başka bir zincirin yanında sessizce kaybolmaz; seçimin tamamı reddedilir ve mesajda zincirin adı belirtilir.

Bir eskiz, korunacak bir parçada kesim yapma izni vermez. Mevcut koni, erişim, uç ofseti, güvenlik mesafesi ve post kontrolleri geçerlidir. Dairesel eskiz zincirleri toleransla sınırlı XY yay uydurma kullanır ve G2/G3 olarak post edilebilir; düz kenarlar doğrusal kalır. Herhangi bir takım yolu üretilmeden önce, seçilen her çift tüm uç ofsetlerinde ve malzeme taraflarında kontrol edilir. Çakışan zincirler, çelişen örneklenmiş sınır çizgileri ve bir kenarı paylaşan iç içe zincirler reddedilir ve mesajda her ikisinin adı belirtilir. Başka bir taraf seçmek bu kontrolü atlatmaz.

Kontrol, orijinal eğriler arasındaki tam ilişkileri değil, örneklenmiş ve ızgaraya yuvarlanmış ana hatları kullanır. Bir yerde başka bir bölgenin kesin olarak dışında kalan, başka bir yerde ise onun içine çift izin payından daha fazla giren bağlantılı bir sınır çizgisi, Boolean temizliği kırpılmış ince alanını kaybetse bile reddedilir. Mevcut kesişim derinliği ve içe nüfuz kontrolleri de geçerlidir. Geçersiz veya taşan denetimli ızgara aritmetiği reddedilir ve mesajda adı belirtilir.

Çift izin payı, her iki zincirin gerçek kiriş hatalarını, yerleştirme aritmetiği paylarını ve ızgara etkileri için 0.000016 mm değerini toplar. İstenen kiriş hatası 0.0001 ile 0.0005 mm arasındadır, ancak 1,024 (bin yirmi dört) adımlık üst sınır, büyük bir yayın gerçek hatasını daha büyük yapabilir. 0.01 toleransında, eşit R4 dairelerinin izin payı yaklaşık 0.001012884 mm; eşit R200 dairelerininki yaklaşık 0.001898476 mm olur. İzin payının altındaki bazı kesişmeler yine kabul edilir; her örtüşme bulunmaz.

Temas ve tam iç içelik bazı durumlarda kabul edilir, ancak her durumda kabul edileceği garanti değildir. Özellikle:

- 0.0001 mm örtüşen R4 dairelerinin örnekleri ayrı olabilir ve post edilebilir.
- Başka bir şeklin içine çizilmiş, ona temas eden veya arada çok küçük bir boşluk bulunan bir şekil, desteklenen herhangi bir eğri türünün düz doğru parçalarına örneklenmesi ana hatların ızgara yuvarlamasından önce kesişmesine yol açtığında reddedilebilir. 0.01 mm toleransında, `(0,0)` konumundaki R4 ile `(1.19994,1.59992)` konumundaki R2 arasında çizimde 0.0001 mm boşluk vardır, ancak örneklenmiş ana hatları kesişir ve reddedilir. Vaat edilen bir en büyük boşluk veya daha büyük her boşluğun çalışacağına dair bir garanti yoktur; 1,024 (bin yirmi dört) adımlık üst sınırdaki büyük eğrilerde örnekleme hataları daha büyük olabilir.
- Düz kenarlar arasındaki çok küçük gerçek temaslar, ızgarada çakışan sınır çizgilerine yuvarlanabilir ve reddedilebilir.
- **Çizildiği haliyle** düz kenarlı bir şekil, başka bir şekle içeriden değebilir veya ızgaradan küçük pozitif bir boşluğa sahip olabilir ve ardından yuvarlamayla kısmen dışarıda kalabilir. Aynı bağlantılı ana hat içeride izin payından daha uzağa erişirse reddedilir. Çizimdeki küçük bir boşluk kaybolabilir; kaybolan en büyük boşluk için kesin bir değer veya her temas ya da iç içe şekil için bir garanti verilmez. Bu, eğri örneklemesinden ayrı olarak ızgaraya yuvarlamayla ilgilidir. Yalnızca dışarıdan olan temaslar ve yuvarlamadan sonra içeride kalan örneklenmiş bir şekil, bu yuvarlama sınırı nedeniyle yeni olarak reddedilmez.

Düz cidarlı, içeride kalan eğik kenarlı, ayrık ve iç içe ızgara kontrol örnekleri üretilebilir ve post edilebilir. Yay/eğik cidar kontrol örnekleri de varsayılan ve 0.00001 mm birleştirme toleransında post edilir. Eksene içeriden temas eden bir daire kontrol örneği üretilir, ancak mevcut "cross in XY at shared depth" (ortak derinlikte XY'de kesişme) bulgusu onun post edilmesini engeller. Izgara dışındaki içeride bir eğik kenar ve örneklenmeyen bir yöndeki içten daire teması reddedilir. Bunlar belirli kontrol örnekleridir; aynı genel tanıma uyan her çizim için bir söz verilmez. Ad belirten ret mesajını ve üretilen hareketi inceleyin; yalnızca üretimin yapılması post etme iznini garanti etmez.

Sıfırdan farklı bir uç ofsetinde, komşu seçili bir takım izi ile çakışan ofsetli bir takım izi de zincir adı belirtilerek reddedilir; mevcut güvenlik mesafesi denetimi, örnekleme izin payı nedeniyle gevşetilmez. Mevcut ofset bandı testinin de bir ızgara sınırı vardır: ızgaradan küçük bir bant çakışması veya boşluğu yuvarlamada kaybolabilir. X=0 ve X=2 konumundaki cidarlar ve 1.0000002 mm en küçük koni yarıçapı için, 0.0000004 mm'lik ideal bir bant çakışması bu ızgaranın altındadır. Yeni seçim denetimi bu mevcut sınırı değiştirmez. **Boundary** ayarlarını varsayılan değerlerinde bırakın: pahın konisi seçilen cidarın üzerine oturur, bu nedenle takım izi ofsetlenemez veya kırpılamaz. Bu mevcut ret, model ve eskiz kaynakları için aynı şekilde geçerlidir; bunun yerine başka zincirler seçin.

MCP üzerinden profili `add_operation` kaynağı olarak belirtin veya zincir ya da katman kimliklerini seçmek için `list_features` ve `set_operation_geometry` kullanın. Taraf ve yön, operasyon parametreleri olarak kalır. Post etmeden önce üretin ve doğrulayın. Kaydedip yeniden açmak, seçili zincirleri ve takım yolunu korur. Yalnızca eskiz pah operasyonuna (sketch Chamfer) özgü yeni damga bileşeni, önceki PR derlemeleriyle kaydedilen takım yollarını güncelliğini yitirmiş duruma getirir; böylece girdilerin değişmemiş olması, çakışan eski bir takım yolunun post edilmesi için tek başına yeterli olmaz. Takım yolunu yeni seçim denetimleri altında yeniden üretin. Eskiz pah operasyonu, kullanılan her çizimin tam temel geometrisinin parmak izini de bir kez alır. Bir çizim aynı ad altında değiştirildiğinde, zincir kimliklerinin değişmemiş olması artık eski takım yolunun güncel sayılması için yeterli değildir. Aynı çizimin başka herhangi bir kısmını düzenlemek de operasyonu güncelliğini yitirmiş duruma getirebilir; yeniden üretin. Seçim için kullanılan zincir kimlikleri sabit kalır. Model pah, çapak alma ve diğer operasyon damgaları değişmemiştir.

Bir katı modelin kenar döngüsünün yalnızca bir kısmına pah kırmak için bir veya daha fazla açık zincir seçin. Birbirine bağlı seçimler tek bir geçiş oluşturur. Ayrı zincirler ayrı geçişler alır. Kesici her geçişe malzemenin olmadığı boş taraftan girer ve oradan çıkar. Her geçiş, pah derinliğinde bir model cidarı gerektirir. **Top of Part Z** seçilen kenarın üzerinde olduğunda ve altında pah derinliğinde cidar bulunamadığında, geçiş bunun yerine seçilen kenarın hemen altındaki cidarı okur ve koni kenarın kendi yüksekliğinden çalışır. İki yerde de cidarı olmayan bir geçiş reddedilir: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (seçilen açık pah kenarının programlanan pah derinliğinde model cidarı yok). Açık zincirler için alanı biçimlendiren **Boundary** sınırlama ayarlarını kapalı bırakın.

Geometry sekmesindeki **Do not touch**, model yüzeylerini veya kenar zincirlerini bir 2D Chamfer pah operasyonundan korur. **Pick protected** seçeneğini seçin, öğeleri seçin ve **Apply** düğmesine basın. **Clearance** ek güvenlik mesafesi ekler. Diğer sınırlama (Boundary) ayarları yine uygulanmaz. Koninin izlediği yol seçilen kenardır; bu nedenle bir öğenin çevresinden dolaşmak için kaydırılmaz veya kırpılmaz. Her kesim, dalma ve bağlantı aletin tamamına karşı denetlenir: koni, onun üzerindeki talaş kanalları, sap ve takım tutucu. Koni, çevresindeki silindir olarak değil, koni olarak değerlendirilir. Dik bir bağlamada hızlı hareket bağlantıları korunan öğenin üzerinden yükselir. Yine de güvenlik mesafesinden daha fazla yaklaşan bir takım izi adı belirtilerek reddedilir (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) ve hiçbir şey post edilmez. Yalnızca uzakta kalan kenarlara pah kırmak için açık zincirler seçin. Pah kırılan kenarın kendi yüzeyi korunamaz: koni onu keser ve ret mesajı bu yüzeyin adını belirtir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Pah genişliği | 0.8 |
| Geometri | Pah açısı | 45° |
| Geometri | Taraf | Auto |
| Geometri | Tolerans | 0.01 |

Taban ayarlanmaz: genişlik ve açıdan belirlenir. Passes sekmesi yoktur.

**Yaygın ret mesajları:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (Chamfer yüzeyini bir koni üzerinde yürütür; bir pah frezesi gerekir); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (pah açısı uygun koni açısını gerektirir; aletin açısı farklıdır); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (koninin talaş kanalı boyu, bu yüzeyin bulunduğu derinliğe yetmiyor).

Model kaynaklı kapalı bir pasoda 2D Chamfer pah operasyonu, eğri uydurmanın tolerans içinde kaldığı yerlerde yayları dairesel interpolasyonla (G2/G3) yazar.

## Dairesel

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Dairesel bir cebi boşaltan eş merkezli pasoların üstten görünümü.](../../../operation-paths.svg#Circular)

**Kullanım:** merkezi ve yarıçapı verilen, halkalar halinde kesim yapılan, düz veya kubbeli tabanlı (**Vault - dome floor**) yuvarlak bir cep. Daire bir model yüzeyi değil, bir ölçü olduğunda Pocket yerine bunu seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Merkez X / Merkez Y | 0 / 0 |
| Geometri | Yarıçap | 25 |
| Geometri | Tonoz - kubbe taban | kapalı |
| Paso sayısı | Yanal adım / Finiş payı | 3 / 0 |
| Yükseklikler | Talaş derinliği | 5 |
| Giriş hareketi / Çıkış hareketi | Giriş | Dalma, helis yarıçapı 1 |

Düz tabanlı bir Circular, bir seviyenin tüm halkalarını derinlikte tek bir turda keser; her seviye için, **Pass starts at** sırasının ilk halkasında tek bir giriş yapılır. Bir halkadan sonrakine bağlantı, kesim düzleminde radyal bir ilerleme hareketidir ve yolunun boş olduğu halka kuralıyla kanıtlanır; bu nedenle alet her halkada yukarı çıkıp yeniden giriş yapmaz. Boş olduğu kanıtlanamayan bir bağlantı ise yukarı kalkar ve takım yolundaki bir not nedenini belirtir. Halka yarıçapları ve her halkanın yayları değişmez.

Düz bir Circular (dairesel) operasyonu, bir başlangıç noktası ve bir çıkış noktası kabul eder (Geometry sekmesi veya görünüm penceresinde bir tıklama). Her nokta, dairenin ortasından çıkan bir ışın olarak okunur; yalnızca X ve Y değerleri dikkate alınır. **Pass starts at** sırasındaki ilk halka başlangıç ışınında, sonraki her halka ise karşı ışında başlar. Son seviyede son halka tam bir tur kesim yapar, ardından kesim yönünde çıkış ışınına kadar devam eder. Ortadaki veya dairenin dışındaki bir nokta ile tonoz (vault) biçimli veya eğik bir Circular operasyonundaki nokta, adı belirtilerek reddedilir. Hiçbir nokta ayarlanmadığında yol değişmez.

**Perpendicular** çıkış hareketi (lead-out) ile her seviyenin son halkası, alet kalkmadan önce cidardan kesme ilerleme hızıyla, doğrudan dairenin ortasına doğru ayrılır. Çıkış hareketi için çok küçük bir halkada yana doğru ayrılacak yer yoktur: orada alet kendi kesiminden ilerleme hızıyla dik yukarı çıkar ve takım yolu bunu belirtir. Çıkış hareketi ayarlanmamışsa takım yolu değişmez.

Yukarı kaldırılan bir bağlantı, seçtiğiniz Ramp veya Helix ile geri iner. Bunun mümkün olmadığı yerde alet bunun yerine dalma yapar. Bu dalma, daha önceki hiçbir kesimin boşaltmadığı bir sütuna giriyorsa takım yolu `EntryStandIn` ile uyarır (bu tür her dalmayı sayar) ve notta "plunged into material at the plunge feed" (dalma ilerleme hızıyla malzemeye dalındı) yazar. Uyarı yalnızca bilgilendirme amaçlıdır: post engellenmez. Merkezden kesmeyen bir alet bu dalmayı asla yapmaz; onun yukarı kaldırılan bağlantıları helisle geri iner. Mikron ızgarasından bir mikronun kesri kadar sapan bir merkez, halkalarını diğerleri gibi düzlemde bağlar.

**Vault** tabanı halka halka sırasını korur: her halkanın kendi derinlik kademeleri vardır ve Circular, **Heights** üzerinde ayarlanan **Clearance** güvenlik mesafesi düzlemine dikey olarak çıkar, orada karşıya geçer ve sonraki halkaya girer. Örneğin Top Z 0 ve Clearance Z 10 mm iken, tonoz halkaları arasındaki geçiş, halkalar Z 0 altında kesim yapsa bile Z 10 yüksekliğinde yapılır. "clearance plane below the first cut level" (güvenlik mesafesi düzlemi ilk kesim seviyesinin altında) durumu reddedilir; üretmeden önce Clearance değerini yükseltin.

**Yaygın ret mesajları:** "circle radius must be positive" (daire yarıçapı pozitif olmalıdır); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (yanal adım kesici yarıçapını aşmamalıdır; son halka kesilmemiş bir göbek bırakabilir).

## Diş açma

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Bir iç dişin çevresinde aletin helisel hareketinin görünümü.](../../../operation-paths.svg#Thread)

**Kullanım:** helisel bir diş açma frezesiyle iç diş frezeleme. Büyük dişlerde, sert malzemelerde veya rijit kılavuz çekme mili olmayan bir tezgahta, kılavuz çekme döngüsü yerine bunu seçin. Adım aletten gelir.

**Seçimler:** **Detect holes** ile bulunan delikler. Alet: bir diş açma frezesi (adım bilgisini taşıyan bir kılavuz aleti).

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Alt Z | her deliğin kendi tabanı (geçersiz kılma isteğe bağlı) |
| Paso sayısı | Paso başına radyal kesme derinliği | 0.1 |
| İlerleme hızları | Aynı yönlü frezeleme | açık (sağ diş) |

**Düz havşanın altındaki bir diş**, havşanın tabanından aşağıya doğru, onun altındaki daha dar delikte kesilir. Üç durum, deliğin X Y değerleri belirtilerek reddedilir: dişin tabanına kadar kesintisiz inmeyen bir delik ("thread milling cuts only a bore it can see" (diş frezeleme yalnızca görebildiği bir deliği keser)); basamağın içine uzanan bir diş, yani dar deliğin derinliğinin dişin tabanı üzerinde bir adımdan az olduğu durum; ve dişin büyük çapının içinde kalan, frezenin dişlerinin keseceği bir basamak.

**Boydan boya bir delikte** vida, deliğin çıkışına kadar açılır. Freze, çıkışı **Break-through** (Heights sekmesi) kadar geçer. Varsayılan değer bir adımdır; 4'ten fazla ağızlı bir vidada ise vida ilerlemesinin (lead) dörtte biridir, çünkü giriş yayı, vida başlamadan önce vida ilerlemesinin dörtte biri kadar yükselir. Bu yükselmeden daha kısa bir çıkış payı (break-through) belirtirseniz operasyonda, deliğin çıkışındaki ne kadarlık bölümde vida bulunmadığını söyleyen bir not görünür. Frezenin parçanın altında o kadar boş alana ihtiyacı vardır.

**Yaygın ret mesajları:** "thread milling needs at least one hole" (diş frezeleme için en az bir delik gerekir); "a thread mill needs a positive pitch to time its helix against" (diş açma frezesinin helisini zamanlamak için pozitif bir adım gerekir); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (paso başına radyal kesme derinliği, sıfır ile bu adıma karşılık gelen diş derinliği arasında olmalıdır); "the thread at (...) reaches into the step ..." (diş basamağın içine uzanıyor); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (dişin üzerindeki basamak dişin büyük çapının içinde kalıyor).

## Delme

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Eksenel bir delme strokunun ve geri çekme hareketinin yandan görünümü.](../../../operation-paths.svg#Drill)

**Kullanım:** hazır döngülerle delme, punta deliği delme, kılavuz çekme ve döngüyle delik büyütme. **Detect holes** delik listesini modelden doldurur; yeni bir Drill boş başlar ve delikleri olana kadar üretmeyi reddeder.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | R düzlemi (ilerleme burada başlar) (MCP'de `top_z`) | model üstü + 2 mm |
| Yükseklikler | Alt Z | her deliğin kendi tabanı; bir taban ayarlamak için **Override the hole floors** |
| Paso sayısı | Döngü | Auto: kararı alet verir (kılavuz diş açar, delik kateri delik büyütür, matkap ise malzeme içindeki derinliğin kendi çapına oranına göre seçim yapar); veya Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) |
| Paso sayısı | Gaga derinliği (her gagalamada inilen derinlik) | Auto (döngüye göre) |
| Paso sayısı | Dipte bekleme süresi | 0 s |

Aletler: matkap, kılavuz veya delik kateri.

MCP'de (`add_operation`, `edit_operation` ve `list_operation_types`) `top_z`, delme döngülerinin R düzlemidir: delik ağzı değil, hızlı hareketin durup ilerleme hareketinin başladığı yüksekliktir. Yeni bir Drill, alet yüzeyden açıkta yaklaşsın ve kılavuz hızlanma mesafesi bulsun diye `top_z` değerini varsayılan olarak model üstünün 2 mm yukarısına ayarlar. R düzlemini bir deliğin üstüne ayarlarsanız CamCraft operasyonu yine oluşturur ve post eder, ayrıca yaklaşma boşluğu veya kılavuz hızlanma mesafesi olmadığı konusunda uyarmak için bir not (`R plane on hole top:`) ekler.

Auto, her deliğin derinliğini R düzleminden değil, delik ağzından ölçer. R düzlemi ile delik arasındaki boşluk sayılmaz. Matkap, bir çap malzeme derinliğine kadar Drill döngüsünü (`G81`), dört çapa kadar talaş kırmalı gagalamalı delik delmeyi (`G73`), bunun ötesinde ise tam geri çekmeli gagalamalı delik delmeyi (`G83`) kullanır. Herhangi bir delikte, örneğin talaşı sıkıştıran sakız gibi yapışkan bir malzemede, `G83` elde etmek için **Deep peck (full retract)** seçin.

Derin bir delikte veya lifli talaş veren bir malzemede talaşını kırması gereken kılavuz için **Tap (rigid, chip break)** (MCP'de `chip_break_tap`) seçin. Kılavuz bir **Peck depth** kadar kesim yapar, dişten geri çıkar ve kesime devam eder. Bu, yalnızca kılavuz geri çıkarken mil ile ilerlemeyi senkron tutan bir kumandada güvenlidir. Bu nedenle hiçbir zaman otomatik olarak seçilmez ve girilmiş bir gaga derinliği (her gagalamada inilen derinlik) gerektirir: Auto, adı belirtilerek reddedilir. Bunu yalnızca Fanuc post işlemcisi, `M29 S` sonrasında `G84` üzerinde `Q` olarak ve yalnızca **Rigid tap M29 before G84** seçeneği açıkken yazar. Diğer her post işlemci operasyonu adını belirterek reddeder ve dosya yazmaz. Her geri çıkışın ne kadar gideceğine kumanda karar verir (kısa bir mesafe veya R düzlemi; Fanuc parametre 5200 bit 5). Takım yolu ve simülasyon her geri çıkışı R düzlemine kadar gösterir; bu, ikisinden uzun olanıdır.

Delme işlemi, sonlu olmayan bir sıçrama yüksekliğini, dibi, gaga derinliğini veya çözümlenen dibi, gagalamaları planlamadan önce adını belirterek reddeder. Cross Drill ayrıca ilerlemeye giren her hızlı hareketi ham parça yarıçapına göre denetler ve mil eksenini aşıp karşı tarafa geçen veya matkap kenarını ham parça yarıçapının içine sokan bir hızlı hareketi reddeder.

Çapraz delikler tahrikli alet işidir: torna veya taretli bir frezeli torna (mill-turn) gerektirir. Freze, plazma, su jeti, lazer, tel erozyon veya dalma erozyon tezgâhında **Generate**, Cross Drill operasyonunu adını belirterek reddeder ("cross holes are live-tooling work - the mounted machine is a ... with no turret") (çapraz delikler tahrikli alet işidir - takılı tezgâh taretsiz bir ... tezgâhıdır). Frezede **Detect holes** radyal bir deliği atlar ve deliğin nerede olduğunu ve ne yapılacağını söyler: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (radyal delik atlandı: tezgâh taretsiz bir freze - deliği, ona karşıdan bakan bir bağlamada delin).

Cross drill, ağ hatası pozitif bir doğrulama toleransı bıraktığında düşük doğruluklu bir model kullanabilir. CamCraft bu hatayı hesaba katmak için gereken açıklık mesafesini, girişi, erişimi ve takım tutucu güvenlik mesafesini artırır. Ayrıca parça ve radyal hızlı hareket denetimlerini sıkılaştırır. Hata toleransın tamamını tüketiyorsa modeli daha yüksek bir adım bütçesiyle yeniden içe aktarın.

**Bore** döngüsü (genişletilmiş delik büyütme: ilerleme hızıyla girer, sonra hızlı hareketle çıkar), geri çekme öncesinde milin durmasını gerektirir. Heidenhain, TinyG ve Carvera bunu yapamaz; bu yüzden bekleme süresi olsun veya olmasın döngüyü reddeder: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (delik büyütme, hızlı geri çekme öncesinde milin durmasını gerektirir - genişletilmiş delik büyütme bu post işlemci tarafından desteklenmiyor; reddedildi, post edilmedi). Normal delme bu post işlemcilerde kullanılabilir durumda kalır. Başka bir post işlemci veya başka bir döngü seçin.

Delik algılama, ayrı plakalardaki eş eksenli delikleri birbirinden ayrı tutar. Kapalı bir iç boşluğun iki tarafında aynı hizada duran iki delik (her iki yanındaki cidarlardan daha geniş bir cidar; bu yüzden düz bir alet oraya iki uçtan da erişemez) iki ayrı deliktir, her biri boşlukta kör biter; boşluğu aşan tek bir kademeli boydan boya delik değildir.

Drill, Bore ve Thread'de her başlangıç noktası ve çıkış noktası grubunda bir **Pick** düğmesi bulunur: bir deliğe tıklamak o deliğin merkezini yazar. Delik olmayan bir yere tıklamak hiçbir şey yazmaz ve durum satırı bunu bildirir. Diş açan bir Drill (**Tap (rigid)**, **Tap (floating holder)** veya kılavuzla Auto), hiçbir şeyin delmediği bir deliği reddeder. CamCraft, vidanın diş dibi dairesinin içindeki ham parçayı üstten kılavuzun en alt noktasına kadar okur; ham parçanın engel oluşturduğu yerlerde ise bağlamadaki önceki operasyonların bıraktığı ham parçayı okur. Hâlâ kapalı olan bir delik, konumu, engel oluşturan yükseklik ve delinecek diş dibi çapı ile birlikte adı belirtilerek reddedilir: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (kılavuzdan önce, en az diş dibi çapında ve kılavuzdan daha derin bir delme operasyonu ekleyin). Önceden hiçbir kesim yapılmamışsa veya önceki program okunamıyorsa delik açık sayılmaz. Ham parçası olmayan bir bağlama hiçbir zaman boş sayılmaz; bu yüzden oradaki deliği yalnızca önceki program açabilir. Drill'i kılavuzdan sonraya taşımak, kılavuzu güncel değil olarak işaretler.

Drill, Bore ve Thread, kör bir deliğin daha alttaki bir açıklığın üzerinde duran ince bir tabanı olduğunda ve alet deliğe sığdığında artık her harekette istenmeyen kesme (gouge) bildirmez. İnce taban artık alttaki açıklığı deliğin bir cidarı olarak göstermez. Deliğin içinde duran bir cidar (örneğin D-bore deliğin düz yüzü) veya beyan edilenden daha dar bir model deliği, post işlemini yine engeller.

**Sık görülen retler:** "no holes to drill" (delinecek delik yok); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (uç, delik ağzından sonra, istenen derinliğe varmadan çeliğe çarpıyor - derinliği ve boyutu modele uydurun); "tap leaves no thread core" (kılavuz diş göbeği bırakmıyor); delinmemiş bir deliğe kılavuz çekilmesi.

## Delik büyütme

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Bir deliğin içinde dairesel enterpolasyonun görünümü.](../../../operation-paths.svg#Bore)

**Kullanım amacı:** delikten küçük bir parmak freze ile deliği boşaltmak ve finiş pasosunu yapmak. **Rings** stratejisi geniş delikleri eşmerkezli halkalar halinde, seviye seviye kesim yaparak işler: her seviyede alet merkezde dalar, radyal süpürme hareketleri her halka bandını açar ve son halka cidarın finiş pasosunu yapar. **Helical** stratejisi, bir düz havşayı veya çapı alet çapının iki katına kadar olan bir deliği dalma olmadan kesim yaparak işler (aşağıya bakın). Doğru boyutta delik kateri yoksa bir Drill delik büyütme döngüsü yerine Bore'u seçin.

**Seçimler:** **Detect holes** ile bulunan delikler.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Talaş derinliği (Helical için helis adımı) | 5 |
| Yükseklikler | Alt Z | her deliğin kendi tabanı |
| Paso sayısı | Strateji | Rings (seviye seviye) |
| Paso sayısı | Yaylanma pasosu (yalnızca Helical) | kapalı |
| Paso sayısı | Pasonun başladığı yer (yalnızca Rings) | Auto |
| Paso sayısı | Finiş payı | 0 |
| Paso sayısı | Tolerans | 0.01 |

**Pass starts at**, her seviyedeki halkaların sırasını belirler. **Auto**, merkezden dışa doğru kesim yapar ve cidarda bitirir. Bir deliğin iç cidarı yoktur; bu nedenle **Inside** aynı sıradır. **Outside** önce cidar halkasında kesim yapar, sonra merkeze doğru ilerler. Her seviye yine merkezdeki dalma ile başlar.

**Sık görülen retler:** "boring needs at least one hole" (delik büyütme için en az bir delik gerekir); "clearance plane below a hole entry" (güvenlik mesafesi düzlemi bir delik girişinin altında).

Kör delikte halka aralığı, kesicinin tabandaki erişimini kullanır; böylece köşe radyüslü (bull-nose) bir freze tabanın iç kısmında sırt bırakmaz. Küçük delikler, taban bantları birleştiğinde tek halka olarak kalır. 4,096 (dört bin doksan altı) halkadan fazlasını gerektiren bir plan, oluşturmadan önce reddedilir; delik ve alet boyutlarını gözden geçirin.

Bore sayfasında bir **Entry** grubu bulunur: dalma (varsayılan), **Ramp** veya **Helix**. Yaklaşma rampası ve helis açıları her inişi sınırlar. Rampa veya helis girişinin çalıştığı en küçük delik, aletten 0.025 mm daha geniş olan deliktir. Arc girişi adı belirtilerek reddedilir.

Bore **Ramp** girişi, ilk radyal süpürme boyunca zikzak çizer. Ayarlanmamış bir giriş açısı 3 derece demektir. Ayrı bir bağlantı açısı onu dikleştirmez. Süpürme çok kısaysa takım yolu, bunun yerine dalma ilerlemesiyle bir dalma kullandığını belirtir; bir halkaya dönüş inişi de giriş notlarında belirtilir.

### Helical stratejisi

Passes sekmesinde **Strategy** ayarını **Helical** yapın. Her delik için alet, güvenlik mesafesi yüksekliğinde deliğin üzerine gelir ve malzemenin üzerindeki dalma yüksekliğine iner. Ardından kesicinin kenarı bitmiş cidar üzerinde olacak şekilde, oradan delik tabanına kadar kesintisiz tek bir helis keser. Tabanda, rampa basamağını gidermek için tam bir düz daire çizer. Sonra cidardan merkeze doğru ayrılır ve geri çekme yapar. **Spring pass**, ek derinlik olmadan ikinci bir taban dairesi ekler. Boydan boya bir delikte helis, delip çıkma payı kadar tabanın ötesine devam eder.

Heights sekmesinde talaş derinliğinin adı **Helix pitch** olarak geçer: helisin her turundaki iniş miktarıdır. Feeds sekmesindeki **Climb milling** yönü belirler (aynı yönlü frezeleme saat yönünün tersidir, G3). Helis, Lead-in sekmesinde bir rampa ilerlemesi ayarladıysanız onu, ayarlamadıysanız kesme ilerlemesini kullanır. Lead-in sekmesindeki **Engagement** sınırı açık olduğunda, helis ilerlemesi ve ilk taban dairesinin ilerlemesi bu sınıra göre ölçeklenir ve takım yolu notları bunu belirtir. Yaylanma pasosu kesme ilerlemesini korur. Helisin seviyeleri olmadığı için Lead-in sekmesinin seviye bağlantıları uygulanmaz.

Tek bir helis, tabanı ancak kesicinin iç kenarı merkeze ulaştığında tamamen temizler. Düz parmak frezede en büyük delik, alet çapının iki katıdır (artı finiş payının iki katı): Ø6 parmak freze Ø12'ye kadar delikleri keser (kesim sınırı). **Detect holes** daha geniş bir deliği atlar ve hangi delik olduğunu adıyla belirtir. O delik için Rings stratejisini veya daha büyük bir alet kullanın.

Merkezden kesmeyen bir kesicinin ekseninde kesmeyen bir çekirdek bölgesi vardır (çapının dörtte biri; dalma için geçerli kuralın aynısı). Helis, deliğin ekseninde ancak cidar dairesi eksenden en az bu kadar uzakta kaldığında kesim yapar; bu nedenle böyle bir kesici için en küçük delik, kesici çapı artı çapının yarısıdır (artı finiş payının iki katı): Ø6 parmak frezeyle Ø9. Merkezden kesen bir alette böyle bir sınır yoktur.

**Pass starts at** Helical stratejisine uygulanmaz, çünkü delik başına tek helis olduğundan halka sırası yoktur. Onu **Auto** olarak bırakın.

Örnek: Ø11 x 7 derinliğinde bir M6 düz havşa, Ø6 düz parmak freze ve 1 mm helis adımı. Alet helise malzemenin 2 mm üzerinde (varsayılan dalma yüksekliği) başlar ve tabana kadar dokuz tur atar. Ardından tabanda bir daire kesimi yapar.

**Helical ret mesajları:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (delik bu kesiciyle tek helis için fazla geniş; helis tabanda bir çekirdek bırakır); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (delikteki helis sınır açısından daha dik iniyor; talaş derinliğini, yani helis adımını, belirtilen değere veya daha azına ayarlayın) (değer aşağı yuvarlanır, bu nedenle gösterildiği gibi yazabilirsiniz). Sınır olan 15 derecelik eğimden daha dik bir helis dalmaya yakındır. Bu durum, aletten yalnızca biraz daha geniş bir delikte ortaya çıkar. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (delik, merkezden kesmeyen bu kesiciyle helis için fazla küçük); "Pass starts at ... is not available with the Helical strategy" (bu seçenek Helical stratejisinde kullanılamaz).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

+++
title = "3D frezeleme operasyonları"
description = "Her 3D frezeleme türü için bir bölüm: ne işe yaradığı, temel ayarları ve varsayılanları, neleri seçtiği ve en sık karşılaşacağınız ret mesajları."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki **Milling 3D** grubunda bulunan türlerin başvuru sayfasıdır: 3D Pocket (cep), 3D Finish ve Deburr (çapak alma). Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir ret mesajının genel olarak ne anlama geldiği için [Ret mesajını okuma](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm cinsindendir (inç belgesinde inç), ilerlemeler mm/min (in/min) cinsindendir. Aşağıdaki varsayılanlar, yeni oluşturulan bir operasyonun başlangıç değerleridir: ilerleme 1200, dalma ilerlemesi 300, aynı yönlü frezeleme açık, güvenlik mesafesi yüksekliği ham parça üstünün 25 üzerinde, üst sınır modelin en üst noktasında, alt sınır modelin en alt noktasında, talaş derinliği 5 ve yanal adım 3. Türü değiştirilen bir operasyon, önceden sahip olduğu sayıları korur. Bir aletle oluşturulan yeni bir 3D Pocket (cep), giriş helisini 0.4 x alet yarıçapı olarak boyutlandırır; bu değer 0.01 mm'ye yuvarlanır ve alet yarıçapıyla sınırlanır. Alet yoksa başlangıç helis yarıçapı 1 olur.

Üç tür de doğrudan modelin kendisinden çalışır: işledikleri alan modelin yukarıdan görülen gölgesidir; seviyeler, yüzeyler ve kenarlar ise modelin fasetlerinden gelir. Deburr (çapak alma), aşağıda açıklandığı gibi kenar kümesini seçilen zincirlerle daraltabilir. 3D Pocket (cep) ve 3D Finish, daha küçük bir alanı işlemek için Geometry sekmesindeki Boundary (sınırlama) ayarlarını (kapsama, ofset, ek sınırlamalar) kullanır; **3D Pocket** ayrıca **Do not touch** ile korunan yüzleri ve kenarları da destekler (ayarlanan **Clearance** (güvenlik mesafesi) artı **Stock to leave** kadar mesafeyle her kesimde, girişte, kabuk kaldırmasında, artık pasosunda ve hızlı hareket bağlantısında kesme ağızlarını, sapı ve takım tutucuyu uzak tutar; korunanlar seçiliyken görünüm alanında vurgulanır). Deburr operasyonunda sınırlanacak bir alan yoktur.

**Uyumluluğu bozan dosya değişikliği:** Do not touch koruması 73 numaralı proje biçimi sürümünü kullanır. Yalnızca 72 veya daha eski sürümü okuyan yapılar, korumayı atmak yerine yeni dosyayı reddeder. Eski projeler boş korumayla yüklenir. Eski bir yapıya ihtiyacınız olduğunda kullanmak üzere eski bir kopya saklayın.

Parçaya hizalı bir frezeleme bağlamasında **3D Pocket**, **3D Adaptive** ve **3D Finish** modeli, yükseklikleri ve alan ayarlarını o bağlamanın koordinat sisteminde okur. Seçilen kaynak yüzler ve Boundary (sınırlama) ayarları burada desteklenir. Bu, operasyon düzlemini eğmeyi veya doğrulanmamış diğer türleri etkinleştirmez; bunlar için yine neyin reddedildiğini adıyla belirten ret mesajları verilir. Bkz. [Bağlamalar](@/guide/set-up/setups.md).

Her tür kendi aletini denetler: 3D Pocket (cep) düz parmak freze, bilye frezesi veya köşe radyüslü freze ile kesim yapar; 3D Finish bilye frezesiyle (veya yalnızca Waterline deseninde düz parmak freze ya da köşe radyüslü freze ile), Deburr (çapak alma) ise pah frezesiyle çalışır. Yanlış bir alet reddedilir ve mesajda adıyla belirtilir ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."); uygun aleti olmayan bir belgede ise alet kütüphanesine bir alet eklemeniz istenir.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

<a id="3d-pocket"></a>

## 3D Pocket (cep)

<!-- catalog:examples:start -->
**Örnek vakalar**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Bir 3D modelin çevresinde art arda gelen seviyelerdeki kaba talaş pasolarının görünümü.](../../../operation-paths.svg#Pocket3D)

**Kullanım amacı:** bir 3D parçaya Top Z'den Bottom Z'ye kadar seviye seviye kaba talaş işlemi yapmak. Alet her seviyede, o seviyenin üzerinde kalan malzemenin çevresini boşaltır; böylece seviyeler tek bir düz tabanı değil, modelin şeklini izler. Parça 3D bir şekil olduğunda 2D Pocket (cep) yerine bunu seçin ve 3D Finish'in kaldırması için ham parçada pay bırakın.

**Seçimler:** gerekmez; tüm modelin çevresinde kaba talaş işlemi yapar. Programda ondan önce gelen operasyonlar hesaba katılır: yalnızca onlardan sonra malzemenin hâlâ durduğu yerde kesim yapar.

Tüm model için oluşturulan bir kaba talaş takım yolu, modelin siluetinin çok dışında kalan ham parça bölgeleri dahil, ham parçanın ana hattına kadar boşaltır. Bir yanı açık bir çentikte, alet yarıçapı kadar bir sırt bırakmamak için açık kenarın ötesine geçer. Diğer parçalar korunmaya devam eder; bunlardan birinde kesim yapan bir takım yolu uyarı üretir ve post edilemez. Seçilen alanlar ve Boundary (sınırlama) ile denetlenen alanlar belirtilen sınırlarını korur. **3D Adaptive**, aynı kaba talaş takım yolunu kendi adaptif stratejisiyle kullanır.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Talaş derinliği | 5 |
| Yükseklikler | Güvenlik mesafesinin altında atlama (Geri çekme Z) | kapalı: her bağlantı güvenlik mesafesi yüksekliğine (Clearance Z) çıkar |
| Paso sayısı | Yanal adım | 3 |
| Paso sayısı | Finiş payı | 0 |
| Paso sayısı | Strateji | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Paso sayısı | Paso başlangıcı | Auto (Inside, Outside: Waterline, Offset rings ve Adaptive'in yedek seviyeleri tarafından okunur) |
| Paso sayısı | Optimum yük (D'nin yüzdesi) | yaklaşık 14.6 (Adaptive ve Offset rings tarafından kullanılır) |
| Paso sayısı | Yöntem (yalnızca Adaptive) | Spiral (Trochoidal) |
| Paso sayısı | Ofset kabukları | kapalı |
| Paso sayısı | Artık malzeme kaba talaşı | kapalı |
| Paso sayısı | İlerleme optimizasyonu | kapalı |
| Giriş hareketi / Çıkış hareketi | Giriş | Helix, alet boyutuna göre yarıçap (alet yoksa 1); Plunge (dalma), Ramp ve Arc da kullanılabilir |
| Giriş hareketi / Çıkış hareketi | Pasolar arası / Seviyeler arası | Aşağıda kal / Güvenlik mesafesi düzlemi |

Adaptive her seviyeyi sabit yükte planlar; planlayıcısının reddettiği bir seviye Offset rings ile kesilir ve takım yolu bunu belirtir. Böyle bir seviye, halkalarına **Pass starts at** ayarının belirttiği yerden (Inside veya Outside) başlar; Auto ile Offset rings sırasını korur ve bir takım yolu notu hangi taraf olduğunu belirtir. Adaptive altında **Method**, Spiral veya Trochoidal seçimini yapar. Trochoidal, her seviyeyi o seviyenin alanı içinde kalan döngülerle boşaltır. Döngüler kendi delik helisleriyle giriş yapar ve geri çekme düzlemi üzerinden bağlanır; bu nedenle dönüşlü frezeleme seviyesinde giriş (Entry) ve bağlantı ayarları okunmaz. Döngülerin kesemediği bir seviye Spiral planıyla kesilir (yedek kesim) ve takım yolu o seviyenin Z değerini belirtir. Offset shells ve Rest roughing (artık kaba talaşı) Offset rings yöntemini korur. **Offset shells**, halkaların seviyeler arasında modelin yüzeyini izlemesini sağlar; böylece dik bir cidar merdiven basamakları gibi değil, waterline (eş yükselti) gibi kesilir. **Rest roughing**, seviyelerin geride bıraktığı malzeme için yarım adımlı bir kapanış kademesi dizisi ekler. **Feed optimization**, ağır talaş alınan yerlerde hızı programlanan ilerlemenin altına düşürür (asla üzerine çıkarmaz).

**En geniş yanal adım.** Alet ucunun temizlediğinden daha geniş bir yanal adım, Zigzag ve Auto sıralarının arasında sırtlar veya Waterline halkalarının ortasında bir sütun bırakır. Bu nedenle sınır uca bağlıdır ve halkalar, sıraların yanal adımının yarısını alır:

| Araç | Zigzag ve Auto | Waterline |
|---|---|---|
| Düz parmak freze | çap | çapın yarısı |
| Köşe radyüslü freze (bull-nose) | düz kısım (çap eksi iki köşe radyüsü) veya çapın 0.6 katı, hangisi büyükse | bunun yarısı |
| Bilye frezesi | çapın 0.6 katı | çapın 0.3 katı |
| Yanaşma açısı 90 derecenin altında olan değiştirilebilir uçlu freze | uçtaki düz kısım: belirtilen çapı 60 mm olmasına rağmen 45 derecelik satıh frezeleme aleti için 48.4 mm | uçtaki düz kısmın yarısı: 24.2 mm |

Bilye frezesi veya köşe radyüsü büyük olan bir köşe radyüslü freze (bull-nose), kendi sınırında en fazla çapının onda biri kadar sırtlar bırakır.

Daha geniş bir yanal adım, adı belirtilerek reddedilir ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"; yanal adım, aletin erişemediği şeritler bırakıyor). Rotary Offset (döner ofset) ve Multi-Axis Rough (çok eksenli kaba işleme) için de aynı sınırlar geçerlidir.

**3D Adaptive** Offset rings yöntemine geri döndüğünde, her geri dönüş seviyesi (ve alanı) için bir sayan bir **Adaptive fell back to Offset rings** uyarısı verir. Operasyon sayfasının durumu, uyarının altında her geri dönüş notunu listeler: notlar her alanı ve adaptif planlayıcının onu neden kesemediğini (kesim yapılamama nedenini) belirtir. Örneğin, bir ofset kabuğu Offset rings yöntemini korur, çünkü adaptif planın yukarı kaldırılan dönüşleri bir düzlem üzerinde doğrulanır. Geri dönüş uyarısı bilgilendirme amaçlıdır: halkalar yine doğrulamadan geçtiği için **post işlemi engellenmez**. Çarpışma veya fazla kesme (gouge) uyarısı ise post işlemini yine engeller. Planı değiştirmek için adı belirtilen alanı inceleyin, stratejisini veya parametrelerini ayarlayın, ardından yeniden oluşturun.

**Artık ham parça malzemesinin yanındaki bağlantılar.** Önceki bir operasyon bir cidarda ham parça malzemesi bırakmışsa (örneğin bir finiş payı veya bir köşe için fazla geniş bir alet nedeniyle), o cidarın yanından aşağı inen bağlantı bu malzemenin içinden hızlı hareketle geçmez. Artık ham parça malzemesinin hemen üstüne kadar hızlı hareketle iner ve aynı çizgi üzerinde dalma ilerleme hızıyla devam eder. Bilye frezesi veya bull-nose alet kullanıldığında aletin köşesi de hesaba katılır: yuvarlatılmış köşesi cidarın yanındaki artık ham parça malzemesini süpürecek olan bir hızlı hareket de aynı şekilde ilerleme hızıyla yapılır. Yol notları bunu belirtir ve Verify, programda hâlâ kalmış olan, böyle bir ham parça malzemesinin içinden geçen hızlı hareketi adını belirterek reddeder.

**Sık görülen reddetmeler:** "nothing to cut: the model fills the pocket at every level" (kesim yapılacak bir şey yok: model her seviyede cebi dolduruyor); "nothing left to cut - the operations ahead in the program already machined this area" (kesim yapılacak bir şey kalmadı: programda önceki operasyonlar bu alanı zaten işledi); "helix radius must be positive and at most the tool radius" (helis yarıçapı pozitif ve en fazla alet yarıçapı kadar olmalıdır); "optimal load must be in (0, 50] % of the tool diameter" (optimum yük, alet çapının izin verilen yüzde aralığında olmalıdır); "retract plane sits inside the material" (geri çekme düzlemi malzemenin içinde kalıyor).

Yer kaldığı halde kesici sığmıyorsa, reddetme mesajı alet çapını ve finiş payını belirtir. Daha küçük bir alet kullanın veya yalnızca iş izin veriyorsa ek ölçüyü azaltın. Bu, modelin her seviyeyi doldurduğu ve boşaltılacak bir hedefin bulunmadığı durumdan farklıdır.

CamCraft, dik bir 3D Pocket cep operasyonunu oluşturmadan önce, daha geniş bir sapın veya takım tutucunun **Bottom of Part Z** seviyesinde malzemeye ulaşıp ulaşmayacağını denetler. Temas da reddedilir. Mesaj, aleti ve onun sap veya takım tutucu bandını belirtir: Bottom of Part Z değerini yükseltin veya daha uzun erişimli bir alet kullanın. Bu temkinli derinlik denetimi, yanlardaki boş yeri veya daha önce kaldırılan malzemeyi hesaba katmaz; bu nedenle derin bir iş, yanda güvenlik mesafesi var gibi görünen yerlerde bile reddedilebilir.

3D Pocket cep operasyonu bir başlangıç noktası ve bir çıkış noktası alır. Her seviye, ilk halkasında başlangıç noktasına en yakın noktadan aşağı iner. Zikzak sıraları kendi yakın uçlarından başlar. Operasyon, son halkasında çıkış noktasına en yakın noktada biter. Olanaksız bir seçim, adı belirtilerek reddedilir. Adaptive ve Rest roughing (kalan malzeme kaba talaş) bu seçimleri adlarını belirterek reddeder.

Adaptive altındaki yuvarlak bir seviye kısa spirali kullanır. Ana hattaki ofset yuvarlama gürültüsü artık üç kat fazla uzun bir plana yol açmaz.

Kalan malzeme operasyonu (3D Pocket cep, çok eksenli Multi-Axis Rough, kalan malzeme 2D Pocket veya 2D Adaptive), arka plan işinde kendisinden önceki operasyonları simüle eder. Operasyon hazırlanırken GUI ve MCP çağrıları yanıt vermeyi sürdürür.

Bir paso, Retract Z geri çekme yüksekliği veya Clearance Z güvenlik mesafesi yüksekliği üzerinden bir atlamadan sonra (örneğin bir adanın uzak tarafında) bir seviyenin içinde yeniden başladığında CamCraft, aletin tam diskinin boş olduğunu kanıtlamak için, o derinlikte veya daha aşağıda önceki bir düz kesim hareketinin yeniden başlama noktasının üzerinden geçip geçmediğini denetler (yaylar tam diskin boş olduğunu kanıtlamaz). Tam diskin boş olduğu kanıtlanmazsa ve **Entry** ayarı **Plunge** değilse CamCraft, önceki bir hareketi kesmeden ve dolu malzemeye dalma yapmadan şu inişleri sırayla dener: yukarıdaki kesim düzleminden operasyonun kendi **Entry** ayarı (**Helix**, **Ramp** veya **Arc**); paso boyunca zikzak rampa (not: `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); veya düz bir dalma (not: `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Merkezden kesen bir alette **Entry** ayarı **Plunge** olduğunda veya tam diskin boş olduğu kanıtlandığında, yeniden başlama not vermeden dalma yapar.

Alette **Centre cutting (may plunge into solid)** kapalıysa, bir seviyenin içindeki paso yeniden başlaması, o derinlikte veya daha aşağıda yapılan önceki kesim hareketlerinin aletin göbeğini (yeniden başlama ekseninden alet yarıçapının yarısı, yani alet çapının dörtte biri içinde kalan bölgeyi) boşaltıp boşaltmadığını da denetler. Göbek hâlâ dolu malzemedeyse CamCraft, ilk kesim boyunca bir **Helix** veya zikzak rampa dener ve ikisi de sığmazsa operasyonu adını belirterek reddeder (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Önceki kesimler göbeği boşaltmışsa CamCraft yine de önce temiz bir **Helix** veya **Ramp** dener; ikisi de sığmazsa operasyonu reddetmez ve `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core` notuyla boşaltılmış göbeğin üzerinden dalma yapar.

**Seçilen yüzler boşaltmayı sınırlar.** Yüz seçimi olan bir 3D Pocket cep operasyonu yalnızca seçilen yüzlerin izdüşüm alanını boşaltır; bu alan 3D Finish'in yüzleri bulduğu şekilde bulunur ve işleme bölgesine kırpılır. Boşaltmayı sınırlayamayan bir seçim, tüm model olarak yorumlanmaz, adı belirtilerek reddedilir: hiç yüz olmaması, alet ekseni boyunca bakıldığında yandan (çizgi halinde) görünen bir cidar, birkaç modelde yapılan seçimler veya işleme alanının dışında kalan bir izdüşüm alanı. Seçimsiz veya tüm varlık üzerinde tanımlı bir 3D Pocket tüm modeli boşaltır. Parça kenarına açık bir cepte, 2D Pocket'ta olduğu gibi kesim açık kenarın ötesine taşar; aletten daha dar bir çentik ise adı belirtilerek reddedilir.

**Merkezden kesmeyen bir alet (satıh frezeleme kafası).** CamCraft her seviyeye şu sırayla girer: parçadan uzakta, boşluktan inip ardından yandan ilerleme ile içeri girer; bu olmazsa rampa kullanır; metalin içine asla dalma yapmaz. Tüm modeli işleyen bir 3D Pocket cep operasyonu; böyle her alette, Adaptive planlarda ve **Outside** olarak başlatılan Offset rings ile Waterline'da, her seviyeye ham parçanın dışındaki boşlukta bir dalma ile girer. **Stock to leave** bu boşluk bandını genişletir; böylece finiş payı bırakıldığında da seviyeye yine boşluktan girilir. Bir seviyenin içinde, bir kaldırmadan sonraki paso yeniden başlaması önce, diskin zaten boşaltılmış olduğu yerde, önceki bir düz kesimin bir alet çapı içindeki en yakın ucunda aşağı iner ve oradan ilerleme ile içeri girer; böyle bir uç kanıtlanamazsa yukarıdaki giriş kuralı geçerlidir. Birleştirme veya yeniden başlama bağlantısı, seviyenin derinliğinde daha önce yapılmış bir ilerleme hareketini asla kesmez. Alet, programdaki önceki operasyonların (veya operasyonun kendi kalan malzeme aşamasının, kaba pasosunda) diskinin altındaki her şeyi boşalttığı yerde de dalma yapabilir; böylece kaba işlemeden sonra finiş paso yapan bir satıh frezeleme kafası, kaba işlemenin ham parçayı boşalttığı yerde üstten rampa yapmak yerine doğrudan dalar.

**Outside** olarak başlatılan Offset rings ve Waterline seviyelerinde, ham parçanın yanındaki boşluğun ulaştığı bir halkaya yandan girilir: alet, ham parçanın yanındaki boşlukta aşağı iner ve rampa veya helis yerine en yakın ham parça kenarından düz bir giriş hareketiyle içeri girer. Bu giriş hareketi yalnızca ham parçanın tüm ana hattına karşı boş olduğu kanıtlanan ve seviyenin kendi kesim yolunu kesmediği yerde kullanılır; aksi halde halka yukarıdaki girişi korur. Bu seviyelerin halkaları, çok sayıda kısa çizgi olarak değil, uydurulmuş yaylar olarak post edilir.

**Entry positions (pre-drilled)** açıkken, düz seviye merdiveninin her seviyesi, aynı bağlamada daha önce gelen bir Drill operasyonunun kanıtlanmış bir deliğinden aşağı doğru düz dalma yapar; bkz. [Ön delinmiş giriş](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Eğri bir kubbe yüzeyinin üstündeki ham parçayı boşaltan CamCraft 3D cep kaba talaş waterline seviyeleri](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Örnek vakalar**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Eğri bir yüzeyi izleyen paralel finiş paso geçişlerinin görünümü.](../../../operation-paths.svg#Finish3D)

**Kullanım:** 3D yüzeylerin bilye frezesi ile belirtilen bir toleransa göre perdahlama işlemi. Tek bir tür tüm finiş paso desenlerini içerir; deseni zemine göre seçin. 3D Pocket cep operasyonu parçayı kaba işledikten sonra kullanın.

**Seçimler:** gerekmez; takım yolu tüm modeli kapsar. Boundary (sınırlama) ayarları kullanıldığında tüm model yolu alana kırpılır ve güvenlik mesafesi düzlemi üzerinden alandan çıkıp yeniden girer.

**Geometry > Boundary > Boundaries** (sınırlama) üzerindeki **Do not touch**, 3D Finish'te model yüzlerini veya kenar zincirlerini de korur. **Pick protected** seçeneğini seçin, öğeleri seçin, **Done** seçeneğini seçin, **Clearance** değerini ayarlayın, ardından **Apply** düğmesine basın. CamCraft, finiş paso alanını, alet takımının tamamı (kesme ağızları, sap ve takım tutucu) kesim derinlikleri ile güvenlik mesafesi düzlemi arasındaki tüm yükseklik boyunca korunan öğelerden uzak kalacak şekilde kısıtlar. Clearance güvenlik mesafesi, pozitif **Stock to leave** değerine eklenir. Son denetim kesimleri, girişleri, kaldırmaları ve hızlı hareket bağlantılarını kapsar; güvenli olmayan bir yol reddedilir ve post edilemez. Korunan öğeler, operasyon seçiliyken vurgulu kalır.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Üst Z / Alt Z | model üstü / model altı: ilk halkanın düzlemi ve son seviyenin düzlemi |
| Yükseklikler | Güvenlik mesafesinin altında atlama (Geri çekme Z) | kapalı |
| Paso sayısı | Desen | Paralel |
| Paso sayısı | Tepecik yüksekliği | 0.05 |
| Paso sayısı | Kiriş toleransı | Auto: tepecik yüksekliğinin dörtte biri |
| Paso sayısı | Yanal adım | Auto: tepecik yüksekliği ve aletten, tepecik yasasına göre |
| Paso sayısı | En küçük adım | Auto |
| Paso sayısı | Çizgiler arasında rampa / Halka girişlerinde rampa | kapalı / kapalı |
| Paso sayısı | Rampa açısı (rampa yaparken) | 45° |
| Paso sayısı | Dik bölge yanal adımı (yalnızca Steep and shallow) | Auto |
| Paso sayısı | Referans bilye (yalnızca Pencil) | None: her içbükey köşe |
| İlerleme hızları | Önce sınırlama pasosu (yalnızca Paralel) | kapalı |
| İlerleme hızları | Sınırlama ilerleme hızı (sınırlama pasosu ile) | Auto: operasyonun ilerleme hızı |

**Boundary pass first**, Paralel taramanın çizgilerinden önce, taramanın kenarı boyunca **Boundary feed** ilerleme hızıyla bir sınırlama kesim pasosu yapar. Böylece her çizgi, pasonun daha önce kestiği malzemede başlar ve yalnızca kendi yanal adımı kadar talaş alır. Paso, tarama çizgilerini çevreleyen dikdörtgeni izler. Şu sınırları vardır:

- Yalnızca Paralel desenle çalışır. Kutu işaretliyken diğer tüm desenler reddedilir.
- Bilye uçlu bir alet gerektirir. Kutu işaretliyken düz uçlu bir parmak freze veya bull-nose reddedilir.
- Dikdörtgen, çizgilerin kesim yaptığı alanın kenarı olmalıdır. Yuvarlak veya L biçimli bir alan ya da alanın kenarlarına göre döndürülmüş bir yön reddedilir: paso, kenarın bir parçasını kesilmemiş bırakırdı. Mesaj, pasonun ulaşmadığı noktayı belirtir.
- Kutu işaretliyken başlangıç ve çıkış noktaları reddedilir.
- Sınırlama ayarları, seçilen yüzler ve **Do not touch** öğeleri, diğer her hareket gibi pasoyu da kırpar. Paso, bunların oluşturduğu kenarı takip etmez. Bunlar raster alanının içine girip bir bölümünü kırparsa, kutu işaretliyken operasyon reddedilir: bunları gevşetin veya kutunun işaretini kaldırın.

Operasyonu bu paso olmadan oluşturmak için kutunun işaretini kaldırın.

**Chord tolerance** tolerans ayarı, oturtulan çizgiler ve yaylar modeli izlerken oluşan hatayı sınırlar. Pasoların aralığını belirleyen **Cusp height** ayarından ayrıdır. Bu satır, bu ayarı kullanmayan Pencil, Corner ve Geodesic için gizlenir.

Sığ pasolardan sonra cidar halkaları ekleyen desenlerde **Passes > Steep flanks** varsayılan olarak **Waterlines** değerindedir. 45° değerinden daha dik yan yüzeylerdeki halkaları atlamak için **Leave uncut** (`waterlines: false`) seçeneğini seçin. Operasyon, dik yan yüzeylerin kesilmeden kaldığı konusunda uyarır. Sonraki operasyondan önce kalan ham parça malzemesini kontrol edin. Sığ kesim yoksa oluşturma işlemi operasyonu reddeder. Waterline, Blend ve Morph halkaları gerektirir.

**Fill openings** varsayılan olarak **Off** durumundadır: takım yolu, delikler dahil modeli olduğu gibi izler. Buna bir genişlik verin; o genişlikte bir diskin giremeyeceği kapalı delikler ve cepler ağız kenarlarından bir kapakla örtülür, böylece pasolar bunların üzerinden geçer ve cidarları kesilmeden kalır. Kapak, açıklığın üzerinde çevresindeki yüzeyi takip eder, böylece pasolar onun üzerinde düzgün kalır. Ağız kenarının bu uydurma için fazla yüksek veya fazla geniş olduğu ya da çok az noktaya sahip olduğu yerlerde açıklık düz bir kapakla kalır ve takım yolu notu bunlardan kaç tane olduğunu belirtir. Aşırı kesme (gouge) kontrolü yine gerçek modeli kullanır. Geodesic, Pencil ve Corner açıklıkları dolduramaz ve adları belirtilerek reddedilir; **Fill openings** ayarını temizleyin veya başka bir desen seçin.

**Ramp ring entries** açıkken, yapılamayan bir halka rampası operasyonun reddedilmesine yol açar; bunun yerine düz bir dalma konmaz, çünkü dalmanın kalan ham parça malzemesine değmeden geçtiğini hiçbir şey kanıtlamaz. Ret mesajı, reddedilen rampanın yüksekliğini belirtir ("ramp entry at z ... refused" (rampa girişi reddedildi)). Boş olduğu kanıtlanmış bir yaklaşma veya başka bir finiş paso stratejisi kullanın.

**Gap link** (`gap_link`), 3D Finish operasyonunun yüzey üzerindeki yol parçaları arasındaki boşluğu nasıl geçeceğini seçer. Varsayılan olan **Jump**, geri çekme sıçramasını korur. **Straight**, yol parçalarının uç yüksekliklerinde ilerleme hızıyla bir bağlantı dener ve süpürülen bilyeyi modele karşı kontrol eder. Bu çizginin modelde kesim yapacağı yerde CamCraft Jump bağlantısını korur. Bu nedenle Straight, her boşlukta kesintisiz bir ilerleme garanti etmez. Bu seçim raster yol parçaları için geçerlidir; geodesic halkaları sıçramalarını korur. Eski projeler Jump ayarını korur.

**Hop below clearance (Retract Z)** açıkken, aynı seviyedeki iki halka arasındaki bağlantı geri çekme yüksekliğinde ilerler. CamCraft bu bağlantıyı süpürülen bilye ile modele karşı kontrol eder. Bağlantı modele değecekse, bunun yerine güvenlik mesafesi yüksekliğinde ilerler. Yalnızca o bağlantının yüksekliği değişir. Modele değmeden geçen bir bağlantı geri çekme yüksekliğini korur. Sonraki halkaya iniş, bağlantının kullandığı yükseklikten itibaren kontrol edilir.

Bilye frezesinde talaş derinliği ayarı yoktur: seviyeler 2 x sqrt(alet yarıçapı x Cusp height) kadar iner, böylece bilyenin altındaki tepecik yaklaşık Cusp height değeri kadardır (kaba bir Cusp height değerinde biraz daha fazla).

**Düz parmak freze veya bull-nose (yalnızca Waterline).** Waterline desenini seçin ve bir **Stepdown** değeri belirtin. Top ile Bottom arasındaki her seviye, parçanın çevresinde düz hareketlerle tam döngüler halinde kesilir; yollar kesicinin kendi şekline göre planlanır, bu nedenle seviyeler arasındaki sığ zeminde basamak izleri kalır. Alet, modelin ve ham parçanın üstünden 1 mm yukarıdan daha aşağıda hızlı hareket yapmaz; oradan aşağı ve yukarı ilerleme hızıyla hareket eder. Seviyeler, bilyede olduğu gibi, içe aktarılan ağ üzerinde planlanır ve ona karşı kontrol edilir: varsayılan bir STEP ağı gerçek yüzeyin 0.005 mm'ye kadar içinde kalabilir, bu nedenle ağa değmeyen bir takım yolu CAD modelinin içine o kadar girebilir. Verify, bu kesimleri gerçek kesiciyle aşırı kesme (gouge) açısından kontrol eder ve bıraktıkları ham parça malzemesini ölçer. Seviyeler arasındaki basamak izleri bir tepecik (scallop) notu olarak görünür ve post işlemini engellemez, bu nedenle temiz bir Waterline post edilir. Kesiciden daha dar bir köşede kalan ham parça malzemesi adıyla bildirilir ("... mm left near move <n> where the flat or bull-nose cannot form the model" (düz freze veya bull-nose modeli oluşturamadığı için malzeme kaldı)) ve post işlemini engeller: yarıçapı köşeye uyan bir alet kullanın. Diğer tüm desenler bu aletleri adlarını belirterek reddeder. Fill openings, rampalı girişler, düz boşluk bağlantıları, belirtilmiş bir kiriş toleransı, alan denetimleri, seçilen yüzler, 'Do not touch' öğeleri ve başlangıç veya çıkış seçimleri de bu aletler için adları belirtilerek reddedilir.

![CamCraft'ta bilye frezesiyle küresel bir kubbe üzerinde düzgünce akan 3D paralel finiş pasoları](../../../images/guide/op-3d-finish-parallel.png)

Desenler, Pattern listesindeki sırayla:

- **Waterline:** yalnızca cidarlarda sabit seviyeli halkalar.
- **Parallel**, **Parallel - multi**, **Scallop:** önce düz zemin üzerinde çizgiler (tek eksen boyunca, iki eksen boyunca veya köşegenler boyunca), ardından halkalar cidarları işler. **Ramp**, eğimli girişleri her zaman açık olan Parallel desenidir.
- **Radial**, **Spiral**, **Morphed spiral:** merkezden geçen kirişler, içe doğru sarılan tek bir eğri veya aralığı altındaki eğime göre ayarlanan bu eğri.
- **Contour**, **Project:** modelin ana hattının eş merkezli döngüleri veya yüzeye yükseltilmiş ana hat.
- **Steep and shallow:** halkalar sığ zeminden uzak durur ve cidarlar kendi aralığını kullanır (Steep stepover).
- **Blend:** çizgiler düz zemini, halkalar ise 30 dereceyi aşan zemindeki her yol parçasını üstlenir; böylece 45 dereceye kadar olan bantta ikisi de kesim yapar ve sınır kenarındaki basamaklı iz tıraşlanır.
- **Flat:** yalnızca tabanlar.
- **Pencil**, **Corner:** her içbükey köşe boyunca, daha kalın bir referans bilyenin (Pencil) veya operasyonun kendi bilyesinin (Corner) orada bıraktığını temizler.
- **Geodesic:** modelin açık kenarından yüzey boyunca dışa doğru ilerleyen halkalar. Kapalı bir katının açık kenarı yoktur ve reddedilir.
- **Morph:** waterline halkaları ve her seviye çiftinin tam ortasında bir kılavuz.
- **Flow:** yüzeyin kendi doku yönü boyunca çizgiler; doku yönü olmayan zeminde bunlar düz raster haline gelir.

**Sık görülen ret mesajları:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (bilye frezesi türünde bir alet gerekir); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (alet düz parmak frezedir; Parallel deseni bilye frezesiyle kesim yapar: Waterline desenini seçip talaş derinliğini belirtin veya bilye frezesi kullanın); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (talaş derinliğini ayarlayın); "3D finish tolerance ... mm reaches the scallop ceiling" (finiş paso toleransı tepecik üst sınırına ulaşıyor); "no surface reaches within one ball radius of the requested depths" (istenen derinliklere bir bilye yarıçapı mesafesinde hiçbir yüzey ulaşmıyor); "... needs ... levels (cap ...): refine the spacing or the tolerance" (aralığı veya toleransı ayarlayın); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (yanal adımı veya toleransı artırın); "geodesic needs an open boundary to march from - this model is a closed shell" (ilerlemeye başlamak için açık bir sınırlama gerekir; model kapalı bir kabuktur); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (düz alan finiş pasosu, programlanan derinlikler içinde yeterince düz bir taban bulamadı); "pencil reference diameter ... does not exceed the op's ball" (pencil referans çapı operasyonun bilyesini aşmıyor).

3D Finish bir başlangıç noktası ve bir çıkış noktası alır. Bunlar, raster'ın (Parallel) kesime başladığı köşeyi ve son pasonun bittiği yeri seçer. Raster'ın koruyamadığı bir seçim, adı belirtilerek reddedilir. Bir cidarda biten finiş pasosu geri çekme yapabilir: kontrol artık bu geri çekmeyi parça içinde bir hızlı hareket olarak yorumlamaz.

<a id="deburr"></a>

## Çapak alma

<!-- catalog:examples:start -->
**Örnek vakalar**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Bir 3D modelin açıkta kalan kenarlarını takip eden bir takım yolunun görünümü.](../../../operation-paths.svg#Deburr)

**Amaç:** modelin açıkta kalan kenarlarını bir pah frezesiyle kırmak: açık bir modelin ağız kenarı veya iki yüzün birleştiği dışbükey bir kıvrım. Koni, kırılan kenarın üzerine oturur. Modelin herhangi bir yükseklikteki kendi kenarlarında hafif bir kırma için bunu 2D Chamfer yerine seçin; seçilen kenarlarda belirtilen genişlik ve açıda bir pah için 2D Chamfer seçin.

**Seçimler:** kenar zincirleri, yalnızca o zincirlerdeki açıkta kalan kenarları seçer. Tüm model seçildiğinde veya seçimlerde hiç kenar zinciri bulunmadığında, Deburr (çapak alma) kenarları otomatik olarak bulur. Yüz seçimleri modeli belirtir; alet hareketini o yüzle sınırlamaz. Sınırlama ayarları reddedilir: sınırlanacak bir alan yoktur. Boyutlandırma ve paso sayısı Geometry sayfasındadır; ayrı bir Passes veya Lead in / Lead out sekmesi yoktur.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Kırma modu | Constant width (veya Constant depth) |
| Geometri | Kırma genişliği | 0.5; Constant width modunda gösterilir |
| Geometri | Kırma derinliği | 0.25; Constant depth modunda gösterilir |
| Geometri | Kırma profili | Chamfer, yani pah (Round, mevcut pah frezesiyle reddedilir) |
| Geometri | Paso sayısı | 1 (1 ile 100 arası) |
| Geometri | Minimum kenar açısı | Yeni bir operasyon için 40 derece |
| Geometri | Yuvarlak delikleri atla | kapalı; isteğe bağlı en küçük ve en büyük delik çapı |
| Geometri | Erişilemeyen kenarlar | Skip with note (veya Refuse) |
| Yükseklikler | Window Top Z / Window Bottom Z | model üstü / model altı |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

**Geometry** sayfasında **Constant width**, pahın kenara enine yönde (kenarın bir yanından öbür yanına) ölçülen **kiriş genişliğini** sabit tutar. **Constant depth** ise orijinal kenardan pah yüzüne olan dik derinliği sabit tutar. İkisi de doğrudan bir alet ucu Z ofseti değildir: CamCraft, koninin her iki bitişik yüzle temas noktalarını bulur. Açık bir ağız kenarı, dik açılı sanal bir ikinci yüz kullanır. Geçerli bir koni teması olmayan bir yüze yaklaşık bir kesim atanmaz, o yüz reddedilir.

Örneğin, 90 derecelik bir kenarda 0.5 mm kirişin dik kırma derinliği 0.25 mm olur. Bu kırmaya, sığdan tam boyuta doğru iki eşit boyut adımıyla ulaşmak için **Number of passes** değerini 2 yapın. Her paso, yeniden girmeden önce güvenlik mesafesi düzlemine geri çekme yapar. **Constant width** 30 dereceden daha keskin kamaları atlar; **Constant depth** ise 150 dereceden daha yayvan kamaları atlar. Takım yolu notları atlanan bu kenarları bildirir.

**Window Top Z / Window Bottom Z** düzlemleri kenarın kendisini değil, alet ucunu sınırlar. Pencerenin dışına taşan bir kenar kendi doğrusu boyunca kırpılır. Her paso pencereye sığmalıdır: "a pass leaves the tip window" (bir paso uç penceresinin dışına çıkıyor) mesajı, pencereyi genişletin veya daha az paso kullanın demektir. **Round**, sivri konili pah frezesiyle hâlâ kullanılamaz: "a Round break profile needs a ball-tipped cutter" (Round kırma profili küre uçlu bir kesici gerektirir); **Chamfer** seçin.

**Uyumluluğu bozan dosya değişikliği:** proje biçimi sürüm 76, yeni kırma boyutlandırmasını saklar. Sürüm 75 veya daha eski bir Deburr çapak alma operasyonu yüklendiğinde eski genişliği sqrt(2) ile çarpılır, böylece 90 derecelik bir kenarda eski kenardan uzaklık değeri kiriş genişliğine dönüştürülür ve tek bir Constant width Chamfer pah pasosu seçilir. Örneğin, eski 0.5 mm genişlik yaklaşık 0.7071 mm olur. Eski yapılar daha yeni proje biçimini okuyamaz; gerekiyorsa eski bir kopyayı saklayın ve post işleminden önce gerçek yüzey temaslarını kontrol etmek için Deburr operasyonunu yeniden oluşturun.

Geometry sekmesinde **Exclude the picked edges**, seçilen kenar zincirlerini hariç tutulanlar listesine ekler. Hariç tutulan kenarlar, kesilmek üzere de seçilmiş olsalar bile keskin kalır. Hariç tutulan bir zincir bulunamazsa, adı belirtilerek reddedilir.

Minimum kenar açısı, sığ dışbükey kırımları otomatik kenar kümesinden çıkarır. Delik filtresi, belirtilen çap aralığındaki tanınan yuvarlak delik ağızlarını olduğu gibi bırakır. Bu iki filtre, açıkça seçilmiş bir kenarı çıkarmaz. Atlanan her grup için bir takım yolu notu verilir. Minimum açısı olmayan eski dosyalarda sıfır derece korunur, böylece otomatik kenar kümeleri değişmeden kalır. Saklanmış bir kenar zinciri seçimi artık yalnızca bu kenarlarda kesim yapar ve bir kez yeniden oluşturulmalıdır.

**Unreachable edges**, koninin erişebileceğinden daha dik kenarlara ne yapılacağını belirler. **Skip with note** bu kenarları bırakır ve atlananların sayısını bildirir. **Refuse** oluşturmayı durdurur, sayıyı belirtir ve hiçbir takım yolu bırakmaz. Yükseklik penceresinin dışındaki kenarlar sayılmaz. Post işleminden önce notları okuyun.

**Sık görülen redler:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr çapak alma, konisini kenar üzerinde gezdirir; bir pah frezesi gerekir); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (kırma, koninin yan yüzeyinde kesici ağız boyunu aşacak kadar yukarı çıkıyor); "deburr found no exposed edge inside the programmed window" (çapak alma, programlanan pencerede açıkta kenar bulamadı); "deburr clearance plane below the window top - the plunge would start inside the cut" (çapak alma güvenlik mesafesi düzlemi pencerenin üstünün altında; dalma kesim içinde başlardı).

Deburr çapak alma operasyonu bir başlangıç noktası ve bir çıkış noktası alır. Önce başlangıç noktasına en yakın zincir, en yakın ucundan başlanarak kesilir; bu ilk kesim olur. Çıkış noktasına en yakın zincir en son kesilir. İmkânsız bir seçim, adı belirtilerek reddedilir. Başka zincirler kalmışken başlangıç noktası ile çıkış noktasının aynı zincir üzerinde olması da buna dahildir.

## Düşük doğruluklu bir modelde

İçe aktarıcının vaat ettiğinden daha kaba içe aktarılan bir STEP modeli, düşük doğruluklu olarak işaretlenir. 3D Pocket cep operasyonu ve 3D Finish yine bu modele göre kontrol edilir; toleransları modelin ne kadar daha kaba olduğuna göre sıkılaştırılır: daha katı olur, asla daha gevşek olmaz. Fazlalık bir toleransın tamamını tükettiğinde (3D Finish için kendi Cusp height değeri), post işlemci operasyonu reddeder: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (model doğrulanamayacak kadar kaba içe aktarılmış; daha büyük bir STEP facet bütçesiyle yeniden içe aktarın). Deburr çapak alma kontrolleri henüz bu fazlalığı okumaz; bu nedenle operasyon her düşük doğruluklu modelde reddedilir: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (bu tür bir operasyon bu modele göre doğrulanamaz; daha büyük bir STEP facet bütçesiyle yeniden içe aktarın).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

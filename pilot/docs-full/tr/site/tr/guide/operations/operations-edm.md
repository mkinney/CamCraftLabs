+++
title = "Tel ve dalma EDM"
description = "Wire Contour (tel kontur), Sinker Burn ve Sinker Side Burn operasyonları: gerektirdikleri EDM tezgahı ve koşulları, ayarları ve varsayılan değerleri ile en sık karşılaşacağınız redler."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki EDM türleri için başvuru sayfasıdır: **Wire EDM** grubundaki tek tür olan **Wire Contour** ile **Sinker EDM** grubundaki iki tür olan **Sinker Burn** ve **Sinker Side Burn** (başlığı **Side Burn**). Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okuma](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm cinsindendir (inç belgesinde inç); ilerleme hızları mm/min cinsindendir. Önce tel türleri gelir; dalma erozyon türleri [Sinker EDM](#sinker-edm) bölümünden itibaren anlatılır.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Tel erozyon (Wire EDM): tezgah, tel ve post işlemci

**Bir tel erozyon tezgahı.** Wire Contour kontur operasyonu, makine dosyası `wire_edm` türünü bildiren bir bağlama gerektirir. Kütüphanede **Sodick ALC400G** bulunur; eksen hareket mesafesi ve koni sınırı belirtilmiştir. Ayrıca örnek bir başlangıç kümesiyle gelir: üç koşul, kılavuz yükseklikleri ve otomatik tel takma (aşağıdaki **Koşullar** bölümüne bakın). Örnekler, ilk Wire Contour operasyonunun oluşturulup post işleminden geçirilmesini sağlar. Bunlar Sodick değerleri değildir: kesim yapmadan önce değiştirin. Başka bir tezgah için kendi verilerini içeren bir dosya sağlayın (anahtarlar [Makine türleri](@/guide/check-and-post/machines.md) sayfasındadır). **Wire EDM** şerit grubu yalnızca böyle bir tezgah takılıyken görünür. Diğer tüm tezgahlarda operasyon reddedilir ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (Wire Contour operasyonu tel erozyon işidir; önce bir tel erozyon tezgahı takın)); tel erozyon tezgahı da başka hiçbir türü kabul etmez ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (tel erozyon tezgahı yalnızca tel erozyon operasyonlarını keser)).

**Kütüphane aleti yoktur.** Tel, alet kütüphanesinden bir alet değildir: çapı ve kıvılcım aralığı tezgahın EDM **koşulundan** gelir; her ikisinin de tek kaynağı budur. Bir alet adı belirten operasyon reddedilir ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (Wire Contour kontur operasyonu kütüphane aleti takmaz; tel, tezgahın EDM koşuludur; alet alanını boş bırakın)).

**Koşullar.** Makine dosyası koşullarını `edm.conditions` altında listeler; her birinde, tezgahınızın el kitabından alınan bir `id` ve tel kesim için bir `gap` (taraf başına) ile bir `wire_diameter` bulunur. CamCraft yalnızca bu iki sayıyı okur; güç ve yıkama kumandada kalır, kumanda bunları koşulun kimliğine göre seçer.

**Sodick ALC400G** dosyası, 0.25 mm tel için üç örnek koşulla gelir: `C110` (kaba, aralık 0.04 mm), `C120` (sıyırma, aralık 0.02 mm) ve `C130` (finiş, aralık 0.01 mm). Her birinde "EXAMPLE - not a Sodick figure" (örnektir, Sodick değeri değildir) notu vardır. Dosya ayrıca örnek kılavuz yüksekliklerini (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) ve `edm.awt: true` ayarını belirtir; bu nedenle Sodick post işlemcisi T91 / T90 yazar. Örnekleri değiştirmek için:

1. `sodick-alc400g.mch` dosyasını kopyalayın ve kopyaya kendi model adınızı verin.
2. `edm.conditions` içinde, kumandanızın tablosundaki her koşul için bir satır yazın: C numarasını `id` olarak, taraf başına kıvılcım aralığını `gap` olarak ve telini `wire_diameter` olarak.
3. Tablonuzda bulunmayan örnek satırları silin.
4. `edm.lower_guide_z` ve `edm.upper_guide_z` değerlerini kendi kılavuz yüksekliklerinize ayarlayın. Tezgahınızda otomatik tel takma ünitesi yoksa `edm.awt` ayarını `false` yapın.
5. Kopyayı bağlamaya takın. Kaldırılmış bir örnek kimliğini belirten operasyon, bu kimliğin adı belirtilerek reddedilir.

**Post işlemi ve kontroller.** Yerleşik **Generic ISO Wire EDM** ve **Sodick Wire EDM (Mark 21)** post işlemcileri tel erozyon tezgahları içindir. Kullanıcıya ait bir `.cps` post işlemcisi `wireEdm = true` bildirebilir; manifesti ve makine desteği post işleminden önce kontrol edilir. [Post işlemi](@/guide/check-and-post/posting.md) sayfasına bakın. Tezgahın EDM kodları ve koşulları gerçek kumandanın el kitabından alınmalıdır. Program; telin kesim genişliğini (kerf), profili, tel takma noktasını, serbest bırakma planını ve belirtilen tezgah sınırlarını kontrol eder. Simulate, tel işlerinde ham parçadan malzeme kaldırmaz: bu işi tel kontrolleri değerlendirir.

Sodick post işlemcisi yalnızca dikey 2 eksenli kesim destekler. Koniyi, 4 eksenli profilleri, desteklenmeyen açı kelimeli hareketleri ve kumanda tarafındaki G41/G42 H kaydı ofsetlerini operasyon adını belirterek reddeder. CamCraft, kumandada ayrıca seçilen bir ofseti değil, kendi oluşturduğu tel merkezi yolunu doğrular. Aynı yol üzerinde ofsetli sıyırma pasoları desteklenmez. Tel erozyon tezgahı makine düzenleyicisinde **Tank** (daldırmalı veya daldırmasız) ve **Flushing** (yüksek veya düşük) değerlerini belirtirse, Sodick post işlemcisi her tel takmadan sonra, koşul kelimesinden önce T94 / T89 ve T84 / T85 yazar; belirtilmezlerse programlanmaz ve kumandada ayarlanır. Tank doldurma, boşaltma, yıkama pompası ve tel sürme kelimeleri hiçbir zaman yazılmaz. Sodick çıktısı gerçek bir kumandada hâlâ doğrulanmamıştır.

<a id="wire-contour"></a>

## Tel kontur

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Bir kalıp (die) profilinin çevresinde, başlangıç deliğinden itibaren tel hareketinin üstten görünümü.](../../../operation-paths.svg#WireContour)

**Kullanım amacı:** dikey veya eğik (konik) bir telle iş parçasını boydan boya kateden tek bir profil kesmek. **Kalıp (die)** işleminde açıklık korunur (tel profilin içinde ilerler ve fire göbek düşer); **zımba (punch)** işleminde parça korunur (tel profilin dışında ilerler). Kesim bir başlangıç deliğinden başlar, doğrudan yola girer, profilin çevresini saat yönünün tersine bir kez dolaşır ve geldiği yoldan geri çıkar.

**Seçimler:** Geometry sekmesinde, kesilecek tek kapalı profil. Seçim yapılmazsa modelin boydan boya siluetini keser; bu siluet o durumda tek bir ana hat olmalıdır. Açık bir kesip ayırma işlemi, iki ucu da ham parça kenarına ulaşan tek bir açık hat ile **Left** veya **Right** tarafını kullanır. **Run-out clearance**, tel takma noktasının ve çıkış ucunun ham parçanın ne kadar ötesinde duracağını belirtir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Taraf | Die - tel profilin içinde ilerler; veya Punch - tel profilin dışında ilerler |
| Geometri | Başlangıç deliği belirtilmiş | kapalı |
| Geometri | Başlangıç deliği X / Başlangıç deliği Y | İlk işaretlendiğinde 0 / 0 |
| Geometri | Tel yarıçapında keskin iç köşeler | varsayılan olarak kapalı |
| Geometri | Koni açısı | 0 derece (dikey) |
| Geometri | 4 eksen (üst ve alt profiller) | kapalı |
| Yükseklikler | İş parçasının üstü | modelin üstü |
| Yükseklikler | İş parçasının altı | modelin altı |
| Paso sayısı | Koşul | (seçim yok) |

Lead in / Lead out (giriş / çıkış yolu) sekmesi ve Feeds (ilerleme) sekmesi yoktur: giriş yolu, başlangıç deliğinden gelen düz çizgidir ve kesme hızını kumandanın jeneratörü koşula göre belirler.

**Kesim yarığı.** Takım yolu telin merkezidir: belirttiğiniz tarafta, profilden tel yarıçapı + kıvılcım aralığı kadar uzakta durur. Taraf hiçbir zaman geometriden tahmin edilmez. Oluşturulan yolun notlarında taraf, ofset ve ofsetin iki bileşeni, kesim yarığı genişliği (ofsetin iki katı) ve başlangıç deliği belirtilir.

**Düzeltme.** Wire Contour işleminde bir düzeltme modu vardır: bilgisayar, kumanda veya aşınma. Bilgisayar düzeltmesinde post işlemci, tel merkezinin yolunu yazar. Kumanda düzeltmesinde, bunu destekleyen bir post işlemci (Sodick LN2W post işlemcisi) parça konturunu yazar ve tel ofsetini G41 / G42 altında kumandanın uygulamasını sağlar. Tel kuralları her modda yine tel merkezinin yolunu değerlendirir. Kumanda ofsetini yazamayan bir post işlemci bunu reddeder ve reddettiği şeyi adıyla belirtir.

**Kılavuz erişimi.** Orijini parçanın alt yüzünde olan bir parça, alt kılavuz Z0 konumundayken post işlemden geçer. Kılavuz erişimi kontrolü, kayan nokta yuvarlama hatasını boşluk olarak okumaz ve mesajlarında hiçbir zaman "-0.000" yazmaz.

**Başlangıç deliği.** X ve Y değerlerini yazın; görünüm penceresinden seçilmez. Dişi kalıpta bu, profilin içinde, düşecek atık parçadaki bir deliktir; zımbada ise profilin dışındaki bir delik veya ham parçanın kenarıdır. Her iki durumda da profilden, kesim yarığı ofsetinden daha uzakta durmalıdır.

**Yükseklikler.** İş parçasından boydan boya tek paso. Profil üst yüzeyde okunur ve yol alt düzlemde programlanır; alt düzlem, üst yüzeyin altında olmalıdır.

**Koşul.** Koşul listesi, bağlanan makinenin bildirdiği koşulları sunar. Makinenin artık bildirmediği bir koşul, siz başka bir koşul seçene kadar "... (not stated by the machine)" (makine tarafından bildirilmiyor) olarak gösterilmeye devam eder.

**Pasolar ve parçanın serbest kalması.** **Add skim** kaba kesimden sonra bir paso ekler. Her ince pasonun koşulunu, ters yön işaretini ve listedeki sırasını seçin. Bu sırayı değiştirmek için taşıma ve kaldırma düğmelerini kullanın. İnce pasolar koni, 4 eksen, tutma köprüleri veya cebin tamamen yakılması ile birlikte kullanılamaz. **Freed piece captured** seçeneği, serbest kalan parçayı bir yakalayıcının, mıknatısın veya makinenin tutma düzeninin yakaladığını belirtir. Bunun yerine **Hold with tabs** seçeneği kullanılırsa sayı, genişlik, profil üzerindeki konumlar ve **Tab cut-off condition** açıkça belirtilmelidir. **Burn out the pocket (no core)** seçeneği iç kısmı ofset halkalarıyla yok eder; **Wall clearance** değeri en az kesim yarığı ofseti kadar olmalıdır. Eksik bir serbest bırakma planı reddedilir.

**Closing overlap** (kapalı profiller), çıkış yolundan önce kesimi birleşme noktasının ötesine belirtilen uzunluk kadar sürdürür; böylece başlangıçta iz kalmaz. İnce paso da aynı bindirmeyi kullanır. Bu bindirme, tutma köprüleriyle birlikte, açık bir yolda ve negatif uzunlukta reddedilir. Açık bir yolda **Centre** tarafı, yolun çizgisi boyunca bir yarık keser: kesim yarığı iki tarafı da yakar ve hiçbir taraf korunmaz. İnce pasolar açık yollarda da çalışır. Her ince paso, yolun başlangıç ucundaki boşluktan yeniden girer. Açık bir yolda ters yönlü ince paso reddedilir ve ret mesajında adıyla belirtilir.

**Koni.** Pozitif **Taper angle** profili üst düzlemden aşağıya doğru genişletir; negatif değer daraltır. Makine bir en büyük koni açısı bildirmelidir. `edm.max_taper_deg` eksikse, açı bu değeri aşıyorsa veya bir U/V makinesinde kılavuz düzlemleri yoksa, sıfırdan farklı bir koni ayarlamak Apply sırasında reddedilir. U/V makineleri kendi kılavuz geometrisini kullanır. Açı sözcüğü kullanan kumandalar ise `edm.taper_angle` içinde pozitif açı yönünün ve köşe kuralının açıkça belirtilmesini, ayrıca koni kodlarını gerektirir. CamCraft `mitre` ve `cone` köşe kurallarını modeller. Bu kurallardan ikincisi kullanılırken bir köşeye denk gelen giriş yolu reddedilir; başlangıç deliğini taşıyın. Açı sözcüğü kullanan bir kumanda, birbirinden farklı üst ve alt profilleri kesemez.

**4 eksenli profiller.** Üst düzlemde bir üst profil ve alt düzlemde bir alt profil seçin. Yay uzunluğuna göre eşlemeyi veya **By sync points** seçeneğini seçin ve **Twist tolerance** değerini ayarlayın. Senkron çiftleri yazılabilir veya **Pick sync points in the viewport** ile toplanabilir: önce üst profilde bir köşe noktasına, ardından alt profilde bir köşe noktasına tıklayın. **Apply** çiftleri kaydeder. Bir yelpaze, diğer uç nokta profilin bir bölümü boyunca ilerlerken bir uç noktayı sabit tutabilir. Çapraz çift sırası, özdeş doğrultman çizgileri ve bir uç noktadaki belirsiz tam tur reddedilir. Ayrı açık yollar birleştirilerek profil oluşturulmaz; bir yüz veya tek bir kapalı kenar zinciri seçin.

İki profilin birbirine göre döndüğü yerlerde düz bir tel, aralarındaki yüzeyin içinde yatamaz: burulma toleransına kadar uzakta durur. **Stand off** bunun nerede olacağını belirler. **Only where the surface twists** (varsayılan) her düz bölümü tam ölçüsünde keser ve teli yalnızca burulmada uzakta tutar. **The same all round** her bölümü, en kötü durumdaki bölümün gerektirdiği kadar uzakta tutar. Toleranstan fazlasını gerektiren bir burulma, bulunduğu yerde reddedilir.

**Verify tolerance.** Post işlemden önceki kontrol, modelin fasetlerini okur. Loft ile oluşturulmuş bir modelin fasetleri, gerçek yüzeyinden, modelin fasetlendiği kiriş toleransı kadar dışarıda durabilir; bu nedenle doğru bir 4 eksenli kesim, birkaç mikronluk fazla kesme (parçaya dalma) olarak okunabilir. Bu toleransı kesimin **Verify tolerance** değeri olarak belirtin: kontrol, kesim yarığının fasetlere en fazla o kadar girmesine izin verir ve rapor, geçmesine izin verdiği en derin değeri bildirir. 0 (varsayılan), fasetleri olduğu gibi kontrol eder. Fazla kesme, hangi yükseklikte olursa olsun her zaman en derin değer belirtilerek reddedilir; böylece bunun modelin toleransından kaynaklanıp kaynaklanmadığını görebilirsiniz. Değer, kesim yarığı ofsetinden küçük ve en fazla 0.25 mm olmalıdır.

**Taper angle** içeren bir kesim, içe aktarıcının kendi garanti ettiği 0.005 mm kiriş toleransına göre değerlendirilir. Düşük doğrulukla içe aktarılmış bir model bu toleransı hiçbir zaman genişletmez: kaba bir model kontrolü gevşetmez, daha sıkı yapar. CamCraft'ın doğruluğunu bilmediği bir model (CamCraft ağ doğruluğunu kaydetmeye başlamadan önce kaydedilmiş bir proje), modelin adını belirten bir mesajla reddedilir; kontrole bilinen bir doğruluk sağlamak için modeli yeniden içe aktarın.

**İç köşeler.** **Geometry** sekmesinde **Sharp inside corners at the wire radius** varsayılan olarak kapalıdır: kesim yarığının erişemediği bir köşe, yiv veya boğaz reddedilir. Bunu yalnızca telin kendi köşe radyüsü kabul edilebilir olduğunda açın. Yol, keskin bir iç köşede tel yarıçapı + kıvılcım aralığını korur ve notlarında kesilmeden kalan en büyük artığı ve konumunu belirtir. Örneğin, 0.02 mm kıvılcım aralığına sahip 0.25 mm'lik bir tel, 0.145 mm köşe radyüsü bırakır. İzin verilen bu sınır, 60 derece veya daha büyük keskin köşeleri kabul eder; rastgele dar yivleri veya dar açılı köşeleri kabul etmez. "even with sharp inside corners stated" (keskin iç köşeler belirtilmiş olsa bile) diyen bir ret, artığın tel yarıçapı + aralık değerini aştığı anlamına gelir. Köşeyi en az 60 dereceye açın, modelde yuvarlatın veya daha ince telli bir koşul seçin.

Not, dar çentikleri de belirtir: tel yarıçapı + aralık değerinin iki katından dar olan sığ bir çentik veya yiv kesilmeden kalır ve not bunu bu genişlikle birlikte bildirir. İnce pasolar kullanıldığında not, son pasonun ne bıraktığını verir, çünkü hiçbir paso profile son pasodan daha yakın durmaz; not "(after the last pass, skim N)" (son pasodan sonra, ince paso N) ile biter ve kaba pasonun notunun yerini alır.

<a id="agie-wire-edm-agievision"></a>

## Agie Tel Erozyon (AgieVision)

**AGIECUT Classic 2S (template)** makinesini bağlayın ve kurulu makineye göre yapılandırın. Makinenin **EDM** ayarlarında, soğuk iş kalıp çeliği (malzeme 0001) ve Berco Cut 0.25 mm tel için `AGIE_QN2` kaba koşulunu ekleyin. Önizleme aralığını 0.005 mm olarak ayarlayın. 350 × 250 mm XY açıklığının içinde kalan dikdörtgen bir ham parça kullanın; ilk, döndürülmemiş iş orijini ham parçanın üst yüzeyinde olsun. Önizleme aralığı, teli CamCraft içinde konumlandırır. Kumanda, nominal konturu ofsetlemek için kendi teknolojisini kullanır.

Dikey bir **Wire Contour** oluşturun ve **Post** bölümünde **Agie Tel Erozyon (AgieVision)** seçin. **One program** seçeneğini ve yeni bir iş dizini seçin. **Separation cut length (mm)** değerini kapalı kesimler için 1.0, açık bir kesip ayırma için 0 olarak ayarlayın. İş, sıfır erozyon adımıyla açılır. ISO, SBR ve SBL dosyalarını bir arada tutun. Geçerli kaliteyi gözden geçirin ve kumandada uygun TECCUT teknolojisini atayın. Kesmeden önce FORMALCHECK ve GRAFICHECK içinde gerçek iş sıfırını, eksen hareket mesafesini ve ofsetleri kontrol edin. Kapalı kesimlerde, serbest kalan her parçanın ayrılmasını ve desteklenmesini kontrol edin.

### QN2 ham parça kalınlığı ve ofsetler

Modellenmiş bir zımba için QN2, aşağıdaki ölçülmüş ham parça kalınlıklarını kabul eder. Dişi kalıp, düz kesip ayırma, iki zımbalı grup ve DXF yay zımbasının her biri 20 mm ham parça gerektirir. Tablodaki ölçüler milimetre cinsindendir.

| Ham parça kalınlığı | Kaba | Düzeltme 1 | Düzeltme 2 | Düzeltme 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft, köşeleri kontrol etmek için seçilen kalınlığın ölçülmüş kaba paso ofsetini kullanır. Düz yüz payı tel yarıçapını içerir ve bu kalınlıklarda yukarı doğru 0.4 mm değerine yuvarlanır. Keskin dış köşeler daha fazla yer gerektirebilir. Post işlemci, tabloda bulunmayan kalınlıkları reddeder.

### İç köşeli modellenmiş zımba

Uçları ham parça düzlemlerinde düz olan, kapalı ve dikey tek bir katı kullanın. Zımbanın tamamını seçin ve **Side** ayarını **Punch** yapın. **Freed piece captured** seçeneğini onaylayın. 2 mm'lik tel takma deliğinin tamamını ham parçanın içindeki fire bölgesine yerleştirin. Dik giriş yolu, delikten en az 3 mm mesafe ve girişin her iki yanında en az 3 mm düz yüz gerektirir.

Kaba kesim ofseti her nominal köşeye 0.002 mm içinde ulaşıyorsa içe doğru bir çentik kabul edilebilir. CamCraft ayrıca köşe birleşimlerinin her segmente sığdığını ve telin taradığı alanın komşu olmayan yüzeylere değmediğini kontrol eder. Fazla dar bir çentiği veya dış bir yüzeyden engelsiz bir giriş yolu olmayan zımbayı reddeder.

### Dışbükey boydan boya açıklık

**Geometry** üzerinde, 20 mm kalınlığındaki dikey bir plakadaki tek bir dışbükey boydan boya açıklığın üst kenarının tamamını seçin ve **Side** ayarını **Die** yapın. Bağlama düzeni kesilen çekirdek parçayı tutuyorsa **Freed piece captured** seçeneğini onaylayın. CamCraft seçilen kenarı tam yükseklikteki açıklıkla karşılaştırarak kontrol eder ve kör bir tabanı, eksik bir kenarı veya plakanın dış kenarını reddeder.

2 mm tel geçirme deliğinin tamamını açıklığın içine yerleştirin. Giriş yolu, açıklığın içinden düz bir cidara ulaşmalı ve diğer cidarlara değmemelidir. CamCraft parça olarak kalan plakayı ve köşelere erişimi 0.245 mm kaba kesim ofsetiyle kontrol eder. Keskin dik bir köşe erişim kontrolünden geçemez. İş, dişi kalıp tarafını belirtir; bu nedenle kumanda ofseti açıklığın içine doğru uygular.

### Düz açık ayırma kesimi

**Geometry** üzerinde, kesimden sonra parça olarak kalacak (fire olmayan) tam yükseklikli katının, X veya Y eksenine paralel olan ve 20 mm ham parçanın karşılıklı yüzeylerine ulaşan düz bir kenarını seçin. Kesme kanalını (kerf) fire tarafına almak için **Left** veya **Right** seçin ve **Start hole stated** işaretini kaldırın. **Run-out clearance** değerini en fazla 3.6 mm olarak ayarlayın.

**Passes** sekmesinde **Both pieces clamped through all passes** ve **Stock centered in installed XY travel** seçeneklerini onaylayın. Postprosesör kesimi her iki uçta 4 mm boşluğa uzatır ve ayrı giriş ve çıkış noktalarını fire tarafına doğru 3 mm uzağa yerleştirir. Ham parça köşelerini ve eksen hareket mesafesini kaba kesim ofseti ve tel yarıçapıyla kontrol eder. Kurulum, seçilen tarafı ve boşluktaki iki uç noktayı sıfır ayırmayla kaydeder.

### Tek işte iki zımba

Aynı 20 mm ham parça ve aynı kurulum üzerinde iki **Wire Contour** operasyonu kullanın. Her operasyon için farklı bir tam zımba seçin. Aynı teli ve QN2 koşulunu kullanın. Her zımba için tel geçirme deliğini belirtin ve parçanın tutulduğunu onaylayın. Kesim alanları arasında X veya Y boyunca net bir boşluk olmalıdır. Her alan zımbayı, deliğini ve giriş yolunu, en uzaktaki kaba kesim köşesini ve tel yarıçapını içerir. Alanlar iki eksenden hiçbiri boyunca ayrılamıyorsa CamCraft işin tamamını reddeder.

En fazla yedi büyük harf veya rakamdan oluşan ve bir harfle başlayan bir iş adı kullanın. İşte iki ISO nesnesi, bir SBR ve bir SBL bulunur. Kumandada her iş için teknolojiyi atayın ve serbest bırakma sırasını kontrol edin.

### DXF daire veya racetrack (oval pist biçimli) zımba

Bir DXF içe aktarın, ham parçanın üst yüzüne yerleştirin ve tutulan dikey bir **Punch** için **Geometry** üzerinde tek bir kapalı zincir seçin. 20 mm ham parça ve QN2 kullanın. Bir daire için 6 ile 15 mm arasında bir yarıçap ve yatay veya dikey bir radyal giriş yolu gerekir. Bir racetrack için iki eşit teğet yarım daire ve her biri en az 6 mm uzunluğunda, X veya Y eksenine paralel iki düz kenar gerekir. Deliği profilden en az 3 mm uzağa yerleştirin ve racetrack profiline, girişin her iki yanında en az 3 mm düz cidar kalacak şekilde düz bir kenardan girin.

Postprosesör, merkezlerin, yarıçapların ve uç noktaların beş ondalıklı ISO ızgarasında olmasını gerektirir. Kaba kesimin teknik resmin geri kalanına değmediğini ve ham parçanın içinde kaldığını kontrol eder. Önizleme, yayların çevresinde bir çokgen kullanır. AgieVision ISO nesnesi, nominal saat yönünün tersine `G03` yaylarını artımlı `I` ve `J` merkezleriyle yazar.

### Tek bir zımba için CCB035 isteme

Berco Cut 0.25 mm telle 20 mm çelik üzerinde tek bir kapalı çokgen zımba için, aynı 0.005 mm önizleme aralığıyla `AGIE_BERCO_RA035` kaba kesim koşulunu ekleyin ve **Passes** sekmesinde seçin. İş, Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm değerleri ve hız seçeneği etkin olarak **CCB035** ister. Sıfır erozyon adımıyla açılır. Diğer kalınlıklar, dişi kalıp açıklıkları, açık ayırma kesimleri, zımba grupları ve DXF yay zımbaları bu koşulla reddedilir.

Teknolojiyi atamadan önce TECCUT'un `TYPE:VS` gösterdiğini ve `estbca25nsn060b035020` seçeneğini önceden seçtiğini kontrol edin. Beş ofseti sırasıyla kontrol edin: 0.234, 0.189, 0.154, 0.139 ve 0.129 mm. CamCraft, kaba kesim açıklık kontrollerinde ilk ofseti kullanır. Teknoloji veya ofsetler farklıysa durun. Ra 0.35 µm, istenen yüzey kalitesidir.

### Tek bir 40 mm zımba için Cobra Cut D 0.25 mm isteme

Cobra Cut D 0.25 mm telle 40 mm çelik üzerinde tek bir kapalı çokgen zımba için, aynı 0.005 mm önizleme aralığıyla `AGIE_COBRA_RA030` (kalite **CCD030**, Ra 0.30 µm, 4 paso) veya `AGIE_COBRA_RA070` (kalite **CCD070**, Ra 0.70 µm, 3 paso) kaba kesim koşulunu ekleyin. Hem parça hem de iş, Cobra telini belirler. Ofsetleri sırasıyla kontrol edin: CCD030 için 0.250, 0.170, 0.145 ve 0.135 mm; CCD070 için 0.245, 0.165 ve 0.140 mm. Diğer kalınlıklar, dişi kalıp açıklıkları, açık ayırma kesimleri, zımba grupları ve DXF yay zımbaları bu koşullarla reddedilir.

### Classic Cut 2S nominal incelemesi

Tek bir kapalı DXF açıklığından bir inceleme kurulumu oluşturmak için **Setup → Post → Agie nominal inspection** yolunu kullanın. Üst yüzünde iş Z sıfırı bulunan 10 mm'lik bir referans ham parça ve 0.25 mm tel alet kullanın. Açıklığın içine tamamen sığan 3 mm'lik bir tel geçirme deliğinin merkezini belirtin. Kaydedilen operasyonu seçin ve **Export Agie inspection setup** komutunu kullanın.

AgieVision dışa aktarımı nominal geometriyi ve sıfır çalışma adımı içerir. Geometriyi kumandada incelemek için kullanın. CLI ve MCP komutları ile kumandanın kontrol mesajları için [inceleme dışa aktarma prosedürüne](@/guide/automate/mcp.md#agie-nominal-inspection) bakın.

## Wire Contour (tel kontur) ret durumları

**Apply** sırasında veya oluşturma sırasında, koşulla ilgili:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (tel kontur için kurulumunda bir tel erozyon tezgâhı bağlı olmalıdır; tezgâhın EDM koşulları tel çapını ve kıvılcım aralığını belirtir);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (tel kontur bir EDM koşulu belirtmiyor; tezgâhın koşullarından birini seçin) - Passes sekmesinde birini seçin; "it states none - add edm.conditions to the machine file" (hiç koşul belirtmiyor) makine dosyasında hiç koşul listelenmediği anlamına gelir;
- "machine ... states no EDM condition \"...\" (it states ...)" - kimlik (id) makine dosyasında yoktur;
- "machine ...: EDM condition \"...\" states no gap" (veya "no wire_diameter") - eksik sayıyı o koşula ekleyin.

**Generate** sırasında, geometri ve başlangıç deliğiyle ilgili (her biri "wire contour:" (tel kontur) ile başlar):

- "no profile to cut" (kesim için profil yok);
- Die veya Punch tarafı seçilmiş açık bir profil: desteklenen bir açık kesim için Left veya Right kullanın. Birden fazla kapalı profil için ayrı operasyonlar ve başlangıçlar gerekir.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil kendisiyle kesişiyor; tel yolu kendi kesme kanalını geçemez);
- Alanı olmayan bir profil veya kesme kanalının (kerf) izin verdiğinden daha dar bir boğaz, yiv ya da iç köşe: profili düzeltin veya daha ince telli bir koşul kullanın.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (başlangıç deliği belirtilmemiş; kapalı bir profilin kesimi bir tel geçirme noktasından başlar; tel dolu malzemeden geçirilemez) - **Start hole stated** seçeneğini işaretleyin ve X ile Y değerlerini girin;
- Yol üzerinde veya yolun kerf ofseti içinde kalan bir başlangıç deliği: deliği profilden uzaklaştırın. Dişi kalıpta tel, kesilen çekirdek parçanın içinden geçirilir; zımbada ise asıl parça olarak kalacak kısmın dışından geçirilir.
- "the workpiece's bottom (...) does not stand below its top (...)" (çalışma parçasının alt yüzü üst yüzünün altında değil).

Bir yeri adıyla belirten mesaja tıklayarak o yeri görünüme getirebilirsiniz. Diğer mesajlar için [Sorun giderme](@/guide/reference/troubleshooting.md) sayfasına bakın.

<a id="sinker-edm"></a>

## Dalma erozyon (EDM)

Dalma (die-sink) EDM, şekillendirilmiş bir elektrodu Z ekseninde aşağı doğru iş parçasına ilerleterek bir kalıp boşluğu aşındırır; elektrodun yüzeyi, kıvılcım aralığı kadar daha büyük olarak parçaya kopyalanır. CamCraft iki dalma erozyon türü sunar: derinliğe kadar bir dalma olan (tabanda isteğe bağlı yörünge hareketiyle) **Sinker Burn** ve aynı dalmanın ardından bir cidarı dışa iten tek bir yanal hareketin geldiği **Sinker Side Burn**.

**Dalma EDM tezgâhı.** Her iki tür için de makine dosyası `sinker_edm` türünü bildiren bir kurulum gerekir ve bu dosya bir Z ekseni belirtmelidir ("Z axis: required for a sinker EDM machine"). Programla birlikte hiçbir dalma EDM makine dosyası gelmez. **Sinker EDM** şerit grubu yalnızca böyle bir tezgâh bağlandığında görünür. Başka herhangi bir tezgâhta operasyon reddedilir ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first") ve bir dalma EDM tezgâhı frezeleme, tornalama, plazma veya tel erozyon işi kabul etmez.

**Elektrot bir kütüphane aletidir.** Telden farklı olarak elektrot, alet kütüphanesinde **Sinker electrode** türünde bir alettir. Yüzeyi dikdörtgen, keskin köşeli bir blok veya Z boyunca uzatılmış kapalı bir ana hat olabilir. MCP komutu `electrode_from_faces`, yuvarlatılmış cepler, L şekilleri ve döndürülmüş dikdörtgenler dahil olmak üzere kalıp boşluğu yüzeylerinden bir elektrot türetir. Yatay tabanı ve tüm düzlemsel dikey cidarları belirlemek için `list_features` kullanın. Bu seçimleri, bir `undersize` değerini veya bir makine `condition` kimliğini (ikisini birden değil), tutucu `stub` değerini ve `pickup` ofsetini verin. İsteğe bağlı bir `orbit` yarıçapı da elektrot ana hattını küçültür. Yakma kontrolü, koşulun kıvılcım aralığını türetilen yüzeye uygular. Alet sayfasında:

| Alet alanı | Anlamı |
|---|---|
| Elektrot X ölçüsü | yakan yüzeyin X boyunca ölçüsü |
| Elektrot Y ölçüsü | yakan yüzeyin Y boyunca ölçüsü |
| Ağız boyu | elektrodun tutucunun altındaki boyu: tutucusu gömülmeden yakabileceği en büyük derinlik |
| Sap boyu | elektrodun üst yüzeyinden yukarı doğru, kumandanın elektrodu ölçerken esas aldığı referans alma noktasına kadar olan referans alma mesafesi (pickup offset) |

Gövdeden oluşturulan bir elektrotta X ve Y, ana hattın kapladığı ölçülerdir. Proje ve alet kütüphanesi bu ana hattı saklar; eşleşen bir ana hat olmadan bir ölçüyü değiştirmek reddedilir. Alet önizlemesi dikdörtgen olarak kalır, bu nedenle gövdenin gerçek kesitini göstermez.

Elektrot mil döndürmez; bu nedenle devri (rpm) 0'dır ve köşe radyüsü yoktur. Alet aksini belirtirse reddedilir:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)";
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size";
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled".

Bir dalma erozyon operasyonuna yalnızca dalma erozyon elektrodu takılır ve başka hiçbir operasyon türüne bu elektrot takılmaz: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" veya "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode".

**Koşullar.** Makine dosyası, tel erozyonda olduğu gibi, koşullarını `edm.conditions` altında listeler. Bir dalma erozyon koşulu bir `gap` (kenar başına kıvılcım aralığı, 0'dan büyük ve en fazla 0.5 mm) belirtir ve bir `undersize` (istediği kenar başına elektrot küçültme miktarı, en fazla 1 mm, kıvılcım aralığından küçük değil) belirtebilir; asla bir `wire_diameter` belirtmez ("wire_diameter is a wire field; this is a sinker EDM machine"). Yakma yalnızca kıvılcım aralığını okur: elektrot ucu yakma tabanının o kadar üzerinde durur.

**Yörüngeler.** Bir Sinker Burn tabanda yörünge hareketi yapabilir. Makine dosyası, kumandasının hangi desenleri sunduğunu `edm.orbits` altında (her biri bir `kind` - `circular`, `vector` veya `planetary` - ve kumandanın bunun için kendi `word` değeri) ve izin verdiği en büyük yörünge yarıçapını `edm.max_orbit_radius` ile belirtir. Hiçbiri varsayılmaz: yörünge listelemeyen bir makine hiçbir yörünge kabul etmez, en büyük değer belirtmeyen bir makine de hiçbir yörünge kabul etmez.

**Post işlemi.** "Sinker EDM (ISO)" post işlemcisi dalma erozyon tezgâhına hizmet eder ve bunu yapan tek post işlemcidir: diğer her post işlemci "... does not serve ..., a sinker EDM machine" mesajıyla durur. Hareket sözcüklerini kendisi yazar ve her EDM kodunu makine dosyasının `edm.codes` bölümünden alır: birim sözcüğü (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, isteğe bağlı olarak `{f}`) ve `end`. Makinenin belirtmediği bir kod post işlemciyi durdurur ve mesaj o kodun adını verir. Düz bir Sinker Burn operasyonunu yazar; Sinker Side Burn için ise eksene paralel yanal ilerlemeler yazar. Yanal ilerleme sabit bir Z değerini ve pozitif bir ilerleme hızını korumalıdır. Makine `edm.codes.side` kodunu `{x}`, `{y}`, `{z}` ve `{f}` ile birlikte sağlamalıdır. Program çözünürlüğünün altındaki bir yanal hareket reddedilir. Makinenin `edm.conditions` listesinde bulunmayan bir koşul reddedilir; yörünge hareketi de her durumda reddedilir; mesaj reddedilen öğenin adını belirtir. Gerçek bir EDM kumandasında denenmemiştir.

**Doğrulama.** Program değerlendirmesi, her harekette ham parçada elektrodun kıvılcım aralığı kadar büyütülmüş yüzüyle kesim yapar. Gövdeden oluşturulan bir elektrot gerçek ana hattını, dikdörtgen bir elektrot ise kutusunu kullanır. Ham parça görünümü henüz bir dalma erozyon elektrodu çizmez ve bunu bildirir: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Örnek vakalar**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Bir boşluğa dalan ve geri çekilen bir elektrodun yandan görünüşü.](../../../operation-paths.svg#SinkerBurn)

**Kullanım amacı:** elektrodun yüzünün şeklindeki bir boşluğu Z boyunca düz aşağı yakmak. Elektrot hızlı hareketle yakma noktasının üzerindeki yaklaşma düzlemine gider, ilerleme hızıyla yakma derinliğine iner (ucu yakma tabanının bir kıvılcım aralığı üzerindedir), isteğe bağlı olarak boşluğu yana doğru genişletmek için orada yörünge hareketi yapar ve hızlı hareketle tekrar yukarı çıkar. Bunu, bir frezeleme takımının erişemeyeceği kör bir boşluk, nervür veya ayrıntı için seçin; bir operasyon, tek bir noktada tek bir dalmadır.

**Seçimler:** yakma noktası X ve Y olarak yazılır; bu, elektrodun yüzünün merkezidir. Bir yörüngenin ayrıca X ve Y koordinatları yazılan isteğe bağlı **Orbit start stated** ve **Orbit exit stated** satırları vardır. Bir Sinker Side Burn operasyonunun **Side move start stated** ve **Side move exit stated** satırları vardır. Bunlar yazılan noktalardır, görüntü alanından yapılan seçimler değildir. Yörüngesiz düz bir dalma, başlangıç veya çıkış noktası almaz.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Yakma X konumu / Yakma Y konumu | 0 / 0 |
| Geometri | EDM koşulu | (boş) - makinenin koşul kimliğini yazın |
| Yükseklikler | Yaklaşma düzlemi | taslağın güvenlik mesafesi düzlemi |
| Yükseklikler | İş parçası üstü | modelin üstü |
| Yükseklikler | Boşluk tabanı referansı | modelin altı |
| Paso sayısı | Derinlik referansı | İş parçası üstü (aşağı doğru derinlik); veya Boşluk tabanı (yukarı doğru bırakılan mesafe); veya Elektrot ucu (yaklaşma düzleminden aşağı doğru) |
| Paso sayısı | Derinlik | 5 mm |
| Paso sayısı | Görünümü döndürme | Yok (düz dalma); veya Dairesel, Vektör, Gezegen |
| Paso sayısı | Yörünge yarıçapı | Bir desen ilk kez seçildiğinde 0.1 mm |
| Paso sayısı | Vektörler (yalnızca Vektör) | 4, 1 ile 72 arasında |
| Paso sayısı | Turlar (yalnızca Gezegen) | 1, 1 ile 20 arasında |
| İlerleme hızları | Servo ilerleme hızı | 50 mm/min |

Lead in / Lead out sekmesi yoktur: elektrot düz aşağı girer.

**Derinlik.** Derinlik, seçtiğiniz referanstan okunur: iş parçası üstünden aşağı doğru, boşluk tabanı referansından yukarı doğru (onun üzerinde bırakılan bir mesafe; 0 tam ona kadar yakar) veya yaklaşma düzleminden aşağı doğru. Hangisini seçerseniz seçin, yakma tabanı boşluk tabanı referansını veya modelin en alt noktasını geçemez ve iş parçası üstünün altında olmalıdır.

**Yörünge.** Dairesel yörünge, yakma tabanında yörünge yarıçapındaki bir daireyi bir kez dolaşır; vektör yörüngesi, verilen sayıda eşit aralıklı yön boyunca dışarı gidip geri döner; gezegen yörüngesi, verilen tur sayısı boyunca spiral çizerek dışarı açılır ve ardından daireyi dolaşır. Her biri geri çekmeden önce merkeze döner. Desen, makinenin listelediği bir desen olmalı ve yarıçap makinenin en büyük değeri içinde kalmalıdır.

Oluşturulan takım yolunun notları derinliği ve referansı, yakma tabanı ve uç Z değerlerini, kıvılcım aralığını ve boşluk tabanı referansını, ayrıca yörüngenin desenini, yarıçapını ve hareket sayısını verir.

**Kaba ve finiş ölçülendirme.** **Electrode pass** ile Tek elektrot, Kaba (küçültülmüş) veya Finiş (tam ölçüde) seçilir. Kaba ve Finiş ayrıca **Finished cavity X/Y** değerini belirtir. Koşulun küçültme miktarı elektrodun ölçüsünü belirler. Ölçü kontrolü, kıvılcım aralığı ile XY yörünge yarıçapının toplamının iki katını içerir. Kaba elektrot bitmiş boşluğun içinde kalmalıdır; finiş elektrodu boşluğun ölçüsüne ulaşmalıdır. Ucun tabandan durma mesafesi, küçültme miktarı eksi yörünge yarıçapıdır. Bir finiş vektör yörüngesinin dört cidarın tümüne ulaşması için dörde bölünebilen bir yön sayısı gerekir. Fazla yakan veya finişi eksik bırakan bir yörünge reddedilir.

**Katmanlar ve aşınma.** **Layer step** dalmayı katmanlara bölebilir. **Measured wear** ve **Measured over**, yakılan derinlik boyunca kaybedilen boyu belirtir. Her iki değer birlikte gereklidir. Ölçülen aşınma, koşulun aşınma oranına göre önceliklidir; ikisi de yoksa yakma düzeltmesiz yapılır. Takım yolu notları oranı, katman adımını, komut verilen en derin uç konumunu ve kalan elektrot boyunu belirtir. Düzeltme yine de taban ve elektrot boyu kontrollerine uyar.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Örnek vakalar**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Dalan, bir cidara doğru hareket eden ve geri dönen bir elektrodun yandan görünüşü.](../../../operation-paths.svg#SinkerSideBurn)

**Kullanım amacı:** dalmadan sonra, yakılmış bir boşluğun bir cidarını küçük bir miktar dışarı taşımak. Elektrot Sinker Burn operasyonundaki gibi dalar, ardından belirttiğiniz miktar kadar bir eksen boyunca yana doğru ilerler, merkeze geri gelir ve hızlı hareketle yukarı çıkar. Bunu, küçük ölçülü yapılmış bir elektrotla bir boşluğun bir tarafına finiş işlemi yapmak veya o tarafı ölçüye getirmek için seçin; her yanda eşit bir büyütme için bunun yerine bir Sinker Burn operasyonunda yörünge kullanın.

Geometry, Heights ve Feeds sekmeleri ile Passes üzerindeki **Depth from** ve **Depth**, aynı varsayılan değerlerle Sinker Burn operasyonundakilerdir. Passes, yörüngenin yerine şunları içerir:

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Paso sayısı | Yakılacak cidar | +X cidarı; veya -X cidarı, +Y cidarı, -Y cidarı |
| Paso sayısı | Cidarın hareket miktarı | 0.1 mm |
| Paso sayısı | Elektrot küçültme miktarı | 0.2 mm (kenar başına) |

**İzin verilen hareket payı.** Elektrot, bitmiş boşluktan her yanda küçültme miktarı kadar küçüktür; kıvılcım aralığı bunun bir kısmını zaten kullanır. Bu nedenle cidar en fazla, küçültme miktarından koşulun kıvılcım aralığı çıkarılarak bulunan değer kadar hareket edebilir. Daha büyük bir hareket parçanın içine doğru yakar ve reddedilir; mesaj bu hareketi adıyla belirtir ve hareket sizin yerinize asla kısaltılmaz. Başlangıç sayıları düzenlenecek bir taslaktır, makineniz için geçerli değerler değildir.

Oluşturulan takım yolunun notları hareketi ve cidarını, yakma Z ve uç Z değerlerini, küçültme miktarını, kıvılcım aralığını ve kalan hareket payını verir.

Side Burn ayrıca **Layer step**, **Measured wear** ve **Measured over** sunar. Yalnızca ölçülen eksenel aşınma uygulanır; koşulun aşınma oranı tek başına bir yan yakmayı düzeltmez. Yanal hareket ve geri dönüş, düzeltilmiş son uç konumunda yapılır. Yan aşınma yanal hareketi uzatmaz.

## Dalma erozyon retleri

**Apply** sırasında veya oluşturma sırasında, bir yan yakmanın sayılarıyla ilgili olanlar (her biri "sinker side burn:" ile başlar):

- "a lateral amount of ... moves no wall - state a positive, finite amount";
- "an electrode undersize of ... per side is not a finite, non-negative number";
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side";
- bir koşul adı verildiğinde, ayrıca aşağıda Generate altında listelenen koşul ve hareket payı retleri.

**Generate** sırasında, makine ve koşulla ilgili olanlar (yan yakmanınkiler "Sinker Side Burn" der):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ...";
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn bir EDM koşulu belirtmiyor - makinenin koşullarından birini belirtin; elektrodun konumunu koşulun kıvılcım aralığı belirler) - Geometry sekmesine bir koşul yazın;
- "machine ... states no EDM section, so no condition \"...\"" (makine bir EDM bölümü belirtmiyor, bu nedenle koşul yok) - makine dosyasına `conditions` içeren bir `edm` bölümü ekleyin;
- "machine ... states no EDM condition \"...\"" (makine bu EDM koşulunu belirtmiyor) - bu kimlik makine dosyasında yok;
- "machine ...: EDM condition \"...\" states no gap" (EDM koşulu kıvılcım aralığı belirtmiyor) - kıvılcım aralığını o koşula ekleyin.

Yörünge hakkında (yalnızca Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (makine edm.orbits altında bu yörüngeyi listelemiyor - yörüngesiz yakın ya da makinenin sunduğu bir deseni seçin);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (makine maksimum yörünge yarıçapı belirtmiyor - yörünge buna göre kontrol edilemez);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (yörünge yarıçapı makinenin maksimum yörünge yarıçapını aşıyor);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (bu yarıçaptaki yörünge hiçbir hareket oluşturmaz - pozitif bir yarıçap belirtin).

Derinlik ve elektrot hakkında (her biri "sinker burn:" ile başlar):

- "a depth of ... from the ... burns nothing - state a positive depth" (bu derinlik hiçbir şey yakmaz - pozitif bir derinlik belirtin);
- "the servo feed ... must be positive" (servo ilerlemesi pozitif olmalıdır);
- "the cavity floor datum (...) stands above the work top (...)" (kalıp boşluğu taban referansı, iş parçasının üst yüzeyinin üzerinde);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (derinlik, kalıp boşluğu taban referansının ötesine ulaşıyor) - daha az derin yakın ya da kalıp boşluğu gerçekten daha derine iniyorsa referansı aşağı alın;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (derinlik, modelin tabanının ötesine ulaşıyor);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (yakma tabanı iş parçasına girmiyor);
- "the approach plane Z ... must stand above the work top Z ..." (yaklaşma düzlemi, iş parçasının üst yüzeyinin üzerinde olmalıdır) - Heights sekmesinde yaklaşma düzlemini yükseltin;
- Yakma derinliği kadar büyük bir kıvılcım aralığı: elektrodun iş parçasına girmesi için daha derin yakın ya da daha küçük bir aralık seçin.
- Elektrot uzunluğundan daha derin bir yakma: tutucunun iş parçasının üzerinde kalması için daha uzun bir elektrot kullanın ya da daha az derin yakın.

Yan yakmada izin verilen hareket miktarı hakkında (her biri "sinker side burn:" ile başlar):

- Elektrot küçültme miktarından büyük bir kıvılcım aralığı: aralığı küçültme miktarını aşmayan bir koşul seçin.
- Küçültme miktarı eksi kıvılcım aralığından büyük bir hareket: cidarı daha az hareket ettirin ya da daha fazla küçültülmüş bir elektrot kullanın.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn tek bir eksen boyunca hareket eder - yörünge almaz; yörünge için Sinker Burn kullanın).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

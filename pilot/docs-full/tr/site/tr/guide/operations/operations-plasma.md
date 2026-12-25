+++
title = "Plazma kesimi"
description = "Plasma Profile operasyonu: kerf, kesim yönü, giriş ve çıkış yolları, küçük delikler, gerektirdiği plazma tablası ve post işlemci ile en sık karşılaşacağınız retler."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki **Plasma** grubunda bulunan **Plasma Profile** ve **Center Punch** için başvuru sayfasıdır. Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okumak](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm (inç belgesinde inç), ilerlemeler mm/min (in/min) olarak verilir.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

## Makine, alet ve post işlemci

**Plazma tablası.** Plasma Profile, makinesi plazma tablası olan bir bağlama gerektirir; örneğin yerleşik **Tormach 1300PL**. Freze, torna veya torna-freze (döner aletli) makine reddedilir ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Plazma tablası da başka hiçbir operasyon türünü kabul etmez; yalnızca plazma kesim operasyonlarını alır ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Torç.** Alet bir plazma torcudur ve çapı kerf genişliğidir. Başka her şey reddedilir ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); torç için mil devri (rpm) belirtilmez ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Plazma postu.** **Tormach PathPilot Plasma** postu plazma tablalarına, yalnızca onlara hizmet eder. Makine denetimi X/Y eksen hareketini ve ilerlemeyi tablaya göre değerlendirir; mil sözcüğünü, eğik veya döndürülmüş bir hareketi ya da tablanın taşıdığından fazla aleti reddeder. Z, torç kaldırıcısıdır: delme ve kesim yüksekliğini kumanda ayarlar, bu nedenle kesim derinliği ve Z eksen hareketi değerlendirilmez ve 3D ham parça simülasyonu torç için çalışmaz. Boydan boya kesim ise bunun yerine post aşamasındaki denetimde plazma kurallarıyla değerlendirilir (aşağıda).

## Plasma Profile

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Bir delme noktasından giriş yolu ve dış plaka profili boyunca torç hareketinin üstten görünümü.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile bir başlangıç noktası ve bir çıkış noktası alır. Delme, başlangıç noktasına ulaşan giriş yolunun başındadır. Çıkış yolu ve torcun söndürülmesi çıkış noktasındadır. Bir plazma kuralını karşılayamayan seçim, adı belirtilerek reddedilir.

<a id="stored-torch-recipes"></a>

### Kayıtlı torç reçeteleri

Bir plazma torcu, malzemeye ve tam plaka kalınlığına göre kesim verisi reçeteleri saklayabilir. Her reçete kendi kesim ilerlemesini ve kerf değerini belirtir. Ayrıca kesim, delme ve transfer yüksekliklerini, delme gecikmesini, eriyik havuzu atlama yüzdesini ve bekleme süresini, amper değerini, ark gerilimini, delme kapasitesini ve kenardan başlama işaretini de içerebilir. Boş bırakılan isteğe bağlı değerler kumandanın kendi tablosunun kullanılacağı anlamına gelir; hiçbir kesim tablosu değeri sağlanmaz veya tahmin edilmez.

Reçeteler bir proje, bir alet kütüphanesi veya bir MCP alet tanımı yoluyla girilir. Alet düzenleyici bunları korur, ancak henüz bir reçete düzenleyicisi yoktur. **Kayıtlı reçeteler henüz operasyon parametrelerini, takım yollarını veya post çıktısını ayarlamaz.** Operasyonu veya kumanda tablosunu açıkça ayarlamaya devam edin.

Hatalı bir reçete, alet adı belirtilerek reddedilir. Kalınlık, kerf ve ilerleme pozitif olmalıdır. Yinelenen malzeme ve kalınlık girişleri reddedilir. Belirtilen delme kapasitesinden daha kalın bir plaka, kenardan başlama gerektirir. Malzeme tek başına hiçbir zaman bir kalınlık reçetesi seçmez ve en yakın kalınlık kullanılmaz.

### Operasyon ayarları

**Amaç:** düz plakadan parça kesmek: her kontur için bir boydan boya kesim, atık tarafına kerf ötelemesi, yay biçimli giriş/çıkış yolları, parçayı serbest bırakan dış hattan önce delikler ve küçük delikler için merkezden delinen daha yavaş bir kesim.

**Seçimler:** Geometry sekmesinde, kesilecek kapalı konturlar ve açık hatlar. Seçim yapılmazsa modelin boydan boya silüetini keser. Kapalı kontur, kerf hurda tarafında olacak şekilde kesilir; açık hat ise merkez çizgisi üzerinden, kerf tarafı ve giriş/çıkış yolları olmadan kesilir.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Kerf genişliği | Torç: torcun çapı |
| Geometri | Düzeltme | Bilgisayarda (ötelenmiş yol); veya kumandada (G41/G42) |
| Geometri | Yön | Dış CW, delikler CCW; veya Ters: dış CCW, delikler CW |
| Yükseklikler | Güvenlik mesafesi (torç kapalı) | Ham parça üstünün 25 yukarısı |
| Yükseklikler | Plakanın üstü / Plakanın altı | model üstü / model altı |
| Yükseklikler | Delme yüksekliği / Kesim yüksekliği | Kumanda (boş) |
| Paso sayısı | Küçük delik sınırı (altı) | 32 |
| Paso sayısı | Küçük delik ilerlemesi | 65 % |
| Paso sayısı | Aşırı yakma | 0 |
| Paso sayısı | Tutma köprüleriyle tut | kapalı |
| Giriş hareketi / Çıkış hareketi | Giriş yolu uzunluğu / Çıkış yolu uzunluğu | 5 / 3 |
| İlerleme hızları | Kesim ilerlemesi / Delme gecikmesi | AutoFS (boş: kumandanın malzeme tablosu) |

**Kerf.** Takım yolu torcun merkezidir: torcun yandığı her hareket, atık tarafında parçadan yarım kerf uzakta durur. **In control**, parça dış hattını G41/G42 ile post eder ve ötelemeyi kumandaya bırakır; en az kerf yarıçapı uzunluğunda düz giriş/çıkış yolları gerektirir.

**Yön.** Varsayılan ayar dış konturları saat yönünde, delikleri saat yönünün tersine keser; böylece arkın dik kenarı parçada, pahlı kenarı ise hurdada kalır. **Reversed** ikisini de tersine çevirir ve takım yolu bunu belirtir.

**Giriş/çıkış yolları.** Hurda tarafında yaylardır. Parçanın yanında yeri olmayan bir giriş/çıkış yolu kısaltılır ve takım yolu bunu belirtir ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Yer, giriş/çıkış yolunun tamamı boyunca kiriş kiriş sınanır; böylece yolun iki noktası arasındaki ince bir komşu parçanın üzerinden asla geçilmez: yol kısaltılır veya hiçbir uzunluk sığmıyorsa adı belirtilerek reddedilir. Aynı sınama su jeti ve lazer giriş/çıkış yolları, küçük delik giriş yolu ve delme çizgisi için de geçerlidir.

**Küçük delikler.** Çapı **Small hole below** değerinin altında veya plaka kalınlığının 1.5x katından küçük olan bir delikte giriş, merkezine yakın bir yerden yapılır, çıkış yolu kullanılmaz (bunun yerine **Overburn** başlangıç noktasını geçer) ve delik kesim ilerlemesinin **Small hole feed** değeriyle kesilir.

**Tutma köprüleri.** **Hold with tabs**, bir parçayı plakada tutan **Tab width** genişliğinde kesilmemiş boşluklar bırakır; böylece parça bir ucundan kalkıp torca doğru devrilemez. **Automatic tabs**, belirli sayıda köprüyü veya her aralıkta bir köprüyü, keskin köşelerden uzak durarak her dış konturun çevresine eşit olarak yerleştirir. Aralık verildiğinde iki köprü arasındaki hiçbir kesim bu aralıktan uzun olmaz: bir köprünün köşeden uzaklaştırılması gerekirse CamCraft bir köprü daha ekler. Bir köprü konumu, kendi X, Y noktasına en yakın konturu tutar. Kontur geçersiz kılma ayarı, noktasına en yakın kontura kendi otomatik köprülerini verir veya hiç köprü vermez. Köprülü bir kontur parçalar halinde kesilir: torç her köprüde söner ve köprüden sonra düz giriş/çıkış yollarıyla yeniden ateşlenir. Küçük bir delikteki veya başlangıç ya da çıkış noktası olan bir konturdaki köprü, adı belirtilerek reddedilir. Her kesim parçası, giriş/çıkış yolu geçersiz kılması dahil, konturunun giriş/çıkış yolu uzunluklarını alır; köprünün üzerinden geçecek bir giriş/çıkış yolu stili kesime dik yerleştirilir. Kenardan başlamada her kesim parçası plaka kenarının dışından ayrı olarak başlar ve plaka kenarından hiçbir düz yolun ulaşamadığı bir kesim parçası adı belirtilerek reddedilir.

**Tek bir otomatik köprüyü bastırma.** Bir konturda otomatik köprüler varken Passes sekmesinin köprü satırlarında **Suppress an automatic tab** görünür. Ona bir nokta verin: boşluğunun ortası bu noktaya en yakın olan ve köprü genişliği artı kerf yarıçapı içinde kalan otomatik köprü çıkarılır, diğer köprüler yerlerini korur. **Remove suppressed tab** noktayı geri alır. Hiçbir otomatik köprüyü göstermeyen bir nokta, aynı köprüyü gösteren iki nokta, sonlu olmayan bir nokta ve otomatik köprüsü olmayan bir operasyondaki bastırma, adı belirtilerek reddedilir. MCP `edit_operation`, listeyi `{"tabs": {"suppress": [[x, y]]}}` ile ayarlar ve boş bir listeyle temizler.

**Otomatik köprüleri taşıma.** **Automatic tabs start offset** (Passes sekmesinde, bir konturda otomatik köprüler varken görünür), her konturun ilk otomatik köprüsünü, konturun en uzun kenarının ortasından başlayarak kesimi boyunca saat yönünün tersine bu kadar ilerletir. Diğer köprüler aynı adımla onu izler ve sayı değişmez. Öteleme kontur çevresinde başa sarar ve her köprü yine eskisi gibi keskin köşeden veya elle konan köprüden uzaklaşır. 0 (varsayılan) köprüleri her zamanki yerlerine yerleştirir. Sayı olmayan bir değer, negatif bir değer, 100000 mm üzerinde bir değer ve otomatik köprü yokken verilen bir öteleme, adı belirtilerek reddedilir. MCP `edit_operation` bunu `{"tabs": {"start_offset": 10}}` ile ayarlar.

**Köşe döngüleri ve taşma kesimi.** Kesimi belirtilen açı kadar veya daha fazla döndüren her dış köşeye, hurda içinde üçgen veya yay biçiminde bir döngü eklenebilir: kesim köşeyi geçip düz devam eder, hurda içinde döner ve bir sonraki kenara geri gelir; böylece torç köşede yavaşlamaz ve parça üzerinde beklemez. **Taşma kesimi**, her kapalı konturu başlangıç noktasının ötesine kadar kesmeyi sürdürür; çıkış yolu taşma kesiminin sonundan ayrılır. Her ikisi de MCP üzerinden ayarlanır (`min_angle`, `size` ve `shape` ile `corner_loops` ve mm cinsinden `overcut`); Passes sekmesi bunları göstermez. Her döngü, her ikisi de kerf yarıçapı kadar büyütülmüş olarak parçaya ve komşularına karşı sınanır. Yeri olmayan bir döngü kısaltılır (önce belirtilen boyut olmak üzere toplam dört deneme yapılır) ve takım yolu notları bunu belirtir; hiçbir deneme sığmazsa operasyon adı belirtilerek reddedilir. Takım yolu notu, yerleştirilen döngülerin en büyük erişimini verir: bunu plaka kenarına ve bağlama pabuçlarına göre kontrol edin. **In control** düzeltmesiyle her ikisi de reddedilir. Köprülü bir kontur döngü ve taşma kesimi almaz; küçük bir delik de döngü almaz (küçük delik **Overburn** ayarını korur). Plazma çıkış noktası, taşma kesiminin sonunda veya ilerisinde olmalıdır.

**Takım yolu kuralları ve eylem noktaları.** Passes sekmesindeki ve Lead in / Lead out sekmesindeki satırlar, kesim boyunca ilerlemeyi değiştiren kuralları gösterir ve düzenler. Her kural bir anahtar satırıdır; satırları yalnızca kural açıkken görünür ve ilerleme katsayısı kesim ilerlemesinin yüzdesi olarak gösterilir.

- **Lock THC on small holes**, küçük deliklerde torç yükseklik kumandasını kilitli tutar.
- **Corner rule:** **Corner under angle** değerinin altındaki bir köşe, köşeden **Corner before** kadar önce başlayıp köşeyi **Corner after** kadar geçene dek **Corner feed** ilerleme hızıyla kesilir; isteğe bağlı olarak **Corner THC lock** kullanılabilir. **Corner dwell** (varsayılan olarak kapalı), yanan torçu bu tür her köşede **Corner dwell time** bekleme süresi boyunca durdurur; bu süre 0.001 ile 60 s arasındadır. Tormach PathPilot plazma post işlemcisi oraya `G4 P<seconds>` yazar; bekleme süresi yazamayan bir post işlemci bunu reddeder ve reddettiği öğeyi adıyla belirtir. Köşe bekleme süresi, köşe döngüleriyle birlikte kullanılamaz.
- **Cut end rule:** bir kesimin son **Cut end distance** kadarlık bölümü **Cut end feed** ilerleme hızıyla ilerler; isteğe bağlı olarak kilit kullanılabilir.
- **Lead-in rule** (Lead in / Lead out sekmesi): giriş yolu **Lead-in feed** değeriyle ilerler; isteğe bağlı olarak kilit kullanılabilir.
- **Action points:** **Add action point** bir nokta (X, Y), bir uzunluk, bir ilerleme hızı katsayısı, bir THC kilidi ve isteğe bağlı bir sinyal adı (A-Z, 0-9, `_`) verir. Nokta, kesimin kendi konumuna en yakın bölümüne, kendi uzunluğu boyunca etki eder. En fazla 256 nokta tutulur; **Remove action point** bir noktayı siler.

Kurallar, G41/G42 değil, bilgisayarın kesim kanalı ofsetini gerektirir. Apply, bunları geri alınabilen tek bir düzenleme olarak işler.

**Yükseklikler ve ilerleme hızları.** Plakanın üstünde tek bir boydan boya kesim yapılır; derinlik adımı yoktur. Boş bırakılan yükseklikler, ilerleme hızı ve delme gecikmesi kontrol cihazına (AutoFS) bırakılır; belirtilen bir değer pozitif olmalıdır ("a stated feed must be positive - leave it blank for the controller's" (belirtilen ilerleme hızı pozitif olmalıdır; kontrol cihazının değeri için boş bırakın)).

**Plazma kuralları.** Yol oluşturma, kesim kanalı parçaya ulaşacak her yanan torç hareketini ve kesim kanalının hiçbir zaman ulaşamayacağı her kenarı reddeder. Post denetiminde kesim sırası ve kesim kesişmesi reddedilir; kesim kanalı kesişmesi ve devrilme (tip-up) uyarı verir; bunlar satırda adlarıyla belirtilir:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (kontur C...: hareket ..., X... Y... yakınında kesim kanalını parçanın içine taşır - reddedildi);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontur C...: torç, X... Y... yakınında parça kenarına hiçbir zaman bir kesim kanalı kadar yaklaşmaz - kesim kanalından (... mm) daha dar bir yiv, çentik veya kama yuvası kesilmez, ofset üzerinden atlar; onu kesim kanalından geniş yapın veya daha dar bir kesim kanalı kullanın);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (kesim sırası: kontur C..., onu çevreleyen kontur C...'den sonra kesiliyor - dış hattından sonra kesilen bir delik (veya deliğinden sonra kesilen bir ada), zaten serbest kalmış bir parçayı keser);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (kesim kesişmesi: kontur C... kesimi, kontur C... kesimini kesiyor - kesim kanalı zaten kesilmiş bir parçanın içinden geçiyor);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (kesim kanalı kesişmesi: kontur C..., kontur C... kesimine bir kesim kanalı kadar yaklaşıyor - torç yükseklik kumandası açık kesim kanalına dalabilir).

Bu iki uyarı post işlemini engellemez. Verify, her birini `plasma_kerf_crossing` veya `plasma_tip_up` türünde bir bulgu olarak `blocks_post: false` ile listeler. Aynı metin operasyonun uyarılarında da bulunur. Post işleminden önce bunları okuyun: temiz bir doğrulama sonucu, plazma uyarısı olmadığı anlamına gelmez.

**Sık görülen retler:** "plasma profile: no contour to cut" (plazma profili: kesilecek kontur yok); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (seçilen kontur kendisiyle kesişiyor - bir kesim yolu kendi kesim kanalını geçemez); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (seçilen konturun alanı yok (sıfır uzunluklu veya doğrusal bir halka) - çevresinde kesilecek bir şey yok); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (kumanda düzeltmesi, en az kesim kanalı yarıçapı kadar düz bir giriş yolu gerektirir - kumanda ofseti bunun üzerinde oluşturur; giriş yolu ... mm); "the clearance plane (...) must stand above the cut plane (...)" (güvenlik mesafesi düzlemi kesim düzleminin üzerinde olmalıdır); "plasma profile: the plate's bottom (...) stands above its top (...)" (plazma profili: plakanın altı üstünün yukarısında).

## Center Punch

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Her küçük dairenin merkezinde kafanın üstten görünümü; her merkezde bir işaret var, büyük dairede işaret yok.](../../../operation-paths.svg#CenterPunch)

Center Punch, temiz bir delme için fazla küçük olan her deliğin merkezini işaretler. İşaretin ardından daha sonra bir matkap gelir. Operasyon hiçbir kesim yapmaz.

- **Geometry.** Daireleri seçin veya modeli kullanın: modelin ana hattındaki her kapalı daire bir adaydır. **Minimum diameter** ve **Maximum diameter** bir aralık oluşturur. Çapı bu aralıkta olan bir daireye merkezinde bir işaret konur. Diğer dairelere ve diğer konturlara işaret konmaz. Aralıkta hiçbir daire yoksa operasyon reddedilir ve adıyla belirtilir.
- **Dwell.** Her işaretin bekleme süresi, 0.001 s ile 60 s arasındadır.
- **Mark with.** **Torch**, bekleme süresi boyunca torçu ateşler: post işlemci, kesme hareketi olmadan `M200`, `M209 P<dwell>`, `G15`, `G16` ve `M205` yazar. **Marking head**, makinenin ikinci kafasını kullanır. Makine dosyası bu kafayı tanımlar (bkz. [Makineler](../../check-and-post/machines/)). Post işlemci, torçu işaret konumundan kafanın ofseti çıkarılmış konuma gönderir ve kafanın açma kodunu, `G4 P<dwell>` kodunu ve kapatma kodunu yazar. Torç ateşlenmez.

Center Punch operasyonunu, bağlı olduğu bağlamadaki kesimlerden önceye koyun. Program, ağaçtaki sıraya göre post edilir. Bir Plasma Profile operasyonundan sonra gelen Center Punch, post denetiminde reddedilir ve adıyla belirtilir: kesim parçayı serbest bırakmıştır, bu nedenle sonradan işaretleme güvenli değildir.

Makine denetimi, kafanın ofsetini uygulayarak torçun her işaret için nereye gittiğini değerlendirir. Torçu X veya Y eksen hareket mesafesinin dışına çıkaran bir işaret reddedilir ve adıyla belirtilir. Makine dosyasında tanımlanmamış bir işaretleme kafası da reddedilir ve adıyla belirtilir.

Su jeti ve lazer bağlamalarında bu operasyon henüz yoktur.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

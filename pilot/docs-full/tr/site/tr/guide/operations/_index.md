+++
title = "Operasyonlar"
description = "Operasyon türleri, ayar sekmeleri ve takım yollarının oluşturulması."
sort_by = "weight"
weight = 3
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Operasyon bir işleme adımıdır: bir alet, kesilecek bir alan ve bunun nasıl kesileceği. Şerit, yüklü makinenin çalıştırabildiği operasyon gruplarını gösterir; bu nedenle bir freze belgesinde tornalama operasyonu, bir torna belgesinde de 3D frezeleme bulunmaz. Torna-freze (tahrikli aletli torna) her ikisini de gösterir.

## Operasyon türleri

| Grup | Operasyonlar |
|---|---|
| 2D frezeleme | Satıh frezeleme, Kontur, Cep, Yiv, Dönüşlü frezeleme ile yiv, Yiv serbest kesme, İz sürme, Adaptif, Öteleme, Gravür, V-Carve, Pah, Dairesel, Diş |
| 3D frezeleme | 3D cep, 3D finiş paso, Çapak alma |
| Delik delme | Delme, Delik büyütme, Tarama sistemiyle ölçme |
| Çok eksenli | 5 eksenli kontur, 5 eksenli paralel, Swarf, Gel. Swarf, Döner kontur, Döner paralel, Döner öteleme, Döner akış, Döner güdümlü, Çok eksenli kaba talaş, 5 eksenli akış, Çok eksenli kontur, Çok eksenli çapak alma |
| Tornalama | Alın tornalama, Profil kaba talaş, Profil finiş paso, Kanal kaba talaş, Kanal finiş paso, Kesip ayırma, Diş açma, Pah, Koni, Çok pasolu, Form, Delik büyütme |
| Plazma | Plazma profil, Merkez puntalama |
| Tel erozyon (EDM) | Tel kontur |
| Dalma erozyon (EDM) | Dalma yakma, Yan yakma |
| Su jeti | Su jeti profil |
| Lazer | Lazer profil |

Her 3D frezeleme türünün ayarları, varsayılanları ve sık karşılaşılan retleriyle birlikte [3D frezeleme operasyonları](@/guide/operations/operations-3d.md) sayfasında kendi bölümü vardır.

Bazı türler birkaç strateji içerir. 3D türleri; her seviyede adaptif kaba talaş, su seviyesi, paralel, tepecik, radyal, spiral, morf, akış, kalem ve dik/yatık bölge perdahlamayı kapsar. Delme; punta, delme, gagalamalı delik delme, derin delik, kılavuz çekme ve delik büyütme döngülerini kapsar; **Detect holes** da modeldeki delikleri sizin için bulur. Frezeleme operasyonları, eğme yapabilen bir makinede eğik bir düzleme indekslenebilir (3+2).

Her 2D frezeleme ve delik türünün ayarları, varsayılanları ve sık karşılaşılan retleriyle birlikte [2D frezeleme operasyonları](@/guide/operations/operations-2d.md) sayfasında kendi bölümü vardır.

<a id="the-settings-tabs"></a>

## Ayar sekmeleri

Bir operasyonun sayfası, ayarlarını sekmelerde gruplar. Bir tür yalnızca ayarı bulunan sekmeleri gösterir. 2D Kontur istisnadır: sayfası, en üstte bir durum bandı bulunan, katlanabilir gruplardan oluşan tek bir sütundur (bkz. [2D Kontur](@/guide/operations/operations-2d.md#2d-contour)).

Sekmeler şunlardır:

- **Geometry:** alet ve neyin kesileceği. Görünüm alanında yüzleri, kenarları veya kenar halkalarını seçin, ardından türün bir alanı varsa sınır içinde tutma, öteleme, uzatma ve ek veya açık sınırlamaları ayarlayın. **Source** Selection olarak ayarlandığında **Align WCS (3-2-1)** düğmesi yalnızca referans seçimi alan türlerde (düz bir yüz, düz bir kenar zinciri ve bir köşe noktası veya delik) görünür. Döner akış, Döner güdümlü, Çok eksenli kontur, Tel kontur, Dalma yakma ve Dalma yan yakma böyle seçimler almaz, bu yüzden düğme göstermez.
- **Heights:** güvenlik mesafesi yüksekliği, geri çekme yüksekliği, üst ve alt yükseklikler ve her birinin nereden ölçüldüğü.
- **Passes:** yanal adım, talaş derinliği, finiş payı ve türün kendi strateji ayarları.
- **Lead in / Lead out:** aletin kesime nasıl girdiği, seviyeler arasında nasıl geçtiği ve kesimden nasıl çıktığı ile kesimler arasındaki bağlantılar.
- **Feeds:** devir sayısı ve ilerleme hızları.
- **Machine:** yalnızca kendine ait bir makine fonksiyonunu çalıştıran az sayıdaki türde bulunur.

Bir sayfadaki düzenlemeler, siz **Apply** veya {{ <icon name="act-generate" /> }} **Generate** düğmesine tıklayana kadar beklemede kalır. **Close** ve başka bir sayfaya geçiş de bunları uygular; sayfanın diğer seçenekler menüsündeki **Discard edits** ise bunları atar. Uygulanan düzenlemeler Ctrl+Z (macOS'ta Cmd+Z) ile geri alınabilir.

Her tornalama türünün ayarları, varsayılanları ve sık karşılaşılan retleriyle birlikte [Tornalama operasyonları](@/guide/operations/operations-turning.md) sayfasında kendi bölümü vardır.

## Bir tıklama neyi seçer

**Pick** düğmeleri boştayken soluk bir seçim tonu kullanır. Seçime hazır durumdaki düğme, tam seçim rengini ve bir çerçeve kullanır. Bu, etkin seçim hedefini belirtir. Geometri sekmesinde ilgili satırı vurgulamak için görünüm alanında seçili bir yüzün, kenarın veya köşenin üzerine gelin.

Görünüm alanından seçim alan her sayfa (operasyon geometrisi, sınırlamalar, bağlama hizalaması, bağlama aparatı montaj ilişkileri, iş orijini) aynı kurala uyar:

- **Bir yüz, yüzün tamamıdır.** Düz bir yüzün veya pürüzsüz eğri bir cidarın herhangi bir yerine tıklamak onun tamamını seçer; modelin çiziminde kullanılan üçgenlerden birini asla seçmez.
- **Tek tıklama bir yüz seçer; çift tıklama teğet yüzleri seçer.** Düz bir tıklama, imlecin altındaki tek yüzü seçer. Çift tıklama, o yüzden keskin bir kırılma olmadan devam eden yüzleri (bir yuvarlatma ve birleştirdiği cidarlar) ilk tıklamayla aynı geri alma adımında ekler. Face modunun ipucu bunu belirtir: "Click: one face · Double-click: tangent faces" (Tıklama: tek yüz · Çift tıklama: teğet yüzler). Kutu seçimi, her düz veya eğri yüz için bir öğe alır. **Do not touch** de aynı kurala uyar: tek tıklama bir yüzü korur, çift tıklama ise teğet bandı korur.
- **Kenar, modelin gerçek bir kenarıdır:** iki yüzün keskin bir kırılmayla birleştiği yer veya bir yüzey gövdesinin açık sınırı. Bir yüzün içindeki veya pürüzsüz bir cidarın çevresindeki üçgenlerin arasındaki çizgiler hiçbir zaman seçilemez.
- **Nokta bir köşedir:** model kenarlarının buluştuğu yer veya açık bir kenarın ucu. Bir yüzün içindeki veya yuvarlak bir kenar boyunca yer alan bir verteks nokta değildir.
- **Yalnızca görebildikleriniz.** Tıklama öndeki yüzeyi seçer; bir kenarı veya köşeyi ise yalnızca orada görünür olduğunda seçer. Parçanın arkasındaki hiçbir şey parçanın içinden seçilmez; ona ulaşmak için görünümü döndürün.
- **Yalnızca sayfanın istedikleri.** Bir özelliğin yakınında köşe kenara, kenar da yüze göre önceliklidir, ancak yalnızca sayfanın kabul ettiği türler arasında: bir düzlem bir yüzle seçilir, bu yüzden hiçbir zaman bir kenara yakalanmaz.

Edge modu, imlecin altında kenar olmadığında kenarların arasındaki yüzü seçer; Alt+click (macOS'ta Option+click) tüm zincir yerine tek bir kenar parçasını seçer. Bir yapay zekâ ajanının MCP üzerinden özellik kimliğiyle yaptığı seçimler için de aynı kural geçerlidir: bir tıklamayla seçilemeyecek olan bir kimlik, adı belirtilerek reddedilir.

## Sıra

Operasyonlar, tarayıcının onları listelediği sırayla post edilir. Hangi sıranın neden seçileceği [Operasyon sırası](@/guide/check-and-post/order-of-operations.md) bölümünde anlatılır.

## Kesim reçeteleri

Kesim reçetesi, iyi kesim yapmış bir operasyonun ayarlarını saklar; böylece bunları başka geometrilerde yeniden kullanabilirsiniz. Reçete, operasyonun türünü, aletini, tüm parametreleri (derinlikler, talaş derinliği, ilerleme hızları, tutma köprüleri, giriş/çıkış hareketleri, rampalar) ve geçerli iş parçası malzemesini içerir. Reçeteler belgede değil, kendi reçete kütüphanenizde tutulur.

- **Kaydetme:** tarayıcıda bir operasyona sağ tıklayın ve **Save as Cut Recipe** seçeneğini seçin. Bir **Recipe name** yazın ve **Save** düğmesine tıklayın. Kütüphanede zaten bulunan bir ad girilirse o reçetenin yerine yazılmadan önce size sorulur.
- **Uygulama:** **Operations** satırına sağ tıklayın ve **Apply Cut Recipe…** seçeneğini seçin. Bir reçete seçin; ardından operasyonu, listeyi açmadan önce seçtiğiniz model veya geometri üzerine eklemek için **Apply to Current Pick** düğmesine ya da **Apply to Stock** (ham parçaya uygula) düğmesine tıklayın. Yeni operasyon tek bir geri alma adımıdır ve siz oluşturana kadar oluşturulmaz.

Bir reçete, aleti artık belgede bulunmadığında veya malzemesi geçerli malzeme olmadığında adı belirtilerek reddedilir; yeni bir operasyona uygulanan tüm kontroller de geçerlidir. MCP üzerinden `save_cut_recipe`, `list_cut_recipes` ve `apply_cut_recipe` aynı işlemleri yapar. Açık pencerede, bir ajanın `save_cut_recipe`, `rename_cut_recipe` veya `delete_cut_recipe` çağrısı, dosyanın yazılmasına izin vermenizi bekler.

Bu reçete, [Makineler](@/guide/check-and-post/machines.md) sayfasındaki bir su jeti veya lazer aletinin kesim verileriyle (malzemeye ve kalınlığa göre) aynı şey değildir.

<a id="generating"></a>

## Oluşturma

{{ <icon name="act-generate" /> }} **Generate** alet yolunu hesaplar ve kontrol eder. Bir operasyon üç durumdan birinde olabilir (tarayıcıdaki simgesiyle gösterilir):

- {{ <icon name="badge-never" /> }} **Never generated:** hiç oluşturulmamıştır.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** bağlı olduğu bir şey (model, ham parça, alet, iş parçası sıfır noktası veya kendi ayarları) oluşturulduğundan bu yana değişmiştir. Yeniden oluşturun.
- {{ <icon name="badge-ok" /> }} **Up to date:** önbellekteki alet yolu girdileriyle eşleşir.

Masaüstü uygulamasında alet yolu arka planda oluşturulur. İşlem sürerken, görüntü alanının üst ortasındaki bir kart **Oluşturma** yazısını operasyonun adıyla, daha fazla operasyon sırasını beklediğinde "(2 of 5)" ifadesiyle, geçen saniyelerle, bir ilerleme çubuğuyla ve bir **Cancel generation** düğmesiyle birlikte gösterir. Alet yolu hazır olduğunda, oluşturma reddedildiğinde (neden **Issues** kartında kalır) veya siz iptal ettiğinizde kart kaybolur. İptal, eski alet yolunu korur ve bekleyen operasyonları kuyruktan çıkarır.

Bu sırada pencere kullanılabilir durumda kalır: görünümü döndürebilir, seçim ve düzenleme yapabilirsiniz. Operasyon oluşturulurken onu düzenler, geri alır veya silerseniz sonucu atılır ve bir mesaj yeniden oluşturmanızı ister; böylece eski bir sonuç hiçbir zaman daha yeni ayarların üzerine yazmaz. **Regenerate all stale** aynı arka plan işleyicisini ve ilerleme kartını kullanır. Toplu işin sonucu geri alınabilir tek bir adım olarak uygulanır. **Cancel generation**, eski alet yollarını değiştirmeden toplu işi durdurur. Bu sırada başlattığınız tek bir Generate, toplu iş bitene kadar bekler.

CamCraft bir operasyonun {{ <icon name="badge-warning" /> }} herhangi bir kısmı için güvenli bir yol hesaplayamadığında size kısmi veya tahmine dayalı bir yol vermez: oluşturma, hataya neden olan ayarı veya geometriyi belirten bir mesajla durur. Kontrollerin güvensiz olarak işaretlediği hareketler görüntü alanında işaretlenir ve bir yeri belirten mesaja tıklanarak o yer ekrana getirilebilir.

### Başarısız durumu, ilerleme ve İptal

Reddedilen bir oluşturma dördüncü bir duruma, **Failed** durumuna yol açar: operasyon nedeni ve yeri saklar, nedeni operasyonun durumunu gösterdiği yerde gösterir ve hiçbir zaman post edilmez. Bu durumu neyin temizlediği için bkz. [Ret mesajını okuma](@/guide/reference/refusals.md).

Bir iş çalışırken operasyon sayfası ve ilerleme kartı işin ne kadar ilerlediğini gösterir. 3D operasyon bir yüzde veya yalnızca adımlar sayıldığında "step 7" gösterir. 2D operasyon yüzde göstermez: görünümün üstündeki kart operasyonu, geçen saniyeleri ve boş bir çubuğu gösterir, operasyon sayfasının durum satırında ise yalnızca "Generating" yazar. Çubuk yalnızca oluşturucu toplam miktarı bildiğinde dolar ve yüzde yalnızca o zaman gösterilir. Yüzde hiçbir zaman geriye gitmez ve yalnızca alet yolu hazır olduğunda 100 % değerini gösterir.

Kaplamadaki **Cancel generation**, işleyiciyi bir sonraki kontrol noktasında durdurur. İptal edilen bir iş ne alet yolu ne de geçmiş kaydı yazar; bu nedenle hiç oluşturulmamış bir operasyon öyle kalır, eski bir alet yolu da kendi durum ifadesini (güncel veya eskimiş) korur. İptal, kuyrukta bekleyen işleri ve bir Regenerate All turunu da temizler. 2D oluşturucu yalnızca iki kontrol noktasında durdurulur: ikincisinden sonra yapılan bir iptal sonucu atar, ancak hesaplama arka planda tamamlanabilir. Başarısız olanlar dahil, bir operasyonun açık sorunları [Issues kartı](@/guide/getting-started/first-run.md) üzerinde de gösterilir.

<a id="checking"></a>

## Kontrol etme

- {{ <icon name="act-show-paths" /> }} **Paths** (gizliyken {{ <icon name="act-hide-paths" /> }}) önbellekteki tüm alet yollarını aynı anda gösterir.
- {{ <icon name="act-simulate" /> }} **Simulate** programı ham parça üzerinde oynatır. Görünümün altındaki oynatma kartında geri, oynat veya duraklat ve ileri düğmeleri, her operasyon için adlandırılmış bir bölüm içeren bir zaman çizelgesi, süre, hız ve simülasyondan çıkan **Stop** bulunur. Oynatma imlecini taşımak için zaman çizelgesine tıklayın veya üzerinde sürükleyin; bir operasyonun başına gitmek için adına tıklayın. Bir operasyonun adını, süresini, başlangıcını ve bitişini okumak için fareyi zaman çizelgesinin o operasyona ait kısmının üzerinde tutun. Tüm operasyonların süreleri toplam süreyi verir. Zaman çizelgesi alet değişimlerini, duraklamaları veya bağlama değişikliklerini saymaz. Bunlar simülasyon süreleridir: makinenin hızlarını kullanır ve bir operasyona yapılan hızlı hareket o operasyona sayılır. Alet listesindeki, operasyon sayfasındaki, kurulum föyündeki ve MCP'deki tahminlerden farklıdır; bu tahminler her operasyonun kendi yolunu 100 mm/s hızlı hareketle hesaplar ve her alet değişimi için 20 s ekler. Kart için fazla alçak bir pencerede Pause ve Stop, görünümün sağ altındaki küçük bir şeritte kalır. **Next op** (Page Down) ve **Previous op** (Page Up), oynatmayı bir operasyonun başında, önceki operasyonlardan kalan ham parça ile duraklatır. Gösterge, operasyonu ve kesim yapan aleti T numarasıyla birlikte belirtir. Zaman çizelgesindeki ince bir işaret her alet değişimini gösterir ve her bölümün ipucu, o operasyonun T numarasını verir. Pencere oynatma denetimleri için fazla alçak olduğunda, görünümün sağ altındaki küçük bir şeritte **Pause** (veya **Play**) ve **Stop** kalır; böylece oynatmayı her zaman durdurabilirsiniz.
- {{ <icon name="tree-stock" /> }} **Deviate** işlenmiş ham parçayı modelle karşılaştırır ve malzeme kalan veya programın parçanın içine kesim yaptığı yerleri renklendirir. **Frame rest** ve **Frame gouge**, görünümü bunların her birinin en kötü noktasına götürür.

Çok eksenli türlerin, Probe, Plasma Profile, Waterjet Profile, Laser Profile ve EDM türlerinin (Wire Contour, Sinker Burn, Sinker Side Burn) her birinin ayarları, varsayılan değerleri ve yaygın ret durumlarını içeren kendi başvuru sayfası vardır: [Çok eksenli operasyonlar](@/guide/multi-axis/operations-multiaxis.md), [Tarama sistemiyle ölçüm](@/guide/operations/operations-probing.md), [Plazma kesim](@/guide/operations/operations-plasma.md), [Su jeti ile kesim](@/guide/operations/operations-waterjet.md), [Lazer kesim](@/guide/operations/operations-laser.md) ve [Tel ve dalma erozyon](@/guide/operations/operations-edm.md).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

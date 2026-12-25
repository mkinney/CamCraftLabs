+++
title = "Kurulumlar"
description = "Her kurulum için ham parça, iş parçası sıfır noktaları, tezgâhlar, postlar ve bağlama aparatları."
weight = 1
aliases = ["guide/setups/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bir kurulum, tek bir bağlama için ham parçayı, iş parçası sıfır noktasını, tezgâhı, postu, bağlama aparatlarını ve aletleri içerir. **Create first setup** (Setup > Setups), belgenin ham parçasını ve iş parçası sıfır noktasını açıkça tanımlanmış bir kurulum hâline getirir. **New setup** bir kurulum daha ekler. Devralınmış tezgâhı olmayan boş bir kurulum, Machines Library içindeki **Set as default** ile belirlenen tezgâhı kullanır. Başarısız olan ve bastırılan operasyonlar da sayılır. **Issues**, kurulum açık projede olduğu ve tezgâhı bulunmadığı sürece atlanan veya reddedilen varsayılanları açıklar.

## Tarayıcıda kurulum

Her kurulum tarayıcıda görünür. **Settings** sayfasını açmak için kurulumun kendi satırına {{ <icon name="tree-setup" /> }} tıklayın: bu sayfa kurulumun etkin kurulum olup olmadığını, ham parçasının nereden geldiğini, parçanın nasıl hizalandığını ve postun yazdığı WCS etiketini gösterir. Altında kurulumun satırları bulunur:

- {{ <icon name="tree-wcs" /> }} **WCS:** kurulumun iş parçası sıfır noktası.
- {{ <icon name="tree-stock" /> }} **Stock:** kurulumun ham parçası.
- {{ <icon name="tree-op-group" /> }} **Operations:** kurulumun operasyonları.
- {{ <icon name="tree-machine" /> }} **Machine:** kurulumun tezgâhı. Belgenin tezgâhını izleyebilir veya kendi tezgâhını taşıyabilir. **Load machine (.mch)** bir tezgâh dosyası yükler. Tarayıcıda, yüklediğiniz bir tezgâh veya post dosyası oturum boyunca kalır ve listelerde **(this session)** olarak işaretlenir. Tezgâh adı zaten kullanılmakta olan, metni farklı bir dosyanın yüklenmesi reddedilir ve özgün tezgâh kullanılabilir kalır. 32 MiB'den büyük tek bir tezgâh veya post dosyası, tarayıcı onu okumadan önce reddedilir. İşi bir döner eksen üzerinde döndüren bir tezgâhta, bu sayfa ayrıca kurulumun döner eksen pivotundan ölçülen WCS orijinini de belirtir; post buna ihtiyaç duyar: bkz. [İndeksleme dönüşü](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** kurulumun çıktı yazarken kullandığı post işlemci: yerleşik bir post veya kendi betiğiniz için **Load post (.cps)**.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** içe aktarılan veya bağlama aparatı kütüphanesinden yerleştirilen mengeneler, bağlama pabuçları ve diğer iş parçası bağlama elemanları. Bkz. [İş parçası bağlama ve bağlama aparatları](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** bu kurulumun operasyonlarının kullandığı aletler, değiştirme sırasına göre.

![Tarayıcı ağacını, parçayı, ham parça ana hattını, iş parçası sıfır noktasını ve oluşturulan 2D takım yollarını gösteren CamCraft kurulum genel görünümü](../../../images/guide/setup-overview.png)

## Tarayıcı grupları

Modeller, tarayıcıda kalıcı **model grupları** hâlinde düzenlenebilir. Bir grubun hiç değişmeyen sabit bir anahtarı (`ModelGroup1`, `ModelGroup2`, ...) ve yeniden adlandırabileceğiniz bir görünen etiketi vardır. Bir model en fazla bir gruba ait olur ve bir grup geometri içermez: hiçbir zaman bir operasyonun kaynağı olmaz; ham parçayı, simülasyonu veya post çıktısını değiştirmez.

Bir modele sağ tıklayın ve **Group** altında **Add to group…** (**New model group…** seçeneğini ve mevcut grupları sunar), **Move to group…** veya **Remove from group** seçeneğini seçin. **Rename**, **Add models…**, **Hide group** veya **Show group** ve **Delete group (keep models)** için bir grup satırına sağ tıklayın. Bir grup satırı Model Group sayfasını açar; üyelerini değil, grubu seçer. Satırdaki bir genişletme düğmesi üyeleri gösterir veya gizler. **Hide group**, her modelin kendi göz simgesine ek olarak üyeleri görünümde gizler; böylece gizlemiş olduğunuz bir model, grup yeniden gösterildiğinde gizli kalır. Bir grubun silinmesi modellerini korur; bir modelin silinmesi geri alındığında model grubundaki yerine geri konur.

Gruplar proje dosyasına kaydedilir ve grubu olmayan bir dosya değişmeden kalır. MCP araçları `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` ve `remove_model_from_group`, tarayıcıyla aynı işi yapar ve her biri tek bir geri alma adımıdır. Grup dönüşümleri, kopyalar, diziler ve iç içe gruplar bu sürüme dahil değildir.

<a id="place-a-dxf-profile"></a>

## Bir DXF profilini yerleştirme

Bir DXF çizimi, katı model değil, tek bir kurulumun ham parçası üzerindeki bir profildir. Önce ham parçayı oluşturun. **Stock** sayfasında **DXF profiles** bölümünü açın ve **Add DXF profile…** seçeneğini seçin. Masaüstü uygulamasında, etkin kurulumun ham parçasına içe aktarmak için pencereye tek bir `.dxf` dosyası da bırakabilirsiniz. Ham parça yokken dosya bırakma reddedilir: "make a stock first (Setup > Stock)" (önce bir ham parça oluşturun). Tarayıcıda dosya bırakma reddedilir; bu iş akışı için masaüstü uygulamasını kullanın.

`import_dxf` (MCP) ve `cam.importDxf(path, { setup, units, join_tol, name })` (betik) otomasyon komutları, profili ham parçanın üstüne, ham parça orijinine yerleştirir. Kutu ve silindir ham parçada bu orijin XY merkezidir. Taşınan veya yeniden boyutlandırılan bir ham parça, profilini de birlikte taşır.

Her profil satırında **Profile X**, **Profile Y** ve **Profile angle (deg)** bulunur. Yerleşimi uygulamak için **Place profile**, görünürlüğü değiştirmek için **Hide profile** veya **Show profile**, profili kaldırmak için **Delete profile** seçeneğini seçin. Örneğin X 10 mm, Y 5 mm ve açı 90, çizimi ham parça yüzünde enine 10 mm ve boyuna 5 mm konumuna, çeyrek tur döndürülmüş olarak yerleştirir. Otomasyondaki karşılığı `move_dxf_profile` komutudur. Profil o yüzde kalır; bağımsız bir Z hareketi yoktur. İçe aktarma, yerleştirme ve silme geri alınabilir; gizleme ise görünüm durumudur.

Birimsiz bir çizim, her iki birime göre okunan genişliğini ve yüksekliğini göstererek **DXF units** adımında bekler. Çizimde amaçlanan birime göre **Millimeters** veya **Inches** seçeneğini seçin. **Cancel** hiçbir şey yerleştirmez; CamCraft birimleri asla tahmin etmez. Otomasyon, birimler belirtilene kadar içe aktarmayı reddeder. Atlanan DXF öğeleri için içe aktarma özetini okuyun.

İki çizim hatası artık ana hattın tamamının kaybına yol açmaz. Yinelenen bir çoklu çizgi köşe noktası (sıfır uzunluklu bir parça) atlanır ve içe aktarma özetinde "zero-length polyline segment" (sıfır uzunluklu çoklu çizgi parçası) olarak sayılır; önceden bu durum çizimin reddedilmesine yol açardı. Uçları birleştirme toleransı içinde kalan bir çizgi veya yay tek başına reddedilir ve adı belirtilir; komşuları ise yalnızca kendi uçları tolerans içinde kaldığı yerde birleşir. Böylece kapalı bir ana hattın geri kalanı döngüsünü korur ve daha geniş bir boşluk açık kalır.

**Bir profilin zincirlerini düzenleyin.** Stock sayfasındaki her DXF veya SVG profil satırında iki eylem vardır; bunlar MCP araçlarıyla aynı, geri alınabilir komutlardır. Zincirleri işaretleyin, bir hedef katman yazın ve **Move chains to layer** seçeneğini seçin: yeni bir katman adı yazılırsa katman oluşturulur. **Split into parts**, profili her parça için ayrı bir profile dönüştürür. Bir ret ("DXF profile chains not moved: ..." veya "DXF profile not split: ...") sayfada gösterilir ve hiçbir şeyi değiştirmez: örneğin boş bir katman adı, hiçbir zincirin işaretlenmemesi veya tek parçalı bir profil.

DXF içe aktarma blokları açar. Her INSERT, kendi bloğunun çizgilerini, yaylarını, dairelerini, spline eğrilerini ve elipslerini yerleştirir. Yerleştirme, bloğu taşıyabilir, döndürebilir, ölçekleyebilir ve aynalayabilir; ayrıca satırlar ve sütunlar hâlinde yineleyebilir. İç içe bloklar 8 düzeye kadar okunur. Eşit olmayan ölçekler ile yerleştirildiği her boyuttaki spline eğrileri ve elipsler, 1 µm içinde teğet yaylara dönüşür. Kendisini içeren bir blok, eksik bir blok ve çok fazla sayıda kopya, adı belirtilerek reddedilir. Geometri içermeyen bir bölümde bir MPOLYGON veya 3D yüzey kaydını gizleyen hasarlı bir dosya reddedilir; o kayıt olmadan okunmaz.

**Desteklenen operasyonlar:** 2D Kontur, 2D Pah, Trace ve Engrave, bir profilin tamamından veya seçilen zincirlerden ya da katmanlardan yol oluşturabilir. Pah için kapalı zincirler gerekir. 2D Cep, 2D Adaptive ve 2D Offset, tek tek seçilmiş kapalı zincirler veya katmanlar gerektirir ve kaynak olarak profilin tamamını reddeder. Yiv ve Dönüşlü frezeleme yivi, seçilmiş tek bir zincir gerektirir; Tel Kontur, seçilmiş tek bir kapalı zincir gerektirir. Her tür kendi alet, ham parça ve geometri denetimlerini korur. Diğer türler, profilden yol oluşturmayı adını belirterek reddeder. Kalan frezeleme sınırlamaları için bkz. [DXF profilleri](@/guide/operations/operations-2d.md#dxf-profiles). Bir 3D operasyon için katı model gerekir. Model üstü ve model altı yüksekliklerinin bir profil için değeri yoktur; ham parça veya sabit referansları kullanın.

**Uyumluluğu bozan dosya değişikliği:** profiller, proje biçimi sürüm 71 veya sonrasını gerektirir. Yalnızca sürüm 70 veya öncesini okuyan bir derleme, daha yeni bir dosyayı, kurulumu profilleri olmadan açmak yerine reddeder. Daha eski bir derlemeye dönmeniz gerekebileceği durumlar için eski bir kopya saklayın.

## Ana hat şekilleri olarak yazılan metin

Ana hat metni, bir **TrueType** yazı tipinde kapalı harf şekilleri oluşturur. Gravür metni için kullanılan tek çizgili vuruşlardan farklıdır. Bir harfin iç döngüsü, örneğin O harfindeki delik, delik olarak kalır. Şekiller, projede kurulumun ham parçasının üstünde bir profil olarak saklanır; o profili yeniden açmak için yazı tipi gerekmez.

Henüz masaüstünde ana hat yazı tipi için bir iletişim kutusu veya yazı tipi seçici yoktur. Önce ham parçayı oluşturun, ardından `insert_outline_text` çağrısını yapmak için uygulamaya bağlı bir [MCP ajanı](@/guide/automate/mcp.md) kullanın. Örneğin, aşağıdaki araç argümanları taban çizgisinin sol ucunu ham parçanın üst yüzünde, orijininden enine 10 mm ve boyuna 5 mm konumuna yerleştirir. Yazı tipi yolunu, CamCraft'ın çalıştığı bilgisayardaki bir dosyayla değiştirin:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height`, yazı tipinin mm cinsinden büyük harf yüksekliğidir; 0.5 ile 1000 arasındadır. `angle`, yukarıdan bakıldığında taban çizgisini derece cinsinden saat yönünün tersine döndürür. `letter_spacing`, harfler arasına mm cinsinden boşluk ekler. Bir `.ttf` dosyası veya TrueType ana hatları olan bir `.otf` dosyası kullanın. CFF ana hatları, yazı tipi koleksiyonları, eksik karakterler, kesişen veya birbirine değen ana hatlar ve boş metin reddedilir ve reddedilen öğe adıyla belirtilir. Kurulumda ham parça bulunmalıdır.

Sonuç, Stock sayfasında diğer **DXF profiles** öğeleriyle birlikte görünür. Onu yukarıda anlatıldığı gibi taşımak için **Profile X**, **Profile Y**, **Profile angle (deg)** ve **Place profile** öğelerini kullanın. Ekleme tek bir geri alma adımıdır. Projeyi kaydetmek kapalı şekilleri korur. Yukarıda belirtilen desteklenen profil operasyonları ve sınırları, 2D Pah için örneklenen bölge örtüşme kuralı dahil, ana hat metni için de geçerlidir. Örneğin, 2D Kontur bir harfin ana hattını izleyebilir veya 2D Pah onun kapalı kenarına pah kırabilir; iki operasyon da ana hattı katı bir parça olarak ele almaz ve korunan bir parçada kesim yapma izni vermez. 2D Cep, Adaptive veya Offset, harflerin seçilen kapalı zincirlerini boşaltır. Bir harfin iç döngüsü (örneğin "O" harfinde) yalnızca o da seçildiğinde bir ada olur.

## Gravür için yazılan metin

Metni Engrave operasyonu sayfasında yazın: bkz. [Engrave: Yazılan metin](../../operations/operations-2d/#typed-text). **Stock** sayfasında, profiller grubundaki **Add text…** aynı formu açar. **Insert text**, geri alınabilir bir profil oluşturur; bunu bir Engrave operasyonunun **Source** öğesi olarak seçin. Kurulumda ham parça yokken bu denetim kapalıdır ve reddedilen metin, düzeltmeniz için formda kalır. Başka bir projeyi açmak veya başlatmak metin taslağını temizler.

## Bağlantılı modeller

Masaüstünde bir dosyadan model içe aktarıldığında, o kaynak dosyaya bir bağlantı kaydedilir. Bu dosya değiştiğinde CamCraft onu normal içe aktarma komutuyla yeniden içe aktarır. Bu, model kimliğini korur ve bağımlı alet yollarının güncelliğini yitirmesine neden olur. Kaynak değiştikten sonra işi yeniden oluşturun ve doğrulayın. Varsayılan olarak hiçbir şey otomatik olarak oluşturulmaz veya post edilmez. İçe aktarma tek bir geri alma adımıdır. Geri alma, dosya tekrar değişene kadar eski modeli korur. Eksik veya okunamayan bir dosyada model korunur ve sorun durum satırında bildirilir.

Alet yollarının tıklama gerektirmeden güncellenmesi için **Settings** bölümünün **Tools and import** sayfasında **Regenerate toolpaths when a linked model changes** seçeneğini açın. Varsayılan olarak kapalıdır. Açık olduğunda CamCraft, dosya yaklaşık bir saniye boyunca değişmeyene kadar bekler, dosyayı yeniden içe aktarır ve ardından, **Regenerate all stale** gibi, değişikliğin Stale durumuna getirdiği operasyonları yeniden oluşturur. Değişiklikten önce Stale olan bir operasyon size bırakılır. Yeniden oluşturulamayan bir operasyon eski alet yolunu korur, Stale kalır ve durum satırında adı belirtilir. Hiçbir şey post edilmez veya kaydedilmez. Yeniden oluşturma, içe aktarmadan sonra ayrı bir geri alma adımıdır. Yeniden oluşturma sürerken dosya değişirse CamCraft işlemin bitmesine izin verir, ardından dosyayı içe aktarır ve yeniden oluşturur.

Bir SolidCraft `.sc` dosyasından gelen model, böyle bir yeniden içe aktarmada seçimlerini mümkün olduğu yerde korur. Yüzey veya yama seçimi, aynı SolidCraft adını taşıyan yüzeyi izler; kenar zinciri seçimi ise her iki yanda aynı adlı yüzeyler arasından geçen zinciri izler. Bir seçim, yüzeyi veya zinciri yalnızca adlar kuşkuya yer bırakmadığında izler. İzleyemeyen bir seçim olduğu gibi kalır, yeniden içe aktarma raporu onun adını belirtir (örneğin bir kenarı `edge 'F2:bottom | F2:side:a'` olarak), operasyon gözden geçirilmesi gerekiyor olarak görünür ve oluşturma, kaybolan seçimi adını belirterek yine reddeder.

Başka bir klasöre **Save As** yapıldığında her göreli bağlantı aynı dosyayı göstermeye devam eder. Kaydetmeden önce CamCraft her göreli bağlantıyı yeni klasöre göre yeniden yazar (`old/` klasöründen `new/` klasörüne kaydedilen `parts/x.stl`, `../old/parts/x.stl` olur); bu, geçmişe yalnızca kaydetme başarılı olduğunda giren tek bir geri alma adımıdır. Başarısız bir kaydetme bağlantıları eski haline getirir. Mutlak bağlantılar ve aynı klasöre kaydetme değişiklik yapmaz; hiç kaydedilmemiş bir projenin ilk kaydedilmesi de değişiklik yapmaz. Göreli olarak yazılamayan bir bağlantı (başka bir sürücüdeki bir dosya veya okunamayan bir klasör) mutlak yola dönüşür. Pencere, `cam.save` betiği ve MCP `save_project` bunların hepsini yapar ve durum satırı kaç bağlantının yeniden yazıldığını bildirir.

Güncellemeleri durdurmak için tarayıcıda modele sağ tıklayın ve ardından dosya adı gelen **Unlink from** seçeneğini seçin. Geri alma bağlantıyı geri getirir. MCP `set_model_link` başka bir yola bağlantı kurabilir veya bağlantıyı temizleyebilir. Taşınan bir kaynak dosya için yeni bir bağlantı gerekir; pencerede henüz Link to file denetimi yoktur. Bkz. [komut satırından dosya açma](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## İş parçası sıfır noktası

Her kurulumun bir {{ <icon name="tree-wcs" /> }} iş koordinat sistemi vardır. G54 ile G59 arası yalnızca postun onun için yazdığı etikettir. İş parçası sıfır noktasından ölçülen yükseklikler, kurulumun sıfır noktasını okur.

WCS sayfasında **Pick markers in viewport** kutu işaretçilerini, parça köşelerini ve yuvarlak kenar merkezlerini kabul eder. Noktalar üst üste geldiğinde kutu işaretçisi önceliklidir. Bir parça köşesine tıklamak orijini oraya yerleştirir; yuvarlak bir kenar ise merkezini verir.

Bir frezeleme kurulumunda WCS sayfası **Tilt about X (roll)**, **Tilt about Y (pitch)** alanlarını ve **Turn X+**, **Turn X-**, **Turn Y+** ve **Turn Y-** düğmelerini devre dışı bırakır; çünkü frezelemede kesim makinenin Z ekseni boyunca yapılır ve oluşturma, Z'den eğilmiş bir iş parçası sıfır noktasını reddeder. Bir ipucu, bunun yerine parçayı döndüren Setup sayfasındaki **Part alignment** bölümüne yönlendirir. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** ve **Level** etkin kalır. Sayfa altbilgisinde **Close** düğmesinin yanındaki **Set origin**, yazılan orijini uygular. Tornada eğme alanları ve altı döndürme düğmesinin tümü etkin kalır. Mevcut bir frezeleme iş parçası sıfır noktası zaten eğikse sayfa, oluşturmanın bunu reddedeceği konusunda uyarır: **Level** düğmesine tıklayın, ardından parçayı Part alignment ile döndürün.

Kurulumun hizalama denetimleri bir parçayı yüzeylerden, eksenlerden, üç noktadan veya bir silindir cidarından hizalayabilir. Silindir için **Pick wall** öğesini seçin, silindirin eğri cidarını seçin, hedef ekseni ve isteğe bağlı açıyı veya ters çevirmeyi seçin, ardından **Apply cylinder** öğesini seçin. **Place origin**, WCS dönüşünü koruyarak bir ham parça kutusunu, model kutusunu veya seçilen bir köşe noktasını kullanabilir. Bu değişiklikler geri alınabilir. MCP aynı silindir ve orijin komutlarını sunar.

İş parçası sıfır noktasının bir ekseni ters çevrildiğinde, post bu ters çevirmeyi reddediyorsa WCS sayfası postun buna ilişkin ret iletisini gösterir. Sayfa, programın aynalandığını yalnızca post ters çevirmeye izin verdiğinde söyler. Ters çevrilmiş eksen yoksa sayfa ters çevirme notu göstermez.

Satıh frezeleme, Kontur, Cep ve 2D Adaptive, hizalanmış bir frezeleme kurulumunda seçilen özellikler için oluşturma yapabilir. Alan denetimleri ve kurulum çerçevesinde seçilen sınırlamalar dahil **3D Pocket**, **3D Adaptive** ve **3D Finish** de burada çalışır. 2D türlerindeki ek alan denetimleri, seçimlerle birlikte kullanılan eğme ve doğrulanmamış operasyon türleri hâlâ neyin reddedildiğini adıyla belirten ret iletileri alır. Her seçimi ait olduğu kurulumda tutun; hizalamayı değiştirmek, etkilenen yolların güncelliğini yitirmesine neden olur.

<a id="carrying-stock-to-the-next-setup"></a>

## Ham parçayı sonraki kuruluma aktarma

**Carry stock and WCS over** işaretliyken **New setup**, yeni kurulumu etkin kurulumun ham parça ve iş parçası sıfır noktası yerleşiminin bir kopyasından başlatır; parçanın nasıl yeniden bağlandığını tanımlamak için kopyayı yeniden konumlandırın.

Kopya bir kez oluşturulur. İlk kurulumun ham parçası sonradan büyütülürse ve yeni kurulum hâlâ kendi düzenlenmemiş kopyasını kullanıyorsa post engellenir: ileti her iki kurulumun adını ve büyük ham parçanın kopyanın ne kadar dışına taştığını belirtir. Yeni kurulumun ham parçasını yeniden ayarlayın veya önceki kurulumun geride bıraktığını almasına izin verin. Bir kopyanın kopyası, kaynaklandığı ilk ham parçayla karşılaştırılır. Kendiniz ayarladığınız bir ham parça karşılaştırılmaz.

İlk kurulumdan sonraki herhangi bir kurulumun Settings sayfasında, ham parça kaynağı bunun yerine önceki kurulumun geride bıraktığı şey olabilir. Bu durumda o kurulumun doğrulaması, artık malzeme işlemesi ve bağlama aparatı denetimleri, işlenmemiş ham parçayı değil, önceki kurulumdan kalan malzemeyi görür. CamCraft, örneğin farklı makinelerdeki kurulumlar arasında olduğu gibi aktarımı doğrulayamadığında bu seçimi reddeder ve reddedileni adıyla belirtir.

Yana çevrilmiş bir kurulum, önceki ham parçayı yalnızca çeyrek dönüşle (90 derece) değil, X, Y veya Z etrafındaki herhangi bir dönüşle taşıyabilir: 30 derecelik bir trunnion eğmesi ve çapraz (skew) bir dönüş de taşınır. Reddedilmeye devam eden ve ret mesajında adıyla belirtilenler şunlardır: farklı tezgahlardaki kurulumlar arasında taşıma, parçayı aynalayan bir dönüş, freze olmayan bir tezgahta taşıma ve alan motorunun (field engine) tuttuğu ham parçada eğik bir dönüş. Yana çevrilmiş bir taşımada sütun simülasyonu ihtiyatlı bir dış zarf tutar: fazladan malzeme bırakabilir, ancak yalnızca kurulum döndü diye asla malzeme kaldırmaz. Doğrulama raporundaki taşıma notunu okuyun.

Tüm modelin kaba işlenmesinden sonra olduğu gibi, kesim geçmişi tam olarak okunamayacak kadar büyük olduğunda (sütun sayısı ile kesim sayısının çarpımı on milyonu geçtiğinde), yana yatık bir kurulum reddedilmez, sütun zarfı olarak taşınır. Zarf hiçbir zaman gövdeden küçük değildir ve döndürülen bir yüzeyde en fazla bir hücre daha büyüktür; dönüşten sonraki kesimler de sütunlara işlenir. Sonraki kurulum artık ham bloğa göre değerlendirilmez; böylece tutucu ve sap denetimleri kesilmemiş ham parçayı parça olarak işaretlemez. Sonlu olmayan geometri gibi, tam okumanın başka herhangi bir nedenle reddedilmesi durumunda ise yine ret uygulanır ve neden adıyla belirtilir.

Kesim geçmişini koruyan kutu biçimli bir ham parça, çeyrek dönüş olsun olmasın, yana çevirme dönüşünde yalnızca sütun yüksekliklerini değil, işlenmiş cidarları ve boşlukları da korur. Taşıma, aletin süpürdüğü geometriyi saklar ve yeni sütunlar boyunca ayrı malzeme aralıklarını okur; sonraki kesimler, ham parça kırpmaları ve yeni dönüşler de bunları korur. Bağlama aparatı denetimleri bu aralıkları kullanır; böylece bir bağlama aparatı, yanlış bir çarpışma olmadan bitmiş bir cidara değebilir veya bir boşluğun içinde durabilir. Sonradan parçanın içinden geçen bir kesim yine yakalanır.

Zarf yeni görünümde gizlese bile karar, dönüşten önceki bir fazla kesmeyi (gouge) korur. Sonraki kurulum yeni bir bloktan başladığında da dahil olmak üzere, fazla kesmeleri kayda almadan önce, ayrılınan kurulumda bildirilmiş pahları, çapak almaları ve markalamaları hesaba katar. Bildirilen finişten daha derin bir kesim fazla kesme olarak kalır; sonraki bir kurulum bunu silemez.

## Yalnızca ham parça

Bir modelden oluşturulan ham parça, daha geldiği haliyle parçanın altında kalan bir döküm veya ön kesilmiş ham parça olabilir. Kaynak model bu ham parça ise ve bitmiş parça ayrı bir model ise, Stock sayfasında **The source model is raw stock only (not judged as the part)** seçeneğini işaretleyin. Bu durumda postun fazla kesme (gouge) denetimi kaynak modeli parça olarak değerlendirmez. Kaynak modeli işleyen bir operasyon onu yeniden değerlendirir. Bir işaret artık modeliyle eşleşmediğinde CamCraft bunu adını belirterek bildirir.

İşaret açıkken, gelen yükseklikleriyle zaten parçanın altında olan bir ham parça, yine de fazla kesme (gouge) olarak postu engeller. Bu ham parçayı oturum boyunca kabul etmek için devralınan eksikleri onaylayın: post bu durumda aldığı ham parçayı, programın bıraktığı ham parça ile aynı simülasyon ızgarasında karşılaştırır ve gelen yüksekliklerinde kalan hücrelerin sayısını, en büyük derinliği ve konumunu not olarak bildirir. Yeni veya daha derin bir eksik yine postu engeller. Onay MCP üzerinden verilebilir: `report_inherited_deficits` ile `set_raw_stock_only`. Onay yalnızca oturum boyunca geçerlidir; projeyi açmak onayı siler, işareti ise korur.

Onayın kapsamı dardır. Değişmemiş eksikleri yalnızca sütunlu ham parça motorundaki tek bir dik kurulum için bildirir. Aşağıdaki durumlarda bu eksikleri ortadan kaldırmaz:

- ham parça takibi birden fazla kurulumu kapsıyorsa;
- planlanan bir operasyon alttan kesme (undercut) yapan bir alet kullanıyorsa;
- programda bir torç varsa: torç, sütunlu ham parçanın hiç görmediği malzemeyi kaldırır;
- başka bir kurulumda dokunmalı bir tarama sistemi çalışıyorsa.

Bir tel erozyon programı bu notu hiçbir zaman okumaz. Ham parça simülasyonu her durumda tel kesimini reddeder ve tel yasalarını adıyla belirtir, çünkü tel kesimini tel yasaları doğrular.

Yalnızca dokunmalı tarama sistemlerinden veya torçlardan oluşan bir program hiçbir kesim yapmaz; bu nedenle operasyonları hiçbir ham parçayı değerlendirmez. Bu programı ham parça takibi değerlendirir; takip, programın ham parçasını kurulumlar arasında taşıyamadığında post, programı adını belirterek reddeder.

Bu kapsamın dışında tam fazla kesme (gouge) denetimi yürürlükte kalır.

## Kılavuzlu kurulum: Yeni kurulum

**Kılavuzlu kurulum: Yeni kurulum** penceresini açmak için **Setups** sayfasında (**Setup > Setups**) **Guided setup…** düğmesine tıklayın. Pencere dört adımdan (**Set stock and WCS now** kapalıyken iki adımdan) geçirir, yeni kurulumu tek bir geri alma adımında oluşturur ve etkinleştirir:

1. **Machine**: belgenin tezgahını veya başka bir kurulumu değiştirmeden bu kurulum için **Machine** ve **Post processor** seçin. **Post processor** listesi, seçilen tezgaha hizmet eden postları içerir ve tezgah dosyasının kendi postuyla başlar (bu post, tezgaha hizmet eden yerleşik bir post ise ve belgenin postundan farklıysa). Stock (ham parça) ve Work origin sayfalarını atlamak için **Set stock and WCS now** seçeneğinin işaretini kaldırın (varsayılan olarak açıktır): kurulum bu durumda varsayılanları kullanır ve daha önce yazılmış bir blok veya orijin uygulanmaz.
2. **Stock**: eksenlere hizalı bir bloğu **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** ve **Bottom Z** ile yerleştirmek için **Replace stock with a block** (ilk kurulum) veya **Define a block** (sonraki kurulum) seçeneğini işaretleyin.
3. **Work origin**: mevcut yönelimi koruyarak **Origin X**, **Origin Y** ve **Origin Z** değerlerini ayarlamak için **Place the origin at XYZ** seçeneğini işaretleyin (görüntü alanından seçim veya yönelim değişikliği için normal düzenleyiciyi kullanın).
4. **Review**: **Finish** öncesinde kurulum özetini kontrol eder. Atanmamış operasyonlar varken ilk kurulumu oluşturuyorsanız, devam etmek için **I understand these changes affect unassigned operations** seçeneğini işaretleyin.

Kılavuz penceresi sabit bir gövde yüksekliğini ve durum alanını korur; böylece **Back**, **Next**, **Finish** ve **Cancel** aynı satırda kalır. Devam edememenizin her nedeni hata olarak değil, sade bir ipucu olarak görünür; **Next** ve **Finish** birincil düğmelerdir. MCP aracının kılavuzu postu ayarlanmamış bırakır.

<a id="machines"></a>

## Tezgahlar

Setup grubundaki çalışma alanı düğmesi, frezeleme, tornalama, tornalama-frezeleme, plazma kesim, tel erozyon, dalma erozyon veya lazer kesim için yerleşik bir tezgah bağlar ve şerit yalnızca o tezgahın çalıştırabileceği operasyonları gösterir. Tornalama-frezeleme, tahrikli aletleri olan bir torna tezgahıdır, freze tezgahında tornalama değildir: bkz. [Tornalama-frezeleme](@/guide/check-and-post/machines.md#mill-turn). CamCraft, birkaç Tormach freze tezgahı için tezgah dosyaları da sunar. Browser içinde bir kurulumun Machine düğümünden açılan **Machines** penceresi tezgahı seçer ve düzenler. Pencerenin **Library** sayfası `.mch` tezgah dosyalarına göz atar, onları doğrular ve düzenler. Her türün nelere izin verdiği için bkz. [Tezgah türleri](@/guide/check-and-post/machines.md).

**Machines** penceresinin iki sayfası vardır: **This setup** ve **Library**. Pencere **This setup** sayfasıyla açılır. Library sayfasında bir arama kutusu ve **All**, **Shipped**, **My machines**, **In project** ve **Favourites** kaynak düğmeleri bulunur. Bunların altındaki tabloda her tezgah türü için bir grup vardır: Mill, Lathe, Mill-turn, Plasma, Waterjet, Laser, Wire EDM ve Sinker EDM. **My machines**, eklediğiniz tezgah dosyalarını listeler. Eklediğiniz bir tezgah dosyası (yeni, kopya, içe aktarma) bir yıldız alır ve yıldızı kaldırabilirsiniz. **Favourites** yıldızlı tezgahları listeler; bir tezgahın yıldızı varsa sayfa bu listeyle, yoksa **All** ile açılır. Kurulumun kullandığı tezgah her düğmede listede kalır. Arama veya bir kaynak düğmesi, eşleşme içeren her grubu açar. Ayrıntı kartı seçilen tezgahın özelliklerini gösterir. Alt bilgideki **New...** türleri listeler ve o türden yeni bir tezgah dosyası başlatır. Tabloyu veya kartı kaydırırken alt bilgi görünür kalır.

Tek tıklama, incelemek için bir tezgahı seçer ve kurulumu değiştirmez. Sayfanın üstündeki **Use for** listesi etkin kurulumun adını gösterir ve alt bilgideki düğmede bu adla **Use for <setup>** yazar. Seçili tezgahı etkin kuruluma tek bir geri alma adımında atamak için düğmeye tıklayın veya tabloda geçerli, bağlı olmayan bir satıra çift tıklayın (Ctrl+Z veya Cmd+Z önceki tezgahı geri getirir). Pencere, etkin olmayan bir kurulumu gösterebilir. Bu durumda Library sayfasında `<setup> is not the active setup` yazar; düğme ve çift tıklama yine de etkin kurulumun tezgahını yazar. Seçili tezgah zaten bağlıysa düğme kapalıdır ve `Cannot assign:` bunu belirtir. Doğrulamadan geçemeyen bir tezgah `Cannot assign - fails validation` gösterir; ret nedenleri Issues satırlarıdır.

Tezgah listesinde, alet kitaplığı penceresinin tutucu listesinde, kesme satırlarının malzeme listelerinde ve alet kılavuzunun kaynak alet ve tutucu listelerinde, açık listenin üstünde bir metin alanı vardır. Yazdıkça öğeler süzülür (büyük/küçük harf ayrımı yapılmaz, adın herhangi bir bölümü); ok tuşları hareket ettirir, Enter seçer, Escape ise listeyi kapatır ve eski değeri korur.

Bir tezgah dosyası eksen hareket mesafesi, devir sayısı aralığı ve rijit kılavuz çekme desteği gibi bilgileri belirtir. CamCraft, post işleminden önce programı bağlı tezgahın belirttiği bu bilgilere göre denetler. Tezgah dosyası, gerçek bir tezgahın güvenle çalıştırılabileceğinin garantisi değildir: dosyadaki sayıları tezgahınızın el kitabıyla karşılaştırın.

## Farklı tezgahlardaki kurulumlar

Kurulumlar farklı tezgahlarda veya postlarda bulunabilir. Bu tür her grubun takım yolları kendi tezgahına göre oluşturulur ve Post, her tezgah ve post için, her biri kendi tezgahına göre denetlenen bir NC dosyası yazar.

<a id="setup-sheets"></a>

## Kurulum föyleri

Setups sayfası, her kurulumun aletlerini değiştirme sırasıyla, kesim ve hızlı hareket uzunlukları ile tahmini süreyle birlikte listeler. **Export setup sheets…** her kurulum için bir metin sayfası yazar. Post işlemi bunları yazmaz.

Oluşturulan her operasyon kendi tahmini süresini de gösterir: Browser satırında ("est 2:06"), Properties sayfasının durum bandında ve Tool list listesinde aletinin altındaki kendi satırında; burada kesim süresi ile hızlı hareket süresi ayrı ayrı verilir (kesim süresi, döngülerin bekleme sürelerini içerir). Güncelliğini yitirmiş, başarısız olmuş, engellenmiş veya hiç oluşturulmamış bir operasyon süre göstermez ("stale" veya "-"), hiçbir zaman 0 göstermez. Tool list listesindeki her alet satırı, o aletin operasyonlarının toplamına aletin her yüklenişi için 20 s eklenmiş halidir; bu ek süre ayrı bir "tool change" (alet değişimi) satırı olarak gösterilir. Bir operasyon güncel değilken eski yolu alet satırında sayılmaya devam eder; bu nedenle operasyonu yeniden oluşturana kadar operasyon satırlarının toplamı alet satırını vermez. MCP üzerinden `get_job`, güncel her operasyon için `est_s`, `est_cut_s` ve `est_rapid_s` değerlerini saniye cinsinden verir.

**Entry positions (pre-drilled)** açık olan bir operasyonun satırı altında föy, operatöre önce giriş deliklerini delmesini söyler. Takım yolu güncelse ve delinmiş deliklerden aşağı iniyorsa föy her girişi listeler: konumunu, oradaki dalmanın en düşük Z değerini, matkabın çapını ve Drill operasyonunun adı ile aletini. Yol hiçbir delinmiş delikten aşağı inmiyorsa (örneğin matkap çok dar olduğu için), föy bunu ve operasyonun kendi girişinin geçerli kaldığını belirtir. Takım yolu güncel değilse föy, giriş konumlarının bilinmediğini belirtir: operasyonu oluşturun. Konumlar, operasyonun düz bir ilerleme inişinin, aynı kurulumdaki daha önceki bir Drill operasyonunun inişiyle 0.001 mm içinde çakıştığı yerlerdir. Bu anahtarı açık olmayan bir operasyon hiçbir şey yazdırmaz.

Her sayının hangi birimi ve sıfır noktasını kullandığı için bkz. [Birimler ve koordinatlar](@/guide/reference/units-and-coordinates.md).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

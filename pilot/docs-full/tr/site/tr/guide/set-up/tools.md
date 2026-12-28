+++
title = "Aletler ve alet kitaplıkları"
description = "Alet oluşturun, tutucuları ve alet numaralarını ayarlayın ve CamCraft alet kitaplıklarını alıp verin."
weight = 3
aliases = ["guide/tools/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

<a id="create-and-edit-a-tool"></a>

## Alet oluşturma ve düzenleme

Şeridin solundaki {{ <icon name="tools" /> }} **Tools** öğesini açın. **New...**, ardından **New tool…** komutunu seçin, alete benzersiz bir ad verin ve türünü seçin. Kesici, kesme ağzı, sap, tutucu, devir ve ilerleme değerlerini girin. Aleti kaydetmek için **Add tool** düğmesini seçin.

**Tools** komutu, yerleştirilebilir bir panel değil, ayrı bir **Tool library** penceresi açar. Properties başka bir konuyu gösterirken bu pencereyi görünüm alanının yanında açık tutabilirsiniz. Eski Tool library yerleşik paneli sekmesi artık yoktur. **View > Tool library…** de pencereyi açar. **Cutting tools** sayfasında işin aletleri için **Document**, yerleşik aletler için **Catalog** seçeneğini seçin. Alet türü ve ad filtreleri her iki kaynağa da uygulanır. **My library**, kendi alet parçalarınızı gösterir (bkz. [Alet parçaları ve yığınları](#tool-components-and-stacks)).

Pencerenin her sayfada bir üst bilgisi ve bir alt bilgisi vardır. Üst bilgide geri dönüş yolu, sayfanın adı ve **Cutting tools** ile **Holders** sekmeleri bulunur. Alt bilgide bir ipucu ve sayfa düğmeleri görünür: listede **Close**, açık bir alette ise **Duplicate**, **More**, **Revert** ve **Apply**. Yeni bir alette burada **Cancel** ve **Add tool** bulunur.

Düzenleyicide henüz uygulamadığınız bir taslak varken **Duplicate** devre dışıdır: alet alanları, bir tutucu seçimi veya bir Custom tutucu ana hattı, içe aktarılmış veya yeniden yerleştirilmiş bir gövde ya da kayıtlı olandan farklı bir parça yığını. Fareyle üzerine gelindiğinde görünen metin, uygulanmamış değişiklik içeren her taslağın adını belirtir. **Apply** bunların hepsini uygular. Devre dışı düğmeye tıklamak hiçbir şey yapmaz ve taslağı korur. Taslağı uyguladıktan sonra Duplicate yeniden çalışır. **More** altındaki **Export…** ve **Save to My tools** de aynı nedenle bekler: yazdığınız değerleri değil, kayıtlı aleti yazarlar.

Alet listesinde, tek bir arama kutusu (**Search tools**) içeren bir başlık satırı vardır. Arama; adı, türü, çapı, tutucuyu, alet numarasını, parça numarasını ve satıcıyı tarar. Başlıkta "N of M tools" görünür. Soldaki şerit her alet kategorisini gösterir. Listede bir **Recipes** sütunu ve bir **in document** sütunu bulunur.

Listeyi sıralamak için bir sütun başlığına tıklayın: ilk tıklama A'dan Z'ye, sonraki Z'den A'ya sıralar, üçüncüsü ise listenin sıralanmadan önceki özgün düzenine döner. **T** ile **Recipes** arasındaki başlıklar sıralama yapar; çizim ve işaret sütunları yapmaz. Sıralama yalnızca görünümü değiştirir: hiçbir aleti değiştirmez ve Undo geçmişine hiçbir şey eklemez.

Document listesinde **Holder** sütunu, bir aletin hangi tutucuya sahip olduğunu belirtir:

| Tutucu | Alette bulunan | Referans boyu |
|---|---|---|
| Bir ad, örneğin "BT40 ER32 x 115" | bir kitaplık tutucusu | referans boyu artı dışarıda kalan boy |
| **Drawn** | çizilmiş bir tutucu profili | **Unknown** |
| **Body** ve bir dosya adı | içe aktarılmış bir gövde | **Unknown** veya torna gövdesi için bir kısa çizgi |
| **Assembly** | bir parça yığını | bir kısa çizgi: yığınını görmek için aleti açın |
| **No holder** | tutucu yok | bir kısa çizgi |

Çizilmiş bir profil ve içe aktarılmış bir gövde referans boyu belirtmez; CamCraft de ana hattan bir değer tahmin etmez. Çarpışma denetimlerinin ne kullandığını görmek için fareyi Holder hücresinin üzerine getirin. **No holder** olan bir frezeleme aleti için denetimler, aletin ölçülerinden elde edilen tutucu silindirini kullanır ve metin bu silindirin boyutunu verir.

Bir belge aletini bu pencerede değiştirmek için Document listesinde seçin ve **Edit...** komutunu seçin. Alet, çizimi alanların yanında olacak şekilde pencerenin tamamını kaplar; **‹ List** listeye döner. Alanlar **Tool**, **Geometry**, **Holder**, **Cutting data** ve **Details** (malzeme grubu ve katalog bilgileri) bölümlerinde yer alır. Alanları değiştirin ve **Apply** öğesini seçin: sayılar, tutucu ve ad tek bir geri alma adımıdır. Bunlardan biri reddedilirse hiçbir şey kaydedilmez ve yazılan her değer yerinde kalır. Aletten **‹ List**, başka bir sayfa veya **Close** yoluyla ayrıldığınızda da değişiklikleriniz uygulanır. **Revert** bunları atar. Pencere kendi taslağını tutar; buraya yazmak ayrı bir Properties taslağının üzerine yazmaz. Pencerede bir alet seçmek, Properties panelinin hedefini değiştirmez.

Açık bir alet; adı, alet numarasını, kesme ağızlarını, helis açısını, alet malzemesini ve merkezden kesme özelliğini gösterir. Ayrıca dışarıda kalan boyu ve ondan elde edilen referans boyunu gösterir. Sap, tutucunun sıkma aralığının dışındaysa bir sıkma aralığı denetimi bunu size bildirir. Dışarıda kalan boy, siz kendi ölçünüzü yazana kadar aletin tutucu dışındaki boyunu (kesme ağızları ve sap birlikte) izler. Bu boydan hiçbir zaman daha uzun olamaz: daha kısa bir alet bu değeri düşürdüğünde sayfa bunu belirtir. Varsayılan görünüm, aletin ölçekli bir yandan çizimidir.

Ayrılmış yuvaları olan bir makinede alet eklediğinizde pencere, **Add tool** düğmesinin vereceği sonraki alet numarasının aynısını gösterir. Tarama sistemi yuvalarının tümü kullanımda olan bir makine için, ne yapılacağını söyleyen bir ret iletisi verilir. Aletin devri, takılı makinenin mil devir aralığının dışındaysa pencere ve MCP `add_tool` aracı hemen uyarır. Makine denetimi çözümü belirtir: aletin devrini düzenleyin veya kesim verilerini uygulayın.

Ayarlarını Properties panelinde düzenlemek için bir belge aletini yine Browser içinden seçebilirsiniz. **Edit tool shape** mevcut şekil penceresini açar; Properties başka bir aleti gösteriyorsa, şekil düzenlemesi için önce bu alete geçer. Düzenlemeler ve içe aktarmalar geri alma geçmişine girer. Bir geometri değişikliği, aleti kullanan operasyonların güncelliğini yitirmesine neden olabilir. Post işleminden önce bu operasyonları yeniden oluşturun.

Tool library penceresindeki **Catalog** kaynağı yerleşik aletler sunar. Mevcut bir kaydı belgeye kopyalamak için yanındaki **Add** düğmesini seçin. Kopya daha sonra düzenlenebilir. Düzenleyicinin **Details** bölümü malzeme grubunu, parça numarasını, satıcıyı, kaplamayı ve notları saklar; helis açısı **Geometry** bölümündedir. Bunlar hem projede hem kütüphanede aletle birlikte taşınır. İçe aktarma, aletleri parça numarasına göre değil, ada göre eşleştirir.

Bir kılavuz, sağ veya sol yönünü saklar. Kılavuz düzenleyicisinde bir **Left-hand tap** onay kutusu vardır. Satır ipucu, `leftHandTapping` bildirmeyen bir postun, post işlemi sırasında bu kılavuzu reddettiğini belirtir. Eski aletler sağ yönlüdür. Haas postu, sol rijit kılavuz çekmeyi M04 altında G74 olarak yazar. Diğer yerleşik postların hiçbiri sol kılavuz çekme döngüsü yazmaz; bu nedenle CamCraft, bu postlarda sol kılavuzu post işlemi sırasında, herhangi bir NC dosyası yazılmadan önce reddeder. İleti, operasyonun adını belirtir: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Sağ yönlü çıktı değişmemiştir. Yön bilgisi projelerde, alet kitaplıklarında ve geri alma işlemlerinde aletle birlikte taşınır.

Bir kesici de sağ veya sol yönünü saklar. Mili döndüren her alet türünde bir **Left-hand cutter (M4)** satırı vardır. Sol kesici, post çıktısına `M4` yazdırır. Mili ters döndüremeyen bir post, sol kesiciyi hem oluşturma sırasında hem de post işlemi sırasında, iletide adını belirterek reddeder. Yönün değiştirilmesi, aleti kullanan operasyonların güncelliğini yitirmesine neden olur. Sol kesici içeren bir proje, 83 veya daha yeni proje dosyası sürümü gerektirir.

`Tool shape: <name>` penceresini açmak için **Edit tool shape** komutunu seçin. Önce tutucu kitaplığı, ardından **Body** ve **Profile** sekmeleri gelir. Gövde içe aktarmaları ve çizilmiş profiller burada düzenlenir; aletin ayarları Properties panelinde kalır. **Close** şekil penceresini kapatır ve aleti korur.

Yandan önizleme, çarpışma denetiminin kullandığı tutucu bantlarını çizer. Değiştirmediğiniz makine varsayılanı bir tutucu için önizleme, denetimlerin kullandığı ihtiyatlı parametre silindiri alt sınırını da içerir. 3D gövde görünümü, bir Pick düğmesi uç veya eksen seçimi için etkin durumdayken görünür.

Alet kütüphanesi penceresinin 3D önizlemesi, kesici kısmı olan her alette helisel kanallar çizer: parmak, küresel uçlu ve köşe radyüslü frezeler, konik (pah) freze, kama kanalı, T-yiv, kırlangıç kuyruğu ve lolipop kesiciler, form freze, diş açma frezeleri, helisel matkap ve kılavuz. Kanal sayısı ve helis açısı aletten gelir. Torna aletleri, tarama sistemi, elektrot ile ışın ve tel aletleri düz bir döner model olarak kalır. Kanallar yalnızca görseldir: çarpışma, fazla kesme ve doğrulama denetimleri, simülasyon ve takım yolları aletin döner zarfının tamamını korur. Bir tema, tutucuyu, sapı ve kanalları `tool_model_holder`, `tool_model_shank` ve `tool_model_flute` anahtarlarıyla renklendirir.

**Waterjet nozzle**, su jeti tezgahları için bir alet türüdür (bkz. [Tezgah türleri](@/guide/check-and-post/machines.md)).

**T-yivi, kama yuvası ve kırlangıç kuyruğu kesicileri**, bir [Yiv Serbest Kesme](@/guide/operations/operations-2d.md#slot-undercut) operasyonuyla serbest kesme kesimi yapar. Çap başın çapıdır, kanal boyu başın yüksekliğidir, sap çapı ve boyu ise boynun çapı ve boyudur. Kırlangıç kuyruğu kesicide ayrıca alt yüzü ile yan yüzü arasındaki açı olan **Flank angle** ve uç köşesinin radyüsü olan **Corner radius** bulunur. Baş, o köşenin ekvatorunda, yani ucun bir köşe radyüsü üzerinde en geniştir; 0 köşe radyüsü keskin köşe demektir. Serbest kesme geometrisi, fazla kesme denetimleri ve ham parça simülasyonu köşe radyüsünü okur, alet düzenleyicisi de onu gösterir.

**Lollipop cutter**, daha dar bir boyun üzerinde küresel bir başa sahiptir. Çap, kürenin çapıdır. Kanal boyu, kürenin yüksekliğini değil, boynun küreden ayrıldığı yeri belirtir: küre, ucun üzerinde bir çap yüksekliğe kadar devam eder. 4 mm boyunlu 10 mm'lik bir küre, 5 mm ile yaklaşık 9.583 mm arasında bir kanal boyunu kabul eder; 10 mm kanal boyu reddedilir. Sap çapı ve boyu boynun çapı ve boyudur ve belirtilen kesici kürenin tamamını içermelidir. Fazla kesme denetimleri ve ham parça simülasyonu kürenin tamamını değerlendirir.

**Centre cutting**, kesicinin malzemeye dalma yapıp yapamayacağını belirtir. Bunu gerçek aletin teknik özelliklerine göre ayarlayın. Tornalama aletlerinde ayrıca yönlendirme veya temas ettirilerek ölçülen köşe ayarları vardır. Bunlar tezgahta temas ettirilerek ölçülen noktayı tanımlar; bkz. [Tornalama](@/guide/operations/operations-turning.md).

### Katalogdaki torna aletleri

Yerleşik katalogdaki beş torna aleti (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` ve `TD-1732-60`) alet malzemesi olarak karbür belirtir, bu nedenle kesim verileri önerileri bu aletler için sonuç verir. `TN-1600-0R8` 2500 rpm ile başlar; bu değer Tormach 15L Slant-PRO'nun mil sınırı içindedir, bu nedenle o tezgahtaki ilk alın tornalama operasyonu post edilir.

## Ahşap ve plastikler için kesim verileri

Bir operasyonun **Feeds** sekmesinde **Cutting data** bölümünü açın ve **Workpiece material** seçin. Seçenekler arasında **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** ve **HDPE** bulunur. Listede ayrıca kendi kesim verileri satırları olan **Copper (C11000)** metali de vardır. Aletin **Tool material** ve **Flutes** değerlerini de belirtin. Öneri; kesme hızını, diş başına ilerlemeyi, mil devrini ve ilerleme hızını gösterir. **Apply suggestion**, mil devrini ve ilerlemeyi geri alınabilir tek bir değişiklik olarak yazar; önce operasyon sayfasındaki diğer düzenlemeleri uygulayın veya geri alın.

Örneğin karbür parmak frezeyle işlenecek bir kontrplak cep için Plywood, Carbide ve kesicinin gerçek kanal sayısını seçin. Uygulamadan önce önerilen devri (rpm), ilerlemeyi ve varsa tezgah sınırı notlarını okuyun. Router malzeme tabloları, diş başına ilerlemeyi seçmek için kesici çapını kullanır. Mil sınırı önerilen devri değiştirir ve diş başına ilerlemeyi korumak için ilerleme hızını o devirde yeniden hesaplar; gösterge bunu yaptığında belirtir. Bunlar başlangıç önerileridir: bunları kesicinin ve tezgahın teknik özellikleriyle karşılaştırarak kontrol edin.

Eksik bir malzeme, alet malzemesi veya kanal sayısı, nedeniyle birlikte **No suggestion** sonucunu verir. Adı belirtilen girdiyi sağlayın; CamCraft bunu tahmin etmez. Alet düzenleyicisinin **Cutting data** grubunda ayrıca her malzeme için kendi devir ve ilerleme değerlerinizi saklamaya yarayan **Add material row** bulunur. **Apply** bu satırları kaydeder. Yinelenen bir malzeme veya pozitif olmayan bir devir ya da ilerleme, aletin adı belirtilerek reddedilir. Satırlar ve malzeme seçimi projeyle birlikte taşınır.

## Reçeteler

Tool library penceresinde açık bir aletin **Cutting data** bölümü, her iş parçası malzemesi için bir reçete tutar. Reçete, aletin o malzemeye ait devir sayısı ve ilerleme hızıdır. Bölüm bunu en üstte açıklar. Ham parça malzemesinin satırında bir yıldız bulunur. Her satır ayrıca kendi devir sayısı ve ilerleme hızından elde edilen kesme hızını ve diş başına ilerlemeyi gösterir.

- **Add material…**, aletin henüz satırı olmayan bir malzeme için satır ekler.
- **Suggest feeds and speeds**, bir satırı kesim verileri tablolarından ilerleme ve devir değerleriyle doldurur.
- **Copy recipes from tool…**, başka bir aletin satırlarını kopyalar.

Satırları saklamak için **Apply** öğesini seçin. Önerilen her değeri kesicinin ve tezgahın teknik özellikleriyle karşılaştırarak kontrol edin.

<a id="holders-and-profiles"></a>

## Tutucular ve profiller

Özel gövdesi olmayan bir frezeleme aleti, çapı ve boyu ile belirtilen tutucu silindirini kullanır. Düzenleyicinin **Profile** sekmesi **Draw holder** ve **Draw cutter** seçeneklerini sunar. Özel tutucu profili; eksenel konumlar, yarıçaplar ve isteğe bağlı yay yarıçaplarından oluşan bir tablodur. Onu saklamak için **Apply profile** öğesini seçin. **Draw cutter** kesici, boyun ve sap ana hattını düzenler; bu ana hattı saklamak için **Apply cutter** öğesini seçin.

Tutucu profilinin altındaki **Holder library**, yerleşik BT30, BT40, CAT40, Tormach TTS ve düz saplı tutucuları sunar. **Library holder** seçin, mastar boyunu ve çıkıntı boyunu ayarlayın ve **Apply holder** öğesini seçin. Mastar boyu, milin mastar çizgisinden tutucu burnuna kadar ölçülür. Çıkıntı boyu, alet ucundan tutucu burnuna kadar ölçülür. Seçici, alet sapının seçilen sıkma sistemine geçme uygunluğunu denetler. Alet, uygulanan tutucuyu kütüphanedeki adıyla saklar ve Özellikler o kaydın tutucu çapını ve boyunu gösterir. Profil tablosu onun ana hattını gösterir. Bir noktayı düzenleyip **Apply profile** öğesini seçerseniz tutucu özel bir profile dönüşür.

Kütüphane tutucusu bir referanstır: kayıt adı, mastar boyu ve çıkıntı boyu aletle birlikte taşınır. Bu nedenle düzeltilen bir kütüphane kaydı, onu adıyla belirten aletlere de ulaşır. Bilinmeyen bir kayıt veya geçersiz bir geçme, adı belirtilerek reddedilir; CamCraft yerine başka bir tutucu koymaz. Değiştirilmemiş bir ana hattı uygulamak referansı korur. Bir noktayı düzenlemek onu özel yapar.

**Uyumluluğu bozan dosya değişikliği:** tutucu referansları, proje biçimi sürüm 70 veya üstünü ve `.camtools` sürüm 4 veya üstünü gerektirir. Yalnızca proje sürümü 69'u veya alet kütüphanesi sürümü 3'ü destekleyen eski yapılar bu yeni dosyaları reddeder. Eski bir çizilmiş kopya, aynı ana hatta sahip özel bir profil olarak yüklenir. Eski bir tutucu silindiri kendi ölçülerini korur; ikisi de sessizce kütüphane referansına dönüştürülmez.

Tutucu kütüphanesinde artık daha fazla koni ve tutucu var:

- HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 ve router ISO30 tutucuları; her biri ER pens tutucuları ve Weldon yandan sıkmalı tutucularla. Her HSK konisi aynı zamanda bir tezgah dosyasının adıyla belirtebileceği bir mil bağlantısıdır.
- ER ve Weldon burunlu BT50 ve CAT50 tutucuları.
- SK50 tutucuları (ER16 - ER50, Weldon) ile BT40, CAT40, SK40, BT50, CAT50 ve SK50 konilerinde ER50 pens tutucuları.
- TTS, HSK-A125 ve HSK-E25 dışındaki her konide DIN 69882-8 sıcak geçme (shrink-fit) tutucuları. Seçici bunları tek bir "<taper> Shrink" kaydı altında gruplar, örneğin "HSK-A100 Shrink".
- HSK-A63 üzerinde, 6 ile 32 mm arasındaki delikler için hidrolik genleşmeli tutucular. Seçici tek bir satır gösterir: "HSK-A63 Hydraulic". Gövde, gerçek tutucudan daha geniş tek bir düz silindir olarak çizilir, böylece denetim güvenli tarafta kalır.
- ER11 ile ER40 arasında yerleşik ER pensleri. Yerleşik bir ER pens tutucusu, bir pens ve yerleşik bir yekpare alet birlikte bir alet tertibatı oluşturur.

Alet kütüphanesi penceresinin **Holders** sekmesi **Holders** sayfasını açar. Sayfanın arama kutusu **Search taper, clamp, size or name**; koniyi, sıkma sistemini, bir boyutu ve adı okur. Kütüphane tutucuları her koni için bir katlanır bölümde yer alır; kendi tutucularınız ayrı bir listededir. Bir tutucunun bilgilerini ve onu kullanan aletleri görmek için tutucuya tıklayın veya odaklanılan satırda Enter ya da Space tuşuna basın. Yerleşik bir tutucu düzenlenemez. Düzenleyebileceğiniz bir tutucu oluşturmak için **Copy as user holder** öğesini seçin. Kullanıcı tutucusu bir formda açılır: koni, sıkma sistemi, sıkma aralığı, mastar boyu ve çaplar. Bir çizim, mil burnunu ve sap aralığını gösterir. **Apply**, tutucuyu kullanan her aleti tek bir geri alma adımında günceller. CamCraft, bir aletin geçmesini bozan düzenlemeyi reddeder ve aletin adını belirtir.

Formda **Body diameter**, gövdenin flanşın altındaki en geniş çelik kısmıdır. Onu yalnızca sıcak geçme tutucu düzenler: ER veya Weldon gövdesi burnu kadar geniştir, bu nedenle orada **Nose diameter** değerini düzenleyin. **Largest diameter** salt okunurdur ve çizimdeki değeri gösterir: flanş veya gövde, hangisi daha genişse. Flanşın gövdesini örttüğü bir sıcak geçme tutucu, çeliğinden daha küçük bir gövdeyle geri okunamaz: form ve `edit_user_holder` MCP aracı onu adını belirterek reddeder ya da tutucu parça düzenleyicisinde açılır.

**Export…**, belgedeki kullanıcı tutucularını bir tutucu dosyasına (`.camcomponents`) yazar. **Import…** böyle bir dosyayı okur ve içindeki tutucuları tek bir geri alma adımında belgenin kullanıcı tutucuları olarak ekler. `export_holders` ve `import_holders` MCP araçları da aynısını yapar.

Kullanıcı takım tutucusu formu, ana hattı nokta nokta da düzenleyebilir. **Edit outline…**, **Outline points** tablosunu açar: her nokta için bir satır; satırda mm cinsinden **Height** ve **Radius** değerleri ile satırı silmek için bir çöp kutusu bulunur. **Add point** bir satır ekler, **Cancel outline** ise düzenlemeden vazgeçer. Her hücre 0 ile 1000 mm arasında bir uzunluk alır; uzunluk olmayan veya bu aralığın dışında kalan bir değer, hücrenin adıyla (örneğin "Point 3 radius must be from 0 to 1000 mm") reddedilir ve hiçbir şeyi değiştirmez. Eksen üzerindeki iki noktada ve silinmesi halinde üçten az nokta kalacak olan noktalarda çöp kutusu yoktur. **Apply outline**, hâlâ yazmakta olduğunuz bir değeri de alır; bu tek bir geri alma adımıdır ve takım tutucuyu kullanan her aleti günceller. **Import model (STEP)…**, ana hattı bir `.step` veya `.stp` dosyasından alır. Sıkma yapan bir takım tutucuda (ER pens, Weldon deliği veya sıcak geçme deliği) ana hat, takım tutucuyu burun yüzünden referans çizgisine kadar kapsamalıdır ve bu aralık boyunca yarıçapı, takım tutucunun sıktığı en büyük sapın yarıçapından büyük olmalıdır. Sıktığı deliğin içinde kalan bir ana hat veya STEP gövdesi, adı, yükseklik ve yarıçap belirtilerek reddedilir ve hiçbir şey uygulanmaz. Alanlarda uygulanmamış değişiklikler varken iki düğme de devre dışıdır.

Ölçüleri gerçek montajla karşılaştırarak kontrol edin. Bir kütüphane kaydı, tezgahınıza takılı takım tutucuyu ölçmez.

<a id="imported-and-modular-tool-bodies"></a>

## İçe aktarılan ve modüler alet gövdeleri

Bir gövde içe aktarmadan önce aleti ekleyin. **Body** üzerinde **Import body…** seçeneğini belirleyin ve bir STEP, STL veya OBJ takım tutucu ya da montaj modeli seçin. Mile takılan bir alet için **Tool axis (model direction, tip to spindle)** ve **Tip offset (model origin above the tip)** değerlerini ayarlayın. **Pick tip** ve **Pick axis** bunları önizleme görüntüsü üzerinden yerleştirebilir. Yerleşimi kaydetmek için **Apply body** seçeneğini belirleyin. Yörünge döndürme, yakınlaştırma ve seçimler, uygulanana kadar önizlemeyi değiştirir.

Bir tornalama takım tutucusu, radyal yönü ve mil yönünü, ayrıca tornalama koordinat sisteminde bir uç noktası kullanır. Bir delik kateri kendi gövde koordinat sistemini seçebilir. Gövdeyi uygulamadan önce önizlemeyi ve varsa kesici uç bölgesi ayarlarını kontrol edin.

İçe aktarılan bir gövde birden çok modüler parça içerebilir. **Assembly** bölümü her parçayı ve adlandırılmış koordinat sistemlerini listeler. Bir STEP, STL veya OBJ adaptörü ya da sıkma ünitesi eklemek için **Attach piece…** seçeneğini belirleyin. **Target CSYS** ve **Piece CSYS** alanlarının boş bırakılması, benzersiz bir ISO 13399 `MCS` ve `CSW` çifti arasında otomatik bir çakıştırma ister. Belirsiz bir çakıştırmayı çözmek için **Target piece** seçeneğini belirleyin ve iki koordinat sisteminin adını girin. Parça listesi sıfırdan başlayan dizin numaraları kullanır. **Remove** bir parçayı geri alınabilir bir değişiklik olarak kaldırır; son parçayı kaldıramaz.

STL ve OBJ, adlandırılmış STEP koordinat sistemlerini taşımaz. Otomatik montaj için uygun koordinat sistemleri yoksa, uygun şekilde adlandırılmış STEP modellerini veya [MCP](@/guide/automate/mcp.md) üzerinden sunulan açık yerleştirme seçeneklerini kullanın. CamCraft, eksik veya belirsiz çakıştırmalarda tahmin yürütmek yerine reddeder. Birleştirilmiş gövde, projeyle ve alet kütüphanesiyle birlikte kaydedilir.

**Clear body** uygulanmış bir gövdeyi kaldırır. Bu durumda bir frezeleme aleti, takım tutucu silindirine geri döner. Gövdesi olmayan bir tornalama aletinin değerlendirilen bir takım tutucusu yoktur. Operasyonun uyarılarını ve [ret iletilerini](@/guide/reference/refusals.md) okuyun.

<a id="tool-components-and-stacks"></a>

## Alet parçaları ve parça yığınları

Bir alet parçalardan oluşturulabilir: örneğin bir takım tutucu, bir pens ve bir kesici gövdesi ya da bir torna takım tutucusu ve bir kesici uç. Bir aleti oluşturan parçaların listesi, o aletin parça yığınıdır. Belge, ortak parçaların bir tablosunu tutar. Bir parçada yapılan düzenleme, onu kullanan her aleti tek bir geri alma adımında günceller ve bu aletlerin operasyonları Stale durumuna geçer. CamCraft, bir aletin kullandığı bir parçanın silinmesini ve parçaları birbirine geçmeyen bir yığını, adını belirterek reddeder.

CamCraft, ISO 1832 kesici uç kodlarını ve ISO 5608 takım tutucu kodlarını okur. Bir kesici ucun takım tutucunun yuvasına geçtiğini ve bir sapın bir bağlantıya geçtiğini kontrol eder. Her uyuşmazlığın adlandırılmış bir nedeni vardır.

Alet kütüphanesi penceresinde:

- **Tool** sekmesi, aletin **Component stack** bölümünü gösterir. **Apply stack** bunu tek bir geri alma adımı olarak uygular. **Detach to standalone tool**, aleti parçalarla bağlantıları olmadan korur.
- Yığın, tüm yığının referans boyunu, kesme çapını ve köşe radyüsünü gösterir. **Swap**, tek bir geri alma adımında, bir parçanın yerine geçme bakımından uygun başka bir parça koyar.
- **My library** kaynağı, parça kütüphanenizi ve belgenin parça tablosunu gösterir. **Show compatible parts** yalnızca seçili parçaya geçen parçaları gösterir.
- Parça düzenleyicisi; adı, kesici uç kodunu ve takım tutucu referans boyunu düzenler. Düzenleyicinin **Apply** düğmesi, o parçadan oluşturulan her aleti tek bir geri alma adımında günceller.

Çok yuvalı, değiştirilebilir uçlu satıh frezeleme aletleri ve parmak frezeler, tüm alet kayıtlarını belgenin parçalarından alır: ağız sayısı, ağız boyu, merkezden kesme, alet malzemesi ve kesme satırları. Ortak kesici uçta yapılan tek bir düzenleme, bu türden her aleti günceller.

Yuvarlak veya Weldon delikli bir VDI kovanındaki delik kateri de bir tornalama aleti oluşturur. Yığın eksenel istasyona oturur, yönlendirme yuvanın ve kesici ucun sağ/sol yönünden türetilir ve kater, kovanın belirttiği delik dayamasına veya kendi belirtilen çıkıntı boyuna göre dayanır. Çıkıntı boyu, katerin satırındaki **Stick-out** değeridir: deliğin burun yüzünden kesme noktasına olan mesafe. Bu, dayaması olmayan boydan boya bir delikte de çalışır; bu durumda belirtilmiş bir dayama yalnızca katerin ne kadar derine girebileceğini sınırlar. Belirtilmiş bir çıkıntı boyu delik dayamasına göre önceliklidir; delikteki bir adaptör de çıkıntı boyu belirtebilir. Yığının değerleri, çıkıntı boyunu ve bunun katerin çapına oranını gösterir. Güvenlik mesafesi bantları, kater belirtilen çıkıntı boyundayken, kovan ve kater birlikte olmak üzere tüm yığının gövdeleri üzerinden okunur. 0 veya daha küçük olan, delikte hiç sap bırakmayan veya sapı delik dayamasının ötesine iten bir çıkıntı boyu, adı belirtilerek reddedilir. Kovanın ekseni boyunca uzanmayan bir delik, bir VDI bloğu ve bir parçasının torna gövdesi olup bir diğerinin olmadığı bir yığın, adı belirtilerek reddedilir; bkz. [Bir ret iletisini okuma](@/guide/reference/refusals.md).

CamCraft, yuvarlak veya Weldon delikteki bir kater ya da adaptör sap çapının (D) 4 x katından fazla dışarı çıktığında veya sapının 3 x D'den az bir kısmı delikte sıkıldığında da hiçbir şeyi engellemeden uyarır. Bunlar, CamCraft'ın çelik bir delik kateri için belirttiği önerilen sınırlardır. Yığın uyarıyı gösterir (örneğin "overhang 4.6 x D exceeds 4 x D") ve MCP `get_tool_assembly` yanıtı o yuvada bir `warnings` listesi verir. Çapı bilinmeyen bir sap için uyarı verilmez. Kendi kateriniz için kater üreticisinin gerçek sınırlarını kontrol edin.

Bir tornalama aleti, bir torna takım tutucusu veya delik kateri ile bir kesici uçtan oluşturulabilir. **Component stack**, torna takım tutucularını ve bunlara geçen kesici uçları sunar. Uç radyüsünü, yönlendirmeyi ve iç teğet daireyi gösterir. Yığın; uç radyüsü merkezindeki uç noktasını, yönlendirmeyi (1 ile 8 arası), uç radyüsünü ve tüm yığın için tek bir güvenlik mesafesi gövdesini verir. Kesici uçta yapılan bir düzenleme, onu kullanan her aleti günceller.

Proje, parça tablosunu ve her aletin parça yığınını kaydeder (proje dosyası sürümü 84). Kendi parçalarınız, yerleşik takım tutucuların ve başlangıç aletlerinin yanında bulunan kullanıcı parça kütüphanesi `components.camcomponents` içindedir. **Save to My library** bu kütüphaneye bir parça ekler. Kütüphanedeki bir değişiklik, bir projeye yalnızca **Sync from library** seçeneğini belirlediğinizde girer; bu tek bir geri alma adımıdır. Bir projeyi açmak, hiçbir zaman kendiliğinden bir kütüphane değişikliği uygulamaz.

Parça kütüphanesi, isteğe bağlı kayıtlar olarak bir parçanın frezeleme kesicisi bilgilerini ve bir kesici ucun çalışma verilerini de saklar. **Sync from library**, kütüphane kaydının belirttiği değerleri, aynı parça düzenlemesi üzerinden ve ona bağlı aletlerle birlikte tek bir geri alma adımında belgeye kopyalar. Bir alanı içermeyen eski bir kütüphane kaydı, belgedeki değeri korur. Kütüphane, bir torna gövdesini ve bir ağ kaydını yine reddeder.

**My library**, dosya var olana kadar "My library is empty" iletisini gösterir ve ilk kaydetmenin dosyayı oluşturacağı yolu belirtir. O satırdaki **Change location…** bir klasör seçici açar ve **My library** kütüphanesini seçtiğiniz bir klasöre taşır; **Default location** geri döndürür. Seçim, yeniden başlatmadan sonra da korunur. CamCraft önce yeni klasörü kontrol eder: göreli bir yol, bulunmayan bir klasör veya oradaki okunamayan bir kütüphane dosyası "My library location not changed: ..." iletisiyle reddedilir ve eski konum kalır. Kütüphane dosyası olmayan yeni bir klasöre kendi kayıtlarınızın bir kopyası konur; eski dosyaya dokunulmaz.

Parça düzenleyicisindeki **Body from file…**, bir parçanın gövdesini bir STEP, STL veya OBJ dosyasından ayarlar; bu tek bir geri alma adımıdır ve bu adımda parçadan oluşturulan her alet yeniden türetilir. Gövde değerlendiricisini seçin: Spindle (mil) veya Lathe (torna). Bir STEP dosyası kendi ISO 13399 koordinat sistemlerini getirir; bir STL veya OBJ dosyası için **Mesh body** (ağ gövdesi) grubu, her koordinat sistemi için bir ad, bir orijin, bir Z ekseni ve bir X ekseni alır (**Add frame**, **Remove frame**). Grup, kayıtlı dosya adını ve koordinat sistemlerini salt okunur metin olarak gösterir. Bir ret, düzenleyicinin hata satırında "mesh body not set:" ön ekiyle gösterilir. Gövdenin elle düzenlenmesi dosya kaydını siler. Tarayıcı sürümünde, **Attach piece…** gibi bu düğme de devre dışıdır.

Ajanlar aynı komutları `list_tool_components` ve diğer [MCP](@/guide/automate/mcp.md) araçları üzerinden kullanır.

## Plazma torcu reçeteleri

Bir plazma torcu, bir malzeme ve kesin bir plaka kalınlığı için kesim verileri reçeteleri taşıyabilir. Bir reçete kesim ilerleme hızını, kerf değerini ve isteğe bağlı delme ve yükseklik verilerini saklar. Projeler, alet kütüphaneleri ve MCP alet tanımları bu satırları korur. Alet sayfası bunları korur, ancak henüz düz malzeme satırları olarak göstermez ve bir reçete düzenleyicisi sunmaz.

Saklanan reçete henüz operasyonu veya postlanan programı değiştirmez. Alanlar, doğrulama ve mevcut sınırlar için [Saklanan torç reçeteleri](@/guide/operations/operations-plasma.md#stored-torch-recipes) bölümüne bakın.

## İçe ve dışa aktarma

**Export library…**, belgedeki tüm aletleri bir `.camtools` dosyasına, bir Tormach PathPilot `.csv` alet tablosuna veya bir Hurco WinMax `.TCM` kütüphanesine yazar (kaydetme filtresiyle veya uzantıyla seçilir). Seçilen dosya adının uzantısı yoksa CamCraft `.camtools` ekler. Yerel biçim; `format: "camcraft-tools"`, bir `version`, `units: "mm"` ve `{name, definition}` kayıtlarından oluşan bir `tools` dizisi içeren JSON'dur. Yazıcı, saklanan alet verilerinin gerektirdiği sürümü seçer; tutucu referansları içeren bir kütüphane en az sürüm 4 gerektirir. Sol el kesicisi olan bir kütüphane sürüm 7 gerektirir. Sürüm 8, alet parçalarını ve alet yığınlarını taşır. İçe aktarma, alet parçalarını aynı geri alma adımında ekler ve içeriği aynı olan bir parçayı yeniden kullanır. Kimliği aynı olan farklı bir parçayı reddeder. Ekran inç kullansa bile `.camtools` içindeki uzunluklar milimetre olarak kalır. Kumandadaki alet numaraları belgeye aittir ve `.camtools` tanımlarında saklanmaz.

**Import library…**, bu yerel biçimdeki `.camtools` veya `.json` dosyalarını, Tormach PathPilot `.csv` freze alet tablolarını ve Hurco WinMax `.TCM` alet kütüphanelerini kabul eder. Ayrıca MCP `get_job` ile listelenen aletler gibi `{name, definition}` kayıtlarından oluşan yalın bir JSON dizisini de kabul eder. `.json` uzantısı tek başına bir üretici kütüphanesini uyumlu yapmaz. Fusion ve HSMWorks kütüphane biçimleri desteklenmez.

Dosyayı açmadan önce içe aktarma modunu seçin:

| Mod | Etki |
| --- | --- |
| **Add (rename duplicates)** | Mevcut aletleri korur. Birebir aynı olan bir aleti atlar. Kullanılan bir ada sahip farklı bir aleti `Name (2)` olarak, sonra bir sonraki boş sonekle yeniden adlandırır. |
| **Update same-named** | Adları eşleşen aletleri yerinde günceller. Kumanda numaralarını ve operasyon referanslarını korur. Yeni adları ekler. |
| **Replace library** | Eşleşen adları günceller ve yeni adları ekler. Bir operasyon tarafından kullanılmadıkça, dosyada bulunmayan belge aletlerini kaldırır. |

**Import tool holders** (**Settings > Tools and import** içinde; **Import…** menüsünde buna giden bir bağlantı vardır), içe aktarılan gövdelerin aletlerle birlikte gelip gelmeyeceğini belirler. Varsayılan olarak işaretlidir ve kullanıcı tercihi olarak hatırlanır. Add modunda işaretin kaldırılması, yalın alet kayıtları ekler. Update veya Replace modunda işaretin kaldırılması, belgedeki mevcut tutucuyu korur; gövdesi olmayan bir dosya da bu tutucuyu korur. Korunan tutucu, gelen alete geçme bakımından uymalıdır. İçe aktarılan bir gövde değişikliği operasyonları güncelliğini yitirmiş hale getirebilir.

Masaüstü uygulamasının aynı bölümünde bir **cadmpeg program** satırı vardır: yerel CAD dosyaları için cadmpeg dönüştürücüsünün tam yolu. PATH içinde arama yapılması için boş bırakın. Yol mutlak olmalıdır; reddedilen bir yol durum satırında adıyla belirtilir ve hiçbir şeyi değiştirmez. Henüz hiçbir yerel biçim bunun üzerinden dönüştürülmez.

Herhangi bir değişiklikten önce dosyanın tamamı ve planlanan içe aktarma denetlenir. Bir içe aktarma tek bir geri alma adımıdır. Sonuç, hangi aletlerin eklendiğini, yeniden adlandırıldığını, atlandığını, güncellendiğini, değiştirildiğini veya kaldırıldığını ve hangi tutucuların geldiğini belirtir. Arayüzsüz veri alışverişi için [CLI](@/guide/automate/cli.md) ve [MCP](@/guide/automate/mcp.md) bölümlerine bakın.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tezgah alet tabloları (Tormach PathPilot ve Hurco WinMax)

CamCraft, kumanda alet tablolarını içe ve dışa aktarır; böylece işinizdeki alet numaraları ve çaplar, her satırı yeniden yazmadan tezgahınız veya simülatörünüzle eşleşir.

### Tormach PathPilot (.csv)

**Aletleri PathPilot'tan CamCraft'a getirme:**

1. PathPilot kumandasında (veya PathPilot Hub'da) **Offsets** sekmesini açın ve **Export** seçeneğini seçin.
2. Bir dosya adı yazın ve `.csv` dosyasını kaydedin. Bir tezgahta, dosyayı **File** sekmesinden bir USB belleğe kopyalayın.
3. CamCraft'ta belge birimlerini (**mm** veya **Inches**) PathPilot tezgahınızın birimleriyle eşleştirin (veya MCP/betik çağrılarında `"units"` verin).
4. **Tool library** öğesini açın, bir içe aktarma modu seçin (`T` numaralarını paylaşan mevcut bir alet takımını değiştiriyorsanız **Replace library** kullanın) ve `.csv` dosyasını seçmek için **Import library…** seçeneğini seçin.

CamCraft, dolu her satırın alet numarasını (1–1000), çapını, açıklamasını ve isteğe bağlı belirteçlerini (`R:` köşe radyüsü, `loc:` kesici ağız boyu, `<n>FL` ağız sayısı, malzeme ve Tormach `[part]` numarası) okur. PathPilot `Description` değerini alet adı olarak korur ve boş alet yuvalarını atlar. PathPilot `Z offset` değerleri tezgaha ait yer tutuculardır ve alet çıkıntı boyu olarak kabul edilmez; negatif `Max RPM` değerleri (bir tarama sistemindeki `-2.0` gibi) birer işarettir, mil devir sayısı değildir. Takım yolları oluşturmadan önce ağız sayısı, kesici ağız boyu, devir/ilerleme değerleri ve tutucu geometrisi gibi eksik alanları CamCraft'ta tamamlayın.

**CamCraft aletlerini PathPilot Hub'a veya tezgaha gönderme:**

1. Her alete postlamak istediğiniz kumanda numarasını atayın (`1`–`1000`). Postlama sırasında CamCraft bu kumanda alet numaralarını `T<n>` olarak (ve `H<n>` takım boyu telafileri olarak) yazar.
2. **Tool library** içinde **Export library…** seçeneğini seçin ve `.csv` uzantısıyla kaydedin (PathPilot tezgahınız veya Hub profilinizle eşleşen belge birimlerini kullanarak). CamCraft, gerekli `Mill Tool Table` başlık satırını ve takım boyu telafileri sıfırlanmış `Tool number,Description,Z offset,Diameter,...` sütunlarını yazar.
3. PathPilot veya PathPilot Hub'da **Offsets** sekmesini açın, **Import** seçeneğini seçin ve simülatörün veya tezgahın, postlanan `.nc` programınızla aynı alet numaralarını ve çapları içermesi için dışa aktarılan `.csv` dosyasını seçin. Kesmeden önce kumandada aletlerin Z takım boyu telafilerini dokundurarak alın veya girin.

### Hurco WinMax (.TCM)

**Import library…** ayrıca Hurco WinMax `.TCM` XML alet kütüphanelerini okur; alet numaralarını, adları, çapları, ağız sayılarını, kesici ağız/alet boylarını, açıları, uç radyüslerini, diş adımlarını, üretici adlarını ve `AbsoluteGaugeLength` değerini (tutucu ölçü uzunluğu olarak) korur. Hurco `ToolType` kodları CamCraft alet türleriyle birebir eşlenir; CamCraft'ta karşılık gelen bir türü olmayan her WinMax alet tipi (kama yuvası, kırlangıç kuyruğu, köşe yuvarlatma veya arka havşa yüzey kesicileri gibi) tahmin edilmek yerine adı belirtilerek reddedilir.

`.TCM` uzantılı **Export library…**, yalnızca CamCraft'ın sahip olduğu alet geometrisi alanlarını içeren, BOM ve CRLF satır sonları olan UTF-8 XML yazar. WinMax'e içe aktarmanın alet ömrünü veya tarama sistemi verilerini sıfırlamaması için kumanda durumu (`UsedTime`, `Flags`, `GeometryFlags` ve tarama sistemi ofset indeksleri) dahil edilmez. Dışa aktarılan kısmi `.TCM` dosyalarının bir WinMax 9.01 kumandasında kabul edildiğinin yine de tezgahta doğrulanması gerekir.

Dosyanın `AbsoluteGaugeLength` olarak belirttiği değer, aletin tutucusuna bağlıdır:

| Tutucu | `AbsoluteGaugeLength` |
| --- | --- |
| Tutucu gövdesi yok | Alette girildiği haliyle aletin tutucu boyu |
| Kütüphane tutucusu (seçilen veya tezgahın varsayılanı) | Kütüphanedeki ölçü uzunluğu |
| Torna tutucu gövdesi (bir delik kateri) | Alette girildiği haliyle aletin tutucu boyu |
| Çizilmiş tutucu profili, içe aktarılmış tutucu gövdesi, parça yığını | Dosya yok: dışa aktarma, aleti reddeder |

Çizilmiş veya içe aktarılmış bir tutucu ya da bir parça yığını, ölçü boyu (gauge length) belirtmez ve bir WinMax kumandasının bu öğesi olmayan bir aletle ne yaptığı bilinmemektedir. Dışa aktarma, böyle bir aleti adını belirterek reddeder ve dosya yazmaz. Aleti, tutucuyu bütün olarak koruyan `.camtools` biçimine dışa aktarın.

Dışa aktarma, tutucu çapını dosyanın taşıyamayacağı bir aleti de reddeder: içe aktarma, ölçü uzunluğu olan bir alete sap çapının iki katı, en az 20 mm çapında bir tutucu verir. Kütüphane tutucusu gibi daha geniş bir tutucu adı belirtilerek reddedilir; onu korumak için `.camtools` kullanın.

## Alet numaralandırma

**Tool number**, tezgahın kumanda numarasını ayarlar. Sıfır, aletin belge alet listesindeki birden başlayan konumu anlamına gelir. Açıkça verilen bir numara 1 ile 99999 arasında olmalıdır. Bir tezgah daha küçük bir kumanda sınırı belirtebilir (`tooling.max_tool_number`, bkz. [Tezgahlar](@/guide/check-and-post/machines.md)); her post işlemcisi bunun üzerindeki bir alet numarasını reddeder. Alet numarası, postlanan `T` sözcüğünü ve ilgili post işlemcisinin kullandığı yerde boy telafisi numarasını sağlar. PathPilot `.csv` veya Hurco `.TCM` tablosundan içe aktarılan aletler, dosyalarındaki kumanda numaralarını (`T<n>`) korur ve içe aktarma geri alınabilir tek bir adımdır.

İki farklı alet aynı açık numarayı kullanamaz. Daha sonraki bir post denetimi, açıkça verilen bir numara ile listedeki konumdan gelen otomatik bir numara arasındaki çakışmayı da algılar. Denetim, o tezgahtaki farklı bağlamalarda kullanılan aletler dahil, her tezgahta kullanılan aletlere uygulanır. Postlamadan önce gerçek tezgahın alet tablosuyla eşleşen farklı numaralar atayın.

## Sık karşılaşılan retler

| Mesaj veya durum | Eylem |
| --- | --- |
| `the document has no tools to export` | Dışa aktarmadan önce bir alet ekleyin. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, desteklenmeyen sürüm veya desteklenmeyen birimler | Geçerli bir `.camtools`, PathPilot `.csv` veya Hurco `.TCM` dosyası kullanın. PathPilot'un 1. satırını bozmadan koruyun. |
| Bir alet iki kez görünüyor, adı yok veya geçersiz ölçülere sahip | Adı belirtilen kaydı düzeltin. Boyutlar sonlu ve alet türü için geçerli olmalıdır. |
| Hurco alet türünün CamCraft'ta karşılık gelen bir alet çeşidi yok | Adı belirtilen, desteklenmeyen Hurco alet türünü kaldırın veya dönüştürün (örneğin kama yuvası, kırlangıç kuyruğu veya arka havşa yüzeyi aleti). |
| `tool number T<n> is already '<other>'s` | **Replace library** modunu kullanın veya önce belgedeki çakışan aleti yeniden numaralandırın. |
| `nothing to import` | İçe aktarılan her alet belgeyle zaten eşleşiyor. Değişiklik gerekmez. |
| `replace would remove tool` | O aleti kütüphanede tutun veya adı belirtilen operasyona başka bir alet atayın. |
| Korunan veya içe aktarılan bir gövde uymuyor | Alet ve gövde boyutlarını veya yerleşimini düzeltin. İçe aktarma hiçbir şey uygulamaz. |
| Bir çakışık ilişkisi eksik veya belirsiz | Gerekli koordinat çerçevelerini sağlayın ve adı belirtilen hedef ve parça koordinat sistemlerini seçin. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Sol diş kılavuzunu G74 olarak yazan Haas postunu kullanın. Diğer her postta sağ diş kılavuzu kullanın veya vidayı başka bir yöntemle açın. |
| `would both post as T` | Adı belirtilen iki alete farklı kontrol ünitesi numaraları verin. |

Bu denetimler ölçmenin, doğru bir tezgah alet tablosunun veya [programı deneyerek doğrulamanın](@/guide/fundamentals/proving-out.md) yerini tutmaz.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

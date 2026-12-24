+++
title = "İlk çalıştırma"
description = "Pencere, şerit ve ilk alet yolu."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## Önce tarayıcıda denemek

Bu sitenin yayınladığı sürümde tarayıcı sürümü varsa, [tarayıcıda CamCraft](@/app.md) onu hiçbir şey kurmadan açar (WebGL2 destekli bir tarayıcı gerekir: güncel bir Chrome, Firefox, Edge veya Safari); böylece aşağıda anlatılan pencereyi inceleyebilirsiniz; yoksa o sayfa bunu belirtir ve ana sayfa da hangi durumun geçerli olduğunu söyler. Tarayıcı sürümü, bir modeli veya projeyi tarayıcının dosya seçicisiyle açar. Save ve Save As projeyi indirir. Post, Output tek bir birleşik programa ayarlıysa programı indirir; her operasyon için ayrı dosya seçeneği reddedilir. Kurulum sayfası, alet listesi, işlenmiş ham parça STL'i ve alet kütüphanesi dışa aktarımı da dosya olarak iner. Tarayıcıda henüz bulunmayan bir klasör veya seçici gerektiren dosya komutları (son kullanılan dosyalar, tema dosyaları, bağlama aparatı dosyaları ve bağlama aparatı kütüphanesi ile Agie muayene dosyası, profil DXF ve tutucu dosyaları gibi birkaç dışa aktarma) soluk gösterilir veya nedeni durum satırında belirtilerek reddedilir. Gerçek işler için bir [masaüstü sürümü](@/guide/getting-started/install.md) kurun.

## Pencere

Bu sayfadaki kısayollar Ctrl ile yazılmıştır. macOS'ta bunların yerine Cmd tuşuna basın (Cmd+N, Cmd+O vb.): CamCraft orada bunları komut tuşuna bağlar.

- **Uygulama çubuğu** en üstteki koyu şerittir. Solunda CamCraft adı ile **File**, **Edit**, **View**, **Operations**, **Window** ve **Help** menüleri bulunur; ardından **Save**, **Undo** ve **Redo** hızlı eylemleri, **Home** düğmesi (başlangıç sayfası, aşağıda) ve açık belge için kapatma düğmeli bir sekme gelir. Sağında **Donate**, **Feedback**, **Help** ve **Settings** bulunur. Her menü şeritle aynı komut tablosundan oluşturulur; bu nedenle bir komut yalnızca bir menüde yer alır ve iletişim kutusu açan bir satır "…" ile biter. **Operations** menüsü Setups, Stock ve Origin öğelerini, her operasyon bölümü için bir alt menüyü, Generate komutunu ve Simulate, Paths ve Deviate komutlarını listeler. **View** menüsünde **Panels** alt menüsü (tarayıcı, özellikler, tezgahlar ve AI Chat panellerini gösterme veya gizleme, panel kurulumları, yerleşimi sıfırlama) ve **Theme** alt menüsü (temalar, **Browse…** ve renk görme modları) vardır. Pencere çok dar olduğunda, sığmayan menüler bir **More** menüsünün arkasına taşınır.
- **Şerit**, uygulama çubuğunun altındaki bir karttır. Sekmeleri işin sırasını izler: **Setup**, tezgahın yapabildiği her operasyon bölümü için bir sekme, **Simulate** ve **Post**. Frezeleme tezgahında Setup, 2D, 3D, Drill, Multi-axis, Simulate ve Post; torna tezgahında Setup, Drill, Turn, Simulate ve Post sekmeleri vardır. Bir operasyonu açmak, onun bölümünün sekmesini seçer. Her grubun adı düğmelerinin altındadır (Setup sekmesinde File, Setup, Edit ve View; bir bölüm sekmesinde Create, Toolpath, Inspect ve Output; Simulate sekmesinde Playback, Stock ve View; Post sekmesinde Output ve File). Grubun tüm komutlarını içeren bir menü açmak için grubun adına tıklayın. En az 800 nokta yüksekliğindeki bir pencerede düğmelerde etiket bulunur; daha alçak bir pencerede satır yalnızca simgeleri gösterir ve her düğmenin ipucu komutunu belirtir. Dar bir pencerede düğmeler daralır, sonra bir grup tek bir düğmeye, ardından da satırın sonundaki **»** menüsüne katlanır; hiçbir komut atılmaz. Sol ve Sağ tuşları sekmeler arasında geçiş yapar.
  - **Setup:** File grubunda {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (model içe aktarma, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (proje, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) ve **Save As** (Ctrl+Shift+S) bulunur. Setup grubunda {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (iş parçası sıfır noktası) ve {{ <icon name="tools" /> }} **Tools** vardır. Edit grubunda **Undo** (Ctrl+Z) ve **Redo** (Ctrl+Y) bulunur. View grubunda **Panels** ve **Theme** vardır. **Panels**, Browser, Properties, Machines ve AI Chat panellerini gösterir veya gizler. **Panel setups...** panel düzenlemelerini kaydeder; **Reset layout** varsayılan yerleşimi geri yükler.
  - **Tezgah modu** (Milling (frezeleme), Turning (tornalama), Mill-turning (frezeli tornalama)), sekme satırının solundaki tek bir düğmedir. Çalışma alanını değiştirmek için düğmeye, ardından bir satıra tıklayın.
  - **Operasyon sekmeleri** tezgah moduna bağlıdır. Frezeleme modunda **2D**, **3D**, **Drill** ve **Multi-axis**; torna tezgahında **Turn** sekmesi vardır. Create grubu operasyonları listeler. Bir operasyonu sabitlemek için üzerine sağ tıklayın (en fazla dört sabitleme). Toolpath grubunda {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) ve **Delete** bulunur. Inspect grubunda {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) ve {{ <icon name="act-frame-all" /> }} **Frame** (F) vardır. Output grubunda **Post** (Ctrl+P) bulunur.
  - Bir bölüm sekmesi, operasyonlarını bir satırda gösterir. Sekme çok darsa sondakiler, hepsini listeleyen bir **More** kapısının arkasına katlanır. Soluk gösterilen bir operasyon, nedenini ipucunda belirtir.
  - **Simulate:** takım yolunu **Simulate** ile oynatın, işlenmiş ham parçayı **Deviate** ile karşılaştırın, **Paths** öğesini gösterin veya sahneyi **Frame** ile kadrajlayın.
  - **Post:** {{ <icon name="act-post" /> }} **Post** programı yazar; **Save** ve **Save As** projeyi kaydeder.
  - **Search commands**, sekme satırının sağ ucundaki alandır. **S** tuşuna basın (klavye odağı bir metin alanında değilken) veya alana tıklayın; bir adın, sekmenin, grubun veya menü yolunun bir kısmını yazın ve hangi sekmede olursa olsun komutu çalıştırmak için Enter tuşuna basın veya bir satıra tıklayın. O anda çalıştırılamayan bir komut soluk olarak listelenir.
  - **Fold**, şeridi sekme satırına kadar katlar; böylece görünüm alanı komut satırı kadar yer kazanır; **Open** onu geri getirir. CamCraft bu seçimi bir sonraki başlatma için saklar.
- **Tarayıcı** belgeyi listeler: {{ <icon name="tree-part" /> }} modeller, {{ <icon name="tree-setup" /> }} kurulumlar ve bunların {{ <icon name="tree-stock" /> }} ham parça, {{ <icon name="tree-machine" /> }} tezgah, {{ <icon name="act-post" /> }} post, {{ <icon name="tree-fixture" /> }} bağlama aparatları ve {{ <icon name="tools" /> }} aletleri ile {{ <icon name="tree-op-group" /> }} operasyonlar.
  - Her operasyon satırında bir durum sözcüğü vardır: **current**, **never** (henüz oluşturulmadı), **stale**, **review**, **refused** (post onu reddeder) veya **blocked**. Sessiz veya uyarılı bir satır, sözcüğünü satırın sonunda gösterir; stale veya review durumundaki bir satır ya da uyarıları olan bir satır ayrıca bir uyarı işareti taşır. Reddedilmiş veya engellenmiş bir satır ya da oluşturma işlemi başarısız olmuş bir satır, bir hata işareti ve sözcüğün yerine (operasyonun adını taşıyan) bir "Show ... in Issues" düğmesi taşır. Düğme, Issues kartını ilgili satırda açar; neden orada belirtilir. Fareyle üzerine gelince görünen metin durum sözcüğü ve operasyonun türü ile başlar ve satırın uyarılarını içerir.
  - Satırlar oklarıyla katlanır; satırdaki göz simgesi satırı gizler veya gösterir. Bir kurulum satırındaki radyo düğmesi onu etkin kurulum yapar. Program sırasını değiştirmek için bir operasyonu sürükleyin: bir satırın üstteki yüzde 30'luk kısmına bırakmak operasyonu o satırın önüne, kalan kısmına bırakmak ise arkasına koyar.
  - Klavye ağaçta çalışır: ok tuşları satırlar arasında gezinir, Sol ve Sağ katlar ve açar, Enter bir satırı tıklamayla olduğu gibi açar ve F2 bir model grubunu yeniden adlandırır.
  - Belgenin aletleri **Tool library** penceresinde yönetilir - şeritteki Tools hücresi veya bu Tarayıcının View menüsü: pencere her aleti listeler ve bir aleti açar, düzenler ve siler. Bir kurulumun altında **Tools in this setup**, kurulumun operasyonlarının kullandığı aletleri alet numaralarıyla birlikte listeler.
  - Kurulumda tezgah yoksa Machine satırında uyarı işaretiyle birlikte **not set** yazar; tıklamak tezgah sayfasını açar.
  - Programda hiç operasyon yokken tarayıcının alt kısmındaki bir ipucunda şu yazar: "Setup first: machine, stock and work zero, then the operations in program order." (Önce kurulum: tezgah, ham parça ve iş parçası sıfırı, ardından program sırasıyla operasyonlar.)
  - Aynı durum, uyarı sayısı ve post reddi sayısı Properties bandında, haplarda, tarayıcı satırında ve durum satırında gösterilir. Post'un reddettiği bir operasyonda hiçbir zaman "OK" veya "up to date" (güncel) yazmaz.
- **Özellikler paneli**, seçtiğiniz öğenin sayfasını gösterir. Bir alet için o aletin ayarlarını gösterir; alet kütüphanesinde gezinme ayrı **Tool library** penceresinde yapılır (bkz. [Aletler](@/guide/set-up/tools.md)).
- **Görünüm alanı** modeli, ham parçayı, takım yollarını ve simülasyonu gösterir. Tarayıcı ve özellikler kartlarının boş bıraktığı alandır ve onların altına çizilir. Sekme çubuğu yoktur.
- **Mesajlar**, görünüm alanının sağ alt köşesinde küçük bildirimler olarak görünür. Sıradan bir mesaj birkaç saniye sonra kaybolur; bir ret veya uyarı, siz kapatana kadar kalır. Reddedilen bir post ve başarısız bir içe aktarma ayrıca **Issues** kartında da kalır.
- Alttaki **durum şeridi** sağda üç etiket gösterir: **birimler**, kurulumun post'unun kullandığı **iş parçası sıfır noktası** (örneğin G54 veya bir Heidenhain post'unda `preset 1`) ve **post**. Ne olduğunu okumak için bir etiketin üzerine gelin. Şerit operasyon sayısını göstermez. **Regenerate all stale**, bir ilerleme kartı ve **Cancel** düğmesiyle arka planda çalışır ve pencere kullanılabilir kalır.

### Kartlar, katlamalar ve haplar

Tarayıcı, özellikler paneli ve diğer paneller, yuvarlatılmış köşeli, aralarında küçük bir boşluk ve yumuşak bir gölge bulunan kartlardır. Çalışma alanı SolidCraft'ın panel barındırıcısı üzerinde çalışır: bir kartı açabilir, kapatabilir, katlayabilir, yeniden boyutlandırabilir, yığabilir ve yüzer hale getirebilir, yerleşimi de panel kurulumu olarak kaydedebilirsiniz (**View > Panels**). Daha eski bir derlemenin kaydettiği panel kurulumları yüklenirken dönüştürülür. Dönüştürülemeyen bir kurulum, adı bildirilerek reddedilir ve varsayılan yerleşim kalır; yükleme, kaydedilmiş dosyayı hiçbir zaman yeniden yazmaz, böylece daha eski bir derleme onu hâlâ okuyabilir.

Bir yan kartı katladığınızda kart, başlık şeridi olarak yerinde kalır: tutamak, durumunu metin olarak gösteren başlık ve bir genişletme oku, sütununun en üstünde ve açık kartın genişliğinde durur. Sütunun geri kalanı görünüme kalır. Oka bir kez tıklamak kartı aynı yerde ve aynı boyutta yeniden açar. Katlanmış bir şeridin üzerinde tıklamak veya sürüklemek, görünümde seçim yapmaz ve görünümü yörüngede döndürmez. Katlama bir görünüm durumudur: bir komut değildir ve Undo'ya hiçbir şey eklemez.

### Görünüm alanında

- Alt ortadaki **Display hapı**, görünüm alanının araç çubuğudur. Üzerinde **Display** ve varsayılan olarak görünüm denetimleri bulunur: ön, üst, sağ ve izometrik görünümler, yörüngede döndürme, kaydırma, yakınlaştırma ve tümünü sığdırma. Takım yolları ve tel kafes anahtarı varsayılan çubukta yer almaz. Takım yollarını şeridin Inspect grubundaki **Paths** ile gösterin, tel kafes görünümünü ise Display menüsünde **Display mode** altından seçin. Her iki düğmeyi de çubuğa geri koyabilirsiniz. Düğme eklemek (diğer görünümler, projeksiyon, takım yolları, tel kafes, Generate, Simulate, Post), bir düğmeyi kaldırmak, bir düğmeyi sola veya sağa taşımak ya da varsayılan düğmeleri geri yüklemek için araç çubuğuna sağ tıklayın veya **Settings > Viewport toolbar** öğesini açın. Çubuk en fazla 12 düğme alır. Bu seçim projede değil, sizin için saklanır. Diğer araçlar (Move, Rotate, pick through, Orbit, Pan, Zoom, dünya eksenleri, projeksiyon) Display menüsünde, menünün en üstündeki **Tools** grubundadır. Dar bir görünümde hap yalnızca Display düğmesine küçülür ve menüsü araç çubuğu düğmelerini satırlar halinde listeler. Hap, 128 nokta genişliğe ve 260 nokta yüksekliğe kadar inen görünümlerde görünür kalır; bunun altında görünümde ne hap ne de görünüm pusulası gösterilir.
- **Measure features** (Display menüsünde **Look at** grubunun bir satırı, **I** tuşu veya Search commands içindeki **Measure**) **Measure** panelini açar. Araç açıkken satır işaretlidir; aracı kapatmak için satırı seçin veya **I** tuşuna yeniden basın. Bir parçanın, bağlama aparatının veya ham parçanın bir yüzüne, kenarına ya da noktasına tıklayın: tek bir seçim onun özelliğini okur (bir yüzün yüksekliği, alanı ve normali, bir deliğin çapı ve derinliği, bir kenarın uzunluğu, bir noktanın X Y Z değeri); ikinci bir seçim ise dX, dY, dZ değerlerini, düz mesafeyi ve iki paralel düz yüz için aralarındaki boşluğu ekler. Okumalar etkin bağlamanın WCS'sinde (varsayılan) veya World'de verilir ve modelin ağının ne kadar hassas olduğunu belirtir. Ölçüm hiçbir şeyi değiştirmez ve geri alma adımı eklemez. MCP üzerinden `measure` aynı okumaları verir.
- Hapın altındaki **İpucu satırı**, etkin giriş yöntemini belirtir. Boştayken fare eylemlerini listeler. Dokunmatik ekran hareketinde dokunma, tek parmakla yörüngede döndürme, iki parmakla kaydırma ve iki parmağı sıkıştırarak yakınlaştırma gösterilir. Hassas dokunmatik yüzey hareketinde kaydırma ve sıkıştırarak yakınlaştırma gösterilir. Satır, bir sürükleme sürerken kamera modunu da belirtir.
- Sol üstteki **Yükseklik lejantı**, açık operasyonun yüksekliklerini, her birini rengi ve değeriyle listeler. Bir Z yüksekliği görünümde düz bir düzlem olarak gösterilir. Döner bir operasyonda yarıçap olan bir yükseklik, dönme ekseni etrafında yarı saydam bir silindir olarak gösterilir ve değeri "R" ile başlar.
- Sol üstteki **Hareket türleri lejantı**, görünümde gösterilen takım yollarının hareket türlerini (Feed (ilerleme), Plunge (dalma), Rapid (hızlı hareket)), her birini takım yolu rengiyle listeler. Takım yolları gösterildiğinde ve Simulate sekmesinde görünür. Bir operasyonun Heights grubu açıkken yerini yükseklik lejantına bırakır; böylece iki kart hiçbir zaman birlikte durmaz.
- Bir takım yolu üzerindeki **Yön okları**, ikinci bir renkte (koyu görünüm alanında camgöbeği) küçük dolu oklardır. Boyutları her yakınlaştırma düzeyinde yaklaşık aynı kalır ve uzun bir takım yolunda, uzun bir ilerleme mesafesi için tek bir ok bulunur.
- Görünümün sağ üstündeki **Görünüm pusulası** altı eksen ucuna sahiptir. O eksen boyunca bakmak için bir uca tıklayın; karşı taraftan bakmak için aynı uca yeniden tıklayın. **Home** tüm sahneyi çerçeveye alır; pusula üzerinde sürüklemek ise görünümü yörüngede döndürür. İzometrik görünüm, araç çubuğundaki **Iso** düğmesidir. Pusulanın altındaki yazı, etkin iş parçası sıfır noktasını ve görünümü belirtir.
- **Varsayılan görünüm**, operatör tarafından, önden ve yukarıdan bakar (+X, -Y, +Z).
- **WCS page**, gri renkli bir çeyrek tur düğmesinin üzerine gelindiğinde çıkan metinde, düğmenin neden gri olduğunu belirtir. Flip X, Flip Y ve Flip Z satırları düğme gibi görünür.

### Görünüş ve kontrast

Arayüz, SolidCraft'ın renk paletini, IBM Plex yazı tiplerini ve kontrast kuralını kullanır: yerleşik temalarda gövde metni en az 4.5:1, ikincil etiketler ise en az 3:1 kontrastla okunur. Açık operasyon sekmesi ve etkin birincil düğmeler, etiketleri bu kurala uysun diye daha koyu bir vurgu dolgusu kullanır. **Donate** hapı, **Generate** tek birincil eylem olarak kalsın diye, uygulama çubuğunun kendi tonunda sade bir çubuk denetimidir. Uyarılar, hatalar ve başarı bildirimleri kendi renklerini korur. Pencerelerin, iletişim kutularının ve menülerin ince bir kenarlığı, daha yuvarlak köşeleri ve bir gölgesi vardır; form denetimleri de (onay kutuları, düğmeler, açılır listeler, sayı alanları) kitin denetimleridir; hiçbir şey yazmadan çıktığınız bir sayı alanı tam değerini korur.

Ne yaptığını okumak için herhangi bir şerit düğmesinin üzerine gelin. Gri renkli bir operasyon, nedenini araç ipucunda belirtir; örneğin "No tool yet - add one (Setup > Tools)" (henüz alet yok, bir tane ekleyin) veya "No stock yet - set up stock first (Setup > Stock)" (henüz ham parça yok, önce ham parçayı ayarlayın).

Windows, Linux ve macOS için tüm klavye kısayolları ve fare hareketleri [Klavye ve fare](@/guide/getting-started/keyboard-and-mouse.md) sayfasındadır.

### Başlangıç sayfası

CamCraft'ı dosya adı vermeden başlattığınızda, **Reopen the last project at start** açıksa (Settings > Appearance), son düzgün kapatmada açık olan projeyi yeniden açar. Aksi halde panellerin yerine başlangıç sayfasını gösterir. Sayfa, son projelerinizi en yeniden başlayarak listeler. Açmak için bir projeye tıklayın. Artık yerinde olmayan bir proje dosyası gri gösterilir ve **(missing)** olarak işaretlenir; nerede olduğunu görmek için üzerine gelin. Sayfada ayrıca **Open project…**, **New project** ve **Back to the project** bulunur.

Uygulama çubuğundaki **Home** düğmesi sayfayı istediğiniz zaman yeniden gösterir. Belgenize dönmek için düğmeye yeniden basın veya **Back to the project** öğesini seçin. Belge değiştiğinde, örneğin bir proje açıldığında, sayfa kendiliğinden kapanır. Sayfadan bir proje açmak, her proje açma işleminde olduğu gibi, kaydedilmemiş değişiklikleriniz varsa önce sorar. Yer olduğunda şerit sürüm numarasını gösterir.

### Örnek proje açma

Bir sürüm paketi, programın yanındaki bir `examples` klasöründe örnek projelerle gelir. **Setup** sekmesindeki File grubunda {{ <icon name="file-import" /> }} **Open** öğesini, ardından **Open example** öğesini seçin ve bir proje seçin. Liste, o klasördeki proje dosyalarını (`.cc` ve `.camproj`) ad sırasına göre gösterir. Klasörde hiç proje yoksa öğede **No example projects** yazar. Klasör yoksa ve tarayıcı sürümünde bu öğe bulunmaz. Bir örnek açmak, her proje açma işleminde olduğu gibi, kaydedilmemiş değişiklikleriniz varsa önce sorar.

### Komut satırından dosya açma

Masaüstü yürütülebilir dosyası komut satırında tek bir dosya kabul eder:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Model dosyası içe aktarılır; proje dosyası açılır. Yola seçenekler eşlik edebilir. Okunamayan bir dosya, bilinmeyen bir uzantı veya birden fazla dosya yolu, `open refused` durum iletisi üretir ve boş bir proje bırakır. Desteklenen uzantılar ve arayüzsüz araçtan farkı için [Komut satırı](@/guide/automate/cli.md#open-a-file-in-the-window) sayfasına bakın. Bağlı model dosyası son kayıttan bu yana değişmiş bir proje arayüzsüz olarak açıldığında proje yine açılır: değişen dosya yeniden içe aktarılır ve açma işlemi başarısız sayılmaz.

### Bir belge açtıktan sonra gördükleriniz

Bir belge açmak, kamerayı açılan parça ve ham parça üzerine çerçeveler; böylece yörüngede döndürme, eski görünümün hedefi etrafında değil, parça etrafında döner. İstediğiniz zaman yeniden çerçevelemek için F tuşuna basın. Tornada görünüm alanı, iş mili eksenini soldan sağa, çapraz kızağı yukarıda olacak şekilde yerleştirir (tahrikli aletli bir torna olan torna-freze, frezeleme görünümünü korur). Bu yalnızca görünümü değiştirir; iş parçası sıfır noktasını veya post edilen programı değiştirmez.

### Güncelleme bildirimleri

Masaüstü uygulaması, başlangıçta GitHub Releases'i 24 saatte en fazla bir kez denetler. Daha yeni bir sürüm bulduğunda şeritte **Update available: vX.Y.Z** görünür. Sürüm notlarını tarayıcınızda açmak için bunu seçin. Başlangıç denetimlerini kapatmak için **Settings** içinde **Check for updates** onay işaretini kaldırın.

### Hakkında

**Settings** içinde bir **Hakkında** bölümü vardır: CamCraft'ın ne olduğu, bakımcı ve depo bağlantıları, derlemenin **Version**, **Build time** ve **Source commit** bilgileri, üçüncü taraf bildirimlerine ve CamCraft lisansına bağlantılar ve herkese açık GitHub kullanıcı adlarından oluşan bir **Contributors** listesi. Liste derlemenin içinde saklanır ve çevrimdışı gösterilir; listesi olmayan bir derleme bunu belirtir. Botlar, bakımcı ve listede yer almama (opt-out) listesindeki kullanıcı adları listelenmez. CamCraft, HSMWorks ticari markasının sahibi olan Autodesk'ten bağımsızdır.

### Temalar ve ekran okuyucular

Şerit, şeridin grup başlıkları, operasyon sekmeleri ve tarayıcı ağacı boyutlarını ve renklerini temadan alır; böylece metinler ve simgeler hem Horizon Day hem de Teal Night temasında net okunur. Tarayıcı satırları, bunların göz düğmeleri ve bağlam menüsü satırları erişilebilirlik etiketleri taşır; böylece bir ekran okuyucu veya otomatik bir test bunları adlandırabilir.

**Settings** içindeki **Appearance** sayfasında bulunan tema listesinde önce **Dark** ve **Light**, ardından SolidCraft görünümünün Nord, Gruvbox, Tokyo Night ve SolidCraft 95 gibi yerleşik temaları yer alır. Kısa tema listeleri (**View > Theme** ve şeridin tema düğmesi), bu sayfayı açan **More themes…** ile biter. Tema; pencereleri, menüleri ve panelleri değiştirir; 3D görünüm Dark veya Light zeminini korur, böylece takım yolları, hareketler ve uyarılar her temada aynı okunur. **Browse…**, CamCraft'ın kendi biçimindeki veya SolidCraft'ın tema biçimindeki bir tema dosyasını yükler. Etkin renk görme modunun okuyamadığı bir tema, seçim anında adı belirtilerek reddedilir ("theme not selected: ..." (tema seçilmedi)) ve hiçbir şey değişmez.

### Çizgi kalınlığı ve kenar yumuşatma

Görünüm alanının nasıl çizeceğini ayarlamak için uygulama çubuğunda **Settings** öğesini açın, ardından **Graphics** öğesini seçin:

- **Line width** (1, 1.5, 2 veya 3 pt; varsayılan 1.5) takım yollarının, yükseklik düzlemlerinin, ana hatların ve eksenlerin kalınlığını ayarlar. Bu çizgilerin kenarları her zaman yumuşaktır.
- **Anti-aliasing** (Off, 2x veya 4x; varsayılan 4x) modellerin ve ham parçanın kenarlarını yumuşatır. 4x en fazla grafik belleğini kullanır; yavaş bir tümleşik grafik yongasında bu değeri düşürün. Grafik aygıtının sunmadığı bir örnek sayısı gösterilir, ancak seçilemez.

Her iki seçim de bir sonraki başlatma için saklanır.

**Settings** penceresinin solunda bir sayfa listesi ve her sayfadaki ayarları bulan bir arama alanı vardır. Bir seçim hemen görünür, ancak yalnızca **Apply** veya **OK** düğmesine tıkladığınızda kaydedilir. **Cancel** veya Esc, tüm değişiklikleri geri alır. **Restore page defaults**, açık sayfayı varsayılan değerlerine döndürür. Ayarlar, geri alma geçmişinde yer almaz.

## Issues kartı

**Issues card**, görünümün altındaki bilgi ve hata penceresidir. Diğerleri gibi panel barındırıcısının bir kartıdır; bu nedenle onu yerleştirebilir, katlayabilir ve yüzen pencere yapabilirsiniz. Yeni bir yerleşim, bu kart kapalı olarak başlar ve kapalı bir kart rozet olarak görünür. Sekme satırında üç sekme vardır: açık sorunların sayısını gösteren **Issues**; çalışan ve bekleyen üretimlerin sayısını gösteren **Jobs**; ve **Checks**. Kart, Issues sekmesinde açılır.

### Issues

Issues sekmesinde her açık sorun için bir satır bulunur. Her satır bir rapor kartıdır: başlığı tek cümleyle nedeni, alt başlığı düzeyini belirten sözcüğü (failed, stale, review veya note) gösterir ve bir düzeltme düğmesi vardır. Ayrıntıları için satırı açın; **Copy details** nedenin tamamını kopyalar; neden, satırın üzerine gelindiğinde çıkan metinde de yer alır. Kartın **Report** düğmesi, sorun bildirme penceresini açar. **Delete** düğmesi hiçbir şeyi silmez: bir sorun, nedeni giderildiğinde kaybolur ve durum satırı da bunu belirtir. Başarısız satırlar önce gelir ve sekmedeki sayı tüm satırları sayar.

| Neden | Düğme | Ne yapar |
|---|---|---|
| Alet operasyona uygun değil | **Choose tool** | Operasyon sayfasını Tool (alet) satırında açar |
| Post işlemci operasyonu reddediyor | **Show warnings** | Operasyon sayfasını açar |
| Operasyonun son üretimi başarısız oldu (kayıtlı bir Failed durumu, bkz. [Bir reddi okuma](@/guide/reference/refusals.md)) | **Regenerate** | Operasyonun Generate düğmesinin yaptığı gibi, operasyonu yeniden üretir |
| Bir **Post refused** penceresi açık duruyor | **Show refusal** | O pencereyi öne getirir |
| Takım yolu güncel değil | **Regenerate** | Operasyonun Generate düğmesinin yaptığı gibi, operasyonu yeniden üretir |
| Operasyonun okunması gereken uyarıları var | **Show warnings** | Operasyon sayfasını açar |
| Operasyonda yalnızca giriş notları var | **Show warnings** | Operasyon sayfasını açar |
| Bir bağlamanın makinesi yok | **Choose machine** | O bağlamanın Machine sayfasını açar |

Hiç üretilmemiş bir operasyonun satırı yoktur; tarayıcı onu **never** olarak gösterir. Satırlar, tarayıcı, Properties bandı ve durum satırı ile aynı operasyon durumunu okur; bu yüzden dördü asla birbiriyle çelişmez. Bir başarısızlığın nedenini söyleyen tek yer karttır: başarısız bir üretim, kartı kendi satırında açar; bant ve tarayıcı satırı da ona yönlendirir. Ret satırı, belgeyi düzenlemenizden sonra da kalır ve "The document has changed since." (belge o zamandan beri değişti) ifadesini ekler. Satır; bir post işlemi başarılı olduğunda, **Post refused** penceresini kapattığınızda veya başka bir belge açtığınızda ya da başlattığınızda kaybolur.

### Jobs

Jobs sekmesinde çalışan üretim için bir satır bulunur: operasyon, çalıştığı süre, ne kadar ilerlediği (yüzde veya üretici toplam vermiyorsa adım), bir çubuk ve **Cancel**. Bekleyen her işin satırında da **Cancel** vardır. Bir satırın Cancel düğmesi yalnızca o işi durdurur ve kuyruk devam eder; görünüm kaplamasındaki **Cancel generation** ise yine çalışan işi durdurur ve kuyruğu boşaltır. Sekme bunların altında başarısız olan ve reddedilen operasyonları (her birinde "see Issues" (Issues sekmesine bakın) yazar), hiçbir operasyon durumunun kaydetmediği bir başarısızlığı nedeninin tamamıyla ve son üretilen ve iptal edilen sonuçları listeler. Sekme etiketi başarısız olanları ve reddedilenleri ayrı sayar, örneğin "Jobs 0 · 1 failed". Çalışan bir post işlemi ilk satırda yer alır.

### Checks

Checks sekmesinde üç satır vardır: **Collision** (çarpışma), **Machine travel** ve **Fixture**. Her birinde passed (geçti), failed (başarısız) veya did not run (çalışmadı) yazar. Bir denetim yalnızca her operasyonun güncel bir takım yolu varsa ve hiçbir şey bulunmadıysa geçer; aksi halde çalışmamış sayılır ve kaç tane olduğunu belirtir. Makine yoksa eksen hareket mesafesi ve bağlama aparatı denetimleri çalışmaz. Fixture satırı kendi gövdelerini sayar. Çarpışma bulmaz ve bir gövdeyi atlarsa **partly checked** ve "Not checked: ghost (no geometry to read)." (denetlenmedi: okunacak geometri yok) gösterir. Başarısız bir denetim sekme etiketinde görünür ("Checks · 1 failed"). Post engeli yine de geçerlidir.

### Issues rozeti

Kartı katlayın veya kapatın; kart, görünümün sol alt köşesindeki **Issues pill** hâline gelir. Rozette "Issues", ardından bir simge ve metin olarak sayılar yazar, örneğin "1 failed · 1 note". Açık duran bir **Post refused** penceresi "refused" olarak ayrı sayılır; bu yüzden "failed" sayısı, tarayıcı rozetindeki başarısız olan ve reddedilen operasyonlara eşittir. Rozete bir kez tıklamak kartı yeniden açar. Rozetin kapatma düğmesi onu temizlemez ("Issues cannot be cleared" (sorunlar temizlenemez)): sorunlar, nedenleri giderildiğinde kaybolur.

<a id="a-first-toolpath"></a>

## İlk takım yolu

1. **Bir model içe aktarın.** {{ <icon name="folder-open" /> }} **Model** öğesine tıklayın ve bir STL, OBJ veya STEP dosyası seçin. İçe aktarılan bir ağda delikler varsa modelin sayfasında **Repair mesh** bulunur; bu, köşe noktalarını kaynaklar, delikleri doldurur ve neyi değiştirdiğini bildirir. Sarım yönü içe dönük olan kapalı STL ve OBJ kabukları içe aktarılırken dışa çevrilir; böylece katı denetimleri parçanın dışını kullanır. Eksik cidarlarla ağa dönüştürülen kapalı bir STEP kabuğu, görüntüleme ve bağlama için **Incomplete** olarak yüklenebilir. Sayfası deliği adıyla belirtir; üzerindeki her operasyon post sırasında reddedilir. Sağlam bir modeli yeniden dışa aktarın veya bir STL içe aktarın; yüzeycik bütçesini artırmak eksik cidarları onarmaz.
2. **Ham parçayı ayarlayın.** {{ <icon name="tree-stock" /> }} **Stock** öğesine tıklayın. Ham parça bir kutu, bir silindir veya bir modelin kopyasıdır.
3. **İş parçası sıfır noktasını yerleştirin.** Programın yazıldığı iş koordinat sistemini (WCS) ayarlamak için {{ <icon name="tree-wcs" /> }} **Origin** öğesine tıklayın.
4. **Bir alet ekleyin.** {{ <icon name="tools" /> }} **Tools** öğesine, ardından **New tool…** öğesine tıklayın. Kesicinin tipini ve boyutunu girin, sonra **Add tool** öğesini seçin. Takım tutucular, alet numaraları ve `.camtools` kütüphanelerinin içe ve dışa aktarımı için bkz. [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md).
5. **Bir operasyon ekleyin.** Bir operasyon grubundan birini seçin, örneğin **2D** sekmesindeki {{ <icon name="op-face" /> }} **Face**. Sayfası şu sekmelerle açılır: Geometry, Heights, Passes, Lead in / Lead out, Feeds (ilerleme) (ve birkaç tür için Machine). Bir tür yalnızca ayarı bulunan sekmeleri gösterir.
6. **Üretin.** Sayfanın altındaki {{ <icon name="act-generate" /> }} **Generate** öğesine tıklayın. **Apply**, düzenlenen ayarları üretim yapmadan uygular; **Clear toolpath** yolu kaldırır ancak operasyonu korur.
7. **Kontrol edin.** Programı ham parça üzerinde oynatmak için {{ <icon name="act-simulate" /> }} **Simulate** öğesini, işlenmiş ham parçayı modelle karşılaştırmak için {{ <icon name="tree-stock" /> }} **Deviate** öğesini kullanın.
8. Projeyi (`.cc`) {{ <icon name="device-floppy" /> }} **Save** ile kaydedin ve {{ <icon name="act-post" /> }} ile [postlayın](@/guide/check-and-post/posting.md).

Diğer görevler: [Yaygın iş akışları](@/guide/getting-started/workflows.md).

Her biri tek bir makinede yapılan eksiksiz ilk parçalar: [İlk router parçanız](@/guide/getting-started/first-router-part.md) (plaka malzemede bir router işi) ve [İlk 4 eksenli parçanız](@/guide/getting-started/first-4axis-part.md) (microARC 4 takılı bir Tormach 770MX üzerinde indeksli 3+1 işleme). Aynı makinede [İlk sürekli 4 eksenli programınız](@/guide/getting-started/first-continuous-4axis-part.md), ilerleme hareketleri sırasında A eksenini döndüren bir programı postlar ve boş kesim yapar.

## Geri alma

Belgedeki her değişiklik bir komuttur; bu yüzden Ctrl+Z ve Ctrl+Y (macOS'ta Cmd+Z ve Cmd+Y) içe aktarmalar, ham parça, aletler, operasyon ayarları ve bağlamalar arasında adım adım ilerler. Tema değişiklikleri, görünümü hareket ettirme, imleci üzerine getirme ve simülasyonun oynatma konumu geçmişin bir parçası değildir.

Bir model içe aktarmadan önce [Birimler ve koordinatlar](@/guide/reference/units-and-coordinates.md) sayfasını okuyun: STL veya OBJ dosyasında birim yoktur ve 25.4 katlık bir hata kolayca gözden kaçar.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

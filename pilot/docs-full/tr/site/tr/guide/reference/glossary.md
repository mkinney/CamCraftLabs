+++
title = "Sözlük"
description = "CamCraft terimlerinin, uygulamanın kullandığı sözcüklerle anlamları ve her birini ele alan kılavuz sayfası."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Her madde, CamCraft'ın terimi nasıl kullandığını belirtir ve onu ayrıntılı olarak ele alan kılavuz sayfasına bağlantı verir. Terimler alfabetik sırayla listelenmiştir.

**Adaptive.** Bir alana adaptif pasolarla kaba talaş işlemi yapan bir Milling 2D (frezeleme) operasyon türüdür ve aynı zamanda 3D Pocket (cep) stratejilerinden biridir. Bkz. [Operasyonlar](@/guide/operations/_index.md).

**Yetenekler.** Bir `.cps` post işlemcisinin manifestinde bildirdiği maske: frezeleme için 1, tornalama için 2. Maske bildirmeyen bir post, tornalama yapmıyor olarak okunur; böylece CamCraft bir diyalektin ne konuştuğunu asla tahmin etmez. Bkz. [Post işleme](@/guide/check-and-post/posting.md#post-processors).

**Devredilen ham parça.** Bir bağlamanın geride bıraktığı malzeme. Sonraki bir bağlama, ilk ham parça yerine bunu ham parça kaynağı olarak alabilir; böylece doğrulama ve artık malzeme işleme, daha önce kaldırılmış malzemeyi görür. Yeni bağlamalar, ham parçayı ve iş parçası sıfır noktasını etkin bağlamadan devralabilir de. Bkz. [Bağlamalar](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Çarpışma.** Bir bağlama aparatına çarpan hareket. Post işlemci tüm programı çarpışmalara karşı denetler ve bir hareket bağlama aparatına çarptığında programı yazmayı reddeder. Bkz. [Post işleme](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL verisi.** Kesici konum verisi: herhangi bir post işlemci onu G koduna dönüştürmeden önce CAM'in ürettiği nötr alet konumları listesi. Bkz. [Modelden Tezgaha](@/guide/model-to-machine.md#the-five-steps).

**Diyalekt.** Kumandanın kendine özgü G kodu çeşidi; bunu bir post betiği yazar. Post sayfası diyalektleri adlarıyla sunar. Bkz. [Post işleme](@/guide/check-and-post/posting.md#post-processors).

**Kuru çalıştırma.** Alarmları ve yanlış hareketleri güvenli şekilde bulmak için bir programı kesim yapmadan (boş kesim) çalıştırmak. Bkz. [Modelden Tezgaha](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Yerel CAD dosyalarını SolidCraft tasarımlarına (`.sc`) dönüştüren ayrı bir dönüştürücü. CamCraft'ın bir parçası değildir. Bkz. [Modelden Tezgaha](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Bir operasyonun takım yolunu hesaplar ve denetler. Güvenli bir yol oluşturamayan bir hesaplama, hataya yol açan ayarın veya geometrinin adını veren bir mesajla durur ve asla yarım bir yol bırakmaz. Bkz. [Operasyonlar](@/guide/operations/_index.md#generating).

**Aşırı kesim.** Programın modelin içine kestiği yerde parçadan kaldırılan malzeme. Post işlemci aşırı kesim içeren bir programı reddeder ve Deviate bunun nerede olduğunu gösterir. Bkz. [Ret mesajını okuma](@/guide/reference/refusals.md#common-post-refusals).

**Takım tutucu.** Kesiciyi sıkan alet tutucusu. Takım tutucu profili alet düzenleyicisinde çizilir veya takım tutucu kütüphanesinden alınır; parçaya çarpan bir takım tutucu ise operasyonda uyarı olarak işaretlenir. Kılavuzdaki ayrıntılar için bkz. [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md#holders-and-profiles).

**Takım tutucu gövdesi.** Takım tutucunun gövdesi, yani alet düzenleyicisinin Body sekmesinin çizdiği, burnunun üzerindeki bölüm. Takım tutucunun geri kalanı gibi parçaya karşı denetlenir. Bkz. [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Tahrikli aletler.** Bir torna veya frezeleme-tornalama tezgahının taretinde bulunan tahrikli alet. Bir takım yolu mil C açıları belirtiyorsa bu tahrikli alet işidir: S sözcüğü tahrikli aleti döndürür ve iş parçası yalnızca C üzerinde döner. Bkz. [Bağlamalar](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp`, CamCraft'ı bir MCP sunucusu olarak sunar; böylece bir yapay zeka ajanı onu, pencerenin kullandığı geri alınabilir komutların aynılarıyla arayüzsüz olarak yönetebilir. Bkz. [Post işleme](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** CamCraft'ta, genellikle bir C ekseninde tahrikli aletlerle frezeleme de yapan, böylece tek bir bağlamada hem frezeleme hem tornalama yapan bir torna (çok görevli tornalama merkezi). Setup grubundaki Mill-turning hem frezeleme hem de tornalama operasyon gruplarını gösterir. Yerleşik tezgah `millturn.mch` dosyasıdır (Multitasking 5-axis). Aynı sözcük bazen freze tezgahında tornalama için de kullanılır; bu farklı bir bağlamadır: o maddeye bakın. Bkz. [Bağlamalar](@/guide/set-up/setups.md#machines).

**Model.** Parçayı tanımlayan, içe aktarılmış bir 3D ağ, STEP dosyası veya SolidCraft tasarımı (STL, OBJ, STEP, `.sc` veya `.solidcraft`). File grubundaki **Model** ile içe aktarın. Bkz. [İlk çalıştırma](@/guide/getting-started/first-run.md#a-first-toolpath).

**Yerel dosya.** Bir CAD programının, düzenlenebilir özellik geçmişini içeren kendi dosyası (`.f3d`, `.sldprt`). CamCraft bunu açmaz: STEP olarak dışa aktarın veya Dutchman ile dönüştürün. Bkz. [Modelden Tezgaha](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operasyon.** Tek bir işleme adımı: bir alet, kesilecek bir alan ve bunun nasıl kesileceği; Geometry, Heights, Passes, Lead in / Lead out, Feeds ve (birkaç türde) Machine sekmelerinde ayarlanır. Bkz. [Operasyonlar](@/guide/operations/_index.md).

**Parça.** İşlenmekte olan fiziksel parça. Modeller onu tanımlar, ham parça kesimle ona dönüştürülür ve Deviate işlenmiş ham parçayı onunla karşılaştırır. Bkz. [İlk çalıştırma](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Bir post işlemci: operasyonları tek bir kumandanın NC programına dönüştüren bir `.cps` betiği. Bir bağlama, postunu Post sayfasından seçer veya **Load post (.cps)** ile kendi postunu yükler. Bkz. [Post işleme](@/guide/check-and-post/posting.md#post-processors).

**Düşük doğruluk.** İçe aktarıcının taahhüt ettiğinden daha kaba bir ağ ile içe aktarılmış bir STEP modeli. Model sayfası bunu işaretler ve program kapısı, model daha yüksek bir adım bütçesiyle yeniden içe aktarılana kadar, arkasında duramayacağı denetim sonuçlarına dayanarak post işlemeyi reddeder. Bkz. [İlk çalıştırma](@/guide/getting-started/first-run.md#a-first-toolpath).

**Ret.** CamCraft'ın güvenli hale getiremediği bir işlemi yapmayı kabul etmemesi. Reddedilen bir post işleme, değişiklik veya takım yolu hesaplama hiçbir şey yazmaz ve nedenini belirtir; bu bir çökme değildir. Bkz. [Ret mesajını okuma](@/guide/reference/refusals.md).

**Artık malzeme.** Önceki operasyonlardan sonra hâlâ kesilmemiş olan malzeme; sonraki operasyonlar ve artık malzeme işleme buradan hareketle çalışır. **Frame rest**, görünümü kesilmemiş en kötü noktaya götürür. Bkz. [Operasyonlar](@/guide/operations/_index.md#checking).

**Bağlama.** Parçanın tek bir tezgahta tutulduğu bir düzen: ham parçası, iş parçası sıfır noktası, tezgahı, postu, bağlama aparatları, aletleri ve operasyonları. Bkz. [Bağlamalar](@/guide/set-up/setups.md).

**Bağlama föyü.** Tek bir bağlamanın aletlerini değiştirme sırasıyla, kesim ve hızlı hareket uzunlukları ve tahmini süreyle birlikte listeleyen bir metin sayfası. **Export setup sheets…** bunları yazar; post işleme yazmaz. Bkz. [Bağlamalar](@/guide/set-up/setups.md#setup-sheets).

**Tek tümce.** Bir satır çalıştırıp ardından bekleyen bir kumanda modu. Yeni bir programda adım adım ilerlemenin güvenli yoludur. Bkz. [Programı deneyerek doğrulama](@/guide/fundamentals/proving-out.md).

**Güncel değil.** Takım yolu artık girdileriyle eşleşmeyen bir operasyon: model, ham parça, alet, iş parçası sıfır noktası veya operasyonun kendi ayarları, takım yolu hesaplandıktan sonra değişmiştir. Güncel olmayan bir operasyon, yeniden hesaplanana kadar post işlemeyi engeller. Bkz. [Operasyonlar](@/guide/operations/_index.md#generating).

**Talaş derinliği.** Alet ekseni boyunca paso başına kesim derinliği; Passes sekmesinde bulunan bir ayar. Bkz. [Operasyonlar](@/guide/operations/_index.md#the-settings-tabs).

**Yanal adım.** Bitişik pasolar arasındaki yanal mesafe; Passes sekmesinde bulunan bir ayar. Auto, operasyon türünün sunduğu yerlerde tepecik yasasını uygular. Bkz. [Operasyonlar](@/guide/operations/_index.md#the-settings-tabs).

**Çıkıntı boyu.** Alet ucundan takım tutucunun burun yüzeyine kadar olan uzunluk: kesici ağız boyu artı sap; aletin takım tutucu profilinde gösterilir. Bkz. [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md#holders-and-profiles).

**Ham parça.** Parçanın kesilerek çıkarıldığı ham blok: bir kutu, bir silindir veya bir modelin kopyası; Setup grubundaki **Stock** ile ayarlanır. Verify ve simülasyon onun içine kesim yapar. Bkz. [Bağlamalar](@/guide/set-up/setups.md).

**Finiş payı.** Sonraki bir operasyonun kaldırması için parça üzerinde bırakılan malzeme; Passes sekmesinde **Stock to leave** olarak ayarlanır. Bkz. [Operasyonlar](@/guide/operations/_index.md#the-settings-tabs).

**Alet numarası.** Bir programın çağırdığı `T` numarası (yuva numarası da denir). Tezgahta o yuvaya takılı aletle ve kumandanın alet tablosunda o aletin satırıyla eşleşmelidir. Bkz. [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md).

**Alet telafisi.** Bir aletin, kumandada alet numarası altında saklanan ölçülmüş boyu (`H`) ve yarıçapı (`D`). Bkz. [Modelden Tezgaha](@/guide/model-to-machine.md#at-the-machine).

**Alet mili.** Aynayı tutan iş milinin aksine, kesiciyi döndüren mil. Bir frezeleme postunun S değeri onu tahrik eder. Bkz. [Bağlamalar](@/guide/set-up/setups.md#machines).

**Takım yolu.** Bir operasyonun oluşturduğu ve operasyon üzerinde önbelleğe aldığı kesici hareketleri. **Paths** önbellekteki tüm takım yollarını aynı anda gösterir. Bkz. [Operasyonlar](@/guide/operations/_index.md#generating).

**Freze tezgahında tornalama.** Torna olarak kullanılan bir freze tezgahı: parça freze milinde döner, torna aletleri tabla üzerinde durur ve her aletin kendi iş parçası sıfır noktası vardır. Bazı atölyeler buna da "mill-turn" der, ancak bu CamCraft'ın Mill-turn türü (tornada tahrikli aletler) değildir. CamCraft'ta bunun için freze bağlamasında kullanılan ve yalnızca MCP üzerinden ayarlanan bir parça-milde modu vardır. Pens burnu ve tabladaki komşu aletler henüz çarpışmaya karşı denetlenmiyor: bu güvenlik mesafelerini kendiniz kontrol edin.

**Verify.** Program yazılmadan önce tamamı üzerinde yapılan denetim: simüle edilen ham parçada aşırı kesim yoktur, hiçbir hareket bir bağlama aparatına çarpmaz ve hiçbir hareket takılı tezgahın belirttiği bir sınırı aşmaz. Bkz. [Post işleme](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Programın yazıldığı iş parçası koordinat sistemi. Her bağlamanın bir tane vardır ve post onu G54 ile G59 arasında etiketler. Bkz. [Bağlamalar](@/guide/set-up/setups.md#work-offset).

**İş parçası sıfır noktası.** WCS'nin ham parça üzerindeki yerleşimi; Setup grubundaki **Origin** ile ayarlanır. İş parçası sıfır noktasından ölçülen yükseklikler, bağlamanın iş parçası sıfır noktasını okur. Bkz. [Bağlamalar](@/guide/set-up/setups.md#work-offset).

**İş mili.** Torna veya frezeleme-tornalama tezgahında aynayı tutan mil. Bir tornalama bölümü onun üzerinde açılır ve bağlamanın ayna devir sınırını aşan sabit devirli (G97) bir hız, sınıra kısılmak yerine reddedilir. Bkz. [Bağlamalar](@/guide/set-up/setups.md#machines).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

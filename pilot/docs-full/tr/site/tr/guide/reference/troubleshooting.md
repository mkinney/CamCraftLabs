+++
title = "Sorun giderme"
description = "Gördüğünüz mesajı bulun, ne anlama geldiğini ve nasıl düzeltileceğini öğrenin."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Bu sayfa, gördüğünüz şeye göre düzenlenmiştir. Mesajı (veya başlangıcını; açılı ayraç içindeki bölümler sizin operasyonunuz, aletiniz veya sayılarınızla doldurulur) bulun, ne anlama geldiğini okuyun, ardından çözümü uygulayın. Retlerin dayandığı kurallar için bkz. [Bir reddi okuma](@/guide/reference/refusals.md).

## Uygulama pencere açmıyor

### `no GPU adapter could render to this window`

**Anlamı.** CamCraft çizimi ekran kartıyla yapar ve denediği bağdaştırıcıların hiçbiri pencereye görüntü sunamadı. Mesajın devamında nelerin denendiği ve nelerin atlandığı listelenir.

**Nedenleri.** Eski veya eksik bir grafik sürücüsü; GPU'su olmayan bir uzak masaüstü veya sanal makine; yalnızca tek bir grafik arka ucunda çalışan bir sürücü.

**Çözüm.**
1. Grafik sürücüsünü güncelleyin ve uygulamayı yeniden başlatın.
2. Bir arka uç seçin: CamCraft'ı `--gpu-backend dx12`, `metal`, `vulkan` veya `gl` ile başlatın ya da `CAMCRAFT_GPU_BACKEND` ortam değişkenini bunlardan birine ayarlayın. Komut satırı seçeneği, değişkene göre önceliklidir.
3. Yanlış kart kullanılıyorsa istediğiniz kartı `--gpu <part of its name>` (veya `CAMCRAFT_GPU`) ile belirtin.

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Anlamı.** İstediğiniz arka uç bu dördünden biri değil. CamCraft, sessizce başka birini seçmek yerine, adını belirterek isteği reddeder.

**Çözüm.** `--gpu-backend` veya `CAMCRAFT_GPU_BACKEND` içindeki yazımı düzeltin. Değeri olmayan bir seçenek (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) de aynı şekilde reddedilir: ona bir değer verin.

## CamCraft açıldığında masaüstü donuyor veya yeniden başlıyor (Linux, iki GPU)

**Anlamı.** Birden fazla ekran kartınız var ve CamCraft penceresini, monitör takılı olmayan harici bir ekran kartında çizdi; monitörleriniz ise diğer karta (çoğunlukla işlemciye tümleşik olana) bağlı. Bazı Wayland masaüstleri, hiçbir monitörü sürmeyen bir karttan görüntüyü alamaz. Bu durum, bir masaüstü bilgisayarda KDE Plasma 6.8 ve bir Intel Arc kartla görüldü: masaüstü `Vulkan device lost` kaydını yazar ve çökebilir; bu da açık olan tüm pencereleri kapatır. Aynı karttaki diğer programlar da, örneğin `vkcube`, aynı duruma yol açar; dolayısıyla neden CamCraft değil, masaüstü ve grafik sürücüsüdür.

Günlük dosyası (`camcraft.log`) hangi kartın kullanıldığını belirtir. İkinci bir kart mevcut olduğunda, dosyada ayrıca `gpu: drawing on the discrete` ile başlayan bir satır da bulunur.

**Çözüm.** Monitörlerinizin bağlı olduğu kartı seçin:
1. CamCraft'ı `--gpu <part of its name>` ile, örneğin `--gpu "UHD Graphics 630"` ile başlatın veya `CAMCRAFT_GPU` değişkenini aynı metne ayarlayın. Adlar, günlük dosyasının `gpu: seen` satırlarında yer alır.
2. Ya da Wayland yerine X11 üzerinden çalıştırın; bu, harici kartın kullanılmaya devam etmesini sağlar: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU hesaplaması CPU'ya geri döner

Günlükte `uncaptured GPU error` veya `GPU compute device lost` bildirilebilir. Bu durumda paylaşılan hesaplama aygıtı, işlemin (process) geri kalanı boyunca devre dışı kalır. CamCraft ilk hata nedenini saklar, bunu günlüğe bir kez yazar ve sonraki ham parça kesim hesaplamaları için CPU yolunu kullanır. Başarısız olan hesaplama aygıtını tekrar tekrar yeniden oluşturmaz.

Hesaplama devre dışı olarak başlatmak için CamCraft'ı başlatmadan önce `CAMCRAFT_GPU_COMPUTE=off` ayarını yapın. Bu, pencereyi çizen bağdaştırıcıyı seçmez. Hesaplamanın CPU'ya geri dönmesi, her grafik sürücüsü hatasından kurtulma sağlamaz: pencere çizilemiyorsa yukarıdaki pencere sorun giderme adımlarını uygulayın. CPU'ya geri dönüş, doğrulamayı atlamaz ve makine güvenliğini de kanıtlamaz.

## Post işleme

Bunların tümü **Post refused** penceresinde görünür; dosyaya hiçbir şey yazılmadı.

### `no operations to post`

**Anlamı.** Belgede yazılacak hiçbir operasyon yok.

**Çözüm.** Bir operasyon ekleyin, ardından onu oluşturun ve yeniden post işlemi yapın.

### `no operations to post: every operation is suppressed`

**Anlamı.** Operasyonlar var, ancak hepsi kapatılmış; bu nedenle program boş olurdu.

**Çözüm.** Programda yer alması gereken operasyonların bastırmasını kaldırın.

### `<operation>: no toolpath yet - generate it first`

**Anlamı.** Operasyon hiç oluşturulmadı, bu yüzden post edilecek bir şey yok.

**Çözüm.** Operasyonu seçip **Generate** düğmesine tıklayın, ardından yeniden post işlemi yapın.

### `<operation>: inputs moved since generation - regenerate before posting`

**Anlamı.** Operasyonun takım yolu güncel değil. Model, ham parça, alet, iş parçası sıfır noktası veya operasyonun kendi ayarları, takım yolu oluşturulduktan sonra değişti. Operasyon sayfası aynı durumu, nedeniyle birlikte `Stale` olarak gösterir.

**Çözüm.** Operasyonu seçip **Generate** düğmesine tıklayın. Eskimiş tüm operasyonları bulmak için operasyon sayfalarında `Stale` ifadesini arayın. Bir alet kitaplığı dosyasından aynı adlı bir aletin yüklenmesi de o aleti kullanan operasyonları eskitir: bunları yeniden oluşturun.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Anlamı.** Operasyonun oluşturulduğu alet silinmiş, artık bir alet değil veya bu tür operasyonun kesimini yapamıyor (mesaj, operasyonun neye ihtiyaç duyduğunu belirtir). Yeniden oluşturmak işe yaramaz, bu nedenle post işlemi, adı belirtilerek engellenir.

**Çözüm.** Operasyonu açın, Geometry sekmesinde uygun bir alet seçin (veya aleti yeniden ekleyin) ve tekrar **Generate** düğmesine tıklayın.

### `<operation>: tool <n> is not in the library`

**Anlamı.** Operasyonun alet numarası, belgenin alet kitaplığında yok.

**Çözüm.** Aleti ekleyin veya operasyon için başka bir alet seçin, ardından yeniden oluşturun.

### `post blocked - <operation>: <n> warning(s): ...`

**Anlamı.** Operasyonun kendi denetimleri, takım yolunda güvenli olmayan bir şey buldu. İşaretlenen hareketler görünüm penceresinde gösterilir. Aşağıdaki satırlar sık karşılaşılan uyarıları açıklar.

**Çözüm.** Uyarıları okuyun, her birinin belirttiği ayarı veya geometriyi düzeltin ve yeniden oluşturun.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Anlamı.** Tüm programın simülasyonu, bir dizi ızgara hücresinde parçadan malzeme kaldırıldığını tespit etti; en kötü derinlik ve yeri de belirtilir.

**Nedenleri.** Çok küçük veya negatif bir finiş payı; bir köşe için fazla büyük bir alet; birbirine göre yanlış yerleştirilmiş ham parça veya model; daha önceki bir operasyonun finiş yüzeyine kesim yapan takım yolu.

**Çözüm.**
1. Yerini görmek için **Simulate** ve **Deviate** komutlarını çalıştırın.
2. Orada kesim yapan operasyonu düzeltin (finiş payını, aleti ve derinlikleri kontrol edin) ve yeniden oluşturun.
3. Yeniden post işlemi yapın.

### `stock sim did not judge this program: ...`

**Anlamı.** Ham parça simülasyonu programı denetleyemedi, bu nedenle CamCraft programın güvenli olduğunu söyleyemez. Operasyonları kapsayan başka bir denetim de yoksa, post işlemi değerlendirilmeden geçirilmek yerine reddedilir.

**Çözüm.** İki noktadan sonraki nedeni okuyun. Tipik nedenler, eksik ham parça (aşağıdaki `no stock yet` maddesine bakın) veya güncel bir sonucu olmayan bir operasyondur: ham parçayı tanımlayın, adı belirtilen operasyonları yeniden oluşturun ve tekrar post işlemi yapın.

### `<operation> carries no generator-time verify verdict`

**Anlamı.** Operasyonun takım yolu, oluşturma sırasında çalışan güvenlik denetimi olmadan oluşturuldu; bu nedenle hiçbir şey onu değerlendirmedi.

**Çözüm.** Operasyonu yeniden oluşturun.

## Güncellemeden sonra operasyonlar eskir

Yeni bir sürüm, bir takım yolu oluşturucusundaki bir kusuru giderebilir. Böyle bir düzeltme takım yolunu değiştirdiğinde, bir projenin düzeltmeden önce kaydettiği önbellekteki her takım yolu bir kez eskimiş olarak görünür. Post işlemi yapmadan önce bu operasyonları yeniden oluşturun. Böylece eski, yanlış bir hareket hiçbir zaman sessizce post edilemez.

## Doğrulama uyarıları (çarpışmalar)

Bunlar operasyon sayfasında ve görünüm penceresinde gösterilir ve post işlemini engeller.

### `shank/holder at move <n> collides with the uncut stock` (veya `... the part or an island`)

**Anlamı.** O harekette aletin sapı veya takım tutucu malzemeye giriyor: alet derinlik için fazla kısa veya takım tutucu boşluk için fazla geniş.

**Çözüm.** Daha uzun bir alet veya daha fazla dışarıda kalan boy (**Tools**, aletin takım tutucusu ve uzunluğu), daha ince bir takım tutucu veya daha küçük bir paso derinliği kullanın ve yeniden oluşturun.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Anlamı.** Takım tutucu, parçaya veya kesilmemiş ham parçaya kendi güvenlik mesafesinden daha fazla yaklaşıyor.

**Çözüm.** Yukarıdakiyle aynı: daha fazla dışarıda kalan boy veya daha küçük bir takım tutucu.

Harici bir programın (CamCraft'ın oluşturmadığı bir programın) NC simülasyonu da aleti takılı olduğu haliyle okur: dışarıda kalan boyu, çizilen boynu ve takım tutucu gövdesi, düz bir silindir olarak değil, bu haliyle parçaya karşı değerlendirilir. Bu nedenle böyle bir programda parçaya çarpan bir takım tutucu bileziği, simülasyonun bir gövde bulgusu olarak bildirilir ve sessizce geçmez.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Anlamı.** Hızlı bir hareket, ham parçanın üzerinden geçmek yerine içinden geçecekti. Hareket güvenlik mesafesi düzleminin altındadır veya güvenlik mesafesi düzlemindedir ve düzlemin kendisi ham parçanın içindedir. İkinci durumda operasyon, yükseklikleri içeren `Clearance in stock: ...` notunu da taşır.

**Çözüm.** Operasyonun Heights sekmesindeki güvenlik mesafesi yüksekliğini ham parçanın üst yüzüne veya daha yukarısına yükseltin ve yeniden oluşturun. Ham parçayı daha önceki bir operasyonda yüzey frezeleme ile alçaltmak, ham parçanın içinde kalan bir güvenlik mesafesi düzlemini düzeltmez: operasyonun ilk hareketi yine de ham parçanın başlangıçtaki halinin üzerinden geçmek zorundadır (aşağıdaki ilk hızlı hareket maddesine bakın).

Post edilmiş veya harici bir programın NC simülasyonu, ham parçada program sırasına göre kesim yapar ve her hızlı hareketi önceki hareketlerin bıraktığı ham parçaya göre değerlendirir; bu nedenle henüz kesim yapılmamış ham parçaya giren bir hızlı hareket de orada bulunur. Kontrolün kendi bütçesi içinde ulaşamadığı bir hızlı hareket için "rapid move <n> was not judged (station budget spent)" (hızlı hareket değerlendirilmedi, istasyon bütçesi tükendi) yazar. Bu, kontrolden geçti anlamına gelmez.

### `tool meets the part on rapid move <n>`

**Anlamı.** Alet, alet sapı veya tutucusu bir hızlı harekette bitmiş parçaya temas ediyor. Hareket yalnızca yatay bir geçiş değil, bir kalkış veya iniş de olabilir. Bu, yukarıdaki ham parça mesajı değildir: güvenlik mesafesi düzlemi doğru olabilir. Tanılama, parçaya giren hızlı hareketleri ham parçaya giren hızlı hareketlerden ayrı, kendi grubunda ve her birini hareket numarasıyla gösterir. MCP `verify`, `rapid_in_part` türünü bildirir. Bu bulgu post işlemini engeller.

**Çözüm.** Görüntü alanında adı geçen hareketi seçin. Girişi veya bağlantı hareketini parçadan uzaklaştırın, geri çekme veya güvenlik mesafesi yüksekliğini artırın ya da daha kısa veya daha ince bir alet ve tutucu takımı kullanın. Ardından yeniden üretin.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Anlamı.** Alet değişiminden sonra makine, aletin tabla üzerinde nerede durduğunu bilmez. Önce güvenlik mesafesi yüksekliğine çıkar veya iner, ardından bu yükseklikte operasyonun başlangıcına gider. Bu hareket, ham parçanın herhangi bir bölümünün veya herhangi bir bağlama aparatının üzerinden geçebilir. (Haas postu ise, makine dosyası makinenin güvenli yüksekliğini belirtiyorsa bunun yerine o yüksekliğe çıkar ve operasyonun başlangıcında aşağı iner. Kontrol aynıdır.) Burada `Z<h>` güvenlik mesafesi yüksekliği, ham parçanın veya bir bağlama aparatının üst noktasından (`Z<t>`) daha alçaktır; bu nedenle hareket ona çarpabilir. Aletin nereden geldiği bilinmediği için kontrol, ham parçanın başlangıçtaki halinin tamamını ve kurulumdaki her bağlama aparatını, nerede durursa dursun, dikkate alır. Eğik (3+2) bir operasyonda yükseklikler, eğik düzlemin orijininden başlayarak eğik alet boyunca ölçülür.

**Çözüm.** Operasyonun Heights sekmesindeki güvenlik mesafesi yüksekliğini `Z<t>` değerinin üzerine çıkarın ve yeniden üretin. Bu, daha önceki bir operasyonun kesim yaparak açtığı bir cep içindeki operasyon için de geçerlidir: onun güvenlik mesafesi yüksekliği yine de ham parçanın başlangıçtaki üst noktasının ve her bağlama aparatının üst noktasının üzerinde kalmalıdır.

Post işlemi ve **Verify**, yeniden üretme yapmadan bu kontrolü bağlama aparatlarının ve ham parçanın şu anki durumuna göre yeniden okur. Generate işleminden sonra eklediğiniz veya yükselttiğiniz bir bağlama aparatı post sırasında yakalanır; ilk hareketin yolundan çektiğiniz bir bağlama aparatı ise artık post işlemini engellemez. Bu yeni okuma tamamlanamazsa veya makine tablasını değerlendiremezse, son Generate işleminin kararları geçerli kalır ve post satırı bunu belirtir. Operasyon sayfası, operasyon yeniden üretilene kadar son Generate işleminin kararını gösterir.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Anlamı.** Yukarıdaki maddeyle aynı kontrol, eğik (3+2) bir operasyonda yapılır. Yükseklikler eğik alet boyunca ölçülür. `<h>`, operasyonda ayarlandığı haliyle güvenlik mesafesi yüksekliğidir; `<t>` ise aynı şekilde ölçülen, ham parçanın veya bir bağlama aparatının en yüksek köşesidir. En yüksek köşe, eğmenin yukarı kaldırdığı taraftadır; bu nedenle ham parçanın dik durduğu haldeki üst noktasından daha yüksek olabilir.

**Çözüm.** Operasyonun Heights sekmesindeki güvenlik mesafesi yüksekliğini en az `<d>` mm artırın ve yeniden üretin.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Anlamı.** Alet, tutucu veya bir hızlı hareket, kurulumdaki bir mengeneye, bağlama pabucuna veya başka bir bağlama aparatına çarpıyor. Kontrol, aleti takılı olduğu haliyle kullanır: çıkıntı boyu, çizilen boyun ve tutucu gövdesi. Post edilmiş bir programın NC simülasyonu da aynı takılı şekli bağlama aparatlarına göre değerlendirir.

**Çözüm.** Kurulumun Fixtures sayfasında bağlama aparatını taşıyın veya boyutunu değiştirin ya da operasyonu aparattan uzak duracak şekilde değiştirin (daha uzun bir alet, farklı bir yaklaşma) ve yeniden üretin.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Anlamı.** Kurulumda iş parçası bağlama düzeni var ve bağlama aparatı kontrolü mil muhafazası olmadan yapıldı, çünkü makine dosyası onun için bir boyut belirtmiyor (veya takılı bir makine yok: bu durumda satırda "no machine is mounted" (takılı makine yok) yazar). Alet, alet sapı ve tutucu kontrol edildi. CamCraft hiçbir zaman bir muhafaza boyutu varsaymaz. Doğrulama raporu ve NC simülasyonu bu satırı birlikte verir. Bu bir "not judged" (değerlendirilmedi) satırıdır, kontrolden geçti anlamına gelmez.

**Çözüm.** Makinenin kafasında mil gövdesinin çapını ve uzunluğunu belirtin (`.mch` dosyasındaki `body_diameter` ve `body_length`) veya bunları belirten bir makine takın ve yeniden doğrulayın. O zamana kadar mil muhafazası ile iş parçası bağlama düzeni arasındaki güvenlik mesafesini makinede kontrol edin.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Anlamı.** Kurulumda iş parçası bağlama düzeni var ve makine dosyası yalnızca mil burnunu belirtiyor (`body_nose_only: true`). Bağlama aparatı kontrolü aleti, alet sapını, tutucuyu ve mil burnunu değerlendirdi, ancak burnun üzerindeki daha geniş mil kafasını değerlendirmedi. Tormach PCNC 770 ve PCNC 1100 dosyaları bu satırı verir: Tormach bunların burun ölçüsünü yayımlar, ancak kafanın tam şeklini yayımlamaz. Bu bir "not judged" (değerlendirilmedi) satırıdır, kontrolden geçti anlamına gelmez.

**Çözüm.** Mil kafası ile yüksek iş parçası bağlama elemanları arasındaki güvenlik mesafesini makinede kontrol edin. Kafanızın şeklini biliyorsanız, makine dosyasının kendi kopyanızda onu içine alan bir gövde belirtin ve `body_nose_only` ifadesini kaldırın.

### `flat or bull-nose rest unmeasured from move <n>`

**Anlamı.** Envelope doğrulayıcısı, düz parmak freze veya köşe radyüslü frezenin alet dik dururken yaptığı doğrusal kesme hareketlerini parçaya dalma açısından model katısına göre kontrol etti (yay veya eğik hareketler güvenli tarafta kalınarak parçaya dalma sayılır), ancak bu freze türleri için kalan ham parça miktarını ölçmedi. Bunu 3D Finish Waterline için belirtilen talaş derinliğinde (Stepdown) ölçer; modelde kontrolün örneklediğinden daha fazla yüzey varsa veya seviyelerin içinde aşağıya bakan bir yüzey varsa bu uyarıyı orada da görürsünüz. MCP `verify` bunu `rest_unjudged` türü olarak bildirir.

**Çözüm.** Ölçülmemiş kalan ham parça hiçbir zaman sıfır sayılmadığı için bu uyarı post işlemini engeller. Envelope finiş paso operasyonlarında bilye frezesi kullanın veya post işleminden önce operasyon modunu ve alet türünü kontrol edin.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Anlamı.** Düz parmak freze veya köşe radyüslü freze ile yapılan 3D Finish Waterline, frezenin ulaşamadığı ham parça malzemesi bırakıyor: freze orada modele değecek şekilde konumlandırılsaydı komşu bir yüzeyi keserdi. Olağan neden, yarıçapı aletin yarıçapından küçük bir iç köşedir. Sayı, bu operasyonun kesim hareketlerinden ölçülen, kalan en fazla ham parça miktarıdır. MCP `verify` bunu `rest_unformed` türü olarak bildirir.

**Çözüm.** Daha sonraki bir operasyon köşeyi işleyecek olsa bile uyarı post işlemini engeller. Yarıçapı köşenin yarıçapından büyük olmayan bir alet kullanın.

## Makine sınırları

### `machine <name>: <n> limit problem(s): ...`

**Anlamı.** Program, takılı makinenin yapabileceğini belirttiğinden fazlasını istiyor. Her sorun adıyla belirtilir. Sık göreceğiniz iki tanesi:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (veya `below`): devir sayısı makinenin aralığının dışında.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: bir hareket bir eksenin sonunu aşıyor.

**Nedenleri.** Program gerçekten makinenin aralığının dışındadır veya makine dosyasındaki sayı yanlıştır.

**Çözüm.**
1. rpm için operasyonun (veya aletin) devir sayısını değiştirin.
2. Strok için, hareket strok içinde kalacak şekilde iş parçası sıfır noktasını veya parçayı taşıyın ya da başka bir makine seçin.
3. Makine dosyasındaki sayı yanlışsa, makine düzenleyicisinde makinenin kılavuzuna bakarak düzeltin.

## Ham parça, kurulumlar ve bağlama aparatları

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Anlamı.** Operasyonun hesaplama yapabilmesi için ham parça gerekir, ancak kurulumda ham parça yok.

**Çözüm.** Setup > Stock yoluna gidip ham parçayı tanımlayın (bkz. [Kurulumlar](@/guide/set-up/setups.md)), ardından yeniden üretin. Mengene iletişim kutusu aynı şeyi başka sözlerle söyler: mengene, içe aktarılan modeli değil ham parçayı sıkar.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Anlamı.** Mengene ile ham parça üst üste biniyor, bu nedenle mengene yerleştirilemiyor.

**Çözüm.** Mengeneyi ham parçadan uzaklaştırın (veya Stock sayfasında ham parçanın boyutunu ya da konumunu düzeltin) ve mengeneyi yeniden yerleştirin.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Anlamı.** Korunan parça malzemesinin etrafında çalışan, kaynağı ham parça olan bir 2D Pocket (cep), 2D Adaptive veya 2D Offset operasyonu, alan ayarları ve finiş payı uygulandıktan sonra ham parça şeridinde frezeyi hiçbir yere yerleştiremiyor. Dikdörtgen bir ham parça-parça bandında mesaj `(minimum side width <w>)` ifadesini içerir; eğri, içbükey veya çok adalı bantlarda bu genişlik yazılmaz. Tüm uzunluklar belge birimlerindedir.

**Çözüm.** Daha küçük bir alet kullanın, Setup > Stock sayfasında ham parça payını artırın, finiş payını azaltın veya bunun yerine parçanın dışında bir **2D Contour** (kontur) ile kesim yapın.

## Araçlar

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Anlamı.** Bir torna aletinin kesici uç yönü tanımlı değil, bu nedenle CamCraft hangi köşenin sıfırlandığını (touch-off) bilemiyor.

**Çözüm.** Aleti alet düzenleyicisinde açın ve torna yönünü kesici uca uyan 1 ile 9 arasındaki sayıya ayarlayın.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Anlamı.** Çizdiğiniz, içe aktardığınız veya kütüphaneden seçtiğiniz tutucu kabul edilmedi. Nedeni ardından yazılır. Kütüphanedeki bir tutucu için bu `a Ø<d> mm shank does not fit - the holder takes <sizes>` veya `there is no holder '<name>' in the holder library` olabilir; bir alet gövdesi için `the tool body reaches into the flutes`.

**Çözüm.** Aletin sapını alan bir tutucu seçin veya profili sapın ucundan başlayacak şekilde düzeltin ve yeniden uygulayın. Bir profil kabul edilene kadar alet, tutucu silindirini korur.

## Program yazılmıyor

### `cannot write <path>: <reason>`

**Anlamı.** NC programı seçtiğiniz yere kaydedilemedi. Hiçbir şey post edilmedi.

**Nedenleri.** Klasör yoktur veya salt okunurdur, dosya başka bir programda açıktır ya da disk doludur.

**Çözüm.** Dosyayı açık olduğu diğer yerde kapatın, yazma izniniz olan bir klasör seçin ve yeniden post edin.

### `<operation>: no post resolved for its setup`

**Anlamı.** Operasyonun bağlamasında post işlemci yok.

**Çözüm.** Bağlamanın Post sayfasını açın ve yerleşik bir post seçin ya da **Load post (.cps)** ile bir `.cps` post betiği yükleyin.

## Model içe aktarma

### `file is empty`

**Anlamı.** Seçtiğiniz dosyanın içeriği yok.

**Çözüm.** Modeli CAD programınızdan yeniden dışa aktarın ve yeni dosyayı içe aktarın.

### `corrupt STL: <reason>` (ayrıca `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Anlamı.** Dosya, uzantısının belirttiği biçimde okunamadı. İki noktadan sonraki neden, sorunun nerede çıktığını söyler. Hiçbir şey içe aktarılmadı.

**Nedenleri.** Başarısız bir kopyalama veya indirme yüzünden yarıda kesilmiş bir dosya; uzantısı başka bir uzantıyla değiştirilmiş bir dosya; model dışında bir şey yazan bir dışa aktarma.

**Çözüm.** CAD programından yeniden dışa aktarın ve dosyanın orada açıldığını kontrol edin.

### `STEP model not meshed: <reason>`

**Anlamı.** STEP dosyası okundu, ancak CamCraft bir gövde için içe aktarma toleransı içinde kalan bir ağ oluşturamadı. Neden, gövdeyi ve ağın oluşturulmasını neyin durdurduğunu belirtir. Hiçbir şey içe aktarılmadı: toleransının dışında kalan bir ağ hiçbir zaman takım yolu için kullanılmaz.

**Nedenleri.** Çoğunlukla dosyadaki bir hata değil, ağ oluşturucunun bir sınırıdır. Örneğin `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm`, üçgenleri yüzeyden hâlâ 0.27 mm uzaktayken ağ oluşturucunun 0 numaralı yüzü inceltmeyi bıraktığını, içe aktarmanın ise 0.005 mm gerektirdiğini söyler. Diğer nedenler, tolerans için fazla büyük olan bir gövdeyi veya kapanmayan bir ağı belirtir.

**Çözüm.** `capped` durumundaki bir yüz veya kenar için o yüzeyi veya eğriyi daha basit bir biçimde (örneğin derecesi 3 olan bir B-spline olarak) yeniden dışa aktarın ya da parçanın bir STL dosyasını içe aktarın. Diğer nedenler için modeli yeniden dışa aktarın veya bir STL içe aktarın.

### STEP eğri alt bölümlemesi reddedildi

**Anlamı.** Bir kenar veya süpürme eğrisi süreksizdir, sonlu olmayan noktalar üretir ya da sınırlı değerlendirme bütçesini aşar. Mesaj, kenarı ve kabuğu veya süpürülmüş yüzü adıyla belirtir. CamCraft, onu alt bölümlere ayırmak için sınırsız zaman harcamak yerine o içe aktarmayı durdurur.

**Çözüm.** Kaynak geometriyi onarın veya yeniden dışa aktarın. Birleştirilmiş bir B-spline düğümü geçerli olabilir; gerçek bir sıçrama ise kaba bir toleransla güvenli hale getirilemez.

Aynı yüzü birden fazla kez listeleyen bir kabuk, herhangi bir yüzün ağı oluşturulmadan önce, kabuk okunurken reddedilir. Mesaj yüzü adıyla belirtir, örneğin "face #53 is used twice" (yüz iki kez kullanılmış). Kaynak modeli düzeltin; bunu aşmak için toleransı genişletmeyin.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Anlamı.** Bir nottur, ret değildir. Bir yüzey modelinde (kapalı bir katı değil, bir yaprak gövde) açık kenarları yan yana uzanan ancak birleştirilmemiş iki yüz vardır: yaprak gövdenin içinde bir çatlak. Not, her yüz çiftini bir kez (ilk sekizini, ardından "and N more" (ve N tane daha)) ve en geniş boşluğu belirtir. Yaprak gövde önceki gibi içe aktarılır. Çok büyük bir yaprak gövde için ise bunun yerine "the free edges of the sheet were not checked for gaps between its faces" (yaprak gövdenin serbest kenarları, yüzleri arasındaki boşluklar için kontrol edilmedi) iletisi verilir.

**Çözüm.** Çatlak takım yolu için önemliyse, o yüzleri CAD programında dikin ve dosyayı yeniden içe aktarın.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Anlamı.** Bir katının ağı kapalı olarak oluşturulamadı ve CamCraft açık kalan yüzleri adıyla belirtemedi. Hiçbir mesajın göstermediği bir deliği olan bir model vermek yerine içe aktarmayı reddeder.

**Çözüm.** Katıyı CAD programında onarın veya yeniden dışa aktarın.

### Kenarlarından ayrık bir köşe noktası nedeniyle STEP içe aktarma reddedildi

**Anlamı.** İyileştirmeden sonra katıda hâlâ içe aktarma sınırından büyük bir uç noktası boşluğu var. Dosya bir tolerans belirtmiyorsa sınır 0.001 mm'dir; tolerans belirten bir dosya, 0.001 ile 0.01 mm arasında kalmak üzere o toleransı alır. Ret mesajı kullandığı sınırı belirtir, boşluğu ve en büyük boşluğa sahip köşe noktasının koordinatlarını milimetre olarak verir, örneğin `vertex (40.000000, 40.000000, 60.500000) mm`; böylece onu CAD programında bulabilirsiniz.

**Çözüm.** Modeli o köşe noktasında onarın veya yeniden dışa aktarın.

Bazı dosyalar eskisine göre daha az sorunla okunur. Çekirdek, bir yüz üzerinde oluşturduğu eğriyi kenarına bir yuvarlama payı kadar kala bitirdiğinde (bir köşe radyüsü üzerindeki bir Fusion elips kenarı) katı artık reddedilmez. Eğri kenarları yüzeylerinden ayrık duran ve tolerans belirten bir dosyanın ağı, kenar boşlukları izin verdiği ölçüde, istenenden daha kaba bir toleransla bir kez daha oluşturulabilir. Bu modelin doğruluğu düşüktür ve kontroller onu buna göre ele alır; ağı o zaman bile oluşturulamayan bir dosya reddedilir ve mesaj istenen toleransı belirtir. Bir STEP okumasını iptal etmek artık çok kenarlı bir yüzün eğri oluşturma işlemi sırasında da durdurur.

### '<model>' modeli: `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Anlamı.** Model incelenmek üzere yüklendi, ancak kapalı bir STEP kabuğunda ağ oluşturulduktan sonra eksik cidarlar var. Model sayfası ve içe aktarma durumu deliği belirtir. Modele karşı yapılan hiçbir aşırı kesme kontrolüne güvenilemediği için model üzerindeki her operasyon post aşamasında reddedilir.

**Çözüm.** Modeli yeniden dışa aktarın veya sağlam bir STL içe aktarın. Daha yüksek bir faset bütçesi kaba yüzeyleri giderir, bu eksik cidarları gidermez. Alet gövdesi ve bağlama aparatı içe aktarmaları, bu tür kabukları eksik olarak yüklemek yerine yine reddeder.

### `unsupported file type: <ext>`

**Anlamı.** CamCraft STEP, STL ve OBJ dosyalarını okur; bu uzantı bunlardan hiçbiri değil.

**Çözüm.** Modeli STEP (en iyisi; yüzeyleri tam olarak korur), STL veya OBJ olarak dışa aktarın.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Anlamı.** IGES dosyaları (`.iges`, `.igs`) ve yerel CAD dosyaları (örneğin `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) adları belirtilerek reddedilir: CamCraft'ta bunlar için bir okuyucu yoktur. Masaüstü uygulamasında, yerel dosyalardan STEP'e dönüştürücü için **Settings > Tools and import** altında bir **cadmpeg program** satırı bulunur, ancak henüz hiçbir yerel biçim bunun üzerinden dönüştürülmüyor. Tarayıcı sürümünde aynı dosyalar içe aktarma başlamadan önce reddedilir.

**Çözüm.** Modeli CAD programınızdan STEP olarak yeniden dışa aktarın.

### `model exceeds the import limit`

**Anlamı.** Modelde, bir içe aktarmanın alabileceğinden daha fazla faset var.

**Çözüm.** Daha kaba bir ağ veya bir STEP dosyası dışa aktarın (STEP dosyası içe aktarılırken bir bütçeye göre üçgenlenir).

### `imported mesh contains non-finite coordinates`

**Anlamı.** Dosyada sayı olmayan bir koordinat var; bu nedenle modele güvenilemez.

**Çözüm.** Modeli CAD programında onarın veya yeniden dışa aktarın.

### `the STEP file states no length unit`

**Anlamı.** STEP dosyasının birim bağlamlarında uzunluk birimi yok. CamCraft modeli tahmin edilen bir birimle okumaz, çünkü yanlış bir tahmin parçayı 25.4 kat fazla büyük veya fazla küçük yapar.

**Çözüm.** Masaüstü uygulamasında, içe aktarmanın gösterdiği **Length unit** sorusunda birimi seçin. Bir betik veya MCP istemcisi, `units` değerini `"mm"` veya `"in"` olarak ayarlayıp dosyayı yeniden içe aktarır. Bir alet tutucu veya bağlama aparatı için dosyayı birimi belirtilmiş olarak yeniden dışa aktarın. CamCraft yanıtı saklamaz: dosyanın bir sonraki içe aktarılışında, bağlantılı bir dosyadaki değişikliğin ardından yapılan içe aktarma da dahil, yeniden sorulur.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Anlamı.** Bir STEP dosyası birden fazla uzunluk birimi bildiriyor ve bunlar birbiriyle uyuşmuyor. CamCraft, parçanızın ölçeğini tahmin etmek yerine dosyayı reddeder.

**Çözüm.** STEP dosyasını tek bir uzunluk birimiyle yeniden dışa aktarın. 25.4 kat fazla küçük veya büyük gelen, inç cinsinden bir dosya, birimi belirtilmeden dışa aktarılmıştır: model sayfasında boyutu kontrol edin ve milimetre cinsinden yeniden dışa aktarın.

### Bir işleme ağı reddedilir veya yeniden denenir

İşleme ağı, aşırı kesme kontrollerinin okuduğu yüzeydir. Ağın modelden ölçülen sapması istenen toleransı aşarsa CamCraft, tüm kabul kontrollerini koruyarak kiriş değerinin yarısıyla ağı bir kez daha dener ve daha ince kiriş değerini ağ raporuna kaydeder. Spline ve döndürülmüş yüzlerdeki sapma dik izdüşümle ölçülür ve sınır, yalnızca örnek noktaları değil, örnek noktaları arasındaki yüzeyi de kapsar. Sınırı hâlâ toleransı aşan bir ağ, adı belirtilerek reddedilir. Modeli daha basit yüzlerle yeniden dışa aktarın ya da yalnızca parça buna izin veriyorsa daha gevşek bir toleransı kabul edin.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Anlamı.** STEP modeli, faset bütçesi içinde kalmak için olağan üst sınırdan daha kaba üçgenlendi ve model sayfası bunu belirtir.

**Çözüm.** Daha sıkı kontrollere ihtiyacınız varsa model sayfasında **STEP facet budget** değerini yükseltin ve yeniden içe aktarın. Bir yüzün inceltme değerlendirme sınırına ulaştığı veya eğri bir yüzün ölçülemediği durumlarda daha büyük bir bütçe işe yaramaz: modeli yeniden dışa aktarın veya bir STL içe aktarın.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Anlamı.** Operasyonun güvenlik kontrolleri, içe aktarılandan daha ince bir model gerektirir; bu nedenle post, değerlendirilmeden geçirilmek yerine engellenir. İlgili bir biçim `imported too coarsely to verify; re-import with a larger STEP facet budget` ile biter. Diğer iki biçim nedenlerini belirtir: `imported too coarsely to verify because a face hit the refinement evaluation cap` ve `imported too coarsely to verify because a curved face could not be measured`. Neden; düzenlemeler, geri alma ve proje dosyası boyunca modelle birlikte saklanır.

**Çözüm.** Mesajın söylediğini yapın. Genel biçim için modeli daha büyük bir **STEP facet budget** ile yeniden içe aktarın, ardından yeniden oluşturun. Değerlendirme sınırı veya ölçülememiş bir eğri yüz için daha büyük bir bütçe işe yaramaz: modeli CAD programınızdan yeniden dışa aktarın veya bir STL içe aktarın, ardından yeniden oluşturun.

## Tornalama

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Anlamı.** Bir tornalama operasyonuna, tornalama kesici ucu olmayan bir alet verildi. Aynı ifade Profile Rough, Profile Finish, Chamfering, Taper Turning ve Multi-Pass Turning için de başlar.

**Çözüm.** Operasyonun Geometry sekmesinde bir tornalama kesici ucu seçin.

### `the part's axis of revolution is not the lathe spindle: ...`

**Anlamı.** Parça eğik duruyor veya mil merkez çizgisinden kaçık oturuyor; bu yüzden post edildiği gibi tornalanırsa koni veya eksantrik oluşturan bir kesim yapılır. Mesaj, eğikliği ve kaçıklığı verir.

**Çözüm.** Mesajda belirtildiği gibi parçanın eksenini dünya Z ekseniyle hizalayın ve iş parçası sıfır noktasını mil üzerine taşıyın, ardından yeniden oluşturun.

### `a Plasma Profile operation cannot be posted through a lathe post` (Probe için de)

**Anlamı.** Torna post işlemcisi iş parçasını aletin devrinde döndürür; tornalanmayan bir operasyon yanlış yazılırdı. `a <kind> operation would be posted on the work spindle` ile başlayan mesaj, bir frezeleme operasyonu için aynı reddir.

**Çözüm.** Operasyonu kendi makinesinin post işlemcisiyle post edin, makinede bu özellik varsa kesimi C ekseni tahrikli alet işlemi olarak yapın veya operasyonu bastırın.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Anlamı.** Operasyonun aleti bir torç değil.

**Çözüm.** Bir torç aleti seçin; çapı kerf genişliğidir.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Anlamı.** Plazma operasyonunun takım yolu yok, bu yüzden kesim sırası ve kerf kontrollerinin değerlendireceği bir şey yoktu.

**Çözüm.** Operasyonu seçin, **Generate** düğmesine tıklayın, ardından yeniden post edin.

### `the 3D stock sim does not run for plasma`

**Anlamı.** Bu bir hata değildir: rapor, torcun 3D ham parça simülasyonuyla değil, plazma kurallarıyla (kesim sırası, kerf kesişmesi ve benzeri) değerlendirildiğini belirtir.

**Çözüm.** Gerekmez; plazma kuralları programı reddederse post işlemci sorunu adıyla belirtir.

## Sorun bildirme veya özellik isteme

Durum şeridinde, **Debug info** yanındaki **Report an issue** öğesini açın. Kısa bir başlık girin, ardından **Report a bug** veya **Request a feature** seçeneğini belirleyin. CamCraft, tarayıcınızda önceden doldurulmuş bir GitHub issue sayfası açar. Başlık, tanılama bilgileri ve hata veya iyileştirme etiketi doldurulmuş olarak gelir. Ne olduğunu ve sorunu yeniden üreten adımları ekleyin, ardından issue kaydını GitHub'da gönderin. Tarayıcının açılması kaydı sizin yerinize göndermez.

Aynı düğme, uygulama penceresinin tamamının ekran görüntüsünü ister ve görüntüyü panoya kopyalar. Görüntüyü GitHub issue açıklamasına yapıştırın. Durum satırı kopyalamayı onaylar veya ekran görüntüsü gelmediğini bildirir. Aynı kaydı yinelememek için önce açık issue kayıtlarını kontrol edin. CamCraft pencere görüntüsünü geri okuyamazsa durum satırı bunu belirtir ve kopyalama aşamasında takılı kalmaz. Metin raporunun tamamı korunur.

## AI Chat bağlantı ayarları

**AI Chat** panelini **View > Panels** menüsünden açın. Bir **Provider** ve bir **Model** seçin. Masaüstü sürümleri Anthropic, OpenAI (ChatGPT modelleri), Gemini ve Ollama'yı destekler. Paneldeki tüm yerel ön ayarlar Ollama kullanır. Panelde uç nokta alanı yoktur. Diğer çalışma ortamları ve harici ajanlar için [AI kılavuzuna](../../automate/ai/) bakın. Bulut anahtarları önce `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` veya `GEMINI_API_KEY` değişkeninden, sonra işletim sisteminin anahtar zincirinden alınır. Bir anahtarı işletim sisteminin anahtar zincirine kaydetmek için paneldeki **Set API key...** seçeneğini kullanın; anahtarlar projeye veya tercihlere kaydedilmez.

**Offline only** (**Settings > AI** içinde) çalıştırmalar arasında hatırlanır ve yalnızca bu bilgisayardaki local loopback uç noktalarına izin verir. Bir bulut sağlayıcısı kullanmak için bu seçeneği kapatın. Yerel olmayan düz HTTP uç noktası reddedilir. Bu, bağlantıya ilişkin kısa bir yönlendirmedir; kurulum adımlarının tamamı için [AI kılavuzuna](../../automate/ai/) bakın.

## Henüz kapsanmayanlar

Tel ve dalma erozyon (EDM) retleri henüz bu sayfada yer almıyor. Burada bulunmayan bir mesajla karşılaşırsanız mesajın metni ve mümkünse proje dosyasıyla birlikte [bildirin](https://github.com/NeoTech/Camcraft/issues).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

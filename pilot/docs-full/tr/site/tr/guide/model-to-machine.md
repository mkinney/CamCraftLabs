+++
title = "Modelden Makineye"
description = "Bir parça 3D modelden hareket eden bir makineye nasıl ulaşır: CAD, CAM, post, kumanda ve makine; ayrıca makine dosyasının (.mch) ve post işlemcinin (.cps) bu süreçteki yeri."
weight = 0
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, yeni kullanıcıların ilk sorduğu soruları yanıtlar. Post işlemci nedir? Makine dosyasından farkı nedir? Kumandama hangi post işlemci uygundur? CAD programımdan hangi dosyayı getirmeliyim? 3D baskı bunun neresinde yer alır? Her bölüm, ayrıntıların bulunduğu sayfaya bağlantı verir.

<a id="the-five-steps"></a>

## Beş adım

Bir parça beş adımdan geçer. Her adım bir sonrakine tek bir şey aktarır.

| Adım | Ne yapar | Örnekler | Aktardığı |
|---|---|---|---|
| 1. **CAD** | Şekli çizer. Aletler veya makineler hakkında hiçbir şey bilmez. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Ham parçayı, iş parçası bağlamayı, aletleri ve operasyonları ayarlar. Takım yolunu oluşturur, ardından fazla kesme ve çarpışma açısından kontrol eder. | CamCraft | CL verisi (projenin içinde), `.cc` olarak kaydedilir |
| 3. **Post** | Nötr takım yolunu tek bir kumandanın G-code lehçesine dönüştürür: kelimeler, sayı biçimi, program başlığı, alet değiştirme, soğutma sıvısı. | CamCraft ile birlikte gelen `.cps` post işlemcileri | G-code (`.nc` ve diğer uzantılar) |
| 4. **Kumanda** | G-code'u satır satır okur ve motorları sürer. Her marka kendi lehçesini konuşur ve bilmediğini reddeder. | PathPilot, Mach3 ve Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Operatörün ofset değerleriyle birlikte çalışan program |
| 5. **Machine** | Eksenler, mil veya tel, alet değiştirici, döner tabla. Neyin mümkün olduğunu makinenin boyutu ve sınırları belirler. | Tormach, Sienci AltMill, Haas | Talaş (veya kıvılcım) |

CamCraft 2 ve 3 numaralı adımları kapsar. 1 numaralı adımı bir CAD programı kapsar. 4 ve 5 numaralı adımlar atölyeye aittir: kumanda makineyle birlikte gelir.

Post işlemci bir çevirmendir, fazlası değil. Takım yolu yanlışsa, post işlemci yanlış kodu aynen yazar. CamCraft bu nedenle programı post etmeden önce kontrol eder. Bkz. [Post işlemleri](@/guide/check-and-post/posting.md) ve [Post ve makine farklılıkları](@/guide/fundamentals/post-and-machine.md).

## Diyalog programlama: makine başındaki kısayol

**Diyalog programlama** 1 ile 3 arasındaki adımları atlar. Operatör, kumandada basit bir iş (bir bloğa satıh frezeleme, dikdörtgen bir cep boşaltma, bir cıvata dairesi delme, vida dişi kesimi) için bir form doldurur ve G-code'u kumanda kendisi yazar. CAD modeli, CAM ve post işlemci yoktur.

- **Uygun olduğu işler:** hızlı tek seferlik işler ve basit şekiller. Makine başında hızlıdır ve bilgisayar gerekmez.
- **Şunlar için bunun yerine CAD ve CAM kullanın:** gerçek 3D şekiller, çok sayıda operasyon, tekrarlanan parçalar ve kesime başlamadan önce simüle edip fazla kesme açısından kontrol etmek istediğiniz her şey.

Diyalog programlamalı kumandalara örnekler: PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS ve Sodick tel erozyon kumandasının diyalog programlama tarafı. Birçok atölye ikisini de kullanır: hızlı işler için diyalog programlama, geri kalanı için CAM. CamCraft diyalog programlamalı bir kumandanın yerini almaz.

## CNC makine türleri

Beş adım her makine türü için aynıdır. Değişen, makinenin malzemeyi nasıl kaldırdığı ve dolayısıyla hangi operasyonlara, makine dosyasına ve post işlemciye ihtiyacınız olduğudur. [Makine tipleri](@/guide/check-and-post/machines.md) sayfası her türün nelere izin verdiğini listeler.

| Tür | Malzeme kaldırma yöntemi | Örnek makineler | CamCraft'ta |
|---|---|---|---|
| Freze (3 eksenli) | dönen bir kesici, parça sabit | Tormach 770MX ve 1100MX, Haas VF-2, Makera Carvera, LinuxCNC frezeleri | Evet |
| Freze, 4. veya 5. eksenli | bir kesici ile döner tabla veya eğilebilir kafa | microARC 4 takılı Tormach | Evet: 3+1, 4 eksenli ve 5 eksenli (bkz. [Çok eksenli işleme](@/guide/multi-axis/_index.md)) |
| Router | büyük, düz bir tabla üzerinde hızlı bir mil | Sienci AltMill, Tormach 24R | Evet |
| Torna | sabit bir alet, parça döner | Tormach 8L, 15L, 15LX | Evet: tornalama (bkz. [Tornalama](@/guide/operations/operations-turning.md)) |
| Plazma | sac metali kesen bir elektrik arkı | Tormach 1300PL | Evet (bkz. [Plazma](@/guide/operations/operations-plasma.md)) |
| Su jeti | yüksek basınçlı su ve aşındırıcı jeti | Sizin yazdığınız su jeti makine dosyaları | Waterjet Profile operasyonu ve `waterjet-iso.cps` post işlemcisi. Hiçbir su jeti makine dosyası birlikte gelmez. Bkz. [Su jeti](@/guide/operations/operations-waterjet.md). |
| Tel erozyon (EDM) | ince bir telden çıkan kıvılcımlar, parça suyun içinde | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Evet: Wire Contour. Tel erozyon post işlemcileri [Post işlemleri](@/guide/check-and-post/posting.md#post-processors) altında listelenmiştir. Bkz. [EDM](@/guide/operations/operations-edm.md). |
| Dalma erozyon (EDM) | şekillendirilmiş bir elektrottan çıkan kıvılcımlar | ISO tarzı kelimeler kullanan herhangi bir dalma erozyon tezgahı | Genel bir `sinker-edm.mch` şablonu ve `sinker-iso.cps` post işlemcisi. EDM kodlarını siz doldurursunuz. |

## 3D baskı farklı bir yoldur

Bir parçayı kesmek yerine **basmak** için zincir şöyledir: **CAD, ardından STL (veya 3MF), ardından bir dilimleyici, ardından yazıcı**. Dilimleyici modeli katmanlara keser ve yazıcının G-code'unu yazar. Bu, **CamCraft'ın kapsamı dışındadır**. CamCraft baskı için katmanlar değil, kesim için takım yolları oluşturur.

- **Açık kaynaklı dilimleyiciler:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Ticari dilimleyiciler:** Simplify3D. Reçine yazıcılar için: Lychee Slicer ve Chitubox.

Çoğu yazıcı üreticisi sizi bunlardan birine yönlendirir. Yazıcınız için profili olanı kullanın.

<a id="design-files-native-and-neutral"></a>

## Tasarım dosyaları: yerel ve nötr

Her CAD programı kendi **yerel** dosyasını kaydeder. Bu dosya tüm özellik geçmişini (hâlâ düzenleyebileceğiniz eskizler, ekstrüzyonlar ve yuvarlatmalar) içerir. STEP gibi **nötr** bir dosya ise yalnızca son şekli içerir, bu yüzden her program onu okuyabilir.

| Dosya | Kaynak | Tür | CamCraft'ta açılır mı? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Yerel | Evet, doğrudan |
| `.step`, `.stp` | Herhangi bir CAD programı (dışa aktarma) | Nötr, yalnızca şekil | Evet, doğrudan |
| `.f3d` | Fusion | Yerel | Hayır. CamCraft dosyayı reddeder ve adını belirtir. STEP olarak dışa aktarın veya Dutchman ile dönüştürün. |
| `.sldprt`, `.sldasm` | SolidWorks | Yerel | Hayır. STEP olarak dışa aktarın veya Dutchman ile dönüştürün. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Yerel | Hayır. STEP olarak dışa aktarın veya Dutchman ile dönüştürün. |
| `.stl`, `.obj` | 3D baskı, taramalar | Yalnızca üçgenler | Evet, ancak gerçek eğriler veya yüzler yoktur. Bkz. [İlk çalıştırma](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D çizimler | 2D profiller | Evet, ham parça üzerinde bir profil olarak. Bkz. [DXF profili yerleştirme](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logolar, tabelalar | 2D vektör çizimi | Evet, MCP ve betik `import_svg` komutları üzerinden, ham parça üzerinde bir profil olarak. Masaüstü penceresinde henüz SVG menü öğesi yoktur. |

Başkasının CAD programından gelmek için iki yol vardır:

- **STEP olarak dışa aktarın.** Yalnızca şekli korur ve her yerde çalışır.
- **Dutchman ile dönüştürün.** Düzenlenebilir geçmişi SolidCraft'ta korur.

**Dutchman**, yerel CAD dosyalarını SolidCraft tasarımlarına dönüştüren ayrı bir araçtır. Birkaç CAD programının yerel dosyalarını okur ve bir SolidCraft tasarımı (`.sc`) yazar. Karşılığı bulunan yerlerde düzenlenebilir özellikleri korur, bulunmayan yerlerde ise son şekli korur. Ardından SolidCraft tasarımı düzenler, CamCraft da parçayı işler. Dutchman geliştirmenin erken aşamasındadır: nelerin aktarıldığını görmek için sonucunu kontrol edin. CamCraft'ın bir parçası değildir.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Hangi adımları kim karşılar

| Paket | CAD | CAM | Post | Kumanda | Tezgah | Not |
|---|---|---|---|---|---|---|
| SolidCraft ve CamCraft | Evet | Evet | Evet | | | İki uygulama. CamCraft `.sc` ve STEP dosyalarını doğrudan açar ve kendi postlarıyla birlikte gelir. |
| Fusion | Evet | Evet | Evet | | | Tasarım, CAM ve postlar için tek uygulama. |
| SolidWorks ve bir CAM eklentisi | Evet | Evet | Evet | | | CAD SolidWorks'ten. CAM ve postlar eklentiden. |
| Tormach ve PathPilot | | | | Evet | Evet | Kumandayı tezgah üreticisi tezgahla birlikte verir. PathPilot, LinuxCNC tabanlıdır. |
| Mach3 veya Mach4 | | | | Evet | | Birçok hobi tezgahı ve sonradan CNC'ye dönüştürülmüş tezgah için bir PC kumanda programı. Bir hareket kontrol kartı gerektirir. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Tezgah dosyası ve post: her biri neyi yanıtlar

Her iki dosya da tezgah tarafını tanımlar, ancak farklı okuyucular için. **Tezgah dosyası** CamCraft içindir. **Post** ise kumanda içindir.

**Tezgah dosyası (`.mch`): "Bu tezgah fiziksel olarak ne yapabilir?"**

- Eksen hareket mesafeleri ve sınırları (X, Y, Z, döner A ve B, tel U ve V).
- Kinematik: bir döner eksenin nerede bulunduğu ve hangi yöne döndüğü.
- Devir sayısı aralığı ve mil gücü ile ilerleme sınırları.
- Alet değiştirici kapasitesi.
- Tel erozyon için: EDM kodları ve tel verileri.
- Dosyada belirtilmişse, CamCraft'ın bu tezgah için hangi postu önerdiği.

CamCraft bunu planlama ve kontrol için kullanır. Tezgahın ulaşamayacağı bir yolu reddeder. **Show work envelope**, tezgahın eksen hareket mesafesini görünümde bir ana hat olarak çizer. Bir örnek: `assets/machines/tormach-770mx-microarc4.mch`. Bkz. [Tezgah tipleri](@/guide/check-and-post/machines.md).

**Post (`.cps`): "Bu kumanda programın nasıl yazılmasını istiyor?"**

- G, M ve T sözcükleri ve kumandanın bunlardan hangilerini kabul ettiği.
- Sayı biçimi (ondalık nokta, basamak sayısı, inç veya mm).
- Program başlığı, alet değiştirme, soğutma sıvısı ve program sonu.
- Yaylar (I/J veya R), hazır döngüler ve iş parçası sıfır noktaları.
- DIN/ISO'ya karşı Heidenhain Klartext gibi lehçe ayrıntıları.

Bir örnek: `assets/posts/tormach.cps`. Bkz. [Post işleme](@/guide/check-and-post/posting.md#post-processors).

Tek bir post birçok tezgaha hizmet edebilir. Örneğin birkaç tezgah dosyası Tormach PathPilot postunu paylaşır. Bir tezgah, kumandasının konuştuğu dildeki postu gerektirir. Yalnızca bir tezgah dosyasının olması, ona uygun bir postun var olduğu anlamına gelmez.

## Aletler: postun ihtiyaç duyduğu üçüncü şey

Parça ve tezgahın yanı sıra CAM'in **kesicilerinize** de ihtiyacı vardır: çap, ağız sayısı, köşe radyüsü, uzunluk ve takım tutucu. Kumandanın kendi **alet tablosu** vardır: yuva numaraları ile ölçtüğü uzunluklar ve çaplar. İkisini birbirine alet **numarası** bağlar. Post `T5 M6` yazar ve kumanda 5 numaralı aleti arar.

| CamCraft'ta | İçe ve dışa aktarma |
|---|---|
| Yaygın aletlerden seçim yapabileceğiniz yerleşik bir **katalog** | `.camtools`: CamCraft'ın takım tutucuları da içeren kendi kütüphanesi |
| Kendi **kütüphaneniz**: aletleri kaydedin ve farklı projelerde yeniden kullanın | `.csv`: Tormach PathPilot alet tablosu |
| **Takım tutucular**: tutucu kütüphanesinden seçin veya bir tutucu profili çizin | `.TCM`: Hurco WinMax alet kütüphanesi |
| Tezgahınızın yuvalarıyla eşleşecek şekilde belirlediğiniz **alet numaraları** | |

Bir kumanda tablosunu içe aktardığınızda alet numaraları da birlikte gelir, böylece post ile üretilen programlar doğru aletleri çağırır. Adımlar, içe aktarma modları ve sınırlamalar için bkz. [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md).

## CamCraft'a neler girer, neler çıkar

| | İçe aktarılanlar | Dışa aktarılanlar |
|---|---|---|
| **Parça modeli** | STEP, `.sc`, STL, OBJ | Projede kalır |
| **Profiller** | DXF, SVG | Projede kalır |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, alet gövdesi modelleri | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` tezgah dosyaları | Projede düzenlenir ve kaydedilir |
| **Fixtures** | Mengene ve bağlama aparatı modelleri. Bkz. [İş parçası bağlama](@/guide/set-up/workholding.md). | |
| **Program** | | Seçilen post üzerinden G kodu ve ayar föyleri |
| **Proje** | `.cc` (eski dosyalar: `.camproj`) | `.cc` (yukarıdakilerin tümü tek dosyada; `.camproj` dosyası da hâlâ açılır) |

## Tezgah ve post eşleşmeleri

Bu tezgah dosyaları ve postlar CamCraft ile birlikte gelir. Tezgah dosyası bir başlangıç noktasıdır: eksen hareket mesafesini, aletlerini ve güvenlik mesafesini kendi tezgahınızla karşılaştırarak kontrol edin. Tam liste [Post işleme](@/guide/check-and-post/posting.md#post-processors) sayfasındadır.

| Tezgah | Kumanda | Tezgah dosyası | Post | Durum |
|---|---|---|---|---|
| microARC 4 donanımlı Tormach 770MX | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Birlikte gelir |
| Tormach 1300PL plazma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Birlikte gelir |
| Sienci AltMill 2x4, 4x4 ve 4x8 | grblHAL | `sienci-altmill-4x4.mch` ve diğer iki boyut | `grblhal.cps` | Birlikte gelir |
| Haas frezeleri | Haas | `haas-vf2.mch` ve diğerleri | `haas.cps` | Birlikte gelir |
| Heidenhain kumandalı freze | Heidenhain TNC (DIN/ISO) | Özel dosya yok | `heidenhain.cps` | Birlikte gelir |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Birlikte gelir |
| LinuxCNC freze | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Birlikte gelir |
| Mach3 freze | Mach3 | Mach3 dönemi şablonları: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Birlikte gelir. Postu elle seçin ve kurulu kumandayı kontrol edin. |
| Mach4 freze | Mach4 | Özel dosya yok | `mach4.cps` | Birlikte gelir |
| Sodick ALC400G tel erozyon | **Doğrulanmadı.** Post, Mark 21 / EX21 için yazılmıştır. | `sodick-alc400g.mch` | `sodick-wire.cps` | Birlikte gelir. Postu elle seçin. ALC400G kumandasının Mark 21 postuyla uyumlu olduğu doğrulanmamıştır. |
| Sodick LN2W tel erozyon (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Birlikte gelir. Yalnızca milimetre. Kesime başlamadan önce örnek teknoloji değerlerini (kesim koşulları, kılavuz yükseklikleri) kendi kumandanızın değerleriyle değiştirin. |
| Brother HS-70A tel erozyon | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Taslak halindedir, bir kumanda üzerinde doğrulanmamıştır. Eksen hareket mesafelerini girin ve örnek kesim koşullarını değiştirin. İlk kesimden önce `docs/user-guide/brother-hs70a-first-test.md` dosyasını okuyun. |

## Hangi postu seçmeliyim?

1. **Kumandanızı belirleyin.** Marka ve model için kumandanın açılış ekranına veya tip etiketine bakın: örneğin Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL veya Sodick LN2W. Tezgahın markası yeterli değildir: aynı router modeli farklı kumandalarla satılabilir.
2. **Birebir eşleşeni kullanın.** CamCraft'ta o kumanda için bir post varsa onu kullanın. Eşleşen bir tezgah dosyası varsa onu kullanın.
3. **Yoksa en yakın lehçeyi seçin.** Fanuc tarzı frezelerin çoğu Fanuc postunun çıktısını okur. LinuxCNC ve PathPilot yakın akrabadır. Siemens ve Heidenhain'ın kendi postları vardır.
4. **Önce boş kesim.** Bir postu ilk kez denediğinizde boş kesim yapın (mil kapalı, Z yukarıda). Kumandanın reddettiği veya uyarı verdiği her satırı not edin.
5. **Hâlâ uyan yok mu?** [CamCraft Discord](https://discord.gg/bBWjkAgX5) sunucusunda sorun veya bir issue açın. Kumandanın modelini ve verdiği mesajları bildirin. Kumandanın ne istediğini anlatın. Başka CAM yazılımlarıyla üretilmiş programlar göndermeyin.

<a id="at-the-machine"></a>

## Tezgah başında

Program yazıldı. Metal kesimine başlamadan önce kumandada üç şey yapılır.

1. **Programı yükleyin.** USB bellek, ağ paylaşımı veya DNC kullanın. Bazı tezgahlar SD kart alır. PathPilot, Mach4 ve LinuxCNC dosyayı doğrudan açar. Endüstriyel kumandalar bir program numarası veya belirli bir dosya adı gerektirebilir.
2. **İş parçası sıfır noktasını ve alet uzunluklarını ayarlayın.**
   - **İş parçası sıfır noktası** (`G54` ve diğerleri) parça sıfırının nerede olduğunu belirtir. Onu bir kenar bulucu veya tarama sistemi ile bulun.
   - **Alet uzunlukları** dokundurma yöntemiyle veya bir alet ölçme cihazıyla ölçülür ve kumandanın alet tablosunda her bir alet numarasının altına kaydedilir.
   - CamCraft ayar föyü, programın hangi sıfır noktasını ve hangi aletleri beklediğini belirtir. Bkz. [Ayar föyleri](@/guide/set-up/setups.md#setup-sheets).
3. **Programı doğrulayın.** Parçanın yukarısında, parçaya değmeyecek yükseklikte bir **boş kesim** yapın (kuru çalıştırma). Ardından ilk hareketlerde **ilerleme override** değerini düşürerek **tek tümce** modunda çalıştırın ve elinizi ilerleme durdurma (feed hold) tuşunun yakınında tutun. Programı serbest çalışmaya bırakmadan önce ilk dalmayı ve her alet değiştirmeyi kontrol edin. Bkz. [Programı doğrulama](@/guide/fundamentals/proving-out.md).

## CamCraft'ın tezgahınızı desteklemesine nasıl yardımcı olabilirsiniz

Yeni tezgahların ve postların çoğu, kumandalarının ne yaptığını bize anlatan tezgah sahipleri sayesinde ortaya çıkar. Gerçek tezgah üzerinde yapılan kontroller elde edebileceğimiz en iyi kanıttır.

**Lütfen paylaşın:**

- **Tezgahınız ve kumandanız:** açılış ekranından veya tip etiketinden marka, model, kumanda modeli ve yazılım sürümü.
- **Üretici el kitapları:** tezgah veya kumanda üreticisinin programlama ya da kullanım el kitapları ile G, M ve T kod listeleri, PDF veya bağlantı olarak.
- Kendi sözlerinizle, **kumandanızın neleri kabul ettiği**. Örneğin: "G21'de alarm veriyor", "diş açmadan önce Z0 istiyor", "yaylar I/J değil, R gerektiriyor".
- **Alarm mesajlarının tam metni** ve her birine neden olan satır.
- Size gönderdiğimiz CamCraft programlarının **boş kesim ve kuru çalıştırma sonuçları**.
- **Tezgahınızın değerleri:** eksen hareket mesafeleri, mil devir aralığı, alet değiştirici kapasitesi, döner eksen düzeni, kılavuz yükseklikleri.

**Lütfen şunları paylaşmayın:**

- Başka CAM yazılımlarıyla üretilmiş programlar.
- Başka CAM ürünlerine ait post işlemci dosyaları.
- Başka CAM yazılımlarının ekran görüntüleri veya belgeleri.
- Gizlilik sözleşmesi (NDA) kapsamındaki herhangi bir şey veya başkasına iletme izniniz olmayan dosyalar.

CamCraft, temiz oda (clean-room) yöntemiyle geliştirilir. Tezgah üreticisinin belgelerinden ve tezgahınızın davranışından öğrenebilir. Başka bir CAM ürününün kodundan veya çıktısından asla öğrenmez.

Bunları [CamCraft Discord](https://discord.gg/bBWjkAgX5) sunucusuna gönderin veya [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues) üzerinde bir issue açın.

## Duyacağınız sözcükler

Bu terimler [sözlükte](@/guide/reference/glossary.md) de yer alır.

| Terim | Anlamı |
|---|---|
| **STEP** (`.step`, `.stp`) | Çoğu CAD ve CAM programının okuduğu nötr 3D model biçimi. |
| **Yerel dosya** (`.f3d`, `.sldprt`) | Bir CAD programının, düzenlenebilir özellik geçmişini içeren kendi dosyası. |
| **Dutchman** | Yerel CAD dosyalarını SolidCraft tasarımlarına dönüştüren bir araç. |
| **`.sc`** | Bir SolidCraft tasarım dosyası. CamCraft onu doğrudan açar. |
| **CL verisi** | Kesici konumu (cutter location): CAM'in herhangi bir post işleminden önce oluşturduğu nötr alet konumları listesi. |
| **G kodu** | Kumandanın çalıştırdığı, her satırında bir hareket veya komut bulunan metin programı. |
| **Lehçe** | Bir kumandaya özgü G kodu türü. İki kumanda aynı sözcük konusunda birbirinden farklı davranabilir. |
| **Work offset** (`G54` ve diğerleri) | Parça sıfırının tezgah tablasındaki yeri; operatör tarafından tezgahta ayarlanır. |
| **Alet için takım boyu telafisi ve yarıçap telafisi** (`H`, `D`) | Bir aletin ölçülen boyu ve yarıçapı; kumandada alet numarasının altında saklanır. |
| **Cep veya alet numarası** | Programın çağırdığı `T` numarası. Tezgahta o yere takılı aletle eşleşmelidir. |
| **Tek tümce** | Kumanda tek bir satırı çalıştırır, sonra bekler. Yeni bir programı adım adım ilerletmenin güvenli yoludur. |
| **Kuru çalıştırma veya boş kesim** | Alarmları ve yanlış hareketleri güvenli biçimde bulmak için programı kesme yapmadan çalıştırmak. |

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

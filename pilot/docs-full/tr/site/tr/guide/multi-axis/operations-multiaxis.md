+++
title = "Çok eksenli operasyonlar"
description = "Her çok eksenli tür için bir bölüm: ne işe yaradığı, temel ayarları ve varsayılanları, ne seçtiği, erişim ve çarpışma denetimleri ve en sık karşılaşabileceğiniz retler."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki **Multi-axis** grubunda bulunan türlerin başvuru sayfasıdır: 5 Eksenli Kontur, 5 Eksenli Paralel, 5 Eksenli Akış, Çok Eksenli Kontur, Swarf, Gelişmiş Swarf, Döner Kontur, Döner Paralel, Döner Ofset, Döner Akış, Döner Kılavuzlu, Çok Eksenli Kaba Talaş ve Çok Eksenli Çapak Alma. Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okumak](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm (inç belgesinde inç), ilerleme hızları mm/min (in/min), açılar derece cinsindendir. Aşağıdaki varsayılanlar, yeni oluşturulan bir operasyonun başlangıç değerleridir: ilerleme hızı 1200, dalma ilerleme hızı 300, aynı yönlü frezeleme açık, güvenlik mesafesi yüksekliği ham parçanın en üst noktasından 25 yukarıda, üst sınır modelin en üst seviyesinde, alt sınır modelin en alt seviyesinde, talaş derinliği 5, yanal adım 3 ve tolerans 0.05. Türü değiştirilen bir operasyon, önceden sahip olduğu sayıları korur; indeksli (3+2) bir operasyondan tür değiştirildiğinde operasyonun eğmesi kaldırılır.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

## Tüm çok eksenli türlerin ortak özellikleri

**Alet.** Aşağıdaki finiş paso ve kaba talaş türleri bilye frezesi kullanır. Rotary Parallel (döner paralel), Rotary Flow (döner akış) ve Rotary Guided (döner kılavuzlu) ayrıca düz parmak freze veya köşe radyüslü freze (bull-nose) kabul eder; ancak bunlardan birini kullanan bir program henüz post edilemez (bkz. [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) ve [Rotary Guided](#rotary-guided)). Multi-Axis Deburr (çok eksenli çapak alma) ise bunun yerine pah frezesi kullanır. Yanlış bir alet, adı belirtilerek reddedilir.

**Duruş: öncü açı, yan eğme ve maksimum eğme.** Her tür, Pasolar sekmesinde aynı üç açıyı taşır. Varsayılanlar 0 / 0 / 90 değerleridir; yalnızca Çok Eksenli Çapak Alma'da maksimum eğme 30 dereceden başlar:

| Ayar | Ne yapar |
|---|---|
| Alet öncü açısı | işaretli, ilerleme yönü boyunca: pozitif öncü açı, aleti yüzey normalinden (döner türlerde radyal yönden) ayırarak ilerleme yönünde öne yatırır. Negatif öncü açı aleti geriye yatırır ve alet kesimin arkasından sürüklenir: talaşlı imalatçıların gecikme (lag) dediği budur |
| Yan eğme açısı | ilerlemeye enine: pozitif değer, milden bakıldığında mil ucunu ilerleme yönünün sağına yatırır; negatif değer sola yatırır |
| Maksimum eğme | milin normalden açılabileceği koni; yüzey daha fazlasını gerektirdiğinde yatma koninin kenarında sınırlanır |

Proje dosyası ve MCP, yan eğme için kayıtlı `lag_deg` adını korur; böylece eski projeler ve betikler değerlerini korur. Çok Eksenli Çapak Alma farklıdır: öncü açısı ve **Tool lag angle** ayarının ikisi de hareket yönü boyunca yatar ve gidiş, öncü açı eksi gecikme kadar yatar ([Çok Eksenli Çapak Alma](#multi-axis-deburr)).

Alet yattığında bilyenin merkezi hareket etmez: duruş, kesimin nereye denk geleceğini değil, milin hangi yöne bakacağını belirler. Bilyeli alet kullanan türler, kesimlerini süpürülen bir küre olarak modele karşı türün toleransı içinde doğrular. Çok Eksenli Çapak Alma ise bunun yerine konisini, sapını ve takım tutucusunu denetler.

**Temel planın notları.** 5 Eksenli Kontur, 5 Eksenli Paralel, 5 Eksenli Akış, Swarf ve Çok Eksenli Kaba Talaş önce kesim noktalarını planlar, ardından aleti bu noktalarda konumlandırıp yönlendirir. Duruş verilmiş yol, bu planın notlarını başta ve sırasıyla korur; böylece reddedilen bir örnek nokta veya kesilmemiş dik bir yan yüzey gibi bir not durum satırında ve operasyonda görünür ve alete duruş verildiğinde kaybolmaz.

**Avoid shank collisions** (5 Eksenli Kontur, 5 Eksenli Paralel, 5 Eksenli Akış, Çok Eksenli Kontur ve Çok Eksenli Kaba Talaş; varsayılan olarak kapalı). Duruş verilmiş aletin sapının parçaya değeceği yerde mil, maksimum eğme konisi içindeki en yakın temassız açıya eğilir; konumlar hiçbir zaman değişmez. Konideki hiçbir açı teması önleyemezse üretim durur: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Anahtar kapalıyken, parçaya değen bir sap yine de post kapısındaki doğrulamada yakalanır.

**Duruş dönüşleri malzemeden uzakta, boşlukta yapılır.** Güvenlik mesafesi düzleminin altındaki hareketler arasında 30 dereceden büyük bir duruş değişikliği reddedilir ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut", yani reddedildi: otuz dereceyi aşan bir duruş dönüşü boşlukta yapılır, asla kesim sırasında yapılmaz); bunun yerine bağlantı hareketleri geri çekme, dönme ve dalma yapar.

**Makine duruşa erişebilmelidir.** Yatık bir hareket, eğilen döner eksenlere sahip bir makine gerektirir. Makine denetimi, takılı makinenin gerçekleştiremeyeceği her hareketi reddeder ve mesajda adıyla belirtir: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Tek döner ekseni X etrafında dönen bir makine (4. eksen tablası) bu tek eksen üzerinden değerlendirilir: "<machine>'s only rotary, A about X, cannot reach that pose". Yerleşik **Tilt-head 5-axis** makinesi bu duruşları gerçekleştirebilir; düz VMC gerçekleştiremez, bu nedenle çok eksenli işleri döner eksenlerini belirten bir makineyle post edin.

## 5 Eksenli Kontur

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Eğik alet eksenli su seviyesi (waterline) pasolarının görünümü.](../../../operation-paths.svg#Contour5D)

**Amaç:** dik cidarlarda, alet cidardan uzağa yatırılmış halde, su seviyesi (waterline) halkalarıyla finiş paso. Takım tutucu veya sap dikey duruşta derin bir cidara sürtecekse, 3D Finiş'in su seviyesi yerine bunu seçin.

**Seçimler:** yok; tüm modeli halkalarla dolaşır.

Yalnızca modelin dış tarafında ilerler. Z bandının, üstten açık bir iç cidara (boydan boya bir pencere, bir delik veya bir cep) rastladığı yerde o cidarı kesilmemiş bırakacağı için seviyeyi reddeder ve mesajda seviyeyi, Z değeri ve açıklığın X Y değerleriyle belirtir: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Bandı (Top Z ve Bottom Z) açıklığın dışına taşıyın veya iç cidarı 2D Kontur ya da 2D Cep ile işleyin. Aletin üstten giremeyeceği bir açıklık (yalnızca alttan açık bir cep) reddedilmez.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Üst Z / Alt Z | Üst, ilk halkanın düzlemi; Alt, son seviyenin düzlemidir |
| Yükseklikler | Güvenlik mesafesinin altında atlama (Geri çekme Z) | kapalı |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90 |
| Paso sayısı | Sap çarpışmalarını önle | kapalı |
| Paso sayısı | Tepecik yüksekliği | 0.05: seviyeler 2 x sqrt(alet yarıçapı x tepecik yüksekliği) kadar alçalır |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

## 5 Eksenli Paralel

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Eğik alet eksenli paralel yüzey pasolarının görünümü.](../../../operation-paths.svg#Parallel5D)

**Amaç:** açık, az ile orta eğimli alanlarda, yatık aletle tarama şeklinde finiş paso. Öncü açı, düze yakın zeminde bilyeyi ölü merkezinde kesmekten uzak tutacaksa, 3D Finiş'in paralel stratejisi yerine bunu seçin.

**Seçimler:** yok; tüm modeli kapsar.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Paso sayısı | Yanal adım | Otomatik: tepecik yasasına göre Tepecik yüksekliği ve aletten hesaplanır, eğimin kosinüsüyle çarpılır |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90 |
| Paso sayısı | Sap çarpışmalarını önle | kapalı |
| Paso sayısı | Tepecik yüksekliği | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

Belirtilen yanal adım, düz zemindeki aralıktır; eğimde arazinin kosinüsünü izler.

5 Eksenli Paralel bir başlangıç noktası ve bir çıkış noktası alır. Kesim, başlangıç noktasına en yakın tarama köşesinden başlar. Son paso, çıkış noktasına en yakın köşede biter. Yakınında hiçbir köşe bulunmayan bir seçim reddedilir ve ret mesajında adı belirtilir.

## 5 Eksenli Akış

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Yüzey yönünü izleyen eğri yüzey pasolarının görünümü.](../../../operation-paths.svg#Flow5D)

**Amaç:** 5 Eksenli Paralel'in çizgileri, ancak düz bir tarama yerine yüzeyin kendi en az eğrilen yönünü izler. Düz çizgilerin akışa çapraz düştüğü, yumuşak geçişli ve geniş kavisli alanlarda bunu seçin; düz alanlarda kesim düz pasolarla yapılır. Ayarlar ve varsayılanlar 5 Eksenli Paralel'inkilerdir; yön ayarlanmaz, modelden okunur.

## Çok Eksenli Kontur

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Seçilen uzamsal bir zinciri izleyen eğik bir aletin görünümü.](../../../operation-paths.svg#MultiAxisContour)

**Amaç:** bilyeyi, nerede bulunursa bulunsun seçilen model kenarları boyunca eğik bir aletle yürütmek: 3D bir kenar boyunca pah veya iz sürme. Kenar tek bir düzlemde değilse 2D Trace yerine bunu seçin.

**Seçimler:** Geometry sekmesinde bir veya daha fazla kenar zinciri. Yeni bir operasyon, zincirler seçilene kadar hiçbir kesim yapmaz: "multi-axis contour needs at least one picked edge chain of two distinct points" (çok eksenli kontur, iki farklı noktadan oluşan en az bir seçili kenar zinciri gerektirir).

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Üst Z / Alt Z | işleme penceresi; bunun dışındaki bir zincir reddedilir, asla kırpılmaz |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90 |
| Paso sayısı | Sap çarpışmalarını önle | kapalı |
| Paso sayısı | Tolerans | 0.05 (yalnızca doğrulama bütçesidir; hiçbir şey oluşturmaz) |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

**Sık görülen retler:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (Çok Eksenli Kontur bir bilye frezesi alet gerektirir); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (seçilen zincir pencerenin dışında: Parça Z'nin üst/alt sınırını genişletin veya yeniden seçin); "multi-axis contour found no model to ride" (çok eksenli kontur, üzerinde ilerleyecek model bulamadı).

## Swarf

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Eğik bir aletle regle bir yan yüzey boyunca pasoların görünümü.](../../../operation-paths.svg#Swarf)

**Amaç:** regle yan yüzeylerin (koniklik verilmiş bir cidar gibi tek yönde düz olan yüzeylerin) regle doğrusu boyunca pasolarla perdahlanması. Regle cidarlarda bunu seçin; iki yönde eğri alanlar 5 Eksenli Paralel işidir.

**Seçimler:** yok; regle doğrusu modelden okunur.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Üst Z / Alt Z | Top ilk çizginin düzlemidir, Bottom son çizginin düzlemidir |
| Paso sayısı | Yanal adım | Auto: tepecik yasasına göre, regle doğrularına enine yönde |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90 |
| Paso sayısı | Tepecik yüksekliği | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

![Silindirik bir kanat boyunca kırmızı çarpışma yolları bulunan, güvenli olmayan beş eksenli CamCraft swarf örneği](../../../images/guide/op-multiaxis-swarf.png)

**Güvenli olmayan örnek — post etmeyin veya işlemeyin.** `examples/guide-multiaxis.camproj` içindeki `Swarf1` operasyonunda **1197 sap çarpması uyarısı** (sap veya takım tutucu malzemeyle kesişiyor), **19 süpürme çarpması uyarısı** (alet montajı bir duruş değişimi sırasında malzemeyle kesişiyor), **9 ham parçada hızlı hareket uyarısı** (hızlı hareketler kalan malzemeye giriyor) ve **6 parçada hızlı hareket uyarısı** (alet bir hızlı hareket sırasında parçaya değiyor) vardır. Kırmızı yollar bu güvensiz durumu gösterir; bu, doğrulanmış bir swarf reçetesi değildir. Post projeyi reddeder ve bu çarpışmaların adını verir. Bu ret doğrudur. Bu kurulumu kullanmadan önce, engel oluşturan ham parça malzemesini kaba işlemeyle kaldırın ve parçaya değmeyecek kadar erişimi olan bir alet montajı seçin. Montajın yan yüzeye değmeden geçemediği yerlerde öne eğme veya yana eğme açısını düzeltin ya da pasoları bölüp yeniden yönlendirin. Güvenlik mesafesi ve geri çekme yüksekliklerini, hızlı hareketler ve duruş değişimleri kalan ham parçadan, parçadan ve bağlama aparatlarından uzakta gerçekleşecek şekilde ayarlayın. Post etmeden veya işlemeden önce takım yolunu yeniden oluşturun ve düzeltilen operasyonu hiçbir sap çarpması, ham parçada hızlı hareket, süpürme çarpması veya parçaya dalma (gouge) uyarısı olmadığını görecek şekilde doğrulayın. Ham parça simülasyonunun "not judged" (değerlendirilmedi) olarak bildirdiği duruşlu bir program, güvenlik açısından geçmiş sayılmaz; bkz. [Kontroller](@/guide/multi-axis/checks.md).

**Sık görülen retler:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf izleyecek regle doğrusu bulamadı; bu yüzey her yönde yaklaşık aynı eğriliktedir); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (regle doğrusu Z boyunca uzanıyor; bu yan yüzeyler beş eksenli kontur işidir); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (regle doğrusu bölge boyunca dönüyor; regle yüzleri bölün veya beş eksenli paralel ile perdahlayın); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (ağ, regle doğrusunun görülemeyeceği kadar kaba; ağı inceltin veya beş eksenli paralel ile perdahlayın).

Alet yatık duruştayken yapılan her çıkış yükselmesi, kesin bir süpürülen alet mesafesiyle kanıtlanır. Doğrudan yukarı yükselemeyen bir geri çekme hızlı hareketi, önce temas normali boyunca uzaklaşır.

## Gelişmiş Swarf

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Regle bir yan yüzey boyunca art arda kaba ve ince pasoların görünümü.](../../../operation-paths.svg#AdvancedSwarf)

**Amaç:** Swarf'ın kabadan inceye çalıştırılması. Her kaba paso Cusp height değerini dört kat gevşetir ve aralığı iki katına çıkarır; son paso, belirtilen Cusp height değerine göre kesim yapar. Tek bir paso bir seferde çok fazla malzeme alacaksa Swarf yerine bunu seçin.

Ayarlar Swarf ile aynıdır; ek olarak Passes sekmesinde **Pass count** bulunur: yeni bir operasyonda 2, aralık 1 ile 4 arasıdır (panel değeri bu aralıkla sınırlar). Retler Swarf ile aynıdır.

## Döner Kontur

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Uydurulan dönme ekseni çevresindeki halka pasoların görünümü.](../../../operation-paths.svg#RotaryContour)

**Amaç:** tornalanmış bir iş parçasının, ekseni çevresinde halkalar halinde perdahlanması; aletin duruşu radyal doğrultuya göre verilir. Eksen, operasyonun **Rotation axis** ayarını izler; yoksa takılı makineyi, o da yoksa modele uydurulan ekseni izler. Ekseni üzerinde dik duran bir parça için bunu seçin; yatık duran bir çubuk Döner Paralel işidir. Döner Kontur ve Döner Paralel araç çubuğu simgeleri bu farkı gösterir: dik bir Z parça ekseni ve yatay bir X parça ekseni.

**Seçimler:** yok.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Üst Z / Alt Z | uydurulan eksen boyunca istasyonlara eşlenir: Top işlemenin başladığı yer, Bottom bittiği yerdir |
| Yükseklikler | Güvenlik mesafesi yarıçapı | kapalı; açıkken hızlı hareketleri ve bağlantıları yarıçap belirler, Clearance Z (güvenlik mesafesi) için ise bir not görünür. Clearance Z değerini işin üzerinde tutun: bunun altındaki bir değer programı değiştirebilir. Top Z ve Bottom Z kalır: bunlar eksen boyunca istasyonlardır |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90, radyal doğrultuya göre |
| Paso sayısı | Tepecik yüksekliği | 0.05: istasyonlar tepecik yasasına göre aşağı iner |
| Giriş hareketi / Çıkış hareketi | Lead in/out (giriş/çıkış yolu) / Lead arc radius (giriş/çıkış yayı yarıçapı) | None: radyal dalmayla giriş ve radyal kaldırmayla çıkış (Tangential, başlangıç değeri olarak 2 mm yarıçap verir) |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

**Lead in / Lead out (giriş yolu / çıkış yolu).** **Lead in/out** **Tangential** olarak ayarlandığında, radyal bir dalmayla girilen her paso (Rotary Contour (döner kontur) operasyonunda her halka), yarıçapı **Lead arc radius** olan ve pasonun başlangıcında pasoya teğet olan bir yarım daire boyunca parçaya girer. Radyal bir kaldırmayla çıkılan her paso, aynalanmış yarım daire boyunca parçadan çıkar. Daire, paso ile radyal doğrultunun oluşturduğu düzlemde yer alır; bu nedenle dalma, parçadan iki yarıçap uzakta durur. Alet, giriş/çıkış yolu boyunca tek bir duruşu korur; bu nedenle döner eksen dönmez. Her giriş/çıkış yolu, pasolarla aynı küre güvenlik mesafesi denetimiyle parçaya karşı denetlenir ve geri çekme yarıçapının altında kalmalıdır. Rotary Parallel operasyonunda bir **Stock to leave** değeri varsa denetim küreyi, sapı ve takım tutucuyu bu değer kadar büyütülmüş olarak okur; böylece giriş/çıkış yolu da ek ölçüyü korur. Rotary Parallel operasyonunda **Do not touch** öğeleri varsa her giriş/çıkış yolu bunların güvenlik mesafesini de korumalıdır. Merkezden kesmeyen bir aletle, ham parçaya dalacak bir giriş/çıkış yolu yazılmaz. Bir denetimden geçemeyen giriş/çıkış yolu atlanır: o paso dalmasını veya kaldırmasını korur ve bir not, pasoyu ve nedeni belirtir. Notlar, yazılan giriş/çıkış yollarının sayısını da verir. Radyal olmayan bir bağlantı hareketi giriş/çıkış yolu almaz; örneğin radyal yükseklikleri olmayan, dik duran bir parçanın eksenel bağlantı hareketleri. 0'dan büyük bir sayı olmayan yarıçap, adı belirtilerek reddedilir. Rotary Parallel operasyonunda Tangential giriş/çıkış yolu, düz parmak freze veya köşe radyüslü freze (bull-nose) ile de ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none") ve bir **Stepdown** (talaş derinliği) ile birlikte de ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty") adı belirtilerek reddedilir: kaba talaş seviyeleri için giriş/çıkış yolunu kapatın veya talaş derinliğini boş bırakın. **None**, giriş/çıkış yolu olmayan, değişmemiş programdır.

**Resolved rotation axis.** **Passes** sekmesinde Döner Kontur, Döner Paralel, Döner Ofset, Döner Akış ve Döner Kılavuzlu, **Resolved rotation axis** alanını kaynağıyla (**Stated by operation**, **Stated by machine** veya **Fitted from model**), **Axis point (setup frame)** ve **Axis direction** ile birlikte gösterir. Satırlar geçerli taslağı okur ve takım yolu oluşturmayla aynı çözümleyiciyi kullanır. Çözümleyici bir eksen çizgisi veremediğinde satırlarda **Unavailable** yazar.

**Sık görülen retler:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (model normallerinin ortak bir dönme ekseni yok; tornalanmış bir iş parçası döner iştir, serbest formu beş eksenli türlerle perdahlayın); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (her eksen bu modele eşit derecede uyuyor; kubbeli alanlar beş eksenli kontur veya paralel işidir); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (işin ekseni tablada yatık duruyor; yatık bir çubuk boyunca pasolarla perdahlanır: Döner Paralel).

**Dönel şekilli olmayan bir parça.** Belirtilmiş bir döner eksen çizgisinde (operasyonun kendi ekseni veya makineninki) Döner Kontur; oval, loblu veya düzlenmiş yüzeyli bir parçayı halkalarla perdahlar. Her eksenel istasyonda bilye, radyal doğrultuda parçanın üzerine indirilerek parçanın çevresinde bir kez döner ve süpürülen bilye kontrolü her hareketi kanıtlar. Halka, radyal konumdaki bilyenin perdahlayamadığı yerde durur: bilyenin ekvatoruna denk gelen bir yüz, bilyeden daha ince bir alan veya belirtilen sapın ya da takım tutucunun parçaya 0.5 mm içinde yaklaşması. Bir not, her durma türünü eksenel istasyonları ve orada kalan ham parça malzemesiyle belirtir. Doğrulama eksik bir pasoyu bildirmez; bu nedenle o kalan malzemeyi başka bir operasyonla perdahlayın. Böyle bir parçada öne eğme, yana eğme, radyal bant, seçili yüzler ve Do not touch öğeleri reddedilir ve ret mesajında adları belirtilir. Her kapalı halka A eksenini aynı yönde bir tam tur döndürür; böylece A halka halka sarılmaya devam eder ve sonraki operasyon bunu geri çözer. Bunun çevrim süresine maliyeti vardır: dakikada 360 derecelik bir A hızında her halka en az bir dakika sürer. Programın notu tur sayısını belirtir.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Döner türlerin yükseklik silindirleri

Dönme ekseni çevresinde yarıçap olan bir yükseklik, 3D görünümde o eksen çevresinde yarı saydam bir silindir olarak görünür. Silindirde yüksekliğinin rengi (güvenlik mesafesi, geri çekme, üst, alt), her iki ucunda birer daire, boyu boyunca çizgiler, hafif bir dolgu ve bir ad etiketi bulunur. Ham parçanın biraz öncesinde başlar ve biraz sonrasında biter. Ham parça yoksa model boyunca uzanır.

- Döner Kontur, Döner Paralel ve Döner Ofset'te silindir **alet ucunun** gittiği yerde durur. Yarıçapı olmayan bir yükseklik bir Z değeridir ve düz bir düzlem olarak görünür. **Clearance radius** açıkken hızlı hareketler, sayfada onun üstünde yer alan Clearance Z (güvenlik mesafesi) değerini değil, bu yarıçapı kullanır.
- **Stock to leave** kullanılan Döner Paralel'de hızlı hareketler ve bağlantılar, silindirden ek ölçü kadar daha dışarıda durur. Örneğin 0.5 mm bırakıldığında, 16.2 mm'deki bir güvenlik mesafesi silindirinin hızlı hareketleri 16.7 mm'de olur.
- Döner Akış ve Döner Kılavuzlu'da silindir **bilye merkezinin** gittiği yerde durur. Ad etiketi ve yükseklik lejantı "(ball center)" (bilye merkezi) yazar.
- Döner Kontur ve Döner Paralel'de bağlantılar iki yarıçaptan küçük olanında atlar. Orada geri çekme (Retract) yüksekliğini güvenlik mesafesinin (Clearance) üzerine ayarlarsanız, geri çekme silindiri güvenlik mesafesi yarıçapında görünür.
- Siz bir değeri düzenlerken silindir o değeri izler. Yükseklik lejantı değeri bir "R" ile verir.
- Tıklama silindirin içinden geçip parçaya ulaşır. Silindir hiçbir takım yolunu değiştirmez.
- Görünümde silindir yoksa eksen veya yarıçap okunamıyordur. Örneğin "Stock OD" (ham parça dış çapı) için bir ham parça gerekir.

<a id="rotary-parallel"></a>

## Döner Paralel

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Art arda döner konumlarda bir çubuk boyunca pasoların görünümü.](../../../operation-paths.svg#RotaryParallel)

**Amaç:** tornalanmış bir çubuğun, uydurulan ekseni boyunca, çevresine aralıklarla yerleştirilen pasolarla perdahlanması. Tablada yatık duran bir çubuk için bunu seçin.

Ayarlar Rotary Contour ile aynıdır (Heights sekmesindeki **Clearance radius** notu dahil), ek olarak **Stepover** vardır (Auto: tepecik yasasına göre, dönüş çevresinde; belirtilen bir değer, dönüş çevresindeki aralıktır). Yükseklikleri, çubuğun ekseni etrafındaki yarıçaplar olarak okunur. 3D görünüm, ayarlanan bir yarıçapı içi görünen bir silindir olarak gösterir (bkz. [Yükseklik silindirleri](#height-cylinders-of-the-rotary-kinds)).

**Alet.** Bir bilye frezesi, düz uçlu bir parmak freze veya bull-nose bir alet. Son ikisi bilyenin pasolarını izler; her nokta, gerçek kesici parçaya oturana kadar dışarı kaydırılır.

> Düz uçlu parmak freze veya bull-nose alet içeren bir program **henüz post edilemez**. Kontrol, gerçek kesicinin parçaya fazladan dalmasını (gouge) bulur, ancak kesicinin bıraktığı ham parça malzemesini ölçmez; bu nedenle post reddedilir. Kesimini yapmak istediğiniz bir parça için bilye frezesi kullanın.

Bu iki aletle işlem, aşağıdakileri adını belirterek reddeder:

- yuvarlak olmayan bir parça;
- bir finiş payı;
- **Do not touch** öğeleri;
- bir öne veya geriye yatırma (lead/lag) açısı;
- seçilen yüzeyler;
- radyal bir üst veya alt yükseklik;
- modelin bir ucunu aşarak devam eden ham parça;
- rampalı girişe ihtiyaç duyacağı yerde, merkezinde kesim yapmayan bir alet.

Passes sekmesindeki **Stock to leave** (mm, varsayılan 0), Rotary Flow'daki gibi parça üzerinde radyal bir ek ölçü bırakır (oradaki [Finiş payı](#stock-to-leave-on-the-rotary-ball-kinds) bölümüne bakın).

<a id="stepdown-on-rotary-parallel"></a>

### Rotary Parallel'de talaş derinliği

Passes sekmesindeki **Stepdown (radial)** (mm, varsayılan olarak boş), Rotary Flow'daki gibi, çubuğu bitiren pasoların aynısıyla çubuğa seviyeler halinde kaba talaş işlemi yapar (seviyeler, atlanan boş kesim, bağlantı silindirleri ve **Max passes** için [Rotary Flow'da talaş derinliği](#stepdown-on-rotary-flow) bölümüne bakın). Farklı olanlar:

- Pasolar, işlemin **Stock to leave** değerinde bir kez planlanır. Her seviye, bu pasoları dönme ekseni etrafındaki kendi silindirinin dışında tutar; böylece her seviye, parçanın silindirin içinde kaldığı yerlerde yukarı kaldırılmış finiş paso taramasıdır.
- Boş kesim atlanırken ham parça konum konum değil, setup'ın ham parçasını çevreleyen silindir olarak okunur. Bu nedenle kademeli bir çubuğun üzerinde Rotary Flow'dakinden daha fazla boş kesim ilerlemeyle yapılır, asla daha az değil. Öne veya geriye yatırma (lead/lag) varsa, üstteki seviyenin zaten kestiği hareketler yeniden ilerlemeyle yapılır.
- Her seviye, kestiği her aralığa yarıçap boyunca girer. Bu yüzden talaş derinliği, merkezden kesim yapan bir bilye frezesi gerektirir: rampayla girmesi gereken bir alet, adı belirtilerek reddedilir.
- Seviye merdiveni üst sınırını setup'ın ham parçasından, alt sınırını parçadan okur. Heights sekmesinde belirtilen radyal bir **Top** veya **Bottom**, adı belirtilerek reddedilir; Z bandı (Part Z'nin Top ve Bottom değerleri) pasoları çubuk boyunca yine sınırlar. Seçilen yüzeyler, her seviyenin kesimini seçimlerin üzerinde tutar.
- **Do not touch** öğelerinden yalnızca tek pasolu işlemde uzak durulur. Herhangi bir öğe varken talaş derinliği, adı belirtilerek reddedilir: öğeleri temizleyin veya talaş derinliğini boş bırakın. Dönel bir şekil olmayan parça (sarma pasoları) da talaş derinliği kabul etmez.
- Her seviye, planlanan bilye ile parçaya karşı kontrol edilir. Yüzü yarıçapa enine bakan bir cidarın (bir kama kanalının yanı) yanında, geri çekilirken cidarın içine girmek zorunda kalacak bir seviye, adı belirtilerek reddedilir, asla kesilmez.
- Boş bırakılırsa öncekiyle aynı program elde edilir ve proje dosyası bu anahtarları yazmaz. MCP üzerinden `stepdown` ve `max_passes` değerlerini `add_operation` veya `edit_operation` komutunun `params` alanında ayarlayın. 0'dan büyük olmayan bir talaş derinliği, 1'den küçük bir Max passes veya talaş derinliği olmadan verilen bir Max passes, uyguladığınızda ya da dosyayı açtığınızda reddedilir.

**Sık karşılaşılan retler:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour"; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it"; "Rotary Parallel: a stepdown needs the setup's stock ..."; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..."; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..."; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..."; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..."; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" ("a bull-nose tool" ile de aynısı); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty".

**Geometry > Boundary** üzerindeki **Do not touch**, 3D Finish'teki gibi model yüzeylerini veya kenar zincirlerini korur (pasoların bunlarda nasıl durduğu için bkz. [Rotary Guided](#rotary-guided)).

## Rotary Offset

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Tornalanmış bir iş parçasını saran kaba talaş pasolarının görünümü.](../../../operation-paths.svg#RotaryOffset)

**Kullanım amacı:** tornalanmış bir çubuğa sarma yöntemiyle kaba talaş işlemi: her seviye dış yüzeyden radyal bir talaş verme miktarı soyar, pasolar çubuğun çevresine aralıklı yerleştirilir. Rotary Contour veya Rotary Parallel öncesinde kaba talaş için bunu seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Üst Z / Alt Z | uydurulan eksen boyunca istasyonlar; seviye merdiveni yalnızca bunların arasında kaba talaş yapar |
| Yükseklikler | Güvenlik mesafesi yarıçapı | kapalı; açıkken Clearance Z satırı gizlenir: Rotary Offset, Clearance Z'yi okumaz ve yarıçap kapatıldığında bu satırın değeri geri gelir. Top Z kalır: eksen boyunca bir istasyondur |
| Yükseklikler | Talaş derinliği (radyal) | 5 |
| Paso sayısı | Yanal adım | 3, çubuk çevresindeki açılmış yay uzunluğu cinsinden |
| Paso sayısı | Finiş payı | 0 |
| Paso sayısı | Strateji | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90 |
| Paso sayısı | Tolerans | 0.05 (doğrulama toleransı bütçesi) |
| Giriş hareketi / Çıkış hareketi | Giriş | Dalma, radyal doğrultuda aşağı (ayrıca Ramp, Helix, Arc) |
| Giriş hareketi / Çıkış hareketi | Seviye sonu | Düz kaldırma (ayrıca Arc) |

**Giriş ve seviye sonu.** **Entry** **Plunge** olarak ayarlandığında her seviye, radyal doğrultuda ham parçaya bir dalışla (dalma hareketi) başlar. **Ramp** ve **Helix**, her seviyeye kesim boyunca veya bir delik çevresinde dönerek iner. Rampa açısı ve helis açısı, açılmış düzlemde değil, her seviyenin yarıçapında alet ucundaki gerçek açılardır; bu yüzden girişin hiçbir bölümü ayarladığınız açıdan daha dik olmaz (daha dışta kalan bilye merkezinde eğim daha azdır). Hatvesiyle ayarlanan bir helis, tur başına bu inişi korur. Kendi açısı olmayan bir Ramp, seviyeden seviyeye rampa açısıyla zikzak yapar. **Entry** **Plunge** olarak ayarlandığında hiçbir şey dönüştürülmez: bir halka boyunca rampayla inen Keep down seviye bağlantısı, seviyeden seviyeye rampa açısını açılmış düzlemde ölçüldüğü gibi korur. **Level end** **Arc** olarak ayarlandığında her seviye, düz kaldırma yerine son kesimi boyunca yükselen bir çeyrek yayla biter. Yayın yarıçapı yay yarıçapıdır; yay yarıçapı ayarlanmamışsa alet çapıdır.

Her giriş ve her çıkış hareketi, seviyenin boşalttığı alana sığmalı, güvenlik mesafesi yarıçapının altında kalmalı ve alet duruşlarının uygulandığı programda parçaya değmemelidir. Biri sığmazsa o seviye dalma veya düz kaldırma hareketini korur. Durum satırı seviyeyi yarıçapıyla belirtir ve nedenini verir, örneğin "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Bir giriş veya çıkış hareketi, alet duruşlarının uygulandığı programda parçaya fazla yaklaşırsa (bilye veya duruşu boyunca, herhangi bir öne ya da yana eğmeyle yatan üstündeki alet: kendi çaplarıyla kesme ağızları, sapı ve takım tutucusu ya da varsa aletin çizilmiş boynu ve modellenmiş takım tutucu gövdesi), her seviye dalma ve düz kaldırma kullanır ve durum satırı nedenini belirtir. O program da aynı şekilde kontrol edilir; o da geçemezse işlem, her iki neden belirtilerek reddedilir. **Level end: Arc** yalnızca Rotary Offset'te kullanılabilir. MCP üzerinden bu, `links.approach.level_exit_arc` işlem parametresidir (yay için `true`). Proje dosyası bu anahtarı yalnızca yay açıkken yazar.

**Strategy** **Zigzag** olarak ayarlandığında her seviye, cidarlarını bir kapanış halkasıyla tamamlar. Bu, düzlüklerde ve satırlara dik diğer cidarlarda satır uçları arasındaki tepecikleri giderir. Tam turu saran bir halka, dikişin yinelenen kenarlarını atlar; böylece aynı dikiş çizgisini iki kez kesmez. Dikişi sarmayan bir sınırlama normal şekilde kapanır. Oluşturulan takım yolunu inceleyin; bu, aşağıdaki Adaptive dikiş retlerini değiştirmez.

Sarma, parçayı tek bir dikiş boyunca açar. Hiçbir dikiş açısının parçanın özelliklerine değmeden geçemediği durumlarda, örneğin dış yüzeyine bir cep sarılmış, STEP dosyasından gelen kademeli bir tamburda, sarma dikiş kesimini dış yüzeyin veya bir uç kapağının özelliksiz bir bandından, bu tür bantların en genişinin ortasından ve tüm özelliklerden uzakta, doğrudan karşıya geçirir. Parça yalnızca bir özellik tüm çevreyi dolaştığı ve böylece her açı ona rastladığı durumda reddedilir.

**Sık karşılaşılan retler:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (döner sarma kapalı bir katı ister, ancak ağ açıktır: bazı kenarlar yalnızca tek bir faseti sınırlar, yani dış yüzeyde bir delik vardır); "at every angle the seam could take (a feature all the way round), ..." (dikişin alabileceği her açıda, yani tüm çevreyi dolaşan bir özellik var); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (tornalanmamış bir özellik, örneğin bir düzlük, kama kanalı veya çapraz delik, döner sarmanın dikişini kesiyor); "the wrapped work has no radial extent to rough" (sarılan iş parçasında kaba işlenecek radyal bir genişlik yok); "the height window leaves no station of the work to rough" (yükseklik aralığı, iş parçasında kaba işlenecek hiçbir konum bırakmıyor).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Tornalanmış bir rotor üzerinde seçilmiş iki helisel kenar arasında yumuşak geçiş yapan akış pasolarının görünümü.](../../../operation-paths.svg#RotaryFlow)

**Kullanım amacı:** sürekli 4 eksenli döner eksende, tornalanmış bir parça üzerindeki helisel bir bandın, örneğin vidalı bir rotorun yan yüzeyinin veya spiral bir kanalın perdahlanması. Pasolar seçilen bir kılavuz kenardan diğerine yumuşak geçiş yapar, böylece her paso helisi takip eder. Halkalar (Rotary Contour) veya düz pasolar (Rotary Parallel) bandı uygunsuz bir açıyla kestiğinde bunu seçin.

**Seçimler:** Geometry sekmesinde bir veya daha fazla kenar zinciri: bandın kenarları. Top Z veya Bottom Z yoktur: bandı seçilen zincirler sınırlar. Seçilen zincirler tek bir sıralı küme olarak okunur:

- İki zincir, aralarındaki tek bir bandı işler.
- Üç veya daha fazla zincir, her bitişik çift için bir bant işler. Ortak bir sınırlama zincirinde kesim iki kez değil, bir kez yapılır.
- Tek bir helisel zincir tam turu işler: ikinci kenarı, aynı zincirin bir sonraki turudur.
- Eşine ters yönde ilerleyen bir zincir geriye doğru izlenir ve notlarda bu belirtilir. Seçimi ters çevirmeniz gerekmez.

Rotary Flow, yalnızca bitişik olanların değil, herhangi iki kılavuz zincirinin birbirine değdiği veya birbirini kestiği bir kılavuz kümesini reddeder. Ret mesajı iki kılavuzu ve kesişme noktasını belirtir.

**Rotation axis.** Eksen yalnızca modele uydurulmaz, belirtilir: operasyonun kendi ekseni, yoksa tezgahın iş parçası sıfır noktasından geçen döner ekseni. İkisi de yoksa eksen, Rotary Contour'da olduğu gibi modele uydurulur.

Belirtilmiş bir eksen, dönel bir şekil gerektirmez. Gönye kesimli bir silindir (bir ucu dik, diğer ucu açılı kesilmiş), vidalı bir rotor, oval veya loblu bir parça ve D biçiminde düzlüğü olan bir parça, ister operasyonun kendi ekseni ister tezgahın döner eksen doğrusu olsun, belirtilen doğruyu alır. Denetim, belirtilen doğrunun kendisini okur, asla yeniden uydurulmuş bir doğruyu okumaz. Parçaya güvenilir biçimde uydurulan eksen aynı doğru üzerindeyse belirtilen doğru kabul edilir. Güvenilir biçimde uydurulan eksen farklı bir doğru üzerindeyse operasyon, parçanın uydurulan kendi eksenini adıyla belirten ve parçayı hizalamanızı isteyen bir mesajla reddedilir; belirtilen doğru hiçbir zaman sessizce geçersiz kılınmaz. Güvenilir bir dönel şekli olmayan parça (serbest biçimli parça) belirtilen ilk doğruyu alır. Açılı uç düzlemi gibi birkaç uç özelliği olan dönel bir parçada, kabul kontrolü uyuşmayan azınlıktaki yüzleri hoş görür. Küre, loblu bir parçanın çukurlarına ulaşır ve süpürülen küre kontrolü, üretilen her hareketi yine her fasete karşı doğrular. Diğer döner operasyon türleri, dönel şekil olmayan bir parçayı yine reddeder.

**Keep the cut off the tool's tip (kesimi aletin ucundan uzak tutma).** Bilye frezesinin ucunda neredeyse hiç kesme hızı yoktur; bu nedenle uç, kesmek yerine sürtünür. Passes sekmesindeki bu satır, aynı işi yapan iki yöntemden biriyle kesimi aletin merkez çizgisinden uzaklaştırır. Açılır listesinden birini seçin; altında yalnızca o yöntemin satırları ve yöntemin tezgahta ne yaptığını söyleyen bir satır görünür:

- **Off** (varsayılan): alet eksenin üzerinde durur ve kendi merkez çizgisinde kesim yapar.
- **Tilt the tool** (aleti eğme): **Tool lead angle**, **Side tilt angle** ve **Max tilt** satırları. Alet, radyal doğrultudan bu açılar kadar eğilir; **Max tilt**, eğimin açabileceği konidir ve başka hiçbir şeyi sınırlamaz. İki döner eksenli bir tezgahta eğimi korumak için ikisi de hareket eder. Tek döner eksenli bir tezgahta (4 eksenli tabla) öne eğme açısı, aleti bu döner eksen etrafında döndürür ve alet, her pasonun eksen etrafında döndüğü tarafa doğru eğilir; eksen boyunca ilerleyen veya her iki yöne de dönen bir paso (S eğrisi biçiminde bir kılavuz eğri), takım yolu oluşturulurken adı belirtilerek reddedilir; aleti döner eksene doğru eğen yana eğme de aynı şekilde reddedilir. Tek döner ekseni iş milinin C ekseni olan bir torna-frezede, yazılan C değeri tahrikli aleti radyal konumunda tutar; bu nedenle her türlü eğme, takım yolu oluşturulurken adı belirtilerek reddedilir. Alet, pasonun eğik duruşunu parçanın üzerinde, boşlukta alır ve bu duruşla dalar.
- **Shift the tool** (aleti kaydırma): **Lateral shift** satırı. Alet dik, radyal doğrultuda kalır ve küre eksenin bu kadar yanında durur; böylece kesimi ucu değil, yan tarafı yapar: pozitif değer ön taraf (+X etrafındaki bir A ekseninde tezgahın -Y yönü), negatif değer arka taraftır. Yükseklikler radyal bileşen olarak kalır. Kaydırma, belirtilmiş bir eksen (operasyonun kendi ekseni veya tezgahın döner ekseni) gerektirir; uydurulan bir eksenle reddedilir, çünkü uydurulan eksenin ön veya arka tarafı yoktur. Kürenin parçaya ulaşamayacağı kadar büyük bir kaydırma, adı belirtilerek reddedilir.

Açılır listede yöntemi değiştirmek hiçbir değeri değiştirmez: siz yeni yöntemin bir değerini ayarlayana kadar eski yöntem programda kalır, ayarladığınızda ise devre dışı bırakılır. **Off** her iki yöntemi de 0 yapar; sayfa bu operasyonda kaldığı sürece bir yöntemi yeniden seçmek o yöntemin değerlerini geri getirir. Hem eğme hem kaydırma belirten bir proje (bu ikisi birbirini dışlamadan önce kaydedilmiş veya MCP üzerinden ayarlanmış), seçimi düzeltilmesi gereken bir seçim olarak ve her iki yöntemin satırları açık halde gösterir; oluşturma da bu projeyi reddeder: "Rotary Flow: lead/side tilt and shift both set; pick one" (döner akış: öne/yana eğme ve kaydırma birlikte ayarlanmış; birini seçin). Bunlardan birini 0 yapın veya kalacak yöntemi seçin.

**Alet.** Bilye frezesi, düz parmak freze veya köşe radyüslü freze (bull-nose). Son ikisi bilyenin akış pasolarını izler: her nokta, gerçek kesici parçaya oturana kadar alet ekseni boyunca dışarı kaydırılır. Düz bir yüzde alet, bilyenin duruşunda olduğu gibi düzlüğe dik durur ve düzlüğü tek harekette geçer.

> Düz uçlu parmak freze veya bull-nose alet içeren bir program **henüz post edilemez**. Kontrol, gerçek kesicinin parçaya fazladan dalmasını (gouge) bulur, ancak kesicinin bıraktığı ham parça malzemesini ölçmez; bu nedenle post reddedilir. Kesimini yapmak istediğiniz bir parça için bilye frezesi kullanın.

Bu iki aletle işlem, aşağıdakileri adını belirterek reddeder:

- bir finiş payı;
- bir talaş derinliği;
- bir paso giriş/çıkışı: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (döner akışta, hareketleri bilye için planlanıp kanıtlanan paso giriş/çıkışı, düz veya köşe radyüslü alet için henüz kanıtlanmamıştır; paso giriş/çıkışını none olarak ayarlayın);
- bir öne veya geriye yatırma (lead/lag) açısı;
- yanal kaydırma;
- **Spiral** ve **Spiral lap** bağlantı tipleri (**Lift** kullanın).

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi yarıçapı | Ham parça üst yüzünün 25 üzerinde; eksen etrafında bir küre merkezi yarıçapı olarak okunur; [silindir](#height-cylinders-of-the-rotary-kinds) olarak gösterilir |
| Yükseklikler | Geri çekme yarıçapı | kapalı: bağlantılar güvenlik mesafesi yarıçapında yapılır |
| Paso sayısı | Dönme ekseni | tezgaha göre belirlenir |
| Paso sayısı | Keep the cut off the tool's tip (kesimi aletin ucundan uzak tutma) | Off: bilye eksenin üzerinde durur |
| Paso sayısı | Finiş payı | 0: küre parçanın üzerinde ilerler |
| Paso sayısı | Talaş derinliği (radyal) | Tek paso: tüm derinlik tek seviyede (bkz. [Rotary Flow'da talaş derinliği](#stepdown-on-rotary-flow)) |
| Paso sayısı | Maksimum paso sayısı | Üst sınır yok; talaş derinliği ayarlanınca gösterilir |
| Paso sayısı | Yanal adım | Auto: tepecik yasasına göre; belirtilen bir değer, bandın en dış yarıçapındaki aralıktır |
| Paso sayısı | Bağlantı tipi | Lift |
| Paso sayısı | Lead / side tilt / max tilt (öne eğme / yana eğme / maksimum eğme) (Tilt) | 0 / 0 / 90 |
| Paso sayısı | Lateral shift (yanal kaydırma) (Shift) | 0 |
| Paso sayısı | Tepecik yüksekliği | 0.05: pasolar arasında izin verilen tepecik sınırı |
| Giriş hareketi / Çıkış hareketi | Teğetsel giriş/çıkış | kapalı: her pasoya radyal dalma ve pasodan radyal kalkış; açık: mm cinsinden bir yarıçap (etkinleştirildiğinde 2) |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Döner küre operasyon türlerinde finiş payı

Passes sekmesindeki **Stock to leave** (mm, varsayılan 0), sonraki bir paso için parçada malzeme bırakır. Rotary Flow, Rotary Guided ve Rotary Parallel'de aynı şekilde çalışır. Küre merkezi, yüzey normali boyunca parçadan o kadar daha uzakta durur: operasyon, parça üzerinde `r + stock to leave` yarıçaplı bir küre planlar. Dik uç durdurmaları, ince uç durdurmaları ve süpürülen küre korumaları bu daha büyük küre için hesaplanır; böylece her hareket ek ölçüyü korur. NC programı yine gerçek kürenin ucunu belirtir.

- Bunu büyük bir küre ile kaba veya yarı finiş işlemek için kullanın, ardından aynı operasyon türü ve daha küçük bir küre ile 0 değerinde finiş işleyin.
- Verify, programı ek ölçü kadar büyütülmüş parçaya göre değerlendirir. Ek ölçü, kalan malzeme olarak bildirilmez. Ek ölçünün içine giren bir küre, parçaya fazla dalmadır (gouge). Pasolar arasındaki sırt, büyütülmüş yüzey üzerinde gerçek küre için ölçülür; dolayısıyla tepecik, gerçek kürenin bıraktığı tepeciktir.
- Yanal adım sınırı gerçek küreye aittir. 0 değerinde gerçek küre için çok büyük olan bir yanal adım, ek ölçü verildiğinde de reddedilir.
- 0, öncekiyle aynı programı verir ve proje dosyasına bu anahtar yazılmaz.
- Negatif bir değer, uyguladığınızda veya dosyayı açtığınızda reddedilir. Büyütülen kürenin sonlu bir boyutu olmayacak kadar büyük bir değer ise oluşturma sırasında reddedilir.
- Notes bölümü ek ölçüyü belirtir.
- Güvenlik mesafesi ve geri çekme yarıçapları küre merkezi yarıçaplarıdır, bu yüzden değişmez. Rotary Parallel'de ise bunlar uç yarıçaplarıdır: bu durumda hızlı hareketler ve bağlantılar ek ölçü kadar daha dışarıda kalır.
- Rotary Parallel'de belirtilen radyal bant kesimi sınırlar: pasolar, ek ölçü ile birlikte, belirtilen Top R ve Bottom R arasında kalır. Bir paso bant içinde kalamazsa operasyon reddedilir ve ilgili hareket adıyla belirtilir. Rotary Guided'da bant küre merkezi yarıçapları cinsindendir, bu yüzden ek ölçü bandı değiştirmez.
- Sonraki operasyon, ek ölçülü pasonun bıraktığı ham parçaya göre değil, tanımlanan ham parçaya göre değerlendirilir. Bu güvenlidir, ancak sonraki operasyon, zaten kaldırılmış olan ham parça içinde bir bağlantı veya takım tutucu bildirebilir.

<a id="stepdown-on-rotary-flow"></a>

### Rotary Flow'da talaş derinliği

Passes sekmesindeki **Stepdown (radial)** (mm, varsayılan olarak boş), bandı, ona finiş yapan aynı akış deseniyle seviyeler halinde kaba işler. Her seviye, dönme ekseni etrafındaki bir silindirin dışında tutulan perdahlama desenidir:

- İlk seviyenin silindiri, bağlamanın (setup) ham parçasının dış yarıçapından bir talaş derinliği içeridedir. Ondan sonraki her seviye bir talaş derinliği daha içeride kalır. Son seviye, operasyonun kendi **Stock to leave** değerindeki (veya bu değer 0 ise parça üzerindeki) perdahlama deseninin kendisidir.
- Parçanın bir seviyenin silindiri içinde kaldığı yerde o seviye silindirin üzerinden gider. Parçanın silindirin dışına çıktığı yerde ise seviye parçanın üzerinden gider. Böylece hiçbir istasyonda hiçbir seviye, radyal olarak ölçüldüğünde, üstündeki seviyenin bir talaş derinliğinden daha fazla altında kesim yapmaz. Bu, üst seviyelerin giremeyeceği kadar dar bir kanalda da açık çapta olduğu gibi geçerlidir.
- Her seviye, finiş payı kadar büyütülmüş parçaya göre denetlenir; bu, Stock to leave ile aynı kuraldır. Verify ham parçadan malzemeyi hareket hareket kaldırır; böylece her seviyenin sapı ve takım tutucusu, önceki seviyelerin bıraktığı ham parçaya göre denetlenir.
- **Boş kesim atlanır.** Aletin tamamının ham parçanın dışında kaldığı bir harekette ilerleme yapılmaz. Üstteki bir seviyenin zaten kestiği bir hareket de yeniden yapılmaz. **Lift** bağlantı stiliyle paso, gerçekten kesim yapan aralıklar halinde kesilir. İki aralık arasında alet bağlantı silindirine geri çekme yapar, indeksler ve dalma yapar; iki paso arasında olduğu gibi. Hiç kesim yapmayan bir seviye çıkarılır.
  - Ham parça eksen çevresinde konum konum okunur: kademeli bir çubuk veya önceki bir kaba işlemenin üzerinde bir yiv ya da düzlük bıraktığı bir çubuk, onu çevreleyen silindir olarak değil, kendi biçimiyle okunur. Ham parça ağının her faseti en dıştaki köşesiyle hesaba katılır, çünkü yuvarlak bir çubuğun ağı kirişlerden oluşan bir çokgendir ve gerçek çubuk köşelerde durur. Bu nedenle kutu veya altıgen bir ham parçanın düz yüzeyleri, kendi genişlikleri boyunca köşelerindeki değerle hesaba katılır.
  - Test, hareket boyunca aletin tamamını okur: bilyeyi, kesici ağızları, sapı ve takım tutucuyu (alet kütüphanesinde belirtildiği şekilde; takım tutucunun üstündeki hiçbir şeyi okumaz). Lead açısı veya yana eğme varsa alet radyal doğrultudan sapar ve alçak bir basamağın üzerinden geçen bir hareket, kesici ağızları veya sapı yine de yanındaki yüksek bir basamağın içine sokabilir. Böyle bir harekette kesim yapılır.
  - Lead açısı ve yana eğme yoksa, her iki bilye merkezi de üstteki seviyenin silindirinin dışında kalan bir hareket o seviyenin kendi hareketi sayılır. Lead açısı veya yana eğme varsa duruş, aletin hareket yönüne bağlıdır; bu nedenle bir hareket ancak üstteki bir seviye tam olarak aynı hareketi yapmışsa, yani aynı uç noktaları ve aynı alet duruşlarıyla, üstteki seviyenin kendi hareketi sayılır.
  - Ham parça ağı kapalı olmalıdır. Kapalı değilse talaş derinliği bunun yerine onu çevreleyen silindiri okur ve Notes bunu belirtir.
  - Aynı bağlamadaki önceki frezeleme operasyonlarının kaldırdığı malzemenin yeri de boşluk sayılır: yekpare parmak freze, köşe radyüslü freze (bull nose) veya bilye frezesi ile yapılan indeksli (3+2) kaba işleme, döner eksenli kaba işleme veya 3 eksenli kaba işleme. Notes kaç operasyonun okunduğunu belirtir. Yalnızca bu aletlerin kesin olarak kestiği bölge sayılır; bu bölgenin sınırı, aletlerin yollarının birkaç yüzde bir milimetre içinde kalır. Şüphe varsa harekette kesim yapılır.
  - Bir alet, çizilmiş bir kesici şekline göre değil, sayısal değerlerine (çap, köşe radyüsü, kesici ağız boyu) göre okunur.
  - Delik döngüleri, tornalama, değiştirilebilir uçlu kesiciler, bastırılmış operasyonlar, bir dizi klasörünün üyeleri ve kumandada düzeltme kullanan yollar okunmaz. Henüz oluşturulmamış bir operasyon da okunmaz. Dizi klasöründeki bir talaş derinliği, önceki hiçbir operasyonu okumaz.
  - Program, kumandanın yolu yumuşatmasına veya harmanlamasına izin veriyorsa hiçbir şey okunmaz: etkin bağlamanın veya talaş derinliği operasyonunun kendi bağlamasının post seçeneklerinde **Smoothing** açık olması (önceki operasyonun türü ne olursa olsun); AI kontur kumandalı Fanuc; G64 P yol kontrolü kullanan LinuxCNC (varsayılanı); başlıkları her zaman G64 yazan Tormach PathPilot, Mach3, Mach4 ve TinyG; bir post betik dosyası, burada adı geçmeyen bir post veya ürünle gelen bir postun düzenlenmiş kopyası. Talaş derinliği operasyonunun önceki kesimleri okuması için G61 yol kontrolüyle LinuxCNC veya hiçbir harmanlama kodu yazmayan bir post kullanın.
  - Yalnızca post alırken seçilen bir post veya post seçenekleri (bir betiğin `cam.post` çağrısı ya da komut satırındaki `--cps` ve `--post-option`) o sırada denetlenir. Bunlar yolu harmanlıyorsa ve talaş derinliği operasyonu önceki kesimleri okuduysa post reddedilir ve talaş derinliği operasyonunun adı belirtilir. Bağlama için o postu ve o seçenekleri seçip talaş derinliği operasyonunu yeniden oluşturun: operasyon bu durumda o boş kesimi de yapar.
  - İş parçası sıfır noktasını ayarlayan bir tarama sistemi ölçümünden önce yapılan hiçbir kesim okunmaz: tarama sistemi koordinat çerçevesini kaydırır. Bastırılmış bir tarama sistemi ölçümü post edilmez ve hiçbir şeyi kaydırmaz.
  - Aletin takım boyu telafisi ve aşınma telafisi değerleri ile kumandanın kendi ayarlarıyla uyguladığı yumuşatma, diğer tüm operasyonlarda olduğu gibi, operatör tarafından ayarlandığı şekliyle kabul edilir. Varsayılan olarak yumuşatma yapan bir kumandada (örneğin G187 varsayılan olarak açık olan bir Haas veya AI kontur kumandası bir parametreyle ayarlanan bir Fanuc) bunu kapatın ya da önceki operasyonların ardından talaş derinliği kullanmayın.
  - Bilyenin kesici ağızlarının ulaşabileceğinden daha derindeki boş kesim atlanmaz.
  - Önceki bir operasyon değiştiğinde, programda yeri değiştiğinde veya bastırıldığında ya da post, post seçenekleri veya **Smoothing** değiştiğinde talaş derinliği operasyonu güncelliğini yitirir: yeniden oluşturun.
  - Önceki operasyonlar kesilecek hiçbir şey bırakmadıysa talaş derinliği, o operasyonlar hiç kesim yapmamış gibi planlanır ve Notes bunu belirtir.
- Bağlantı silindirleri ve güvenlik mesafesi silindirleri, bilye ham parçaya değmeden geçsin diye gerektiğinde yükseltilir. Yükseltildiklerinde Notes bunu belirtir.
- **Max passes** seviye sayısını sınırlar. Daha fazla seviye gerektiren bir ham parça reddedilir, asla daha az seviyeyle kesim yapılmaz. Yalnızca talaş derinliği ile birlikte ayarlanabilir: talaş derinliğini yeniden tek pasoya döndürmek bu değeri temizler.
- Notes; talaş derinliğini, seviyeleri ve silindirlerini, her seviyede atlanan hareketleri ve çıkarılan seviyeleri belirtir.
- Boş bırakılırsa öncekiyle aynı program elde edilir ve proje dosyasına bu anahtarlar yazılmaz. MCP üzerinden `add_operation` veya `edit_operation` komutunun `params` bölümünde `stepdown` ve `max_passes` değerlerini ayarlayın.
- **Spiral bağlantı stiliyle** her seviye, seviyenin silindirinin dışında tutulan spiralin tamamıdır ve alet bir seviye içinde kalkmaz. Son seviye finiş paso spiralinin kendisidir. İki seviye arasında alet güvenlik mesafesi silindirine çıkar, indeksler ve dalma ilerleme hızıyla dalma yapar.
  - Boş kesim yalnızca bir seviyenin ilk kesiminden önce ve son kesiminden sonra atlanır. Bunların arasında alet, üstteki seviyenin yüzeyi zaten bitirdiği yerlerde de, kesme ilerlemesiyle aşağıda kalır. Notes, her seviyenin kaç hareketinde ve kaç milimetre boyunca hiç ham parça kalmadığı halde ilerleme yapıldığını belirtir.
  - **Lift** bu boş kesimi atlar, ancak her boşlukta geri çekme ve dalma yapar. Yuvarlak bir ham parçadaki yuvarlak bir çubukta atlanacak çok az şey vardır veya hiçbir şey yoktur ve spiral daha kısa programdır. Yuvarlak bir ham parçadaki oval veya düzlüklü bir parçada derin seviyeler her turun yalnızca bir bölümünde kesim yapar ve spiral, kalan bölümde boşta ilerleme yapar.
  - Her seviye döner ekseni aynı yönde döndürür; bu nedenle eksen açısı seviyeden seviyeye artmaya devam eder.
  - Spiralin, halka biçimli bir kanala girerken olduğu gibi, bir cidar boyunca radyal olarak aşağı indiği yerde her seviye aynı noktada üstündekinden daha derine dalar ve daha derindeki bir bilye daha geniş bir açıyı tarar. Orada bilyenin yan tarafı, cidar boyunca ince bir şerit halinde, bir talaş derinliğinden fazla ham parça ile karşılaşabilir; göbeği ise bir talaş derinliğinden yalnızca biraz fazlasıyla karşılaşabilir. 2.5 mm bilyeyle 1 mm talaş derinliğinde kesilen 3 mm bir kanalda, **Spiral** ile göbekte en fazla 1.06 mm ve yan tarafta 2.56 mm, **Spiral lap** ile ise 1.13 mm ve 2.68 mm ölçtük. Bu şekilde aşağı inen her seviye bir uyarı verir: operasyon **Review** gösterir, operasyonun sayfası ve Issues listesi seviyenin adını belirtir ve post engellenmez. Uyarı inişin yanındaki ham parçayı değil, yalnızca takım yolunu okur; bu nedenle temkinlidir: yan tarafı bir talaş derinliği içinde kalan bir seviyeyi de belirtebilir. Bu yükün önemli olduğu yerde **Lift** kullanın: onun pasoları aşağı dalmaz.
- Talaş derinliği, bağlamanın ham parçasını gerektirir. 0'dan büyük olmayan bir talaş derinliği, 1'den küçük bir Max passes değeri veya talaş derinliği olmadan verilen bir Max passes değeri, uyguladığınızda veya dosyayı açtığınızda reddedilir.

**Talaş derinliğinin sınırları.**

- Seviyeler yalnızca bantta kesim yapar. Parçanın tamamını sarmayan bir bandın yanındaki ham parça tam yükseklikte kalır. Derin bir seviyenin sapı veya takım tutucusu o cidara çarpabilir. Bu durumda Verify bir sap veya takım tutucu çarpması bildirir ve postu engeller. Ham parçayı kapsayan bir bant veya daha uzun bir kesici ağız boyu kullanın ya da önce kalan kısmı kaba işleyin.
- Talaş derinliği her seviyenin radyal derinliğini sınırlar. Paso yönüne enine eğimli bir cidarda bilye, her finiş pasoda olduğu gibi, yana doğru da kesim yapar. Kesme yükü denetlenmez.
- Finiş pasonun doğrulayamadığı bir lead açısı veya yana eğme, her seviyede adı belirtilerek reddedilir.

**Link style.** Varsayılan olan **Lift**, her pasoda bağlantı silindirine geri çekme yapar ve yana kayar. **Spiral**, aleti kesimde tutar. Her iki kenarın da yanal adım mesafesi içinde birleşen kapalı döngüler olduğu tam bir bantta, bant tek bir kesintisiz spiraldir: ilk kenardan girer, yalnızca tek yönde döner, her turda bir yanal adım ilerler ve ikinci kenardan çıkar. Dikiş izi, bağlantı hareketi ve uzun yoldan dolanma yoktur; bu yüzden bir dikişte kesilmemiş ince şerit kalmaz. Açık bir kenar çiftinde **Spiral**, her turda bant yüzeyi üzerinde bir yanal adım kadar rampayla karşıya geçer; yüzeyin bu geçişin güvenli olduğunu kanıtlayamadığı yerde ise **Lift** sıçraması kullanılır. **Spiral lap**, tam bir bantta da bu tur ve rampa düzenini korur. Bant, hareket mesafesi sınırlı bir C ekseninde döndüğünde, her iki spiral stili de adı belirtilerek reddedilir: C eksenindeki dönüşün geri sarılabileceği bir geri çekme bağlantıları yoktur. Orada **Lift** kullanın veya C ekseni sınırsız dönen bir tezgah kullanın.

**Teğetsel giriş/çıkış.** Lead in / Lead out sekmesinde Rotary Guided ile aynı giriş/çıkış hareketi bulunur. Giriş/çıkış açıkken alet artık her pasonun başlangıcına dümdüz dalma yapmaz ve pasonun sonundan dümdüz kalkmaz; bu hareketlerin izleri bitmiş bantta kalacaktı. Alet, belirtilen yarıçapta, pasoyla onun hareket yönünde buluşan bir yarım daire boyunca girer ve aynalanmış yarım daire boyunca çıkar. Daire, paso ile eksenden çıkan radyal doğrultunun oluşturduğu düzlemde yer alır ve alet bu daire boyunca duruşunu korur: döner eksen giriş/çıkış sırasında dönmez. Öne veya geriye yatırma açısı ya da yanal kaydırma varsa, giriş/çıkış bu duruşu da korur. Aletin kalktığı her yerde giriş/çıkış kullanılır: ilk pasoya girişte, **Lift** bağlantısıyla pasolar arasında, bantlar arasında ve son pasodan çıkışta. Kesimde kalan bir **Spiral** bağlantısı giriş/çıkış almaz: spiral, başına tek bir giriş ve sonuna tek bir çıkış alır. Bir **Spiral** bağlantısı **Lift** sıçramasına geri döndüğünde, giriş/çıkışı o sıçrama alır. Her giriş/çıkış, Rotary Guided'ınkiler gibi yazılmadan önce denetlenir: geri çekme yarıçapının (veya güvenlik mesafesi yarıçapının) altında kalmalıdır ve aletin hiçbir bölümü (her biri kendi çapında ve kendi düz ucuyla bilye, kesici ağız, sap ve takım tutucu) dalma veya kalkış boyunca, yarım daire boyunca ya da yatırılmış aletin boşlukta yaptığı dönüş sırasında parçaya hiçbir yerde değmemelidir. Giriş/çıkışlar ham parçaya göre değil, modele göre denetlenir. Denetimden geçemeyen giriş/çıkış atlanır: o pasoda dalma veya kalkış korunur ve notlar pasoyu (1. bandın 3. pasosu) ve nedenini belirtir. Son not, yazılan giriş/çıkışların sayısını verir. 0'dan büyük olmayan bir yarıçap reddedilir ve mesajda adı belirtilir. Giriş/çıkış henüz 0'dan büyük bir **Stepdown** veya **Stock to leave** ile birlikte kullanılamaz: her biri reddedilir ve mesajda adı belirtilir ("the tangential lead is not proved on a stepdown level" (teğetsel giriş/çıkış bir talaş derinliği seviyesinde kanıtlanmamıştır), "... with a stock to leave" (... finiş payı ile)), çünkü bir seviyenin giriş/çıkışı henüz üstteki seviyenin bıraktığı ham parçaya göre denetlenmemektedir ve ek ölçülü bir giriş/çıkış henüz operasyonun tamamında uçtan uca kanıtlanmamıştır. Bu pasolar için giriş/çıkışı kapatın.

**Sık görülen retler:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (döner akış en az bir seçilmiş kılavuz zinciri ister; tam bir tur için bir helisel kenar veya bandı sınırlayan iki kenarı seçin); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (zincirler arasındaki bantlar zıt yönlerde ilerliyor; kılavuz zincirlerini yüzey boyunca bant sırasıyla seçin); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (döner akış, güvenlik mesafesi yüksekliğini belirtilen eksen etrafında bilye merkezi yarıçapı olarak okur; yükseltin); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (döner akış için alet olarak bilye frezesi, düz parmak freze veya köşe radyüslü freze gerekir); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (düz veya köşe radyüslü alet için henüz kanıtlanmamıştır); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (hareket, aleti kumandanın eksen harflerinin izlemediği bir yolda döndürüyor; parçayı X etrafında döndürün veya bilye frezesi kullanın) (Y etrafında döndürülen bir parçada, aletin dönmesinin `B` eksenini 180 dereceden geçirerek sardıracağı düz veya köşe radyüslü alet); "Rotary Flow: a stepdown needs the setup's stock ..." (talaş derinliği için bağlamanın ham parçası gerekir); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (N seviye gerekiyor, ancak maksimum paso sayısı M; maksimum paso sayısını veya talaş derinliğini artırın); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes talaş derinliği seviyelerini sınırlar; talaş derinliğini ayarlayın veya max_passes değerini temizleyin); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (bir talaş derinliği seviyesi burada spirali kendi tabanının dışında tutamıyor; eğri dönme eksenini kesiyor; Lift bağlantı tipini kullanın veya talaş derinliğini boş bırakın).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Örnek vakalar**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Tornalanmış bir çubuk boyunca uzanan ve her biri kendisini yönlendiren seçili kılavuz kenar gibi bükülen pasoların görünümü.](../../../operation-paths.svg#RotaryGuided)

**Kullanım amacı:** burulmalı matkap ham parçası, burulmuş bir çubuk veya hatvesi değişen bir vida gibi burulmalı veya kanallı bir parçaya, sürekli 4 eksenli döner eksende, parça boyunca uzanan pasolarla finiş paso uygulamak. Her paso seçilen kılavuzların burulmasını izler; böylece alet kanalları enine keserek değil, kanallar boyunca kesim yapar. Rotary Parallel'in düz pasoları burulmayı kötü bir açıyla kestiğinde veya burulma parça boyunca yön değiştirdiğinde bunu seçin.

**Seçimler:** Geometry sekmesinde bir veya daha fazla kenar zinciri: kılavuzlar. Kılavuz, parça boyunca, eksen üzerinde tek yönde, pasoların gittiği doğrultuda uzanan bir kenardır: bir kanal kenarı, bir kırım çizgisi veya çubuk boyunca bir dikiş kenarı. Parçanın çevresini dolanan bir uç döngüsü veya ağız kenarı seçmeyin. Rotary Flow bunları bandının kenarları olarak alır, ancak bir kılavuz böyle olamaz: eksen boyunca geri döner ve Rotary Guided onu adını belirterek reddeder. Geometry sekmesindeki Selection grubunun ilk satırı bunu söyler; üzerine gelindiğinde çıkan ipucu da kuralın tamamını verir.

Bir ucu paylaşan zincirler tek bir kılavuzda birleşir ve Geometry sekmesi bunları **Guide 1**, **Guide 2** vb. olarak adlandırır: Ctrl+tıklama (macOS'ta Cmd+tıklama) bir dikiş kenarının sonraki parçasını ekler. Bir yüz veya nokta reddedilir. Bir STEP modelinin teğet dikiş kenarı (bir yuvarlatmanın bir cidarla buluştuğu yer) yalnızca modelde B-rep yüz tablosu varsa seçilebilir. Dikiş kenarı vurgulanmıyorsa modeli yeniden içe aktarın.

**Kılavuzlar yönlendirir; sınırlamaz.** Rotary Flow'dan farklı olarak kılavuzlar alanın kenarlarını belirlemez. Pasolar parçanın tamamını, çepeçevre ve eksen boyunca uçtan uca kaplar. İki kılavuz arasında her pasonun burulması bir kılavuzdan diğerine yumuşak biçimde geçer. Uzunluğun yalnızca bir bölümünü işlemek için bir **Axial window** belirtin.

- Her paso eksen boyunca tek yönde ilerler ve aynı şekilde eş yönlü frezeleme (veya zıt yönlü frezeleme) ile kesim yapar. Pasolar arasında alet, geri çekme yarıçapına (veya güvenlik mesafesi yarıçapına) kalkar ve başlangıç tarafına döner.
- Burulmanın yön değiştirdiği yerde pasolar onu izler ve A ekseni orada ters yöne döner; notlar bunun hangi konumda olduğunu belirtir.
- Eksen boyunca geri dönen bir kılavuz (örneğin bir uç döngüsü) adı belirtilerek reddedilir: bir paso onu uçtan uca izleyemez. Eksen boyunca uzunluğu bir bilye çapından kısa olan bir kılavuz (dik kesilmiş bir uç kenarı eksen boyunca hiç uzunluk kaplamaz) da reddedilir. Her iki ret mesajı da bunun yerine neyin seçileceğini söyler.

**Rotation axis.** Rotary Flow'daki gibidir: operasyonun kendi belirtilen ekseni; yoksa tezgahın iş parçası sıfır noktasından geçen döner ekseni; o da yoksa modele oturtulan eksen. **Lateral shift** için belirtilmiş bir eksen gerekir.

**Keep the cut off the tool's tip.** [Rotary Flow (döner akış)](#rotary-flow) ile aynı satırdır, ancak **Tilt the tool** devre dışı tutulur: bu türde henüz alet eğme yoktur ve bir projenin belirttiği öne veya yana eğme oluşturma sırasında reddedilir (bu durumda seçimde Tilt yazar ve 0 yapılabilmeleri için satırları açık olur). **Shift the tool**, **Lateral shift** ayarını açar.

**Do not touch.** Geometry sekmesinde **Boundary** altında **Pick protected** seçeneğini seçin, aletin uzak durması gereken yüzleri veya kenar zincirlerini (bitmiş bir yüz, bir referans yüzü, tutulan uç) seçin, **Done** seçeneğini seçin, **Clearance** değerini ayarlayın ve **Apply** düğmesine basın. Bilyeyi, kesici ağızları veya sapı korunan bir öğeye güvenlik mesafesinden daha fazla yaklaştıracak bir paso, ona varmadan durur, geri çekme yarıçapına kalkar ve öğeden sonra yeniden başlar. Notlar her korunan öğeyi ve o öğede kaç paso bölümünün durduğunu belirtir. Öğenin üzerinden geçen bağlantı hareketi de denetlenir: geri çekme yarıçapı, kalkış, karşıya geçiş hareketi veya dalma güvenlik mesafesinden daha fazla yaklaşacak kadar düşükse, operasyon "raise the retract" (geri çekmeyi yükseltin) mesajıyla reddedilir; **Retract** değerini (ve **Clearance** değerini) yükseltin veya güvenlik mesafesini azaltın. Ardından her hareket, takım tutucu dahil aletin tamamıyla korunan öğelere göre denetlenir; hâlâ fazla yakın olan bir hareket adı belirtilerek reddedilir ve post edilemez. Döner eksenin merkezi (dönme ekseni) ve kılavuzlar yine modelin tamamını okur. **Stock to leave** kullanıldığında alet, diğer türlerde olduğu gibi, korunan bir öğeden güvenlik mesafesi artı finiş payı kadar uzak durur. Rotary Parallel de aynı şekilde çalışır.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi yarıçapı | Ham parça üst yüzünün 25 üzerinde; eksen etrafında bir küre merkezi yarıçapı olarak okunur; [silindir](#height-cylinders-of-the-rotary-kinds) olarak gösterilir |
| Yükseklikler | Geri çekme yarıçapı | kapalı: bağlantılar güvenlik mesafesi yarıçapında yapılır |
| Paso sayısı | Dönme ekseni | tezgaha göre belirlenir |
| Paso sayısı | Keep the cut off the tool's tip (kesimi aletin ucundan uzak tutma) | Off; Shift the tool, **Lateral shift** (0) ayarını açar. Tilt the tool seçilemez: bu türde henüz alet eğme yok |
| Paso sayısı | Finiş payı | 0: bilye parçanın üzerinde ilerler ([Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds) operasyonundaki gibi) |
| Paso sayısı | Talaş derinliği (radyal) | Tek paso: tüm derinlik tek seviyede (bkz. [Rotary Guided'da talaş derinliği](#stepdown-on-rotary-guided)) |
| Paso sayısı | Maksimum paso sayısı | Üst sınır yok; talaş derinliği ayarlanınca gösterilir |
| Paso sayısı | Yanal adım | Otomatik: tepecik yasasına göre; belirtilen bir değer, her konumda komşu pasoların bilye merkezleri arasındaki en büyük mesafedir (pasolar eşit olmayan aralıklarla dağılır) |
| Paso sayısı | Tepecik yüksekliği | 0.05: pasolar arasında izin verilen tepecik sınırı |
| Paso sayısı | Eksenel pencere | kapalı: eksen boyunca parçanın tamamı; başlangıç ve bitiş, iş parçası sıfır noktasının orijininden itibaren eksen boyunca mm cinsinden |
| Giriş hareketi / Çıkış hareketi | Teğetsel giriş/çıkış | kapalı: her pasoya radyal dalma ve pasodan radyal kalkış; açık: mm cinsinden bir yarıçap (etkinleştirildiğinde 2) |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı / Aynı yönlü frezeleme | 1200 / 300 / açık |

**Alet.** Bilye frezesi, düz parmak freze veya köşe radyüslü freze (bull-nose). Düz parmak freze ve köşe radyüslü freze bilyenin pasolarını izler; her nokta, gerçek kesici (düz alın yüzü, çevre kenarı veya köşesi) parçaya oturana kadar kendi radyal doğrultusu boyunca dışarı kaydırılır. Bu tür iki nokta arasındaki her hareket gerçek kesiciyle kontrol edilir ve gerektiği yerde daha kısa kısımlara bölünür. Bir pasonun, döner eksen sabit tutulurken bir düzlüğü geçtiği yerde, tek bir doğru üzerindeki kısımlar yeniden birleştirilir; böylece paso tek bir uzun hareket olarak kalır. Kesme ağzı boyu köşe radyüsünden kısa olan köşe radyüslü bir alet, adı belirtilerek reddedilir: kontrol, dönen bir pasoda böyle bir aletin köşesini okuyamaz.

> Düz uçlu parmak freze veya bull-nose alet içeren bir program **henüz post edilemez**. Kontrol, gerçek kesicinin parçaya fazladan dalmasını (gouge) bulur, ancak kesicinin bıraktığı ham parça malzemesini ölçmez; bu nedenle post reddedilir. Kesimini yapmak istediğiniz bir parça için bilye frezesi kullanın.

Düz parmak freze veya köşe radyüslü bir aletle operasyon şunları, adlarını belirterek reddeder:

- yanal kaydırma;
- bir finiş payı;
- talaş derinliği veya azami paso sayısı (max passes);
- teğetsel giriş/çıkış;
- **Do not touch** öğeleri;
- modelin bir ucunun ötesine devam eden ham parça (eksenel pencere o uçtan en az alet çapı artı tolerans kadar önce bitiyorsa reddedilmez);
- öne eğme (lead) veya yana eğme açısı (bu türde her alet için reddedilir).

Alet, eksenden çıkan radyal doğrultu üzerinde durur. Öne eğme (lead) ve yana eğme bu türde henüz kullanılamaz; bunları belirten bir proje, adları belirtilerek reddedilir ve ardından Passes sekmesi, 0 yapabilmeniz için iki açıyı gösterir.

**Tangential lead.** Giriş/çıkış açıkken alet artık her pasonun başlangıcına dik olarak dalmaz ve pasonun sonundan dik olarak kalkmaz; bu hareketlerin izleri bitmiş yüzeyde kalırdı. Alet, pasoya onun ilerlediği yönde hareket ederek kavuşan, belirtilen yarıçaplı bir yarım daire boyunca girer ve bunun ayna görüntüsü olan yarım daire boyunca çıkar. Daire, paso ile eksenden çıkan radyalin oluşturduğu düzlemde yer alır; bu yüzden dalma hareketi gibi parçadan yükselir ve alet bu daire boyunca duruşunu korur: giriş veya çıkış sırasında döner eksen dönmez. Giriş/çıkış, aletin kalktığı her yerde kullanılır: ilk pasoya girişte, pasolar arasında, bir boşluğun pasoyu böldüğü yerde ve son pasodan çıkışta. Her giriş/çıkış yazılmadan önce kontrol edilir: geri çekme yarıçapının (veya güvenlik mesafesi yarıçapının) altında kalmalıdır ve aletin hiçbir kısmı (bilye, kesici ağız, sap ve takım tutucu; her biri kendi çapında ve kendi düz ucuyla, varsa finiş payı kadar her yönde büyütülmüş olarak, düz ucu da dahil) dalma veya kalkma hareketi, yarım daire ya da eğik bir aletin boşlukta dönmesi boyunca hiçbir yerde parçaya değmemelidir. Giriş/çıkışlar ham parçaya göre değil, modele göre kontrol edilir: hâlâ ham parça malzemesi olan bir boşluğa yapılan giriş, dalma hareketinin yapacağı gibi, ilerleme hızıyla bu malzemenin içinden geçer. Kontrolden geçemeyen giriş/çıkış atlanır: o paso dalma veya kalkma hareketini korur ve notlar pasoyu ve nedenini belirtir. Son not, yazılan giriş/çıkışların sayısını verir. 0 değerinden büyük olmayan bir yarıçap, adı belirtilerek reddedilir.

<a id="stepdown-on-rotary-guided"></a>

### Rotary Guided'da talaş derinliği

Passes sekmesindeki **Stepdown (radial)** (mm, varsayılan olarak boş), parçayı, onu bitiren aynı kılavuzlu pasolarla seviyeler halinde kaba talaş işler. Seviyeler [Rotary Flow'da talaş derinliği](#stepdown-on-rotary-flow) kuralına uyar:

- İlk seviye, pasoları, bağlamanın ham parçasının dış yarıçapından bir talaş derinliği içerideki bir silindirin dışında tutar; sonraki her seviye onları bir talaş derinliği daha içeride tutar. Son seviye, operasyonun kendi **Stock to leave** değerindeki (veya bu değer 0 ise parça üzerindeki) finiş paso işleminin kendisidir. Böylece hiçbir seviye, radyal olarak ölçüldüğünde, üstündeki seviyenin altında bir talaş derinliğinden fazla kesim yapmaz.
- **Boşta kesim atlanır.** Bir pasonun ham parça dışında kalan veya üstteki seviyenin zaten kestiği kısmı ilerleme hızıyla işlenmez. Her paso, ham parça malzemesinde kesim yapan aralıklar halinde kesilir. İki aralık arasında alet, iki paso arasında olduğu gibi, radyal boyunca bağlantı silindirine geri çekme hareketi yapar, indekslenir ve sonraki radyal boyunca dalma yapar. Hiç kesim yapmayan seviye çıkarılır ve notlar bunu belirtir. Bu sürüm ham parça olarak, önceki operasyonların kaldırdığı ham parça durumunu değil, bağlamanın ham parçasının çevresindeki silindiri alır.
- Her seviye, finiş payı kadar büyütülmüş parçaya göre kontrol edilir; tüm program da gerçek bilyeyle parçaya göre yeniden kontrol edilir. Verify, ham parça malzemesini hareket hareket kaldırır; böylece her seviyenin sapı ve takım tutucusu, önceki seviyelerin bıraktığı ham parçaya göre kontrol edilir.
- **Do not touch**, finiş paso üzerinde olduğu gibi her seviyede çalışır: her seviye korunan bir öğeye gelmeden durur ve ondan sonra devam eder; her bağlantı ve seviyeler arasındaki her geçiş bu öğelere göre kontrol edilir. Korunan öğeler yüzünden kesim yapacak hiçbir şeyi kalmayan seviye çıkarılır ve notlar bunu belirtir.
- Bağlantı silindirleri ve güvenlik mesafesi silindirleri, bilye ham parçaya değmeden geçsin diye gerektiğinde yükseltilir. Yükseltildiklerinde Notes bunu belirtir.
- **Max passes** seviye sayısını sınırlar. Daha fazla seviye gerektiren bir ham parça reddedilir, asla daha az seviyeyle kesim yapılmaz. Yalnızca talaş derinliği ile birlikte ayarlanabilir: talaş derinliğini yeniden tek pasoya döndürmek bu değeri temizler.
- Notes; talaş derinliğini, seviyeleri ve silindirlerini, ayrıca çıkarılan seviyeleri verir.
- Boş bırakılırsa öncekiyle aynı program elde edilir ve proje dosyasına bu anahtarlar yazılmaz. MCP üzerinden `add_operation` veya `edit_operation` komutunun `params` bölümünde `stepdown` ve `max_passes` değerlerini ayarlayın.
- Talaş derinliği, bağlamanın ham parçasını ve merkezden kesebilen bir bilyeyi gerektirir: her aralığa, üstteki seviyenin bıraktığı ham parça malzemesinin içine, yarıçap boyunca bir dalma hareketiyle girilir. **Lateral shift** talaş derinliği ile birlikte çalışır; öne eğme (lead) ve yana eğme ise talaş derinliği olsun veya olmasın bu türde reddedilmeye devam eder.
- **Tangential lead** açıkken talaş derinliği, adı belirtilerek reddedilir. Giriş/çıkış, üstteki seviyelerin bıraktığı ham parçaya göre değil, parçaya göre kontrol edilir ve yayı aralığın başlangıcının ötesine geçer: parçanın ucunun ötesinde bu, hiçbir seviyenin kesim yapmadığı ham parça malzemesidir. Kaba talaş seviyeleri için giriş/çıkışı kapatın; talaş derinliği olmayan finiş paso onu koruyabilir. 0 değerinden büyük olmayan bir talaş derinliği, 1 değerinden küçük bir Max passes veya talaş derinliği olmadan verilen bir Max passes, uyguladığınızda veya dosyayı açtığınızda reddedilir.

**Sık görülen retler:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (döner kılavuzlu operasyon seçilen kenar zincirlerini işler; bunları Geometry bölümünde seçin); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (döner kılavuzlu operasyon için alet olarak bilye frezesi, düz parmak freze veya köşe radyüslü freze gerekir); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (köşe radyüslü aletin kesme ağzı boyu köşe radyüsünden kısa; kesme ağzı köşesinin tamamına ulaşan bir köşe radyüslü freze kullanın); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (düz veya köşe radyüslü alet için finiş payı henüz kanıtlanmamıştır); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (kılavuz zinciri eksen boyunca geri dönüyor, paso onu uçtan uca izleyemez; uç halkasını veya ağız kenarını değil, parça boyunca paso yönünde uzanan bir kenar seçin); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (kılavuz zinciri eksen boyunca bir bilye çapından kısa; daha uzun bir kılavuz seçin: uç halkasını veya ağız kenarını değil, parça boyunca paso yönünde uzanan bir kenar); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (kılavuz zincirleri bir eksenel konumda uyuşmuyor; tek bir oluğu izleyen kılavuzlar veya farklı konumlardaki kılavuzlar seçin); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (bilye dönme eksenini geçerdi; daha küçük bir bilye kullanın); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (yanal kaydırma için belirtilmiş bir dönme ekseni gerekir); "Rotary Guided: a stepdown needs the setup's stock ..." (talaş derinliği için bağlamanın ham parçası gerekir); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (talaş derinliği her aralığa yarıçap boyunca bir dalma ile girer; bu bilye merkezden kesmez); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (talaş derinliği, her seviyeyi üstteki seviyelerin bıraktığı ham parçaya karşı yalnızca dalmanın radyal doğrultusu boyunca kanıtlar; teğetsel giriş/çıkışı kapatın veya talaş derinliğini boş bırakın); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (N seviye gerekiyor, ancak maksimum paso sayısı M; maksimum paso sayısını veya talaş derinliğini artırın); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes, talaş derinliği seviyelerini sınırlar; talaş derinliğini ayarlayın veya max_passes değerini temizleyin). Döner eksen hareket mesafesi sınırlı bir tezgâhta, bu mesafenin ötesine dönen paso reddedilir ve post işlemi, adı belirtilerek engellenir.

## Çok eksenli kaba talaş

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Alet eksenlerinin cidarların yakınında eğildiği kaba talaş seviyelerinin görünümü.](../../../operation-paths.svg#MultiAxisRough)

**Kullanım amacı:** 3D Pocket cep işleminin seviye seviye kaba talaş işlemesi, hareket hareket aynısıyla; mil, bir cidar veya köşe gerektirdiğinde eğik konumlandırılır, bir taban bunu istemediğinde ise dik durur. Sap veya takım tutucu, dik duruşta derin bir cidara çarpacak kadar yaklaşacaksa 3D Pocket yerine bunu seçin.

**Seçimler:** yok; tüm modelin çevresinde kaba talaş işler. Tüm modeli işleyen bir [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) cep işlemi gibi, siluetten uzaktaki ham parça malzemesi dahil, ham parça ana hattına kadar boşaltır ve açık çentik ağızlarını, alet yarıçapı kadar bir sırt bırakmadan boydan boya geçer. Diğer parçalar aynı kontrollerle korunmaya devam eder.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Talaş derinliği | 5 |
| Paso sayısı | Yanal adım / Finiş payı | 3 / 0 |
| Paso sayısı | Strateji | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Paso sayısı | Öncü açı / yan eğme / maks. eğme | 0 / 0 / 90 |
| Paso sayısı | Sap çarpışmalarını önle | kapalı |
| Paso sayısı | Tolerans | 0.05 (doğrulama toleransı bütçesi) |
| Giriş hareketi / Çıkış hareketi | Giriş | Dalma |

Ret durumları, 3D Pocket cep işlemininkilere ek olarak yukarıdaki duruş kontrolleridir.

<a id="multi-axis-deburr"></a>

## Çok eksenli çapak alma

<!-- catalog:examples:start -->
**Örnek vakalar**

Henüz katalog vakası yok.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Bir yan yüzeyi pah düzlemi üzerinde olacak şekilde bir kenar kırmaya eğilmiş pah aletinin kesiti.](../../../operation-paths.svg#MultiAxisDeburr)

**Kullanım amacı:** alet ekseni her kenar kırmaya eğilmiş olarak yapılan [Deburr](@/guide/operations/operations-3d.md#deburr) çapak alma işleminin kenar kırması. Koninin bir yan yüzeyi pah düzlemi üzerinde durur; böylece dik bir koninin erişemediği kenarlar da aynı kırmayı alır.

**Seçimler:** yok; Çapak alma operasyonu gibi, modelin açıkta kalan kenarlarını aynı kenar filtreleri ve kırma boyutuyla bulur. Ham parça, kaynak modelin kendisi olmalıdır. Bağlamada başka parçalar da bulunabilir. Her hareket, kendi eğiminde ve ayrıca eğim değişirken bu parçalara karşı denetlenir. Alet başka bir parçanın etrafından dolaşmaz: böyle bir parçanın içine giren yol yine oluşturulur, ancak doğrulama onu işaretler ve postprosesör reddeder. Aynı denetim postprosesör aşamasında yeniden çalışır; böylece sonradan eklediğiniz veya taşıdığınız bir parça da bulunur.

Bir pencerenin ağzı veya bir cebin üst kenarı gibi alete doğru dönen kapalı bir kenar halkası, tek parça halinde çepeçevre kesilir. Her köşede alet, köşe noktasında değil, alet ucunun iki kenar boyunca izlediği çizgilerin buluştuğu yerde (gönye birleşimi) döner; böylece hem köşe hem de her düz kenarın iki ucu kırılır.

**Alet:** pah frezesi. Başka bir alet türü reddedilir ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (Çok eksenli çapak alma, koninin yan yüzeyini kenar kırmanın üzerine yatırır; bir pah frezesi gerekir)).

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Kırma genişliği | 0.5 |
| Geometri | Minimum kenar açısı | 40 |
| Geometri | Erişilemeyen kenarlar | Skip with note (veya Refuse) |
| Paso sayısı | Eksen modu | 5 eksenli eğme (veya 4 eksenli döner, X etrafında A) |
| Paso sayısı | Öne / geriye / maks. eğim | 0 / 0 / 30 |
| Paso sayısı | Sap ve takım tutucu koruması | Her zaman açık |

Eğim üst sınırı, öne eğim ve geriye eğimin her biri 0 ile 85 derece arasıyla sınırlıdır ve 0 değerine izin verilir. Aralık dışındaki bir değer; alan adı, aralık ve değer belirtilerek reddedilir, örneğin "max_tilt_deg must be from 0 to 85 degrees (got 86)". Öne eğim ile geriye eğim arasındaki fark olan yatıklık eğim üst sınırını aşarsa, üç değer belirtilerek reddedilir. MCP `list_operation_types`, üç alanın aralığını bildirir.

**Erişim.** Burada maks. eğim, kenarın doğal pozundan ölçülür ve öne eğim eksi geriye eğim bu sınırın içinde kalmalıdır. Maks. eğim içinde çarpışmasız bir pozu olmayan kenar erişim dışıdır: **Skip with note** onu atlar ve diğerlerini kırar, **Refuse** ise operasyonu durdurur. Koni, sap ve takım tutucu her pozda parçaya karşı denetlenir. Açıkta kenarlar olduğu halde hiçbir poz bunların hiçbirine erişemiyorsa operasyon, "no pose reaches the picked edges" (hiçbir poz seçilen kenarlara erişmiyor) mesajıyla (veya programlanan pencerenin içindeki açıkta kalan kenarlar ifadesiyle) reddedilir. Mesaj, maks. eğimi, bunun dışında kalan segment sayısını ve sap, takım tutucu veya koni tarafından engellenen segment sayısını, her birinin ilk yeriyle birlikte verir. **Max tilt** değerini artırın, Axis5 kullanın, takım tutucusundan daha uzağa erişen bir alet kullanın veya bu kenarları başka bir bağlamada kırın.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

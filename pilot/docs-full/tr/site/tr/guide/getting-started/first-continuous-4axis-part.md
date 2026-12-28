+++
title = "İlk sürekli 4 eksen programınız"
description = "Tormach 770MX ve microARC 4 üzerinde, ilerleme hareketleri sırasında A ekseninin döndüğü bir döner eksenli Rotary Parallel programını hazırlayın, post edin ve boş kesimle çalıştırın."
weight = 7
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu kılavuz, **microARC 4** döner tablalı bir **Tormach 770MX** üzerinde küçük bir işi baştan sona ele alır: yuvarlak bir çubuk boyunca bir Rotary Parallel pasosu. İş *sürekli* 4 eksendir: A ekseni operasyonun içinde döner ve bazı ilerleme hareketlerinde X, Y ve Z ile birlikte döner. A'nın her kesimden önce durduğu *indekslemeli* işleme için bkz. [İlk 4 eksen parçanız](@/guide/getting-started/first-4axis-part.md).

**Bu programla bir çubuk kesmeden önce boş kesim yapın.** Kılavuz, PathPilot simülatöründe bir çalıştırmayı ve aynada çubuk yokken bir boş kesimi, ancak ondan sonra bir kesimi ele alır. Bu iki çalıştırma, sürekli bir programın önce kanıtlaması gereken şeyi kanıtlar: kumandanın A sözcüklerini, `G93` ilerlemelerini ve `G94` moduna dönüşü post işlemcinin yazdığı gibi okuduğunu.

Çubuk, modelin ötesinde aynanın çenelerinin içine doğru devam eder. Bu nedenle döner eksenli Rotary Parallel, modelin ayna tarafındaki uç yüzünü işlemeden bırakır: bu uç yüz boyunca aşağı inen bir paso, çubuğu boydan boya ayıran bir kesim olurdu. Bkz. [Ayna tarafındaki uç yüz](#the-chuck-side-end-face).

`tormach.cps` dosyasının sürekli çıktısı, PathPilot simülatöründeki dört test hareketine dayanarak yazıldı. Henüz simülatörde veya bir makinede eksiksiz bir program çalıştırılmadı.

`tormach-770mx-microarc4.mch` tezgah dosyasına ve `tormach.cps` post dosyasına ihtiyacınız var. İkisi de CamCraft ile birlikte, `Tormach 770MX + microARC 4` tezgahı ve `Tormach PathPilot` postu olarak gelir.

Depodaki yardımcı dosyalar:

- `examples/first-continuous-4axis-part.camproj`: tamamlanmış proje.
- `examples/models/first-continuous-4axis-part.obj`: model.
- `examples/first-continuous-4axis-part.nc`: projenin post ettiği program. Bu sayfadaki her G kodu alıntısı bu dosyadan kopyalanmıştır.

Projeyi uygulamada **Open** ile açın veya [komut satırından](@/guide/automate/cli.md) post edin:

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Bu adım adım anlatımda ayna, tablanın sol tarafına yerleştirilir. Sağ taraftaki bir döner tabla için bkz. [Tablanın sağ tarafındaki döner tabla](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## İş ve çubuğun nasıl tutulduğu

Ham parça, microARC 4 aynasında çenelerden 2 in dışarıda duran 3/4 in yuvarlak çubuktur. Model, çubuğun serbest ucunda, 0.680 in çapında ve 1.25 in uzunluğunda düz bir silindirdir. Tek bir operasyon, 1/8 in bilye frezesiyle yapılan döner eksenli bir Rotary Parallel pasosu, modelin finiş işlemesini yapar.

![Aynadaki çubuğun yandan ve uçtan görünümleri: serbest uç yüzünde G54 X0, A merkez çizgisinde Y0 ve Z0 ve kesik çizgili ana hat olarak model.](../../../guide-pictures/first-continuous-4axis-setup.svg)

microARC 4, X etrafında döndüğü için çubuk ekseni X eksenidir. İş parçası sıfır noktası G54, çubuğun serbest ucunda, A merkez çizgisi üzerindedir.

## Tezgah, post işlemci ve birim

1. **Makineyi yerleştirin.** Tarayıcıda **Machine** satırına tıklayın. **Library** listesinden `Tormach 770MX + microARC 4` seçeneğini seçin.
2. **Post işlemciyi seçin.** Tarayıcıda **Post** satırına tıklayın ve listeden `Tormach PathPilot` öğesini seçin.
3. **Birimi ayarlayın.** Aynı sayfadaki **Program units** satırında **Inches** seçeneğini seçin. Bu program `G20` ile başlar.

Makine dosyası A ekseni hakkında dört şey belirtir. Bir programa güvenmeden önce her birini makinenizle karşılaştırın:

| Makine dosyasında | Değer | Nerede kullanılır |
|---|---|---|
| X etrafında A döner ekseni | `axis` 1, 0, 0 | Operasyonun modelden uydurduğu eksen bu doğru üzerinde olmalıdır. Post edilen harf A'dır. |
| A hareket mesafesi | Belirtilmemiş | Ürünle gelen dosya, sürekli A saymasına izin verir. Makine kontrolü veya post işlemci için hiçbir A konum sınırı sağlamaz. |
| `nose_to_axis` | 10.6 (inç) | [İndeksleme dönme alanı kontrolü](@/guide/multi-axis/checks.md). Bu, Z hareket mesafesinin en üstündeyken mil burnundan A merkez çizgisine olan katalog mesafesidir. |
| A `max_normal_speed` | 360 (derece/dakika) | Post işlemci, A'nın her dönüşünü bu hızla sınırlar. A hızı olmayan bir makine dosyası reddedilir. |

Dakikada 360 derecelik A hızı, PathPilot simülatörünün test hareketlerinde çalıştırdığı hızdır. Tormach'ın verdiği bir değer değildir. A hareket mesafesi hem ürünle gelen dosyada hem de bu örnek projede belirtilmemiştir. Bu, PathPilot'un ayarlarını veya makinenin kablolarını ve bağlama aparatlarını doğrulamaz. Makinenizin değerleri farklıysa makine dosyasının bir kopyasını düzenleyin: bkz. [Makine türleri](@/guide/check-and-post/machines.md).

## Model, ham parça ve iş parçası sıfır noktası

1. **Modeli içe aktarın.** **File** > **Import model…** komutunu seçin ve `examples/models/first-continuous-4axis-part.obj` dosyasını seçin. OBJ dosyasında birim yoktur ve CamCraft dosyadaki sayıları milimetre olarak okur. Modelin ekseni X eksenidir. Serbest ucu X 0 konumundadır ve eksen Y 0, Z 0 noktasından geçer.
2. **Ham parçayı ayarlayın.** **Setup** grubunun menüsünü açın (düğmelerin altındaki adına tıklayın) ve {{ <icon name="tree-stock" /> }} **Stock** öğesini seçin. **Box** ve **Fixed size** seçeneklerini seçin. **Length (X)** için 2, **Width (Y)** için 0.75 ve **Height (Z)** için 0.75 yazın, ardından **Position and rotation** altında **X center** için -1, **Y center** için 0 ve **Z bottom** için -0.375 girin. Her değer, alanından çıktığınızda uygulanır. Kutu, çubuğun çenelerin dışında kalan 2 in'lik bölümüdür. Cylinder tipi bir ham parça her zaman Z boyunca durur, bu nedenle X boyunca uzanan bir çubuk olamaz.
3. **İş parçası sıfır noktasını kontrol edin.** {{ <icon name="tree-wcs" /> }} **Origin** öğesine tıklayın. **X origin**, **Y origin** ve **Z origin** değerlerini 0 olarak bırakın.

CamCraft'a döner eksenin nerede olduğunu siz bildirmezsiniz. Döner eksenli bir operasyon, dönme eksenini modelden hesaplayarak bulur ve bu eksen, makinenin A ekseninin doğrusu üzerinde olmalıdır. Post işlemci daha sonra her noktayı iş parçası sıfır noktası etrafında döndürür. Bu nedenle G54 Y0 ve Z0, tablanın etrafında döndüğü doğru üzerinde olmalıdır. Makinede:

- G54 X0 noktasını çubuğun serbest uç yüzeyine ayarlayın.
- A merkez çizgisini Y'de bulun: aynadaki yuvarlak bir çubuğun iki yanını komparatörle ölçün ve orta noktayı alın. G54 Y0'ı orada ayarlayın.
- A merkez çizgisini Z'de bulun: çubuğun tepesine dokunun ve yarıçapını, yani 0.375 in değerini çıkarın. G54 Z0'ı orada ayarlayın. Z0, çubuğun tepesi değil, merkezidir.
- Kontrol edin: A'yı 180 derece döndürün ve çubuğu yeniden komparatörle ölçün. İki okuma farklıysa çubuk aynada salgılı dönüyordur ve farkın yarısı merkez çizginizin hatasıdır.
- A'yı istediğiniz konumda 0 olarak ayarlayın. Bu işte belirli bir açı gerektiren bir unsur yoktur, ancak programın ilk A hareketi mutlaktır.

## Alet

1/8 in'lik bir bilye frezesi kullanın. Yuvarlatılmış ucu, pasonun radyal temas noktalarını izler. Rotary Parallel, düz bir parmak freze veya bull-nose bir aletle de planlama yapar, ancak böyle bir program henüz post işlemden geçirilemez: geride bıraktığı ham parça ölçülmez. Kesmek istediğiniz bir parça için bilye frezesini kullanın.

{{ <icon name="tools" /> }} **Tools** öğesine, ardından **New...** ve **New tool…** öğelerine tıklayın. **Type** alanını **Ball nose** olarak ayarlayın ve şu değerleri yazın:

| Alan | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| İlerleme (in/min) | 8 |

**Add tool** düğmesini seçin. Bu projedeki devir ve ilerleme hızı değerleri örneğin sayılarıdır. Bunlar makineniz, aletiniz veya malzemeniz için bir öneri değildir.

Alet serbest uçtaki alın yüzü boyunca A merkez çizgisine kadar indiği için kesme ağzı, çubuğun 0.375 in'lik yarıçapından daha uzundur. Bkz. [Kontrol edin](#check-it).

## Operasyon

Şeridin **Multi-axis** grubundan bir {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** ekleyin. **Tool** ayarını bilye frezesi olan `BN 1/8` olarak, **Source** ayarını ise `first-continuous-4axis-part` modeli olarak belirleyin. **Rename** düğmesine tıklayın, `Journal` yazın ve **Apply name** seçeneğini seçin. Ardından şu değerleri ayarlayın:

| Sekme | Ayar | Değer |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (**Auto** seçeneğini kapatın) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | açık |

{{ <icon name="act-generate" /> }} **Generate** öğesine tıklayın.

Aşağıdaki maddeler sayıları açıklar:

- **Güvenlik mesafesi bir yarıçaptır.** Rotary Parallel, **Clearance Z** değerini çubuğun ekseninden olan uzaklık olarak okur. 0.875 in, çubuğun dış yüzeyinin 1/2 in dışındadır. A iki paso arasında dönmeden önce alet bu yarıçapa kadar dışarı çıkar.
- **Üst ve alt değerleri çubuğun tamamını kapsar.** **Bottom Z**, aletin çubuğa, çubuk durduğu konumdayken dokunduğu en alçak noktadır. -0.375 değerinde pasolar çubuğun tüm çevresini dolaşır. Eksenin üstündeki bir Bottom Z, kesimi çubuğun üst yayıyla sınırlı tutar.
- **Tolerans ve yanal adım kabadır.** İlk çalıştırma için programı kısa tutarlar (2871 satır). İyi bir yüzey vermezler.

Aşağıdaki maddeler diğer sürekli operasyonların farklarını belirtir:

- **Rotary Contour**, kendi ekseni üzerinde dik duran bir çubuğun çevresinde halkalar halinde kesim yapar. X boyunca uzanan bir çubuğu reddeder ve Rotary Parallel operasyonunu gösterir.
- **Rotary Offset**, çubuğun çevresinde halkalar halinde kaba işleme yapar. Kesim yapılan her seviye A'nın iki tur dönmesini gerektirir. Programla birlikte gelen makine dosyası artık sürekli A sayımına izin verir; bu nedenle önceki -360..360 hareket mesafesi reddi artık geçerli değildir. Bu kılavuz, finiş paso için Rotary Parallel kullanır. Burada Rotary Offset ile yapılmış hiçbir makine çalıştırması ortaya konmamıştır.
- Hiçbir operasyon bir çizimi (yazı veya yiv dizisi) bir silindirin çevresine sarmaz. Bkz. [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Kontrol edin

{{ <icon name="act-show-paths" /> }} **Paths** öğesine tıklayın ve takım yoluna bakın. Aşağıdaki resim, post işlemden geçirilmiş programın her hareketini gösterir; X çubuk boyunca, A açısı ise sayfada yukarı doğrudur.

![Programın açılmış halde gösterilen her hareketi: çubuk boyunca tek bir A açısında ilerleyen, serbest uçtaki alın yüzünde A'yı döndüren ve başka bir açıda geri dönen ilerleme pasoları ile ayna tarafındaki uçta hızlı hareketler.](../../../guide-pictures/first-continuous-4axis-paths.svg)

İlerleme hareketleri çubuk boyunca pasolar oluşturur. Bir paso, tek bir A açısında çubuk boyunca ilerler. Serbest uçta modelin ucunu geçer, alın yüzü üzerinde A'yı döndürür ve başka bir açıda geri döner. Ayna tarafındaki uçta alet X-1.25 konumunda durur, güvenlik mesafesi yarıçapına çıkar, orada A'yı küçük adımlarla hızlı hareketlerle döndürür ve tekrar içeri gelir.

**Serbest uçtaki alın yüzü.** Serbest uçta pasolar modelin 1/16 in (alet yarıçapı) ötesine geçer ve alet orada alın yüzü boyunca A merkez çizgisine kadar iner: programda Z değeri 0'ın altında olan, X0.0625 konumunda ilerleme hareketleri vardır. Ham parça X0'da bittiği için bu boş kesimdir.

<a id="the-chuck-side-end-face"></a>

### Ayna tarafındaki uçta alın yüzü

Ayna tarafındaki uçta ham parça, modelin 3/4 in ötesine, çenelerin içine doğru devam eder. O alın yüzü boyunca aşağı inen bir paso, çubuğun dış yüzeyinden merkezine kadar 1/8 in genişliğinde bir kanal olurdu ve parça çubuktan koparak ayrılırdı. Rotary Parallel ham parçayı okur ve o alın yüzünü işlemeden bırakır. Programda X-1.25'in ötesine geçen hiçbir ilerleme hareketi yoktur ve X-1.25 konumunda alet model yarıçapında kalır. Operasyon bunu bir notta, milimetre cinsinden belirtir:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Kural şudur. Ham parçanın, modelin bir ucunun ötesine bir alet çapından fazla devam ettiği yerde, bilyenin merkezi modelin o ucunu geçmez. Bilyenin yarısı ucu geçer ve orada model yüzeyinden daha derine kesim yapmaz. Ham parça modelle birlikte bitiyorsa veya bir alet çapı ya da daha az devam ediyorsa, alın yüzünde serbest uçta olduğu gibi merkez çizgisine kadar kesim yapılır.

Operasyonun ikinci bir notu vardır. Not, pasoların çubuğun tüm çevresini dolaştığını, bu nedenle makinenin parçayı A'da tam bir tur döndürmesi gerektiğini söyler:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft yalnızca sizin ayarladığınız ham parçayı bilir. Ham parçayı, çubuğun çenelerin dışında kalan bölümü kadar uzun yapın. Ham parça modelin bittiği yerde biterse CamCraft orada boşluk olduğunu kabul eder ve program çubuğu boydan boya kesim yaparak koparır.

Post işlem yaptığınızda CamCraft şu kontrolleri de çalıştırır:

- **Makine kontrolü.** Bir makine dosyası A hareket mesafesi belirtiyorsa, her A açısı bu mesafe içinde olmalıdır. Programla birlikte gelen dosya ve bu örnek A hareket mesafesi belirtmez, bu nedenle bu kontrol A için hiçbir konum sınırı sağlamaz.
- **Radyal kontrol.** Operasyon oluşturulduğunda kesici, modele istenmeyen dalmalar (gouge) açısından modele göre kontrol edilir.

Ham parça görünümü, parça dönerken malzeme kaldırmayı gösterebilir. Ham parça değerlendirmesi, döner eksenli bir programı değerlendirmez. {{ <icon name="act-simulate" /> }} **Simulate** ile alınan bir görüntü, istenmeyen dalma (gouge) kontrolü değildir. **Deviate** ve post sonucu, ham parçanın değerlendirilmediğini bildirir. Post sonucu şöyle başlar:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Bu, ham parçanın değerlendirilmediğini belirten bir ifadedir. Kontrolün geçildiği anlamına gelmez. Program yine de post işlemden geçer. Bkz. [Kontroller](@/guide/multi-axis/checks.md).

## Programı post edin

{{ <icon name="act-post" /> }} **Post** öğesine tıklayın ve `first-continuous-4axis-part.nc` dosyasını kaydedin. Program, indeksli bir program gibi başlar: Z hareket mesafesinin en üstüne gider ve A kendi satırında ilk açısına gider.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

İlk A hareketinden sonra Z, A merkez çizgisinden olan uzaklıktır. İlk paso Z0.3399 konumunda, yani model yarıçapındadır. A'yı döndürmeyen bir hareket sıradan bir `G94` hareketidir: F kelimesi dakikada inç cinsindendir.

### A'yı X, Y ve Z ile birlikte döndüren hareket: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Post işlemci, A'yı X, Y veya Z ile birlikte döndüren ilk ilerleme hareketinde `G93` yazar. `G93` ters zaman ilerlemesidir: F kelimesi bir hız değildir. 1 sayısının, hareketin dakika cinsinden süresine bölümüdür ve her `G93` satırının kendi F kelimesi vardır.

- `F7.347`, 1.089 in'lik bir hareket için 1/7.347 dakika, yaklaşık 8.2 saniyedir. Bu, operasyonun 8 in/min ilerleme hızıdır.
- Kısa bir hareketin F kelimesi büyüktür. `F812.641`, 0.07 saniyelik bir harekettir. `G93` modunda büyük bir F kelimesi yüksek hız demek değildir.

Post, PathPilot simülatörünün diğer modda yaptığı şey nedeniyle `G93` kullanır. `G94` modunda `G1 X4 A180 F20` 12 saniye sürdü: kumanda F değerini yalnızca X, Y, Z mesafesine uyguladı ve A aynı süre içinde birlikte hareket etti (Hub okuması 2). Bu durumda, X, Y, Z mesafesi küçük ve A dönüşü büyük olan bir hareket, A eksenini kısa mesafenin izin verdiği kadar hızlı döndürür. `G93` ile post her hareketin süresini belirtir. Simülatör `G93` kodunu kabul etti ve `G93 G1 X4 A180 F5` tümcesini 12 saniyede çalıştırdı; bu 1/5 dakikadır (Hub okuması 3).

### A hız üst sınırı ve yalnızca A'yı döndüren hareket

Post her harekete iki süreden uzun olanını verir: aletin operasyonun ilerleme hızıyla kendi yolu boyunca gitme süresi ve A'nın makine dosyasındaki A hızıyla dönme süresi. Yol uzunluğu sınır değeri, yuvarlanmış XYZ ve A sözcükleri arasında parçaya göre oluşan eğri yörüngeyi de içerir. Yuvarlama bir hareketi daha hızlı değil, daha yavaş yapar.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Bu hareketler, yolun kısa ve A dönüşünün büyük olduğu serbest uçtaki alın yüzeyindedir. Süreyi A hızı belirler: A186.086'dan A183.75'e 2.336 derecedir ve 2.336 x 154.109 dakikada 360 derece eder.
- `G93` ilerlemesi olmayan bir hareketten önce `G94` kendi satırında yer alır.
- `G1 A182.334 F360` yalnızca A'yı döndürür. `G94` modunda kalır ve F sözcüğü dakikada derece cinsindendir: simülatörde `G1 A180 F360` 30 saniye sürdü (Hub okuması 4).
- `G93`, A'yı X, Y veya Z ile birlikte döndüren bir sonraki harekette yer alır.

### A saymaya devam eder

Aynı alıntı 180 dereceden geçer: A182.334, A180, A178.582. Post, 180'den önceki açı için A-177.666 yazmaz. Simülatörde A350 konumundan `G1 A10 F360` hareketi A'yı 340 derece geriye döndürdü ve 10'da durdu (Hub okuması 1): PathPilot A'yı düz bir derece sayısı olarak okur. 360'ta başa sarmaz ve kısa yoldan gitmez. Bu nedenle her A sözcüğü bir öncekine en yakın açıdır ve sayım 180'i ve 360'ı geçerek devam eder.

![Programın her satırındaki A sözcüğü: -85.741 ile 265.687 derece arasında kalır; grafik ölçeği bir makine sınırı değildir ve G93 modundaki satırlar aşağıda işaretlenmiştir.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Bu programda A, -85.741 ile 265.687 derece arasında kalır. Özel bir makine dosyasındaki bir sınırı aşarak dönen program reddedilir. Birlikte gelen dosyada böyle bir A sınırı yoktur. Post, bir operasyonun içinde geri sarma hareketi yazmaz.

### Operasyonun sonu

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

Son hızlı hareketten önce `G94` geri gelir, böylece hiçbir operasyon `G93` modunda bitmez. Program, Z eksen hareket mesafesinin en üstünde ve A son açısı olan 265.686'da iken sona erer. Daha uzun bir programın sonraki operasyonu Z'yi kaldırır ve -180 ile 180 arasındaki kendi ilk A değerini belirtir.

<a id="what-the-post-refuses"></a>

## Post işlemcinin reddettikleri

`tormach.cps` şu durumları, ret iletisinde durumu adıyla belirterek reddeder ve hiçbir dosya yazmaz:

| Durum | Ret mesajında geçen ifade |
|---|---|
| A bir operasyonun içinde değişiyor, ancak makine dosyası bir A hızı belirtmiyor | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A, özel bir makine dosyasında belirtilen A eksen hareket mesafesini aşarak dönüyor | `A counts on through 360 (PathPilot does not roll A over)` |
| A'yı döndürecek bir yay, hazır döngü veya tarama sistemi hareketi | `the post writes a turning A on straight G0 / G1 moves only` |
| A'yı, post'un bilmediği bir başlangıç noktasından döndüren hareket | `its path and time cannot be judged` |
| A'yı döndüren ve yolunda kalacak kadar ince bölünemeyen hareket | `still bows` |
| X etrafında dönen bir A ekseninin yapamayacağı bir eğme (B veya C yönünde yatma) | `the A axis about X cannot reach it` |

Sondan bir önceki satır, iki nokta arasındaki yolla ilgilidir. Makine, A dönerken X, Y ve Z'yi düz bir çizgide hareket ettirir; bu nedenle alet parça üzerinde düz gitmez. Post, bu tür her hareketi hata 0.0002 in değerinin altına inene kadar daha kısa hareketlere böler. Programda çok sayıda kısa `G93` satırı olmasının nedeni budur.

Bir ret, projenizde bir hata olduğu anlamına gelmez. Post'un bu durum için güvenli bir program yazamadığını bildirir. Bkz. [Bir reddi okumak](@/guide/reference/refusals.md).

## PathPilot simülatöründe doğrulayın

Programı makineden önce bir PathPilot simülatöründe çalıştırın. Tormach'ın PathPilot HUB ortamında bir 770MX simülatörü vardır.

1. Bir 770MX simülatörü başlatın. PathPilot ayarlarında 4. ekseni açın. Dört deneme hareketi PathPilot v2.14.4 ve `4" 4th Axis` 4. eksen tipiyle çalıştırıldı. Makine için izlenecek adımlar Tormach'ın microARC 4 belgelerinde verilmiştir.
2. Alet tablosuna T1'i bir uzunlukla birlikte girin.
3. G54'ü programa yer kalacak şekilde ayarlayın: Z0, A merkez çizgisidir ve alet Z0.875'ten Z0'ın biraz altına kadar iner.
4. `first-continuous-4axis-part.nc` dosyasını yükleyin ve çalıştırın.

Şu noktaları kontrol edin. Bir sonucu bildirmek için CamCraft ve PathPilot sürümlerini, kullanılan programı ve gözlemlediklerinizi içeren yeni bir issue açın:

- Program, `G93` veya `G94` satırında hata vermeden yüklenir ve `M30` koduna kadar çalışır.
- A konumu 2686. satırda 180'dir. Ondan önceki satırlarda A 183.75 ve 182.334'tür. Sonraki satırlarda 178.582 ve 176.25'e iner. 0'dan geçmez.
- A konumu -85.741 ile 265.687 arasında kalır.
- Satır 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, yaklaşık 8 saniye sürer.
- Programdan sonra kumanda `G94` modundadır.

## Makinede: tek tümce, ardından boş kesim

Simülatör aynanızı, alet uzunluğunuzu veya tablanızın döndüğü yönü göstermez. İş parçası sıfır noktasını yukarıdaki gibi, çubuk aynadayken ayarlayın. Sonra çubuğu çıkarın ve şu adımları sırayla uygulayın.

1. **A yönünü kontrol edin.** Yalnızca bu adım için aynaya bir çubuk veya bir gösterge ucu takın. MDI'da, alet iyice uzaktayken A0 konumundan `G0 A90` komutunu çalıştırın. Size bakan taraf (ön taraf) üste gelmelidir. Arka taraf yukarı gelirse durun: yön bu post için terstir. Programı çalıştırmayın.
2. **Aynayı boşaltın.** Program X-1.25'e gider ve çeneler X-2'dedir. Alet çubuğun yarıçapındayken, pens somununun o X konumunda ayna gövdesine ve çenelere değmeden geçtiğinden emin olun.
3. **G30 konumunuzu bilin.** Alet değişimi kayıtlı G30 konumuna gider ve A orada dönebilir. Kayıtlı G30 Z değerini eksen hareket mesafesinin en üstünde tutun.
4. **Başlangıcı tek tümce modunda çalıştırın.** İlerleme ve hızlı hareket override değerlerini düşük ayarlayın. İlk `G93` satırına (255. satır) kadar satırları adım adım ilerletin. `G53 G0 Z0` tümcesinin `G0 A44.604` öncesinde Z'yi kaldırdığını ve iki paso arasındaki her hızlı hareketin Z0.875'te olduğunu gözleyin.
5. **Tüm programı boş kesimde çalıştırın.** Bir eliniz ilerleme durdurmada (feed hold) olacak şekilde aynayı boş ve override değerlerini düşük tutun. 2686. satır yakınında A konumunun sıçrama olmadan 180'den geçtiğini gözleyin.
6. **Yalnızca başarılı bir boş kesimden sonra kesim yapın.** Yukarıdaki adımlardan biri anlatıldığı gibi gerçekleşmediyse durun: bu program için aynaya çubuk takmayın.

Her adım anlatıldığı gibi gerçekleşirse makineniz sürekli A hareketini, `G93` ve `G94` kodlarını post'un yazdığı şekilde okuyor demektir. Lütfen PathPilot sürümünü ve sonucu, CamCraft sürümü ve kullanılan programla birlikte yeni bir issue içinde kaydedin.

## Çubukta kesim yapmadan önce

Program ayna tarafındaki alın yüzeyini işlemeden bırakır, bu nedenle çubuğu kesip ayırmaz. Henüz hiçbir eksiksiz sürekli programla bir makinede kesim yapılmadı. Şu noktaların sorumluluğu sizde kalır:

- Projedeki ham parça, aynadaki çubuk olmalıdır: 3/4 in çapında, çenelerden 2 in dışarıda ve serbest ucu G54 X0'da. Daha uzun veya daha kalın bir çubuk kullanırsanız ham parçayı değiştirin ve yeniden oluşturun.
- Paso, çubuğun yarıçapından tek kesimde 0.035 in alır. X-1.25'ten başlayan bir paso, çubuğun dış kabuğuna dalma ile başlar.
- Devir hızı ve ilerleme değerleri örneğe ait sayılardır. Bunlar bir öneri değildir.
- İlk kesimi düşük override değerleriyle ve bir eliniz ilerleme durdurmada (feed hold) olacak şekilde çalıştırın.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

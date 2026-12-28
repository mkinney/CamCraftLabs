+++
title = "İlk 4 eksenli parçanız"
description = "Tormach 770MX ve microARC 4 ile yuvarlak bir çubukta, her seferinde indekslenmiş tek bir yüz (3+1) işleyerek dört düzlük ve bir enine yiv için kesim yapın."
weight = 6
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu kılavuzda, **microARC 4** döner tablalı bir **Tormach 770MX** üzerinde küçük bir parça baştan sona yapılır: dört yüzünün her birinde bir düzlük ve bunlardan birinde bir enine yiv bulunan yuvarlak bir çubuk. İş *indekslenmiş* olarak yapılır; buna 3+1 de denir: A ekseni çubuğu bir açıya döndürüp durur, ardından sıradan bir 3 eksenli kesim yapılır. A ekseni kesim sırasında hiçbir zaman dönmez.

`tormach-770mx-microarc4.mch` tezgah dosyasına ve `tormach.cps` post dosyasına ihtiyacınız var. İkisi de CamCraft ile birlikte, `Tormach 770MX + microARC 4` tezgahı ve `Tormach PathPilot` postu olarak gelir.

Depodaki yardımcı dosyalar:

- `examples/first-4axis-part.camproj`: tamamlanmış proje.
- `examples/models/first-4axis-part.obj`: bitmiş parçanın modeli.
- `examples/first-4axis-part.nc`: projenin post ettiği program. Bu sayfadaki her G-code alıntısı bu dosyadan kopyalanmıştır.

Projeyi uygulamada **Open** ile açın veya [komut satırından](@/guide/automate/cli.md) post edin:

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

A ekseninin kesim sırasında döndüğü sürekli 4 eksenli işleme farklı bir iştir ve burada adım adım anlatılmaz. `tormach.cps` bunu post eder. PathPilot simülatöründe elle yazılmış dört hareket testi kumanda davranışını doğrular. Post edilen sürekli programın yine de bir simülatör çalıştırmasına ve bir donanım denetimine ihtiyacı vardır. Bkz. [İlk sürekli 4 eksenli programınız](@/guide/getting-started/first-continuous-4axis-part.md), [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md) ve aşağıdaki [Postun reddettikleri](#what-the-post-refuses).

Bu adım adım anlatımda ayna, tablanın sol tarafına yerleştirilir. Sağ taraftaki bir döner tabla için bkz. [Tablanın sağ tarafındaki döner tabla](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Parça ve nasıl tutulduğu

Ham parça, 3/4 in çapında, en az 2.5 in uzunluğunda, 6061 alüminyumdan yuvarlak bir çubuktur. Onu microARC 4 aynasında, çenelerden 1.5 in dışarıda kalacak şekilde bağlayın. Her kesim sığdır, bu nedenle ilk çalıştırmanın riski küçüktür.

| Operasyon | İndeks | Araç | Kesim |
|---|---|---|---|
| A-90 düzlüğü | `G0 A-90` | T1, 1/4 in düz uçlu parmak freze | Çubuğun dış yüzeyinin 0.020 in altında bir düzlük |
| A0 düzlüğü | `G0 A0` | T1 | Üst yüzde, dış yüzeyin 0.015 in altında bir düzlük |
| A90 düzlüğü | `G0 A90` | T1 | A-90 karşısında, dış yüzeyin 0.018 in altında bir düzlük |
| A180 düzlüğü | `G0 A180` | T1 | A0 karşısında, dış yüzeyin 0.021 in altında bir düzlük |
| A0 enine yivi | `G0 A0` | T2, 1/8 in düz uçlu parmak freze | Üst düzlüğü enine geçen, 1/8 in genişliğinde, serbest uçtan 1/2 in uzakta, çubuğun dış yüzeyinin 0.030 in altında bir yiv |

Enine yiv, A0 konumunda üstte olan yüzü işaretler.

Her düzlüğün uçları yuvarlaktır, çünkü 1/4 in alet onu çubuk boyunca tek pasoda işler. Düzlüğün merkez çizgisinde her uç, alet merkezinin kat ettiği aralığın 0.125 in ötesine uzanır. `first-4axis-part.obj` modeli bu yuvarlak uçları içerir.

CamCraft her açı için ayrı bir bağlama oluşturmaz. Tek bir bağlama beş operasyonun tümünü içerir ve her operasyon kendi indeksini taşır. Bu sayfanın dayandığı kurallar için [İndeksli işleme](@/guide/multi-axis/indexed.md) bölümüne bakın.

## Tezgah, post işlemci ve birim

1. **Tezgahı yükleyin.** Tarayıcıda **Machine** satırına tıklayın. **Library** listesinden `Tormach 770MX + microARC 4` öğesini seçin. Tezgah hemen yüklenir. Tezgah dosyası, X etrafında dönen ve eksen hareket sınırı olmayan, A adlı bir döner eksen belirtir (PathPilot, A eksenini yazılım sınırı olmayan sürekli eksen olarak ele alır). Dosya ayrıca `nose_to_axis` değerini 10.6 olarak belirtir (inç; Z en üstteyken mil burnundan A merkez çizgisine). [İndeksleme savrulması denetimi](@/guide/multi-axis/checks.md) bu sayıyı kullanır.
2. **Post işlemciyi seçin.** Tarayıcıda **Post** satırına tıklayın ve listeden `Tormach PathPilot` öğesini seçin.
3. **Birimi ayarlayın.** Aynı sayfadaki **Program units** satırında **Inches** seçeneğini seçin. Belge birimi, post edilen programın da birimidir, bu nedenle bu program `G20` ile başlar.

## Model, ham parça ve iş parçası sıfır noktası

1. **Modeli içe aktarın.** **File** > **Import model…** komutunu seçin ve `examples/models/first-4axis-part.obj` dosyasını seçin. OBJ dosyasında birim yoktur ve CamCraft dosyadaki sayıları milimetre olarak okur. Stock (ham parça) sayfası model boyutunu gösterir: 1.5 x 0.75 x 0.75 in. Çubuk ekseni X eksenidir. Serbest uç X 0 konumundadır ve eksen Y 0, Z 0 noktasından geçer.
2. **Ham parçayı modele uydurun.** **Setup** grubunun menüsünü açın (düğmelerin altındaki grup adına tıklayın) ve {{ <icon name="tree-stock" /> }} **Stock** öğesini seçin. **Box** ve **Around the model** seçeneklerini seçin; **Add sides**, **Add top** ve **Add bottom** değerlerini 0 yapın. Her değer, alanından çıktığınızda uygulanır. Ham parça artık yuvarlak çubuğun içine sığdığı kutudur: **Length (X)** 1.5, **Width (Y)** 0.75 ve **Height (Z)** 0.75; (**Position and rotation** altında) **X center** -0.75, **Y center** 0 ve **Z bottom** -0.375. Cylinder tipi bir ham parça her zaman Z boyunca durur, bu nedenle X boyunca uzanan bir çubuk olamaz. Kutu, bu işte kesim yapılan dört yüzde çubuğa temas eder.
3. **İş parçası sıfır noktasını kontrol edin.** {{ <icon name="tree-wcs" /> }} **Origin** öğesine tıklayın. **X origin**, **Y origin** ve **Z origin** değerlerini 0 olarak bırakın. Böylece G54 iş parçası sıfır noktası, çubuğun serbest ucunda, A merkez çizgisi üzerinde olur.

İş parçası sıfır noktası A merkez çizgisi üzerinde olmalıdır. `tormach.cps` her indeksli kesimi döndürülmüş parçanın koordinat sisteminde yazar ve bu, yalnızca G54 Y0 ve Z0 parçanın etrafında döndüğü çizgi üzerinde olduğunda doğrudur. Tezgahta:

- G54 X0 noktasını çubuğun serbest uç yüzeyine ayarlayın.
- G54 Y0 noktasını merkez çizgisine ayarlayın: çubuğun iki yanını komparatörle ölçün ve ortasını alın.
- G54 Z0 noktasını merkez çizgisine ayarlayın: çubuğun üstüne dokundurun ve yarıçapı, yani 0.375 in değerini çıkarın. Z0 çubuğun üstü değil, merkezidir.
- A0 konumunda çubuğun üstüne bir çizgi işaretleyin. Enine yiv kesimi o çizgiyi kesmelidir.

## Araçlar

{{ <icon name="tools" /> }} **Tools** öğesine, ardından **New...** ve **New tool…** öğelerine tıklayın. Düzenleyici bir parmak freze ile açılır. İki alet oluşturun:

| Alan | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| İlerleme (in/min) | 15 | 8 |

T1, 1/4 in düz uçlu bir parmak frezedir. Düz ucu, her sığ düzlüğü tek pasoda işler. T2, 1/8 in düz uçlu bir parmak frezedir. Çapı, enine yivin genişliğine eşittir. Yukarıdaki tabloda bulunan `EM 1/4` ve `EM 1/8` kayıtlı adlarını değiştirmeyin.

Her biri için **Add tool** seçeneğini seçin. Aletler liste sırasına göre T1 ve T2 olarak post edilir. Tezgahınızın alet tablosu başka numaralar kullanıyorsa her alette **Tool number** değerini ayarlayın (0, kullanılmayan bir sonraki numarayı alır). [Aletler ve alet kitaplıkları](@/guide/set-up/tools.md) bölümüne bakın.

## Beş operasyon

Her operasyon, şeridin **2D** grubundan bir {{ <icon name="op-slot" /> }} **Slot** operasyonudur: elle girilen iki nokta arasında tek bir düz paso. Aşağıdaki tabloların her satırı için:

1. Bir **Slot** ekleyin. **Tool** alanını ayarlayın ve **Source** alanını Stock (ham parça) olarak bırakın.
2. **Rename** düğmesine tıklayın, adı yazın ve **Apply name** seçeneğini seçin.
3. **Geometry** sekmesinde, **Manual** bölümüne iki ucu (**A X**, **A Y**, **B X**, **B Y**) ve **Slot width** değerini girin.
4. **Heights** sekmesinde üç yüksekliği ve **Stepdown** değerini ayarlayın. Her yükseklik için **From** alanını **Top of stock** (ham parçanın üstü) olarak ayarlayın ve **Offset** değerini girin.
5. **Heights** sekmesinde, indeksli bir yüz için **Tilted plane (3+2)** kutusunu işaretleyin ve **Tool axis A** ile **Tool axis B** değerlerini girin. **Plane origin X**, **Plane origin Y** ve **Plane origin Z** değerlerini 0 olarak bırakın: düzlem orijini bu durumda A merkez çizgisi üzerindedir. A0 konumundaki düzlük ve enine yiv için eğme gerekmez.
6. **Feeds** sekmesinde **Feed** ve **Plunge feed** değerlerini girin.
7. {{ <icon name="act-generate" /> }} **Generate** öğesine tıklayın.

Her operasyonun indeksi:

| Operasyon | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| A-90 düzlüğü | EM 1/4 | açık | -90 | 0 |
| A0 düzlüğü | EM 1/4 | kapalı | | |
| A90 düzlüğü | EM 1/4 | açık | 90 | 0 |
| A180 düzlüğü | EM 1/4 | açık | 0 | 180 |
| A0 enine yivi | EM 1/8 | kapalı | | |

Her operasyonun kesimi (inç):

| Operasyon | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| A-90 düzlüğü | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| A0 düzlüğü | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| A90 düzlüğü | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| A180 düzlüğü | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| A0 enine yivi | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Diğer ayarları varsayılan değerlerinde bırakın. Yeni bir operasyonda **Coolant** ayarı Flood durumundadır, bu nedenle program `M8` yazar.

Bu sayıları üç bilgi açıklar:

- **Ham parçanın üstü her yüzde aynıdır.** Eğik bir operasyon, yüksekliklerini düzlem orijininden itibaren alet ekseni boyunca ölçer. Düzlem orijini A merkez çizgisi üzerindedir ve ham parça kutusu onun üzerine ortalanmıştır, bu nedenle ham parçanın üstü dört yüzün tümünde merkez çizgisinden 0.375 in uzaktadır. Her düzlük farklı bir alt ofset değeri kullanır.
- **Yiv uçları eğik düzlemde girilir.** A-90, A90 ve A 0 B 180 için düzlemin X ekseni, tezgahın çubuk boyunca uzanan X eksenidir. O yüz için X aralığını kullanın ve her iki uçta Y değerini sıfır yapın.
- **Üstün karşısındaki yüz A 0, B 180 konumudur.** Sayfa, **Tool axis A** için yalnızca -90 ile 90 arasındaki değerleri kabul eder; `-90..90` dışındaki bir açı reddedilir, ret iletisi onu adıyla belirtir ve A 0, B 180 konumuna yönlendirir. O yüz için A 0 ve B 180 girin. Tezgah denetimi ve post işlemci bu konumu A180 olarak okur.

Eğik bir operasyon, elle girilen geometriyi veya bütün bir modeli kabul eder. Seçilmiş bir yüzü veya kenarı reddeder: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (eğik düzlem henüz seçilmiş bir ögeyi indeksleyemiyor; bunun yerine bütün bir model seçin). Bu parçada elle girilen yivlerin kullanılmasının nedeni budur.

<a id="check-it"></a>

## Kontrol edin

{{ <icon name="act-show-paths" /> }} **Paths** öğesine tıklayın ve her takım yoluna bakın: dört yüzün her biri boyunca bir paso ve üstte enine bir paso.

Post ettiğinizde CamCraft, indeksli program üzerinde şu denetimleri yapar:

- **Tezgah denetimi.** Her A açısı, tezgah dosyasının belirttiği eksen hareket mesafesi içinde olmalıdır.
- **İndeksleme savrulması.** Program her indekslemeden önce Z eksenini hareket mesafesinin en üstüne kaldırır. Denetim, A dönerken alet ucunun, ham parçanın ve parçanın süpürdüğü yarıçapın 5 mm payla dışında kaldığından emin olur. Tezgah dosyasındaki `nose_to_axis` değerini kullanır. Aynanızı veya çenelerini bilmez. Ayrıca G54 noktasının A merkez çizgisine göre nerede olduğunu bilmesi gerekir. Bağlamanın **Machine** satırına tıklayın ve **This setup states its WCS origin from the rotary pivot** kutusunu işaretleyin. X, Y ve Z 0 ile başlar: bu işte G54 Y0 Z0 A merkez çizgisi üzerindedir, bu nedenle bu değerleri değiştirmeyin. Bu işaret olmadan post işlemi reddedilir (`rotary pivot not stated`).
- **Sap ve takım tutucu.** Aletin sapı ve takım tutucusu, eğik hareketler boyunca ham parçaya ve parçaya göre denetlenir.

Ham parça görüntüsü, eğik aletin kaldırdığı malzemeyi gösterebilir. Ham parça değerlendirmesi eğik bir programı değerlendirmez. {{ <icon name="act-simulate" /> }} **Simulate** görüntüsü, aletin parçaya fazladan dalıp dalmadığının denetimi değildir. **Deviate** ve post sonucu, ham parçanın değerlendirilmediğini bildirir. Post sonucu şunu yazar:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Bu, ham parçanın değerlendirilmediğini belirten bir ifadedir. Denetimden geçildiği anlamına gelmez. Program yine de post edilir. Bu parça için doğrulama, aşağıda anlatılan PathPilot simülatörü ve boş kesimdir. [Denetimler](@/guide/multi-axis/checks.md) bölümüne bakın.

## Programı post edin

{{ <icon name="act-post" /> }} **Post** öğesine tıklayın ve `first-4axis-part.nc` dosyasını kaydedin. Durum satırı beş operasyonu bildirir ve "did not judge" (değerlendirmedi) uyarısını yineler. Her tümceye bir açıklama eklenmesi için önce Post sayfasında **Explain G-code (add a comment to each block)** kutusunu işaretleyin.

Program inç birimiyle başlar, T1 aletine geçer ve ilk indekslemeyi yapar:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Şu sırayla okuyun:

- **İndeksleme.** `G53 G0 Z0` Z eksenini hareket mesafesinin en üstüne kaldırır. Ardından `G0 A-90` döner tablayı döndürür; bu komut satırında tek başınadır. Hiçbir kesme hareketinde A sözcüğü yoktur.
- İlk indekslemeden önceki **iki not**, operatöre G54 noktasının nerede olması gerektiğini ve programın eksen kilitleme kodu yazmadığını bildirir. microARC 4 üzerinde eksen kilidi yoktur.
- **Kesim.** İndekslemeden sonra Z, merkez çizgisinden olan mesafedir. A-90 konumunda alet merkezi Z0.355 seviyesinde X-0.9'dan X-0.4'e gider. Çubuğun Z0.375 seviyesindeki dış yüzeyi ham parçanın üstüdür.
- Mil çalışmaya devam eder. Dört düzlük 6000 rpm'de T1 kullanır. Bunların arasında program hiç `M5`, yeni bir `S6000 M3` veya `M9` yazmaz. Z'yi hareket mesafesinin en üstüne yalnızca indeksleme kaldırır.

Her indeksleme, ilgili yüzü alete getirir. Her düzlüğün iki `G1` satırındaki X uç noktalarını ve Z yüksekliğini karşılaştırın. Her paso kendi yüzünün ortası boyunca ilerlediği için Y sıfırda kalır. A 0, B 180 duruşu A180 olarak post edilir.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Enine yiv T2'ye geçer. Alet değişimi `G30` ile başlar ve eksen sözcüğü içermeyen bir `G30`, A dahil her ekseni kayıtlı G30 konumuna götürür. Bu nedenle operasyon, alet değişiminden sonra indekslemesini yeniden belirtir:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Yiv, 0.010 in'lik adımlarla Z0.345 seviyesine iner ve program, Z hareket mesafesinin en üstündeyken sona erer. Sonda hiç `G30` ve A hareketi yazmaz. Son operasyon A0'dadır, bu yüzden tabla A0'da kalır:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## PathPilot simülatöründe doğrulayın

CamCraft'ın ham parça simülasyonu bu programı değerlendirmez; bu yüzden programı makineden önce bir PathPilot simülatöründe çalıştırın. Tormach'ın PathPilot HUB hizmetinde bir 770MX simülatörü vardır.

1. Bir 770MX simülatörü başlatın. PathPilot ayarlarında 4. eksen olarak microARC 4'ü seçin. Adımlar Tormach'ın microARC 4 belgelerinde verilmiştir.
2. T1 ve T2'yi, her biri için bir boy değeriyle alet tablosuna girin.
3. G54'ü programa yer kalacak şekilde ayarlayın: Z0 çubuğun merkezidir ve kesimler yaklaşık Z0.36 seviyesindedir.
4. `first-4axis-part.nc` dosyasını yükleyin ve çalıştırın.

Şu noktaları kontrol edin:

- Program hatasız yüklenir ve `M30` komutuna kadar çalışır.
- Şu sırayla beş indeksleme satırı vardır: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- Her indekslemeden önceki satır `G53 G0 Z0` satırıdır ve A dönerken Z hareket mesafesinin en üstündedir.
- A yalnızca kendi satırında döner. A konumu bir `G1` hareketi sırasında değişmez.
- Her A açısında düzlük, o yüze ait X aralığına ve Z yüksekliğine uyar.

## Makinede

Simülatör aynanızı, alet boylarınızı ve tablanızın döndüğü yönü göstermez. Şu adımları sırayla uygulayın:

1. **A yönünü kontrol edin.** MDI'da, alet iyice uzaktayken A0'dan `G0 A90` komutunu çalıştırın. Çubuğun size bakan tarafı (ön taraf) üste gelmelidir. Arka taraf yukarı gelirse durun: bu post için yön terstir. Programı çalıştırmayın.
2. **Pens somununu aynaya karşı kontrol edin.** A90 düzlüğü aynaya doğru en uzağa ulaşan düzlüktür. Onun alet merkezi Z0.357 seviyesinde X-1'e ulaşır. Somunun güvenlik mesafesini, çubuk çenelerden 1.5 in dışarıdayken bu konumda kontrol edin.
3. **Z'nin en üstünde dönme alanını kontrol edin.** Z'yi JOG ile en üste götürün (`G53 G0 Z0`) ve A'nın tam bir turu boyunca alet ucunun ve somunun çubuğa, aynaya ve çenelere değmeden geçtiğinden emin olun. İndeksleme dönme alanı kontrolü yalnızca ham parçayı ve parçayı bilir.
4. **G30 konumunuzu bilin.** Her alet değişimi kayıtlı G30 konumuna gider ve A orada dönebilir. Kayıtlı G30 Z değerini hareket mesafesinin en üstünde tutun ve kayıtlı A konumunda aletin parçaya değmeden geçtiğinden emin olun.
5. **Önce boş kesim yapın.** G54 Z'yi 1 in yukarı kaydırın ve programı düşük ilerleme ve hızlı hareket override değeriyle, tek tümce modunda çalıştırın. Her `G0 A` satırını izleyin.
6. **Kesim yapın.** Ardından G54 Z'yi eski yerine getirin ve parçayı kesin. Bir elinizi ilerleme durdurma (feed hold) düğmesinde tutun. X-0.68 in konumunda A-90 ve A90 düzlükleri arasında 0.712 in ölçün. X-0.35 in konumunda A0 ve A180 düzlükleri arasında 0.714 in ölçün.

<a id="what-the-post-refuses"></a>

## Post işlemcinin reddettikleri

`tormach.cps`, operasyonlar arasında A'yı indeksler. Kesim sırasında A'yı döndüren bir operasyonu da (sürekli 4 eksen, örneğin döner eksenli Rotary Parallel) post eder: A, 360'ı geçince de saymaya devam eder ve A'yı döndüren hareketler `G93` modunda çalışır. Şu durumları, durumu adıyla belirterek reddeder ve hiçbir dosya yazmaz:

| Durum | Ret mesajında geçen ifade |
|---|---|
| A bir operasyonun içinde değişiyor, ancak makine dosyası bir A hızı belirtmiyor | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A, A hareket mesafesini aşacak şekilde tek yönde dönmeye devam ediyor (A saymayı sürdürür, PathPilot değeri başa sarmaz) | `A counts on through 360` |
| X etrafında dönen bir A ekseninin yapamayacağı bir eğme (B veya C yönünde yatma) | `the A axis about X cannot reach it` |
| Makine dosyasındaki hareket mesafesinin dışında kalan bir A açısı | `is beyond the A axis travel` |
| İndekslemeli bir operasyonda yay | `arc on an indexed A` ... `the indexed frame posts lines only` |

microARC 4 için sürekli 4 eksen çıktısı desteklenir. PathPilot simülatöründeki elle yazılmış dört hareket testi, kumandanın davranışını doğrular. Post edilen sürekli programın yine de bir simülatör çalıştırmasına ve bir donanım kontrolüne ihtiyacı vardır. Sürekli bir programla kesim yapmadan önce onunla yavaşça boş kesim yapın.

İndekslemeli işlemenin bugünkü diğer sınırları:

- Delme operasyonu eğme kabul etmez, bu yüzden yan yüzdeki bir delik bir delme döngüsü değildir. Bkz. [İndekslemeli işleme](@/guide/multi-axis/indexed.md).
- Ham parça simülasyonu eğik bir programı değerlendirmez (yukarıya bakın).

## Eklenecek görseller

Arayüzün ekransız (headless) olarak görüntülenip yakalanması mümkündür. Şu kılavuz görsellerinin hâlâ yakalanması ve kontrol edilmesi gerekiyor:

- A merkez çizgisi üzerindeki çubuk, ham parça kutusu ve iş parçası sıfır noktası.
- Flat A90 için **Tilted plane (3+2)** işaretlenmiş durumdaki Heights sekmesi.
- **Paths** açıkken beş takım yolu.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Agie Classic Cut 2S işi için post alma

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

CamCraft nominal konturu, kaynak bildirimini ve parça betiğini doğrudan yazar. İş, sıfır erozyon adımıyla açılır. Soğuk iş kalıp çeliği (malzeme 0001), Berco Cut 0.25 mm tel ve Ra 0.30 µm hedef yüzey kalitesi ister. Herhangi bir kesim adımı atamadan önce, kurulu kumandada geçerli olan çalışma teknolojisini kontrol edin. Kumanda, ofsetleri ve düzeltme pasolarını hesaplar. CamCraft tel merkezi önizlemesi, 0.005 mm'lik temsilî bir perdahlama aralığı kullanır.

## Wire EDM çalışma alanından post alma

1. Ayar makinesi olarak **AGIECUT Classic 2S (template)** makinesini bağlayın. Makine düzenleyicisinde **EDM** bölümünü açın ve kimliği **AGIE_QN2**, rolü **rough**, tel çapı **0.25 mm** ve önizleme aralığı **0.005 mm** olan bir koşul ekleyin. Bu değişikliği bağlı makineye uygulayın. Post seçicide **Agie Wire EDM (AgieVision)** seçeneğini seçin.
2. Plan görünüşünde en fazla 350 × 250 mm olan, eksenlere hizalı dikdörtgen bir ham parça tanımlayın. 15, 20, 40 veya 80 mm'lik bir ham parça kalınlığı seçin. Ham parça ve iş parçası orijini birlikte bu açıklığa sığmalıdır. Kurulu iş parçası sıfır noktasını ve kullanılabilir eksen hareket mesafesini Agie Control kumandasında doğrulayın. CamCraft, belirtilmiş bir X veya Y hareket sınırı olan profilleri reddeder, çünkü önizlemesi yerleşik yolun tamamını bu sınıra göre kontrol edemez. İlk, döndürülmemiş iş parçası orijinini ham parçanın üst yüzeyine koyun. Bunun XY konumu işin koordinatlarını belirler.
3. Modellenmiş tek bir iş parçası kullanın ve bir **Wire Contour** oluşturun. Aynı ham parçadaki iki ila dokuz zımba için aşağıdaki **Tutulan zımbaları gruplama** bölümünü izleyin. Bir matris açıklığı için aşağıdaki **Matris açıklığı seçme** bölümünü izleyin. Tek plakadaki iki açıklık için aşağıdaki **Tek plakada iki matris açıklığını gruplama** bölümünü izleyin. Bir zımba için zımba modelinin tamamını seçin. Kenarları düz, cidarları dik ve uçları ham parça düzlemlerinde düz olan bir zımba kullanın. Açılı yüzeyler desteklenir. Nominal çokgenin çevresinde en az 0.4 mm ham parça bırakın. Dar açılı köşeler daha fazla ham parça gerektirebilir: post ayrıca iki ofset yüzey çizgisinin kesişimini ve telin o köşede süpürdüğü alanı kontrol eder. CamCraft her köşeyi, seçilen ham parça kalınlığı için ölçülmüş kaba ofsetle kontrol eder. Ham parça payı 0.125 mm'lik tel yarıçapını içerir. Bazı içe girintili konturlar desteklenir. Seçilen ham parça kalınlığının kaba ofseti nominal köşe noktasında 0.002 mm'den fazla bırakıyorsa dar bir iç köşe başarısız olur. Kısa segmentler ve birbirine yakın yüzeyler, komşu kaba yollar buluşabilecekse başarısız olur. Zımbanın, giriş yolunun tamamen fire tarafında kalmasına izin veren düz bir dış yüzeyi olmalıdır. Ek gövdeler, seçilmiş alt profiller, delikler ve kademeler reddedilir. 0.25 mm'lik bir tel ve **AGIE_QN2** koşulunu seçin. Çalışma düzlemlerini ham parçanın üst ve alt yüzeyine ayarlayın ve zımbanın nasıl tutulduğunu belirtin. Tutma ayarı, zımba serbest kaldığında desteklendiğini onaylar. Teli dik tutun. Konik kesim, dört eksen, tam boşaltma (burnout), açıkça tanımlanmış ince pasolar, tutma köprüleri ve bağlama aparatı modelleri desteklenmez.
4. Önceden delinmiş 2 mm'lik tel geçirme deliğinin merkezini fire bölgesine yerleştirin. Deliğin tamamı ham parçanın içinde olmalıdır. Düz bir yüzeyin iç kısmına, en az 3 mm giriş yolu ve girişin her iki yanında en az 3 mm düz yüzey olacak şekilde dik bir yaklaşmaya olanak bırakın. Operasyonu oluşturun.
5. **Post** öğesini açın, **One program** seçeneğini seçin ve genel post ayarlarını varsayılan değerlerinde bırakın. **Wire EDM technology** altında **Separation cut length (mm)** değerini **1.0** yapın. Kapalı bir konturda sıfır değeri ayırmayı belirtilmemiş bırakır ve postu engeller. Açık bir kesip ayırma için **Düz bir açık ayırma kesimi için post çıktısı alma** bölümüne bakın. Bu uzunluk, Agie Control kumandasının oluşturduğu ayırma segmenti için geçerlidir. Bunun konumunu, düzeltme pasolarını ve serbest bırakma sırasını kumandanın iş önizlemesinde kontrol edin. Üst klasörü ve `PUNCH40` gibi yeni bir **Job folder name** girin. Bir harfle başlayan, en fazla sekiz büyük harf veya rakam kullanın. Post, doğrulamadan sonra dizinin tamamını yayımlar. Önceki bir işi saklamak için yeni işe farklı bir ad verin.

### Matris açıklığı seçme

Bir boydan boya açıklığı, düzlemsel uç yüzeyleri ve dik cidarları olan, 20 mm kalınlığında, parça olarak saklanacak bir plaka kullanın. Diğer plaka kalınlıkları reddedilir: matris döngüsü kumandada yalnızca 20 mm için kontrol edildi. Wire Contour **Geometry** sekmesinde **Edges** seçeneğini seçin ve kenar çevresinin tamamını almak için açıklığın üst kenar çevresindeki bir kenara çift tıklayın veya bağlı kenarlarına tek tek Ctrl+tıklayın ya da Shift+tıklayın. Tel tarafını **Die** olarak ayarlayın ve bağlama düzeni serbest kalan göbeği tutuyorsa **Freed piece captured** ayarını yapın. CamCraft seçilen kenar çevresini plakanın tam yükseklikteki açıklığıyla karşılaştırır. Kör bir cep, bir dış kenar veya eksik bir kenar çevresi reddedilir.

Bir katı cismin (bir STEP modeli) yuvarlak köşeleri yay olarak yazılır. CamCraft, Wire Contour'un yaptığı gibi her yayı modelin ağından geri okur ve ISO nesnesi açıklığın teknik resmindeki aynı `G03` tümcelerine sahiptir. O zaman **Çizgi ve yaylardan oluşan bir DXF zincirinden matris boşluğu** koşulları geçerlidir. Yaylar yazılamazsa CamCraft fasetleri düz cidarlar olarak kullanır ve bir ret de yayların neden yazılmadığını söyler.

Düz cidarlardan oluşan bir açıklık dışbükey olmalıdır. Kumanda, matriste ofseti açıklığın içine doğru uygular, bu nedenle açıklığın her köşesi plakanın bir iç köşesidir. 20 mm satırının kaba ofseti (0.245 mm) nominal köşe noktasında 0.002 mm'den fazla bırakırsa her köşe başarısız olur. Dik açılı bir köşe başarısız olur. Bir ağın fasetleri, örnekteki yüzeylere bölünmüş uçlarda olduğu gibi, kaba köşelerini ayrı tutacak kadar uzunlarsa geçer. Her cidar ile ham parça kenarı arasında en az 0.4 mm plaka ve ham parça bırakın.

2 mm'lik tel geçirme deliğinin tamamını açıklığın içine yerleştirin. CamCraft, delikten en az 3 mm giriş yolu ve dik girişin her iki yanında en az 3 mm düz cidar bulunan en yakın düz cidara girer. Giriş noktası diğer her cidardan en az 0.4 mm uzakta kalır. ISO nesnesi nominal açıklığı girişten başlayarak saat yönünün tersine listeler ve ayar betiği matris tarafını (`c_die`) belirtir.

### Tek plakada iki matris açıklığını gruplama

Tam olarak iki boydan boya açıklığı olan, parça olarak saklanacak bir plaka, tek bir bağlama, 20 mm ham parça ve her iki operasyon için aynı **AGIE_QN2** tel koşulunu kullanın. Plaka tek model olmalı ve yerleştirilmiş teknik resim bulunmamalıdır. Her açıklık için bir **Wire Contour** oluşturun. Her açıklığın üst kenar çevresini seçin, o açıklığın içine kendi tel geçirme deliğini girin ve göbeği için tutmayı onaylayın. Her açıklık yukarıdaki **Matris açıklığı seçme** bölümünün kurallarını karşılamalıdır. İki kesim alanı arasında X veya Y boyunca boş bir plaka şeridi bırakın. Her çalışmanın kesim alanı açıklığı, tel geçirme deliğini, 3 mm'lik giriş yolunu, en uzaktaki kaba köşeyi ve 0.125 mm'lik tel yarıçapını içerir. Her iki operasyonu oluşturun ve adı en fazla yedi karakter olan yeni bir iş klasörüne post alın. CamCraft, tek grupta bir zımba ile bir matrisi, aynı açıklığın iki kez seçilmesini, başka sayıda açıklığı olan bir plakayı ve AGIE_BERCO_RA035 koşulunu reddeder.

İki açıklıklı özgün örneği proje kök dizininden çalıştırın.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

`DUODI20` klasörü iki ISO dosyası, bir SBR ve bir SBL içerir. Soldaki `CUT1` çalışmasında tel X−35.5 Y0 konumunda geçirilir. Sağdaki `CUT2` çalışmasında tel X24.5 Y0 konumunda geçirilir. Her iki çalışma da matris tarafını (`c_die`) belirtir ve tek bir CCB030 kalitesine başvurur. TECCUT satırını her çalışmaya atayın.

Çevrimdışı kumanda kontrolünde her çalışma, TECCUT sonrasında **Matrijs** ve `CCB030[4]` değerlerini, açıklığının içine doğru 0.245, 0.155, 0.140 ve 0.134 mm'lik ofsetlerle gösterdi. Biçimsel kontrol hata bildirmedi. Çizim simülasyonunda önce her iki açıklığın ana pasosu, sonra 1 mm'lik iki ayırma, ardından `CUT1` çalışmasının üç düzeltme pasosu ve `CUT2` çalışmasının üç düzeltme pasosu kesildi. Açıklıklar arasında hiçbir kesim hareketi plakayı geçmedi. Kumanda her ayırma bölümünü serbest bırakmadan önce her iki göbeği destekleyin. İşi çalıştırmadan önce içe doğru her ofseti ve her iki göbeğin serbest kalmasını kumanda önizlemesinde kontrol edin.

<a id="qn2-offsets-by-stock-thickness"></a>

### Ham parça kalınlığına göre QN2 ofsetleri

Agie Control kumandası bu tel merkezi ofsetlerini yapay bir dikdörtgen zımbanın düz dış yüzeylerinde hesapladı. Tüm ölçüler milimetre cinsindendir. AgieVision işi nominal geometriyi gönderir. Yerleşik teknoloji her ofseti uygular. Post incelemesi seçilen kalınlığın ofsetlerini belirtir. GRAFICHECK ve FORMALCHECK öncesinde bunları kumandada kontrol edin.

| Ham parça kalınlığı | Kaba | Düzeltme 1 | Düzeltme 2 | Düzeltme 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Boşluk kontrolü, kaba ofset ile tel yarıçapının toplamını bir sonraki onda bir milimetreye yukarı yuvarlar. Bu dört kalınlık için düz bir yüzeyde bu 0.4 mm verir. Sivri bir köşede post, o kalınlık için gönye birleşimini ayrıca kontrol eder. Diğer kalınlıklar reddedilir. Onlar için kendi kumanda ölçümleri gerekir.

### Tek bir 20 mm zımba için Ra 0.35 µm isteme

20 mm soğuk iş kalıp çeliğinde tek bir kapalı çokgen zımba için CCB030 yerine **CCB035** kalitesini isteyebilirsiniz. ID'si **AGIE_BERCO_RA035**, rolü **rough**, tel çapı **0.25 mm** ve önizleme boşluğu **0.005 mm** olan, takılı bir makine koşulu ekleyin. Wire Contour koşul alanında **AGIE_BERCO_RA035** öğesini seçin. Seçim proje dosyasında saklanır. İş, hız seçeneği (kumandada **Snelheid**) ayarlı ve diğer iki seçenek devre dışı olarak **Ra 0.35**, **Te 1.50** ve **Tkm 1.00** ister. İş hiçbir teknolojiyi devreye almaz: içe aktarmadan sonra çalışma **CCB035[0]** gösterir. İşin diğer tüm dosyaları CCB030 ile aynıdır.

Çevrimdışı kumandada bu istek için TECCUT başlığı **TYPE:VS** gösterir ve TECCUT, Ra 0.35 teknolojisi **`estbca25nsn060b035020`** öğesini önceden seçer. Teknolojiyi bu adla belirleyin. İlk TECCUT sütunundaki sayı, isteğe göre değişen bir eşleşme uzaklığıdır; satır numarası değildir. Bu teknoloji atandığında çalışmada şu ofsetlerde **5 paso** (ana kesim ve dört düzeltme pasosu) bulunur: **0.234, 0.189, 0.154, 0.139 ve 0.129 mm**. Son düzeltme pasosu ana kesim yönünde ilerler ve kontur yüzünde biter. Başlık, önceden seçilen teknoloji, paso sayısı veya ofsetler farklıysa durun ve kesim yapmayın. Ra istenen değerdir; yüzeyi yalnızca fiziksel bir kesim ölçebilir.

CamCraft; diğer ham parça kalınlıkları, kalıp açıklığı, açık ayırma kesimi, zımba grubu ve DXF çemberi veya yarış pisti biçimi için AGIE_BERCO_RA035 koşulunu reddeder. Hiçbir dosya yazılmaz. Bu işler için AGIE_QN2 kullanın.

`cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` komutunu yeni bir `FINE20` dizinine yazacak şekilde çalıştırın.

### Tek bir 40 mm zımba için Cobra Cut D 0.25 mm isteme

40 mm soğuk iş kalıp çeliğinde tek bir kapalı çokgen zımba için Cobra Cut D 0.25 mm tel kullanabilirsiniz. Rolü **rough**, tel çapı **0.25 mm** ve önizleme boşluğu **0.005 mm** olan, takılı bir makine koşulu ekleyin ve bunu Wire Contour koşul alanında seçin. Her koşul kendi kalite adını ister:

| Koşul | Kalite | İstek | Paso sayısı | Ofsetler (mm) |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, üç seçenek devre dışı | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, üç seçenek devre dışı | 3 | 0.245, 0.165, 0.140 |

Hem parça hem de çalışma, teli **Cobra Cut D 0.25** olarak ayarlar. İş, 1 mm ayırma kesimini korur. CamCraft, kaba paso güvenlik mesafesi kontrollerinde kalitenin ilk ofsetini kullanır. Ofsetler iki sentetik çevrimdışı işten alınmıştır. Bunlar hareket değerleridir; yüzeyi yalnızca fiziksel bir parça ölçebilir. TECCUT atamadan önce kumandanın Cobra Cut D 0.25 telini, istenen kaliteyi ve paso sayısını gösterdiğini kontrol edin. Biri farklıysa durun ve kesim yapmayın.

CamCraft; diğer ham parça kalınlıkları, kalıp açıklığı, açık ayırma kesimi, zımba grubu ve DXF çemberi veya yarış pisti biçimi için AGIE_COBRA_RA030 ve AGIE_COBRA_RA070 koşullarını reddeder. Hiçbir dosya yazılmaz.

## Sentetik zımbayı deneyin

Proje kök dizininden, birlikte verilen betiği yerel bir CamCraft masaüstü CLI derlemesini kullanarak çalıştırın.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Betik, özgün bir 40 × 20 × 20 mm dikdörtgen zımbayı içe aktarır, onu 80 × 60 × 20 mm ham parçaya yerleştirir ve tel takma noktasını X−30 Y0 olarak ayarlar. Betiğin post çağrısı, `options: {separationLengthMm: 1.0}` ile ayırma kesimini seçer. İşte ham parçanın üstü Z0'dır. `PUNCH40` dizini; nominal konturu `PUNCH40.ISO` içinde, bunun içe aktarma referansını `PUNCH40.SBR` içinde, parçayı, başlangıç noktasını ve istenen kaliteyi ise `PUNCH40.SBL` içinde bulundurur. Var olan hedefler reddedilir. Başka bir iş oluşturmak için betiğin çıktı adını düzenleyin.

Eğik bir giriş için `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` komutunu yeni bir `POLY20` hedefiyle çalıştırın. Bu beşgen zımbanın 3:4 eğimli bir giriş yüzü vardır. X−20.5 Y6 konumundaki tel takma deliğinden X−12.5 Y0 noktasına, o yüzün ortasına dik olarak yaklaşılır.

7:10 eğimli bir giriş yüzü için `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` komutunu çalıştırın. `SLOPE20` işinde delinmiş delik X−20.5 Y6 konumunda kalır. Buradaki dik giriş, beş ondalıklı ISO koordinatlarının arasına düşer. CamCraft; giriş yolunu, ayırma için gereken yeri ve kaba paso güvenlik mesafesini koruyarak girişi fire tarafına doğru en fazla 0.00001 mm kaydırabilir. Her iki iş de, dikdörtgen zımba işi gibi sıfır erozyon adımıyla açılır.

20 mm genişliğinde, 1 mm derinliğinde içe dönük bir çentik için `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` komutunu çalıştırın. `NOTCH20` işi, X−30 Y0 konumundaki delikten X−20 Y0 noktasında girer. Nominal çentik ucu X0 Y9 konumundadır. İş, diğer işler gibi sıfır erozyon adımıyla açılır.

Bir kalıp açıklığı için `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` komutunu çalıştırın. Betik, 70 × 70 × 20 mm ham parça içindeki 60 × 60 × 20 mm bir plakanın üst kenar çevresinin tamamını seçer. 38 kenarlı açıklığın X±12.5 konumlarında düz cidarları ve düz kenarlardan oluşan yarım daire uçları vardır. `DIE20` işi, X−5.5 Y0 konumundaki delikten X−12.5 Y0 noktasında cidara girer. Sıfır erozyon adımıyla açılır. Kurulum betiği, kalıp tarafı seçilmiş zımba kurulumudur.

## Tutulan zımbaları gruplama

20 mm ham parçalı ve iki ila dokuz adet eksiksiz modellenmiş zımba içeren tek bir kurulum kullanın. Her zımba için bir **Wire Contour** oluşturun. Hepsi için zımba modelini, **Punch** tel tarafını ve aynı tel aleti ile **AGIE_QN2** koşulunu seçin. Her operasyona kendi tel takma deliğini verin ve yakalamayı her zımba için ayrı ayrı onaylayın. Her model tek bir operasyonun zımbası olmalıdır. Başka bir model, yerleştirilmiş bir teknik resim, kalıp açıklığı, açık ayırma kesimi veya onuncu bir operasyon reddedilir.

Her zımba çiftinin, programda art arda gelmeyen iki zımbanınki de dahil, tüm kesim alanları arasında X veya Y boyunca boş bir şerit bırakın. Her zımbanın alanı; katıyı, tel takma deliğini, 3 mm giriş yolunu, 20 mm satırının en uzaktaki kaba paso köşesini ve 0.125 mm tel yarıçapını kapsar. İki alan birbirinden ayrılmamışsa CamCraft işi reddeder ve mesajda iki çalışmanın adı belirtilir. Bu kontrol, güvenli olan bazı iç içe veya çapraz yerleşimleri reddedebilir.

En fazla yedi harf ve rakamdan oluşan yeni bir iş adı seçin. Post işlemci, her ISO nesnesi için ada bir rakam ekler, örneğin `PAIR201.ISO` ve `PAIR202.ISO`. Tek SBR tüm ISO nesnelerini listeler; tek SBL ise program sırasıyla `CUT1`, `CUT2` vb. çalışmaları içeren tek bir grup barındırır. Tüm çalışmalar ham parça orijinini ve istenen tek kaliteyi kullanır. Her çalışma sıfır erozyon adımıyla açılır. Her çalışmaya TECCUT atayın. Kumanda önizlemesinde her çalışmanın profil ve ayırma sırasını ve tel takma deliğini kontrol edin. Kumanda, ayırma kesimlerine başlamadan önce tüm zımbaların profil pasolarını tamamlayabilir.

Özgün örneği depo kök dizininden çalıştırın:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Soldaki dikdörtgen zımba X-30 Y0 noktasında başlar. Sağdaki beş kenarlı zımba X1 Y0 noktasında başlar. `PAIR20` dizinindeki dört dosyanın tümünü birlikte kopyalayın.

Üç zımbalı örnek, beş dosyalı bir `TRIO20` işi yazar. Izgara örneği, 120 × 100 × 20 mm ham parça üzerine 32 mm adımla dokuz dikdörtgen zımba yerleştirir ve `NINE20` dizinine on bir dosya yazar. Her zımba, merkezinin 13 mm solunda başlar.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Düz bir açık ayırma kesimi için post çıktısı alma

20 mm soğuk iş kalıp çeliği, Berco Cut 0.25 mm ve AGIE_QN2 kullanın. Elde kalacak katıyı tam yükseklikte tek bir prizma olarak modelleyin. Dikdörtgen ham parçanın karşılıklı yüzlerine ulaşan, X veya Y eksenine paralel düz cidar kenarını seçin. **Geometry** içinde, seçilen zincir boyunca ilerlerken kesim izi fire tarafında kalacak şekilde **Left** veya **Right** seçeneğini seçin. **Start hole stated** işaretini kaldırın. AgieVision post işlemcisi, nominal kesimin her iki ucunu 4 mm boşluğa uzatır. Her uçta ayrı bir dik yaklaşma kullanır.

Kesim sonucunda oluşan iki parçayı da birbirinden bağımsız olarak bağlayın. Bağlama pabuçlarını tel yolunun tamamından, 4 mm kuyruklardan ve her iki 3 mm yaklaşmadan uzak tutun. Kaba paso, sonraki üç düzeltme pasosundan önce artık parçayı koparıp ayırır. Tek başına bir yakalayıcı kullanılırsa artık parça hareket edebilir. Ham parçayı, makinede kurulu X ve Y kurslarının orta noktalarına ortalayın. **Passes** içinde **Both pieces clamped through all passes** ve **Stock centered in installed XY travel** onaylarını verin. Post işlemci; boşluktaki kuyrukları, yaklaşma noktalarını, iş orijinini ve tel zarfını ortalanmış 350 × 250 mm eksen hareket mesafesine göre kontrol eder. 20 mm satırının kaba paso ofsetini (0.245 mm) ve buna ek olarak 0.125 mm tel yarıçapını kullanır. 3.6 mm veya daha küçük bir taşma güvenlik mesafesi kullanın.

**Agie Wire EDM (AgieVision)** öğesini seçin, **Separation cut length (mm)** değerini sıfır yapın ve yeni bir çıktı dizini seçin. Kumanda, ardışık pasolarda parça boyunca hareket yönünü dönüşümlü olarak değiştirir. TECCUT'tan sonra 20 mm satırının dört pasosu, fire tarafına doğru 0.245, 0.155, 0.140 ve 0.134 mm ofsetlidir. İşlemeye başlamadan önce formal kontrolü ve çizdirilen dört kesim pasosunu inceleyin.

Özgün örneklerden birini depo kök dizininden çalıştırın:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Örnekler, sentetik 80 × 60 × 20 mm ham parçanın karşıt taraflarını seçer. Her biri `LOWER20` veya `UPPER20` adlı bir AgieVision işi yazar. Her iş sıfır erozyon adımıyla ve ayırma kesimi olmadan açılır. Soldaki işin tarafı `c_left`, sağdaki işinki ise `c_right` olur. `stp1` giriş noktası ve `stp2` çıkış noktası, ham parçanın karşılıklı yüzlerinin 4 mm ötesinde ve çizginin fire tarafında 3 mm uzaklıktadır. Formal kontrolden önce kumandada eşleşen TECCUT satırını atayın.

## DXF çemberinden veya yarış pisti biçiminden zımba

20 mm kalınlığında kutu biçiminde bir ham parça oluşturun, bir DXF profili içe aktarın ve ham parçanın üst yüzüne yerleştirin. Kesilen parçanın tutulduğu (captured), düşey bir **Wire Contour** zımbası oluşturun. **Geometry** bölümünde zımba ana hattının kapalı zincirini seçin. Zincir, tek bir DXF `CIRCLE` olmalı veya iki düz çizgi ile aynı yarıçaplı, iki teğet yarım daire `ARC` öğesinden oluşan bir yarış pisti şekli olmalıdır. Düz kenarlar en az 6 mm uzunluğunda olmalıdır. Teknik resmin diğer geometrisi kesimden uzak kalmalıdır.

Üretici ve tel kuralları, her gerçek yayı 0.000025 mm içinde çevreleyen bir çokgen kullanır. AgieVision ISO nesnesinde nominal yaylar bulunur: yay merkezlerinin tam konumunu artımlı `I` ve `J` değerleri olarak veren `G03` tümceleri. Kumanda kendi tel ofsetini uygular. Bağlama betiği, modellenmiş zımbanınkidir.

AgieVision işinin şu sınırları vardır:

- Yarış pisti şeklinin düz kenarları X veya Y eksenine paraleldir. Tel geçirme deliğini bir düz kenarın en az 3 mm dışına, dik girişin her iki yanında o kenarın en az 3 mm'si kalacak şekilde yerleştirin.
- Dairenin yarıçapı 6 ile 15 mm arasındadır. Tel geçirme deliğini yatay veya düşey bir yarıçap üzerinde, dairenin en az 3 mm ötesine yerleştirin. ISO nesnesi dairenin bu noktasında başlar ve iki yarım daireden oluşur. Kumanda 1 mm'lik ayırma kesimini daire boyunca uygular.
- Merkezler, yarıçap ve yay uçları beş ondalıklı ISO ızgarası üzerinde olmalıdır.
- Ham parça, her yay ekstremumunun ötesinde en az 0.4 mm'ye sahip olmalı ve deliğin tamamı ham parçanın içinde olmalıdır. Teknik resmin geri kalanı aynı alanın dışında kalmalıdır.

Yay içeren matris boşlukları, diğer ham parça yükseklikleri ve gruplar reddedilir. Özgün örnekleri depo kök dizininden, her birini yeni bir hedefle çalıştırın:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

`RACE20` işinde, ötelenmiş ve 90 derece döndürülmüş, uç yayı merkezleri X−6 Y1 ve X10 Y1 konumunda olan R10 yarış pisti şekli vardır. `CIRCLE20` işinde deliği X−17 Y0 konumunda olan R10 daire vardır. `NORTH15` işinde deliği X0 Y22 konumunda olan R15 daire vardır.

## Teğet çizgi ve yaylardan oluşan dışbükey bir DXF döngüsünden zımba

Daire veya yarış pisti şekli olmayan, `LINE` ve `ARC` öğelerinden oluşan kapalı bir DXF zinciri de zımba olabilir. Zinciri yarış pisti şeklinde olduğu gibi seçin. Şu koşullar geçerlidir:

- Her bağlantı noktası teğet olmalı ve döngü dışbükey olmalıdır: her yay zımba çevresinde saat yönünün tersine, en fazla 180 derece döner. Yayların yarıçapları 0.5 ile 20 mm arasında farklı olabilir.
- Döngüde en az bir düz kenar ve en fazla 128 segment bulunur.
- En az bir düz kenar X veya Y eksenine paraleldir. Tel geçirme deliğini o kenarın en az 3 mm dışına, dik girişin her iki yanında o kenarın en az 3 mm'si kalacak şekilde yerleştirin. Diğer kenarlar eğik olabilir.
- Tüm bağlantı noktaları ve yay merkezleri beş ondalıklı ISO ızgarası üzerinde olmalıdır. Post işlemci, her yayın iki ucundaki yarıçapın tam karesini ve her bağlantı noktasındaki teğet yönünü ızgara birimleriyle denetler.
- Ham parça, döngünün her ekstremumunun ötesinde en az 0.4 mm'ye sahip olmalı ve deliğin tamamı ham parçanın içinde olmalıdır. Teknik resmin geri kalanı aynı alanın dışında kalmalıdır.

Üretici ve tel kuralları, her gerçek yayı 0.000025 mm içinde çevreleyen, en fazla 2,048 (iki bin kırk sekiz) köşeli bir çokgen kullanır. AgieVision ISO nesnesi her nominal uç noktasını ve yay merkezini korur. Kumanda her yaya ve her doğru parçasına kendi tel ofsetini uygular.

Özgün örnekleri depo kök dizininden, her birini yeni bir hedefle çalıştırın:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

`ROUND20` işinde yarıçapları dönüşümlü olarak 6 ve 4 mm olan dört köşe yayı ve X0 Y−21 konumunda delik vardır. `THREEARC` işinde yaklaşık 143.13, 126.87 ve 90 derece süpüren üç R5 yayı, eğik bir düz kenar ve X12 Y−12 konumunda delik vardır.

## Çizgi ve yaylardan oluşan bir DXF zincirinden matris boşluğu

`LINE` ve `ARC` öğelerinden oluşan kapalı bir DXF zinciri, 20 mm'lik bir plakada tek bir matris boşluğu olabilir. Boşluk içeri girintili (reentrant) olabilir: plakanın bazı kısımları boşluğun içine doğru çıkıntı yapabilir. Tel tarafını **Die** olarak ayarlayın, zinciri zımbada olduğu gibi seçin, tel geçirme deliğini boşluğun içine koyun ve **Freed piece captured** seçeneğini ayarlayın. Şu koşullar geçerlidir:

- Her yay komşularıyla teğet olarak birleşir. Yalnızca iki düz cidar keskin bir köşede birleşebilir.
- Plakanın boşluğun içine doğru çıkıntı yaptığı yerdeki keskin köşe kabul edilir: kumanda teli bu köşenin çevresinden döndürür. Kaba paso ofseti (0.245 mm) köşe noktasında 0.002 mm'den fazlasını bırakırsa, plakanın keskin iç köşesi başarısız olur. Orada bir yuvarlatma kullanın.
- Saat yönünün tersine ilerleyen boşlukta saat yönünün tersine dönen bir yayın (plakanın bir iç yuvarlatması) yarıçapı, kaba paso ofseti olan 0.245 mm'den büyük olmalıdır. Kumanda daha küçük bir yayı reddetmez: o yayı, ofseti daha büyük olan her pasodan çıkarır ve keskin bir köşe kesimi yapar. CamCraft ise bunu reddeder. Tüm yayların yarıçapı 0.5 ile 20 mm arasındadır.
- Komşu olmayan cidarlar arasındaki mesafe, iki kaba paso ofseti ile en uzun kaba paso köşesinin toplamından, yani yaklaşık 1 ila 1.2 mm'den fazla kalır.
- En az bir düz cidar X veya Y eksenine paraleldir. Deliği o cidardan boşluğun içine doğru en az 3 mm uzağa, dik girişin her iki yanında cidarın en az 3 mm'si kalacak şekilde yerleştirin. 2 mm'lik deliğin tamamı her cidardan 1 mm'den daha uzaktadır ve düz giriş yolu diğer her cidardan 0.4 mm'den daha uzakta kalır. CamCraft, bu tür cidarlardan en yakın olanına giriş yapar.
- Tüm bağlantı noktaları ve yay merkezleri beş ondalıklı ISO ızgarası üzerinde olmalı, her yayın iki ucundaki yarıçapların kareleri eşit olmalıdır. Kumanda, yarıçapları az farklı olan bir yayın merkezini kaydırır; fark daha büyükse hiçbir yol çizmez.
- Boşluğun her cidar ve yay ekstremumu ile ham parça kenarı arasında en az 0.4 mm plaka bırakın. Teknik resmin diğer geometrisi boşluğa değmemeli ve boşluğun içine girmemelidir.

ISO nesnesi, nominal boşluğu girişten itibaren saat yönünün tersine, `G01`, `G02` ve `G03` tümceleri ve artımlı `I`/`J` merkezleriyle listeler. Bağlama betiği, matris bağlamasınınkidir (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

`REENT20` işinde R2 köşeler, sağ cidarda iki keskin uçlu bir diş, üst cidarda R4 yuvarlak uçlu bir dil ve X0 Y−7 konumunda delik vardır. İş, kumanda yazılımının çevrimdışı bir kopyasında sıfır adımla içe aktarıldı, 20 mm için TECCUT satırını aldı ve FORMALCHECK denetiminden geçti. Çizimde kaba paso boşluğun içinde, her yuvarlatma için eş merkezli bir yay, her diş ucunda yuvarlak bir dönüş ve girişten önce 1 mm'lik ayırma bölümü görüldü.

## İşi Agie Control kumandasında açma

İş dizinindeki tüm dosyaları bir arada tutun. Bir zımba grubunda her iş için bir ISO nesnesi vardır: her birini içe aktarın. Kumandanın dosya yöneticisinde **Imp/exp** öğesini açın ve ISO nesnesini **ISO Sys** içine aktarın. Ardından eşleşen SBR dosyasını SBL'nin yanında tutarak SBL'yi **SBL Sys** içine aktarın. İş parçası listesinde **New workpiece → Script Files** öğesini seçin, içe aktarılan SBL'yi seçin ve **OK** ile onaylayın.

Yeni oluşturulan parçayı seçin. Tekrarlanan bir içe aktarmadan sonra, önceki bir parça işleme adımlarını koruyor olabilir. Yeni işin ISO geometrisini ve tel geçirme deliğini bağlamayla eşleştirin. Yeni işin **[0]** gösterdiğini kontrol edin. Bu noktada **FORMALCHECK** tanımsız teknoloji bildirmelidir.

1. Yeni işte **Work Details** öğesini açın. Çelik **0001**, tel **Berco Cut 0.25**, seçtiğiniz ham parça yüksekliği (zımba için **15**, **20**, **40** veya **80 mm**, matris için **20 mm**) ve geçerli iş kalitesini doğrulayın. İstenen **CCB030** değerleri **Ra 0.30**, **Te 1.50** ve **Tkm 1.00** olup üç seçenek devre dışıdır. **CCB035** için istenen Ra **0.35** değeridir ve hız seçeneği etkindir. Kumandanın gösterdiği iki seçeneği kontrol edin. Kumandada kayıtlı aynı adlı bir kalite farklı değerler içerebilir.
2. Görünen değerlerden herhangi biri farklıysa, istenen değerleri seçmek için bu işte **Quality → Define** komutunu kullanın. Devam etmeden önce geçerli ayarları doğrulayın.
3. **Technology** öğesini açın, **TECCUT** seçin ve eşleşen satırda **Assign** komutunu seçin. Oluşturulan adımları inceleyin. Kaba paso ve düzeltme pasosu ofsetleri, [ham parça kalınlığına göre QN2 ofsetleri](#qn2-offsets-by-stock-thickness) bölümünde seçilen ham parça kalınlığının satırıyla aynı sırada uyuşmalıdır. Post işlemci inceleme çıktısı aynı dört ofseti belirtir. **CCB035** için bunun yerine teknoloji adını ve **Tek bir 20 mm zımba için Ra 0.35 µm isteme** altındaki beş ofseti kontrol edin. Matris plakası ve açık ayırma kesimi her zaman 20 mm kalınlığındadır; bu nedenle 20 mm satırını kullanırlar. 20 mm'lik ham parça için ofsetler **0.245, 0.155, 0.140 ve 0.134 mm** değerleridir.
4. **FORMALCHECK** çalıştırın. Hataları ve uyarıları inceleyin. Parçayı kaydedin ve **GRAFICHECK** çalıştırın. Tezgahta ayarlı XY referans noktasını ve eksen hareket mesafesini, delikten yaklaşmayı ve düzeltme yönünü kontrol edin: zımbada dışta, kalıp açıklığında içte. 1 mm'lik ayırma bölümünü, ince kesim sırasını ve zımba veya göbek serbest kalırken onu tutacak desteği doğrulayın. CamCraft, parçayı serbest bırakan ayırma kesiminden önce elle müdahale için bir duraklama komutu vermez.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=tr&commit=485ba2026fa8702e87091060be95f53cab10e857) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=tr&commit=485ba2026fa8702e87091060be95f53cab10e857).

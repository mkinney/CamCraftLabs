+++
title = "Klavye ve fare"
description = "Windows, Linux ve macOS için tüm klavye kısayolları ve işaretçi hareketleri."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, CamCraft'ın bugün atadığı tuşları ve işaretçi hareketlerini listeler. Her satır kodla karşılaştırılarak kontrol edilmiştir. Tuşlarda platformun komut tuşu kullanılır: Windows ve Linux'ta Ctrl, macOS'ta Cmd. Bir satırda **Control** yazıyorsa kastedilen tuş, her platformda Cmd değil, fiziksel Control tuşudur. Tablolarda bulunmayanlar [Henüz atanmamış olanlar](#not-bound-yet) bölümündedir.

## Dosya ve Düzenleme

| Eylem | Windows/Linux | macOS |
|---|---|---|
| Yeni belge | Ctrl+N | Cmd+N |
| Model aç | Ctrl+I | Cmd+I |
| Proje aç | Ctrl+O | Cmd+O |
| Kaydet | Ctrl+S | Cmd+S |
| Farklı Kaydet | Ctrl+Shift+S | Cmd+Shift+S |
| Programı post edin | Ctrl+P | Cmd+P |
| Çıkış | Ctrl+Q | Cmd+Q (uygulama menüsündeki Quit de aynı işi yapar) |
| Geri alma | Ctrl+Z | Cmd+Z |
| Yinele | Ctrl+Y veya Ctrl+Shift+Y | Cmd+Y veya Cmd+Shift+Y |
| Seçili operasyonu kopyala | Ctrl+C | Cmd+C |
| Kopyalanan operasyonu yapıştır | Ctrl+V | Cmd+V |
| Seçili öğeyi sil | Delete | Fn+Delete (ileri silme tuşu; donanım üzerinde denenmemiştir) |
| Yazılan değeri onayla (parametre ve adım bütçesi alanları) | Enter | Enter (Return) |

Klavye odağı bir metin alanındayken yeni, aç, kaydet, post, çıkış, kopyala, yapıştır ve sil komutları hiçbir şey yapmaz; böylece yazılan bir harf hiçbir zaman bir iletişim kutusu açmaz. Geri al ve yinele her yerde çalışır.

Bir pencerenin arkasındaki belgeyi değiştiren tuşlar (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P ve I) da Tool library gibi bir kütüphane, düzenleyici, ayar veya onay iletisi penceresi açıkken hiçbir şey yapmaz ve durum satırı, tuşu hangi pencerenin tuttuğunu belirtir; File tuşları (New, Open, Save, Post, Quit) yine çalışır.

## Pencereler ve onay iletileri

Escape, üst üste açılmış pencerelerin en üstündekini kapatır: **Tips**, **Keyboard shortcuts**, **Panel setups**, **Set API key** giriş penceresi ve benzeri pencereler. Bir basış tek bir pencereyi kapatır, altındakini asla kapatmaz; bir onay iletisi açıkken Escape bekler. **Set API key** giriş penceresini kapatmak hiçbir şey kaydetmez.

Enter, karar isteyen bir iletiyi hiçbir zaman yanıtlamaz. **Unsaved changes** iletisinde **Save**, **Don't Save** veya **Cancel** düğmesine tıklayın; üzerine yazma iletisinde **Save As**, **Overwrite** veya **Cancel** düğmesine tıklayın. Escape ve kapatma düğmesi **Cancel** anlamına gelir.

## Operasyonlar

| Eylem | Windows/Linux | macOS |
|---|---|---|
| Seçili operasyonu oluştur | Ctrl+G | Cmd+G |
| Simülasyonu çalıştır | Ctrl+M | Cmd+M |
| Komut ara (metin alanı dışında) | S | S |

## Görünüm

| Eylem | Windows/Linux | macOS |
|---|---|---|
| Tüm sahneyi görünüme sığdır | F | F |
| Perspektif ve ortografik görünüm arasında geçiş yap | P | P |
| Görünümü 15 derece döndür | Ok tuşları: Sol, Sağ, Yukarı veya Aşağı | Aynı |
| Görünümü 90 derece döndür | Shift ile bir ok tuşu | Aynı |
| Görünüm merkezine göre 1.25 katsayısıyla yakınlaştır veya uzaklaştır | PageUp veya PageDown | Aynı |
| Unsurları ölç: etkinleştir veya kapat (metin alanı dışında) | I | I |
| Arayüz ölçeğini büyüt | Ctrl+Plus veya Ctrl+Equals | Cmd+Plus veya Cmd+Equals |
| Arayüz ölçeğini küçült | Ctrl+Minus | Cmd+Minus |
| Arayüz ölçeğini sıfırla | Ctrl+0 | Cmd+0 |

## Görünüm alanında fare

| Eylem | Windows/Linux | macOS |
|---|---|---|
| Görünümü döndürme | Sol tuşla sürükleyin (4 px hareketi aştıktan sonra) veya orta tuşla sürükleyin | Aynı. Orta tuşla sürüklemek için bir orta tuş gerekir |
| Kaydırma | Sağ tuşla sürükleyin | Aynı |
| Yakınlaştırma | Satır veya sayfa kaydırmalı fare tekerleği, imlece doğru (aşağıdaki tekerlek ayarlarına bakın) | Aynı |
| Seçme (bir model veya ilgili modlarda bir yüz, kenar ya da köşe noktası seçme) | Sürüklemeden sol tıklayın | Sürüklemeden sol tıklayın |
| Görünüm pusulasından standart bir görünüme geçme | Bir eksen ucuna sol tıklayın (karşı taraf için tekrar tıklayın) | Aynı |
| Görünüm pusulasından tümünü görünüme sığdırma | **Home** üzerine sol tıklayın | Aynı |
| Görünüm pusulasından görünümü döndürme | Pusulanın üzerinde sürükleyin | Aynı |

Tekerlek ayarları **Settings > Navigation** bölümünde, fare eşlemesinin altındadır:

- **Reverse zoom direction**: varsayılan olarak kapalıdır. Tekerlek, kıstırma ve sürükleme ile yakınlaştırmanın yönünü ters çevirir. **SolidWorks** eşlemesini seçtiğinizde bu ayar açılır.
- **Zoom to the cursor**: varsayılan olarak açıktır. Kapalıyken görünümün merkezine göre yakınlaştırır.
- **Mouse wheel zoom speed**: varsayılan 1.00x, aralık 0.25x ile 4.00x arasıdır. Tekerleğin her bir tık adımını ölçekler.
- **Smooth wheel zoom**: varsayılan olarak açıktır. Kapalıyken her tık adımı tek bir karede uygulanır.

Ok tuşları ile PageUp ve PageDown tuşları yalnızca işaretçi görünümün üzerindeyken, hiçbir alan veya denetim klavye odağında değilken ve açık bir menü ya da açılır pencere yokken çalışır. Oynatılan bir simülasyon ok tuşlarını kendine ayırır. Açık bir simülasyon PageUp ve PageDown tuşlarını kendine ayırır.

Görünümü döndürme ve Kaydırma satırları, CamCraft'ın kendi fare eşlemesidir ve varsayılan eşlemedir. Orta ve sağ tuşların ne yaptığını değiştirmek için **Settings > Navigation** bölümünü açın ve bir **Mouse mapping** seçin: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD veya HFSS. Liste SolidCraft'ınkiyle aynıdır; böylece her iki program da aynı eşlemeyi kullanabilir. Listenin altındaki satır farenin ne yaptığını açıklar, görünümdeki ipucu satırı da eşlemeye uyar. Eşleme, Shift veya Alt basılıyken sol tuşla sürüklemeye başka bir eylem atamadıkça, bu sürükleme her eşlemede görünümü döndürür. Seçim projede değil, sizin için saklanır.

Orbit, Pan ve Zoom düğmeleri, bir aracı **fiziksel fare** için kilitler. Araç, herhangi bir fare tuşuyla yapılan sürüklemeyi üstlenir. Doğrudan dokunma ve hassas dokunmatik yüzey hareketleri bu kilitli fare aracını kullanmaz.

Model modunda boş alana düz bir tıklama seçimi temizler. Görünüm alanında sağ tıklama menü açmaz; fare eşlemesinin sağ tuşla sürüklemesini (varsayılan olarak kaydırma) başlatır, bu nedenle hareket ettirmeden yapılan sağ tıklama hiçbir şey yapmaz.

## Dokunmatik ekran ve dokunmatik yüzey

Dokunmatik ekranda, sol tuşta olduğu gibi, dokunma seçim yapar ve tek parmakla sürükleme görünümü döndürür. İki parmak görünümü kaydırır, kıstırma ise hareketin merkezine göre yakınlaştırır. Son parmak kaldırılana kadar görünüm dokunma hareketinde kalır; böylece tek bir parmağı kaldırmak hiçbir zaman yanlışlıkla döndürme veya seçim başlatmaz.

Windows hassas dokunmatik yüzeyinde iki parmak hareketi görünümü kaydırır, kıstırma ise işaretçiye doğru yakınlaştırır. Fare tekerleği, önceden olduğu gibi yine yakınlaştırır.

Bir hareket sürerken görünümdeki ipucu satırı, fare denetimleri yerine dokunma veya dokunmatik yüzey denetimlerini gösterir ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom") (Dokunma: seçmek için dokunma · döndürmek için tek parmak · kaydırmak için iki parmak · yakınlaştırmak için kıstırma). Bu hareketler yalnızca görünümü değiştirir: geri alma adımı oluşturmaz.

Kilitlenmiş bir fare aracı bu dokunma ve dokunmatik yüzey hareketlerini değiştirmez. Satır veya sayfa kaydırma olarak gelen fare tekerleği, farenin yakınlaştırma işlevini korur. Parmaklar ekrandayken giriş doğrudan dokunmaya aittir; bu nedenle sentezlenmiş bir kaydırma, ikinci bir görünüm kaydırma veya yakınlaştırma ekleyemez.

## Görüntü alanı çubuğunda taşıma ve döndürme

Taşıma veya Döndürme tutamaçları etkinken, çubuğun **Snap** adımına yakalamak için bir tutamacı sürüklerken **Shift** tuşunu basılı tutun. Başlangıçtaki taşıma adımı 1 mm'dir; başlangıçtaki döndürme adımı 90 derecedir. Snap değerini işe uyacak şekilde değiştirin. Taşıma mesafeleri belgede görüntülenen birimlere göredir; açılar derece cinsindendir.

Yazarak değer girmek için görüntü alanı çubuğunda X, Y veya Z'yi seçin, işaretli bir mesafe veya açı girin, ardından **Enter** tuşuna basın veya **Set** öğesini seçin. Her iki tutamaç takımı da görünürken önce **Move value** veya **Rotate value** öğesini seçin. Değer mutlak bir koordinat değil, göreli bir taşıma veya döndürmedir. Geçerli bir giriş, tutamaç sürüklemeyle aynı geri alınabilir komutu kullanır. Geçersiz veya sonlu olmayan giriş, parça taşınmadan reddedilir.

## Seçim değiştirici tuşları

Yüz, Kenar ve Köşe noktası modlarında görüntü alanında yapılan seçimler, açık operasyonun geometrisine eklenir. Düz bir tıklama seçimlerin yerine geçer.

| Eylem | Windows/Linux | macOS |
|---|---|---|
| Seçimleri bununla değiştir | Tıklama | Tıklama |
| Seçimlere bir yüz, köşe noktası veya kenar ekle | Ctrl+tıklama veya Shift+tıklama | Cmd+tıklama veya Shift+tıklama |
| Bir kenar ekle veya zaten seçiliyse kaldır (Kenar modu) | Ctrl+tıklama veya Shift+tıklama | Cmd+tıklama veya Shift+tıklama |
| Kenarın üzerinde bulunduğu yüz çevriminin tamamını seç (Kenar modu) | Kenara çift tıklayın | Kenara çift tıklayın |
| Zincirin tamamı yerine tek bir ağ segmentini seç (Kenar modu, sınırlamalar) | Alt+tıklama | Option+tıklama |
| Seçimlerden bir kenarı kaldır | Seçili kenarda Ctrl+tıklama veya Shift+tıklama | Seçili kenarda Cmd+tıklama veya Shift+tıklama |

Bunlar SolidCraft'in seçim hareketleridir.

Bir sınırlamada Ctrl veya Shift (macOS'te Cmd veya Shift) bir seçimi ekleyip kaldırır, bir kenara çift tıklama seçimleri o kenarın yüz çevrimi boyunca kapatır ve Alt tek bir segment alır; tuşlar yukarıdakilerle aynıdır. Bir yüze çift tıklama teğet yüzleri alır. Zaten seçili olan bir yüze veya köşe noktasına Ctrl, Cmd veya Shift ile tıklamak, kenarda olduğu gibi onu seçimden çıkarır.

macOS'te seçim değiştirici tuşu Cmd'dir (platformun komut tuşu); böylece Control tuşu ikincil tıklama anlamı için serbest kalır.

## Yüzleri veya kenarları bir kutuyla seçme

Bir operasyon açın ve Yüz veya Kenar seçim modunu seçin. Geometrisine özellik eklemek için Ctrl veya Shift (macOS'te Cmd veya Shift) tuşunu basılı tutun ve sol düğmeyle sürükleyin. SolidCraft ile ortak olan bir fare eşlemesinde (CamCraft'in kendi eşlemesi ve OpenSCAD dışındakilerin her biri), boş alanda düz bir sol sürükleme de kutu çizer ve SolidCraft'te olduğu gibi sol düğme kamerayı hareket ettirmez. CamCraft'in kendi eşlemesinde düz bir sol sürükleme görünümü döndürür. Başka bir geometri seçici etkinken bu hareket kullanılamaz: bir Başlangıç/Çıkış noktası seçimi veya başka herhangi bir seçici seçim toplarken sürükleme kutu çizmez ve operasyonun işleme geometrisini asla değiştirmez.

Tamamen kutunun içinde kalan özellikleri seçmek için sağa doğru sürükleyin. Kutunun içinde kalan veya kutuya değen özellikleri seçmek için sola doğru sürükleyin. **Pick through** açık değilse gizli özellikler hariç tutulur. Seçim bir geri alma adımı ekler.

## Sağ tıklama menüleri

| Eylem | Windows/Linux | macOS |
|---|---|---|
| Tarayıcıdaki operasyon: kendi menüsü (eylemler ve tür değiştirme listesi) | Satıra sağ tıklayın | Control tuşuyla tıklama veya iki parmakla tıklama |
| Tarayıcıdaki model: bağlama aparatı olarak kullanma veya kullanmayı bırakma | Satıra sağ tıklayın | Aynı |
| Bir bağlamanın Operations satırı: Paste | Satıra sağ tıklayın | Aynı |
| Şeritteki bir operasyon düğmesi: sabitleme veya sabitlemeyi kaldırma | Düğmeye sağ tıklayın | Aynı |
| Bir sayfa veya iletişim kutusundaki hata mesajı satırı: Copy message | Satıra sağ tıklayın | Aynı |

## Ekran okuyucular ve alan sırası

Operasyon sayfalarındaki her giriş alanının ekran okuyucular için erişilebilir bir adı vardır: satırının etiketi. Bir operasyon sayfasının alanları Tab ve Enter alan sırasını izler. Buna tel tutma köprüsü sayısı ve koni açısı, dalma erozyon yörünge vektörleri ve turları, EDM koşulu, çapak alma paso sayısı ve optimum yük dahildir.

Dar bir Properties bölmesinde, örneğin 1280 x 720 boyutunda, STEP faset bütçesinin **Set** düğmesi ve bağlama alet listesinin **Edit** düğmesi erişilebilir kalır.

<a id="not-bound-yet"></a>

## Henüz atanmamış olanlar

Şu anda uygulamada bunların klavye veya fare ataması yoktur:

- Görünümü kaydırmak için Ctrl ile ok tuşları.
- Paths ve Deviate için veya Setup grubunun komutları (Setup, Stock (ham parça), Origin, Tools (aletler)) için bir kısayol.
- Bir metin alanının dışında tümünü seçme (Cmd+A veya Ctrl+A).
- Varsayılan fare eşlemesinde: Ctrl, Shift veya Alt ile sürükleyerek ya da yalnızca orta düğmeyle görünümü kaydırma. Diğer eşlemelerde bunlar vardır.
- Makine düzenleyicisinde ve alet şekli düzenleyicisinde Escape veya Enter. Her ikisi de yazdığınız bir taslağı tutar, bu nedenle hiçbir tuş onu uygulamaz veya atmaz: **Apply**, **Revert to mounted** veya kapatma düğmesini kullanın.
- Sürükleme olmadan orta tıklama (hiçbir şey yapmaz).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

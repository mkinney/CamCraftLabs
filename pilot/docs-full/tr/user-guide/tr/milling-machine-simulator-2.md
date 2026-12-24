> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Milling Machine Simulator 2'de test etme

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Milling Machine Simulator 2 oyununda bir "Five-axis CNC mill" (beş eksenli CNC freze) vardır: Grob G550 düzeninde bir yatay frezeleme tezgahı. CamCraft'ta bunun için bir makine dosyası vardır ve CamCraft onun programlarını Fanuc postu ile postlar. Bu kılavuz, bir programın nasıl postlanacağını, oyunda ilk kez nasıl çalıştırılacağını ve nelerin kontrol edileceğini anlatır. Bu çalışma #7522 numaralı issue'dur. Gördüklerinizi bize orada bildirin.

CamCraft henüz oyunda denenmedi. Aşağıdaki boş kesim setini çalıştırana kadar her programı denenmemiş kabul edin.

## Tezgah

- **Tezgah dosyası:** tezgah kütüphanesinde `Horizontal 5-axis A/B (G550-style, MMS2)` (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Eksenler:** mil yataydır ve Z boyuncadır. X yataydır, Y yukarı doğrudur. Tabla bir salınım kolunun üzerindedir (A, X etrafında, -45 ile +225 deg arası). Döner tabla (B) kolun üzerinde taşınır ve sınırsız döner.
- **A0 B0 konumunda tabla yukarı bakar.** Bu durumda B, düşey doğru (Y) etrafında döner. A90 konumunda tabla yüzeyi mile bakar.
- **Eksen hareket mesafeleri:** X 510, Y 825, Z 1350 mm (oyunun gösterdiği sayılar).
- **Kumanda:** 5 eksenli alet merkez noktası kontrolü (`G43.4`) olan Fanuc tarzı G kodu. Program, alet ucunu iş parçası sıfır noktasına göre belirtir; kumanda da uç takım yolu üzerinde kalacak şekilde A ve B eksenlerini döndürür ve X, Y ve Z eksenlerini hareket ettirir. Oyun, iş parçası sıfır noktasını A0 B0 konumunda belirler.

Bilinmeyen değerler tezgah dosyasında EXAMPLE olarak işaretlenmiştir veya belirtilmemiştir (bkz. "Açık sorular").

## İşi CamCraft'ta hazırlayın

1. **Tezgah:** bağlama için `Horizontal 5-axis A/B (G550-style, MMS2)` öğesini seçin. Bunun post işlemcisi `Fanuc` post işlemcisidir.
2. **Post seçeneği:** Fanuc post seçeneklerinde ("Behavior" grubu) **Tool offset words** ayarını **Mounted tool** olarak belirleyin. Oyun, milde takılı olan aletin boyunu ve yarıçapını alır; bu nedenle post işlemci `G43`, `G43.4` ve `G41`/`G42` kodlarını `H` kelimesi ve `D` kelimesi olmadan yazar. Bu seçenekle post işlemci aşınma düzeltmesini reddeder: oyun alet yarıçapının tamamını uygular. Komut satırından: `--option toolOffsetWords=mounted`.
3. **İş parçası sıfır noktası (WCS):** programın X, Y ve Z değerleri, A0 B0 konumunda oyunun X, Y ve Z değerleri olmalıdır. Bağlamanın WCS'sini şu şekilde döndürün:
   - WCS X, tezgahın X ekseni boyunca uzanır (yüzünüz tablaya dönükken soldan sağa);
   - WCS Y, tabla yüzeyinden dışarıya, yukarı doğru bakar (Z yukarı olacak şekilde modellenmiş bir parça için WCS Y, modelin +Z yönüdür);
   - WCS Z, parçadan mile doğru (yatay) bakar.

   Post işleminden önce görünüm penceresinde WCS eksen üçlüsünü kontrol edin. Bu durumda parçanın üst yüzeyine A90 konumunda erişilir. A0 B0 konumundaki 3 eksenli bir operasyon, parçanın mile bakan yüzeyinde kesim yapar.
4. **Orijin:** mümkün olduğunda WCS orijinini B ekseni (döner tablanın merkezi) üzerine yerleştirin, örneğin ham parçanın üst yüzeyinin merkezine. CamCraft'ın kendi indeksleme kontrolü, A ve B eksen doğrularının orijinden geçtiğini varsayar. `G43.4` çıktısı buna bağlı değildir: oyun, ucu belirlediğiniz iş parçası sıfır noktasına göre tutar.

## Post

Her zamanki gibi post işlemini yapın ve programı `.nc` dosyası olarak kaydedin. Program:

- `%` ve bir `O` numarası ile başlar ve `G21` (mm) yazar;
- ilk eğik hareketten önce `G43.4` kodunu etkinleştirir ve A ile B değerlerini `G00`/`G01` tümcelerine yazar; ilerleme hızı mm/min cinsindendir (`G94`);
- tezgahın A ve B açılarını yazar (pozitif A, tabla yüzeyini mile doğru döndürür, bkz. "Açık sorular");
- B'nin 360 deg'i geçmesine izin verir: B, son açıdan en kısa yolu izler; böylece B 180'den geçen bir paso -170'e geri dönmez, 190'a devam eder;
- operasyonlar arasında `G91 G28 Z0` ile Z ekseninde geri çekilir ve A ile B eksenlerini sıfıra geri döndürür. B o sırada 270 veya 360 konumundaysa, geri çekilmiş Z konumunda o kadar geri döner.

CamCraft aşağıdakileri post etmeyi reddeder ve reddettiği şeyi adıyla bildirir:

- -45..225 deg aralığının dışındaki bir A değeri;
- A veya B eksenini, alet ekseninin değiştiğinden çok daha fazla döndürecek bir kesim. Bu durum, B'nin bir anlam taşımadığı A90 yakınında olur: bir takım yolu tablanın merkez çizgisinin üzerinden geçerse ve alet o sırada bu merkez çizgisi boyunca yönelmişse, B'nin orada yarım tur dönmesi gerekir. Takım yolunu bölün veya aleti düşey konumdan uzağa eğin;
- eğik bir hazır döngü (`G43.4` altında `G81`-`G89`).

## Programı oyuna yükleyin

`.nc` dosyasını oyunun programlarını okuduğu klasöre kopyalayın ve beş eksenli frezede açın. Oyun, tümceleri kendi ekranında gösterir.

## İlk güvenli test: boş kesim seti

Önce `docs/tester-kits/horizontal-ab-5axis-mms2/` klasöründeki programları kullanın. Bunlar ucu 100 mm'lik bir küpten en az 10 mm uzakta tutar ve hiç kesim yapmaz. Her programın ne yaptığını öğrenmek için o klasörün README dosyasını okuyun.

1. Tablanın üzerine, B eksenine merkezlenmiş 100 mm'lik bir küp koyun. Çapı en fazla 10 mm, boyu en fazla 80 mm olan bir alet kullanın.
2. A0 B0 konumunda G54'ü küpün üst yüzeyinin merkezine ayarlayın. **İlk çalıştırma için G54 Y değerini yüzeyden 100 mm daha yukarıya ayarlayın.** Böylece her şey küpün 100 mm yukarısında çalışır.
3. Oyunda bu özellikler varsa `indexed_faces.nc` programını **tek tümce** modunda, **düşük ilerleme ve hızlı hareket override ayarı** ile çalıştırın. Sonraki tümceyi başlatmadan önce her tümceyi izleyin.
4. İlk çalıştırma sorunsuzsa G54 Y değerini tekrar yüzeye ayarlayın ve programı yeniden çalıştırın. Ardından `tcp_cone.nc` programını aynı şekilde çalıştırın.

## Neleri kontrol etmelisiniz

- **Program yüklenmeli.** Oyun `%` işaretini, `O0001` satırını, `H` içermeyen `G43 Z200.` tümcesini veya başka herhangi bir tümceyi reddederse bize bildirin. Satırı yazın.
- **+A yönü.** İlk `A90.` tümcesinde tabla yüzeyi mile doğru dönmelidir. Milden uzağa dönerse durun: tezgah dosyasındaki A işareti oyun için yanlıştır.
- **+B yönü.** `indexed_faces.nc` programında `B90.` tümcesi, küpün (A0 B0 konumunda) +X tarafında olan yüzeyini mile getirir. -X yüzeyi gelirse B işareti yanlıştır.
- **Alet merkez noktası kontrolü.** `tcp_cone.nc` programında A ve B dönerken uç tek bir noktada kalmalıdır. `indexed_faces.nc` programında üst yüzeyin yukarısındaki dört kare (B0, B90, B180, B-90) küpün aynı yerine denk gelmelidir.
- **B dönmeye devam eder.** B, yan yüzeylerde 270'e, konide 360'a kadar çıkar. 180'de geri dönmemelidir.
- **Çarpışma olmamalı.** CamCraft alet gövdesini yalnızca küpe karşı kontrol etti. Salınım kolunun, tablanın veya mil yuvasının şeklini bilmez. A, -45'e ve 90'a doğru eğilirken bunları izleyin.

## CamCraft'ın burada kontrol etmedikleri

- `camcraft-sim`, A ve B kelimeleri içeren programları okuyamaz; bu nedenle ham parça simülasyonu bunlarda çalışmaz. Test setinin testleri, alet gövdesini kendi modelleriyle küpe karşı kontrol eder.
- CamCraft'ın tezgah kontrolü; A ekseninin hareket mesafesini, her hareketin mafsal çözüm dalını ve X, Y ve Z değerlerini programda belirtildiği şekliyle (iş parçası sıfır noktasına göre uç) değerlendirir. `G43.4` altında kızakların konumlarını değerlendirmez: oyun, ucu kızak konumlarına dönüştürür ve CamCraft döner eksen merkezlerinin nerede olduğunu bilmez. Kontrolden geçen bir program, oyunda yine de bir kızak sınırına ulaşabilir.

## Açık sorular

Bunları #7522 üzerinde yanıtlayın. Her yanıt tezgah dosyasını, bazı yanıtlar da programı değiştirir.

1. A eksen doğrusu tezgah sıfırına göre nerededir ve B tablasının merkezi nerededir? Tabla üst yüzeyi B merkezinden ne kadar yukarıdadır?
2. Tabla +A için ve +B için hangi yöne döner?
3. X, Y, Z (mm/min) ile A ve B (deg/min) eksenlerinin hızlı hareket hızları ve en yüksek ilerleme hızı nedir?
4. Alet değiştirme nerede yapılır? Tezgahın Z0 noktası nerededir: tabladan uzaktaki geri çekme konumu mudur?
5. Oyun, `G43`/`G43.4` üzerindeki bir `H` kelimesini ve `G41`/`G42` üzerindeki bir `D` kelimesini reddediyor mu veya yok sayıyor mu?
6. B göstergesi 360 deg'de başa mı döner, yoksa birden çok turu kapsayan bir değer mi tutar (örneğin 720)?
7. En yüksek mil devir sayısı nedir ve kaç alet yuvası vardır?
8. Oyun, programın başındaki `%` işaretini ve `O` numarası satırını kabul ediyor mu?

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

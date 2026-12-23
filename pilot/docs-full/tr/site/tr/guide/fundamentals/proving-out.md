+++
title = "Bir programı deneyerek doğrulama"
description = "Simülasyon, doğrulama ve ret mesajlarının anlamı, kuru çalıştırma, tek tümce ve ilk parça kontrolü."
weight = 7
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

Bir program, bir yolun güvenli olduğu ve doğru malzemeyi kaldırdığı yönünde bir iddiadır. Bunu, her biri bir çarpışmadan daha ucuz olan aşamalarla doğrulayın:

1. Ham parçanın kesimini **Simulate** ile simüle edin ve sonucu modelle karşılaştırın.
2. Tezgâhta, mil kapalı ve alet parçanın epeyce üzerindeyken (örneğin Z ofseti yükseltilmiş olarak) **kuru çalıştırma** yapın ve beklenmedik herhangi bir şeye karşı tüm yolu izleyin.
3. İlk kesimleri **tek tümce** modunda yapın: her seferinde bir satır, ilerleme ve hızlı hareket override ayarları kısılmış, bir eliniz durdurma düğmesinde ve kalan mesafeyi izleyerek.
4. **İlk parça.** Bir parça için kesim yapın, onu ölçün ve ancak bundan sonra seriyi çalıştırın.

Yazılım, kendisine verilen model, ham parça, alet ve tezgâh bilgilerini denetler. Girmeyi unuttuğunuz bir bağlama pabucunu veya yanlış bir alet boyunu göremez.

## CamCraft ne yapar

- **Simulate**, programı ham parça üzerinde oynatır. **Deviate**, malzemenin kaldığı veya programın model yüzeyini aşıp parçanın içine kestiği yerleri renklendirir; **Frame rest** ve **Frame gouge** ise bunların her birinin en kötü noktasına gider. **Paths**, önbellekteki alet yollarını birlikte gösterir.
- **Verify**, **Post** sırasında çalışır. Programı yalnızca her operasyon oluşturulmuş ve güncel olduğunda, hiçbiri engelleyici bir uyarı taşımadığında ve programın tamamı denetimden geçtiğinde yazar: parçada oyma yok, hiçbir hareket bir bağlama aparatına çarpmıyor, hiçbir hızlı hareket ham parçanın içinden geçmiyor ve hiçbir hareket takılı tezgâhın belirttiği bir sınırı aşmıyor. Bkz. [Post işleme](@/guide/check-and-post/posting.md).
- **Ret ne anlama gelir.** Mesaj, operasyonu ve sorunu belirtir. Oyma nedeniyle ret, simüle edilen kesicinin model malzemesini kaldırdığı anlamına gelir; uyarı nedeniyle ret ise işaretlenen hareketleri belirtir ve bunlar görünüm alanında işaretlidir. Sık karşılaşılan mesajların tablosu [Ret mesajını okuma](@/guide/reference/refusals.md) ve [Sorun giderme](@/guide/reference/troubleshooting.md) sayfalarındadır.
- **Neden uyarmak yerine reddediliyor.** Bir iletişim kutusundaki uyarı tıklanıp geçilir ve program yine de post edilir. Çıktının aleti parçaya veya bir bağlama aparatına sürebileceği durumda CamCraft hiçbir şey yazmaz ve mevcut dosyaya dokunmaz. Bilgi notları, post işlemini bekletmeden operasyonda gösterilir. Tepecik kalitesi, tarama sistemi arama mesafesi, kesme ağzı erişimi, giriş seçimi ve takım kavraması bunlara örnektir. Kesime başlamadan önce bu notları okuyun; bir not, çarpışma denetimlerinin yerini tutmaz.
- **"Değerlendirilmedi", "sorun yok" demek değildir.** Bütçesinin sınırına ulaşan bir gizli malzeme taraması, değerlendirilmedi olarak bildirilir ve post işlemini bekletir. Bu durum hiçbir zaman sıfır kalan malzeme sayılmaz. Programın ham parça simülasyonu tamamlanamazsa nedenini bildirir. Post işlemi yalnızca güncel operasyon denetimleri programı kapsıyorsa ve gerekli diğer denetimler geçiliyorsa sürebilir; aksi halde reddedilir. Envelope modunda, doğrusal ve dik konumlu bir parmak freze veya köşe radyüslü freze kesimi, model katısına karşı parçayı oyma açısından denetlenir; bu aletlerle yapılan her yay veya eğik kesim, güvenli tarafta kalınarak oyma sayılıp reddedilir. Bu kesicilerle yapılan bir 3D Finish Waterline için Envelope ardından kalan ham parçayı ölçer: seviyeler arasındaki basamak izleri bir tepecik notu olarak gösterilir; kesiciden daha dar bir köşedeki ham parça ise adıyla belirtilir (MCP türü `rest_unformed`) ve post işlemini bekletir. Diğer düz uçlu veya köşe radyüslü freze kesimlerinin hiçbirinde Envelope kalan ham parçayı ölçmez. Dik konum geometri denetimi tamamlandıktan sonra `flat or bull-nose rest unmeasured from move <n>` bildirir (MCP türü `rest_unjudged`) ve kalan ham parçayı sıfır saymak yerine post işlemini bekletir. Değerlendirilemeyen bir yay veya eğik kesim ise bu kalan malzeme uyarısı olmadan oyma bildirir. (3D Finish, parmak frezeyi veya köşe radyüslü frezeyi yalnızca Waterline deseninde kabul eder; diğer Envelope frezeleme operasyonları hâlâ bilye frezesi gerektirir.)
- **Bilye frezesinin erişemediği ham parça.** Dik konumlu bir bilye frezesi pasosunda, parçanın kendi malzemesinin altında gizli kalan ve bilye frezesinin yukarıdan aşağı hiçbir duruşuyla üstündeki parçayı kesmeden dokunamayacağı ham parça (kapalı bir çapraz delik, bir serbest kesme) derinliği ve yeriyle belirtilir (MCP türü `beyond_reach`) ve post işlemini bekletmez: onu başka bir kurulumun veya bir serbest kesme frezesinin kesmesi gerekir. Eğik bir pasoda bu ham parça, pasonun kalan ham parçası olarak kalır ve post işlemini bekletir; boyunlu bir bilye frezesinde erişim boyunda biter, bu yüzden bir çatının altında kalan ham parça, boyun o çatının altından geçebilecek olsa bile post işlemini bekletir.
- **Setup sheets**, operatör için her kurulumun aletlerini değiştirme sırasına göre ve tahmini süreyle listeler.

Yeşil yanan bir denetim kapısı garanti değildir. Her yeni programda yukarıdaki kuru çalıştırma, tek tümce ve ilk parça kontrolü adımlarını uygulayın.

## CamCraft'ta ham parça simülasyonu

Aşağıdaki maddeler, ham parça simülasyonunun bu sürümde ne yaptığını açıklar:

- Etkin kurulumun Stock satırı Browser'da gizliyken, simülasyon oynatma denetimlerinin altındaki satırda şu yazar: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Ham parça gizli olduğu için malzeme kaldırma gösterilmiyor. Görmek için Browser'da Stock satırını gösterin.)
- Programda birden fazla kurulum varsa simülasyon kesilmemiş ham parçayı gösterir. Bu yalnızca görüntüleme içindir. Oynatma kartında "Uncut stock shown (display only)" (Kesilmemiş ham parça gösteriliyor, yalnızca görüntüleme) yazar ve görünümün üstündeki satır, operasyonların kullandığı ham parçayı belirtir; örneğin "the operations of Setup2 use what Setup1 leaves behind" (ikinci kurulumun operasyonları birinci kurulumdan kalanı kullanır). Böyle bir kurulumun ayarlar sayfasında da bu yazar.
- Alan motoru, geniş bir aletin uzun pasolarını ve derin dalma hareketlerini parçalar halinde keser. Geniş bir aletin kısa bir hareketi de kesim yapar. Önceden alan motoru, sütun motorunun kestiği hareketleri reddediyordu.
- Tam sayıda hücreden birkaç kayan noktalı sayı adımı daha uzun olan bir ham parça kenarı için fazladan sütun, dilim veya karar hücresi oluşturulmaz.
- Örnekleme kafesinin üzerine denk gelen bir kesim tabanı, örnekleri her iki işaretten çok küçük değerler verdiğinde de marching tetrahedra yöntemiyle geçerli, kapalı bir katı oluşturan bir ağa dönüştürülür.
- Kapalı ağ denetimi, yalnızca tek sayıda fasete ait kenarı değil, dört veya daha fazla fasete ait kenarı da reddeder. Böyle bir ağ için marching tetrahedra yöntemine geri dönülür.
- Ham parça dışa aktarma, işlenmiş ham parça ağını kapalı bir katı olarak yazar; köşelerinin birbirine STL dosyasının kayan nokta hassasiyetinden daha yakın olduğu yerlerde de bunu yapar. Yazmadan önce, dosyada çakışan köşeleri birleştirir ve denetler.
- Bitmiş parçanın içinden geçen dikey bir frezeleme hızlı hareketi engellenir. Eski finiş önbellekleri yeniden oluşturulmalıdır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

+++
title = "Rijitlik, tırlama ve sehim"
description = "Uzun aletler, ince cidarlar ve gevşek kurulumlar neden kötü kesim yapar ve neyi değiştirmek gerekir."
weight = 4
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

**Alet boyunun çapa oranı.** Bir alet konsol kiriş gibi eğilir: sehim, dışarıda kalan boyun küpüyle artar ve çapın dördüncü kuvvetiyle azalır. Dışarıda kalan boy çapın kabaca dört katını aştığında alet daha hafif kesimler gerektirir; altı katı civarını aştığında ise çok daha hafif kesimler gerektirir. Sehim yapan bir alet konik bir cidar keser ve parça altta üsttekinden daha geniş kalır.

**İnce cidarlar ve tabanlar.** İnce bir cidar aletten uzağa esner, geri yaylanır ve sonra yeniden kesilir; bu da tırlamaya, ölçü hatasına ve kaba bir yüzeye yol açar. İnce bir taban da eksenel yük altında aynısını yapar.

**Rijitlik için ham parça bırakın ve finişini en son yapın.** Parça henüz kalın ve rijit bir blokken kaba talaş alın. Bir finiş paso ek ölçüsü bırakın ve ince unsurları hafif bir son pasoda ölçüsüne kesin; cidarın aletin altında kalan kesilmemiş malzemeyle desteklenmesi için bunu tercihen birkaç sığ pasoda yapın.

**Parça hareketi.** Kesme, malzemedeki gerilimi serbest bırakır ve bağlama, ince bir parçayı çarpıtabilir. Herhangi bir tarafa finiş paso uygulamadan önce iki tarafı da kaba talaşla işlemek ve finiş pasodan önce parçayı çözüp hafifçe yeniden bağlamak, parçanın oturmasını sağlamanın yaygın yollarıdır.

**Tırlama olduğunda.** Tırlama, kendi kendini besleyen bir titreşimdir: düzenli bir ses tonu ve dalgalı bir yüzey. Her seferinde tek bir şeyi değiştirin: radyal kavramayı azaltın, dışarıda kalan boyu kısaltın, iş parçası bağlamayı kontrol edin ve ardından devir sayısını biraz artırın veya azaltın (rezonanstan kaçınan devir deneyerek bulunur). Aynı devirde ilerlemeyi düşürmek, talaş fazla inceldiği için genellikle durumu kötüleştirir.

## CamCraft ne yapar

- Passes sekmesindeki **Stock to leave**, finiş paso ek ölçüsüdür: kaba talaş modele bu miktar kala durur ve sonraki bir operasyon bunun finişini yapar. Finişi en sona sıralayın; bkz. [Operasyon sırası](@/guide/check-and-post/order-of-operations.md).
- **Kontur tutma köprüleri** (köprü sayısı, genişliği ve yüksekliği), profili işlenen bir parçayı, dış hattının kesimi sırasında ham parçaya bağlı tutar.
- **Yanal adım, talaş derinliği ve takım kavraması** operasyon bazındadır; bu yüzden ince bir cidardaki hafif bir finiş paso, kendi ayarlarına sahip ayrı bir operasyondur.
- **Tutucular ve dışarıda kalan boy** alette saklanır ve bunlarla çarpışmalar denetlenir ([Alet seçimi](@/guide/fundamentals/tool-selection.md)).
- **Workholding** ve bağlama aparatları kuruluma aittir ve bağlama aparatıyla çarpışmalar denetlenir; bkz. [İş parçası bağlama](@/guide/set-up/workholding.md).

CamCraft alet sehimini, parça esnemesini veya tırlamayı modellemez. Bir cidarın fazla ince veya bir aletin bir kesim için fazla uzun olduğu konusunda sizi uyaramaz. Bu değerlendirme ve ilk kesim kontrolü size aittir.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

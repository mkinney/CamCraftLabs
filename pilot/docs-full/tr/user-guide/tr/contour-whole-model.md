> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Tüm model üzerinde 2D kontur

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Hiçbir yüzey veya kenar seçilmemiş bir **2D Contour** kontur operasyonu, parçanın tamamının çevresinde kesim yapar. Parça Top Z'nin altında dışa doğru genişlediğinde (bir omuz, bir basamak, bir pah), kontur daha aşağıdaki her daha geniş ana hattı Bottom Z'ye kadar izler.

## Yeni bir ana hat Top Z'den itibaren kademeli olarak aşağı iner

Kontur, ham parçanın ana hattını bilmez. Parçanın dışındaki malzemenin Top Z'ye kadar, ham parça Top Z'nin üzerine çıkıyorsa ham parçanın üstüne kadar yükseldiğini kabul eder. Kendisinden önce yapılan her kesim pasosunun dışına taşan bir ana hat, Top Z'den aşağıya doğru, her seferinde bir talaş derinliği inilerek kesilir. Yeni ana hattın ilk pasosu, o ana hattın ortaya çıktığı seviyede hiçbir zaman malzemeye gömülmez.

## Dikeye çok yakın bir pahın ince şeridi

Kendisinden önce kesilen pasoların 0.05 mm'den daha az dışına taşan bir ana hat için Top Z'den itibaren kademeli inilmez. Yalnızca kendi seviyesinde kesilir. Bu paso, önceki pasoların dışında kalan ince şeridi de, Top Z'den pasonun seviyesine kadar tüm yükseklik boyunca, tek kesimde alır.

Bu durum, dikeye çok yakın bir pahta veya hafif bir koniklikte ortaya çıkar: her derinlik bandı bu durumda 0.05 mm'den daha az genişler. Ölçülmüş bir örnek: derinliğin her mm'si için 0.02 mm genişleyen yuvarlak bir pah, 2 mm talaş derinliğiyle 0.04 mm genişliğinde şeritler bırakır. Son bant, kendi şeridini Top Z'den Bottom Z'ye kadar 20 mm yükseklikte keser.

Böyle bir kesimin radyal kavraması, hafif bir finiş pasosunda olduğu gibi 0.05 mm'nin altındadır, ancak kesimde olan kesici ağız boyunun tamamında etkilidir. Aletiniz veya malzemeniz bunu kaldıramıyorsa daha küçük bir talaş derinliği kullanın veya pahı ayrı bir operasyonla kesin.

## Konturun verdiği notlar

- "the outline changes between Z a and Z b but has no floor level there" (ana hat Z a ile Z b arasında değişiyor, ancak orada taban seviyesi yok): iki derinlik bandı arasındaki bir cidarda, aletin parçaya değmeden durabileceği bir seviye yoktur. O cidar kesilmez. Daha küçük bir talaş derinliği kullanın.
- "the ring at (x, y) has no floor level between Z a and Z b" ((x, y) konumundaki halkanın Z a ile Z b arasında taban seviyesi yok): başka ana hatları kesen bir bandın tek bir ana hattı için aynı durum.
- "stock stays near (x, y) between the sweeps of two outlines" ((x, y) yakınında, iki ana hattın süpürme alanları arasında ham parça malzemesi kalıyor): kontur, iki ana hattın çevresindeki pasolar arasında kalan ham parça malzemesini temizlemez.
- "levels below skipped" (alttaki seviyeler atlandı): bir ana hat, parçanın dolu malzemesi üzerinde sona erer ve sonraki hiçbir bant onun altındaki seviyeleri kesmez (kesim yapmaz). Parçanın kesitinin alınamadığı yerde ise kontur, bunun yerine orada durur ve bunu adıyla bildirir. Aşağıya doğru daralan bir delik böyle bir not vermez: daha dar olan delik bir sonraki bantta kesilir.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# İş orijini nerededir ve nasıl değiştirilir

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Her kurulumun tek bir iş orijini (WCS) vardır. Bu, programın X0 Y0 Z0 dediği noktadır ve tezgahta takımı değdirerek sıfırladığınız noktadır. Tezgahın sıfırı ile CamCraft'in orijini aynı nokta değilse program yanlış yerde, örneğin parçanın üzerindeki boşlukta kesim yapar. İlk kesimden önce bunu kontrol edin.

## CamCraft orijinin yerini nerede belirtir

- **WCS sayfası** (tarayıcıda bağlamanın **WCS** satırına tıklayın). Başlığın altındaki satır, orijinin nerede olduğunu sözle belirtir, örneğin `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Bağlama föyü**, aynı ifadeyi WCS numaralarının altındaki `origin:` satırında verir.
- **Görünüm alanı**, orijini WCS eksen üçlüsü olarak çizer.

Bu ifade orijini ham parça kutusuna göre, ham parça yoksa modelin sınırlarına göre tarif eder. Sol ve sağ X boyunca, ön ve arka Y boyunca (siz ön tarafta, -Y yönünde durursunuz), alt ve üst ise Z boyuncadır. Kutunun bir köşesinde, bir kenar ortasında veya merkezinde olmayan bir orijin ise kutunun sol yanından, önünden ve üstünden olan mesafelerle verilir.

Bu ifade ham parçayı her zaman, tezgahın önünden bakıldığında tezgah tablasında durduğu haliyle adlandırır. Bu, parçası hizalanmış veya yeniden bağlanmış (ters çevrilmiş veya döndürülmüş) bir bağlamada ve döndürülmüş bir iş orijiniyle de geçerlidir: ham parça kutusu tablaya yerleştirilir ve orijini döndürmek, sıfır noktasının bulunduğu köşeyi değil, programın eksenlerini değiştirir.

Yeni bir bağlamanın orijini, siz yerleştirene kadar dünya orijinindedir.

## Nasıl değiştirilir

WCS sayfasında şunlardan birini yapın:

- dokuz **Anchor on** noktasından birine tıklayın (Z seviyesini seçtikten sonra); bu, orijini hemen yerleştirir; veya
- **X / Y / Z origin** değerlerini ve açıları yazın, ardından sayfanın alt kısmında **Close** düğmesinin yanındaki **Set origin** düğmesine tıklayın. Yazılmış olup uygulanmayı bekleyen bir şey yokken düğme soluk görünür.

Yazılan değerler henüz uygulanmamışken alt bilgi alanında **Origin not applied** görünür. Sayfayı kapatmak bu değerleri uygulamaz. Çeyrek dönüşler ve **Level** hemen uygulanır.

Sayfanın altındaki iş parçası sıfır noktası açılır listesi (G54-G59) yalnızca post işlemcinin yazdığı sözcüğü seçer. Orijini taşımaz.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

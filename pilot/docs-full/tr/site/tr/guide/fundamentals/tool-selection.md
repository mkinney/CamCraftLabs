+++
title = "Alet seçimi ve erişim"
description = "Erişen en kısa aleti seçmek ve CamCraft'in erişimi ve tutucuları nasıl denetlediği."
weight = 2
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

**Erişen en kısa alet.** Bir aletin rijitliği, desteklenmeyen boyunun küpüyle azalır. Tutucu için güvenlik mesafesi bırakarak en derin özelliğe erişen en kısa aleti ve en az çıkma boyunu (tutucunun alın yüzünden uca kadar olan uzunluk) kullanın. Bkz. [Rijitlik](@/guide/fundamentals/rigidity.md).

**Parçaya göre çap.** Bir alet, kendi yarıçapından daha keskin bir iç köşe kesimi yapamaz; bu nedenle en küçük iç köşe radyüsü, o köşenin finiş pasosunda kullanılabilecek en büyük aleti sınırlar. Kaba talaş için daha büyük bir alet kullanılabilir; ardından daha küçük bir alet kalan malzemeyi temizler (artık malzeme işleme, bkz. [Alet yolu stratejisi](@/guide/fundamentals/toolpath-strategy.md)). Dar bir cepte alet, hareket edecek yer kalacak şekilde en dar genişliğe de sığmalıdır.

**Ağızlar ve malzeme.** Daha az ağız, talaşa daha fazla yer bırakır; bu, yumuşak, yapışkan malzemelere ve derin yivlere uygundur. Daha fazla ağız, aynı diş başına ilerlemede daha yüksek ilerleme hızına olanak tanır ve sert malzemede daha iyi bir yüzey kalitesi verir. Karbür, HSS'ye göre daha hızlı çalışır ve daha rijittir, ancak darbe altında daha kolay kırılıp ufalanır.

**Tutucu güvenlik mesafesi.** Tutucu, kesici aletten daha geniştir. Bir cidar boyunca aşağıya veya bir cebin içine erişirken tutucu ya da sap, uçtan önce parçaya veya bir bağlama pabucuna çarpabilir.

## CamCraft ne yapar

Bir alet; çapını, ağız boyunu, sap çapını ve boyunu, tutucu çapını ve boyunu, ağız sayısını, kesici kenar malzemesini ve merkeze kadar kesim yapıp yapmadığını saklar. Tutucu, modellenmiş bir gövde, bir ağ veya çizilmiş bir profil de olabilir; bu durumda denetimler düz bir silindir yerine bu gövdeyi okur.

- **Delik delmede erişim, yol oluşturulurken denetlenir.** Bir matkap, malzemeye kullanılabilir ağız boyundan daha derine giremez ve tutucusu her hareket boyunca ham parçaya değmemelidir. Her iki denetim de, yol post'a ulaşamadan önce, ilgili öğeyi adıyla belirterek reddeder.
- **Frezeleme erişim notları**, aletin ağız boyundan daha derine kesim yapan bir cep, Adaptive, Offset veya 2D kontur operasyonunu belirtir. Not tek başına post işlemini durdurmaz; buna sap ve tutucu çarpışma denetimleri karar verir.
- **Çarpışmalar, simülasyonu yapılan program üzerinde denetlenir.** Simülasyon; sapın veya tutucunun malzemenin içinden geçtiği, bir hareketin aleti bir bağlama aparatının içinden geçirdiği ve bir hızlı hareketin ham parçanın içinden geçtiği hareketleri işaretler. İşaretlenen hareketler görüntü alanında gösterilir ve işaretli bir program post edilmez. Bir hareket, yaylar ve helisler dahil, noktalarının her birinin yüksekliğinde değerlendirilir: bir deliğin dibinden yukarı tırmanan helisel bir geri çekme veya diş açma frezesi, sapının ya da tutucusunun bir cidarın yanından cidarın üst kenarının altında geçtiği yerde adıyla belirtilir; bir cidarın yanından ancak onu aştıktan sonra aşağı inen bir yay ise belirtilmez.
- **Tezgahın alet sınırları** (magazinin kabul ettiği alet boyu ve çapı), bağlı tezgah bunları belirtiyorsa ona göre denetlenir.

CamCraft'te bulunmayan şey, "bu parçadaki en küçük iç yarıçapın aletinizle karşılaştırılması" için ayrı bir rapordur. Bir köşe için fazla büyük olan alet orada yalnızca malzeme bırakır; **Deviate** kalan malzemeyi gösterir ve daha küçük bir aletle artık malzeme işleme bu malzemeyi alabilir.

Tutucu ve çıkma boyu terimleri için [Operasyonlar](@/guide/operations/_index.md) sayfasına ve [sözlüğe](@/guide/reference/glossary.md) bakın.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

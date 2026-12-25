+++
title = "5 eksen eş zamanlı"
description = "Alet ekseni hareket ederken Swarf, akış, kontur ve kaba talaş: öne eğim, yana eğim ve eğim sınırı."
weight = 4
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

5 eksenli eş zamanlı işlemede **alet ekseni parçaya göre hareket eder**, doğrusal eksenler de buna eşlik eder. Makine kafayı, iş parçasını veya her ikisini döndürebilir. CamCraft'ta bunun için sekiz operasyon vardır: 5 eksenli kontur, 5 eksenli paralel, 5 eksenli akış, Swarf, Gelişmiş Swarf, Çok eksenli kaba talaş, Çok eksenli kontur ve Çok eksenli çapak alma; hepsi **Multi-axis** grubundadır. Her operasyonun ayarları, varsayılanları, öne eğimi, yana eğimi, maks. eğimi, saptan kaçınması ve retleri [Çok eksenli operasyonlar](@/guide/multi-axis/operations-multiaxis.md) başvuru sayfasındadır. Bu sayfa, o başvurunun dışında bıraktıklarını ele alır: makine ile postprosesörün sunması gerekenler, denetimler ve bir reçete.

## Gerekenler

- İki yönde eğilen bir makine: `tilthead.mch`, programla gelen dosyalar arasında iki eğilen döner ekseni olan tek dosyadır. Örnek beşik tabla `ac-trunnion-mach4.mch` A ile eğilir ve parçayı C ile döndürür, ancak postprosesörü `mach4.cps` eş zamanlı hareketi reddeder. Doosan ve microARC 4 dosyalarında tek bir A tablası vardır; bu tabla bir poza yalnızca A eksenine dik düzlemde ulaşabilir; makine denetimi ulaşamadığı pozu reddeder.
- TCP yazan bir postprosesör: `fanuc.cps` veya `doosan-dnm.cps`. Programla gelen diğer tüm postprosesörlerde bu eş zamanlı 5 eksen modu yoktur. Tormach ve Haas postprosesörleri, X etrafında sürekli A çalışmasını destekler; bu farklı bir moddur. Mach4 postprosesörü yalnızca indeksli AC çalışmasını destekler. Haas postprosesörü ayrıca A B beşik tablada TCP olmadan bir eş zamanlı bölüm yazar: mafsal konumlarını kendisi çözer ve bunları G93 ters zaman ile yazar (bkz. [Postprosesten geçirme](@/guide/check-and-post/posting.md)).

## Checks

Bkz. [Denetimler](@/guide/multi-axis/checks.md). Kısaca: makine denetimi pozlu hareketleri döner eksen hareket mesafesine göre değerlendirir, eğik alet erişim kuralları sapı ve takım tutucuyu parçaya ve bağlama aparatlarına karşı değerlendirir, ham parça simülasyonu ise pozlu programları değerlendirmez.

## Reçete: regle yüzeyli bir cidarın Swarf ile perdahlanması (perdahlama)

1. `tilthead.mch` dosyasını `fanuc.cps` veya `doosan-dnm.cps` ile birlikte yükleyin.
2. Regle yüzeyli cidarı olan bir parçayı içe aktarın (kanatlı veya konik bir yan cidar).
3. Bilye frezesi türünde bir aletle **Swarf** ekleyin. Öne eğimi ve yana eğimi sıfırda bırakın, Max tilt değerini 90 yapın ve **Stepover** alanını, değerini Cusp height belirlesin diye boş bırakın.
4. Çalıştırın. Model çift eğrilikliyse ret mesajı bunu belirtir; bunun yerine **5-Axis Parallel** kullanın.
5. Postprosesten geçirin, ardından kesimden önce makine denetimini ve varsa uyarıları okuyun.

## Uygulanmayanlar

- Herhangi bir makine yapılandırması için geçerli genel tekillik önleme. Desteklenen A/B mafsal çözücüsü önceki durumunu korur ve kesim sırasındaki dal değiştirmelerini reddeder, ancak her kumandanın döner eksen dinamiğini modellemez.
- Makine gövdeleri için eksiksiz bir çarpışma simülasyonu. Tanımlanmış bir mil gövdesi bağlama aparatı denetimlerine katılır; bu, her makine kafası, tabla, kablo veya başka bir parça için güvenlik mesafesi olduğunu kanıtlamaz.
- Pozlu bir programın ham parça simülasyonunda değerlendirilmesi.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

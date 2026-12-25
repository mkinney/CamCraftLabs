+++
title = "Su jeti ile kesim"
description = "Waterjet Profile operasyonu: kesim genişliği (kerf), kesim yönü, giriş ve çıkış yolları, tutma köprüleri, gerektirdiği su jeti tezgahı ve post ile karşılaşma olasılığınız en yüksek retler."
weight = 7
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki **Waterjet** grubunun tek türü olan **Su jeti profil** için başvuru sayfasıdır. Sekmelerin kendisi ve bir tıklamanın neyi seçtiği için o sayfaya bakın; bir reddin genel olarak ne anlama geldiği için [Bir reddi okuma](@/guide/reference/refusals.md) sayfasına bakın.

Uzunluklar mm (inç belgesinde inç), ilerleme hızları mm/min (in/min), süreler saniye cinsindendir.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

## Makine, alet ve post işlemci

**Bir su jeti tezgahı.** Waterjet Profile, tezgahı su jeti olan bir kurulum gerektirir (bkz. [Tezgahlar](@/guide/check-and-post/machines.md)).

**Bir nozül.** Alet bir **Waterjet nozzle** öğesidir ve çapı kesim genişliğidir (kerf). Başka bir alet türü reddedilir ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (su jeti profili başka bir alet değil, su jeti nozülü takar; nozülün çapı kesim genişliğidir)).

**Bir su jeti postu.** Genel ISO aşındırıcılı su jeti postu (`waterjet-iso.cps`) yalnızca su jeti tezgahlarına hizmet eder. Her kontur için jeti açıp kapatır ve G2/G3 olmayan bir kumanda için yayları düz çizgiler olarak gönderebilir. Jet kancaları olmayan bir post bir su jeti bölümüyle karşılaştığında, post uyarıları onu adıyla belirtir ("... does not define onJetOn / onJetOff - use a waterjet post" (post bu jet kancalarını tanımlamıyor; bir su jeti postu kullanın)).

## Su jeti profil

{{ <icon name="op-waterjet-profile" /> }} ![Jetin, hurdadaki bir delme noktasından yay biçimli bir giriş yolu boyunca ve sacın dış profili çevresinde ilerleyişinin üstten görünümü.](../../../operation-paths.svg#WaterjetProfile)

**Amaç:** düz sacdan parça kesimi: her kontur için bir boydan boya kesim, fire tarafına kaydırılan kesim genişliği (kerf), hurdada başlayan giriş yolları ve parçayı serbest bırakan ana hattan önce kesimi yapılan delikler.

**Seçimler:** Geometry sekmesinde, kesimi yapılacak kapalı konturlar ve açık hatlar. Seçim yapılmazsa modelin boydan boya siluetinin kesimini yapar.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Geometri | Kerf genişliği | Nozül: nozülün çapı |
| Geometri | Düzeltme | Bilgisayarda (ötelenmiş yol); veya kumandada (G41/G42) |
| Geometri | Yön | Dış CW, delikler CCW; veya Ters: dış CCW, delikler CW |
| Geometri | Açık yol tarafı | Merkez çizgisi üzerinde |
| Geometri | Yayları doğru parçaları olarak gönder | kapalı (açıkken doğru toleransı 0.01) |
| Yükseklikler | Güvenlik mesafesi (jet kapalı) / Sacın üstü / Sacın altı | kurulumdan |
| Paso sayısı | Tutma köprüleriyle tut | kapalı |
| Giriş hareketi / Çıkış hareketi | Giriş/çıkış yolu şekli | Yay |
| Giriş hareketi / Çıkış hareketi | Giriş yolu uzunluğu / Çıkış yolu uzunluğu | 3 / 2 |
| İlerleme hızları | Kesim ilerlemesi | 100 |
| İlerleme hızları | Delme süresi / Aşındırıcı gecikmesi | 1 / 0 |

**Kesim genişliği (kerf).** Yol, jetin merkezidir: her kesim hareketi, fire tarafında parçadan kesim genişliğinin yarısı kadar uzakta durur. Sacın üstünde bir boydan boya kesim yapılır; derinlik kademesi yoktur.

**Tutma köprüleri.** **Hold with tabs**, parçayı sacda tutan **Tab width** genişliğinde kesilmemiş boşluklar bırakır. **Automatic tabs**, her dış konturun çevresine, keskin köşelerden uzak olacak şekilde, belirli sayıda köprüyü ya da her aralıkta bir köprüyü eşit olarak yerleştirir. Aralık verildiğinde iki köprü arasındaki hiçbir kesim bu aralıktan uzun olmaz: bir köprünün bir köşeden uzaklaştırılması gerekirse CamCraft bir köprü daha ekler. Bir köprü konumu, kendi X, Y noktasına en yakın konturu tutar. Bir kontur geçersiz kılması, noktasına en yakın kontura kendi otomatik köprülerini verir ya da hiç köprü vermez. **Suppress an automatic tab** (Passes sekmesi), verdiğiniz bir noktaya en yakın otomatik köprüyü, köprü genişliği artı kerf yarıçapı içinde kalıyorsa, çıkarır; diğer köprüler yerlerini korur. Hiçbir otomatik köprüyü belirtmeyen bir nokta ya da aynı köprüyü belirten iki nokta adı belirtilerek reddedilir. MCP `edit_operation`, listeyi `{"tabs": {"suppress": [[x, y]]}}` ile ayarlar. **Automatic tabs start offset** (Passes sekmesi), her konturun ilk otomatik köprüsünü en uzun kenarının ortasından kesim boyunca bu kadar kaydırır; diğerleri onu izler, sayı aynı kalır ve kaydırma konturun çevresinde başa döner. 0 (varsayılan), köprüleri her zaman oldukları yere yerleştirir. MCP `edit_operation` bunu `{"tabs": {"start_offset": 10}}` ile ayarlar.

**Köşe ilmekleri ve aşırı kesim.** [Plasma Profile](@/guide/operations/operations-plasma.md) operasyonunda olduğu gibi, kesimi belirtilen bir açı kadar veya daha fazla döndüren bir dış köşe, firede üçgen veya yay ilmeği alabilir; **aşırı kesim** ise her kapalı konturu başlangıç noktasının ötesine kadar kesmeye devam eder. Bunlar MCP üzerinden ayarlanır (`corner_loops` ve `overcut`), **In control** düzeltme ile reddedilir ve kerf ile birlikte parçaya ve komşularına göre değerlendirilir. Yeri olmayan bir ilmek kısaltılır ya da adı belirtilerek reddedilir.

**Giriş ve çıkış yolları.** Delme hurdada yapılır. Parçanın yanında yer bulamayan bir giriş veya çıkış yolu kısaltılır; dar bir delikte ise delme deliğin merkezinde yapılır.

**İlerlemeler.** Malzeme ve sac kalınlığı için kesim verilerini nozülün reçetesinden alıp girin. Varsayılan ilerleme hızı ve delme süresi yalnızca güvenli bir başlangıçtır.

**Sık görülen retler:** "waterjet profile: no contour to cut" (su jeti profili: kesimi yapılacak kontur yok); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (su jeti profili: sacın altı üstünden yukarıda); "the kerf width must be a positive number (it is ...)" (kesim genişliği pozitif bir sayı olmalıdır); "the cut feed must be a positive number (it is ...)" (kesim ilerleme hızı pozitif bir sayı olmalıdır).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

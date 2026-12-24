+++
title = "Alet yolu stratejisi"
description = "Adaptif ve geleneksel kaba talaş, aynı yönlü ve zıt yönlü frezeleme, finiş paso stratejileri ve artık malzeme işleme."
weight = 3
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

**Geleneksel kaba talaş**, bir cebi offset halkaları veya raster ile boşaltır. Köşelerde ve bir halka kapanırken alet aniden daha fazla malzemeyle temas eder, bu yüzden yük sıçrama yapar. İlerleme ve derinlik en kötü noktaya göre ayarlanmalıdır.

**Adaptif (sabit kavramalı) kaba talaş**, yolu, keskin dönüşler yerine yaylar kullanarak aletin kavraması her yerde belirlenen bir sınıra yakın kalacak şekilde oluşturur. Yük sabit olduğu için daha derin bir eksenel kesime ve daha yüksek bir ilerleme hızına olanak tanır ve aşınmayı tüm ağız boyuna yayar.

**Aynı yönlü ve zıt yönlü frezeleme.** Aynı yönlü frezelemede alet, temas noktasında ilerlemeyle aynı yönde döner: talaş kalın başlar ve ince biter. Genellikle daha iyi bir yüzey kalitesi verir, sürtünmeyi azaltır ve aleti kesime doğru çeker; bu nedenle boşluksuz bir tezgah gerektirir. Zıt yönlü frezelemede talaş ince başlar ve kalın biter, alet ise itilir. Sert bir yüzey tufalının kaba talaş işleminde bazen bu yöntem tercih edilir. Genellikle varsayılan, aynı yönlü frezelemedir.

**Yüzeye göre finiş paso stratejisi seçimi.** Dik cidarlar, sabit Z seviyelerini izleyen pasolara (waterline) uygundur. Az eğimli ve düz alanlar, yüzeyi raster şeklinde izleyen pasolara uygundur, çünkü waterline pasosunda yüzey düzleştikçe paso aralığı büyür. Tabanlar için tek bir düz paso uygundur. Çoğu 3D parça her ikisini de gerektirir: her stratejinin iyi olduğu yüzeylerde kesim yapması için eğime göre ayırın.

**Artık malzeme işleme.** Büyük bir aletten sonra köşelerde ve dar alanlarda malzeme kalır. Daha küçük bir aletle yapılan sonraki bir operasyon, her şeyi yeniden kesmek yerine yalnızca bu alanlarla sınırlandırılabilir.

## CamCraft ne yapar

- **Adaptive** bir operasyon türüdür (2D). Bu operasyonun **Method** ayarıyla **Spiral** veya **Trochoidal** seçilir; **Optimal load** ve **Stock to leave** ise Passes sekmesindedir. Trochoidal yöntemi ayrıca **Max engagement**, **Loop width** ve **Return** (**Auto**, **Microlift** veya **Retract**) ayarlarını sunar. **Forward step**, ayrı bir operasyon olan Trochoidal Slot'a aittir. 3D cepte de her seviye için bir adaptif strateji vardır.
- **Climb milling**, frezeleme türlerinin ilerleme ayarlarını içeren Feeds sekmesindeki bir onay kutusudur.
- **3D Finish**; Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph ve Flow seçeneklerini sunar. **Steep and shallow**, yüzeyi eğime göre ayırır ve her iki taraf için ayrı bir ayar sunar.
- **Rest roughing**, 3D cepteki bir onay kutusudur: kapatma basamakları, seviyelerin geride bıraktığı malzemeye kesim yapar. Bağlamalar arasında ham parça önceki bağlamadan taşınabilir; böylece sonraki denetimler öncekinin ne bıraktığını görür.
- Pencil finiş pasosu, daha büyük bir referans küresel aletin geride bıraktığı iç bükey köşeler boyunca ilerler.

Türlerin ve ayarlarının tam listesi [Operasyonlar](@/guide/operations/_index.md) sayfasındadır; bunların sıralanması [Operasyon sırası](@/guide/check-and-post/order-of-operations.md) sayfasında anlatılır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

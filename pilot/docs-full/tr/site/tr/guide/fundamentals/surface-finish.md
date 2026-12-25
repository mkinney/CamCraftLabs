+++
title = "Yüzey kalitesi ve tolerans"
description = "Yanal adım ve tepecik yüksekliği, finiş ek ölçüsü, tolerans ayarları ve kurulumlar arasında ölçüyü koruma."
weight = 6
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

**Tepecik yüksekliği.** Eğri bir yüzeyde yanal adımlarla ilerleyen bilye uçlu veya yuvarlak uçlu bir alet, pasolar arasında bir sırt bırakır. `R` yarıçaplı bir bilye ve `s` yanal adımı için sırt yüksekliği `h = R - sqrt(R^2 - (s/2)^2)` olur; bu yaklaşık `s^2 / (8R)` değerindedir. Hedeflenen bir yüksekliği elde etmek için yanal adım yaklaşık `sqrt(8 R h)` olur. Yanal adımı yarıya indirmek, kesim süresini iki katına çıkarma karşılığında sırtı dörtte bire indirir. Düz bir tabanda düz uçlu bir parmak frezeyle yanal adım sırt bırakmaz, ancak pasolar yine de üst üste binmelidir.

**Finiş ek ölçüsü.** Finiş paso için küçük ve eşit bir katman bırakın ve bunu hafif, sabit bir yükle kesin. Fazla az bırakılırsa finiş aleti düzensiz kaba talaş yüzeyinde sürtünür; fazla çok bırakılırsa alet sehim yapar.

**Modeldeki tolerans ile alet yolundaki tolerans.** Modelin boyutsal toleransları vardır (teknik resmin izin verdiği değerler). Alet yolunun ise kendine ait bir toleransı vardır: eğrilere kısa hareketlerle yaklaşmaktan doğan en büyük hata. Alet yolu toleransını parça toleransının epeyce içinde tutun; örneğin onun küçük bir kesri kadar. Daha dar bir değer, daha büyük programlara ve tezgahta daha yavaş harekete yol açar.

**Kurulumlar arasında toleransı koruma.** Her yeniden bağlama konum hatası ekler. Aralarındaki ilişkinin sıkı tutulması gereken unsurlar en iyisi aynı kurulumda kesilir veya delik büyütmeyle işlenmiş bir delik ya da işlenmiş bir yüzey gibi ortak bir referanstan konumlandırılır.

## CamCraft ne yapar

- **Cusp height**, frezeleme operasyonlarında bir ayardır. 3D finiş türlerinde bu, finiş bütçesidir: çizgiler ve seviyeler buna göre aralıklandırılır, böylece tepecik yaklaşık cusp height değeri kadar olur (kaba bir cusp height değerinde biraz daha fazla). Yanal adımın **Auto** olduğu yerde CamCraft onu cusp height değerinden ve aletten tepecik yasasına göre hesaplar; belirtilen bir yanal adım bunun yerine geçer.
- **Chord tolerance**, uydurulmuş çizgi ve yay sunan 3D finiş desenlerinde kullanılabilir. Bu hareketler modeli izlerken kiriş hatasını sınırlar. **Auto**, cusp height değerinin dörtte birini kullanır. Bu ayar, pasolar arasındaki sırt yüksekliğinden ayrı olarak, eğriye ne kadar yakın yaklaşılacağını belirler.
- 3D finiş pasosundaki **tepecik denetimi**, tolerans dışında kalan bir sırtı bildirir. Sırt, operasyon üzerinde gösterilir ve adıyla belirtilir; ancak bu bir kalite notudur ve post işlemini hiçbir zaman engellemez (ne parçaya fazla dalmadır ne de çarpışma).
- **Stock to leave**, finiş pasosu için bırakılan ek ölçüdür.
- **Setups**, ham parçayı ve iş parçası sıfır noktasını bağlamalar arasında taşır (**Carry stock and WCS over**); sonraki bir bağlama, önceki bağlamanın bıraktığı malzemeyi görebilir. Bkz. [Bağlamalar](@/guide/set-up/setups.md).

CamCraft modelden toleransları okumaz ve programlanan bir ölçüyü teknik resme göre denetlemez. Program, modelin geometrisine doğru giden bir yoldur; parçanın teknik resme uyup uymadığı ise parça ölçülerek belirlenir. Yeniden bağlamalar arasındaki kurulum doğruluğu sizin iş parçası bağlamanıza ve takımla sıfırlamanıza bağlıdır; CamCraft'in doğrulayabileceği bir şey değildir.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

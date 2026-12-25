+++
title = "Post işlemci ve tezgâha özgü farklılıklar"
description = "Başlangıç tümcesi, birimler, alet merkez noktası çıktısı ve yeni bir tezgâhta ilk programın kontrolü."
weight = 8
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## İlkeler

**Post işlemci bir lehçedir.** Aynı alet yolu farklı kumandalar için farklı yazılır: alet değişiminin nasıl çağrıldığı, sabit döngünün nasıl yazıldığı, bir kumandanın tek satırda hangi kelimeleri kabul ettiği.

**Güvenli bir başlangıç tümcesi.** Bir program, bir önceki programın geride bıraktığı duruma bağlı olmamalıdır. İlk tümce modları açıkça belirtir: mutlak konumlandırma (G90), kesici yarıçap düzeltmesi kapalı (G40), alet boyu düzeltmesi iptal (G49), sabit döngüler iptal (G80), iş parçası sıfır noktası (G54 ve benzerleri) ve düzlem. Ardından alet değişimi ve takım boyu telafisi gelir.

**İnç veya milimetre.** Son programın inç modunda bıraktığı bir kumanda, milimetre değerlerini inç olarak okur; bu 25 katlık bir hatadır. Birim, RS-274 uyarınca, herhangi bir hareketten önce kendi başına bir tümcede G20 (inç) veya G21 (milimetre) ile belirtilir.

**Alet merkez noktası (TCP) var mı, yok mu.** Eğilen eksenlere sahip bir tezgâhta kumanda, eksenler eğilirken alet ucunu programlanan noktada tutabilir (TCP; RTCP veya TCPM de denir, G43.4 gibi bir kelimeyle) ya da program eksen konumları cinsinden yazılabilir. Üç eksenli bir tezgâhta bunların hiçbiri yoktur.

**Yeni bir tezgâhın ilk programı.** Önce boş kesim yapın. Birimleri, iş parçası sıfır noktası ve alet boyu değerlerini tezgâhta kayıtlı olanlarla karşılaştırarak, mil dönüş yönünü ve tezgâhın alet değişimini nasıl yaptığını kontrol edin. Ardından [programı deneyerek doğrulama](@/guide/fundamentals/proving-out.md) adımına geçin.

## CamCraft ne yapar

- **Yerleşik post işlemciler** betiktir. Örnekler arasında Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera ve Fanuc Lathe bulunur. Kendinizinkini de yükleyebilirsiniz. Bağlama, kendi post işlemcisini ve tezgâhını seçer; bkz. [Bağlamalar](@/guide/set-up/setups.md) ve [Tezgâh türleri](@/guide/check-and-post/machines.md).
- **Başlangıç tümceleri.** Fanuc ailesi post işlemcisi her operasyonda mutlak modu, iş parçası sıfır noktasını, kesici yarıçap düzeltmesi kapalı, takım boyu telafisi iptal ve sabit döngüler iptal komutlarını, ardından alet değişimini ve takım boyu telafisini yazar. Hem Fanuc hem de Haas post işlemcileri XY düzlemini belirtir.
- **Birimler.** Belgenin **Program units** ayarı, ekran ve post edilen program için milimetre veya inç seçer. Tezgah dosyası bunu seçmez. Fanuc ve Haas post işlemcileri, herhangi bir hareketten önce kendi başına bir tümcede G21 (milimetre) veya G20 (inç) yazar. Carvera post işlemcisi, donanım yazılımı yalnızca milimetre kabul ettiği için inç belgesini reddeder. İlk tümceyi kumandanızın beklediği birimlerle karşılaştırarak kontrol edin.
- **Eğik çıktı.** Fanuc post işlemcisi, yol aleti eğdiğinde alet merkez noktası modunu (G43.4) etkinleştirir. Ara veri akışı, tezgâhı prizmatik tutan bir post işlemcinin eğik bir kaydı yeniden yorumlamak yerine reddedeceği şekilde tanımlanmıştır ([akış belirtimi](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Bkz. [Tezgâh türleri](@/guide/check-and-post/machines.md) ve [Çok eksenli operasyonlar](@/guide/multi-axis/operations-multiaxis.md).
- **Tezgâh dosyaları** bilgileri belirtir (eksen hareket mesafesi, mil devri aralığı, alet değiştirici, rijit kılavuz çekme, soğutma sıvısı kodları) ve program, belirtilen bu bilgilere göre denetlenir. Tezgâh dosyası, gerçek bir tezgâhın güvenli olduğunun garantisi değildir: içindeki değerleri el kitabıyla karşılaştırarak kontrol edin. Yeni bir tezgâhın belgelenmesi [tezgâh tanıtma kılavuzunda](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) anlatılır.

Post çıktısı her zaman bir ilk taslaktır. İlk programı çalıştırmadan önce kumandanızın el kitabıyla karşılaştırarak satır satır okuyun. Bkz. [Post işleme](@/guide/check-and-post/posting.md).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

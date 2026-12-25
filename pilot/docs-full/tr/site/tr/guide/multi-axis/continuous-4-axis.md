+++
title = "Sürekli 4 eksen: döner eksen operasyonları"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow ve Rotary Guided: döner eksende perdahlama ve kaba talaş işlemleri."
weight = 3
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Sürekli 4 eksenli işlemede alet keserken döner eksen döner. CamCraft'ta bu, beş **Rotary** operasyonunu kapsar: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow ve Rotary Guided. İlk üçü, mil veya kam ham parçası gibi dönel bir şekli işler. Rotary Flow, seçilen kılavuz zincirler arasındaki bandı işler; Rotary Guided ise seçilen kılavuz zincirlerin yönlendirdiği, parça boyunca giden pasolar çalıştırır. Bunların ayarları, varsayılanları ve ret durumları [Çok eksenli operasyonlar](@/guide/multi-axis/operations-multiaxis.md) başvuru sayfasındadır; bu sayfa, o başvurunun kapsamadığı konuları ele alır: eksenin makineyle nasıl eşleştiği, ilerleme, post işlemciler ve uygulamalı bir örnek.

## Eksen nasıl bulunur

Passes sekmesinde **Rotation axis**, operasyonun eksen yönünü belirtir. Operasyon ekseni yoksa CamCraft, takılı makinenin döner eksen çizgisini iş parçası sıfır noktasından geçecek şekilde kullanır. İkisi de belirtilmemişse ekseni ağa uydurarak bulur. Model, belirlenen eksenle uyuşmalıdır. Uyuşmazlık reddedilir ve mesajda adı belirtilir.

İş parçası sıfır noktasını döner eksenin merkez çizgisine yerleştirin. X etrafındaki bir A tablasında eksen X boyunca uzanır. Post çıktısındaki harf takılı makineden gelir: Doosan DNM, microARC 4 veya HRT210 üzerinde A, `millturn.mch` üzerinde ise C. Post sırasındaki makine denetimi, erişimi ve eksen hareket mesafesini yine değerlendirir.

## Döner eksen hareketinde ilerleme

`tormach.cps`, X etrafındaki eşzamanlı A hareketlerinde ters zamanlı ilerleme (`G93`) kullanır. Bunun süresi iki süreden uzun olanıdır: aletin, post çıktısındaki yörünge boyunca operasyonun ilerleme hızıyla gitme süresi ve A ekseninin, makine dosyasının belirttiği hızda dönme süresi. Yalnızca A eksenini döndüren bir hareket, F değeri derece/dakika olacak şekilde `G94` modunda kalır. `G93` ilerlemesi olmayan her hareketten önce ve bölüm sonunda `G94` geri gelir. Makine dosyası A hızını (`max_normal_speed`) belirtmelidir; aksi halde post işlemci reddeder. [İlk sürekli 4 eksenli programınız](@/guide/getting-started/first-continuous-4axis-part.md) böyle bir programı satır satır okur.

`haas.cps`, X etrafındaki bir A ekseni için aynı süre kuralını, Haas kılavuzlarından gelen üç farkla kullanır. Yalnızca A eksenini döndüren bir hareket de bir `G93` hareketidir: `G94` modunda kumanda F değerini Setting 34 (parça çapı) üzerinden bir A hızına çevirir ve post işlemci bu ayarı göremez. A eksenini döndüren bir hızlı hareket, `G0` değil, makinenin belirtilen en yüksek doğrusal ilerleme hızında bir `G93 G1` hareketidir: hızlı harekette Haas eksenleri hedefe farklı zamanlarda varır. F sözcüğü en fazla 45000 olur; bu, Haas NGC kılavuzunun izin verdiği en büyük `G93` F değeridir. **Use rotary brake codes** seçeneği kullanıldığında M11 ilk `G93` hareketinden önce, M10 ise `G94` komutundan sonra gelir.

Birlikte verilen diğer post işlemciler, dönüş içeren bir hareket için ters zamanlı veya derece/dakika dönüşümü yapmadan düz bir F sözcüğü yazar. Makine dosyası bir döner eksenin hızını belirtiyorsa makine denetimi hareketi bu hıza göre değerlendirir; `fanuc-lathe.cps` da makine bir C hızı belirtmediğinde C ekseni hızlı hareketini reddeder. Bu post işlemcilerde, eşzamanlı hareketler için ters zamanlı ilerleme gerektiren bir kumanda, post çıktısı olan programı olduğu haliyle kullanamaz.

## Sürekli döner eksen hareketleri için post işlemciler

TCP çıktılı post işlemciler, kesim sırasında değişen bir döner ekseni yazar: `fanuc.cps` ve `doosan-dnm.cps`. `tormach.cps`, bir operasyon içinde değişen, X etrafındaki bir A eksenini TCP olmadan yazar: her noktayı tablanın koordinat sistemine kendisi dönüştürür, A sayımını 360 değerinin ötesinde sürdürür (PathPilot A değerini başa sarmaz) ve A eksenini döndüren hareketleri ilerleme hızıyla ve makinenin belirtilen A hızıyla sınırlı olarak ters zamanlı (`G93`) yazar. `haas.cps` de yukarıdaki ilerleme kurallarıyla, X etrafındaki sürekli A hareketlerini TCP olmadan post eder. Bu modu desteklemeyen post işlemciler onu reddeder. Bkz. [Makineler, kinematik ve TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Döner eksen operasyonları radyal bir alan denetimi çalıştırır: fazla dalmaya karşı kesicinin bandı, uydurulan yüzey kabuğuna, ham parçaya ve parçaya göre denetlenir. Vaat edilenden daha kaba içe aktarılan bir ağın fazlalığı, denetimin izin verdiği paydan düşülür; bunun ötesinde operasyon reddedilir. Ham parça, bağlamanın ham parça katısıdır.

## Alın yüzeyleri ve ayna

Rotary Parallel, iki alın yüzeyi de dahil olmak üzere modelin tamamını eksene kadar perdahlar. Döner eksendeki bir çubuk bir ucundan tutulur. Model, çubuğun aynanın içine doğru devam ettiği yerde bitiyorsa, o alın yüzeyindeki bir paso çubuğun içinden geçen bir kesimdir. Bu yüzden Rotary Parallel ham parçayı okur. Ham parça modelin bir ucunun ötesine bir alet çapından fazla devam ediyorsa, küresel ucun merkezi o ucun ötesine geçmez: alın yüzeyi işlenmeden bırakılır ve operasyondaki bir not o ucun adını belirtir. Ham parça modelle birlikte bitiyorsa veya bir alet çapı ya da daha az devam ediyorsa, alın yüzeyi eksene kadar kesilir. CamCraft'ın oradaki malzemeyi görmesi için ham parçayı gerçek çubuk kadar uzun yapın ve programı bir boş kesimle doğrulayın. Hiçbir ayar bu kuralı değiştirmez.

Rotary Offset, kesim yapan her seviye için döner eksende iki tur kullanır. Birlikte verilen microARC 4 dosyası bir A hareket sınırı belirtmez ve sürekli A sayımına izin verir. Eski -360..360 hareket reddi artık uygulanmaz. Özel bir makine dosyası A hareket mesafesini belirtebilir; post işlemci bu sınırı aşan bir sayımı reddeder. Bu, gerçek bir makinenin kumanda ayarlarını, kablolarını veya bağlama aparatlarını doğrulamaz.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Tablanın sağ tarafındaki döner eksen

Adım adım anlatımlar ([indeksli](@/guide/getting-started/first-4axis-part.md) ve [sürekli](@/guide/getting-started/first-continuous-4axis-part.md)) aynayı -X ucuna koyar: X0, çubuğun serbest alın yüzeyindedir ve çubuk -X yönüne uzanır. Bir microARC 4, tablanın sağ tarafına da yerleştirilebilir. Bu durumda ayna +X ucundadır ve çubuk X0 noktasından +X yönüne uzanır. Değişenler:

1. **Makine dosyası.** Döner eksenin `axis` vektörünün işareti, A ekseninin yön anlamını belirler (`assets/machines/AGENTS.md`). Sağ tarafta ünite uçtan uca ters çevrilmiştir; bu yüzden pozitif A, parçayı makinenin +X ekseni etrafında ters yönde döndürür. **Tormach 770MX + microARC 4 (right side)** makinesini takın (`tormach-770mx-microarc4-right.mch`). Bu dosya, sol taraf dosyası `tormach-770mx-microarc4.mch` temel alınarak `arc4` parçasındaki eksen `"axis": [-1.0, 0.0, 0.0]` olarak değiştirilmiş halidir. Tormach post işlemcisi bu dosya için A sözcüklerinin işaretini tersine çevirir: 90 derecelik bir eğme `G0 A-90` olarak post edilir (`crates/app/tests/tormach_fourth_axis.rs` dosyasındaki `a_reversed_a_vector_posts_the_angle_negated` testiyle sabitlenmiştir). Yalnızca tablanın hangi tarafında olduğuna bakarak karar vermeyin: aşağıdaki MDI denetimine göre karar verin.
2. **Parçanın yönü.** Çubuğun serbest uç yüzeyini G54 X0'a, ayna tarafındaki ucunu ise +X yönüne koyun. Y0 ve Z0 önceki gibi A eksen çizgisinde kalır. Modeli ve ham parçayı, çubuk makinede durduğu gibi X0'dan +X yönüne uzanacak şekilde yerleştirin. Ham parça modelin ayna tarafındaki uç yüzeyinin (artık +X ucu) ötesine bir alet çapından fazla uzanıyorsa Rotary Parallel bu yüzeyi işlemeden bırakır; operasyondaki not bu ucu adıyla belirtir. Ham parçayı gerçek çubuk kadar uzun yapın.
3. **A yönünü makinede kontrol edin.** MDI'da, alet iyice uzaktayken A0'dan `G0 A90` komutunu çalıştırın. Makinenin önüne (-Y) bakan taraf üste gelirse `tormach-770mx-microarc4.mch` dosyasını kullanın. Arka taraf (+Y) üste gelirse sağ taraf dosyasını kullanın. Bir değişiklikten sonra yeniden post edin. Bu kontrol başarılı olmadan programı çalıştırmayın.

**Post işlemcinin verdiği çıktı.** [İndeksli uygulama örneğindeki](@/guide/getting-started/first-4axis-part.md) parça, uçları yer değiştirecek şekilde sağ tarafa çevrilip sağ taraf dosyasıyla post edildiğinde, her X, Y, I ve J sözcüğünün işareti değişmiş olarak sol taraf programını verir. Z sözcükleri değişmez. Sol taraftaki A sözcükleri `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0` şeklindedir. Sağ tarafta da aynıdır, ancak çubuğun altındaki yüzey `G0 A-180` olarak post edilir. Bu, A180 ile aynı konumdur, ancak döner eksen A90'dan 90 derece değil, ters yönde 270 derece döner. Her indekslemeden önce Z `G53 G0 Z0` konumundadır. `the_first_4axis_part_on_the_right_side_posts_the_turned_program` testi (`crates/app/tests/first_4axis_part_right_side.rs`) bunu sabitler.

Bu sayfada henüz sağ taraf programı için bir simülatör okuması ve A yönünü de tersine çeviren bir PathPilot ayarı için herhangi bir okuma yoktur. Kumandada böyle bir ayar yaparsanız A iki kez tersine çevrilir (bir kez post işlemcide, bir kez kumandada); bu nedenle ikisinden yalnızca birini kullanın ve yukarıdaki MDI kontrolü ve bir boş kesim ile doğrulayın.

## Tarif: A tablasında mil perdahlama

1. Doosan DNM veya microARC 4 makinesini ve post işlemcisini bağlayın.
2. Mili, ekseni X boyunca olacak şekilde içe aktarın ve iş parçası sıfır noktasını döner eksenin merkez çizgisine yerleştirin.
3. Kaba işleme için **Rotary Offset** ekleyin: radyal **Stepdown** değerini ve üst ile alt istasyonları ayarlayın.
4. Bilye uçlu aletle **Rotary Parallel** ekleyin; Cusp height 0.05, öne eğme ve yana eğme sıfır olsun.
5. İkisini de çalıştırın ve varsa ret mesajlarını okuyun. Doosan post işlemcisiyle post edin.

Parçayı perdahlayan aynı pasolarla kaba işlemek için, Rotary Offset yerine bir Rotary Parallel operasyonunun Passes sekmesinde bir **Stepdown (radial)** değeri ve finiş için bir **Stock to leave** değeri ayarlayın. Operasyon bu durumda pasolarını, ham parçanın dış yarıçapından finiş payına kadar inen kademeler halinde keser ve yalnızca boş kesim yapacak hareketleri atlar. Talaş derinliği olmayan ikinci bir Rotary Parallel ile finiş işlemini yapın. Bkz. [Rotary Parallel'de talaş derinliği](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Masaüstü uygulamasının **Multi-axis** grubunda **Rotary Flow** seçeneğini seçin veya MCP üzerinden bir `rotary_flow` operasyonu oluşturun. Alet olarak bir bilye frezesi kullanın ve model üzerinde kılavuz zincirleri seçin. İki zincir bir bandı sınırlar; üç veya daha fazlası art arda gelen bantları işler. Tek bir helisel zincir tam bir devri tanımlayabilir. Operasyon, süpürülen bilyeyi parçaya göre kontrol eder. Eksen denetimleri, ayarları ve ret durumları [Rotary Flow başvuru bölümünde](@/guide/multi-axis/operations-multiaxis.md#rotary-flow) yer alır.

Yuvarlak olmayan bir parçayı (oval, loblu bir parça, bir kanatçık) çubuk ham parçadan kaba işlemek için Passes sekmesinde bir **Stepdown (radial)** değeri ayarlayın. Operasyon bu durumda aynı deseni, her biri üstteki kademeden bir talaş derinliği kadar daha içeride tutulan kademeler halinde, ham parçanın dış yarıçapından finiş payına kadar inerek keser ve yalnızca boş kesim yapacak hareketleri atlar. Ham parçanın tamamını kaplamayan bir bant, yanında bir cidar bırakır; derin bir kademede alet sapı bu cidara çarpabilir: bu durumda doğrulama post işlemini engeller. Ardından talaş derinliği olmayan ikinci bir Rotary Flow ile finiş işlemini yapın. Bkz. [Rotary Flow'da talaş derinliği](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Masaüstü uygulamasının **Multi-axis** grubunda, Rotary Flow'un yanındaki **Rotary Guided** seçeneğini seçin veya MCP üzerinden bir `rotary_guided` operasyonu oluşturun. Alet olarak bir bilye frezesi kullanın ve model üzerinde bir veya daha fazla kılavuz zinciri seçin; örneğin burulmuş bir çubuğun oluk kenarı. Her paso, kılavuzlar gibi bükülerek parçanın boyunu tek yönde kat eder: kılavuzlar pasoları yönlendirir, alanı sınırlamaz. Pasolar parçayı çepeçevre kaplar; Passes sekmesindeki bir **Axial window**, pasoları eksen boyunca sınırlar.

Burulma yönü değişen bir çubuk için uygulamalı bir tarif:

1. Çubuğu, Rotary Parallel için olduğu gibi, üzerini kaplayan yuvarlak bir ham parça ile A eksenine bağlayın.
2. Bilye uçlu bir aletle (örneğin 6 mm bilye) **Rotary Guided** ekleyin.
3. Geometry sekmesinde tek bir oluğun kenar zincirlerini seçin: uç halkaları değil (onları Rotary Flow işler), çubuk boyunca pasoların yönünde uzanan kenarlar. Ctrl+click oluk kenarının her bir parçasını ekler ve etiketlerde **Guide 1** yazar. Birincisinin eksen boyunca ulaşmadığı yerde **Guide 2** için ikinci bir zincir seçin; eksen boyunca örtüşen kılavuzlar aynı şekilde burulmalıdır, aksi halde operasyon onları adlarını belirterek reddeder.
4. **Cusp height** değerini (veya belirtilen bir **Stepover** değerini) ve boyun bir kısmını işlemek için **Axial window** değerini ayarlayın.
5. Oluşturun. Notlar burulma yönünün nerede değiştiğini belirtir; A ekseni orada yön değiştirir. Tormach PathPilot post işlemcisiyle post edin: bu türün referans (golden) programının ve katalog test durumunun sabitlediği post işlemci budur.

Finişten önce çubuğu aynı pasolarla kaba işlemek için, ilk Rotary Guided operasyonunun Passes sekmesinde bir **Stepdown (radial)** değeri ve finiş için bir **Stock to leave** değeri ayarlayın. Operasyon pasoları, ham parçanın dış yarıçapından aşağı doğru, her biri üstteki kademeden bir talaş derinliği kadar daha içeride tutulan kademeler halinde keser ve boş kesimleri atlar. Bağlamanın ham parçasını ve merkezden kesen bir bilye frezesini gerektirir. Ardından talaş derinliği olmayan ikinci bir Rotary Guided ile finiş işlemini yapın. Bkz. [Rotary Guided'da talaş derinliği](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Bir uç halkası veya eksen boyunca geri dönen başka bir kılavuz, tek bir istasyonda birbiriyle uyuşmayan iki kılavuz, düz uçlu bir alet ve belirtilen bir öne veya yana eğme reddedilir ve adıyla belirtilir. Ayarlar ve tam liste [Rotary Guided başvuru bölümünde](@/guide/multi-axis/operations-multiaxis.md#rotary-guided) yer alır.

## Uygulanmayanlar

- 2D bir çizimi (yazı kazıma veya bir desen) bir silindirin etrafına sarma. Engrave ve Trace düz düzlemlerde kesim yapar; hiçbir operasyon bir çizimi döner eksen üzerine sarmaz.
- Her türlü döner eksen yapılandırması için ters zaman ilerlemesi. Tormach ve Haas sürekli modları, X etrafındaki bir A tablasını kapsar.
- Rotary Parallel için eksenel sınır ayarı. Hangi uç yüzeyin işlenmeden bırakılacağını yalnızca ham parça belirler.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

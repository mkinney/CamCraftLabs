+++
title = "Yaygın iş akışları"
description = "Bir bloğa yüzey frezelemeden başka bir makine için yeniden post işlemeye kadar görev tarifleri."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Her görev için bir tane olmak üzere kısa nasıl yapılır tarifleri. Bunlar başvuru kaynağı değildir: her biri ekranı ayrıntılı olarak açıklayan sayfaya bağlantı verir. Her tarif aynı şekilde biter: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, ardından {{ <icon name="act-post" /> }} **Post**; güvenli olmayan bir şey varsa bu son adım işlemi reddeder ve o şeyi adıyla belirtir (bkz. [Bir ret mesajını okuma](@/guide/reference/refusals.md)). Post işleminin başarılı olması bir garanti değildir; programı okuyun ve kuru çalıştırma yapın ([Post işleme](@/guide/check-and-post/posting.md)).

Tariflerde tek bir örnek parça kullanılır: depodaki `testdata/models/Milling-test.step`, küçük bir STEP modeli. Kendinize ait herhangi bir STEP parçası da aynı şekilde çalışır.

Tüm tarifler aynı şekilde başlar: parçayı içe aktarmak için {{ <icon name="folder-open" /> }} **Model**, bloğu tanımlamak için {{ <icon name="tree-stock" /> }} **Stock**, iş parçası sıfır noktasını yerleştirmek için {{ <icon name="tree-wcs" /> }} **Origin**, kesicileri oluşturmak için {{ <icon name="tools" /> }} **Tools** > **New tool…** ([İlk çalıştırma](@/guide/getting-started/first-run.md)).

## Ham parçanın üstüne satıh frezeleme

1. **Stock** sayfasında Box seçeneğini seçin ve bloğun parçayı kaplaması için **Fit to Models** kullanın. Fit to Models önce sayfada taslak olarak girdiğiniz ham parça eksenini, şeklini, konumunu ve dönüşünü uygular; bu nedenle ondan önce Apply'a tıklamanız gerekmez. Kutunun her yüzünün kendi ek ölçüsü vardır: üst yüze, satıh frezeleme ile alınmasını istediğiniz fazladan malzemeyi verin.
2. **Tools** > **New tool…** altında, istediğiniz paso genişliğinden daha büyük bir düz freze veya satıh frezeleme kafası oluşturun.
3. **2D** sekmesinde **Face** ekleyin. Ham parçanın üstünden parçanın üstüne kadar 0.5 mm'lik adımlarla kesim yapar. Bunu değiştirmek için **Cut Z** öğesini ve **Heights** üzerinde **Levels** altındaki **Stepdown** öğesini kullanın. **Passes** üzerinde **Stepover (Y spacing)** değerini ayarlayın.
4. **Generate**, ardından **Simulate** düğmesine tıklayın: alet ham parçanın üst yüzeyinin tamamını temizlemelidir. **Deviate** kalan malzemeyi gösterir.

Daha fazlası: [Operasyonlar](@/guide/operations/_index.md).

## Bir bloğu iki bağlamada gönyeye getirme

1. İlk tarafı yukarıdaki gibi hazırlayın: **Face**, ardından dış çevrede **Contour**; son paso için tutmak istediğiniz ham parça payını bırakın.
2. Setup > **Setups** > **New setup**, **Carry stock and WCS over** işaretli olarak. Yeni bağlama, ilk bağlamanın ham parçasının ve iş parçası sıfır noktasının bir kopyasıyla başlar.
3. Çevrilmiş bloğu tanımlamak için ham parçayı ve iş parçası sıfır noktasını yeniden yerleştirin (bağlamanın Settings sayfasında, **Flip over X** gibi çevirmeler dahil hizalama bulunur).
4. Yeni bağlamanın Settings sayfasında ham parça kaynağını ilk bağlamanın geride bıraktığı şekle ayarlayın; böylece doğrulama, satıh frezelenmiş ve profili işlenmiş bloğu görür.
5. Nihai kalınlığa kadar **Face** ekleyin. **Generate**, **Simulate**.
6. **Post** her bağlama için programı yazar. CamCraft, farklı makinelerdeki bağlamalar arasında olduğu gibi, doğrulayamadığı aktarılmış bir ham parçayı reddeder.

Daha fazlası: [Bağlamalar](@/guide/set-up/setups.md).

## 2D bir parçada cep ve kontur işleme

1. STEP modelini içe aktarın ve ham parçayı yukarıdaki gibi ayarlayın.
2. **2D** sekmesinde **Pocket** ekleyin. **Geometry** üzerinde, görüntü alanında cebin taban yüzünü veya çevrimini seçin (bir tıklama yüzün tamamını seçer).
3. **Heights** üzerinde **Bottom Z** değerini cep tabanına ayarlayın ve **Levels** altında **Stepdown** değerini ayarlayın. **Passes** üzerinde, kaba talaş işleminin finiş pasosu için malzeme bırakması amacıyla **Stepover** ve **Stock to leave** değerlerini ayarlayın.
4. **Generate** düğmesine tıklayın. Finiş pasosu için aynı geometri üzerinde **Stock to leave** değeri sıfır olan ikinci bir **Pocket** veya bir **Contour** ekleyin ve dış çevreye aynı şekilde **Contour** ekleyin. Tek aletle cidar finişi için, ikinci bir operasyon eklemek yerine **2D Contour** içinde **Finish in this operation** seçeneğini de açabilirsiniz (**Passes** -> **Finish allowance**, **Finishing passes** ve **Spring passes**); farklı bir alete, farklı bir giriş stratejisine veya ayrı bir **Pocket** finiş pasosuna ihtiyaç duyduğunuzda kaba ve finiş operasyonlarını ayrı tutun.
5. **Simulate** ve **Deviate**; **Frame gouge** ve **Frame rest** düğmeleri görünümü en kötü noktalara götürür.

## Bir delik dizisini delme ve kılavuz çekme

1. **Drill** sekmesinde **Drill** ekleyin. Modeldeki delikleri bulmak için **Detect holes** düğmesine tıklayın veya delikleri kendiniz seçin: Geometri sekmesinde **Pick holes** düğmesine tıklayın, ardından bir deliği eklemek için görünümde cidarına veya yuvarlak kenarına tıklayın, çıkarmak için de listedeki deliğe tıklayın. Her seçim bir geri alma adımıdır. Tıklamalar varsayılan Models seçim modunda çalışır ve çift tıklamanın ikinci tıklaması deliği yeniden çıkarmaz. İşiniz bittiğinde **Stop picking holes** düğmesine tıklayın. Bore (delik büyütme) ve Thread (diş açma) operasyonlarında da aynı düğme vardır; MCP üzerinden `add_picked_hole` ve `remove_picked_hole` aynı işi yapar.
2. Döngüyü (**Cycle**) seçin: punta, delme, gagalamalı delik delme, derin delik delme veya kılavuz çekme. Gagalamalı delik delme için **Peck depth** değerini ayarlayın.
3. Her alet için bir operasyon ekleyin: önce bir punta matkabı, sonra matkap, sonra bir kılavuz (veya diş frezelemek için **2D** sekmesinde bir **Thread** operasyonu).
4. Her biri için **Generate**, ardından **Simulate** ve **Post**. Rijit kılavuz çekme, bunu desteklediğini belirten bir makine gerektirir; desteklemeyen makine reddedilir ve adı belirtilir.

## Kenarlara pah kırma ve çapak alma

1. Seçtiğiniz kenarlar için **2D** sekmesinde **Chamfer** ekleyin veya tüm kenarları kırmak için **3D** sekmesinde **Deburr** ekleyin.
2. Bir pah aleti veya küçük bir küresel uçlu freze kullanın; boyutunu **Tools** altında ayarlayın.
3. **Generate**, ardından kenar kırımını modele göre kontrol etmek için **Deviate**.

## Bir yüzeyi 3D kaba ve finiş işleme

1. **2D** sekmesinde **Adaptive** veya **3D Pocket** altında bir 3D kaba talaş stratejisi ekleyin; finiş için **Passes** üzerinde **Stock to leave** verin.
2. **3D Finish** ekleyin ve bir strateji seçin (paralel, tepecik, su hattı, kalem ve diğerleri). Küresel uçlu freze kullanın.
3. Artık malzeme işleme için, kaba talaş operasyonunda **Rest roughing** ayarını kullanın; böylece operasyon önceki operasyonun bıraktığı malzeme üzerinde çalışır.
4. Her biri için **Generate**, ardından **Simulate** ve **Deviate**: önce fazla kesmeye, sonra kalan malzemeye bakın.

## Torna tezgahında basit bir parça tornalama

1. Şerit sekmelerinin yanındaki makine modu düğmesine tıklayın ve **Turning** seçeneğini seçin. Şerit artık **Turn** sekmesini de içerir.
2. Ham parçayı silindir olarak, iş parçası sıfır noktasını da aynada veya alın yüzeyinde ayarlayın.
3. Her biri kendi aletiyle olmak üzere, sırasıyla **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** ve **Part** ekleyin.
4. Sırayla her biri için **Generate**, ardından **Simulate** ve sonra Fanuc Lathe post işlemcisiyle **Post**.

## Levha parça kesimi

Router tezgahında: [İlk router parçanız](@/guide/getting-started/first-router-part.md) sayfasındaki eksiksiz anlatımı izleyin (Sienci AltMill 4x4, grblHAL, köşede `G54`, `Drill`, `2D Pocket` ve tutma köprülü `2D Contour` — **Passes** altında **Tab count**, **Tab width** ve **Tab height** — ayrıca RichAuto DSP A11 shop-router notları).

Plazma tablasında: makine modu düğmesine tıklayıp **Plasma cutting** seçeneğini seçin, bir **Plasma Profile** ekleyin ve sayfasında **Compensation** ile **Direction** ayarlarını yapın. Torç aletini **Kerf width** ile oluşturun; **Pierce height** operasyonun sayfasındadır.

Her zamanki gibi **Simulate** ve **Post**.

## Bir işi farklı bir makine için yeniden post etme

1. Kurulumun **Machine** sayfasını açın ve **Load machine (.mch)** kullanın veya başka bir makine seçin; ardından **Post** sayfasında o makinenin post işlemcisini seçin.
2. Güncelliğini yitirmiş operasyonları yeniden oluşturun (**Regenerate all stale** veya her birinde **Generate**).
3. **Post**. Neyin reddedildiğini okuyun: makine sınırı nedeniyle verilen ret, ekseni veya ayarı ve sınırı belirtir. Sınırı değil, kurulumu düzeltin.

## Alet kütüphanesini kullanma

**Tools** bir kütüphaneyi dışa aktarabilir (**Export library…**) ve **Import library…** onu geri okur; böylece aletler farklı işlerde yeniden kullanılır.

## Panel düzenini kaydetme

Panelleri düzenledikten sonra **View > Panels > Panel setups...** öğesini açın. Bir ad girin ve **Save current setup** seçeneğini seçin. Kaydedilmiş bir düzeni geri yüklemek için yanındaki **Load** düğmesini, kaldırmak için **Delete** düğmesini seçin. **Reset layout** varsayılan düzene döner.

Kaydedilen düzen; açık panelleri, bölme boyutlarını, sekme sırasını, etkin sekmeleri, daraltılmış panelleri ve kayan pencere konumlarını saklar.

Panelleri koyduğunuz yerde tutmak için kaydedilmiş bir düzene ihtiyacınız yoktur. CamCraft kapanırken o anki düzeni saklar ve sonraki başlatma bu düzenle açılır: sola, Browser'ın altına taşıdığınız bir Properties bölmesi hâlâ oradadır. **Open with the panels as they were at the last close** varsayılan olarak açıktır. Varsayılan yerleşimle başlamak için bunu kapatın. Kapatmadan önce yapılan bir sıfırlama (**Reset layout** veya bu penceredeki **Reset to default**), sonraki başlatmada varsayılan yerleşimi verir. Son kapanıştaki düzen okunamazsa, en son kaydettiğiniz veya yüklediğiniz düzen, o da yoksa varsayılan yerleşim kullanılır ve durum satırı nedenini bildirir.

Panel düzenleri, projeden ayrı olarak `panel-setups.json` dosyasında tutulan uygulama ayarlarıdır. Bir düzeni yüklemek görünüm durumunu değiştirir ve geri alma geçmişine girmez.

## Henüz yok

Başka bir sistemden alet kütüphanesi içe aktarma ve router makine modu (tutma köprüleri bugün freze kontur operasyonunda çalışır), henüz `main` üzerinde olmadıkları için burada anlatılmamıştır.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

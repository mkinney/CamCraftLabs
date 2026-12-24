+++
title = "Operasyon sırası"
description = "Bir işin operasyonları nasıl sıralanır ve CamCraft sırayı kontrol etmenize nasıl yardımcı olur."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bir programın sırası bir talaşlı imalat kararıdır ve CAM'deki temel becerilerden biridir. Aynı operasyonlar farklı bir sırayla daha hızlı kesim yapabilir, parçayı daha iyi tutabilir, daha iyi bir yüzey kalitesi bırakabilir veya bir aleti kırabilir. CamCraft operasyonlar için postu tarayıcıda göründükleri sırayla alır; yani seçtiğiniz sıra, tezgahın çalıştırdığı sıradır.

## İlkeler ve nedenleri

- **Önce satıh frezeleme.** Yüzey frezeleme tek bir düz referans ve bilinen bir Z oluşturur. Sonraki her derinlik, kaba bir testere kesiminden değil, sizin kesim yaptığınız bir yüzeyden ölçülür.
- **Finişten önce kaba işleme.** Kaba talaş operasyonu malzemenin çoğunu kaldırır ve eşit bir ek ölçü bırakır. Ardından finiş pasosu hafif ve sabit bir yükle kesim yapar; bu da sapmayı ve alet aşınmasını sabit, yüzeyi de tutarlı tutar.
- **Ağır kesimler parça rijitken.** Ham parça hâlâ dolu bir blok iken fazla malzemeyi kaldırın. İnce cidarlar, yüksek nervürler ve küçük çıkıntılar en sona kalır, çünkü tek başlarına kaldıklarında esnerler, tırlarlar ve kesim altında yer değiştirebilirler.
- **Önce büyük aletler, sonra onların bıraktıkları için küçük aletler.** Büyük bir kesici hızlı boşaltır, ancak dar köşelere giremez. Daha küçük olanı ardından yalnızca kalanı temizler; böylece kesimde az zaman harcar ve daha az aşınır.
- **Delikler aşamalı olarak.** Matkabın doğru başlaması için önce punta deliği açın, sonra matkapla delin, ardından raybalayın, delik büyütme yapın, kılavuz çekin veya diş açma frezesiyle diş açın. Aynı noktadaki bir cepten önce mi sonra mı delineceği, talaş tahliyesine ve matkabın alttan çıkışına bağlıdır: önce delmek cep kesicisine bir başlangıç deliği verir; sonra delmek ise matkabın kesintili bir taban yerine düz bir tabana gelmesi demektir.
- **Pah ve çapak alma en sonda.** Bir kenarı ancak onu oluşturan yüzeyler finişlendikten sonra kırın; aksi halde sonraki paso yeni bir çapak bırakır veya pahı yok eder.
- **Alet değişimine karşı özelliğe göre gruplama.** Bir aletle yapılan tüm operasyonları birlikte yapmak alet değişiminden tasarruf sağlar. Bir özelliğe ait tüm operasyonları birlikte yapmak ise yeniden konumlandırmadan tasarruf sağlayabilir ve özelliğin kaba talaş ve finiş paso işlemlerini zaman olarak birbirine yakın tutar. Hiçbiri her zaman üstün değildir: birbirine uyması gereken pasoların arasında parçanın hareket ettiği veya soğuduğu durumlar dışında, daha az alet değişimini tercih edin.
- **Bağlamaya göre gruplayın.** İkinci bağlamanın parçayı tutmak ve konumlandırmak için ihtiyaç duyduğu her şeyi birinci bağlamada yapın: temiz bir referans yüzeyi, gönyeye alınmış bir kenar, bir konumlandırma deliği. Bkz. [Bağlamalar](@/guide/set-up/setups.md).
- **Tornalama.** Alnı tornalayın, dış çapı kaba işleyin, dış çapı finişleyin, kanal açın, diş açın, sonra parçayı kesip ayırın. İç işlemleri (delik delme ve baralama), parça derin kanallar veya uzun bir sarkma yüzünden zayıflamadan önce yapın.
- **Çok eksenli.** Aynı eğme veya indeksleme açısını paylaşan pasoları gruplayın ve indeksleri, döner eksen mümkün olduğunca az hareket edecek şekilde sıralayın.

Bunlar yasa değil, alışkanlıktır. İnce, uzun bir parçayı rijit kalması için programın ortasında finişlemek daha iyi olabilir; yumuşak bir malzeme ise ayrı bir finişe hiç gerek duymayabilir. Seçiminizi önünüzdeki parçaya göre yapın.

## CamCraft sıralamayı nasıl destekler

### Yeniden sıralama

Bir operasyonu taşımak için tarayıcıda sürükleyin veya aynı bağlamadaki başka bir operasyonun önüne ya da arkasına taşımak için `reorder_operation` MCP aracını çağırın. Her ikisi de geri alınabilen aynı komutu çalıştırır; böylece tek bir geri alma taşımayı geri döndürür. Bir operasyonu farklı bir bağlamaya taşımak reddedilir: operasyon tek bir bağlamaya aittir, bu yüzden onu orada oluşturun.

Sıra projeyle birlikte kaydedilir ve tek program sırasıdır. Post işlemi bu sırayı okur, simülasyon ve kalan malzeme de öyle; yani tarayıcıda gördüğünüz, post alınan ve simüle edilen şeydir. Bkz. [Post alma](@/guide/check-and-post/posting.md).

### Sonraki operasyonlar öncekileri görür

Operasyon türlerinin kendisi için bkz. [Operasyonlar](@/guide/operations/_index.md).

CamCraft ham parçayı program sırasıyla ileriye doğru keser; böylece bir operasyon, öncekilerin bıraktığı malzemeyi görür:

- **3D Pocket** operasyonunda bir **Rest roughing** seçeneği vardır: seviye pasolarının kesmeden bıraktığı yerlerde yarım adımla kesim yapan, kademeli bir tamamlama dizisi.
- **Drill** erişim ve takım tutucu denetimleri, bağlamanın önceki operasyonlarının bıraktığı yüzeyi okur. Bir cepten sonra yapılan delme, ham parçanın ilk üst yüzeyine göre değil, cep tabanına göre değerlendirilir.
- Yeni bir bağlama, ham parçasını kendisinden önceki bağlamanın geride bıraktığından alabilir; böylece o bağlamanın doğrulaması, kalan malzeme işlemesi ve bağlama aparatı denetimleri işlenmiş parçayı görür. Bkz. [Ham parçayı sonraki bağlamaya aktarma](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Bu nedenle bir operasyonu taşımak, başka bir operasyonun yaptığını değiştirebilir. Yeniden sıraladıktan sonra, taşınan operasyondan sonraki operasyonları yeniden oluşturun ve sonucu kontrol edin.

### Sıraya bağlı retler

CamCraft hatalı bir program kesmektense reddeder (bkz. [Bir ret mesajını okuma](@/guide/reference/refusals.md)). Bazı retler sıradan kaynaklanır, çünkü aleti o noktada duran malzemeye göre değerlendirirler:

- Kesme ağzı delik tabanına ulaşmayan bir matkap, şuna benzer bir mesajla reddedilir: "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (alet ... kesme ağzı ... mm'ye ulaşıyor - bunun ötesinde sap, kesilmemiş ham parçaya ilerliyor (bir çarpışma)). Denetim önceki operasyonların ham parçasını okuduğu için, matkabı yüzeyi alçaltan bir cepten sonraya taşımak reddi ortadan kaldırabilir, cepten önceye taşımak ise geri getirebilir.
- Bağlamanın önceki bir operasyonu oradaki malzemeyi temizlediği için boşlukta duran bir sap veya takım tutucu kusurlu sayılmaz. CamCraft, hızlı hareket ve dalmalarda yaptığı gibi, sap veya takım tutucu için verilen her kusur kararını önceki operasyonların bıraktığı malzemeye göre yeniden inceler. Karar; hızlı hareket için, aletin eğik durduğu bir hareket için, bir döngünün ilk hareketi için ve önceki malzemenin okunamadığı her yerde geçerli kalır. Hâlâ duran malzemenin üzerindeki bir takım tutucu yine reddedilir.
- Kılavuz, diş çekirdeğine göre değerlendirilir. Adımı çekirdek bırakmayacak kadar büyük olan bir kılavuz, adı belirtilerek reddedilir ("tap leaves no thread core" (kılavuz diş çekirdeği bırakmıyor)).

Sıra da değerlendirilir. Bir kılavuz veya diş açma frezesi, programda ondan önceki kısmın bıraktığı ham parçaya göre incelenir: bağlamanın önceki hiçbir operasyonunun yeterince derin açmadığı bir delik reddedilir ve mesaj deliği belirtir ("the hole at (x, y) is not drilled yet" (konumdaki delik henüz delinmedi)). Punta deliği, delme, ardından diş açma veya kılavuz çekme sırasını izleyin ve simülasyonla doğrulayın.

Boydan boya bir delik, parçanın altındaki açık boşluğa çıkabilir. Matkap bir kulaktan geçip bir boşluğa çıktıysa (örneğin bir çatalın iki kulağı arasındaki aralık veya bir çıkıntının altındaki boşluk), kılavuz veya diş açma frezesi o boşluğun içine inebilir. Denetim yalnızca üst yüzeyi değil, önceki operasyonların deliğin üzerinde gerçekten bıraktığı malzemeyi okur. Hiçbir matkabın açmadığı ham parça yine reddedilir.

### Denetim olarak simülasyon

Post almadan önce **Simulate** ile program sırasında adım adım ilerleyin ve nerede malzeme kaldığını veya programın nerede parçanın içine girerek fazla kestiğini görmek için **Deviate** kullanın. Yanlış bir sıra çoğu zaman ilk olarak orada kendini gösterir: boş kesim yapan bir alet, kalın bir faturaya rastlayan bir finiş pasosu, kesilmemiş ham parçaya giren bir matkap.

## Çözümlü bir örnek

Bir cebi, dört boydan boya deliği ve pahlı bir dış kenarı olan 80 x 50 x 20 mm boyutunda küçük bir plaka. Operasyonların oluşturulduğu sırayla ilk taslak:

| # | Operasyon | Araç |
|---|---|---|
| 1 | Dış kenara pah kırma | 90 derece pah frezesi |
| 2 | Cep (finiş, tam derinlik) | 6 mm parmak freze |
| 3 | Dört delik delme | 8 mm matkap |
| 4 | Üst yüzeye satıh frezeleme | 50 mm satıh frezeleme kafası |
| 5 | Cep (kaba) | 12 mm parmak freze |

Tarayıcıyla (veya `reorder_operation` ile) yeniden sıraladıktan sonra:

| # | Operasyon | Araç |
|---|---|---|
| 1 | Üst yüzeye satıh frezeleme | 50 mm satıh frezeleme kafası |
| 2 | Cep (kaba) | 12 mm parmak freze |
| 3 | Cep (finiş) | 6 mm parmak freze |
| 4 | Dört delik delme | 8 mm matkap |
| 5 | Dış kenara pah kırma | 90 derece pah frezesi |

İkinci sıralama neden daha iyi:

- Yüzey frezeleme başa alınır; böylece sonraki her derinlik, kesimle elde edilen üst yüzeyden ölçülür.
- Cep, kaba ve finiş olarak ikiye ayrılır. Talaşın büyük kısmını büyük kesici kaldırır, küçük kesici ise her şeyi kendisi yapmak yerine yalnızca temizleme ve finiş yapar.
- Delikler cepten sonra gelir; böylece matkap, kaba işlenmiş bir cep cidarı yüzünden kesintiye uğramaz ve erişimi artık oluşmuş olan yüzeye göre kontrol edilir.
- Pah, kırdığı üst yüzey ve cep kenarları bitirildikten sonra en son işlenir; böylece sonraki hiçbir paso pahın üzerinde çapak bırakmaz.
- Büyük aletler önce, hassas finiş pasoları ise en son çalışır.

Birinci listeden ikinciye geçmek için "Face top" (üst yüzeye satıh frezeleme) operasyonunu ve kaba cebi en üste, ardından finiş cebini ve matkabı, "Chamfer outer edge" (dış kenara pah kırma) operasyonunu ise sona taşıyın. Sonra post işlemeden önce simülasyon yapın ve sonucu kontrol edin.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

+++
title = "İş parçası bağlama ve bağlama aparatları"
description = "Mengeneler, plakalar, aksesuarlar, aynalar ve içe aktarılan bağlama aparatları ile denetimlerin bunlarla ne yaptığı."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bağlama aparatı, tezgahın çarpmaması gereken çeliktir. CamCraft onu çarpışma denetimlerinde tutar: post denetim kapısı bağlama aparatlarını canlı olarak okur; bu nedenle bir mengene çenesine veya bir bağlama pabucuna çarpacak bir alet veya alet tutucu, herhangi bir post çıktısı alınmadan önce reddedilir ve mesajda adı belirtilir. Bir doğrulamayı güvenilir kılan şey, iş parçası bağlamanın modellenmesidir. Bir bağlama aparatı asla işlenmez; kaynağı bağlama aparatı olan bir operasyon reddedilir.

Aşağıdaki her şey, tarayıcıda kurulumun {{ <icon name="tree-fixture" /> }} **Fixtures** düğümünde eklenir (her kurulum kendininkini tutar) ve her yerleştirme veya düzenleme tek bir geri alma adımıdır. Her eylemin ayrıca, her türün altında adı verilen bir MCP aracı vardır.

## Yerleşik mengeneler

**Add built-in vise…**, bir boyut (çene genişliği) listesi ve bir **5-axis self-centering** listesi içeren bir iletişim kutusu açar. Standart mengenenin bir sabit çenesi ve bir hareketli çenesi vardır; kendinden merkezlemeli mengene iki çenesini de merkezine doğru kapatır, böylece ham parça ortalanmış olarak durur. **Place**, onu kurulumun ham parçasına göre ayarlanmış olarak tezgaha yerleştirir: iletişim kutusu, siz yerleştirmeden önce mengenenin nereye geleceğini ve çenelerin ne kadar açılacağını gösterir veya kurulumda henüz ham parça olmadığını söyler (**Open the Stock page** seçeneğini sunar). **Fit to the stock** işaretliyken **Turn about Z (yaw)**, çenelerin Y veya X boyunca sıkması için çeyrek turları (`0`, `90`, `180` veya `270` derece) kabul eder; ham parça mevcut dönüş açısında fazla genişse ve 90 derecelik bir dönüşle sığacaksa, ret mesajı o dönüşü belirtir.

Mengenenin satırında, **Jaw opening** ile **Set opening** açıklığı düzenler, **Open to stock** ise hareketli çeneyi ham parçaya dayanacak şekilde kapatır. MCP: `add_builtin_vise` (`fit_to_stock` true olduğunda isteğe bağlı `turn_deg` ile), `set_vise`.

## Aksesuarlar

**Add accessory…**; paraleller, bir 1-2-3 bloğu, bir basamaklı blok, bir şerit pabuç veya bir yumuşak çene ekler; bunların her biri sonradan düzenleyebileceğiniz birkaç ölçüden oluşturulur. MCP: `add_accessory`, `set_accessory`.

Bir yumuşak çene, dokuz hazır ölçü ön ayarından biriyle başlatılabilir: 4 x 2 x 1 ve 4 x 1.5 x 1 ölçülerinde 4 in çeneler, 5.2 x 2 x 1 ölçüsünde bir 5 in çene, 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 ve 6 x 2.5 x 1 ölçülerinde 6 in çeneler ile 8 x 3 x 1 ve 8 x 3 x 1.5 ölçülerinde 8 in çeneler (uzunluk x yükseklik x kalınlık, inç cinsinden). Liste bir kolaylıktır, üretici kataloğu değildir. Bir çene ayrıca cıvata merkezlerini, vidasını (en fazla 40 karakterlik düz metin) ve malzemesini, yani `aluminum` veya `steel` değerini kaydeder. Cıvata merkezleri pozitif ve çene genişliğinden küçük olmalıdır. Malzemeyi henüz hiçbir şey okumaz. MCP `add_accessory`, `preset` alır; `add_accessory` ve `set_accessory` ise `bolt_centres`, `screw` ve `material` alır. Eski projeler değişmeden yüklenir.

![Satıh frezeleme ve kontur alet yolları çenelere çarpmadan geçerken, paraleller üzerinde ham parçayı tutan yerleşik altı inçlik mengene](../../../images/guide/workholding-vise-toolpath.png)

Aynı iletişim kutusu bir torna aynası ekler: 3 çeneli ayna, 4 çeneli ayna veya pensli ayna. **Fit to the stock** işaretliyken ayna, kurulumun yuvarlak ham parçasını sıkar ve ayna yüzeyi ham parçanın alt yüzünde durur; ham parça yuvarlak olduğunda kutu işaretli olarak açılır. Çeneli aynada iki seçenek daha vardır:

- **Grip**: **Outside** (çeneler iş parçasının üzerine kapanır) veya **Inside (in a bore)** (çeneler iş parçasının deliği içinde açılır; tutma çapı bu deliktir ve çeneler ondan içeriye doğru uzanır). İçten tutma konuma göre yerleştirilir, çünkü ham parça deliğini belirtmez.
- **Step height** ve **Step depth**: basamaklı çeneler. İş parçası basamağın üzerine oturur; bu nedenle ham parçaya göre ayarlanan aynanın yüzeyi, ham parçanın basamak yüksekliği kadar altında durur. Düz çeneler için ikisini de 0 olarak bırakın.

## Bağlama plakaları ve modüler mengeneler

**Add fixture plate…** bir ızgara (takımlama) plakası ekler: boyut, delik adımı, ilk delik ofseti ve vida dişi. Izgaradaki konumlar, hesap tablosu hücresi gibi adlandırılır. Plaka satırı **Add mod vise pair…** seçeneğini sunar: seçilen ızgara deliklerine cıvatalanmış bir sabit çene bloğu ve bir ayarlanabilir çene bloğu, **Place pair** ile. **Edit jaw block…** içinde **Set figures** ve **Re-fit to stock** bulunur. İçe aktarılan bir plakanın ızgarası algılatılabilir. Yerleşik plakalar dolu katı olarak (delikler doldurulmuş) çizilir; bu, denetimler için güvenli taraftır. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## İçe aktarılan bağlama aparatları ve kütüphane

**Import fixture…**, bir ağ veya STEP dosyasını bağlama aparatı olarak okur. Üretici modeli için adımlar (birim denetimi, yönlendirme, yerleştirme) [üretici bağlama aparatları sayfasında](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) yer alır. **Save fixture to library…** bir bağlama aparatını saklar (aynı adlı bir kaydın yerine yazmadan önce sorar) ve **Insert from library…** saklanan bir aparatı başka bir kuruluma veya belgeye yerleştirir. MCP: `add_fixture`.

Kütüphane pencereleri kütüphane dosyasını üstte gösterir ve düğmelerini sabit bir alt bölümde tutar. **Save fixture to library** penceresinde kurulumun her bağlama aparatı için bir onay kutusu, bir **Placed by** seçimi (**Model origin** veya **Bottom centre**) ve isteğe bağlı bir **Note** bulunur. **Insert from library**, kayıtlı bağlama aparatlarını faset sayıları ve notlarıyla listeler ve aparatın kurulumda yerleşeceği datumu (X, Y, Z ve üç dönme) alır. **Replace in the library** ve **Delete from the library** soruları pencerenin üzerinde açılır: silme işlemi kütüphane dosyasını düzenler ve geri alınamaz. Enter iki soruyu da yanıtlamaz; **Replace** veya **Delete** düğmesine tıklayın; Cancel veya Escape ise pencereyi açık tutar ve yalnızca soruyu kapatır.

Bir bağlama aparatını kendi satırında **Place…** (X, Y, Z ve yaw) ile veya bir parça yüzeyini ya da köşe noktasını bir bağlama aparatı yüzeyiyle ya da köşe noktasıyla eşleştiren **Locate part…** ile yerleştirin (bir ila üç çakışık ilişkisi; örneğin bir taban, bir çene ve bir dayama). Parçayı veya ham parçayı bağlama aparatının içine sokan bir yerleştirme, ikisinin de adını ve çakışma bölgesine yakın bir noktayı belirten bir uyarı verir. Bu bir ret değil, uyarıdır; çünkü mengene çoğu zaman nominal bir parçanın üzerine kapalı olarak çizilir.

## Tornalamada iş parçası bağlama

Ayna, yerleşik bir aksesuar (yukarıda) veya içe aktarılmış ya da kütüphaneden alınmış bir bağlama aparatıdır. Parçayla birlikte dönen ayna için **Fixed (does not turn with the part)** seçeneğini işaretsiz bırakın. Gezer punta veya tabla için işaretleyin; bunlar bir döner eksen parçayı döndürürken sabit durur ve tezgah koordinat sisteminde denetlenir.

Torna veya tornalama-frezeleme (tahrikli aletli) kurulumunda ayrıca Setups sayfasında **Workholding max rpm** (**Apply rpm** / **Clear rpm**) bulunur; bu, aynanın veya pensin anma azami değeridir. Bu sınır şöyle uygulanır:

- Sabit kesme hızı (G96); tezgahın, aletin ve iş parçası bağlamanın azami değerlerinden en düşüğüyle sınırlanır.
- Bu değeri aşan sabit devirli (G97) bir operasyon postta reddedilir, asla sessizce sınırlanmaz: kesim o devirde planlanmıştır, bu yüzden düzeltmek size düşer.
- İş parçasının C ekseninde döndürülmesi (tahrikli alet), tezgahın C hızı sınırla karşılaştırılarak değerlendirilir.

MCP: `set_workholding_max_rpm`.

Torna alet tutucusunun gövdesi de kurulumun iş parçası bağlamasına göre değerlendirilir: parçayla birlikte dönen ayna çeneleri ve gezer punta veya sabit yatak gibi sabit duran çelik elemanlar. İş parçasını X etrafında döndüren bir 4. eksen indeksleme yaptığında post, dönen iş parçasının, döner eksenin cıvatalandığı yüzeye ve onun boyunca bulunan sabit bağlama aparatlarına çarpmadan geçtiğini denetler. Bir çarpma durumunda post reddedilir ve mesajda adı belirtilir; dönme çapı denetiminin okuyamadığı sabit çelik elemanlar ise değerlendirilmedi olarak adıyla belirtilir.

## Router ve plazma

CamCraft'ta vakum tablası veya çıta modeli yoktur. Router üzerindeki düz bir levha için [Levha işi](@/guide/check-and-post/machines.md); levhayı, Z sıfırının nerede olduğunu (levhanın üstü veya kurban tabla), boydan boya kesimde kurban tablanın içine ne kadar inilebileceğini ve bağlama pabucu güvenlik mesafesini belirtir. Bağlama aparatları kaçınılması gereken çeliktir; bu nedenle bir vida veya bağlama pabucu, içe aktarılan ya da aksesuar bir bağlama aparatı olarak modellenebilir ve levhayı sizin yerinize tutan hiçbir şey yoktur.

## İkinci kurulumlar

**Carry stock and WCS over** işaretliyken **New setup**, ham parçayı ve iş parçası sıfır noktasını kopyalar; yeniden bağlamayı tanımlamak için kopyayı yeniden yerleştirin. Ham parça kaynağı önceki kurulumdan kalan olan bir kurulum, bağlama aparatlarını o taşınan gövdeye göre okur. Önceki kurulumun işlemeden bıraktığı malzemenin içinde kalan bir mengene çenesi veya bağlama pabucu reddedilir: ret mesajı, kurulumun bağlama aparatının önceki kurulumdan taşınan ham parçanın içinde durduğunu bildirir ("stands inside the stock carried from"); bu durumda bağlama aparatını taşıyın veya tutuşu yeniden kontrol edin. 2. operasyonun yumuşak çeneleri, ikinci kurulumdaki bir aksesuardır. Bkz. [Kurulumlar](@/guide/set-up/setups.md).

## Sık karşılaşılan retler

| Yaptığınız | Gördüğünüz | Çözüm |
|---|---|---|
| Bir alet veya alet tutucu bir bağlama aparatına ulaşıyor | denetim kapısının, hareketi ve çarpılan çeliği belirten `<operation>: <hit>` sorun satırı | bağlama aparatını taşıyın veya takım yolunu ya da aleti değiştirin |
| Bir bağlama aparatı değerlendirilemiyor (açık bir ağ) | bağlama aparatı sınırlayıcı kutusuna göre değerlendirilir; bu yöntem yanılırsa çarpma yönünde yanılır | ağı onarın veya kutuyu kabul edin |
| Bir bağlama aparatını parçanın veya ham parçanın içine yerleştirdiniz | uyarı: parça "would sit inside the fixture" (bağlama aparatının içinde kalır) veya ham parça "would sink into the fixture" (bağlama aparatının içine gömülür) | yeniden yerleştirin veya yeniden eşleştirin |
| Ayna çenesi, devralan bir kurulumun ham parçasının içinde | bağlama aparatı için önceki kurulumu belirten "stands inside the stock carried from" (şuradan devralınan ham parçanın içinde duruyor) iletisi | bağlama aparatını taşıyın |
| Aynanın anma devrini aşan G97 | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | aletin devrini düşürün veya aynanın gerçek anma devrini belirtin |
| C ekseninde döndürme anma devrini aşıyor veya C hızı belirtilmemiş | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (iş parçasını C ekseninde kurulumun iş parçası bağlama azami değerinin üzerinde döndürüyor) veya "the machine states no C rate" (tezgâh C ekseni hızı belirtmiyor) | aynanın gerçek anma devrini veya tezgâhın C hızını belirtin |
| İçe aktarılmış bir bağlama aparatının açıklığını düzenlediniz | "is not a built-in vise (an imported fixture has a fixed shape)" (yerleşik bir mengene değil; içe aktarılan bir bağlama aparatının şekli sabittir) | kullanacağınız açıklığı modelleyin veya yerleşik bir mengene kullanın |
| 1 rpm altında veya üst sınırın ötesinde bir sınır değeri | "a workholding maximum must be at least 1 rpm" | gerçek bir anma devri yazın |

## Dahil edilmez

Yumuşak çene kesiminin ve karşı punta uçlarının CamCraft'ta kendilerine ait bir modeli yoktur. Mengene derinliğinden kısa bir çıkıntı boyu, kendine ait bir ileti olarak değil, yalnızca tutucunun veya aletin çeneye çarpması olarak ortaya çıkar.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

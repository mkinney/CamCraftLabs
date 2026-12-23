+++
title = "Tornalama operasyonları"
description = "Her tornalama türü için bir bölüm: ne işe yaradığı, temel ayarları ve varsayılan değerleri, kullandığı alet ve en sık karşılaşacağınız ret mesajları."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bu sayfa, [operasyonlar](@/guide/operations/_index.md) şeridindeki **Turning** grubunda bulunan şu türlerin başvuru kaynağıdır: Alın Tornalama, Profil Kaba, Profil Finiş, Kanal Kaba, Kanal Finiş, Kesip Ayırma, Diş Açma, Pah, Koni, Çoklu Paso, Form ve Delik Büyütme. Şerit bunları torna veya freze-torna (tahrikli alet) belgesinde gösterir. Sekmelerin kendisi için o sayfaya bakın; bir ret mesajının genel olarak ne anlama geldiği için [Ret mesajını okuma](@/guide/reference/refusals.md) sayfasına bakın.

> **"mill-turn" teriminin iki anlamı.**
>
> - **Freze-torna (tahrikli alet)**: taretindeki tahrikli aletlerle frezeleme de yapan, genellikle C eksenli ve bazen Y eksenli bir torna veya çok görevli tornalama merkezi. CamCraft'ın **Mill-turn** dediği tezgah türü budur: yerleşik `millturn.mch` (Multitasking 5-axis) ve şeritteki **Mill-turning** sekmesi.
> - **Freze tezgahında tornalama**: torna olarak kullanılan bir freze tezgahı. Parça freze milinde döner, torna aletleri tezgah tablasında durur ve her aletin kendi iş parçası sıfır noktası vardır. Bu bağlama modu, #2580 araştırmasının ardından MCP üzerinden kullanılabilir. Tornalamaya ve merkezde Delme operasyonuna izin verir, ancak frezelemeyi ve çapraz delik delmeyi reddeder. Eksiksiz arayüz ve post işleme iş akışı henüz mevcut değildir.
>
> Bu kılavuzda "mill-turn" her zaman tahrikli aletli türü ifade eder.

Uzunluklar mm (inç belgesinde inç), ilerlemeler mm/min (in/min) cinsindendir. Aşağıdaki varsayılanlar, yeni oluşturulan bir operasyonun başlangıç değerleridir: ilerleme 1200, dalma ilerlemesi 300, güvenlik mesafesi yüksekliği ham parça üstünün 25 üzerinde, Parça Üstü Z modelin en üst seviyesinde, alt yükseklik (Parça Altı Z veya Kesip Ayırma Düzlemi Z) modelin en alt seviyesinde ve tolerans 0.05. Alın Tornalama istisnadır: ham parçanın en üst seviyesinden başlar ve aşağıya, modelin en üst seviyesine kadar alın tornalar. Türü değiştirilen bir operasyon, önceden sahip olduğu sayıları korur.

Mavi, operasyonun hareketini; kesikli turuncu, yaklaşma ve geri çekmeyi; gri ise çalışma parçasını gösterir. Bu şemalar üretilmiş NC yolları değildir ve ölçekli değildir.

## Her tornalama türünün ortak özellikleri

**Başlangıç ve çıkış noktaları.** Bir tornalama türü, kendi ekseni etrafında döndürülmüş modelden çalışır: sınırı, döndürülen profilin iki yükseklik arasında okunan kendi siluetidir ve Sınırlama ayarları uygulanmaz. Diş Açma dışındaki her tür, Geometry sekmesinde bir **Start point** ve bir **Exit point** alır; her biri torna (Z, X) düzleminde bir noktadır (MCP: `picks`; burada her seçim kendi `z` değerini belirtir ve yarıçap tornalama ekseni etrafında okunur). İlk paso başlangıç noktasından başlar, son paso ise çıkış noktasından ayrılır. Nokta belirtilmezse takım yolu eskisiyle aynıdır. Diş Açma kendi başlangıç kuralını korur. Kullanılamayan bir nokta, operasyonun ve noktanın adı belirtilerek reddedilir:

- Alın Tornalama, Profil Kaba, Profil Finiş, Pah, Koni ve Çoklu Paso (burunlu kesici uç kullanan türler): nokta malzemeden uzakta, boşlukta olmalıdır, noktaya giden ve noktadan gelen hızlı hareket çubuğu kesmemelidir ve nokta ile kesim arasındaki ilerleme, uç burnunu parçadan uzak tutmalıdır. Olanaksız bir nokta, adı belirtilerek reddedilir.
- Kanal Kaba ve Kanal Finiş: bıçak kuralı tek bir daireyi değil, bıçağın genişliğini sınar. Çubuk yarıçapının içinde kalan veya çubuğun serbest ucundan bıçak genişliğinin yarısı kadar önce olan bir nokta, çubuğu kesen bir hızlı hareket, şeridi parçaya artı finiş payına değen bir ilerleme (bu durumda bıçağın bir yanı kanal cidarının içinden geçerdi), bıçağın boyu doğrultusunda gelmeyen bir ilerleme ve yay içeren bir bıçak yolu üzerindeki bir nokta: bunların hepsi reddedilir.
- Kesip Ayırma, kesme boşluğunun merkezini, bıçağın iki yan yüzünü ve seçilen parça tarafını korur; son kesme boşluğu kontrolü tüm yol üzerinde çalışır. Form tornalama, bombe profilini ve her çukurdaki radyal kesimi korur; Z'deki bir değişiklik ise seçilen yarıçapta boşlukta yol alır. Delik Büyütme, radyal yaklaşma veya geri çekilme üzerinde, merkezlenmiş uç burnu ile cidar arasında bir yarıçap ve merkezlenmiş uç burnu yarıçapında, eksenel güzergah boyunca bir Z kabul eder. Delik Büyütme; uç burnunu, kafayı ve sapı parçaya, ham parçaya ve tamamlanmış kesimlere karşı kontrol eder ve güvenli olduğunu kanıtlayamadığı çapraz bir güzergahı reddeder. Kesici ucun tamamının kontrolü, sabit bağlama aparatlarını ve dönen çeneleri de kapsar; post işleme bu kontrolü mevcut bağlama aparatı yerleşimine göre yineler. Dış işleme türlerinin güvenlik mesafesi zarfı ihtiyatlı olduğundan, yerel bir basamağın yanındaki bir seçim reddedilebilir.

**Alet.** Her tür, kendi alet türünü kontrol eder: Alın Tornalama, Profil Kaba, Profil Finiş, Pah, Koni ve Çoklu Paso bir tornalama kesici ucu; Kanal Kaba, Kanal Finiş ve Kesip Ayırma bir kanal bıçağı; Diş Açma bir vida kesici ucu; Form bir form kalemi; Delik Büyütme ise bir delik kateri alır. Yanlış bir alet, adı belirtilerek reddedilir ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Kesici ucun burun yarıçapı, bıçağın genişliği, diş açma kesici ucunun genişliği ve profil açısı ile form kaleminin şerit genişliği ve bombe yarıçapı operasyonda değil, alette ayarlanır.

**Mil ekseni.** Torna, her çapı iş parçası sıfır noktası üzerinden dünya Z ekseni etrafında programlar. Ekseni dünya Z'ye göre eğik olan veya orijinden uzakta duran bir parça, sapma post işlemcisinin yazabileceğinden büyükse, hem takım yolu üretiminden önce hem de post işlemede reddedilir: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (parçanın dönme ekseni torna mili değil: dünya Z'ye göre eğik; parçanın eksenini dünya Z ile hizalayın ve iş parçası sıfır noktasını onun üzerine taşıyın).

**Kesme hızı ve devir başına ilerleme.** Bir tornalama kesici ucu, kanal bıçağı, form kalemi veya delik kateri, alet sayfasında tornalama verilerini belirtebilir: **Surface speed** (m/min, inç belgesinde ft/min), **Feed per rev** (mm/rev) ve kendi **Max rpm** değeri. Bu veri belirtildiğinde, Diş Açma dışındaki her tornalama türü sabit kesme hızıyla (G96) post edilir; belirtilmediğinde aletin devri post edilir (G97). Diş Açma her zaman sabit devirde çalışır: senkronize bir paso bunu gerektirir. Feeds sekmesindeki öneri, ham parçanın dönme çapını okur; uygulandığında, tablodaki devir başına ilerleme olarak post edilen mm/min ilerlemelerini ayarlar.

**Devir sayısı üst sınırı.** Bir bağlama, aynasının veya pensinin izin verilen azami devir sayısını belirtebilir (Setups sayfasındaki iş parçası bağlama satırı). Sabit kesme hızı; makinenin, aletin ve bu sınırın devir sayılarından en düşüğüyle sınırlandırılır. Bu sınırı aşan sabit devir sayılı bir bölüm postta reddedilir, asla sessizce kısılmaz: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**Tutucu.** Tornada tutulan bir aletin gövdesi, her harekette ham parçanın o andaki durumuna göre denetlenir; malzemeye yalnızca kesen kısım temas edebilir.

**İş milinde olmayanlar.** Torna post işlemcisi, tornalama türlerinde ve mil eksenindeki bir Drill işleminde iş parçasını döndürür. Torna post işlemcisine gönderilen bir frezeleme türü reddedilir ("a <kind> operation would be posted on the work spindle
- ..."); ancak yolu bir C açısı belirtiyorsa reddedilmez: bu, aletin döndüğü ve iş parçasının C üzerinde tutulduğu tahrikli alet işidir.

## Alın Tornalama

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Dönen bir çubuğun ucunu alın tornalayan radyal pasoların yandan görünümü.](../../../operation-paths.svg#Facing)

**Kullanım amacı:** parça üstünden alın tornalama düzlemine kademe kademe ilerleyerek çubuğun ucunu eksene dik olarak alın tornalamak. Profil işlemeden önce ucu temizlemek için bunu seçin; bir profil türü çubuğun ucunda enine değil, çubuk boyunca tornalar.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Alın tornalama düzlemi Z | ham parça üstünün 25 üzeri / ham parça üstü / model üstü |
| Yükseklikler | Talaş derinliği (basamak başına eksenel paso verme) | 0.5 |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

Talaş derinliği, kesici ucun uç radyüsünün iki katının altında kalmalıdır; aksi takdirde basamaklar arasındaki sırt kalır.

**Sık görülen retler:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (talaş derinliği uç burnunun erişimini aşıyor; talaş derinliğini azaltın); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (alın tornalama bir çizgi değil, bir yaydır; bu uç radyüsü matematiksel bir noktadır ve bir nokta alın tornalayamaz); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (alın tornalanacak bir şey yok; alın tornalama düzlemi hem parçanın hem de ham parçasının üstünde veya daha yukarısında); "the facing ladder would run ... stations - the stepdown is far too fine ..." (alın tornalama merdiveni çok fazla istasyon oluşturur; talaş derinliği aşırı küçük).

## Profil Kaba Talaş

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Tornalanmış bir profilin dışındaki ardışık kaba talaş pasolarının yandan görünümü.](../../../operation-paths.svg#ProfileRough)

**Kullanım amacı:** dış profili radyal basamaklardan oluşan bir merdivenle aşağı doğru kaba talaşla işlemek ve finiş paso için ince bir tabaka bırakmak. Bunu Profil Finiş Paso'dan önce seçin; kaba talaş ve finiş pasoyu tek operasyonda yapmak için Çok Pasolu'yu seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Yükseklikler | Talaş derinliği (basamak başına radyal kabuk) | 0.5 |
| Yükseklikler | Finiş payı | 0.25 |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

Alet pencerenin bir ucunda dalma yapar ve diğer ucundan kayarak çıkar.

Profil Kaba Talaş, konisi ve dik faturaları olan dönel bir parçayı kabul eder. Normalleri ortak bir dönme ekseni paylaşmadığı için böyle bir modeli reddeden üretim, artık faset normallerinin ortak noktasını olağan mesafe toleransı içinde yeniden uydurur ve bu yeni uydurmayı yalnızca her özgün temas bu tolerans içinde kaldığında kullanır. Yön ve ret denetimleri sınırlarını korur; eksen dışında büyük bir çıkıntısı olan parça yine reddedilir ve ret iletisinde adı belirtilir.

**Sık görülen retler:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (talaş derinliği uç burnunun erişimini aşıyor; talaş derinliğini azaltın); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (bu finiş payı, kaldırılacak ham parça malzemesi demektir; profilin kendisi finiş pasoya aittir); "nothing to turn - the height window holds no length of the bar" (tornalanacak bir şey yok; yükseklik penceresi çubuğun hiçbir uzunluğunu içermiyor); "the roughing ladder holds no rung" (kaba talaş merdiveninde hiç basamak yok); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (kaba talaş merdiveni çok fazla radyal basamak oluşturur; talaş derinliği aşırı küçük).

## Profil Finiş Paso

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Tornalanmış bir profil boyunca tek bir finiş pasonun yandan görünümü.](../../../operation-paths.svg#ProfileFinish)

**Kullanım amacı:** kesici uç burnunun bitmiş profil boyunca tek bir geçişi. Bunu Profil Kaba Talaş'tan sonra (veya zaten ölçüye yakın bir ham parçadan sonra) seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

Talaş derinliği yoktur: izlenen düzen tek bir geçiştir.

**Sık görülen retler:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profil işleme bir çizgi değil, bir yaydır; bu uç radyüsü matematiksel bir noktadır ve bir nokta profil üzerinde ilerleyemez); "nothing to turn - the height window holds no length of the bar" (tornalanacak bir şey yok; yükseklik penceresi çubuğun hiçbir uzunluğunu içermiyor); "the turned profile has nothing to ride" (tornalanmış profilde üzerinde ilerlenecek bir şey yok).

## Kanal Kaba Talaş

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Bir kanal boyunca ardışık bıçak dalmalarının yandan görünümü.](../../../operation-paths.svg#GrooveRough)

**Kullanım amacı:** cidarlarda ve tabanda ince bir tabaka bırakarak, kanal bıçağıyla dalma dalma kanal açmak. Profilde serbest kesme bulunan yerlerde (uç burunlu bir kesici ucun erişemediği bir kanal) Profil Kaba Talaş yerine bunu seçin; Kanal Finiş Paso ile bitirin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Yükseklikler | Talaş derinliği | 0.5 |
| Yükseklikler | Finiş payı | 0.25 |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | Dalma ilerlemesi | 300 |

Bıçağın genişliği kesme izidir: kanal, pencere boyunca merkez merkez kesim yapılarak açılır.

**Sık görülen retler:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (pencere bıçaktan dar; istenen yere kanal sığmaz); "a blade of width ... cuts no band ..." (bu genişlikteki bir bıçak hiçbir bantta kesim yapmaz); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (bu finiş payı, kaldırılacak ham parça malzemesi demektir; taban tabandır, negatif pay diye bir şey yoktur); "grooving needs a positive stepdown" (kanal açma pozitif bir talaş derinliği gerektirir); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (merkez taraması çok fazla paso oluşturur; bıçak pencere için aşırı dar).

## Kanal Finiş Paso

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Bitmiş kanal tabanına yapılan bıçak dalmalarının yandan görünümü.](../../../operation-paths.svg#GrooveFinish)

**Kullanım amacı:** pay bırakmadan, her merkez için kanal tabanına bir dalma. Bunu Kanal Kaba Talaş'tan sonra seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | Dalma ilerlemesi | 300 |

**Sık görülen retler:** Kanal Kaba Talaş'ın pencere ve bıçak retleri ile "nothing to groove - the height window holds no length of the bar" (kanal açılacak bir şey yok; yükseklik penceresi çubuğun hiçbir uzunluğunu içermiyor).

## Kesip Ayırma

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Mil eksenine doğru tek bir radyal kesip ayırma yolunun yandan görünümü.](../../../operation-paths.svg#Part)

**Kullanım amacı:** bitmiş parçayı kanal bıçağıyla, ayırma düzleminde çubuktan kesip ayırmak. Merdiven çubuğun tüm yüksekliği boyunca aşağı iner ve son basamak bıçağın ucunu eksene getirir. Bunu en son seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Ayırma düzlemi Z | ham parça üstünün 25 üzeri / model altı |
| Yükseklikler | Talaş derinliği (basamak başına radyal paso verme) | 0.5 |
| Paso sayısı | Tolerans | 0.05 |
| Paso sayısı | Parça şudur | Kesilip ayrılan kısım |
| Paso sayısı | Arka ham parça payı | 0 |
| İlerleme hızları | Dalma ilerlemesi | 300 |
| Çubuk besleyici | Kesimden önce çubuk yükle / Çubuk sürme | kapalı / Besleyici dayaması |
| Çubuk besleyici | Kesimden sonra parçayı boşalt / Karşı mile aktar | kapalı / kapalı |
| Çubuk besleyici | Tarama sistemi bütçesi | Kapalı |

**The part is**, hangi kısmın bitmiş parça olduğunu seçer. **Cut-off piece**, serbest uçtan kesilip ayrılan kısmı parça olarak tutar. **Chuck piece**, aynada kalan kısmı parça olarak tutar ve serbest uçtan bir artık parçayı keser. Kesme izinin tamamı, ayırma düzleminin hurda tarafında kalır.

**Back stock**, kesme izinin tamamını ayırma düzleminden uzaklaştırır. Parçanın alın yüzeyinde, sonraki bir alın tornalama pasosu için bu kadar malzeme kalır. Sıfır değeri bıçağın yan yüzünü düzlemin üzerine getirir.

Çubuk besleyici sekmesi hiçbir takım yolunu biçimlendirmez: postlanan programın kesim öncesinde ve sonrasında hangi sinyalleri verdiğini belirtir. **Transfer to sub-spindle**, ikinci bir mil belirtmeyen bir makinede program kapısında reddedilir. **Probe budget**, bitmiş parçanın bir ölçümünü postlar ve modelin üzerinde bu bütçeden fazla malzeme kaldığında post işlemini durdurur.

**Sık görülen retler:** "nothing to part - the parting plane stands off the end of the bar" (kesip ayrılacak bir şey yok; ayırma düzlemi çubuğun ucunun dışında); "nothing to part - the parting plane stands in the air past the bar's top" (kesip ayrılacak bir şey yok; ayırma düzlemi çubuk üstünün ötesinde, boşlukta); "parting needs a positive stepdown" (kesip ayırma pozitif bir talaş derinliği gerektirir).

## Diş Açma

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Dönen bir çubuk üzerindeki senkronize helisel diş açma pasolarının görünümü.](../../../operation-paths.svg#Threading)

**Kullanım amacı:** modellenmiş bir dişi (döndürülmüş bir V kesiti) diş açma kesici ucuyla, artan derinlikte pasolarla tek noktalı olarak açmak. Her paso aynaya doğru ilerler.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| Paso sayısı | Adım | 2 |
| Paso sayısı | Derinlik | 1.08 |
| Paso sayısı | Paso verme | 0.4 |
| Paso sayısı | Diş yönü | Sağ diş |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

V'nin açısı operasyondan değil, aletten (aletin form açısından) gelir. Sağ diş M03 ile postlanır; sol diş ise kesici uç ters dönüşe göre bağlanmış olarak M04 ile postlanır. Diş açma sabit bir devir sayısı (G97) postlar.

Passes sekmesinde varsayılan olarak kapalı olan **Repeat each depth**, her kaba talaş pasosunu aynı derinlikte, yan yüzde ve helis fazında yineler. Finiş pasoları veya diş dibindeki yaylanma pasolarını yinelemez. G32/G33 çıktısı bu yinelenen pasoları içerir; Fanuc ve Tormach PathPilot G76 döngüleri bu seçeneği reddeder, çünkü bu döngüler her kaba talaş derinliğinde bir kez kesim yapar.

Fanuc **G76** post seçeneğinde, finiş ek ölçüsü ve yaylanma pasosu sayısı doğrulanmış pasoları tanımlar. Varsayılan metrik diş, fazladan bir tam derinlik pasosunu önlemek için artık `R0` yerine `R0.4` yazar. Varsayılan çıktı G32 olmaya devam eder. G76; dönüşümlü paso vermeyi, tek pasoluk bir dişi veya iki katı 0, 29, 30, 55, 60 ya da 80 derece değerlerinden biri olmayan bir yan yüz açısını reddeder. Ayrıca doğrulanmış paso sayısıyla eşleşemeyen, yuvarlatılmış sözcüklü bir paso planını da reddeder. Bunlar yazılım denetimleridir; Fanuc yan yüz G76 davranışı için hâlâ kumandada bir deneme çalıştırması gerekir. İşlemeden önce programı okuyun ve kumandanın döngüsünü doğrulayın.

Diş açma çekirdeği, sonlu ve pozitif olmayan bir adımı, derinliği veya paso vermeyi ve sonlu olmayan bir ilerlemeyi veya dalma ilerlemesini reddeder ve ret iletisinde bunu adıyla belirtir. Bunlar için hareket yazmaz.

**Sık görülen retler:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (diş açılacak bir şey yok: pencerede çubuk yüzeyinden aşağıya inen diş dibi yok; diş açma, MODELLENMİŞ bir dişin kesimini yapar); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (kesici uç bu adıma sığmaz: V, kesimi istenen kanaldan daha geniştir); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (bu derinlikteki diş, bu diş üstü yarıçapındaki çubukta ekseni aşar); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (dişin, kendi toleransı içinde diş üstünden ayırt edilebilen bir diş dibi yok; dişi derinleştirin veya toleransı daraltın); "the bar's axis stands ... degrees off the spindle ..." (çubuk ekseni, mile göre açılıdır); "the thread would run more than ... turns ..." (diş, izin verilenden fazla tur sürer); "threading needs a positive pitch" (diş açma için pozitif bir adım gerekir) (veya derinlik ya da yanaşma).

## Pah

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Modellenmiş bir pah üzerinden geçen tornalama pasosunun yandan görünümü.](../../../operation-paths.svg#Chamfering)

**Amaç:** modelde zaten bulunan bir pahı, belirtilen açıda, bir tornalama kesici ucuyla takip etmek. Modellenmiş tek bir koninin kesimini dar bir pencere içinde tek başına yapmak için Profile Finish yerine bunu seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| Paso sayısı | Silindirden açı | 45° |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

**Sık görülen retler:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model bu pencerede belirtilen açıda bir pah değil: dış yüzeyi, bu konumda tanımlanan koniden sapıyor; yüzeyi modelleyin veya pencereyi ona göre daraltın); "a chamfer of ... degrees is a face - facing is its own kind" (bu açıdaki bir pah bir alın yüzeyidir; alın tornalama ayrı bir operasyon türüdür); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (bu açıdaki bir pah bir silindirdir; bu operasyon türü yalnızca koni işler).

## Koni

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Modellenmiş bir koni boyunca ilerleyen tornalama pasosunun yandan görünümü.](../../../operation-paths.svg#TaperTurning)

**Amaç:** belirtilen iki çap arasındaki modellenmiş bir koniyi bir tornalama kesici ucuyla takip etmek.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| Paso sayısı | Alt çap / Üst çap | 20 / 16 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

Çaplar, modelin tolerans içinde tutması gereken bir taahhüttür.

**Sık görülen retler:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model, tanımlanan koni değil: dış yüzeyi bu konumda koni çizgisinden sapıyor; çubuğa ona yakın kaba talaş işlemi yapın veya koniyi modelin profiline çizin); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (bu çap geçerli bir ölçü değil: koninin uçları ya eksen üzerinde olmalı ya da mesajda belirtilen koşulu sağlamalıdır); "a taper that stands on the axis at both ends is a line, not a part ..." (iki ucu da eksen üzerinde olan bir koni, parça değil çizgidir).

## Multi-Pass

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Tornalanmış bir profil boyunca kaba talaş ve finiş pasolarının yandan görünümü.](../../../operation-paths.svg#MultiPassTurning)

**Amaç:** dış profile tek bir operasyonda kaba talaş ve finiş paso işlemi yapmak: önce Profile Rough kademeleri, ardından kalan payı aralarında paylaşan finiş pasoları. İkisini de tek bir alet yapıyorsa, Profile Rough ve Profile Finish çifti yerine bunu seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| Paso sayısı | Talaş derinliği | 0.5 |
| Paso sayısı | Finiş payı | 0.25 |
| Paso sayısı | Finiş pasoları | 3 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

**Sık görülen retler:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (finiş pasosu olmayan çok pasolu tornalama ham parça malzemesini bırakır; profili finiş pasosu oluşturur); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (bu kadar çok finiş pasosu bir tornalama programı değil, bir parlatma dizisidir; bu operasyon türü kademe sayısını sınırlar); Profile Rough operasyonunun talaş derinliği ve finiş payı retleri.

## Form

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Kavisli bir kanala dalan bir form aletinin yandan görünümü.](../../../operation-paths.svg#FormTurning)

**Amaç:** modellenmiş bir formu (tabanı kavisli, döndürülmüş bir kanal), taşlanmış bombesi ona uyan bir form aletiyle dalarak işlemek. Taban, aletin taşıdığı bir yay ise Groove Rough yerine bunu seçin.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

Ayarlanacak bir derinlik yoktur: derinliği model belirtir, bombe ise aletten gelir.

**Sık görülen retler:** "nothing to form - no surface stands ... down from the bar in this window ..." (form verilecek bir şey yok: bu pencerede çubuktan aşağıda hiçbir yüzey yok); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (bu yarıçaptaki bir bombe yay sayılmaz; düz bir taban geniş bir bıçak işidir); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (bu genişlikteki bant, kendi bombesinin erişimini aşacak şekilde taşlanmıştır; daha dar taşlayın veya bombeyi daha sığ yapın); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (pencerede, bu çekirdeğin tek operasyonda programlayacağından fazla formlu yüzey var; pencereyi bölün); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (bu konumdaki çukura uyan bombe eksenin üzerinde veya ötesinde kalıyor; bu bir deliktir ve delikler delik büyütme işidir).

## Delik büyütme

<!-- catalog:examples:start -->
**Örnek vakalar**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Mevcut bir delik cidarını takip eden bir delik katerinin yandan görünümü.](../../../operation-paths.svg#BoringTurning)

**Amaç:** parçada zaten bulunan bir deliğin iç cidarını, ucuyla cidarı takip eden bir delik kateriyle tornalama işlemine tabi tutmak. Modelde bulunan bir iç çap için bunu seçin; modelin eksen üzerinde dolu olduğu yerde operasyon reddeder, çünkü baralama matkapla delik delmez.

| Sekme | Ayar | Varsayılan |
|---|---|---|
| Yükseklikler | Güvenlik mesafesi Z / Parça üstü Z / Parça altı Z | ham parça üstünün 25 üzeri / model üstü / model altı |
| Paso sayısı | Tolerans | 0.05 |
| İlerleme hızları | İlerleme hızı / Dalma ilerleme hızı | 1200 / 300 |

Deliğin tuttuğu ölçü, alette ayarlanan kater uç yarıçapından gelir.

**Sık görülen retler:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (büyütülecek delik yok: pencerede açık bir delik boşluğu yok; bu konumda eksen dolu metaldir ve matkapla delmek bu operasyonun işi değildir); "the window's bottom stands within the nose's reach of the hole's floor ..." (pencerenin altı, ucun erişebileceği kadar delik tabanına yakın); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (pencerenin üstü, ucun erişebileceği kadar bir tavana yakın; üst Z değerini belirtilen sınıra indirin); "nothing to bore - the window holds no wall off the axis" (büyütülecek delik yok: pencerede eksenin dışında cidar yok).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

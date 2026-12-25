+++
title = "İlerleme ve devir"
description = "Kesme hızı, talaş yükü, kavrama ve talaş incelmesi ile CamCraft'ın bunları nerede sakladığı ve sınırladığı."
weight = 1
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

İlerleme ve devir, bir kesimin hızlı, temiz ve sorunsuz tamamlanabilir olup olmayacağını belirleyen iki sayıdır: aletin ne kadar hızlı döndüğü ve ne kadar hızlı ilerlediği.

## İlkeler

**Surface speed**, kesici kenarın aletin dış çapında malzeme içinde ne kadar hızlı ilerlediğidir. Alet boyutuna değil, iş parçası malzemesine ve alet malzemesine bağlıdır. **Talaş yükü** (diş başına ilerleme, `fz`), her kesici ağzın devir başına ne kadar malzeme kaldırdığıdır. Çok azı kesmek yerine sürtünmeye yol açar ve kenarda aşınma yapar; çok fazlası kenarı aşırı yükler.

Bunları makine ayarlarına dönüştüren iki formül:

- devir sayısı: `n = Vc x 1000 / (pi x D)`; burada `Vc` m/min, `D` mm ve `n` rpm cinsindendir (inç birimlerinde `n = Vc x 12 / (pi x D)`; burada `Vc` dakikada feet, `D` inç cinsindendir);
- ilerleme hızı: `vf = fz x z x n`; burada `z` kesici ağız sayısıdır.

**Kavrama.** Radyal kavrama (`ae`, yanal adım), çapın ne kadarının yanal olarak kesimde olduğudur; eksenel kavrama (`ap`, talaş derinliği) ise ne kadar derine inildiğidir. Büyük eksenel derinliği küçük radyal kavramayla birleştirmek, tüm kesici ağız boyunu kullanmanın alışılmış yoludur.

**Talaş incelmesi.** Radyal kavrama çapın yarısından az olduğunda, her kesici ağız tam kalınlıkta bir talaş kaldırmadan kesimden çıkar. Gerçek talaş `fz` değerinden daha incedir. Dik omuzlu bir kesimde oran `2 x sqrt(r - r^2)` olur; burada `r = ae / D`. Küçük yanal adımlarda amaçlanan talaş kalınlığını korumak için programlanan ilerlemeyi bu oranın tersiyle artırın. Bu düzeltmenin bir sınırı vardır: çok küçük yanal adımlarda katsayı aşırı büyür, bu nedenle sınırlandırılır.

**Dalma ve rampa ilerlemeleri.** Dalma, alete eksenel yönde yük bindirir; parmak freze bu yönde en zayıftır ve talaş dışarı çıkamaz, bu nedenle dalma ilerlemesi kesme ilerlemesinden çok daha düşüktür. Rampa veya helis giriş, inişi daha uzun bir yola yayar.

**Kesimi okumak.** Sürekli, düzgün bir ses doğrudur. Çığlık benzeri bir ses veya tırlama, hızın ya da kavramanın yanlış olduğu anlamına gelir. Talaş, temiz ve tek renkli kıvrımlar halinde çıkmalıdır. Çelikte mavi veya koyu renkli talaş ya da alüminyumda erimiş, kaynamış talaş, ilerlemeye göre fazla ısı olduğu anlamına gelir. Bunlar ilk kesimler için ipuçlarıdır, sayısal değerler değildir.

**Daha az rijit bir tezgâh**, daha düşük bir hızdan önce daha az kavrama ve daha düşük bir ilerleme gerektirir. Genellikle ilk değişiklik, radyal kavramayı azaltmaktır.

## CamCraft ne yapar

Bir operasyonun **Feeds** sekmesinde:

- **Spindle speed**, rpm olarak veya aletin çapı üzerinden kesme hızı olarak gösterilir ve düzenlenebilir: milimetre belgesinde m/min, inç belgesinde dakikada yüzey feet (SFM). Devir sayısı alete kayıtlıdır.
- **Feed** ve **Plunge feed**, operasyonda ayrı değerlerdir.
- **Climb milling** bir onay kutusudur (bkz. [Alet yolu stratejisi](@/guide/fundamentals/toolpath-strategy.md)).
- **Cutting data** grubu, belgenin iş parçası malzemesini, aletin kesici kenar malzemesini (HSS veya karbür) ve ağız sayısını tutar. Üçü de belirtildiğinde **Suggested**, yukarıdaki formüllerden bir başlangıç rpm değeri ve ilerleme gösterir. **Apply suggestion** öğesine tıklayana kadar hiçbir şey değişmez ve uygulama, geri alınabilir tek bir adımdır.
- `camcraft-tools speeds`, sıfır, negatif, sonlu olmayan veya 1000 mm'nin üzerinde olan bir alet çapını ve devir sayısının ya da ilerlemenin taşmasına yol açacak kadar küçük bir çapı reddeder. Bu durumda hiçbir değer yazdırmaz. Ret mesajı alet malzemesini ve çapı belirtir. Komut, 0'ın üzerinde ve en fazla 1000 mm olan bir çapı kabul eder. Alet kütüphanesindeki **Suggest feeds and speeds** de sıfırın üzerinde olmayan bir çapı reddeder.
- Önerideki değerler, metaller, plastikler ve ahşap esaslı router malzemeleri dahil iş parçası gruplarını içeren, ihtiyatlı başlangıç değerlerine sahip küçük bir yerleşik tablodan gelir. Bunlar bir başlangıç noktasıdır, sınır değildir. Öneri, bağlamanın tezgâhındaki mil sınırına uyar. Takılı bir tezgâh yoksa varsayılan tezgâh dosyasının sınırına uyar; post işlemci de bağlamayı bu dosyaya göre denetler, böylece önerilen rpm post işlemden geçer. Notlar da bunu belirtir ("no machine is mounted on this setup: the post checks it against the default machine file" (bu bağlamaya tezgâh takılı değil: post işlemci bağlamayı varsayılan tezgâh dosyasına göre denetler)). Tablo her alet türünü kapsamaz: öneri yapamadığında bunu adını belirterek söyler.
- Talaş incelmesi düzeltmesi yalnızca operasyonun optimum bir kavrama yükü belirttiği yerde uygulanır. Uyarlamalı boşaltma bunu belirtir.
- Torna aletleri sabit bir kesme hızı ve devir başına ilerleme belirtebilir; post işlemci bu durumda maksimum rpm sınırlamasıyla sabit kesme hızı yazar.

**CamCraft'ın uyguladığı sınırlar.** Öneri, takılı tezgâhın belirtilen mil devri aralığı ve ilerleme üst sınırı ile sınırlanır ve her sınırlama öneride adıyla belirtilir. Bundan bağımsız olarak program denetim kapısı, aleti tezgâhın belirtilen rpm değerinin üstünde veya altında çalışan bir operasyonu ve tahmini mil gücü tezgâhın belirtilen gücünü aşan bir operasyonu post etmeyi reddeder (yalnızca tezgâh, malzeme, ağız sayısı ve kavramanın tümü belirtildiğinde; CamCraft belirtilmemiş bir değere dayanarak hiçbir iddiada bulunmaz).

İş parçasını döndüren bir bağlama, ayrıca bir **iş parçası bağlama rpm sınırı** (ayna veya pens anma değeri) belirtebilir. Sabit kesme hızında rpm üst sınırı, tezgâhın, aletin ve iş parçası bağlamanın sınırlarından en düşüğü olur. Sabit rpm'de ise bu sınırı aşan bir operasyonun devri kısılmaz; operasyon adı belirtilerek reddedilir, çünkü kesim o devire göre planlanmıştır. Buna, pens anma değerini gerektiren, freze tezgâhında parçanın mile bağlandığı tornalama da dahildir. Normal frezeleme iş parçasını döndürmez. Bkz. [Bağlamalar](@/guide/set-up/setups.md) ve [İş parçası bağlama](@/guide/set-up/workholding.md).

CamCraft sesi veya talaş rengini ölçmez ve tezgâh rijitliğini modellemez. Değerlerin uygun olup olmadığını ilk kesimde öğrenirsiniz.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

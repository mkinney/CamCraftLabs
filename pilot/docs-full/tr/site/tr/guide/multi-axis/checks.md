+++
title = "Çok eksenli işlemede denetimler"
description = "Erişim ve hareket mesafesi, eğme toleransı, alet ve takım tutucu çarpışması, indeksleme salınımı ve neyin reddedildiği veya yalnızca uyarı verdiği."
weight = 5
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bir denetimin güvensiz olarak işaretlediği her şey post işlemini engeller. Aşağıdaki denetimler çok eksenli işleme için çalışır. Her biri neyi kapsadığını ve neyi kapsamadığını belirtir.

## Tezgah denetimi: eksen başına erişim ve hareket mesafesi

Bir program post edilmeden önce tezgah denetimi, her operasyonun önbellekteki hareketlerini bağlı tezgahın dosyasına göre değerlendirir ve her sorun için bir cümle yazar. Eğik ve döner eksenli hareketler için şunları bildirir:

- hareket aleti eğiyor, ancak tezgah eğme yapan bir döner eksen belirtmiyor;
- hareket, tezgahın hiçbir eksen belirtmediği bir döner eksen harfine komut veriyor;
- komut edilen açı o döner eksenin hareket mesafesinin dışında (aralığı yazdırır);
- X etrafındaki tek bir döner eksen, alet ekseni üzerinden yapılan değerlendirmeye göre poza erişemiyor;
- C ekseni olmayan bir tezgahta veya C ekseninin hareket mesafesi dışında bir mil C dönüşü.

Bir eksen için hareket mesafesi belirtmeyen tezgah, o eksen için denetlenmez ("the unstated-limit law" (belirtilmemiş sınır kuralı)). Tezgah dosyanızdaki sayıları tezgahın kılavuzuyla karşılaştırın. Sorun sayısı rapor üst sınırını aşarsa kalanlar sayılır.

AC bir tezgahta hareket mesafesi reddi, programdaki özgün hareketi belirtir; böylece onu takım yolunda bulabilirsiniz.

## Eğme toleransı

Erişim kuralları, +Z'den eğimi 1e-9 radyan (`UPRIGHT_TILT_RAD`) içinde olan bir aleti dik kabul eder. Böylece yalnızca kayan nokta gürültüsü kadar eğik olan bir hareket (döndürülmüş bir kurulumun üretebileceği gibi yaklaşık 1e-10 derece) dik olarak değerlendirilir ve yanlış bir takım tutucu çarpışması bildirmez. Bundan büyük gerçek bir eğim ise eğik aletler için kullanılan denetim yöntemiyle değerlendirilir.

## Sap, takım tutucu ve bağlama aparatı çarpışması

Doğrulayıcı, eğik hareketler boyunca her hareketin pozunda aletin sapını ve takım tutucusunu kesilmemiş ham parçaya ve parçaya karşı, bağlama aparatı bantlarını da alete karşı denetler. Bir temas, sap çarpması olarak bildirilir (hareket başına bir kez). 5 eksenli operasyonlardaki Shank avoid, böyle bir teması bildirilmeden önce pozu Max tilt konisi içinde temastan uzaklaştırır.

Dönen bir A eksenindeki Rotary Flow, radyal poz A çizgisinin ekvatorunu geçtiğinde artık yanlış bir "spindle housing strikes a fixture" (mil gövdesi bir bağlama aparatına çarpıyor) reddi almaz.

## İş parçasını döndüren döner eksende simülasyon oynatma

İş parçasını döndüren döner eksene sahip bir tezgahta (örneğin tabla tipi A), simülasyon oynatma gerçek kinematiği çizer. Parça, ham parça ve iş parçası bağlama elemanları, belirtilen döner eksen çizgisi etrafında döner. Alet dik kalır. Önceki sürümler aleti kendi ucu etrafında savrulmuş olarak çiziyordu. Bu yalnızca bir görüntüleme değişikliğidir: hiçbir denetim bunu okumaz. Oynatmanın sade ham parça kutusu yerine gösterdiği izlenen ham parça da iş parçasıyla birlikte döner; böylece parça dönerken ham parça olduğu yerde kalmaz, kutu, parça ve izlenen kesim görmüş ham parça tek bir koordinat çerçevesinde durur.

## Eğilebilir kafalı tezgahta simülasyon oynatma

Bir döner eksenin diğerini taşıdığı eğilebilir kafalı bir tezgahta, post işlemcinin yazdığı ve hareket mesafesi denetiminin değerlendirdiği değerler, eğme zincirinin çözdüğü eklem açılarıdır. Simülasyon oynatma da aynı çözümü okur: döner eksen bandı ve hareket adımı süreleri eklem açılarını kullanır ve oynatma göstergesi, akıştaki A ve B harflerini değil, bu açıları belirtir. Eğme zinciri olmayan bir tezgahta değişiklik yoktur. Bu yalnızca bir görüntüleme ve süre tahminidir; post edilen kelimeler değişmez.

<a id="index-swing"></a>

## İndeksleme salınımı

İş parçasını döndüren bir döner eksen (tabla tipi A veya B) indekslemeden önce post işlemci, aleti tezgahın güvenli Z konumuna götüren bir geri çekme hareketi yazar. Ardından post denetimi, o yükseklikteki alet ucunun, döner eksenle birlikte dönen ham parçanın, parçaların ve iş parçası bağlama elemanlarının döner eksen çizgisi etrafında süpürdüğü yarıçapın 5 mm payla dışında kaldığını denetler. Güvenlik mesafesi çok küçükse post işlemi, nedeni adıyla belirtilerek reddedilir.

- Tezgah dosyasında döner eksenin `nose_to_axis` değeri (güvenli Z'de mil burnundan eksen çizgisine olan mesafe) gerekir. Belirtilmemiş veya geçersiz bir değer redde yol açar, çünkü denetim dönüşün çarpmadan yapılacağını gösteremez.
- Süpürmeyi kurulumun pivotundan ölçer: döner eksen çizgisi üzerindeki bir nokta (iş parçasını döndüren iki döner eksende, çizgilerinin kesiştiği nokta). Kurulum, WCS orijininin bu pivota göre nerede olduğunu belirtir: WCS orijini eksi pivot, belge eksenleri boyunca mm cinsinden. `[0, 0, 0]`, orijinin pivot üzerinde olduğunu belirtir.
  - **Bağlama sayfasında.** Bağlamanın **Machine** satırına tıklayın. Döner eksen merkez çizgisi satırlarının altında, bağlama bu değeri belirtene kadar **WCS origin from the rotary pivot** alanında `not stated` gösterilir. **This setup states its WCS origin from the rotary pivot** kutusunu işaretleyin: değer X 0, Y 0, Z 0 (orijin pivot üzerinde) olarak başlar ve sayfa bunu belirtir. Alanlara belge biriminde başka bir X, Y veya Z yazın. Her değişiklik tek bir geri alma adımıdır ve kutunun işaretini kaldırmak değeri siler. Bir alan, sonlu bir sayı olmayan metni ve 100000 mm değerini aşan bir değeri reddeder ve nedenini belirtir; değer olduğu gibi kalır.
  - **MCP üzerinden.** `set_setup_wcs_from_pivot`, `[x, y, z]` alır ve `null` değeri siler. Sonlu olmayan veya 100000 mm değerini aşan bir koordinat ve hiçbir şeyi değiştirmeyen bir çağrı reddedilir. `get_rotary_stack` değeri `stated_wcs_from_pivot` olarak geri okur.

  Süpürülen iş parçasının montaj yüzeyine ve sabit bağlama aparatlarına karşı denetimi (aşağıda) aynı pivotu kullanır. Post işlemci, hiçbir şey belirtmeyen bir bağlamayı reddeder (`rotary pivot not stated`): iş parçası sıfır noktası ham parçanın üstünde veya bir plakanın üzerinde olduğunda, WCS orijinine göre alınan bir değer fazla yüksek veya fazla düşük olabilir.
- Yatay bir döner eksen çizgisini değerlendirir (X etrafında A, Y etrafında B). Düşey olan (C) her yüksekliği korur. Eğik bir çizgi reddedilir ve mesajda adı belirtilir.
- Kafayı taşıyan bir döner eksen (eğilen kafa) için geçerli değildir.

Post kapısı, süpürülen iş parçasını döner eksenin montaj yüzeyine ve sabit bağlama aparatlarına karşı da denetler. Makinenin `axis_to_table` değeri, döner eksen merkez çizgisinden montaj yüzeyine olan mesafeyi belirtir. Bir çarpışma post işlemini reddettirir. Belirtilmemiş bir montaj yüzeyi yüksekliği veya yarıçap denetiminin değerlendiremediği sabit çelik elemanlar, adı belirtilen bir "not judged" (değerlendirilmedi) sonucu verir. Bu güvenlik mesafelerini kendiniz denetleyin; "not judged" bir güvenlik onayı değildir.

## Reddedilen veya yalnızca uyarı verilen durumlar

| Koşul | Sonuç |
|---|---|
| Eğilebilen döner ekseni olmayan bir makinede eğme | Makine denetimi ve post işlemci tarafından reddedilir |
| Döner eksen açısı makinenin eksen hareket mesafesi dışında | Reddedilir |
| Seçilen post işlemcinin desteklediği indeksli veya eşzamanlı modların dışında kalan eğme | Post işlemci tarafından reddedilir; sayılan bir uyarı post işlemini engeller |
| İndeksleme salınımı güvenlik mesafesi çok küçük veya `nose_to_axis` belirtilmemiş | Reddedilir ve mesajda adı belirtilir |
| Sap veya tutucu, parçanın ya da ham parçanın içinde | Post işlemini engelleyen uyarı |
| Eğik konumlu bir programın ham parça simülasyonu | Adı belirtilerek "Not judged" (değerlendirilmedi): sütun motoru eğik bir aleti değerlendiremez, bu nedenle geçti sonucu öne sürülmez |
| Süpürülen iş parçasının, belirtilmiş bir montaj yüzeyine veya kapının değerlendirebildiği sabit bir bağlama aparatına karşı denetimi | Bir çarpışma post işlemini reddettirir; bilinmeyen geometri "not judged" sonucunu verir |
| Belirtilmiş mil gövdesinin bağlama aparatı geometrisine karşı denetimi | Algılanan bir çarpışma post işlemini engeller |
| Milin veya tüm makine gövdesinin parçaya ve ham parçaya karşı denetimi | Mil ile bağlama aparatı arasındaki denetim bunu denetlemez |

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

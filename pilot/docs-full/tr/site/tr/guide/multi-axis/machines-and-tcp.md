+++
title = "Tezgahlar, kinematik ve TCP"
description = "Tabla-tabla, kafa-kafa ve eğilebilir kafalı tezgahlar, hangi eksen sınırlarının geçerli olduğu ve her post işlemcinin eğik hareketlerde ne yaptığı."
weight = 1
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

## Bir tezgah dosyası CamCraft'a neleri bildirir

Tezgah dosyasının `parts` ağacı her ekseni hareket sırasına göre belirtir. Bir döner parça, bir `axis` yönü (etrafında döndüğü çizgi), derece cinsinden bir `travel` değeri ve altındaki parçaları taşır. Bundan üç sonuç çıkar:

- **Tezgah aleti eğiyor mu?** CamCraft bu soruyu geometrik olarak yanıtlar. Herhangi bir döner eksen Z kolonu olmayan bir yön belirtiyorsa tezgah eğme yapabilir. C tablası (ekseni Z boyunca) hiçbir şeyi eğmez. Yönü belirtilmemiş bir döner eksen hiçbir şeyi eğmiyor sayılır: yetenek ancak belirtilirse kabul edilir, asla varsayılmaz.
- **Döner eksen iş parçasını mı yoksa aleti mi döndürüyor?** Ağaçta altında kafa bulunan döner eksen aleti döndürür; altında kafa bulunmayan iş parçasını döndürür. [İndeks dönüş süpürmesi denetimi](@/guide/multi-axis/checks.md) yalnızca iş parçasını döndüren döner eksenlere uygulanır.
- **Hangi sınırlar geçerlidir?** Her döner eksenin hareket aralığı her hareket için ayrı ayrı, doğrusal eksenler ise kendi stroklarına göre değerlendirilir.

## Tablalı, kafalı ve eğilebilir kafalı tezgahlar

- **Tabla-tabla veya yalnızca tabla (beşik tabla veya 4. eksen tablası).** Döner eksen iş parçasını döndürür. Birlikte gelen `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` ve `haas-vf2-hrt210.mch` dosyalarının her birinde X etrafında tek bir A tablası vardır. Örnek beşik tabla `ac-trunnion-mach4.mch` dosyasında X etrafındaki A, bir C döner tablasını taşır; sayıları uydurmadır. Parça döner eksenin üzerinde durur, bu nedenle iş parçası sıfır noktası döner eksenin merkez çizgisi üzerinde olmalıdır (bkz. [İndeksli işleme](@/guide/multi-axis/indexed.md)).
- **Kafa-kafa veya eğilebilir kafa.** Döner eksenler mili taşır, bu nedenle parça sabit kalır. `tilthead.mch` böyledir: X etrafında A, ardından Y etrafında B, ardından kafa; her biri -120..120 derece ile sınırlıdır.
- **Frezeli tornalama (tahrikli aletler).** `millturn.mch` dosyasında Z etrafında bir C ekseni vardır. Bu, tahrikli alet işleri ve döner işleme için bir mil döner eksenidir, eğme ekseni değildir.

Bunun önemi:

- **Erişim.** Tezgah denetimi, çözülen döner eksen açılarını hareket aralıklarına göre, doğrusal hareketleri ise stroklarına göre değerlendirir.
- **Hangi sınırlar geçerlidir.** Tek döner ekseni X etrafında olan bir tezgah alet ekseni üzerinden değerlendirilir: A0 B180 gibi belirtilen bir konum, onun A180 karşılığı olarak okunur. Desteklenen, X etrafında A ve Y etrafında B zinciri için CamCraft eklem açılarını tezgah dosyasının belirttiği sırayla çözer. Post, eksen hareket mesafesi denetimi ve oynatma aynı çözümü kullanır.
- **Tekillikler ve çözüm dalı değişimleri.** Desteklenen A/B çözücüsü önceki eklem durumunu korur ve çözüm dalının ters çevrilmesini gerektiren bir kesme hareketini reddeder. Bu, her kumandanın döner eksen dinamiğinin bir modeli değildir. Programı kumandanın simülasyonunda doğrulayın ve tezgahın gerçek sınırlarını kontrol edin.

## TCP, RTCP ve TCP'siz çalışma

TCP (RTCP veya TCPM olarak da adlandırılır), programlanan noktanın alet ucu olduğu ve döner eksenler dönerken kumandanın ucu takım yolu üzerinde tutmak için doğrusal eksenleri hareket ettirdiği kumanda modudur. Bu mod olmadan programın telafi edici doğrusal hareketleri içermesi gerekir. `tormach.cps` ve `haas.cps` bu hareketleri X etrafındaki bir A tablası için hesaplar. `mach4.cps` indeksli AC beşik tabla işlemeyi destekler; eşzamanlı döner eksen hareketini reddeder.

Post, makine dosyasından `machine.rtcp` değerini okur (bir döner eksen Z dışında bir yön belirttiğinde true olur) ve şunları yapar:

| Post | Eğik hareketler |
|---|---|
| `fanuc.cps` | `machine.rtcp` true olduğunda, her alet için bir kez `G43.4 H<tool>` komutunu devreye alır ve döner eksen sözcüklerini modal olarak yazar. Şunları reddeder (sayılan uyarı, post engellenir): eğilen döner ekseni olmayan bir makinede eğme, makinenin karşılığında döner eksen belirtmediği bir harf, hazır çevrim grubu içinde eğme ve -X boyunca belirtilmiş tek bir döner eksen. |
| `doosan-dnm.cps` | `machine.rtcp` true olduğunda aynı `G43.4` yolu kullanılır. false olduğunda, TCP'siz yol yalnızca bir A tablasını indeksler: makine veya post seçenekleri tarafından bildirilen döner eksen kilitleme ve kilit açma kodları gerekir; B veya C sözcüklerini reddeder. |
| `tormach.cps` | TCP yok. X etrafında dönen bir tabla operasyonlar arasında indekslenir; bir operasyon içinde dönen A ekseni, post'un hesapladığı X Y Z hareketleriyle birlikte `G93` ile yazılır. Bkz. [İndeksli işleme](@/guide/multi-axis/indexed.md) ve [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | TCP yok. X etrafında dönen bir A tablası operasyonlar arasında indekslenir; bir operasyon içinde dönen A ekseni, post'un hesapladığı X Y Z hareketleriyle birlikte `G93` ile yazılır; diğer tüm eğmeler reddedilir. Bkz. [İndeksli işleme](@/guide/multi-axis/indexed.md) ve [Sürekli 4 eksen](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | TCP yok. Ölçülmüş pivot verileriyle bir AC tabla-tabla beşiğini (trunnion) indeksler. Eşzamanlı döner eksen hareketini reddeder. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Her eğik hareketi reddeder: bu post'ların RTCP çıkışı yoktur. |
| `carvera.cps` | Her eğik hareketi reddeder: post 3 eksenlidir. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Torna post'ları; `fanuc-lathe.cps` C ekseni tahrikli alet bölümlerini işler ve A/B sözcüklerini reddeder. |

Reddedilen bir eğme, post'u engelleyen sayılan bir uyarıdır; böylece fark edilmeden bir dosyaya giremez.

### Kumandanızda TCP yoksa

Makinenin gerçek yapılandırmasını destekleyen bir post kullanın. TCP olmadan `tormach.cps` ve `haas.cps`, A'nın X etrafında döndüğü sürekli işlemeyi destekler; `mach4.cps` ise yalnızca indeksli AC işlemeyi destekler. Bu modları başka bir döner eksen düzenine genişletmeyin.

`doosan-dnm.cps` post'unun TCP'siz yolunda, ilk indeksleme A0 olsa bile açıkça yazılır; bu, alet değişiminden sonra da geçerlidir. Post, bildirilmiş döner eksen kilitleme ve kilit açma kodlarını gerektirir. Çıktısını kullanmadan önce seçilen post'un gereksinimlerini kontrol edin.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=tr&commit=106a0237c2dba241cab2d8f9cd58a5fcc27d7f32).

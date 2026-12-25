+++
title = "Post işlemci API'si"
description = ".cps manifesti, kancalar (hook), kayıtlar, yardımcılar ve hata ayıklama iş akışı."
weight = 8
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Bir CamCraft postu, `.cps` uzantılı düz bir JavaScript dosyasıdır. Motor dosyayı bir kez yürütür, ardından her girdi kaydı için onun kancalarını (hook) çağırır. İçe aktarma, dosya sistemi çağrısı veya kumanda bağlantısı yoktur. **Load post (.cps)** ile yüklenen bir postu incelemek için bu başvuru sayfasını kullanın.

Bu sayfa CamCraft'ın kendi biçimini açıklar. Kaynakları `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` ve `crates/post/src/post/` konumlarıdır. Güncel davranışı kod belirler.

## Manifest

Manifest değerlerini en üst düzeyde, kancalardan önce tanımlayın. Boolean yetenek bayrakları `true` olmalıdır. Bir bayrağı yalnızca post o davranışı gerçekleştirip test ettikten sonra ayarlayın. Bir bildirim, kumanda desteğini gerçekleştirmez.

| Özellik | Değer ve amaç |
|---|---|
| `description` | Postun insanlarca okunabilen adı; reddetme iletilerinde de kullanılır. |
| `vendor` | Yazar veya tedarikçi metni. Yeni proje postları `"Camcraft"` kullanır. |
| `legal` | Yasal bilgi veya köken metni. |
| `certificationLevel` | Açıklayıcı uyumluluk üst verisi; makine güvenliğini belgelemez. |
| `minimumRevision` | Açıklayıcı revizyon üst verisi; motorun davranış kurallarını seçmez. |
| `extension` | Uygulamanın oluşturduğu dosya adları için `"nc"` gibi bir çıktı uzantısı. Bağımsız CLI, açıkça verilen çıktı yolunu kullanır. |
| `setCodePage` | Mevcut postların kullandığı uyumluluk üst verisi ataması; bir çıktı kodlayıcısını yapılandırmaz. |
| `capabilities` | Sayısal maske: frezeleme için 1, tornalama için 2. Uygulama, postun hangi mili sürdüğünü belirlemek için bunu kullanır. |
| `serves` | Makine türü dizesi veya dizisi: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Yerleşik postların ayrıca bir kayıt defteri kimliği vardır. |
| `programUnits` | Desteklenen program birimleri; normalde `"mm inch"` veya `"mm"`. İnç isteği `inch` gerektirir. |
| `endUnits` | `"G20 G21"` veya `"G700 G710"` gibi birim sözcükleri; `"note"` bunun yerine bir not yazılmasını destekler. EndUnits seçeneği için gereklidir. |
| `coolantModes` | `Coolant` değerini okur ve seçilen makine soğutma sıvısı kodunu yazar. Bu olmadan, tam akış (flood) dışındaki istekler reddedilir. |
| `afterModes` | İstenen duruşlar veya referansa dönüş hareketleri ile bağlama değişimi duruşları dahil `AfterOperation` işlevini gerçekleştirir. |
| `liveTooling` | Mil C açılarıyla radyal tahrikli alet işlemlerini gerçekleştirir. |
| `partInSpindle` | Frezede parçanın mile bağlı olduğu bir bölüm yazar: ham parçanın `G43 H` kodu, tabla istasyonunun iş parçası sıfır noktası ve `M3` veya `M4`, alet değiştirme yok ve X yarıçap olarak. |
| `axisInversion` | Motorun aynalanmış X/Y akışını, yay ve düzeltme değişiklikleri dahil gerçekleştirir. WCS çevirmeleri için de gereklidir. |
| `probeAxisInversion` | Aynalanmış makine eksenlerinde doğrulanmış prob ölçümünü gerçekleştirir. |
| `threadHands` | `SpindleDirection` değerini okur ve diş yönü için gereken mil dönüş yönünü yazar. |
| `workOffsetIndex` | `WorkOffset` değerini 1 tabanlı bir sayı olarak alır. Bu olmadan, 1–6 numaralı iş parçası sıfır noktaları `G54`–`G59` olarak gelir. |
| `workOffsetMax` | Desteklenen en yüksek iş parçası sıfır noktası numarası; varsayılan 6'dır. Geçerli bir bildirim, 1 ile 1000 arasında bir tam sayıdır. |
| `failOnWarning` | `true` ise motor veya betik bir uyarı bildirdiğinde programın tamamı reddedilir. |
| `continuousThreading` | Talaş kırma dalışlarını tek bir senkronize zincir olarak gerçekleştirir. Kumandanın el kitabı, ardışık tümceler boyunca senkronizasyonu desteklemelidir. |
| `taperThreading` | `TaperThread` değerini ve dişin `Taper` değerini (diş boyunca birim uzunluk başına çap değişimi) okur ve kumandanın koni sözcükleriyle konik bir diş yazar (Fanuc torna postunda `G32 X Z F` pasoları veya `G76` kodunun `R` sözcüğü). Bu olmadan konik diş reddedilir; hiçbir zaman düz diş olarak post edilmez. |
| `rotariesBeforeTraverse` | `true`, betiğin ilk X/Y konumlanma hareketinden önce, güvenli Z'de döner eksenleri her bölümün duruşuna döndürdüğünü belirtir. Bu durumda ilk konumlanma denetimi, işi operasyonun kendi duruşunda okur. Bu olmadan denetim, önceki programın bırakabileceği her duruşu okur. Bunu bildiren, kullanıcının kendi betiği için yol üzerine bir not eklenir. |
| `uprightReturn` | `true`, eğik bir bölümü izleyen her bölümün başında, ilk X/Y konumlanma hareketinden önce betiğin güvenli bir yüksekliğe geri çekme yaptığını ve döner eksenleri sıfıra döndürdüğünü belirtir. Bu olmadan motor, bir döner ekseni sıfırdan farklı bırakan bir bölümden sonra açı belirtmeden başlayan bölümü adını belirterek reddeder. |
| `uprightReturnModel` | Yalnızca tek bir makine modelinde döner eksen yazan bir betik için `uprightReturn` bildiriminin geçerli olduğu makine model adı, örneğin `"FluidNC 4-axis"`. Diğer tüm makinelerde motor, betiği `uprightReturn` bildirmeyen bir betik olarak okur. Bu olmadan bildirim her makinede geçerlidir. |
| `traverseAtAxisTop` | `true`, betiğin her bölümde alet ekseni boyunca hareket mesafesinin en üstüne geri çekme yaptığını, operatörün uç yüksekliğini ve X/Y yolunu denetlemesi için durduğunu, ilk X/Y konumlanma hareketini bu en üst noktada yaptığını ve ardından başlangıç noktasının düşey sütununda programlanan başlangıca indiğini belirtir. Bu durumda post sırasında ilk konumlanma denetimi, güvenlik mesafesi yüksekliğini ham parçanın üstüne göre ve yalnızca o sütundaki bağlama aparatlarına göre okur. Bu olmadan denetim, güvenlik mesafesi yüksekliğini bağlamadaki her bağlama aparatına göre okur. Bu bildirim yalnızca CamCraft ile birlikte gelen bir postta kabul edilir: kullanıcının kendi betiği bu bildirim yokmuş gibi okunur. Heidenhain Klartext postu bunu ayarlar. |
| `manualToolChange` | Operatörün her alet değiştirmeyi denetleyebilmesi için betiğin duruş yazdığı manuel alet değiştirme modlarının listesi, örneğin `["manual-retract-top"]`. Modlar, makinenin `tooling.tool_change` ayarındaki modlardır: `manual` ve `manual-retract-top`. Makine, betiğin listelemediği bir manuel mod belirtirse motor, herhangi bir kanca çalışmadan önce, postu ve makineyi adlarıyla belirterek reddeder. Bir modu listeleyen betik, duruş dizisi üzerinde denetlenmemiş her makineyi de reddedebilir, çünkü geri çekme ve duruş makine parametrelerine bağlıdır. |
| `trunnionInverseKinematics` | `true`, betiğin RTCP'siz (`controller.rtcp: false`) bir AC tabla-tabla makinede eşzamanlı 5 eksenli bir bölümü post ettiğini belirtir. Motor her tümceyi makinenin `X Y Z A C` değerlerine çözer (B, 0'dır) ve her ilerleme tümcesine ters zaman ilerlemesini `InverseTimeFeed` olarak verir (G93 için min^-1; hızlı harekette ve ilk konumlandırma tümcesinde null). `FeedRate` mm/min olarak kalır. Motor; yayı, sabit döngüyü, alet yarıçapı düzeltmesini, prob, diş açma, torç veya jet kaydını, eksik beşik (trunnion) geometrisini ve belirtilen doğrusal eksen hareket mesafesinin dışında kalan bir çözülmüş duruşu adını belirterek reddeder. Bu olmadan betik akışı değiştirilmemiş olarak alır. |
| `trunnionDatum` | `true`, betiğin bağlamanın beşik (trunnion) montaj bilgisini (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`; her biri mm cinsinden `X Y Z`) okuduğunu ve bölümün her tümcesini bu iş sıfır noktasından yazdığını belirtir. Bulunmayan bir PARAM varsayılan değerini korur: makine dosyasının `A.pivot` değeri, sıfır parça kaydırması, C tablasının merkezindeki sıfır noktası. Bu olmadan motor, bu üçünden birini belirten bir bölümü adını belirterek reddeder. İstisna, `trunnionInverseKinematics` geçişinin post ettiği eşzamanlı bölümdür. |
| `lineEnding` | `"lf"` (varsayılan) veya `"crlf"`: her program satırının sonu. Motor bunu `onClose` sonrasında okur; böylece `onOpen` bunu bildirilen bir seçenekten ayarlayabilir. Diğer değerler adı belirtilerek reddedilir. |
| `linearizeArcs` | `true`, G2/G3 bulunmayan bir kumanda için her yay kaydını `onLinear` üzerinden düz kirişler olarak yazar. Kiriş yüksekliği `chordTolerance` değeridir (mm, belirtilmediğinde 0.01). Motor her ikisini de `onOpen` sonrasında okur; pozitif bir sayı olmayan `chordTolerance` adı belirtilerek reddedilir. |
| `explains` | `"paren"` veya `"semi"`. Post, tümcelerine `explain(...)` eklemelidir. |
| `commentMax` | Sınırlayıcılar dahil en büyük açıklama yorumu uzunluğu; varsayılan 60'tır. Explain açıkken 8 ile 255 arasında bir tam sayı olmalıdır. |
| `explainWords` | İsteğe bağlı lehçe anlamları: metin, bir anlamı atlamak için `""` veya bir değer sözcüğünü dahil etmek için `{said: "...", takes: "S"}`. |
| `explainTool` | T0101 gibi torna alet sözcükleri için `"station-offset"`; aksi halde ortak alet yorumlamasını kullanın. |
| `declaredOptions` | Ana uygulamanın gösterdiği ve CLI, MCP ve betikler aracılığıyla kabul edilen, türü belirli seçenekler. Aşağıya bakın. |
| `wireEdm` | EDM koşulu dahil tel erozyon bölümlerini gerçekleştirir. |
| `floatingTapping` | Açıkça istenen yüzer tutuculu kılavuz çekmeyi gerçekleştirir. Rijit kılavuz çekmeyi yüzer kılavuz çekmeye dönüştürmez. |
| `tapChipBreak` | Talaş kırmalı kılavuz çekmenin (`Q` değeri sıfırdan büyük bir kılavuz çekme döngüsü) gagalama adımını, mili ve ilerlemeyi senkronize tutan bir döngü içinde yazar veya adını belirterek reddeder. Bu olmadan talaş kırmalı kılavuz çekme reddedilir. Bunu yalnızca Fanuc postu ayarlar: **Rigid tap M29 before G84** seçeneği açıkken `M29 S` sonrasında `G84` üzerinde `Q`. |
| `fineBoring` | Ölçülmüş yanal kaydırmasıyla bir hassas delik büyütme döngüsünü gerçekleştirir. |
| `millSpindleReverse` | Sol kesme yönlü bir frezeleme aleti için M04'ü gerçekleştirir. |
| `leftHandTapping` | `TapHand left` değerini okur ve bir sol kılavuz çekme döngüsü yazar (Haas postunda M04 altında G74). Bu olmadan sol diş kılavuz çekme reddedilir. |
| `wcsRotation` | Kumanda tarafında WCS döndürmeyi gerçekleştirir. Makine ayrıca koordinat döndürme desteğini belirtmelidir. |
| `toolChangeMacros` | İlk alet değiştirmenin ve her farklı alet numarasının çevresine yazılan isteğe bağlı `{before: "...", after: "..."}` NC dizeleri. Yinelenen alet numaraları yine de kancayı çağırır. |

Arayüzde `n` indeksli sıfır noktası için kumandanın kullandığı adı göstermek üzere `workOffsetName(n)` tanımlayın. Bu bir görüntüleme yardımcısıdır, hareket hook'u değildir. Parçanın milde olduğu bir bağlama, her bölümü bağlamanın iş parçası sıfır noktası yuvasında değil, o bölümün aletinin tezgah tablasındaki istasyonunun iş parçası sıfır noktasında post eder. Döndürülmüş iş parçası sıfır noktası reddi, bu istasyon kelimesini adıyla belirtir. NC simülasyonu, etkin bir parça-milde bağlaması için aynısını yapar: bir istasyon kelimesi belirten bir program reddedilir ve ret mesajı kelimeyi, tabladaki aleti ve bağlamayı adıyla belirtir (çağıranın verdiği bir orijin bu reddi kaldırmaz); kullanımdaki hiçbir istasyonun belirtmediği bir kelime ise istasyon kelimelerini adıyla belirten bir uyuşmazlık olarak reddedilir. Post, böyle bir bölümü XZ meridyenine yerleştirir ve bir `+X` istasyonunu aynalar; simülasyon çerçevesi bunu tersine çeviremez. Post edilen G kodu değişmez. Parça-milde bağlamasında döndürülmüş bir iş parçası sıfır noktası, gerekçesiyle reddedilir: tabla istasyonu bölümü, parçanın tabladaki aletten görülen konumudur ve WCS dönüşü taşımaz. NC simülasyonu da döndürülmüş bir WCS'yi reddeder, çünkü yalnızca dik bir WCS'yi eşler (bir orijin ve bir eksen işareti, dönüş yok).

Bildirilmemiş bir `serves`, plazma veya EDM işlerini kabul etmez. Diğer tezgahlarda uygulama ayrıca postun bir frezeleme veya tornalama diyalekti kullanıp kullanmadığını denetler.

Her `declaredOptions` girişinde bir `type` ve ona uyan bir `default` bulunur. Türler `boolean`, `integer`, `number`, `string` ve `enum` türleridir. İsteğe bağlı alanlar `title`, `description`, `group`, `min` ve `max` alanlarıdır. Bir enum için boş olmayan `choices` gerekir: dizeler veya `{id, title}` nesneleri. Örneğin: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Post, çözümlenen değeri `postOptions.pauses` olarak okur. `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` ve `BetweenSetups` dahil ana uygulama seçenek adları ayrılmıştır.

## Hook sırası ve argümanlar

Başlatma sırasında betik yüklenir, seçenekler ve desteklenen koordinat dönüşümleri doğrulanır, ardından `machine`, `program`, `programTools` ve `postOptions` yayımlanır. `onOpen()` bir kez çağrılır. Kayıtlar daha sonra akış sırasıyla çalışır. Tablo olayları açıklar; her satırın çağrılmasını zorunlu kılmaz. `onClose()` son kayıttan sonra bir kez çalışır.

| Olay | Hook'lar ve argümanlar |
|---|---|
| Program başlangıcı | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Ardından bir `SpindleSpeed` parametresi, `onSpindleSpeed()` hook'unu argümansız çağırır. |
| `TOOL` | `onToolChange(number, name)`, varsa alet değiştirme makrolarının içinde. |
| Bölüm sınırları | `onSection()` ve `onSectionEnd()`. Etiket bir argüman değildir. |
| Hareket | Önce `onCommand(name)`: `Rapid`, `Linear` veya `Circular`; ardından `onRapid()`, `onLinear()` veya `onCircular()`. Bir dalma, tanımlıysa `onPlunge()` hook'unu, değilse `onLinear()` hook'unu kullanır. |
| Döngü | `onCommand("Drilling")`, ardından `onCycle()`, `onCyclePoint()`, pozitif bekleme süresi için `onDwell(seconds)` ve `onCycleEnd()`. |
| Uyarı | `onComment(text)`. Hook hiçbir şey çıktılamasa bile sayılan bir uyarı olarak kalır. |
| Düzeltme | `onRadiusCompensation(side)`; burada side `left`, `right` veya `off` değeridir. |
| Diş döngüsü sınırları | `onThreadCycle()` ve `onThreadCycleEnd()`. Açık hareket pasoları yine de ardından gelir; yerel döngü kullanan bir post bu pasoları kendisi filtrelemelidir. |
| Parça taşıma | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Ölçüm isteği | `onProbe()`. Bu, tarama hareketinden ayrıdır. |
| Tarama hareketi ve sonucu | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plazma başlığı ve torç | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Markalama | `onMark()`: `MARK<ms>` belirten bir `PLASMA` başlığı altında, son hareket kaydının bittiği noktada tek bir işaret. `properties.MarkDwell` saniye cinsinden süredir. `properties.MarkHead`, `torch` veya `marker` olur; `marker` için `machine.markingHead`, `dx`, `dy` (mm), `on` ve `off` değerlerini verir ya da makine dosyası bir markalama kafası belirtmiyorsa `null` olur. Motor, betikte `onMark` yoksa, hiçbir başlık bekleme süresini belirtmiyorsa veya torç yanıyorsa bir `MARK` kaydını reddeder. |
| Plazma THC kilidi | `onThcOff()`, ilk hareketinden önce yükseklik kontrolü kilidini başlatır. `onThcOn()`, son hareketinden sonra kilidi sona erdirir. Her iki hook da argüman almaz. |
| Plazma torcu bekleme süresi | `onTorchDwell(seconds)`: yanan torç, son hareket kaydının bittiği noktada `seconds` (0.001 ile 60 arası) boyunca hareketsiz durur; bu, köşe kuralının keskin köşedeki bekleme süresidir. Motor, betikte `onTorchDwell` yoksa veya hiçbir torç yanmıyorsa bir `DWELL` kaydını reddeder. |
| Plazma adlandırılmış sinyali | `onSignalOn()`, ilk hareketinden önce sinyali başlatır. `onSignalOff()`, son hareketinden sonra sinyali sona erdirir. Her iki hook da argüman almaz; ad `properties.Signal` içindedir. |
| Su jeti | `onJetOn()` ve `onJetOff()`: bölümün `WATERJET` başlığı altında jet, sonraki hareket kaydından önce açılır ve önceki kayıttan sonra kapanır. |
| Program sonu | `onClose()` |

Bir hareketi veya döngüyü yalnızca `onCommand` hook'undan gelen birebir `false` değeri filtreler. Motor, filtrelenen kayıtları sayar ve izde gösterir. Filtrelenen bir hareket motorun konumunu değiştirmez: sonraki kayıt, programın en son yazdığı noktadan başlar. Filtrelenen bir döngüde de sonraki zincir yine delikte (X, Y, R) başlar. Filtrelenmiş kaydı olan bir program eksiktir. Uygulama bu programı reddeder ve hiçbir dosya yazmaz; ret mesajı sayıyı ve postun her `message()` iletisini verir. `--allow-swallowed` vermediğiniz sürece `post` aracı da bu programı reddeder. Tarama ve torç olayları dahil yaşam döngüsü hook'ları `onCommand` hook'unu atlar. Çoğu hook bulunmayabilir, ancak düzeltme, korumalı tarama veya torç kumandası kayıtları oluştuğunda motor eksik hook'ları reddeder. THC kilitleri ve adlandırılmış sinyaller, çiftlerinin her iki hook'unu ve yanan bir torcu gerektirir. Desteklenmeyen diğer davranışlar, açık bir nedenle `message()` çağırmalıdır.

## Girdi kayıtları

`.cnc` akışı `; HSMW-CNC v1` ile başlar. Bu başlık yoksa ayrıştırıcı eski `.cl` biçimini kabul eder. Geometri tam sayı mikrometre kullanır; ilerleme hızları mm/min değerinin 1000 ile çarpılmış halidir; döner eksen kelimeleri milidereceyi kullanır. Hook'lar milimetre, mm/min, derece ve saniye alır. Ayrıştırıcı, iz için kayıt indekslerini atamadan önce eski döngü işaretçilerini program sırasına getirir.

| Kayıt | İçerik |
|---|---|
| `PARAM name value` | Adlandırılmış değer; dizeler boşluk içerebilir. Yazıcıda gerçel değerler altı ondalık basamak kullanır. |
| `WARN text` | Doğrulama uyarısı; sayılır ve `onComment` hook'una aktarılır. |
| `TOOL number name` | 1 tabanlı kütüphane alet numarası ve aletin adı. |
| `SECTION label` / `ENDSECTION` | Operasyon sınırları. |
| `Rapid X i Y i Z i` | Mutlak hızlı hareket bitiş noktası. |
| `Feed X i Y i Z i F i` | Mutlak ilerleme bitiş noktası ve ilerleme hızı. |
| `Plunge X i Y i Z i F i` | Mutlak dalma bitiş noktası ve ilerleme hızı. |
| `Arc CW` veya `Arc CCW`, ardından XYZ/F ve iki merkez kelimesi | `I J` XY'yi, `I K` XZ'yi, `J K` YZ'yi seçer. `IJKIncrement` özellik adına rağmen merkezler mutlaktır. |
| Hareket son eki `A i B i C i` | Komut verilen alet açıları. Bunlar ucun konumunu belirler; pivot düzeltmesi anlamına gelmez. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Sabit döngü. R geri çekme yüksekliği, ENTRY giriş yüksekliği, Q gagalama adımı, P milisaniye cinsinden bekleme süresi, AT zincir referans noktasıdır. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Bir sonraki harekette düzeltmeyi devreye alır veya iptal eder. WEAR yoksa izleyen yol parça konturudur; WEAR varsa kesici merkezinin yoludur. |
| `THREAD …` / `THREAD END` | Açık pasoların çevresindeki yerel diş açma döngüsü tanımı. Gerekli kelimeler aşağıda listelenmiştir. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Parça taşıma; aktarma istasyonları 1 tabanlıdır. |
| `PROBE i` | Ölçüm toleransı isteği. |
| `GUARD x y z F feed` | Temasta duran korumalı tarama sistemi konumlandırması. |
| `TOUCH x y z EXPECT x y z F feed M index` | Tarama sistemi hedefi, beklenen tetikleme noktası, ilerleme hızı ve ölçüm indeksi. Ölçüm yoksa `-` kullanın. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Tarama sisteminin tetiklenmesinden sonra artımlı geri kaçma, beklenen bitiş noktası ve ilerleme hızı. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Tarama sistemi sonucu: n sıfır noktasını (0–5) ayarlar veya yalnızca doğrular. Ölçülen eksenler için AXIS gruplarını tekrarlayın. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Bölümün kesim genişliği (kerf), yükseklikleri, gecikmesi, düzeltme ve ilerleme modu. Belirtilmeyen yükseklikler ve gecikme, kumanda otomasyonuna aittir. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, isteğe bağlı olarak `PARENTid SMALLfactor` | Bir kontur başlatır; SMALL, 1000 ile çarpılmış bir ilerleme hızı katsayısıdır. |
| `TORCH OFF Cid` | Aynı konturu bitirir. Torç yanarken hızlı hareket yapılmasına izin verilmez. |
| `MARK` | Önceki hareket kaydının sonunda tek bir işaret (punta vuruşu). |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Plazma torcu yükseklik kilidi ve adlandırılmış sinyaller. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Bir su jeti bölümünün, `SECTION` öncesindeki başlığı. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Bir kontur için jeti açar veya kapatır. |
| `START X i Y i Z i` / `END` | Eski konum işaretçileri; hook çağrılmadan tüketilir. |

Döngü türleri `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` ve `FINEBORE` türleridir. Ayrıştırıcı ayrıca `X1000`, `X 1000`, `X:1000` veya `X=1000` gibi bitişik ya da ayrık anahtarlı kelimeleri kabul eder. Diş kayıtları `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND` gerektirir; isteğe bağlı bayraklar `ALT 1`, `REP 1`, `DIP 1` ve `AIR 1` bayraklarıdır (döngünün paso derinliğine hızlı hareketle dalması boşlukta, malzemeye değmeden yapılır). LEAD ondalık bir milimetre değeridir; ANGLE derece cinsindendir. Diğer geometri kelimeleri mikrometredir. HAND, `right` veya `left` olur.

## Hook'ların kullanabildiği özellikler

`properties` (`W` olarak da) birikmiş parametreleri ve geçerli kaydın değerlerini içerir. İsteğe bağlı değerleri kullanmadan önce sınayın. Eksik döner eksen kelimeleri sıfır değildir, hiç bulunmaz. İş parçası sıfır noktasına göre çıktı için mutlak konumlardan `OriginX/Y/Z` değerlerini çıkarın. Artımlı değerlerden orijini çıkarmayın. Motor, bildirilen WCS ve makine ekseni dönüşümlerini hook'lardan önce uygular.

| Özellikler | Anlamı |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Kayıttan önceki nokta ve kaydın bitiş noktası (mm). Döngüde XYZ, merkez XY ve alt Z'dir. |
| `A`, `B`, `C` | Derece cinsinden, isteğe bağlı komut açıları. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Mutlak merkez nesnesi `{I,J}`, `{I,K}` veya `{J,K}`; düzlem `XY`, `XZ`, `YZ`; yön `CW` veya `CCW`. |
| `FeedRate` | mm/min cinsinden ilerleme hızı. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Alet kimliği ve geometrisi. Köşe radyüsü yalnızca pozitif olduğunda dahil edilir. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; isteğe bağlı `reverse` mil istekleri; isteğe bağlı `radial` tahrikli alet işlemi. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Sıfır noktası indeksi veya eski G kelimesi ve mm cinsinden bağlama orijini. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | mm cinsinden ham parça sınırları ve tornalama süpürme yarıçapı. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Ters çevrilmiş X/Y harfleri; derece cinsinden WCS sapma açısı (yaw); dönüş modu `bake` veya `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Soğutma sıvısı isteği, bölüm sonu eylemi ve bağlama değişikliği için sonraki bağlamanın adı. Belirtilmeyen soğutma sıvısı bol soğutma (flood) demektir; belirtilmeyen eylem devam etmek demektir. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | mm cinsinden bölüm yükseklikleri. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Kimlik ve açıklama bilgileri; torna yönelimi 1–9, uygun tornalama bölümleri için uç kontrol noktasını da tanımlar. |
| `command` | Hareket veya yaşam döngüsü olayının adı. |
| `Advance`; `From`, `To`; `Tolerance` | mm cinsinden yükleme ilerletme mesafesi, aktarma istasyonları, mm cinsinden ölçüm toleransı. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Taraf, mm cinsinden yarıçap ve `control` veya `wear`. |
| `CycleType`, `TappingMode` | Döngünün amacı; FLOATINGTAP, `floating` ile `TAP` olur, TAP ise `rigid` kullanır. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Döngünün geri çekme/giriş yükseklikleri, mm cinsinden gagalama adımı, saniye cinsinden bekleme süresi, ilerleme hızı; eski döngü ilerleme hızı null olabilir. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Açılmış zincirin ilerleme hızı ve en alt Z'si; hassas delik işlemede yanal kaydırma. Bunlar mevcut olmadığında null olabilir. |
| `LinearMovementIncludeOpts` | Dalmalar için `{L:[1]}`. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Diş döngüsünün bitiş noktası ve ölçüleri. Açılar derece, uzunluklar mm cinsindendir. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Diş döngüsünün mantıksal (boolean) değerleri. Önceki bir PARAM da ChipBreakDips adını verebilir. |
| `SetWorkOffset` | Tarama sistemi sonucunun hedefi: **0 tabanlı**, G54–G59 için 0–5; -1 hiçbirini ayarlamaz. Bu, WorkOffset değerinden farklıdır. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Tarama sistemi dokunuşunun nominal tetikleme noktası (mm), tarama ilerleme hızı (mm/min) ve ölçüm indeksi (yoksa -1). Tarama sistemi koruması da Feed değerini kullanır. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Tarama sistemi geri çekilmesinin artımlı uzaklaşma mesafesi (mm). EXPECT noktası, motorun konumunu günceller. |
| `Axes` | Tarama sistemi sonucunun `{Axis, Expected, Measures}` dizisi: eksen harfi, beklenen koordinat (mm) ve ölçüm indeksleri. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Kesme aralığı (kerf, mm); `control`/`computer`; isteğe bağlı yükseklikler (mm) ve bekleme süresi (saniye); `auto`/`stated`; ters yön. ENDSECTION noktasında temizlenir. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Torç konturu kimliği, `outer`/`inner`/`open`, isteğe bağlı ana kontur (bu konturu içeren kontur) ve ilerleme hızı katsayısı. |
| `EdmCondition`, `WireSide` | Tel koşulu kimliği ve `die`/`punch` açıklaması. Tel hareketleri, tel merkezinin yolunu tanımlar. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Daldırma erozyon koşulu, alma mesafesi (mm), yörünge türü ve yarıçapı. Mevcut daldırma erozyon post işlemcisi yörünge hareketini reddeder. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Koni açısı (derece), üst kılavuz kaydırmaları (mm) veya 4 eksenli eşleme açıklaması. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Açı sözcüklü koni: `angle`, `mitre`/`cone`, programlanan düzlem Z değeri, işaretli açı. Uygulanabildiği yerlerde bunlar U/V değerlerinin yerini alır. |

## Genel değişkenler ve ön yükleme yardımcıları

`currentPosition`, geçerli hareket kaydından önceki `{X,Y,Z}` konumudur. `program`, `{number, numbered, comment}` içerir; `programNumber` aynı numaradır. Varsayılan numara 1, varsayılan yorum ise boştur. `programTools`, başlıklar için bir `{number, name, diameter, kind}` dizisidir. `postOptions`, ana uygulamanın seçimlerini ve çözümlenmiş bildirilen seçenekleri içerir. Programın birimi için `postOptions.Units` kullanın (varsayılan olarak `mm`). İnç çıktısı için uzunlukları ve ilerleme hızlarını 25.4 ile bölün ve birim modunu hareketten önce yazın. `machine.units`, tezgah dosyasının kendi birimlerini tanımlar.

`machine`; ad/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` ve `safeRetractZ` bilgilerini sağlar. Uygulanabildiğinde tezgah türü ve EDM bilgileri de dahil edilir. Bilinmeyen geri çekme yüksekliği null olur. Tezgahın Z0 konumunun güvenli olduğunu asla varsaymayın. RTCP çıktısı, tezgahın geometrik desteğini gerektirir.

| Yardımcı | Davranış |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Bekleyen bir satıra ekler. writeWord; null, undefined ve boş dizeleri yok sayar. |
| `writeln(s)` | Bekleyen ve boş olmayan satıra ekler ve satırı çıktıya boşaltır. |
| `writeBlock(...parts)` | Bekleyen satırı çıktıya boşaltır, boş olmayan bölümleri boşluklarla birleştirir ve bir tümce çıkarır. |
| `writeAddress(letter, value, dp)` | Bir harf ve biçimlendirilmiş sayı ekler; null/undefined değerleri yok sayar. Boşluk eklemez. |
| `writeComment(s)` | Parantez içinde çıktı verir; içteki parantezleri ve denetim karakterlerini boşluklarla değiştirir. |
| `writeBlankLine()`; `linesWritten()` | Boş bir satır çıkarır; çıktıyı boşaltır ve çıktı satırı sayısını döndürür. |
| `getProperty(k)`; `setProperty(k,v)` | Geçerli özellikler nesnesini okur veya değiştirir. |
| `message(s)` | Bir uyarı ekler. NC metni çıkarmaz ve uygulamanın yazma işlemini engeller. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Sondaki sıfırları kaldırılmış sabit ondalıklı sayı; varsayılan 3 ondalık basamaktır. Geçersiz sayılar `"0"` olur; önce doğrulayın. Bunlar birim dönüştürmez. |
| `formatFeed(v)` | Pozitif ve sonlu bir ilerleme hızını tam sayıya yuvarlar; geçersiz veya pozitif olmayan değerler `"0"` olur. |
| `setLanguageVersion(v)` | Kabul edilir ve yok sayılır. |
| `explain(...words)` | Açıklama yorumu veya Explain kapalıyken boş metin. Ayrıca tek bir diziyi de kabul eder. Post işlemci bunu kendisi eklemelidir. |
| `rotaryRate(letter)` | Tezgahın döner eksen ilerleme hızı sınırı; yoksa hızlı hareket sınırı kullanılır, derece/dak cinsinden; belirtilmemişse 0. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | İlerleme hızını doğrusal uzunluk (mm) ve `[degrees, degrees/min]` çiftlerine göre sınırlar. Mod `composite` veya `path` olur. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Post edilen geometri için `{feed,capped}` veya `{refuse:text}` döndürür. prev önceki açıları tutar; step ve origin çıktı yuvarlamasını tanımlar. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Yuvarlanmış ilerleme hızını mm/min cinsinden geri okur; ihtiyatlı biçimde yuvarlanmış, sınırlandırılmış bir F sözcüğü veya kullanılabilir en düşük değerin altında boş metin üretir. |

Çıktı arabelleği `OUT`, bekleyen `LINE` ve uyarı dizisi `MESSAGES` motora aittir. Bu arabellekleri doğrudan değiştirmek yerine yardımcıları kullanın. Varsayılan `onComment` metni aynen yazar. Varsayılan parça kancaları yorum yazar; varsayılan `onProbe` toleransı yorum olarak yazar. Bu varsayılanlar bir besleyici, istasyon aktarımı veya ölçüm protokolü uygulamaz.

Zamana veya rastgeleliğe bağlı olmayın. Eşit girdi eşit çıktı üretmelidir. Kancaların döngü yineleme, özyineleme, yığın ve çıktı bütçeleri sınırlıdır. Bir sınırın aşılması hatadır; kısmi bir program yayımlamaya izin vermez.

## Retler: neden ve düzeltme

Uygulama, bir post işlemciyi çalıştırmadan önce belgeyi denetler. Ayrıca her motor uyarısını reddeder. Ret durumunda mevcut çıktı dosyasını değiştirmeden bırakır. Bağımsız aracın uyarı davranışı farklıdır ve aşağıda açıklanmıştır. Mesajlar, bu tablodaki metinden önce operasyon, kurulum, tezgah veya post işlemci adını içerebilir. Etkilenen ayarı bulmak için bu adları okuyun.

| Mesaj metni veya ayırt edici sözcükler | Neden ve düzeltme |
|---|---|
| `no operations to post` / `every operation is suppressed` | Bir operasyon oluşturun veya programa bir operasyon dahil edin. |
| `fix the tool before posting` | Alet eksik veya uygun değil. Oluşturmadan önce geçerli bir alet seçin. |
| `no toolpath yet - generate it first` | Adı belirtilen operasyonun takım yolunu oluşturun. |
| `inputs moved since generation - regenerate before posting` | Bir girdi değişti. Operasyonun takım yolunu yeniden oluşturun ve operasyonu doğrulayın. |
| `post blocked -` ve ardından doğrulama sorunları | Adı belirtilen parçaya dalma (gouge), çarpışma, sınır, iş parçası bağlama, inceleme veya kurulum sorununu giderin. Bkz. [Bir ret mesajını okumak](@/guide/reference/refusals.md). |
| Tezgah türü / post işlemci uyuşmazlığı; `serves` | Gerçek tezgah türüne uygun bir post işlemci seçin. Özel bir post işlemci, uyguladığı tezgah türlerini belirtmelidir. |
| Program birimi / `programUnits` | Desteklenen bir program birimi veya o birim için test edilmiş bir post işlemci seçin. |
| `EndUnits` / `endUnits` | İstenen bitiş birimi değişikliğini kaldırın veya bunu uygulayan bir post işlemci kullanın. |
| `Explain G-code is on` | Explain özelliğini devre dışı bırakın veya desteklenen bir yorum biçimi uygulayın. Geçersiz bir commentMax değerini veya açıklama tablosunu düzeltin. |
| `does not declare coolantModes` | Flood seçeneğini kullanın veya istenen soğutma sıvısını okuyan bir post işlemci kullanın. Tezgahta eksik olan bir soğutma sıvısı kodu da düzeltilmelidir. |
| `does not declare afterModes` | Continue kullanın, uygun bir Between setups modu seçin veya gerekli durdurmayı/referansa dönüşü yazan bir post işlemci kullanın. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` veya `millSpindleReverse` | Post işlemci, istenen mil/diş davranışını ifade edemiyor. Bunu destekleyen, test edilmiş bir post işlemci seçin; yalnızca bir bayrak eklemekle yetinmeyin. |
| `floatingTapping is not declared` / hassas baralama kaydırması veya yeteneği | Bu döngüyü uygulayan bir post işlemci kullanın. Hassas baralama için oluşturulan yanal kaydırmayı doğrulayın. Fanuc post işlemcisi `G76` kodunu `Q` ile yalnızca tezgah dosyası `spindle.orientation: true` ve `spindle.fine_bore_shift` belirttiğinde (`+X`, `-X`, `+Y` veya `-Y`; kumandanın 5101 No. parametresinin ayarladığı gibi) ve operasyonun kaydırması o yön boyunca olduğunda yazar. |
| `does not declare tapChipBreak` | Fanuc post işlemcisini **Rigid tap M29 before G84** seçeneği açık olarak kullanın veya sade kılavuz çekme döngüsünü seçin. Yalnızca bayrağı eklemekle yetinmeyin: kılavuz geri çıkarken kumanda, mil ile ilerlemeyi senkron tutmalıdır. |
| `work offset … is not a work offset number` | Post işlemcinin sınırına bağlı olarak 1 ile 1000 arasında bir tam sayı ofset ayarlayın. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Kumandanın/post işlemcinin desteklediği bir ofset seçin veya bunu destekleyen bir post işlemci kullanın. |
| `axisInversion` / `probeAxisInversion` / ters çevrilmiş eksen reddi | Gerçek eksen yapılandırması için test edilmiş bir post işlemci kullanın. Desteklenmeyen bir tezgah ekseni tanımını düzeltin. |
| `WcsRotation Control` / `wcsRotation` | Bake into XY kullanın veya desteklenen bir kumanda ve post işlemci kullanın. Kumandada döndürme, ters çevrilmiş eksenlerle birlikte kullanılamaz. |
| `on a rotated work offset is not supported` | Adı belirtilen tarama, EDM, diş açma, döner takım, döner eksen veya XY dışı yay davranışı için döndürülmemiş bir kurulum kullanın. |
| `does not define onRadiusCompensation` | Bilgisayar düzeltmesi kullanın veya kumandanın düzeltme kancalarını ve güvenli giriş ve çıkış hareketlerini uygulayın. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` veya `onProbeResult` | Gerekli korumalı tarama protokolüne sahip bir post işlemci kullanın. Düz bir ilerleme hareketi güvenli bir ikame değildir. |
| `wireEdm` / `does not serve a sinker EDM` | Doğru EDM post işlemcisini seçin ve tezgahının koşul/kod verilerini sağlayın. |
| Torç/başlık/kontur uyarısı | Akışı düzeltin: tek bir başlık, eşleşen ON/OFF kimlikleri, torç yanarken hızlı hareket olmaması ve bölüm veya program sonunda yanan torç kalmaması gerekir. Her iki torç kancasını da uygulayın. |
| `post blocked - … warning(s)` | Akıştaki WARN kayıtları ve betiğin message çağrıları dahil her uyarıyı inceleyin. Nedeni giderin ve yeniden post edin. |
| `post engine:` / betik hatası / ayrıştırma hatası | Adı belirtilen kaynak satırını, girdi kaydını, seçeneği veya tezgah verisini düzeltin. |
| `post output line limit exceeded` / döngü yineleme veya özyineleme sınırı | Kontrolden çıkan genişlemeyi veya özyinelemeyi kaldırın. Kısmi bir çıktıyı kullanmayın. |

Post işlemciler kumandaya özgü sınırlar nedeniyle de reddedebilir: devir sayısı, güvenli geri çekme, güvenlik mesafesi, hazır döngü ilerleme hızı, kılavuz çekme desteği veya EDM koşulu. Tezgahı veya operasyonu düzeltmek için belirtilen bilgiyi kullanın. Kumandanın davranışı doğrulanmamış kaldığı sürece reddi koruyun.

## Bir post işlemciyi tek başına çalıştırma

Kaynak kod kopyasından yalnızca bağımsız aracı derleyin:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Kurulu sürümler `post` komutunu doğrudan çağırabilir (Windows'ta `post.exe`). Tezgah bilgilerini sağlamak için `--machine path/to/machine.mch` ekleyin. Bildirilen seçenekler için yinelenebilen `--option key=value` ekleyin; araç anahtarı, türü ve aralığı doğrular. `--units` yalnızca `mm` veya `inch` kabul eder. `--program <n>`, O sözcüğünün program numarasını (1 ile 99999 arası), `--comment <text>` ise O sözcüğünün satırındaki program yorumunu ayarlar. Örneğin `--option airTest=true`, bir Haas boş kesim test programı verir. Konuma bağlı üç yol her zaman sırasıyla betik, girdi akışı ve çıktı programıdır.

`example.nc` dosyasını, uyarı listesini ve `trace.txt` dosyasını okuyun. Bir izleme bloğu, girdi kaydını ve ürettiği satırları belirtir. Süzülen bir kayıtta `(no output)` yazar; başlık ve bitiş bloklarının kayıt indeksi yoktur. JavaScript tanı iletileri, 1 tabanlı kaynak konumlarıyla `user.cps` dosyasını belirtir.

**Bu araç belge doğrulama kapısını çalıştırmaz.** Motor uyarı bildirse bile çıktıyı yazar ve başarı döndürür. Tek bir istisna vardır: `onCommand` bir kaydı süzdüğünde araç program yazmaz ve başarısızlık döndürür. `--allow-swallowed` eksik programı yazar; yutulan bir hareket yine son yazılan noktada kalır ve yutulan bir döngü yine delikte başlar. Uyarılar stderr'e veya verilmişse `--log` ile belirtilen dosyaya gider (bu başarısızlık durumunda da) ve izleme dosyası da yazılır. Günlük yalnızca uyarı varsa yazılır; bu nedenle eski bir günlük güncel olmayabilir. Her çalıştırma için yeni yollar kullanın. Ayrıştırma, betik, seçenek ve dosya hataları başarısızlık döndürür. Araç programı, günlüğü ve izleme dosyasını hedefin yanındaki geçici bir dosyaya yazar, ardından bu dosyayı hedefin adıyla yeniden adlandırarak hedefin yerine koyar. Yazma başarısız olursa hata mesajı dosyayı belirtir ve o yolda zaten bulunan program olduğu gibi kalır: onun adı altında yarım yazılmış bir program bırakılmaz. Bu hata ayıklama çıktısını doğrulanmış bir program olarak tezgaha göndermeyin.

## Küçük ve eksiksiz bir örnek

Bu post işlemci, çalıştırılabilir G kodu değil, bir metin izi üretir. Desteklenmeyen bir kayıt görünür kalsın diye diğer hareket türlerini bilerek reddeder. Bunu `example.cps` olarak kaydedin:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Bunu `example.cnc` olarak kaydedin ve yukarıdaki komutu çalıştırın:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Çıktı tam olarak şu dört satırdır ve her biri bir satır sonu karakteriyle biter:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

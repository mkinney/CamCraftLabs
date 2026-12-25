+++
title = "Yapay zekâ aracılarıyla katkıda bulunma"
description = "CamCraft üzerinde Claude Code ile başlangıç, sorun kaydından birleştirmeye giden akış ve aracıları birkaç makinede çalıştırırken öğrendiklerimiz."
weight = 5
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

CamCraft değişikliklerinin çoğu, katkıda bulunanların kendi makinelerinde çalıştırdığı yapay zekâ kodlama aracıları (Claude Code, Codex ve diğerleri) tarafından yazılır. Bu sayfa işin pratik tarafını anlatır: nasıl başlanacağı, işin bir sorun kaydından `main` dalına nasıl aktığı ve karşılaştığımız tuzaklar. Kuralların kendisi [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md) dosyasındadır; bu sayfa ile `AGENTS.md` farklı olduğunda, `AGENTS.md` doğrudur.

Sorular ve koordinasyon [CamCraft Discord](https://discord.gg/bBWjkAgX5) sunucusunda yürütülür.

## İlk saatiniz

1. [CamCraft Discord](https://discord.gg/bBWjkAgX5) sunucusunda **merhaba deyin**: hangi CNC tezgâhına sahip olduğunuzu ve ne üzerinde çalışmak istediğinizi yazın.
2. **İhtiyacınız olanlar:**
   - bir GitHub hesabı ve oturum açılmış (`gh auth login`) [GitHub CLI](https://cli.github.com/) - aracılar bunu sorun kayıtlarını okumak ve PR açmak için kullanır;
   - [Rust](https://rustup.rs/) kararlı sürümü ve `git`; Linux'ta GUI derlemesi ayrıca `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` ve `libx11-dev` paketlerini gerektirir (Debian/Ubuntu adları);
   - bir yapay zekâ kodlama aracısı. Claude Code, ücretli bir Claude planı veya API kredisi gerektirir; başlamak için Pro plan yeterlidir, daha yoğun kullanım Max plan ister. Diğer aracılar (Codex ve benzerleri) de çalışır - aynı `AGENTS.md` dosyasını okurlar;
   - boş disk alanı: başlamak için yaklaşık 30 GB, her ek worktree için daha fazlası (aşağıya bakın).
3. **Fork'layın, klonlayın, derleyin:** GitHub'da `NeoTech/Camcraft` deposunu fork'layın, kendi fork'unuzu klonlayın, özgün depoyu `upstream` olarak ekleyin, ardından çalıştığını görün:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   İlk derleme biraz sürer; sonrakiler hızlıdır. `/fork-sync` becerisi, fork'unuzun `main` dalını ve süreç dosyalarını projeyle uyumlu tutar.
4. **İlk sorun kaydınızı bulun:** küçük efor etiketi taşıyan, açık ve henüz üstlenilmemiş hatalar - [P3/P7 hataları, efor düşük veya orta](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Sorun kaydını ve yorumlarını okuyun, ardından bir yorumla üstlenin.
5. **Aracınızdan bunu yapmasını isteyin:** Claude Code'da `/work-issue <number>`, aşağıdaki akışın tamamını çalıştırır. Hazır olarak işaretlemeden önce taslak PR'ını okuyun.

## Claude Code ile başlangıç

1. [Claude Code](https://claude.com/claude-code) ve bir Rust kararlı araç zinciri kurun, ardından depoyu fork'layıp klonlayın.
2. Klonun içinde Claude Code'u başlatın. `AGENTS.md` dosyasını otomatik olarak okur ve `.claude/skills/` içindeki proje becerileri eğik çizgi komutları olarak kullanılabilir:
   - `/work-issue` - bir sorun kaydını üstlenin, en güncel `main` dalından bir dal açın, sorunu bir sabitleme testiyle düzeltin, hızlı test kapısını çalıştırın, taslak PR açın.
   - `/gh-issues` - sorun kayıtlarını projenin beklediği şekilde okuyun, açın ve güncelleyin.
   - `/gate` - bir test kapısı kademesini çalıştırın.
3. İsteğe bağlı: CamCraft'in bir MCP sunucusu vardır (`camcraft-cli mcp`); böylece bir aracı, bir hatayı yeniden üretmek veya bir sonucu kontrol etmek için bir CAM belgesini arayüz olmadan yönetebilir ([Yapay zekâ ve otomasyon](@/guide/automate/ai.md)).

İyi bir ilk görev, `effort:low` veya `effort:medium` etiketli bir `P3` ya da `P7` sorun kaydıdır. Hatalar (`P1`-`P3`) her zaman en çok memnuniyetle karşılanır.

## Sorun kaydından `main` dalına

1. **Önce nelerin açık olduğuna bakın.** Başlamadan önce, açık PR'larda ve sorun kayıtlarında aynı değişikliği arayın: aynı hata için başka bir numara veya aynı dosyaları değiştiren bir PR (`gh pr list --state open --json number,title,files`). Biri bunu zaten üstlendiyse, ikinci bir kopya başlatmak yerine oraya yorum yazın - tek bir değişiklik için açılan iki PR'ın ikisi birden birleştirilemez.
2. **Seçin ve üstlenin.** Açık sorun kayıtları, önceliğe göre sıralanmış iş listesidir (önce `P1`; `P?` duraklatılmıştır, ona dokunmayın). Bir sorun kaydını `claimed: <who> · <plan>` yorumunu yazarak üstlenin - yorum, üstlenme demektir. Önce yorumları okuyun: başka birinin geçerli bir üstlenmesi varsa, sorun kaydı alınmış demektir.
3. **En güncel `main` dalından bir dal açın**; her dala tek bir sorun kaydı, ideal olarak her sorun kaydına bir git worktree.
4. **Bir sabitleme testiyle düzeltin** - düzeltmeden önce başarısız olan, sonrasında geçen bir test. Hızlı test kapısını çalıştırın: `cargo xtask gate quick --base main`.
5. **Taslak PR açın.** Açıklama metni gözden geçirenler tarafından kontrol edilir, bu yüzden hepsini ilk seferde ekleyin:
   - neyin değiştiği, ölçülen değerler (sayılar, öncesi ve sonrası), sabitleme testlerinin adları ve neyin *denenmediği*;
   - tek satırlık `Changelog:` (dokümanlar/testler için `none`);
   - `Fixes #N` (veya kısmi çalışma için `Refs #N`);
   - bir süreç dosyasına (`AGENTS.md`, `.claude/`, `xtask/`, test kapısı betikleri) dokunduysanız `Process change: yes`;
   - görünür her arayüz değişikliği için, fork'unuzun yalnızca görsel içeren bir dalında resim olarak **öncesi/sonrası ekran görüntüleri** (asla PR dalının kendisinde değil);
   - her yeni üst düzey test ikili dosyası için bir gerekçe (veya testi mevcut bir test takımına ekleyin).
6. Test kapısı yeşil olduğunda ve açıklama metni tamamlandığında **hazır olarak işaretleyin**.
7. **İnceleme.** Projenin gözden geçirenleri PR'ı kontrol eder: `main` ile birleştirilmiş halini derler, dokunduğu testleri çalıştırır ve proje kurallarına göre okur. Oluşturulan G-kodunu, çarpışmaları, simülasyonu veya geometriyi etkileyebilecek değişiklikler daha derin bir güvenlik incelemesinden geçer. Bulgular PR yorumu olarak geri gelir; bunları aynı dalda düz bir push ile düzeltin (asla force-push yapmayın).
8. **Birleştirme.** İnceleme temiz çıktığında, proje sorumluları PR'ı birleştirir. `main` ilerlediyse ve PR'ınızda çakışma varsa, istendiğinde `main` dalını kendi dalınıza birleştirin - her birleştirmenin peşinden koşmanız gerekmez.

**Bir seri, yapısının belirlenmesiyle başlar.** Bir özellik üst üste dizilmiş birkaç PR gerektiriyorsa, önce ilkini açın ve bunun bir seri başlattığını belirtin. Başkalarının üzerine inşa edeceği bir yapı (bir tür, bir dosya biçimi, bir API, bir proje dosyası alanı) belirliyorsa, sonraki bölümler eklenmeden önce tasarım incelemesinden geçer - bu, beş PR'ı yeniden işlemekten daha ucuzdur.

Eksik evraklar (ekran görüntüleri, `Process change:`, `Changelog:`), ikinci bir inceleme turunun en yaygın nedenidir. Açıklama metnine ayrılan on saniye, bir saatlik yeniden incelemeden tasarruf sağlar.

## İpuçları ve tuzaklar

- **Disk.** Her worktree'nin kendi `target/` dizini vardır: normal bir derleme için 10-25 GB, içinde sürüm modundaki ağır test hatları çalıştırıldıktan sonra ise 150-200 GB. PR'ı birleştirildiğinde worktree'yi kaldırın (`git worktree remove`) ve birkaç aracı çalıştırıyorsanız boş alanı takip edin.
- **Derleme önbelleği.** [sccache](https://github.com/mozilla/sccache), yeni bir worktree'yi ucuz hale getirir: sccache `PATH` üzerinde bulunuyorsa `cargo xtask gate` onu otomatik olarak kullanır. `CARGO_TARGET_DIR` değişkenini asla ayarlamayın (worktree'ler arasında önbelleği bozar ve eşzamanlı derlemeler arasında crate'leri karıştırır). Derlemeler takılıp kalırsa, bir sccache sunucusu kilitlenmiş olabilir: `sccache --stop-server` komutunu çalıştırın ve yeniden derleyin.
- **Her checkout için tek test kapısı.** Bir checkout'ta test kapısı çalışırken orada pull yapmayın veya dal değiştirmeyin; eşzamanlı her işe kendi worktree'sini verin.
- **Uzun süren komutlar.** Derlemeler ve test kapıları dakikalar sürer. Oturumu bloke etmek yerine bunları arka planda (veya bir alt aracıda) çalıştırın.
- **Size ait olmayan hatalar.** Ağır bir test başarısız olursa, önce onu yalın `main` üzerinde kontrol edin: `main` üzerinde de meydana gelen bir hata PR'ınızı engellemez.
- **Windows.** Depo, LF satır sonlarını sabitler (`.gitattributes`). GPU arayüz testleri, hibrit GPU'lu dizüstü bilgisayarlarda (iki grafik bağdaştırıcısı) kararsız olabilir.
- **macOS.** Varsayılan APFS birimi büyük/küçük harfe duyarsızdır: adları yalnızca harf büyüklüğüyle ayrılan dosyalar oluşturan testler orada farklı davranır.

## Birden fazla bilgisayar

Her makine kendi küçük iş havuzunu çalıştırırsa, aracılar birden çok makineye iyi ölçeklenir:

- **Makine başına bir kuyruk.** İşleri içeren bir metin dosyası (`work N`, `review N`, `fixup N`) ve eşzamanlı işlerin en yüksek sayısı; bir iş yuvası boşaldığında bir döngü sıradaki işi başlatır. Bir koordinatör oturumu, kuyrukları SSH üzerinden besler.
- **Her iş için bir worktree ve bir `target/`.** Paylaşılan derleme dizinleri birbirini bozar.
- **Yinelenen işten kaçının.** Bir inceleme veya düzeltmeyi kuyruğa almadan önce, başka hiçbir makinenin aynı PR ve commit için zaten bir tane çalıştırmadığını kontrol edin. Tek bir worktree'deki iki gözden geçiren birbirinin üzerine yazar.
- **İşi makineye göre seçin.** Büyük PR'ler (1,000+ (bin ve üzeri) test adımlı gate'ler) en hızlı makinelerde çalıştırılmalıdır; küçük incelemeler her makinede çalışır.
- **Abonelik kullanımını zamana yayın.** Her yapay zekâ planına haftalık bir bütçe verin ve yoğun bir günün bunu tüketmemesi için bütçeyi haftaya yayın; ucuz işleri (triyaj, issue taramaları, araştırma) daha ucuz modellere gönderin.

## Alt ajanları kullanma

- Ana oturum planlamayı sürdürürken gate'leri, incelemeleri ve araştırmaları **alt ajanlara** yaptırın; sonuçları kısa bir özet olarak geri gelir.
- **Kendi değişikliğinizi asla**, onu yazan ajanla incelemeyin - bağımsız bir inceleyici, yazarın bağlamının gizlediği şeyleri bulur.
- **Güvenlik düzeyindeki işler için daha güçlü modeli** (takım yolları, post işlemciler, simülasyon, geometri), evrak kontrolleri ve triyaj için ise daha ucuz modelleri kullanın.
- Alt ajan talimatlarını net tutun: issue veya PR numarası, neyin kontrol edileceği ve neye dokunulmayacağı.

## Kod yazmıyor musunuz? Ajan olmadan yardım etmenin yolları

### Bekleyen işler issue'lardadır

CamCraft üzerindeki her iş açık bir [GitHub issue'sudur](https://github.com/NeoTech/Camcraft/issues): hatalar, özellikler, araştırma, belgeler. Ayrı bir yol haritası yoktur. Yani kod yazmasanız bile yardımın ulaştığı yer issue listesidir:

- **Okuyun ve yorum yazın.** "Bunu ben de <machine> üzerinde, X sürümünde görüyorum" demek veya sorunu gösteren bir model, issue'nun düzeltilmesini kolaylaştırır ve onu üst sıralara taşır.
- **İyi issue açın.** Şablonları kullanın (bug, toolpath, UI/UX, feature). İyi bir hata raporunda şunlar bulunur: ne yaptığınız, ne olduğu, ne beklediğiniz, CamCraft sürümü, tezgahınız ve kontrol üniteniz, paylaşabiliyorsanız da proje dosyası (`.cc`) veya model. Her issue'da tek bir sorun olsun.
- **Düzeltmeleri kontrol edin.** Bir issue'da "fixed in PR #N" (PR #N içinde düzeltildi) yazıyorsa, düzeltmeyi kendi tezgahınızda deneyip sonucu yorum olarak yazmanız gerçek bir yardımdır.

### Tasarımlarla katkıda bulunun

Test parçaları değerlidir: gerçek şekiller gerçek hataları bulur. Parça tasarlıyorsanız (SolidCraft'ta veya herhangi bir CAD'de):

- **Kendi** modellerinizi veya lisansı buna izin veren modelleri, sorun gösterdikleri issue'da paylaşın (bir STEP dosyası veya modeli içeren `.cc` projesini ekleyin).
- En iyisi, "kolay olmalı ama CamCraft reddediyor veya kesimi yanlış yapıyor" denen bir parçadır. Ne olmasını beklediğinizi yazın.
- Lisansı paylaşımı yasaklayan satıcı CAD dosyalarını veya indirilmiş modelleri yüklemeyin; bunun yerine şekli tarif edin.

## Bir CNC tezgahım var - onu CamCraft'ta nasıl çalıştırırım?

1. **Neler olduğuna bakın.** CamCraft, tezgah dosyalarını [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) içinde, post işlemcileri (G kodu lehçeleri) ise [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) içinde sunar: Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak ve daha fazlası. Kontrol ünitenizin lehçesi oradaysa benzer bir tezgah dosyası seçin ve eksen hareket mesafelerinizi ayarlayın - bugün başlayabilirsiniz.
2. **CNC tezgahınız listede yoksa**, `Machine: <make model>` başlıklı bir issue açın (veya Discord'da sorun) ve şunları belirtin:
   - kontrol ünitesi ve sürümü (örneğin "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - X, Y ve Z eksen hareket mesafeleri ve inç mi mm mi;
   - devir sayısı aralığı, alet değiştirici veya elle değiştirme, soğutma sıvısı, tarama sistemi;
   - hangi iş parçası sıfır noktası kayıtlarını kullandığınız (G54...);
   - kontrol ünitesinin kabul ettiği bilinen, elle yazdığınız veya kontrol ünitesinin kılavuzundan aldığınız kısa bir program.
3. **İlk kesim bir boş kesimdir.** Metal veya ahşapta kesim yapmadan önce her yeni programı parçanın yukarısında (veya kontrol ünitesinin simülatöründe) çalıştırın ve kontrol ünitesinin ne yaptığını bildirin: alarmlar, durduğu satır, beklenmedik her şey.

## Temiz oda: neleri kullanabiliriz, neleri kullanamayız

CamCraft bir temiz oda (clean room) projesidir: yalnızca kamuya açık standartlardan, kontrol ünitesi ve tezgah kılavuzlarından, genel talaşlı imalat bilgisinden ve kendi testlerimizden yararlanılarak geliştirilir - asla başka bir CAM ürününün kodundan veya çıktısından değil. Bu, projenin serbestçe kullanılıp paylaşılabilmesini sağlar. Uygulamada:

- **Memnuniyetle kabul edilir:** kendi modelleriniz ve proje dosyalarınız; elle yazdığınız programlar; kontrol ünitesi ve tezgah kılavuzları; kamuya açık G kodu başvuru kaynakları (RS-274, ISO 6983); kendi tezgahınızdan ölçümler ve fotoğraflar.
- **Lütfen şunları göndermeyin:** başka bir CAM programının (örneğin Fusion 360 veya HSMWorks) ürettiği G kodu veya post işlemciler, bunların alet kütüphaneleri, iletişim kutularının ekran görüntüleri veya yardım metinlerinden kopyalanmış metinler. "Böyle görünmeli" diye bir örnek olarak gönderilse bile bunu okuyamayız. Bunun yerine istediğiniz davranışı kendi sözlerinizle anlatın.

## Ajanınız kod dışındaki konularda da yardımcı olur

Bir şeye takıldığınızda ona sade bir dille sorun:

- **Bir adımı açıklatın.** "Bu inceleme yorumu benden ne yapmamı istiyor?", "Bu hata ne anlama geliyor?", "Bu issue'yu bana adım adım anlat."
- **Ekran görüntüleri.** Bir ekran görüntüsünü önemli olan bölüme göre kırpabilir veya bir CamCraft panelini UI test düzeneği üzerinden ekransız (headless) olarak oluşturabilir - bir UI değişikliğinde gereken önce/sonra görselleri için kullanışlıdır.
- **Yazıya döktürün.** Gördüklerinizi, inceleyicilerin aradığı ayrıntıları içeren net bir hata raporuna, PR açıklamasına veya yoruma dönüştürtün.
- **Kılavuzu sizin için okutun.** Kontrol ünitenizin kılavuzunda işinize yarayan bölümü buldurun veya kısa bir G kodu programını satır satır kontrol ettirin.
- **Göndermeden önce kontrol ettirin.** "PR açıklamamda inceleyicilerin istediği her şey var mı?"

## Anlaşılmayan bir şey varsa

1. Önce ajanınıza sorun - proje kurallarını okumuştur.
2. [CamCraft Discord](https://discord.gg/bBWjkAgX5) sunucusunda sorun. Hiçbir soru sorulmayacak kadar küçük değildir.
3. Bu sayfa veya rehber anlaşılır değilse bu bir hatadır: Discord'da bildirin veya bir issue açın. Bir yardımcıyı kaybetmektense belgeleri düzeltmeyi tercih ederiz.

## Hepimiz gönüllüyüz

Buradaki herkes kendi zamanını ayırıyor ve her katkı işe yarıyor: bir yorum, tezgahınızda yapılan bir test, bir yazım hatası düzeltmesi, bir hatayı gösteren bir model, bir PR. Sabırlı olun - bir inceleme birkaç saat veya bir gün sürebilir. Nazik olun - iyi niyet varsayın, insanlara teşekkür edin ve geri bildirimi kişiyle değil, yapılan işle sınırlı tutun. Yeni yardımcılar her zaman hoş karşılanır.

## SSS

**Rust bilmiyorum. Yine de yardım edebilir miyim?** Evet. Rust kodunu ajan yazar; siz onu yönlendirir, ne yaptığını söylediğini okur ve sonucun issue'da istenen şeyi yapıp yapmadığını kontrol edersiniz. Pek çok yardım hiç kod gerektirmez: bir derlemeyi gerçek tezgahınızda ve kontrol ünitenizde test etmek, bir modeli ve hatalı çıkan G kodunu göndermek, bir post işlemciyi kontrol ünitenizin kılavuzuyla karşılaştırmak, bir sürümü deneyip kafanızı karıştıran şeyi söylemek veya rehberi iyileştirmek.

**AGENTS.md uzun. Okumak zorunda mıyım?** Hayır - ajanınız okur. Yukarıdaki "İlk saatiniz" bölümüyle başlayın. Bir inceleme bir şey istediğinde, yorumda neyin ve neden istendiği yazar.

**Bir şeyi bozacağımdan endişeliyim.** `main` dalını bozamazsınız: her değişiklik bir PR, bir inceleme ve testlerden geçer; bunlar olmadan hiçbir şey bir tezgaha ulaşmaz. Sonuç vermeyen bir taslak PR'nin maliyeti yoktur; kapatın ve başka bir issue deneyin.

**Ajanım yanlış yöne gitti.** Onu durdurun, neyi değiştirdiğine bakın (`git diff`) ve ya doğru yola geri yönlendirin ya da yeni bir dalda baştan başlayın. Issue'ları küçük tutun: bir hata, bir PR.

**Ne kadar paraya ve ne kadar zamana mal olur?** Küçük bir düzeltme genellikle bir ajan oturumu ve bir güne yayılmış olarak ilginizin bir iki saatini alır (inceleme, siz başka işler yaparken gerçekleşir). Başlangıçta `effort:low` veya `effort:medium` etiketli issue'ları seçin; bunlar yapay zekâ planınızdan en az harcayanlardır.

**Bilgisayarım küçük veya yavaş.** Tek bir worktree'de her seferinde tek bir issue üzerinde çalışın, sccache kurun ve PR'leri birleştirildikten sonra worktree'leri kaldırın. Test etmek ve hata bildirmek de kod kadar yardımcı olur.

**CNC tezgahım var ama geliştirme ortamım yok.** CNC tezgahı sahipleri en faydalı yardımcılar arasındadır: gerçek kontrol üniteleri, testlerin yakalayamadığını yakalar. Yukarıdaki "Bir CNC tezgahım var" bölümüne bakın ve Discord'da elinizde ne olduğunu söyleyin; kontrol etmeniz için küçük programlar göndeririz (her zaman önce boş kesim veya kuru çalıştırma yapın).

**Gözüm korktu. Nereden başlayacağım?** Discord'da merhaba deyin ve elinizde ne olduğunu, neyden hoşlandığınızı anlatın. Birisi size küçük bir iş gösterecektir. Buradaki her katkıcı küçük bir issue ile başladı.

## Nerede konuşulur

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) - sorular, test tezgahları, koordinasyon.
- [craftydevs.org](https://www.craftydevs.org/) - açık kaynaklı CAM ve CAD ikilisi CamCraft ve SolidCraft; her projenin sitesine, GitHub sayfasına ve durum panosuna bağlantılarla.

"Önce nelerin açık olduğuna bakın", "dakikalar içinde çalışır durumda" ve "bir serinin ilk PR'si" fikirlerini burada uyarladığımız SolidCraft katkıcı rehberine teşekkürler (Apache-2.0).

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

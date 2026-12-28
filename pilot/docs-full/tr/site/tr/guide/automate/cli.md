+++
title = "Komut satırı"
description = "Projeleri ve betikleri pencere olmadan işleyin veya çalışan bir pencereye MCP çağrıları gönderin."
weight = 1
aliases = ["guide/cli/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

`camcraft-cli` normalde arayüzsüz çalışır: pencereyle aynı komutlar ve aynı post denetim kapısı, ancak kullanıcı arayüzü yoktur. `--ui` ile ise mevcut bir pencereyi denetler. Onu [Kurulum](@/guide/getting-started/install.md) sayfasında gösterildiği gibi derleyin (hata ayıklama derlemesi `target/debug/camcraft-cli`, sürüm derlemesi `target/release/camcraft-cli` konumundadır). Aşağıdaki arayüzsüz çıktı örnekleri, bu depodaki 0.18.0 derlemesiyle deponun kök dizininden çalıştırılmıştır ve belirtilen yerlerde çıktı kısaltılmıştır. Günlük satırları (zaman damgaları) yalnızca iletilerine indirgenmiştir.

<a id="open-a-file-in-the-window"></a>

## Pencerede bir dosya açma

Komut satırından tek bir dosya açmak için `camcraft-ui` masaüstü yürütülebilir dosyasını kullanın. Bu, yeni bir pencere başlatır; aşağıda açıklanan, mevcut bir pencereye yapılan `--ui` bağlantısından ayrıdır.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Pencere `.stl`, `.obj`, `.step`, `.stp` dosyalarını, yerel `.sc` ve `.solidcraft` Solidcraft tasarımlarını ve projeleri (`.cc` veya eski bir `.camproj` dosyası) kabul eder. Model, normal içe aktarma komutundan geçer; proje, normal açma komutundan geçer. Bir seçeneğin değeri dosya yolu sayılmaz.

Birden fazla dosya, bilinmeyen bir uzantı veya dosya olmayan bir yol reddedilir ve bir iletide adı belirtilir (`open refused: ...`). Pencere yine de boş bir projeyle başlar. Bu, dosyaları zaten çalışan bir pencereye iletmez. macOS'ta yolu ikili dosyaya vermek işe yarar; `open -a` dosya olayları bu başlangıç argümanı yolunda desteklenmez.

`camcraft-ui --read-only job.cc` projeyi salt okunur açar. Bunu, ürünle birlikte gelen bir örnek, yayımlanmış bir iş veya paylaşılan bir klasördeki referans kopya için kullanın. Değişiklik yapabilirsiniz. Save, açılan dosyanın üzerine yazmaz: Save As penceresini açar. Kendi kopyanızı yazmak ve onu düzenlemeye devam etmek için farklı bir yol seçin. Salt okunur açtığınız dosyanın kendisini Save As penceresinde seçmeniz reddedilir. Farklı bir dosyaya kaydedene kadar başlık çubuğunda **(read-only)** yazar. Model dosyası her zamanki gibi içe aktarılır, çünkü içe aktarma yeni bir proje oluşturur. Bir ajan, `open_project` MCP aracı ve `read_only: true` ile aynı sonucu elde eder.

## Çalışan bir pencereyi denetleme

Önce CamCraft'ı başlatın. `--ui` hattı aynı [MCP araçlarını](@/guide/automate/mcp.md) o pencereye gönderir. Her çağrı, pencerenin kendi belgesi ve geri alma geçmişi üzerinde çalışır: değişiklikler orada görünür ve **Ctrl+Z** bunları geri alır. Hiçbir zaman ayrı bir arayüzsüz belgeye geçmez.

Şu komut biçimlerini kullanın (yakalanmış çıktı değildir):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows`, keşif dosyalarından işlem kimliklerini, sürümleri ve açık proje yollarını listeler. Çöken bir pencere, geride eskimiş bir dosya bırakabilir. Birden fazla pencere varsa birini `--window` ile ve onun işlem kimliği veya açık proje yolu ile seçin. `call` bir MCP aracı adı ve isteğe bağlı bir JSON nesnesi alır. Aracın yanıtını yazdırır. `mcp` bir ajanın stdio MCP oturumunu pencereye köprüler; başka bir belge başlatmaz. `script` ve `process`, `--ui` almaz.

- Çalışan pencere yok (veya yalnızca eskimiş ya da doğrulanmamış bağlantı dosyaları var): çıkış kodu 3, hiçbir şey çalıştırılmaz.
- Seçim yapılmadan birden fazla pencere veya geçersiz bağımsız değişkenler: çıkış kodu 2.
- Reddedilen bir araç çağrısı: çıkış kodu 1.
- Başka bir komutla meşgul olan pencere: çıkış kodu 4. Bağlantı aynı anda tek bir istemciye hizmet verir. Etkin bir komut (uzun süren bir `generate` gibi) veya açık bir `--ui mcp` oturumu bağlantıyı tutarken, ikinci bir `call` veya `mcp` bağlantısı el sıkışma için en fazla 5 saniye bekler, pencerenin işlem kimliği ve projesiyle (veya `an unsaved document` ile) birlikte `is busy with another call (nothing ran)` yazdırır ve 4 koduyla çıkar. Pencereyi yeniden başlatmak veya bağlantı dosyalarını silmek yerine etkin çağrının bitmesini bekleyip yeniden deneyin.
- Başarılı bir çağrı: çıkış kodu 0.

Keşif, geçerli kullanıcının yerel bağlantı klasörünü kullanır. Bu klasördeki dosyaları paylaşmayın: bağlantı belirtecini içerirler. `CAMCRAFT_UI_LINK_DIR` bu klasörün yerine geçer. `CAMCRAFT_UI_LINK=off` ile başlatılan bir pencerenin bağlantısı yoktur.

## Yardım ve sürüm

Komut listesi için `camcraft-cli help` kullanın veya bir komutu çalıştırmadan bayraklarını okumak için komuta `--help` ekleyin. `camcraft-cli --ui --help` canlı pencere hattını açıklar. Aşağıdaki daha eski arayüzsüz çıktı kaydı, güncel komut listesinin tamamını değil, 0.18.0 kullanım ekranını gösterir.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Bir proje için takım yolu oluşturma ve post işlemi

`process` bir projeyi (`.cc` veya daha eski bir `.camproj`) yükler, takım yollarını oluşturur, Post ile aynı denetimleri çalıştırır ve `-o` ile NC programını yazar. `-o` ile birlikte `--post-option <key=value>`, post betiğinin bir seçeneğini geçersiz kılar; daha fazla seçenek için bunu yineleyin.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

`-o` olmadan yalnızca oluşturur ve doğrular, hiçbir şey yazmaz (burada da çıkış kodu 0).

Post işlemciyi `--cps` ile seçin: yerleşik bir ad (büyük/küçük harfe duyarlıdır, aşağıdaki hatada listelendiği gibi) veya bir `.cps` dosyasının yolu.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Bir simülasyon işini dışa aktarma

Simülasyon işi, bir simülasyonun tek bir bağlama için ihtiyaç duyduğu şeylerdir: parça, ham parça, iş parçası bağlama elemanları, aletler ve her operasyonun planlanan takım yolu. Bu bir `camcraft.sim-bundle.v1` dizinidir.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` bağlamayı adıyla belirtir ve projede birden fazla bağlama varsa gereklidir. Dizin yeni veya boş olmalıdır. Takım yolları oluşturulmuş ve güncel olmalıdır: `sim-job` takım yolu oluşturmaz. Çıkış kodu: 0 yazıldı, 1 reddedildi, 2 kullanım hatası.

| Dosya | İçerik |
|---|---|
| `setup.json` | manifest, iş parçası sıfır noktasının orijini ve kutu veya silindir için analitik ham parça |
| `tools.json` | operasyonların aletleri: tür, kesici, sap ve takım tutucu ile matkabın tam uç açısı (`tip_angle_deg`) |
| `part.stl` | bağlamanın tuttuğu yöne döndürülmüş parça |
| `stock.stl` | eksenlere paralel bir kutu veya dik duran bir silindir olmadığında ham parça |
| `workholding/NN.stl` | bağlamanın bağlama aparatları ve tezgah tablası |
| `plan/NN.cl` | her operasyonun kesici merkezi yolu, program sırasıyla |

Planın Z yükseklikleri dahil tüm uzunluklar, bağlama koordinat sisteminde milimetre cinsindendir. Program koordinatı, bağlama koordinatından iş parçası sıfır noktasının orijini çıkarılarak elde edilir.

İş gerçek durumu ifade edemediğinde `sim-job` hiçbir şey yazmaz ve nedenini belirtir: eskimiş veya eksik bir takım yolu, ham parçanın veya parçanın olmaması, önceki bir bağlamanın bıraktığı ham parça, düz parmak freze, bilye frezesi, köşe radyüslü freze veya sivri uçlu matkap dışında bir alet (punta matkabı, düz tabanlı matkap, kılavuz ve diğer delik aletleri reddedilir), torna, sac, tel, eğik veya döner eksen operasyonu, post edilmiş bir dizi ya da döndürülmüş veya ters çevrilmiş bir iş parçası sıfır noktası. Bir iş, geometriyi ve yolları belirtir. Programda çarpışma olmadığının kanıtı değildir.

<a id="run-a-script"></a>

## Bir betik çalıştırma

`script` bir JavaScript işini (bir `.js` veya `.camscript` dosyası) `cam` fiilleri aracılığıyla çalıştırır (türleri `assets/scripts/cam.d.ts` içinde tanımlıdır; çalıştırılabilir bir örnek `assets/scripts/example-batch.js` dosyasıdır). Her durum değişikliği, penceredekiyle aynı geri alınabilir komutlardan geçer. `cam.log` günlüğe yazar ve betiğin son fiil yanıtı stdout'a JSON olarak yazdırılır.

Bir model ve bir alet kütüphanesi içe aktarın (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` her bağımsız değişkeni ayrı bir satıra yazdırır.) `importTools`; `"add"`, `"update"` veya `"replace"` modunu, isteğe bağlı `holders`, isteğe bağlı `format` (`"auto"`, `"camtools"`, `"pathpilot"` veya `"hurco"`) ve isteğe bağlı `units` (`"mm"` veya `"inch"`) alır. `exportTools` de isteğe bağlı `format` ve `units` alır (veya yol uzantısından PathPilot `.csv` ve Hurco `.TCM` biçimlerini algılar). Hurco `.TCM` dışa aktarımı, takım tutucusunda gauge uzunluğu belirtilmemiş bir aleti reddeder (böyle bir aleti `.camtools` biçiminde dışa aktarın). Bir kütüphaneyi değiştirmeden önce [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md) sayfasını okuyun. Bu sayfa desteklenen biçimleri, alet numaralarını ve içe aktarma retlerini açıklar. Mevcut kütüphaneyi saklamanız gerekiyorsa değiştirmeden önce bir kopyasını dışa aktarın.

Bir proje için takım yolu oluşturun ve post işlemi yapın (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

Yol verilmeden `cam.save()`, `cam.load` ile açılan dosyanın üzerine kaydeder. Diskteki o dosya, yüklemeden veya son kaydetmeden sonra değiştiyse kaydetmeyi reddeder ve dosyanın adını belirtir. Örneğin dosyaya ikinci bir CamCraft penceresi, bir `git pull` veya paylaşılan bir klasördeki bir iş arkadaşı yazmış olabilir. Farklı bir yola kaydedin veya `cam.save(null, { overwrite: true })` ile dosyayı değiştirin.

## Çıkış kodları

| Kod | Anlamı | Gözlendiği yer |
|---|---|---|
| 0 | başarılı: çalıştırma tamamlandı ve `process` için doğrulama geçti | yukarıdaki tüm çalıştırmalar |
| 1 | reddedildi veya başarısız oldu: reddedilen bir post işlemi, eksik bir dosya, bilinmeyen bir post işlemci adı, bir betik hatası | aşağıda |
| 2 | kullanım hatası: komut yok veya bilinmeyen komut, eksik bağımsız değişken, okunamayan betik dosyası ya da birden fazla pencere varken `--window` olmadan `--ui` | aşağıda |
| 3 | yalnızca `--ui`: çalışan hiçbir pencere yanıt vermedi (veya bağlantı dosyaları eskimiş ya da doğrulanmamış); hiçbir şey çalıştırılmadı | canlı pencere hattı |
| 4 | yalnızca `--ui`: pencere başka bir çağrıyla meşgul; hiçbir şey çalıştırılmadı | canlı pencere hattı |

Ret mesajları stderr'e yazdırılır ve reddedilen bir post işlemi hiçbir dosya yazmaz. Post işlemini program denetim kapısı veya bir uyarı reddettiğinde stdout'a ayrıca tek bir JSON satırı yazılır: `reason` (stderr'deki metin) ve `findings`. Her bulguda, `verify` aracının verdiği şekilde `op`, `move`, `kind`, `message` ve `blocks_post` bulunur; denetim kapısının bulduğu bir sorunda ayrıca `gate_kind` bulunur. Post betiğinden gelen bir metinde `kind` değeri `null` olur. Aşağıdakiler gibi yalnızca metinden oluşan bir ret, JSON yazdırmaz.

`-o` kullanıldığında `process` komutunun JSON yanıtında `post_findings` bulunur: yazılan postun, hiçbir şeyi engellemeyen uyarıları. Bir iş betiğinde `cam.post` bunları `findings` olarak döndürür; reddedilen bir `cam.post` çağrısının hatasında da `findings` bulunur.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

Yukarıdaki `script` bağımsız değişken satırı güncel metni gösterir.

Bir kabuk betiğinde metni değil kodu sınayın: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Ajan becerisini kurma

`camcraft-cli --skill <folder|claude|copilot> install`, bu komut satırını öğreten bir yapay zeka ajanı becerisi yazar: hatlar, çıkış kodları, örnekler ve yardım metninin tamamı. `folder`, `SKILL.md` dosyasını `--dir` ile belirtilen klasöre yazar; `claude`, `.claude/skills/camcraft-cli/SKILL.md` dosyasını geçerli klasöre veya `--user` ile ana klasöre yazar; `copilot` bir `.github/instructions/camcraft-cli.instructions.md` dosyası yazar. `--force`, orada zaten bulunan bir beceri dosyasının üzerine yazar.

Kurulum, adını verdiğiniz klasörde veya onun altındaki herhangi bir yerde bulunan bir sembolik bağlantıyı, sahipsiz bağlantılar ve Windows bağlantı noktaları (junction) dahil, `--force` ile bile reddeder. Tanı mesajı bağlantının yolunu verir. Adı verilen klasörün üstündeki bir sembolik bağlantıya izin verilir, örneğin macOS'ta `/tmp`. `--force` normal bir dosyanın yine üzerine yazar.

## Post edilmiş bir programı camcraft-sim ile denetleme

`camcraft-sim` bağımsız bir programdır. `camcraft-sim check`, post edilmiş bir G kodu dosyasını geri okur ve bir pencere olmadan onu ham parçaya, aletlere, tezgah dosyasına ve bağlama aparatlarına göre değerlendirir. Çıkış kodu; her denetim çalışıp geçtiğinde 0 (bunun için `--start` gerekir), hatalı girdide 1, bir denetim başarısız olduğunda 2 (her bulgu kendi NC satırını belirtir) ve bir denetim değerlendirilmediğinde 3 olur.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` ve her `--fixture`, programın ilk iş parçası sıfır noktasının koordinat sisteminde, mm cinsinden bir `x0,y0,z0,x1,y1,z1` kutusu alır. `--tools` her alet numarasını mm cinsinden çapıyla eşleştirir; isteğe bağlı sözcükler `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` ve `holder=<diameter>x<length>` kullanılabilir, örneğin `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Mil denetimi, mil dururken (başlangıçtan beri `M3` veya `M4` olmaması, bir `M5` veya bir alet değişimi) ham parçayı kesen her ilerleme, yay veya döngü hareketini başarısız sayar; `--dialect haas` ile, devri sıfırdan büyük olan bir `G84` kılavuz çekme döngüsü mili kendisi başlatır, bu nedenle döngünün hareketleri mili döndürür ve döngüden sonra mil yeniden durur (`S` sözcüğü olmayan veya `S0` içeren bir `G84` ve bir `G74` ise yine mil dururken yapılan kesim sayılır); `probe`, ham parçadan malzeme kaldırmayan dokunmalı bir tarama sistemini işaretler ve o aleti bu denetimden muaf tutar. Mil dururken, malzemeye yaklaşık iki ham parça hücresi kadar mesafe içinde, ham parça ızgarasının gösterebileceği bir kesim yapmadan ilerleyen bir hareket, değerlendirilmedi olarak belirtilir. `--wcs G54=x,y,z` bir iş parçası sıfır noktasının tezgah konumunu verir; G54 ile G59 arasındaki her sıfır noktası için bir tane kullanılır. Hiçbir `--wcs` tarafından verilmeyen bir sıfır noktasının tezgah konumuna ihtiyaç duyan denetim, değerlendirilmedi olarak belirtilir. Bu konum, mil burnu iş parçası sıfır noktasındayken mil burnunun tezgahta bulunduğu yerdir: denetim her aletin tüm boyunu (kesme ağzı, sap ve tutucu) ekler. `flute=` veya `holder=` değeri olmayan bir alet, tezgah modelinde değerlendirilmedi olarak belirtilir; ucu üst hareket sınırını geçmiyorsa Z ekseninin hareket sınırı açısından da değerlendirilmedi olarak belirtilir. URDF modeli olmayan bir tezgah dosyasında, G28, G30 veya G53 ile bir Z değeri belirtilen her satır değerlendirilmedi olarak belirtilir: dosya, Z kızağının hareket sınırını vermez. `--cell <mm>` ham parça ızgarasının hücresini ayarlar; bu olmadan hücre en küçük aletten belirlenir. `--passive-m 10,11` (veya `M10,M11`), sıkma tertibatı veya kapı gibi hiçbir ekseni hareket ettirmeyen tezgah M kodlarını belirtir: her biri korunur ve hiçbir şeyi hareket ettirmez. Okuyucunun zaten bildiği bir kod (M0 ile M9 arası, M30, M88, M89) ile M98 veya M99 reddedilir.

**Düz dalmalar.** `entry` denetimi, ham parçanın içine doğru aşağı yönde yapılan her düz ilerleme hareketini okur. Aletin merkezinde kesici ağız yoksa veya delik, aletin kesici ağız boyundan daha derinse denetim, NC satırını belirterek başarısız olur. Aleti `--tools` içinde `center-cut` veya `no-center-cut` ile ve ayrıca `flute=` ile tanımlayın, örneğin `T1=10:flute=20:no-center-cut`; bir `ball` aleti için sözcük gerekmez. Bunları belirtmeyen bir aletle yapılan dalma, değerlendirilmedi olarak belirtilir. Ham parça ızgarasının boşluktan ayırt edemediği ince bir taban, kenar veya cidardaki dalma da, alet bu dalmayı yapamayacaksa aynı şekilde belirtilir; daha küçük bir `--cell` daha ayrıntılı okur. İndekslenmiş bir A konumundaki dalma veya böyle bir konumda yapılan kesimden sonraki dalma da değerlendirilmez.

Aşağı yönde yapılan, düz olmayan bir ilerleme hareketi yalnızca tek bir durumda okunur: hareket yatayla 30 dereceden daha dik bir açı yapar ve aleti `no-center-cut` sözcüğünü belirtir veya iki sözcükten hiçbirini belirtmez. Bu, böyle bir alet için rampa değildir; düz dalma da değildir. Malzemeye girdiği veya malzemeye ham parça ızgarasının ayırt edemeyeceği kadar yakın olduğu yerde, NC satırı verilerek değerlendirilmedi olarak belirtilir. Birkaç derecelik bir rampa ve bir G2 veya G3 helisi okunmaz; denetimin PASS satırı bunu bildirir.

Denetim, Z boyunca yapılan bir ilerleme hareketinin başladığı konumu bilmelidir: X, Y ve Z. `--start` verilmediğinde ilk hareketten önce ve `--wcs` verilmemiş bir iş parçası sıfır noktasında G28, G30 veya G53 hareketinden sonra bu üçünden hiçbirini bilmez. Bir eksen, G90 modunda onu belirten bir G0 veya G1 satırından sonra yeniden bilinir; konum ise üç eksen de bilindiğinde bilinir. Bundan önce Z boyunca yapılan bir ilerleme hareketi, NC satırı verilerek değerlendirilmedi olarak belirtilir; `--wcs` ve `--start` verin veya dalmadan önce X, Y ve Z değerlerini hızlı hareketlerde belirtin. Malzemeye düz ilerleyen dokunmalı bir tarama sistemi (`probe`) de değerlendirilmedi olarak belirtilir ve `center-cut` veya `flute=` sözcüğünü gerektirmez.

### Bir simülasyon işine göre denetleme

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

`--job` kullanıldığında ham parça, aletler, bağlama aparatları ve iş parçası sıfır noktası tek bir bağlamanın simülasyon işinden gelir; bu nedenle `--stock`, `--tools` ve `--fixture` reddedilir. `--job`, `.cc` veya `.camproj` projesinin kendisini de alır; projede birden fazla bağlama varsa `--setup` ile birlikte kullanılır: `camcraft-sim` ile aynı klasördeki `camcraft-cli`, işi geçici bir klasöre yazar ve bu klasör silinir.

Denetim, işinkinden başka bir iş parçası sıfır noktası ya da `G10`, `G52` veya `G92` kullanan bir programı reddeder. İşin kesin olarak belirtmediği şeyleri değerlendirmez ve bunu bildirir: ağ olarak verilen bir ham parça, takım tutucusu eksiksiz tanımlanmamış bir alet ve bağlama aparatı olmayan ya da bağlama aparatı listesi eksik olan bir iş (bağlama aparatı modeli olmayan bir tezgah tablası böyle bir listedir). Ağı kapalı olmayan bir bağlama aparatı, sınır kutusu olarak değerlendirilir.

Matkabın kesimi, hazır döngüsünün her gagalamalı delik delme adımında uç konisiyle yapılır. Düz yukarı giden bir hızlı hareket, matkabı bu koniyle okur; bu nedenle delikten geri çıkış engelsizdir. Diğer her hızlı hareket, matkabı ucuna kadar tam çapıyla okur; bu nedenle matkap ucunun değmeyeceği malzemeyi bildirebilir, örneğin delinmiş bir deliğe hızlı hareketle geri inerken. Mil dururken delinmiş bir deliğe yalnızca dokunma durumu değerlendirilmez. `tools.json` içinde türü belirtilmemiş bir alet, düz parmak freze, bilye frezesi veya köşe radyüslü freze olarak değerlendirilir ve bir not bu aleti adıyla belirtir.

`entry` denetimi bir iş üzerinde de çalışır. İşteki bir matkap, merkezinde kesim yapar. İş, başka türden bir alet için bunu belirtmez; bu nedenle o aletin malzemeye düz dalması, değerlendirilmedi olarak belirtilir.

Denetimin geçmesi, programın işin planlanan takım yollarıyla eşleştiği veya parçaya zarar vermediği anlamına **gelmez**: bunların hiçbiri karşılaştırılmaz.

Bir CLFile için eski arayüzsüz ham parça simülasyonu artık `camcraft-sim cl` komutudur. `camcraft-sim cl --help` ve `camcraft-sim check --help` her birinin seçeneklerini yazdırır.

**Lehçeler.** `--dialect`; `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` veya `carvera` değerlerinden biridir ya da `--post` bunu bir post işlemciden alır. Şu okuyucu kuralları eklendi:

- `G84` üzerindeki `P`, FANUC diyalektinde (döngü P birimi olan milisaniye cinsinden), Tormach diyalektinde ve LinuxCNC diyalektinde (saniye cinsinden) kılavuz çekilen deliğin dibindeki bekleme süresidir. Bu bekleme süresi, diğer döngülerin bekleme süresi gibi delik serisi boyunca geçerli kalır ve kılavuz hareketi değişmez. Diğer tüm diyalektler `G84` üzerindeki `P` sözcüğünü yine satır belirterek reddeder. `linuxcnc` adı eskiden yalın `rs274` okuyucusuna eşleniyordu. Böylece LinuxCNC diyalekti `linuxcnc.cps` dosyasının yazdığı kılavuz döngüsünü okur, Tormach diyalekti de `tormach.cps` dosyasının kılavuz çıktısını geri okur.
- `G97`, `S` değerinin dev/dak olarak kaldığı LinuxCNC, Tormach ve FANUC diyalektlerinde okunur; diğerlerinde reddedilir ve kod adıyla belirtilir. `G92.1`, RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG ve Carvera diyalektlerinde okunur, FANUC ve Haas diyalektlerinde reddedilir. Okuyucu, `G92.1` kodunu diğer grup 0 sözcüklerine karşı denetler, iki mil modu sözcüğü içeren tümceyi de denetler. `G96`, `G92`, `G92.2` ve `G92.3` reddedilir ve kod adıyla belirtilir. Carvera'da sıfırlama tümcesindeki eksen sözcükleri hiçbir harekete neden olmaz ve açık bir hareket kodu içeren sıfırlama tümcesi reddedilir. Bu nedenle LinuxCNC postunun yazdığı başlangıç bölümü eksiksiz olarak geri okunur.

**İndekslenen bir A ekseni.** `--indexed-a +X` (veya ters yön için `-X`), CamCraft'ın 4. eksen operasyonlarında olduğu gibi, tezgahta iş parçası sıfır noktasının Y0 Z0 konumundan geçen, X etrafında bir A ekseni bulunduğunu bildirir. Bir tümcede tek başına bulunan A sözcüğü (G0, G1 veya hareket kodu olmadan) parçayı döndürür ve hiçbir alet noktasını hareket ettirmez; G91 ise indekse ekleme yapar. Yeni bir indeks yeni bir bölüm başlatır. `--stock`, ham parçayı A0 konumunda tanımlar. 0 dışındaki bir A indeksinde kesim yapan hareketler, parça koordinat sisteminde ham parçaya ve alet tutucu kuralına göre (bulgu, örneğin "part frame, A90" (parça koordinat sistemi) der), X, Y ve Z eksen hareket mesafesine göre de programdaki sözcük değerleriyle değerlendirilir. Bağlama aparatları ve tezgah modeli bu hareketlerde değerlendirilmez; iş parçası sıfır noktası Y veya Z yönünde ham parçanınkinden farklı olan indeksli bir bölüm ise ham parça denetiminde değerlendirilmedi olarak belirtilir. X, Y veya Z, bir yay sözcüğü, bir alet değişimi, bir düzlem, birim veya alet yarıçapı düzeltmesi sözcüğü ile birlikte A sözcüğü içeren bir tümce, 0 dışındaki bir indekste bir yay veya hazır döngü ya da herhangi bir B veya C sözcüğü satır belirtilerek reddedilir.

**Bir URDF tezgah modeli.** `--machine <file.mch>` tezgah dosyasını okur. Bu dosyada `kinematics.default.urdf` belirtildiğinde tezgah modeli URDF dosyasından oluşturulur; URDF dosyası `.mch` dosyasının klasöründen, ağ dosyaları da URDF dosyasının klasöründen okunur. Yükleyici kutu, silindir, küre ve STL veya OBJ ağ bağlantı elemanlarını (link) alır, metreyi mm'ye ve radyanı dereceye dönüştürür ve modeli eksen harfine göre konumlandırır. Eksik, okunamayan veya geçersiz bir URDF dosyası veya ağ, çıkış kodu 1 ile reddedilir ve hiçbir zaman üretilen modele geri dönülmez; `urdf` içermeyen bir `.mch` ise üretilen modeli korur. Tezgah parçalarının çarpışma denetimi URDF gövdeleri üzerinde çalışır ve her hareketi bir süpürme olarak değerlendirir; bulgu, ilk temas noktasını belirtir. Tezgah dosyasının `travel` değeri program sınırı olarak kalır. Bir URDF eklem dayamasını aşan hareket, mekanik sınır olarak satır belirtilerek hata verir ve hiçbir değer sınıra kırpılmaz. Tezgah dosyasıyla uyuşmayan bir URDF sınırı bir not verir.

## Ajan sunucusu

`camcraft-cli mcp`, bir yapay zeka ajanı için stdio üzerinde bir Model Context Protocol sunucusu başlatır; `--connect <host:port>`, `--mcp-port` ile başlatılmış çalışan bir pencereye köprü kurar. Yukarıdaki örnekler bunu kapsamaz.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# SolidCraft ve CamCraft'ı tek bir harici ajanla çalıştırma

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Claude Code gibi tek bir harici MCP istemcisi, tek bir sohbette her iki masaüstü uygulamasına da bağlanabilir. SolidCraft parçayı yapar. CamCraft kaydedilen geometriyi içe aktarır ve kesimlerini programlar. Bu, CamCraft'ın yerleşik AI Chat özelliğinin bir SolidCraft istemcisi gibi davranması değildir.

Bu kılavuz yerel dosyalar ve iki görünür masaüstü penceresi kullanır. Yazılım doğrulamasında sona erer. Bir makineyi çalıştırmaz ve makine güvenliğini sağlandığını göstermez. Komut örnekleri kaynak kodla ve yardım metniyle karşılaştırılarak kontrol edildi, eksiksiz bir iki uygulamalı oturum olarak denenmedi. Kurulu sürümlerinizin araç şemalarını kullanın.

## Her iki pencereyi bağlama

Önce her iki masaüstü uygulamasını ve bunlara karşılık gelen CLI araçlarını kurun. CLI araçlarını `PATH` üzerine ekleyin veya aşağıda tam çalıştırılabilir dosya yollarını kullanın. Bu örnek için özel bir yerel klasör oluşturun. Klasör, SolidCraft başlamadan önce mevcut olmalıdır. Aşağıda geçtiği her yerde `/home/USER/cad-cam-demo` yerine klasörün mutlak yolunu yazın. Bir ajana tüm ana klasörünüze erişim vermeyin.

Uygulamaları ayrı terminallerde başlatın:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Bunlar HTTP URL'leri değil, iki farklı geri döngü (loopback) portudur. Bunları yerel tutun; başka bir bilgisayara yönlendirmeyin ve herkese açık hale getirmeyin. SolidCraft, denetim belirtecini uygulamasının o port için yazdığı dosyadan okur. Belirteci bir sohbete veya istemci yapılandırmasına kopyalamayın. Korumalı alanda (sandbox) çalışan paketler ve belirteç dosyasının bulunması için herkese açık [MCP belgelerine](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) bakın.

Claude Code için bu girdileri projenin `.mcp.json` dosyasıyla birleştirin. Mevcut girdileri koruyun. Gerekirse çalıştırılabilir dosya adlarını tam yollarla değiştirin. Windows'ta JSON yollarındaki ters eğik çizgileri `\\` biçiminde kaçışlayın.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

İstemciyi yeniden başlatın ve iki sunucu girdisini onaylayın. İstemciye bakan her sunucu stdio üzerinden MCP konuşur. Her CLI kendi uygulama penceresine köprü kurar. Başka bir MCP istemcisinde, onun stdio sunucusu yapılandırma biçimini aynı komutlar ve argüman dizileriyle kullanın; `.mcp.json` Claude Code'a özgüdür. Bu portları Streamable HTTP uç noktaları olarak kaydetmeyin.

Her iki bağlantıyı doğrulamak için istemcinin araç listesini kullanın. SolidCraft'tan `version {}` ve `inspect_design {}` isteyin. CamCraft'tan `get_job {}` isteyin. Değişiklik yapmadan önce yanıtların amaçlanan pencereleri tanımladığını doğrulayın. İstemci araç adlarının önüne bir sunucu adı ekleyebilir. Bu kılavuzda **SolidCraft** ve **CamCraft** sunucuyu belirtir; koddaki adlar, istemciye özgü ön ekler eklenmeden önce her sunucunun yayımladığı araçlardır.

`--connect` olmadan CamCraft ayrı bir arayüzsüz (headless) belge oluşturur. Penceresi bu düzenlemeleri göstermez. Arayüzsüz sunucusu model bağlantılarını kaydeder, ancak pencerenin dosya izleyicisini çalıştırmaz.

## Örnek: boydan boya tek delikli bir plaka

Mevcut bir işi değil, boş örnek belgeler kullanın. Başlamadan önce mevcut çalışmalarınızı kaydedin. Ajana şunu söyleyin:

> SolidCraft'ı kullanarak X20 Y15 konumunda boydan boya tek bir 6 mm deliği olan, milimetre biriminde 40 x 30 x 10 ölçülerinde tek bir plaka yapın. Yerel olarak kaydedin. CamCraft'a içe aktarın ve önceden ölçüsüne getirilmiş bir ham parça üzerinde tek bir delme operasyonu hazırlayın. Üretin ve doğrulayın, ancak post işlemi yapmayın. Makine veya post değişikliklerinden önce sorun. Her hatada veya beklenmeyen ölçüde durun. Açık iznim olmadan ekran görüntülerini veya CAD verilerini bir bulut sağlayıcısına göndermeyin.

### 1. Parçayı SolidCraft'ta yapıp kaydetme

SolidCraft belge birimlerinin milimetre olduğunu kontrol edin. Kurulu komut sözleşmelerini kontrol etmek için `describe_command` aracını `{"id":"solid.box"}` ve `{"id":"solid.hole"}` ile kullanın. Herkese açık [modelleme başvuru belgesi](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) bu komut biçimlerini belgeler. Her satırı sırayla **SolidCraft**'a gönderin:

| Araç | Argümanlar |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kutu, merkezinden değil alt köşesinden başlar. `depth` verilmeyen bir delik boydan boya geçer. Tek bir nihai gövde olduğunu, sınırların [0,0,0] ile [40,30,10] arasında olduğunu ve deliğin üst yüzden geçtiğini kontrol edin. Kaydetmeden önce özellik hatalarını inceleyin. `.sc` kaydederken yerel model önbelleğini etkin tutun. Bir aracın başarı mesajını şeklin kanıtı saymayın.

CamCraft `.sc` ve `.solidcraft` kapsayıcılarını okur, ancak yalnızca önbelleğe alınmış nihai geometrilerini okur. SolidCraft'ın parametrelerini, eskizlerini veya özellik geçmişini yeniden çalıştırmaz. Mevcut okuyucu şunları gerektirir:

- tek bir nihai B-rep gövdesi; birden çok gövde, bir ağ gövdesi veya bir montaj örneği değil;
- tasarımın kökündeki bir gövde; bir montaj parçasının içindeki gövde değil. CamCraft, bağlantılı bir tasarımın, yerleştirilmiş bir kopyanın veya taşınmış bir montaj parçasının gövdesini reddeder ve mesajda adını belirtir. Montaj parçasının yerleşimini henüz uygulamaz (#6707).
- `mm`, `cm`, `m`, `in` veya `ft` belge birimleri (model her birinde gerçek boyutundadır);
- belge ve veri yükü (payload) SHA-256 özetleri eşleşen geçerli bir önbellek;
- desteklenen bir kapsayıcı/önbellek düzeni ve `SCBREP05` gövde kodlaması.

Mevcut önbellek düzenleri, üreticisi `solidcraft-truck-adapter/4` olan `solidcraft-model-cache/8` ve `solidcraft-model-cache/10` düzenleridir. Daha yeni bir SolidCraft kaydı, uzantısı `.sc` olsa bile uyumsuz olabilir. Ret mesajını okuyun; reddi atlatmaya çalışmayın ve uzantıyı değiştirmeyin.

Yerel (native) içe aktarma reddedilirse **SolidCraft** `export` aracını `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}` ile kullanın. Ardından aşağıdaki CamCraft içe aktarması ve bağlantısı için bu STEP yolunu kullanın. Tasarımda başka gövdeler varsa yalnızca amaçlanan parçayı dışa aktarın; SolidCraft'ın `bodies` dışa aktarma filtresini gerçek gövde adlarıyla kullanın. STEP bir geometri aktarımıdır; parametrik geçmişi veya uygulamalar arası geçmişi aktarmaz. Bileşenleri olan bir tasarımın (bağlantılı bir tasarım, yerleştirilmiş bir kopya veya taşınmış bir bileşen) STEP kopyası bir montaj STEP dosyasıdır. Montaj bir parçayı taşıyor, döndürüyor veya yineliyorsa CamCraft dosyayı reddeder ve mesajda adını belirtir, çünkü montaj yerleşimlerini henüz uygulamaz (#6707).

### 2. Bağlantıyı CamCraft'ta içe aktarma ve inceleme

Bu çağrıları **CamCraft**'a gönderin. İstendiğinde pencerede yalnızca tam olarak bu dosyanın okunmasına izin verin:

| Araç | Argümanlar |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Bir dosyadan içe aktarma, modeli zaten bağlar. `get_job` içinde `models[].source` alanını inceleyin: `path` ve `sha256` değerlerini kaydeder. Ölçüleri ve yönlendirmeyi pencerede doğrulayın. Bir modelin zaten kullandığı bir ad o modeli günceller; bu nedenle `Plate` adını ilgisiz bir parça için yeniden kullanmayın.

Mevcut bir modeli açıkça bağlamak için **CamCraft** `set_model_link` aracını `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}` ile kullanın. Bu, dosyanın güncel özetini kaydeder; dosyayı içe **aktarmaz**. Bağlantı ayarlamadan önce farklı geometriyi eşitlemek için `import_model` kullanın. İzlemeyi durdurmak için aynı araçla `{"model":"Plate","path":null}` kullanın. `set_model_link`, `tools.rs::all()` tarafından oluşturulan kayıt defterinde bulunur. `LinkWatch` pencerenin dahili bir hizmetidir, çağrılacak bir MCP aracı değildir.

### 3. CamCraft'ta delme operasyonunu oluşturma

Bu örnek, plakanın dış sınır kutusuna göre önceden ölçüsüne getirilmiş bir ham parçayla başlar. Ham parçaya satıh frezeleme yapmaz veya dışını frezelemez. Önce örnek makine seçimini inceleyin ve elle onaylayın. Bu bir yazılım şablonudur, fiziksel makinenizin doğrulanmış bir tanımı değildir.

| Araç | Argümanlar |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

`DR-0600` öğesinin kurulu katalogda 6 mm bir matkap olduğunu doğrulayın. Üretimden önce erişimini, takım tutucusunu, ilerleme değerlerini, devir sayısını, delik koordinatlarını, derinlikleri, alttan çıkma mesafesini, ham parçayı ve WCS'yi kontrol edin. Buradaki WCS plakanın üst köşesidir. `detect_holes` mevcut bir delme, delik büyütme veya vida operasyonunu doldurur; argümanı model değil, operasyonun `name` değeridir. Tam olarak amaçlanan deliği bulduğunu kontrol edin. Boş veya beklenmeyen bir delik listesiyle devam etmeyin.

Bunun yerine cepleri olan bir parça için **CamCraft** `detect_pockets` aracı `{"model":"Plate"}` ile, operasyon oluşturmadan tanınan cepleri ve yivleri listeler. İnceledikten sonra aracı, döndürülen özellik `index` değerini `create` olarak, belgedeki uyumlu bir `tool` değerini ve bir operasyon `name` değerini vererek çağırın. Örneğin `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` yalnızca o alet eklendikten ve 0 numaralı özellik doğrulandıktan sonra geçerlidir. Boydan boya delikli plaka bir cep operasyonu gerektirmez. Tanıma geometriyi kullanır; her CAD özelliğinin bir CAM operasyonuna karşılık geldiğine dair bir söz vermez.

### 4. CamCraft'ta üretme, doğrulama ve kaydetme

| Araç | Argümanlar |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Her üretim notunu ve doğrulama bulgusunu okuyun. `verify` şunları bildirir: `ok`, `held_by`, operasyon bulguları ve program düzeyinde bir `gate`. Başarılı bir MCP alışverişi, doğrulamanın geçildiği anlamına gelmez. Bir ret, güncelliğini yitirmiş takım yolu, engelleyici uyarı veya geçilemeyen denetim kapısı olduğunda durun. Nedeni düzeltip yeniden doğrulayın; doğrulamadan geçmek için bir güvenlik kontrolünü kaldırmayın. İstendiğinde proje yazma işlemini onaylayın. Kaydedilen `.cc` projesini CAD dosyasından ayrı tutun.

## Programı sessizce değiştirmeden CAD dosyasını değiştirme

SolidCraft'ta bilerek yaptığınız bir geometri değişikliğini aynı `.sc` yoluna kaydedin. STEP yedek yönteminde STEP'i aynı bağlantılı STEP yoluna yeniden dışa aktarın; yalnızca `.sc` kaydetmek o STEP dosyasını değiştirmez.

CamCraft projesi masaüstü penceresinde açıkken `LinkWatch`, bağlantılı dosyaları yaklaşık saniyede bir denetler. Boyut veya değiştirilme zamanı değiştikten sonra özet değerini (digest) denetler. Yeni bir SHA-256, `UpdateModel` aracılığıyla aynı model adı altında yeniden içe aktarmayı sıraya alır. Etkilenen operasyonlar **Stale** durumuna geçer; o modelden oluşturulan ham parça da güncellenir. Hiçbir şey kendiliğinden yeniden üretilmez veya post edilmez. Eksik ya da okunamayan bir kaynak dosya, eski modeli yerinde bırakır ve sorunu bildirir. Devam etmeden önce içe aktarmanın bitmesini bekleyin ve model ile operasyon durumunu `get_job` ile inceleyin.

Bir delik düzenlemesinden sonra unsur seçimlerini yeniden kontrol edin ve `detect_holes` komutunu tekrar çalıştırın. Bir cep düzenlemesinde `detect_pockets` sonucunu yeniden inceleyin ve operasyonunun geometrisini ve derinliklerini gözden geçirin. Ardından açıkça yeniden üretin ve doğrulayın. Başsız (headless) CamCraft'ta otomatik izleyici yoktur: `import_model` çağrısını aynı model adıyla kendiniz tekrarlayın. Mutlak yollar belirsizliği önler; pencereye göreli bağlantılar, kaydedilen projenin klasörüne göre çözümlenir.

## Yüz seçimleri SolidCraft adlarını izler

Bir SolidCraft `.sc` tasarımı (model önbellek biçimi 10), her yüzün SolidCraft adını modelin fasetlerinin yanında saklar. Adları fasetlerle uyuşmayan bir biçim 10 dosyası, bir notla birlikte eskisi gibi içe aktarılır.

Model yeniden içe aktarıldığında, bir operasyonun yüz veya yama seçimi, yüzünü SolidCraft adına göre izler. Bir seçim yalnızca adlar kuşkuya yer bırakmadığında izler: aynı türden tam olarak bir yeni yüz aynı adları taşır. Bu izleme, güncellemenin geri alma adımının bir parçasıdır.

Seçimi, yüzünü izleyerek yeni modele taşınmış olan bir operasyona bir inceleme satırı eklenir. İnceleme satırı, siz operasyonu incelendi olarak işaretleyene kadar post işlemini engeller. Yüzünü izleyemeyen her seçim, yeniden içe aktarma iletisinde ve `import_model` sonucunun `picks` anahtarında adıyla belirtilir. Bu yüzleri yeniden seçin. Proje dosyası, modelin kaynak yüz kaydını isteğe bağlı `source_faces` anahtarı altında kaydeder.

## Geri alma, onay ve gizlilik sınırlamaları

- **İki ayrı geri alma yığını:** CamCraft `undo {}` yalnızca CamCraft geçmişini değiştirir. SolidCraft `undo {}` yalnızca SolidCraft geçmişini değiştirir. Bir konuşma, dağıtık bir işlem (transaction) değildir. CamCraft AI Chat içindeki **Undo Turn**, harici bir istemcinin SolidCraft değişikliklerini geri almaz. Geri almadan önce her iki uygulamayı da inceleyin; bir kişi, aracının çağrıları arasında düzenleme yapmış olabilir.
- **Dosyalar ayrıdır:** bir içe aktarmayı geri almak, SolidCraft kaydetme işlemini geri almaz. Pencere izleyicisi, bir geri almadan sonra aynı dosya özetini hemen yeniden uygulamaz; dosyadaki başka bir değişiklik yeni bir içe aktarmayı tetikleyebilir. Amaçlanan ortak durum geri yüklenen CAD geometrisi ise onu açıkça kaydedin.
- **Elle onay:** harici istemcinin onay denetimlerini açık tutun. `post`, `load_machine` ve `edit_machine` için, bağımsız değişkenlerin tamamı aynen görünür durumdayken açık onay şartı koyun. CamCraft'ın canlı pencere onay kapısı bu çağrıları hiçbir zaman otomatik onaylamaz. Dosya ve sınır değişiklikleri de onay isteyebilir. Onaya tabi bir çağrı canlı pencerede çalıştığında, CamCraft penceresinde bir `"Approve <tool>?"` iletişim kutusu açar ve siz orada onaylayana kadar çağrıyı reddeder; bundan sonra istemci aynı çağrıyı aynı bağımsız değişkenlerle yeniden göndermelidir (başka bir CamCraft iletişim kutusu açıksa önce onu kapatıp yeniden deneyin). Başsız (headless) sunucu bu pencere onay arayüzünü sağlamaz; sağladığını varsaymayın. Bu uygulamalı anlatımda hiçbir `post` çağrısı yapılmaz. Daha sonraki herhangi bir post işleminden önce bir kişi tezgahı, kumandayı, postprosesörü, iş parçası bağlamayı, aletleri, ofsetleri ve çıktı yolunu onaylamalıdır. Yazılım doğrulaması bir tezgahı onaylayamaz.
- **Bulut gizliliği:** yerel bir MCP bağlantısı, harici aracıyı yerel yapmaz. Araç bağımsız değişkenleri ve yanıtları, CAD parametrelerini, adları, ölçüleri, dosya yollarını ve ekran görüntülerini aracının model sağlayıcısına gönderebilir. Bir bulut modeli kullanmadan önce bu veriler için açık izin alın. Aksi durumda gerçekten yerel/çevrimdışı bir aracı ve model kullanın. O istemcinin kendi ağ, günlük kaydı ve saklama ayarlarını kontrol edin. CAD aktarım dosyalarını yerel diskte tutun; ham baytlarını konuşmaya yapıştırmayın.
- **Devralınan bir gizlilik kapısı yoktur:** CamCraft'ın uygulama içi `ai_offline_only` ayarı, seçim/ekran görüntüsü anahtarları ve sağlayıcı yanıt sınırları harici bir istemciyi denetlemez. İstemcinin görüntü bloklarını çıkardığını veya önerilen sunucu bazlı bir bulut ilkesini uyguladığını varsaymayın. Onaylanmadıkça harici istemcide görüntü döndüren araçları devre dışı bırakın. Salt okuma çağrılarını da gözden geçirin: hiçbir dosya değişmese bile bir tasarımı okumak onu açığa çıkarabilir.

## Kaynaklar ve ek okuma

CamCraft sözleşmeleri şu sürümde kontrol edildi: `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Araç kayıt defteri ve şemalar](../../crates/app/src/mcp/tools.rs), buna ait [model bağlantısı aracı](../../crates/app/src/mcp/model_link_tools.rs) ve [üretilen araç başvurusu](../agents/mcp-tools.md).
- [CLI köprüsü](../../crates/app/src/mcp/bridge.rs), [başlatma seçenekleri](start-options.md) ve [canlı onay kapısı](../../crates/app/src/mcp/live.rs).
- [Yerel SolidCraft okuyucusu](../../crates/kernel/src/solidcraft/mod.rs), [önbellek kısıtlamaları](../../crates/kernel/src/solidcraft/cache.rs) ve [pencere bağlantı izleyicisi](../../crates/ui/src/model_link_watch.rs).

SolidCraft'ın herkese açık MCP belgelerine ve modelleme başvurusuna yukarıda `69ac4646de58dc64befd804157e95120a1622803` sürümünde bağlantı verilmiştir. Kurulu sürümdeki değişiklikler için bunları okuyun. Bunlar arayüz başvurularıdır; bu uygulamalı anlatımın her iki uygulamada çalıştırıldığının kanıtı değildir.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28tr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28tr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=tr&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

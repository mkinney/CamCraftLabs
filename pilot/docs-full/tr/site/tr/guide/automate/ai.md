+++
title = "CamCraft ile yapay zekâ kullanma"
description = "AI Chat'i veya harici bir MCP ajanını kurun, bir CAM işi oluşturun, düzenlemeleri geri alın ve post işlemini onaylayın."
weight = 3
aliases = ["guide/ai/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

Uygulama içindeki bir model için **AI Chat** kullanın veya açık pencereye harici bir MCP ajanı bağlayın. Her ikisi de belge komutlarını ve güvenlik kontrollerini kullanır. Yapay zekânın verdiği yanıt bir öneridir. Bir programı kabul etmeden önce araç kartlarını, geometriyi ve alet yollarını inceleyin.

## Uygulama içi paneli ayarlama

Yerel masaüstü uygulamasını kullanın. **View > Panels > AI Chat** yolunu açın. **Provider** seçimini yapın, **Choose model** listesinden bir model seçin veya adını **Model** alanına yazın ve **Prompt** alanına isteminizi yazın. Bir turu başlatmak için **Send** düğmesini seçin. **Cancel** sonraki işlemleri durdurur; ardından tamamlanan araç kartlarını inceleyin.

### Bulut sağlayıcıları

API anahtarı, CamCraft'ın sağlayıcı hesabınızı kullanmasını sağlayan gizli bir bilgidir. Onu bir parola gibi gizli tutun. Sohbet istemine veya proje dosyasına koymayın. Bulut kullanımı, sohbet aboneliğinden ayrı olarak ücretli olabilir.

Bir bulut **Provider** seçin, ardından **Set API key...** öğesini seçin. Anahtarı parola alanına yapıştırın ve **Save key** öğesini seçin (veya kaydetmeden kapatmak için **Cancel key entry** öğesini seçin). CamCraft anahtarı işletim sisteminin anahtar zincirinde saklar. Alan; kaydetme, iptal veya sağlayıcı değişikliğinden sonra temizlenir. CamCraft saklanan anahtarı hiçbir zaman göstermez. Anahtarı değiştirmek için **Set API key...** öğesini yeniden kullanın.

Durum bilgisi, bir sağlayıcı seçtiğinizde görünür. **Ready (key from keychain)** veya **Ready (key from environment; overrides the keychain)**, CamCraft'ın bir anahtar bulduğu anlamına gelir. Bu, anahtarın çalıştığını veya hesapta kredi bulunduğunu kanıtlamaz. **No key - Set API key...**, bir anahtar eklemeniz gerektiği anlamına gelir. CamCraft bir anahtar bulana kadar **Test** devre dışı kalır. Seçili modele küçük bir istek göndererek erişimi kontrol etmek için **Test** öğesini seçin. CamCraft, **Model** metninin başındaki ve sonundaki boşlukları kaldırır. **Model** boş bırakılırsa sağlayıcının varsayılan modeli kullanılır ve bu modelin kimliği alan ipucu olarak gösterilir. Sonuç, test edilen modelin adını belirtir. Bir testten sonra **Model** alanını düzenlerseniz durum `Model changed. Click Test to test this model.` olarak görünür. Sağlayıcının anahtar, faturalandırma ve harcama sınırı bağlantıları için paneldeki **API key help** öğesini açın. Başarısız bir test; nedeni (örneğin reddedilen anahtar, bilinmeyen model, faturalandırma, istek hızı sınırı veya ağ), modeli ve ana bilgisayarı, neyin denenebileceğini ve sağlayıcının hata metnini gösterir. Anahtar hiçbir zaman gösterilmez. Uygulama günlüğüne de aynı metin yazılır; böylece onu bir hata raporuna ekleyebilirsiniz. Sağlayıcı bu istek için ücret alabilir. Bir bulut testinden önce **Settings > AI** bölümünde **Offline only** seçeneğinin işaretini kaldırın. **Remove** yalnızca anahtar zinciri kaydını siler. Anahtarı sağlayıcı tarafında iptal etmez ve ortam değişkenini kaldırmaz.

#### Anthropic anahtarı alma

1. [Anthropic konsolunda](https://platform.claude.com/settings/keys) oturum açın, ardından **Settings > API keys** sayfasını açın.
2. **Create key** öğesini seçin. Anahtara bir ad verin, örneğin **CamCraft on my Mac**. Bu, daha sonra yalnızca bu anahtarı iptal etmenize yardımcı olur. Konsol **Where does your code run?** diye sorarsa **Somewhere else - Use an API key** seçeneğini seçin. Diğer seçenekler anahtar vermez.
3. Anahtarı hemen kopyalayın. Anahtar `sk-ant-` ile başlar ve konsol onu yalnızca bir kez gösterir.
4. Anahtarı CamCraft'ta **Set API key...** alanına yapıştırın ve kaydedin.
5. Anahtarı gizli tutun. İptal etmek için aynı API anahtarları sayfasından silin.
6. Kullanmadan önce [faturalandırmayı](https://platform.claude.com/settings/billing) ve [harcama sınırlarını](https://platform.claude.com/settings/spend-limits) kontrol edin. Bulut istekleri kredi kullanır.

Anthropic'in [API anahtarı talimatlarına](https://platform.claude.com/docs/en/get-api-key) bakın.

#### OpenAI anahtarı alma

1. [OpenAI API anahtarları sayfasında](https://platform.openai.com/api-keys) oturum açın.
2. Gizli bir anahtar oluşturun. Anahtara bir ad verin, örneğin **CamCraft on my Mac**.
3. Anahtarı hemen kopyalayın. Sayfa gizli anahtarı gösterdiğinde onu kaydedin.
4. Anahtarı CamCraft'ta **Set API key...** alanına yapıştırın ve kaydedin.
5. Anahtarı gizli tutun. İptal etmek için aynı API anahtarları sayfasından silin.
6. Kullanmadan önce [API faturalandırmasını](https://platform.openai.com/settings/organization/billing/overview) ve [sınırları](https://platform.openai.com/settings/organization/limits) kontrol edin. ChatGPT aboneliği API kredisi sağlamaz.

#### Gemini anahtarı alma

Gemini uygulaması aboneliği bir API anahtarı içermez. Anahtarı Google hesabınızla Google AI Studio'da oluşturun.

1. [Google AI Studio](https://aistudio.google.com/api-keys) sayfasında oturum açın.
2. Google Cloud projeniz için bir API anahtarı oluşturun. Anahtara bu bilgisayarı tanımlayan bir ad verin.
3. Anahtarı kopyalayın ve gizli tutun.
4. Anahtarı CamCraft'ta **Set API key...** alanına yapıştırın ve kaydedin.
5. Anahtarı iptal etmek için aynı API anahtarları sayfasından silin.
6. [Gemini API faturalandırması](https://ai.google.dev/gemini-api/docs/billing) sayfasını okuyun. Kullanmadan önce projenin faturalandırmasını ve kotalarını kontrol edin.

#### Ortam anahtarları ve model seçimi

| Sağlayıcı seçeneği | Kimlik bilgisi | Varsayılan model | Ayarlama |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Varsayılanı kullanmak için bu ön ayarı seçin veya **Model** alanında başka bir Claude model kimliği seçin ya da yazın. |
| OpenAI (ChatGPT modelleri) | OPENAI_API_KEY | `gpt-6.2-sol` | Responses API'yi kullanır. Yalnızca Chat Completions destekleyen bir model kullanılamaz. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Varsayılanı kullanmak için bu ön ayarı seçin veya başka bir Google Gemini model kimliği seçin ya da yazın. |

Bir bulut sağlayıcısı kullanmak için **Settings > AI** bölümünde **Offline only** seçeneğinin işaretini kaldırın. Salt okunur bir istek gönderin: “Geçerli işi oku ve hangi bağlamanın etkin olduğunu söyle. Hiçbir şeyi değiştirme.” Döndürülen bağlamanın Browser ile eşleştiğini kontrol edin.

Uygulama önce boş olmayan ortam değişkenini, ardından işletim sisteminin anahtar zincirini okur. Ortam anahtarı, saklanan anahtarı geçersiz kılar; kaydettiğiniz yeni anahtar da buna dahildir. Saklanan anahtarı kullanmak için değişkeni uygulamanın başlatma ortamından kaldırın. Başlatma ortamını değiştirdikten sonra uygulamayı yeniden başlatın. Dock'tan başlatılan bir uygulama normalde kabuğunuzdaki değişkenleri almaz.

Anahtar zinciri hizmeti **camcraft-ai** adını taşır. Hesaplar **anthropic**, **openai** ve **gemini** hesaplarıdır. Yerel depolama için macOS'te Keychain, Windows'ta Credential Manager, Linux'ta ise freedesktop Secret Service kullanılır. CamCraft, anahtar zinciri erişim hatasını adıyla bildirir. Anahtarlar CAM projesinde veya tercihler dosyasında saklanmaz.

#### İşletim sistemi anahtar zinciri izin istemleri

Bir anahtarı sakladıktan sonraki ilk **Send** işleminde macOS, CamCraft'ın **camcraft-ai** içinde saklanan gizli bilgileri kullanmak istediğini bildirebilir. **login** anahtar zincirinin parolasını isteyebilir. Bu normalde Mac oturum açma parolanızdır. Parolayı macOS istemine girin; asla CamCraft'ın anahtar alanına girmeyin. Sonraki okumalara izin vermek için **Always Allow** seçeneğini seçin. **Allow** tek bir okumaya izin verir; bu nedenle macOS bir sonraki **Send** işleminde yeniden sorabilir. Hazır olma kontrolü veya **Test** de bu isteme yol açabilir.

CamCraft kod imzalı değildir. Bir güncellemeden sonra uygulama değiştiği için macOS yeniden sorabilir. Bu beklenen bir durumdur.

Windows anahtarı **Credential Manager** içinde saklar. Windows izin veya hesap kimlik doğrulaması isteyebilir ya da istem göstermeden erişime izin verebilir. Linux, masaüstü anahtarlığı gibi bir **Secret Service** kullanır. Masaüstü ortamı, anahtarlığın kilidini açmanızı veya erişimi onaylamanızı isteyebilir. Kullanılabilir bir Secret Service yoksa CamCraft depolamanın kullanılamadığını bildirir.

### Ollama ve yalnızca çevrimdışı mod

Ollama'yı [indirme sayfasından](https://ollama.com/download) yükleyin, ardından başlatın. Bir model yüklemek için [hızlı başlangıç kılavuzunu](https://docs.ollama.com/quickstart) izleyin. Örneğin Terminal'de `ollama pull ornith-1.5:35b` komutunu çalıştırın. Bilgisayarınızın belleğine sığan bir model seçin.

Ollama http://localhost:11434 adresinde çalışır. Panel, http://localhost:11434/v1 adresindeki OpenAI uyumlu uç noktasını kullanır. CamCraft, Ollama'yı başlatmaz. Önce Ollama uygulamasını başlatın veya `ollama serve` komutunu çalıştırın. Ollama uygulaması menü çubuğunuzdaysa sunucu zaten çalışıyordur. Uygulama çalışmıyorsa sunucuyu `ollama serve` ile başlatın. `curl http://localhost:11434/api/version` veya `ollama list` ile kontrol edin. Linux'ta `systemctl status ollama` kurulu hizmeti kontrol eder. Durum bilgisi, siz bir istem göndermeden önce, kullanılamayan sunucuyu veya kurulu olmayan modeli adıyla belirtir. Sunucu kullanılamadığı sürece CamCraft onu her 5 saniyede bir yeniden kontrol eder. **Test** önce **Testing...**, ardından başarılı veya başarısız sonucunu gösterir. Sunucu kullanılamıyorsa Ollama'yı başlatın. **Model** alanında adı yazan model eksikse tam olarak o modeli kurun, ardından yeniden **Test** öğesini seçin.

1. **Offline local (Ollama)** seçeneğini (veya **Local Prompt-JSON** ya da **Local Q&A (Read-Only)** seçeneğini) seçin.
2. **Model** alanını boş bırakın (`Automatic: installed tool-capable model`) veya **Choose model** listesinden kurulu bir model seçin ya da modelin tam adını **Model** alanına yazın. Ollama kitaplığına göz atmak için **Get Ollama models** öğesini seçin veya indirme ve kurulum bağlantıları için **Ollama setup** öğesini açın.
3. **Settings > AI** içinde **Offline only** kutusunu işaretleyin. AI Chat'te buraya bir bağlantı vardır.
4. Yukarıdaki salt okunur isteği gönderin.

Yerel bir ön ayarda **Model** alanı boşsa **Send**, `GET /api/tags` çağrısını yapar ve kurulu her modeli sunucudaki sırayla `POST /api/show` ile kontrol eder. CamCraft, araçları destekleyen ilk kurulu modeli seçer ve seçili ön ayarın onay modunu korur. **Model** alanına açıkça yazılan ad girildiği gibi kalır ve hiçbir zaman otomatik olarak değiştirilmez. Bir modelin yetenek yoklaması başarısız olursa CamCraft kalan kurulu modelleri kontrol eder. Keşif, istek başına 5 s ve toplamda 20 s sonunda durur. Keşif tüm kurulu modelleri kontrol edip araç kullanabilen bir model bulamazsa CamCraft nedenini bildirir ve `ollama pull ornith-1.5:35b` komutunu önerir. Toplam süre sınırı dolarsa **Model** alanına bir model adı girmenizi ister. Model listesi isteği başarısız olursa Ollama'yı başlatıp yeniden göndermenizi ister. Otomatik seçimden sonra bir sohbet isteği başarısız olursa hata mesajı, seçilmiş olan `automatic model` adını belirtir.

`ollama serve` komutundan önce şu ortam değişkenlerini ayarlayın:

| Değişken | Etki |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Bağlantı noktasını değiştirir. İstemcinin `http://127.0.0.1:11500/v1` adresini kullanması gerekir. Panelde henüz uç nokta alanı yoktur; CamCraft için varsayılan adresi koruyun. |
| `OLLAMA_HOST=0.0.0.0:11434` | Sunucuyu diğer bilgisayarlara açar. O ağdaki herkes sunucuyu kullanabilir. CamCraft'ın yerel paneli yalnızca geri döngü (loopback) adresine bağlanır; henüz uzaktaki bir GPU sunucusuna bağlanamaz. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Araç listesine daha fazla bağlam alanı verir. Bilgisayarda yeterli bellek varsa bunu kullanın. Küçük bir bağlam, araçların kırpılmasına neden olabilir. |
| `OLLAMA_KEEP_ALIVE=30m` | Modeli mesajlar arasında yüklü tutar. Böylece her Send işleminde yeniden yükleme yapılmaz. |

**Offline local (Ollama)** ile CamCraft, her **Send** işleminde adı verilen modelin neler yapabildiğini Ollama'ya sorar. Araç kullanabilen bir model projeyi değiştirir. Araç kullanamayan bir model değişiklik önerir ve her birini siz onaylarsınız. Sohbet edemeyen bir model reddedilir ve mesajda adı belirtilir. **Local Prompt-JSON** her belge düzenlemesinden önce her zaman sorar. **Local Q&A (Read-Only)** hiçbir araç çalıştırmaz ve bir uyarı bandı gösterir. Bu ikisi, her Ollama modeli için kendi modunu korur.

Yerel araç kümesinde `rename_operation`, `edit_tool` ve `set_work_material` bulunur. Bu nedenle yerel bir model bir operasyonun adını değiştirebilir, bir aleti düzenleyebilir ve iş parçası malzemesini ayarlayabilir. Bu araçlar her zamanki kontrollerini, onay adımını ve geri alma özelliğini korur.

**Offline only** ayarı **Settings > AI** içindedir ve uygulama tercihlerine kaydedilir. Bulut ön ayarlarını, istek uygulamadan çıkmadan önce engeller. HTTP istemcisi de bağlantıyı geri döngü (loopback) uç noktalarıyla sınırlar. Bu ayar harici bir ajanı yapılandırmaz: o ajanın modelini ve ağ ilkesini ayrıca ayarlayın.

### Diğer yerel çalışma zamanları: mevcut sınır

Sağlayıcı kitaplığı şu uç noktaları tanımlar:

| Çalışma zamanı | Uç nokta | Dağıtılan paneldeki kurulum sınırı |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Çalışma zamanının temel adresi http://127.0.0.1:8888 adresidir. Panelde seçilebilir bir ön ayar yoktur. |
| LM Studio | http://localhost:1234/v1 | Panelde seçilebilir bir ön ayar yoktur. |
| llama-server | http://127.0.0.1:8080/v1 | Kitaplığın araç çağırma ön ayarı, çalışma zamanının **--jinja** ile başlatılmasını bekler. Panelde seçilebilir bir ön ayar yoktur. |

Panelde uç nokta alanı yoktur. Paneldeki üç yerel seçeneğin tümü Ollama'ya bağlanır. Unsloth Studio, LM Studio veya llama-server'ı başlatmak, panelin ona bağlanmasını sağlamaz. Bu sürümde bu çalışma zamanları için desteklenen bir panel kurulumu yoktur. Çalışma zamanınızı destekliyorsa uyumlu bir harici MCP ajanı kullanın. Bu bağlantıyı harici ajanda yapılandırın. **--jinja** bayrağı CamCraft'a değil, llama-server'a aittir.

### Native modunda bir sohbet turunda neler gönderilir

Native modunda her turda araç listesi ve üç bölümden oluşan kısa bir sistem istemi gönderilir: ortak MCP kuralları (`camcraft-cli mcp prompt` komutunun yazdırdığı metin), sohbet kuralları ve açık belge hakkında bir satır. Sohbet kuralları şunları söyler: `params` hiçbir zaman tür adının içine sarılmayan tek bir düz nesnedir; `source` ya `"stock"` değeridir ya da belgedeki bir model veya profil adıdır; silip yeniden eklemek yerine `edit_operation` kullanılmalıdır; silmeden önce size sorulmalıdır. Belge satırı birimleri, modelleri, profilleri, aletleri ve operasyonları (operasyonları türleriyle birlikte) adlandırır; her listede en fazla yirmi ad, ardından "and N more (see get_job)" yer alır. İstem her istekle birlikte gönderildiği için 4,000 (dört bin) karakterle sınırlıdır. Bu adlar sayesinde model daha az ad ve parametre biçimi tahmin eder. Prompt-JSON ve Read-Only modları değişmemiştir.

**Offline local (Ollama)** seçeneğinde turun modu modele göre belirlenir. Ön ayar bir modu sabitlemediği sürece, çalışan süreç (worker) araç yükünü oluşturmadan önce her turda bir kez Ollama'ya modeli sorar: araç kullanabilen bir model Native modunu, araç kullanamayan bir sohbet modeli ise Prompt-JSON modunu alır. Yoklama hatası turu durdurur ve sohbet edemeyen bir model reddedilir, mesajda adı belirtilir. **Local Prompt-JSON** ve **Local Q&A (Read-Only)** kendi modunu korur ve yoklama hiçbir zaman salt okunur modu seçmez. Sağlayıcı listesinde tek bir OpenAI satırı vardır: **OpenAI (ChatGPT models)**.

### Tercihlerde harici MCP sunucuları

Tercih dosyası, harici MCP sunucularını `externalMcpServers` içinde listeleyebilir. Her kayıtta bir `id` (araçlarının ad alanı; araçlar bu durumda `<id>__<tool>` biçiminde görünür), kabuk olmadan doğrudan başlatılan bir `command`, bunun `args` değeri ve varsayılan olarak kapalı olan `enabled` bulunur; CamCraft yalnızca `enabled: true` olan bir kaydı başlatır. CamCraft'ta bunlar için bir stdio istemcisi vardır, ancak bunların ayar sayfası yoktur ve sohbet paneli onları henüz kullanmaz. Alt süreç temizlenmiş bir ortam alır: yalnızca kısa bir ad listesi (PATH, HOME, USER, LANG, geçici klasör ve ekran, Windows karşılıklarıyla birlikte) ve kaydın `passEnv` içinde listelediği adlar aktarılır. `passEnv` yalnızca değişken adlarını içerir, hiçbir zaman değerlerini içermez. Gizli bilgi taşıdığı izlenimi veren bir komut satırı reddedilir. Bir kayıt ayrıca `trustedHash`, `allowCloudData` ve `allowReadOnlyAuto` içerebilir; CamCraft bunları saklar ve henüz bunlara göre işlem yapmaz. CamCraft'ın reddettiği bir kayıt, CamCraft'ın kullandığı listeye alınmaz ve tercihler yüklenirken bir not gösterilir. Listeyi kendiniz düzenleyene kadar dosya, kaydın metnini değiştirmeden tutar.

## Harici bir ajan bağlama

Kurulu çalıştırılabilir dosyaların yolları ile Claude Code, Claude Desktop, Codex CLI ve Cursor için eksiksiz başsız (headless) veya bağlı (attached) örnekler için [Bir MCP istemcisini kurma](@/guide/automate/mcp.md#setting-up-an-mcp-client) bölümünü izleyin. O sayfa ayrıca yapılandırma dosyalarını, tırnak kullanımını, yeniden başlatmaları ve bağlantı hatalarını açıklar. Gemini CLI veya Antigravity CLI gibi diğer istemciler yerel stdio MCP desteği gerektirir; aynı köprüyle onların güncel yapılandırma talimatlarını kullanın.

İzleyebileceğiniz bir iş için **attached** modunu seçin. Bu yapılandırmada önce `camcraft-ui --mcp-port 7777` başlatılır, ardından istemci kurulu yollarla `camcraft-cli mcp --connect 127.0.0.1:7777` komutunu başlatır. Ajan, açık belgeyi ve belgenin geri alma geçmişini paylaşır. Başsız (headless) mod, penceredeki belgeyi değil, ayrı bir belge tutar. Düzenleme yapmadan önce [ilk kontrol](#first-check) ile bağlantıyı doğrulayın. Uygulama yalnızca geri döngü (loopback) adresini dinler ve aynı anda tek bir istemciye hizmet verir. Başka bir istemci bağlamadan önce ilk istemcinin bağlantısını kesin. Boşta kalan bir istemcinin bağlantısı, beş dakika boyunca tam bir istek gelmezse kesilir.

### Başsız (headless) betik kullanımı

Uygulama penceresi olmayan bağımsız bir belge için aynı sunucuyu yalnızca **mcp** bağımsız değişkeniyle kaydedin veya şunu başlatın:

```text
camcraft-cli mcp
```

Sunucu, standart girişten her satırda bir JSON-RPC mesajı okur. Protokol yanıtlarını standart çıkışa yazar. Bir betik, süreci tüm iş boyunca açık tutmalı, istekleri sırayla göndermeli ve bağımlı bir isteği göndermeden önce her yanıtı kontrol etmelidir.

Oturumu başlatın, initialized bildirimini gönderin, ardından güncel şemayı isteyin:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Aşağıdaki örnekler tek tek `tools/call` istekleridir. Normalde bunları sizin yerinize harici bir ajan oluşturur. Başsız (headless) bir betik bunları doğrudan gönderebilir. Başsız modda panel onay istemi yoktur; bu nedenle betiği çalıştıran kişi dosya yollarını ve post işlemini denetlemelidir. Belgesini saklamanız gerekiyorsa süreç sona ermeden önce projeyi kaydedin.

## Dört örnek CAM görevi

Bu örnek için düzlemsel bir cep tabanı olan bir STEP braketi kullanın. Başlamadan önce birimlerini, hizalamasını ve ölçülerini kontrol edin. Örnek ham parça 100 × 60 × 25 mm boyutundadır, XY'de ortalanmıştır ve Z=0 ile Z=25 arasındadır. Gerçek parçanızı tamamen içine almalıdır. Bu ölçüleri ve WCS'yi kendi ham parçanıza ve bağlama aparatınıza göre ayarlayın. Alıştırma için yeni bir belge kullanın.

Aşağıdaki her JSON bloğu ayrı bir istektir. Model yolunu, katalog adını ve özellik kimliğini kendi oturumunuzdaki gerçek değerlerle değiştirin. İstekler araç argümanlarını gösterir; belirli bir braketin, kesicinin veya makinenin güvenli olduğunu ileri sürmez.

## 1. Bir model içe aktarın, bir bağlama ve ham parça oluşturun

Panel istemi: “bracket.step dosyasını bracket adıyla içe aktar. Top adlı bir bağlama oluştur. 100 x 60 x 25 mm kutu şeklinde bir ham parça ayarla. İş parçası orijinini ham parçanın üst merkezine koy. Sonucu bana göster ve bir operasyon eklemeden önce dur.”

İçe aktarma, dosya erişimi izni ister. Dosya yolunu inceleyin ve **Allow** düğmesini, yol yanlışsa **Deny** düğmesini seçin.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Penceredeki etkin bağlamayı, model yerleşimini, ham parçayı ve WCS'yi kontrol edin. Tanımlanan bağlama etkin hale gelir. Ham parça ve WCS komutları bu bağlama üzerinde işlem yapar. Modelin farklı bir konumda olması, farklı bir ham parça yerleşimi veya hizalama gerektirir; kutu ölçüleri tek başına parçayı hizalamaz.

## 2. Seçilen bir yüzde cep işleyin, takım yollarını oluşturun ve uyarıları okuyun

Görünüm alanında düzlemsel cep tabanını seçin. Göndermeden önce **Attach selection** kutusunu işaretleyin: “Bu yüze Pocket floor adlı bir 2D Pocket ekle. Katalogdan uygun bir parmak freze kullan. Operasyonu oluştur, doğrula ve her uyarıyı bildir. Post işlemi yapma.”

Geçerli seçimi okuyun ve kullanılabilir aletleri ve parametreleri inceleyin:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Cebe sığan bir kesici için gerçek bir katalog adı kullanın. Ekranda **2D Pocket** olarak görünen operasyon **Pocket** türünü kullanır. Güncel parametrelerini, döndürülen operasyon listesinden doğrulayın.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Seçilen yüzün **model** ve **id** değerlerini **geometry_picks** alanından kopyalayın. Alternatif olarak `list_features` çıktısındaki ilgili yüz satırını kullanın. Aşağıdaki kimliği değiştirin; asla tahmin yürütmeyin. Görünen **name** değerini kimlik alanına kopyalamayın. Arayüzsüz modda görünüm alanında seçim yoktur; bu nedenle özellik listesini kullanın ve oluşturmadan önce hedeflenen geometriyi inceleyin.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Her **findings** kaydını okuyun: **op**, **move**, **kind**, **message** ve **blocks_post**. Program düzeyindeki bulguların operasyonu veya hareketi olmayabilir. Bir araç çağrısının başarıyla tamamlanması programın güvenli olduğunu kanıtlamaz. Engelleyici bulguları giderin ve oluşturulan yolu parça üzerinde inceleyin. Bkz. [Bir reddi okuma](@/guide/reference/refusals.md).

## 3. Bir parametreyi değiştirin ve turu geri alın

Önce `get_job` çıktısını ve operasyon türünün parametre şemasını okuyun. Geçerli ilerlemeyi not edin. Ayrı bir panel turunda şunu isteyin: “Pocket floor ilerlemesini 300 mm/min olarak değiştir. Başka hiçbir düzenleme yapma. Önceki ve yeni değerlerini bana söyle.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Yeni değeri ve güncelliğini yitirme durumunu kontrol edin. Tamamlanan bu turun değişikliklerini birlikte geri almak için o turdaki **Undo Turn** düğmesini seçin. Bu düğme yalnızca turun düzenlemeleri geçmişteki en son kayıtlar olarak kaldığı sürece kullanılabilir. Sonradan yapılan elle düzenleme düğmeyi devre dışı bırakır; sonraki çalışmanın üzerine yazmasını beklemeyin. İlk ilerleme değerini doğrulamak için işi yeniden okuyun.

Harici bir ajan için `undo`, adı belirtilen bir sohbet turunu değil, son komutu geri alır. Tek düzenlemeli bu örnekte tek bir çağrı ilerlemeyi eski değerine döndürür:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

**Undo Turn** kullandıktan sonra bu çağrıyı ayrıca göndermeyin. Bu, daha önceki bir komutu geri alır. Parametre değişikliği veya geri alma sonrasında operasyon güncelliğini yitirmişse yeniden oluşturun ve doğrulayın.

## 4. Bir programı doğrulayın ve panel onayıyla G kodu post edin

Önce gerçek kumanda için doğru makineyi ve postu seçin. Eksen hareket mesafesini, aletleri, takım tutucuları, bağlama aparatlarını, iş parçası sıfır noktasını ve sınırları incelemek için bağlama ve makine sayfalarını kullanın. Makine değişiklikleri de onay gerektirir. Yalnızca bir reddi ortadan kaldırmak için işinize gelen bir post kullanmayın.

Panel istemi: “İşi yeniden oluştur ve programın tamamını doğrula. Her bulguyu açıkla. Doğrulamadan geçerse, seçtiğim post ile bracket.nc dosyasını yazmayı öner. Onayımı bekle.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Programın tamamına ait **ok** sonucunu, **gate** sorunlarını ve **findings** kayıtlarını kontrol edin. Önce tüm engelleyici bulguları giderin. Sonraki örnek Fanuc'u yalnızca seçilen makine ve kumandayla eşleştiğinde kullanır; aksi halde onu doğru yerleşik post adınızla veya .cps yoluyla değiştirin.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panel **Confirmation required** ifadesini, aracı ve argümanlarını gösterir. Hedefi ve postu inceleyin. **Allow** bu isteğe izin verir; **Deny** isteği reddeder. Canlı uygulamada post işlemi her zaman onay gerektirir. Onay, post denetim kapısını atlatmaz. Güncelliğini yitirmiş bir operasyon, parçaya dalma (gouge), çarpışma veya aşılan makine sınırı durumunda çıktı yine reddedilir.

Döndürülen dosya yollarını kontrol edin. Kesmeden önce NC programını G kodu görüntüleyicisinde inceleyin ve normal atölye prosedürüyle makinede deneyerek doğrulayın. Bkz. [Post işlemi](@/guide/check-and-post/posting.md).

## Gizlilik ve sorun giderme

Bulut istekleri istemi, araç açıklamalarını ve konuşmayı/araç sonuçlarını seçilen sağlayıcıya gönderir. Bir model, araçları aracılığıyla belge ayrıntılarını okuyabilir. Bulut sağlayıcısını yalnızca ona göndermeye yetkili olduğunuz veriler için kullanın. **Attach selection** isteğe bağlıdır ve siz açmadıkça kapalıdır. Görünüm alanı yakalama kullanılamadığı için **Attach screenshot** devre dışıdır. Yalnızca çevrimdışı modu uygulama içi iletimi denetler; diğer programları veya onların ağ etkinliğini denetlemez.

| Belirti | Neleri kontrol etmelisiniz |
|---|---|
| Bir model araç çağıramıyor | CamCraft, araç desteği olmayan bir Ollama modeli için önerilen değişiklikleri kullanır ve her birini siz onaylarsınız. Araçları doğrudan çalıştırmak için araç desteği olan bir model seçin. |
| Küçük bir bağlam penceresi önceki ayrıntıları kaybediyor | Tek görevli kısa turlarla çalışın. Güncel işi yeniden isteyin ve araç yanıtlarını inceleyin. Eksik bir yanıtı tamamlanmış bir düzenleme saymayın. |
| Bağlantı reddedildi hatası veya “could not be reached” (ulaşılamadı) | Önce yerel çalışma zamanını veya uygulama dinleyicisini başlatın. Ana makineyi ve bağlantı noktasını tam olarak kontrol edin. Panelin yerel ön ayarları, 11434 numaralı bağlantı noktasında Ollama gerektirir. MCP köprüsü, uygulamanın ayrı bağlantı noktasını kullanır; bu kılavuzda 7777. |
| HTTP 401 veya 403 ya da reddedilen bir anahtar | Adı belirtilen ortam değişkenini veya anahtar zinciri hesabını, sağlayıcı erişimini ve model kimliğini kontrol edin. Ortamdaki eski bir anahtar, anahtar zincirindekini geçersiz kılar. Başlatma ortamını değiştirdikten sonra yeniden başlatın. Anahtarı konuşmaya yapıştırmayın. |
| “offline-only mode blocks cloud provider” (yalnızca çevrimdışı modu bulut sağlayıcısını engelliyor) | Yerel bir ön ayar seçin veya bulut kullanımı amaçlanıyorsa Offline only seçeneğinin işaretini kaldırın. |
| Bir araç reddediliyor | Belirtilen ret nedenini okuyun ve geçerli belgeyi inceleyin. Başarısız bir araç çağrısı başarılı bir düzenleme değildir. |
| Canlı bir ajan proje açamıyor | Projeyi File > Open ile kendiniz açın. Canlı oturumlar, belgenin `open_project` yoluyla değiştirilmesini reddeder. |

`list_features` gibi bazı okuma araçları, yanıtları küçük tutmak için `compact` alır ve yerel modellere daha küçük bir temel araç kümesi verilir. Bu kılavuz, kullanıma sunulmuş denetimleri, bayrakları ve araçları açıklar.

<a id="first-check"></a>

## İlk kontrol

Harici bir istemci için önce CamCraft sunucu durumunu ve araç listesini inceleyin. Araçları listelemek (`tools/list`) model isteği veya ücretli sağlayıcı çağrısı gerektirmez. Bir ajan istemi kullanırsanız, ajanın sağlayıcısı bu konuşma için ücret alabilir:

> Yalnızca CamCraft sunucusunu kullan. Araçlarını listele, ardından `list_operation_types` aracını `{}` ile çağır. Kullanılabilir operasyon türlerini bildir. Hiçbir şeyi içe aktarma, düzenleme, oluşturma, kaydetme veya post etme.

Başarı, yalnızca modelin bağlandığını söylemesi değil; boş olmayan bir araç listesi ile operasyon türlerini, parametreleri ve varsayılanları içeren bir sonuç demektir. Bağlı modda ayrıca `get_job` aracını çağırın ve döndürdüğü bağlamayı açık pencereyle karşılaştırın. Bu işlem salt okunurdur. Arayüzsüz modda boş, bağımsız bir iş normaldir. İki kontrol de bir işleme programının güvenli olduğunu kanıtlamaz. Hatalar için [Bağlantı tanılama](@/guide/automate/mcp.md#connection-diagnostics) bölümüne bakın. Uygulama içi panel için yukarıdaki sağlayıcı kurulumunda verilen, geçerli işi salt okuyan istemi kullanın; harici istemci yapılandırması AI Chat'i yapılandırmaz.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=tr&commit=c39e07785e426121553c175251da5c02a643dd0c).

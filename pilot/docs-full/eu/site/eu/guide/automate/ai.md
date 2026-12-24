+++
title = "Erabili AA CamCraft-ekin"
description = "Konfiguratu AI Chat edo kanpoko MCP agente bat, egin CAM lan bat, desegin aldaketak eta berretsi post-prozesatzea."
weight = 3
aliases = ["guide/ai/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Erabili **AI Chat** aplikazio barruko eredu baterako, edo konektatu kanpoko MCP agente bat irekita dagoen leihora. Biek dokumentu-komandoak eta segurtasun-egiaztapenak erabiltzen dituzte. AAren erantzun bat proposamen bat da. Ikuskatu haren tresna-txartelak, geometria eta erremintaren ibilbideak programa bat onartu aurretik.

## Konfiguratu aplikazio barruko panela

Erabili mahaigaineko aplikazio natiboa. Ireki **View > Panels > AI Chat**. Aukeratu **Provider**, hautatu eredu bat **Choose model** aukeran edo idatzi haren izena **Model** eremuan, eta idatzi **Prompt** eremuan. Sakatu **Send** txanda bat hasteko. **Cancel** botoiak lan gehiago egitea gelditzen du; ondoren, ikuskatu amaitutako tresna-txartelak.

### Hodeiko hornitzaileak

API gako bat CamCraft-i zure hornitzaile-kontua erabiltzen uzten dion sekretu bat da. Gorde sekretuan, pasahitz bat bezala. Ez jarri txateko prompt batean edo proiektu-fitxategi batean. Hodeia erabiltzeak dirua balio dezake, txat-harpidetzatik aparte.

Aukeratu hodeiko **Provider** bat, eta gero sakatu **Set API key...**. Itsatsi gakoa pasahitz-eremuan eta sakatu **Save key** (edo **Cancel key entry**, gorde gabe ixteko). CamCraft-ek sistema eragilearen giltzatakoan gordetzen du gakoa. Eremua garbitu egiten da gorde, bertan behera utzi edo hornitzailea aldatu ondoren. CamCraft-ek ez du inoiz erakusten gordetako gakoa. Ordezkatzeko, erabili berriro **Set API key...**.

Egoera hornitzaile bat aukeratzen duzunean agertzen da. **Ready (key from keychain)** edo **Ready (key from environment; overrides the keychain)** agertzeak esan nahi du CamCraft-ek gako bat aurkitu duela. Ez du frogatzen gakoak funtzionatzen duenik edo kontuak kreditua duenik. **No key - Set API key...** agertzeak esan nahi du gako bat gehitu behar duzula. **Test** desgaituta dago CamCraft-ek gako bat aurkitu arte. Sakatu **Test** sarbidea egiaztatzeko, hautatutako ereduari eskaera txiki bat eginez. CamCraft-ek **Model** testuaren inguruko zuriuneak kentzen ditu. **Model** hutsik badago, hornitzailearen eredu lehenetsia erabiltzen da, eta ID hori eremuaren argibide gisa erakusten da. Emaitzak probatu den ereduaren izena ematen du. Proba baten ondoren **Model** editatzen baduzu, egoerak `Model changed. Click Test to test this model.` dio. Ireki paneleko **API key help** hornitzailearen gakoen, fakturazioaren eta gastu-mugen estekak ikusteko. Huts egindako probak kausa erakusten du (adibidez, baztertutako gako bat, eredu ezezagun bat, fakturazioa, eskaera-muga bat edo sarea), eredua eta ostalaria, zer saiatu, eta hornitzailearen errore-testua. Gakoa ez da inoiz erakusten. Aplikazioaren erregistroak testu bera jasotzen du, beraz, errore-txosten batera gehi dezakezu. Hornitzaileak eskaera hau fakturatu dezake. Desmarkatu **Offline only** **Settings > AI** atalean hodeiko proba bat egin aurretik. **Remove** aukerak giltzatakoaren sarrera soilik ezabatzen du. Ez du gakoa hornitzailearenean baliogabetzen, ez eta ingurune-aldagairik kentzen ere.

#### Lortu Anthropic gako bat

1. Hasi saioa [Anthropic kontsolan](https://platform.claude.com/settings/keys), eta gero ireki **Settings > API keys**.
2. Sakatu **Create key**. Eman izen bat, adibidez, **CamCraft on my Mac**. Horrela, geroago gako hau bakarrik baliogabetu ahal izango duzu. Kontsolak **Where does your code run?** galdetzen badu, aukeratu **Somewhere else - Use an API key**. Beste aukerek ez dute gakorik ematen.
3. Kopiatu gakoa berehala. `sk-ant-` karaktereekin hasten da, eta kontsolak behin bakarrik erakusten du.
4. Itsatsi CamCraft-eko **Set API key...** aukeran eta gorde.
5. Gorde sekretuan. Baliogabetzeko, ezabatu API gakoen orri berean.
6. Egiaztatu [fakturazioa](https://platform.claude.com/settings/billing) eta [gastu-mugak](https://platform.claude.com/settings/spend-limits) erabili aurretik. Hodeiko eskaerek kreditua erabiltzen dute.

Ikus Anthropic-en [API gakoen argibideak](https://platform.claude.com/docs/en/get-api-key).

#### Lortu OpenAI gako bat

1. Hasi saioa [OpenAI-ren API gakoen orrian](https://platform.openai.com/api-keys).
2. Sortu gako sekretu bat. Eman izen bat, adibidez, **CamCraft on my Mac**.
3. Kopiatu berehala. Gorde sekretua orriak erakusten duenean.
4. Itsatsi CamCraft-eko **Set API key...** aukeran eta gorde.
5. Gorde sekretuan. Baliogabetzeko, ezabatu API gakoen orri berean.
6. Egiaztatu [APIaren fakturazioa](https://platform.openai.com/settings/organization/billing/overview) eta [mugak](https://platform.openai.com/settings/organization/limits) erabili aurretik. ChatGPT harpidetza batek ez du API krediturik ematen.

#### Lortu Gemini gako bat

Gemini aplikazioaren harpidetzak ez du API gakorik barne hartzen. Sortu gakoa Google AI Studio-n, zure Google kontuarekin.

1. Hasi saioa [Google AI Studio-n](https://aistudio.google.com/api-keys).
2. Sortu API gako bat zure Google Cloud proiekturako. Eman ordenagailu hau identifikatzen duen izen bat.
3. Kopiatu gakoa eta gorde sekretuan.
4. Itsatsi CamCraft-eko **Set API key...** aukeran eta gorde.
5. Baliogabetzeko, ezabatu gakoa API gakoen orri berean.
6. Irakurri [Gemini APIaren fakturazioa](https://ai.google.dev/gemini-api/docs/billing). Egiaztatu proiektuaren fakturazioa eta kuotak erabili aurretik.

#### Inguruneko gakoak eta ereduaren hautaketa

| Hornitzailearen aukera | Kredentziala | Eredu lehenetsia | Konfigurazioa |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Hautatu aurrezarpen hau lehenetsia erabiltzeko, edo aukeratu edo idatzi beste Claude eredu-ID bat **Model** eremuan. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Responses API erabiltzen du. Chat Completions soilik onartzen duen eredu bat ezin da erabili. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Hautatu aurrezarpen hau lehenetsia erabiltzeko, edo aukeratu edo idatzi beste Google Gemini eredu-ID bat. |

Desmarkatu **Offline only** **Settings > AI** atalean hodeiko hornitzaile bat erabiltzeko. Bidali irakurtzeko soilik den eskaera bat: “Irakurri uneko lana eta esan zein konfigurazio dagoen aktibo. Ez aldatu ezer.” Egiaztatu itzulitako konfigurazioa bat datorrela Browser-ekoarekin.

Aplikazioak lehenik hutsik ez dagoen ingurune-aldagaia irakurtzen du, eta gero sistema eragilearen giltzatakoa. Inguruneko gako batek lehentasuna du gordetako gako baten aurretik, baita gordetzen duzun ordezko baten aurretik ere. Gordetako gakoa erabiltzeko, kendu aldagaia aplikazioaren abiarazte-ingurunetik. Berrabiarazi aplikazioa haren abiarazte-ingurunea aldatu ondoren. Dock-etik abiarazitako aplikazio batek normalean ez ditu zure shell-eko aldagaiak jasotzen.

Giltzatakoaren zerbitzua **camcraft-ai** da. Kontuak **anthropic**, **openai** eta **gemini** dira. Biltegiratze natiboak macOS Keychain, Windows Credential Manager edo Linux-eko freedesktop Secret Service erabiltzen du. CamCraft-ek giltzatakora sartzeko hutsegitearen berri ematen du, hutsegite hori izenez adieraziz. Gakoak ez dira CAM proiektuan edo hobespenen fitxategian gordetzen.

#### Sistema eragilearen giltzatakoaren baimen-eskaerak

Gako bat gorde ondoren **Send** lehen aldiz sakatzean, baliteke macOS-ek esatea CamCraft-ek **camcraft-ai** elementuan gordetako informazio konfidentziala erabili nahi duela. **login** giltzatakoaren pasahitza eska dezake. Normalean, hori zure Mac-ean saioa hasteko pasahitza da. Idatzi macOS-en leihoan, inoiz ez CamCraft-en gako-eremuan. Aukeratu **Always Allow** hurrengo irakurketak baimentzeko. **Allow** aukerak irakurketa bakar bat baimentzen du, beraz, macOS-ek berriro galde dezake hurrengo **Send** sakatzean. Prest dagoen egiaztatzeak edo **Test** botoiak ere eskaera hau eragin dezake.

CamCraft-ek ez du kode-sinadurarik. Eguneratze baten ondoren, macOS-ek berriro galde dezake, aplikazioa aldatu delako. Hori espero izatekoa da.

Windows-ek **Credential Manager** tresnan gordetzen du gakoa. Windows-ek baimena edo kontuaren autentifikazioa eska dezake, edo galdetu gabe utz dezake sartzen. Linux-ek **Secret Service** erabiltzen du, hala nola mahaigaineko giltza-sorta bat. Mahaigainak giltza-sorta desblokeatzeko edo sarbidea onartzeko eska diezazuke. Secret Service erabilgarri ez badago, CamCraft-ek biltegiratzea erabilgarri ez dagoela jakinarazten du.

### Ollama eta lineaz kanpoko modu hutsa

Instalatu Ollama [deskarga-orritik](https://ollama.com/download), eta gero abiarazi. Jarraitu [hasiera azkarreko gida](https://docs.ollama.com/quickstart) eredu bat instalatzeko. Adibidez, exekutatu `ollama pull ornith-1.5:35b` Terminal aplikazioan. Aukeratu zure ordenagailuaren memorian sartzen den eredu bat.

Ollama http://localhost:11434 helbidean exekutatzen da. Panelak haren OpenAI-rekin bateragarria den amaiera-puntua erabiltzen du, helbide honetan: http://localhost:11434/v1. CamCraftek ez du Ollama abiarazten. Lehenik abiarazi Ollama aplikazioa edo exekutatu `ollama serve`. Ollama aplikazioa menu-barran badago, zerbitzaria dagoeneko martxan dago. Aplikazioa martxan ez badago, abiarazi zerbitzaria `ollama serve` komandoarekin. Egiaztatu `curl http://localhost:11434/api/version` edo `ollama list` erabiliz. Linuxen, `systemctl status ollama` komandoak instalatutako zerbitzua egiaztatzen du. Egoera-mezuak erabilgarri ez dagoen zerbitzaria edo instalatu gabeko eredua adierazten du, prompta bidali aurretik. Zerbitzaria erabilgarri ez dagoen bitartean, CamCraftek 5 segundoro egiaztatzen du berriro. **Test** botoiak **Testing...** erakusten du, eta gero proba gainditu den edo huts egin duen. Abiarazi Ollama zerbitzaria erabilgarri ez badago. **Model** eremuan izendatutako eredua falta bada, instalatu zehazki eredu hori, eta sakatu berriro **Test**.

1. Aukeratu **Offline local (Ollama)** (edo **Local Prompt-JSON** edo **Local Q&A (Read-Only)**).
2. Utzi **Model** eremua hutsik (`Automatic: installed tool-capable model`), edo hautatu instalatutako eredu bat **Choose model** zerrendan, edo idatzi haren izen zehatza **Model** eremuan. Sakatu **Get Ollama models** Ollama liburutegia arakatzeko, edo ireki **Ollama setup** deskargatzeko eta instalatzeko estekak ikusteko.
3. Markatu **Offline only** **Settings > AI** atalean. AI Chat-ak hara daraman esteka bat du.
4. Bidali goiko irakurketa hutseko eskaera.

Tokiko aurrezarpen batean **Model** hutsik dagoenean, **Send** sakatzean `GET /api/tags` deitzen da, eta instalatutako eredu bakoitza `POST /api/show` bidez egiaztatzen da, zerbitzariaren hurrenkeran. CamCraftek tresnak onartzen dituen instalatutako lehen eredua hautatzen du, eta hautatutako aurrezarpenaren berrespen-modua mantentzen du. **Model** eremuan esplizituki idatzitako izena idatzi bezala geratzen da, eta ez da inoiz automatikoki ordezten. Eredu baten gaitasun-zundak huts egiten badu, CamCraftek instalatutako gainerako ereduak egiaztatzen ditu. Bilaketa 5 s-ra gelditzen da eskaera bakoitzeko, eta 20 s-ra guztira. Bilaketak instalatutako eredu guztiak egiaztatu eta tresnak erabiltzeko gai den eredurik aurkitzen ez duenean, CamCraftek arrazoia jakinarazten du eta `ollama pull ornith-1.5:35b` iradokitzen du. Guztizko denbora-muga agortzen bada, **Model** eremuan eredu-izen bat idazteko eskatzen dizu. Ereduen zerrendaren eskaerak huts egiten badu, Ollama abiarazi eta berriro bidaltzeko eskatzen dizu. Hautapen automatikoaren ondoren txat-eskaera batek huts egiten badu, errore-mezuak aukeratu den `automatic model` izendatzen du.

Ezarri ingurune-aldagai hauek `ollama serve` exekutatu aurretik:

| Aldagaia | Eragina |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Ataka aldatzen du. Bezeroak `http://127.0.0.1:11500/v1` beharko luke. Panelak ez du oraindik amaiera-punturako eremurik; CamCrafterako utzi helbide lehenetsia. |
| `OLLAMA_HOST=0.0.0.0:11434` | Zerbitzaria beste ordenagailu batzuen eskura jartzen du. Sare horretako edonork erabil dezake. CamCrafteko tokiko panela loopback helbidera soilik konektatzen da; oraindik ezin da urruneko GPU zerbitzari batera konektatu. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Testuinguruan leku gehiago ematen dio tresnen zerrendari. Erabili ordenagailuak nahikoa memoria badu. Testuinguru txiki batek tresnak moztu ditzake. |
| `OLLAMA_KEEP_ALIVE=30m` | Eredua kargatuta mantentzen du mezuen artean. Horrela, ez da berriro kargatu behar Send bakoitzean. |

**Offline local (Ollama)** erabiltzean, CamCraftek **Send** bakoitzean galdetzen dio Ollamari izendatutako ereduak zer egin dezakeen. Tresnak dituen eredu batek proiektua aldatzen du. Tresnarik gabeko eredu batek aldaketak proposatzen ditu, eta zuk banan-banan berresten dituzu. Txateatu ezin duen eredua baztertu egiten da, eta mezuak haren izena ematen du. **Local Prompt-JSON** moduak beti galdetzen du dokumentuaren edizio bakoitzaren aurretik. **Local Q&A (Read-Only)** moduak ez du tresnarik exekutatzen, eta ohar-banda bat erakusten du. Bi horiek beren modua mantentzen dute Ollama eredu guztiekin.

Tokiko tresna-multzoak `rename_operation`, `edit_tool` eta `set_work_material` ditu. Beraz, tokiko eredu batek eragiketa bati izena alda diezaioke, erreminta bat edita dezake eta piezaren materiala ezar dezake. Tresna horiek beren ohiko egiaztapenak, berrespena eta desegiteko aukera mantentzen dituzte.

**Offline only** aukera **Settings > AI** atalean dago, eta aplikazioaren hobespenetan gordetzen da. Hodeiko aurrezarpenak blokeatzen ditu, eskaera aplikaziotik irten aurretik. HTTP bezeroak ere loopback amaiera-puntuetara mugatzen du konexioa. Ez du kanpoko agenterik konfiguratzen: ezarri agente horren eredua eta sare-politika bereiz.

### Beste tokiko exekuzio-ingurune batzuk: uneko muga

Hornitzaile-liburutegiak amaiera-puntu hauek definitzen ditu:

| Exekuzio-ingurunea | Amaiera-puntua | Konfigurazio-muga banatutako panelean |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Exekuzio-ingurunearen oinarrizko helbidea http://127.0.0.1:8888 da. Panelean ez dago aurrezarpen hautagarririk. |
| LM Studio | http://localhost:1234/v1 | Panelean ez dago aurrezarpen hautagarririk. |
| llama-server | http://127.0.0.1:8080/v1 | Liburutegiaren tresna-deietarako aurrezarpenak exekuzio-ingurunea **--jinja** aukerarekin abiaraztea espero du. Panelean ez dago aurrezarpen hautagarririk. |

Panelak ez du amaiera-punturako eremurik. Paneleko tokiko hiru aukerak Ollamara konektatzen dira. Unsloth Studio, LM Studio edo llama-server abiarazteak ez du panela haietara konektatzen. Bertsio honetan, panelak ez du exekuzio-ingurune horietarako konfigurazio onarturik. Erabili kanpoko MCP agente bateragarri bat, zure exekuzio-ingurunea onartzen badu. Konfiguratu konexio hori kanpoko agentean. **--jinja** bandera llama-server-ena da, ez CamCraftena.

### Zer bidaltzen duen Native txataren txanda batek

Native moduan, txanda bakoitzak tresnen zerrenda eta hiru zatiko sistema-prompt labur bat bidaltzen ditu: MCP arau partekatuak (`camcraft-cli mcp prompt` komandoak inprimatzen duen testua), txataren arauak eta irekitako dokumentuari buruzko lerro bat. Txataren arauek hau diote: `params` objektu lau bakar bat da, eta inoiz ez da mota-izenaren barruan biltzen; `source` parametroa `"stock"` da edo dokumentuko eredu edo profil baten izena; erabili `edit_operation` ezabatu eta gehitu beharrean; eta galdetu zuri ezabatu aurretik. Dokumentuaren lerroak unitateak, ereduak, profilak, erremintak eta eragiketak (eragiketak beren motekin) izendatzen ditu, gehienez hogei izen zerrenda bakoitzean, eta gero "and N more (see get_job)" (eta beste N, ikus get_job). Prompta 4,000 (lau mila) karakteretara mugatuta dago, eskaera guztietan bidaltzen baita. Izen horiekin, eredu batek izen eta parametro-egitura gutxiago asmatzen ditu. Prompt-JSON eta Read-Only moduak ez dira aldatzen.

**Offline local (Ollama)** erabiltzean, txandaren modua ereduaren araberakoa da. Tresnen datu-sorta eraiki aurretik, eta aurrezarpenak modurik finkatzen ez duen bitartean, langile-prozesuak ereduari buruz galdetzen dio Ollamari, behin txanda bakoitzeko: tresnak dituen ereduak Native modua hartzen du, eta tresnarik gabeko txat-ereduak Prompt-JSON modua. Zundaren errore batek txanda gelditzen du, eta txateatu ezin duen eredua baztertu egiten da, mezuak haren izena emanez. **Local Prompt-JSON** eta **Local Q&A (Read-Only)** moduek beren modua mantentzen dute, eta zundak ez du inoiz irakurketa hutseko modua hautatzen. Hornitzaileen zerrendak OpenAI errenkada bakar bat du, **OpenAI (ChatGPT models)**.

### Kanpoko MCP zerbitzariak hobespenetan

Hobespenen fitxategiak kanpoko MCP zerbitzariak zerrenda ditzake `externalMcpServers` atalean. Sarrera bakoitzak hauek ditu: `id` bat (bere tresnen izen-espazioa; tresnen izenak orduan `<id>__<tool>` eran irakurtzen dira), shellik gabe zuzenean abiarazten den `command` bat, haren `args`, eta `enabled`, lehenespenez desaktibatuta dagoena; CamCraftek `enabled: true` duten sarrerak soilik abiarazten ditu. CamCraftek stdio bezero bat du haientzat, baina ez dago haientzako ezarpen-orririk, eta txat-panelak ez ditu oraindik erabiltzen. Prozesu umeak ingurune garbitua jasotzen du: izen-zerrenda labur bat soilik igarotzen da (PATH, HOME, USER, LANG, aldi baterako karpeta eta pantaila, Windowseko baliokideekin), baita sarrerak `passEnv` atalean zerrendatzen dituen izenak ere. `passEnv` atalak aldagaien izenak soilik ditu, inoiz ez balioak. Sekretu bat daramala dirudien komando-lerroa baztertu egiten da. Sarrera batek `trustedHash`, `allowCloudData` eta `allowReadOnlyAuto` ere izan ditzake; CamCraftek gorde egiten ditu, baina oraindik ez du haien arabera jokatzen. CamCraftek baztertzen duen sarrera ez da sartzen CamCraftek erabiltzen duen zerrendan, eta ohar bat agertzen da hobespenak kargatzean. Fitxategiak sarreraren testua aldatu gabe gordetzen du, zuk zeuk zerrenda editatu arte.

## Konektatu kanpoko agente bat

Jarraitu [MCP bezero bat konfiguratzea](@/guide/automate/mcp.md#setting-up-an-mcp-client) atala: han daude instalatutako exekutagarrien bideak eta Claude Code, Claude Desktop, Codex CLI eta Cursor bezeroetarako adibide osoak, bai interfazerik gabeko moduan (headless), bai konektatutako moduan. Orri horrek konfigurazio-fitxategiak, komatxoen erabilera, berrabiarazteak eta konexio-akatsak ere azaltzen ditu. Beste bezero batzuek, hala nola Gemini CLI edo Antigravity CLI, tokiko stdio MCP euskarria behar dute; erabili haien uneko konfigurazio-argibideak zubi berarekin.

Aukeratu **konektatutako** modua (attached) ikusi ahal izango duzun lan baterako. Konfigurazio horretan `camcraft-ui --mcp-port 7777` abiarazten da, eta gero bezeroak `camcraft-cli mcp --connect 127.0.0.1:7777` abiarazten du, instalatutako bideekin. Agenteak irekitako dokumentua eta haren desegite-historia partekatzen ditu. Interfazerik gabeko moduak beste dokumentu bat du, ez leihokoa. Berretsi konexioa [lehen egiaztapenarekin](#first-check) edizio baten aurretik. Aplikazioak loopback helbidean soilik entzuten du, eta aldi berean bezero bakar bati erantzuten dio. Deskonektatu lehen bezeroa beste bat konektatu aurretik. Jarduerarik gabeko bezeroa deskonektatu egiten da bost minutu igaro ondoren eskaera osorik gabe.

### Interfazerik gabeko scriptak (headless)

Aplikazio-leihorik gabeko dokumentu independente baterako, erregistratu zerbitzari bera **mcp** argumentuarekin soilik, edo abiarazi:

```text
camcraft-cli mcp
```

Zerbitzariak JSON-RPC mezu bat irakurtzen du lerro bakoitzeko sarrera estandarretik. Protokoloaren erantzunak irteera estandarrean idazten ditu. Script batek prozesua bizirik mantendu behar du lan osoan, eskaerak ordenan bidali, eta erantzun bakoitza egiaztatu haren mende dagoen eskaera bat bidali aurretik.

Hasieratu saioa, bidali hasieratze-jakinarazpena, eta gero eskatu uneko eskema:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Beheko adibideak `tools/call` eskaera indibidualak dira. Normalean kanpoko agente batek egiten ditu zure ordez. Interfazerik gabeko script batek zuzenean bidal ditzake. Interfazerik gabeko moduak ez du paneleko berrespen-eskaerarik; beraz, scriptaren operadoreak kontrolatu behar ditu fitxategi-bideak eta postprozesatzea. Gorde proiektua prozesua amaitu aurretik, haren dokumentua mantendu behar baduzu.

## CAM lau zeregin, urratsez urrats

Adibide honetarako, erabili hutsune-hondo laua duen STEP euskarri bat (bracket). Egiaztatu haren unitateak, lerrokatzea eta kotak hasi aurretik. Adibideko lehengaia 100 × 60 × 25 mm-koa da, XY planoan zentratua, Z=0 eta Z=25 artean. Zure benetako pieza bere barruan hartu behar du. Egokitu kota horiek eta WCS zure totxora eta pieza kokatzeko eta lotzeko tresneriara. Erabili dokumentu berri bat ariketarako.

Beheko JSON bloke bakoitza eskaera bereizi bat da. Ordeztu modeloaren bide-izena, katalogoko izena eta elementuaren IDa zure saioko benetako balioekin. Eskaerek tresnen argumentuak erakusten dituzte; ez dute baieztatzen euskarri, ebaketa-erreminta edo makina jakin bat segurua denik.

## 1. Inportatu modelo bat eta sortu konfigurazio bat eta lehengaia

Paneleko gonbita: “Inportatu bracket.step bracket izenarekin. Sortu Top izeneko konfigurazio bat. Ezarri 100 x 60 x 25 mm-ko kutxa formako lehengaia. Jarri lanaren jatorria haren goiko aldearen erdian. Erakutsi emaitza eta gelditu eragiketa bat gehitu aurretik.”

Inportazioak fitxategia atzitzeko baimena eskatzen du. Ikuskatu haren bide-izena eta hautatu **Allow**, edo **Deny** okerra bada.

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

Egiaztatu leihoan konfigurazio aktiboa, modeloaren kokapena, lehengaia eta WCSa. Deklaratutako konfigurazioa aktibo bihurtzen da. Lehengaiaren eta WCSaren komandoek konfigurazio horretan eragiten dute. Modeloaren beste kokapen batek lehengaiaren beste kokapen edo lerrokatze bat behar du; kutxaren kotek bakarrik ez dute pieza lerrokatzen.

## 2. Egin hutsune bat hautatutako aurpegi batean, sortu erremintaren ibilbideak eta irakurri abisuak

Hautatu hutsunearen hondo laua ikuspegi-leihoan. Markatu **Attach selection** bidali aurretik: “Gehitu Pocket floor izeneko 2D Pocket bat aurpegi honetan. Erabili katalogoko fresa egoki bat. Sortu, egiaztatu eta eman abisu guztien berri. Ez postprozesatu.”

Irakurri uneko hautapena eta ikuskatu erabilgarri dauden erremintak eta parametroak:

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

Erabili hutsunean sartzen den ebaketa-erreminta baten katalogoko benetako izena. Bistaratzen den **2D Pocket** eragiketak **Pocket** mota erabiltzen du. Berretsi haren uneko parametroak itzultzen den eragiketa-zerrendan.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopiatu hautatutako aurpegiaren **model** eta **id** balioak **geometry_picks** eremutik. Bestela, erabili `list_features` zerrendako dagokion aurpegiaren errenkada. Ordeztu beheko IDa; ez asmatu inoiz bat. Ez kopiatu bistaratzeko **name** bat ID eremuan. Leihorik gabeko moduan ez dago hautapenik ikuspegi-leihoan; beraz, erabili elementuen zerrenda eta, erremintaren ibilbidea sortu aurretik, ikuskatu erabili nahi duzun geometria.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Irakurri **findings** sarrera guztiak: **op**, **move**, **kind**, **message** eta **blocks_post**. Programa mailako aurkikuntzek baliteke eragiketarik edo mugimendurik ez izatea. Tresna-dei bat ondo burutzeak ez du frogatzen programa segurua denik. Konpondu blokeatzen duten aurkikuntzak eta ikuskatu sortutako ibilbidea piezaren gainean. Ikus [Errefusa bat irakurtzea](@/guide/reference/refusals.md).

## 3. Aldatu parametro bat eta desegin txanda

Irakurri lehenik `get_job` eta motaren parametro-eskema. Idatzi uneko aitzinapena. Paneleko beste txanda batean, eskatu: “Aldatu Pocket floor eragiketaren aitzinapena 300 mm/min-ra. Ez egin beste aldaketarik. Esan aurreko balioa eta balio berria.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Egiaztatu balio berria eta zaharkitze-egoera. Hautatu **Undo Turn** amaitutako txanda horretan haren aldaketak batera leheneratzeko. Botoi hau erabilgarri dago txandako edizioak historiako azken sarrerak diren bitartean bakarrik. Geroagoko eskuzko edizio batek desgaitu egiten du; ez espero geroagoko lana gainidaztea. Irakurri lana berriro jatorrizko aitzinapena berresteko.

Kanpoko agente batentzat, `undo` komandoak azken komandoa desegiten du, ez izendatutako txat-txanda bat. Edizio bakarreko adibide honetan, dei batek aitzinapena leheneratzen du:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Ez bidali dei hori ere **Undo Turn** erabili ondoren. Aurreko komando bat desegingo luke. Parametro-aldaketa edo desegite baten ondoren, sortu berriro eta egiaztatu eragiketa zaharkituta dagoen guztietan.

## 4. Egiaztatu programa bat eta postprozesatu G kodea paneleko berrespenarekin

Aukeratu lehenik makina zuzena eta benetako kontrolagailurako postprozesadorea. Erabili konfigurazioaren eta makinaren orriak ibiltartea, erremintak, erreminta-etxeak, lotura-tresneria, piezaren zero-puntu gordea (work offset) eta mugak ikuskatzeko. Makinaren aldaketek ere onespena behar dute. Ez erabili postprozesadore eroso bat errefusa bat kentzeko soilik.

Paneleko gonbita: “Sortu berriro lana eta egiaztatu programa osoa. Azaldu aurkikuntza bakoitza. Egiaztapena gainditzen badu, proposatu bracket.nc idaztea hautatu dudan postprozesadorearekin. Itxaron nire berrespena.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Egiaztatu programa osoaren **ok** emaitza, **gate** arazoak eta **findings**. Konpondu lehenik blokeatzen duten aurkikuntza guztiak. Hurrengo adibideak Fanuc erabiltzen du, hautatutako makinarekin eta kontrolagailuarekin bat datorrenean bakarrik; bestela, ordeztu zure postprozesadore integratu zuzenaren izenarekin edo .cps fitxategiaren bide-izenarekin.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panelak **Confirmation required**, tresna eta haren argumentuak erakusten ditu. Ikuskatu helburua eta postprozesadorea. **Allow** aukerak eskaera hau baimentzen du; **Deny** aukerak errefusatu egiten du. Postprozesatzeak beti behar du onespena aplikazio zuzenean. Onespenak ez du postprozesatzeko atea saihesten. Eragiketa zaharkitu batek, erremintak piezan nahi gabe egindako ebaketa batek, talka batek edo gainditutako makina-muga batek irteera errefusatzen dute hala ere.

Egiaztatu itzulitako fitxategien bide-izenak. Ikuskatu NC programa G kodearen ikustailean eta probatu makinan lantegiko ohiko prozedurarekin ebaki aurretik. Ikus [Postprozesatzea](@/guide/check-and-post/posting.md).

## Pribatutasuna eta arazoak konpontzea

Hodeiko eskaerek gonbita, tresnen deskribapenak eta elkarrizketa bera eta tresnen emaitzak bidaltzen dizkiote hautatutako hornitzaileari. Modelo batek dokumentuaren xehetasunak irakur ditzake bere tresnen bidez. Erabili hodeiko hornitzaile bat hari bidal diezazkiokezun datuetarako bakarrik. **Attach selection** aukerakoa da, eta zuk aktibatu behar duzu. **Attach screenshot** desgaituta dago, ikuspegi-leihoaren kaptura erabilgarri ez dagoelako. Lineaz kanpoko moduak soilik aplikazio barruko garraioa kontrolatzen du, ez beste programak edo haien sareko jarduera.

| Sintoma | Zer egiaztatu |
|---|---|
| Modelo batek ezin ditu tresnak deitu | CamCraft-ek proposatutako aldaketak erabiltzen ditu tresnarik gabeko Ollama modelo baterako, eta zuk bakoitza berresten duzu. Aukeratu tresnak dituen modelo bat aldaketak zuzenean exekutatzeko. |
| Testuinguru-leiho txiki batek aurreko xehetasunak galtzen ditu | Egin lan txanda laburretan, zeregin bakarrarekin. Eskatu uneko lana berriro eta ikuskatu tresnen erantzunak. Ez jo erantzun osatugabe bat amaitutako ediziotzat. |
| Konexioa ukatu dela dioen errorea edo “could not be reached” (ezin izan da atzitu) | Abiarazi lehenik tokiko exekuzio-ingurunea edo aplikazioaren entzulea. Egiaztatu ostalari eta ataka zehatzak. Paneleko tokiko aurrezarpenek Ollama behar dute 11434 atakan. MCP zubiak aplikazioaren beste ataka bat erabiltzen du, 7777 gida honetan. |
| HTTP 401 edo 403, edo errefusatutako gako bat | Egiaztatu izendatutako ingurune-aldagaia edo gako-sortako kontua, hornitzailerako sarbidea eta modeloaren IDa. Zaharkitutako ingurune-gako batek lehentasuna du gako-sortaren aurretik. Berrabiarazi abiarazte-ingurunea aldatu ondoren. Ez itsatsi gakoa elkarrizketan. |
| “offline-only mode blocks cloud provider” (lineaz kanpo soilik moduak hodeiko hornitzailea blokeatzen du) | Aukeratu tokiko aurrezarpen bat, edo kendu Offline only aukeraren marka hodeia erabili nahi denean bakarrik. |
| Tresna bat errefusatu egiten da | Irakurri adierazten duen arrazoia eta ikuskatu uneko dokumentua. Huts egindako tresna-dei bat ez da edizio arrakastatsu bat. |
| Zuzeneko agente batek ezin du proiektu bat ireki | Ireki zeuk File > Open bidez. Zuzeneko saioek ez dute onartzen dokumentua `open_project` bidez ordeztea. |

Irakurtzeko tresna batzuek, hala nola `list_features` tresnak, `compact` onartzen dute erantzunak txikiak izan daitezen, eta tokiko modeloek oinarrizko tresna-multzo txikiagoa jasotzen dute. Gida honek argitaratu diren kontrol-elementuak, aukerak (flags) eta tresnak deskribatzen ditu.

<a id="first-check"></a>

## Lehen egiaztapena

Kanpoko bezero baten kasuan, ikuskatu lehenik haren CamCraft zerbitzariaren egoera eta tresna-zerrenda. Tresnak zerrendatzeak (`tools/list`) ez du behar modelo-eskaerarik, ezta ordainpeko hornitzaileari deirik ere. Agente-gonbit bat erabiltzen baduzu, haren hornitzaileak elkarrizketa hori fakturatu dezake:

> Erabili CamCraft zerbitzaria soilik. Zerrendatu haren tresnak, eta gero deitu `list_operation_types` tresnari `{}` argumentuarekin. Eman erabilgarri dauden eragiketa-moten berri. Ez inportatu, editatu, sortu, gorde edo postprozesatu ezer.

Arrakasta da tresna-zerrenda ez-huts bat eta eragiketa-motak, parametroak eta balio lehenetsiak dituen emaitza bat lortzea, ez soilik modeloak konektatu dela esatea. Erantsitako moduan, deitu `get_job` tresnari ere, eta alderatu haren konfigurazioa irekitako leihoarekin. Hau irakurtzeko soilik da. Leihorik gabeko moduan, normala da lan independente huts bat izatea. Bi egiaztapenetako batek ere ez du frogatzen mekanizazio-programa bat segurua denik. Hutsegiteetarako, erabili [Konexio-diagnostikoak](@/guide/automate/mcp.md#connection-diagnostics). Aplikazio barruko panelerako, erabili goiko hornitzailearen konfigurazioan dagoen uneko lanaren irakurtzeko soilik den gonbita; kanpoko bezeroaren konfigurazioak ez du AI Chat konfiguratzen.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

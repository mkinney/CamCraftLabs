+++
title = "Az MI használata a CamCraftban"
description = "Állítsa be az AI Chatet vagy egy külső MCP-ügynököt, készítsen CAM-munkát, vonja vissza a módosításokat, és erősítse meg a posztprocesszálást."
weight = 3
aliases = ["guide/ai/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Az alkalmazáson belüli modellhez használja az **AI Chat** panelt, vagy csatlakoztasson egy külső MCP-ügynököt a megnyitott ablakhoz. Mindkettő a dokumentumparancsokat és a biztonsági ellenőrzéseket használja. Az MI válasza javaslat. Mielőtt elfogadna egy programot, vizsgálja meg az eszközkártyáit, a geometriát és a szerszámpályákat.

## Az alkalmazáson belüli panel beállítása

Használja a natív asztali alkalmazást. Nyissa meg: **View > Panels > AI Chat**. Válasszon a **Provider** listából, válasszon modellt a **Choose model** listából, vagy írja be a nevét a **Model** mezőbe, majd írjon a **Prompt** mezőbe. Egy kör indításához válassza a **Send** gombot. A **Cancel** leállítja a további munkát; ezután vizsgálja meg az elkészült eszközkártyákat.

### Felhőszolgáltatók

Az API-kulcs olyan titok, amellyel a CamCraft használhatja az Ön szolgáltatói fiókját. Tartsa titokban, mint egy jelszót. Ne írja be csevegési promptba vagy projektfájlba. A felhőhasználat pénzbe kerülhet, a csevegési előfizetéstől függetlenül.

Válasszon egy felhős **Provider** beállítást, majd válassza a **Set API key...** gombot. Illessze be a kulcsot a jelszómezőbe, és válassza a **Save key** gombot (vagy a mentés nélküli bezáráshoz a **Cancel key entry** gombot). A CamCraft a kulcsot az operációs rendszer kulcstartójában tárolja. A mező mentés, megszakítás vagy szolgáltatóváltás után kiürül. A CamCraft soha nem jeleníti meg a tárolt kulcsot. A cseréjéhez használja újra a **Set API key...** gombot.

Az állapot akkor jelenik meg, amikor szolgáltatót választ. A **Ready (key from keychain)** vagy a **Ready (key from environment; overrides the keychain)** azt jelenti, hogy a CamCraft talált kulcsot. Ez nem bizonyítja, hogy a kulcs működik, vagy hogy a fiókban van kredit. A **No key - Set API key...** azt jelenti, hogy meg kell adnia egy kulcsot. A **Test** le van tiltva, amíg a CamCraft nem talál kulcsot. A **Test** gombbal egy, a kiválasztott modellnek küldött kis kéréssel ellenőrizheti a hozzáférést. A CamCraft eltávolítja a **Model** szövege körüli szóközöket. Ha a **Model** mező üres, a szolgáltató alapértelmezett modellje lesz használva, és ennek az azonosítója jelenik meg a mező súgószövegeként. Az eredmény megnevezi a tesztelt modellt. Ha a teszt után módosítja a **Model** mezőt, az állapot ez lesz: `Model changed. Click Test to test this model.`. A szolgáltatói kulccsal, a számlázással és a költési korlátokkal kapcsolatos hivatkozásokért nyissa meg a panelen az **API key help** elemet. A sikertelen teszt megmutatja az okot (például elutasított kulcs, ismeretlen modell, számlázás, lekérési korlát vagy a hálózat), a modellt és a kiszolgálót, a teendőket és a szolgáltató hibaüzenetét. A kulcs soha nem jelenik meg. Ugyanez a szöveg bekerül az alkalmazásnaplóba is, így hozzáadhatja egy hibajelentéshez. A szolgáltató díjat számíthat fel ezért a kérésért. Felhős teszt előtt törölje a **Offline only** jelölését a **Settings > AI** oldalon. A **Remove** csak a kulcstartóbejegyzést törli. Nem vonja vissza a kulcsot a szolgáltatónál, és nem távolít el környezeti változót.

#### Anthropic-kulcs beszerzése

1. Jelentkezzen be az [Anthropic konzolba](https://platform.claude.com/settings/keys), majd nyissa meg a **Settings > API keys** oldalt.
2. Válassza a **Create key** gombot. Adjon nevet a kulcsnak, például: **CamCraft on my Mac**. Ez segít abban, hogy később egyedül ezt a kulcsot vonja vissza, a többi kulcs érintése nélkül. Ha a konzol ezt kérdezi: **Where does your code run?**, válassza a **Somewhere else - Use an API key** lehetőséget. A többi választás nem ad kulcsot.
3. Azonnal másolja ki a kulcsot. A kulcs így kezdődik: `sk-ant-`, és a konzol csak egyszer jeleníti meg.
4. Illessze be a CamCraftban a **Set API key...** mezőjébe, és mentse el.
5. Tartsa titokban. A visszavonásához törölje ugyanazon az API-kulcsok oldalon.
6. Használat előtt ellenőrizze a [számlázást](https://platform.claude.com/settings/billing) és a [költési korlátokat](https://platform.claude.com/settings/spend-limits). A felhős kérések krediteket használnak fel.

Lásd az Anthropic [API-kulcsra vonatkozó útmutatását](https://platform.claude.com/docs/en/get-api-key).

#### OpenAI-kulcs beszerzése

1. Jelentkezzen be az [OpenAI API-kulcsok oldalán](https://platform.openai.com/api-keys).
2. Hozzon létre egy titkos kulcsot. Adjon neki nevet, például: **CamCraft on my Mac**.
3. Azonnal másolja ki. Mentse el a titkos kulcsot, amikor az oldal megjeleníti.
4. Illessze be a CamCraftban a **Set API key...** mezőjébe, és mentse el.
5. Tartsa titokban. A visszavonásához törölje ugyanazon az API-kulcsok oldalon.
6. Használat előtt ellenőrizze az [API számlázását](https://platform.openai.com/settings/organization/billing/overview) és a [korlátokat](https://platform.openai.com/settings/organization/limits). A ChatGPT-előfizetés nem biztosít API-krediteket.

#### Gemini-kulcs beszerzése

A Gemini alkalmazás előfizetése nem tartalmaz API-kulcsot. Hozza létre a kulcsot a Google AI Studióban a Google-fiókjával.

1. Jelentkezzen be a [Google AI Studióba](https://aistudio.google.com/api-keys).
2. Hozzon létre egy API-kulcsot a Google Cloud-projektjéhez. Adjon neki olyan nevet, amely azonosítja ezt a számítógépet.
3. Másolja ki a kulcsot, és tartsa titokban.
4. Illessze be a CamCraftban a **Set API key...** mezőjébe, és mentse el.
5. A kulcs visszavonásához törölje ugyanazon az API-kulcsok oldalon.
6. Olvassa el a [Gemini API számlázásáról szóló oldalt](https://ai.google.dev/gemini-api/docs/billing). Használat előtt ellenőrizze a projekt számlázását és kvótáit.

#### Környezeti kulcsok és modellválasztás

| Választott szolgáltató | Hitelesítő adat | Alapértelmezett modell | Beállítás |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Az alapértelmezett modell használatához válassza ezt az előbeállítást, vagy válasszon, illetve írjon be egy másik Claude-modellazonosítót a **Model** mezőbe. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | A Responses API-t használja. Olyan modell, amely csak a Chat Completions API-t támogatja, nem használható. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Az alapértelmezett modell használatához válassza ezt az előbeállítást, vagy válasszon, illetve írjon be egy másik Google Gemini-modellazonosítót. |

Felhőszolgáltató használatához törölje a **Offline only** jelölését a **Settings > AI** oldalon. Küldjön egy csak olvasást kérő utasítást: „Olvasd be az aktuális munkát, és mondd meg, melyik felfogás aktív. Ne módosíts semmit.” Ellenőrizze, hogy a visszaadott felfogás egyezik-e a Browser tartalmával.

Az alkalmazás először a nem üres környezeti változót olvassa be, majd az operációs rendszer kulcstartóját. A környezeti kulcs felülírja a tárolt kulcsot, az Ön által mentett új kulcsot is. A tárolt kulcs használatához távolítsa el a változót az alkalmazás indítási környezetéből. Az indítási környezet módosítása után indítsa újra az alkalmazást. A Dockból indított alkalmazás általában nem kapja meg a parancsértelmező (shell) változóit.

A kulcstartó-szolgáltatás neve **camcraft-ai**. A fiókok: **anthropic**, **openai** és **gemini**. A natív tároláshoz macOS rendszeren a Keychain, Windows rendszeren a Credential Manager, Linuxon pedig a freedesktop Secret Service szolgál. Ha a kulcstartó elérése sikertelen, a CamCraft a hibát megnevezve jelzi. A kulcsok nem a CAM-projektben és nem a beállításfájlban tárolódnak.

#### Az operációs rendszer kulcstartójának engedélykérései

A kulcs tárolása utáni első **Send** alkalmával a macOS jelezheti, hogy a CamCraft a **camcraft-ai** bejegyzésben tárolt bizalmas információt szeretné használni. Kérheti a **login** kulcstartó jelszavát. Ez általában a Mac bejelentkezési jelszava. A macOS ablakában írja be, soha ne a CamCraft kulcsmezőjébe. A későbbi olvasások engedélyezéséhez válassza az **Always Allow** gombot. Az **Allow** egyetlen olvasást engedélyez, így a macOS a következő **Send** alkalmával újra kérdezhet. A készenléti ellenőrzés vagy a **Test** is kiválthatja ezt a kérést.

A CamCraft nincs kódaláírással ellátva. Frissítés után a macOS újra kérdezhet, mert az alkalmazás megváltozott. Ez várható.

A Windows a **Credential Manager** tárolóban tárolja a kulcsot. A Windows engedélyt vagy fiókhitelesítést kérhet, vagy kérdés nélkül is engedélyezheti a hozzáférést. A Linux a **Secret Service** szolgáltatást használja, például egy asztali kulcstartót. Az asztali környezet kérheti a kulcstartó feloldását vagy a hozzáférés jóváhagyását. Ha nem érhető el Secret Service, a CamCraft jelzi, hogy a tárolás nem elérhető.

### Ollama és csak offline mód

Telepítse az Ollamát a [letöltési oldalról](https://ollama.com/download), majd indítsa el. Modell telepítéséhez kövesse a [gyors kezdési útmutatót](https://docs.ollama.com/quickstart). Például futtassa a Terminalban a következőt: `ollama pull ornith-1.5:35b`. Olyan modellt válasszon, amely elfér a számítógépe memóriájában.

Az Ollama a http://localhost:11434 címen fut. A panel az OpenAI-kompatibilis végpontját használja a http://localhost:11434/v1 címen. A CamCraft nem indítja el az Ollamát. Előbb indítsa el az Ollama alkalmazást, vagy futtassa a `ollama serve` parancsot. Ha az Ollama alkalmazás ott van a menüsorban, a kiszolgáló már fut. Ha az alkalmazás nem fut, indítsa el a kiszolgálót a `ollama serve` paranccsal. Ellenőrizze a `curl http://localhost:11434/api/version` vagy a `ollama list` paranccsal. Linuxon a `systemctl status ollama` parancs a telepített szolgáltatást ellenőrzi. Az állapotjelzés még a prompt elküldése előtt megnevezi a nem elérhető kiszolgálót vagy a nem telepített modellt. Amíg a kiszolgáló nem érhető el, a CamCraft 5 másodpercenként újra ellenőrzi. A **Test** a **Testing...** feliratot, majd a sikeres vagy sikertelen eredményt jeleníti meg. Ha a kiszolgáló nem érhető el, indítsa el az Ollamát. Ha hiányzik a **Model** mezőben megnevezett modell, telepítse pontosan azt, majd válassza újra a **Test** gombot.

1. Válassza az **Offline local (Ollama)** lehetőséget (vagy a **Local Prompt-JSON**, illetve a **Local Q&A (Read-Only)** lehetőséget).
2. Hagyja üresen a **Model** mezőt (`Automatic: installed tool-capable model`), vagy válasszon egy telepített modellt a **Choose model** listából, vagy írja be a pontos nevét a **Model** mezőbe. Az Ollama könyvtárának böngészéséhez válassza a **Get Ollama models** gombot, a letöltési és telepítési hivatkozásokhoz pedig nyissa meg az **Ollama setup** elemet.
3. Jelölje be a **Offline only** jelölőnégyzetet a **Settings > AI** oldalon. Az AI Chat tartalmaz egy hivatkozást erre.
4. Küldje el a fenti, csak olvasási kérést.

Ha egy helyi előbeállításnál a **Model** mező üres, a **Send** meghívja a `GET /api/tags` végpontot, és a kiszolgáló sorrendjében minden telepített modellt ellenőriz a `POST /api/show` hívással. A CamCraft az első olyan telepített modellt választja, amely támogatja az eszközöket, és közben megtartja a kiválasztott előbeállítás megerősítési módját. A **Model** mezőben kifejezetten megadott név a beírt formában marad, és a program soha nem cseréli le automatikusan. Ha egy modell képességlekérdezése sikertelen, a CamCraft ellenőrzi a többi telepített modellt. A felderítés kérésenként 5 s, összesen pedig 20 s után leáll. Ha a felderítés az összes telepített modellt ellenőrzi, és nem talál eszközhasználatra képes modellt, a CamCraft közli ennek okát, és a `ollama pull ornith-1.5:35b` parancsot javasolja. Ha a teljes időkeret lejár, a program arra kéri, hogy adjon meg egy modellnevet a **Model** mezőben. Ha a modellista lekérése sikertelen, arra kéri, hogy indítsa el az Ollamát, és küldje el újra. Ha egy csevegési kérés az automatikus kiválasztás után sikertelen, a hibaüzenet megnevezi a kiválasztott modellt (`automatic model`).

Állítsa be ezeket a környezeti változókat a `ollama serve` futtatása előtt:

| Változó | Hatás |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Megváltoztatja a portot. A kliensnek a `http://127.0.0.1:11500/v1` címre lenne szüksége. A panelen még nincs végpontmező; a CamCrafthoz tartsa meg az alapértelmezett címet. |
| `OLLAMA_HOST=0.0.0.0:11434` | Elérhetővé teszi a kiszolgálót más számítógépek számára. Az adott hálózaton bárki használhatja. A CamCraft helyi panelje csak a loopback címhez kapcsolódik; távoli GPU-kiszolgálóhoz még nem tud kapcsolódni. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Több kontextushelyet ad az eszközlistának. Akkor használja, ha a számítógépben elegendő memória van. A kis kontextus csonkíthatja az eszközöket. |
| `OLLAMA_KEEP_ALIVE=30m` | Az üzenetek között betöltve tartja a modellt. Így nem kell minden Send alkalmával újra betölteni. |

Az **Offline local (Ollama)** használatakor a CamCraft minden **Send** alkalmával megkérdezi az Ollamától, mire képes a megnevezett modell. Az eszközöket használni képes modell módosítja a projektet. Az eszközök nélküli modell módosításokat javasol, és Ön mindegyiket megerősíti. A csevegésre nem képes modellt a CamCraft elutasítja, és az üzenetben megnevezi. A **Local Prompt-JSON** minden dokumentummódosítás előtt mindig rákérdez. A **Local Q&A (Read-Only)** nem futtat eszközöket, és figyelmeztető sávot jelenít meg. Ez a kettő minden Ollama-modellnél megtartja a saját módját.

A helyi eszközkészlet része a `rename_operation`, a `edit_tool` és a `set_work_material`. Egy helyi modell ezért átnevezhet egy műveletet, szerkeszthet egy szerszámot, és beállíthatja a munkadarab anyagát. Ezeknél az eszközöknél megmaradnak a szokásos ellenőrzések, a megerősítés és a visszavonás.

Az **Offline only** beállítás a **Settings > AI** oldalon található, és az alkalmazás beállításaiban mentődik. Letiltja a felhős előbeállításokat, még mielőtt egy kérés elhagyná az alkalmazást. A HTTP-kliens a kapcsolatot is a loopback végpontokra korlátozza. Külső ügynököt nem konfigurál: annak az ügynöknek a modelljét és hálózati szabályzatát külön állítsa be.

### Egyéb helyi futtatókörnyezetek: jelenlegi korlát

A szolgáltatói programkönyvtár ezeket a végpontokat definiálja:

| Futtatókörnyezet | Végpont | Beállítási korlát a kiadott panelen |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | A futtatókörnyezet alapcíme http://127.0.0.1:8888. A panelen nincs hozzá választható előbeállítás. |
| LM Studio | http://localhost:1234/v1 | A panelen nincs hozzá választható előbeállítás. |
| llama-server | http://127.0.0.1:8080/v1 | A programkönyvtár eszközhívó előbeállítása azt várja, hogy a futtatókörnyezet a **--jinja** kapcsolóval induljon. A panelen nincs hozzá választható előbeállítás. |

A panelen nincs végpontmező. A panel mindhárom helyi lehetősége az Ollamához kapcsolódik. Az Unsloth Studio, az LM Studio vagy a llama-server elindításától a panel még nem kapcsolódik hozzá. Ebben a verzióban ezekhez a futtatókörnyezetekhez nincs támogatott beállítás a panelen. Ha egy kompatibilis külső MCP-ügynök támogatja az Ön futtatókörnyezetét, használja azt. Ezt a kapcsolatot a külső ügynökben konfigurálja. A **--jinja** kapcsoló a llama-serverhez tartozik, nem a CamCrafthoz.

### Mit küld el egy Native csevegési kör

Native módban minden kör elküldi az eszközlistát és egy rövid, három részből álló rendszerpromptot: a közös MCP-szabályokat (a `camcraft-cli mcp prompt` parancs által kiírt szöveget), a csevegés szabályait és egy sort a megnyitott dokumentumról. A csevegési szabályok előírják, hogy a `params` egyetlen lapos objektum, amelyet soha nem szabad a fajta nevébe csomagolni, hogy a `source` értéke `"stock"` vagy a dokumentumból vett modell- vagy profilnév, hogy törlés és hozzáadás helyett a `edit_operation` eszközt kell használni, és hogy törlés előtt meg kell kérdezni Önt. A dokumentumot leíró sor megnevezi a mértékegységeket, a modelleket, a profilokat, a szerszámokat és a műveleteket (a műveleteket a fajtájukkal együtt), mindegyik listában legfeljebb húsz nevet, majd az "and N more (see get_job)" szöveget. A prompt hossza legfeljebb 4,000 (négyezer) karakter, mert minden kéréssel együtt elküldésre kerül. Ezekkel a nevekkel a modellnek kevesebb nevet és paraméterszerkezetet kell kitalálnia. A Prompt-JSON és a Read-Only mód nem változik.

Az **Offline local (Ollama)** esetében egy kör módja a modellhez igazodik. Mielőtt a háttérfolyamat összeállítja az eszközöket tartalmazó adatcsomagot, és amíg az előbeállítás nem rögzít módot, körönként egyszer megkérdezi az Ollamát a modellről: az eszközöket használni képes modell a Native módot kapja, az eszközök nélküli csevegőmodell pedig a Prompt-JSON módot. A lekérdezési hiba leállítja a kört, a csevegésre nem képes modellt pedig a program elutasítja, és az üzenetben megnevezi. A **Local Prompt-JSON** és a **Local Q&A (Read-Only)** megtartja a saját módját, és a lekérdezés soha nem választ csak olvasási módot. A szolgáltatók listájában egy OpenAI-sor szerepel: **OpenAI (ChatGPT models)**.

### Külső MCP-kiszolgálók a beállításokban

A beállításfájl a külső MCP-kiszolgálókat az `externalMcpServers` kulcs alatt sorolhatja fel. Minden bejegyzés tartalmaz egy `id` mezőt (az eszközeinek névtere, így azok neve `<id>__<tool>` alakú), egy `command` mezőt, amely parancsértelmező nélkül, közvetlenül indul el, annak `args` mezőjét, valamint az `enabled` mezőt, amely alapértelmezés szerint ki van kapcsolva; a CamCraft csak az `enabled: true` beállítású bejegyzést indítja el. A CamCraft rendelkezik stdio-klienssel ezekhez, de nincs beállítási oldaluk, és a csevegőpanel még nem használja őket. A gyermekfolyamat megtisztított környezetet kap: csak a nevek egy rövid listája jut át (PATH, HOME, USER, LANG, az ideiglenes mappa és a kijelző, a Windowsos megfelelőikkel együtt), továbbá azok a nevek, amelyeket a bejegyzés a `passEnv` mezőben felsorol. A `passEnv` csak változóneveket tartalmaz, értékeket soha. A program elutasítja azt a parancssort, amely titkos adatot látszik tartalmazni. Egy bejegyzés tartalmazhat `trustedHash`, `allowCloudData` és `allowReadOnlyAuto` mezőt is; a CamCraft tárolja őket, de még nem veszi figyelembe. A CamCraft által elutasított bejegyzés kimarad a CamCraft által használt listából, és erről megjegyzés jelenik meg a beállítások betöltésekor. A fájl változatlanul megőrzi a bejegyzés szövegét, amíg Ön saját maga nem szerkeszti a listát.

## Külső ügynök csatlakoztatása

A telepített végrehajtható fájlok elérési útjait, valamint a Claude Code, a Claude Desktop, a Codex CLI és a Cursor teljes headless vagy csatolt példáit lásd itt: [MCP-kliens beállítása](@/guide/automate/mcp.md#setting-up-an-mcp-client). Az az oldal a konfigurációs fájlokat, az idézőjelek használatát, az újraindításokat és a kapcsolódási hibákat is ismerteti. Más klienseknek, például a Gemini CLI-nek vagy az Antigravity CLI-nek helyi stdio MCP-támogatásra van szükségük; kövesse az aktuális konfigurációs útmutatójukat ugyanezzel a híddal.

Figyelemmel kísérhető feladathoz válassza az **attached** módot. A beállítás elindítja a `camcraft-ui --mcp-port 7777` parancsot, majd a kliens elindítja a `camcraft-cli mcp --connect 127.0.0.1:7777` parancsot a telepített elérési utakkal. Az ügynök osztozik a megnyitott dokumentumon és annak visszavonási előzményein. A headless mód külön dokumentumot tart, nem az ablakban lévőt. Szerkesztés előtt erősítse meg a kapcsolatot az [első ellenőrzéssel](#first-check). Az alkalmazás csak a loopback címen figyel, és egyszerre egy klienst szolgál ki. Másik kliens csatlakoztatása előtt válassza le az elsőt. A tétlen kliens kapcsolata öt perc után megszakad, ha közben nem érkezik teljes kérés.

### Headless szkriptelés

Alkalmazásablak nélküli, független dokumentumhoz regisztrálja ugyanazt a kiszolgálót csak az **mcp** argumentummal, vagy indítsa el így:

```text
camcraft-cli mcp
```

A kiszolgáló a szabványos bemenetről soronként egy JSON-RPC üzenetet olvas. A protokollválaszokat a szabványos kimenetre írja. A szkriptnek a teljes feladat idejére életben kell tartania a folyamatot, sorrendben kell elküldenie a kéréseket, és minden választ ellenőriznie kell, mielőtt egy attól függő kérést elküld.

Inicializálja a munkamenetet, küldje el az inicializálás megtörténtét jelző értesítést, majd kérje le az élő sémát:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Az alábbi példák egyedi `tools/call` kérések. Ezeket rendszerint egy külső ügynök állítja össze Ön helyett. Egy headless szkript közvetlenül is elküldheti őket. A headless módban nincs panelen megjelenő megerősítő kérdés, ezért a szkript kezelőjének kell felügyelnie a fájlok elérési útjait és a posztolást. Ha meg kell tartania a dokumentumot, mentse a projektet, mielőtt a folyamat véget ér.

## Négy kidolgozott CAM-feladat

Ehhez a példához használjon egy sík zsebfenekű STEP-konzolt. Kezdés előtt ellenőrizze a mértékegységeit, a tájolását és a méreteit. A példa előgyártmánya 100 × 60 × 25 mm, XY-ban középre igazítva, Z=0-tól Z=25-ig. Magába kell foglalnia a tényleges alkatrészt. Igazítsa ezeket a méreteket és az MKR-t a saját nyersdarabjához és befogókészülékéhez. A gyakorlathoz használjon új dokumentumot.

Az alábbi JSON-blokkok mindegyike külön kérés. A modell elérési útját, a katalógusnevet és az elemazonosítót cserélje le a saját munkamenetéből származó valós értékekre. A kérések az eszközök argumentumait mutatják be; nem állítják, hogy egy adott konzol, forgácsolószerszám vagy gép biztonságos.

## 1. Modell importálása, valamint felfogás és előgyártmány létrehozása

Panelbe írandó prompt: „Importálja a(z) bracket.step fájlt bracket néven. Hozzon létre egy Top nevű felfogást. Állítson be egy 100 × 60 × 25 mm-es hasáb alakú előgyártmányt. A munkadarab-nullpontot helyezze a felső lapjának közepére. Mutassa meg az eredményt, és álljon meg, mielőtt műveletet adna hozzá.”

Az importálás fájlhozzáférést kér. Ellenőrizze az elérési utat, majd válassza az **Allow** lehetőséget, vagy ha az út hibás, a **Deny** lehetőséget.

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

Ellenőrizze az ablakban az aktív felfogást, a modell elhelyezését, az előgyártmányt és az MKR-t. A deklarált felfogás aktívvá válik. Az előgyártmányra és az MKR-re vonatkozó parancsok erre a felfogásra hatnak. Ha a modell más helyzetben van, az előgyártmány más elhelyezésére vagy más beigazításra van szükség; a hasáb méretei önmagukban nem igazítják be az alkatrészt.

## 2. Zsebmarás a kiválasztott felületen, szerszámpályák generálása és a figyelmeztetések elolvasása

Válassza ki a sík zsebfeneket a nézetablakban. Küldés előtt jelölje be a(z) **Attach selection** jelölőnégyzetet: „Adjon hozzá ezen a felületen egy Pocket floor nevű 2D Pocket műveletet (zsebmarás). Használjon megfelelő szármarót a katalógusból. Generálja le, ellenőrizze, és jelentsen minden figyelmeztetést. Ne posztoljon.”

Olvassa ki a tényleges kijelölést, és tekintse át az elérhető szerszámokat és paramétereket:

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

Olyan forgácsolószerszámhoz használjon valós katalógusnevet, amely elfér a zsebben. A megjelenített **2D Pocket** művelet típusa **Pocket**. A visszaadott műveletlistában ellenőrizze az aktuális paramétereit.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Másolja ki a kijelölt felület **model** és **id** értékét innen: **geometry_picks**. Másik lehetőségként használja a(z) `list_features` megfelelő felületsorát. Cserélje le az alábbi azonosítót; soha ne találgasson. Megjelenített **name** értéket ne másoljon az azonosítómezőbe. Headless módban nincs kijelölés a nézetablakban, ezért használja az elemlistát, és a generálás előtt ellenőrizze a megmunkálni kívánt geometriát.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Olvassa el a **findings** minden bejegyzését: **op**, **move**, **kind**, **message** és **blocks_post**. A programszintű megállapításokhoz nem feltétlenül tartozik művelet vagy mozgás. A sikeresen lefutott eszközhívás nem bizonyítja, hogy a program biztonságos. Oldja meg a blokkoló megállapításokat, és ellenőrizze a generált pályát az alkatrész fölött. Lásd: [Az elutasítások értelmezése](@/guide/reference/refusals.md).

## 3. Paraméter módosítása és a kör visszavonása

Először olvassa el a(z) `get_job` eredményét és a művelettípus paramétersémáját. Jegyezze fel az aktuális előtolást. Egy külön körben a panelen kérje ezt: „Módosítsa a Pocket floor előtolását 300 mm/min értékre. Más módosítást ne végezzen. Közölje a korábbi és az új értéket.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Ellenőrizze az új értéket és az elavult állapotot. A befejezett körnél válassza a(z) **Undo Turn** gombot a kör módosításainak együttes visszaállításához. Ez a gomb csak addig érhető el, amíg a kör szerkesztései az előzmények legutolsó bejegyzései. Egy későbbi kézi szerkesztés letiltja; ne számítson arra, hogy felülírja a későbbi munkát. Olvassa ki újra a feladatot, és győződjön meg arról, hogy az eredeti előtolás állt vissza.

Külső ágens esetén a(z) `undo` az utolsó parancsot vonja vissza, nem egy megnevezett csevegési kört. Ebben az egyetlen szerkesztést tartalmazó példában egy hívás visszaállítja az előtolást:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

A(z) **Undo Turn** használata után ne küldje el ezt a hívást is. Az egy korábbi parancsot vonna vissza. Paramétermódosítás vagy visszavonás után generáljon újra és ellenőrizzen, valahányszor a művelet elavult.

## 4. Program ellenőrzése és G-kód posztolása panelen történő jóváhagyással

Először válassza ki a megfelelő gépet és a tényleges vezérlőhöz való posztprocesszort. A felfogás és a gép oldalain ellenőrizze a mozgástartományt, a szerszámokat, a szerszámtartókat, a befogókészülékeket, a nullponteltolást és a korlátokat. A gép módosításaihoz is jóváhagyás szükséges. Ne használjon egy kényelmes posztprocesszort pusztán azért, hogy egy elutasítást megszüntessen.

Panelbe írandó prompt: „Generálja újra a feladatot, és ellenőrizze a teljes programot. Magyarázzon el minden megállapítást. Ha az ellenőrzés sikeres, javasolja a(z) bracket.nc kiírását az általam kiválasztott posztprocesszorral. Várja meg a jóváhagyásomat.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Ellenőrizze a teljes program **ok** eredményét, a **gate** problémáit és a **findings** bejegyzéseit. Először oldjon meg minden blokkoló megállapítást. A következő példa csak akkor használja a Fanuc posztprocesszort, ha az megfelel a kiválasztott gépnek és vezérlőnek; egyébként cserélje le a megfelelő beépített posztprocesszor nevére vagy egy .cps fájl elérési útjára.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

A panel a következőket jeleníti meg: **Confirmation required**, az eszköz és annak argumentumai. Ellenőrizze a célhelyet és a posztprocesszort. Az **Allow** engedélyezi ezt a kérést; a **Deny** elutasítja. Az élő alkalmazásban a posztoláshoz mindig jóváhagyás szükséges. A jóváhagyás nem kerüli meg a posztolási kaput. Elavult művelet, bemarás, ütközés vagy túllépett gépkorlát esetén a kimenet továbbra is elutasításra kerül.

Ellenőrizze a visszaadott fájlok elérési útját. Vizsgálja meg az NC-programot a G-kód-megjelenítőben, és forgácsolás előtt próbálja be a gépen a műhely szokásos eljárása szerint. Lásd: [Posztolás](@/guide/check-and-post/posting.md).

## Adatvédelem és hibaelhárítás

A felhőbeli kérések elküldik a kiválasztott szolgáltatónak a promptot, az eszközleírásokat, valamint magát a beszélgetést és az eszközök eredményeit. A modell az eszközein keresztül a dokumentum részleteit is elolvashatja. Felhőszolgáltatót csak olyan adatokhoz használjon, amelyeket elküldhet neki. A(z) **Attach selection** csak külön bekapcsolva működik. Az **Attach screenshot** le van tiltva, mert a nézetablak rögzítése nem érhető el. A csak offline mód az alkalmazáson belüli adatátvitelt szabályozza, más programokat és azok hálózati tevékenységét nem.

| Tünet | Mit kell ellenőrizni |
|---|---|
| A modell nem tud eszközöket hívni | Eszközöket nem támogató Ollama-modell esetén a CamCraft javasolt módosításokat használ, és Ön mindegyiket külön hagyja jóvá. Ha közvetlenül szeretné futtatni őket, válasszon eszközöket támogató modellt. |
| A kis kontextusablak miatt elvesznek a korábbi részletek | Dolgozzon rövid körökben, körönként egy feladattal. Kérje le újra az aktuális feladatot, és ellenőrizze az eszközök válaszait. A hiányos választ ne tekintse befejezett szerkesztésnek. |
| Elutasított kapcsolat hibája vagy “could not be reached” (nem sikerült elérni) | Először indítsa el a helyi futtatókörnyezetet vagy az alkalmazás figyelőjét. Ellenőrizze a pontos gépnevet és portot. A panel helyi előbeállításaihoz az Ollama szükséges a 11434 porton. Az MCP-híd az alkalmazás külön portját használja, ebben az útmutatóban ez a 7777. |
| HTTP 401 vagy 403, vagy elutasított kulcs | Ellenőrizze a megnevezett környezeti változót vagy kulcstartófiókot, a szolgáltatóhoz való hozzáférést és a modellazonosítót. Az elavult környezeti kulcs felülbírálja a kulcstartót. Az indítási környezet módosítása után indítsa újra a programot. Ne illessze be a kulcsot a beszélgetésbe. |
| “offline-only mode blocks cloud provider” (a csak offline mód tiltja a felhőszolgáltatót) | Válasszon helyi előbeállítást, vagy ha szándékosan a felhőt használná, kapcsolja ki az Offline only beállítást. |
| Egy eszköz elutasításra kerül | Olvassa el a megadott okot, és ellenőrizze az aktuális dokumentumot. A sikertelen eszközhívás nem sikeres szerkesztés. |
| Az élő ágens nem tud projektet megnyitni | Nyissa meg saját maga a File > Open paranccsal. Az élő munkamenetek elutasítják a dokumentum lecserélését a(z) `open_project` eszközzel. |

Egyes olvasó eszközök, például a(z) `list_features`, elfogadják a(z) `compact` paramétert, hogy a válaszok rövidek maradjanak, a helyi modellek pedig szűkebb alap-eszközkészletet kapnak. Ez az útmutató a már kiadott kezelőelemeket, kapcsolókat és eszközöket írja le.

<a id="first-check"></a>

## Első ellenőrzés

Külső kliens esetén először ellenőrizze benne a CamCraft-kiszolgáló állapotát és eszközlistáját. Az eszközök listázásához (`tools/list`) nincs szükség modellkérésre vagy fizetős szolgáltatóhívásra. Ha ágenspromptot használ, annak szolgáltatója díjat számíthat fel a beszélgetésért:

> Csak a CamCraft-kiszolgálót használja. Listázza az eszközeit, majd hívja meg a(z) `list_operation_types` eszközt ezzel: `{}`. Adja meg az elérhető művelettípusokat. Semmit ne importáljon, szerkesszen, generáljon, mentsen vagy posztoljon.

A siker azt jelenti, hogy nem üres eszközlistát, valamint művelettípusokat, paramétereket és alapértékeket tartalmazó eredményt kap, nem csupán azt, hogy a modell közli: csatlakozott. Csatolt módban hívja meg a(z) `get_job` eszközt is, és hasonlítsa össze a visszaadott felfogást a nyitott ablakkal. Ez csak olvasási művelet. Headless módban az üres, független feladat normális. Egyik ellenőrzés sem bizonyítja, hogy egy megmunkálóprogram biztonságos. Hiba esetén lásd: [Kapcsolatdiagnosztika](@/guide/automate/mcp.md#connection-diagnostics). Az alkalmazáson belüli panelhez a fenti szolgáltatóbeállításnál szereplő, az aktuális feladatot csak olvasó promptot használja; a külső kliens konfigurációja nem állítja be az AI Chat funkciót.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

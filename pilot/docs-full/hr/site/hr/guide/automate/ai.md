+++
title = "Korištenje AI-ja uz CamCraft"
description = "Postavite AI Chat ili vanjskog MCP agenta, izradite CAM posao, poništite izmjene i potvrdite postprocesiranje."
weight = 3
aliases = ["guide/ai/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Koristite **AI Chat** za model unutar aplikacije ili povežite vanjskog MCP agenta s otvorenim prozorom. Oboje koristi naredbe nad dokumentom i sigurnosne provjere. Odgovor AI-ja je prijedlog. Prije nego što prihvatite program, pregledajte njegove kartice naredbi, geometriju i putanje alata.

## Postavljanje ploče u aplikaciji

Koristite izvornu aplikaciju za stolno računalo. Otvorite **View > Panels > AI Chat**. Odaberite **Provider**, izaberite model iz **Choose model** ili upišite njegov naziv u **Model** i upišite tekst u **Prompt**. Odaberite **Send** da biste pokrenuli krug razgovora. **Cancel** zaustavlja daljnji rad; nakon toga pregledajte kartice dovršenih naredbi.

### Pružatelji usluga u oblaku

API ključ je tajni podatak koji CamCraftu omogućuje korištenje vašeg računa kod pružatelja usluge. Čuvajte ga u tajnosti, kao lozinku. Ne stavljajte ga u upit u razgovoru ni u datoteku projekta. Korištenje usluga u oblaku može se naplaćivati, odvojeno od pretplate na razgovor.

Odaberite **Provider** u oblaku, a zatim **Set API key...**. Zalijepite ključ u polje za lozinku i odaberite **Save key** (ili **Cancel key entry** za zatvaranje bez spremanja). CamCraft sprema ključ u privjesak ključeva operacijskog sustava. Polje se briše nakon spremanja, odustajanja ili promjene pružatelja usluge. CamCraft nikada ne prikazuje spremljeni ključ. Da biste ga zamijenili, ponovno upotrijebite **Set API key...**.

Status se pojavljuje kada odaberete pružatelja usluge. **Ready (key from keychain)** ili **Ready (key from environment; overrides the keychain)** znači da je CamCraft pronašao ključ. To ne dokazuje da ključ radi ni da na računu ima kredita. **No key - Set API key...** znači da morate dodati ključ. **Test** ostaje onemogućen dok CamCraft ne pronađe ključ. Odaberite **Test** da biste malim zahtjevom odabranom modelu provjerili pristup. CamCraft uklanja razmake oko teksta u polju **Model**. Ako je polje **Model** prazno, koristi se zadani model pružatelja usluge, a njegov se ID prikazuje kao natuknica u polju. Rezultat navodi model koji je testiran. Ako nakon testa uredite **Model**, status glasi `Model changed. Click Test to test this model.`. Otvorite **API key help** na ploči za poveznice pružatelja usluge o ključevima, naplati i granicama potrošnje. Neuspjeli test prikazuje uzrok (na primjer odbijen ključ, nepoznat model, naplatu, ograničenje učestalosti zahtjeva ili mrežu), model i poslužitelj, što pokušati te tekst pogreške pružatelja usluge. Ključ se nikada ne prikazuje. Isti se tekst upisuje u zapisnik aplikacije, pa ga možete dodati prijavi pogreške. Pružatelj usluge može naplatiti ovaj zahtjev. Prije testa usluge u oblaku isključite **Offline only** u **Settings > AI**. **Remove** briše samo unos u privjesku ključeva. Ne opoziva ključ kod pružatelja usluge i ne uklanja varijablu okruženja.

#### Nabavite Anthropic ključ

1. Prijavite se na [Anthropic konzolu](https://platform.claude.com/settings/keys), a zatim otvorite **Settings > API keys**.
2. Odaberite **Create key**. Dajte mu naziv, na primjer **CamCraft on my Mac**. To vam pomaže da kasnije opozovete samo ovaj ključ. Ako konzola pita **Where does your code run?**, odaberite **Somewhere else - Use an API key**. Ostale mogućnosti ne daju ključ.
3. Odmah kopirajte ključ. Počinje s `sk-ant-`, a konzola ga prikazuje samo jedanput.
4. Zalijepite ga u **Set API key...** u CamCraftu i spremite.
5. Čuvajte ga u tajnosti. Da biste ga opozvali, izbrišite ga na istoj stranici s API ključevima.
6. Prije korištenja provjerite [naplatu](https://platform.claude.com/settings/billing) i [granice potrošnje](https://platform.claude.com/settings/spend-limits). Zahtjevi u oblaku troše kredite.

Pogledajte Anthropicove [upute za API ključ](https://platform.claude.com/docs/en/get-api-key).

#### Nabavite OpenAI ključ

1. Prijavite se na [stranicu OpenAI API ključeva](https://platform.openai.com/api-keys).
2. Izradite tajni ključ. Dajte mu naziv, na primjer **CamCraft on my Mac**.
3. Odmah ga kopirajte. Spremite tajni ključ kada ga stranica prikaže.
4. Zalijepite ga u **Set API key...** u CamCraftu i spremite.
5. Čuvajte ga u tajnosti. Da biste ga opozvali, izbrišite ga na istoj stranici s API ključevima.
6. Prije korištenja provjerite [naplatu za API](https://platform.openai.com/settings/organization/billing/overview) i [granice](https://platform.openai.com/settings/organization/limits). Pretplata na ChatGPT ne daje API kredite.

#### Nabavite Gemini ključ

Pretplata na aplikaciju Gemini ne uključuje API ključ. Izradite ključ u Google AI Studiju sa svojim Google računom.

1. Prijavite se u [Google AI Studio](https://aistudio.google.com/api-keys).
2. Izradite API ključ za svoj Google Cloud projekt. Dajte mu naziv po kojem ćete prepoznati ovo računalo.
3. Kopirajte ključ i čuvajte ga u tajnosti.
4. Zalijepite ga u **Set API key...** u CamCraftu i spremite.
5. Da biste opozvali ključ, izbrišite ga na istoj stranici s API ključevima.
6. Pročitajte [o naplati za Gemini API](https://ai.google.dev/gemini-api/docs/billing). Prije korištenja provjerite naplatu i kvote projekta.

#### Ključevi iz okruženja i odabir modela

| Odabir pružatelja | Vjerodajnica | Zadani model | Postavljanje |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Odaberite ovu unaprijed zadanu postavku da biste koristili zadani model ili u **Model** izaberite ili upišite ID drugog modela Claude. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Koristi Responses API. Model koji podržava samo Chat Completions ne može se koristiti. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Odaberite ovu unaprijed zadanu postavku da biste koristili zadani model ili izaberite ili upišite ID drugog modela Google Gemini. |

Da biste koristili pružatelja usluge u oblaku, isključite **Offline only** u **Settings > AI**. Pošaljite zahtjev samo za čitanje: „Pročitaj trenutačni posao i reci mi koje je stezanje aktivno. Ništa ne mijenjaj.” Provjerite odgovara li vraćeno stezanje onome u pregledniku (Browser).

Aplikacija najprije čita nepraznu varijablu okruženja, a zatim privjesak ključeva operacijskog sustava. Ključ iz okruženja ima prednost pred spremljenim ključem, uključujući zamjenski ključ koji spremite. Da biste koristili spremljeni ključ, uklonite varijablu iz okruženja u kojem se aplikacija pokreće. Nakon promjene tog okruženja ponovno pokrenite aplikaciju. Aplikacija pokrenuta iz Docka obično ne prima varijable iz vaše ljuske.

Naziv usluge u privjesku ključeva je **camcraft-ai**. Računi su **anthropic**, **openai** i **gemini**. Za izvornu pohranu koristi se macOS Keychain, Windows Credential Manager ili freedesktop Secret Service na Linuxu. CamCraft prijavljuje neuspjeli pristup privjesku ključeva i pritom ga imenuje. Ključevi se ne spremaju u CAM projekt ni u datoteku s postavkama.

#### Upiti operacijskog sustava za dopuštenje pristupa privjesku ključeva

Pri prvom odabiru **Send** nakon što spremite ključ, macOS može javiti da CamCraft želi koristiti povjerljive podatke spremljene u **camcraft-ai**. Može zatražiti lozinku privjeska ključeva **login**. To je obično vaša lozinka za prijavu na Mac. Unesite je u upit sustava macOS, nikada u CamCraftovo polje za ključ. Odaberite **Always Allow** da biste dopustili i kasnija čitanja. **Allow** dopušta samo jedno čitanje, pa macOS može ponovno pitati pri sljedećem odabiru **Send**. Ovaj upit mogu izazvati i provjera spremnosti ili **Test**.

CamCraft nije digitalno potpisan (code-signed). Nakon ažuriranja macOS može ponovno pitati jer se aplikacija promijenila. To je očekivano.

Windows sprema ključ u **Credential Manager**. Windows može zatražiti dopuštenje ili provjeru autentičnosti računa, a može i dopustiti pristup bez upita. Linux koristi **Secret Service**, primjerice privjesak ključeva radne površine. Radna površina može tražiti da otključate privjesak ključeva ili odobrite pristup. Ako Secret Service nije dostupan, CamCraft javlja da pohrana nije dostupna.

### Ollama i izvanmrežni način rada

Instalirajte Ollamu sa [stranice za preuzimanje](https://ollama.com/download), a zatim je pokrenite. Slijedite [upute za brzi početak](https://docs.ollama.com/quickstart) da biste instalirali model. Na primjer, pokrenite `ollama pull ornith-1.5:35b` u Terminalu. Odaberite model koji stane u memoriju vašeg računala.

Ollama radi na adresi http://localhost:11434. Ploča koristi njezinu krajnju točku kompatibilnu s OpenAI-jem na adresi http://localhost:11434/v1. CamCraft ne pokreće Ollamu. Najprije pokrenite aplikaciju Ollama ili izvršite `ollama serve`. Ako je aplikacija Ollama u vašoj traci izbornika, poslužitelj već radi. Ako aplikacija nije pokrenuta, pokrenite poslužitelj naredbom `ollama serve`. Provjerite ga naredbom `curl http://localhost:11434/api/version` ili `ollama list`. Na Linuxu `systemctl status ollama` provjerava instaliranu uslugu. Status navodi nedostupan poslužitelj ili neinstaliran model prije nego što pošaljete upit. Dok je poslužitelj nedostupan, CamCraft ga ponovno provjerava svakih 5 seconds. **Test** prikazuje **Testing...**, a zatim rezultat da je provjera uspjela ili nije uspjela. Ako je poslužitelj nedostupan, pokrenite Ollamu. Ako nedostaje točno onaj model koji je naveden u polju **Model**, instalirajte ga, a zatim ponovno odaberite **Test**.

1. Odaberite **Offline local (Ollama)** (ili **Local Prompt-JSON** ili **Local Q&A (Read-Only)**).
2. Ostavite polje **Model** prazno (`Automatic: installed tool-capable model`), ili odaberite instalirani model iz **Choose model**, ili upišite njegov točan naziv u polje **Model**. Odaberite **Get Ollama models** za pregledavanje knjižnice Ollama ili otvorite **Ollama setup** za poveznice za preuzimanje i instalaciju.
3. Označite **Offline only** u **Settings > AI**. AI Chat sadrži poveznicu na tu postavku.
4. Pošaljite gornji zahtjev koji samo čita.

Kada je polje **Model** prazno uz lokalni predložak, **Send** poziva `GET /api/tags` i provjerava svaki instalirani model, redoslijedom kojim ih navodi poslužitelj, pozivom `POST /api/show`. CamCraft odabire prvi instalirani model koji podržava alate, a pritom zadržava način potvrđivanja odabranog predloška. Izričito upisan naziv u polju **Model** ostaje kako je unesen i nikada se ne zamjenjuje automatski. Ako provjera mogućnosti jednog modela ne uspije, CamCraft provjerava preostale instalirane modele. Otkrivanje se zaustavlja na 5 s po zahtjevu i 20 s ukupno. Kada otkrivanje provjeri sve instalirane modele i ne nađe model koji podržava alate, CamCraft javlja razlog i predlaže `ollama pull ornith-1.5:35b`. Ako istekne ukupno dopušteno vrijeme, traži da upišete naziv modela u polje **Model**. Ako zahtjev za popis modela ne uspije, traži da pokrenete Ollamu i ponovno pošaljete. Ako zahtjev za razgovor ne uspije nakon automatskog odabira, pogreška navodi `automatic model` koji je bio odabran.

Prije naredbe `ollama serve` postavite ove varijable okruženja:

| Varijabla | Učinak |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Mijenja port. Klijentu bi trebala adresa `http://127.0.0.1:11500/v1`. Ploča još nema polje za krajnju točku; za CamCraft zadržite zadanu adresu. |
| `OLLAMA_HOST=0.0.0.0:11434` | Izlaže poslužitelj drugim računalima. Svatko na toj mreži može ga koristiti. Lokalna ploča programa CamCraft povezuje se samo na loopback; još se ne može povezati s udaljenim GPU poslužiteljem. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Daje popisu alata više prostora u kontekstu. Koristite je ako računalo ima dovoljno memorije. Mali kontekst može odrezati alate. |
| `OLLAMA_KEEP_ALIVE=30m` | Drži model učitanim između poruka. Time se izbjegava ponovno učitavanje pri svakom Send. |

Uz **Offline local (Ollama)** CamCraft pri svakom **Send** pita Ollamu što navedeni model može raditi. Model koji podržava alate mijenja projekt. Model bez alata predlaže promjene, a vi potvrđujete svaku od njih. Model koji ne može razgovarati odbija se, a poruka navodi njegov naziv. **Local Prompt-JSON** uvijek pita prije svake izmjene dokumenta. **Local Q&A (Read-Only)** ne pokreće alate i prikazuje natpisnu obavijest. Ta dva predloška zadržavaju svoj način rada za svaki model u Ollami.

Lokalni skup alata uključuje `rename_operation`, `edit_tool` i `set_work_material`. Zato lokalni model može preimenovati operaciju, urediti alat i postaviti materijal obratka. Ti alati zadržavaju svoje uobičajene provjere, potvrđivanje i poništavanje.

Postavka **Offline only** nalazi se u **Settings > AI** i sprema se u postavke aplikacije. Ona blokira predloške za oblak prije nego što zahtjev napusti aplikaciju. HTTP klijent također ograničava vezu na loopback krajnje točke. Ne konfigurira vanjskog agenta: model i mrežna pravila tog agenta postavite zasebno.

### Druga lokalna izvršna okruženja: trenutačno ograničenje

Knjižnica pružatelja definira ove krajnje točke:

| Izvršno okruženje | Krajnja točka | Ograničenje postavljanja u isporučenoj ploči |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Osnovna adresa tog izvršnog okruženja je http://127.0.0.1:8888. Na ploči nema predloška koji se može odabrati. |
| LM Studio | http://localhost:1234/v1 | Na ploči nema predloška koji se može odabrati. |
| llama-server | http://127.0.0.1:8080/v1 | Predložak knjižnice za pozivanje alata očekuje da se izvršno okruženje pokrene s **--jinja**. Na ploči nema predloška koji se može odabrati. |

Ploča nema polje za krajnju točku. Sva tri lokalna izbora na ploči povezuju se s Ollamom. Pokretanje programa Unsloth Studio, LM Studio ili llama-server ne povezuje ploču s njim. U ovoj verziji nema podržanog načina postavljanja ploče za ta izvršna okruženja. Koristite kompatibilnog vanjskog MCP agenta ako podržava vaše izvršno okruženje. Tu vezu konfigurirajte u vanjskom agentu. Zastavica **--jinja** pripada programu llama-server, a ne programu CamCraft.

### Što šalje jedan krug razgovora u načinu Native

U načinu Native svaki krug šalje popis alata i kratak sistemski upit od tri dijela: zajednička MCP pravila (tekst koji ispisuje `camcraft-cli mcp prompt`), pravila razgovora i jedan redak o otvorenom dokumentu. Pravila razgovora kažu da je `params` jedan plošni objekt koji se nikada ne omata u naziv vrste, da je `source` ili `"stock"` ili naziv modela ili profila iz dokumenta, da se umjesto brisanja i dodavanja koristi `edit_operation` te da vas se prije brisanja pita. Redak o dokumentu navodi jedinice, modele, profile, alate i operacije (operacije s njihovim vrstama), najviše dvadeset naziva na svakom popisu, a zatim "and N more (see get_job)". Upit je ograničen na 4,000 (četiri tisuće) znakova jer se šalje uz svaki zahtjev. Uz te nazive model manje nagađa nazive i oblike parametara. Načini Prompt-JSON i Read-Only nisu promijenjeni.

Uz **Offline local (Ollama)** način rada pojedinog kruga ovisi o modelu. Prije nego što izradi sadržaj s alatima, i ako predložak ne fiksira način rada, radni proces jednom u svakom krugu pita Ollamu o modelu: model koji podržava alate dobiva Native, a model za razgovor bez alata dobiva Prompt-JSON. Pogreška pri toj provjeri zaustavlja krug, a model koji ne može razgovarati odbija se, a poruka navodi njegov naziv. **Local Prompt-JSON** i **Local Q&A (Read-Only)** zadržavaju svoj način rada, a provjera nikada ne odabire način samo za čitanje. Popis pružatelja ima jedan redak za OpenAI, **OpenAI (ChatGPT models)**.

### Vanjski MCP poslužitelji u postavkama

Datoteka postavki može navesti vanjske MCP poslužitelje u `externalMcpServers`. Svaki unos ima `id` (imenski prostor njegovih alata, koji tada glase `<id>__<tool>`), `command` koja se pokreće izravno, bez ljuske, njezine `args` i `enabled`, koji je prema zadanim postavkama isključen; CamCraft pokreće samo unos s `enabled: true`. CamCraft za njih ima stdio klijent, ali za njih nema stranice s postavkama i ploča za razgovor još ih ne koristi. Podređeni proces dobiva očišćeno okruženje: prolazi samo kratak popis naziva (PATH, HOME, USER, LANG, privremena mapa i zaslon, s njihovim ekvivalentima u sustavu Windows) te nazivi koje unos navodi u `passEnv`. `passEnv` sadrži samo nazive varijabli, nikada vrijednosti. Naredbeni redak za koji se čini da sadrži tajni podatak odbija se. Unos može sadržavati i `trustedHash`, `allowCloudData` i `allowReadOnlyAuto`; CamCraft ih pohranjuje i još ne postupa prema njima. Unos koji CamCraft odbije izostavlja se s popisa koji CamCraft koristi, uz napomenu pri učitavanju postavki. Datoteka zadržava tekst unosa nepromijenjen dok sami ne uredite popis.

## Povezivanje vanjskog agenta

Slijedite [Postavljanje MCP klijenta](@/guide/automate/mcp.md#setting-up-an-mcp-client) za staze instaliranih izvršnih datoteka i potpune primjere bez sučelja (headless) ili s priključivanjem za Claude Code, Claude Desktop, Codex CLI i Cursor. Ta stranica objašnjava i konfiguracijske datoteke, navodnike, ponovno pokretanje i neuspjele veze. Drugi klijenti, kao što su Gemini CLI ili Antigravity CLI, trebaju podršku za lokalni stdio MCP; koristite njihove aktualne upute za konfiguraciju s istim mostom.

Za posao koji možete pratiti odaberite **priključeni** način rada. Pri tom postavljanju pokreće se `camcraft-ui --mcp-port 7777`, a zatim klijent pokreće `camcraft-cli mcp --connect 127.0.0.1:7777` s instaliranim stazama. Agent dijeli otvoreni dokument i njegovu povijest poništavanja. Način bez sučelja (headless) drži zaseban dokument, a ne onaj u prozoru. Prije izmjene potvrdite vezu [prvom provjerom](#first-check). Aplikacija osluškuje samo na loopbacku i poslužuje jednog po jednog klijenta. Prekinite vezu prvog klijenta prije nego što priključite drugog. Neaktivnom klijentu veza se prekida nakon pet minuta bez potpunog zahtjeva.

### Skriptiranje bez sučelja (headless)

Za neovisni dokument bez prozora aplikacije registrirajte isti poslužitelj samo s argumentom **mcp** ili pokrenite:

```text
camcraft-cli mcp
```

Poslužitelj čita sa standardnog ulaza po jednu JSON-RPC poruku u svakom retku. Odgovore protokola zapisuje na standardni izlaz. Skripta mora održavati proces aktivnim tijekom cijelog posla, slati zahtjeve redoslijedom i provjeriti svaki odgovor prije nego što pošalje zahtjev koji o njemu ovisi.

Inicijalizirajte sesiju, pošaljite obavijest initialized, a zatim zatražite aktualnu shemu:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Primjeri u nastavku pojedinačni su zahtjevi `tools/call`. Vanjski agent obično ih šalje umjesto vas. Skripta bez sučelja (headless) može ih slati izravno. Način bez sučelja (headless) nema upit za potvrdu na ploči, pa osoba koja upravlja skriptom mora nadzirati staze datoteka i postprocesiranje. Spremite projekt prije završetka procesa ako trebate zadržati njegov dokument.

## Četiri razrađena CAM zadatka

Za ovaj primjer koristite STEP nosač s ravnim dnom džepa. Prije početka provjerite njegove jedinice, poravnanje i kote. Pripremak iz primjera ima 100 × 60 × 25 mm, centriran je u XY, od Z=0 do Z=25. Mora obuhvatiti vaš stvarni izradak. Prilagodite te kote i WCS svojem pripremku i napravi. Za vježbu koristite novi dokument.

Svaki JSON blok u nastavku zaseban je zahtjev. Putanju modela, naziv iz kataloga i ID značajke zamijenite stvarnim vrijednostima iz svoje sesije. Zahtjevi prikazuju argumente alata; oni ne tvrde da je neki određeni nosač, rezni alat ili stroj siguran.

## 1. Uvezite model te izradite stezanje i pripremak

Upit na ploči: „Uvezi bracket.step pod nazivom bracket. Izradi stezanje s nazivom Top. Postavi pripremak u obliku kvadra 100 puta 60 puta 25 mm. Postavi ishodište obratka u središte njegove gornje strane. Pokaži mi rezultat i stani prije nego što dodaš operaciju.”

Uvoz traži pristup datoteci. Provjerite njezinu putanju i odaberite **Allow**, ili **Deny** ako je pogrešna.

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

U prozoru provjerite aktivno stezanje, položaj modela, pripremak i WCS. Deklarirano stezanje postaje aktivno. Naredbe za pripremak i WCS djeluju na to stezanje. Drukčiji položaj modela zahtijeva drukčiji smještaj ili poravnanje pripremka; same dimenzije kvadra ne poravnavaju izradak.

## 2. Obradite džep na odabranoj plohi, generirajte putanje alata i pročitajte upozorenja

U prikazu modela odaberite ravno dno džepa. Prije slanja označite **Attach selection**: „Dodaj na ovoj plohi operaciju 2D Pocket s nazivom Pocket floor. Upotrijebi prikladno vretenasto glodalo iz kataloga. Generiraj je, provjeri verifikacijom i prijavi svako upozorenje. Nemoj postprocesirati.”

Pročitajte stvarni odabir i pregledajte dostupne alate i parametre:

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

Upotrijebite stvarni naziv iz kataloga za rezni alat koji veličinom odgovara džepu. Prikazana operacija **2D Pocket** koristi vrstu **Pocket**. Njezine trenutačne parametre potvrdite u vraćenom popisu operacija.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopirajte **model** i **id** odabrane plohe iz **geometry_picks**. Umjesto toga možete upotrijebiti odgovarajući redak plohe iz `list_features`. Zamijenite ID u nastavku; nikada ga nemojte pogađati. Nemojte kopirati prikazni **name** u polje ID. U načinu rada bez grafičkog sučelja nema odabira u prikazu modela, pa upotrijebite popis značajki i pregledajte namjeravanu geometriju prije generiranja.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Pročitajte svaki unos u **findings**: **op**, **move**, **kind**, **message** i **blocks_post**. Nalazi na razini programa mogu biti bez operacije ili pomaka. Uspješno dovršen poziv alata ne dokazuje da je program siguran. Riješite nalaze koji blokiraju postprocesiranje i pregledajte cijelu generiranu putanju alata u odnosu na izradak. Pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md).

## 3. Promijenite parametar i poništite potez

Najprije pročitajte `get_job` i shemu parametara te vrste operacije. Zabilježite trenutačni posmak. U zasebnom potezu na ploči zatražite: „Promijeni posmak operacije Pocket floor na 300 mm/min. Ne mijenjaj ništa drugo. Reci mi prethodnu i novu vrijednost.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Provjerite novu vrijednost i status zastarjelosti. Na tom dovršenom potezu odaberite **Undo Turn** da biste sve njegove izmjene vratili odjednom. Taj je gumb dostupan samo dok su izmjene iz tog poteza i dalje posljednji unosi u povijesti. Kasnija ručna izmjena onemogućuje ga; nemojte očekivati da će prepisati kasniji rad. Ponovno pročitajte posao da biste potvrdili izvorni posmak.

Kod vanjskog agenta `undo` poništava posljednju naredbu, a ne određeni imenovani potez razgovora. U ovom primjeru s jednom izmjenom jedan poziv vraća posmak:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Nemojte uz to slati i taj poziv nakon što ste upotrijebili **Undo Turn**. Time biste poništili neku raniju naredbu. Nakon promjene parametra ili poništavanja ponovno generirajte i provedite verifikaciju kad god je operacija zastarjela.

## 4. Provedite verifikaciju programa i postprocesirajte G-kod uz potvrdu na ploči

Najprije odaberite ispravan stroj i postprocesor za stvarnu upravljačku jedinicu. Na stranicama za stezanje i stroj pregledajte hodove, alate, držače alata, naprave, nultočku obratka i granice. Izmjene stroja također zahtijevaju odobrenje. Nemojte upotrijebiti postprocesor koji vam je zgodan samo zato da biste uklonili odbijanje.

Upit na ploči: „Ponovno generiraj posao i provedi verifikaciju cijelog programa. Objasni svaki nalaz. Ako prođe, predloži zapisivanje datoteke bracket.nc s postprocesorom koji sam odabrao. Pričekaj moju potvrdu.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Provjerite rezultat **ok** za cijeli program, probleme u **gate** i **findings**. Najprije riješite sve nalaze koji blokiraju postprocesiranje. Sljedeći primjer koristi Fanuc samo ako on odgovara odabranom stroju i upravljačkoj jedinici; inače ga zamijenite nazivom ispravnog ugrađenog postprocesora ili putanjom do datoteke .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Ploča prikazuje **Confirmation required**, alat i njegove argumente. Provjerite odredište i postprocesor. **Allow** dopušta ovaj zahtjev; **Deny** ga odbija. Postprocesiranje u pokrenutoj aplikaciji uvijek zahtijeva odobrenje. Odobrenje ne zaobilazi provjeru prije postprocesiranja. Zastarjela operacija, neželjeno zarezivanje alata u dio, sudar ili prekoračena granica stroja i dalje dovode do odbijanja izlaza.

Provjerite vraćene putanje datoteka. Pregledajte NC program u pregledniku G-koda i prije rezanja isprobajte ga na stroju prema uobičajenom postupku u radionici. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

## Privatnost i rješavanje problema

Zahtjevi u oblaku odabranom pružatelju usluge šalju upit, opise alata te sam razgovor i rezultate alata. Model putem svojih alata može čitati pojedinosti dokumenta. Pružatelja usluge u oblaku upotrebljavajte samo za podatke koje mu smijete poslati. **Attach selection** uključuje se samo ako to sami odaberete. **Attach screenshot** je onemogućen jer snimanje prikaza modela nije dostupno. Način rada samo izvan mreže (Offline only) upravlja prijenosom podataka iz same aplikacije, a ne drugim programima ni njihovim mrežnim aktivnostima.

| Simptom | Što provjeriti |
|---|---|
| Model ne može pozivati alate | Za Ollama model bez alata CamCraft koristi predložene izmjene i svaku od njih potvrđujete. Odaberite model s alatima da bi se one izvršavale izravno. |
| Mali kontekstni prozor gubi ranije pojedinosti | Radite u kratkim potezima s po jednim zadatkom. Ponovno zatražite trenutačni posao i pregledajte odgovore alata. Nepotpun odgovor nemojte smatrati dovršenom izmjenom. |
| Pogreška o odbijenoj vezi ili “could not be reached” (nije moguće uspostaviti vezu) | Najprije pokrenite lokalno izvršno okruženje ili slušač (listener) aplikacije. Provjerite točno računalo (host) i port. Lokalne unaprijed zadane postavke na ploči trebaju Ollamu na portu 11434. MCP most koristi zaseban port aplikacije, u ovom vodiču 7777. |
| HTTP 401 ili 403, ili odbijen ključ | Provjerite navedenu varijablu okoline ili račun u privjesku ključeva (keychain), pristup pružatelju usluge i ID modela. Zastarjeli ključ u varijabli okoline ima prednost pred privjeskom ključeva. Nakon promjene okruženja za pokretanje ponovno pokrenite aplikaciju. Ključ nemojte lijepiti u razgovor. |
| “offline-only mode blocks cloud provider” (način rada samo izvan mreže blokira pružatelja usluge u oblaku) | Odaberite lokalnu unaprijed zadanu postavku ili, ako namjeravate koristiti oblak, isključite opciju Offline only. |
| Alat je odbijen | Pročitajte razlog koji je naveden i pregledajte trenutačni dokument. Neuspjeli poziv alata nije uspješna izmjena. |
| Agent u pokrenutoj aplikaciji ne može otvoriti projekt | Otvorite ga sami pomoću File > Open. Sesije u pokrenutoj aplikaciji ne dopuštaju zamjenu dokumenta putem `open_project`. |

Neki alati za čitanje, kao što je `list_features`, prihvaćaju `compact` kako bi odgovori ostali kratki, a lokalni modeli dobivaju manji osnovni skup alata. Ovaj vodič opisuje elemente sučelja, zastavice (flags) i alate koji su isporučeni.

<a id="first-check"></a>

## Prva provjera

Kod vanjskog klijenta najprije provjerite status njegova CamCraft poslužitelja i popis alata. Za ispis popisa alata (`tools/list`) nije potreban zahtjev modelu ni plaćeni poziv pružatelju usluge. Ako upotrijebite upit agentu, njegov pružatelj usluge može taj razgovor naplatiti:

> Koristi samo CamCraft poslužitelj. Ispiši njegove alate, zatim pozovi `list_operation_types` s `{}`. Navedi dostupne vrste operacija. Nemoj ništa uvoziti, uređivati, generirati, spremati ni postprocesirati.

Uspjeh znači popis alata koji nije prazan i rezultat s vrstama operacija, parametrima i zadanim vrijednostima, a ne samo to da model kaže da se povezao. U povezanom načinu rada (attached) pozovite i `get_job` te usporedite njegovo stezanje s otvorenim prozorom. Taj poziv samo čita podatke. U načinu rada bez grafičkog sučelja prazan neovisni posao je uobičajen. Nijedna od tih provjera ne dokazuje da je program obrade siguran. U slučaju neuspjeha pogledajte [Dijagnostika veze](@/guide/automate/mcp.md#connection-diagnostics). Za ploču unutar aplikacije upotrijebite upit o trenutačnom poslu, koji samo čita podatke, iz gornjeg odjeljka o postavljanju pružatelja usluge; konfiguracija vanjskog klijenta ne konfigurira AI Chat.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

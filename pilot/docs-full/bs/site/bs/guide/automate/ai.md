+++
title = "Korištenje AI-a s CamCraftom"
description = "Podesite AI Chat ili vanjskog MCP agenta, napravite CAM posao, poništite izmjene i potvrdite postprocesiranje."
weight = 3
aliases = ["guide/ai/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Koristite **AI Chat** za model unutar aplikacije ili povežite vanjskog MCP agenta s otvorenim prozorom. Oba načina koriste komande nad dokumentom i sigurnosne provjere. Odgovor AI-a je prijedlog. Pregledajte njegove kartice softverskih alata, geometriju i putanje alata prije nego što prihvatite program.

## Podešavanje panela u aplikaciji

Koristite izvornu desktop aplikaciju. Otvorite **View > Panels > AI Chat**. Odaberite **Provider**, izaberite model iz **Choose model** ili upišite njegov naziv u **Model**, te upišite tekst u **Prompt**. Odaberite **Send** da započnete krug razgovora. **Cancel** zaustavlja daljnji rad; nakon toga pregledajte kartice dovršenih softverskih alata.

### Dobavljači u oblaku

API ključ je tajni podatak koji CamCraftu omogućava da koristi vaš račun kod dobavljača. Čuvajte ga u tajnosti, kao lozinku. Nemojte ga stavljati u prompt razgovora ni u datoteku projekta. Korištenje usluga u oblaku može koštati, odvojeno od pretplate na chat.

Odaberite **Provider** u oblaku, a zatim odaberite **Set API key...**. Zalijepite ključ u polje za lozinku i odaberite **Save key** (ili **Cancel key entry** da zatvorite bez čuvanja). CamCraft čuva ključ u keychainu operativnog sistema. Polje se briše nakon čuvanja, otkazivanja ili promjene dobavljača. CamCraft nikada ne prikazuje sačuvani ključ. Da biste ga zamijenili, ponovo upotrijebite **Set API key...**.

Status se pojavljuje kada odaberete dobavljača. **Ready (key from keychain)** ili **Ready (key from environment; overrides the keychain)** znači da je CamCraft pronašao ključ. To ne dokazuje da ključ radi ni da na računu ima kredita. **No key - Set API key...** znači da morate dodati ključ. **Test** ostaje onemogućen dok CamCraft ne pronađe ključ. Odaberite **Test** da provjerite pristup malim zahtjevom odabranom modelu. CamCraft uklanja razmake oko teksta u polju **Model**. Ako je polje **Model** prazno, koristi se zadani model dobavljača, a njegov ID prikazuje se kao pomoćni tekst u polju. U rezultatu se navodi model koji je testiran. Ako izmijenite **Model** nakon testa, status glasi `Model changed. Click Test to test this model.`. Otvorite **API key help** u panelu za veze o ključu dobavljača, naplati i ograničenju potrošnje. Neuspjeli test prikazuje uzrok (na primjer odbijen ključ, nepoznat model, naplata, ograničenje učestalosti zahtjeva ili mreža), model i host, šta pokušati i tekst greške dobavljača. Ključ se nikada ne prikazuje. Isti tekst upisuje se u dnevnik aplikacije, pa ga možete dodati u prijavu greške. Dobavljač može naplatiti ovaj zahtjev. Prije testa u oblaku isključite **Offline only** u **Settings > AI**. **Remove** briše samo unos u keychainu. Ne opoziva ključ kod dobavljača niti uklanja varijablu okruženja.

#### Nabavka Anthropic ključa

1. Prijavite se na [Anthropic konzolu](https://platform.claude.com/settings/keys), a zatim otvorite **Settings > API keys**.
2. Odaberite **Create key**. Dajte mu naziv, na primjer **CamCraft on my Mac**. To vam pomaže da kasnije opozovete samo ovaj ključ. Ako konzola pita **Where does your code run?**, odaberite **Somewhere else - Use an API key**. Ostali izbori ne daju ključ.
3. Odmah kopirajte ključ. Počinje s `sk-ant-`, a konzola ga prikazuje samo jednom.
4. Zalijepite ga u **Set API key...** u CamCraftu i sačuvajte ga.
5. Čuvajte ga u tajnosti. Da biste ga opozvali, izbrišite ga na istoj stranici s API ključevima.
6. Prije korištenja provjerite [naplatu](https://platform.claude.com/settings/billing) i [ograničenja potrošnje](https://platform.claude.com/settings/spend-limits). Zahtjevi u oblaku troše kredite.

Pogledajte Anthropicove [upute za API ključ](https://platform.claude.com/docs/en/get-api-key).

#### Nabavka OpenAI ključa

1. Prijavite se na [stranicu OpenAI API ključeva](https://platform.openai.com/api-keys).
2. Kreirajte tajni ključ. Dajte mu naziv, na primjer **CamCraft on my Mac**.
3. Odmah ga kopirajte. Sačuvajte tajni ključ kada ga stranica prikaže.
4. Zalijepite ga u **Set API key...** u CamCraftu i sačuvajte ga.
5. Čuvajte ga u tajnosti. Da biste ga opozvali, izbrišite ga na istoj stranici s API ključevima.
6. Prije korištenja provjerite [naplatu za API](https://platform.openai.com/settings/organization/billing/overview) i [ograničenja](https://platform.openai.com/settings/organization/limits). Pretplata na ChatGPT ne daje API kredite.

#### Nabavka Gemini ključa

Pretplata na aplikaciju Gemini ne uključuje API ključ. Kreirajte ključ u Google AI Studiju pomoću svog Google računa.

1. Prijavite se u [Google AI Studio](https://aistudio.google.com/api-keys).
2. Kreirajte API ključ za svoj Google Cloud projekat. Dajte mu naziv koji označava ovaj računar.
3. Kopirajte ključ i čuvajte ga u tajnosti.
4. Zalijepite ga u **Set API key...** u CamCraftu i sačuvajte ga.
5. Da biste opozvali ključ, izbrišite ga na istoj stranici s API ključevima.
6. Pročitajte [naplatu za Gemini API](https://ai.google.dev/gemini-api/docs/billing). Prije korištenja provjerite naplatu i kvote projekta.

#### Ključevi iz okruženja i odabir modela

| Izbor dobavljača | Pristupni podatak | Zadani model | Podešavanje |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Odaberite ovu unaprijed definiranu postavku da koristite zadani model ili izaberite ili upišite ID drugog Claude modela u **Model**. |
| OpenAI (ChatGPT modeli) | OPENAI_API_KEY | `gpt-6.2-sol` | Koristi Responses API. Model koji podržava samo Chat Completions ne može se koristiti. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Odaberite ovu unaprijed definiranu postavku da koristite zadani model ili izaberite ili upišite ID drugog Google Gemini modela. |

Da biste koristili dobavljača u oblaku, isključite **Offline only** u **Settings > AI**. Pošaljite zahtjev samo za čitanje: “Read the current job and tell me which setup is active. Change nothing.” (Pročitaj trenutni posao i reci mi koje je stezanje aktivno. Ništa ne mijenjaj.) Provjerite da li se vraćeno stezanje podudara s onim u Browseru.

Aplikacija prvo čita varijablu okruženja ako nije prazna, a zatim keychain operativnog sistema. Ključ iz okruženja ima prednost nad sačuvanim ključem, uključujući i zamjenski ključ koji sačuvate. Da biste koristili sačuvani ključ, uklonite varijablu iz okruženja u kojem se aplikacija pokreće. Ponovo pokrenite aplikaciju nakon što promijenite to okruženje. Aplikacija pokrenuta iz Docka obično ne dobija varijable iz vaše ljuske (shell).

Usluga u keychainu je **camcraft-ai**. Računi su **anthropic**, **openai** i **gemini**. Za izvornu pohranu koristi se macOS Keychain, Windows Credential Manager ili freedesktop Secret Service na Linuxu. Kada pristup keychainu ne uspije, CamCraft to prijavljuje i u poruci izričito navodi tu grešku. Ključevi se ne čuvaju u CAM projektu ni u datoteci s postavkama.

#### Upiti operativnog sistema za dozvolu pristupa keychainu

Pri prvom **Send** nakon što sačuvate ključ, macOS može javiti da CamCraft želi koristiti povjerljive podatke sačuvane u **camcraft-ai**. Može zatražiti lozinku za keychain **login**. To je obično vaša lozinka za prijavu na Mac. Unesite je u macOS upit, nikada u CamCraftovo polje za ključ. Odaberite **Always Allow** da dozvolite i kasnija čitanja. **Allow** dozvoljava samo jedno čitanje, pa macOS može ponovo pitati pri sljedećem **Send**. Ovaj upit može izazvati i provjera spremnosti ili **Test**.

CamCraft nije digitalno potpisan. Nakon ažuriranja macOS može ponovo pitati jer se aplikacija promijenila. To je očekivano.

Windows čuva ključ u **Credential Manager**. Windows može zatražiti dozvolu ili provjeru identiteta računa, a može i dozvoliti pristup bez upita. Linux koristi **Secret Service**, kao što je privjesak ključeva radne površine. Radna površina može zatražiti da otključate privjesak ključeva ili odobrite pristup. Ako nijedan Secret Service nije dostupan, CamCraft javlja da pohrana nije dostupna.

### Ollama i način rada samo van mreže

Instalirajte Ollama sa [stranice za preuzimanje](https://ollama.com/download), a zatim ga pokrenite. Slijedite [vodič za brzi početak](https://docs.ollama.com/quickstart) da instalirate model. Na primjer, pokrenite `ollama pull ornith-1.5:35b` u Terminalu. Odaberite model koji odgovara memoriji vašeg računara.

Ollama radi na http://localhost:11434. Panel koristi njenu krajnju tačku (endpoint) kompatibilnu s OpenAI na http://localhost:11434/v1. CamCraft ne pokreće Ollamu. Prvo pokrenite aplikaciju Ollama ili izvršite `ollama serve`. Ako je aplikacija Ollama u traci menija, server već radi. Ako aplikacija nije pokrenuta, pokrenite server naredbom `ollama serve`. Provjerite ga naredbom `curl http://localhost:11434/api/version` ili `ollama list`. Na Linuxu `systemctl status ollama` provjerava instalirani servis. Status imenuje nedostupan server ili model koji nije instaliran prije nego što pošaljete prompt. Dok je server nedostupan, CamCraft ga ponovo provjerava svakih 5 sekundi. **Test** prikazuje **Testing...**, a zatim rezultat da je test prošao ili nije prošao. Pokrenite Ollamu ako je server nedostupan. Ako nedostaje, instalirajte tačno onaj model koji je naveden u polju **Model**, a zatim ponovo odaberite **Test**.

1. Odaberite **Offline local (Ollama)** (ili **Local Prompt-JSON** ili **Local Q&A (Read-Only)**).
2. Ostavite polje **Model** prazno (`Automatic: installed tool-capable model`) ili odaberite instalirani model iz **Choose model**, ili upišite njegovo tačno ime u polje **Model**. Odaberite **Get Ollama models** da pregledate biblioteku Ollama ili otvorite **Ollama setup** za linkove za preuzimanje i instalaciju.
3. Označite **Offline only** u **Settings > AI**. AI Chat ima link do te postavke.
4. Pošaljite gore navedeni zahtjev samo za čitanje.

Kada je polje **Model** prazno kod lokalnog predloška, **Send** poziva `GET /api/tags` i provjerava svaki instalirani model, redoslijedom servera, pomoću `POST /api/show`. CamCraft odabire prvi instalirani model koji podržava alate, a pritom zadržava način potvrđivanja odabranog predloška. Izričito upisano ime u polju **Model** ostaje kako je uneseno i nikada se ne zamjenjuje automatski. Ako provjera mogućnosti jednog modela ne uspije, CamCraft provjerava preostale instalirane modele. Otkrivanje se zaustavlja nakon 5 s po zahtjevu i 20 s ukupno. Kada otkrivanje provjeri sve instalirane modele i ne pronađe model koji može koristiti alate, CamCraft navodi razlog i predlaže `ollama pull ornith-1.5:35b`. Ako istekne ukupno dozvoljeno vrijeme, traži od vas da upišete ime modela u polje **Model**. Ako zahtjev za listu modela ne uspije, traži od vas da pokrenete Ollamu i ponovo pošaljete. Ako zahtjev u razgovoru ne uspije nakon automatskog odabira, greška navodi `automatic model` koji je odabran.

Postavite ove varijable okruženja prije pokretanja `ollama serve`:

| Varijabla | Učinak |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Mijenja port. Klijentu bi tada trebala adresa `http://127.0.0.1:11500/v1`. Panel još nema polje za krajnju tačku (endpoint); za CamCraft zadržite zadanu adresu. |
| `OLLAMA_HOST=0.0.0.0:11434` | Izlaže server drugim računarima. Svako na toj mreži može ga koristiti. Lokalni panel programa CamCraft povezuje se samo na loopback; još se ne može povezati na udaljeni GPU server. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Daje listi alata više prostora u kontekstu. Koristite ovo ako računar ima dovoljno memorije. Mali kontekst može odsjeći dio alata. |
| `OLLAMA_KEEP_ALIVE=30m` | Drži model učitan između poruka. Time se izbjegava ponovno učitavanje pri svakom slanju (Send). |

Uz **Offline local (Ollama)**, CamCraft pri svakom **Send** pita Ollamu šta imenovani model može raditi. Model koji može koristiti alate mijenja projekat. Model koji ne može koristiti alate predlaže izmjene, a vi potvrđujete svaku od njih. Model koji ne može razgovarati se odbija, a poruka navodi njegovo ime. **Local Prompt-JSON** uvijek pita prije svake izmjene dokumenta. **Local Q&A (Read-Only)** ne izvršava nikakve alate i prikazuje traku s obavještenjem. Ova dva zadržavaju svoj način rada za svaki model u Ollami.

Lokalni skup alata uključuje `rename_operation`, `edit_tool` i `set_work_material`. Lokalni model zato može preimenovati operaciju, urediti alat i postaviti materijal obratka. Ovi alati zadržavaju svoje uobičajene provjere, potvrđivanje i poništavanje.

Postavka **Offline only** nalazi se u **Settings > AI** i sprema se u postavke aplikacije. Ona blokira predloške za oblak prije nego što zahtjev napusti aplikaciju. HTTP klijent također ograničava vezu na loopback krajnje tačke. Ona ne konfiguriše vanjskog agenta: model i mrežna pravila tog agenta postavite zasebno.

### Ostala lokalna izvršna okruženja: trenutno ograničenje

Biblioteka pružalaca usluga definiše ove krajnje tačke (endpoints):

| Izvršno okruženje | Krajnja tačka (endpoint) | Ograničenje podešavanja u isporučenom panelu |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Osnovna adresa izvršnog okruženja je http://127.0.0.1:8888. U panelu nema predloška koji se može odabrati. |
| LM Studio | http://localhost:1234/v1 | U panelu nema predloška koji se može odabrati. |
| llama-server | http://127.0.0.1:8080/v1 | Predložak biblioteke za pozivanje alata očekuje da se izvršno okruženje pokrene s **--jinja**. U panelu nema predloška koji se može odabrati. |

Panel nema polje za krajnju tačku (endpoint). Sva tri lokalna izbora u panelu povezuju se na Ollamu. Pokretanje programa Unsloth Studio, LM Studio ili llama-server ne znači da će se panel povezati na njega. U ovoj verziji nema podržanog podešavanja panela za ova izvršna okruženja. Koristite kompatibilnog vanjskog MCP agenta ako on podržava vaše izvršno okruženje. Tu vezu konfigurišite u vanjskom agentu. Opcija **--jinja** pripada programu llama-server, a ne programu CamCraft.

### Šta se šalje u jednom potezu razgovora u načinu Native

U načinu Native svaki potez šalje listu alata i kratki sistemski prompt od tri dijela: zajednička MCP pravila (tekst koji ispisuje `camcraft-cli mcp prompt`), pravila razgovora i jedan red o otvorenom dokumentu. Pravila razgovora kažu da je `params` jedan ravan objekat koji se nikada ne umotava u ime vrste, da je `source` ili `"stock"` ili ime modela ili profila iz dokumenta, da treba koristiti `edit_operation` umjesto brisanja i dodavanja te da vas treba pitati prije brisanja. Red o dokumentu navodi jedinice, modele, profile, alate i operacije (operacije s njihovim vrstama), najviše dvadeset imena u svakoj listi, a zatim "and N more (see get_job)" (i još N drugih, pogledajte get_job). Prompt je ograničen na 4,000 (četiri hiljade) znakova jer se šalje uz svaki zahtjev. Uz ova imena model manje nagađa imena i oblike parametara. Načini Prompt-JSON i Read-Only nisu promijenjeni.

Uz **Offline local (Ollama)** način rada poteza zavisi od modela. Prije nego što sastavi sadržaj s alatima, i dok predložak ne fiksira način rada, radni proces jednom za svaki potez pita Ollamu o modelu: model koji može koristiti alate dobija Native, a model za razgovor koji ne može koristiti alate dobija Prompt-JSON. Greška pri provjeri zaustavlja potez, a model koji ne može razgovarati se odbija, uz poruku koja navodi njegovo ime. **Local Prompt-JSON** i **Local Q&A (Read-Only)** zadržavaju svoj način rada, a provjera nikada ne odabire način samo za čitanje. Lista pružalaca usluga ima jedan red za OpenAI, **OpenAI (ChatGPT models)**.

### Vanjski MCP serveri u postavkama

Datoteka s postavkama može navesti vanjske MCP servere u `externalMcpServers`. Svaki unos ima `id` (imenski prostor njegovih alata, koji se tada čitaju kao `<id>__<tool>`), `command` koji se pokreće direktno bez ljuske, svoje `args` i `enabled`, koje je zadano isključeno; CamCraft pokreće samo unos koji ima `enabled: true`. CamCraft ima stdio klijenta za njih, ali za njih nema stranice s postavkama i panel za razgovor ih još ne koristi. Podređeni proces dobija očišćeno okruženje: prolazi samo kratka lista imena (PATH, HOME, USER, LANG, privremeni folder i ekran, s njihovim ekvivalentima u Windowsu), uz imena koja unos navodi u `passEnv`. `passEnv` sadrži samo imena varijabli, nikada vrijednosti. Komandna linija za koju se čini da nosi tajni podatak se odbija. Unos može sadržavati i `trustedHash`, `allowCloudData` i `allowReadOnlyAuto`; CamCraft ih sprema i još ne postupa prema njima. Unos koji CamCraft odbije izostavlja se iz liste koju CamCraft koristi, uz napomenu pri učitavanju postavki. Datoteka čuva tekst unosa nepromijenjen sve dok sami ne uredite listu.

## Povezivanje vanjskog agenta

Slijedite [Podešavanje MCP klijenta](@/guide/automate/mcp.md#setting-up-an-mcp-client) za putanje instaliranih izvršnih datoteka i potpune primjere u headless ili attached načinu za Claude Code, Claude Desktop, Codex CLI i Cursor. Ta stranica također objašnjava konfiguracijske datoteke, upotrebu navodnika, ponovna pokretanja i greške pri povezivanju. Drugim klijentima, kao što su Gemini CLI ili Antigravity CLI, potrebna je podrška za lokalni stdio MCP; koristite njihova aktuelna uputstva za konfiguraciju s istim mostom.

Odaberite način **attached** za posao koji možete pratiti. Podešavanje pokreće `camcraft-ui --mcp-port 7777`, a zatim klijent pokreće `camcraft-cli mcp --connect 127.0.0.1:7777` s instaliranim putanjama. Agent dijeli otvoreni dokument i njegovu historiju poništavanja. Način headless drži zaseban dokument, a ne onaj u prozoru. Prije izmjene potvrdite vezu pomoću [prve provjere](#first-check). Aplikacija sluša samo na loopbacku i poslužuje samo jednog po jednog klijenta. Odspojite prvog klijenta prije nego što priključite drugog. Neaktivan klijent se odspaja nakon pet minuta bez potpunog zahtjeva.

### Skriptiranje bez prozora (headless)

Za nezavisan dokument bez prozora aplikacije registrujte isti server samo s argumentom **mcp** ili pokrenite:

```text
camcraft-cli mcp
```

Server čita po jednu JSON-RPC poruku u svakom redu sa standardnog ulaza. Odgovore protokola ispisuje na standardni izlaz. Skripta mora održavati proces aktivnim tokom cijelog posla, slati zahtjeve redoslijedom i provjeriti svaki odgovor prije nego što pošalje zahtjev koji od njega zavisi.

Inicijalizirajte sesiju, pošaljite obavještenje initialized, a zatim zatražite aktuelnu šemu:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Primjeri u nastavku su pojedinačni `tools/call` zahtjevi. Vanjski agent ih obično pravi umjesto vas. Headless skripta može ih slati direktno. Način headless nema upit za potvrdu u panelu, pa osoba koja pokreće skriptu mora kontrolisati putanje datoteka i postprocesiranje (posting). Spremite projekat prije nego što se proces završi ako trebate zadržati njegov dokument.

## Četiri razrađena CAM zadatka

Za ovaj primjer koristite STEP nosač s ravnim dnom džepa. Prije početka provjerite njegove jedinice, poravnanje i dimenzije. Pripremak iz primjera ima 100 × 60 × 25 mm, centriran je u XY, od Z=0 do Z=25. Mora obuhvatiti vaš stvarni dio. Prilagodite ove dimenzije i koordinatni sistem obratka svom sirovcu i steznoj napravi. Za vježbu koristite novi dokument.

Svaki JSON blok u nastavku je zaseban zahtjev. Zamijenite putanju modela, naziv iz kataloga i ID elementa stvarnim vrijednostima iz svoje sesije. Zahtjevi prikazuju argumente alata; oni ne tvrde da je određeni nosač, rezni alat ili mašina siguran.

## 1. Uvezite model i kreirajte stezanje i pripremak

Upit u panelu: „Uvezi bracket.step kao bracket. Kreiraj stezanje pod nazivom Top. Postavi kvadarski pripremak 100 puta 60 puta 25 mm. Postavi koordinatni početak obratka u središte njegove gornje strane. Pokaži mi rezultat i stani prije nego što dodaš operaciju.“

Uvoz traži pristup datoteci. Provjerite njenu putanju i odaberite **Allow**, ili **Deny** ako je pogrešna.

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

Provjerite u prozoru aktivno stezanje, položaj modela, pripremak i koordinatni sistem obratka (WCS). Deklarisano stezanje postaje aktivno. Naredbe za pripremak i koordinatni sistem obratka djeluju na to stezanje. Drugačiji položaj modela zahtijeva drugačiji položaj pripremka ili drugačije poravnanje; same dimenzije kvadra ne poravnavaju dio.

## 2. Obradite džep na odabranoj površini, generišite putanje alata i pročitajte upozorenja

Odaberite ravno dno džepa u prikazu modela. Prije slanja uključite **Attach selection**: „Dodaj operaciju 2D Pocket pod nazivom Pocket floor na ovoj površini. Koristi odgovarajuće vretenasto glodalo iz kataloga. Generiši je, verifikuj je i prijavi svako upozorenje. Ne pokreći postprocesor.“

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

Za rezni alat koji odgovara džepu koristite stvarni naziv iz kataloga. Prikazana operacija **2D Pocket** koristi vrstu **Pocket**. Potvrdite njene trenutne parametre u vraćenoj listi operacija.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Kopirajte **model** i **id** odabrane površine iz **geometry_picks**. Umjesto toga možete koristiti odgovarajući red površine iz `list_features`. Zamijenite ID u nastavku; nikada ga ne pogađajte. Ne kopirajte prikazani **name** u polje ID. Način rada bez prozora nema odabir u prikazu modela, zato koristite listu elemenata i prije generisanja pregledajte željenu geometriju.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Pročitajte svaku stavku u **findings**: **op**, **move**, **kind**, **message** i **blocks_post**. Nalazi na nivou programa mogu biti bez operacije ili kretnje. Uspješno izvršen poziv alata ne dokazuje da je program siguran. Riješite nalaze koji blokiraju i pregledajte generisanu putanju preko dijela. Pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

## 3. Promijenite parametar i poništite potez

Prvo pročitajte `get_job` i shemu parametara za tu vrstu operacije. Zabilježite trenutni posmak. U zasebnom potezu u panelu zatražite: „Promijeni posmak operacije Pocket floor na 300 mm/min. Ne pravi nikakve druge izmjene. Reci mi njegovu prethodnu i novu vrijednost.“

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Provjerite novu vrijednost i status zastarjelosti. Odaberite **Undo Turn** na tom završenom potezu da zajedno poništite njegove izmjene. Ovo dugme je dostupno samo dok su izmjene tog poteza posljednje stavke u historiji. Kasnija ručna izmjena ga onemogućava; ne očekujte da će ono prebrisati kasniji rad. Ponovo pročitajte posao da potvrdite prvobitni posmak.

Kod vanjskog agenta `undo` poništava posljednju naredbu, a ne imenovani potez u razgovoru. U ovom primjeru s jednom izmjenom, jedan poziv vraća posmak:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Nemojte dodatno slati taj poziv nakon što ste upotrijebili **Undo Turn**. On bi poništio raniju naredbu. Nakon promjene parametra ili poništavanja ponovo generišite i verifikujte kad god je operacija zastarjela.

## 4. Verifikujte program i postprocesorom ispišite G-code uz potvrdu u panelu

Prvo odaberite ispravnu mašinu i postprocesor za stvarnu upravljačku jedinicu. Na stranicama o stezanju i mašini provjerite hod osa, alate, držače alata, stezne naprave, nultu tačku radnog predmeta i granice. Izmjene mašine također zahtijevaju odobrenje. Nemojte koristiti neki pogodan postprocesor samo da biste uklonili odbijanje.

Upit u panelu: „Ponovo generiši posao i verifikuj cijeli program. Objasni svaki nalaz. Ako prođe, predloži zapisivanje datoteke bracket.nc pomoću postprocesora koji sam odabrao. Sačekaj moju potvrdu.“

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Provjerite rezultat **ok** za cijeli program, probleme **gate** i nalaze **findings**. Prvo riješite sve nalaze koji blokiraju. Sljedeći primjer koristi Fanuc samo ako on odgovara odabranoj mašini i upravljačkoj jedinici; u suprotnom ga zamijenite ispravnim nazivom ugrađenog postprocesora ili putanjom do .cps datoteke.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panel prikazuje **Confirmation required**, alat i njegove argumente. Provjerite odredište i postprocesor. **Allow** dozvoljava ovaj zahtjev; **Deny** ga odbija. Pokretanje postprocesora u aplikaciji s prozorom uvijek zahtijeva odobrenje. Odobrenje ne zaobilazi provjere prije ispisa iz postprocesora. Zastarjela operacija, neželjeno zasijecanje alata u komad, sudar ili prekoračena granica mašine i dalje dovode do odbijanja izlaza.

Provjerite vraćene putanje datoteka. Prije rezanja pregledajte NC program u pregledniku G-code i isprobajte ga na mašini prema uobičajenom postupku u radionici. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

## Privatnost i rješavanje problema

Zahtjevi u oblaku šalju odabranom pružaocu usluge upit, opise alata, sam razgovor i rezultate alata. Model može čitati detalje dokumenta pomoću svojih alata. Pružaoca usluge u oblaku koristite samo za podatke koje mu smijete poslati. **Attach selection** se uključuje po izboru. **Attach screenshot** je onemogućeno jer snimanje prikaza modela nije dostupno. Način rada Offline only upravlja komunikacijom unutar aplikacije, a ne drugim programima niti njihovim mrežnim aktivnostima.

| Simptom | Šta provjeriti |
|---|---|
| Model ne može pozivati alate | CamCraft za Ollama model bez podrške za alate koristi predložene izmjene, a vi potvrđujete svaku od njih. Odaberite model s podrškom za alate da biste ih izvršavali direktno. |
| Mali kontekstni prozor gubi ranije detalje | Radite u kratkim potezima s po jednim zadatkom. Ponovo zatražite trenutni posao i provjerite odgovore alata. Nepotpun odgovor nemojte smatrati završenom izmjenom. |
| Greška odbijene veze ili “could not be reached” (nije moguće uspostaviti vezu) | Prvo pokrenite lokalno izvršno okruženje ili slušač veze u aplikaciji. Provjerite tačan host i port. Lokalne unaprijed zadane postavke u panelu zahtijevaju Ollama na portu 11434. MCP most koristi zaseban port aplikacije, u ovom vodiču 7777. |
| HTTP 401 ili 403, ili odbijen ključ | Provjerite navedenu varijablu okruženja ili račun u privjesku ključeva, pristup pružaocu usluge i ID modela. Zastarjeli ključ u okruženju ima prednost nad privjeskom ključeva. Nakon promjene okruženja za pokretanje ponovo pokrenite aplikaciju. Ne lijepite ključ u razgovor. |
| “offline-only mode blocks cloud provider” (način rada bez mreže blokira pružaoca usluge u oblaku) | Odaberite lokalnu unaprijed zadanu postavku ili, ako namjeravate koristiti oblak, isključite opciju Offline only. |
| Alat je odbijen | Pročitajte razlog koji je naveden za alat i provjerite trenutni dokument. Neuspjeli poziv alata nije uspješna izmjena. |
| Agent u aplikaciji s prozorom ne može otvoriti projekat | Otvorite ga sami pomoću File > Open. Sesije s pokrenutim prozorom odbijaju zamjenu dokumenta putem `open_project`. |

Neki alati za čitanje, kao što je `list_features`, prihvataju `compact` kako bi odgovori bili kratki, a lokalni modeli dobijaju manji osnovni skup alata. Ovaj vodič opisuje kontrole, opcije naredbi i alate koji su već isporučeni.

<a id="first-check"></a>

## Prva provjera

Kod vanjskog klijenta prvo provjerite status njegovog CamCraft servera i listu alata. Za listanje alata (`tools/list`) nije potreban zahtjev modelu niti plaćeni poziv pružaocu usluge. Ako koristite upit agentu, njegov pružalac usluge može naplatiti taj razgovor:

> Koristi samo CamCraft server. Izlistaj njegove alate, a zatim pozovi `list_operation_types` s `{}`. Prijavi dostupne vrste operacija. Ništa ne uvozi, ne uređuj, ne generiši, ne spremaj i ne pokreći postprocesor.

Uspjeh znači neprazna lista alata i rezultat s vrstama operacija, parametrima i zadanim vrijednostima, a ne samo tvrdnja modela da se povezao. U priključenom načinu rada pozovite i `get_job` te uporedite njegovo stezanje s otvorenim prozorom. Ova provjera samo čita. U načinu rada bez prozora prazan nezavisni posao je normalan. Nijedna od ove dvije provjere ne dokazuje da je program za obradu siguran. U slučaju neuspjeha koristite [Dijagnostiku veze](@/guide/automate/mcp.md#connection-diagnostics). Za panel unutar aplikacije koristite upit o trenutnom poslu, koji samo čita, iz gornjeg podešavanja pružaoca usluge; konfiguracija vanjskog klijenta ne konfiguriše AI Chat.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

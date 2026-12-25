> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Upravljajte programima SolidCraft i CamCraft pomoću jednog vanjskog agenta

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Jedan vanjski MCP klijent, kao što je Claude Code, može se u jednom razgovoru povezati s obje desktop aplikacije. SolidCraft izrađuje dio. CamCraft uvozi sačuvanu geometriju i programira njene rezove. Ovo nije ugrađeni AI Chat programa CamCraft koji djeluje kao klijent za SolidCraft.

Ovaj vodič koristi lokalne datoteke i dva vidljiva desktop prozora. Završava se softverskom provjerom. Ne pokreće mašinu i ne utvrđuje sigurnost mašine. Primjeri naredbi provjereni su prema izvornom kodu i pomoći, ali nisu isprobani kao potpuna sesija s dvije aplikacije. Koristite sheme alata svojih instaliranih verzija.

## Povežite oba prozora

Prvo instalirajte obje desktop aplikacije i njihove odgovarajuće CLI alate. Dodajte CLI alate u `PATH` ili u nastavku koristite pune putanje do njihovih izvršnih datoteka. Za ovaj primjer napravite poseban lokalni folder. Folder mora postojati prije pokretanja programa SolidCraft. Svugdje u nastavku zamijenite `/home/USER/cad-cam-demo` njegovom apsolutnom putanjom. Ne dajte agentu pristup cijelom svom korisničkom (home) folderu.

Pokrenite aplikacije u zasebnim terminalima:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Ovo su dva različita loopback porta, a ne HTTP URL adrese. Neka ostanu lokalni; ne prosljeđujte ih na drugi računar i ne izlažite ih javno. SolidCraft čita kontrolni token iz datoteke koju njegova aplikacija zapisuje za taj port. Ne kopirajte token u razgovor ni u konfiguraciju klijenta. Za pakete u izoliranom okruženju (sandbox) i pronalaženje datoteke s tokenom pogledajte njegovu javnu [MCP dokumentaciju](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

Za Claude Code dodajte ove unose u datoteku `.mcp.json` projekta. Sačuvajte sve postojeće unose. Ako je potrebno, zamijenite nazive izvršnih datoteka punim putanjama. U sistemu Windows obrnute kose crte u JSON putanjama pišite kao `\\`.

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

Ponovo pokrenite klijent i odobrite oba unosa servera. Svaki server prema klijentu komunicira protokolom MCP preko stdio. Svaki CLI je most prema prozoru svoje aplikacije. Za drugi MCP klijent koristite njegov format konfiguracije stdio servera s istim naredbama i nizovima argumenata; `.mcp.json` je specifičan za Claude Code. Ne registrujte ove portove kao Streamable HTTP krajnje tačke.

Pomoću popisa alata u klijentu potvrdite obje veze. Od programa SolidCraft zatražite `version {}` i `inspect_design {}`. Od programa CamCraft zatražite `get_job {}`. Prije bilo kakvih izmjena potvrdite da odgovori opisuju željene prozore. Klijent može ispred naziva alata dodati naziv servera. U ovom vodiču **SolidCraft** i **CamCraft** označavaju server; nazivi u kodu su alati koje svaki server objavljuje, bez prefiksa koje dodaje klijent.

Bez `--connect` CamCraft pravi zaseban dokument bez grafičkog sučelja (headless). Njegov prozor neće prikazati te izmjene. Njegov headless server bilježi veze s modelima, ali ne pokreće nadzor datoteka koji ima prozor.

## Primjer: ploča s jednom prolaznom rupom

Koristite prazne dokumente za primjer, a ne postojeći posao. Prije početka sačuvajte sav postojeći rad. Recite agentu:

> Pomoću programa SolidCraft napravi jednu ploču u milimetrima, dimenzija 40 puta 30 puta 10, s jednom prolaznom rupom od 6 mm na X20 Y15. Sačuvaj je lokalno. Uvezi je u CamCraft i pripremi jednu operaciju bušenja na pripremku koji je već na mjeri. Generiši i provjeri, ali ne pokreći postprocesor. Pitaj prije izmjena mašine ili postprocesora. Zaustavi se kod svake greške ili neočekivane dimenzije. Ne šalji snimke ekrana ni CAD podatke pružaocu usluga u oblaku bez mog izričitog dopuštenja.

### 1. Izradite i sačuvajte dio u programu SolidCraft

Provjerite da su jedinice dokumenta u programu SolidCraft milimetri. Pomoću njegovog alata `describe_command` s `{"id":"solid.box"}` i `{"id":"solid.hole"}` provjerite specifikacije instaliranih naredbi. Javna [referenca za modeliranje](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumentuje ove oblike naredbi. Pošaljite svaki red programu **SolidCraft**, navedenim redoslijedom:

| Alat | Argumenti |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kvadar počinje u svom donjem uglu, a ne u središtu. Rupa bez `depth` prolazi kroz cijelo tijelo. Provjerite da postoji jedno konačno tijelo, da su granice od [0,0,0] do [40,30,10] i da rupa prolazi kroz gornje lice. Prije čuvanja pregledajte greške karakteristika (feature). Pri čuvanju datoteke `.sc` ostavite uključenu predmemoriju izvornog modela. Poruku alata o uspjehu ne smatrajte dokazom ispravnosti oblika.

CamCraft čita kontejnere `.sc` i `.solidcraft`, ali samo njihovu konačnu geometriju iz predmemorije. Ne izvršava ponovo parametre, skice ni historiju karakteristika (feature) iz programa SolidCraft. Trenutni čitač zahtijeva:

- jedno konačno B-rep tijelo, a ne više tijela, tijelo u obliku mreže ili instancu sklopa;
- tijelo iz korijena dizajna, a ne tijelo unutar komponente. CamCraft odbija tijelo povezanog dizajna, postavljene kopije ili pomjerene komponente i u poruci ga navodi po imenu. Još ne primjenjuje položaj komponente (#6707).
- jedinice dokumenta `mm`, `cm`, `m`, `in` ili `ft` (u svakoj od njih model ima svoju stvarnu veličinu);
- ispravnu predmemoriju čiji se SHA-256 sažeci (digest) dokumenta i sadržaja podudaraju;
- podržan raspored kontejnera/predmemorije i kodiranje tijela `SCBREP05`.

Trenutni rasporedi predmemorije su `solidcraft-model-cache/8` i `solidcraft-model-cache/10`, s proizvođačem `solidcraft-truck-adapter/4`. Datoteka sačuvana novijom verzijom programa SolidCraft može biti nekompatibilna čak i kada ima ekstenziju `.sc`. Pročitajte poruku o odbijanju; ne zaobilazite odbijanje i ne mijenjajte ekstenziju.

Ako je izvorni uvoz odbijen, u programu **SolidCraft** koristite `export` s `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Zatim tu STEP putanju koristite za uvoz u CamCraft i povezivanje opisano u nastavku. Kada dizajn ima i druga tijela, izvezite samo željeni dio; koristite filter izvoza `bodies` programa SolidCraft sa stvarnim nazivima tijela. STEP služi za predaju geometrije, a ne za prijenos parametara ili historije između aplikacija. STEP kopija dizajna s komponentama (povezani dizajn, postavljena kopija ili pomjerena komponenta) je STEP datoteka sklopa. CamCraft je odbija i u poruci je navodi po imenu kada sklop pomjera, zakreće ili ponavlja neki dio, jer još ne primjenjuje položaje u sklopu (#6707).

### 2. Uvezite i pregledajte vezu u programu CamCraft

Pošaljite ove pozive programu **CamCraft**. Kada se to od vas zatraži, u prozoru dozvolite čitanje samo tačno te datoteke:

| Alat | Argumenti |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Uvoz iz datoteke već povezuje model. U rezultatu `get_job` pregledajte `models[].source`: tu su zabilježeni `path` i `sha256`. Potvrdite dimenzije i orijentaciju u prozoru. Ime koje neki model već koristi ažurira taj model, stoga nemojte ponovo koristiti `Plate` za nepovezan dio.

Da biste izričito povezali postojeći model, u programu **CamCraft** koristite `set_model_link` s `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Time se bilježi trenutni sažetak (digest) datoteke; datoteka se **ne** uvozi. Prije postavljanja veze koristite `import_model` da uskladite geometriju koja se razlikuje. Za prekid praćenja koristite `{"model":"Plate","path":null}` s istim alatom. `set_model_link` se nalazi u registru koji sastavlja `tools.rs::all()`. `LinkWatch` je interna usluga prozora, a ne MCP alat koji se poziva.

### 3. Napravite operaciju bušenja u programu CamCraft

Ovaj primjer počinje s pripremkom koji već ima mjere vanjskog kvadra ploče. Ne izvodi čeonu obradu sirovca niti glodanje njegove vanjske strane. Prvo pregledajte i ručno odobrite odabir mašine iz primjera. To je softverski predložak, a ne potvrđena definicija vaše stvarne mašine.

| Alat | Argumenti |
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

Potvrdite da je `DR-0600` burgija od 6 mm u instaliranom katalogu. Prije generisanja provjerite njenu korisnu dužinu, držač alata, posmake, broj obrtaja vretena, koordinate rupe, dubine, proboj, sirovac i koordinatni sistem obratka. Koordinatni sistem obratka ovdje je u gornjem uglu ploče. `detect_holes` popunjava postojeću operaciju Drill (bušenje), Bore (izbušivanje) ili Thread (navoj); njegov argument je `name` operacije, a ne model. Provjerite da je pronašao tačno željenu rupu. Ne nastavljajte ako je popis rupa prazan ili neočekivan.

Za dio s džepovima umjesto toga: **CamCraft** `detect_pockets` s `{"model":"Plate"}` navodi prepoznate džepove i kanale bez pravljenja operacije. Nakon pregleda pozovite ga s vraćenim `index` elementa (feature) kao `create`, s kompatibilnim alatom dokumenta `tool` i nazivom operacije `name`. Na primjer, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` vrijedi tek nakon što je taj alat dodan i element 0 potvrđen. Ploča s prolaznom rupom ne zahtijeva operaciju džepa. Prepoznavanje koristi geometriju i ne obećava da svaka CAD karakteristika odgovara nekoj CAM operaciji.

### 4. Generišite, provjerite i sačuvajte u programu CamCraft

| Alat | Argumenti |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Pročitajte svaku napomenu generisanja i svaki nalaz provjere. `verify` prijavljuje `ok`, `held_by`, nalaze po operacijama i `gate` na nivou programa. Uspješna MCP razmjena ne znači da je provjera prošla. Zaustavite se kod odbijanja, zastarjele putanje alata, blokirajućeg upozorenja ili kontrole (gate) koja nije prošla. Otklonite uzrok i ponovo provjerite; ne uklanjajte sigurnosnu provjeru da biste dobili prolaz. Odobrite zapisivanje projekta kada se to od vas zatraži. Sačuvani `.cc` projekat držite odvojeno od CAD datoteke.

## Izmijenite CAD datoteku, a da se program ne promijeni neprimjetno

Namjernu izmjenu geometrije u programu SolidCraft sačuvajte na istu `.sc` putanju. Ako koristite rezervni STEP postupak, ponovo izvezite STEP na istu povezanu STEP putanju; samo čuvanje `.sc` ne mijenja tu STEP datoteku.

Dok je CamCraft projekat otvoren u prozoru na radnoj površini, `LinkWatch` provjerava povezane datoteke otprilike jednom u sekundi. Digest provjerava nakon promjene veličine ili vremena izmjene. Novi SHA-256 stavlja u red ponovni uvoz pod istim nazivom modela putem `UpdateModel`. Pogođene operacije postaju **Stale**; ažurira se i pripremak napravljen od tog modela. Ništa se samo od sebe ne generiše ponovo niti šalje kroz postprocesor. Ako izvor nedostaje ili ga nije moguće pročitati, stari model ostaje na mjestu, a problem se prijavljuje. Prije nego što nastavite, sačekajte da se uvoz dovrši i pregledajte stanje modela i operacija pomoću `get_job`.

Nakon izmjene rupe ponovo provjerite izbore elemenata i ponovo pokrenite `detect_holes`. Nakon izmjene džepa ponovo pregledajte `detect_pockets` i provjerite geometriju i dubine njegove operacije. Zatim izričito ponovo generišite i provjerite. CamCraft bez prozora (headless) nema automatsko praćenje: sami ponovite `import_model` s istim nazivom modela. Apsolutne putanje sprječavaju dvosmislenost; veze koje su u prozoru relativne razrješavaju se u odnosu na mapu sačuvanog projekta.

## Izbori lica prate SolidCraft nazive

SolidCraft `.sc` dizajn (format 10 predmemorije modela) čuva SolidCraft naziv svakog lica uz facete modela. Datoteka formata 10 čiji nazivi ne odgovaraju facetama uvozi se kao i ranije, uz jednu napomenu.

Pri ponovnom uvozu modela, izbor lica ili zakrpe (patch) u nekoj operaciji prati svoje lice prema SolidCraft nazivu. Izbor prati lice samo kada nazivi ne ostavljaju nikakvu sumnju: tačno jedno novo lice iste vrste ima iste nazive. To praćenje je dio koraka poništavanja ažuriranja.

Operacija s izborom koji je pratio svoje lice dobija stavku za pregled. Stavka za pregled blokira postprocesiranje dok ne označite operaciju kao pregledanu. Svaki izbor koji ne može pratiti lice navodi se u poruci o ponovnom uvozu i u ključu `picks` rezultata `import_model`. Ponovo izaberite ta lica. Datoteka projekta čuva zapis o izvornim licima modela pod neobaveznim ključem `source_faces`.

## Poništavanje, odobravanje i granice privatnosti

- **Dva steka za poništavanje:** CamCraft `undo {}` mijenja samo historiju programa CamCraft. SolidCraft `undo {}` mijenja samo historiju programa SolidCraft. Razgovor nije distribuirana transakcija. **Undo Turn** u CamCraft AI Chat ne poništava izmjene koje je vanjski klijent napravio u programu SolidCraft. Prije poništavanja pregledajte obje aplikacije; neka osoba je mogla napraviti izmjene između poziva agenta.
- **Datoteke su odvojene:** poništavanje uvoza ne poništava čuvanje u programu SolidCraft. Praćenje u prozoru ne primjenjuje odmah ponovo isti digest te datoteke nakon poništavanja; druga izmjena datoteke može pokrenuti novi uvoz. Izričito sačuvajte vraćenu CAD geometriju ako je to željeno zajedničko stanje.
- **Ručna potvrda:** ostavite uključene kontrole odobravanja u vanjskom klijentu. Zahtijevajte izričitu potvrdu za `post`, `load_machine` i `edit_machine`, uz vidljive tačne argumente. Zaštitna provjera živog CamCraft prozora nikada ne odobrava te pozive automatski. Izmjene datoteka i granica također mogu tražiti potvrdu. Kada se poziv koji podliježe odobravanju izvršava nad živim prozorom, CamCraft otvara dijalog `"Approve <tool>?"` u CamCraft prozoru i odbija poziv dok ga tamo ne odobrite, nakon čega klijent mora ponovo poslati isti poziv s istim argumentima (ako je otvoren drugi CamCraft dijalog, prvo ga zatvorite pa pokušajte ponovo). Server bez prozora (headless) ne pruža ovaj prozorski interfejs za odobravanje; nemojte pretpostavljati da ga pruža. Ovaj vodič ne upućuje nijedan poziv `post`. Prije bilo kojeg kasnijeg postprocesiranja, osoba mora potvrditi mašinu, upravljačku jedinicu, postprocesor, stezanje obratka, alate, nulte tačke radnog predmeta, korekcije alata i izlaznu putanju. Softverska provjera ne može certificirati mašinu.
- **Privatnost u oblaku:** lokalna MCP veza ne čini vanjskog agenta lokalnim. Argumenti i odgovori alata mogu poslati CAD parametre, nazive, dimenzije, putanje datoteka i snimke ekrana pružaocu njegovog modela. Prije korištenja modela u oblaku pribavite izričitu dozvolu za te podatke. U suprotnom koristite istinski lokalnog/vanmrežnog agenta i model. Provjerite mrežne postavke tog klijenta te njegove postavke zapisivanja i zadržavanja podataka. CAD datoteke za primopredaju držite na lokalnom disku; ne lijepite njihove sirove bajtove u razgovor.
- **Zaštita privatnosti se ne nasljeđuje:** postavka `ai_offline_only` unutar aplikacije CamCraft, prekidači za izbor/snimke ekrana i ograničenja odgovora pružaoca ne upravljaju vanjskim klijentom. Nemojte pretpostavljati da on uklanja blokove sa slikama ili provodi predloženu politiku za oblak po serveru. Onemogućite alate koji vraćaju slike u vanjskom klijentu, osim ako su odobreni. Pregledajte i pozive koji samo čitaju: čitanje dizajna može ga otkriti čak i kada se nijedna datoteka ne mijenja.

## Izvori i dodatna literatura

CamCraft ugovori provjereni na `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registar alata i sheme](../../crates/app/src/mcp/tools.rs), njegov [alat za povezivanje modela](../../crates/app/src/mcp/model_link_tools.rs) i [generisana referenca alata](../agents/mcp-tools.md).
- [CLI most](../../crates/app/src/mcp/bridge.rs), [opcije pokretanja](start-options.md) i [zaštitna provjera odobravanja uživo](../../crates/app/src/mcp/live.rs).
- [Izvorni SolidCraft čitač](../../crates/kernel/src/solidcraft/mod.rs), [ograničenja predmemorije](../../crates/kernel/src/solidcraft/cache.rs) i [praćenje veza u prozoru](../../crates/ui/src/model_link_watch.rs).

Javna SolidCraft MCP dokumentacija i referenca za modeliranje povezane su gore na `69ac4646de58dc64befd804157e95120a1622803`. Pročitajte ih radi izmjena u instaliranoj verziji. To su reference interfejsa, a ne dokaz da je ovaj vodič izveden na obje aplikacije.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

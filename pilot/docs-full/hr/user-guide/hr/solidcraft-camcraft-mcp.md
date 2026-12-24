> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Upravljanje programima SolidCraft i CamCraft pomoću jednog vanjskog agenta

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Jedan vanjski MCP klijent, kao što je Claude Code, može se u jednom razgovoru povezati s obje aplikacije za računalo. SolidCraft izrađuje dio. CamCraft uvozi spremljenu geometriju i programira njezine rezove. To nije CamCraftov ugrađeni AI Chat koji djeluje kao SolidCraftov klijent.

Ovaj vodič koristi lokalne datoteke i dva vidljiva prozora na radnoj površini. Završava softverskom provjerom. Ne pokreće stroj i ne utvrđuje sigurnost stroja. Primjeri naredbi provjereni su prema izvornom kodu i pomoći, ali nisu isprobani kao cjelovita sesija s obje aplikacije. Koristite sheme alata svojih instaliranih verzija.

## Povezivanje obaju prozora

Najprije instalirajte obje aplikacije za računalo i njihove odgovarajuće CLI alate. Dodajte CLI alate u `PATH` ili u nastavku koristite njihove pune putanje do izvršnih datoteka. Za ovaj primjer napravite zasebnu lokalnu mapu. Mapa mora postojati prije pokretanja SolidCrafta. Svugdje u nastavku zamijenite `/home/USER/cad-cam-demo` njezinom apsolutnom putanjom. Nemojte agentu dati pristup cijeloj svojoj početnoj mapi.

Pokrenite aplikacije u zasebnim terminalima:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

To su dva različita loopback priključka, a ne HTTP URL-ovi. Neka ostanu lokalni; nemojte ih prosljeđivati na drugo računalo ni javno izlagati. SolidCraft čita token za upravljanje iz datoteke koju njegova aplikacija zapisuje za taj priključak. Nemojte kopirati token u razgovor ni u konfiguraciju klijenta. Za pakete u izoliranom okruženju (sandbox) i pronalaženje datoteke s tokenom pogledajte njegovu javnu [MCP dokumentaciju](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md).

Za Claude Code spojite ove unose u projektnu datoteku `.mcp.json`. Sačuvajte sve postojeće unose. Po potrebi zamijenite nazive izvršnih datoteka punim putanjama. U sustavu Windows obrnute kose crte u JSON putanjama zapišite kao `\\`.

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

Ponovno pokrenite klijent i odobrite dva unosa poslužitelja. Svaki poslužitelj okrenut klijentu komunicira protokolom MCP preko stdio. Svaki CLI premošćuje vezu do prozora svoje aplikacije. Za drugi MCP klijent upotrijebite njegov format konfiguracije stdio poslužitelja s istim naredbama i poljima argumenata; `.mcp.json` je specifičan za Claude Code. Nemojte registrirati ove priključke kao Streamable HTTP krajnje točke.

Popisom alata u klijentu potvrdite obje veze. Od SolidCrafta zatražite `version {}` i `inspect_design {}`. Od CamCrafta zatražite `get_job {}`. Prije bilo kakvih izmjena potvrdite da odgovori opisuju željene prozore. Klijent ispred naziva alata može dodati naziv poslužitelja. U ovom vodiču **SolidCraft** i **CamCraft** označavaju poslužitelj; nazivi napisani kao kôd alati su koje svaki poslužitelj objavljuje, bez prefiksa specifičnih za klijent.

Bez `--connect` CamCraft stvara zaseban dokument bez grafičkog sučelja (headless). Njegov prozor neće prikazati te izmjene. Njegov headless poslužitelj bilježi veze na modele, ali ne pokreće nadzor datoteka koji radi u prozoru.

## Primjer: ploča s jednom prolaznom rupom

Koristite prazne dokumente za primjer, a ne postojeći posao. Prije početka spremite sav postojeći rad. Recite agentu:

> U SolidCraftu izradi jednu ploču u milimetrima, 40 puta 30 puta 10, s jednom prolaznom rupom od 6 mm na X20 Y15. Spremi je lokalno. Uvezi je u CamCraft i pripremi jednu operaciju bušenja na pripremku unaprijed zadanih mjera. Generiraj i provjeri, ali nemoj pokretati postprocesor. Pitaj prije promjena stroja ili postprocesora. Zaustavi se kod svake pogreške ili neočekivane kote. Nemoj slati snimke zaslona ni CAD podatke pružatelju usluga u oblaku bez mog izričitog dopuštenja.

### 1. Izrada i spremanje dijela u SolidCraftu

Provjerite da su jedinice SolidCraftova dokumenta milimetri. Njegovim alatom `describe_command` uz `{"id":"solid.box"}` i `{"id":"solid.hole"}` provjerite specifikacije instaliranih naredbi. Javna [referenca za modeliranje](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumentira oblike tih naredbi. Pošaljite svaki redak u **SolidCraft**, ovim redoslijedom:

| Alat | Argumenti |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Kvadar počinje u svojem donjem kutu, a ne u središtu. Rupa bez `depth` prolazi kroz sve. Provjerite da postoji jedno konačno tijelo, da su mu granice od [0,0,0] do [40,30,10] i da rupa prolazi kroz gornju plohu. Prije spremanja pregledajte pogreške značajki. Pri spremanju datoteke `.sc` neka predmemorija nativnog modela ostane uključena. Poruku alata o uspjehu nemojte smatrati dokazom oblika.

CamCraft čita spremnike `.sc` i `.solidcraft`, ali samo njihovu predmemoriranu konačnu geometriju. Ne izvodi ponovno SolidCraftove parametre, skice ni povijest značajki. Trenutačni čitač zahtijeva:

- jedno konačno B-rep tijelo, a ne više tijela, tijelo od mreže ili instancu sklopa;
- tijelo u korijenu dizajna, a ne tijelo u komponenti. CamCraft odbija tijelo povezanog dizajna, postavljene kopije ili pomaknute komponente i pritom ga navodi po imenu. Još ne primjenjuje položaj komponente (#6707).
- jedinice dokumenta `mm`, `cm`, `m`, `in` ili `ft` (u svakoj od njih model ima svoju stvarnu veličinu);
- valjanu predmemoriju u kojoj se SHA-256 sažeci dokumenta i korisnog sadržaja (payload) podudaraju;
- podržanu strukturu spremnika i predmemorije te kodiranje tijela `SCBREP05`.

Trenutačne strukture predmemorije su `solidcraft-model-cache/8` i `solidcraft-model-cache/10`, s proizvođačem `solidcraft-truck-adapter/4`. Datoteka spremljena u novijem SolidCraftu može biti nekompatibilna čak i kada joj je nastavak `.sc`. Pročitajte poruku o odbijanju; nemojte je zaobilaziti ni mijenjati nastavak.

Ako je nativni uvoz odbijen, u **SolidCraft** upotrijebite `export` uz `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Zatim tu STEP putanju upotrijebite za uvoz u CamCraft i povezivanje u nastavku. Kada dizajn ima i druga tijela, izvezite samo željeni dio; upotrijebite SolidCraftov filtar izvoza `bodies` sa stvarnim nazivima tijela. STEP je prijenos geometrije, a ne prijenos parametara ili povijesti među aplikacijama. STEP kopija dizajna s komponentama (povezani dizajn, postavljena kopija ili pomaknuta komponenta) jest STEP datoteka sklopa. CamCraft je odbija i navodi po imenu kada sklop pomiče, zakreće ili ponavlja neki dio jer još ne primjenjuje položaje u sklopu (#6707).

### 2. Uvoz i pregled veze u CamCraftu

Pošaljite ove pozive u **CamCraft**. Kada se u prozoru pojavi upit, dopustite čitanje točno te datoteke:

| Alat | Argumenti |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Uvozom iz datoteke model se već povezuje. U odgovoru na `get_job` pregledajte `models[].source`: ondje su zabilježeni `path` i `sha256`. U prozoru potvrdite kote i orijentaciju. Naziv koji neki model već koristi ažurira taj model, stoga nemojte ponovno upotrijebiti `Plate` za neki drugi dio koji s tim modelom nema nikakve veze.

Za izričito povezivanje postojećeg modela u **CamCraft** upotrijebite `set_model_link` uz `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Time se bilježi trenutačni sažetak datoteke; datoteka se **ne** uvozi. Ako je geometrija drukčija, prije postavljanja veze sinkronizirajte je pomoću `import_model`. Za prekid nadzora upotrijebite `{"model":"Plate","path":null}` s istim alatom. `set_model_link` nalazi se u registru koji sastavlja `tools.rs::all()`. `LinkWatch` je interni servis prozora, a ne MCP alat koji se poziva.

### 3. Izrada operacije bušenja u CamCraftu

Ovaj primjer počinje s pripremkom koji već ima mjere vanjskog kvadra ploče. Ne obrađuje pripremak čeonim glodanjem i ne glođe njegovu vanjštinu. Najprije pregledajte i ručno odobrite odabir stroja za primjer. To je softverski predložak, a ne potvrđena definicija vašeg fizičkog stroja.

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

Potvrdite da je `DR-0600` svrdlo od 6 mm u instaliranom katalogu. Prije generiranja provjerite njegovu korisnu duljinu, držač alata, posmake, broj okretaja, koordinate rupa, dubine, proboj, pripremak i WCS. WCS je ovdje gornji kut ploče. `detect_holes` popunjava postojeću operaciju bušenja, obrade provrta ili izrade navoja; njegov je argument `name` operacije, a ne model. Provjerite da je pronašao točno željenu rupu. Nemojte nastaviti ako je popis rupa prazan ili neočekivan.

Za dio s džepovima umjesto toga u **CamCraft** `detect_pockets` uz `{"model":"Plate"}` ispisuje prepoznate džepove i utore bez stvaranja operacije. Nakon pregleda pozovite ga s vraćenim `index` značajke kao `create`, s kompatibilnim `tool` iz dokumenta i s `name` operacije. Na primjer, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` vrijedi tek nakon što se taj alat doda i značajka 0 potvrdi. Ploča s prolaznom rupom ne zahtijeva operaciju obrade džepa. Prepoznavanje se temelji na geometriji i ne jamči da svaka CAD značajka odgovara nekoj CAM operaciji.

### 4. Generiranje, verifikacija i spremanje u CamCraftu

| Alat | Argumenti |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Pročitajte svaku napomenu o generiranju i svaki nalaz verifikacije. `verify` javlja `ok`, `held_by`, nalaze po operacijama i `gate` na razini programa. Uspješna MCP razmjena ne znači da je verifikacija prošla. Zaustavite se kod odbijanja, zastarjele putanje alata, upozorenja koje blokira ili neprolaska kontrolne točke (gate). Otklonite uzrok i ponovite verifikaciju; nemojte uklanjati sigurnosnu provjeru da biste prošli. Kada se pojavi upit, odobrite zapisivanje projekta. Spremljeni projekt `.cc` držite odvojeno od CAD datoteke.

## Izmjena CAD datoteke bez neprimjetne promjene programa

Namjernu izmjenu geometrije u SolidCraftu spremite na istu putanju datoteke `.sc`. Ako koristite zamjenski postupak sa STEP-om, ponovno izvezite STEP na istu povezanu STEP putanju; samo spremanje datoteke `.sc` ne mijenja tu STEP datoteku.

Dok je projekt CamCrafta otvoren u prozoru na radnoj površini, `LinkWatch` otprilike jednom u sekundi provjerava povezane datoteke. Sažetak datoteke (digest) provjerava nakon promjene veličine ili vremena izmjene. Novi SHA-256 putem `UpdateModel` stavlja u red ponovni uvoz pod istim nazivom modela. Zahvaćene operacije postaju **Stale**; ažurira se i pripremak izrađen iz tog modela. Ništa se samo od sebe ne generira ponovno niti postprocesira. Ako izvor nedostaje ili se ne može pročitati, stari model ostaje na mjestu, a problem se prijavljuje. Prije nastavka pričekajte da uvoz završi i pregledajte stanje modela i operacija pomoću `get_job`.

Nakon izmjene provrta ponovno provjerite odabire značajki i ponovno pokrenite `detect_holes`. Nakon izmjene džepa ponovno pregledajte `detect_pockets` i provjerite geometriju i dubine njegove operacije. Zatim izričito ponovno generirajte i provjerite. CamCraft bez grafičkog sučelja (headless) nema automatsko nadziranje datoteka: sami ponovite `import_model` s istim nazivom modela. Apsolutne putanje sprječavaju dvosmislenost; relativne veze u prozoru razrješavaju se u odnosu na mapu spremljenog projekta.

## Odabiri ploha prate nazive iz SolidCrafta

SolidCraftov dizajn `.sc` (format predmemorije modela 10) uz facete modela čuva i SolidCraftov naziv svake plohe. Datoteka formata 10 čiji nazivi ne odgovaraju facetama uvozi se kao i prije, uz jednu napomenu.

Pri ponovnom uvozu modela odabir plohe ili zakrpe (patch) u operaciji prati svoju plohu prema nazivu iz SolidCrafta. Odabir prati plohu samo kada nazivi ne ostavljaju dvojbe: točno jedna nova ploha iste vrste ima iste nazive. To praćenje dio je koraka poništavanja tog ažuriranja.

Operacija s odabirom koji je slijedio plohu dobiva redak za pregled. Redak za pregled blokira postprocesiranje sve dok operaciju ne označite pregledanom. Svaki odabir koji ne može slijediti plohu navodi se u poruci o ponovnom uvozu i u ključu `picks` rezultata `import_model`. Ponovno odaberite te plohe. Datoteka projekta sprema zapis o izvornim plohama modela pod neobveznim ključem `source_faces`.

## Poništavanje, odobravanje i ograde privatnosti

- **Dva niza poništavanja:** CamCraftov `undo {}` mijenja samo povijest CamCrafta. SolidCraftov `undo {}` mijenja samo povijest SolidCrafta. Razgovor nije distribuirana transakcija. Naredba **Undo Turn** u CamCraftovu AI Chatu ne poništava izmjene koje je vanjski klijent napravio u SolidCraftu. Prije poništavanja pregledajte obje aplikacije; čovjek je mogao napraviti izmjene između poziva agenta.
- **Datoteke su odvojene:** poništavanje uvoza ne poništava spremanje u SolidCraftu. Nadzornik datoteka u prozoru nakon poništavanja ne primjenjuje odmah ponovno isti sažetak (digest) datoteke; nova promjena datoteke može pokrenuti novi uvoz. Ako je to željeno zajedničko stanje, izričito spremite vraćenu CAD geometriju.
- **Ručna potvrda:** ostavite uključeno traženje odobrenja u vanjskom klijentu. Zahtijevajte izričitu potvrdu za `post`, `load_machine` i `edit_machine`, uz vidljive točne argumente. CamCraftova provjera odobrenja u aktivnom prozoru nikada automatski ne odobrava te pozive. Potvrdu mogu tražiti i promjene datoteka i granica. Kada se poziv koji zahtijeva odobrenje izvodi nad aktivnim prozorom, CamCraft u svom prozoru otvara dijalog `"Approve <tool>?"` i odbija poziv dok ga ondje ne odobrite, nakon čega klijent mora ponovno poslati isti poziv s istim argumentima (ako je otvoren neki drugi dijalog CamCrafta, prvo ga zatvorite i pokušajte ponovno). Poslužitelj bez grafičkog sučelja (headless) ne pruža to sučelje za odobravanje u prozoru; nemojte pretpostaviti da ga pruža. U ovom vodiču nema poziva `post`. Prije svakog kasnijeg postprocesiranja čovjek mora potvrditi stroj, upravljačku jedinicu, postprocesor, stezni pribor, alate, nultočke obratka i korekcije alata te izlaznu putanju. Programska provjera ne može certificirati stroj.
- **Privatnost u oblaku:** lokalna MCP veza ne čini vanjskog agenta lokalnim. Argumenti i odgovori alata mogu pružatelju njegova modela poslati CAD parametre, nazive, kote, putanje datoteka i snimke zaslona. Prije korištenja modela u oblaku pribavite izričito dopuštenje za te podatke. U protivnom upotrijebite doista lokalnog/izvanmrežnog agenta i model. Provjerite vlastite mrežne postavke tog klijenta te njegove postavke zapisivanja i zadržavanja podataka. CAD datoteke za razmjenu držite na lokalnom disku; nemojte njihove neobrađene bajtove lijepiti u razgovor.
- **Zaštita privatnosti se ne nasljeđuje:** postavka `ai_offline_only` unutar CamCrafta, prekidači za odabir i snimke zaslona te ograničenja odgovora prema pružatelju ne upravljaju vanjskim klijentom. Nemojte pretpostaviti da on uklanja blokove sa slikama ili provodi predloženo pravilo za oblak po poslužitelju. U vanjskom klijentu onemogućite alate koji vraćaju slike, osim ako su odobreni. Pregledajte i pozive koji samo čitaju: čitanje dizajna može ga otkriti čak i kada se nijedna datoteka ne mijenja.

## Izvori i dodatna literatura

Ugovori sučelja CamCrafta provjereni na `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Registar i sheme softverskih alata](../../crates/app/src/mcp/tools.rs), njegov [softverski alat za veze modela](../../crates/app/src/mcp/model_link_tools.rs) i [generirani priručnik za softverske alate](../agents/mcp-tools.md).
- [CLI most](../../crates/app/src/mcp/bridge.rs), [opcije pokretanja](start-options.md) i [provjera odobrenja u aktivnom prozoru](../../crates/app/src/mcp/live.rs).
- [Izvorni čitač SolidCrafta](../../crates/kernel/src/solidcraft/mod.rs), [ograničenja predmemorije](../../crates/kernel/src/solidcraft/cache.rs) i [nadzornik veza u prozoru](../../crates/ui/src/model_link_watch.rs).

Javna MCP dokumentacija SolidCrafta i priručnik za modeliranje povezani su gore na `69ac4646de58dc64befd804157e95120a1622803`. Pročitajte ih zbog promjena u instaliranoj verziji. To su reference sučelja, a ne dokaz da je ovaj vodič isproban na obje aplikacije.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

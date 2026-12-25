+++
title = "Prelazak s drugog CAM sustava"
description = "Što iz svojeg sadašnjeg CAM sustava možete prenijeti u CamCraft, kako to prenijeti i što morate napraviti iznova."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

CamCraft čita vlastite i neutralne formate. Ne čita datoteke biblioteke alata, projektne datoteke ni postprocesore nijednog drugog CAM sustava i ništa na ovoj stranici to od njega ne traži. Izradak i popis alata prenosite u običnim formatima, a ostalo izrađujete iznova. Ova stranica vodi vas kroz taj postupak, počevši od alata.

## Nadogradnja na 0.26.0

CamCraft 0.26.0 sprema projekte u formatu **78**. Otvara podržane starije projekte i pretvara ih pri učitavanju. Starije verzije, uključujući 0.25.0, odbijaju projekt spremljen u verziji 0.26.0. Sačuvajte stariju kopiju ako nekome drugom još treba starija verzija. Ova promjena formata obuhvaća značenje širine tetive u operaciji Deburr, redoslijed stvaranja stezanja i spremljene rezervacije alata.

Prije postprocesiranja starijeg projekta ponovno generirajte svaku operaciju **part-off**. Širina reza sada u cijelosti leži na strani šipke u odnosu na ravninu odrezivanja; ranije spremljena putanja alata ne može se postprocesirati dok se ponovno ne generira.

Kasnija izdanja ponovno su promijenila format projekta. Napomene o izdanju navode svaku promjenu, a stariji CamCraft odbija noviji projekt.

Za **STEP** datoteku bez jedinice duljine desktop aplikacija pita je li model crtan u **milimetrima** ili **inčima**. Odaberite namjeravanu jedinicu; Cancel ne uvozi ništa. CamCraft više ne pretpostavlja milimetre. Uvoz preko MCP-a i skripte mora navesti `units` (`"mm"` ili `"in"`). Za postojeća pravila o jedinicama i ograničenja za držače alata i naprave pogledajte [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md#imported-models).

## Alati

Postupak je ovaj: iz sadašnjeg CAM sustava izvezite popis alata u neutralnom obliku (većina sustava može zapisati popis alata u CSV-u ili proračunskoj tablici), preslikajte njegove stupce na CamCraftova polja alata, napišite CamCraftovu datoteku biblioteke alata i uvezite je.

Za tablicu alata Tormach PathPilot (`.csv`) ili tablicu Hurco WinMax (`.TCM`) takva datoteka nije potrebna: CamCraft je uvozi izravno. Pogledajte [Tablice alata stroja](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Datoteka biblioteke alata

Biblioteka alata je JSON datoteka u CamCraftovu vlastitom formatu `camcraft-tools`, verzije 1. Aplikacija predlaže nastavak `.camtools`; može i naziv s nastavkom `.json`. Izgleda ovako:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` mora biti točno kako je prikazano. `version` je za ovaj jednostavni oblik 1; CamCraft čita verzije od 1 do 11 (alat s navedenim `max_chip_load` čini datoteku verzijom 11). `units` nije obavezno, a ako postoji, mora biti `"mm"`: svaka duljina u datoteci je u milimetrima, bez obzira na to koje jedinice prikazuje aplikacija. Tablice s podacima o alatima u inčima preračunajte u milimetre prije pisanja datoteke.
- Svaki alat mora imati `name` koji nije prazan i koji je jedinstven. Ponovljeni naziv, definicija koja nedostaje ili definicija koja ne prođe CamCraftovu provjeru ispravnosti dovodi do odbijanja cijele datoteke, a poruka navodi o kojem je nazivu riječ; ništa se ne uvozi napola.
- Prihvaća se i sam popis objekata `{name, definition}` bez vanjske ovojnice.

`definition` alata sadrži ova polja. Svako je polje obavezno osim ako je označeno kao neobavezno; upotrijebite `0` kad se polje ne odnosi na tu vrstu alata:

| Polje | Značenje |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, vrste za tokarenje `turning`, `groove`, `thread` i `form` te druge; za vrstu koja ovdje nije navedena kopirajte riječ iz izvoza alata te vrste (vidi dolje). |
| `diameter` | Promjer rezanja, mm. Mora biti veći od 0 i najviše 500. |
| `corner_r` | Kutni radijus, mm. `0` za ravno vretenasto glodalo; najviše polovica promjera. |
| `tip_angle` | Puni vršni kut u stupnjevima, koji se čita za svrdla (na primjer `118`). Neobavezno, zadana vrijednost je `0`. |
| `pitch` | Korak navoja u mm po okretaju, koji se čita za ureznike. Neobavezno, zadana vrijednost je `0`. |
| `flute_len` | Duljina rezne oštrice, mm. |
| `shank_d`, `shank_len` | Promjer i duljina drške, mm. |
| `holder_d`, `holder_len` | Promjer i duljina valjka držača alata, mm: jednostavno tijelo držača alata koje koriste provjere sudara. |
| `material_group` | Tekstna oznaka materijala za koji vrijede predložene brzine. |
| `rpm`, `feed` | Predloženi broj okretaja vretena (rpm) i posmak (mm/min). |

Među neobaveznim su poljima `flutes` (broj reznih oštrica, koji se čita za prijedlog posmaka po zubu) i `number` (broj alata u upravljačkoj jedinici; bez njega se alat pri postprocesiranju zapisuje prema svojem rednom mjestu na popisu).

Najbrži način da vidite sva polja za vrstu koja vam treba jest da u aplikaciji dodate jedan takav alat, pokrenete **Export library...** na stranici **Tool library** i otvorite datoteku; izvoz je uredno oblikovan JSON koji možete čitati i ručno uređivati.

### Riješeni primjer: iz CSV-a u `camcraft-tools`

Pretpostavimo da vaš izvoz popisa alata izgleda ovako (duljine su u mm; nazivi stupaca su oni koje zapisuje vaš sustav, a preslikavate ih samo jednom):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Odgovarajuća CamCraftova datoteka sadrži ista tri alata:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Obratite pozornost na to što se pri pretvorbi moralo odlučiti. Stupac `stick_out` postao je `shank_len`; veličine držača alata nema u CSV-u, pa skripta stavlja jedan zadani valjak držača alata (ovdje 40 mm puta 50 mm), koji poslije zamijenite svojim stvarnim držačima alata; `tip_angle` je vršni kut svrdla, koji CSV nije sadržavao, pa skripta navodi 118 stupnjeva. Svaku od tih stavki provjerite prema svojoj tablici s podacima o alatima.

Pretvorbu obavlja kratka skripta. Ovo je Python 3, bez dodatnih paketa:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Pokrenite je ovako: `python convert.py tools.csv shop.camtools`. Ako je vaša tablica s podacima o alatima u inčima, u skripti pomnožite duljine s 25.4 i posmake (inči u minuti) s 25.4. Izlaz skripte provjerite tako da ga uvezete: CamCraft odbija datoteku koju ne razumije i navodi alat i polje u kojima je pogreška.

### Uvoz biblioteke

Na stranici **Tool library** odaberite **Import library...** i izaberite datoteku. Pokraj gumba izbor načina određuje što učiniti s nazivima koje dokument već ima:

- **Add (rename duplicates)**: nikad ne prepisuje. Alat istovjetan onome koji već imate preskače se; alat istog naziva koji se razlikuje uvozi se pod novim nazivom, na primjer `Name (2)`.
- **Update same-named**: alat istog naziva preuzima definiciju iz datoteke na postojećem mjestu i zadržava svoj broj alata, pa operacije koje ga koriste ostaju vezane uz njega i prikazuju se kao zastarjele dok ih ponovno ne generirate. Nazivi kojih u dokumentu nema dodaju se.
- **Replace library**: datoteka postaje cjelokupni skup alata u dokumentu. Alati kojih nema u datoteci uklanjaju se; ako neka operacija koristi neki od njih, cijeli se uvoz odbija i ništa se ne mijenja.

Uvoz izvještava o tome što je napravio (dodano, preimenovano, preskočeno, ažurirano i, za Replace, uklonjeno), a svaki je uvoz jedan korak poništavanja. Isti je uvoz dostupan iz skripte kao `cam.importTools(path, "add" | "update" | "replace")`, a `cam.exportTools(path)` zapisuje alate dokumenta natrag u datoteku biblioteke, što je ujedno praktična sigurnosna kopija. Skriptu pokrenite pomoću `camcraft-cli script`; naredbe su navedene u `assets/scripts/cam.d.ts`.

### Držači alata

Alat na početku ima jednostavni valjak držača alata određen pomoću `holder_d` i `holder_len`. Alat može imati i nacrtani profil držača alata ili smješteni model držača alata, što se zadaje u odjeljku Body uređivača alata (**Import body...**). Datoteka biblioteke takva tijela nosi pod ključem `body` i uvozi ih prema zadanim postavkama (`holders` je true u `cam.importTools`; proslijedite `false` da biste ih izostavili, a sažetak tada broji izostavljene držače alata). Model držača alata uvezen iz dobavljačeve STEP datoteke podliježe istim provjerama jedinica i smještaja koje su opisane u [vodiču za naprave dobavljača](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Provjerite prije rezanja

Nakon uvoza usporedite nekoliko alata sa svojom tablicom s podacima o alatima: promjer, duljinu rezne oštrice, duljinu izboja i broj alata. Brojevi alata najvažniji su. Alat bez `number` pri postprocesiranju se zapisuje prema svojem rednom mjestu na popisu, a CamCraft odbija postprocesirati program u kojem bi dva alata dobila isti broj.

## Modeli

Izradak unesite pomoću **File > Model**. STEP je preporučeni format; prihvaćaju se i mreže STL i OBJ. Model se sprema u milimetrima. STEP datoteka koja deklarira inče čita se u inčima i prikazuje u milimetrima, stoga provjerite jednu poznatu kotu prema svojem crtežu: ako odstupa 25.4 puta, ispravite datoteku prije nego što nastavite.

STEP model pretvara se u mrežu trokuta. Granica za tu mrežu je ograničenje broja STEP faceta, prema zadanim postavkama 30 milijuna trokuta. Model prevelik za to ograničenje uvozi se reduciran, a CamCraft navodi koliko su točno aproksimirane njegove površine: provjere prema njemu su strože, a operacije na modelu koji je pregrub za provjeru odbijaju se pri postprocesiranju. Da biste to otklonili, uvezite ga ponovno s većim ograničenjem: prije uvoza postavite **STEP facet budget (next import)** na stranici modela ili ga zadajte iz skripte, `cam.import(path, name, facetBudget)`. U oba slučaja prihvaća vrijednosti od 1 000 do 60 000 000.

## Strojevi i postprocesori

U **Setup** odaberite ugrađeni stroj i postprocesor koji su najbliži vašem stroju; pogledajte [Stezanja](@/guide/set-up/setups.md) i [Postprocesiranje](@/guide/check-and-post/posting.md). CamCraft isporučuje datoteke s opisom stroja (`.mch`) za generičke glodalice, tokarilicu i tokarsko-glodački centar (tokarilicu s pogonjenim alatima) te za nekoliko Tormach i drugih strojeva, kao i postprocesore (`.cps` skripte) za Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Za stroj koji ih nema, vodič za suradnike [Uvođenje stroja](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) navodi što se bilježi u datoteci s opisom stroja i odakle potječu ti podaci.

Postprocesor vašeg sadašnjeg sustava ne prenosi se, a njegov izlaz ne biste trebali kopirati u CamCraft. Ponovno opišite stroj u datoteci `.mch` prema priručniku vlastitog stroja te upotrijebite ili napišite CamCraft postprocesor. Ništa se ne uvozi iz datoteka strojeva ili postprocesora drugog sustava.

Prvi program koji CamCraft postprocesira za neki stroj provjerava se kao i kod svakog novog postprocesora: pročitajte G-kod, napravite probni rad (dry run) s isključenim vretenom i podignutom osi Z te ga izvedite blok po blok prije nego što išta reže. Prolazak CamCraftovih provjera nije potvrda da je vaš stroj siguran.

## Pojmovi

Vaš sadašnji sustav ima vlastite nazive za ove pojmove; CamCraftovi su:

| Pojam | U CamCraftu |
|---|---|
| Stezanje i orijentacija izratka | **Stezanje**, po želji s vlastitim strojem i postprocesorom |
| Koordinatni sustav obratka | **Nultočka obratka** stezanja, postavlja se iz **Setup > Origin** |
| Sirovi materijal | **Stock**, koji se može prenijeti iz ranijeg stezanja |
| Korak obrade rezanjem | **operation**, na popisu stezanja |
| Rezni alat | **tool** u biblioteci alata, s brojem u upravljačkoj jedinici |
| Zapisivač NC datoteke | **Postprocesor** (`.cps`), koji se izvodi s podacima o stroju iz `.mch` |

CamCraft odbija postprocesiranje kada ne može pokazati da je program siguran s obzirom na model, pripremak, naprave i podatke o stroju koje poznaje. To se može činiti strožim nego što ste navikli; pogledajte [Kada CamCraft odbija](@/guide/reference/refusals.md).

## Što se ne prenosi

Postojeće putanje alata i NC programi ne uvoze se. Operacije se u CamCraftu ponovno generiraju iz izratka, a program se ponovno postprocesira. Posmaci, brzine vrtnje i svi parametri operacija unose se ponovno; dok to radite, držite stari plan stezanja pokraj zaslona. Strojevi i postprocesori ponovno se izrađuju kako je gore opisano.

## Kontrolni popis za prvi posao

1. Instalirajte i provjerite aplikaciju ([Instalacija](@/guide/getting-started/install.md), [Prvo pokretanje](@/guide/getting-started/first-run.md)).
2. Uvezite svoj popis alata i usporedite ga sa svojom listom alata.
3. Uvezite izradak i provjerite jednu kotu, uključujući njezinu jedinicu.
4. Postavite stroj, postprocesor, pripremak i nultočku obratka ([Stezanja](@/guide/set-up/setups.md)).
5. Dodajte operacije i generirajte ih; pročitajte dijagnostičke poruke.
6. Postprocesirajte ([Postprocesiranje](@/guide/check-and-post/posting.md)). Odbijanje je rezultat, a ne kvar: pročitajte ga ([Odbijanja](@/guide/reference/refusals.md)).
7. Pročitajte G-kod. Napravite probni rad (dry run) s isključenim vretenom i podignutom osi Z, a zatim na upravljačkoj jedinici izvedite program blok po blok prije rezanja materijala.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

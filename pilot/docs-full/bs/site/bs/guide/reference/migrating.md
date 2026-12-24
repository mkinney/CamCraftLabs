+++
title = "Prelazak s drugog CAM sistema"
description = "Šta iz svog trenutnog CAM sistema možete prenijeti u CamCraft, kako to prenijeti i šta morate ponovo uraditi."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

CamCraft čita vlastite i neutralne formate. Ne čita datoteke biblioteka alata, projektne datoteke ni postprocesore nijednog drugog CAM sistema i ništa ovdje to od njega ne traži. Dio i popis alata prenosite u jednostavnim formatima, a ostalo ponovo izrađujete. Ova stranica vodi vas kroz taj postupak, počevši od alata.

## Nadogradnja na 0.26.0

CamCraft 0.26.0 sprema projekte u formatu **78**. Otvara podržane starije projekte i pretvara ih pri učitavanju. Starije verzije, uključujući 0.25.0, odbijaju projekt spremljen u verziji 0.26.0. Zadržite stariju kopiju ako drugoj osobi još treba starija verzija. Ova promjena formata obuhvata značenje širine tetive kod skidanja srha, redoslijed kreiranja stezanja i spremljene rezervacije alata.

Svaku **part-off** operaciju ponovo generišite prije nego što stariji projekt propustite kroz postprocesor. Širina reza sada u cijelosti leži na strani šipke u odnosu na ravan odsijecanja; ranija keširana putanja ne može proći kroz postprocesor dok se ponovo ne generiše.

Kasnija izdanja ponovo su mijenjala format projekta. U napomenama o izdanju navedena je svaka promjena, a stariji CamCraft odbija noviji projekt.

Za **STEP** datoteku bez jedinice dužine desktop aplikacija pita da li je model crtan u **milimetrima** ili **inčima**. Odaberite namjeravanu jedinicu; Cancel ne uvozi ništa. CamCraft više ne pretpostavlja milimetre. Uvoz preko MCP-a i skripti mora navesti `units` (`"mm"` ili `"in"`). Postojeća pravila o jedinicama i ograničenja za držače i stezne naprave pogledajte u [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md#imported-models).

## Alati

Postupak je sljedeći: izvezite popis alata iz svog trenutnog CAM sistema u neutralnom obliku (većina sistema može zapisati popis alata u CSV ili proračunskoj tablici), mapirajte njegove stupce na CamCraftova polja za alat, napišite CamCraftovu datoteku biblioteke alata i uvezite je.

Tablici alata za Tormach PathPilot (`.csv`) ili tablici za Hurco WinMax (`.TCM`) takva datoteka nije potrebna: CamCraft je uvozi direktno. Pogledajte [Tablice alata mašine](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Datoteka biblioteke alata

Biblioteka alata je JSON datoteka u CamCraftovom vlastitom formatu `camcraft-tools`, verzija 1. Aplikacija predlaže ekstenziju `.camtools`; odgovara i ime s `.json`. Izgleda ovako:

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

- `format` mora biti tačno kao što je prikazano. `version` je 1 za ovaj jednostavni oblik; CamCraft čita verzije od 1 do 11 (alat s navedenim `max_chip_load` čini datoteku verzijom 11). `units` nije obavezno, a ako je prisutno, mora biti `"mm"`: svaka dužina u datoteci je u milimetrima, bez obzira na to koje jedinice aplikacija prikazuje. Listove s podacima o alatu u inčima preračunajte u milimetre prije pisanja datoteke.
- Svakom alatu potrebno je jedinstveno `name` koje nije prazno. Ako se ime ponavlja, ako definicija nedostaje ili ne prođe CamCraftovu provjeru ispravnosti, odbija se cijela datoteka, uz navođenje imena; ništa se ne uvozi djelimično.
- Prihvata se i goli popis objekata `{name, definition}` bez vanjskog omotača.

`definition` alata sadrži sljedeća polja. Svako polje je obavezno, osim ako je označeno kao neobavezno; upišite `0` tamo gdje se polje ne odnosi na vrstu alata:

| Polje | Značenje |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, vrste za struganje `turning`, `groove`, `thread` i `form`, i druge; za vrstu koja ovdje nije navedena prepišite riječ iz izvoza alata te vrste (pogledajte u nastavku). |
| `diameter` | Prečnik rezanja, mm. Mora biti veći od 0 i najviše 500. |
| `corner_r` | Radijus vrha, mm. `0` za ravno vretenasto glodalo; najviše polovina prečnika. |
| `tip_angle` | Ukupni ugao vrha u stepenima, koji se čita za burgije (na primjer `118`). Neobavezno; zadana vrijednost je `0`. |
| `pitch` | Korak navoja u mm po obrtaju, koji se čita za ureznike. Neobavezno; zadana vrijednost je `0`. |
| `flute_len` | Dužina reznih zuba, mm. |
| `shank_d`, `shank_len` | Prečnik i dužina drške, mm. |
| `holder_d`, `holder_len` | Prečnik i dužina cilindra držača, mm: jednostavno tijelo držača koje koriste provjere sudara. |
| `material_group` | Tekstualna oznaka materijala za koji važe predložene brzine. |
| `rpm`, `feed` | Predloženi broj obrtaja vretena (rpm) i posmak (mm/min). |

Neobavezna polja uključuju `flutes` (broj zuba, odnosno reznih ivica, koji koristi prijedlog posmaka po zubu) i `number` (broj alata u upravljačkoj jedinici; bez njega postprocesor alat ispisuje pod brojem njegovog položaja na popisu).

Najbrži način da vidite sva polja za vrstu koja vam treba jeste da u aplikaciji dodate jedan takav alat, pokrenete **Export library...** na stranici **Tool library** i otvorite datoteku; izvoz je uredno formatiran JSON koji možete čitati i ručno uređivati.

### Razrađen primjer: iz CSV-a u `camcraft-tools`

Pretpostavimo da vaš izvoz popisa alata izgleda ovako (dužine su u mm; nazivi stupaca su onakvi kakve ih vaš sistem zapisuje, mapirate ih samo jednom):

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

Obratite pažnju na to šta se pri pretvorbi moralo odlučiti. Stupac `stick_out` postao je `shank_len`; veličina držača nije u CSV-u, pa skripta ubacuje jedan zadani cilindar držača (ovdje 40 mm puta 50 mm), koji poslije zamjenjujete svojim stvarnim držačima; `tip_angle` je ugao vrha burgije, koji CSV nije sadržavao, pa skripta navodi 118 stepeni. Svaku od ovih stavki provjerite prema svom listu alata.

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

Pokrenite je naredbom `python convert.py tools.csv shop.camtools`. Ako je vaš list alata u inčima, u skripti pomnožite dužine sa 25.4 i posmake (inči po minuti) sa 25.4. Izlaz skripte provjerite tako da ga uvezete: CamCraft odbija datoteku koju ne razumije i navodi alat i polje u kojima je greška.

### Uvoz biblioteke

Na stranici **Tool library** odaberite **Import library...** i izaberite datoteku. Pored dugmeta, izbor načina rada određuje šta se radi s imenima koja dokument već ima:

- **Add (rename duplicates)**: nikada ne prepisuje. Alat identičan onome koji već imate se preskače; alat istog imena koji se razlikuje uvozi se pod novim imenom, kao što je `Name (2)`.
- **Update same-named**: alat istog imena na svom mjestu preuzima definiciju iz datoteke i zadržava svoj broj alata, pa operacije koje ga koriste ostaju povezane s njim i prikazuju se kao zastarjele dok ih ponovo ne generišete. Imena koja dokument nema se dodaju.
- **Replace library**: datoteka postaje cjelokupni skup alata dokumenta. Alati kojih nema u datoteci uklanjaju se; ako neka operacija koristi jedan od njih, cijeli uvoz se odbija i ništa se ne mijenja.

Uvoz izvještava šta je uradio (dodano, preimenovano, preskočeno, ažurirano, a za Replace i uklonjeno), a svaki uvoz je jedan korak poništavanja. Isti uvoz dostupan je iz skripte kao `cam.importTools(path, "add" | "update" | "replace")`, a `cam.exportTools(path)` zapisuje alate dokumenta natrag u datoteku biblioteke, što je ujedno i praktična sigurnosna kopija. Skriptu pokrenite pomoću `camcraft-cli script`; naredbe su navedene u `assets/scripts/cam.d.ts`.

### Držači

Alat u početku ima jednostavan cilindar držača prema `holder_d` i `holder_len`. Alat može imati i nacrtan profil držača ili postavljen model držača, koji se zadaju u odjeljku Body uređivača alata (**Import body...**). Datoteka biblioteke nosi takva tijela pod ključem `body` i uvozi ih prema zadanim postavkama (`holders` ima vrijednost true u `cam.importTools`; proslijedite `false` da ih izostavite, a sažetak tada navodi broj izostavljenih držača). Za model držača uvezen iz STEP datoteke proizvođača važe iste provjere jedinica i postavljanja koje su opisane u [vodiču za stezne naprave proizvođača](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Provjerite prije rezanja

Nakon uvoza uporedite nekoliko alata sa svojim listom alata: prečnik, dužinu reznog dijela, prepust i broj alata. Brojevi alata su najvažniji. Alat bez `number` postprocesor ispisuje pod brojem njegovog položaja na popisu, a CamCraft odbija propustiti kroz postprocesor program u kojem bi dva alata bila ispisana pod istim brojem.

## Modeli

Dio uvezite pomoću **File > Model**. Preporučeni format je STEP; prihvataju se i STL i OBJ mreže. Model se čuva u milimetrima. STEP datoteka koja deklariše inče čita se u inčima i prikazuje u milimetrima, zato provjerite jednu poznatu kotu prema svom crtežu: ako odstupa 25.4 puta, ispravite datoteku prije nego što nastavite.

STEP model se pretvara u mrežu trouglova. Ograničenje te mreže je budžet STEP faceta, standardno 30 miliona trouglova. Model koji je prevelik za taj budžet uvozi se pojednostavljen, a CamCraft navodi koliko su tačno aproksimirane njegove površine: provjere prema njemu su strože, a operacije na modelu koji je pregrub za provjeru odbijaju se pri postprocesiranju. Da to uklonite, ponovo ga uvezite s većim budžetom: prije uvoza podesite **STEP facet budget (next import)** na stranici modela ili ga proslijedite iz skripte, `cam.import(path, name, facetBudget)`. U oba slučaja prihvata se od 1 000 do 60 000 000.

## Mašine i postprocesori

U **Setup** odaberite ugrađenu mašinu i postprocesor koji su najbliži vašoj mašini; pogledajte [Postavke](@/guide/set-up/setups.md) i [Postprocesiranje](@/guide/check-and-post/posting.md). CamCraft isporučuje datoteke mašina (`.mch`) za generičke glodalice, strug i glodačko-strugarski centar (strug s pogonjenim rotirajućim alatima na revolveru) te za nekoliko Tormach i drugih mašina, kao i postprocesore (`.cps` skripte) za Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Za mašinu koja nema nijedno od toga, vodič za saradnike [Uvođenje nove mašine](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) navodi šta se bilježi u datoteci mašine i odakle potiču ti podaci.

Postprocesor vašeg sadašnjeg sistema ne prenosi se, a njegov izlaz ne treba kopirati. Ponovo izradite mašinu u `.mch` datoteci na osnovu priručnika vlastite mašine i koristite ili napišite CamCraft postprocesor. Ništa se ne uvozi iz datoteka mašina ili postprocesora drugog sistema.

Prvi program koji CamCraft generiše postprocesorom za neku mašinu provjerava se kao kod svakog novog postprocesora: pročitajte G-kod, izvršite probni hod s isključenim vretenom i podignutom osom Z, a zatim ga izvršite blok po blok prije nego što napravi ijedan rez. Prolazak CamCraft provjera nije potvrda da je vaša mašina sigurna.

## Pojmovi

Vaš sadašnji sistem ima vlastite nazive za ovo; u CamCraftu su to:

| Pojam | U CamCraftu |
|---|---|
| Jedno stezanje i orijentacija dijela | **Postavka**, s vlastitom mašinom i postprocesorom ako želite |
| Radni koordinatni sistem | **Nulta tačka radnog predmeta** postavke, podešava se iz **Setup > Origin** |
| Polazni materijal | **Stock**, koji se može prenijeti iz ranije postavke |
| Korak rezanja | **operation**, na listi postavke |
| Rezni alat | **tool** u biblioteci alata, s brojem na upravljačkoj jedinici |
| Program koji zapisuje NC datoteku | **Postprocesor** (`.cps`), koji se pokreće s podacima o mašini iz `.mch` |

CamCraft odbija pokrenuti postprocesor kada ne može dokazati da je program siguran u odnosu na model, sirovac, stezne naprave i podatke o mašini koje poznaje. To se može činiti strožim od onoga na što ste navikli; pogledajte [Kada CamCraft odbija](@/guide/reference/refusals.md).

## Šta se ne prenosi

Postojeće putanje alata i NC programi se ne uvoze. Operacije se u CamCraftu ponovo generišu iz dijela, a program se ponovo obrađuje postprocesorom. Posmaci, brzine i svi parametri operacija unose se ponovo; dok to radite, držite stari plan stezanja pored ekrana. Mašine i postprocesori ponovo se izrađuju kako je opisano gore.

## Kontrolna lista za prvi posao

1. Instalirajte i provjerite aplikaciju ([Instalacija](@/guide/getting-started/install.md), [Prvo pokretanje](@/guide/getting-started/first-run.md)).
2. Uvezite svoju listu alata i uporedite je sa svojom tabelom alata.
3. Uvezite dio i provjerite jednu dimenziju, uključujući njenu jedinicu.
4. Podesite mašinu, postprocesor, sirovac i nultu tačku radnog predmeta ([Postavke](@/guide/set-up/setups.md)).
5. Dodajte operacije i generišite ih; pročitajte dijagnostiku.
6. Pokrenite postprocesor ([Postprocesiranje](@/guide/check-and-post/posting.md)). Odbijanje je rezultat, a ne kvar: pročitajte ga ([Odbijanja](@/guide/reference/refusals.md)).
7. Pročitajte G-kod. Izvršite probni hod s isključenim vretenom i podignutom osom Z, a zatim na upravljačkoj jedinici izvršite blok po blok prije rezanja materijala.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

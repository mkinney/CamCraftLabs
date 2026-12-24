+++
title = "Pāreja no citas CAM sistēmas"
description = "Ko varat pārnest uz CamCraft no savas pašreizējās CAM sistēmas, kā to pārnest un kas jāizveido no jauna."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

CamCraft lasa savus formātus un neitrālus formātus. Tā nelasa nevienas citas CAM sistēmas instrumentu bibliotēku failus, projektu failus vai postprocesorus, un šeit nekas arī neprasa, lai tā to darītu. Vienkāršos formātos jūs pārnesat instrumentu sarakstu un pašu detaļu, bet pārējo izveidojat no jauna. Šajā lapā tas ir aprakstīts, sākot ar instrumentiem.

## Jaunināšana uz 0.26.0

CamCraft 0.26.0 saglabā projekta formātu **78**. Tā atver atbalstītus vecākus projektus un ielādes laikā tos pārveido. Vecākas versijas, tostarp 0.25.0, noraida projektu, kas saglabāts ar 0.26.0. Saglabājiet vecāku kopiju, ja kādai citai personai joprojām vajadzīga vecāka versija. Šīs formāta izmaiņas ietver atskarpju noņemšanas (Deburr) hordas platuma nozīmi, uzstādījumu izveides secību un saglabātās instrumentu rezervācijas.

Pirms vecāka projekta apstrādes ar postprocesoru no jauna ģenerējiet katru **part-off** operāciju (detaļas nogriešanu). Griezuma platums tagad pilnībā atrodas nogriešanas plaknes stieņa pusē; agrāk kešatmiņā saglabātu trajektoriju nevar apstrādāt ar postprocesoru, kamēr tā nav ģenerēta no jauna.

Vēlākos laidienos projekta formāts mainījās atkal. Laidiena piezīmēs ir uzskaitītas visas izmaiņas, un vecāka CamCraft versija noraida jaunāku projektu.

Ja **STEP** failā nav norādīta garuma mērvienība, darbvirsmas lietotne jautā, vai modelis zīmēts **millimetres** (milimetros) vai **inches** (collās). Izvēlieties paredzēto mērvienību; Cancel neimportē neko. CamCraft vairs nepieņem, ka mērvienība ir milimetri. MCP un skriptu importā obligāti jānorāda `units` (`"mm"` vai `"in"`). Par esošajiem mērvienību noteikumiem un ierobežojumiem attiecībā uz turētājiem un palīgierīcēm skatiet [Mērvienības un koordinātas](@/guide/reference/units-and-coordinates.md#imported-models).

## Rīki

Ceļš ir šāds: eksportējiet instrumentu sarakstu no savas pašreizējās CAM sistēmas neitrālā formā (lielākā daļa sistēmu var izvadīt instrumentu sarakstu CSV vai izklājlapas formātā), piesaistiet tā kolonnas CamCraft instrumentu laukiem, uzrakstiet CamCraft instrumentu bibliotēkas failu un importējiet to.

Tormach PathPilot instrumentu tabulai (`.csv`) vai Hurco WinMax tabulai (`.TCM`) šāds fails nav vajadzīgs: CamCraft to importē tieši. Skatiet [Mašīnu instrumentu tabulas](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Instrumentu bibliotēkas fails

Instrumentu bibliotēka ir JSON fails paša CamCraft `camcraft-tools` formātā, versija 1. Lietotne piedāvā paplašinājumu `.camtools`; der arī nosaukums ar `.json`. Tas izskatās šādi:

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

- `format` jābūt tieši tādam, kā parādīts. `version` šai vienkāršajai formai ir 1; CamCraft lasa versijas no 1 līdz 11 (instruments ar norādītu `max_chip_load` padara faila versiju 11). `units` nav obligāts, un, ja tas ir norādīts, tam jābūt `"mm"`: visi garumi failā ir milimetros neatkarīgi no tā, kādās mērvienībās lietotne tos parāda. Pirms faila rakstīšanas pārrēķiniet collās dotās instrumentu lapas milimetros.
- Katram instrumentam vajag netukšu, unikālu `name`. Atkārtots nosaukums, trūkstoša definīcija vai definīcija, kas neiztur CamCraft saprātīguma pārbaudi, liek noraidīt visu failu, paziņojumā nosaucot vainīgo pēc nosaukuma; nekas netiek importēts daļēji.
- Tiek pieņemts arī vienkāršs `{name, definition}` objektu saraksts bez ārējā ietvara.

Instrumenta `definition` satur šos laukus. Katrs lauks ir obligāts, ja vien nav atzīmēts kā neobligāts; lietojiet `0`, ja lauks neattiecas uz instrumenta veidu:

| Lauks | Nozīme |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, virpošanas veidi `turning`, `groove`, `thread` un `form`, un citi; veidam, kas šeit nav uzskaitīts, nokopējiet vārdu no šāda veida instrumenta eksporta (skatiet tālāk). |
| `diameter` | Griešanas diametrs, mm. Jābūt lielākam par 0 un ne lielākam par 500. |
| `corner_r` | Stūra rādiuss, mm. `0` plakanai gala frēzei; ne vairāk kā puse no diametra. |
| `tip_angle` | Pilnais smailes leņķis grādos, ko izmanto urbjiem (piemēram, `118`). Neobligāts, noklusējuma vērtība ir `0`. |
| `pitch` | Vītnes solis, mm uz apgriezienu, ko izmanto vītņurbjiem. Neobligāts, noklusējuma vērtība ir `0`. |
| `flute_len` | Griezējasmeņu garums, mm. |
| `shank_d`, `shank_len` | Kāta diametrs un garums, mm. |
| `holder_d`, `holder_len` | Turētāja cilindra diametrs un garums, mm: vienkāršais turētāja ķermenis, ko izmanto sadursmju pārbaudēs. |
| `material_group` | Teksta apzīmējums materiālam, kuram paredzēti ieteiktie ātrumi. |
| `rpm`, `feed` | Ieteicamais vārpstas ātrums (rpm) un padeve (mm/min). |

Neobligātie lauki ietver `flutes` (griezējšķautņu skaits, ko izmanto padeves uz zobu ieteikumam) un `number` (instrumenta numurs vadības sistēmā; bez tā postprocesors instrumentu izvada ar numuru, kas atbilst tā pozīcijai sarakstā).

Ātrākais veids, kā redzēt visus vajadzīgā veida laukus, ir pievienot lietotnē vienu šādu instrumentu, lapā **Tool library** palaist **Export library...** un atvērt failu; eksports ir formatēts JSON, ko var lasīt un labot ar roku.

### Izstrādāts piemērs: no CSV uz `camcraft-tools`

Pieņemsim, ka jūsu instrumentu saraksta eksports izskatās šādi (garumi mm; kolonnu nosaukumi ir tādi, kādus raksta jūsu sistēma, tie jāpiesaista tikai vienreiz):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Atbilstošajā CamCraft failā ir tie paši trīs instrumenti:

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

Ievērojiet, kas pārveidošanā bija jāizlemj. Kolonna `stick_out` kļuva par `shank_len`; turētāja izmēra CSV failā nav, tāpēc skripts ieliek vienu noklusējuma turētāja cilindru (šeit 40 mm reiz 50 mm), ko pēc tam aizstājat ar saviem īstajiem turētājiem; `tip_angle` ir urbja smailes leņķis, kas CSV failā nebija, tāpēc skripts norāda 118 grādus. Pārbaudiet katru no šiem pēc savas instrumentu lapas.

Pārveidošanu veic īss skripts. Tas ir Python 3 skripts bez papildu pakotnēm:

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

Palaidiet to šādi: `python convert.py tools.csv shop.camtools`. Ja jūsu instrumentu lapa ir collās, skriptā reiziniet garumus ar 25.4 un padeves (collas minūtē) ar 25.4. Pārbaudiet skripta izvadi, to importējot: CamCraft noraida failu, ko nesaprot, un nosauc vainīgo instrumentu un lauku.

### Bibliotēkas importēšana

Lapā **Tool library** izvēlieties **Import library...** un atlasiet failu. Blakus pogai esošā režīma izvēle nosaka, ko darīt ar nosaukumiem, kas dokumentā jau ir:

- **Add (rename duplicates)**: nekad nepārraksta. Instruments, kas ir identisks jau esošam, tiek izlaists; instruments ar tādu pašu nosaukumu, bet atšķirīgs, tiek pievienots ar jaunu nosaukumu, piemēram, `Name (2)`.
- **Update same-named**: instruments ar tādu pašu nosaukumu uz vietas pārņem faila definīciju, saglabājot savu instrumenta numuru, tāpēc operācijas, kas to izmanto, paliek piesaistītas un tiek rādītas kā novecojušas, līdz tās no jauna ģenerējat. Nosaukumi, kuru dokumentā trūkst, tiek pievienoti.
- **Replace library**: fails kļūst par visu dokumenta instrumentu kopu. Instrumenti, kuru failā nav, tiek noņemti; ja kāda operācija izmanto kādu no tiem, viss imports tiek noraidīts un nekas nemainās.

Imports ziņo, ko tas izdarīja (pievienots, pārdēvēts, izlaists, atjaunināts un, ja izvēlēts Replace, noņemts), un katrs imports ir viens atsaukšanas solis. Tas pats imports ir pieejams no skripta kā `cam.importTools(path, "add" | "update" | "replace")`, un `cam.exportTools(path)` ieraksta dokumenta instrumentus atpakaļ bibliotēkas failā, kas ir arī ērta rezerves kopija. Skriptu palaidiet ar `camcraft-cli script`; komandas ir uzskaitītas `assets/scripts/cam.d.ts`.

### Turētāji

Sākumā instrumentam ir vienkāršs turētāja cilindrs no `holder_d` un `holder_len`. Instrumentam var būt arī uzzīmēts turētāja profils vai novietots turētāja modelis, ko iestata instrumentu redaktora sadaļā Body (**Import body...**). Bibliotēkas fails šādus ķermeņus glabā zem atslēgas `body` un pēc noklusējuma tos importē (`holders` ir true funkcijā `cam.importTools`; norādiet `false`, lai tos izlaistu, un tad kopsavilkumā tiek saskaitīti izlaistie turētāji). Turētāja modelim, kas importēts no piegādātāja STEP faila, veic tās pašas mērvienību un novietojuma pārbaudes, kas aprakstītas [piegādātāja palīgierīču ceļvedī](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Pārbaudiet pirms griešanas

Pēc importēšanas salīdziniet dažus instrumentus ar savu instrumentu lapu: diametru, darba garumu, instrumenta garumu ārpus turētāja un instrumenta numuru. Vissvarīgākie ir instrumentu numuri. Instrumentu bez `number` postprocesors izvada ar numuru, kas atbilst tā pozīcijai sarakstā, un CamCraft atsakās ar postprocesoru izvadīt programmu, kurā diviem instrumentiem būtu vienāds numurs.

## Modeļi

Ielādējiet detaļu ar **File > Model**. Vēlamais formāts ir STEP; tiek pieņemti arī STL un OBJ režģi. Modelis tiek glabāts milimetros. STEP fails, kurā norādītas collas, tiek nolasīts collās un parādīts milimetros, tāpēc salīdziniet vienu zināmu izmēru ar savu rasējumu: ja tas atšķiras 25.4 reizes, pirms turpināt, izlabojiet failu.

STEP modeli pārvērš trīsstūru režģī. Šī režģa robeža ir STEP skaldņu limits, pēc noklusējuma 30 miljoni trīsstūru. Modeli, kas ir pārāk liels šim limitam, importē vienkāršotu, un CamCraft pasaka, cik precīzi ir tuvinātas tā virsmas: pārbaudes pret to ir stingrākas, un operācijas ar modeli, kas ir pārāk rupjš pārbaudei, tiek noraidītas postprocesēšanas laikā. Lai to novērstu, importējiet modeli vēlreiz ar lielāku limitu: pirms importēšanas modeļa lapā iestatiet **STEP facet budget (next import)** vai nododiet limitu no skripta, `cam.import(path, name, facetBudget)`. Abos gadījumos tiek pieņemtas vērtības no 1 000 līdz 60 000 000.

## Darbgaldi un postprocesori

Sadaļā **Setup** izvēlieties iebūvēto darbgaldu un postprocesoru, kas ir vistuvākie jūsu darbgaldam; skatiet [Uzstādījumi](@/guide/set-up/setups.md) un [Postprocesēšana](@/guide/check-and-post/posting.md). CamCraft komplektā ir darbgaldu faili (`.mch`) vispārīgām frēzmašīnām, virpai un virpošanas-frēzēšanas darbgaldam (virpai, kurai ir piedziņas instrumenti), kā arī vairākiem Tormach un citiem darbgaldiem, un postprocesori (`.cps` skripti) Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera un Fanuc Lathe. Ja darbgaldam tāda faila nav, līdzstrādnieku rokasgrāmatā [Darbgalda pievienošana](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) ir aprakstīts, ko darbgalda failā ieraksta un no kurienes ņem tā datus.

Jūsu pašreizējās sistēmas postprocesoru nevar pārņemt, un tā izvadi nevajadzētu pārkopēt. Izveidojiet darbgaldu no jauna `.mch` failā pēc sava darbgalda rokasgrāmatas un izmantojiet vai uzrakstiet CamCraft postprocesoru. No citas sistēmas darbgaldu vai postprocesoru failiem nekas netiek importēts.

Pirmo programmu, ko CamCraft ar postprocesoru izveido kādam darbgaldam, pārbauda tāpat kā jebkuru jaunu postprocesoru: izlasiet G-kodu, veiciet izmēģinājuma gājienu ar izslēgtu vārpstu un paceltu Z un izpildiet programmu pa vienam blokam (single-block), pirms tā kaut ko griež. Tas, ka programma ir izturējusi CamCraft pārbaudes, neapliecina, ka jūsu darbgalds ir drošs.

## Jēdzieni

Jūsu pašreizējā sistēmā tiem ir savi nosaukumi; CamCraft nosaukumi ir šādi:

| Jēdziens | Programmā CamCraft |
|---|---|
| Detaļas nostiprinājums un orientācija | **Uzstādījums** ar savu darbgaldu un postprocesoru, ja vēlaties |
| Sagataves koordinātu sistēma | Uzstādījuma **darba koordinātu sistēmas nulles punkts**, ko iestata izvēlnē **Setup > Origin** |
| Izejmateriāls | **Stock**, ko var pārņemt no iepriekšēja uzstādījuma |
| Griešanas solis | **operation** uzstādījuma sarakstā |
| Griezējinstruments | **tool** instrumentu bibliotēkā ar vadības sistēmas numuru |
| NC faila rakstītājs | **Postprocesors** (`.cps`), ko darbina ar darbgalda `.mch` datiem |

CamCraft atsakās veikt postprocesēšanu ar postprocesoru, ja nevar pierādīt, ka programma ir droša attiecībā pret modeli, sagatavi, palīgierīcēm un tam zināmajiem darbgalda datiem. Tas var šķist stingrāk, nekā esat pieraduši; skatiet [Kad CamCraft atsaka](@/guide/reference/refusals.md).

## Ko nevar pārnest

Esošās instrumenta trajektorijas un NC programmas netiek importētas. CamCraft no detaļas operācijas ģenerē no jauna, un programmu vēlreiz izvada ar postprocesoru. Padeves, ātrumus un visus operāciju parametrus ievada no jauna; to darot, turiet veco iestatīšanas karti blakus ekrānam. Darbgaldus un postprocesorus izveido no jauna, kā aprakstīts iepriekš.

## Pirmā darba kontrolsaraksts

1. Instalējiet un pārbaudiet lietotni ([Instalēšana](@/guide/getting-started/install.md), [Pirmā palaišana](@/guide/getting-started/first-run.md)).
2. Importējiet savu instrumentu sarakstu un salīdziniet to ar savu instrumentu lapu.
3. Importējiet detaļu un pārbaudiet vienu izmēru, ieskaitot tā mērvienību.
4. Iestatiet darbgaldu, postprocesoru, sagatavi un darba koordinātu sistēmas nulles punktu ([Uzstādījumi](@/guide/set-up/setups.md)).
5. Pievienojiet operācijas un ģenerējiet tās; izlasiet diagnostikas ziņojumus.
6. Izvadiet programmu ar postprocesoru ([Postprocesēšana](@/guide/check-and-post/posting.md)). Atteikums ir rezultāts, nevis kļūme: izlasiet to ([Atteikumi](@/guide/reference/refusals.md)).
7. Izlasiet G-kodu. Veiciet izmēģinājuma gājienu ar izslēgtu vārpstu un paceltu Z, pēc tam pirms materiāla griešanas izpildiet programmu vadības sistēmā pa vienam blokam (single-block).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

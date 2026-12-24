+++
title = "Trecerea de la alt sistem CAM"
description = "Ce puteți aduce în CamCraft din sistemul CAM actual, cum să aduceți și ce trebuie să refaceți."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

CamCraft citește propriile formate și formate neutre. Nu citește fișierele de bibliotecă de scule, fișierele de proiect sau post-procesoarele niciunui alt sistem CAM și nimic din cele de aici nu îi cere acest lucru. Aduceți o piesă și o listă de scule în formate simple și recreați restul. Această pagină prezintă pașii, începând cu sculele.

## Actualizarea la 0.26.0

CamCraft 0.26.0 salvează formatul de proiect **78**. Deschide proiectele mai vechi acceptate și le convertește la încărcare. Versiunile mai vechi, inclusiv 0.25.0, refuză un proiect salvat de 0.26.0. Păstrați o copie mai veche dacă o altă persoană are încă nevoie de o versiune mai veche. Această modificare de format include semnificația lățimii coardei la debavurare, ordinea de creare a amplasărilor și rezervările de scule memorate.

Generați din nou fiecare operație de **retezare** înainte de a post-procesa un proiect mai vechi. Tăietura se află acum în întregime de partea barei față de planul de retezare; un traseu păstrat anterior în cache nu poate fi post-procesat până când nu este regenerat.

Versiunile ulterioare au schimbat din nou formatul proiectului. Notele de versiune enumeră fiecare schimbare, iar un CamCraft mai vechi refuză un proiect mai nou.

Pentru un fișier **STEP** fără unitate de lungime, aplicația desktop întreabă dacă modelul a fost desenat în **milimetri** sau în **țoli**. Alegeți unitatea dorită; Cancel nu importă nimic. CamCraft nu mai presupune milimetri. Importurile prin MCP și prin script trebuie să specifice `units` (`"mm"` sau `"in"`). Consultați [Unități și coordonate](@/guide/reference/units-and-coordinates.md#imported-models) pentru regulile existente privind unitățile și pentru limitele portsculelor și ale dispozitivelor de prindere.

## Instrumente

Pașii sunt: exportați lista de scule din sistemul CAM actual într-o formă neutră (majoritatea sistemelor pot scrie o listă de scule CSV sau ca foaie de calcul), faceți corespondența dintre coloanele ei și câmpurile de sculă din CamCraft, scrieți un fișier de bibliotecă de scule CamCraft și importați-l.

Un tabel de scule Tormach PathPilot (`.csv`) sau un tabel Hurco WinMax (`.TCM`) nu are nevoie de un astfel de fișier: CamCraft îl importă direct. Consultați [Tabele de scule ale mașinii](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Fișierul de bibliotecă de scule

O bibliotecă de scule este un fișier JSON în formatul propriu CamCraft `camcraft-tools`, versiunea 1. Aplicația propune extensia `.camtools`; funcționează și un nume `.json`. Arată astfel:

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

- `format` trebuie să fie exact cum este arătat. `version` este 1 pentru această formă simplă; CamCraft citește versiunile de la 1 la 11 (o sculă cu un `max_chip_load` specificat face ca fișierul să fie în versiunea 11). `units` este opțional, iar dacă există trebuie să fie `"mm"`: toate lungimile din fișier sunt în milimetri, indiferent de unitățile afișate de aplicație. Dacă fișele de scule sunt exprimate în țoli, convertiți-le în milimetri înainte de a scrie fișierul.
- Fiecare sculă are nevoie de un `name` unic și nevid. Un nume repetat, o definiție lipsă sau o definiție care nu trece verificarea de plauzibilitate a CamCraft duce la refuzarea întregului fișier, iar mesajul indică numele în cauză; nimic nu se importă pe jumătate.
- Este acceptată și o listă simplă de obiecte `{name, definition}`, fără structura exterioară.

Câmpul `definition` al unei scule conține câmpurile de mai jos. Fiecare câmp este obligatoriu, dacă nu este marcat ca opțional; folosiți `0` acolo unde un câmp nu se aplică tipului de sculă:

| Câmp | Semnificație |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, tipurile de strunjire `turning`, `groove`, `thread` și `form`, precum și altele; pentru un tip care nu apare aici, copiați cuvântul dintr-un export al unei scule de acel tip (vedeți mai jos). |
| `diameter` | Diametrul de așchiere, mm. Trebuie să fie mai mare decât 0 și cel mult 500. |
| `corner_r` | Raza la colț, mm. `0` pentru o freză-deget cu capăt plat; cel mult jumătate din diametru. |
| `tip_angle` | Unghiul total la vârf, în grade, citit de burghie (de exemplu `118`). Opțional, valoarea implicită este `0`. |
| `pitch` | Pasul filetului în mm pe rotație, citit de tarozi. Opțional, valoarea implicită este `0`. |
| `flute_len` | Lungimea canalelor elicoidale așchietoare, mm. |
| `shank_d`, `shank_len` | Diametrul și lungimea cozii, mm. |
| `holder_d`, `holder_len` | Diametrul și lungimea cilindrului portsculei, mm: corpul simplu al portsculei folosit de verificările de coliziune. |
| `material_group` | Etichetă text cu materialul pentru care sunt propuse regimurile de așchiere. |
| `rpm`, `feed` | Turația propusă (rpm) și avansul propus (mm/min). |

Printre câmpurile opționale se numără `flutes` (numărul de muchii așchietoare, citit de propunerea de avans pe dinte) și `number` (numărul sculei în echipamentul CNC; fără el, post-procesorul scrie pentru sculă poziția ei din listă).

Cel mai rapid mod de a vedea toate câmpurile pentru un tip de care aveți nevoie este să adăugați în aplicație o sculă de acel tip, să rulați **Export library...** pe pagina **Tool library** și să deschideți fișierul; exportul este un JSON formatat lizibil, pe care îl puteți citi și edita manual.

### Un exemplu lucrat: din CSV în `camcraft-tools`

Să presupunem că exportul listei de scule arată astfel (lungimile sunt în mm; numele coloanelor sunt cele scrise de sistemul dumneavoastră, le puneți în corespondență o singură dată):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Fișierul CamCraft corespunzător conține aceleași trei scule:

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

Observați ce a trebuit să decidă conversia. Coloana `stick_out` a devenit `shank_len`; dimensiunea portsculei nu se află în CSV, așa că scriptul pune un cilindru de portsculă implicit (aici 40 mm pe 50 mm), pe care apoi îl înlocuiți cu portsculele reale; `tip_angle` este unghiul la vârf al unui burghiu, pe care CSV-ul nu îl conținea, așa că scriptul specifică 118 grade. Verificați fiecare dintre acestea în raport cu fișa sculelor.

Un script scurt face conversia. Acesta este în Python 3, fără pachete suplimentare:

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

Rulați-l astfel: `python convert.py tools.csv shop.camtools`. Dacă fișa sculelor este în țoli, înmulțiți în script lungimile cu 25.4 și avansurile (în țoli pe minut) cu 25.4. Verificați rezultatul scriptului importându-l: CamCraft refuză un fișier pe care nu îl înțelege și indică scula și câmpul cu probleme.

### Importul bibliotecii

Pe pagina **Tool library** alegeți **Import library...** și selectați fișierul. Lângă buton, o opțiune de mod stabilește ce se întâmplă cu numele pe care documentul le are deja:

- **Add (rename duplicates)**: nu suprascrie niciodată. O sculă identică cu una pe care o aveți deja este omisă; o sculă cu același nume, dar diferită, este adăugată sub un nume nou, de exemplu `Name (2)`.
- **Update same-named**: o sculă cu același nume preia pe loc definiția din fișier și își păstrează numărul sculei, astfel încât operațiile care o folosesc rămân atașate și apar ca neactualizate până când le regenerați. Numele care lipsesc din document sunt adăugate.
- **Replace library**: fișierul devine întregul set de scule al documentului. Sculele care lipsesc din fișier sunt eliminate; dacă o operație folosește una dintre ele, întregul import este refuzat și nu se schimbă nimic.

Importul raportează ce a făcut (adăugate, redenumite, omise, actualizate și, pentru Replace, eliminate), iar fiecare import este un singur pas de anulare. Același import este disponibil dintr-un script ca `cam.importTools(path, "add" | "update" | "replace")`, iar `cam.exportTools(path)` scrie sculele documentului înapoi într-un fișier de bibliotecă, care este și o copie de siguranță convenabilă. Rulați un script cu `camcraft-cli script`; comenzile sunt enumerate în `assets/scripts/cam.d.ts`.

### Portscule

O sculă pornește cu cilindrul simplu de portsculă dat de `holder_d` și `holder_len`. O sculă poate avea și un profil de portsculă desenat sau un model de portsculă poziționat, stabilit în secțiunea Body a editorului de scule (**Import body...**). Un fișier de bibliotecă păstrează astfel de corpuri sub o cheie `body` și le importă implicit (`holders` are valoarea true în `cam.importTools`; transmiteți `false` pentru a le omite, iar rezumatul numără atunci portsculele omise). Un model de portsculă importat dintr-un fișier STEP de la furnizor respectă aceleași verificări ale unităților și ale poziționării descrise în [ghidul pentru dispozitive de prindere de la furnizori](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Verificați înainte de așchiere

După import, comparați câteva scule cu fișa sculelor: diametrul, lungimea canalelor, lungimea în consolă și numărul sculei. Numerele sculelor contează cel mai mult. Pentru o sculă fără `number`, post-procesorul scrie poziția ei din listă, iar CamCraft refuză să post-proceseze un program în care două scule ar primi același număr.

## Modele

Aduceți piesa cu **File > Model**. STEP este formatul preferat; sunt acceptate și caroiajele STL și OBJ. Modelul este stocat în milimetri. Un fișier STEP care declară țoli este citit în țoli și afișat în milimetri, așa că verificați o cotă cunoscută în raport cu desenul de execuție: dacă diferă de 25.4 ori, corectați fișierul înainte de a continua.

Un model STEP este transformat într-un caroiaj de triunghiuri. Limita acestui caroiaj este bugetul de fațete STEP, implicit 30 de milioane de triunghiuri. Un model prea mare pentru buget este importat în formă redusă, iar CamCraft indică precizia cu care îi sunt aproximate suprafețele: verificările față de el sunt mai stricte, iar operațiile pe un model prea grosier pentru a fi verificat sunt refuzate la post-procesare. Pentru a elimina această situație, importați-l din nou cu un buget mai mare: setați **STEP facet budget (next import)** pe pagina modelului înainte de import sau transmiteți-l dintr-un script, `cam.import(path, name, facetBudget)`. În ambele cazuri, se acceptă de la 1 000 la 60 000 000.

## Mașini și post-procesoare

Alegeți în **Setup** mașina și post-procesorul integrate cele mai apropiate de mașina dumneavoastră; consultați [Amplasări](@/guide/set-up/setups.md) și [Post-procesare](@/guide/check-and-post/posting.md). CamCraft include fișiere de mașină (`.mch`) pentru mașini de frezat generice, un strung și un centru de strunjire-frezare (un strung cu scule antrenate), precum și pentru mai multe mașini Tormach și alte mașini, și post-procesoare (scripturi `.cps`) pentru Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera și Fanuc Lathe. Pentru o mașină care nu are așa ceva, ghidul pentru contributori [Integrarea unei mașini](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) arată ce înregistrează un fișier de mașină și de unde provin datele lui.

Post-procesorul sistemului actual nu se transferă, iar ceea ce generează el nu trebuie copiat. Recreați mașina într-un fișier `.mch` pe baza manualului propriei mașini și folosiți sau scrieți un post-procesor CamCraft. Nu se importă nimic din fișierele de mașină sau de post-procesor ale altui sistem.

Primul program pe care CamCraft îl post-procesează pentru o mașină se probează ca la orice post-procesor nou: citiți codul G, rulați-l în gol cu arborele principal oprit și cu Z ridicat și rulați-l bloc cu bloc înainte de a tăia ceva. Trecerea verificărilor CamCraft nu este un certificat că mașina dumneavoastră este în siguranță.

## Noțiuni

Sistemul dumneavoastră actual are propriile denumiri pentru acestea; cele din CamCraft sunt:

| Noțiune | În CamCraft |
|---|---|
| O fixare și orientare a piesei | O **amplasare**, cu propria mașină și propriul post-procesor, dacă doriți |
| Sistemul de coordonate al piesei | **work offset** al amplasării, stabilit din **Setup > Origin** |
| Materialul brut | **Stock**, care poate fi preluat dintr-o amplasare anterioară |
| Un pas de așchiere | O **operation**, în lista amplasării |
| O unealtă așchietoare | O **tool** din biblioteca de scule, cu un număr în echipamentul CNC |
| Generatorul fișierului NC | Un **post-procesor** (`.cps`), rulat cu datele mașinii din `.mch` |

CamCraft refuză să post-proceseze când nu poate demonstra că un program este sigur față de modelul, semifabricatul, dispozitivele de prindere și datele mașinii pe care le cunoaște. Acest lucru poate părea mai strict decât sunteți obișnuit; consultați [Când CamCraft refuză](@/guide/reference/refusals.md).

## Ce nu se migrează

Traseele de sculă și programele NC existente nu sunt importate. Operațiile sunt regenerate în CamCraft pornind de la piesă, iar programul este generat din nou de post-procesor. Avansurile, vitezele și fiecare parametru de operație se introduc din nou; țineți vechea fișă de amplasare lângă ecran cât faceți acest lucru. Mașinile și post-procesoarele sunt recreate așa cum este descris mai sus.

## Listă de verificare pentru prima lucrare

1. Instalați și verificați aplicația ([Instalare](@/guide/getting-started/install.md), [Prima rulare](@/guide/getting-started/first-run.md)).
2. Importați lista de scule și comparați-o cu fișa de scule.
3. Importați piesa și verificați o cotă, inclusiv unitatea ei de măsură.
4. Setați mașina, post-procesorul, semifabricatul și work offset-ul ([Amplasări](@/guide/set-up/setups.md)).
5. Adăugați operații și generați-le; citiți diagnosticele.
6. Rulați post-procesorul ([Post-procesare](@/guide/check-and-post/posting.md)). Un refuz este un rezultat, nu un defect: citiți-l ([Refuzuri](@/guide/reference/refusals.md)).
7. Citiți codul G. Faceți o rulare în gol cu arborele principal oprit și Z ridicat, apoi rulați bloc cu bloc pe sistemul de control înainte de a așchia material.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

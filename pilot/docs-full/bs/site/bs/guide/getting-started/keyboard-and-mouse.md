+++
title = "Tastatura i miš"
description = "Sve prečice na tastaturi i pokreti pokazivača, za Windows, Linux i macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica navodi tipke i pokrete pokazivača koje CamCraft danas koristi. Svaki red provjeren je prema kodu. Tipke koriste komandnu tipku platforme: Ctrl na Windowsu i Linuxu, Cmd na macOS-u. Gdje u redu piše **Control**, to je fizička tipka Control na svakoj platformi, a ne Cmd. Sve što nije u nekoj tabeli nalazi se u odjeljku [Još nije dodijeljeno](#not-bound-yet).

## Datoteka i uređivanje

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Novi dokument | Ctrl+N | Cmd+N |
| Otvaranje modela | Ctrl+I | Cmd+I |
| Otvaranje projekta | Ctrl+O | Cmd+O |
| Spremanje | Ctrl+S | Cmd+S |
| Spremanje kao | Ctrl+Shift+S | Cmd+Shift+S |
| Obrada programa postprocesorom | Ctrl+P | Cmd+P |
| Izlaz | Ctrl+Q | Cmd+Q (stavka Quit u meniju aplikacije radi isto) |
| Poništavanje | Ctrl+Z | Cmd+Z |
| Ponavljanje | Ctrl+Y ili Ctrl+Shift+Y | Cmd+Y ili Cmd+Shift+Y |
| Kopiranje odabrane operacije | Ctrl+C | Cmd+C |
| Lijepljenje kopirane operacije | Ctrl+V | Cmd+V |
| Brisanje odabrane stavke | Delete | Fn+Delete (tipka za brisanje unaprijed; nije provjereno na hardveru) |
| Potvrda upisane vrijednosti (polja parametara i budžeta STEP faceta) | Enter | Enter (Return) |

Novi dokument, otvaranje, spremanje, pokretanje postprocesora, izlaz, kopiranje, lijepljenje i brisanje ne rade ništa dok tekstualno polje prima unos s tastature, pa upisano slovo nikada ne otvara dijalog. Poništavanje i ponavljanje rade svugdje.

Tipke koje mijenjaju dokument iza prozora (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P i I) također ne rade ništa dok je otvoren prozor biblioteke, uređivača, postavki ili upita, kao što je biblioteka alata, a statusni red navodi koji prozor drži tipku; tipke za File (New, Open, Save, Post, Quit) i dalje rade.

## Prozori i upiti

Escape zatvara gornji prozor u nizu naslaganih prozora: **Tips**, **Keyboard shortcuts**, **Panel setups**, polje za unos **Set API key** i slične prozore. Jedan pritisak zatvara jedan prozor, nikada onaj ispod njega, a Escape čeka dok je otvoren upit. Zatvaranjem polja za unos **Set API key** ništa se ne sprema.

Enter nikada ne odgovara na upit koji traži odluku. U **Unsaved changes** kliknite **Save**, **Don't Save** ili **Cancel**; u upitu za prepisivanje kliknite **Save As**, **Overwrite** ili **Cancel**. Escape i dugme za zatvaranje znače **Cancel**.

## Operacije

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Generisanje odabrane operacije | Ctrl+G | Cmd+G |
| Simulacija | Ctrl+M | Cmd+M |
| Pretraga naredbi (izvan tekstualnog polja) | S | S |

## Pogled

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Uklapanje cijele scene u pogled | F | F |
| Prebacivanje između perspektivnog i ortografskog prikaza | P | P |
| Zakretanje pogleda za 15 stepeni | Tipke sa strelicama: Left, Right, Up ili Down | Isto |
| Zakretanje pogleda za 90 stepeni | Shift s tipkom sa strelicom | Isto |
| Uvećanje ili umanjenje s faktorom 1.25, oko centra pogleda | PageUp ili PageDown | Isto |
| Mjerenje elemenata: uključivanje ili zatvaranje (izvan tekstualnog polja) | I | I |
| Povećanje veličine sučelja | Ctrl+Plus ili Ctrl+Equals | Cmd+Plus ili Cmd+Equals |
| Smanjenje veličine sučelja | Ctrl+Minus | Cmd+Minus |
| Vraćanje zadane veličine sučelja | Ctrl+0 | Cmd+0 |

## Miš u prozoru prikaza

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Orbitiranje | Prevlačenje lijevom tipkom (nakon pomaka većeg od 4 px) ili prevlačenje srednjom tipkom | Isto. Za prevlačenje srednjom tipkom potrebna je srednja tipka |
| Pomicanje pogleda | Prevlačenje desnom tipkom | Isto |
| Zumiranje | Kotačić miša koji pomiče po linijama ili stranicama, prema kursoru (pogledajte postavke kotačića ispod) | Isto |
| Odabir (odabir modela, ili lica, ivice ili vrha u tim načinima rada) | Lijevi klik bez prevlačenja | Lijevi klik bez prevlačenja |
| Prelazak na standardni pogled pomoću kompasa pogleda | Lijevi klik na vrh ose (kliknite ga ponovo za suprotnu stranu) | Isto |
| Uklapanje svega u pogled pomoću kompasa pogleda | Lijevi klik na **Home** | Isto |
| Orbitiranje pomoću kompasa pogleda | Prevlačenje po kompasu | Isto |

Postavke kotačića nalaze se u **Settings > Navigation**, ispod mapiranja miša:

- **Reverse zoom direction**: zadano isključeno. Obrće smjer zumiranja kotačićem, primicanjem prstiju i prevlačenjem. **SolidWorks** ga uključuje kada odaberete to mapiranje.
- **Zoom to the cursor**: zadano uključeno. Kada je isključeno, zumira se oko centra pogleda.
- **Mouse wheel zoom speed**: zadano 1.00x, od 0.25x do 4.00x. Skalira svaki korak kotačića.
- **Smooth wheel zoom**: zadano uključeno. Kada je isključeno, svaki korak primjenjuje se u jednom kadru.

Tipke sa strelicama te tipke PageUp i PageDown djeluju samo kada je pokazivač iznad pogleda, kada nijedno polje ni kontrola nema fokus tastature i kada nije otvoren nijedan meni ni skočni prozor. Simulacija koja se reproducira zadržava tipke sa strelicama. Otvorena simulacija zadržava PageUp i PageDown.

Redovi Orbitiranje i Pomicanje pogleda prikazuju vlastito mapiranje miša programa CamCraft, koje je zadano. Da promijenite šta rade srednja i desna tipka, otvorite **Settings > Navigation** i odaberite **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD ili HFSS. Lista je ista kao u programu SolidCraft, pa oba programa mogu koristiti isto mapiranje. Red ispod liste opisuje šta miš radi, a red s uputama u pogledu prati mapiranje. Prevlačenje lijevom tipkom orbitira u svakom mapiranju, osim ako mapiranje tom prevlačenju uz pritisnut Shift ili Alt dodjeljuje drugu radnju. Izbor se čuva za vas, a ne u projektu.

Dugmad Orbit, Pan i Zoom zaključavaju alat za **fizički miš**. Taj alat preuzima prevlačenje mišem bilo kojom tipkom miša. Geste direktnim dodirom i na preciznoj dodirnoj podlozi ne koriste ovaj zaključani alat miša.

Običan klik na prazan prostor u načinu rada s modelom poništava odabir. Desni klik u prozoru prikaza ne otvara meni; on započinje desno prevlačenje iz mapiranja miša (zadano pomicanje pogleda), pa desni klik bez pomicanja ne radi ništa.

## Ekran osjetljiv na dodir i dodirna podloga

Na ekranu osjetljivom na dodir, dodir odabire, a prevlačenje jednim prstom orbitira, kao i lijeva tipka. Dva prsta pomiču pogled, a primicanje ili razmicanje prstiju zumira oko centra geste. Gesta dodirom zadržava pogled dok se ne podigne posljednji prst, pa podizanje jednog prsta nikada greškom ne pokreće orbitiranje ni odabir.

Na preciznoj dodirnoj podlozi u sistemu Windows, pomak s dva prsta pomiče pogled, a primicanje ili razmicanje prstiju zumira prema pokazivaču. Kotačić miša i dalje zumira, kao i prije.

Dok gesta traje, red s uputama u pogledu prikazuje komande za dodir ili dodirnu podlogu umjesto komandi za miš ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Ovi pokreti mijenjaju samo pogled: oni nisu koraci za poništavanje.

Zaključani alat miša ne mijenja ove radnje dodirom i na dodirnoj podlozi. Kotačić miša čiji signal stiže kao pomicanje po linijama ili stranicama zadržava radnju zumiranja miša. Dok su prsti na ekranu, unos pripada direktnom dodiru, pa sintetizirano pomicanje ne može dodati drugo pomicanje pogleda ili zumiranje.

## Pomjeranje i rotiranje na traci prozora prikaza

Kada su aktivne ručke Move ili Rotate, držite **Shift** dok prevlačite ručku da biste se vezali za korak **Snap** na traci. Početni korak pomjeranja je 1 mm, a početni korak rotacije je 90 stepeni. Promijenite Snap prema poslu. Udaljenosti pomjeranja prate jedinice koje dokument prikazuje; uglovi su u stepenima.

Za unesenu vrijednost odaberite X, Y ili Z na traci prozora prikaza, unesite udaljenost ili ugao s predznakom, zatim pritisnite **Enter** ili odaberite **Set**. Kada su vidljiva oba skupa ručki, prvo odaberite **Move value** ili **Rotate value**. Vrijednost je relativni pomak ili zakret, a ne apsolutna koordinata. Ispravan unos koristi istu naredbu koja se može poništiti kao i prevlačenje ručke. Neispravan ili beskonačan unos odbija se bez pomjeranja dijela.

## Modifikatori pri odabiru

Odabiri u prozoru prikaza dodaju se geometriji otvorene operacije u načinima rada Face, Edge i Vertex. Običan klik zamjenjuje odabire.

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Zamjena odabira ovim | Klik | Klik |
| Dodavanje lica, vrha ili ivice u odabir | Ctrl+klik ili Shift+klik | Cmd+klik ili Shift+klik |
| Dodavanje jedne ivice, ili njeno uklanjanje ako je već odabrana (način rada Edge) | Ctrl+klik ili Shift+klik | Cmd+klik ili Shift+klik |
| Odabir cijele petlje lica na kojoj leži ivica (način rada Edge) | Dvoklik na ivicu | Dvoklik na ivicu |
| Odabir jednog segmenta mreže umjesto cijelog lanca (način rada Edge, granice) | Alt+klik | Option+klik |
| Uklanjanje ivice iz odabira | Ctrl+klik ili Shift+klik na odabranu ivicu | Cmd+klik ili Shift+klik na odabranu ivicu |

Ovo su geste odabira iz programa SolidCraft.

Kod granice, Ctrl ili Shift (Cmd ili Shift na macOS-u) uključuje ili isključuje odabir, dvoklik na ivicu zatvara odabire oko petlje njihovog lica, a Alt uzima jedan segment, istim tipkama kao gore. Dvoklik na lice uzima tangentna lica. Ctrl-, Cmd- ili Shift-klik na lice ili vrh koji je već odabran ponovo ga uklanja iz odabira, kao i kod ivice.

Na macOS-u je modifikator za odabir Cmd (komandna tipka platforme), pa tipka Control ostaje slobodna za svoje značenje sekundarnog klika.

## Odabir lica ili ivica okvirom

Otvorite operaciju i odaberite način odabira Face ili Edge. Držite Ctrl ili Shift (Cmd ili Shift na macOS-u) i prevlačite lijevom tipkom da biste dodali elemente u njenu geometriju. U mapiranju miša zajedničkom s programom SolidCraft (svako osim vlastitog mapiranja programa CamCraft i OpenSCAD), okvir crta i obično lijevo prevlačenje po praznom prostoru, a lijeva tipka ne pomjera kameru, kao u programu SolidCraft. U vlastitom mapiranju programa CamCraft obično lijevo prevlačenje orbitira. Ova gesta nije dostupna dok je aktivan drugi alat za odabir geometrije: dok je u toku odabir tačke Start/Exit ili bilo koji drugi odabir, prevlačenje ne crta okvir i nikada ne zamjenjuje geometriju obrade operacije.

Prevucite udesno da odaberete elemente koji su u cijelosti unutar okvira. Prevucite ulijevo da odaberete elemente koji su unutar okvira ili ga dodiruju. Skriveni elementi su isključeni, osim ako je uključeno **Pick through**. Odabir dodaje jedan korak za poništavanje.

## Meniji desnog klika

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Operacija u pregledniku: njen meni (radnje i lista za promjenu tipa) | Desni klik na red | Control-klik ili klik s dva prsta |
| Model u pregledniku: korištenje ili prestanak korištenja kao stezne naprave | Desni klik na red | Isto |
| Red Operacije u stezanju: Paste | Desni klik na red | Isto |
| Dugme operacije na traci: prikvačivanje ili otkvačivanje | Desni klik na dugme | Isto |
| Red s porukom o grešci na stranici ili u dijalogu: Copy message | Desni klik na red | Isto |

## Čitači ekrana i redoslijed polja

Svako polje za unos na stranicama operacija ima pristupačno ime za čitače ekrana: oznaku svog reda. Polja na stranici operacije prate redoslijed polja za tipke Tab i Enter. To uključuje broj mostića i ugao konusa kod žičane erozije, vektore i obrtaje orbitiranja kod potopne erozije, EDM skup parametara generatora, broj prolaza za skidanje srha i optimalno opterećenje.

U uskom oknu Properties, na primjer pri 1280 x 720, dugme **Set** za budžet faceta STEP modela i dugme **Edit** za listu alata stezanja ostaju dostupni.

<a id="not-bound-yet"></a>

## Još nije dodijeljeno

Za sljedeće u aplikaciji trenutno nema prečice na tastaturi ni radnje mišem:

- Ctrl s tipkama sa strelicama za pomicanje pogleda.
- Prečica za Paths (putanje alata) i Deviate, ili za komande grupe Setup (stezanje – Setup, pripremak – Stock, koordinatni početak – Origin, alati – Tools).
- Odabir svega (Cmd+A ili Ctrl+A) izvan tekstualnog polja.
- U zadanom mapiranju miša: pomicanje pogleda prevlačenjem uz Ctrl, Shift ili Alt, ili samo srednjom tipkom. Druga mapiranja to imaju.
- Escape ili Enter u uređivaču mašine i uređivaču oblika alata. Oba sadrže skicu izmjena koju vi upisujete, pa je nijedna tipka ne primjenjuje niti odbacuje: koristite **Apply**, **Revert to mounted** ili dugme za zatvaranje.
- Srednji klik bez prevlačenja (ne radi ništa).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

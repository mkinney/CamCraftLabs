+++
title = "Tipkovnica i miš"
description = "Svi tipkovnički prečaci i geste pokazivača za Windows, Linux i macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova stranica navodi tipke i geste pokazivača koje CamCraft trenutačno dodjeljuje. Svaki je redak provjeren prema kodu. Tipke koriste naredbenu tipku platforme: Ctrl u sustavima Windows i Linux, Cmd u sustavu macOS. Gdje u retku piše **Control**, to je fizička tipka Control na svakoj platformi, a ne Cmd. Sve što nije u tablici nalazi se u odjeljku [Još nije dodijeljeno](#not-bound-yet).

## Datoteka i uređivanje

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Novi dokument | Ctrl+N | Cmd+N |
| Otvori model | Ctrl+I | Cmd+I |
| Otvori projekt | Ctrl+O | Cmd+O |
| Spremi | Ctrl+S | Cmd+S |
| Spremi kao | Ctrl+Shift+S | Cmd+Shift+S |
| Generirajte program postprocesorom | Ctrl+P | Cmd+P |
| Izlaz | Ctrl+Q | Cmd+Q (Quit u izborniku aplikacije radi isto) |
| Poništi | Ctrl+Z | Cmd+Z |
| Ponovi | Ctrl+Y ili Ctrl+Shift+Y | Cmd+Y ili Cmd+Shift+Y |
| Kopiraj odabranu operaciju | Ctrl+C | Cmd+C |
| Zalijepi kopiranu operaciju | Ctrl+V | Cmd+V |
| Izbriši odabranu stavku | Delete | Fn+Delete (tipka za brisanje unaprijed; nije provjereno na hardveru) |
| Potvrdi upisanu vrijednost (polja parametara i proračuna faceta za STEP) | Enter | Enter (Return) |

Novo, otvaranje, spremanje, postprocesiranje, izlaz, kopiranje, lijepljenje i brisanje ne rade ništa dok je tekstno polje u fokusu tipkovnice, pa upisano slovo nikada ne otvara dijalog. Poništavanje i ponavljanje rade svugdje.

Tipke koje mijenjaju dokument iza prozora (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P i I) također ne čine ništa dok je otvoren prozor biblioteke, uređivača, postavki ili upita, kao što je biblioteka alata, a statusni redak navodi koji prozor drži tipku; tipke izbornika File (New, Open, Save, Post, Quit) i dalje rade.

## Prozori i upiti

Escape zatvara gornji prozor u nizu naslaganih prozora: **Tips**, **Keyboard shortcuts**, **Panel setups**, unos **Set API key** i slične prozore. Jedan pritisak zatvara jedan prozor, nikada onaj ispod njega, a Escape čeka dok je otvoren upit. Zatvaranjem unosa **Set API key** ne sprema se ništa.

Enter nikada ne odgovara na upit koji traži odluku. U **Unsaved changes** kliknite **Save**, **Don't Save** ili **Cancel**; u upitu za prepisivanje kliknite **Save As**, **Overwrite** ili **Cancel**. Escape i gumb za zatvaranje znače **Cancel**.

## Operacije

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Generiraj odabranu operaciju | Ctrl+G | Cmd+G |
| Simuliraj | Ctrl+M | Cmd+M |
| Pretraži naredbe (izvan tekstnog polja) | S | S |

## Pogled

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Uklopi cijelu scenu u prikaz | F | F |
| Prebaci između perspektivnog i ortografskog prikaza | P | P |
| Zakretanje pogleda za 15 stupnjeva | Tipke sa strelicama: Left, Right, Up ili Down | Isto |
| Zakretanje pogleda za 90 stupnjeva | Shift s tipkom sa strelicom | Isto |
| Povećavanje ili smanjivanje prikaza s faktorom 1.25, oko središta pogleda | PageUp ili PageDown | Isto |
| Mjerenje značajki: aktiviranje ili zatvaranje (izvan tekstnog polja) | I | I |
| Povećavanje mjerila sučelja | Ctrl+Plus ili Ctrl+Equals | Cmd+Plus ili Cmd+Equals |
| Smanjivanje mjerila sučelja | Ctrl+Minus | Cmd+Minus |
| Vraćanje zadanog mjerila sučelja | Ctrl+0 | Cmd+0 |

## Miš u prozoru prikaza

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Orbitiranje | Povlačenje lijevom tipkom (nakon pomaka većeg od 4 px) ili povlačenje srednjom tipkom | Isto. Za povlačenje srednjom tipkom potrebna je srednja tipka |
| Pomicanje pogleda | Povlačenje desnom tipkom | Isto |
| Zumiranje | Kotačić miša koji pomiče po retcima ili stranicama, prema pokazivaču (pogledajte postavke kotačića u nastavku) | Isto |
| Odabir (odabir modela, ili plohe, brida ili vrha u tim načinima rada) | Klik lijevom tipkom bez povlačenja | Klik lijevom tipkom bez povlačenja |
| Prelazak na standardni pogled pomoću kompasa pogleda | Klik lijevom tipkom na vrh osi (ponovni klik za suprotnu stranu) | Isto |
| Uklapanje svega u pogled pomoću kompasa pogleda | Klik lijevom tipkom na **Home** | Isto |
| Orbitiranje pomoću kompasa pogleda | Povlačenje po kompasu | Isto |

Postavke kotačića nalaze se u **Settings > Navigation**, ispod mapiranja miša:

- **Reverse zoom direction**: prema zadanim postavkama isključeno. Obrće smjer zumiranja kotačićem, štipanjem i povlačenjem. **SolidWorks** ga uključuje kada odaberete to mapiranje.
- **Zoom to the cursor**: prema zadanim postavkama uključeno. Kada je isključeno, zumira se oko središta pogleda.
- **Mouse wheel zoom speed**: zadano 1.00x, od 0.25x do 4.00x. Mijenja mjerilo učinka svakog koraka kotačića.
- **Smooth wheel zoom**: prema zadanim postavkama uključeno. Kada je isključeno, svaki se korak kotačića primjenjuje u jednom kadru.

Tipke sa strelicama te tipke PageUp i PageDown djeluju samo kada je pokazivač iznad pogleda, kada nijedno polje ni kontrola nema fokus tipkovnice i kada nije otvoren nijedan izbornik ni skočni prozor. Simulacija koja se reproducira zadržava tipke sa strelicama za sebe. Otvorena simulacija zadržava za sebe tipke PageUp i PageDown.

Redci Orbitiranje i Pomicanje pogleda opisuju vlastito mapiranje miša programa CamCraft, koje je zadano. Da biste promijenili što rade srednja i desna tipka, otvorite **Settings > Navigation** i odaberite **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD ili HFSS. Popis je isti kao u programu SolidCraft, pa oba programa mogu koristiti isto mapiranje. Redak ispod popisa opisuje što miš radi, a redak s uputama u pogledu prati mapiranje. Povlačenje lijevom tipkom orbitira u svakom mapiranju, osim ako mapiranje tom povlačenju uz pritisnutu tipku Shift ili Alt dodjeljuje drugu radnju. Odabir se pamti za vas, a ne u projektu.

Gumbi Orbit, Pan i Zoom uključuju i zadržavaju alat za **fizički miš**. Taj alat preuzima povlačenje mišem bilo kojom tipkom miša. Izravni dodir i geste na preciznoj dodirnoj podlozi ne koriste taj zadržani alat miša.

Običan klik na prazan prostor u načinu rada s modelom poništava odabir. Desni klik u prozoru prikaza ne otvara izbornik; njime počinje povlačenje desnom tipkom prema mapiranju miša (zadano je pomicanje pogleda), pa desni klik bez pomaka ne radi ništa.

## Zaslon osjetljiv na dodir i dodirna podloga

Na zaslonu osjetljivom na dodir dodir prstom odabire, a povlačenje jednim prstom orbitira, kao i lijeva tipka miša. Dva prsta pomiču pogled, a štipanje zumira oko središta geste. Gesta dodirom zadržava pogled dok se ne podigne posljednji prst, pa podizanje jednog prsta nikada ne pokreće zabunom orbitiranje ni odabir.

Na preciznoj dodirnoj podlozi u sustavu Windows pomicanje s dva prsta pomiče pogled, a štipanje zumira prema pokazivaču. Kotačić miša i dalje zumira, kao i prije.

Dok gesta traje, redak s uputama u pogledu prikazuje upravljanje dodirom ili dodirnom podlogom umjesto upravljanja mišem ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Ti pokreti mijenjaju samo pogled: nisu koraci za poništavanje.

Zadržani alat miša ne mijenja te radnje dodirom i dodirnom podlogom. Kotačić miša čiji ulaz stiže kao pomicanje po retcima ili stranicama zadržava radnju Zoom miša. Izravni dodir upravlja unosom dok su prsti na zaslonu, pa emulirano pomicanje kotačićem ne može dodati drugo pomicanje pogleda ili zumiranje.

## Pomicanje i rotiranje pomoću šipke prozora prikaza

Kada su aktivne ručke Move ili Rotate, držite **Shift** dok povlačite ručku kako bi se pomak hvatao na korak **Snap** sa šipke. Početni korak pomicanja je 1 mm; početni korak rotacije je 90 stupnjeva. Promijenite Snap prema potrebama posla. Udaljenosti pomicanja prate prikazane jedinice dokumenta; kutovi su u stupnjevima.

Za upisanu vrijednost odaberite X, Y ili Z na šipki prozora prikaza, unesite udaljenost ili kut s predznakom, a zatim pritisnite **Enter** ili odaberite **Set**. Ako su vidljiva oba skupa ručki, najprije odaberite **Move value** ili **Rotate value**. Vrijednost je relativni pomak ili zakret, a ne apsolutna koordinata. Valjan unos koristi istu naredbu, koja se može poništiti, kao i povlačenje ručke. Nevaljan unos ili unos koji nije konačan broj odbija se, a dio se ne pomiče.

## Modifikatorske tipke pri odabiru

Odabiri u prozoru prikaza dodaju se geometriji otvorene operacije u načinima rada Face, Edge i Vertex. Običan klik zamjenjuje odabire.

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Zamjena odabira ovim jednim | Klik | Klik |
| Dodavanje plohe, vrha ili brida odabirima | Ctrl+klik ili Shift+klik | Cmd+klik ili Shift+klik |
| Dodavanje jednog brida ili njegovo uklanjanje ako je već odabran (način rada Edge) | Ctrl+klik ili Shift+klik | Cmd+klik ili Shift+klik |
| Odabir cijele petlje plohe na kojoj leži brid (način rada Edge) | Dvoklik na brid | Dvoklik na brid |
| Odabir jednog segmenta mreže umjesto cijelog lanca (način rada Edge, granice obrade) | Alt+klik | Option+klik |
| Uklanjanje brida iz odabira | Ctrl+klik ili Shift+klik na odabrani brid | Cmd+klik ili Shift+klik na odabrani brid |

To su geste za odabir iz programa SolidCraft.

Kod granice obrade Ctrl ili Shift (Cmd ili Shift na macOS-u) uključuje ili isključuje odabir, dvoklik na brid zatvara odabire oko petlje njihove plohe, a Alt uzima jedan segment; tipke su iste kao gore. Dvoklik na plohu uzima tangentne plohe. Klik uz Ctrl, Cmd ili Shift na već odabranu plohu ili vrh ponovno ih uklanja iz odabira, kao i kod brida.

Na macOS-u modifikatorska tipka za odabir je Cmd (naredbena tipka platforme), pa Control ostaje slobodan za svoje značenje sekundarnog klika.

## Odabir ploha ili bridova okvirom

Otvorite operaciju i odaberite način odabira Face ili Edge. Držite Ctrl ili Shift (Cmd ili Shift na macOS-u) i povlačite lijevom tipkom kako biste značajke dodali njezinoj geometriji. U mapiranju miša koje je zajedničko s programom SolidCraft (svako osim vlastitog mapiranja programa CamCraft i mapiranja OpenSCAD) i obično povlačenje lijevom tipkom po praznom prostoru crta okvir, a lijeva tipka ne pomiče kameru, kao u programu SolidCraft. U vlastitom mapiranju programa CamCraft obično povlačenje lijevom tipkom orbitira. Ta gesta nije dostupna dok je aktivan neki drugi birač geometrije: dok odabir točke Start/Exit ili bilo koji drugi birač prikuplja odabire, povlačenje ne crta okvir i nikada ne zamjenjuje geometriju obrade operacije.

Povucite udesno kako biste odabrali značajke koje su u cijelosti unutar okvira. Povucite ulijevo kako biste odabrali značajke koje su unutar njega ili ga dodiruju. Skrivene značajke su izuzete, osim ako je uključeno **Pick through**. Odabir dodaje jedan korak za poništavanje.

## Izbornici desnog klika

| Radnja | Windows/Linux | macOS |
|---|---|---|
| Operacija u pregledniku: njezin izbornik (radnje i popis za promjenu vrste) | Desni klik na redak | Control-klik ili klik s dva prsta |
| Model u pregledniku: korištenje ili prestanak korištenja kao stezne naprave | Desni klik na redak | Isto |
| Redak Operations (operacije) nekog stezanja: Paste | Desni klik na redak | Isto |
| Gumb operacije na vrpci: prikvačivanje ili otkvačivanje | Desni klik na gumb | Isto |
| Redak s porukom o pogrešci na stranici ili u dijaloškom okviru: Copy message | Desni klik na redak | Isto |

## Čitači zaslona i redoslijed polja

Svako polje za unos na stranicama operacija ima pristupačni naziv za čitače zaslona: oznaku svojeg retka. Polja na stranici operacije slijede redoslijed polja za tipke Tab i Enter. To uključuje broj mostića i kut konusa kod erozije žicom, vektore i broj krugova orbitiranja kod uronske erozije, EDM režim obrade, broj prolaza pri skidanju srha i optimalno opterećenje.

U uskom oknu Properties, na primjer pri 1280 x 720, gumb **Set** za proračun faceta za STEP i gumb **Edit** za popis alata stezanja ostaju dostupni.

<a id="not-bound-yet"></a>

## Još bez dodijeljenih tipki

Za sljedeće u aplikaciji zasad nema dodijeljene tipke ni radnje mišem:

- Ctrl s tipkama sa strelicama za pomicanje pogleda.
- Prečac za Paths i Deviate ili za naredbe grupe Setup (Setup, Stock, Origin, Tools).
- Odabir svega (Cmd+A ili Ctrl+A) izvan tekstnog polja.
- U zadanom mapiranju miša: pomicanje pogleda povlačenjem uz Ctrl, Shift ili Alt ili samo srednjom tipkom. Druga mapiranja to imaju.
- Escape ili Enter u uređivaču stroja i uređivaču oblika alata. Oba sadrže radnu verziju koju upisujete, pa je nijedna tipka ne primjenjuje niti odbacuje: upotrijebite **Apply**, **Revert to mounted** ili gumb za zatvaranje.
- Klik srednjom tipkom bez povlačenja (ne radi ništa).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

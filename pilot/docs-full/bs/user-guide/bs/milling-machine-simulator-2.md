> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testiranje u igri Milling Machine Simulator 2

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Igra Milling Machine Simulator 2 ima "Five-axis CNC mill" (petoosnu CNC glodalicu): horizontalnu glodalicu u izvedbi mašine Grob G550. CamCraft ima datoteku s opisom mašine za nju i njene programe obrađuje postprocesorom Fanuc. Ovaj vodič objašnjava kako obraditi program postprocesorom, kako ga prvi put pokrenuti u igri i šta provjeriti. Rad se vodi u issueu #7522. Tamo nam javite šta vidite.

CamCraft još nije isproban u igri. Svaki program smatrajte neprovjerenim dok ne pokrenete komplet programa za prazan hod opisan u nastavku.

## Mašina

- **Datoteka s opisom mašine:** `Horizontal 5-axis A/B (G550-style, MMS2)` u biblioteci mašina (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Ose:** vreteno je horizontalno, duž ose Z. X je horizontalna, a Y je usmjerena prema gore. Stol se nalazi na zakretnoj ruci (A, oko X, od -45 do +225 deg). Obrtni stol (B) nalazi se na toj ruci i okreće se bez ograničenja.
- **Pri A0 B0 stol je okrenut prema gore.** B se tada okreće oko vertikalne linije (Y). Pri A90 površina stola gleda prema vretenu.
- **Hodovi osa:** X 510, Y 825, Z 1350 mm (brojevi koje igra prikazuje).
- **Upravljačka jedinica:** G-kod u stilu Fanuc s upravljanjem vrhom alata u 5 osa (`G43.4`). Program zadaje vrh alata u odnosu na nultu tačku radnog predmeta, a upravljačka jedinica okreće A i B i pomjera X, Y i Z tako da vrh ostaje na putanji. Igra postavlja nultu tačku radnog predmeta pri A0 B0.

Vrijednosti koje nisu poznate označene su s EXAMPLE u datoteci s opisom mašine ili nisu navedene (vidite "Otvorena pitanja").

## Priprema skupa stezanja i operacija u CamCraftu

1. **Mašina:** odaberite `Horizontal 5-axis A/B (G550-style, MMS2)` za stezanje. Njen postprocesor je `Fanuc`.
2. **Opcija postprocesora:** u opcijama postprocesora Fanuc (grupa "Behavior") postavite **Tool offset words** na **Mounted tool**. Igra uzima dužinu i radijus alata koji je u vretenu, pa postprocesor tada ispisuje `G43`, `G43.4` i `G41`/`G42` bez riječi `H` i bez riječi `D`. Uz ovu opciju postprocesor odbija kompenzaciju habanja: igra primjenjuje puni radijus alata. Iz komandne linije: `--option toolOffsetWords=mounted`.
3. **Nulta tačka radnog predmeta (WCS):** X, Y i Z u programu moraju biti isti kao X, Y i Z u igri pri A0 B0. Zakrenite koordinatni sistem obratka (WCS) stezanja tako da:
   - osa X koordinatnog sistema obratka (WCS X) ide duž ose X mašine (slijeva nadesno kada ste okrenuti prema stolu);
   - osa Y koordinatnog sistema obratka (WCS Y) usmjerena je prema gore, iz površine stola (za dio modeliran s osom Z prema gore, WCS Y je +Z modela);
   - osa Z koordinatnog sistema obratka (WCS Z) usmjerena je od dijela prema vretenu (horizontalno).

   Prije nego što pokrenete postprocesor, provjerite trijadu osa koordinatnog sistema obratka (WCS) u prozoru prikaza. Gornja površina dijela tada se dostiže pri A90. Operacija u 3 ose pri A0 B0 izvodi rez na površini dijela koja gleda prema vretenu.
4. **Koordinatni početak:** postavite koordinatni početak WCS-a na osu B (središte obrtnog stola) gdje je to moguće, na primjer u središte gornje površine pripremka. Vlastita provjera zakretanja obratka u CamCraftu pretpostavlja da linije osa A i B prolaze kroz koordinatni početak. Izlaz `G43.4` ne zavisi od toga: igra drži vrh alata u odnosu na nultu tačku radnog predmeta koju ste postavili.

## Pokretanje postprocesora

Pokrenite postprocesor kao i obično i sačuvajte program kao datoteku `.nc`. Program:

- počinje s `%` i brojem `O` te ispisuje `G21` (mm);
- uključuje `G43.4` prije prvog kretanja sa zakretanjem i ispisuje A i B u blokovima `G00`/`G01`; posmak je u mm/min (`G94`);
- ispisuje uglove A i B mašine (pozitivan A okreće površinu stola prema vretenu, vidite "Otvorena pitanja");
- dopušta da B pređe 360 deg: B ide najkraćim putem od posljednjeg ugla, pa prolaz preko B 180 nastavlja na 190, a ne vraća se na -170;
- između operacija podiže Z pomoću `G91 G28 Z0` i vraća A i B na nulu. Kada je B u tom trenutku na 270 ili 360, vraća se za toliko pri podignutoj osi Z.

CamCraft odbija pokrenuti postprocesor za sljedeće i u poruci to imenuje:

- ugao A izvan opsega -45..225 deg;
- rez koji bi okrenuo A ili B za mnogo više nego što se mijenja njegova osa alata. To se dešava blizu A90, gdje B nema značenje: ako putanja prelazi preko središnje linije stola dok je alat usmjeren duž te linije, B se tu mora okrenuti za pola okretaja. Podijelite putanju ili izvršite zakretanje alata od vertikale;
- fiksni ciklus sa zakretanjem (`G81`-`G89` uz aktivan `G43.4`).

## Učitavanje u igru

Kopirajte datoteku `.nc` u folder iz kojeg igra čita svoje programe i otvorite je na petoosnoj glodalici. Igra prikazuje blokove na svom ekranu.

## Prvi sigurni test: komplet programa za prazan hod

Prvo koristite programe iz `docs/tester-kits/horizontal-ab-5axis-mms2/`. Oni drže vrh alata najmanje 10 mm od kocke od 100 mm i nikada ne izvode rez. U README datoteci tog foldera pročitajte šta radi svaki program.

1. Postavite kocku od 100 mm na stol, centriranu na osi B. Koristite alat prečnika najviše 10 mm i dužine najviše 80 mm.
2. Pri A0 B0 postavite G54 u središte gornje površine kocke. **Za prvo pokretanje postavite G54 Y 100 mm više od te površine.** Sve se tada izvodi 100 mm iznad kocke.
3. Pokrenite `indexed_faces.nc` u režimu **blok po blok** sa **smanjenim override-om posmaka i brzog hoda**, ako ih igra ima. Pogledajte svaki blok prije nego što pokrenete sljedeći.
4. Kada prvo pokretanje prođe dobro, vratite G54 Y na površinu i ponovo pokrenite program. Zatim na isti način pokrenite `tcp_cone.nc`.

## Šta provjeriti

- **Program se učitava.** Javite nam ako igra odbije `%`, red `O0001`, `G43 Z200.` bez `H` ili bilo koji drugi blok. Navedite taj red.
- **Smjer +A.** Kod prvog bloka `A90.` površina stola mora se okrenuti prema vretenu. Ako se okreće od njega, zaustavite: predznak ose A u datoteci s opisom mašine pogrešan je za igru.
- **Smjer +B.** U `indexed_faces.nc` blok `B90.` dovodi prema vretenu onu površinu kocke koja je bila na +X (pri A0 B0). Ako dođe površina -X, predznak ose B je pogrešan.
- **Upravljanje vrhom alata.** U `tcp_cone.nc` vrh alata mora ostati u jednoj tački dok se A i B okreću. U `indexed_faces.nc` četiri kvadrata iznad gornje površine (B0, B90, B180, B-90) moraju ležati na istom mjestu kocke.
- **B nastavlja dalje.** B raste do 270 na bočnim stranama i do 360 na konusu. Ne smije se vratiti nazad kod 180.
- **Bez sudara.** CamCraft je provjerio tijelo alata samo u odnosu na kocku. Ne poznaje oblik zakretne ruke, stola ni kućišta vretena. Pratite ih pri zakretanju ose A prema -45 i prema 90.

## Šta CamCraft ovdje ne provjerava

- `camcraft-sim` ne može čitati programe s riječima A i B, pa se simulacija pripremka na njima ne izvršava. Testovi iz kompleta za testere provjeravaju tijelo alata u odnosu na kocku pomoću vlastitog modela.
- Provjera mašine u CamCraftu ocjenjuje hod ose A, granu rješenja zglobova za svako kretanje te X, Y i Z onako kako ih program zadaje (vrh alata u odnosu na nultu tačku radnog predmeta). Ne ocjenjuje položaje klizača uz `G43.4`: igra pretvara vrh alata u položaje klizača, a CamCraft ne zna gdje se nalaze središta obrtnih osa. Program koji prođe provjeru ipak može u igri dostići granicu hoda klizača.

## Otvorena pitanja

Odgovorite na njih na #7522. Svaki odgovor mijenja datoteku s opisom mašine, a neki mijenjaju i program.

1. Gdje se nalazi linija ose A u odnosu na nultu tačku mašine i gdje je središte stola B? Koliko je gornja površina stola iznad središta B?
2. U kojem se smjeru okreće stol za +A, a u kojem za +B?
3. Koje su brzine brzog hoda i najveći posmak za X, Y, Z (mm/min) te za A i B (deg/min)?
4. Gdje se vrši izmjena alata? Gdje je Z0 mašine: je li to položaj odmicanja alata, dalje od stola?
5. Da li igra odbija ili zanemaruje riječ `H` uz `G43`/`G43.4` i riječ `D` uz `G41`/`G42`?
6. Da li se prikaz ose B vraća na početak na 360 deg ili zadržava vrijednost kroz više okretaja (na primjer 720)?
7. Koliki je najveći broj obrtaja vretena i koliko ima mjesta za alat u magacinu?
8. Da li igra prihvata `%` i red s brojem `O` na početku programa?

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

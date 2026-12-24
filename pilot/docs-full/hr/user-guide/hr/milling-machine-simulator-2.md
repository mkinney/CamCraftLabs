> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testiranje u igri Milling Machine Simulator 2

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Igra Milling Machine Simulator 2 ima "Five-axis CNC mill" (petoosnu CNC glodalicu): horizontalnu glodalicu rasporeda kao Grob G550. CamCraft za nju ima datoteku stroja i njezine programe izrađuje postprocesorom za Fanuc. Ovaj vodič objašnjava kako postprocesorom izraditi program, kako ga prvi put pokrenuti u igri i što provjeriti. Taj se posao vodi u prijavi (issue) #7522. Ondje nam javite što vidite.

CamCraft još nije isproban s igrom. Smatrajte svaki program neprovjerenim dok ne pokrenete komplet za probu u zraku opisan u nastavku.

## Stroj

- **Datoteka s opisom stroja:** `Horizontal 5-axis A/B (G550-style, MMS2)` u biblioteci strojeva (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Osi:** vreteno je vodoravno, uzduž osi Z. X je vodoravna, Y je usmjerena prema gore. Stol se nalazi na zakretnom kraku (A, oko X, od -45 do +225 deg). Okretni stol (B) nalazi se na kraku i okreće se bez ograničenja.
- **Pri A0 B0 stol je okrenut prema gore.** B se tada okreće oko okomite linije (Y). Pri A90 ploha stola gleda prema vretenu.
- **Hodovi:** X 510, Y 825, Z 1350 mm (brojevi koje prikazuje igra).
- **Upravljačka jedinica:** G-kod u stilu Fanuca s upravljanjem središnjom točkom alata u 5 osi (`G43.4`). Program zadaje vrh alata u odnosu na nultočku obratka, a upravljačka jedinica zakreće A i B te pomiče X, Y i Z tako da vrh ostaje na putanji alata. Igra postavlja nultočku obratka pri A0 B0.

Vrijednosti koje nisu poznate označene su s EXAMPLE u datoteci s opisom stroja ili nisu navedene (pogledajte "Open questions" (Otvorena pitanja)).

## Priprema posla u CamCraftu

1. **Stroj:** za postavku odaberite `Horizontal 5-axis A/B (G550-style, MMS2)`. Njegov je postprocesor `Fanuc`.
2. **Opcija postprocesora:** u opcijama postprocesora Fanuc (grupa "Behavior") postavite **Tool offset words** na **Mounted tool**. Igra uzima duljinu i polumjer alata koji je u vretenu, pa postprocesor tada ispisuje `G43`, `G43.4` i `G41`/`G42` bez riječi `H` i bez riječi `D`. Uz tu opciju postprocesor odbija kompenzaciju trošenja alata: igra primjenjuje puni polumjer alata. Iz naredbenog retka: `--option toolOffsetWords=mounted`.
3. **Nultočka obratka (WCS):** X, Y i Z u programu moraju biti jednaki onima u igri pri A0 B0. Zakrenite WCS postavke tako da:
   - WCS X ide uzduž osi X stroja (slijeva nadesno kad ste okrenuti prema stolu);
   - WCS Y usmjerena je prema gore, iz plohe stola (za dio modeliran sa Z prema gore, WCS Y je +Z modela);
   - WCS Z usmjerena je od dijela prema vretenu (vodoravno).

   Prije postprocesiranja provjerite trijadu osi WCS u prozoru prikaza. Gornja ploha dijela tada se doseže pri A90. Operacija u 3 osi pri A0 B0 obrađuje plohu dijela koja gleda prema vretenu.
4. **Ishodište:** postavite ishodište WCS-a na os B (središte okretnog stola) gdje je to moguće, na primjer u središte gornje plohe pripremka. CamCraftova vlastita provjera zakretanja pretpostavlja da linije osi A i B prolaze kroz ishodište. Izlaz `G43.4` ne ovisi o tome: igra drži vrh u odnosu na nultočku obratka koju postavite.

## Postprocesiranje

Postprocesirajte kao i obično i spremite program kao datoteku `.nc`. Program:

- počinje sa `%` i brojem `O` te ispisuje `G21` (mm);
- uključuje `G43.4` prije prvog nagnutog pomaka i ispisuje A i B u blokovima `G00`/`G01`; posmak je u mm/min (`G94`);
- ispisuje kutove A i B stroja (pozitivan A zakreće plohu stola prema vretenu, pogledajte "Open questions" (Otvorena pitanja));
- dopušta da B prijeđe 360 deg: B ide najkraćim putem od posljednjeg kuta, pa prolaz preko B 180 nastavlja na 190, a ne natrag na -170;
- između operacija podiže Z s pomoću `G91 G28 Z0` i zakreće A i B natrag na nulu. Ako B tada stoji na 270 ili 360, zakreće se natrag za toliko na podignutom Z.

CamCraft odbija postprocesirati sljedeće i u poruci imenuje ono što odbija:

- A izvan raspona -45..225 deg;
- rez pri kojem bi se A ili B zakrenuli mnogo više nego što se mijenja njegova os alata. To se događa blizu A90, gdje B nema značenje: ako putanja alata prelazi preko središnje linije stola dok je alat usmjeren uzduž nje, B se tamo mora zakrenuti za pola okretaja. Podijelite putanju alata ili nagnite alat od okomice;
- nagnuti ugrađeni ciklus obrade (`G81`-`G89` uz `G43.4`).

## Učitavanje u igru

Kopirajte datoteku `.nc` u mapu iz koje igra čita svoje programe i otvorite je na glodalici s pet osi. Igra prikazuje blokove na svom zaslonu.

## Prvi sigurni test: komplet za probu u zraku

Najprije upotrijebite programe iz `docs/tester-kits/horizontal-ab-5axis-mms2/`. Oni drže vrh najmanje 10 mm od kocke od 100 mm i nikada ne režu. U datoteci README u toj mapi pročitajte što radi svaki program.

1. Stavite kocku od 100 mm na stol, centriranu na os B. Upotrijebite alat promjera najviše 10 mm i duljine najviše 80 mm.
2. Pri A0 B0 postavite G54 u središte gornje plohe kocke. **Za prvo pokretanje postavite G54 Y 100 mm više od te plohe.** Sve se tada izvodi 100 mm iznad kocke.
3. Pokrenite `indexed_faces.nc` u načinu **single block** (blok po blok) uz **nisko postavljen override posmaka i brzog hoda**, ako ih igra ima. Promatrajte izvođenje svakog bloka prije nego što pokrenete sljedeći.
4. Kad prvo pokretanje prođe dobro, vratite G54 Y na plohu i ponovno pokrenite program. Zatim na isti način pokrenite `tcp_cone.nc`.

## Što provjeriti

- **Program se učitava.** Javite nam ako igra odbije `%`, redak `O0001`, `G43 Z200.` bez `H` ili bilo koji drugi blok. Navedite taj redak.
- **Smjer +A.** Kod prvog bloka `A90.` ploha stola mora se zakrenuti prema vretenu. Ako se zakrene od njega, zaustavite: predznak osi A u datoteci s opisom stroja pogrešan je za igru.
- **Smjer +B.** U `indexed_faces.nc` blok `B90.` dovodi prema vretenu plohu kocke koja je bila na +X (pri A0 B0). Ako dođe ploha -X, predznak osi B je pogrešan.
- **Upravljanje središnjom točkom alata.** U `tcp_cone.nc` vrh mora ostati u jednoj točki dok se A i B zakreću. U `indexed_faces.nc` četiri kvadrata iznad gornje plohe (B0, B90, B180, B-90) moraju ležati na istom mjestu kocke.
- **B nastavlja dalje.** B raste do 270 na bočnim stranama i do 360 na stošcu. Kad dosegne 180, ne smije se početi okretati natrag.
- **Nema sudara.** CamCraft je provjerio tijelo alata samo u odnosu na kocku. Ne poznaje oblik zakretnog kraka, stola ni kućišta vretena. Promatrajte ih kad se A naginje prema -45 i prema 90.

## Što CamCraft ovdje ne provjerava

- `camcraft-sim` ne može čitati programe s riječima A i B, pa se simulacija pripremka za njih ne izvodi. Testovi u kompletu za testere provjeravaju tijelo alata u odnosu na kocku vlastitim modelom.
- CamCraftova provjera stroja ocjenjuje hod osi A, granu rješenja zglobova za svaki pomak te X, Y i Z kako ih navodi program (vrh u odnosu na nultočku obratka). Ne ocjenjuje položaje klizača uz `G43.4`: igra pretvara vrh u položaje klizača, a CamCraft ne zna gdje su središta rotacije. Program koji prođe provjeru ipak može u igri doći do granice hoda klizača.

## Otvorena pitanja

Odgovorite na njih u #7522. Svaki odgovor mijenja datoteku s opisom stroja, a neki mijenjaju i program.

1. Gdje se nalazi linija osi A u odnosu na nultočku stroja i gdje je središte stola B? Koliko je gornja strana stola iznad središta B?
2. U kojem se smjeru stol okreće za +A i za +B?
3. Kolike su brzine brzog hoda i najveći posmak za X, Y, Z (mm/min) te za A i B (deg/min)?
4. Gdje se obavlja izmjena alata? Gdje je Z0 stroja: je li to položaj povrata alata, dalje od stola?
5. Odbija li ili zanemaruje li igra riječ `H` uz `G43`/`G43.4` i riječ `D` uz `G41`/`G42`?
6. Počinje li prikaz osi B ispočetka na 360 deg ili zadržava vrijednost s više okretaja (na primjer 720)?
7. Koliki je najveći broj okretaja vretena i koliko ima mjesta za alat?
8. Prihvaća li igra `%` i redak s brojem `O` na početku programa?

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

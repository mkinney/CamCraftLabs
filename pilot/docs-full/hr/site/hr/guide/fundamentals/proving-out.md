+++
title = "Probna provjera programa"
description = "Simulacija, verifikacija i značenje njezinih odbijanja, probni hod, rad blok po blok i provjera prvog komada."
weight = 7
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

Program je tvrdnja da je putanja alata sigurna i da uklanja pravi materijal. Dokažite to u fazama, od kojih je svaka jeftinija od sudara:

1. **Simulate** rezanje pripremka i usporedite rezultat s modelom.
2. **Probni hod** na stroju s isključenim vretenom i alatom znatno iznad dijela (primjerice s podignutim Z offsetom), pri čemu pratite cijelu putanju alata kako biste uočili bilo što neočekivano.
3. **Blok po blok** izvedite prve rezove: redak po redak, s nisko postavljenim overrideom posmaka i brzog hoda, s rukom na tipki za zaustavljanje i prateći preostali put.
4. **Prvi komad.** Izradite jedan dio, izmjerite ga i tek tada pokrenite seriju.

Softver provjerava podatke o modelu, pripremku, alatu i stroju koji su mu zadani. Ne može vidjeti stezaljku koju ste zaboravili unijeti ni pogrešnu duljinu alata.

## Što CamCraft radi

- **Simulate** izvodi program na pripremku. **Deviate** bojama označava gdje je preostao materijal ili gdje je program zarezao u dio, a **Frame rest** i **Frame gouge** vode na najlošije mjesto za svaki od ta dva slučaja. **Paths** zajedno prikazuje putanje alata spremljene u predmemoriji.
- **Verify** (verifikacija) pokreće se pri **Post**. Program zapisuje samo kada je svaka operacija generirana i ažurna, nijedna nema upozorenje koje blokira i cijeli program prolazi provjeru: nema zarezivanja u dio, nijedno gibanje ne udara u napravu, nijedan brzi hod ne prolazi kroz pripremak i nijedno gibanje ne prelazi ograničenje koje navodi postavljeni stroj. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).
- **Što znači odbijanje.** Poruka navodi operaciju i problem. Odbijanje zbog zarezivanja znači da je simulirani alat uklonio materijal modela; odbijanje zbog upozorenja navodi označena gibanja, koja su označena u prozoru prikaza. Tablica čestih poruka nalazi se u odjeljcima [Tumačenje odbijanja](@/guide/reference/refusals.md) i [Otklanjanje poteškoća](@/guide/reference/troubleshooting.md).
- **Zašto odbiti, a ne samo upozoriti.** Upozorenje u dijaloškom okviru korisnik jednostavno potvrdi klikom i program se ipak postprocesira. Kada bi izlaz mogao odvesti alat u dio ili napravu, CamCraft ne zapisuje ništa i postojeću datoteku ostavlja netaknutom. Savjetodavne napomene prikazuju se na operaciji i ne zaustavljaju postprocesiranje. Primjeri su kvaliteta površine s obzirom na šiljke (scallop), udaljenost traženja sonde, doseg spiralnih žljebova, odabir ulaza alata i zahvat. Pročitajte te napomene prije rezanja; napomena ne zamjenjuje provjere sudara.
- **"Not judged" (nije ocijenjeno) nije isto što i "fine" (u redu).** Pretraga skrivenog materijala koja dosegne svoje ograničenje prijavljuje se kao neocijenjena i zaustavlja postprocesiranje. Nikada se ne računa kao nula preostalog materijala. Ako se simulacija pripremka za program ne može dovršiti, prijavljuje se razlog. Postprocesiranje se može nastaviti samo kada ažurne provjere operacija pokrivaju program i ostale obvezne provjere prolaze; u suprotnom se odbija. U načinu Envelope, pravocrtni rez okomito postavljenim (nenagnutim) vretenastim glodalom s ravnim dnom ili torusnim glodalom provjerava se na zarezivanje u odnosu na tijelo modela; svaki lučni rez ili rez s nagnutim alatom tim se alatima iz sigurnosnih razloga odbija kao zarezivanje. Za 3D Finish Waterline s tim glodalima Envelope zatim mjeri preostali materijal: tragovi stepenica između razina prikazuju se kao napomena o šiljcima (scallop), a materijal u kutu koji je tješnji od glodala imenuje se (MCP vrsta `rest_unformed`) i zaustavlja postprocesiranje. Za svaki drugi rez glodalom s ravnim dnom ili torusnim glodalom Envelope ne mjeri preostali materijal. Nakon dovršene provjere geometrije za okomiti alat prijavljuje `flat or bull-nose rest unmeasured from move <n>` (MCP vrsta `rest_unjudged`) i zaustavlja postprocesiranje, umjesto da preostali materijal smatra nulom. Lučni rez ili rez s nagnutim alatom koji se ne može ocijeniti umjesto toga prijavljuje zarezivanje, bez ovog upozorenja o preostalom materijalu. (3D Finish prihvaća vretenasto glodalo s ravnim dnom ili torusno glodalo samo u svojem uzorku Waterline; ostale operacije glodanja u načinu Envelope i dalje zahtijevaju kuglasta glodala.)
- **Materijal koji kuglasto glodalo ne može doseći.** Pri prolazu okomitim kuglastim glodalom, materijal skriven ispod materijala samog dijela - zatvoreni poprečni provrt, podrez - koji kuglasto glodalo ni u jednom položaju odozgo ne može dotaknuti a da ne zareže dio iznad njega, imenuje se uz svoju dubinu i mjesto (MCP vrsta `beyond_reach`) i ne zaustavlja postprocesiranje: mora ga obraditi drugo stezanje ili glodalo za podreze. Pri nagnutom prolazu taj materijal ostaje preostali materijal tog prolaza i zaustavlja postprocesiranje; kod kuglastog glodala s oslobođenim vratom doseg završava kod vrata, pa postprocesiranje zaustavlja i materijal ispod nadvoja ispod kojeg bi vrat mogao proći.
- **Planovi stezanja** za operatera navode alate svakog stezanja prema redoslijedu izmjene, uz procijenjeno vrijeme.

Prolazak svih provjera nije jamstvo. Na svakom novom programu provedite gore navedene korake: probni hod, rad blok po blok i provjeru prvog komada.

## Simulacija pripremka u CamCraftu

Ove točke opisuju što simulacija pripremka radi u ovom izdanju:

- Kada je redak Stock aktivnog stezanja skriven u pregledniku Browser, u retku ispod kontrola za reprodukciju simulacije piše: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Pripremak je skriven, pa se uklanjanje materijala ne prikazuje. Da biste ga vidjeli, prikažite redak Stock u pregledniku Browser.)
- Kada program ima više od jednog stezanja, simulacija prikazuje neobrađeni pripremak. To služi samo za prikaz. Na kartici reprodukcije piše "Uncut stock shown (display only)" (prikazan je neobrađeni pripremak, samo za prikaz), a redak iznad prikaza navodi pripremak koji operacije koriste, na primjer "the operations of Setup2 use what Setup1 leaves behind" (operacije drugog stezanja koriste ono što ostane nakon prvog stezanja). To navodi i stranica postavki takvog stezanja.
- Modul polja (field engine) duge prolaze i duboka poniranja širokog alata reže u dijelovima. Kratko gibanje širokog alata također reže. Prije je modul polja odbijao gibanja koja je modul stupaca (column engine) rezao.
- Stranica pripremka koja je za nekoliko koraka broja s pomičnim zarezom dulja od cijelog broja ćelija ne dobiva dodatni stupac, sloj ni ćeliju za ocjenu.
- Rezano dno koje leži na rešetki uzoraka metodom pokretnih tetraedara (marching tetrahedra) pretvara se u mrežu koja čini valjano zatvoreno tijelo, i onda kada njegovi uzorci očitavaju sićušne vrijednosti obaju predznaka.
- Provjera zatvorenosti mreže odbija brid na četiri ili više faseta, a ne samo brid s neparnim brojem faseta. Takva se mreža tada izrađuje rezervnom metodom pokretnih tetraedara (marching tetrahedra).
- Izvoz pripremka zapisuje mrežu obrađenog pripremka kao zatvoreno tijelo, i ondje gdje su njezini vrhovi bliži jedan drugome od preciznosti brojeva s pomičnim zarezom u STL datoteci. Prije zapisivanja spaja i provjerava vrhove koji se u datoteci stapaju.
- Okomiti brzi hod pri glodanju koji prolazi kroz gotovi dio blokira se. Starije predmemorije završne obrade moraju se ponovno generirati.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

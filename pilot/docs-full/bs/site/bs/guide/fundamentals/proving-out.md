+++
title = "Isprobavanje programa"
description = "Simulacija, provjera i značenje njenih odbijanja, probni hod na prazno, rad rečenicu po rečenicu i provjera prvog komada."
weight = 7
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

Program je tvrdnja da je putanja sigurna i da uklanja pravi materijal. Dokažite to u fazama, od kojih je svaka jeftinija od sudara:

1. **Simulate** rez u pripremku i uporedite rezultat s modelom.
2. **Probni hod na prazno** na mašini s isključenim vretenom i alatom dosta iznad dijela (na primjer s podignutim pomakom (offset) po Z), uz praćenje cijele putanje kako biste uočili bilo šta neočekivano.
3. **Rečenica po rečenica** za prve rezove: jedan po jedan red, sa smanjenim korekcijama (override) posmaka i brzog hoda, s rukom na tipki za zaustavljanje i uz praćenje preostalog puta.
4. **Prvi komad.** Izradite rezanjem jedan dio, izmjerite ga i tek onda pokrenite seriju.

Softver provjerava podatke o modelu, pripremku, alatu i mašini koje je dobio. Ne može vidjeti stegu koju ste zaboravili unijeti ni pogrešnu dužinu alata.

## Šta radi CamCraft

- **Simulate** izvodi program na pripremku. **Deviate** boji mjesta gdje je ostao materijal ili gdje je program napravio rez u dijelu, a **Frame rest** i **Frame gouge** prelaze na najgore mjesto za svaki od ta dva slučaja. **Paths** prikazuje sve spremljene putanje alata istovremeno.
- **Verify** se izvršava pri **Post**. Zapisuje program samo kada je svaka operacija generisana i ažurna, kada nijedna nema blokirajuće upozorenje i kada cijeli program prođe provjeru: nema neželjenog zasijecanja alata u dio, nijedan pokret ne udara u steznu napravu, nijedan brzi hod ne prolazi kroz pripremak i nijedan pokret ne prelazi ograničenje koje navodi montirana mašina. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).
- **Šta znači odbijanje.** Poruka imenuje operaciju i problem. Odbijanje zbog neželjenog zasijecanja znači da je simulirano glodalo uklonilo materijal modela; odbijanje zbog upozorenja imenuje označene pokrete, koji su obilježeni u prikazu modela. Tabela čestih poruka nalazi se u [Čitanje odbijanja](@/guide/reference/refusals.md) i [Rješavanje problema](@/guide/reference/troubleshooting.md).
- **Zašto odbiti, a ne samo upozoriti.** Upozorenje u dijaloškom okviru korisnik samo klikne i program se ipak generiše postprocesorom. Tamo gdje bi izlaz mogao odvesti alat u dio ili u steznu napravu, CamCraft ne zapisuje ništa i ne mijenja nijednu postojeću datoteku. Savjetodavne napomene prikazuju se uz operaciju i ne zadržavaju izlaz postprocesora. Primjeri su kvalitet neravnina (scallop), put traženja sonde, doseg spiralnih utora, izbor ulaza u materijal i zahvat. Pročitajte te napomene prije rezanja; napomena ne zamjenjuje provjere sudara.
- **"Not judged" (nije ocijenjeno) nije isto što i "fine" (u redu).** Skeniranje skrivenog materijala koje dosegne svoj limit prijavljuje se kao neocijenjeno i zadržava izlaz postprocesora. Nikada se ne računa kao nula preostalog materijala. Ako simulacija pripremka za program ne može da se dovrši, prijavljuje se razlog. Postprocesiranje se može nastaviti samo kada ažurne provjere operacija pokrivaju program i kada prođu ostale obavezne provjere; inače se odbija. U načinu rada Envelope, ravni rez uspravnim ravnim vretenastim glodalom ili torusnim glodalom provjerava se na neželjeno zasijecanje u odnosu na solid model; svaki lučni rez ili rez sa zakretanjem s tim alatima radi sigurnosti se odbija kao neželjeno zasijecanje. Za 3D Finish Waterline s tim glodalima, Envelope zatim mjeri preostali materijal: tragovi stepenica između nivoa prikazuju se kao napomena o neravninama (scallop), a materijal u uglu tješnjem od glodala imenuje se (MCP vrsta `rest_unformed`) i zadržava izlaz postprocesora. Za bilo koji drugi rez ravnim ili torusnim glodalom Envelope ne mjeri preostali materijal. Nakon što se završi provjera geometrije za uspravni alat, prijavljuje `flat or bull-nose rest unmeasured from move <n>` (MCP vrsta `rest_unjudged`) i zadržava izlaz postprocesora, umjesto da preostali materijal smatra nulom. Lučni rez ili rez sa zakretanjem koji se ne može ocijeniti umjesto toga prijavljuje neželjeno zasijecanje, bez ovog upozorenja o preostalom materijalu. (3D Finish prihvata ravno vretenasto glodalo ili torusno glodalo samo u svom uzorku Waterline; ostale operacije glodanja u načinu Envelope i dalje zahtijevaju loptasta glodala.)
- **Materijal koji loptasto glodalo ne može dosegnuti.** Kod prolaza uspravnim loptastim glodalom, materijal skriven ispod materijala samog dijela - zatvoreni poprečni provrt, podrezivanje - koji nijedan položaj loptastog glodala odozgo ne može dotaknuti bez reza u dijelu iznad njega navodi se s dubinom i mjestom (MCP vrsta `beyond_reach`) i ne zadržava izlaz postprocesora: mora ga odrezati drugo stezanje ili glodalo za podrezivanje. Kod prolaza sa zakretanjem taj materijal ostaje preostali materijal tog prolaza i zadržava izlaz postprocesora; kod loptastog glodala sa suženim dijelom doseg završava kod suženog dijela, pa izlaz postprocesora zadržava i materijal ispod nadvisa pod koji bi suženi dio mogao proći.
- **Planovi stezanja** za operatera navode alate svakog stezanja redoslijedom izmjene, s procijenjenim vremenom.

Zelena provjera nije garancija. Na svakom novom programu provedite gore navedene korake: probni hod na prazno, rad rečenicu po rečenicu i provjeru prvog komada.

## Simulacija pripremka u CamCraftu

Ove tačke opisuju šta simulacija pripremka radi u ovom izdanju:

- Kada je red Stock aktivnog stezanja skriven u pregledniku Browser, red ispod kontrola za reprodukciju simulacije prikazuje: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Pripremak je skriven, pa se uklanjanje materijala ne prikazuje. Prikažite red Stock u pregledniku Browser da biste ga vidjeli.)
- Kada program ima više od jednog stezanja, simulacija prikazuje neobrađeni pripremak. To služi samo za prikaz. Kartica za reprodukciju prikazuje "Uncut stock shown (display only)" (prikazan je neobrađeni pripremak, samo za prikaz), a red iznad pogleda imenuje pripremak koji operacije koriste, na primjer "the operations of Setup2 use what Setup1 leaves behind". To navodi i stranica s postavkama takvog stezanja.
- Modul polja (field engine) izvodi duge prolaze i duboka aksijalna spuštanja širokog alata u dijelovima. I kratak pokret širokog alata pravi rez. Ranije je modul polja odbijao pokrete koje je modul stupaca (column engine) mogao rezati.
- Stranica pripremka koja je za nekoliko koraka brojeva s pomičnim zarezom (float) duža od cijelog broja ćelija ne dobija dodatni stupac, sloj (slab) ni ćeliju za ocjenu.
- Dno reza koje leži na rešetki uzoraka pretvara se metodom marching tetrahedra u mrežu koja čini ispravno zatvoreno tijelo, i kada njegovi uzorci daju sićušne vrijednosti oba predznaka.
- Provjera zatvorenosti mreže odbija brid koji pripada četirima ili većem broju faceta, a ne samo neparnom broju. Takva mreža prelazi na rezervni postupak marching tetrahedra.
- Izvoz pripremka zapisuje mrežu obrađenog pripremka kao zatvoreno tijelo, i tamo gdje su njeni uglovi bliži jedan drugom od preciznosti brojeva s pomičnim zarezom u STL datoteci. Prije zapisivanja spaja i provjerava uglove koji se u datoteci stapaju.
- Vertikalni brzi hod pri glodanju koji prolazi kroz gotov dio blokira se. Starije predmemorije završne obrade moraju se ponovo generisati.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

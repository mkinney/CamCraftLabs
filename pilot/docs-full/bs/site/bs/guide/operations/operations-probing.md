+++
title = "Mjerenje sondom"
description = "Operacija Probe: šta pronalazi, njene postavke i zadane vrijednosti, šta upisuje u program i zaštite vezane za mjerni vrh."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Ova stranica je referenca za **Probe**, u grupi **Drilling** na traci [operacije](@/guide/operations/_index.md). Za same kartice i šta se odabire klikom pogledajte tu stranicu; za opće značenje odbijanja pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

Dužine su u mm (u inčima u dokumentu u inčima), posmaci u mm/min (in/min).

Plava prikazuje hod operacije; isprekidana narandžasta prikazuje prilaz i odmicanje alata; siva prikazuje obradak. Ove sheme nisu generisane NC putanje i nisu u mjerilu.

## Probe

<!-- catalog:examples:start -->
**Primjeri**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Prikaz sonde koja prilazi površini, mjeri i odmiče se.](../../../operation-paths.svg#Probe)

**Namjena:** mjerenje dijela na mašini dodirnom sondom u vretenu i zatim ili postavljanje nulte tačke radnog predmeta na osnovu izmjerenog ili provjera dijela u odnosu na model. Ne izvodi nikakav rez i ne skida materijal.

**Alat.** Dodirna sonda; sve drugo se odbija: "a probe operation mounts a touch probe, not a ..." (operacija mjerenja sondom koristi dodirnu sondu, a ne drugi alat). Promjer kuglice mjernog vrha je promjer alata.

**Odabiri.** Jedan element na kartici Geometry daje operaciji početne vrijednosti; odabir upisuje način rada, smjerove i očekivani kontakt, a jedno poništavanje to vraća:

- ravno lice: dodir **Face** nasuprot njegovoj vanjskoj normali;
- ravna ivica: dodir **Edge** na bočnom licu ispod nje;
- ugao: **Outside corner**, jedan dodir po X i jedan dodir po Y;
- okrugla vertikalna stijenka ili obod: **Bore centre** ili **Boss centre**.

Ono što sonda ne može pouzdano dodirnuti odbija se: "the picked face is not planar - a face touch needs a flat face" (odabrano lice nije ravno; za dodir lica potrebno je ravno lice); "the picked face looks down - the stylus only descends in Z; probe it from a side" (odabrano lice gleda prema dolje; ticalo se spušta samo po Z, pa ga sondirajte sa strane); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (odabrano lice odstupa od osa X, Y i Z; sonda dodiruje duž ose); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (odabrana stijenka nije vertikalna, nego je konus, zaobljenje ili nagnuta stijenka; centar provrta ili ispusta pronalazi se na vertikalnoj okrugloj stijenci).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Pronađi | Lice (Ivica, Vanjski ugao, Centar provrta, Centar ispusta, Pravougaoni ispust / rebro, Pravougaoni džep / kanal) |
| Geometry | Dodir prema | -Z (ugao: smjerovi dodira po X i Y, +Y za Y) |
| Geometry | Radijus (provrt / ispust) | 10 |
| Geometry | Dužina po X / Širina po Y (pravougaonik) | 0 / 0 (0 preskače tu osu) |
| Geometry | Očekivani kontakt X / Y / Z | 0, 0, 0 (postavlja ga odabir) |
| Visine | Sigurna visina (sigurna ravan) | 25 iznad vrha pripremka |
| Prolazi | Siguran razmak pri prilazu | 5 |
| Prolazi | Udaljenost sondiranja | 1 |
| Prolazi | Odmak | 1 |
| Prolazi | Dubina ispod ivice / Uvlačenje od ugla | 3 / 5 |
| Posmaci | Posmak traženja / Posmak mjerenja | 300 / 30 |
| Mašina | Rezultat | Set G54 (Report and stop, Set G54 do G59) |
| Mašina | Tolerancija | 0.5 |

Svaki dodir sastoji se od brzog traženja, odmaka i sporog ponovnog mjernog sondiranja; centar je srednja vrijednost dodira na suprotnim stijenkama. **Pravougaoni ispust** (ili rebro) dodiruje se izvana prema unutra, s dva dodira po X i dva po Y; u **pravougaoni džep** (ili kanal) ulazi se u njegovom centru i dodiruje se prema van. Dimenzija 0 preskače svoju osu, pa se rebro ili kanal sondira samo po jednoj osi. Pravougaonik daje i grešku dimenzije na svakoj sondiranoj osi: udaljenost između dva okidanja umanjenu za nazivnu udaljenost (kuglica ticala se poništava). Pozitivna vrijednost znači veći element. Greška dimenzije samo se prijavljuje; **Tolerance** se odnosi na centar. **Probe distance** je granica traženja iza očekivanog kontakta, a ne odredište: sonda se zaustavlja tamo gdje dodirne, a ako do te granice ništa ne okine, javlja alarm.

**Šta zapisuje.** Postprocesor zapisuje svaki dodir kao kretanje sondiranja (skip), odmak kao inkrementalno kretanje od mjesta gdje god je ticalo okinulo, a kretanja između dodira kao zaštićena kretanja koja se zaustavljaju pri neočekivanom kontaktu. Zatim slijedi rezultat: uz **Set G54..G59** pronađena pozicija upisuje se u tu nultu tačku radnog predmeta; uz **Report and stop** ništa se ne postavlja. U oba slučaja, pronađena pozicija koja je od modela udaljena više od vrijednosti **Tolerance** zaustavlja program uz poruku, a dodir koji ništa ne pronađe izaziva alarm.

**Vrijednosti koje prijavljuje Tormach (PathPilot) program.** Sve vrijednosti su u jedinici programa (inči u G20 programu, mm u G21 programu). Svaka vrijednost ima red `DEBUG` na statusnom prikazu koji navodi jedinicu; program se zbog toga ne zaustavlja.

| Parametar | Pronađi | Vrijednost |
|---|---|---|
| `#190`, `#191` | svaki način rada | odstupanje svake pronađene ose, redoslijedom X, Y, Z: pronađena pozicija umanjena za očekivanu poziciju. Provrt ili ispust daje grešku centra po X (`#190`) i po Y (`#191`) |
| `#192` | Centar provrta, Centar ispusta, pravougaonik sondiran po X i Y | greška prečnika (ili dimenzije) po X: izmjereni prečnik preko dodira po X umanjen za dvostruku vrijednost **Radius**, ili za pravougaonik izmjerena dužina umanjena za **Length in X** |
| `#193` | Centar provrta, Centar ispusta, pravougaonik sondiran po X i Y | greška prečnika (ili dimenzije) po Y, isto preko dodira po Y |

Pozitivna greška prečnika znači provrt ili ispust veći od svoje nazivne dimenzije. Prečnik je udaljenost između dva suprotna okidanja uvećana za prečnik kuglice ticala (provrt) ili umanjena za njega (ispust). Prečnik kuglice je prečnik alata sonde. Greška prečnika samo se prijavljuje: na nju se ne primjenjuje nikakva tolerancija i ona nikada ne mijenja nultu tačku radnog predmeta. Greška dimenzije pravougaonika je ista takva vrijednost preko njegova dva suprotna dodira, a njen red `DEBUG` također glasi `DIA ERROR`. Pravougaonik sondiran samo po jednoj osi (rebro ili kanal) ima jednu pronađenu osu: njeno odstupanje je `#190`, a greška dimenzije `#191`.

Postprocesori Fanuc, Haas, Sinumerik, Mazak, Doosan DNM i Tormach zapisuju sondiranje. Postprocesori Heidenhain i Carvera odbijaju sondiranje. Skripta postprocesora koja ne može zapisati kretanje sondiranja odbija se uz poruku koja je imenuje ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused") (ova skripta postprocesora ne definira onProbeMove i ne može zapisati kretanje sondiranja (skip), pa se operacija sondiranja odbija). Postprocesor Tormach prijavljuje greške dimenzija provrta, ispusta i pravougaonika. Ostali postprocesori postavljaju ili provjeravaju samo centar.

**Zaštite.**

- Svako kretanje ticala provjerava se prema modelu: kuglica koja se bilo gdje prije ili poslije očekivanog kontakta približi dijelu na manje od svog radijusa znači da se ticalo tjera kroz materijal; to se označava kao neželjeno zasijecanje alata u komad i izlaz iz postprocesora se zadržava. Modelirano tijelo sonde također se provjerava iznad ticala.
- Udaljenost sondiranja veća od 2 mm označava se upozorenjem ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)") (traženje može otići toliko daleko iza očekivanog kontakta, više od dozvoljenog prekoračenja hoda za koje se ticalu vjeruje; izlaz iz postprocesora se ne zadržava).

**Česta odbijanja:** "the back-off must not exceed the approach clearance" (odmak ne smije biti veći od sigurnog razmaka pri prilazu); "probe feeds must be positive and the measuring feed no faster than the seek" (posmaci sonde moraju biti pozitivni, a posmak mjerenja ne smije biti brži od posmaka traženja); "an edge is probed along X or Y, not Z" (ivica se sondira po X ili Y, ne po Z); "a corner takes one X touch and one Y touch" (za ugao je potreban jedan dodir po X i jedan po Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (u provrtu tog radijusa nema mjesta za kuglicu ticala i njen odmak); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (pravougaoni ispust ili džep treba dimenziju po X ili po Y; nula preskače osu); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (u džepu te širine po X nema mjesta za kuglicu ticala i njen odmak); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (sigurna ravan Z nije iznad sondiranog elementa za kuglicu ticala i prilaz); "the probe tolerance must be positive" (tolerancija sonde mora biti pozitivna); "the work offset to set must be one of G54..G59" (nulta tačka radnog predmeta koja se postavlja mora biti jedna od navedenih).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

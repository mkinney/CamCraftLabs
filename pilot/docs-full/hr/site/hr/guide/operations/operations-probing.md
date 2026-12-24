+++
title = "Mjerenje sondom"
description = "Operacija Probe: što pronalazi, njezine postavke i zadane vrijednosti, što zapisuje u program i zaštite oko ticala."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Ova je stranica referenca za **Probe**, u skupini **Drilling** na vrpci [operacija](@/guide/operations/_index.md). O samim karticama i o tome što se odabire klikom pogledajte tu stranicu; o tome što odbijanje općenito znači pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md).

Duljine su u mm (u inčima u dokumentu s inčima), a posmaci u mm/min (in/min).

Plavo prikazuje gibanje operacije; iscrtkano narančasto prikazuje prilaz i povrat alata; sivo prikazuje obradak. Ove sheme nisu generirane NC putanje alata i nisu u mjerilu.

## Probe

<!-- catalog:examples:start -->
**Primjeri**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Prikaz sonde koja prilazi površini, mjeri i odmiče se.](../../../operation-paths.svg#Probe)

**Namjena:** mjerenje izratka na stroju dodirnom sondom u vretenu te postavljanje nultočke obratka prema onome što sonda pronađe ili provjera izratka u odnosu na model. Ništa ne reže i ne uklanja materijal.

**Alat.** Dodirna sonda; sve ostalo se odbija: "a probe operation mounts a touch probe, not a ..." (operacija mjerenja sondom upotrebljava dodirnu sondu, a ne neki drugi alat). Promjer kuglice ticala jest promjer alata.

**Odabiri.** Jedna značajka na kartici Geometry postavlja početne vrijednosti operacije; odabir upisuje način, smjerove i očekivani dodir, a jedno poništavanje to vraća:

- ravna ploha: dodir **Face** suprotno od njezine vanjske normale;
- ravni brid: dodir **Edge** na bočnoj plohi ispod njega;
- kut: **Outside corner**, jedan dodir po X i jedan dodir po Y;
- okrugla vertikalna stijenka ili rub: **Bore centre** ili **Boss centre**.

Ono što sonda ne može pouzdano dotaknuti odbija se: "the picked face is not planar - a face touch needs a flat face" (odabrana ploha nije ravninska - dodir plohe zahtijeva ravnu plohu); "the picked face looks down - the stylus only descends in Z; probe it from a side" (odabrana ploha gleda prema dolje - ticalo se spušta samo po Z; mjerite je sa strane); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (odabrana ploha stoji pod kutom prema osima X, Y i Z - sonda dodiruje uzduž osi); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (odabrana stijenka nije vertikalna, nego je konus, zaobljenje ili nagnuta stijenka - središte provrta ili ispusta određuje se na vertikalnoj okrugloj stijenci).

| Kartica | Postavka | Zadano |
|---|---|---|
| Geometry | Traži | Face (Edge, Outside corner, Bore centre, Boss centre, Rectangular boss / web, Rectangular pocket / slot) – ploha (brid, vanjski kut, središte provrta, središte ispusta, pravokutni ispust / rebro, pravokutni džep / utor) |
| Geometry | Dodir u smjeru | -Z (kut: smjerovi dodira po X i Y, +Y za Y) |
| Geometry | Polumjer (provrt / ispust) | 10 |
| Geometry | Duljina po X / Širina po Y (pravokutnik) | 0 / 0 (0 preskače tu os) |
| Geometry | Očekivani dodir X / Y / Z | 0, 0, 0 (postavlja ga odabir) |
| Visine | Sigurnosna visina (sigurna ravnina) | 25 iznad vrha pripremka |
| Prolazi | Prilazna zračnost | 5 |
| Prolazi | Udaljenost mjerenja | 1 |
| Prolazi | Odmak | 1 |
| Prolazi | Dubina ispod brida / Odmak od kuta | 3 / 5 |
| Posmaci | Posmak traženja / Posmak mjerenja | 300 / 30 |
| Stroj | Rezultat | Postavi G54 (Prijavi i stani, Postavi G54 do G59) |
| Stroj | Tolerancija | 0.5 |

Svaki se dodir sastoji od brzog traženja, odmaka i sporog ponovnog mjerenja; središte je srednja vrijednost dodira na nasuprotnim stijenkama. **Pravokutni ispust** (ili rebro) dodiruje se izvana prema unutra, s dva dodira po X i dva po Y; u **pravokutni džep** (ili utor) ulazi se u njegovu središtu i dodiruje prema van. Dimenzija 0 preskače svoju os, pa se rebro ili utor mjeri samo u jednoj osi. Pravokutnik daje i pogrešku dimenzije na svakoj mjerenoj osi: udaljenost između dvaju okidanja umanjenu za nazivnu udaljenost (kuglica ticala se poništava). Pozitivna vrijednost znači veću značajku. Pogreška dimenzije samo se prijavljuje; **Tolerance** se primjenjuje na središte. **Probe distance** je granica traženja iza očekivanog dodira, a ne odredište: sonda staje ondje gdje dodirne i javlja alarm ako do te granice ništa ne okine.

**Što zapisuje.** Postprocesor zapisuje svaki dodir kao mjerni (skip) pomak, odmak kao inkrementalni pomak od mjesta na kojem je ticalo okinulo, a pomake između dodira kao zaštićene pomake koji se zaustavljaju pri neočekivanom dodiru. Zatim slijedi rezultat: uz **Set G54..G59** pronađeni se položaj upisuje u tu nultočku obratka; uz **Report and stop** ništa se ne postavlja. U oba slučaja pronađeni položaj koji je od modela udaljen više od vrijednosti **Tolerance** zaustavlja program uz poruku, a dodir koji ne pronađe ništa izaziva alarm.

**Vrijednosti koje prijavljuje program za Tormach (PathPilot).** Sve su vrijednosti u jedinici programa (inči u programu G20, mm u programu G21). Svaka vrijednost ima redak `DEBUG` na prikazu statusa koji navodi jedinicu; program se zbog toga ne zaustavlja.

| Parametar | Traži | Vrijednost |
|---|---|---|
| `#190`, `#191` | svaki način | odstupanje svake pronađene osi, redoslijedom X, Y, Z: pronađeni položaj minus očekivani položaj. Provrt ili ispust daje pogrešku središta po X (`#190`) i po Y (`#191`) |
| `#192` | Središte provrta, Središte ispusta, pravokutnik mjeren po X i Y | pogreška promjera (ili dimenzije) po X: promjer izmjeren dodirima po X minus dvostruka vrijednost **Radius**, ili za pravokutnik izmjerena duljina minus **Length in X** |
| `#193` | Središte provrta, Središte ispusta, pravokutnik mjeren po X i Y | pogreška promjera (ili dimenzije) po Y, na isti način za dodire po Y |

Pozitivna pogreška promjera znači da je provrt ili ispust veći od svoje nazivne mjere. Promjer je udaljenost između dvaju nasuprotnih okidanja plus promjer kuglice ticala (provrt) ili minus taj promjer (ispust). Promjer kuglice jednak je promjeru alata sonde. Pogreška promjera samo se prijavljuje: na nju se ne primjenjuje nikakva tolerancija i ona nikada ne mijenja nultočku obratka. Pogreška dimenzije pravokutnika ista je takva vrijednost dobivena iz njegova dva nasuprotna dodira, a u njezinu retku `DEBUG` također piše `DIA ERROR`. Pravokutnik mjeren samo u jednoj osi (rebro ili utor) ima jednu pronađenu os: njezino je odstupanje `#190`, a pogreška dimenzije `#191`.

Postprocesori Fanuc, Haas, Sinumerik, Mazak, Doosan DNM i Tormach zapisuju mjerenje sondom. Postprocesori Heidenhain i Carvera odbijaju mjerenje sondom. Skripta postprocesora koja ne može zapisati mjerni pomak odbija se uz poruku koja je imenuje ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused") (mjerenje sondom: ova skripta postprocesora ne definira onProbeMove - ne može zapisati mjerni (skip) pomak, pa se operacija mjerenja sondom odbija). Postprocesor Tormach prijavljuje pogreške dimenzija provrta, ispusta i pravokutnika. Ostali postprocesori postavljaju ili provjeravaju samo središte.

**Zaštite.**

- Svaki se pomak ticala provjerava prema modelu: kuglica koja se bilo gdje prije ili poslije očekivanog dodira približi dijelu na manje od svojeg polumjera znači da je ticalo tjerano kroz materijal; to se označava kao neželjeno zarezivanje alata u dio i postprocesiranje se zadržava. Modelirano tijelo sonde provjerava se i iznad ticala.
- Udaljenost mjerenja veća od 2 mm označava se upozorenjem ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)") (udaljenost mjerenja na navedenom pomaku: traženje može ići toliko daleko iza očekivanog dodira, dalje od prekomjernog hoda koji se ticalu pouzdano dopušta; postprocesiranje se ne zadržava).

**Česta odbijanja:** "the back-off must not exceed the approach clearance" (odmak ne smije biti veći od prilazne zračnosti); "probe feeds must be positive and the measuring feed no faster than the seek" (oba posmaka sonde, posmak traženja i posmak mjerenja, moraju biti pozitivna, a posmak mjerenja ne smije biti brži od posmaka traženja); "an edge is probed along X or Y, not Z" (brid se mjeri uzduž X ili Y, a ne Z); "a corner takes one X touch and one Y touch" (kut zahtijeva jedan dodir po X i jedan po Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (u provrtu zadanog polumjera nema mjesta za kuglicu ticala i njezin odmak); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (pravokutni ispust ili džep treba dimenziju po X ili po Y; nula preskače os); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (u džepu zadane širine po X nema mjesta za kuglicu ticala i njezin odmak); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (sigurna ravnina Z nije dovoljno iznad vrha mjerene značajke za kuglicu ticala i prilaz); "the probe tolerance must be positive" (tolerancija mjerenja mora biti pozitivna); "the work offset to set must be one of G54..G59" (nultočka obratka koja se postavlja mora biti jedna od navedenih G-nultočaka).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

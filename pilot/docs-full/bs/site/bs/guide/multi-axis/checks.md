+++
title = "Provjere pri višeosnoj obradi"
description = "Doseg i hod, tolerancija zakretanja, sudar alata ili držača s drugim predmetima, zamah pri indeksiranju te šta se odbija, a za šta se samo upozorava."
weight = 5
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Sve što provjera označi kao nesigurno blokira obradu postprocesorom. Provjere u nastavku izvode se za višeosnu obradu. Svaka navodi šta obuhvata, a šta ne.

## Provjera mašine: doseg i hod po osi

Prije nego što se program obradi postprocesorom, provjera mašine ocjenjuje keširane pomake svake operacije prema datoteci s opisom postavljene mašine, po jedna rečenica za svaki problem. Za zakrenute i obrtne pomake javlja:

- pomak zakreće alat, ali mašina ne navodi nijednu obrtnu osu za zakretanje;
- pomak zadaje slovo obrtne ose za koje mašina ne navodi nijednu osu;
- zadani ugao je izvan hoda te obrtne ose (ispisuje raspon);
- jedina obrtna osa oko X ne može dostići položaj, što se ocjenjuje preko ose alata;
- okretanje vretena po C na mašini bez ose C ili izvan njenog hoda.

Ako mašina za neku osu ne navodi hod, za tu osu se hod ne provjerava ("the unstated-limit law", tj. pravilo o nenavedenom ograničenju). Provjerite brojeve u svojoj datoteci s opisom mašine prema priručniku mašine. Ako broj problema pređe gornju granicu izvještaja, ostatak se samo prebroji.

Kada se na AC mašini nešto odbije zbog hoda, poruka navodi originalno kretanje iz programa, tako da ga možete pronaći u putanji alata.

## Tolerancija zakretanja

Pravila dosega smatraju alat uspravnim kada je njegovo zakretanje od +Z unutar 1e-9 radijana (`UPRIGHT_TILT_RAD`), pa se kretanje zakrenuto samo zbog numeričkog šuma (oko 1e-10 stepeni, kakav može nastati kod zarotirane postavke) ocjenjuje kao uspravno i ne izaziva lažni sudar držača alata. Stvarno zakretanje veće od toga ocjenjuje se postupkom provjere za zakrenuti alat.

## Sudar drške, držača alata i stezne naprave

Duž zakrenutih kretanja verifikator, u položaju svakog kretanja, provjerava dršku i držač alata prema neobrađenom materijalu i dijelu, a pojaseve steznih naprava prema alatu. Udar se prijavljuje kao udar drške (jednom po kretanju). Funkcija Shank avoid na operacijama u 5 osa pomjera položaj tako da izbjegne takav udar, unutar konusa zakretanja Max tilt, prije nego što se udar prijavi.

Operacija Rotary Flow na rotirajućoj osi A više ne dobija lažno odbijanje "spindle housing strikes a fixture" (kućište vretena udara u steznu napravu) kada radijalni položaj pređe ekvator linije ose A.

## Reprodukcija na obrtnoj osi koja okreće obradak

Na mašini s obrtnom osom koja okreće obradak (na primjer stol A), reprodukcija simulacije crta stvarnu kinematiku. Dio, pripremak i stezanje obratka okreću se oko navedene linije obrtne ose. Alat ostaje uspravan. Ranije verzije crtale su alat zakrenut oko vlastitog vrha. Ovo je samo promjena prikaza: nijedna provjera je ne čita. Praćeni pripremak, koji reprodukcija prikazuje umjesto običnog kvadra pripremka, također se okreće s obratkom, tako da kvadar, dio i praćeni rezani pripremak stoje u istom koordinatnom okviru, umjesto da pripremak ostane gdje je bio dok se dio okreće.

## Reprodukcija na mašini sa zakretnom glavom

Na mašini sa zakretnom glavom, na kojoj jedna obrtna osa nosi drugu, postprocesor zapisuje, a provjera hoda ocjenjuje uglove zglobova koje izračunava lanac zakretanja. Ponovna reprodukcija simulacije koristi isto rješenje: traka obrtne ose i vremena pojedinih dionica koriste uglove zglobova, a očitanje na kontrolama reprodukcije navodi te uglove, a ne slova A i B iz toka programa. Mašina bez lanca zakretanja ostaje nepromijenjena. Ovo je samo prikaz i procjena vremena; riječi u postprocesiranom programu se ne mijenjaju.

<a id="index-swing"></a>

## Zamah pri indeksiranju

Prije nego što se obrtna osa koja okreće obradak (stol A ili B) indeksira, postprocesor odmakne alat na sigurnu visinu Z mašine. Zaštitna provjera postprocesora zatim provjerava da li je vrh alata na toj visini, uz rezervu od 5 mm, izvan radijusa koji pripremak, dijelovi i stezanje obratka, koji se okreću s obrtnom osom, opisuju oko linije obrtne ose. Ako je razmak premali, postprocesiranje se odbija, uz poruku koja to imenuje.

- Potrebna joj je vrijednost `nose_to_axis` obrtne ose (udaljenost od vrha vretena do središnje linije na sigurnoj visini Z) u datoteci s opisom mašine. Ako vrijednost nije navedena ili je neispravna, postprocesiranje se odbija, jer provjera ne može pokazati da je okretanje bez sudara.
- Zamah mjeri od tačke okretanja postavke: to je tačka na liniji obrtne ose (kod dvije obrtne ose koje okreću obradak, tačka u kojoj se njihove linije sijeku). Postavka navodi gdje je ishodište njenog koordinatnog sistema obratka u odnosu na tu tačku: ishodište koordinatnog sistema obratka minus tačka okretanja, u mm duž osa dokumenta. `[0, 0, 0]` navodi da je ishodište u tački okretanja.
  - **Na stranici postavke.** Kliknite red **Machine** postavke. Ispod redova središnje linije obrtne ose, **WCS origin from the rotary pivot** prikazuje `not stated` dok postavka ne navede vrijednost. Označite **This setup states its WCS origin from the rotary pivot**: vrijednost počinje od X 0, Y 0, Z 0 (ishodište u tački okretanja), i stranica to navodi. U polja upišite drugi X, Y ili Z, u jedinici dokumenta. Svaka promjena je jedan korak poništavanja, a uklanjanje oznake iz polja za potvrdu briše vrijednost. Polje odbija tekst koji nije konačan broj, kao i vrijednost veću od 100000 mm, i navodi zašto; vrijednost ostaje kakva je bila.
  - **Preko MCP-a.** `set_setup_wcs_from_pivot` prima `[x, y, z]`, a `null` briše vrijednost. Koordinata koja nije konačna ili je veća od 100000 mm, kao i poziv koji ništa ne mijenja, odbijaju se. `get_rotary_stack` vraća očitanu vrijednost kao `stated_wcs_from_pivot`.

  Provjera prostora koji obradak opisuje pri okretanju, u odnosu na montažnu površinu i nepomične stezne naprave (niže), koristi istu tačku okretanja. Postprocesor odbija postavku koja ne navodi ništa (`rotary pivot not stated`): očitanje oko ishodišta koordinatnog sistema obratka može biti previsoko ili prenisko kada je nulta tačka obratka na vrhu pripremka ili na ploči.
- Ocjenjuje vodoravnu liniju obrtne ose (A oko X, B oko Y). Kod okomite (C) sve visine ostaju iste. Nagnutu liniju odbija, uz poruku koja to imenuje.
- Ne primjenjuje se na obrtnu osu koja nosi glavu (zakretna glava).

Zaštitna provjera također provjerava prostor koji obradak opisuje pri okretanju u odnosu na montažnu površinu obrtne ose i nepomične stezne naprave. Vrijednost `axis_to_table` mašine navodi udaljenost od središnje linije obrtne ose do njene montažne površine. Sudar dovodi do odbijanja postprocesiranja. Nenavedena visina montažne površine, ili nepomični čelični dijelovi koje provjera radijusa ne može ocijeniti, daju imenovani rezultat "not judged" (nije ocijenjeno). Te razmake provjerite sami; "not judged" ne znači da je sigurnosna provjera prošla.

## Odbijeno ili samo upozorenje

| Skup parametara | Rezultat |
|---|---|
| Zakretanje na mašini bez obrtne ose za zakretanje | Odbijaju provjera mašine i postprocesor |
| Ugao obrtne ose izvan hoda mašine | Odbijeno |
| Zakretanje izvan indeksiranih ili simultanih načina rada koje podržava odabrani postprocesor | Postprocesor odbija; prebrojano upozorenje sprečava postprocesiranje |
| Premali razmak za zamah pri indeksiranju ili nije navedeno `nose_to_axis` | Odbijeno, uz poruku koja to imenuje |
| Drška ili držač alata u dijelu ili pripremku | Upozorenje koje sprečava postprocesiranje |
| Simulacija pripremka za program s postavljenim položajima alata | "Not judged" (nije ocijenjeno), uz poruku koja to imenuje: stubni algoritam simulacije ne može ocijeniti zakrenuti alat, pa se ne tvrdi da je provjera prošla |
| Prostor koji obradak opisuje pri okretanju u odnosu na navedenu montažnu površinu ili nepomičnu steznu napravu koju provjera može ocijeniti | Sudar dovodi do odbijanja postprocesiranja; nepoznata geometrija daje "not judged" (nije ocijenjeno) |
| Navedeno tijelo vretena u odnosu na geometriju stezne naprave | Otkriveni sudar sprečava postprocesiranje |
| Tijelo vretena ili cijele mašine u odnosu na dio i pripremak | Provjera vretena prema steznoj napravi to ne provjerava |

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

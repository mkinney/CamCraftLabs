+++
title = "Provjere pri višeosnoj obradi"
description = "Dohvat i hod, tolerancija nagiba, sudar alata ili držača alata s okolinom, zamah pri indeksiranju te što se odbija, a za što se samo upozorava."
weight = 5
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Sve što neka provjera označi kao nesigurno blokira postprocesiranje. Provjere u nastavku izvode se za višeosnu obradu. Za svaku je navedeno što obuhvaća, a što ne.

## Provjera stroja: dohvat i hod po svakoj osi

Prije postprocesiranja programa provjera stroja ocjenjuje predmemorirane pomake svake operacije prema datoteci postavljenog stroja, po jednu rečenicu za svaki problem. Za nagnute i rotacijske pomake javlja:

- pomak naginje alat, ali stroj ne navodi nijednu nagibnu rotacijsku os;
- pomak zadaje slovo rotacijske osi za koje stroj ne navodi nijednu os;
- zadani kut izvan je hoda te rotacijske osi (ispisuje se raspon);
- jedina rotacijska os oko X ne može postići taj položaj, što se ocjenjuje prema osi alata;
- zakret vretena po osi C na stroju bez osi C ili izvan njezina hoda.

Ako stroj za neku os nema naveden hod, ta se os na hod ne provjerava ("the unstated-limit law", tj. pravilo o nenavedenoj granici). Usporedite brojeve u datoteci s opisom stroja s priručnikom stroja. Ako broj problema prijeđe ograničenje izvješća, ostali se samo prebroje.

Kada se na AC stroju nešto odbije zbog hoda, poruka navodi izvorni pomak iz programa, pa ga možete pronaći u putanji alata.

## Tolerancija nagiba

Pravila dosega smatraju alat uspravnim kada je njegov nagib od +Z unutar 1e-9 radijana (`UPRIGHT_TILT_RAD`), pa se pomak nagnut samo zbog numeričkog šuma (oko 1e-10 stupnjeva, kakav može nastati kod zakrenutog stezanja) ocjenjuje kao uspravan i ne izaziva lažni sudar držača alata. Stvarni nagib veći od toga obrađuje se kao nagnuti alat.

## Sudar drške, držača alata i naprave

Duž nagnutih pomaka softverska provjera ispituje dršku i držač alata prema neobrađenom materijalu i izratku, a pojaseve naprave prema alatu, u položaju svakog pomaka. Dodir se prijavljuje kao udar drškom (jednom po pomaku). Shank avoid u 5-osnim operacijama odmiče položaj od takvog dodira unutar konusa Max tilt prije nego što se on prijavi.

Rotary Flow na rotirajućoj osi A više ne daje lažno odbijanje "spindle housing strikes a fixture" (kućište vretena udara u napravu) kada radijalni položaj prijeđe ekvator pravca osi A.

## Reprodukcija s rotacijskom osi koja okreće obradak

Na stroju s rotacijskom osi koja okreće obradak (na primjer stol s osi A) reprodukcija simulacije prikazuje stvarnu kinematiku. Izradak, pripremak i stezni pribor okreću se oko navedenog pravca rotacijske osi. Alat ostaje uspravan. Ranije su verzije prikazivale alat zakrenut oko vlastitog vrha. To je samo promjena prikaza: nijedna provjera je ne čita. Praćeni pripremak, koji reprodukcija prikazuje umjesto običnog kvadra pripremka, također se okreće s obratkom, pa su kvadar, izradak i praćeni rezani pripremak u istom koordinatnom okviru, umjesto da pripremak ostane gdje je bio dok se izradak okreće.

## Reprodukcija na stroju s nagibnom glavom

Na stroju s nagibnom glavom, na kojem jedna rotacijska os nosi drugu, postprocesor zapisuje, a provjera hoda ocjenjuje kutove zglobova koje izračunava kinematski lanac nagiba. Reprodukcija simulacije čita isto to rješenje: pojas rotacijske osi i vremena dionica koriste kutove zglobova, a očitanje uz reprodukciju navodi te kutove, a ne slova A i B iz toka programa. Stroj bez kinematskog lanca nagiba ostaje nepromijenjen. Ovo se odnosi samo na prikaz i procjenu vremena; riječi u postprocesiranom programu ne mijenjaju se.

<a id="index-swing"></a>

## Prostor zakretanja pri indeksiranju

Prije nego što se rotacijska os koja okreće obradak (stol s osi A ili B) zakrene na zadani kut, postprocesor povlači alat na sigurnu visinu Z stroja. Provjera u postprocesoru zatim utvrđuje nadvisuje li vrh alata na toj visini, s rezervom od 5 mm, radijus koji pripremak, izradci i stezni pribor što se okreću s rotacijskom osi opisuju oko pravca te osi. Ako je zračnost premala, postprocesiranje se odbija uz poruku koja to izričito navodi.

- Za to je u datoteci s opisom stroja potreban podatak `nose_to_axis` rotacijske osi (udaljenost od vrha vretena do središnje linije pri sigurnoj visini Z). Ako vrijednost nije navedena ili nije valjana, slijedi odbijanje jer provjera ne može pokazati da je zakretanje slobodno.
- Opisani prostor mjeri se od središta zakretanja stezanja: to je točka na pravcu rotacijske osi (kod dviju rotacijskih osi koje okreću obradak, točka u kojoj se njihovi pravci sijeku). Stezanje navodi gdje se ishodište njegova WCS-a nalazi u odnosu na to središte: ishodište WCS-a umanjeno za središte zakretanja, u mm duž osi dokumenta. `[0, 0, 0]` znači da je ishodište u središtu zakretanja.
  - **Na stranici stezanja.** Kliknite redak **Machine** tog stezanja. Ispod redaka za središnju liniju rotacijske osi **WCS origin from the rotary pivot** prikazuje `not stated` sve dok stezanje ne navede tu vrijednost. Označite **This setup states its WCS origin from the rotary pivot**: vrijednost počinje od X 0, Y 0, Z 0 (ishodište u središtu zakretanja), i stranica to navodi. U polja upišite drugi X, Y ili Z, u jedinici dokumenta. Svaka promjena je jedan korak poništavanja, a uklanjanje oznake iz potvrdnog okvira briše vrijednost. Polje odbija tekst koji nije konačan broj, kao i vrijednost veću od 100000 mm, i navodi razlog; vrijednost ostaje kakva je bila.
  - **Preko MCP-a.** `set_setup_wcs_from_pivot` prima `[x, y, z]`, a `null` briše vrijednost. Odbijaju se koordinata koja nije konačna ili je veća od 100000 mm te poziv koji ništa ne mijenja. `get_rotary_stack` vraća tu vrijednost kao `stated_wcs_from_pivot`.

  Provjera prostora koji obradak opisuje pri zakretanju, u odnosu na montažnu plohu i nepomične naprave (u nastavku), koristi isto središte zakretanja. Postprocesor odbija stezanje koje ništa ne navodi (`rotary pivot not stated`): očitanje u odnosu na ishodište WCS-a može biti previsoko ili prenisko kada je nultočka obratka na gornjoj strani pripremka ili na ploči.
- Ocjenjuje se vodoravni pravac rotacijske osi (A oko X, B oko Y). Kod okomitog (C) svaka visina ostaje ista. Kosi pravac dovodi do odbijanja uz poruku koja ga imenuje.
- Ne primjenjuje se na rotacijsku os koja nosi glavu (nagibnu glavu).

Provjera također ispituje prostor koji obradak opisuje pri zakretanju u odnosu na montažnu plohu rotacijske osi i nepomične naprave. Podatak `axis_to_table` stroja navodi udaljenost od središnje linije rotacijske osi do njezine montažne plohe. Sudar dovodi do odbijanja postprocesiranja. Ako visina montažne plohe nije navedena ili postoje nepomični čelični dijelovi koje provjera radijusa ne može ocijeniti, dobiva se imenovani rezultat "not judged" (nije ocijenjeno). Te zračnosti provjerite sami; "not judged" ne znači da je provjera sigurnosti prošla.

## Odbijeno ili samo upozorenje

| Režim obrade | Rezultat |
|---|---|
| Nagib na stroju bez nagibne rotacijske osi | Odbijaju provjera stroja i postprocesor |
| Kut rotacijske osi izvan hoda stroja | Odbijeno |
| Nagib izvan indeksiranih ili simultanih načina rada koje podržava odabrani postprocesor | Postprocesor odbija; prebrojano upozorenje blokira postprocesiranje |
| Premala zračnost pri zakretanju na zadani kut ili nenaveden `nose_to_axis` | Odbijeno uz poruku koja navodi razlog |
| Drška ili držač alata u izratku ili pripremku | Upozorenje koje blokira postprocesiranje |
| Simulacija pripremka za program s orijentiranim alatom | "Not judged" (nije ocijenjeno), uz imenovanje: stupčasti mehanizam simulacije ne može ocijeniti nagnuti alat, pa se ne tvrdi da je provjera prošla |
| Prostor koji obradak opisuje pri zakretanju prema navedenoj montažnoj plohi ili nepomičnoj napravi koju provjera može ocijeniti | Sudar dovodi do odbijanja postprocesiranja; nepoznata geometrija daje "not judged" (nije ocijenjeno) |
| Navedeno tijelo vretena prema geometriji naprave | Otkriveni sudar blokira postprocesiranje |
| Vreteno ili cijelo tijelo stroja prema izratku i pripremku | Provjera vretena prema napravi to ne provjerava |

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

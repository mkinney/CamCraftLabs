+++
title = "Indeksirana obrada: 3+1 i 3+2"
description = "Zakrenite obrtnu osu na fiksni ugao, a zatim izvršite rez običnim 3-osnim operacijama."
weight = 2
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Pri indeksiranoj obradi obrtne ose miruju dok alat reže. Alat ili dio drži se u jednoj orijentaciji tokom cijele operacije, pa je sam rez obična 3-osna obrada. Koristite je za više lica jednog dijela u jednoj postavci, za pristup kosom licu i za kraće alate kod dubokih elemenata.

CamCraft ima jednu kontrolu za obje vrste: grupu **Tilted plane (3+2)** u planarnoj operaciji. To nije zaseban režim mašine.

## Podešavanje

1. Učitajte datoteku s opisom mašine koja ima potrebnu obrtnu osu (pogledajte [spisak isporučenih datoteka](@/guide/multi-axis/_index.md)).
2. Dodajte planarnu operaciju. Zakretanje prihvataju: Face, 2D Contour, 2D Pocket (džep), Slot (kanal), Trace, 2D Adaptive, Offset 2D, Engrave (graviranje), 2D Chamfer i Circular. Bušenje, 3D i višeosne operacije, struganje, Trochoidal Slot (trohoidni kanal), Probe i Plasma nemaju tu mogućnost.
3. U njenim svojstvima označite **Tilted plane (3+2)**. Zadajte **Tool axis A** i **Tool axis B** (u stepenima) i **Plane origin** X, Y i Z (tačka u kojoj je usidrena ravan u kojoj se izvodi rez, u mm u globalnom sistemu). A je pri kreiranju komande ograničen na -90..90, a B na -180..180; sve ostalo se odbija. C je prepušten mašini.
4. Svako kretanje operacije zadržava taj jedan položaj. Odabiri, odmaci i granice operacije očitavaju se u zakrenutoj ravni, s vlastitim X i Y te ravni.

Svaka operacija nosi vlastito zakretanje, pa jedna postavka može sadržavati više indeksa: zadajte različito zakretanje za svaku operaciju. Promjena zakretanja je obična izmjena parametra koja se može poništiti.

**3+1** je zakretanje sa zadanim A i s B na nuli, na mašini s jednim obrtnim stolom ose A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** zadaje i A i B na mašini s dvije obrtne ose (`tilthead.mch`).

## Nulta tačka radnog predmeta pri svakom indeksu

Na mašini s obrtnim stolom, nulta tačka radnog predmeta postavlja se u koordinatnom okviru postavke, a indeksirani postprocesor okreće sto oko središnje linije obrtne ose. `tormach.cps` i `haas.cps` ispisuju svoju zakrenutu putanju u indeksiranom okviru, pa Y0 i Z0 nulte tačke radnog predmeta moraju ležati na središnjoj liniji ose A; svaki od njih to navodi u napomeni kod prvog indeksa. Provjera zamaha pri indeksiranju polazi od iste pretpostavke: koordinatni početak WCS-a nalazi se na liniji obrtne ose. Postavka čiji je koordinatni početak WCS-a na drugom mjestu (prva strana s nultom tačkom na vrhu pripremka) navodi koliko je koordinatni početak udaljen od tačke obrtanja, a provjera mjeri odatle ([Zamah pri indeksiranju](@/guide/multi-axis/checks.md#index-swing)).

Kako se indeks ispisuje u NC programu zavisi od postprocesora:

- `tormach.cps` ispisuje samo A, kao `G0 A..` nakon odmicanja alata na sigurnu Z visinu mašine, na početku sekcije. Na indeksiranom licu ne ispisuje riječ A u kretanju s rezom. Odbija zakretanje po B ili C, A izvan navedenog hoda, luk pri zakretanju (zakrenuta putanja sastoji se od tetiva), kretanje koje okreće A, a nije pravolinijsko `G0` / `G1`, te zakretanje na mašini koja nema osu A oko X. Osa A koja se okreće unutar operacije ispisuje se u `G93` (pogledajte [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` ispisuje A na isti način, kao `G53 G0 Z` na sigurnu Z visinu mašine, a zatim samo `G0 A..`, na početku sekcije, s `M11` prije toga i `M10` nakon toga kada je uključena opcija **Use rotary brake codes**. Na kraju programa vraća A na 0. Odbija zakretanje po B ili C, A izvan navedenog hoda, luk, fiksni ciklus ili kretanje sonde na indeksiranoj osi A ili takve koji okreću A, osu A koja se okreće unutar operacije na mašini koja ne navodi brzinu ose A, te zakretanje na mašini koja nema osu A oko X. Osa A koja se okreće unutar operacije ispisuje se u `G93` (pogledajte [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` i `doosan-dnm.cps`, kada je `machine.rtcp` postavljen na true, aktiviraju `G43.4` i ispisuju uglove (pogledajte [Mašine, kinematika i TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` podržava indeksiranu obradu AC sto-sto s izmjerenim podacima o tačkama obrtanja. Odbija istovremeno kretanje obrtnih osa. Primjer nagibnog obrtnog stola koristite tek nakon što njegove izmišljene mjere zamijenite izmjerenim vrijednostima.
- Ostali postprocesori odbijaju zakretanje.

## DXF u 3+2 postavci

Kada druga postavka preuzme pripremak iz modela i okrene ga poravnanjem dijela (na primjer A -90), stara gornja površina pripremka stoji bočno. `import_dxf` u toj postavci polaže profil na vlastitu gornju ravan postavke: visina je najveći Z okrenutog pripremka u koordinatnom okviru postavke, a to je vrh pripremka koji prikazuje `get_job`. Ravan mora biti ravno položena u okviru postavke, pa je okretanje samo oko Z. XY koordinatni početak i okretanje oko Z su oni koje je pripremak imao prije poravnanja, pa poravnanje ne pomjera profil. Pripremak iz modela koji je zakrenut bez poravnanja koje objašnjava to zakretanje, kao i pripremak bez konačnog vrha, odbijaju se, uz navođenje po imenu. `import_svg`, `insert_text` i `insert_outline_text` navode isti razlog kada pripremak nema ravan vrh. Uspravan pripremak i svaka obična 3-osna postavka zadržavaju svoj položaj.

## Šta se provjerava

- Provjera mašine pri pokretanju postprocesora: zakretanje na mašini koja ne navodi nijednu nagibnu obrtnu osu, ugao izvan hoda obrtne ose i položaj koji jedina obrtna osa mašine ne može dostići – svaki se navodi po imenu i blokira postprocesor.
- Kompenzacija alata na upravljačkoj jedinici ne funkcioniše uz zakrenutu operaciju 2D Contour: odaberite **In computer**.
- Drška alata i držač alata u odnosu na dio i stezne naprave duž zakrenutih kretanja.
- Zamah pri indeksiranju: pogledajte [Provjere](@/guide/multi-axis/checks.md).

![Nesiguran primjer indeksiranog čeonog glodanja u CamCraftu s upozorenjima o zasijecanju iznad pravougaonog obratka](../../../images/guide/op-indexed-3plus2.png)

**Nesiguran primjer. Nemojte pokretati postprocesor niti obrađivati.** Snimak ekrana prikazuje raniju putanju za `Indexed Face1` u `examples/guide-multiaxis.camproj`. Prikazuje **30 upozorenja o zasijecanju** na mjestima gdje rezni alat zadire u zaštićenu površinu završne obrade i **1 upozorenje o preniskom prvom brzom prelazu**. Nakon izmjene alata, prvi brzi prelaz može proći preko bilo kojeg dijela pripremka. Na snimku ekrana najviši ugao je na 11.114 mm duž zakrenute ose alata od koordinatnog početka ravni, a sigurnosna visina je samo 10 mm duž te ose.

Sačuvana operacija sada postavlja sigurnosnu visinu na 34 mm, a Top Z na 30 mm, uz dubinu rezanja po prolazu od 1.5 mm. U visinskoj referenci operacije, najviši ugao pripremka nalazi se na 31.114 mm. Prvi rez uklanja najviše 1.114 mm pripremka, a sigurnosna visina je iznad tog ugla. Ponovo generisana putanja i dalje ima **51 upozorenje o zasijecanju** na mjestima gdje prelazi preko zaštićene površine završne obrade. Postprocesor odbija projekat dok ta upozorenja postoje.

Za postavku za obradu, postavite sigurnosnu visinu iznad pripremka i svih steznih naprava. Poravnajte zakrenutu ravan i njen koordinatni početak sa željenim licem, zatim ispravite dubinu koju dostiže rez i granicu rezanja tako da rezni alat ne zahvata zaštićeni gotovi model. Ponovo generišite putanju alata i provjerite da nema upozorenja o zasijecanju ili sudaru prije pokretanja postprocesora ili obrade. Program sa zakrenutim položajem koji simulacija pripremka prijavljuje kao "not judged" (nije ocijenjen) nije prošao sigurnosnu provjeru. Pogledajte [Provjere](@/guide/multi-axis/checks.md).

## Postupak: blok s tri strane, 3+1

Na mašini s obrtnim stolom ose A (na primjer, datoteka za Tormach microARC 4).

1. Stegnite blok na obrtnoj osi i postavite nultu tačku radnog predmeta na njenu središnju liniju.
2. Operacija 1: 2D Pocket (džep) ili Face na gornjoj strani, bez zakretanja (A0).
3. Operacija 2: kopirajte je, označite **Tilted plane (3+2)**, A = 90, B = 0, i postavite Plane origin (koordinatni početak ravni) u tačku na tom licu.
4. Operacija 3: isto, s A = -90.
5. Izvršite svaku operaciju, a zatim pokrenite postprocesor.

Na stolu s jednom osom A, ova opcija za nagnutu ravan dostiže uglove A od -90 do 90 stepeni. Da biste došli do suprotne strane, koristite drugu postavku s poravnanjem dijela **Flip over X**. U toj poravnatoj postavci koristite ravninske operacije bez nagnute ravni; kombinacija poravnanja postavke s nagnutom ravni se odbija.

## Postupak: kosa rupa, 3+2

CamCraft operacija Drill nema zakretanje, pa se rupa koja nije vertikalna izrađuje rezom po krugu: na mašini s glavom za zakretanje dodajte operaciju **Circular** (kružni džep oko zadanog centra i radijusa), označite **Tilted plane (3+2)**, postavite A i B tako da se osa alata pruža duž rupe, postavite koordinatni početak ravni u tačku ulaza u rupu i zadajte dubinu. Ciklus bušenja pod uglom nije implementiran.

## Nije implementirano

- Ciklusi bušenja sa zakretanjem.
- Ocjenjivanje programa sa zakretanjem u simulaciji pripremka: program sa zadanim položajem alata prijavljuje se, uz navođenje njegovog imena, kao "not judged" (nije ocijenjen), umjesto da se ocjenjuje kao da alat stoji vertikalno. Gornje provjere dosega i drške i dalje se izvršavaju.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

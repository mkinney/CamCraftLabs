+++
title = "Indeksirana obrada: 3+1 i 3+2"
description = "Zakrenite rotacijsku os na fiksni kut, a zatim režite običnim 3-osnim operacijama."
weight = 2
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Pri indeksiranoj obradi rotacijske osi miruju dok alat reže. Alat ili izradak drži se u jednoj orijentaciji tijekom cijele operacije, pa je sam rez obična 3-osna obrada. Koristite je za više ploha jednog izratka u jednoj postavci, za pristup kosoj plohi i za kraće alate na dubokim značajkama.

CamCraft ima jednu kontrolu za obje vrste: grupu **Tilted plane (3+2)** na planarnoj operaciji. To nije zaseban način rada stroja.

## Postavljanje

1. Učitajte datoteku s opisom stroja koja sadrži rotacijsku os koju trebate (pogledajte [popis isporučenih datoteka](@/guide/multi-axis/_index.md)).
2. Dodajte planarnu operaciju. Nagib prihvaćaju: Face, 2D Contour (glodanje konture), 2D Pocket (džep), Slot (utor), Trace, 2D Adaptive, Offset 2D, Engrave (graviranje), 2D Chamfer (skošenje) i Circular. Bušenje, 3D operacije i operacije višeosne obrade, tokarenje, Trochoidal Slot (trohoidni utor), Probe i Plasma nemaju nagib.
3. U svojstvima operacije označite **Tilted plane (3+2)**. Postavite **Tool axis A** i **Tool axis B** (u stupnjevima) te **Plane origin** X, Y i Z (ishodište: točka u kojoj je usidrena ravnina rezanja, u globalnim mm). Pri stvaranju naredbe A je ograničen na -90..90, a B na -180..180; sve ostalo se odbija. C se prepušta stroju.
4. Svako gibanje operacije zadržava taj jedan položaj. Odabiri, odmaci i granice obrade te operacije očitavaju se u nagnutoj ravnini, s vlastitim osima X i Y te ravnine.

Svaka operacija ima vlastiti nagib, pa jedna postavka može sadržavati više zakretanja: na svakoj operaciji postavite drukčiji nagib. Promjena nagiba obična je izmjena parametra koja se može poništiti.

**3+1** je nagib sa zadanim A i s B na nuli na stroju s jednim stolom A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** postavlja i A i B na stroju s dvije rotacijske osi (`tilthead.mch`).

## Nultočka obratka pri svakom zakretanju

Na stroju s okretnim stolom nultočka obratka postavlja se u koordinatnom sustavu postavke, a postprocesor za indeksiranu obradu zakreće stol oko središnje osi rotacije. `tormach.cps` i `haas.cps` ispisuju nagnutu putanju alata u zakrenutom koordinatnom sustavu, pa Y0 i Z0 nultočke obratka moraju ležati na središnjoj osi A; svaki od njih to navodi u napomeni pri prvom zakretanju. Provjera zamaha pri zakretanju polazi od iste pretpostavke: ishodište WCS-a nalazi se na osi rotacije. Postavka čije je ishodište WCS-a negdje drugdje (prva strana s nultočkom obratka na vrhu pripremka) navodi koliko je ishodište udaljeno od točke zakretanja, a provjera mjeri odande ([Zamah pri zakretanju](@/guide/multi-axis/checks.md#index-swing)).

Način na koji se zakretanje postprocesira ovisi o postprocesoru:

- `tormach.cps` ispisuje samo A, kao `G0 A..` nakon povrata alata na sigurni Z stroja, na početku odsječka programa. Na zakrenutoj plohi ne ispisuje riječ A u retku s reznim gibanjem. Odbija nagib B ili C, A izvan navedenog hoda, luk uz nagib (nagnuta putanja alata sastoji se od tetiva), gibanje koje zakreće A, a nije pravocrtni `G0` / `G1`, te nagib na stroju koji nema os A oko X. Os A koja se zakreće unutar operacije ispisuje se u `G93` (pogledajte [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` ispisuje A na isti način, kao `G53 G0 Z` na sigurni Z stroja, a zatim samo `G0 A..`, na početku odsječka programa, s `M11` prije i `M10` nakon toga kada je uključena opcija **Use rotary brake codes**. Na kraju programa vraća A na 0. Odbija nagib B ili C, A izvan navedenog hoda; luk, ugrađeni ciklus ili gibanje sonde na zakrenutoj osi A ili takvo koje zakreće A; os A koja se zakreće unutar operacije na stroju za koji nije navedena brzina osi A te nagib na stroju koji nema os A oko X. Os A koja se zakreće unutar operacije ispisuje se u `G93` (pogledajte [Kontinuirana 4-osna obrada](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` i `doosan-dnm.cps`, kada `machine.rtcp` ima vrijednost true, uključuju `G43.4` i ispisuju kutove (pogledajte [Strojevi, kinematika i TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` podržava indeksiranu obradu na stroju AC tipa stol-stol s izmjerenim podacima o točkama zakretanja. Odbija istodobno gibanje rotacijskih osi. Primjer nagibnog okretnog stola koristite tek nakon što njegove izmišljene mjere zamijenite izmjerenim vrijednostima.
- Ostali postprocesori odbijaju nagib.

## DXF u 3+2 postavci

Kada druga postavka preuzme pripremak iz modela i zakrene ga poravnanjem izratka (na primjer A -90), stara gornja ploha pripremka stoji bočno. `import_dxf` u tu postavku polaže profil na vlastitu gornju ravninu postavke: visina je najviši Z zakrenutog pripremka u koordinatnom sustavu postavke, a to je vrh pripremka koji prikazuje `get_job`. Ravnina mora biti vodoravna u koordinatnom sustavu postavke, pa je zakret samo oko Z. Ishodište XY i zakret oko Z jednaki su onima pripremka prije poravnanja, pa poravnanje ne pomiče profil. Modelirani pripremak koji je nagnut bez poravnanja koje objašnjava taj nagib, kao i pripremak bez konačnog vrha, odbijaju se, a poruka ih navodi po imenu. `import_svg`, `insert_text` i `insert_outline_text` navode isti razlog kada pripremak nema ravan vrh. Uspravan pripremak i svaka obična 3-osna postavka zadržavaju svoj smještaj.

## Što se provjerava

- Provjera stroja pri postprocesiranju: nagib na stroju za koji nije navedena nagibna rotacijska os, kut izvan hoda rotacijske osi i položaj koji jedina rotacijska os stroja ne može doseći – svaki se od tih slučajeva imenuje i blokira postprocesiranje.
- Kompenzacija polumjera glodala na upravljačkoj jedinici ne primjenjuje se na nagnutu operaciju 2D Contour (glodanje konture): odaberite **In computer**.
- Drška alata i držač alata u odnosu na izradak i naprave duž nagnutih gibanja.
- Zamah pri zakretanju: pogledajte [Provjere](@/guide/multi-axis/checks.md).

![Nesiguran primjer indeksiranog poravnavanja čela u CamCraftu s upozorenjima o zarezivanju na pravokutnom obratku](../../../images/guide/op-indexed-3plus2.png)

**Nesiguran primjer. Nemojte ga postprocesirati ni obrađivati.** Snimka zaslona prikazuje raniju putanju alata za `Indexed Face1` u `examples/guide-multiaxis.camproj`. Prikazuje **30 upozorenja o zarezivanju** na mjestima gdje glodalo zadire u zaštićenu gotovu površinu i **1 upozorenje o preniskom prvom brzom pomaku**. Nakon izmjene alata prvi brzi pomak može prijeći preko bilo kojeg dijela pripremka. Na snimci zaslona najviši je kut 11.114 mm od ishodišta ravnine duž nagnute osi alata, a sigurnosna visina duž te osi iznosi samo 10 mm.

Spremljena operacija sada postavlja sigurnosnu visinu na 34 mm i Top Z na 30 mm, uz dubinu po koraku od 1.5 mm. U visinskoj referenci operacije najviši je kut pripremka na 31.114 mm. Prvi rez uklanja najviše 1.114 mm pripremka, a sigurnosna visina nalazi se iznad tog kuta. Ponovno generirana putanja alata i dalje ima **51 upozorenje o zarezivanju** na mjestima gdje prelazi preko zaštićene gotove površine. Postprocesor odbija projekt dok ta upozorenja postoje.

Za postavku za obradu postavite sigurnosnu visinu iznad pripremka i svih naprava. Poravnajte nagnutu ravninu i njezino ishodište s predviđenom plohom, a zatim ispravite dubinu rezanja i granicu obrade tako da glodalo ne zahvaća zaštićeni gotovi model. Ponovno generirajte putanju alata i prije postprocesiranja ili obrade provjerite da nema upozorenja o zarezivanju ni o sudaru. Program s nagnutim položajem za koji simulacija pripremka javlja "not judged" (nije ocijenjeno) nije prošao sigurnosnu provjeru. Pogledajte [Provjere](@/guide/multi-axis/checks.md).

## Postupak: blok obrađen s tri strane, 3+1

Na stroju sa stolom A (na primjer s datotekom za Tormach microARC 4).

1. Stegnite blok na rotacijsku os i postavite nultočku obratka na njezinu središnju os.
2. Operacija 1: 2D Pocket (džep) ili Face na gornjoj strani, bez nagiba (A0).
3. Operacija 2: kopirajte prethodnu, označite **Tilted plane (3+2)**, A = 90, B = 0 i postavite Plane origin (ishodište ravnine) u točku na toj plohi.
4. Operacija 3: isto, uz A = -90.
5. Pokrenite svaku operaciju, a zatim Post.

Na stolu s jednom osi A ova kontrola nagnute ravnine doseže kutove A od -90 do 90 stupnjeva. Da biste došli do suprotne plohe, upotrijebite drugo stezanje s poravnanjem izratka **Flip over X**. U tako poravnatom stezanju upotrijebite ravninske operacije bez nagnute ravnine; kombinacija poravnanja stezanja i nagnute ravnine odbija se.

## Postupak: rupa pod kutom, 3+2

CamCraftova operacija bušenja (Drill) nema nagib, pa se rupa koja odstupa od okomice reže kao krug: na stroju s nagibnom glavom dodajte operaciju **Circular** (kružni džep sa zadanim središtem i polumjerom), označite **Tilted plane (3+2)**, postavite A i B tako da os alata bude uzduž rupe, postavite ishodište ravnine (Plane origin) u ulaznu točku rupe i zadajte dubinu. Ciklus bušenja pod kutom nije implementiran.

## Nije implementirano

- Ciklusi bušenja s nagibom.
- Ocjenjivanje programa s nagibom u simulaciji pripremka: za program sa zadanom orijentacijom alata izričito se prijavljuje "not judged" (nije ocijenjen), umjesto da se ocjenjuje kao da alat stoji okomito. Gore navedene provjere dosega i drške alata i dalje se izvode.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

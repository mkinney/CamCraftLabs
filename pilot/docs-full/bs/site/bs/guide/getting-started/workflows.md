+++
title = "Uobičajeni tokovi rada"
description = "Upute za pojedine zadatke, od čeonog glodanja bloka do ponovne obrade postprocesorom za drugu mašinu."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Kratke upute, po jedna za svaki zadatak. One nisu referentni priručnik: svaka sadrži link na stranicu koja detaljno objašnjava ekran. Svaka uputa završava na isti način: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, zatim {{ <icon name="act-post" /> }} **Post**, koji odbija posao i navodi po imenu šta nije sigurno ako takvo nešto postoji (pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md)). Uspješan prolaz kroz postprocesor nije garancija; pročitajte program i izvršite ga probno bez rezanja ([Izvoz postprocesorom](@/guide/check-and-post/posting.md)).

Postupci koriste jedan ogledni dio: `testdata/models/Milling-test.step` u repozitoriju, mali STEP model. Bilo koji vaš STEP dio funkcioniše na isti način.

Svi postupci počinju na isti način: {{ <icon name="folder-open" /> }} **Model** za uvoz dijela, {{ <icon name="tree-stock" /> }} **Stock** za opis bloka, {{ <icon name="tree-wcs" /> }} **Origin** za postavljanje nulte tačke radnog predmeta, {{ <icon name="tools" /> }} **Tools** > **New tool…** za izradu reznih alata ([Prvo pokretanje](@/guide/getting-started/first-run.md)).

## Čeona obrada vrha pripremka

1. Na stranici **Stock** odaberite Box i upotrijebite **Fit to Models** tako da blok pokrije dio. Fit to Models prvo primjenjuje osu, oblik, položaj i zakret pripremka koje ste pripremili na stranici, pa prije toga ne morate kliknuti Apply. Svaka strana kvadra ima svoj dodatak za obradu: gornjoj strani dajte dodatni materijal koji želite skinuti čeonom obradom.
2. Napravite ravni ili čeoni alat za glodanje pod **Tools** > **New tool…**, veći od širine prolaza koju želite.
3. Dodajte **Face** na kartici **2D**. Reže od vrha pripremka naniže do vrha dijela, u koracima od 0.5 mm. Da biste to promijenili, upotrijebite **Cut Z** i, pod **Levels**, **Stepdown** na **Heights**. Na **Passes** podesite **Stepover (Y spacing)**.
4. Kliknite **Generate**, zatim **Simulate**: alat mora obraditi cijelu gornju stranu pripremka. **Deviate** prikazuje preostali materijal.

Više: [Operacije](@/guide/operations/_index.md).

## Obradite blok u dvije postavke tako da strane stoje okomito jedna na drugu

1. Postavite prvu stranu kao gore: **Face**, zatim **Contour** oko vanjske strane, ostavljajući onoliko materijala koliko želite zadržati za završni prolaz.
2. Setup > **Setups** > **New setup**, uz označeno **Carry stock and WCS over**. Nova postavka počinje od kopije pripremka i nulte tačke radnog predmeta iz prve.
3. Ponovo postavite pripremak i nultu tačku radnog predmeta tako da opisuju preokrenuti blok (stranica Settings te postavke sadrži poravnanje, uključujući preokretanja kao što je **Flip over X**).
4. Na stranici Settings nove postavke podesite izvor pripremka na ono što prva postavka ostavlja iza sebe, tako da provjera vidi čeono i konturno obrađen blok.
5. Dodajte **Face** do konačne debljine. **Generate**, **Simulate**.
6. **Post** zapisuje program za svaku postavku. CamCraft odbija preneseni pripremak koji ne može provjeriti, na primjer između postavki na različitim mašinama.

Više: [Postavke](@/guide/set-up/setups.md).

## Džep i konturna obrada 2D dijela

1. Uvezite STEP model i postavite pripremak kao gore.
2. Dodajte **Pocket** na kartici **2D**. Na **Geometry** odaberite dno džepa (lice) ili njegovu petlju u prozoru prikaza (klik bira cijelo lice).
3. Na **Heights** podesite **Bottom Z** na dno džepa i podesite **Stepdown** pod **Levels**. Na **Passes** podesite **Stepover** i **Stock to leave** tako da gruba obrada ostavi materijal za prolaz završne obrade.
4. Kliknite **Generate**. Dodajte drugi **Pocket** ili **Contour** na istoj geometriji, uz **Stock to leave** na nuli, za prolaz završne obrade, a na isti način i **Contour** oko vanjske strane. Za završnu obradu stijenke jednim alatom možete i uključiti **Finish in this operation** u **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** i **Spring passes**) umjesto dodavanja druge operacije; zadržite zasebne operacije za grubu i završnu obradu kad god vam treba drugi alat, drugačija strategija ulaza u materijal ili zaseban prolaz završne obrade operacijom **Pocket**.
5. **Simulate** i **Deviate**; dugmad **Frame gouge** i **Frame rest** pomjeraju pogled na najgora mjesta.

## Bušenje i urezivanje navoja u nizu rupa

1. Dodajte **Drill** na kartici **Drill**. Kliknite **Detect holes** da pronađete rupe u modelu ili sami odaberite rupe: kliknite **Pick holes** na kartici Geometry, zatim u prikazu kliknite stijenku rupe ili njenu kružnu ivicu da je dodate, a kliknite rupu na popisu da je uklonite. Svaki odabir je jedan korak za poništavanje. Klikovi rade u zadanom načinu odabira Models, a drugi klik dvoklika ne uklanja rupu ponovo. Kliknite **Stop picking holes** kada završite. Operacije za izbušivanje provrta (Bore) i navoj (Thread) imaju isto dugme; preko MCP-a, `add_picked_hole` i `remove_picked_hole` rade isto.
2. Odaberite ciklus (**Cycle**): zabušivanje, bušenje, bušenje s prekidima (peck), duboko bušenje ili urezivanje navoja. Za bušenje s prekidima (peck) podesite **Peck depth**.
3. Dodajte po jednu operaciju za svaki alat: prvo zabušivač (kratka burgija za početak rupe), zatim burgiju, zatim ureznik (ili operaciju **Thread** na kartici **2D** za glodanje navoja).
4. **Generate** za svaku, **Simulate** i **Post**. Kruto urezivanje navoja zahtijeva mašinu za koju je navedeno da ga podržava; mašina bez te podrške se odbija, uz navođenje njenog naziva.

## Skošenje i skidanje srha s ivica

1. Dodajte **Chamfer** na kartici **2D** za ivice koje odaberete ili **Deburr** na kartici **3D** da oborite svaku ivicu.
2. Upotrijebite alat za skošenje ili mali kuglasti alat za glodanje; njegovu veličinu podesite pod **Tools**.
3. **Generate**, zatim **Deviate** da provjerite obaranje ivice u odnosu na model.

## 3D gruba obrada i završna obrada površine

1. Dodajte **Adaptive** na kartici **2D** ili 3D strategiju za grubu obradu pod **3D Pocket**, uz **Stock to leave** na **Passes** za završnu obradu.
2. Dodajte **3D Finish** i odaberite strategiju (paralelno, scallop, waterline, pencil i druge). Upotrijebite kuglasti alat za glodanje.
3. Za obradu ostatka materijala upotrijebite postavku **Rest roughing** u operaciji grube obrade, tako da ona radi na onome što je prethodna operacija ostavila.
4. **Generate** za svaku, **Simulate**, **Deviate**: prvo potražite neželjeno zasijecanje alata u komad, a zatim preostali materijal.

## Tokarenje jednostavnog dijela na strugu

1. Kliknite dugme za način rada mašine pored kartica trake i odaberite **Turning**. Traka sada sadrži i karticu **Turn**.
2. Postavite pripremak kao valjak, a nultu tačku radnog predmeta na steznoj glavi ili na čelu.
3. Dodajte **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** i **Part**, tim redoslijedom, svaku sa svojim alatom.
4. **Generate** za svaku po redoslijedu, **Simulate**, zatim **Post** s postprocesorom Fanuc Lathe.

## Izrezivanje dijela iz ploče

Na CNC ruteru: slijedite cijeli vodič u [Vaš prvi dio na ruteru](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, ugao `G54`, `Drill`, `2D Pocket` i `2D Contour` s mostićima materijala koji drže dio — **Tab count**, **Tab width** i **Tab height** pod **Passes** — uz napomene o ruteru RichAuto DSP A11 u radionici).

Na plazma stolu: kliknite dugme za način rada mašine i odaberite **Plasma cutting**, dodajte **Plasma Profile** i na njenoj stranici podesite **Compensation** i **Direction**. Alat gorionika napravite s **Kerf width**; **Pierce height** se nalazi na stranici operacije.

**Simulate** i **Post** kao i obično.

## Ponovno postprocesiranje posla za drugu mašinu

1. Otvorite stranicu **Machine** te postavke i **Load machine (.mch)** ili odaberite drugu mašinu, zatim odaberite njen postprocesor na stranici **Post**.
2. Ponovo generišite zastarjele operacije (**Regenerate all stale** ili **Generate** na svakoj).
3. **Post**. Pročitajte šta je odbijeno: odbijanje zbog ograničenja mašine navodi osu ili parametar i granicu. Ispravite postavku obrade (setup), a ne granicu.

## Korištenje biblioteke alata

**Tools** može izvesti biblioteku (**Export library…**), a **Import library…** je ponovo učitava, pa se alati koriste i u drugim poslovima.

## Spremanje rasporeda panela

Nakon što rasporedite panele, otvorite **View > Panels > Panel setups...**. Unesite naziv i odaberite **Save current setup**. Odaberite **Load** pored spremljenog rasporeda da ga vratite ili **Delete** da ga uklonite. **Reset layout** vraća zadani raspored.

Spremljeni raspored čuva otvorene panele, veličine podjela, redoslijed kartica, aktivne kartice, sklopljene panele i položaje plutajućih prozora.

Ne treba vam spremljena postavka da bi paneli ostali tamo gdje ste ih stavili. Kada se CamCraft zatvori, čuva raspored iz tog trenutka i pri sljedećem pokretanju otvara se s njim: panel Properties koji ste premjestili lijevo, ispod panela Browser, i dalje je tamo. **Open with the panels as they were at the last close** je uključeno prema zadanim postavkama. Isključite ga da biste počinjali sa zadanim rasporedom. Ako prije zatvaranja izvršite vraćanje (**Reset layout** ili **Reset to default** u ovom prozoru), pri sljedećem pokretanju dobijate zadani raspored. Ako se raspored od posljednjeg zatvaranja ne može pročitati, koristi se posljednja postavka koju ste spremili ili učitali, inače zadani raspored, a statusna traka navodi razlog.

Postavke panela su postavke aplikacije u `panel-setups.json`, odvojene od projekta. Učitavanje rasporeda mijenja stanje prikaza i ne ulazi u historiju poništavanja.

## Još nije dostupno

Uvoz biblioteke alata iz drugog sistema i način rada mašine za ruter (mostići materijala danas rade u konturnoj obradi na glodalici) ovdje nisu opisani jer još nisu na `main`.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

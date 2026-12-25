+++
title = "Uobičajeni tijekovi rada"
description = "Upute za zadatke, od čeonog glodanja bloka do ponovnog postprocesiranja za drugi stroj."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Kratke praktične upute, po jedna za svaki zadatak. One nisu referentni priručnik: svaka sadrži poveznicu na stranicu koja detaljno objašnjava zaslon. Svaka uputa završava na isti način: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, a zatim {{ <icon name="act-post" /> }} **Post**, koji, ako nešto nije sigurno, odbija postprocesiranje i to poimence navodi (pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md)). Uspješno postprocesiranje nije jamstvo; pročitajte program i izvedite ga probno na prazno ([Postprocesiranje](@/guide/check-and-post/posting.md)).

Recepti koriste jedan ogledni dio: `testdata/models/Milling-test.step` u repozitoriju, mali STEP model. Svaki vaš STEP dio funkcionira jednako.

Svi recepti počinju na isti način: {{ <icon name="folder-open" /> }} **Model** za uvoz dijela, {{ <icon name="tree-stock" /> }} **Stock** za opis bloka, {{ <icon name="tree-wcs" /> }} **Origin** za postavljanje nultočke obratka, {{ <icon name="tools" /> }} **Tools** > **New tool…** za izradu reznih alata ([Prvo pokretanje](@/guide/getting-started/first-run.md)).

## Čeono glodanje gornje strane pripremka

1. Na stranici **Stock** odaberite Box i upotrijebite **Fit to Models** tako da blok prekrije dio. Fit to Models najprije primjenjuje os, oblik, položaj i zakret pripremka koje ste pripremili na stranici, pa prije toga ne morate kliknuti Apply. Svaka ploha kvadra ima vlastiti dodatak za obradu: gornjoj dajte višak materijala koji želite skinuti čeonim glodanjem.
2. Izradite ravno ili čeono glodalo pod **Tools** > **New tool…**, veće od širine prolaza koju želite.
3. Dodajte **Face** na kartici **2D**. Reže od vrha pripremka prema dolje do vrha dijela, u koracima od 0.5 mm. Da biste to promijenili, upotrijebite **Cut Z** i, pod **Levels**, **Stepdown** na **Heights**. Na **Passes** postavite **Stepover (Y spacing)**.
4. Kliknite **Generate**, zatim **Simulate**: alat mora obraditi cijelu gornju stranu pripremka. **Deviate** prikazuje sav preostali materijal.

Više: [Operacije](@/guide/operations/_index.md).

## Obrada bloka na okomite stranice u dva stezanja

1. Postavite prvu stranu kao gore: **Face**, zatim **Contour** po vanjskoj strani, ostavljajući materijal koji želite zadržati za posljednji prolaz.
2. Setup > **Setups** > **New setup**, s označenom opcijom **Carry stock and WCS over**. Novo stezanje počinje od kopije pripremka i nultočke obratka iz prvoga.
3. Ponovno postavite pripremak i nultočku obratka tako da opisuju preokrenuti blok (stranica Settings tog stezanja sadrži poravnanje, uključujući preokretanja kao što je **Flip over X**).
4. Na stranici Settings novog stezanja postavite izvor pripremka na ono što ostaje nakon prvog stezanja, tako da verifikacija vidi čeono i konturno obrađen blok.
5. Dodajte **Face** do konačne debljine. **Generate**, **Simulate**.
6. **Post** zapisuje program za svako stezanje. CamCraft odbija preneseni pripremak koji ne može provjeriti, primjerice između stezanja na različitim strojevima.

Više: [Stezanja](@/guide/set-up/setups.md).

## Džep i konturno glodanje na 2D dijelu

1. Uvezite STEP model i postavite pripremak kao gore.
2. Dodajte **Pocket** na kartici **2D**. Na **Geometry** u prozoru prikaza odaberite plohu dna džepa ili njezinu petlju (klik odabire cijelu plohu).
3. Na **Heights** postavite **Bottom Z** na dno džepa i postavite **Stepdown** pod **Levels**. Na **Passes** postavite **Stepover** i **Stock to leave** tako da gruba obrada ostavi materijal za prolaz završne obrade.
4. Kliknite **Generate**. Za prolaz završne obrade dodajte drugi **Pocket** ili **Contour** na istoj geometriji, s **Stock to leave** postavljenim na nulu, a na isti način i **Contour** po vanjskoj strani. Za završnu obradu stijenke jednim alatom možete i uključiti **Finish in this operation** u operaciji konturnog glodanja **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** i **Spring passes**) umjesto dodavanja druge operacije; zadržite zasebne operacije grube i završne obrade kad god trebate drukčiji alat, drukčiju strategiju ulaza alata ili zaseban prolaz završne obrade operacije **Pocket**.
5. **Simulate** i **Deviate**; gumbi **Frame gouge** i **Frame rest** usmjeravaju pogled na najlošija mjesta.

## Bušenje i urezivanje navoja u nizu rupa

1. Dodajte **Drill** na kartici **Drill**. Kliknite **Detect holes** da biste pronašli rupe u modelu ili ih odaberite sami: kliknite **Pick holes** na kartici Geometry, zatim u prikazu kliknite stijenku ili kružni brid rupe da biste je dodali, a kliknite rupu s popisa da biste je uklonili. Svaki odabir jedan je korak poništavanja. Klikovi rade u zadanom načinu odabira Models, a drugi klik dvoklika ne uklanja rupu ponovno. Kada završite, kliknite **Stop picking holes**. Operacije za provrt (Bore) i navoj (Thread) imaju isti gumb; preko MCP-a `add_picked_hole` i `remove_picked_hole` rade isto.
2. Odaberite ciklus (**Cycle**): zabušivanje, bušenje, bušenje u koracima s izvlačenjem svrdla (peck), duboko bušenje ili urezivanje navoja. Za peck postavite **Peck depth**.
3. Dodajte po jednu operaciju za svaki alat: najprije zabušivač, zatim svrdlo, pa ureznik (ili operaciju **Thread** na kartici **2D** za izradu navoja navojnim glodalom).
4. **Generate** za svaku, **Simulate** i **Post**. Kruto urezivanje navoja zahtijeva stroj za koji je navedeno da ga podržava; stroj bez te podrške odbija se uz poruku koja ga imenuje.

## Skošenje i skidanje srha s bridova

1. Dodajte **Chamfer** na kartici **2D** za bridove koje sami odaberete ili **Deburr** na kartici **3D** za obaranje svakog brida.
2. Upotrijebite alat za skošenje ili malo kuglasto glodalo; njegovu veličinu postavite pod **Tools**.
3. **Generate**, zatim **Deviate** da biste obaranje brida provjerili prema modelu.

## 3D gruba i završna obrada površine

1. Dodajte **Adaptive** na kartici **2D** ili 3D strategiju grube obrade pod **3D Pocket**, sa **Stock to leave** na **Passes** za završnu obradu.
2. Dodajte **3D Finish** i odaberite strategiju (paralelna, s ostatkom u obliku šiljaka (scallop), konturna na konstantnoj visini Z (waterline), duž unutarnjih kutova (pencil) i druge). Upotrijebite kuglasto glodalo.
3. Za obradu ostataka materijala upotrijebite postavku **Rest roughing** na operaciji grube obrade tako da obrađuje ono što je ostavila prethodna operacija.
4. **Generate** za svaku, **Simulate**, **Deviate**: najprije potražite neželjeno zarezivanje alata u dio, a zatim preostali materijal.

## Tokarenje jednostavnog dijela na tokarilici

1. Kliknite gumb za način rada stroja uz kartice na vrpci i odaberite **Turning**. Vrpca sada sadrži karticu **Turn**.
2. Postavite pripremak kao valjak, a nultočku obratka na steznu glavu ili na čeonu plohu.
3. Dodajte **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** i **Part**, tim redoslijedom, svaku s vlastitim alatom.
4. **Generate** za svaku po redoslijedu, **Simulate**, a zatim **Post** s postprocesorom Fanuc Lathe.

## Rezanje dijela iz ploče

Na CNC routeru: slijedite cijeli vodič u [Vaš prvi dio na routeru](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, nultočka `G54` na uglu, `Drill`, `2D Pocket` i `2D Contour` s mostićima koji drže izradak — **Tab count**, **Tab width** i **Tab height** pod **Passes** — te napomene za router u radionici s upravljačkom jedinicom RichAuto DSP A11).

Na stolu za plazmu: kliknite gumb za način rada stroja i odaberite **Plasma cutting**, dodajte **Plasma Profile** te na njezinoj stranici postavite **Compensation** i **Direction**. Alat plamenik izradite s **Kerf width**; **Pierce height** nalazi se na stranici operacije.

**Simulate** i **Post** kao i obično.

## Ponovno postprocesiranje posla za drugi stroj

1. Otvorite stranicu **Machine** stezanja i kliknite **Load machine (.mch)** ili odaberite drugi stroj, zatim na stranici **Post** odaberite njegov postprocesor.
2. Ponovno generirajte zastarjele operacije (**Regenerate all stale** ili **Generate** na svakoj).
3. **Post**. Pročitajte što je odbijeno: odbijanje zbog granice stroja navodi os ili postavku i granicu. Ispravite stezanje, a ne granicu.

## Korištenje biblioteke alata

**Tools** može izvesti biblioteku (**Export library…**), a **Import library…** je učitava natrag, pa se alati ponovno koriste u različitim poslovima.

## Spremanje rasporeda ploča

Nakon što rasporedite ploče, otvorite **View > Panels > Panel setups...**. Unesite naziv i odaberite **Save current setup**. Odaberite **Load** pokraj spremljenog rasporeda da biste ga vratili ili **Delete** da biste ga uklonili. **Reset layout** vraća zadani raspored.

Spremljeni raspored čuva otvorene ploče, veličine podjela, redoslijed kartica, aktivne kartice, sažete ploče i položaje plutajućih prozora.

Ne trebate spremljeni raspored da bi ploče ostale ondje gdje ste ih postavili. Kada se CamCraft zatvori, čuva raspored iz tog trenutka i sljedeće se pokretanje otvara s njime: okno Properties koje ste premjestili ulijevo, ispod okna Browser, i dalje je ondje. Opcija **Open with the panels as they were at the last close** uključena je prema zadanim postavkama. Isključite je da biste počinjali sa zadanim rasporedom. Vraćanje rasporeda (**Reset layout** ili **Reset to default** u ovom prozoru) prije zatvaranja daje zadani raspored pri sljedećem pokretanju. Ako se raspored od posljednjeg zatvaranja ne može pročitati, koristi se posljednji raspored koji ste spremili ili učitali, a inače zadani raspored, i statusna traka navodi razlog.

Spremljeni rasporedi ploča postavke su aplikacije u `panel-setups.json`, odvojene od projekta. Učitavanje rasporeda mijenja stanje prikaza i ne ulazi u povijest poništavanja.

## Još nije dostupno

Uvoz biblioteke alata iz drugog sustava i način rada stroja za router (mostići danas rade na operaciji konturnog glodanja Contour na glodalici) ovdje nisu opisani jer još nisu na `main`.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

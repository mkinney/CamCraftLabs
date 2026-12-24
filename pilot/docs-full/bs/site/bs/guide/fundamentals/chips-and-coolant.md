+++
title = "Odvođenje strugotine i rashladno sredstvo"
description = "Uklanjanje strugotine iz dubokih rezova i postavke za rashladno sredstvo koje CamCraft zapisuje."
weight = 5
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

**Strugotina mora izaći iz reza.** Strugotina koja ostane u dubokom džepu ili žlijebu ponovo se reže. To zagrijava reznu ivicu, ostavlja tragove na površini i može zaglaviti alat. Rizik raste s dubinom, kod uskih žljebova (gdje strugotina nema kuda) i kod ljepljivih materijala.

**Duboki džepovi i žljebovi.** Režite u koracima ograničene dubine umjesto punom dužinom reznog dijela alata. U žlijebu strugotina može izaći samo kroz spiralni utor alata, zato koristite lakši rez, manju dubinu rezanja po prolazu ili alat s manjim brojem zuba.

**Duboko bušenje s izvlačenjem (peck).** U dubokoj rupi burgija se između uzastopnih koraka bušenja odmiče djelimično ili potpuno, kako bi se strugotina uklonila i rashladno sredstvo moglo doprijeti do vrha. Rupi dubljoj od nekoliko promjera to je obično potrebno.

**Zrak, magla ili obilno hlađenje.** Obilni mlaz rashladnog sredstva hladi i ispire strugotine te odgovara čeliku i dubokim rezovima. Magla djeluje slabije. Mlaz zraka uklanja strugotine i izbjegava toplotni šok koji povremeno rashladno sredstvo izaziva na tvrdom metalu, pa je čest izbor za aluminij i plastiku. Rashladno sredstvo kroz alat dovodi tekućinu do vrha alata u dubokoj rupi.

## Šta radi CamCraft

- **Duboko bušenje s izvlačenjem.** U operaciji bušenja **Cycle** nudi **Peck** za lomljenje strugotine i **Deep peck (full retract)** za potpuno izvlačenje između koraka bušenja, uz cikluse bušenja, urezivanja navoja i izbušivanja. **Peck depth** određuje prirast. **Dwell at bottom** vrijedi za cikluse koji to podržavaju.
- **Stepdown** ograničava dubinu po nivou u džepovima i žlijebovima.
- **Coolant** se bira za svaku operaciju posebno: **Off**, **Flood**, **Mist**, **Air** ili **Through tool**. Postprocesor za tu operaciju uključuje vlastiti kod mašine. **Air** je mlaz zraka koji uklanja strugotine bez tekućine. Izbor za koji mašina ne navodi nikakav kod, kao što je zrak na mašini bez stavke za zrak ili rashladno sredstvo kroz alat na mašini koja to nema, zaustavlja postprocesor uz poruku koja navodi taj izbor po imenu, umjesto da se kod upiše nagađanjem. Načine hlađenja rashladnim sredstvom deklariše datoteka s opisom mašine; pogledajte [Tipovi mašina](@/guide/check-and-post/machines.md). Mašina čije je jedino rashladno sredstvo zrak započinje nove operacije s opcijom **Air**.
- **Zadana vrijednost dolazi od mašine.** Nova operacija počinje s rashladnim sredstvom koje datoteka s opisom mašine navodi kao zadano. Glodalice (routeri) Grbl, grblHAL, TinyG i Sienci AltMill započinju nove operacije s opcijom **Off**: većina hobi routera nema obilno hlađenje, a njihov pin M8 često nije spojen ili upravlja nečim drugim. Flood i Mist ostaju u ponudi za router koji ih ima. Datoteka s opisom mašine koja ne navodi zadanu vrijednost započinje nove operacije s opcijom **Flood**, ili sa svojim prvim rashladnim sredstvom ako ne navodi obilno hlađenje. Operacija zadržava rashladno sredstvo koje ima spremljeno, pa postprocesor postojeći dokument obrađuje kao i prije.
- **Dokument čuva vlastitu kopiju mašine.** Dokument spremljen prije nego što je ova zadana vrijednost postojala i dalje započinje nove operacije s opcijom **Flood**. Ponovo izaberite mašinu u biraču mašina da biste dobili njenu zadanu vrijednost.

CamCraft ne modelira strugotine, pa vam ne može reći da će se žlijeb zapuniti strugotinom. Pažljivo pratite prvi rez.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

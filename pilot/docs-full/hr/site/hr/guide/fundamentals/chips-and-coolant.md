+++
title = "Odvođenje strugotine i rashladno sredstvo"
description = "Izbacivanje strugotine iz dubokih rezova i postavke za rashladno sredstvo koje CamCraft zapisuje."
weight = 5
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

**Strugotina mora izaći iz reza.** Strugotina koja ostane u dubokom džepu ili utoru ponovno se reže. To zagrijava oštricu, oštećuje površinu i može zaglaviti alat. Rizik raste s dubinom, kod uskih utora (gdje strugotina nema kamo otići) i kod ljepljivih materijala.

**Duboki džepovi i utori.** Režite u koracima ograničene dubine umjesto cijelom duljinom rezne oštrice. U utoru strugotina može izaći samo kroz žlijeb alata, stoga upotrijebite lakši rez, manju dubinu po koraku ili alat s manjim brojem zubi.

**Bušenje u koracima.** U dubokoj rupi svrdlo se između koraka djelomično ili potpuno izvlači kako bi se uklonila strugotina i kako bi rashladno sredstvo moglo doći do vrha. Rupi dubljoj od nekoliko promjera to je obično potrebno.

**Zrak, uljna maglica ili obilno hlađenje.** Obilno dovođena rashladna tekućina hladi i ispire strugotine te je prikladna za čelik i duboke rezove. Uljna maglica je blaže hlađenje. Mlaz zraka uklanja strugotine i izbjegava toplinski šok tvrdog metala koji nastaje pri isprekidanom dovodu rashladnog sredstva, pa je čest izbor za aluminij i plastiku. Rashladno sredstvo kroz alat dovodi tekućinu do vrha alata u dubokom provrtu.

## Što CamCraft radi

- **Bušenje u koracima.** Polje **Cycle** u operaciji bušenja nudi **Peck** za lomljenje strugotine i **Deep peck (full retract)** za potpuno izvlačenje svrdla između koraka, uz cikluse bušenja, urezivanja navoja i izbušivanja. **Peck depth** postavlja veličinu koraka. **Dwell at bottom** primjenjuje se na cikluse koji to podržavaju.
- **Stepdown** ograničava dubinu po razini u džepovima i utorima.
- **Coolant** se bira za svaku operaciju zasebno: **Off**, **Flood**, **Mist**, **Air** ili **Through tool**. Postprocesor za tu operaciju uključuje vlastiti kod stroja. **Air** je mlaz zraka koji uklanja strugotine bez tekućine. Izbor za koji stroj ne navodi kod, kao što je zrak na stroju bez unosa za zrak ili rashladno sredstvo kroz alat na stroju koji to nema, blokira postprocesiranje uz poruku koja taj izbor navodi po imenu, umjesto da se kod zapiše nagađanjem. Načine hlađenja deklarira datoteka s opisom stroja; pogledajte [Vrste strojeva](@/guide/check-and-post/machines.md). Na stroju čije je jedino rashladno sredstvo zrak nove operacije počinju s opcijom **Air**.
- **Zadana vrijednost dolazi od stroja.** Nova operacija počinje s rashladnim sredstvom koje datoteka s opisom stroja navodi kao zadano. Na glodalicama Grbl, grblHAL, TinyG i Sienci AltMill nove operacije počinju s opcijom **Off**: većina hobi glodalica nema obilno hlađenje, a njihov pin M8 često nije spojen ili upravlja nečim drugim. Flood i Mist ostaju dostupni za glodalicu koja ih ima. Ako datoteka s opisom stroja ne navodi zadanu vrijednost, nove operacije počinju s opcijom **Flood** ili, ako ne navodi flood, sa svojim prvim rashladnim sredstvom. Operacija zadržava rashladno sredstvo koje je u njoj spremljeno, pa se postojeći dokument postprocesira kao i prije.
- **Dokument čuva vlastitu kopiju stroja.** U dokumentu spremljenom prije nego što je ta zadana vrijednost postojala nove operacije i dalje počinju s opcijom **Flood**. Ponovno odaberite stroj u izborniku strojeva kako biste dobili njegovu zadanu vrijednost.

CamCraft ne modelira strugotine, pa vam ne može reći da će se utor začepiti. Pažljivo pratite prvi rez.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

+++
title = "Krutost, podrhtavanje i progib"
description = "Zašto dugi alati, tanke stijenke i labava stezanja loše režu i što promijeniti."
weight = 4
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

**Omjer duljine i promjera alata.** Kod savijanja se alat ponaša poput konzole: progib raste s trećom potencijom duljine izboja, a opada s četvrtom potencijom promjera. Kada je duljina izboja veća od otprilike četiri promjera, alat zahtijeva lakše rezove, a iznad otprilike šest promjera znatno lakše. Alat koji se progiba reže konusnu stijenku, pa dio ostaje širi pri dnu nego pri vrhu.

**Tanke stijenke i dna.** Tanka stijenka izmiče se od alata, vraća se natrag i zatim ponovno biva rezana, što uzrokuje podrhtavanje, lošu točnost mjera i hrapavu površinu. Tanko dno ponaša se jednako pod aksijalnim opterećenjem.

**Ostavite materijal radi krutosti, a njega završno obradite na kraju.** Grubu obradu izvedite dok je dio još debeo, krut blok. Za završnu obradu ostavite dodatak za obradu, a tanke značajke obradite na mjeru u zadnjem laganom prolazu, po mogućnosti u nekoliko plitkih prolaza, tako da stijenku podupire neobrađeni materijal ispod alata.

**Pomicanje dijela.** Rezanje oslobađa naprezanja u materijalu, a stezanje može deformirati tanak dio. Gruba obrada obiju strana prije završne obrade bilo koje od njih te otpuštanje i lagano ponovno stezanje prije završnog prolaza uobičajeni su načini da se dio slegne.

**Kad alat podrhtava.** Podrhtavanje je samopobudna vibracija: ton pravilne visine i valovita površina. Mijenjajte jedno po jedno: smanjite radijalni zahvat, skratite duljinu izboja, provjerite stezni pribor, a zatim malo povećajte ili smanjite broj okretaja vretena (broj okretaja pri kojem se izbjegava rezonancija pronalazi se isprobavanjem). Manji posmak uz isti broj okretaja obično pogoršava stanje jer strugotina postaje pretanka.

## Što CamCraft radi

- **Stock to leave** na kartici Passes je dodatak za obradu koji ostaje za završnu obradu: gruba obrada staje za taj iznos prije modela, a kasnija operacija taj materijal obrađuje do kraja. Završnu obradu stavite na kraj redoslijeda; pogledajte [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md).
- **Mostići pri konturnom glodanju** (broj, širina i visina mostića) drže profilirani izradak spojenim s pripremkom dok se reže njegova kontura.
- **Bočni pomak, dubina po koraku i zahvat** zadaju se za svaku operaciju zasebno, pa je lagani završni prolaz na tankoj stijenci zasebna operacija s vlastitim postavkama.
- **Držači alata i duljina izboja** spremljeni su uz alat, a sudari s držačima alata se provjeravaju ([Odabir alata](@/guide/fundamentals/tool-selection.md)).
- **Workholding** i naprave pripadaju stezanju, a sudari s napravama se provjeravaju; pogledajte [Stezni pribor](@/guide/set-up/workholding.md).

CamCraft ne modelira savijanje alata, savijanje izratka ni podrhtavanje. Ne može vas upozoriti da je stijenka pretanka ili alat predug za neki rez. Ta procjena i provjera prvog reza na vama su.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

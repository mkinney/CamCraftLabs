+++
title = "Krutost, vibracije i ugib"
description = "Zašto dugi alati, tanke stijenke i labava stezanja daju loš rez i šta promijeniti."
weight = 4
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

**Odnos dužine i prečnika alata.** Alat se savija poput konzole: ugib raste s trećom potencijom prepusta, a opada s četvrtom potencijom prečnika. Kod prepusta većeg od otprilike četiri prečnika alatu su potrebni lakši rezovi, a iznad otprilike šest potrebni su mu znatno lakši. Ugnut alat reže konusnu stijenku, pa dio ostaje širi pri dnu nego pri vrhu.

**Tanke stijenke i dna.** Tanka stijenka izmiče od alata, vraća se i zatim se ponovo reže, što uzrokuje vibracije, lošu tačnost mjere i hrapavu površinu. Tanko dno ponaša se isto pod aksijalnim opterećenjem.

**Ostavite materijal radi krutosti, a završnu obradu uradite posljednju.** Grubu obradu izvedite dok je dio još debeo, krut blok. Ostavite dodatak za obradu za završnu obradu, a tanke elemente izrežite na mjeru laganim završnim prolazom, po mogućnosti u nekoliko plitkih prolaza, tako da stijenka bude poduprta još neodrezanim materijalom ispod alata.

**Pomjeranje dijela.** Rezanje oslobađa naprezanja u materijalu, a stezanje može deformisati tanak dio. Uobičajeni načini da se dio slegne jesu gruba obrada obje strane prije završne obrade bilo koje od njih te otpuštanje i lagano ponovno stezanje prije prolaza fine obrade.

**Kada se pojave vibracije (chatter).** Chatter je samopobuđena vibracija: pravilan ton i valovita površina. Mijenjajte jednu po jednu stvar: smanjite radijalni zahvat, skratite prepust, provjerite stezanje obratka, a zatim malo povećajte ili smanjite broj obrtaja vretena (broj obrtaja pri kojem nema rezonancije pronalazi se probanjem). Manji posmak uz isti broj obrtaja obično pogoršava stanje jer strugotina postaje pretanka.

## Šta radi CamCraft

- **Stock to leave** na kartici Passes je dodatak za obradu koji ostaje za završnu obradu: gruba obrada zaustavlja se na toj udaljenosti od modela, a kasnija operacija to završava. Završnu obradu stavite posljednju po redoslijedu; pogledajte [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md).
- **Mostići na konturi** (broj, širina i visina mostića) drže dio koji se obrađuje po profilu spojenim s pripremkom dok se reže njegova vanjska kontura.
- **Razmak između prolaza, dubina rezanja i zahvat** zadaju se za svaku operaciju, pa je lagani prolaz završne obrade na tankoj stijenci zasebna operacija s vlastitim postavkama.
- **Držači i prepust** pohranjuju se uz alat, a sudari s njima se provjeravaju ([Izbor alata](@/guide/fundamentals/tool-selection.md)).
- **Workholding** i stezne naprave pripadaju postavci, a sudari sa steznom napravom se provjeravaju; pogledajte [Stezanje obratka](@/guide/set-up/workholding.md).

CamCraft ne modelira ugib alata, savijanje dijela niti vibracije (chatter). Ne može vas upozoriti da je stijenka pretanka ili alat predug za neki rez. Ta procjena i provjera prvog reza su vaša odgovornost.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

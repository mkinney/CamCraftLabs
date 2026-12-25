+++
title = "Strategija putanje alata"
description = "Adaptivna i klasična gruba obrada, istosmjerno i suprotnosmjerno glodanje, strategije završne obrade i obrada ostatka materijala."
weight = 3
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

**Klasična gruba obrada** čisti džep u paralelno pomaknutim prstenovima ili rasterskom putanjom. U uglovima i pri zatvaranju prstena alat iznenada zahvata više materijala, pa opterećenje naglo skoči. Posmak i dubina moraju se zadati prema najnepovoljnijoj tački.

**Adaptivna gruba obrada (s konstantnim zahvatom)** oblikuje putanju tako da zahvat alata svuda ostaje blizu zadane granice, s lukovima umjesto oštrih skretanja. Budući da je opterećenje ravnomjerno, omogućava dublji aksijalni rez i veći posmak te raspoređuje habanje po cijeloj dužini reznog dijela.

**Istosmjerno naspram suprotnosmjernog glodanja.** Pri istosmjernom glodanju alat se u tački dodira okreće u smjeru posmaka: strugotina počinje debela, a završava tanka. Obično daje bolji kvalitet površine i manje trljanja te povlači alat u rez, pa zahtijeva mašinu bez zazora. Suprotnosmjerno glodanje počinje tanko, a završava debelo i odguruje alat. Gruba obrada tvrde površinske kore ponekad mu daje prednost. Istosmjerno glodanje je uobičajen zadani izbor.

**Izbor strategije završne obrade prema površini.** Za strme stijenke prikladni su prolazi koji prate konstantne Z nivoe (waterline). Za blago nagnuta i ravna područja prikladni su prolazi koji prate površinu rasterski, jer se kod waterline prolaza razmak povećava kako površina postaje ravnija. Za dna je prikladan jedan ravan prolaz. Većina 3D dijelova treba oboje: podjelu prema nagibu, tako da svaka strategija reže površine za koje je dobra.

**Obrada ostatka materijala.** Nakon velikog alata materijal ostaje u uglovima i uskim područjima. Kasnija operacija manjim alatom može se ograničiti samo na ta područja umjesto da ponovo reže sve.

## Šta radi CamCraft

- **Adaptive** je vrsta operacije (2D). Njena opcija **Method** bira **Spiral** ili **Trochoidal**, uz **Optimal load** i **Stock to leave** na kartici Passes. Trohoidna metoda nudi i **Max engagement**, **Loop width** i **Return** (**Auto**, **Microlift** ili **Retract**). **Forward step** pripada zasebnoj operaciji trohoidnog kanala. 3D džep također ima adaptivnu strategiju po nivou.
- **Climb milling** je potvrdni okvir na kartici Feeds kod vrsta glodanja.
- **3D Finish** nudi Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph i Flow. **Steep and shallow** dijeli površinu prema nagibu, s po jednom postavkom za svaku stranu.
- **Rest roughing** je potvrdni okvir na 3D džepu: završni niz rezova uklanja ono što nivoi ostave. Između stezanja pripremak se može prenijeti iz prethodnog stezanja, tako da kasnije provjere vide šta je ranije stezanje ostavilo.
- Pencil završna obrada prolazi duž konkavnih uglova koje veće referentno kuglasto glodalo ostavlja neobrađene.

Potpuna lista vrsta i njihovih postavki nalazi se na stranici [Operacije](@/guide/operations/_index.md); njihov redoslijed opisan je na stranici [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

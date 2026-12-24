+++
title = "Strategija putanje alata"
description = "Adaptivna i konvencionalna gruba obrada, istosmjerno i protusmjerno glodanje, strategije završne obrade i obrada ostataka materijala."
weight = 3
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

**Konvencionalna gruba obrada** prazni džep u odmaknutim prstenovima ili paralelnim prolazima naprijed-natrag (raster). U kutovima i pri zatvaranju prstena alat iznenada zahvaća više materijala, pa opterećenje naglo skoči. Posmak i dubina moraju se zadati prema najnepovoljnijoj točki.

**Adaptivna gruba obrada (sa stalnim zahvatom)** oblikuje putanju alata tako da zahvat alata posvuda ostaje blizu zadane granice, s lukovima umjesto oštrih zaokreta. Budući da je opterećenje ujednačeno, omogućuje veću aksijalnu dubinu reza i veći posmak te raspoređuje trošenje po cijeloj duljini rezne oštrice.

**Istosmjerno ili protusmjerno glodanje.** Pri istosmjernom glodanju alat se u točki dodira vrti u smjeru posmaka: strugotina počinje debela, a završava tanka. To obično daje bolju površinu i manje trljanja te uvlači alat u rez, pa je potreban stroj bez mrtvog hoda. Protusmjerno glodanje počinje tankom, a završava debelom strugotinom i odguruje alat. Gruba obrada tvrde površinske okujine ponekad mu daje prednost. Istosmjerno glodanje uobičajen je zadani izbor.

**Odabir strategije završne obrade prema površini.** Strmim stijenkama odgovaraju prolazi koji slijede konstantne razine Z (waterline). Blago nagnutim i ravnim područjima odgovaraju prolazi koji slijede površinu u paralelnim prolazima naprijed-natrag (raster), jer kod prolaza na konstantnoj visini Z razmak raste kako površina postaje položenija. Ravnim dnima odgovara jedan ravni prolaz. Većini 3D dijelova treba oboje: podijelite ih prema nagibu, tako da svaka strategija reže površine za koje je dobra.

**Obrada ostataka materijala.** Nakon velikog alata materijal ostaje u kutovima i uskim područjima. Kasnija operacija s manjim alatom može se ograničiti samo na ta područja umjesto da ponovno reže sve.

## Što CamCraft radi

- **Adaptive** je vrsta operacije (2D). Njezin **Method** bira **Spiral** ili **Trochoidal**, uz **Optimal load** i **Stock to leave** na kartici Passes. Metoda Trochoidal nudi i **Max engagement**, **Loop width** i **Return** (**Auto**, **Microlift** ili **Retract**). **Forward step** pripada zasebnoj operaciji Trochoidal Slot. 3D džep ima i adaptivnu strategiju po razini.
- **Climb milling** je potvrdni okvir na kartici Feeds kod vrsta glodanja.
- **3D Finish** nudi Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph i Flow. **Steep and shallow** dijeli površinu prema nagibu, s postavkom za svaku stranu.
- **Rest roughing** je potvrdni okvir na 3D džepu: završni niz stupnjevitih prolaza reže ono što razine ostave neobrađeno. Između stezanja pripremak se može prenijeti iz prethodnog stezanja, tako da kasnije provjere vide što je ranije ostavilo.
- Završna obrada Pencil prolazi konkavnim kutovima u kojima veća referentna kuglasta glava ostavlja materijal.

Potpuni popis vrsta i njihovih postavki nalazi se na stranici [Operacije](@/guide/operations/_index.md); njihov je redoslijed opisan na stranici [Redoslijed operacija](@/guide/check-and-post/order-of-operations.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

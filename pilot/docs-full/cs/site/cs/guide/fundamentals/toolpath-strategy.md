+++
title = "Strategie dráhy nástroje"
description = "Adaptivní a konvenční hrubování, sousledné a nesousledné frézování, strategie dokončování a obrábění zbytkového materiálu."
weight = 3
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

**Konvenční hrubování** vybírá kapsu v ofsetových prstencích nebo v rastru. V rozích a při uzavření prstence nástroj náhle zabírá více materiálu, takže zatížení skokově vzroste. Posuvovou rychlost a hloubku je nutné nastavit podle nejhoršího místa.

**Adaptivní hrubování (s konstantním záběrem)** tvaruje dráhu tak, aby záběr nástroje všude zůstával blízko nastavené meze, s oblouky místo ostrých zatáček. Protože je zatížení rovnoměrné, umožňuje hlubší osový řez a vyšší posuvovou rychlost a rozkládá opotřebení po celé délce ostří.

**Sousledné a nesousledné frézování.** Při sousledném frézování se nástroj v místě dotyku otáčí ve směru posuvové rychlosti: tříska začíná silná a končí tenká. Obvykle to dává lepší povrch a méně tření a nástroj je vtahován do řezu, proto je potřeba stroj bez vůle. Nesousledné frézování začíná tenkou třískou, končí silnou a nástroj odtlačuje. Při hrubování tvrdé okuje na povrchu je někdy výhodnější. Obvyklou výchozí volbou je sousledné frézování.

**Volba strategie dokončování podle povrchu.** Strmým stěnám vyhovují průchody, které sledují konstantní úrovně Z (waterline). Mírně skloněným a rovinným oblastem vyhovují průchody, které sledují povrch v rastru, protože u průchodů waterline rozestup roste s tím, jak se povrch zplošťuje. Dnům vyhovuje jeden rovinný průchod. Většina 3D součástí potřebuje obojí: rozdělte je podle sklonu, aby každá strategie řezala povrchy, na které se hodí.

**Obrábění zbytkového materiálu.** Po velkém nástroji zůstává materiál v rozích a úzkých místech. Pozdější operaci s menším nástrojem lze omezit jen na tato místa, místo aby se vše řezalo znovu.

## Co dělá CamCraft

- **Adaptive** je druh operace (2D). Volba **Method** vybírá **Spiral** nebo **Trochoidal**, s položkami **Optimal load** a **Stock to leave** na kartě Passes. Metoda Trochoidal nabízí také **Max engagement**, **Loop width** a **Return** (**Auto**, **Microlift** nebo **Retract**). **Forward step** patří k samostatné operaci Trochoidal Slot. 3D kapsa má také adaptivní strategii pro každou úroveň.
- **Climb milling** je zaškrtávací políčko na kartě Feeds u frézovacích druhů operací (frézování).
- **3D Finish** nabízí Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph a Flow. **Steep and shallow** rozděluje povrch podle sklonu, s nastavením pro každou stranu.
- **Rest roughing** je zaškrtávací políčko u 3D kapsy: závěrečná řada úrovní řeže to, co hlavní úrovně nechají stát. Mezi upnutími lze polotovar přenést z předchozího upnutí, takže pozdější kontroly vidí, co zanechalo dřívější.
- Dokončování Pencil projíždí vnitřní (konkávní) rohy, které větší referenční kulová fréza nechává neobrobené.

Úplný seznam druhů operací a jejich nastavení je na stránce [Operace](@/guide/operations/_index.md); jejich řazení popisuje [Pořadí operací](@/guide/check-and-post/order-of-operations.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

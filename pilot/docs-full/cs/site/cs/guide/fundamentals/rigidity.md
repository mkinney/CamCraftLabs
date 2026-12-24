+++
title = "Tuhost, chvění a průhyb"
description = "Proč dlouhé nástroje, tenké stěny a nedostatečně tuhá upnutí vedou ke špatnému řezu a co změnit."
weight = 4
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

**Poměr délky nástroje k průměru.** Nástroj se ohýbá jako vetknutý nosník: průhyb roste s třetí mocninou vyložení a klesá se čtvrtou mocninou průměru. Při vyložení větším než zhruba čtyřnásobek průměru potřebuje nástroj lehčí řezy a při vyložení větším než asi šestinásobek potřebuje řezy mnohem lehčí. Prohnutý nástroj obrobí kuželovitou stěnu, takže součást zůstane dole širší než nahoře.

**Tenké stěny a dna.** Tenká stěna se od nástroje odehne, odpruží zpět a pak je znovu zasažena řezem, což způsobuje chvění, nepřesný rozměr a hrubý povrch. Tenké dno se chová stejně při osovém zatížení.

**Ponechte polotovar kvůli tuhosti a tenké prvky dokončete až nakonec.** Hrubujte, dokud je součást ještě tlustý a tuhý blok. Ponechte přídavek na dokončování a tenké prvky obrobte na rozměr posledním lehkým řezem, ideálně několika mělkými průchody, aby stěnu podpíral neobrobený materiál pod nástrojem.

**Deformace součásti.** Řezání uvolňuje pnutí v materiálu a upnutí může tenkou součást zdeformovat. Běžné způsoby, jak ji nechat ustálit, jsou hrubování obou stran před dokončováním kterékoli z nich a povolení a lehké opětovné upnutí před dokončovacím průchodem.

**Když dochází ke chvění.** Chvění je samobuzené kmitání: pravidelný tón a zvlněný povrch. Měňte vždy jen jednu věc: snižte radiální záběr, zkraťte vyložení, zkontrolujte upínání obrobku a potom o něco zvyšte nebo snižte otáčky vřetena (otáčky, při kterých nedochází k rezonanci, se hledají zkoušením). Snížení posuvové rychlosti při stejných otáčkách obvykle situaci zhorší, protože tříska je pak příliš tenká.

## Co dělá CamCraft

- **Stock to leave** na kartě Passes je přídavek na dokončování: hrubování se zastaví o tuto hodnotu před modelem a pozdější operace ho dokončí. Dokončování zařaďte nakonec; viz [Pořadí operací](@/guide/check-and-post/order-of-operations.md).
- **Přídržné můstky obrysu** (počet, šířka a výška můstků) drží profilovanou součást spojenou s polotovarem, zatímco se provádí řez po jejím obrysu.
- **Boční krok, hloubka řezu a záběr nástroje** se nastavují pro každou operaci zvlášť, takže lehký dokončovací průchod na tenké stěně je samostatná operace s vlastním nastavením.
- **Držáky a vyložení** se ukládají u nástroje a kontrolují se kolize s nimi ([Výběr nástroje](@/guide/fundamentals/tool-selection.md)).
- **Workholding** a upínací přípravky patří k upnutí a kolize s přípravky se kontrolují; viz [Upínání obrobku](@/guide/set-up/workholding.md).

CamCraft nemodeluje průhyb nástroje, pružení součásti ani chvění. Nemůže vás varovat, že je pro daný řez stěna příliš tenká nebo nástroj příliš dlouhý. Toto posouzení i kontrola prvního řezu jsou na vás.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

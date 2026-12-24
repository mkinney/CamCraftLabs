> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour på en hel model

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

En **2D Contour** uden valgte flader eller kanter tager et snit hele vejen rundt om maskindelen. Når maskindelen vokser udad under Top Z (en skulder, et trin, en affasning), følger konturen hvert lavere og bredere omrids ned til Bottom Z.

## Et nyt omrids bearbejdes trinvist ned fra Top Z

Konturen kender ikke råemnets omrids. Den går ud fra, at materialet uden for maskindelen står op til Top Z, eller op til råemnets top, når råemnet rager op over Top Z. Et omrids, der når uden for alle gennemløb, der er skåret før det, tages i snit fra Top Z og nedad, én fremrykdybde ad gangen. Det første gennemløb af det nye omrids er aldrig begravet i materialet i den højde, hvor omridset opstår.

## Den tynde strimmel ved en næsten lodret affasning

Et omrids, der når mindre end 0.05 mm uden for de gennemløb, der er skåret før det, bearbejdes ikke trinvist ned fra Top Z. Det tages kun i snit i sin egen højde. Det gennemløb skærer også den tynde strimmel uden for de tidligere gennemløb, i hele højden fra Top Z ned til gennemløbet, i ét snit.

Dette sker ved en næsten lodret affasning eller en lille slipvinkel: hvert dybdebånd vokser da med mindre end 0.05 mm. Et målt tilfælde: en rund affasning, der vokser 0.02 mm for hver mm i dybden, med en fremrykdybde på 2 mm, efterlader strimler, der er 0.04 mm brede. Det sidste bånd skærer sin strimmel i ét snit med en højde på 20 mm, fra Top Z ned til Bottom Z.

Det radiale indgreb i et sådant snit er under 0.05 mm, som ved et let slettegennemløb, men over hele den del af sporlængden, der er i snit. Hvis Deres værktøj eller materiale ikke kan klare det, så brug en mindre fremrykdybde, eller skær affasningen med sin egen operation.

## Bemærkninger, som konturen giver

- "the outline changes between Z a and Z b but has no floor level there" (omridset ændrer sig mellem Z a og Z b, men har intet bundniveau dér): en væg mellem to dybdebånd har ikke noget niveau, hvor værktøjet kan stå fri af maskindelen. Den væg tages ikke i snit. Brug en mindre fremrykdybde.
- "the ring at (x, y) has no floor level between Z a and Z b" (ringen ved (x, y) har intet bundniveau mellem Z a og Z b): det samme for ét omrids i et bånd, hvor der tages snit langs andre omrids.
- "stock stays near (x, y) between the sweeps of two outlines" (der står materiale tilbage nær (x, y) mellem strøgene for to omrids): konturen fjerner ikke råemnematerialet mellem gennemløbene rundt om to omrids.
- "levels below skipped" (niveauerne nedenunder er sprunget over): et omrids ender på massivt materiale i maskindelen, og intet senere bånd tager snit i niveauerne under det. Hvor der ikke kan lægges et snit gennem maskindelen, stopper konturen i stedet dér med en meddelelse, der nævner det ved navn. En boring, der bliver smallere nedadtil, giver ingen sådan bemærkning: den smallere boring skæres i det næste bånd.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour på en hel modell

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

En **2D Contour** uten valgte flater eller kanter tar snitt rundt hele delen. Når delen blir bredere utover under Top Z (en skulder, et trinn, en fas), følger konturen hvert lavere og bredere omriss ned til Bottom Z.

## Et nytt omriss tas trinnvis nedover fra Top Z

Konturen kjenner ikke omrisset til emnet. Den går ut fra at materialet utenfor delen står helt opp til Top Z, eller opp til toppen av emnet når emnet står høyere enn Top Z. Et omriss som når utenfor alle passeringer som er tatt før det, bearbeides med snitt fra Top Z og nedover, én kuttdybde om gangen. Den første passeringen i det nye omrisset ligger aldri begravd i materialet på det nivået der omrisset dukker opp.

## Den tynne stripen ved en nesten loddrett fas

Et omriss som når mindre enn 0.05 mm utenfor passeringene som er tatt før det, tas ikke trinnvis nedover fra Top Z. Det tas snitt bare på omrissets eget nivå. Den passeringen fjerner også den tynne stripen utenfor de tidligere passeringene, i full høyde fra Top Z ned til passeringen, i ett snitt.

Dette skjer ved en nesten loddrett fas eller en liten slippvinkel: da vokser hvert dybdebånd med mindre enn 0.05 mm. Et målt tilfelle: en rund fas som vokser 0.02 mm for hver mm i dybden, med en kuttdybde på 2 mm, etterlater striper som er 0.04 mm brede. Det siste båndet tar stripen sin i et 20 mm høyt snitt, fra Top Z ned til Bottom Z.

Det radiale inngrepet i et slikt snitt er under 0.05 mm, som ved en lett finpassering, men over hele den skjærlengden som er i snittet. Hvis verktøyet eller materialet ditt ikke tåler det, bruker du en mindre kuttdybde, eller tar fasen med en egen operasjon.

## Merknader som konturen gir

- "the outline changes between Z a and Z b but has no floor level there" (omrisset endrer seg mellom Z a og Z b, men har ikke noe bunnivå der): en vegg mellom to dybdebånd har ikke noe nivå der verktøyet kan stå klar av delen. Det tas ikke snitt i den veggen. Bruk en mindre kuttdybde.
- "the ring at (x, y) has no floor level between Z a and Z b" (ringen ved (x, y) har ikke noe bunnivå mellom Z a og Z b): det samme for ett omriss i et bånd som tar snitt langs andre omriss.
- "stock stays near (x, y) between the sweeps of two outlines" (det står igjen emne nær (x, y) mellom sveipene til to omriss): konturen fjerner ikke emnet mellom passeringene rundt to omriss.
- "levels below skipped" (nivåene under er hoppet over): et omriss ender på massivt materiale i delen, og ingen senere bånd tar snitt på nivåene under. Der det ikke kan lages tverrsnitt av delen, stopper konturen i stedet der og oppgir det ved navn. En boring som blir smalere nedover, gir ingen slik merknad: den smalere boringen tas i neste bånd.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

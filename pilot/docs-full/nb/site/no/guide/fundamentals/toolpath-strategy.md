+++
title = "Verktøybanestrategi"
description = "Adaptiv og konvensjonell grovfresing, medfresing og motfresing, strategier for finbearbeiding og restbearbeiding."
weight = 3
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

**Konvensjonell grovfresing** tømmer en lomme i ringer med forskyvning eller i et raster. I hjørner og når en ring lukkes, går verktøyet plutselig i inngrep med mer materiale, slik at belastningen får en topp. Mating og dybde må stilles inn etter det verste punktet.

**Adaptiv grovfresing (konstant inngrep)** former banen slik at inngrepet til verktøyet holder seg nær en angitt grense overalt, med buer i stedet for skarpe svinger. Fordi belastningen er jevn, tillater den et dypere aksialt snitt og høyere mating, og den fordeler slitasjen over hele sporlengden.

**Medfresing kontra motfresing.** Ved medfresing roterer verktøyet i samme retning som matingen i kontaktpunktet: sponen starter tykk og slutter tynn. Det gir vanligvis en finere overflate og mindre gnissing, og det trekker verktøyet inn i snittet, så det krever en maskin uten dødgang. Motfresing starter tynt og slutter tykt, og skyver verktøyet bort. Ved grovfresing av en hard skorpe på overflaten er motfresing av og til å foretrekke. Medfresing er det vanlige standardvalget.

**Valg av strategi for finbearbeiding etter overflate.** Bratte vegger egner seg for passeringer som følger konstante Z-nivåer (waterline). Slake og flate områder egner seg for passeringer som følger overflaten i et raster, fordi avstanden på en waterline-passering øker når overflaten blir flatere. Bunner egner seg for én enkelt flat passering. De fleste 3D-deler trenger begge deler: del opp etter helning, slik at hver strategi tar snitt på de overflatene den er god på.

**Restbearbeiding.** Etter et stort verktøy står det igjen materiale i hjørner og smale områder. En senere operasjon med et mindre verktøy kan begrenses til bare disse områdene i stedet for å bearbeide alt på nytt.

## Hva CamCraft gjør

- **Adaptive** er en operasjonstype (2D). Under **Method** velger du **Spiral** eller **Trochoidal**, med **Optimal load** og **Stock to leave** i fanen Passes. Virvelfresingsmetoden Trochoidal har også **Max engagement**, **Loop width** og **Return** (**Auto**, **Microlift** eller **Retract**). **Forward step** hører til den separate operasjonen Trochoidal Slot. 3D-lommen har også en adaptiv strategi per nivå.
- **Climb milling** er en avmerkingsboks i fanen Feeds for operasjonstypene for fresing.
- **3D Finish** har Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph og Flow. **Steep and shallow** deler opp overflaten etter helning, med en innstilling for hver side.
- **Rest roughing** er en avmerkingsboks på 3D-lommen: en avsluttende nivåstige tar snitt i det nivåene lar stå igjen. Mellom oppspenninger kan emnet føres videre fra forrige oppspenning, slik at senere kontroller ser det den tidligere etterlot.
- Pencil-finbearbeiding følger de konkave hjørnene som en større referansekule lar stå igjen.

Den fullstendige listen over typene og innstillingene deres finnes på siden [Operasjoner](@/guide/operations/_index.md); rekkefølgen på dem er beskrevet i [Rekkefølgen på operasjonene](@/guide/check-and-post/order-of-operations.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

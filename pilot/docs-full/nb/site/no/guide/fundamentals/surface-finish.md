+++
title = "Overflatefinhet og toleranse"
description = "Sidesteg og kamhøyde, overmål for finbearbeiding, toleranseinnstillinger og å holde mål på tvers av oppspenninger."
weight = 6
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

**Kamhøyde.** Et kuleverktøy eller et verktøy med avrundet spiss som går med sidesteg over en krum overflate, etterlater en kam mellom passeringene. For en kule med radius `R` og et sidesteg `s` er kamhøyden `h = R - sqrt(R^2 - (s/2)^2)`, omtrent `s^2 / (8R)`. For å oppnå en ønsket høyde er sidesteget omtrent `sqrt(8 R h)`. Å halvere sidesteget reduserer kammen til en fjerdedel, med dobbelt så lang skjæretid. På en flat bunn med en flat endefres etterlater sidesteget ingen kam, men det må fortsatt være overlapp.

**Overmål for finbearbeiding.** La det stå igjen et lite, jevnt lag til finpasseringen, og ta det med et snitt med lett, konstant belastning. Er laget for lite, gnir finverktøyet mot ujevnheter etter grovbearbeidingen; er det for stort, bøyer verktøyet seg ut.

**Toleransen på modellen og toleransen på verktøybanen.** Modellen har måltoleranser (det tegningen tillater). Verktøybanen har en egen toleranse: den største feilen som oppstår når kurver tilnærmes med korte bevegelser. Hold verktøybanetoleransen godt innenfor deltoleransen, for eksempel en brøkdel av den. En strammere verdi gir større program og langsommere bevegelse på maskinen.

**Å holde toleransen på tvers av oppspenninger.** Hver ny oppspenning gir en ekstra posisjonsfeil. Detaljer som må ha et nøyaktig innbyrdes forhold, bør helst bearbeides i samme oppspenning, eller plasseres ut fra et felles nullpunkt, for eksempel et utboret hull eller en maskinert flate.

## Hva CamCraft gjør

- **Cusp height** (kamhøyde) er en innstilling i bearbeidingene for fresing. I typene av 3D-finbearbeiding er den rammen for finbearbeidingen: linjer og nivåer plasseres ut fra den, slik at kammen blir omtrent lik kamhøyden (litt mer ved en grov kamhøyde). Der sidesteget er **Auto**, beregner CamCraft det ut fra kamhøyden og verktøyet etter formelen for kamhøyde; et angitt sidesteg overstyrer dette.
- **Chord tolerance** (kordetoleranse) er tilgjengelig i de mønstrene for 3D-finbearbeiding som tilbyr tilpassede linjer og buer. Den begrenser kordefeilen når disse bevegelsene følger modellen. **Auto** bruker en fjerdedel av kamhøyden. Dette styrer tilnærmingen av kurver, uavhengig av kamhøyden mellom passeringene.
- **En kamkontroll** på 3D-finbearbeidingen melder fra om en kam som ligger utenfor toleransen. Den vises og navngis på operasjonen, men den er en kvalitetsmerknad og blokkerer aldri postingen (den er verken en innskjæring i delen eller en kollisjon).
- **Stock to leave** er bearbeidingsmonnet for finkuttet.
- **Setups** fører emnet og nullpunktsforflytningen videre mellom oppspenninger (**Carry stock and WCS over**), og en senere oppspenning kan se materialet som en tidligere har etterlatt. Se [Oppspenninger](@/guide/set-up/setups.md).

CamCraft leser ikke toleranser fra modellen, og det kontrollerer ikke et programmert mål mot en tegning. Programmet er en bane mot geometrien i modellen; om delen stemmer med tegningen, avgjøres ved å måle den. Nøyaktigheten til oppspenningen ved omspenninger avhenger av emneoppspenningen og antastingen din, og er ikke noe CamCraft kan verifisere.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

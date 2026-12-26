+++
title = "Stivhet, ratling og utbøyning"
description = "Hvorfor lange verktøy, tynne vegger og løse oppspenninger gir dårlige snitt, og hva du bør endre."
weight = 4
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

**Verktøylengde i forhold til diameter.** Et verktøy bøyer seg som en utkraget bjelke: utbøyningen øker med tredje potens av utstikket og avtar med fjerde potens av diameteren. Når utstikket er over omtrent fire ganger diameteren, trenger verktøyet lettere snitt, og over omtrent seks trenger det mye lettere snitt. Et utbøyd verktøy skjærer en konisk vegg, slik at delen blir bredere nederst enn øverst.

**Tynne vegger og bunner.** En tynn vegg gir etter bort fra verktøyet, fjærer tilbake og blir så skåret på nytt, noe som gir ratling, dårlig målnøyaktighet og en ru overflate. En tynn bunn gjør det samme under aksial belastning.

**La det stå igjen emne for stivhetens skyld, og finbearbeid til slutt.** Grovbearbeid mens delen fortsatt er en tykk, stiv blokk. La det stå igjen et overmål for finbearbeiding, og ta de tynne detaljene til mål med et siste lett snitt, helst i flere grunne passeringer, slik at veggen støttes av ubearbeidet materiale under verktøyet.

**Bevegelse i delen.** Skjæring frigjør spenninger i materialet, og oppspenningen kan deformere en tynn del. Vanlige måter å la delen sette seg på er å utføre grovbearbeiding på begge sider før finbearbeiding av noen av dem, og å løsne og spenne opp igjen med lett kraft før en finpassering.

**Når det ratler.** Ratling er en selvgenerert vibrasjon: en regelmessig deling og en bølget overflate. Endre én ting om gangen: reduser det radiale inngrepet, gjør utstikket kortere, kontroller emneoppspenningen, og juster deretter turtallet litt opp eller ned (turtallet som unngår en resonans, finner du ved å prøve deg fram). Lavere mating med samme turtall gjør det vanligvis verre fordi sponet blir for tynt.

## Hva CamCraft gjør

- **Stock to leave** i fanen Passes er overmålet for finbearbeiding: grovbearbeidingen stopper denne avstanden fra modellen, og en senere bearbeiding gjør den ferdig. Legg finbearbeidingen sist i rekkefølgen; se [Bearbeidingsrekkefølge](@/guide/check-and-post/order-of-operations.md).
- **Holdetapper på kontur** (antall tapper, bredde og høyde) holder en konturfrest del festet til emnet mens omrisset skjæres med snitt.
- **Sidesteg, kuttdybde og inngrep** angis per bearbeiding, så en lett finpassering på en tynn vegg er en egen bearbeiding med egne innstillinger.
- **Verktøyholdere og utstikk** lagres på verktøyet, og kollisjoner med dem kontrolleres ([Valg av verktøy](@/guide/fundamentals/tool-selection.md)).
- **Workholding** og fiksturer hører til oppspenningen, og kollisjoner med fiksturer kontrolleres; se [Emneoppspenning](@/guide/set-up/workholding.md).

CamCraft modellerer ikke utbøyning i verktøyet, fjæring i delen eller ratling. Programmet kan ikke advare deg om at en vegg er for tynn eller et verktøy for langt for et snitt. Den vurderingen, og kontrollen av det første snittet, er ditt ansvar.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

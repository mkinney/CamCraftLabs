+++
title = "5-akset simultan"
description = "Swarf, flow, kontur og skrubning med bevægelig værktøjsakse: fremadhældning, sidevipning og vipningsgrænsen."
weight = 4
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Ved simultan 5-akset bearbejdning **bevæger værktøjsaksen sig i forhold til maskindelen**, mens de lineære akser følger med. Maskinen kan dreje hovedet, emnet eller begge dele. CamCraft har otte operationer til det: 5-akset kontur, 5-akset parallel, 5-akset flow, Swarf, avanceret Swarf, skrubning med fleraksebearbejdning, kontur med fleraksebearbejdning og afgratning med fleraksebearbejdning, alle i gruppen **Multi-axis**. Hver operations indstillinger, standardværdier, fremadhældning, sidevipning, maksimale vipning, undgåelse med skaftet og afvisninger findes i referencen [Operationer til fleraksebearbejdning](@/guide/multi-axis/operations-multiaxis.md). Denne side dækker det, som referencen udelader: hvad maskinen og postprocessoren skal kunne, tjekkene og en opskrift.

## Hvad der kræves

- En maskine, der vipper i to retninger: `tilthead.mch` er den eneste medfølgende fil med to vippende drejeakser. Eksempelvuggen `ac-trunnion-mach4.mch` vipper med A og drejer maskindelen med C, men dens postprocessor `mach4.cps` afviser en simultan bevægelse. Filerne til Doosan og microARC 4 har et enkelt A-bord, som kun kan nå en orientering i planet på tværs af A; maskintjekket afviser en orientering, som maskinen ikke kan nå.
- En postprocessor, der skriver TCP: `fanuc.cps` eller `doosan-dnm.cps`. Alle andre medfølgende postprocessorer mangler denne simultane 5-aksede tilstand. Postprocessorerne til Tormach og Haas understøtter kontinuerlig bearbejdning med A om X, hvilket er en anden tilstand. Postprocessoren til Mach4 understøtter kun indekseret AC-bearbejdning. Haas-postprocessoren skriver også en simultan sektion på en A B-vugge uden TCP: den løser selv ledpositionerne og skriver dem i G93 invers tid (se [Postning](@/guide/check-and-post/posting.md)).

## Checks

Se [Tjek](@/guide/multi-axis/checks.md). Kort sagt: maskintjekket vurderer de positionerede bevægelser i forhold til drejeaksernes vandring, rækkeviddereglerne for hældende værktøj vurderer skaftet og værktøjsholderen mod maskindelen og emneholderne, og materialesimuleringen vurderer ikke programmer med positioneret værktøj.

## Opskrift: færdigbearbejdning af en retlinjet væg med Swarf

1. Montér `tilthead.mch` med `fanuc.cps` eller `doosan-dnm.cps`.
2. Importér en maskindel med en retlinjet væg (en sidevæg med skovle eller en konisk sidevæg).
3. Tilføj **Swarf** med et værktøj af typen kuglefræser. Lad fremadhældningen og sidevipningen stå på nul, sæt Max tilt til 90, og lad **Stepover** være tom, så Cusp height bestemmer den.
4. Kør den. Hvis modellen er dobbeltkrum, nævner afvisningen det; brug **5-Axis Parallel** i stedet.
5. Post, og læs derefter maskintjekket og eventuelle advarsler, før du skærer.

## Ikke implementeret

- Generel undgåelse af singulariteter for vilkårlige maskinkonfigurationer. Den understøttede A/B-ledløser bevarer sin forrige tilstand og afviser skift mellem løsningsgrene under skæring, men modellerer ikke drejeaksedynamikken for hver enkelt styring.
- En fuldstændig kollisionssimulering af maskinens legemer. Et angivet spindellegeme indgår i tjekkene mod emneholdere; det beviser ikke, at der er sikkerhedsafstand for alle maskinhoveder, borde, kabler eller andre komponenter.
- Vurdering af et program med positioneret værktøj i materialesimuleringen.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

+++
title = "Maskiner, kinematik og TCP"
description = "Bord-bord-, hoved-hoved- og vippehovedmaskiner, hvilke aksegrænser der gælder, og hvad hver postprocessor gør med vippede bevægelser."
weight = 1
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Hvad en maskinfil fortæller CamCraft

Maskinfilens `parts`-træ angiver hver akse i den rækkefølge, den bevæger sig. En maskindel, der er en drejeakse, har en `axis`-retning (linjen, den drejer om), en `travel` i grader og maskindelene under sig. Tre ting følger af det:

- **Vipper maskinen værktøjet?** CamCraft besvarer dette geometrisk. En maskine kan vippe, hvis en drejeakse angiver en retning, der ikke er Z-søjlen. Et C-bord (akse langs Z) vipper intet. En drejeakse uden en angivet retning regnes for ikke at vippe noget: en evne skal være angivet, den antages aldrig.
- **Drejer drejeaksen emnet eller værktøjet?** En drejeakse med hovedet under sig i træet drejer værktøjet; en uden drejer emnet. [Kontrollen af sving ved indeksering](@/guide/multi-axis/checks.md) gælder kun for drejeakser, der drejer emnet.
- **Hvilke grænser gælder?** Hver drejeakses vandring vurderes for hver bevægelse, og de lineære akser vurderes i forhold til deres egne slaglængder.

## Maskiner med bord, hoved og vippehoved

- **Bord-bord eller kun bord (en trunnion eller et 4.-aksebord).** Drejeaksen drejer emnet. De medfølgende `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` og `haas-vf2-hrt210.mch` har hver ét A-bord om X. Eksempel-trunnionen `ac-trunnion-mach4.mch` har A om X, som bærer en C-drejeskive; dens tal er opdigtede. Emnet sidder på drejeaksen, så nulpunktforskydningen skal ligge på drejeaksens centerlinje (se [Indekseret bearbejdning](@/guide/multi-axis/indexed.md)).
- **Hoved-hoved eller vippehoved.** Drejeakserne bærer spindlen, så emnet står stille. `tilthead.mch` er sådan en: A om X, derefter B om Y og derefter hovedet, hver begrænset til -120..120 grader.
- **Fræse-dreje (drevne værktøjer).** `millturn.mch` har en C-akse om Z. Den er en drejeakse på spindlen til arbejde med drevne værktøjer og rundbearbejdning, ikke en vipning.

Derfor har det betydning:

- **Rækkevidde.** Maskinkontrollen vurderer de beregnede vinkler for drejeakserne i forhold til deres vandringer og de lineære bevægelser i forhold til deres slaglængder.
- **Hvilke grænser gælder.** En maskine, hvis eneste drejeakse er om X, vurderes ud fra værktøjsaksen: en angivet stilling som A0 B180 læses som maskinens A180. For en understøttet kæde med A om X og B om Y beregner CamCraft ledvinklerne i den rækkefølge, maskinfilen angiver. Postprocessoren, vandringskontrollen og afspilningen bruger den samme løsning.
- **Singulariteter og skift af løsningsgren.** Den understøttede A/B-løser bevarer den forrige ledtilstand og afviser en skærende bevægelse, der kræver et spring til en anden løsningsgren. Dette er ikke en model af drejeaksernes dynamik i alle styringer. Afprøv programmet i styringens simulering, og kontrollér maskinens faktiske grænser.

## TCP, RTCP og uden TCP

TCP (også kaldet RTCP eller TCPM) er den tilstand i styringen, hvor det programmerede punkt er værktøjets spids, og styringen flytter de lineære akser for at holde spidsen på banen, mens drejeakserne drejer. Uden den skal programmet indeholde de udlignende lineære bevægelser. `tormach.cps` og `haas.cps` beregner dem for et A-bord om X. `mach4.cps` understøtter indekseret AC-bearbejdning med trunnion; den afviser samtidig bevægelse af drejeakserne.

Postprocessoren læser `machine.rtcp` fra maskinfilen (true, når en drejeakse angiver en retning, der ikke ligger langs Z) og gør følgende:

| Post | Vippede bevægelser |
|---|---|
| `fanuc.cps` | Når `machine.rtcp` er true, aktiverer den `G43.4 H<tool>` én gang pr. værktøj og skriver drejeaksernes ord modalt. Afviser (optalt advarsel, postprocessering blokeret) vipning på en maskine uden vippende drejeakse, et bogstav, som maskinen ikke angiver nogen drejeakse for, vipning inde i en canned cycle-gruppe og en enkelt drejeakse angivet langs -X. |
| `doosan-dnm.cps` | Samme `G43.4`-metode, når `machine.rtcp` er true. Når den er false, indekserer en metode uden TCP kun et A-bord: den kræver koder til låsning og frigørelse af drejeaksen, erklæret af maskinen eller i postprocessorens indstillinger, og afviser B- eller C-ord. |
| `tormach.cps` | Ingen TCP. Et A-bord omkring X indekseres mellem operationer; en A-akse, der drejer inde i en operation, skrives i `G93` med de X Y Z-bevægelser, som postprocessoren beregner. Se [Indekseret bearbejdning](@/guide/multi-axis/indexed.md) og [Kontinuerlig 4-akset bearbejdning](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Ingen TCP. Et A-bord omkring X indekseres mellem operationer; en A-akse, der drejer inde i en operation, skrives i `G93` med de X Y Z-bevægelser, som postprocessoren beregner; enhver anden vipning afvises. Se [Indekseret bearbejdning](@/guide/multi-axis/indexed.md) og [Kontinuerlig 4-akset bearbejdning](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Ingen TCP. Indekserer en AC-trunnion af bord-bord-typen med opmålte pivotdata. Afviser simultan bevægelse af drejeakserne. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Afviser alle vippede bevægelser: disse postprocessorer har intet RTCP-output. |
| `carvera.cps` | Afviser alle vippede bevægelser: postprocessoren er 3-akset. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocessorer til drejebænke; `fanuc-lathe.cps` håndterer C-aksesektioner med drevet værktøj og afviser A/B-ord. |

En afvist vipning er en optalt advarsel, der blokerer postprocesseringen, så den ikke ubemærket kan slippe med ind i en fil.

### Når din styring ikke har TCP

Brug en postprocessor, der understøtter maskinens faktiske konfiguration. Uden TCP understøtter `tormach.cps` og `haas.cps` kontinuerlig bearbejdning med A omkring X, mens `mach4.cps` kun understøtter indekseret AC-bearbejdning. Udvid ikke disse funktionsmåder til andre opbygninger af drejeakser.

I metoden uden TCP i `doosan-dnm.cps` skrives den første indeksering eksplicit, også når den er A0, herunder efter et værktøjsskift. Postprocessoren kræver erklærede koder til låsning og frigørelse af drejeaksen. Kontrollér kravene i den valgte postprocessor, før du bruger dens output.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

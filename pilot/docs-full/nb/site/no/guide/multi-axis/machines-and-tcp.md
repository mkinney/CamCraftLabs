+++
title = "Maskiner, kinematikk og TCP"
description = "Maskiner av typen bord-bord, hode-hode og tilthode, hvilke aksegrenser som gjelder, og hva hver postprosessor gjør med tiltede bevegelser."
weight = 1
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Hva en maskinfil forteller CamCraft

Treet `parts` i maskinfilen oppgir hver akse i den rekkefølgen den beveger seg. En del av typen roteringsakse har en `axis`-retning (linjen den dreier om), en `travel` i grader og delene under seg. Tre ting følger av dette:

- **Tilter maskinen verktøyet?** CamCraft svarer på dette geometrisk. En maskin kan tilte hvis en roteringsakse oppgir en retning som ikke er Z-kolonnen. Et C-bord (akse langs Z) tilter ingenting. En roteringsakse uten oppgitt retning regnes som at den ikke tilter noe: en egenskap må være oppgitt, den antas aldri.
- **Dreier roteringsaksen arbeidsstykket eller verktøyet?** En roteringsakse med hodet under seg i treet dreier verktøyet; en uten dreier arbeidsstykket. [Kontrollen av indekseringssvingen](@/guide/multi-axis/checks.md) gjelder bare roteringsakser som dreier arbeidsstykket.
- **Hvilke grenser gjelder?** Vandringen til hver roteringsakse vurderes for hver bevegelse, og de lineære aksene vurderes mot sine egne slaglengder.

## Maskiner med bord, hode og tilthode

- **Bord-bord eller bare bord (en trunnion eller et bord for 4. akse).** Roteringsaksen dreier arbeidsstykket. De medfølgende `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` og `haas-vf2-hrt210.mch` har hver ett A-bord om X. Eksempeltrunnionen `ac-trunnion-mach4.mch` har A om X som bærer en C-planskive; tallene er oppdiktet. Delen sitter på roteringsaksen, så nullpunktsforflytningen må ligge på senterlinjen til roteringsaksen (se [Indeksert arbeid](@/guide/multi-axis/indexed.md)).
- **Hode-hode eller tilthode.** Roteringsaksene bærer spindelen, så delen står stille. `tilthead.mch` er slik: A om X, deretter B om Y, deretter hodet, hver begrenset til -120..120 grader.
- **Fres-dreie (drevne verktøy).** `millturn.mch` har en C-akse om Z. Den er en roteringsakse på spindelen for arbeid med drevne verktøy og rotasjon, ikke en tilting.

Hvorfor det er viktig:

- **Rekkevidde.** Maskinkontrollen vurderer de beregnede vinklene til roteringsaksene mot vandringene deres og de lineære bevegelsene mot slaglengdene deres.
- **Hvilke grenser gjelder.** En maskin der den eneste roteringsaksen er om X, vurderes gjennom verktøyaksen: en oppgitt stilling som A0 B180 leses som dens A180. For en støttet kjede med A om X og B om Y løser CamCraft leddvinklene i den rekkefølgen maskinfilen oppgir. Postprosessoren, vandringskontrollen og avspillingen bruker den samme løsningen.
- **Singulariteter og grenskifter.** Den støttede A/B-løseren beholder den forrige leddtilstanden og avviser en skjærende bevegelse som krever et grenskifte. Dette er ikke en modell av rotasjonsdynamikken i roteringsaksene til enhver styring. Verifiser programmet i simuleringen til styringen, og kontroller de faktiske grensene til maskinen.

## TCP, RTCP og uten TCP

TCP (også kalt RTCP eller TCPM) er modusen i styringen der det programmerte punktet er verktøyspissen, og styringen beveger de lineære aksene for å holde spissen på banen mens roteringsaksene dreier. Uten den må programmet inneholde de kompenserende lineære bevegelsene. `tormach.cps` og `haas.cps` beregner disse for et A-bord om X. `mach4.cps` støtter indeksert AC-arbeid med trunnion; den avviser simultan bevegelse i roteringsaksene.

Postprosessoren leser `machine.rtcp` fra maskinfilen (true når en roteringsakse oppgir en retning bort fra Z) og gjør følgende:

| Post | Bevegelser med tilting |
|---|---|
| `fanuc.cps` | Når `machine.rtcp` er true, aktiverer den `G43.4 H<tool>` én gang per verktøy og skriver ordene for roteringsaksene, modalt. Avviser (advarsel som telles, postprosesseringen blokkeres) en tilting på en maskin uten tiltende roteringsakse, en bokstav som maskinen ikke oppgir noen roteringsakse for, en tilting inne i en gruppe med faste sykluser, og en enslig roteringsakse oppgitt langs -X. |
| `doosan-dnm.cps` | Den samme `G43.4`-banen når `machine.rtcp` er true. Når den er false, indekserer en bane uten TCP bare et A-bord: den trenger koder for klemming og frigjøring av roteringsaksen, deklarert av maskinen eller av alternativene i postprosessoren, og avviser B- eller C-ord. |
| `tormach.cps` | Ingen TCP. Et A-bord om X indekseres mellom operasjonene; en A som dreier inne i en operasjon, skrives i `G93` med X Y Z-bevegelsene som postprosessoren beregner. Se [Indeksert bearbeiding](@/guide/multi-axis/indexed.md) og [Kontinuerlig 4-akse](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Ingen TCP. Et A-bord om X indekseres mellom operasjonene; en A som dreier inne i en operasjon, skrives i `G93` med X Y Z-bevegelsene som postprosessoren beregner; all annen tilting avvises. Se [Indeksert bearbeiding](@/guide/multi-axis/indexed.md) og [Kontinuerlig 4-akse](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Ingen TCP. Indekserer en AC-trunnion (bord-bord) med oppmålte dreiepunktdata. Avviser samtidig bevegelse av roteringsaksene. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Avviser alle bevegelser med tilting: disse postprosessorene har ingen RTCP-utdata. |
| `carvera.cps` | Avviser alle bevegelser med tilting: postprosessoren er 3-akset. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprosessorer for dreiebenk; `fanuc-lathe.cps` håndterer seksjoner med drevne verktøy der C-aksen brukes, og avviser A/B-ord. |

En avvist tilting er en advarsel som telles og som blokkerer postprosesseringen, slik at den ikke kan snike seg inn i en fil uten at det merkes.

### Når styringen din ikke har TCP

Bruk en postprosessor som støtter den faktiske konfigurasjonen til maskinen. Uten TCP støtter `tormach.cps` og `haas.cps` kontinuerlig bearbeiding med A om X, mens `mach4.cps` bare støtter indeksert AC-bearbeiding. Ikke utvid disse modusene til et annet oppsett av roteringsakser.

På banen uten TCP i `doosan-dnm.cps` er den første indekseringen eksplisitt, selv når den er A0, også etter et verktøyskifte. Postprosessoren trenger deklarerte koder for klemming og frigjøring av roteringsaksen. Sjekk kravene til den valgte postprosessoren før du bruker utdataene fra den.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

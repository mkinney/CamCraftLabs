+++
title = "Særegenheter ved postprosessor og maskin"
description = "Startblokken, enheter, utdata for verktøysenterpunkt og kontroll av det første programmet på en ny maskin."
weight = 8
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

**En postprosessor er en dialekt.** Den samme verktøybanen skrives ulikt for forskjellige styringer: hvordan et verktøyskifte kalles opp, hvordan en fast syklus skrives, og hvilke ord en styring godtar på én linje.

**En sikker startblokk.** Et program bør ikke være avhengig av hva det forrige programmet etterlot seg. Den første blokken angir modusene uttrykkelig: absolutt posisjonering (G90), fresradiuskorrigering av (G40), verktøylengdekorrigering opphevet (G49), faste sykluser opphevet (G80), nullpunktsforflytningen (G54 og beslektede koder) og planet. Deretter kommer verktøyskiftet og lengdeforskyvningen.

**Tomme eller millimeter.** En styring som det forrige programmet etterlot i tommer, leser millimetertall som tommer, en feil på 25 ganger. Enheten angis med G20 (tomme) eller G21 (millimeter), i en egen blokk før all bevegelse, i henhold til RS-274.

**Verktøysenterpunkt (TCP) eller ikke.** På en maskin med tiltbare akser kan styringen enten holde verktøyspissen i det programmerte punktet mens aksene tiltes (TCP, også kalt RTCP eller TCPM, med et ord som G43.4), eller programmet kan skrives ut fra akseposisjonene. En treakset maskin har ingen av delene.

**Det første programmet på en ny maskin.** Prøvekjør først programmet i luft, uten å skjære i materiale. Kontroller enhetene, verdiene for nullpunktsforflytning og verktøylengde mot det maskinen har lagret, spindelretningen og hvordan maskinen håndterer et verktøyskifte. Gå deretter videre til [innkjøring av programmet](@/guide/fundamentals/proving-out.md).

## Hva CamCraft gjør

- **Innebygde postprosessorer** er skript. Eksempler er Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera og Fanuc Lathe. Du kan også laste inn dine egne. Oppspenningen velger postprosessor og maskin; se [Oppspenninger](@/guide/set-up/setups.md) og [Maskintyper](@/guide/check-and-post/machines.md).
- **Startblokker.** Ved hver operasjon skriver postprosessoren i Fanuc-familien absolutt modus, nullpunktsforflytningen, fresradiuskorrigering av, lengdeforskyvning opphevet og faste sykluser opphevet, deretter verktøyskiftet og lengdeforskyvningen. Både Fanuc- og Haas-postprosessoren angir XY-planet.
- **Enheter.** Dokumentets innstilling **Program units** velger millimeter eller tommer for visningen og det postprosesserte programmet. Maskinfilen velger det ikke. Fanuc- og Haas-postprosessoren skriver G21 (millimeter) eller G20 (tommer) i en egen blokk før all bevegelse. Carvera-postprosessoren avviser et tommedokument fordi fastvaren bare godtar millimeter. Kontroller den første blokken mot enhetene styringen din forventer.
- **Tiltet utdata.** Fanuc-postprosessoren aktiverer sin modus for verktøysenterpunkt (G43.4) når banen tilter verktøyet. Mellomstrømmen er spesifisert slik at en postprosessor som holder maskinen prismatisk, avviser en tiltet datapost i stedet for å omtolke den ([spesifikasjonen for strømmen](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Se [Maskintyper](@/guide/check-and-post/machines.md) og [Flerakseoperasjoner](@/guide/multi-axis/operations-multiaxis.md).
- **Maskinfiler** angir fakta (aksevandring, spindelområde, verktøyveksler, stiv gjenging, koder for kjølevæske), og programmet kontrolleres mot de angitte faktaene. En maskinfil er ingen garanti for at en virkelig maskin er sikker: kontroller tallene mot håndboken. Hvordan en ny maskin dokumenteres, er beskrevet i [veiledningen for å legge til maskiner](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Utdata fra postprosessoren er alltid et førsteutkast. Les det første programmet linje for linje mot håndboken for styringen før du kjører det. Se [Posting](@/guide/check-and-post/posting.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

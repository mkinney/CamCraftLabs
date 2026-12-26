+++
title = "Sponfjerning og kjølevæske"
description = "Å få spon ut av dype snitt, og innstillingene for kjølevæske som CamCraft skriver."
weight = 5
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

**Sponen må ut av snittet.** Spon som blir liggende i en dyp lomme eller not, blir skåret på nytt. Det varmer opp skjæreeggen, lager merker i overflaten og kan få verktøyet til å sette seg fast. Risikoen øker med dybden, med smale noter (der sponen ikke har noe sted å gjøre av seg) og med seige materialer som kleber.

**Dype lommer og noter.** Ta snittene i trinn med begrenset dybde i stedet for i hele skjærlengden. I en not kan sponen bare slippe ut gjennom sponsporet, så bruk et lettere snitt, en mindre kuttdybde eller et verktøy med færre skjær.

**Trinnvis boring.** I et dypt hull går boret i retur, delvis eller helt, mellom boretrinnene, slik at sponen fjernes og kjølevæsken kan nå spissen. Et hull som er dypere enn noen få diametre, trenger vanligvis dette.

**Luft, tåke eller flom.** Flomkjølevæske kjøler og skyller bort spon, og passer til stål og dype snitt. Tåke er en lettere form for kjøling. Et luftblås fjerner spon og unngår det termiske sjokket som periodisk kjølevæske gir på hardmetall, og er et vanlig valg for aluminium og plast. Kjølevæske gjennom verktøyet leverer væske ved spissen i et dypt hull.

## Hva CamCraft gjør

- **Trinnvis boring.** Under **Cycle** i boreoperasjonen finnes **Peck** for sponbryting og **Deep peck (full retract)** for full retur mellom boretrinnene, i tillegg til sykluser for boring, gjenging og utboring. **Peck depth** angir trinnstørrelsen. **Dwell at bottom** gjelder for sykluser som støtter det.
- **Stepdown** begrenser dybden per nivå i lommer og noter.
- **Coolant** velges for hver operasjon: **Off**, **Flood**, **Mist**, **Air** eller **Through tool**. Postprosessoren slår på maskinens egen kode for operasjonen. **Air** er et luftblås som fjerner spon uten væske. Et valg som maskinen ikke oppgir noen kode for, for eksempel luft på en maskin uten noen oppføring for luft, eller kjølevæske gjennom verktøyet på en maskin uten dette, blokkerer postingen med en melding som navngir valget, i stedet for at det skrives en gjettet kode. Kjølemodusene deklareres i maskinfilen; se [Maskintyper](@/guide/check-and-post/machines.md). En maskin der luft er den eneste kjølingen, starter nye operasjoner med **Air**.
- **Standardverdien kommer fra maskinen.** En ny operasjon starter med den kjølevæsken som maskinfilen oppgir som standard. Fresene Grbl, grblHAL, TinyG og Sienci AltMill starter nye operasjoner med **Off**: de fleste hobbyfreser har ikke flomkjøling, og M8-pinnen deres er ofte ikke tilkoblet eller styrer noe annet. Flood og Mist kan fortsatt velges for en fres som har dem. En maskinfil som ikke oppgir noen standard, starter nye operasjoner med **Flood**, eller med sin første kjølevæske når den ikke oppgir flom. En operasjon beholder kjølevæsken den har lagret, så et eksisterende dokument postes som før.
- **Et dokument har sin egen kopi av maskinen.** Et dokument som ble lagret før denne standardverdien fantes, starter fortsatt nye operasjoner med **Flood**. Velg maskinen på nytt i maskinvelgeren for å få standardverdien dens.

CamCraft modellerer ikke spon, så programmet kan ikke si deg at en not vil bli pakket full. Følg med på det første snittet.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

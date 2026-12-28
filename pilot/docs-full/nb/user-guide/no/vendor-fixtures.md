> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Bruke en STEP-fil av en fikstur eller skrustikke fra en leverandør

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Leverandører av oppspenningsplater, grunnplater og modulære skrustikker publiserer STEP-modeller av utstyret sitt. Denne siden viser hvordan du henter en slik modell inn i CamCraft som en fikstur, dreier den til riktig orientering, plasserer den på maskinen og lagrer den i fiksturbiblioteket. Etikettene nedenfor er de som appen viser.

## 1. Åpne modellen: enheter og skala

1. Velg **File > Model** (Ctrl+O) og velg `.step`-filen (eller `.stp`-filen).
2. En STEP-fil som oppgir tommer, leses i tommer og vises i millimeter. Kontroller en kjent dimensjon mot leverandørens tegning (for eksempel totallengden på en plate). Hvis den avviker med en faktor på 25.4, er enheten i filen ikke den tegningen oppgir; be leverandøren om en metrisk eller korrigert modell før du går videre.
3. Siden **Post** for oppspenningen har et **Program units**-valg, **Millimeters** eller **Inches**. Det endrer hvordan tall vises og skrives inn, og enheten i det postprosesserte programmet. Selve modellen lagres alltid i millimeter.
4. En STEP-sammenstilling som flytter, dreier eller gjentar en del gjennom forekomstene sine, blir avvist, og meldingen oppgir navnet på kroppen. CamCraft bruker ikke plasseringer fra sammenstillinger ennå (#6707). Før #6707 kom en slik del inn på feil sted, eller bare som ett eksemplar. Be leverandøren om modellen som én del, eller eksporter den fra et CAD-program som én del uten sammenstillingsstrukturen.

## 2. Orienter den slik at den står på bordet

Modellen må stå med monteringsflaten ned, på maskinbordet.

1. Velg den importerte modellen i utforskertreet for å åpne **Model**-siden for den. Knappene **Turn X+ / X- / Y+ / Y- / Z+ / Z-** roterer modellen en kvart omdreining om verdensaksene og virker umiddelbart.
2. For alle andre vinkler skriver du inn **Tilt about X (roll)**, **Tilt about Y (pitch)** og **Turn about Z (yaw)** i grader (og **X**, **Y**, **Z** for å flytte den), og trykker deretter på **Apply**. Hver endring er ett angretrinn. (Dreieknappene og **Align WCS (3-2-1)**-kontrollene på **Setup > Origin** flytter arbeidskoordinatsystemet til oppspenningen, ikke modellen. Ikke bruk dem til å reise opp en fikstur.)
3. Se på modellen ovenfra før du går videre: delen skal stå slik den kommer til å stå på maskinen.

## 3. Merk den som fikstur

1. Åpne menyen til modellen i utforskertreet og velg **Use as fixture** (eller **Stop using as fixture** for å angre det).
2. En fikstur kontrolleres for kollisjoner med verktøybanene. Den blir ikke maskinert: CamCraft avviser en operasjon som har en fikstur som kilde.
3. For å legge til en fikstur direkte fra en fil åpner du **Fixtures**-noden i oppspenningen og velger **Import fixture…**.

## 4. Plasser den på maskinen

1. Åpne **Setup > Setups**, finn fiksturen i **Fixtures**-delen og velg **Locate part…** på raden for den.
2. Velg ett til tre koblingspar: en flate eller et hjørnepunkt på delen, og deretter flaten eller hjørnepunktet på fiksturen som det ligger an mot. Typiske koblinger er en bunn, en fast bakke og et anslag (tre punkter, 3-2-1).
3. Angi om nødvendig en forskyvning i millimeter eller en dreining i grader, og velg deretter **Apply locate**. CamCraft avviser en plassering som setter delen inne i fiksturen, og sier hvorfor.
4. Den samme plasseringen kan startes fra raden **Locate in fixture** for delen på modellsiden.

## 5. Lagre den i biblioteket og bruk den på nytt

1. Velg **Save fixture to library…** på **Fixtures**-noden i oppspenningen. CamCraft spør før en oppføring med samme navn erstattes.
2. Åpne **Fixtures**-noden i en annen oppspenning eller et annet dokument, velg **Insert from library…**, og velg deretter oppføringen.

## 6. Begrensninger du bør kjenne til

- **Fast åpning mellom bakkene.** En skrustikkemodell fra en leverandør har én bakkeåpning. Modeller den med den åpningen du skal bruke, eller bruk de innebygde parametriske skrustikkene (levert i PR #802, #788).
- **Hullrutenett på oppspenningsplater.** Innebygde oppspenningsplater plasserer fiksturer på et rutenett av hull i ett trinn (levert i PR #823, #819). Bruk **Locate part…** til å plassere en fikstur som ikke står på rutenettet til en plate.
- **Kontroller sikkerhetsavstandene.** Modellen er bare så nøyaktig som filen fra leverandøren. Kontroller sikkerhetsavstanden mot det virkelige utstyret før et første snitt.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

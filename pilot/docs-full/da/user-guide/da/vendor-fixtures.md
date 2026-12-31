> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Brug af en STEP-model af en emneholder eller maskinskruestik fra en leverandør

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Leverandører af opspændingsplader, grundplader og modulære maskinskruestikker udgiver STEP-modeller af deres udstyr. Denne side viser, hvordan du henter en sådan model ind i CamCraft som emneholder, drejer den til den rigtige orientering, placerer den på maskinen og gemmer den i biblioteket for emneholdere. Etiketterne nedenfor er dem, appen viser.

## 1. Åbn modellen: enheder og skala

1. Vælg **File > Model** (Ctrl+O), og vælg `.step`-filen (eller `.stp`-filen).
2. En STEP-fil, der angiver tommer som enhed, læses i tommer og vises i millimeter. Kontrollér ét kendt mål mod leverandørens tegning (for eksempel den samlede længde af en plade). Hvis det afviger med en faktor 25.4, er filens enhed ikke den, tegningen angiver; bed leverandøren om en metrisk eller rettet model, før du går videre.
3. Opspændingens side **Post** har et valg **Program units** med **Millimeters** eller **Inches**. Det ændrer, hvordan tal vises og indtastes, og enheden i det postprocesserede program. Selve modellen gemmes altid i millimeter.
4. En sammensat enhed i STEP-format, der flytter, drejer eller gentager en maskindel via sine forekomster, afvises, og meddelelsen nævner det pågældende legeme ved navn. CamCraft anvender endnu ikke placeringer i en sammensat enhed (#6707). Før #6707 blev en sådan maskindel indlæst på det forkerte sted eller kun i ét eksemplar. Bed leverandøren om modellen som én maskindel, eller eksportér den fra et CAD-program som én maskindel uden strukturen for den sammensatte enhed.

## 2. Orientér den, så den står på bordet

Modellen skal stå med monteringsfladen nedad på maskinbordet.

1. Vælg den importerede model i browsertræet for at åbne dens side **Model**. Knapperne **Turn X+ / X- / Y+ / Y- / Z+ / Z-** drejer modellen en kvart omgang om verdensakserne og virker med det samme.
2. For enhver anden vinkel skal du indtaste **Tilt about X (roll)**, **Tilt about Y (pitch)** og **Turn about Z (yaw)** i grader (og **X**, **Y**, **Z** for at flytte den) og derefter trykke på **Apply**. Hver ændring er ét fortryd-trin. (Drejefunktionen og betjeningselementerne **Align WCS (3-2-1)** på **Setup > Origin** flytter opspændingens arbejdskoordinatsystem, ikke modellen. Brug dem ikke til at rejse en emneholder op.)
3. Se på modellen ovenfra, før du går videre: maskindelen skal stå på den måde, den kommer til at stå på maskinen.

## 3. Markér den som emneholder

1. Åbn modellens menu i browsertræet, og vælg **Use as fixture** (eller **Stop using as fixture** for at fortryde det), så den bruges som emneholder.
2. En emneholder kontrolleres for kollisioner med værktøjsbanerne. Den bearbejdes ikke: CamCraft afviser en operation, hvis kilde er en emneholder.
3. Hvis du vil tilføje en emneholder direkte fra en fil, skal du åbne opspændingens node **Fixtures** og vælge **Import fixture…**.

## 4. Placér den på maskinen

1. Åbn **Setup > Setups**, find emneholderen i sektionen **Fixtures**, og vælg **Locate part…** i dens række for at placere maskindelen.
2. Vælg et til tre par af kontaktelementer: en flade eller et hjørnepunkt på maskindelen og derefter den flade eller det hjørnepunkt på emneholderen, som det hviler mod. Typiske kontaktpar er en bund, en fast indspændingsbakke og et anslag (tre punkter, 3-2-1).
3. Angiv om nødvendigt en forskydning i millimeter eller en drejning i grader, og vælg derefter **Apply locate**. CamCraft afviser en placering, der anbringer maskindelen inde i emneholderen, og forklarer hvorfor.
4. Den samme placering kan startes fra maskindelens række **Locate in fixture** (placér i emneholder) på modelsiden.

## 5. Gem den i biblioteket, og genbrug den

1. Vælg **Save fixture to library…** på opspændingens node **Fixtures** for at gemme emneholderen. CamCraft spørger, før en post med samme navn erstattes.
2. Åbn noden **Fixtures** i en anden opspænding eller et andet dokument, vælg **Insert from library…**, og vælg derefter posten.

## 6. Begrænsninger, du skal kende

- **Låst åbning mellem indspændingsbakkerne.** En model af en maskinskruestik fra en leverandør har kun én åbning mellem indspændingsbakkerne. Modellér den med den åbning, du vil bruge, eller brug de indbyggede parametriske maskinskruestikker (leveret i PR #802, #788).
- **Hulmønster i opspændingsplader.** De indbyggede opspændingsplader placerer emneholdere på et mønster af huller i ét trin (leveret i PR #823, #819). Brug **Locate part…** (placér maskindel) til at placere en emneholder, der ikke sidder på hulmønsteret i en plade.
- **Kontrollér sikkerhedsafstandene.** Modellen er kun så nøjagtig som leverandørens fil. Kontrollér sikkerhedsafstanden mod det virkelige udstyr før det første snit.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=da&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=da&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2).

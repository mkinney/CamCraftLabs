+++
title = "Tilspænding og omdrejningstal"
description = "Skærehastighed, spånbelastning, indgreb og spånudtynding, og hvor CamCraft gemmer og begrænser dem."
weight = 1
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Tilspænding og omdrejningstal er de to tal, der afgør, om et snit er hurtigt, rent og til at overleve: hvor hurtigt værktøjet roterer, og hvor hurtigt det bevæger sig.

## Principperne

**Surface speed** er, hvor hurtigt skærkanten bevæger sig gennem materialet ved værktøjets yderdiameter. Den afhænger af emnets materiale og værktøjets materiale, ikke af værktøjets størrelse. **Spånbelastning** (tilspænding pr. tand, `fz`) er, hvor meget materiale hvert spor tager pr. omdrejning. For lidt får skærkanten til at gnide i stedet for at skære og giver slid på den; for meget overbelaster den.

De to formler, der omsætter dem til maskinindstillinger:

- spindelomdrejningstal: `n = Vc x 1000 / (pi x D)` med `Vc` i m/min, `D` i mm og `n` i rpm (i tommeenheder `n = Vc x 12 / (pi x D)` med `Vc` i fod pr. minut og `D` i tommer);
- fremføringshastighed: `vf = fz x z x n`, hvor `z` er antallet af spor.

**Indgreb.** Radialt indgreb (`ae`, den sideværts fremrykning) er, hvor stor en del af diameteren der er i snittet sideværts; aksialt indgreb (`ap`, skæredybden) er, hvor dybt det går. Stor aksial dybde med lille radialt indgreb er den sædvanlige måde at udnytte hele sporlængden på.

**Spånudtynding.** Når det radiale indgreb er mindre end den halve diameter, forlader hvert spor snittet, før det har taget en spån i fuld tykkelse. Den faktiske spån er tyndere end `fz`. For et snit med retvinklet skulder er forholdet `2 x sqrt(r - r^2)` med `r = ae / D`. For at bevare den tilsigtede spåntykkelse ved lille sideværts fremrykning skal du øge den programmerede tilspænding med den reciprokke værdi af dette forhold. Korrekturen har en grænse: ved meget lille sideværts fremrykning løber faktoren løbsk, så den holdes fast.

**Tilspænding ved indstikning og rampe.** Indstikning belaster værktøjet aksialt, hvor en skaftfræser er svagest, og spånerne ikke kan slippe væk, så tilspændingen ved indstikning er meget lavere end tilspændingen under fræsning. En indkørsel ad en rampe eller en skruelinje fordeler nedføringen over en længere bane.

**Aflæsning af snittet.** En jævn, ensartet lyd er rigtig. Et hvin eller rystelser betyder, at hastigheden eller indgrebet er forkert. Spånerne skal komme af som rene, ensartet farvede krøller. Blå eller mørke spåner i stål eller smeltede, sammensvejsede spåner i aluminium betyder for meget varme i forhold til tilspændingen. Det er holdepunkter for de første snit, ikke tal.

**En mindre stiv maskine** har brug for mindre indgreb og lavere tilspænding, før den har brug for en lavere hastighed. Et mindre radialt indgreb er som regel den første ændring.

## Hvad CamCraft gør

På fanen **Feeds** for en operation:

- **Spindle speed** vises og kan redigeres som rpm eller som overfladehastighed ud fra værktøjets diameter: m/min i et millimeterdokument, overfladefod pr. minut (SFM) i et tommedokument. Hastigheden gemmes på værktøjet.
- **Feed** og **Plunge feed** er separate tal på operationen.
- **Climb milling** er et afkrydsningsfelt (se [Værktøjsbanestrategi](@/guide/fundamentals/toolpath-strategy.md)).
- Gruppen **Cutting data** indeholder dokumentets emnemateriale, værktøjets skærmateriale (HSS eller hårdmetal) og antallet af spor. Når alle tre er angivet, viser **Suggested** et startomdrejningstal og en starttilspænding ud fra formlerne ovenfor. Intet ændres, før du klikker på **Apply suggestion**, og anvendelsen er ét trin, der kan fortrydes.
- `camcraft-tools speeds` afviser en værktøjsdiameter, der er nul, negativ, ikke endelig eller over 1000 mm, og en diameter, der er så lille, at spindelomdrejningstallet eller tilspændingen giver overløb. Den udskriver da ingen tal. Afvisningen nævner værktøjsmaterialet og diameteren. Kommandoen accepterer en diameter over 0 og op til 1000 mm. **Suggest feeds and speeds** i værktøjsbiblioteket afviser også en diameter, der ikke er over nul.
- Forslagets tal kommer fra en lille indbygget tabel over grupper af emnematerialer, herunder metaller, plast og træbaserede materialer til overfræsere, med forsigtige startværdier. De er et udgangspunkt, ikke en grænse. Forslaget holder sig inden for spindelgrænsen for opspændingens maskine. Hvis der ikke er monteret en maskine, holder det sig inden for grænsen i standardmaskinfilen, som er den, postprocessoren kontrollerer opspændingen imod, så det foreslåede omdrejningstal kan postprocesseres. Noterne siger det så ("no machine is mounted on this setup: the post checks it against the default machine file" (der er ikke monteret en maskine på denne opspænding: postprocessoren kontrollerer den mod standardmaskinfilen)). Tabellen dækker ikke alle værktøjstyper: Når den ikke kan give et forslag, siger den det og nævner værktøjstypen ved navn.
- Korrektur for spånudtynding anvendes kun, hvor operationen angiver en optimal indgrebsbelastning. Det gør adaptiv rydning.
- Drejeværktøjer kan angive en konstant overfladehastighed og en tilspænding pr. omdrejning; postprocessoren skriver så konstant overfladehastighed med en begrænsning af det maksimale omdrejningstal.

**Grænser, som CamCraft håndhæver.** Forslaget begrænses til det angivne spindelomdrejningsområde og tilspændingsloftet for den monterede maskine, og hver begrænsning nævnes i forslaget. Uafhængigt heraf nægter programkontrollen at postprocessere en operation, hvis værktøj kører over eller under maskinens angivne omdrejningstal, og en operation, hvis anslåede spindeleffekt overstiger maskinens angivne effekt (kun når maskine, materiale, spor og indgreb alle er angivet; CamCraft påstår intet ud fra et tal, der ikke er angivet).

En opspænding, der drejer emnet, kan også angive en **omdrejningsgrænse for emneopspændingen** (det tilladte omdrejningstal for centrerpatronen eller spændetangen). Ved konstant overfladehastighed bliver loftet for omdrejningstallet det laveste af maskinens, værktøjets og emneopspændingens. Ved konstant omdrejningstal afvises en operation over den grænse, og operationen nævnes ved navn; omdrejningstallet bliver ikke skåret ned til grænsen, fordi snittet er planlagt ved den hastighed. Det omfatter drejning på en fræsemaskine med maskindelen i spindlen, hvilket kræver, at spændetangens tilladte omdrejningstal er angivet. Almindelig fræsning drejer ikke emnet. Se [Opspændinger](@/guide/set-up/setups.md) og [Emneopspænding](@/guide/set-up/workholding.md).

CamCraft måler ikke lyd eller spånfarve og modellerer ikke maskinens stivhed. Det er ved det første snit, du finder ud af, om tallene passer.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

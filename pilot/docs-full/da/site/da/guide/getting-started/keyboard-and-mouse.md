+++
title = "Tastatur og mus"
description = "Alle tastaturgenveje og markørbevægelser til Windows, Linux og macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side viser de taster og markørbevægelser, som CamCraft har bundet i dag. Hver række er kontrolleret mod koden. Tasterne bruger platformens kommandotast: Ctrl på Windows og Linux, Cmd på macOS. Hvor der i en række står **Control**, er tasten den fysiske Control-tast på alle platforme, ikke Cmd. Alt, der ikke står i en tabel, findes under [Endnu ikke bundet](#not-bound-yet).

## Filer og redigering

| Handling | Windows/Linux | macOS |
|---|---|---|
| Nyt dokument | Ctrl+N | Cmd+N |
| Åbn en model | Ctrl+I | Cmd+I |
| Åbn et projekt | Ctrl+O | Cmd+O |
| Gem | Ctrl+S | Cmd+S |
| Gem som | Ctrl+Shift+S | Cmd+Shift+S |
| Postprocessér programmet | Ctrl+P | Cmd+P |
| Afslut | Ctrl+Q | Cmd+Q (Quit i appmenuen gør det samme) |
| Fortryd | Ctrl+Z | Cmd+Z |
| Annuller Fortryd | Ctrl+Y eller Ctrl+Shift+Y | Cmd+Y eller Cmd+Shift+Y |
| Kopiér den valgte operation | Ctrl+C | Cmd+C |
| Indsæt den kopierede operation | Ctrl+V | Cmd+V |
| Slet det valgte element | Delete | Fn+Delete (tasten til at slette fremad; ikke kontrolleret på hardware) |
| Bekræft en indtastet værdi (parameterfelter og felter til trinbudget) | Enter | Enter (Return) |

Nyt dokument, åbn, gem, postprocessering, afslut, kopiér, indsæt og slet gør intet, mens et tekstfelt har tastaturet, så et indtastet bogstav åbner aldrig en dialogboks. Fortryd og Annuller Fortryd virker overalt.

Tasterne, der ændrer dokumentet bag et vindue (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P og I), gør heller intet, mens et biblioteks-, editor-, indstillings- eller promptvindue er åbent, som f.eks. værktøjsbiblioteket, og statuslinjen siger, hvilket vindue der holder tasten; File-tasterne (New, Open, Save, Post, Quit) virker stadig.

## Vinduer og forespørgsler

Escape lukker det øverste vindue i en stak: **Tips**, **Keyboard shortcuts**, **Panel setups**, indtastningsvinduet **Set API key** og lignende vinduer. Ét tryk lukker ét vindue, aldrig det nedenunder, og Escape venter, mens en forespørgsel er åben. Når indtastningsvinduet **Set API key** lukkes, gemmes der intet.

Enter besvarer aldrig en forespørgsel, der kræver en beslutning. I **Unsaved changes** skal du klikke på **Save**, **Don't Save** eller **Cancel**; i forespørgslen om overskrivning skal du klikke på **Save As**, **Overwrite** eller **Cancel**. Escape og lukkeknappen svarer til **Cancel**.

## Operationer

| Handling | Windows/Linux | macOS |
|---|---|---|
| Generér den valgte operation | Ctrl+G | Cmd+G |
| Simulér | Ctrl+M | Cmd+M |
| Søg efter kommandoer (uden for et tekstfelt) | S | S |

## Visning

| Handling | Windows/Linux | macOS |
|---|---|---|
| Tilpas visningen til hele scenen | F | F |
| Skift mellem perspektivisk og ortografisk visning | P | P |
| Drej visningen 15 grader | Piletaster: venstre, højre, op eller ned | Samme |
| Drej visningen 90 grader | Shift sammen med en piletast | Samme |
| Zoom ind eller ud med en faktor 1.25 omkring visningens centrum | PageUp eller PageDown | Samme |
| Mål features: aktivér eller luk (uden for et tekstfelt) | I | I |
| Forstør brugerfladen | Ctrl+Plus eller Ctrl+Equals | Cmd+Plus eller Cmd+Equals |
| Formindsk brugerfladen | Ctrl+Minus | Cmd+Minus |
| Nulstil brugerfladens skalering | Ctrl+0 | Cmd+0 |

## Mus i visningsområdet

| Handling | Windows/Linux | macOS |
|---|---|---|
| Rotér visning | Træk med venstre knap (efter en bevægelse på mere end 4 px), eller træk med den midterste knap | Samme. Træk med midterknappen kræver en midterste knap |
| Panorér | Træk med højre knap | Samme |
| Zoom | Musehjul med linje- eller siderulning, mod markøren (se hjulindstillingerne nedenfor) | Samme |
| Vælg (vælg en model, eller en flade, kant eller et hjørnepunkt i de pågældende tilstande) | Venstreklik uden at trække | Venstreklik uden at trække |
| Spring til en standardvisning fra visningskompasset | Venstreklik på en aksespids (klik på den igen for den modsatte side) | Samme |
| Tilpas visningen til alt fra visningskompasset | Venstreklik på **Home** | Samme |
| Rotér visningen fra visningskompasset | Træk på kompasset | Samme |

Hjulindstillingerne findes i **Settings > Navigation**, under musetildelingen:

- **Reverse zoom direction**: slået fra som standard. Den vender retningen for zoom med hjul, knibebevægelse og træk. **SolidWorks** slår den til, når du vælger den tildeling.
- **Zoom to the cursor**: slået til som standard. Når den er slået fra, zoomes der omkring visningens centrum.
- **Mouse wheel zoom speed**: 1.00x som standard, fra 0.25x til 4.00x. Den skalerer hvert hak på hjulet.
- **Smooth wheel zoom**: slået til som standard. Når den er slået fra, udføres hvert hak i ét billede.

Piletasterne og tasterne PageUp og PageDown virker kun, når markøren er over visningen, intet felt eller kontrolelement har tastaturfokus, og ingen menu eller popup er åben. En simulering under afspilning beholder piletasterne. En åben simulering beholder PageUp og PageDown.

Rækkerne Rotér visning og Panorér er CamCrafts egen musetildeling, som er standard. Hvis du vil ændre, hvad midterste og højre knap gør, skal du åbne **Settings > Navigation** og vælge en **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD eller HFSS. Listen er den samme som SolidCrafts, så begge programmer kan bruge samme tildeling. Linjen under listen fortæller, hvad musen gør, og hjælpelinjen i visningen følger tildelingen. Et venstretræk roterer visningen i hver tildeling, medmindre tildelingen giver det træk en anden handling, når Shift eller Alt holdes nede. Valget gemmes for dig, ikke i projektet.

Knapperne Orbit, Pan og Zoom holder et værktøj aktivt ved brug af en **fysisk mus**. Værktøjet overtager træk med musen med enhver museknap. Direkte berøring og bevægelser på en præcisionspegeplade bruger ikke dette fastholdte museværktøj.

Et almindeligt klik på et tomt område i modeltilstand rydder markeringen. Et højreklik i visningsområdet åbner ikke en menu; det starter musetildelingens højretræk (som standard panorering), så et højreklik uden bevægelse gør intet.

## Berøringsskærm og pegeplade

På en berøringsskærm vælger et tryk, og et træk med en finger roterer visningen, ligesom venstre knap gør. To fingre panorerer visningen, og en knibebevægelse zoomer omkring bevægelsens centrum. En berøringsbevægelse beholder visningen, indtil den sidste finger løftes, så det at løfte en finger starter aldrig en rotation eller et valg ved en fejl.

På en Windows-præcisionspegeplade panorerer en bevægelse med to fingre visningen, og en knibebevægelse zoomer mod markøren. Et musehjul zoomer stadig som før.

Mens en bevægelse er i gang, viser hjælpelinjen i visningen betjeningen for berøring eller pegeplade i stedet for musens ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Disse bevægelser ændrer kun visningen: de er ikke trin, der kan fortrydes.

Et fastlåst museværktøj ændrer ikke disse handlinger med berøring og touchpad. Et musehjul, der registreres som linje- eller siderulning, beholder musens Zoom-handling. Direkte berøring styrer inputtet, mens fingrene er på skærmen, så en syntetiseret rulning kan ikke tilføje endnu en panorering eller zoom.

## Flyt og rotér i viewportens værktøjslinje

Når Move- eller Rotate-håndtagene er aktive, kan du holde **Shift** nede, mens du trækker i et håndtag, for at snappe til værktøjslinjens **Snap**-trin. Det indledende flyttetrin er 1 mm; det indledende rotationstrin er 90 grader. Ret Snap, så det passer til opgaven. Flytteafstande følger dokumentets viste enheder; vinkler angives i grader.

Vil du indtaste en værdi, skal du vælge X, Y eller Z i viewportens værktøjslinje, indtaste en afstand eller vinkel med fortegn og derefter trykke på **Enter** eller vælge **Set**. Når begge sæt håndtag er synlige, skal du først vælge **Move value** eller **Rotate value**. Værdien er en relativ flytning eller drejning, ikke en absolut koordinat. En gyldig indtastning bruger den samme kommando, der kan fortrydes, som et træk i et håndtag. Ugyldigt eller ikke-endeligt input afvises, uden at maskindelen flyttes.

## Modifikatortaster ved valg

Valg i viewporten føjes til den åbne operations geometri i tilstandene Face, Edge og Vertex. Et almindeligt klik erstatter valgene.

| Handling | Windows/Linux | macOS |
|---|---|---|
| Erstat valgene med dette | Klik | Klik |
| Føj en flade, et hjørnepunkt eller en kant til valgene | Ctrl+klik eller Shift+klik | Cmd+klik eller Shift+klik |
| Tilføj én kant, eller fjern den, hvis den allerede er valgt (tilstanden Edge) | Ctrl+klik eller Shift+klik | Cmd+klik eller Shift+klik |
| Vælg hele den fladesløjfe, kanten ligger på (tilstanden Edge) | Dobbeltklik på kanten | Dobbeltklik på kanten |
| Vælg ét gittersegment i stedet for hele kæden (tilstanden Edge, begrænsninger) | Alt+klik | Option+klik |
| Fjern en kant fra valgene | Ctrl+klik eller Shift+klik på den valgte kant | Cmd+klik eller Shift+klik på den valgte kant |

Det er de samme valgbevægelser som i SolidCraft.

I en begrænsning slår Ctrl eller Shift (Cmd eller Shift på macOS) et valg til eller fra, et dobbeltklik på en kant lukker valgene rundt om deres fladesløjfe, og Alt tager ét segment, med de samme taster som ovenfor. Et dobbeltklik på en flade tager de tangerende flader. Ctrl-, Cmd- eller Shift-klik på en flade eller et hjørnepunkt, der allerede er valgt, fjerner det fra valget igen, ligesom for en kant.

På macOS er modifikatortasten ved valg Cmd (platformens kommandotast), så Control forbliver fri til sin betydning som sekundært klik.

## Vælg flader eller kanter med en boks

Åbn en operation, og vælg valgtilstanden Face eller Edge. Hold Ctrl eller Shift (Cmd eller Shift på macOS) nede, og træk med venstre knap for at føje features til dens geometri. I en musetildeling, der er fælles med SolidCraft (alle undtagen CamCrafts egen og OpenSCAD), tegner et almindeligt venstretræk på et tomt område også boksen, og venstre knap flytter ikke kameraet, ligesom i SolidCraft. I CamCrafts egen tildeling roterer et almindeligt venstretræk visningen. Denne bevægelse er ikke tilgængelig, mens en anden geometrivælger er aktiv: mens et punktvalg for Start/Exit eller en anden vælger indsamler valg, tegner et træk ikke en boks og erstatter aldrig operationens bearbejdningsgeometri.

Træk til højre for at vælge features, der ligger helt inden for boksen. Træk til venstre for at vælge features, der ligger inden for eller berører den. Skjulte features udelades, medmindre **Pick through** er slået til. Valget tilføjer ét fortryd-trin.

## Højrekliksmenuer

| Handling | Windows/Linux | macOS |
|---|---|---|
| Operation i browseren: dens menu (kommandoer og listen til typeskift) | Højreklik på rækken | Control-klik eller klik med to fingre |
| Model i browseren: brug den som emneholder, eller hold op med at bruge den som emneholder | Højreklik på rækken | Samme |
| Rækken Operations i en opspænding: Paste | Højreklik på rækken | Samme |
| En operationsknap på båndet: fastgør eller frigør den | Højreklik på knappen | Samme |
| En linje med en fejlmeddelelse på en side eller i en dialogboks: Copy message | Højreklik på linjen | Samme |

## Skærmlæsere og feltrækkefølge

Hvert inputfelt på operationssiderne har et tilgængeligt navn til skærmlæsere: etiketten på dets række. Felterne på en operationsside følger feltrækkefølgen for Tab og Enter. Det omfatter antallet af holdetapper og konusvinklen for tråd, orbitvektorer og omgange for sænkgnist, EDM-betingelsen, antallet af gennemløb ved afgratning og den optimale belastning.

I en smal Properties-rude, for eksempel ved 1280 x 720, kan man stadig nå knappen **Set** for STEP-facetbudgettet og knappen **Edit** for opspændingens værktøjsliste.

<a id="not-bound-yet"></a>

## Endnu ikke tildelt

Disse har i dag ingen tildeling til tastatur eller mus i appen:

- Ctrl med piletasterne til at panorere.
- En genvej til Paths og Deviate eller til kommandoerne i gruppen Setup (Setup, Stock, Origin, Tools).
- Markér alt (Cmd+A eller Ctrl+A) uden for et tekstfelt.
- I standardtildelingen for musen: panorering ved træk med Ctrl, Shift eller Alt, eller med midterknappen alene. Andre tildelinger har disse.
- Escape eller Enter i maskineditoren og editoren til værktøjsform. Begge indeholder en kladde, som du skriver, så ingen tast anvender eller kasserer den: brug **Apply**, **Revert to mounted** eller lukkeknappen.
- Et midterklik uden træk (det gør ingenting).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

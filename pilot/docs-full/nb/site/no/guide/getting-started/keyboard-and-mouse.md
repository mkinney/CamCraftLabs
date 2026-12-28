+++
title = "Tastatur og mus"
description = "Alle hurtigtaster og pekerbevegelser for Windows, Linux og macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden viser tastene og pekerbevegelsene som CamCraft bruker i dag. Hver rad er kontrollert mot koden. Tastene bruker plattformens kommandotast: Ctrl i Windows og Linux, Cmd i macOS. Der en rad sier **Control**, menes den fysiske Control-tasten på alle plattformer, ikke Cmd. Alt som ikke står i en tabell, finnes under [Ikke tilordnet ennå](#not-bound-yet).

## Fil og redigering

| Handling | Windows/Linux | macOS |
|---|---|---|
| Nytt dokument | Ctrl+N | Cmd+N |
| Åpne en modell | Ctrl+I | Cmd+I |
| Åpne et prosjekt | Ctrl+O | Cmd+O |
| Lagre | Ctrl+S | Cmd+S |
| Lagre som | Ctrl+Shift+S | Cmd+Shift+S |
| Postprosesser programmet | Ctrl+P | Cmd+P |
| Avslutt | Ctrl+Q | Cmd+Q (Quit i appmenyen gjør det samme) |
| Angre | Ctrl+Z | Cmd+Z |
| Gjør om | Ctrl+Y eller Ctrl+Shift+Y | Cmd+Y eller Cmd+Shift+Y |
| Kopier den valgte bearbeidingen | Ctrl+C | Cmd+C |
| Lim inn den kopierte bearbeidingen | Ctrl+V | Cmd+V |
| Slett det valgte elementet | Delete | Fn+Delete (tasten for sletting forover; ikke kontrollert på maskinvare) |
| Bekreft en inntastet verdi (parameterfelt og felt for trinnbudsjett) | Enter | Enter (Return) |

Ny, åpne, lagre, postprosesser, avslutt, kopier, lim inn og slett gjør ingenting mens et tekstfelt har tastaturfokus, så en inntastet bokstav åpner aldri en dialogboks. Angre og gjør om virker overalt.

Tastene som endrer dokumentet bak et vindu (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P og I), gjør heller ingenting mens et vindu for bibliotek, redigering, innstillinger eller spørsmål er åpent, for eksempel verktøybiblioteket, og statuslinjen sier hvilket vindu som har tasten; File-tastene (New, Open, Save, Post, Quit) virker fortsatt.

## Vinduer og spørsmålsdialoger

Escape lukker det øverste vinduet i en stabel: **Tips**, **Keyboard shortcuts**, **Panel setups**, inntastingsvinduet **Set API key** og lignende vinduer. Ett trykk lukker ett vindu, aldri det som ligger under, og Escape venter mens en spørsmålsdialog er åpen. Hvis du lukker inntastingsvinduet **Set API key**, lagres ingenting.

Enter svarer aldri på en spørsmålsdialog som krever en beslutning. I **Unsaved changes** klikker du på **Save**, **Don't Save** eller **Cancel**; i dialogen om overskriving klikker du på **Save As**, **Overwrite** eller **Cancel**. Escape og lukkeknappen er **Cancel**.

## Operasjoner

| Handling | Windows/Linux | macOS |
|---|---|---|
| Generer den valgte bearbeidingen | Ctrl+G | Cmd+G |
| Simuler | Ctrl+M | Cmd+M |
| Søk i kommandoer (utenfor et tekstfelt) | S | S |

## Visning

| Handling | Windows/Linux | macOS |
|---|---|---|
| Tilpass visningen til hele scenen | F | F |
| Veksle mellom perspektivisk og ortografisk visning | P | P |
| Drei visningen 15 grader | Piltastene: venstre, høyre, opp eller ned | Samme |
| Drei visningen 90 grader | Shift sammen med en piltast | Samme |
| Zoom inn eller ut med en faktor på 1.25, om midten av visningen | PageUp eller PageDown | Samme |
| Mål elementer: aktiver eller lukk (utenfor et tekstfelt) | I | I |
| Øk skaleringen av grensesnittet | Ctrl+Plus eller Ctrl+Equals | Cmd+Plus eller Cmd+Equals |
| Reduser skaleringen av grensesnittet | Ctrl+Minus | Cmd+Minus |
| Tilbakestill skaleringen av grensesnittet | Ctrl+0 | Cmd+0 |

## Mus i visningsvinduet

| Handling | Windows/Linux | macOS |
|---|---|---|
| Roter visningen | Dra med venstre knapp (etter en bevegelse på mer enn 4 px), eller dra med midtknappen | Samme. Dra med midtknappen krever en midtknapp |
| Panorer | Dra med høyre knapp | Samme |
| Zoom | Musehjul med linje- eller siderulling, mot markøren (se hjulinnstillingene nedenfor) | Samme |
| Velg (marker en modell, eller en flate, kant eller et hjørnepunkt i de modusene) | Venstreklikk uten å dra | Venstreklikk uten å dra |
| Hopp til en standardvisning fra visningskompasset | Venstreklikk på en aksespiss (klikk på den igjen for motsatt side) | Samme |
| Tilpass visningen til alt fra visningskompasset | Venstreklikk på **Home** | Samme |
| Roter visningen fra visningskompasset | Dra på kompasset | Samme |

Hjulinnstillingene finnes i **Settings > Navigation**, under musetilordningen:

- **Reverse zoom direction**: av som standard. Den snur zoomretningen for hjul, klypebevegelse og draing. **SolidWorks** slår den på når du velger den tilordningen.
- **Zoom to the cursor**: på som standard. Når den er av, zoomes det om midten av visningen.
- **Mouse wheel zoom speed**: 1.00x som standard, fra 0.25x til 4.00x. Den skalerer hvert hakk på hjulet.
- **Smooth wheel zoom**: på som standard. Når den er av, utføres hvert hakk i ett bilde.

Piltastene og tastene PageUp og PageDown virker bare når pekeren er over visningen, ingen felt eller kontrollelementer har tastaturfokus, og ingen meny eller sprettoppvindu er åpent. En simulering som spilles av, beholder piltastene. En åpen simulering beholder PageUp og PageDown.

Radene for rotering og panorering er CamCrafts egen musetilordning, som er standard. Hvis du vil endre hva midtknappen og høyre knapp gjør, åpner du **Settings > Navigation** og velger en **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD eller HFSS. Listen er den samme som i SolidCraft, så begge programmene kan bruke samme tilordning. Linjen under listen forteller hva musen gjør, og hjelpelinjen i visningen følger tilordningen. Draing med venstre knapp roterer visningen i alle tilordninger, med mindre tilordningen gir denne drabevegelsen en annen handling når Shift eller Alt holdes inne. Valget lagres for deg, ikke i prosjektet.

Knappene Orbit, Pan og Zoom låser et verktøy for en **fysisk mus**. Verktøyet overtar draing med musen, uansett hvilken museknapp som brukes. Bevegelser direkte på berøringsskjerm og på presisjonsstyreflate bruker ikke dette låste museverktøyet.

Et vanlig klikk på et tomt område i modellmodus opphever markeringen. Et høyreklikk i visningsvinduet åpner ikke en meny; det starter musetilordningens draing med høyre knapp (panorering som standard), så et høyreklikk uten bevegelse gjør ingenting.

## Berøringsskjerm og styreflate

På en berøringsskjerm velger et trykk, og draing med én finger roterer visningen, slik venstre knapp gjør. To fingre panorerer visningen, og en klypebevegelse zoomer om midten av bevegelsen. En berøringsbevegelse beholder visningen til den siste fingeren løftes, så når du løfter én finger, starter det aldri en rotering eller et valg ved en feil.

På en presisjonsstyreflate i Windows panorerer en bevegelse med to fingre visningen, og en klypebevegelse zoomer mot pekeren. Et musehjul zoomer fortsatt, som før.

Mens en bevegelse pågår, viser hjelpelinjen i visningen betjeningen for berøring eller styreflate i stedet for musebetjeningen ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Disse bevegelsene endrer bare visningen: de er ikke angretrinn.

Et låst museverktøy endrer ikke disse handlingene for berøring og styreflate. Et musehjul som kommer inn som linje- eller siderulling, beholder musens zoomhandling. Direkte berøring eier inndataene mens fingrene er på skjermen, så en syntetisert rulling kan ikke legge til en ekstra panorering eller zoom.

## Flytte og rotere i verktøylinjen for visningsområdet

Når håndtakene for Move eller Rotate er aktive, kan du holde **Shift** mens du drar et håndtak for å feste til **Snap**-trinnet i linjen. Startverdien for flyttetrinnet er 1 mm; startverdien for rotasjonstrinnet er 90 grader. Endre Snap så det passer til jobben. Flytteavstander følger enhetene dokumentet vises i; vinkler bruker grader.

Vil du skrive inn en verdi, velger du X, Y eller Z i linjen for visningsområdet, skriver inn en avstand eller vinkel med fortegn og trykker deretter **Enter** eller velger **Set**. Når begge håndtaksettene er synlige, velger du **Move value** eller **Rotate value** først. Verdien er en relativ flytting eller dreining, ikke en absolutt koordinat. En gyldig inntasting bruker den samme angrebare kommandoen som når du drar et håndtak. Ugyldige eller ikke-endelige inndata avvises uten at delen flyttes.

## Modifikatortaster ved valg

Valg i visningsområdet legges til geometrien til den åpne operasjonen i modusene Face, Edge og Vertex. Et vanlig klikk erstatter valgene.

| Handling | Windows/Linux | macOS |
|---|---|---|
| Erstatte valgene med dette | Klikk | Klikk |
| Legge til en flate, et hjørnepunkt eller en kant i valgene | Ctrl+klikk eller Shift+klikk | Cmd+klikk eller Shift+klikk |
| Legge til én kant, eller fjerne den hvis den allerede er valgt (Edge-modus) | Ctrl+klikk eller Shift+klikk | Cmd+klikk eller Shift+klikk |
| Velge hele flatesløyfen som kanten ligger på (Edge-modus) | Dobbeltklikk på kanten | Dobbeltklikk på kanten |
| Velge ett segment i gitternettet i stedet for hele kjeden (Edge-modus, begrensninger) | Alt+klikk | Option+klikk |
| Fjerne en kant fra valgene | Ctrl+klikk eller Shift+klikk på den valgte kanten | Cmd+klikk eller Shift+klikk på den valgte kanten |

Dette er de samme valgbevegelsene som i SolidCraft.

I en begrensning slår Ctrl eller Shift (Cmd eller Shift på macOS) et valg av eller på, et dobbeltklikk på en kant lukker valgene rundt flatesløyfen til kanten, og Alt tar ett segment, med de samme tastene som ovenfor. Et dobbeltklikk på en flate velger de tangerende flatene. Ctrl-, Cmd- eller Shift-klikk på en flate eller et hjørnepunkt som allerede er valgt, fjerner det fra valget igjen, på samme måte som for en kant.

På macOS er modifikatortasten for valg Cmd (plattformens kommandotast), så Control forblir ledig til sin betydning som sekundærklikk.

## Velge flater eller kanter med en boks

Åpne en operasjon og velg valgmodusen Face eller Edge. Hold Ctrl eller Shift (Cmd eller Shift på macOS) og dra med venstre knapp for å legge til elementer i geometrien til operasjonen. I et museoppsett som deles med SolidCraft (alle unntatt CamCrafts eget og OpenSCAD) tegner også en vanlig venstredraing på et tomt område boksen, og venstre knapp flytter ikke noe kamera, slik som i SolidCraft. I CamCrafts eget oppsett roterer en vanlig venstredraing visningen. Denne bevegelsen er ikke tilgjengelig mens en annen geometrivelger er aktiv: mens et valg av Start/Exit-punkt eller en annen velger samler inn, tegner ikke en draing noen boks og erstatter aldri bearbeidingsgeometrien til operasjonen.

Dra mot høyre for å velge elementer som ligger helt inne i boksen. Dra mot venstre for å velge elementer som ligger inne i den eller berører den. Skjulte elementer utelates med mindre **Pick through** er på. Valget legger til ett angretrinn.

## Høyreklikkmenyer

| Handling | Windows/Linux | macOS |
|---|---|---|
| Operasjon i trepanelet: menyen til operasjonen (handlinger og listen for å endre type) | Høyreklikk på raden | Control-klikk eller klikk med to fingre |
| Modell i trepanelet: bruke den som fikstur eller slutte å bruke den som fikstur | Høyreklikk på raden | Samme |
| Operations-raden til en oppspenning: Paste | Høyreklikk på raden | Samme |
| En operasjonsknapp på båndet: feste eller løsne den | Høyreklikk på knappen | Samme |
| En linje med en feilmelding på en side eller i en dialogboks: Copy message | Høyreklikk på linjen | Samme |

## Skjermlesere og feltrekkefølge

Hvert inndatafelt på operasjonssidene har et tilgjengelig navn for skjermlesere: etiketten på raden. Feltene på en operasjonsside følger feltrekkefølgen for Tab og Enter. Dette omfatter antall holdetapper og konisk vinkel for trådgnisting, orbitvektorene og omdreiningene for senkgnisting, EDM-betingelsen, antall passeringer for avgrading og den optimale belastningen.

I en smal Properties-rute, for eksempel ved 1280 x 720, er **Set**-knappen for fasettbudsjettet for STEP og **Edit**-knappen for verktøylisten til oppspenningen fortsatt innen rekkevidde.

<a id="not-bound-yet"></a>

## Ikke tilordnet ennå

Disse har ingen tilordning til tastatur eller mus i appen i dag:

- Ctrl sammen med piltastene for å panorere.
- En snarvei til Paths og Deviate, eller til kommandoene i Setup-gruppen (Setup, Stock, Origin, Tools).
- Merke alt (Cmd+A eller Ctrl+A) utenfor et tekstfelt.
- I standard museoppsett: panorere med Ctrl-, Shift- eller Alt-draing, eller med midtknappen alene. Andre oppsett har disse.
- Escape eller Enter i maskinredigeringen og i redigeringen av verktøyform. Begge holder på et utkast som du skriver inn, så ingen tast tar det i bruk eller forkaster det: bruk **Apply**, **Revert to mounted** eller lukkeknappen.
- Et midtklikk uten draing (det gjør ingenting).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

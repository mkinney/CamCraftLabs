+++
title = "Fra modell til maskin"
description = "Hvordan en del går fra en 3D-modell til en maskin i bevegelse: CAD, CAM, postprosessor, styring og maskin, og hvor maskinfilen (.mch) og postprosessoren (.cps) hører hjemme."
weight = 0
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden svarer på spørsmålene som nye brukere stiller først. Hva er en postprosessor? Hvordan skiller den seg fra maskinfilen? Hvilken postprosessor passer til styringen min? Hvilken fil tar jeg med meg fra CAD-programmet mitt? Hvor kommer 3D-printing inn? Hvert avsnitt lenker til siden med detaljene.

<a id="the-five-steps"></a>

## De fem trinnene

En del går gjennom fem trinn. Hvert trinn gir én ting videre til det neste.

| Trinn | Hva det gjør | Eksempler | Gir videre |
|---|---|---|---|
| 1. **CAD** | Tegner formen. Det vet ingenting om verktøy eller maskiner. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Angir emne, emneoppspenning, verktøy og operasjoner. Genererer verktøybanen og kontrollerer den deretter for overskjæring og kollisjoner. | CamCraft | CL-data (inne i prosjektet), lagret som `.cc` |
| 3. **Post** | Gjør den nøytrale verktøybanen om til G-kodedialekten for én bestemt styring: ord, tallformat, programhode, verktøyskift, kjølevæske. | `.cps`-postprosessorene som følger med CamCraft | G-kode (`.nc` og andre filendelser) |
| 4. **Styring** | Leser G-koden linje for linje og driver motorene. Hvert merke har sin egen dialekt og avviser det det ikke kjenner. | PathPilot, Mach3 og Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Programmet som kjører, med operatørens forskyvninger |
| 5. **Machine** | Akser, spindel eller tråd, verktøyveksler, roteringsaksebord. Størrelsen og grensene avgjør hva som er mulig. | Tormach, Sienci AltMill, Haas | Spon (eller gnister) |

CamCraft dekker trinn 2 og 3. Et CAD-program dekker trinn 1. Trinn 4 og 5 hører til verkstedet: styringen følger med maskinen.

Postprosessoren er en oversetter og ikke noe mer. Hvis verktøybanen er feil, skriver postprosessoren trofast feil kode. Derfor kontrollerer CamCraft programmet før det postprosesseres. Se [Postprosessering](@/guide/check-and-post/posting.md) og [Særegenheter ved postprosessorer og maskiner](@/guide/fundamentals/post-and-machine.md).

## Dialogprogrammering: snarveien ved maskinen

**Dialogprogrammering** hopper over trinn 1 til 3. På styringen fyller operatøren ut et skjema for en enkel jobb (planfresing av en blokk, fresing av en rektangulær lomme, boring av en boltsirkel, skjæring av en gjenge), og styringen skriver G-koden selv. Det finnes ingen CAD-modell, ingen CAM og ingen postprosessor.

- **Egnet til:** raske enkeltjobber og enkle former. Det går raskt ved maskinen, og det trengs ingen datamaskin.
- **Bruk heller CAD og CAM til:** ekte 3D-former, mange operasjoner, deler som skal lages flere ganger, og alt du vil simulere og kontrollere for overskjæring før du tar det første snittet.

Eksempler på styringer med dialogprogrammering er PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS og dialogdelen av en Sodick-trådstyring. Mange verksteder bruker begge deler: dialogprogrammering til raske jobber og CAM til resten. CamCraft erstatter ikke en styring med dialogprogrammering.

## Typer CNC-maskiner

De fem trinnene er de samme for alle typer maskiner. Det som varierer, er hvordan maskinen fjerner materiale, og dermed hvilke operasjoner, hvilken maskinfil og hvilken postprosessor du trenger. [Maskintyper](@/guide/check-and-post/machines.md) viser hva hver type tillater.

| Type | Fjerner materiale med | Eksempler på maskiner | I CamCraft |
|---|---|---|---|
| Fresemaskin (3 akser) | en roterende fres, delen står fast | Tormach 770MX og 1100MX, Haas VF-2, Makera Carvera, LinuxCNC-fresemaskiner | Ja |
| Fresemaskin med 4. eller 5. akse | en fres pluss et roteringsaksebord eller et vippbart hode | Tormach med en microARC 4 | Ja: 3+1, 4 akser og 5 akser (se [Flerakse](@/guide/multi-axis/_index.md)) |
| Router | en hurtiggående spindel over et stort, flatt bord | Sienci AltMill, Tormach 24R | Ja |
| Dreiebenk | et fast verktøy, delen roterer | Tormach 8L, 15L, 15LX | Ja: dreiing (se [Dreiing](@/guide/operations/operations-turning.md)) |
| Plasma | en elektrisk lysbue gjennom metallplate | Tormach 1300PL | Ja (se [Plasma](@/guide/operations/operations-plasma.md)) |
| Vannjet | en høytrykksstråle med vann og slipemiddel | Maskinfiler for vannjet som du skriver selv | Operasjonen Waterjet Profile (vannjetprofil) og postprosessoren `waterjet-iso.cps`. Ingen maskinfil for vannjet følger med. Se [Vannjet](@/guide/operations/operations-waterjet.md). |
| Trådgnisting (EDM) | gnister fra en tynn tråd, delen i vann | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ja: Wire Contour (trådkontur). Trådpostprosessorene er oppført under [Postprosessering](@/guide/check-and-post/posting.md#post-processors). Se [EDM](@/guide/operations/operations-edm.md). |
| Senkgnisting (EDM) | gnister fra en formet elektrode | Enhver senkgnistmaskin med ord i ISO-stil | En generisk mal, `sinker-edm.mch`, og postprosessoren `sinker-iso.cps`. Du fyller selv inn EDM-kodene for maskinen. |

## 3D-printing går en annen vei

For å **printe** en del i stedet for å skjære den ut er kjeden **CAD, deretter STL (eller 3MF), deretter en slicer, og så printeren**. Sliceren deler modellen opp i lag og skriver G-koden for printeren. Dette er **utenfor CamCrafts virkeområde**. CamCraft lager verktøybaner for skjærende bearbeiding, ikke lag for printing.

- **Slicere med åpen kildekode:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Kommersielle slicere:** Simplify3D. For resinprintere: Lychee Slicer og Chitubox.

De fleste printerprodusenter henviser til en av disse. Bruk den som har en profil for printeren din.

<a id="design-files-native-and-neutral"></a>

## Konstruksjonsfiler: native og nøytrale

Hvert CAD-program lagrer sin egen **native** fil. Den inneholder hele funksjonshistorikken (skisser, ekstruderinger og avrundinger som du fortsatt kan redigere). En **nøytral** fil, for eksempel STEP, inneholder bare den endelige formen, slik at alle programmer kan lese den.

| Fil | Fra | Type | Kan åpnes i CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativ | Ja, direkte |
| `.step`, `.stp` | Et hvilket som helst CAD-program (eksport) | Nøytral, bare form | Ja, direkte |
| `.f3d` | Fusion | Nativ | Nei. CamCraft avviser den og nevner filen ved navn. Eksporter STEP, eller konverter den med Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativ | Nei. Eksporter STEP, eller konverter den med Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativ | Nei. Eksporter STEP, eller konverter den med Dutchman. |
| `.stl`, `.obj` | 3D-printing, skanninger | Bare trekanter | Ja, men det finnes ingen ekte kurver eller flater. Se [Første kjøring](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D-tegninger | 2D-profiler | Ja, som en profil på emnet. Se [Plasser en DXF-profil](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logoer, skilt | 2D-vektorgrafikk | Ja, som en profil på emnet, via `import_svg`-kommandoene i MCP og skript. Skrivebordsvinduet har ennå ikke noe SVG-menyvalg. |

Det finnes to veier fra et CAD-program som andre bruker:

- **Eksporter STEP.** Det beholder bare formen, og det virker overalt.
- **Konverter med Dutchman.** Det beholder redigerbar historikk i SolidCraft.

**Dutchman** er et eget konverteringsprogram fra native CAD-filer til SolidCraft-konstruksjoner. Det leser native filer fra flere CAD-programmer og skriver en SolidCraft-konstruksjon (`.sc`). Det beholder redigerbare funksjoner der de lar seg overføre, og det beholder den endelige formen der de ikke gjør det. Deretter redigerer SolidCraft konstruksjonen, og CamCraft maskinerer den. Dutchman er tidlig i utviklingen: kontroller resultatet for å se hva som kom med. Det er ikke en del av CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Hvem dekker hvilke trinn

| Programpakke | CAD | CAM | Post | Styring | Maskin | Merknad |
|---|---|---|---|---|---|---|
| SolidCraft og CamCraft | Ja | Ja | Ja | | | To apper. CamCraft åpner `.sc` og STEP direkte og leveres med egne postprosessorer. |
| Fusion | Ja | Ja | Ja | | | Én app for konstruksjon, CAM og postprosessorer. |
| SolidWorks og et CAM-tillegg | Ja | Ja | Ja | | | CAD fra SolidWorks. CAM og postprosessorer fra tillegget. |
| Tormach og PathPilot | | | | Ja | Ja | Maskinprodusenten leverer styringen. PathPilot er basert på LinuxCNC. |
| Mach3 eller Mach4 | | | | Ja | | Et PC-program for styring av mange hobbymaskiner og ombygde maskiner. Det trenger et bevegelseskort. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Maskinfil og postprosessor: hva hver av dem svarer på

Begge filene beskriver maskinsiden, men for ulike lesere. **Maskinfilen** er for CamCraft. **Postprosessoren** er for styringen.

**Maskinfil (`.mch`): «Hva kan denne maskinen fysisk gjøre?»**

- Aksevandringer og grenser (X, Y, Z, roteringsaksene A og B, trådaksene U og V).
- Kinematikk: hvor en roteringsakse sitter, og hvilken vei den dreier.
- Turtallsområde og effekt for spindelen, og grenser for mating.
- Størrelsen på verktøyveksleren.
- For tråd-EDM: EDM-kodene og tråddataene.
- Hvilken postprosessor CamCraft tilbyr for maskinen, når filen oppgir en.

CamCraft bruker den til å planlegge og kontrollere. Programmet avviser en bane som maskinen ikke kan nå. **Show work envelope** tegner maskinens vandring som et omriss i visningen. Et eksempel er `assets/machines/tormach-770mx-microarc4.mch`. Se [Maskintyper](@/guide/check-and-post/machines.md).

**Postprosessor (`.cps`): «Hvordan vil denne styringen ha det skrevet?»**

- G-, M- og T-ord, og hvilke av dem styringen godtar.
- Tallformat (desimaltegn, sifre, tommer eller mm).
- Programhode, verktøyskift, kjølevæske og programslutt.
- Buer (I/J eller R), faste sykluser og nullpunktsforflytninger.
- Detaljer i dialekten, for eksempel Heidenhain Klartext kontra DIN/ISO.

Et eksempel er `assets/posts/tormach.cps`. Se [Postprosessering](@/guide/check-and-post/posting.md#post-processors).

Én postprosessor kan brukes til mange maskiner. Flere maskinfiler deler for eksempel postprosessoren for Tormach PathPilot. En maskin trenger den postprosessoren som styringen dens forstår. En maskinfil alene betyr ikke at det finnes en tilhørende postprosessor.

## Verktøy: det tredje postprosessoren trenger

I tillegg til delen og maskinen trenger CAM **skjæreverktøyene** dine: diameter, antall skjær, hjørneradius, lengde og verktøyholder. Styringen har sin egen **verktøytabell**: lommenumre, og lengdene og diameterne den har målt. **Verktøynummeret** knytter de to sammen. Postprosessoren skriver `T5 M6`, og styringen slår opp verktøy 5.

| I CamCraft | Import og eksport |
|---|---|
| En innebygd **katalog** med vanlige verktøy å velge fra | `.camtools`: CamCrafts eget bibliotek, med verktøyholdere |
| **Biblioteket** ditt: lagre verktøy og bruk dem igjen på tvers av prosjekter | `.csv`: verktøytabellen for Tormach PathPilot |
| **Verktøyholdere**: velg fra holderbiblioteket, eller tegn en holderprofil | `.TCM`: verktøybiblioteket for Hurco WinMax |
| **Verktøynumre** som du setter slik at de stemmer med lommene i maskinen | |

Når du importerer en tabell fra en styring, følger verktøynumrene med, slik at postprosesserte programmer kaller opp riktige verktøy. Se [Verktøy og verktøybiblioteker](@/guide/set-up/tools.md) for trinnene, importmodusene og begrensningene.

## Hva som går inn i og ut av CamCraft

| | Importerer | Eksporterer |
|---|---|---|
| **Delmodell** | STEP, `.sc`, STL, OBJ | Blir værende i prosjektet |
| **Profiler** | DXF, SVG | Blir værende i prosjektet |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modeller av verktøykropper | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch`-maskinfiler | Redigeres og lagres i prosjektet |
| **Fixtures** | Modeller av skrustikker og fiksturer. Se [Emneoppspenning](@/guide/set-up/workholding.md). | |
| **Program** | | G-kode via den valgte postprosessoren, og oppsettsark |
| **Prosjekt** | `.cc` (eldre filer: `.camproj`) | `.cc` (alt ovenfor i én fil; en `.camproj`-fil kan fortsatt åpnes) |

## Par av maskin og postprosessor

Disse maskinfilene og postprosessorene leveres med CamCraft. En maskinfil er et utgangspunkt: kontroller vandringen, verktøyene og sikkerhetsavstanden i den mot maskinen din. [Postprosessering](@/guide/check-and-post/posting.md#post-processors) har den fullstendige listen.

| Maskin | Styring | Maskinfil | Post | Status |
|---|---|---|---|---|
| Tormach 770MX med microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Følger med |
| Tormach 1300PL plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Følger med |
| Sienci AltMill 2x4, 4x4 og 4x8 | grblHAL | `sienci-altmill-4x4.mch` og de to andre størrelsene | `grblhal.cps` | Følger med |
| Haas-fresemaskiner | Haas | `haas-vf2.mch` og andre | `haas.cps` | Følger med |
| Fresemaskin med Heidenhain-styring | Heidenhain TNC (DIN/ISO) | Ingen egen | `heidenhain.cps` | Følger med |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Følger med |
| LinuxCNC-fresemaskin | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Følger med |
| Mach3-fresemaskin | Mach3 | Maler fra Mach3-tiden: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Følger med. Velg postprosessoren manuelt, og kontroller den installerte styringen. |
| Mach4-fresemaskin | Mach4 | Ingen egen | `mach4.cps` | Følger med |
| Sodick ALC400G tråd-EDM | **Ikke bekreftet.** Postprosessoren er skrevet for Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Følger med. Velg postprosessoren manuelt. Det er ikke bekreftet at ALC400G-styringen passer til Mark 21-postprosessoren. |
| Sodick LN2W tråd-EDM (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Følger med. Kun millimeter. Erstatt eksempelverdiene for teknologi (betingelser, føringshøyder) med verdiene for din styring før du skjærer. |
| Brother HS-70A tråd-EDM | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Utkast, ikke verifisert på en styring. Legg inn vandringene, og erstatt eksempelbetingelsene. Les `docs/user-guide/brother-hs70a-first-test.md` før det første snittet. |

## Hvilken postprosessor skal jeg velge?

1. **Finn styringen din.** Se på oppstartsskjermen eller typeskiltet til styringen for å finne merke og modell: for eksempel Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL eller Sodick LN2W. Maskinmerket er ikke nok: én fresemodell av typen router kan leveres med forskjellige styringer.
2. **Bruk et eksakt treff.** Hvis CamCraft har en postprosessor for den styringen, bruker du den. Bruk den tilhørende maskinfilen når det finnes en.
3. **Ellers velger du den nærmeste dialekten.** De fleste fresemaskiner med Fanuc-stil leser Fanuc-postprosessoren. LinuxCNC og PathPilot er nære slektninger. Siemens og Heidenhain har egne postprosessorer.
4. **Prøvekjør i luft først.** Første gang du prøver en postprosessor, prøvekjører du i luft, uten kontakt med materialet (spindel av, Z hevet). Noter hver linje som styringen avviser eller advarer om.
5. **Passer fortsatt ingen?** Spør på [CamCraft Discord](https://discord.gg/bBWjkAgX5) eller opprett en sak. Oppgi styringsmodellen og meldingene fra den. Beskriv hva styringen vil ha. Ikke send programmer som er laget med annen CAM-programvare.

<a id="at-the-machine"></a>

## Ved maskinen

Programmet er skrevet. Tre ting skjer ved styringen før du skjærer i metall.

1. **Last inn programmet.** Bruk en USB-pinne, en nettverksressurs eller DNC. Noen maskiner tar et SD-kort. PathPilot, Mach4 og LinuxCNC åpner filen direkte. Industrielle styringer kan kreve et programnummer eller et bestemt filnavn.
2. **Sett nullpunktsforflytningen og verktøylengdene.**
   - **Nullpunktsforflytningen** (`G54` og de andre) angir hvor delens nullpunkt er. Finn det med en kantsøker eller en touch-probe.
   - **Verktøylengdene** tas opp ved berøring, eller måles med en verktøymåler, og lagres i styringens verktøytabell under hvert verktøynummer.
   - Oppsettsarket fra CamCraft angir hvilket nullpunkt og hvilke verktøy programmet forventer. Se [Oppsettsark](@/guide/set-up/setups.md#setup-sheets).
3. **Prøvekjør det.** Kjør en **prøvekjøring i luft** over delen, uten kontakt med materialet (en tørrkjøring). Kjør deretter i **enkeltblokk** med **matingsoverstyringen** skrudd ned for de første bevegelsene, og hold en hånd nær matestoppen. Kontroller den første nedstikkingen og hvert verktøyskift før du lar programmet gå. Se [Prøvekjøring](@/guide/fundamentals/proving-out.md).

## Slik kan du hjelpe CamCraft med å støtte maskinen din

De fleste nye maskiner og postprosessorer kommer fra eiere som forteller oss hva styringen deres gjør. Reelle kontroller på maskin er den beste dokumentasjonen vi kan få.

**Del gjerne:**

- **Maskinen og styringen din:** merke, modell, styringsmodell og programvareversjon, fra oppstartsskjermen eller typeskiltet.
- **Produsentens håndbøker:** programmerings- eller bruksanvisninger og lister over G-, M- og T-koder fra produsenten av maskinen eller styringen, som PDF eller lenke.
- **Hva styringen din godtar**, med dine egne ord. For eksempel: «den gir alarm på G21», «den vil ha Z0 før gjenging», «buer trenger R, ikke I/J».
- **Nøyaktige alarmmeldinger**, og linjen som utløste hver av dem.
- **Resultater fra prøvekjøring i luft og tørrkjøring** av CamCraft-programmer som vi sender deg.
- **Tallene for maskinen din:** vandringer, turtallsområde for spindelen, størrelsen på verktøyveksleren, oppsettet av roteringsaksene, føringshøyder.

**Ikke del:**

- Programmer laget med annen CAM-programvare.
- Postprosessorfiler fra andre CAM-produkter.
- Skjermbilder eller dokumenter fra annen CAM-programvare.
- Alt som er underlagt en taushetsavtale (NDA), eller filer som du ikke har lov til å gi videre.

CamCraft bygges etter clean room-prinsippet. Det kan lære av maskinprodusentens dokumenter og av hvordan maskinen din oppfører seg. Det lærer aldri av koden eller utdataene fra et annet CAM-produkt.

Send det til [CamCraft Discord](https://discord.gg/bBWjkAgX5), eller opprett en sak på [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Ord du kommer til å høre

Disse begrepene finnes også i [ordlisten](@/guide/reference/glossary.md).

| Begrep | Betyr |
|---|---|
| **STEP** (`.step`, `.stp`) | Det nøytrale 3D-modellformatet som de fleste CAD- og CAM-programmer leser. |
| **Nativ fil** (`.f3d`, `.sldprt`) | Et CAD-programs egen fil, med redigerbar funksjonshistorikk. |
| **Dutchman** | Et konverteringsprogram fra native CAD-filer til SolidCraft-konstruksjoner. |
| **`.sc`** | En SolidCraft-konstruksjonsfil. CamCraft åpner den direkte. |
| **CL-data** | Cutter location: den nøytrale listen over verktøyposisjoner som CAM lager før noen postprosessor. |
| **G-kode** | Tekstprogrammet som styringen kjører, med én bevegelse eller kommando per linje. |
| **Dialekt** | Én styrings variant av G-kode. To styringer kan være uenige om det samme ordet. |
| **Work offset** (`G54` og andre) | Hvor delens nullpunkt er på maskinbordet, satt av operatøren ved maskinen. |
| **Verktøyforskyvning** (`H`, `D`) | Den målte lengden og radiusen til et verktøy, lagret i styringen under verktøynummeret. |
| **Plass- eller verktøynummer** | Nummeret `T` som programmet kaller. Det må stemme med verktøyet som er satt inn på den plassen i maskinen. |
| **Enkeltblokk** | Styringen kjører én linje og venter deretter. Det er den trygge måten å gå trinnvis gjennom et nytt program på. |
| **Tørrkjøring eller prøvekjøring i luft** | Å kjøre programmet uten å skjære, for å finne alarmer og feil bevegelser på en trygg måte. |

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

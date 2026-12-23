+++
title = "Fra model til maskine"
description = "Hvordan en maskindel kommer fra en 3D-model til en maskine i bevægelse: CAD, CAM, postprocessor, styring og maskine, og hvor maskinfilen (.mch) og postprocessoren (.cps) passer ind."
weight = 0
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne side besvarer de spørgsmål, som nye brugere stiller først. Hvad er en postprocessor? Hvordan adskiller den sig fra maskinfilen? Hvilken postprocessor passer til min styring? Hvilken fil skal jeg tage med fra mit CAD-program? Hvor passer 3D-print ind? Hvert afsnit linker til siden med detaljerne.

<a id="the-five-steps"></a>

## De fem trin

En maskindel går gennem fem trin. Hvert trin giver én ting videre til det næste.

| Trin | Hvad den gør | Eksempler | Giver videre |
|---|---|---|---|
| 1. **CAD** | Tegner formen. Det ved intet om værktøjer eller maskiner. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Fastlægger råemne, emneopspænding, værktøjer og operationer. Genererer værktøjsbanen og kontrollerer den derefter for overskæringer og kollisioner. | CamCraft | CL-data (i projektet), gemt som `.cc` |
| 3. **Post** | Omsætter den neutrale værktøjsbane til G-kodedialekten for én styring: ord, talformat, programhoved, værktøjsskift, skærevæske. | De `.cps`-postprocessorer, som CamCraft leveres med | G-kode (`.nc` og andre filtyper) |
| 4. **Styring** | Læser G-koden linje for linje og driver motorerne. Hvert mærke taler sin egen dialekt og afviser det, det ikke kender. | PathPilot, Mach3 og Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Det kørende program med operatørens nulpunktforskydninger og værktøjskorrektioner |
| 5. **Machine** | Akser, spindel eller tråd, værktøjsveksler, rundbord (drejeakse). Størrelsen og grænserne afgør, hvad der er muligt. | Tormach, Sienci AltMill, Haas | Spåner (eller gnister) |

CamCraft dækker trin 2 og 3. Et CAD-program dækker trin 1. Trin 4 og 5 hører til værkstedet: styringen følger med maskinen.

Postprocessoren er en oversætter og intet andet. Hvis værktøjsbanen er forkert, skriver postprocessoren trofast forkert kode. Derfor kontrollerer CamCraft programmet, før det postprocesseres. Se [Postprocessering](@/guide/check-and-post/posting.md) og [Særheder ved postprocessorer og maskiner](@/guide/fundamentals/post-and-machine.md).

## Dialogprogrammering: genvejen ved maskinen

**Dialogprogrammering** springer trin 1 til 3 over. Ved styringen udfylder operatøren en formular til en simpel opgave (planfræsning af en blok, en rektangulær lomme, at bore en boltcirkel, at lave et gevindsnit), og styringen skriver selv G-koden. Der er ingen CAD-model, ingen CAM og ingen postprocessor.

- **God til:** hurtige enkeltstyk og simple former. Det går hurtigt ved maskinen, og der kræves ingen computer.
- **Brug CAD og CAM i stedet til:** rigtige 3D-former, mange operationer, gentagne maskindele og alt, hvad du vil simulere og kontrollere for overskæringer, før du tager det første snit.

Eksempler på styringer med dialogprogrammering er PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS og dialogdelen af en Sodick-styring til trådgnistning. Mange værksteder bruger begge dele: dialogprogrammering til hurtige opgaver, CAM til resten. CamCraft erstatter ikke en styring med dialogprogrammering.

## Typer af CNC-maskiner

De fem trin er de samme for alle typer maskiner. Det, der ændrer sig, er, hvordan maskinen fjerner materiale, og dermed hvilke operationer, hvilken maskinfil og hvilken postprocessor du har brug for. [Maskintyper](@/guide/check-and-post/machines.md) viser, hvad hver type tillader.

| Type | Fjerner materiale med | Eksempler på maskiner | I CamCraft |
|---|---|---|---|
| Fræsemaskine (3-akset) | en roterende fræser, maskindelen står fast | Tormach 770MX og 1100MX, Haas VF-2, Makera Carvera, LinuxCNC-fræsemaskiner | Ja |
| Fræsemaskine med en 4. eller 5. akse | en fræser plus et rundbord (drejeakse) eller et vippehoved | Tormach med en microARC 4 | Ja: 3+1, 4-akset og 5-akset (se [Fleraksebearbejdning](@/guide/multi-axis/_index.md)) |
| Router | en hurtig spindel over et stort, fladt bord | Sienci AltMill, Tormach 24R | Ja |
| Drejebænk | et fast værktøj, maskindelen roterer | Tormach 8L, 15L, 15LX | Ja: drejning (se [Drejning](@/guide/operations/operations-turning.md)) |
| Plasma | en elektrisk lysbue gennem tyndplade | Tormach 1300PL | Ja (se [Plasma](@/guide/operations/operations-plasma.md)) |
| Vandstråle | en højtryksstråle af vand og slibemiddel | Maskinfiler til vandstråle, som du selv skriver | Operationen Waterjet Profile (vandstråleprofil) og postprocessoren `waterjet-iso.cps`. Der leveres ingen maskinfil til vandstråle. Se [Vandstråle](@/guide/operations/operations-waterjet.md). |
| Trådgnistning | gnister fra en tynd tråd, maskindelen i vand | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ja: Wire Contour (trådkontur). Postprocessorerne til trådgnistning er opført under [Postprocessering](@/guide/check-and-post/posting.md#post-processors). Se [EDM](@/guide/operations/operations-edm.md). |
| Sænkgnistning | gnister fra en formet elektrode | Enhver sænkgnistmaskine med ord i ISO-stil | En generisk skabelon `sinker-edm.mch` og postprocessoren `sinker-iso.cps`. Du udfylder selv dens EDM-koder. |

## 3D-print er en anden vej

Hvis du vil **printe** en maskindel i stedet for at skære den, er kæden **CAD, derefter STL (eller 3MF), derefter en slicer og derefter printeren**. Sliceren skærer modellen i lag og skriver printerens G-kode. Dette ligger **uden for CamCrafts område**. CamCraft laver værktøjsbaner til snit, ikke lag til print.

- **Open source-slicere:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Kommercielle slicere:** Simplify3D. Til resinprintere: Lychee Slicer og Chitubox.

De fleste printerproducenter henviser dig til en af disse. Brug den, der har en profil til din printer.

<a id="design-files-native-and-neutral"></a>

## Designfiler: native og neutrale

Hvert CAD-program gemmer sin egen **native** fil. Den indeholder hele featurehistorikken (skitser, ekstruderinger og afrundinger, som du stadig kan redigere). En **neutral** fil som STEP indeholder kun den endelige form, så ethvert program kan læse den.

| Fil | Fra | Type | Kan åbnes i CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Native | Ja, direkte |
| `.step`, `.stp` | Ethvert CAD-program (eksport) | Neutral, kun form | Ja, direkte |
| `.f3d` | Fusion | Native | Nej. CamCraft afviser filen og nævner den ved navn. Eksportér STEP, eller konvertér den med Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Native | Nej. Eksportér STEP, eller konvertér den med Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Native | Nej. Eksportér STEP, eller konvertér den med Dutchman. |
| `.stl`, `.obj` | 3D-print, scanninger | Kun trekanter | Ja, men der er ingen ægte kurver eller flader. Se [Første kørsel](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D-tegninger | 2D-profiler | Ja, som en profil på råemnet. Se [Placer en DXF-profil](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logoer, skilte | 2D-vektorgrafik | Ja, som en profil på råemnet via `import_svg`-kommandoerne i MCP og script. Skrivebordsvinduet har endnu ikke et SVG-menupunkt. |

Der er to veje fra en andens CAD-program:

- **Eksportér STEP.** Det bevarer kun formen, og det virker overalt.
- **Konvertér med Dutchman.** Det bevarer en redigerbar historik i SolidCraft.

**Dutchman** er et separat konverteringsværktøj fra native CAD-filer til SolidCraft-design. Det læser native filer fra flere CAD-programmer og skriver et SolidCraft-design (`.sc`). Det bevarer redigerbare features, hvor de kan overføres, og det bevarer den endelige form, hvor de ikke kan. Derefter redigerer SolidCraft designet, og CamCraft bearbejder maskindelen. Dutchman er i et tidligt udviklingsstadie: kontrollér resultatet for at se, hvad der er kommet med over. Det er ikke en del af CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Hvem dækker hvilke trin

| Suite | CAD | CAM | Post | Styring | Maskine | Bemærkning |
|---|---|---|---|---|---|---|
| SolidCraft og CamCraft | Ja | Ja | Ja | | | To apps. CamCraft åbner `.sc` og STEP direkte og leveres med sine egne postprocessorer. |
| Fusion | Ja | Ja | Ja | | | Én app til design, CAM og postprocessorer. |
| SolidWorks og en CAM-add-in | Ja | Ja | Ja | | | CAD fra SolidWorks. CAM og postprocessorer fra add-in'en. |
| Tormach og PathPilot | | | | Ja | Ja | Maskinproducenten leverer styringen. PathPilot er baseret på LinuxCNC. |
| Mach3 eller Mach4 | | | | Ja | | Et pc-styringsprogram til mange hobbymaskiner og ombyggede maskiner. Det kræver et bevægelseskort (motion board). |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Maskinfil og postprocessor: hvad hver af dem svarer på

Begge filer beskriver maskinsiden, men for forskellige læsere. **Maskinfilen** er til CamCraft. **Postprocessoren** er til styringen.

**Maskinfil (`.mch`): "Hvad kan denne maskine fysisk gøre?"**

- Aksevandringer og grænser (X, Y, Z, drejeakserne A og B, trådakserne U og V).
- Kinematik: hvor en drejeakse sidder, og hvilken vej den drejer.
- Område for spindelomdrejningstal og effekt samt grænser for tilspænding.
- Værktøjsskifterens størrelse.
- For tråd-EDM: maskinens EDM-koder og tråddata.
- Hvilken postprocessor CamCraft tilbyder til den, når filen angiver en.

CamCraft bruger den til at planlægge og kontrollere. Det afviser en bane, som maskinen ikke kan nå. **Show work envelope** tegner maskinens vandring som en omrids i visningen. Et eksempel er `assets/machines/tormach-770mx-microarc4.mch`. Se [Maskintyper](@/guide/check-and-post/machines.md).

**Postprocessor (`.cps`): "Hvordan vil denne styring have det skrevet?"**

- G-, M- og T-ord, og hvilke af dem styringen accepterer.
- Talformat (decimaltegn, cifre, inch eller mm).
- Programhoved, værktøjsskift, kølemiddel og programafslutning.
- Buer (I/J eller R), faste cyklusser og nulpunktforskydninger.
- Dialektdetaljer, såsom Heidenhain Klartext over for DIN/ISO.

Et eksempel er `assets/posts/tormach.cps`. Se [Postprocessering](@/guide/check-and-post/posting.md#post-processors).

Én postprocessor kan betjene mange maskiner. Flere maskinfiler deler for eksempel Tormach PathPilot-postprocessoren. En maskine skal bruge den postprocessor, som dens styring taler. En maskinfil alene betyder ikke, at der findes en tilsvarende postprocessor.

## Værktøjer: den tredje ting, postprocessoren skal bruge

Ud over maskindelen og maskinen har CAM brug for dine **skærende værktøjer**: diameter, skær, hjørneradius, længde og holder. Styringen har sin egen **værktøjstabel**: lommenumre samt de længder og diametre, den har målt. Værktøjs**nummeret** binder de to sammen. Postprocessoren skriver `T5 M6`, og styringen slår værktøj 5 op.

| I CamCraft | Import og eksport |
|---|---|
| Et indbygget **katalog** med almindelige værktøjer, man kan vælge fra | `.camtools`: CamCrafts eget værktøjsbibliotek, inklusive holdere |
| Dit **bibliotek**: gem værktøjer, og genbrug dem på tværs af projekter | `.csv`: Tormach PathPilot-værktøjstabellen |
| **Værktøjsholdere**: vælg fra holderbiblioteket, eller tegn en holderprofil | `.TCM`: Hurco WinMax-værktøjsbiblioteket |
| **Værktøjsnumre**, som du indstiller, så de passer til din maskines lommer | |

Import af en tabel fra en styring tager dens værktøjsnumre med, så postprocesserede programmer kalder de rigtige værktøjer. Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md) for trinene, importtilstandene og begrænsningerne.

## Hvad går ind i og ud af CamCraft

| | Import | Eksport |
|---|---|---|
| **Maskindelsmodel** | STEP, `.sc`, STL, OBJ | Bliver i projektet |
| **Profiler** | DXF, SVG | Bliver i projektet |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, modeller af værktøjskroppe | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch`-maskinfiler | Redigeres og gemmes i projektet |
| **Fixtures** | Modeller af maskinskruestikke og emneholdere. Se [Emneopspænding](@/guide/set-up/workholding.md). | |
| **Program** | | G-kode gennem den valgte postprocessor samt opspændingsark |
| **Projekt** | `.cc` (ældre filer: `.camproj`) | `.cc` (alt ovenstående i én fil; en `.camproj`-fil kan stadig åbnes) |

## Par af maskine og postprocessor

Disse maskinfiler og postprocessorer leveres med CamCraft. En maskinfil er et udgangspunkt: kontrollér dens vandring, værktøjer og sikkerhedsafstand i forhold til din maskine. [Postprocessering](@/guide/check-and-post/posting.md#post-processors) har den komplette liste.

| Maskine | Styring | Maskinfil | Post | Status |
|---|---|---|---|---|
| Tormach 770MX med microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Medfølger |
| Tormach 1300PL plasma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Medfølger |
| Sienci AltMill 2x4, 4x4 og 4x8 | grblHAL | `sienci-altmill-4x4.mch` og de to andre størrelser | `grblhal.cps` | Medfølger |
| Haas-fræsemaskiner | Haas | `haas-vf2.mch` og andre | `haas.cps` | Medfølger |
| Fræsemaskine med en Heidenhain-styring | Heidenhain TNC (DIN/ISO) | Ingen dedikeret | `heidenhain.cps` | Medfølger |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Medfølger |
| LinuxCNC-fræsemaskine | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Medfølger |
| Mach3-fræsemaskine | Mach3 | Skabeloner fra Mach3-æraen: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Medfølger. Vælg postprocessoren manuelt, og kontrollér den installerede styring. |
| Mach4-fræsemaskine | Mach4 | Ingen dedikeret | `mach4.cps` | Medfølger |
| Sodick ALC400G tråd-EDM | **Ikke bekræftet.** Postprocessoren er skrevet til Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Medfølger. Vælg postprocessoren manuelt. Det er ikke bekræftet, at ALC400G-styringen passer til Mark 21-postprocessoren. |
| Sodick LN2W tråd-EDM (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Medfølger. Kun millimeter. Erstat eksemplets teknologiværdier (skærebetingelser, styrehøjder) med din styrings værdier, før du tager et snit. |
| Brother HS-70A tråd-EDM | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Udkast, ikke verificeret på en styring. Indtast vandringerne, og erstat eksemplets skærebetingelser. Læs `docs/user-guide/brother-hs70a-first-test.md` før det første snit. |

## Hvilken postprocessor skal jeg vælge?

1. **Find din styring.** Se på styringens startskærm eller typeskilt for at finde mærke og model: for eksempel Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL eller Sodick LN2W. Maskinens mærke er ikke nok: én routermodel kan leveres med forskellige styringer.
2. **Brug et præcist match.** Hvis CamCraft har en postprocessor til den styring, så brug den. Brug den tilhørende maskinfil, når der findes en.
3. **Ellers vælg den nærmeste dialekt.** De fleste fræsemaskiner i Fanuc-stil læser Fanuc-postprocessoren. LinuxCNC og PathPilot er nære slægtninge. Siemens og Heidenhain har deres egne postprocessorer.
4. **Luftsnit først.** Første gang du prøver en postprocessor, skal du tage et snit i luften (spindel slukket, Z hævet). Notér hver linje, som styringen afviser eller advarer om.
5. **Passer stadig ingen?** Spørg på [CamCraft Discord](https://discord.gg/bBWjkAgX5), eller opret en issue. Angiv styringens model og dens meddelelser. Beskriv, hvad styringen vil have. Send ikke programmer lavet af anden CAM-software.

<a id="at-the-machine"></a>

## Ved maskinen

Programmet er skrevet. Der sker tre ting ved styringen, før du tager snit i metal.

1. **Indlæs programmet.** Brug en USB-nøgle, et netværksdrev eller DNC. Nogle maskiner tager et SD-kort. PathPilot, Mach4 og LinuxCNC åbner filen direkte. Industrielle styringer kan kræve et programnummer eller et bestemt filnavn.
2. **Indstil nulpunktforskydningen og værktøjslængderne.**
   - **Nulpunktforskydningen** (`G54` og de andre) angiver, hvor maskindelens nulpunkt er. Find det med en kantsøger eller en sonde.
   - **Værktøjslængderne** bestemmes ved berøring eller måles med en værktøjsmåler og gemmes i styringens værktøjstabel under hvert værktøjsnummer.
   - CamCraft-opspændingsarket angiver, hvilket nulpunkt og hvilke værktøjer programmet forventer. Se [Opspændingsark](@/guide/set-up/setups.md#setup-sheets).
3. **Kør programmet ind.** Kør et **luftsnit** over maskindelen (en tørkørsel). Kør derefter i **enkeltblok** med **tilspændingsoverride** skruet ned for de første bevægelser, og hold en hånd tæt på tilspændingsstop (feed hold). Kontrollér den første indstikning og hvert værktøjsskift, før du lader programmet køre. Se [Indkøring](@/guide/fundamentals/proving-out.md).

## Sådan kan du hjælpe CamCraft med at understøtte din maskine

De fleste nye maskiner og postprocessorer kommer fra ejere, der fortæller os, hvad deres styring gør. Kontrol på rigtige maskiner er den bedste dokumentation, vi kan få.

**Del gerne:**

- **Din maskine og styring:** mærke, model, styringsmodel og softwareversion fra startskærmen eller typeskiltet.
- **Producentens manualer:** programmerings- eller betjeningsmanualer og lister over G-, M- og T-koder fra maskin- eller styringsproducenten, som PDF eller et link.
- **Hvad din styring accepterer**, med dine egne ord. For eksempel: "den giver alarm ved G21", "den vil have Z0 før gevindskæring", "buer kræver R, ikke I/J".
- **Præcise alarmmeddelelser** og den linje, der udløste hver enkelt.
- **Resultater fra luftsnit og tørkørsler** af CamCraft-programmer, som vi sender til dig.
- **Din maskines tal:** vandringer, spindelområde, værktøjsskifterens størrelse, drejeaksernes opbygning, styrehøjder.

**Del venligst ikke:**

- Programmer lavet af anden CAM-software.
- Postprocessorfiler fra andre CAM-produkter.
- Skærmbilleder eller dokumenter fra anden CAM-software.
- Noget, der er omfattet af en NDA, eller filer, som du ikke må give videre.

CamCraft er udviklet efter clean-room-princippet. Det kan lære af maskinproducentens dokumenter og af, hvordan din maskine opfører sig. Det lærer aldrig af et andet CAM-produkts kode eller output.

Send det til [CamCraft Discord](https://discord.gg/bBWjkAgX5), eller opret en issue på [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Ord, du vil høre

Disse begreber står også i [ordlisten](@/guide/reference/glossary.md).

| Begreb | Betyder |
|---|---|
| **STEP** (`.step`, `.stp`) | Det neutrale 3D-modelformat, som de fleste CAD- og CAM-programmer læser. |
| **Native fil** (`.f3d`, `.sldprt`) | Et CAD-programs egen fil med dens redigerbare feature-historik. |
| **Dutchman** | Et konverteringsværktøj fra native CAD-filer til SolidCraft-design. |
| **`.sc`** | En SolidCraft-designfil. CamCraft åbner den direkte. |
| **CL-data** | Cutter location (værktøjets placering): den neutrale liste over værktøjspositioner, som CAM laver før enhver postprocessor. |
| **G-kode** | Det tekstprogram, som styringen kører, med én bevægelse eller kommando pr. linje. |
| **Dialekt** | Én styrings variant af G-kode. To styringer kan være uenige om det samme ord. |
| **Work offset** (`G54` og andre) | Hvor maskindelens nulpunkt ligger på bordet, indstillet af operatøren ved maskinen. |
| **Værktøjskorrektur** (`H`, `D`) | Et værktøjs målte længde og radius, gemt i styringen under dets værktøjsnummer. |
| **Plads- eller værktøjsnummer** | Det `T`-nummer, som programmet kalder. Det skal svare til det værktøj, der er isat på den plads i maskinen. |
| **Enkeltblok** | Styringen kører én linje og venter derefter. Det er den sikre måde at gå trinvist gennem et nyt program på. |
| **Tørkørsel eller luftsnit** | Kørsel af programmet uden at skære, så alarmer og forkerte bevægelser findes på en sikker måde. |

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

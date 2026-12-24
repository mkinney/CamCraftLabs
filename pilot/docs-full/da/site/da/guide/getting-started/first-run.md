+++
title = "Første kørsel"
description = "Vinduet, båndet og en første værktøjsbane."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Prøv det først i browseren

Når udgivelsen på dette websted har en browserversion, åbner [CamCraft i browseren](@/app.md) den, uden at noget skal installeres (den kræver en browser med WebGL2: en aktuel Chrome, Firefox, Edge eller Safari), så du kan se dig omkring i det vindue, der beskrives nedenfor; hvis udgivelsen ikke har en, står det på den side, og forsiden fortæller, hvilken det er. Browserversionen åbner en model eller et projekt med browserens filvælger. Save og Save As downloader projektet. Post downloader programmet, når Output er indstillet til ét samlet program; én fil for hver operation afvises. Opspændingsarket, værktøjslisten, STL-filen af det bearbejdede råemne og eksporten af værktøjsbiblioteket downloades også som filer. Filkommandoer, der kræver en mappe eller en vælger, som browseren ikke har endnu (seneste filer, temafiler, emneholderfiler og emneholderbiblioteket samt nogle få eksporter såsom Agie-inspektionsfilen, profil-DXF og værktøjsholderfiler), er nedtonede eller afvises med årsagen på statuslinjen. Til rigtigt arbejde skal du installere en [desktopudgave](@/guide/getting-started/install.md).

## Vinduet

Genveje på denne side er skrevet med Ctrl. På macOS skal du trykke på Cmd i stedet (Cmd+N, Cmd+O og så videre): CamCraft knytter dem dér til kommandotasten.

- **Programlinjen** er den mørke stribe helt øverst. Til venstre har den navnet CamCraft og menuerne **File**, **Edit**, **View**, **Operations**, **Window** og **Help**; derefter hurtighandlingerne **Save**, **Undo** og **Redo**, knappen **Home** (startsiden, nedenfor) og en fane for det åbne dokument med en lukkeknap. Til højre findes **Donate**, **Feedback**, **Help** og **Settings**. Hver menu er bygget ud fra den samme kommandotabel som båndet, så en kommando kun findes i én menu, og en række, der åbner en dialogboks, slutter med "…". **Operations** viser Setups, Stock og Origin, én undermenu for hver operationssektion, Generate samt Simulate, Paths og Deviate. **View** har undermenuen **Panels** (vis eller skjul ruderne browser, egenskaber, maskiner og AI Chat, panelopsætninger, nulstil layout) og undermenuen **Theme** (temaerne, **Browse…** og farvesynstilstandene). Når vinduet er for smalt, flyttes de menuer, der ikke er plads til, ind bag en **More**-menu.
- **Båndet** er et kort under programlinjen. Dets faner følger arbejdets rækkefølge: **Setup**, én fane for hver operationssektion, som maskinen kan køre, **Simulate** og **Post**. En fræsemaskine har Setup, 2D, 3D, Drill, Multi-axis, Simulate og Post; en drejebænk har Setup, Drill, Turn, Simulate og Post. Når du åbner en operation, vælges fanen for dens sektion. Hver gruppe har sit navn under knapperne (på fanen Setup File, Setup, Edit og View; på en sektionsfane Create, Toolpath, Inspect og Output; på Simulate Playback, Stock og View; på Post Output og File). Klik på en gruppes navn for at åbne en menu med alle gruppens kommandoer. I et vindue, der er mindst 800 punkter højt, har knapperne etiketter; i et lavere vindue viser rækken kun ikoner, og tippet til hver knap angiver dens kommando. I et smalt vindue bliver knapperne smallere, derefter foldes en gruppe sammen til én knap og derefter ind i menuen **»** i slutningen af rækken; ingen kommando udelades. Tasterne Left og Right skifter mellem fanerne.
  - **Setup:** gruppen File har {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importér en model, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (et projekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) og **Save As** (Ctrl+Shift+S). Gruppen Setup har {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (nulpunktforskydningen) og {{ <icon name="tools" /> }} **Tools**. Gruppen Edit har **Undo** (Ctrl+Z) og **Redo** (Ctrl+Y). Gruppen View har **Panels** og **Theme**. **Panels** viser eller skjuler Browser, Properties, Machines og AI Chat. **Panel setups...** gemmer panelarrangementer; **Reset layout** gendanner standardlayoutet.
  - **Maskintilstanden** (Milling, Turning, Mill-turning) er én knap til venstre i faneraden. Klik på den og derefter på en række for at skifte arbejdsområde.
  - **Operationsfanerne** afhænger af maskintilstanden. Fræsning har **2D**, **3D**, **Drill** og **Multi-axis**; en drejebænk har **Turn**. Gruppen Create viser operationerne. Højreklik på en operation for at fastgøre den (op til fire fastgjorte). Gruppen Toolpath har {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) og **Delete**. Inspect har {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) og {{ <icon name="act-frame-all" /> }} **Frame** (F). Output har **Post** (Ctrl+P).
  - En sektionsfane viser sine operationer i en række. Hvis fanen er for smal, foldes de sidste ind bag en **More**-indgang, der viser dem alle. En nedtonet operation forklarer hvorfor i sit værktøjstip.
  - **Simulate:** afspil værktøjsbanen med **Simulate**, sammenlign det bearbejdede råemne med **Deviate**, vis **Paths**, eller brug **Frame** på scenen.
  - **Post:** {{ <icon name="act-post" /> }} **Post** skriver programmet; **Save** og **Save As** gemmer projektet.
  - **Search commands** er feltet i højre ende af faneraden. Tryk på **S** (når intet tekstfelt har tastaturfokus), eller klik på feltet, skriv en del af et navn, en fane, en gruppe eller en menusti, og tryk på Enter eller klik på en række for at køre kommandoen, uanset hvilken fane den ligger på. En kommando, der ikke kan køres nu, vises nedtonet.
  - **Fold** folder båndet sammen til faneraden, så visningen får kommandorækkens plads; **Open** henter det tilbage. CamCraft husker valget til næste start.
- **Browseren** viser dokumentet: {{ <icon name="tree-part" /> }} modeller, {{ <icon name="tree-setup" /> }} opspændinger med deres {{ <icon name="tree-stock" /> }} råemne, {{ <icon name="tree-machine" /> }} maskine, {{ <icon name="act-post" /> }} postprocessor, {{ <icon name="tree-fixture" /> }} emneholdere og {{ <icon name="tools" /> }} værktøjer samt {{ <icon name="tree-op-group" /> }} operationerne.
  - Hver operationsrække har et statusord: **current**, **never** (endnu ikke genereret), **stale**, **review**, **refused** (postprocessoren afviser den) eller **blocked**. En stille række eller en række med advarsel viser sit ord i slutningen af rækken; en række med stale eller review, eller en med advarsler, har også et advarselsmærke. En række med refused eller blocked, eller en, hvor genereringen mislykkedes, har et fejlmærke og en "Show ... in Issues"-knap (med operationens navn) i stedet for ordet. Knappen åbner Issues-kortet ved dens række, hvor årsagen oplyses. Teksten, der vises, når markøren holdes over rækken, begynder med statusordet og operationens type og indeholder rækkens advarsler.
  - Rækker foldes med deres pile, og øjet på en række skjuler eller viser den. Radioknappen på en opspændingsrække gør den til den aktive opspænding. Træk en operation for at ændre rækkefølgen i programmet: slippes den på de øverste 30 procent af en række, placeres den før den række, og slippes den på resten, placeres den efter.
  - Tastaturet virker i træet: piletasterne går gennem rækkerne, Left og Right folder sammen og ud, Enter åbner en række, som et klik gør, og F2 omdøber en modelgruppe.
  - Dokumentets værktøjer hører under vinduet **Tool library** - båndets Tools-celle eller View-menuen i denne Browser: det viser alle værktøjer og åbner, redigerer og sletter et. Under en opspænding viser **Tools in this setup** de værktøjer, som opspændingens operationer bruger, med deres værktøjsnumre.
  - Rækken Machine viser **not set** med et advarselsmærke, når opspændingen ikke har nogen maskine; et klik åbner maskinsiden.
  - Så længe programmet ikke har nogen operation, viser et tip nederst i browseren "Setup first: machine, stock and work zero, then the operations in program order." (Først opspændingen: maskine, råemne og emnets nulpunkt, derefter operationerne i programmets rækkefølge.)
  - Den samme status, det samme antal advarsler og det samme antal afvisninger fra postprocessoren vises i bjælken i Properties-ruden, i pillerne, i browserrækken og på statuslinjen. En operation, som postprocessoren afviser, viser aldrig "OK" eller "up to date" (opdateret).
- **Egenskabsruden** viser siden for det, du har valgt. For et værktøj viser den det pågældende værktøjs indstillinger; gennemsyn af værktøjsbiblioteket sker i det separate vindue **Tool library** (se [Værktøjer](@/guide/set-up/tools.md)).
- **Visningsområdet** viser modellen, råemnet, værktøjsbanerne og simuleringen. Det er den plads, som kortene med browseren og egenskaberne lader fri, og det tegnes under dem. Det har ingen fanelinje.
- **Meddelelser** vises som små notitser nederst til højre i visningsområdet. En almindelig meddelelse forsvinder efter nogle få sekunder; en afvisning eller en advarsel bliver stående, indtil du lukker den. En afvist postprocessering og en mislykket import bliver også stående på **Issues**-kortet.
- **Statusfeltet** nederst viser tre mærkater til højre: **enhederne**, den **nulpunktforskydning**, som opspændingens postprocessor bruger (for eksempel G54 eller `preset 1` på en Heidenhain-postprocessor), og **postprocessoren**. Hold markøren over en mærkat for at læse, hvad den er. Feltet viser ikke antallet af operationer. **Regenerate all stale** kører i baggrunden med et statuskort og **Cancel**, og vinduet kan stadig bruges.

### Kort, sammenfoldning og piller

Browseren, egenskabsruden og de andre ruder er kort med afrundede hjørner, et lille mellemrum imellem og en blød skygge. Arbejdsområdet kører på SolidCrafts panelvært: du kan åbne, lukke, folde, ændre størrelsen på, stable og frigøre et kort og gemme layoutet som en panelopsætning (**View > Panels**). Panelopsætninger, der er gemt af en ældre build, konverteres, når de indlæses. En opsætning, der ikke kan konverteres, afvises med angivelse af dens navn, og standardlayoutet bevares; indlæsning omskriver aldrig den gemte fil, så en ældre build stadig kan læse den.

Fold et sidekort sammen, og det bliver på sin plads som sin titelstribe: grebet, titlen med kortets tilstand som tekst og en udvidelsespil, øverst i sin kolonne og i samme bredde som det åbne kort. Resten af kolonnen går til visningen. Et enkelt klik på pilen åbner kortet igen på samme sted og i samme størrelse. Et klik eller et træk på en sammenfoldet stribe vælger ikke noget og roterer ikke visningen. En sammenfoldning er en visningstilstand: Den er ikke en kommando og føjer intet til Fortryd.

### I viewporten

- **Display-pillen** nederst i midten er viewportens værktøjslinje. Den indeholder **Display** og som standard visningsknapperne: visningerne forfra, fra oven, fra højre og isometrisk, rotation af visningen, panorering, zoom og tilpas alt. Værktøjsbanerne og trådmodelkontakten er ikke på standardlinjen. Vis værktøjsbanerne med **Paths** i gruppen Inspect på båndet, og vælg trådmodeludseendet i menuen Display under **Display mode**. Du kan sætte begge knapper tilbage på linjen. Højreklik på værktøjslinjen, eller åbn **Settings > Viewport toolbar**, for at tilføje en knap (andre visninger, projektion, værktøjsbaner, trådmodel, Generate, Simulate, Post), fjerne en, flytte en til venstre eller højre eller gendanne standardknapperne. Linjen kan rumme op til 12 knapper. Valget gemmes for dig, ikke i projektet. De øvrige værktøjer (Move, Rotate, vælg igennem, Orbit, Pan, Zoom, verdensakser, projektion) findes i menuen Display, i gruppen **Tools** øverst i menuen. I en smal visning skrumper pillen til knappen Display alene, og dens menu viser værktøjslinjens knapper som rækker. Den forbliver synlig ned til en visning, der er 128 punkter bred og 260 punkter høj; under dette viser visningen ingen pille og intet visningskompas.
- **Measure features** (en række i gruppen **Look at** i menuen Display, tasten **I** eller **Measure** i Search commands) åbner panelet **Measure**. Rækken har et flueben, mens værktøjet er aktivt; vælg den, eller tryk på **I** igen for at lukke værktøjet. Klik på en flade, en kant eller et punkt på en maskindel, en emneholder eller materialet: Ét valg aflæser dets feature (en flades højde, areal og normal, et huls diameter og dybde, en kants længde, et punkts X Y Z), og et andet valg tilføjer dX, dY, dZ, den direkte afstand og, for to parallelle plane flader, afstanden mellem dem. Aflæsningerne er i den aktive opspændings WCS (standard) eller i World, og de angiver, hvor nøjagtigt modellens gitter er. Måling ændrer intet og tilføjer intet fortrydelsestrin. Via MCP giver `measure` de samme aflæsninger.
- **Tiplinjen** under pillen angiver det aktive input. I hviletilstand viser den musehandlingerne. En berøringsskærmbevægelse viser tryk, rotation med én finger, panorering med to fingre og knibezoom. En bevægelse på en præcisionspegeplade viser panorering og knibezoom. Linjen angiver også kameratilstanden, mens et træk er i gang.
- **Højdeforklaringen** øverst til venstre viser højderne for den åbne operation, hver med sin farve og værdi. En Z-højde vises i visningen som et fladt plan. På en operation med drejeakse vises en højde, der er en radius, som en gennemsigtig cylinder omkring omdrejningsaksen, og dens værdi begynder med "R".
- **Move types-forklaringen** øverst til venstre viser de typer bevægelser i værktøjsbanerne, som visningen viser (Tilspænding, Indstikning, Ilgang), hver med sin banefarve. Den vises, når banerne vises, og på fanen Simulate. Den viger for højdeforklaringen, mens gruppen Heights for en operation er åben, så de to kort aldrig vises samtidig.
- **Retningspile** på en bane er små udfyldte pile i en anden farve (blågrøn i den mørke viewport). Deres størrelse er omtrent den samme på alle zoomniveauer, og en lang bane har én pil for en lang strækning med tilspænding.
- **Visningskompasset** øverst til højre i visningen har seks aksespidser. Klik på en spids for at se langs den akse; klik på den igen for at se fra den modsatte side. **Home** indrammer hele scenen, og et træk på kompasset roterer visningen. Den isometriske visning er knappen **Iso** på værktøjslinjen. En tekst under kompasset angiver den aktive nulpunktforskydning og visningen.
- **Standardvisningen** ser fra operatørsiden, forfra og oppefra (+X, -Y, +Z).
- **WCS page** angiver i hovertekst på en nedtonet kvartomdrejningsknap, hvorfor den er nedtonet. Rækkerne Flip X, Flip Y og Flip Z ligner knapper.

### Udseende og kontrast

Brugerfladen bruger SolidCrafts farvepalet, IBM Plex-skrifttyperne og SolidCrafts kontrastregel: Brødtekst har en kontrast på mindst 4.5:1 og sekundære etiketter mindst 3:1 i de indbyggede temaer. Den åbne operationsfane og de aktiverede primære knapper bruger en mørkere accentfyldfarve, så deres etiketter opfylder den regel. Pillen **Donate** er et almindeligt betjeningselement på programlinjen i linjens egen nuance, så **Generate** forbliver den eneste primære handling. Advarsler, fejl og succesmeddelelser beholder deres egne farver. Vinduer, dialogbokse og menuer har en hårfin kant, mere afrundede hjørner og en skygge, og formularelementerne (afkrydsningsfelter, knapper, rullelister, talfelter) er dem fra brugerfladesættet; et talfelt, som du forlader uden at skrive noget, beholder sin nøjagtige værdi.

Hold musen over en vilkårlig knap på båndet for at læse, hvad den gør. En nedtonet operation forklarer hvorfor i sit værktøjstip, for eksempel "No tool yet - add one (Setup > Tools)" (intet værktøj endnu – tilføj et) eller "No stock yet - set up stock first (Setup > Stock)" (intet materiale endnu – opret først materialet).

Alle tastaturgenveje og musebevægelser til Windows, Linux og macOS findes på siden [Tastatur og mus](@/guide/getting-started/keyboard-and-mouse.md).

### Startsiden

Når du starter CamCraft uden at angive en fil, genåbner programmet det projekt, der var åbent ved den seneste normale afslutning, hvis **Reopen the last project at start** er slået til (Settings > Appearance). Ellers vises startsiden i stedet for panelerne. Siden viser dine seneste projekter med de nyeste først. Klik på et projekt for at åbne det. En projektfil, der ikke længere findes på sin plads, er nedtonet og markeret **(missing)**; hold musen over den for at se, hvor den lå. Siden har også **Open project…**, **New project** og **Back to the project**.

Knappen **Home** på programlinjen viser siden igen når som helst. Tryk på den igen, eller vælg **Back to the project**, for at vende tilbage til dit dokument. Siden lukker af sig selv, når dokumentet ændres, for eksempel når et projekt åbnes. Når du åbner et projekt fra siden, bliver du først spurgt, hvis du har ændringer, der ikke er gemt, som ved enhver åbning af et projekt. Båndet viser versionsnummeret, når der er plads.

### Åbn et eksempelprojekt

En udgivelsespakke leveres med eksempelprojekter i en mappe `examples` ved siden af programmet. Vælg {{ <icon name="file-import" /> }} **Open** i gruppen File på fanen **Setup**, derefter **Open example**, og vælg et projekt. Listen viser projektfilerne (`.cc` og `.camproj`) i den mappe i navnerækkefølge. Hvis mappen ikke indeholder nogen, står der **No example projects** i menupunktet. Menupunktet findes ikke, når mappen mangler, og heller ikke i browserversionen. Når du åbner et eksempel, bliver du først spurgt, hvis du har ændringer, der ikke er gemt, som ved enhver åbning af et projekt.

### Åbn en fil fra kommandolinjen

Den eksekverbare fil til skrivebordet accepterer én fil på kommandolinjen:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

En modelfil importeres; en projektfil åbnes. Der kan angives indstillinger sammen med stien. En ulæselig fil, en ukendt filtype eller flere filstier giver statusmeddelelsen `open refused` og efterlader et tomt projekt. Se [Kommandolinje](@/guide/automate/cli.md#open-a-file-in-the-window) for understøttede filtyper og forskellen fra værktøjet uden brugerflade. En åbning uden brugerflade af et projekt, hvis tilknyttede modelfil er ændret siden sidste gang, der blev gemt, åbner stadig projektet: Den ændrede fil importeres igen, og åbningen regnes ikke som mislykket.

### Det ser du, når du har åbnet et dokument

Når et dokument åbnes, indrammer kameraet den åbnede maskindel og materialet, så rotation af visningen drejer omkring maskindelen og ikke omkring den gamle visnings målpunkt. Tryk på F for at indramme igen når som helst. På en drejebænk lægger viewporten spindelaksen fra venstre mod højre med tværslæden opad (en fræsedrejemaskine, som er en drejebænk med drevne værktøjer, beholder fræsningsvisningen). Dette ændrer kun visningen, ikke nulpunktforskydningen eller det postede program.

### Meddelelser om opdateringer

Skrivebordsprogrammet tjekker GitHub Releases ved opstart, højst én gang pr. 24 timer. Når det finder en nyere version, vises **Update available: vX.Y.Z** på båndet. Vælg den for at åbne udgivelsesnoterne i din browser. Hvis du vil slå tjek ved opstart fra, skal du fjerne markeringen i **Check for updates** i **Settings**.

### Om

**Settings** har en sektion **Om**: hvad CamCraft er, links til vedligeholderen og kodelageret, buildets **Version**, **Build time** og **Source commit**, links til tredjepartsmeddelelserne og CamCraft-licensen samt en liste **Contributors** med offentlige GitHub-logins. Listen er gemt i buildet og kan vises offline; et build uden den oplyser dette. Bots, vedligeholderen og logins på fravalgslisten vises ikke. CamCraft er uafhængigt af Autodesk, som ejer varemærket HSMWorks.

### Temaer og skærmlæsere

Båndet, dets gruppeoverskrifter, operationsfanerne og browsertræet henter deres størrelser og farver fra temaet, så tekst og symboler kan læses tydeligt i både Horizon Day og Teal Night. Browserens rækker, deres øjeknapper og rækkerne i genvejsmenuen har tilgængelighedsetiketter, så en skærmlæser eller en automatiseret test kan navngive dem.

Temalisten på siden **Appearance** i **Settings** har **Dark** og **Light** først og derefter de indbyggede temaer med SolidCrafts udseende, såsom Nord, Gruvbox, Tokyo Night og SolidCraft 95. De korte temalister (**View > Theme** og båndets temaknap) slutter med **More themes…**, som åbner den side. Et tema ændrer vinduerne, menuerne og panelerne; 3D-visningen beholder baggrunden fra Dark eller Light, så værktøjsbaner, bevægelser og advarsler ser ens ud i alle temaer. **Browse…** indlæser en temafil i CamCrafts eget format eller i SolidCrafts temaformat. Et tema, som den aktive farvesynstilstand ikke kan læse, afvises ved valget med en meddelelse, der nævner temaet ved navn ("theme not selected: ..."), og intet ændres.

### Stregbredde og kantudjævning

Åbn **Settings** på programlinjen, og vælg derefter **Graphics** for at indstille, hvordan visningen tegner:

- **Line width** (1, 1.5, 2 eller 3 pt; 1.5 er standard) indstiller bredden af værktøjsbaner, højdeplaner, omrids og akser. Disse streger har altid bløde kanter.
- **Anti-aliasing** (Off, 2x eller 4x; 4x er standard) udjævner kanterne på modeller og råemne. 4x bruger mest grafikhukommelse; skru ned for den på en langsom integreret grafikchip. Et antal, som grafikenheden ikke tilbyder, vises, men kan ikke vælges.

Begge valg gemmes til næste start.

Vinduet **Settings** har en sideliste til venstre og et søgefelt, der finder en indstilling på alle sider. Et valg vises med det samme, men det skrives først, når du klikker på **Apply** eller **OK**. **Cancel** eller Esc fortryder alle ændringer. **Restore page defaults** sætter den åbne side tilbage til standardindstillingerne. Indstillinger indgår ikke i fortrydelseshistorikken.

## Issues-kortet

**Issues card** er vinduet til information og fejl under visningen. Det er et kort i panelværten ligesom de andre, så du kan docke det, folde det sammen og gøre det flydende. Et nyt layout starter med det lukket, og et lukket kort vises som en pille. Dets fanerække har tre faner: **Issues** med antallet af åbne problemer; **Jobs** med antallet af kørende og ventende genereringer; og **Checks**. Kortet åbner på Issues.

### Issues

Fanen Issues har én række for hvert åbent problem. Hver række er et rapportkort: titlen er årsagen i én sætning, undertitlen er ordet for dens niveau (failed, stale, review eller note), og den har én knap til at rette problemet. Fold en række ud for at se detaljerne; **Copy details** kopierer hele årsagen, og årsagen står også i rækkens svævetekst. Kortets knap **Report** åbner vinduet til at rapportere et problem. Knappen **Delete** sletter ingenting: et problem forsvinder, når dets årsag er rettet, og statuslinjen oplyser det. Mislykkede rækker står først, og tallet på fanen tæller alle rækker.

| Årsagen | Knappen | Hvad den gør |
|---|---|---|
| Værktøjet passer ikke til operationen | **Choose tool** | Åbner operationssiden ved rækken Tool (værktøj) |
| Postprocessoren afviser operationen | **Show warnings** | Åbner operationssiden |
| Den seneste generering af operationen mislykkedes (en gemt Failed-tilstand, se [Sådan læser du en afvisning](@/guide/reference/refusals.md)) | **Regenerate** | Genererer operationen igen, ligesom dens knap Generate gør |
| Et **Post refused**-vindue står åbent | **Show refusal** | Bringer det vindue forrest |
| Værktøjsbanen er forældet | **Regenerate** | Genererer operationen igen, ligesom dens knap Generate gør |
| Operationen har advarsler, der skal læses | **Show warnings** | Åbner operationssiden |
| Operationen har kun bemærkninger om indkørsel | **Show warnings** | Åbner operationssiden |
| En opspænding har ingen maskine | **Choose machine** | Åbner siden Machine for den opspænding |

En operation, der aldrig er blevet genereret, har ingen række; browseren viser den som **never**. Rækkerne læser den samme operationstilstand som browseren, båndet Properties og statuslinjen, så de fire er aldrig uenige. Kortet er det eneste sted, der oplyser årsagen til en fejl: en mislykket generering åbner kortet ved dens række, og båndet og browserrækken henviser til den. En afvisningsrække bliver stående, efter at du har redigeret dokumentet, og den tilføjer "The document has changed since." (dokumentet er ændret siden). Rækken forsvinder, når en postprocessering lykkes, når du lukker **Post refused**-vinduet, eller når du åbner eller starter et andet dokument.

### Jobs

Fanen Jobs har én række for den kørende generering: operationen, den tid den har kørt, hvor langt den er (en procent, eller et trin, når generatoren ikke oplyser noget samlet antal), en forløbsbjælke og **Cancel**. Hvert ventende job har også en række med **Cancel**. En rækkes Cancel stopper kun det pågældende job, og køen fortsætter; **Cancel generation** i visningens overlejring stopper stadig det kørende job og tømmer køen. Under dem viser fanen de mislykkede og afviste operationer (hver med teksten "see Issues" (se Issues)), en fejl, som ingen operationstilstand registrerer, med hele årsagen, og de seneste genererede og annullerede afslutninger. Faneetiketten tæller mislykkede og afviste hver for sig, for eksempel "Jobs 0 · 1 failed". En postprocessering, der kører, står i den første række.

### Checks

Fanen Checks har tre rækker: **Collision**, **Machine travel** og **Fixture**. Hver af dem viser bestået, ikke bestået eller ikke kørt. En kontrol består kun, når hver operation har en aktuel værktøjsbane, og intet blev fundet; ellers blev den ikke kørt, og den oplyser hvor mange. Uden maskine blev kontrollerne af vandring og emneholder ikke kørt. Rækken Fixture tæller sine legemer. Hvis den ikke finder nogen kollision og springer et legeme over, viser den **partly checked** og "Not checked: ghost (no geometry to read)." (ikke kontrolleret: ghost (ingen geometri at læse)). En kontrol, der ikke består, vises i faneetiketten ("Checks · 1 failed"). Spærringen ved postprocessering gælder stadig.

### Issues-pillen

Fold kortet sammen eller luk det, så bliver det til **Issues pill** nederst til venstre i visningen. Pillen viser "Issues" og derefter et symbol og antallene som tekst, for eksempel "1 failed · 1 note". Et åbentstående **Post refused**-vindue tælles for sig som "refused", så antallet af "failed" svarer til de mislykkede og afviste operationer i browserpillen. Et enkelt klik på pillen åbner kortet igen. Pillens lukkeknap rydder den ikke ("Issues cannot be cleared" (problemer kan ikke ryddes)): problemerne forsvinder, når deres årsager er rettet.

<a id="a-first-toolpath"></a>

## En første værktøjsbane

1. **Importér en model.** Klik på {{ <icon name="folder-open" /> }} **Model**, og vælg en STL-, OBJ- eller STEP-fil. Hvis et importeret gitter har huller, har modellens side **Repair mesh**, som sammenføjer hjørnepunkter og udfylder huller og rapporterer, hvad den har ændret. Lukkede STL- og OBJ-skaller med indadvendt omløbsretning vendes udad ved import, så de kontroller, der behandler dem som massive legemer, bruger ydersiden af maskindelen. En lukket STEP-skal, der danner et gitter med manglende vægge, kan indlæses som **Incomplete** til visning og opspænding. Dens side nævner hullet; alle operationer på den afvises ved postprocesseringen. Eksportér en fejlfri model igen, eller importér en STL; at hæve facetbudgettet reparerer ikke manglende vægge.
2. **Indstil råemnet.** Klik på {{ <icon name="tree-stock" /> }} **Stock**. Råemnet er en kasse, en cylinder eller en kopi af en model.
3. **Placér nulpunktforskydningen.** Klik på {{ <icon name="tree-wcs" /> }} **Origin** for at indstille det emnekoordinatsystem (WCS), som programmet skrives i.
4. **Tilføj et værktøj.** Klik på {{ <icon name="tools" /> }} **Tools** og derefter på **New tool…**. Udfyld skæreværktøjets type og størrelse, og vælg derefter **Add tool**. Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md) om værktøjsholdere, værktøjsnumre samt import og eksport af `.camtools`-biblioteker.
5. **Tilføj en operation.** Vælg en fra en operationsgruppe, for eksempel {{ <icon name="op-face" /> }} **Face** på fanen **2D**. Dens side åbner med faner: Geometri, Højder, Gennemløb, Tilkørsel / Frakørsel, Tilspænding (og Maskine for nogle få typer). En type viser kun de faner, den har indstillinger til.
6. **Generér.** Klik på {{ <icon name="act-generate" /> }} **Generate** nederst på siden. **Apply** gemmer de redigerede indstillinger uden at generere; **Clear toolpath** fjerner banen, men beholder operationen.
7. **Kontrollér den.** Brug {{ <icon name="act-simulate" /> }} **Simulate** til at afspille programmet mod råemnet, og {{ <icon name="tree-stock" /> }} **Deviate** til at sammenligne det bearbejdede råemne med modellen.
8. Gem projektet (`.cc`) med {{ <icon name="device-floppy" /> }} **Save**, og {{ <icon name="act-post" /> }} [postprocessér](@/guide/check-and-post/posting.md) det.

Flere opgaver: [Almindelige arbejdsgange](@/guide/getting-started/workflows.md).

Komplette første maskindele på hver sin maskine: [Din første routermaskindel](@/guide/getting-started/first-router-part.md) (et routerjob i pladematerialer) og [Din første 4-aksede maskindel](@/guide/getting-started/first-4axis-part.md) (indekseret 3+1-bearbejdning på en Tormach 770MX med en microARC 4). På den samme maskine gennemgår [Dit første kontinuerte 4-aksede program](@/guide/getting-started/first-continuous-4axis-part.md), hvordan et program, der drejer A under tilspændingsbevægelserne, postprocesseres og køres i luften uden at skære.

## Fortryd

Hver ændring af dokumentet er en kommando, så Ctrl+Z og Ctrl+Y (Cmd+Z og Cmd+Y på macOS) går trinvis gennem import, råemne, værktøjer, operationsindstillinger og opspændinger. Temaskift, flytning af visningen, markørens svæven over elementer og simuleringens afspilningsposition indgår ikke i historikken.

Før du importerer en model, skal du læse [Enheder og koordinater](@/guide/reference/units-and-coordinates.md): en STL- eller OBJ-fil har ingen enhed, og en fejl på en faktor 25.4 er let at overse.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

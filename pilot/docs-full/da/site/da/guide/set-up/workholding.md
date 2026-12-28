+++
title = "Emneopspænding og emneholdere"
description = "Maskinskruestikke, plader, tilbehør, centrerpatroner og importerede emneholdere, og hvad kontrollerne gør med dem."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

En emneholder er stål, som maskinen ikke må ramme. CamCraft medtager den i kollisionskontrollen: Spærren ved postprocessering læser emneholderne direkte, så et værktøj eller en holder, der ville ramme en indspændingsbakke på en maskinskruestik eller et spændejern, afvises med angivelse af navnet, før noget postprocesseres. Det er ved at modellere emneopspændingen, at en verificering bliver værd at stole på. En emneholder bliver aldrig bearbejdet; en operation, hvis kilde er en emneholder, afvises.

Alt nedenfor tilføjes på opspændingens {{ <icon name="tree-fixture" /> }} **Fixtures**-knude i browseren (hver opspænding har sine egne), og hver placering eller redigering er ét fortryd-trin. Hver handling har også et MCP-værktøj, som er nævnt under hver type.

## Indbyggede maskinskruestikke

**Add built-in vise…** åbner en dialogboks med en liste over størrelser (bakkebredde) og en liste **5-axis self-centering**. En almindelig maskinskruestik har en fast indspændingsbakke og en bevægelig indspændingsbakke; en selvcentrerende maskinskruestik lukker begge indspændingsbakker mod sin midte, så råemnet sidder centreret. **Place** sætter den på maskinen, tilpasset opspændingens råemne: Dialogboksen viser, hvor maskinskruestikken ender, og hvor langt indspændingsbakkerne åbner, før du placerer den, eller oplyser, at opspændingen endnu ikke har et råemne (den tilbyder **Open the Stock page**). Når **Fit to the stock** er markeret, accepterer **Turn about Z (yaw)** kvarte omdrejninger (`0`, `90`, `180` eller `270` grader), så indspændingsbakkerne spænder på tværs af Y eller X; hvis råemnet er for bredt ved den aktuelle drejning, og en drejning på 90 grader ville passe, nævner afvisningen den drejning.

I maskinskruestikkens række redigerer **Jaw opening** med **Set opening** åbningen, og **Open to stock** lukker den bevægelige indspændingsbakke mod råemnet. MCP: `add_builtin_vise` (med valgfri `turn_deg`, når `fit_to_stock` er sand), `set_vise`.

## Tilbehør

**Add accessory…** tilføjer parallelklodser, en 1-2-3-blok, en trinblok, et spændejern eller en blød indspændingsbakke, som hver genereres ud fra nogle få mål, du kan redigere senere. MCP: `add_accessory`, `set_accessory`.

En blød indspændingsbakke kan tage udgangspunkt i en af ni forudindstillede standardstørrelser: 4 in-bakker på 4 x 2 x 1 og 4 x 1.5 x 1, en 5 in-bakke på 5.2 x 2 x 1, 6 in-bakker på 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 og 6 x 2.5 x 1 samt 8 in-bakker på 8 x 3 x 1 og 8 x 3 x 1.5 (længde x højde x tykkelse, i tommer). Listen er en hjælp, ikke et leverandørkatalog. En indspændingsbakke registrerer også sine boltcentre, sin skrue (almindelig tekst på højst 40 tegn) og sit materiale, `aluminum` eller `steel`. Boltcentrene skal være positive og mindre end bakkebredden. Intet bruger materialet endnu. MCP `add_accessory` tager `preset`; `add_accessory` og `set_accessory` tager `bolt_centres`, `screw` og `material`. Ældre projekter indlæses uændret.

![Indbygget maskinskruestik på seks tommer, der holder råemnet på parallelklodser, med værktøjsbaner til planfræsning og kontur, som går fri af indspændingsbakkerne](../../../images/guide/workholding-vise-toolpath.png)

Den samme dialogboks tilføjer en centrerpatron til drejebænk: en centrerpatron med 3 indspændingsbakker, en centrerpatron med 4 indspændingsbakker eller en spændetangspatron. Når **Fit to the stock** er markeret, lukker centrerpatronen om opspændingens runde råemne med sin forflade ved råemnets underside; feltet er markeret ved åbning, når råemnet er rundt. En centrerpatron med indspændingsbakker har to valg mere:

- **Grip**: **Outside** (indspændingsbakkerne lukker om emnet) eller **Inside (in a bore)** (indspændingsbakkerne åbner ud i emnets boring; gribediameteren er den boring, og indspændingsbakkerne går indad fra den). Et indvendigt greb placeres efter position, fordi råemnet ikke angiver sin boring.
- **Step height** og **Step depth**: trindelte indspændingsbakker. Emnet hviler på trinnet, så forfladen på en tilpasset centrerpatron ligger trinhøjden under råemnet. Lad begge stå på 0 for glatte indspændingsbakker.

## Opspændingsplader og modulære maskinskruestikke

**Add fixture plate…** tilføjer en hulgitterplade (værktøjsplade): størrelse, hullernes deling, offset til første hul og gevind. Positioner i hulgitteret navngives som celler i et regneark. En plades række tilbyder **Add mod vise pair…**: en blok med fast indspændingsbakke og en justerbar blok boltet i valgte gitterhuller, med **Place pair**. **Edit jaw block…** har **Set figures** og **Re-fit to stock**. En importeret plade kan få sit hulgitter registreret. Indbyggede plader tegnes massive (hullerne fyldt ud), hvilket er til den sikre side for kontrollerne. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importerede emneholdere og biblioteket

**Import fixture…** læser et gitter eller en STEP-fil som en emneholder. Trinene for en leverandørmodel (kontrol af enheder, orientering, placering) findes på [siden om leverandørers emneholdere](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** gemmer en emneholder (der spørges, før en post med samme navn erstattes), og **Insert from library…** placerer en gemt emneholder i en anden opspænding eller et andet dokument. MCP: `add_fixture`.

Biblioteksvinduerne viser biblioteksfilen øverst og har deres knapper i et fast felt nederst. **Save fixture to library** har et afkrydsningsfelt for hver emneholder i opspændingen, et valg **Placed by** (**Model origin** eller **Bottom centre**) og en valgfri **Note**. **Insert from library** viser de gemte emneholdere med deres antal facetter og note og tager imod det referencepunkt (X, Y, Z og tre drejninger), hvor emneholderen skal placeres i opspændingen. Spørgsmålene **Replace in the library** og **Delete from the library** åbner oven på vinduet: en sletning ændrer biblioteksfilen og kan ikke fortrydes. Enter besvarer ingen af spørgsmålene; klik på **Replace** eller **Delete**, mens Cancel eller Escape beholder vinduet og kun fjerner spørgsmålet.

Placer en emneholder fra dens række med **Place…** (X, Y, Z og yaw) eller **Locate part…**, som sammenkobler en flade eller et hjørnepunkt på maskindelen med en flade eller et hjørnepunkt på emneholderen (en til tre sammenkoblinger, for eksempel en bund, en indspændingsbakke og et stop). En placering, der sætter maskindelen eller råemnet inde i emneholderen, giver en advarsel, som nævner begge og et punkt nær overlapningen. Det er en advarsel, ikke en afvisning, fordi en maskinskruestik ofte er tegnet lukket om en maskindel med nominelle mål.

## Emneopspænding ved drejning

En centrerpatron er et indbygget tilbehør (ovenfor) eller en importeret emneholder eller en emneholder fra biblioteket. Lad **Fixed (does not turn with the part)** være slået fra for en centrerpatron, som drejer med maskindelen. Slå den til for en pinoldok eller et bord, som står stille, mens en drejeakse drejer maskindelen, og som kontrolleres i maskinens koordinatsystem.

En opspænding til drejebænk eller fræse-drejemaskine (drevne værktøjer) har også **Workholding max rpm** på siden Setups (**Apply rpm** / **Clear rpm**), som er centrerpatronens eller spændetangens maksimalt tilladte omdrejningstal. Grænsen håndhæves på denne måde:

- Konstant skærehastighed (G96) begrænses til det laveste af maskinens, værktøjets og emneopspændingens maksimum.
- En operation med konstant omdrejningstal (G97) over grænsen afvises ved postprocesseringen og bliver aldrig begrænset i stilhed: snittet var planlagt med det omdrejningstal, så det er dig, der skal rette det.
- Drejning af emnet på C-aksen (drevne værktøjer) vurderes ud fra maskinens C-hastighed i forhold til grænsen.

MCP: `set_workholding_max_rpm`.

Legemet på en værktøjsholder til drejebænk vurderes også i forhold til opspændingens emneopspænding: centrerpatronens indspændingsbakker, som drejer med maskindelen, og stål, der står stille, såsom en pinoldok eller en brille. Når en 4. akse, der drejer emnet om X, indekserer, kontrollerer postprocessoren, at det drejende emne går fri af den flade, drejeaksen er boltet fast på, og de faste emneholdere langs den. En kollision afviser postprocesseringen med en meddelelse, der nævner det ramte ved navn, og stillestående stål, som svingkontrollen ikke kan aflæse, nævnes som ikke vurderet.

## Overfræser og plasma

CamCraft har ingen model af vakuumbord eller lamelbord. For en plan plade på en overfræser angiver [Pladeopgave](@/guide/check-and-post/machines.md) pladen, hvor Z-nul er (pladens overside eller offerpladen), hvor langt gennemskæringen må gå ned i offerpladen, og sikkerhedsafstanden til spændejern. Emneholdere er stål, der skal undgås, så en skrue eller et spændejern kan modelleres som en importeret emneholder eller en tilbehørsemneholder, og intet holder pladen for dig.

## Når råemnet ændres

En emneholder tilpasses råemnet én gang. Den flytter sig ikke, når du senere ændrer råemnets størrelse eller placering. Hvis en maskinskruestik, paralleller, en plade, en blok eller en centrerpatron så står fri af råemnet eller inde i det, siger kortet Issues hvilken og hvor meget, og postprocesseringen holdes tilbage. Tryk på **Seat on the stock**, eller **Part hangs here**, hvis intet bærer maskindelen, og bakkerne holder den. Når råemnet er flyttet helt ud af den eneste skruestik eller væk fra den eneste blok, angiver rækken afstanden: tilpas emneholderen til råemnet igen, eller flyt den derhen. En centrerpatron, der ikke kan lukke om det nye råemne, f.eks. om en rektangulær blok, holder også postprocesseringen tilbage: brug en centrerpatron eller et råemne, der passer, eller vis de rigtige bakker med en importeret emneholder. Anlægsfladen på en importeret eller tegnet emneholder kontrolleres ikke her: kontrollér den selv.

## Emneholdere, der står oven på hinanden

På maskinen står en blok eller en maskinskruestik på det, der er under den. Når modellen viser et mellemrum mellem en emneholder under maskindelen og emneholderen under den, sidder den nederste højere på maskinen end i modellen, og et snit kunne nå den. Postprocesseringen holdes så tilbage: "is modelled 2.000 mm over fixture ... and stands on nothing" (den er modelleret over en emneholder og står ikke på noget). **Issues** viser den samme linje. Ret højderne med **Place…**. Hvis mellemrummet også er der på maskinen, så tryk på **Gap is right**. Det svar gælder kun for denne afstand: et andet mellemrum spørger igen. Når et gitter har for mange flader til at blive læst, nævner meddelelsen hver emneholder, der ikke blev vurderet: sammenlign de højder med maskinen, før du bekræfter. Den nederste emneholder står på bordet og kræver intet svar. En stift, en bolt eller en møtrik, der kun hænger i pladen, bærer intet: meddelelsen siger så, at emneholderen "rests only on" den, "which is not shown to stand" (hviler kun på den, og den er ikke vist at stå). Kun en plan, vandret kontakt tæller. En rundstang, en V-blok eller en kile "touches ... on a line or a slope only" (rører kun på en linje eller en skråning) eller viser en afstand, også når dens højde er rigtig: sammenlign den med maskinen, og tryk på **Gap is right**. Et spændejern med luft under sig vurderes ikke. MCP: `confirm_fixture_gap`.

## Anden opspænding

**New setup** med **Carry stock and WCS over** slået til kopierer råemnet og nulpunktforskydningen; placer kopien på ny for at beskrive omspændingen. En opspænding, hvis råemnekilde er det, den tidligere opspænding efterlod, vurderer sine emneholdere i forhold til dette overførte legeme. En indspændingsbakke på en maskinskruestik eller et spændejern, der sidder inde i materiale, som den tidligere opspænding lod stå, afvises: opspændingens emneholder "stands inside the stock carried from" den tidligere opspænding, så flyt emneholderen, eller kontrollér fastspændingen igen.

**Fit to the stock**, **Open to stock** og tilpasningerne af paralleller, centrerpatron og modulmaskinskruestik bruger også dette overførte legeme. Når den første opspænding planfræsede toppen, og den anden vender maskindelen om, står skruestikken under den planfræsede side, og bakkerne lukker om det, der står mellem dem. Hvis en operation i den tidligere opspænding ikke er opdateret, afvises tilpasningen med en meddelelse, der nævner den: generér den først, eller placer skruestikken efter position.

En indbygget maskinskruestik i en sådan opspænding skal stå ved det råemne. Maskindelen skal ligge på skruestikkens bund eller på paralleller, der står på bunden, og begge bakker skal røre den. Hvis ikke, siger kortet Issues, hvad der er galt og hvor meget, Fixture-kontrollen består ikke, og postprocesseringen holdes tilbage. Der er to svar:

- **Seat on the stock** flytter maskinskruestikken med dens paralleller og lukker bakkerne, i ét fortryd-trin. Intet flytter sig, før du trykker på den.
- **Part hangs here** siger, at intet bærer maskindelen, og bakkerne holder den i denne højde, for eksempel fordi du har taget parallellerne ud. Det dækker kun højden. Når råemnet, bakkerne, parallellerne eller maskinskruestikken ændres, spørger CamCraft igen.

En maskindel, der ligger på en plade, en blok eller paralleller uden en maskinskruestik, skal røre en af dem. Et spændejern eller et anslag på pladen ændrer ikke på det. Bunden af lejet i en blød indspændingsbakke tæller også. CamCraft kontrollerer endnu ikke, hvad emneholderne står på: når en skruestik eller en blok står over en plade med et mellemrum, beder postprocesseringen dig om at kontrollere de højder.

Når den tidligere opspænding skar maskindelen fri af sin ramme, holdes kun stykket med maskindelen. Rammen er stadig i opspændingens råemne: giv opspændingen sit eget råemne, hvis du vil spænde dér, hvor rammen stod. Anlægsfladen på en importeret maskinskruestik kontrolleres ikke, og postprocesseringen siger det. Sammenlign modellen med maskinen, og tryk på **I checked the seat**: linjen forsvinder, indtil råemnet, en maskindel eller en emneholder ændres. En rundstang, der ligger, og som der blev taget snit på i en tidligere opspænding, har det samme svar, fordi dens runde sider kun kendes med en nøjagtighed på omkring en halv millimeter. Ved en større afvigelse holdes postprocesseringen tilbage, og meddelelsen angiver afstanden. MCP: `seat_fixture`.

Bløde indspændingsbakker til op 2 er et tilbehør i den anden opspænding. Se [Opspændinger](@/guide/set-up/setups.md).

## Almindelige afvisninger

| Du gjorde | Du ser | Løsning |
|---|---|---|
| Et værktøj eller en værktøjsholder når ind i en emneholder | spærrekontrollens problemlinje `<operation>: <hit>`, som nævner bevægelsen og det ramte stål | flyt emneholderen, eller skift værktøjsbanen eller værktøjet |
| En emneholder kan ikke vurderes (et åbent gitter) | emneholderen vurderes ud fra sin afgrænsningsboks, som fejler til den side, at der meldes kollision | reparer gitteret, eller acceptér boksen |
| Placerede en emneholder inde i maskindelen eller råemnet | advarsel: maskindelen "would sit inside the fixture" (ville sidde inde i emneholderen), eller råemnet "would sink into the fixture" (ville synke ind i emneholderen) | placer den igen, eller sammenkobl den på ny |
| Postprocesseret med en emneholder tegnet inde i maskindelen eller i det uskårne råemne | emneholderen "is drawn inside" maskindelen eller råemnet, med et punkt | placer emneholderen dér, hvor den står på maskinen, eller ret dens størrelse, modellen eller råemnet |
| Emneholder i en senere opspænding tegnet i råemne, som en tidligere opspænding kan have taget snit i | "not checked for steel inside the work", med emneholderen og råemnet | sørg for, at emneholderen står dér, hvor råemnet er fjernet med snit |
| Indspændingsbakke på centrerpatron inde i råemnet i en overført opspænding | emneholderen "stands inside the stock carried from" den tidligere opspænding | flyt emneholderen |
| En emneholder er modelleret over et mellemrum | emneholderen "is modelled N mm over fixture ... and stands on nothing" | ret højderne, eller tryk på **Gap is right** i Issues |
| Maskinskruestik tilpasset, før den tidligere opspænding planfræsede råemnets anlægsside | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** på dens række i Issues |
| Ændrede råemnet, efter at du tilpassede maskinskruestikken | "the stock starts N mm over the parallels" eller "a jaw stands N mm off the stock" | **Seat on the stock** på dens række i Issues |
| Tilpasning i en opspænding, hvis tidligere operationer ikke er opdaterede | det råemne, som den tidligere opspænding efterlader, "is not known" | generér den operation, og tilpas derefter igen |
| G97 over centrerpatronens tilladte omdrejningstal | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (drejer emnet over det maksimum, der gælder for emneopspændingen i opspændingen) | sænk værktøjets omdrejningstal, eller angiv centrerpatronens reelle grænse |
| Drejning med C-aksen over den tilladte grænse, eller ingen C-hastighed angivet | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (drejer emnet på C-aksen over opspændingens maksimum for emneopspændingen) eller "the machine states no C rate" (maskinen angiver ingen C-hastighed) | angiv centrerpatronens reelle grænse eller maskinens C-hastighed |
| Redigerede åbningen på en importeret emneholder | "is not a built-in vise (an imported fixture has a fixed shape)" (er ikke en indbygget maskinskruestik; en importeret emneholder har en fast form) | modellér den åbning, du vil bruge, eller brug en indbygget maskinskruestik |
| En grænse under 1 rpm eller over det øvre loft | "a workholding maximum must be at least 1 rpm" (et maksimum for emneopspænding skal være mindst en omdrejning pr. minut) | indtast en reel grænseværdi |

## Udeladt

Pinoldokspidser og udfræsning af bløde indspændingsbakker har ingen egen model i CamCraft. Et udhæng, der er kortere end dybden på en maskinskruestik, viser sig kun ved, at værktøjsholderen eller værktøjet rammer indspændingsbakken, ikke som en selvstændig meddelelse.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

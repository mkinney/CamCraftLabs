+++
title = "Verktøy og verktøybiblioteker"
description = "Opprett verktøy, angi holdere og verktøynummer, og utveksle CamCraft-verktøybiblioteker."
weight = 3
aliases = ["guide/tools/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

<a id="create-and-edit-a-tool"></a>

## Opprette og redigere et verktøy

Åpne {{ <icon name="tools" /> }} **Tools** til venstre på båndet. Velg **New...**, deretter **New tool…**, gi verktøyet et unikt navn, og velg typen. Angi verdiene for skjæredel, skjær, skaft, holder, turtall og mating. Velg **Add tool** for å lagre det.

**Tools** åpner det separate vinduet **Tool library**, ikke et forankret panel. Du kan la det stå åpent ved siden av visningsvinduet mens Properties viser noe annet. Den gamle forankrede fanen Tool library er borte. **View > Tool library…** åpner også vinduet. På **Cutting tools** velger du **Document** for jobbens verktøy eller **Catalog** for innebygde verktøy. Filtrene for verktøytype og navn gjelder for begge kildene. **My library** viser dine egne verktøykomponenter (se [Verktøykomponenter og stabler](#tool-components-and-stacks)).

Vinduet har ett toppfelt og ett bunnfelt på hver side. Toppfeltet har veien tilbake, navnet på siden og fanene **Cutting tools** og **Holders**. Bunnfeltet viser et hint og knappene for siden: **Close** i en liste, eller **Duplicate**, **More**, **Revert** og **Apply** på et åpent verktøy. Et nytt verktøy har **Cancel** og **Add tool** der.

**Duplicate** er deaktivert så lenge redigeringsvinduet har et utkast som du ikke har brukt: verktøyfeltene, et holdervalg eller en Custom-holderkontur, en importert eller omplassert kropp, eller en komponentstabel som er forskjellig fra den lagrede. Teksten som vises når du holder pekeren over knappen, navngir hvert utkast med endringer som ikke er brukt. **Apply** tar alle i bruk. Et klikk på den deaktiverte knappen gjør ingenting og beholder utkastet. Etter at du har brukt utkastet, virker Duplicate igjen. **Export…** og **Save to My tools** under **More** venter av samme grunn: de skriver det lagrede verktøyet, ikke verdiene du har skrevet inn.

Verktøylisten har én overskriftsrad med ett søkefelt, **Search tools**. Søket leser navn, type, diameter, holder, verktøynummer, delenummer og leverandør. Overskriften viser "N of M tools". Feltet til venstre viser hver verktøykategori. Listen har en **Recipes**-kolonne og en **in document**-kolonne.

Klikk på en kolonneoverskrift for å sortere listen: det første klikket sorterer A til Z, det neste Z til A, og det tredje går tilbake til den oppførte rekkefølgen. Overskriftene fra **T** til **Recipes** sorterer; tegningskolonnen og merkekolonnene gjør det ikke. Sorteringen endrer bare visningen: den endrer ingen verktøy og legger ingenting til i Undo.

I Document-listen viser **Holder**-kolonnen hvilken holder et verktøy har:

| Holder | Verktøyet har | Målelengde |
|---|---|---|
| Et navn, for eksempel "BT40 ER32 x 115" | en holder fra biblioteket | målelengden pluss utstikket |
| **Drawn** | en tegnet holderprofil | **Unknown** |
| **Body** og et filnavn | en importert kropp | **Unknown**, eller en strek for en dreiebenkkropp |
| **Assembly** | en komponentstabel | en strek: åpne verktøyet for å se stabelen |
| **No holder** | ingen holder | en strek |

En tegnet profil og en importert kropp oppgir ingen målelengde, og CamCraft gjetter ikke en ut fra konturen. Hold pekeren over Holder-cellen for å se hva kollisjonskontrollene bruker. For et verktøy for fresing med **No holder** bruker de holdersylinderen fra verktøyets dimensjoner, og teksten oppgir størrelsen.

Vil du endre et verktøy i dokumentet i dette vinduet, velger du det i listen Document og velger **Edit...**. Verktøyet tar hele vinduet, med tegningen ved siden av feltene; **‹ List** går tilbake til listen. Feltene står i seksjonene **Tool**, **Geometry**, **Holder**, **Cutting data** og **Details** (materialgruppen og katalogopplysningene). Endre feltene og velg **Apply**: tallene, holderen og navnet er ett angretrinn. Hvis en av dem avvises, lagres ingenting, og hver inntastet verdi blir stående. Når du går ut av verktøyet med **‹ List**, en annen side eller **Close**, tas endringene dine også i bruk. **Revert** forkaster dem. Vinduet har sitt eget utkast; det du skriver der, overskriver ikke et separat utkast i Properties. Å velge et verktøy i vinduet flytter ikke Properties til et annet verktøy.

Et åpent verktøy viser navnet, verktøynummeret, skjærene, skruelinjevinkelen, verktøymaterialet og om verktøyet er senterskjærende. Det viser også utstikket og målelengden som følger av det. En kontroll av spennområdet forteller deg når skaftet er utenfor spennområdet til holderen. Utstikket følger lengden av verktøyet utenfor holderen (skjær og skaft til sammen) til du skriver inn ditt eget mål. Det kan aldri være lengre enn den lengden: siden sier fra når et kortere verktøy reduserer det. Standardvisningen er en sidetegning av verktøyet i målestokk.

Når du legger til et verktøy på en maskin med reserverte lommer, viser vinduet det samme neste verktøynummeret som **Add tool** gir. En maskin der alle touch-probe-lommene er i bruk, får en avvisning som sier hva du skal gjøre. Hvis verktøyets turtall er utenfor spindelens område på den monterte maskinen, advarer vinduet og MCP-verktøyet `add_tool` straks. Maskinkontrollen navngir løsningen: rediger verktøyets turtall, eller bruk skjæredata.

Du kan fortsatt velge et dokumentverktøy i browserpanelet i CamCraft for å redigere innstillingene i Properties. **Edit tool shape** åpner det eksisterende formvinduet; hvis Properties viser et annet verktøy, går det først til dette verktøyet for redigering av formen. Redigeringer og importer legges i angrehistorikken. En geometriendring kan gjøre operasjonene som bruker verktøyet, utdaterte. Generer disse operasjonene på nytt før postprosessering.

Kilden **Catalog** i vinduet Tool library tilbyr innebygde verktøy. Velg **Add** ved siden av en tilgjengelig oppføring for å kopiere den inn i dokumentet. Kopien kan deretter redigeres. Seksjonen **Details** i redigeringsvinduet lagrer materialgruppen, delenummeret, leverandøren, belegget og merknadene; skruelinjevinkelen ligger i seksjonen **Geometry**. De følger med verktøyet i et prosjekt og i et bibliotek. Import sammenligner verktøy etter navn, ikke etter delenummer.

En gjengetapp lagrer gjengeretningen sin. Redigeringsvinduet for gjengetapper har en avmerkingsboks **Left-hand tap**. Hjelpeteksten på raden sier at en postprosessor som ikke deklarerer `leftHandTapping`, avviser denne gjengetappen ved postprosessering. Eldre verktøy er høyregjengede. Haas-postprosessoren skriver en venstregjenget stiv gjenging som G74 under M04. Ingen av de andre innebygde postprosessorene skriver en syklus for venstregjenging, så CamCraft avviser en venstregjenget gjengetapp på dem ved postprosessering, før noen NC-fil skrives. Meldingen navngir operasjonen: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Utdata for høyregjenger er uendret. Gjengeretningen følger med verktøyet i prosjekter, verktøybiblioteker og angring.

En fres lagrer også skjæreretningen sin. Hver verktøytype som roterer med en spindel, har en rad **Left-hand cutter (M4)**. En venstreskjærende fres postprosesseres med `M4`. En postprosessor som ikke kan reversere spindelen, avviser en venstreskjærende fres med en melding som navngir fresen, både ved oppretting og ved postprosessering. En endring av skjæreretningen gjør operasjonene som bruker verktøyet, utdaterte. Et prosjekt med en venstreskjærende fres krever prosjektfilversjon 83 eller nyere.

Velg **Edit tool shape** for å åpne `Tool shape: <name>`. Holderbiblioteket kommer først, etterfulgt av fanene **Body** og **Profile**. Importerte kropper og tegnede profiler redigeres der; Properties beholder verktøyets innstillinger. **Close** lukker formvinduet og beholder verktøyet.

Forhåndsvisningen fra siden tegner holderbåndene som kollisjonskontrollen bruker. For en standardholder fra maskinen som du ikke har endret, tar den med den forsiktige minstegrensen fra parametersylinderen som kontrollene bruker. 3D-visningen av kroppen vises mens en Pick-knapp er aktivert for valg av spiss eller akse.

3D-forhåndsvisningen i vinduet Tool library tegner skruelinjeformede sponspor på hvert verktøy med en skjærende del: endefresen, kulefresen og hjørneradiusfresen, den koniske fresen (fasefresen), kilesporfresen, T-notfresen, svalehalefresen og lollipop-fresen, formfresen, gjengefresene, spiralboret og gjengetappen. Antall skjær og skruelinjevinkelen hentes fra verktøyet. Dreieverktøy, touch-proben, elektroden og stråle- og trådverktøyene beholder en enkel rotasjonsmodell. Sponsporene er bare en illustrasjon: kontrollene for kollisjon, overskjæring og verifisering, simuleringen og verktøybanene bruker fortsatt hele rotasjonsomhylningen til verktøyet. Et tema fargelegger holderen, skaftet og sponsporene med nøklene `tool_model_holder`, `tool_model_shank` og `tool_model_flute`.

En **Waterjet nozzle** er en verktøytype for vannskjæremaskiner (se [Maskintyper](@/guide/check-and-post/machines.md)).

**T-notfreser, kilesporfreser og svalehalefreser** skjærer et undersnitt, med en [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut)-operasjon (undersnitt i not). Diameteren er hodets, skjærlengden er hodets høyde, og skaftdiameteren og skaftlengden er halsens. En svalehalefres har også en **Flank angle**, vinkelen mellom bunnflaten og sideflaten, og en **Corner radius**, radiusen på hjørnet ved spissen. Hodet er bredest ved ekvator på dette hjørnet, én hjørneradius over spissen; en hjørneradius på 0 er et skarpt hjørne. Undersnittgeometrien, kontrollene mot overskjæring og emnesimuleringen leser hjørneradiusen, og redigeringsvinduet for verktøy viser den.

En **Lollipop cutter** har et kulehode på en smalere hals. Diameteren er kulens. Skjærlengden angir hvor halsen går ut fra kulen, ikke kulens høyde: kulen fortsetter opp til én diameter over spissen. En 10 mm kule med en 4 mm hals godtar en skjærlengde fra 5 mm til omtrent 9.583 mm; en skjærlengde på 10 mm avvises. Skaftdiameteren og skaftlengden er halsens, og den oppgitte fresen må omfatte hele kulen. Kontrollene mot overskjæring og emnesimuleringen vurderer hele kulen.

**Centre cutting** angir om fresen kan stikke ned i materiale. Still det inn etter spesifikasjonen til det virkelige verktøyet. Verktøy for dreiing har også innstillinger for orientering eller innmålt hjørne. Disse beskriver punktet som er målt inn på maskinen; se [Dreiing](@/guide/operations/operations-turning.md).

### Dreieverktøy i katalogen

De fem dreieverktøyene i den innebygde katalogen (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` og `TD-1732-60`) oppgir hardmetall som verktøymateriale, så forslagene til skjæredata gir svar for dem. `TN-1600-0R8` starter på 2500 rpm, som er innenfor spindelgrensen til Tormach 15L Slant-PRO, så en første Facing-operasjon (plandreiing) på den maskinen kan postprosesseres.

## Skjæredata for tre og plast

På fanen **Feeds** i en operasjon åpner du **Cutting data** og velger **Workpiece material**. Valgene omfatter **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** og **HDPE**. Listen har også metallet **Copper (C11000)**, med egne rader for skjæredata. Oppgi også verktøyets **Tool material** og **Flutes**. Forslaget viser skjærehastighet, mating per tann, spindelturtall i rpm og mating. **Apply suggestion** skriver inn spindelverdien og matingen som én endring som kan angres; bruk eller tilbakestill først eventuelle andre redigeringer på operasjonssiden.

For eksempel, for en lomme i kryssfiner med en endefres av hardmetall velger du Plywood, Carbide og fresens faktiske antall skjær. Les det foreslåtte turtallet i rpm, matingen og eventuelle merknader om maskingrenser før du bruker forslaget. Materialtabellene for router bruker fresediameteren til å velge mating per tann. En spindelgrense endrer det foreslåtte turtallet og beregner matingen på nytt ved dette turtallet for å beholde matingen per tann; avlesningen sier fra når det skjer. Dette er forslag til startverdier: kontroller dem mot spesifikasjonene for fresen og maskinen.

Et manglende materiale, verktøymateriale eller antall skjær gir **No suggestion** med begrunnelsen. Oppgi verdien som nevnes; CamCraft gjetter den ikke. Gruppen **Cutting data** i redigeringsvinduet for verktøy har også **Add material row** for å lagre egne verdier for rpm og mating for hvert materiale. **Apply** lagrer disse radene. Et gjentatt materiale eller en rpm eller mating som ikke er positiv, avvises med en melding som navngir verktøyet. Radene og materialvalget følger med prosjektet.

## Recipes (oppskrifter)

I vinduet Tool library inneholder seksjonen **Cutting data** for et åpent verktøy én oppskrift for hvert arbeidsmateriale. En oppskrift er verktøyets turtall og mating for dette materialet. Seksjonen forklarer dette øverst. Raden for emnematerialet har en stjerne. Hver rad viser også skjærehastigheten og matingen per tann som følger av turtallet og matingen.

- **Add material…** legger til en rad for et materiale som verktøyet ikke har noen rad for.
- **Suggest feeds and speeds** fyller ut en rad fra tabellene med skjæredata.
- **Copy recipes from tool…** kopierer radene fra et annet verktøy.

Velg **Apply** for å beholde radene. Kontroller hver foreslåtte verdi mot spesifikasjonene for fresen og maskinen.

<a id="holders-and-profiles"></a>

## Holdere og profiler

Et verktøy for fresing uten egendefinert kropp bruker holdersylinderen som er angitt med diameter og lengde. Fanen **Profile** i redigeringsvinduet tilbyr **Draw holder** og **Draw cutter**. En egendefinert holderprofil er en tabell med aksiale posisjoner, radier og valgfrie bueradier. Velg **Apply profile** for å lagre den. **Draw cutter** redigerer omrisset av fresen, halsen og skaftet; velg **Apply cutter** for å lagre dette omrisset.

**Holder library** under holderprofilen tilbyr innebygde BT30-, BT40-, CAT40- og Tormach TTS-holdere og holdere med sylindrisk skaft. Velg **Library holder**, angi referanselengden og utstikket, og velg **Apply holder**. Referanselengden går fra spindelens referanselinje til holderens nese. Utstikket går fra verktøyspissen til holderens nese. Velgeren kontrollerer at verktøyskaftet passer i den valgte klemmen. Verktøyet lagrer den valgte holderen med navnet i biblioteket, og Properties viser holderdiameteren og holderlengden for denne oppføringen. Profiltabellen viser omrisset. Hvis du redigerer et punkt og velger **Apply profile**, blir holderen en egendefinert profil.

Bibliotekholderen er en referanse: oppføringens navn, referanselengden og utstikket følger med verktøyet. En korrigert oppføring i biblioteket når derfor ut til verktøy som viser til den ved navn. En ukjent oppføring eller en ugyldig pasning avvises med en melding som navngir den; CamCraft bytter den ikke ut med en annen holder. Hvis du bruker et uendret omriss, beholdes referansen. Hvis du redigerer et punkt, blir holderen egendefinert.

**Filendring som bryter kompatibiliteten:** holderreferanser krever prosjektformat versjon 70 eller nyere, og `.camtools` versjon 4 eller nyere. Eldre programversjoner som bare støtter prosjektversjon 69 eller verktøybibliotekversjon 3, avviser disse nyere filene. En eldre tegnet kopi lastes inn som en egendefinert profil med samme omriss. En eldre holdersylinder beholder sine egne dimensjoner; ingen av dem konverteres i det stille til en bibliotekreferanse.

Holderbiblioteket har nå flere koniske fester og holdere:

- HSK-A63-, HSK-F63-, HSK-E40-, HSK-E32-, HSK-A100-, HSK-A80-, HSK-A125-, HSK-A50-, HSK-A40-, HSK-E25-, SK30-, SK40- og ISO30-holdere for router, hver med ER-spennhylsechucker og Weldon-holdere med sidelåsing. Hvert konisk HSK-feste er også et spindelfeste som en maskinfil kan navngi.
- BT50- og CAT50-holdere med ER- og Weldon-nese.
- SK50-holdere (ER16 til ER50, Weldon) og ER50-hylsechucker på de koniske festene BT40, CAT40, SK40, BT50, CAT50 og SK50.
- DIN 69882-8-krympechucker på hvert konisk feste unntatt TTS, HSK-A125 og HSK-E25. Velgeren samler dem i én "<taper> Shrink"-oppføring, for eksempel "HSK-A100 Shrink".
- Hydrauliske ekspansjonschucker på HSK-A63, for boringer fra 6 til 32 mm. Velgeren viser én rad, "HSK-A63 Hydraulic". Kroppen tegnes som én rett sylinder som er bredere enn den virkelige chucken, slik at sjekken feiler til den sikre siden.
- Innebygde ER-spennhylser fra ER11 til ER40. En innebygd ER-chuck, en spennhylse og et innebygd heltverktøy utgjør en verktøystabel.

Fanen **Holders** i vinduet for verktøybiblioteket åpner siden **Holders**. Søkefeltet på siden, **Search taper, clamp, size or name**, søker i det koniske festet, spennsystemet, en størrelse og navnet. Holderne i biblioteket står i én sammenleggbar seksjon for hvert konisk feste; dine egne holdere står i en egen liste. Klikk på en holder, eller trykk Enter eller mellomromstasten på raden som har fokus, for å se opplysningene om den og verktøyene som bruker den. En innebygd holder kan ikke redigeres. Velg **Copy as user holder** for å lage en holder som du kan redigere. En brukerholder åpnes i et skjema: konisk feste, spennsystem, spennområde, målelengde og diametre. En tegning viser spindelnesen og hvilke skaftstørrelser holderen tar. **Apply** oppdaterer hvert verktøy som bruker holderen, i ett angretrinn. CamCraft avviser en redigering som bryter pasningen til et verktøy, og nevner verktøyet ved navn.

I skjemaet er **Body diameter** det bredeste stålet på kroppen under flensen. Bare en krympeholder kan redigere den: en ER- eller Weldon-kropp er like bred som nesen, så der redigerer du **Nose diameter**. **Largest diameter** er skrivebeskyttet og viser verdien fra tegningen: flensen eller kroppen, den som er bredest. En krympeholder der flensen dekker kroppen, kan ikke leses tilbake med en kropp som er mindre enn stålet: skjemaet og MCP-verktøyet `edit_user_holder` avviser den og nevner den ved navn, eller holderen åpnes i komponentredigereren.

**Export…** skriver brukerholderne i dokumentet til en holderfil (`.camcomponents`). **Import…** leser en slik fil og legger til holderne i den som brukerholdere i dokumentet, i ett angretrinn. MCP-verktøyene `export_holders` og `import_holders` gjør det samme.

Skjemaet for en brukerholder kan også redigere omrisset punkt for punkt. **Edit outline…** åpner rutenettet **Outline points**: én rad for hvert punkt, med **Height** og **Radius** i mm, og en søppelbøtte for å fjerne det. **Add point** legger til en rad, og **Cancel outline** forkaster redigeringen. Hver celle tar en lengde fra 0 til 1000 mm; en verdi som ikke er en lengde, eller som er utenfor dette området, avvises med en melding som nevner cellen (for eksempel "Point 3 radius must be from 0 to 1000 mm") og endrer ingenting. De to punktene på aksen, og ethvert punkt som ville etterlate færre enn tre hvis det ble fjernet, har ingen søppelbøtte. **Apply outline** tar også med en verdi som du fortsatt holder på å skrive; det er ett angretrinn og oppdaterer hvert verktøy som bruker holderen. **Import model (STEP)…** henter omrisset fra en `.step`- eller `.stp`-fil. For en holder som spenner fast (en ER-spennhylse, en Weldon-boring eller en krympeboring) må omrisset dekke holderen fra neseflaten opp til målelinjen, og over hele dette spennet må radiusen være større enn radiusen til det største skaftet holderen spenner. Et omriss eller en STEP-kropp som ligger innenfor boringen den spenner i, avvises med en melding som nevner den, med høyden og radiusen, og ingenting tas i bruk. Begge knappene er deaktivert mens feltene har endringer som ikke er tatt i bruk.

Kontroller dimensjonene mot den virkelige sammenstillingen. En oppføring i biblioteket måler ikke holderen som er montert på maskinen din.

<a id="imported-and-modular-tool-bodies"></a>

## Importerte og modulære verktøykropper

Legg til verktøyet før du importerer en kropp. Under **Body** velger du **Import body…** og velger en STEP-, STL- eller OBJ-modell av en holder eller sammenstilling. For et spindelverktøy angir du **Tool axis (model direction, tip to spindle)** og **Tip offset (model origin above the tip)**. **Pick tip** og **Pick axis** kan plassere disse fra forhåndsvisningen. Velg **Apply body** for å lagre plasseringen. Rotering av visningen, zooming og punktvalg endrer forhåndsvisningen til plasseringen tas i bruk.

En holder for dreiing bruker radial retning og spindelretningen, og et spisspunkt i koordinatsystemet for dreiing. En borestang kan velge sitt eget kroppskoordinatsystem. Kontroller forhåndsvisningen og eventuelle innstillinger for vendeskjærsoner før du tar kroppen i bruk.

En importert kropp kan inneholde flere modulære stykker. Seksjonen **Assembly** viser hvert stykke og de navngitte koordinatsystemene i det. Velg **Attach piece…** for å legge til en STEP-, STL- eller OBJ-adapter eller spennenhet. Tomme **Target CSYS**- og **Piece CSYS**-felt ber om en automatisk sammenkobling mellom et entydig ISO 13399-par av `MCS` og `CSW`. For å løse en tvetydig sammenkobling velger du **Target piece** og skriver inn de to navnene på koordinatsystemene. Stykkelisten bruker indekser som begynner på null. **Remove** fjerner ett stykke som en endring som kan angres; den kan ikke fjerne det siste stykket.

STL og OBJ inneholder ikke navngitte STEP-koordinatsystemer. Hvis den automatiske sammenstillingen ikke har egnede koordinatsystemer, bruker du egnede STEP-modeller med navn eller de eksplisitte plasseringsvalgene som er tilgjengelige gjennom [MCP](@/guide/automate/mcp.md). CamCraft avviser manglende eller tvetydige sammenkoblinger i stedet for å gjette. Den kombinerte kroppen lagres med prosjektet og verktøybiblioteket.

**Clear body** fjerner en kropp som er tatt i bruk. Et verktøy for fresing går da tilbake til holdersylinderen. Et verktøy for dreiing uten kropp har ingen holder som blir vurdert. Les advarslene for operasjonen og [avvisningene](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Verktøykomponenter og stabler

Et verktøy kan bygges av komponenter: for eksempel en holder, en spennhylse og en freserkropp, eller en dreiebenkholder og et vendeskjær. Listen over komponentene som bygger opp et verktøy, er komponentstabelen til verktøyet. Dokumentet har en tabell over delte komponenter. En redigering av én komponent oppdaterer hvert verktøy som bruker den, i ett angretrinn, og operasjonene til disse verktøyene blir Stale. CamCraft avviser sletting av en komponent som et verktøy bruker, og en stabel der delene ikke har pasning med hverandre, og meldingen nevner det ved navn.

CamCraft leser ISO 1832-koder for vendeskjær og ISO 5608-koder for holdere. Programmet kontrollerer at et vendeskjær har pasning i setet på en holder, og at et skaft har pasning i en kobling. Hvert avvik har en navngitt årsak.

I vinduet for verktøybiblioteket:

- Fanen **Tool** viser **Component stack** for verktøyet. **Apply stack** tar den i bruk som ett angretrinn. **Detach to standalone tool** beholder verktøyet uten koblingene til komponentene.
- Stabelen viser målelengden, skjærediameteren og hjørneradiusen for hele stabelen. **Swap** setter inn en del med riktig pasning i stedet for én del, i ett angretrinn.
- Kilden **My library** viser komponentbiblioteket ditt og komponenttabellen i dokumentet. **Show compatible parts** viser bare delene som har pasning med den valgte delen.
- Komponentredigereren redigerer navnet, vendeskjærkoden og holderens målelengde. **Apply** i redigereren oppdaterer hvert verktøy som er bygget med delen, i ett angretrinn.

Planfresingsfreser og endefreser med vendeskjær i flere seter henter hele verktøyoppføringen fra komponentene i dokumentet: skjærespor, sporlengde, senterskjæring, verktøymateriale og rader med skjæredata. Én redigering av det delte vendeskjæret oppdaterer hvert slikt verktøy.

En borestang i en VDI-hylse med rund boring eller Weldon-boring bygger også et verktøy for dreiing. Stabelen sitter på den aksiale stasjonen, orienteringen utledes av høyre- eller venstreutførelsen til setet og vendeskjæret, og stangen hviler mot anslaget i boringen som hylsen angir, eller står med sitt angitte utstikk. Utstikket er verdien **Stick-out** i raden for stangen: avstanden fra neseflaten på boringen til skjærepunktet. Det virker også i en gjennomgående boring uten anslag; et angitt anslag begrenser da bare hvor dypt stangen kan gå. Et angitt utstikk går foran anslaget i boringen, og en adapter i en boring kan også angi et utstikk. Verdiene for stabelen viser utstikket og forholdet mellom utstikket og diameteren på stangen. Båndene for sikkerhetsavstand leses på kroppene til hele stabelen, hylse og stang sammen, med stangen i sitt angitte utstikk. Et utstikk som er 0 eller mindre, som ikke etterlater noe skaft i boringen, eller som skyver skaftet forbi anslaget i boringen, avvises med en melding som nevner det. En boring som ikke går langs aksen til hylsen, en VDI-blokk, og en stabel der én komponent har en dreiebenkkropp og en annen ikke har noen, avvises med en melding som nevner dem; se [Lese en avvisning](@/guide/reference/refusals.md).

CamCraft advarer også, uten å blokkere noe, når en stang eller adapter i en rund boring eller Weldon-boring stikker ut mer enn 4 x skaftdiameteren (D), eller når mindre enn 3 x D av skaftet er spent fast i boringen. Dette er de anbefalte grensene som CamCraft oppgir for en borestang av stål. Stabelen viser advarselen (for eksempel "overhang 4.6 x D exceeds 4 x D"), og MCP-svaret fra `get_tool_assembly` gir en `warnings`-liste på det setet. Et skaft uten kjent diameter får ingen advarsel. Kontroller de faktiske grensene fra produsenten av borestangen din.

Et verktøy for dreiing kan bygges av en dreieholder eller borestang og et vendeskjær. **Component stack** tilbyr dreieholderne og vendeskjærene som passer til dem. Den viser neseradiusen, orienteringen og den innskrevne sirkelen. Stabelen gir spisspunktet i nesesenteret, orienteringen (1 til 8), neseradiusen og én kropp for sikkerhetsavstand for hele stabelen. En redigering av vendeskjæret oppdaterer hvert verktøy som bruker det.

Prosjektet lagrer komponenttabellen sin og komponentstabelen til hvert verktøy (prosjektfilversjon 84). Dine egne komponenter ligger i brukerens komponentbibliotek, `components.camcomponents`, ved siden av de innebygde verktøyholderne og startverktøyene. **Save to My library** legger en komponent til i det. En endring i biblioteket kommer inn i et prosjekt bare når du velger **Sync from library**, som er ett angretrinn. Å åpne et prosjekt tar aldri i bruk en endring i biblioteket av seg selv.

Komponentbiblioteket lagrer også opplysningene om en komponent som verktøy for fresing, og kjøredataene for et vendeskjær, som valgfrie oppføringer. **Sync from library** kopierer verdiene som biblioteksoppføringen oppgir, inn i dokumentet, gjennom den samme komponentredigeringen og i ett angretrinn sammen med verktøyene som avhenger av den. Når en eldre biblioteksoppføring utelater et felt, beholdes dokumentets verdi. Biblioteket avviser fortsatt en dreiebenkkropp og en gitternettoppføring.

**My library** viser "My library is empty" og oppgir filbanen der den første lagringen vil opprette filen, helt til den filen finnes. **Change location…** på den linjen åpner en mappevelger og flytter **My library** til en mappe du velger; **Default location** går tilbake. Valget beholdes etter omstart. CamCraft kontrollerer den nye mappen først: en relativ bane, en manglende mappe eller en bibliotekfil der som ikke kan leses, avvises med "My library location not changed: ...", og det gamle stedet beholdes. En ny mappe uten bibliotekfil får en kopi av dine egne oppføringer; den gamle filen blir ikke rørt.

**Body from file…** i komponentredigereren setter kroppen til en komponent fra en STEP-, STL- eller OBJ-fil, som ett angretrinn der hvert verktøy som er bygget av komponenten, utledes på nytt. Velg hvordan kroppen skal vurderes, Spindle (spindel) eller Lathe (dreiebenk). En STEP-fil har med seg sine egne ISO 13399-koordinatsystemer; for en STL- eller OBJ-fil tar gruppen **Mesh body** et navn, et origo, en Z-akse og en X-akse for hvert koordinatsystem (**Add frame**, **Remove frame**). Gruppen viser det lagrede filnavnet og koordinatsystemene som skrivebeskyttet tekst. En avvisning vises på feillinjen i redigereren med prefikset "mesh body not set:" (gitternettkroppen er ikke satt). En redigering av kroppen for hånd fjerner oppføringen av filen. I nettleserversjonen er knappen deaktivert, slik **Attach piece…** er.

Agenter bruker de samme kommandoene gjennom `list_tool_components` og de andre verktøyene i [MCP](@/guide/automate/mcp.md).

## Oppskrifter for plasmabrenner

En plasmabrenner kan ha oppskrifter med skjæredata for et materiale og en nøyaktig platetykkelse. En oppskrift lagrer matehastighet for snittet, snittbredde og valgfrie data for gjennomslag og høyde. Prosjekter, verktøybibliotek og verktøydefinisjoner i MCP bevarer disse radene. Verktøysiden bevarer dem, men viser dem ikke som vanlige materialrader og har ennå ikke noen redigerer for oppskrifter.

Den lagrede oppskriften endrer ennå ikke operasjonen eller det postprosesserte programmet. Se [Lagrede brenneroppskrifter](@/guide/operations/operations-plasma.md#stored-torch-recipes) for feltene, valideringen og dagens begrensninger.

## Import og eksport

**Export library…** skriver alle dokumentverktøy til en `.camtools`-fil, en `.csv`-verktøytabell for Tormach PathPilot eller et `.TCM`-bibliotek for Hurco WinMax (velges med lagringsfilteret eller filtypen). Hvis det valgte filnavnet ikke har noen filtype, legger CamCraft til `.camtools`. CamCrafts eget format er JSON med `format: "camcraft-tools"`, en `version`, `units: "mm"` og en `tools`-matrise med `{name, definition}`-oppføringer. Eksporten velger versjonen som de lagrede verktøydataene krever; et bibliotek med referanser til verktøyholdere krever minst versjon 4. Et bibliotek med en venstreskjærende fres krever versjon 7. Versjon 8 inneholder verktøykomponenter og verktøystabler. Importen legger til verktøykomponentene i det samme angretrinnet og gjenbruker en komponent med samme innhold. Den avviser en annen komponent med samme id. Lengder i `.camtools` forblir i millimeter, selv når visningen bruker tommer. Styringens verktøynumre hører til dokumentet og lagres ikke i `.camtools`-definisjoner.

**Import library…** godtar `.camtools`- eller `.json`-filer i dette formatet, som er CamCrafts eget, `.csv`-verktøytabeller for fresemaskin fra Tormach PathPilot og `.TCM`-verktøybibliotek fra Hurco WinMax. Den godtar også en ren JSON-matrise med `{name, definition}`-oppføringer, slik som verktøyene som listes av MCP `get_job`. Filtypen `.json` alene gjør ikke et leverandørbibliotek kompatibelt. Bibliotekformatene til Fusion og HSMWorks støttes ikke.

Velg importmodus før du åpner filen:

| Modus | Virkning |
| --- | --- |
| **Add (rename duplicates)** | Behold eksisterende verktøy. Hopp over et identisk verktøy. Gi et annet verktøy med et navn som er i bruk, det nye navnet `Name (2)`, og deretter neste ledige suffiks. |
| **Update same-named** | Oppdater verktøy med samsvarende navn på stedet. Behold styringsnumrene og operasjonsreferansene deres. Legg til nye navn. |
| **Replace library** | Oppdater samsvarende navn og legg til nye navn. Fjern dokumentverktøy som ikke finnes i filen, med mindre en operasjon bruker det. |

**Import tool holders** (i **Settings > Tools and import**; menyen **Import…** har en lenke dit) bestemmer om importerte kropper følger med verktøyene. Den er avkrysset som standard og huskes som en brukerinnstilling. I Add-modus legger importen til rene verktøyoppføringer når avkryssingen fjernes. I Update- eller Replace-modus beholdes en eksisterende verktøyholder i dokumentet når avkryssingen fjernes; en fil uten kropp beholder også den verktøyholderen. Verktøyholderen som beholdes, må passe til verktøyet som kommer inn. Når importen endrer en kropp, kan operasjoner bli utdaterte.

Den samme delen av skrivebordsappen har en rad **cadmpeg program**: den fullstendige banen til cadmpeg-konvertereren for native CAD-filer. La den stå tom for å søke i PATH. En bane må være absolutt; en bane som avvises, navngis på statuslinjen og endrer ingenting. Ingen native formater konverteres gjennom den ennå.

Hele filen og den planlagte importen kontrolleres før noe endres. En import er ett angretrinn. Resultatet oppgir hvilke verktøy som ble lagt til, gitt nytt navn, hoppet over, oppdatert, erstattet eller fjernet, og hvilke verktøyholdere som kom med. Se [CLI](@/guide/automate/cli.md) og [MCP](@/guide/automate/mcp.md) for utveksling uten grafisk grensesnitt.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Maskinens verktøytabeller (Tormach PathPilot og Hurco WinMax)

CamCraft importerer og eksporterer styringens verktøytabeller, slik at hvert verktøynummer og hver diameter i jobben din stemmer med maskinen eller simulatoren uten at du må skrive inn hver rad på nytt.

### Tormach PathPilot (.csv)

**Hent verktøy fra PathPilot inn i CamCraft:**

1. På PathPilot-styringen (eller PathPilot Hub) åpner du fanen **Offsets** og velger **Export**.
2. Skriv inn et filnavn og lagre `.csv`-filen. På en maskin kopierer du filen til en USB-stasjon fra fanen **File**.
3. I CamCraft stiller du dokumentenhetene (**mm** eller **Inches**) slik at de samsvarer med maskinenhetene i PathPilot (eller angir `"units"` i MCP-/skriptkall).
4. Åpne **Tool library**, velg en importmodus (bruk **Replace library** hvis du erstatter et eksisterende verktøysett som har de samme `T`-numrene), og velg **Import library…** for å velge `.csv`-filen.

CamCraft leser verktøynummer (1–1000), diameter, beskrivelse og valgfrie merker (`R:` hjørneradius, `loc:` kuttelengde, `<n>FL` antall skjær, materiale og Tormach `[part]`-nummer) fra hver utfylte rad. Det beholder PathPilot-feltet `Description` som verktøynavn og hopper over tomme verktøyplasser. Verdiene i `Z offset` fra PathPilot er plassholdere fra maskinen og behandles ikke som verktøyets utstikk; negative verdier i `Max RPM` (slik som `-2.0` på en touch-probe) er markører, ikke spindelturtall. Fyll ut manglende felt, slik som antall skjær, kuttelengde, turtall/matehastigheter og geometrien til verktøyholderen, i CamCraft før du genererer verktøybaner.

**Send CamCraft-verktøy til PathPilot Hub eller maskinen:**

1. Gi hvert verktøy det styringsnummeret du vil postprosessere (`1`–`1000`). Ved postprosessering skriver CamCraft disse verktøynumrene for styringen som `T<n>` (og `H<n>` for lengdeforskyvninger).
2. I **Tool library** velger du **Export library…** og lagrer med filtypen `.csv` (med dokumentenhetene som samsvarer med PathPilot-maskinen eller Hub-profilen din). CamCraft skriver den påkrevde overskriftsraden `Mill Tool Table` og kolonnene `Tool number,Description,Z offset,Diameter,...` med nullstilte forskyvninger.
3. I PathPilot eller PathPilot Hub åpner du fanen **Offsets**, velger **Import** og velger den eksporterte `.csv`-filen, slik at simulatoren eller maskinen har de samme verktøynumrene og diameterne som det postprosesserte `.nc`-programmet ditt. Mål inn eller tast inn verktøyenes Z-forskyvninger på styringen før du kjører snitt.

### Hurco WinMax (.TCM)

**Import library…** leser også XML-verktøybiblioteker av typen `.TCM` fra Hurco WinMax, og bevarer verktøynummer, navn, diametre, antall skjær, skjær-/verktøylengder, vinkler, spissradier, gjengestigninger, produsentnavn og `AbsoluteGaugeLength` (som holderens målelengde). Hurcos `ToolType`-koder tilordnes strengt til verktøytypene i CamCraft. En WinMax-verktøytype som CamCraft ikke har en tilsvarende type for (for eksempel kilesporfres, svalehalefres, hjørneavrundingsfres eller bakplanforsenker), avvises med en melding som navngir den, i stedet for at det gjettes.

**Export library…** med filtypen `.TCM` skriver UTF-8 XML med BOM og CRLF-linjeslutt, som bare inneholder de feltene for verktøygeometri som CamCraft eier. Tilstandsdata fra styringen (`UsedTime`, `Flags`, `GeometryFlags` og indekser for touch-probens forskyvninger) utelates, slik at import i WinMax ikke nullstiller verktøylevetid eller touch-probe-data. Om en WinMax 9.01-styring godtar eksporterte, delvise `.TCM`-filer, må fortsatt verifiseres på maskinen.

Hva filen angir som `AbsoluteGaugeLength`, avhenger av verktøyets holder:

| Holder | `AbsoluteGaugeLength` |
| --- | --- |
| Ingen holderkropp | Verktøyets holderlengde, slik den er angitt på verktøyet |
| Holder fra biblioteket (valgt, eller maskinens standard) | Målelengden fra biblioteket |
| Holderkropp for dreiebenk (en borestang) | Verktøyets holderlengde, slik den er angitt på verktøyet |
| Tegnet holderprofil, importert holderkropp, komponentstabel | Ingen fil: eksporten avviser verktøyet |

En tegnet eller importert holder, eller en komponentstabel, angir ingen målelengde, og det er ikke kjent hva en WinMax-styring gjør med et verktøy som mangler elementet. Eksporten avviser et slikt verktøy med en melding som navngir det, og skriver ingen fil. Eksporter det til `.camtools`, som beholder hele holderen.

Eksporten avviser også et verktøy med en holderdiameter som filen ikke kan overføre: ved import får et verktøy med målelengde en holder med dobbelt så stor diameter som skaftet, minst 20 mm. En bredere holder, for eksempel en holder fra biblioteket, avvises med en melding som navngir den. Bruk `.camtools` for å beholde den.

## Nummerering av verktøy

**Tool number** angir nummeret i maskinens styring. Null betyr verktøyets plass i dokumentets verktøyliste, regnet fra én. Et eksplisitt nummer må være mellom 1 og 99999. En maskin kan angi en lavere grense for styringen (`tooling.max_tool_number`, se [Maskiner](@/guide/check-and-post/machines.md)); alle postprosessorer avviser et verktøynummer over denne. Verktøynummeret gir `T`-ordet i det postprosesserte programmet, og nummeret for lengdeforskyvning der postprosessoren bruker et slikt. Verktøy som importeres fra en `.csv`-tabell fra PathPilot eller en `.TCM`-tabell fra Hurco, beholder styringsnumrene fra filen (`T<n>`), og importen er ett steg som kan angres.

To forskjellige verktøy kan ikke bruke samme eksplisitte nummer. En senere kontroll ved postprosessering oppdager også en konflikt mellom et eksplisitt nummer og et automatisk nummer etter plassen i listen. Kontrollen gjelder verktøyene som brukes på hver maskin, også verktøy som brukes i forskjellige oppspenninger på den maskinen. Tildel unike numre som stemmer med verktøytabellen i den virkelige maskinen, før du postprosesserer.

## Vanlige avvisninger

| Melding eller tilstand | Handling |
| --- | --- |
| `the document has no tools to export` | Legg til et verktøy før du eksporterer. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versjon som ikke støttes, eller enheter som ikke støttes | Bruk en gyldig `.camtools`-fil, `.csv`-fil fra PathPilot eller `.TCM`-fil fra Hurco. La rad 1 i PathPilot-filen stå uendret. |
| Et verktøy forekommer to ganger, mangler navn eller har ugyldige mål | Rett den navngitte oppføringen. Målene må være endelige tall og gyldige for verktøytypen. |
| Hurco-verktøytypen har ingen tilsvarende verktøytype i CamCraft | Fjern eller konverter den navngitte Hurco-verktøytypen som ikke støttes (for eksempel kilesporfres, svalehalefres eller bakplanforsenker). |
| `tool number T<n> is already '<other>'s` | Bruk modusen **Replace library**, eller gi verktøyet i dokumentet som er i konflikt, et nytt nummer først. |
| `nothing to import` | Alle importerte verktøy stemmer allerede med dokumentet. Ingen endring er nødvendig. |
| `replace would remove tool` | Behold det verktøyet i biblioteket, eller tildel et annet verktøy til den navngitte operasjonen. |
| En beholdt eller importert kropp passer ikke | Rett dimensjonene eller plasseringen til verktøyet og kroppen. Importen tar ikke i bruk noe. |
| En sammenkobling mangler eller er tvetydig | Oppgi de nødvendige rammene, og velg de navngitte koordinatsystemene for mål og del. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Bruk Haas-postprosessoren, som skriver en venstregjenget gjengetapp som G74. På alle andre postprosessorer må du bruke en høyregjenget gjengetapp eller lage gjengen på en annen måte. |
| `would both post as T` | Gi de to navngitte verktøyene forskjellige numre i styringen. |

Disse kontrollene erstatter ikke måling, en korrekt verktøytabell i maskinen eller [prøvekjøring av programmet](@/guide/fundamentals/proving-out.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

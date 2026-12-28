+++
title = "Emneoppspenning og fiksturer"
description = "Skrustikker, plater, tilbehør, chucker og importerte fiksturer, og hva kontrollene gjør med dem."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

En fikstur er stål som maskinen ikke må treffe. CamCraft tar den med i kollisjonskontrollene: kontrollen ved postprosessering leser fiksturene slik de er akkurat da, så et verktøy eller en holder som ville truffet en skrustikkebakke eller en klemme, avvises med en melding som navngir den, før noe postprosesseres. Når emneoppspenningen modelleres, blir en verifisering til å stole på. En fikstur blir aldri bearbeidet; en operasjon som har en fikstur som kilde, avvises.

Alt nedenfor legges til på noden {{ <icon name="tree-fixture" /> }} **Fixtures** for oppspenningen i trestrukturen i CamCraft (hver oppspenning har sine egne), og hver plassering eller redigering er ett angresteg. Hver handling har også et MCP-verktøy, som er navngitt under hver type.

## Innebygde skrustikker

**Add built-in vise…** åpner en dialog med en liste over størrelser (bakkebredde) og en **5-axis self-centering**-liste. En standard skrustikke har en fast bakke og en bevegelig bakke; en selvsentrerende skrustikke lukker begge bakkene mot sitt senter, så emnet blir liggende sentrert. **Place** setter den på maskinen, tilpasset emnet i oppspenningen: dialogen viser hvor skrustikken havner og hvor langt bakkene åpner før du plasserer, eller sier at oppspenningen ikke har noe emne ennå (den tilbyr **Open the Stock page**). Når **Fit to the stock** er avkrysset, godtar **Turn about Z (yaw)** kvarte omdreininger (`0`, `90`, `180` eller `270` grader), slik at bakkene spenner på tvers i Y eller X. Hvis emnet er for bredt med gjeldende dreining og en dreining på 90 grader ville gått, navngir avvisningen den dreiningen.

På raden for skrustikken redigerer **Jaw opening** med **Set opening** åpningen, og **Open to stock** lukker den bevegelige bakken mot emnet. MCP: `add_builtin_vise` (med valgfri `turn_deg` når `fit_to_stock` er true), `set_vise`.

## Tilbehør

**Add accessory…** legger til paralleller, en 1-2-3-blokk, en trinnblokk, et spennjern eller en myk bakke, hver generert fra noen få dimensjoner som du kan redigere senere. MCP: `add_accessory`, `set_accessory`.

En myk bakke kan ta utgangspunkt i en av ni ferdige standardoppsett: 4 in bakker på 4 x 2 x 1 og 4 x 1.5 x 1, en 5 in bakke på 5.2 x 2 x 1, 6 in bakker på 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 og 6 x 2.5 x 1, og 8 in bakker på 8 x 3 x 1 og 8 x 3 x 1.5 (lengde x høyde x tykkelse, i tommer). Listen er en hjelp, ikke en leverandørkatalog. En bakke lagrer også boltsentrene, skruen (ren tekst på høyst 40 tegn) og materialet, `aluminum` eller `steel`. Boltsentrene må være positive og mindre enn bakkebredden. Ingenting leser materialet ennå. MCP `add_accessory` tar `preset`; `add_accessory` og `set_accessory` tar `bolt_centres`, `screw` og `material`. Eldre prosjekter lastes uendret.

![Innebygd seks tommers skrustikke som holder et emne på paralleller, med verktøybaner for planfresing og kontur som går klar av bakkene](../../../images/guide/workholding-vise-toolpath.png)

Den samme dialogen legger til en chuck for dreiebenk: en 3-bakkers chuck, en 4-bakkers chuck eller en spennhylsechuck. Når **Fit to the stock** er avkrysset, lukkes chucken om det runde emnet i oppspenningen, med flaten mot undersiden av emnet; boksen er avkrysset når den åpnes, hvis emnet er rundt. En bakkechuck har to valg til:

- **Grip**: **Outside** (bakkene lukkes om arbeidsstykket) eller **Inside (in a bore)** (bakkene åpnes ut i boringen i arbeidsstykket; spenndiameteren er den boringen, og bakkene går innover fra den). Et innvendig grep plasseres etter posisjon, fordi emnet ikke angir boringen sin.
- **Step height** og **Step depth**: trinnbakker. Arbeidsstykket ligger på trinnet, så flaten på en tilpasset chuck står trinnhøyden under emnet. La begge stå på 0 for glatte bakker.

## Oppspenningsplater og modulskrustikker

**Add fixture plate…** legger til en rutenettplate (verktøyplate): størrelse, hulldeling, forskyvning til første hull og gjenge. Posisjonene i rutenettet navngis som en celle i et regneark. En platerad tilbyr **Add mod vise pair…**: en fast bakkeblokk og en justerbar, boltet til valgte hull i rutenettet, med **Place pair**. **Edit jaw block…** har **Set figures** og **Re-fit to stock**. For en importert plate kan CamCraft finne rutenettet automatisk. Innebygde plater tegnes massive (hullene fylt), noe som er den sikre siden for kontrollene. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importerte fiksturer og biblioteket

**Import fixture…** leser en gitternett- eller STEP-fil som en fikstur. Trinnene for en leverandørmodell (kontroll av enheter, orientering, plassering) står på [siden om leverandørfiksturer](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** lagrer en fikstur (den spør før den erstatter en oppføring med samme navn), og **Insert from library…** plasserer en lagret fikstur i en annen oppspenning eller et annet dokument. MCP: `add_fixture`.

Bibliotekvinduene viser bibliotekfilen øverst og har knappene i en fast bunnlinje. **Save fixture to library** har en avmerkingsboks for hver fikstur i oppspenningen, et valg **Placed by** (**Model origin** eller **Bottom centre**) og en valgfri **Note**. **Insert from library** viser de lagrede fiksturene med antall fasetter og merknad, og tar imot nullpunktet (X, Y, Z og tre rotasjoner) der fiksturen skal plasseres i oppspenningen. Spørsmålene **Replace in the library** og **Delete from the library** åpnes over vinduet: en sletting endrer bibliotekfilen og kan ikke angres. Enter besvarer ingen av spørsmålene; klikk **Replace** eller **Delete**, og Cancel eller Escape beholder vinduet og lukker bare spørsmålet.

Plasser en fikstur fra raden dens med **Place…** (X, Y, Z og girvinkel) eller **Locate part…**, som kobler en flate eller et hjørnepunkt på delen til en flate eller et hjørnepunkt på fiksturen (én til tre koblinger, for eksempel en bunn, en bakke og et anslag). En plassering som setter delen eller emnet inni fiksturen, gir en advarsel som navngir begge og et punkt nær overlappingen. Det er en advarsel, ikke en avvisning, fordi en skrustikke ofte tegnes lukket mot en del med nominelle mål.

## Oppspenningsutstyr for dreiing

En chuck er et innebygd tilbehør (over) eller en importert fikstur eller en fikstur fra biblioteket. La **Fixed (does not turn with the part)** være avslått for en chuck, som roterer sammen med delen. Merk av for en bakdokk eller et bord, som står stille mens en roteringsakse roterer delen, og som kontrolleres i maskinens koordinatsystem.

En oppspenning for dreiebenk eller fresedreiing (drevne verktøy) har også **Workholding max rpm** på siden Setups (**Apply rpm** / **Clear rpm**), det største turtallet som chucken eller spennhylsen er godkjent for. Det overholdes slik:

- Konstant skjærehastighet (G96) begrenses til det laveste av maksimalturtallene for maskinen, verktøyet og oppspenningsutstyret.
- En operasjon med konstant turtall (G97) over grensen avvises ved postprosesseringen og begrenses aldri i stillhet: snittet ble planlagt med det turtallet, så det er du som må rette det.
- Dreiing av emnet på C-aksen (drevne verktøy) vurderes mot grensen ut fra maskinens C-hastighet.

MCP: `set_workholding_max_rpm`.

Kroppen til en dreieverktøyholder vurderes også mot oppspenningsutstyret i oppspenningen: chuckbakker, som roterer sammen med delen, og stål som står stille, for eksempel en bakdokk eller en støttebrille. Når en 4. akse som dreier emnet om X, indekserer, kontrollerer postprosessoren at det roterende emnet går klar av flaten som roteringsaksen er boltet til, og av de faste fiksturene langs den. Et sammenstøt gjør at postprosesseringen avvises med en melding som navngir det, og stillestående stål som svingkontrollen ikke kan lese, navngis som ikke vurdert.

## Overfres og plasma

CamCraft har ingen modell av vakuumbord eller lameller. For en flat plate på en overfres angir [Sheet job](@/guide/check-and-post/machines.md) platen, hvor Z-null er (toppen av platen eller offerplaten), hvor langt gjennomskjæringen kan gå ned i offerplaten, og sikkerhetshøyden for klemmene. Fiksturer er stål som skal unngås, så en skrue eller en klemme kan modelleres som en importert fikstur eller en tilbehørsfikstur, og ingenting holder platen for deg.

## Når emnet endres

En fikstur tilpasses til emnet én gang. Den flytter seg ikke når du senere endrer størrelsen eller plasseringen av emnet. Hvis en skrustikke, paralleller, en plate, en blokk eller en chuck da står med klaring til emnet eller inne i det, sier Issues-kortet hvilken det er og hvor mye, og postprosesseringen holdes tilbake. Trykk **Seat on the stock**, eller **Part hangs here** hvis ingenting bærer delen og bakkene holder den. Når emnet har flyttet seg helt ut av den eneste skrustikken eller bort fra den eneste blokken, oppgir raden avstanden: tilpass fiksturen til emnet på nytt, eller flytt den dit. En chuck som ikke kan lukke seg om det nye emnet, som på en rektangulær blokk, holder også tilbake postprosesseringen: bruk en chuck eller et emne som passer, eller vis de virkelige bakkene med en importert fikstur. Anleggsflaten til en importert eller tegnet fikstur kontrolleres ikke her: kontroller den selv.

## Fiksturer som står på hverandre

På maskinen står en blokk eller en skrustikke på det som er under den. Når modellen viser en glipe mellom en fikstur under delen og fiksturen under den, står den nederste høyere på maskinen enn i modellen, og et snitt kan nå den. Postprosesseringen holdes da tilbake: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** viser den samme linjen. Rett høydene med **Place…**. Hvis glipen finnes på maskinen også, trykker du **Gap is right**. Det svaret gjelder bare for denne avstanden: en annen glipe gir et nytt spørsmål. Når et gitternett har for mange flater til å leses, navngir meldingen hver fikstur som ikke ble vurdert: sammenlign de høydene med maskinen før du bekrefter. Den laveste fiksturen står på bordet og trenger ikke noe svar. En pinne, en bolt eller en mutter som bare henger i platen, bærer ingenting: meldingen sier da at fiksturen "rests only on" den, "which is not shown to stand". Bare en plan, vannrett kontakt teller. En rundstang, en V-blokk eller en kile "touches ... on a line or a slope only" eller viser en avstand, også når høyden er riktig: sammenlign den med maskinen og trykk **Gap is right**. En klemme med luft under seg vurderes ikke. MCP: `confirm_fixture_gap`.

## Oppspenning nummer to

**New setup** med **Carry stock and WCS over** avmerket kopierer emnet og nullpunktsforflytningen; plasser kopien på nytt for å beskrive omspenningen. En oppspenning der emnekilden er det som den forrige oppspenningen etterlot, kontrollerer fiksturene sine mot denne overførte kroppen. En skrustikkebakke eller klemme som ligger inni materiale som den forrige oppspenningen lot stå igjen, avvises: oppspenningens fikstur "stands inside the stock carried from" (står inni emnet som er overført fra) den forrige oppspenningen, så flytt fiksturen eller kontroller innspenningen på nytt.

**Fit to the stock**, **Open to stock** og tilpasningene av paralleller, chuck og mod-skrustikke bruker også den overførte kroppen. Når den første oppspenningen planfreste toppen og den andre snur delen, står skrustikken under den planfreste siden, og bakkene lukker seg om det som står mellom dem. Hvis en operasjon i den tidligere oppspenningen er utdatert, avvises tilpasningen med en melding som navngir den: generer den først, eller plasser skrustikken etter posisjon.

En innebygd skrustikke i en slik oppspenning må stå ved det emnet. Delen må ligge på bunnen av skrustikken, eller på paralleller som står på bunnen, og begge bakkene må berøre den. Hvis ikke, sier Issues-kortet hva som er galt og hvor mye, Fixture-kontrollen består ikke, og postprosesseringen holdes tilbake. Det finnes to svar:

- **Seat on the stock** flytter skrustikken med parallellene og lukker bakkene, i ett angretrinn. Ingenting flyttes før du trykker på den.
- **Part hangs here** sier at ingenting bærer delen, og at bakkene holder den i denne høyden, for eksempel fordi du tok ut parallellene. Det gjelder bare høyden. Når emnet, bakkene, parallellene eller skrustikken endres, spør CamCraft på nytt.

En del som ligger på en plate, en blokk eller paralleller uten skrustikke, må berøre en av dem. En klemme eller et stopp på platen endrer ikke på det. Bunnen i utsparingen i en myk bakke teller også. CamCraft kontrollerer ennå ikke hva fiksturene står på: når en skrustikke eller en blokk står over en plate med en glipe, ber postprosessoren deg om å kontrollere de høydene.

Når den tidligere oppspenningen skar delen løs fra rammen sin, holdes bare stykket med delen. Rammen er fortsatt med i emnet til oppspenningen: gi oppspenningen et eget emne for å spenne der rammen sto. Anleggsflaten til en importert skrustikke kontrolleres ikke, og postprosessoren sier fra om det. Sammenlign modellen med maskinen og trykk **I checked the seat**: linjen er borte til emnet, en del eller en fikstur endres. En rundstang som ligger og ble skåret i en tidligere oppspenning, har det samme svaret, fordi de runde sidene bare er kjent innenfor omtrent en halv millimeter. Ved et større avvik holdes postprosesseringen tilbake, og meldingen oppgir avstanden. MCP: `seat_fixture`.

Myke bakker for op 2 er et tilbehør i den andre oppspenningen. Se [Oppspenninger](@/guide/set-up/setups.md).

## Vanlige avvisninger

| Du gjorde | Du ser | Løsning |
|---|---|---|
| Et verktøy eller en holder når bort i en fikstur | kontrollportens problemlinje `<operation>: <hit>`, som navngir bevegelsen og stålet som blir truffet | flytt fiksturen, eller endre verktøybanen eller verktøyet |
| En fikstur kan ikke vurderes (et åpent gitternett) | fiksturen vurderes ut fra den omsluttende boksen, noe som heller gir et treff for mye enn for lite | reparer gitternettet, eller godta boksen |
| Plasserte en fikstur inni delen eller emnet | advarsel: delen "would sit inside the fixture" (ville ligge inni fiksturen), eller emnet "would sink into the fixture" (ville synke inn i fiksturen) | plasser den på nytt, eller koble den på nytt |
| Postprosessert med en fikstur tegnet inne i delen eller i det uskårne emnet | fiksturen "is drawn inside" delen eller emnet, med et punkt | plasser fiksturen der den står på maskinen, eller korriger størrelsen på den, modellen eller emnet |
| Fikstur i en senere oppspenning tegnet i emne som en tidligere oppspenning kan ha skåret bort | "not checked for steel inside the work", med fiksturen og emnet | forsikre deg om at fiksturen står der emnet er skåret bort |
| Chuckbakke inni emnet i en overført oppspenning | fikstur "stands inside the stock carried from" (står inni emnet som er overført fra) den forrige oppspenningen | flytt fiksturen |
| En fikstur er modellert over en glipe | fiksturen "is modelled N mm over fixture ... and stands on nothing" | korriger høydene, eller trykk **Gap is right** i Issues |
| Skrustikken tilpasset før den tidligere oppspenningen planfreste anleggssiden | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** på raden for den i Issues |
| Endret emnet etter at du tilpasset skrustikken | "the stock starts N mm over the parallels", eller "a jaw stands N mm off the stock" | **Seat on the stock** på raden for den i Issues |
| Tilpasning i en oppspenning der tidligere operasjoner er utdaterte | emnet som den tidligere oppspenningen etterlater, "is not known" | generer den operasjonen, og tilpass så på nytt |
| G97 over det chucken er godkjent for | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" | reduser verktøyets turtall, eller oppgi det chucken faktisk er godkjent for |
| Dreiing på C-aksen over det godkjente turtallet, eller ingen C-hastighet oppgitt | "turns the work on the C axis ... over setup 'NAME''s workholding maximum", eller "the machine states no C rate" | oppgi det chucken faktisk er godkjent for, eller maskinens C-hastighet |
| Redigerte åpningen på en importert fikstur | "is not a built-in vise (an imported fixture has a fixed shape)" | modeller den åpningen du vil bruke, eller bruk en innebygd skrustikke |
| En grense under 1 rpm eller over det høyeste tillatte | "a workholding maximum must be at least 1 rpm" | skriv inn det faktisk godkjente turtallet |

## Utelatt

Senterspisser for bakdokk og bearbeiding av myke bakker har ingen egen modell i CamCraft. Et utstikk som er kortere enn dybden på en skrustikke, viser seg bare ved at holderen eller verktøyet treffer bakken, ikke som en egen melding.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

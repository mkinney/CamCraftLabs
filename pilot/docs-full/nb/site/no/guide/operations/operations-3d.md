+++
title = "Operasjoner for 3D-fresing"
description = "Ett avsnitt per type 3D-fresing: hva den er til, de viktigste innstillingene og standardverdiene, hva den velger, og avvisningene du mest sannsynlig møter."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for typene i gruppen **Milling 3D** i båndet [operasjoner](@/guide/operations/_index.md): 3D Pocket (lomme), 3D Finish (finbearbeiding) og Deburr (avgrading). For selve fanene og hva et klikk velger, se den siden; for hva en avvisning betyr generelt, se [Lese en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min). Standardverdiene nedenfor er det en nyopprettet operasjon starter med: matehastighet 1200, dykkmating 300, medfresing på, sikkerhetshøyde 25 over toppen av emnet, topp ved toppen av modellen, bunn ved bunnen av modellen, kuttdybde 5 og kuttbredde 3. En operasjon der typen er endret, beholder tallene den allerede hadde. En ny 3D Pocket (lomme) som opprettes med et verktøy, setter radiusen på skruelinjen for innkjøring til 0.4 x verktøyradiusen, avrundet til 0.01 mm og begrenset til verktøyradiusen. Uten verktøy er den første radiusen på skruelinjen 1.

De tre typene arbeider ut fra selve modellen: området de arbeider i, er modellens skygge sett ovenfra, og nivåene, overflatene og kantene kommer fra fasettene i modellen. Deburr (avgrading) kan snevre inn utvalget av kanter med valgte kjeder, som beskrevet nedenfor. 3D Pocket (lomme) og 3D Finish (finbearbeiding) bruker begrensningsinnstillingene på fanen Geometry (inneslutning, forskyvning, ekstra begrensninger) for å bearbeide et mindre område; **3D Pocket** støtter også **Do not touch**-beskyttede flater og kanter (skjærene, skaftet og verktøyholderen holdes klar av dem i hvert snitt, hver innkjøring, hvert skalløft, hver restpassering og hver forbindelse i hurtiggang, med den konfigurerte **Clearance** (sikkerhetsavstanden) pluss **Stock to leave**; de utheves i visningsvinduet mens de er valgt). Deburr har ikke noe område å begrense.

**Filendring som bryter kompatibiliteten:** Do not touch-beskyttelsen bruker prosjektformat versjon 73. Byggversjoner som bare leser versjon 72 eller eldre, avviser den nyere filen i stedet for å fjerne beskyttelsen. Eldre prosjekter lastes inn med tom beskyttelse. Ta vare på en eldre kopi når du trenger en eldre byggversjon.

I en oppspenning for fresing som er justert etter delen, leser **3D Pocket**, **3D Adaptive** og **3D Finish** modellen, høydene og områdeinnstillingene i koordinatsystemet til den oppspenningen. Valgte kildeflater og begrensningsinnstillinger støttes der. Dette aktiverer ikke tilting av operasjonsplanet eller andre typer som ikke er verifisert; disse får fortsatt avvisninger som nevner dem ved navn. Se [Oppspenninger](@/guide/set-up/setups.md).

Hver type kontrollerer verktøyet sitt: 3D Pocket (lomme) tar snitt med en flat endefres, kulefres eller bull-nose, 3D Finish (finbearbeiding) med en kulefres (eller, bare i mønsteret Waterline, en flat endefres eller bull-nose), Deburr (avgrading) med en fasfres. Et feil verktøy avvises med navn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), og et dokument uten noe egnet verktøy får beskjed om å legge til et i verktøybiblioteket.

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

<a id="3d-pocket"></a>

## 3D Pocket (lomme)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Visning av passeringer for grovfresing på påfølgende nivåer rundt en 3D-modell.](../../../operation-paths.svg#Pocket3D)

**For:** grovfresing av en 3D-del nivå for nivå, fra Top Z ned til Bottom Z. På hvert nivå rydder verktøyet rundt materialet som står over nivået, slik at nivåene følger formen på modellen i stedet for én flat bunn. Velg den framfor 2D Pocket (lomme) når delen har en 3D-form, og la det stå igjen noe av emnet som en 3D Finish (finbearbeiding) kan ta.

**Picks:** ingen nødvendige; den grovfreser rundt hele modellen. Operasjonene foran den i programmet teller med: den tar bare snitt der materialet deres fortsatt står igjen.

En bane for grovfresing av hele modellen rydder helt ut til omrisset av emnet, også emne langt utenfor silhuetten til modellen. Ved et hakk som er åpent i siden, går den forbi den åpne kanten, slik at det ikke blir stående igjen en rygg på størrelse med verktøyradiusen. Andre deler forblir beskyttet; en bane som tar snitt i en av dem, gir en advarsel og kan ikke postprosesseres. Valgte områder og områder styrt av begrensninger beholder de angitte grensene sine. **3D Adaptive** bruker denne samme banen for grovfresing med sin adaptive strategi.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Kuttdybde | 5 |
| Heights (høyder) | Hopp under sikkerhetshøyden (retur Z) | av: hver forbindelse går opp til sikkerhetshøyde Z |
| Passes (passeringer) | Kuttbredde | 3 |
| Passes (passeringer) | Arbeidsmonn | 0 |
| Passes (passeringer) | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes (passeringer) | Passeringen starter ved | Auto (Inside, Outside: leses av Waterline, Offset rings (forskyvningsringer) og reservenivåer i Adaptive) |
| Passes (passeringer) | Optimal belastning (% av D) | omtrent 14.6 (brukes av Adaptive og Offset rings (forskyvningsringer)) |
| Passes (passeringer) | Metode (bare Adaptive) | Spiral (Trochoidal, virvelfresing) |
| Passes (passeringer) | Forskyvningsskall | av |
| Passes (passeringer) | Restgrovfresing | av |
| Passes (passeringer) | Optimalisering av matehastighet | av |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøring | Helix (skruelinje), radius tilpasset verktøyet (1 uten verktøy); Plunge (dykk), Ramp (rampe) og Arc (bue) er også tilgjengelige |
| Lead in / Lead out (innkjøring / utkjøring) | Mellom passeringer / Mellom nivåer | Bli nede / Sikkerhetsplan |

Adaptive planlegger hvert nivå med konstant belastning; et nivå som planleggeren avviser, tas med Offset rings (forskyvningsringer), og banen sier det. Et slikt nivå starter ringene der **Pass starts at** angir (Inside eller Outside); med Auto beholder det rekkefølgen til Offset rings, og en merknad til banen oppgir siden. Under Adaptive velger **Method** Spiral eller Trochoidal (virvelfresing). Trochoidal rydder hvert nivå med sløyfer som holder seg innenfor området på det nivået. Sløyfene går inn med sin egen skruelinje for boring og forbindes over returplanet, så innstillingene for innkjøring og forbindelser leses ikke på et nivå med virvelfresing. Et nivå som sløyfene ikke kan ta, tas med spiralplanen, og banen oppgir nivåets Z. Offset shells (forskyvningsskall) og Rest roughing (restgrovfresing) beholder Offset rings. **Offset shells** lar ringene følge overflaten på modellen mellom nivåene, slik at en bratt vegg tas som med en waterline i stedet for som en trapp. **Rest roughing** legger til en avsluttende trapp med halve trinnet for det nivåene lar stå igjen. **Feed optimization** senker tyngre inngrep til under den programmerte matehastigheten (aldri over den).

**Største kuttbredde.** En kuttbredde som er større enn det spissen på verktøyet dekker, etterlater rygger mellom radene i Zigzag og Auto, eller en søyle av uskåret materiale midt i ringene i Waterline. Grensen avhenger derfor av spissen, og ringer tar halve kuttbredden til rader:

| Verktøy | Zigzag og Auto | Waterline |
|---|---|---|
| Flat endefres | diameteren | halve diameteren |
| Bull-nose | den flate delen (diameteren minus to hjørneradier) eller 0.6 av diameteren, den største av dem | halvparten av det |
| Kulefres | 0.6 av diameteren | 0.3 av diameteren |
| Vendeskjærfres med en innstillingsvinkel under 90 grader | den flate delen ved spissen: 48.4 mm for 45-graders fresen for planfresing, selv om den oppgitte diameteren er 60 mm | halve den flate delen ved spissen: 24.2 mm |

En kulefres, eller en hjørneradiusfres med stor hjørneradius, etterlater ved grensen sin rygger på høyst en tidel av diameteren.

En større kuttbredde avvises med en melding som navngir den ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"). Rotary Offset og Multi-Axis Rough har de samme grensene.

Når **3D Adaptive** faller tilbake til Offset rings, utløser den varselet **Adaptive fell back to Offset rings**, som teller én for hvert nivå (og område) med tilbakefall. Statusen på operasjonssiden viser hver tilbakefallsmerknad under varselet: merknadene navngir hvert område og hvorfor den adaptive planleggeren ikke kunne skjære det. For eksempel beholder et forskyvningsskall Offset rings fordi de løftede returene i den adaptive planen bevises på et plan. Tilbakefallsvarselet er bare veiledende: **postprosesseringen holdes ikke tilbake**, fordi ringene fortsatt blir verifisert. Et varsel om kollisjon eller overskjæring blokkerer fortsatt postprosessering. For å endre planen må du undersøke det navngitte området, justere strategien eller parameterne for det og deretter generere på nytt.

**Forbindelser ved siden av gjenstående emne.** Der en tidligere operasjon har latt emne stå igjen på en vegg (for eksempel et arbeidsmonn, eller fordi et verktøy var for bredt for et hjørne), går en forbindelse som går ned ved siden av veggen, ikke i hurtiggang gjennom det. Den går i hurtiggang ned til rett over det gjenstående emnet og fortsetter med innstikkingsmating, på samme linje. Med et kuleformet eller bull-nose-verktøy teller også hjørnet på verktøyet: en hurtiggang der det avrundede hjørnet ville sveipe gjennom det gjenstående emnet ved siden av veggen, kjøres med mating på samme måte. Banemerknadene sier fra om dette, og hvis et program fortsatt inneholder en hurtiggang gjennom slikt emne, avviser Verify hurtiggangen med navn.

**Vanlige avvisninger:** "nothing to cut: the model fills the pocket at every level"; "nothing left to cut - the operations ahead in the program already machined this area"; "helix radius must be positive and at most the tool radius"; "optimal load must be in (0, 50] % of the tool diameter"; "retract plane sits inside the material".

Når det er plass igjen, men fresen ikke får plass, oppgir avvisningen verktøydiameteren og arbeidsmonnet. Bruk et mindre verktøy, eller reduser arbeidsmonnet bare hvis jobben tillater det. Dette er noe annet enn en modell som fyller alle nivåer, der det ikke er noe område å rydde.

Før CamCraft genererer en opprett 3D Pocket, kontrollerer det om et bredere skaft eller en bredere verktøyholder vil nå materiale ved **Bottom of Part Z**. Berøring avvises også. Meldingen navngir verktøyet og skaft- eller holderbåndet på det: hev Bottom of Part Z, eller bruk et verktøy med lengre rekkevidde. Denne forsiktige dybdekontrollen regner ikke med plass til siden eller materiale som er fjernet tidligere, så en dyp jobb kan bli avvist selv der det ser ut til å være klaring på siden.

3D Pocket tar et startpunkt og et utkjøringspunkt. Hvert nivå går ned på den første ringen i punktet nærmest startpunktet. Zigzag-radene starter fra den nærmeste enden. Operasjonen slutter på den siste ringen i punktet nærmest utkjøringspunktet. Et umulig valg avvises med navn. Adaptive og Rest-grovbearbeiding avviser valgene med navn.

Et rundt nivå under Adaptive får den korte spiralen. Avrundingsstøy fra forskyvningen i omrisset gir ikke lenger en plan som er tre ganger for lang.

En restoperasjon (3D Pocket, Multi-Axis Rough, rest 2D Pocket eller 2D Adaptive) simulerer operasjonene foran i bakgrunnsjobben sin. GUI- og MCP-kallene fortsetter å svare mens operasjonen klargjøres.

Når en passering starter på nytt inne i et nivå etter et hopp over Retract Z eller Clearance Z (for eksempel på den andre siden av en øy), kontrollerer CamCraft om en tidligere rett skjærebevegelse på eller under den dybden allerede har passert over omstartspunktet, for å bevise at hele verktøyskiven er fri (buer beviser ikke at hele skiven er fri). Hvis det ikke er bevist at hele skiven er fri, og **Entry** ikke er **Plunge**, prøver CamCraft disse nedføringene i rekkefølge uten å krysse en tidligere bevegelse eller stikke ned i massivt materiale: operasjonens egen **Entry** (**Helix**, **Ramp** eller **Arc**) fra snittplanet over; en sikksakkrampe langs passeringen (merknad `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); eller et rett innstikk (merknad `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Når **Entry** er **Plunge** med et senterskjærende verktøy, eller når det er bevist at hele skiven er fri, stikker omstarten ned uten merknad.

Hvis verktøyet har **Centre cutting** slått av, kontrollerer en omstart av en passering inne i et nivå også om tidligere skjærebevegelser på eller under den dybden har ryddet kjernen til verktøyet (innenfor halve verktøyradiusen, eller en fjerdedel av verktøydiameteren, fra omstartsaksen). Når kjernen fortsatt står i massivt materiale, prøver CamCraft en **Helix** eller en sikksakkrampe langs det første snittet og avviser operasjonen, med en melding som navngir den, hvis ingen av dem får plass (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Når tidligere snitt har ryddet kjernen, prøver CamCraft fortsatt en ren **Helix** eller **Ramp** først; hvis ingen av dem får plass, avviser det ikke operasjonen, men stikker ned over den ryddede kjernen med merknaden `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Valgte flater begrenser ryddingen.** En 3D Pocket med et flatevalg rydder bare fotavtrykket til de valgte flatene, funnet slik 3D Finish finner dem og klippet til bearbeidingsområdet. Et utvalg som ikke kan begrense ryddingen, avvises med navn og tolkes ikke som hele modellen: ingen flate, en vegg sett rett fra kanten langs verktøyaksen, valg på flere modeller eller et fotavtrykk utenfor bearbeidingsområdet. En 3D Pocket uten valg, eller med valg av hele enheten, rydder hele modellen. En lomme som er åpen mot delekanten, skjæres forbi den åpne kanten, som i 2D Pocket; et hakk som er smalere enn verktøyet, avvises med navn.

**Et verktøy som ikke er senterskjærende (en planfres).** CamCraft går inn i hvert nivå i denne rekkefølgen: fra luften, klar av delen, og deretter med mating inn fra siden; ellers en rampe; aldri et innstikk i metall. En 3D Pocket på hele modellen går for hvert slikt verktøy inn i hvert nivå med et innstikk i luften utenfor emnet, på Adaptive-planer og på Offset rings og Waterline startet **Outside**. **Stock to leave** utvider dette luftbåndet, slik at innkjøringen i et nivå fortsatt skjer fra luften når det står igjen arbeidsmonn. Inne i et nivå går en omstart av en passering etter et løft først ned ved den nærmeste enden, innenfor én verktøydiameter, av et tidligere rett snitt, der skiven allerede er ryddet, og mater inn derfra; der ingen slik ende er bevist, gjelder innkjøringsregelen ovenfor. En forbindelse for sammenkobling eller omstart krysser aldri en mating som allerede er utført på dybden til nivået. Verktøyet kan også stikke ned der programmet foran (eller operasjonens egen restetappe, i grovpasseringen) har ryddet alt under skiven til verktøyet, slik at en planfres som finbearbeider etter en grovbearbeiding, stikker rett ned der grovbearbeidingen har ryddet emnet, i stedet for å rampe fra toppen.

På Offset rings- og Waterline-nivåer startet **Outside** går verktøyet inn fra siden i en ring som luften ved siden av emnet når: verktøyet går ned i luften ved siden av emnet og kjører rett inn fra nærmeste emnekant, i stedet for en rampe eller en skruelinje. Denne innføringen brukes bare der den er bevist fri mot hele emneomrisset og ikke krysser nivåets eget snitt; ellers beholder ringen innkjøringen ovenfor. Ringene på disse nivåene postprosesseres som tilpassede buer, ikke som mange korte linjer.

Med **Entry positions (pre-drilled)** slått på stikker hvert nivå i den vanlige nivåstigen rett ned i et bevist hull fra en Drill foran i samme oppspenning; se [Forboret innkjøring](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D-lommegrovfresing med Waterline-nivåer som rydder emne over en buet kuppeloverflate](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Visning av parallelle finbearbeidingspasseringer som følger en buet overflate.](../../../operation-paths.svg#Finish3D)

**Til:** finbearbeiding av 3D-overflater med en kulefres, til en oppgitt toleranse. Én operasjonstype har alle finbearbeidingsmønstrene; velg mønsteret etter formen på underlaget. Bruk den etter at en 3D Pocket har grovbearbeidet delen.

**Valg:** ingen nødvendige; banen dekker hele modellen. Med begrensningsinnstillinger klippes banen for hele modellen til området, og den går ut og inn igjen gjennom sikkerhetsplanet.

**Do not touch** på **Geometry > Boundary > Boundaries** beskytter også modellflater eller kantkjeder i 3D Finish. Velg **Pick protected**, velg elementene, velg **Done**, angi **Clearance**, og velg deretter **Apply**. CamCraft begrenser finbearbeidingsområdet slik at hele verktøysammenstillingen (skjær, skaft og verktøyholder) går klar fra skjæredybdene og opp til sikkerhetsplanet. Sikkerhetsavstanden legges til en positiv **Stock to leave**. Sluttkontrollen omfatter snitt, innkjøringer, løft og forbindelser i hurtiggang; en usikker bane avvises og kan ikke postprosesseres. Beskyttede elementer forblir uthevet mens operasjonen er valgt.

| Fane | Innstilling | Standard |
|---|---|---|
| Heights (høyder) | Top Z / Bottom Z | modelltopp / modellbunn: planet til den første ringen og planet til det siste nivået |
| Heights (høyder) | Hopp under sikkerhetshøyden (retur Z) | av |
| Passes (passeringer) | Mønster | Parallel |
| Passes (passeringer) | Kamhøyde | 0.05 |
| Passes (passeringer) | Kordetoleranse | Auto: en fjerdedel av kamhøyden |
| Passes (passeringer) | Kuttbredde | Auto: fra kamhøyde og verktøy etter kamformelen |
| Passes (passeringer) | Minste steg | Auto |
| Passes (passeringer) | Rampe mellom linjer / Rampeinnkjøring på ringer | av / av |
| Passes (passeringer) | Rampevinkel (ved ramping) | 45° |
| Passes (passeringer) | Kuttbredde i bratte partier (kun Steep and shallow) | Auto |
| Passes (passeringer) | Referansekule (kun Pencil) | Ingen: alle konkave hjørner |
| Feeds (matehastigheter) | Begrensningspassering først (kun Parallel) | av |
| Feeds (matehastigheter) | Mating på begrensningen (med begrensningspasseringen) | Auto: operasjonens mating |

**Boundary pass first** kjører én passering langs kanten av Parallel-rasteret før linjene i rasteret, med matehastigheten **Boundary feed**. Hver linje starter da i materiale der passeringen allerede har tatt et snitt, slik at den bare tar sin egen kuttbredde. Passeringen følger rektangelet rundt rasterlinjene. Den har disse begrensningene:

- Den kjører bare med mønsteret Parallel. Alle andre mønstre avvises mens boksen er krysset av.
- Den krever et kuleverktøy. En flat endefres eller en torusfres avvises mens boksen er krysset av.
- Rektangelet må være kanten av området der linjene tar snitt. Et rundt eller L-formet område, eller en retning som er dreid bort fra sidene i området, avvises: passeringen ville latt en del av kanten stå uten snitt. Meldingen oppgir punktet som passeringen ikke når.
- Start- og utkjøringspunkter avvises mens boksen er krysset av.
- Begrensningsinnstillinger, valgte flater og **Do not touch**-elementer klipper passeringen på samme måte som alle andre bevegelser. Passeringen følger ikke kanten som de lager. Hvis de klipper bort en del av rasteret, avvises operasjonen mens boksen er krysset av: løsne på dem, eller slå av boksen.

Slå av boksen for å generere operasjonen uten passeringen.

**Chord tolerance** begrenser feilen når tilpassede linjer og buer følger modellen. Den er atskilt fra **Cusp height**, som styrer avstanden mellom passeringene. Raden er skjult for Pencil, Corner og Geodesic, som ikke bruker denne innstillingen.

For mønstre som legger til veggringer etter de slake passeringene, er **Waterlines** standard for **Passes > Steep flanks**. Velg **Leave uncut** (`waterlines: false`) for å hoppe over ringene på sideflater som er brattere enn 45°. Operasjonen varsler at det ikke tas snitt i de bratte sideflatene. Kontroller det gjenværende emnet før neste operasjon. Genereringen avviser operasjonen hvis det ikke finnes noe slakt snitt. Waterline, Blend og Morph krever ringene.

**Fill openings** er **Off** som standard: banen følger modellen, med hull og alt. Angi en bredde, så dekkes lukkede hull og lommer som en skive med den bredden ikke kommer inn i, med et lokk ved randen, slik at passeringene går over dem og veggene deres blir stående uten snitt. Lokket følger den omkringliggende overflaten over åpningen, slik at passeringene går jevnt over det. Der randen er for høy, for bred eller har for få punkter for den tilpasningen, beholder åpningen et flatt lokk, og merknaden til banen oppgir hvor mange som gjorde det. Kontrollen mot overskjæring bruker fortsatt den virkelige modellen. Geodesic, Pencil og Corner kan ikke fylle åpninger og avvises med en melding som navngir dem; fjern **Fill openings** eller velg et annet mønster.

Når **Ramp ring entries** er slått på, vil en ringrampe som ikke kan lages, føre til at operasjonen avvises; den erstattes ikke av et rett innstikk, fordi ingenting beviser at innstikket går klar av det gjenværende emnet. Avvisningsmeldingen oppgir høyden på den avviste rampen ("ramp entry at z ... refused"). Bruk en bevist klar tilkjøring eller en annen strategi for finbearbeiding.

**Gap link** (`gap_link`) velger hvordan 3D Finish krysser et gap mellom løp på overflaten. **Jump**, som er standard, beholder returhoppet. **Straight** prøver en forbindelse i mating i høyden til verktøyspissen i endene av løpene, og kontrollerer den sveipte kulen mot modellen. Der den linjen ville gitt et snitt i modellen, beholder CamCraft Jump-forbindelsen. Straight garanterer derfor ikke sammenhengende mating over alle gap. Dette valget gjelder rasterløpene; geodesiske ringer beholder hoppene sine. Eldre prosjekter beholder Jump.

Når **Hop below clearance (Retract Z)** er slått på, går en forbindelse mellom to ringer på samme nivå i returhøyden. CamCraft kontrollerer den forbindelsen mot modellen med den sveipte kulen. Hvis forbindelsen ville berørt modellen, går den i stedet i sikkerhetshøyden. Bare høyden på den forbindelsen endres. En forbindelse som går klar av modellen, beholder returhøyden. Nedkjøringen til neste ring kontrolleres fra høyden som forbindelsen bruker.

Med en kulefres finnes det ingen kuttdybde: nivåene senkes med 2 x sqrt(verktøyradius x Cusp height), slik at kammen under kulen blir omtrent lik Cusp height (litt mer ved en grov Cusp height).

**Flat endefres eller torusfres (bare Waterline).** Velg mønsteret Waterline og angi en **Stepdown**. Hvert nivå fra Top til Bottom tas som snitt i hele sløyfer rundt delen med rette bevegelser, planlagt med fresens egen form, slik at slake områder mellom nivåene beholder trinnmerker. Verktøyet går i hurtiggang ikke lavere enn 1 mm over toppen av modellen og emnet, og går ned og opp i mating derfra. Nivåene planlegges på det importerte gitternettet og kontrolleres mot det, slik som for kulefresen: et standard STEP-gitternett kan ligge opptil 0.005 mm innenfor den sanne overflaten, så en bane som går klar av gitternettet, kan gå opptil så langt inn i CAD-modellen. Verify kontrollerer disse snittene for overskjæring med den virkelige fresen og måler emnet som de etterlater. Trinnmerker mellom nivåene vises som en merknad om kammer og stopper ikke postprosesseringen, så en ren Waterline kan postprosesseres. Gjenstående emne i et hjørne som er trangere enn fresen, meldes ("... mm left near move <n> where the flat or bull-nose cannot form the model") og stopper postprosesseringen: bruk et verktøy med en radius som passer i hjørnet. Alle andre mønstre avviser disse verktøyene med en melding som navngir dem. Fylling av åpninger, rampede innkjøringer, rette gapforbindelser, en angitt korde-toleranse, områdeinnstillinger, valgte flater, 'Do not touch'-elementer og valg av start- eller utkjøringspunkt avvises også for dem, med en melding som navngir det.

![CamCraft: parallelle 3D-passeringer for finbearbeiding som flyter jevnt over en kuleformet kuppel med en kulefres](../../../images/guide/op-3d-finish-parallel.png)

Mønstrene, i samme rekkefølge som i mønsterlisten:

- **Waterline:** ringer i konstant høyde, bare på veggene.
- **Parallel**, **Parallel - multi**, **Scallop:** først linjer over de flate områdene (langs én akse, begge aksene eller diagonalene), deretter tar ringene veggene. **Ramp** er Parallel med skrå innkjøringer alltid slått på.
- **Radial**, **Spiral**, **Morphed spiral:** radiale korder gjennom sentrum, én kurve som vikler seg innover, eller den kurven med avstander etter hellingen under den.
- **Contour**, **Project:** konsentriske sløyfer av modellens omriss, eller omrisset løftet opp på overflaten.
- **Steep and shallow:** ringene holder seg unna slake områder, og veggene får sin egen avstand (Steep stepover).
- **Blend:** linjene beholder de flate områdene, og ringene beholder hvert løp på områder som er brattere enn 30 grader, slik at båndet opp til 45 grader får snitt fra begge, og trappetrinnene i grensen skjæres bort.
- **Flat:** bare bunnflatene.
- **Pencil**, **Corner:** langs hvert konkave hjørne, der de renser bort det som en tykkere referansekule (Pencil) eller operasjonens egen kule (Corner) etterlater der.
- **Geodesic:** ringer som går utover fra modellens åpne kant langs overflaten. En lukket volumkropp har ingen åpen kant og avvises.
- **Morph:** waterline-ringene pluss en ledekurve midt mellom hvert par av nivåer.
- **Flow:** linjer langs overflatens egen retning; på områder uten noen slik retning blir de til det rette rasteret.

**Vanlige avvisninger:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"; "3D finish tolerance ... mm reaches the scallop ceiling"; "no surface reaches within one ball radius of the requested depths"; "... needs ... levels (cap ...): refine the spacing or the tolerance"; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"; "geodesic needs an open boundary to march from - this model is a closed shell"; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"; "pencil reference diameter ... does not exceed the op's ball".

3D Finish tar et startpunkt og et utkjøringspunkt. De velger hjørnet av Parallel-rasteret der snittet starter, og der den siste passeringen slutter. Et valg som rasteret ikke kan overholde, avvises med en melding som navngir det. En passering for finbearbeiding som slutter på en vegg, kan gjøre en retur: kontrollen tolker ikke lenger den returen som en hurtiggang i delen.

<a id="deburr"></a>

## Deburr (avgrading)

<!-- catalog:examples:start -->
**Eksempeltilfeller**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Visning av en verktøybane som følger eksponerte kanter på en 3D-modell.](../../../operation-paths.svg#Deburr)

**Til:** å bryte eksponerte kanter på modellen med en fasfres: randen på en åpen modell, eller en konveks knekk der to flater møtes. Konusen ligger på kantbruddet. Velg denne fremfor 2D Chamfer for et lett kantbrudd på modellens egne kanter i en hvilken som helst høyde; velg 2D Chamfer for en fas med angitt bredde og vinkel på valgte kanter.

**Valg:** kantkjeder velger bare de eksponerte kantene i disse kjedene. Med en hel modell, eller valg som ikke inneholder noen kantkjede, finner Deburr (avgrading) kantene automatisk. Valg av flater angir modellen; de begrenser ikke verktøyets bevegelse til den flaten. Begrensningsinnstillinger avvises: det finnes ikke noe område å avgrense. Dimensjonering og antall passeringer ligger på Geometry; det finnes ingen egen fane for Passes eller Lead in / Lead out.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Kantbruddmodus | Constant width (eller Constant depth) |
| Geometry (geometri) | Bredde på kantbrytning | 0.5; vises i modusen Constant width |
| Geometry (geometri) | Dybde på kantbrytingen | 0.25; vises i modusen Constant depth |
| Geometry (geometri) | Profil på kantbrytingen | Chamfer, fas (Round avvises med den nåværende fasfresen) |
| Geometry (geometri) | Antall passeringer | 1 (1 til 100) |
| Geometry (geometri) | Minste kantvinkel | 40 degrees for en ny operasjon |
| Geometry (geometri) | Hopp over runde hull | av; valgfri minste og største hulldiameter |
| Geometry (geometri) | Utilgjengelige kanter | Hopp over med merknad (eller Avvis) |
| Heights (høyder) | Øvre Z for vinduet / Nedre Z for vinduet | toppen av modellen / bunnen av modellen |
| Feeds (matehastigheter) | Mating / Nedstikksmating | 1200 / 300 |

Under **Geometry** holder **Constant width** fasens **kordebredde** over kanten. **Constant depth** holder den vinkelrette dybden fra den opprinnelige kanten til fasflaten. Ingen av dem er en direkte Z-forskyvning av verktøyspissen: CamCraft finner konusens kontakter med begge de tilstøtende flatene. En åpen rand bruker en ortogonal virtuell andre flate. En flate uten en gyldig konuskontakt avvises i stedet for å få et tilnærmet snitt.

For eksempel har en korde på 0.5 mm på en kant på 90-degree en vinkelrett kantbrytingsdybde på 0.25 mm. Sett **Number of passes** til 2 for å nærme deg denne kantbrytingen i to like store trinn, fra grunt til full størrelse. Hver passering gjør retur til sikkerhetshøyden før den går inn igjen. **Constant width** hopper over kiler som er spissere enn 30 degrees; **Constant depth** hopper over kiler som er slakere enn 150 degrees. Merknadene til banen rapporterer disse kantene som er hoppet over.

Planene **Window Top Z / Window Bottom Z** begrenser verktøyspissen, ikke selve kanten. En kant som går utenfor vinduet, klippes av langs sin egen linje. Hver passering må få plass: "a pass leaves the tip window" betyr at du må utvide vinduet eller bruke færre passeringer. **Round** er fortsatt ikke tilgjengelig med en fasfres med spiss konus: "a Round break profile needs a ball-tipped cutter"; velg **Chamfer**.

**Inkompatibel filendring:** prosjektformat versjon 76 lagrer de nye målene for kantbryting. Når en Deburr (avgrading) fra versjon 75 eller eldre lastes inn, multipliseres den gamle bredden med sqrt(2), slik at det gamle tilbakesettet gjøres om til kordebredde på en kant på 90-degree, og én fas-passering (Chamfer) med Constant width velges. For eksempel blir en gammel bredde på 0.5 mm til omtrent 0.7071 mm. Eldre bygg kan ikke lese det nyere prosjektformatet; behold en eldre kopi ved behov, og generer Deburr-operasjonen på nytt for å kontrollere de faktiske kontaktene med flatene før postprosessering.

Under Geometry legger **Exclude the picked edges** valgte kantkjeder til i listen over utelatte kanter. Utelatte kanter forblir skarpe, også når de samtidig er valgt for bearbeiding. Hvis en utelatt kjede mangler, avvises den, og meldingen navngir den.

Minste kantvinkel fjerner slake konvekse knekker fra det automatiske kantutvalget. Hullfilteret lar gjenkjente kanter på runde hull innenfor det oppgitte diameterområdet være. Disse to filtrene fjerner ikke en kant som er valgt uttrykkelig. Hver gruppe som hoppes over, gir en merknad til verktøybanen. Eldre filer uten en minstevinkel beholder null grader, slik at det automatiske kantutvalget deres forblir uendret. Et lagret utvalg av kantkjeder gir nå snitt bare på disse kantene og må genereres på nytt én gang.

**Unreachable edges** bestemmer hva som skjer med kanter som er brattere enn det konusen kan nå. **Skip with note** lar dem være og rapporterer antallet som er hoppet over. **Refuse** stopper genereringen, oppgir antallet og etterlater ingen verktøybane. Kanter utenfor høydevinduet teller ikke. Les merknadene før postprosessering.

**Vanlige avvisninger:** "Deburr rides its cone over the edge - it needs a chamfer mill" (avgrading krever en fasfres); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"; "deburr found no exposed edge inside the programmed window" (ingen utsatt kant i vinduet); "deburr clearance plane below the window top - the plunge would start inside the cut" (sikkerhetsplanet ligger under toppen av vinduet, så nedstikket ville starte inne i snittet).

Deburr (avgrading) tar et startpunkt og et utkjøringspunkt. Snittet tas først i kjeden nærmest startpunktet, fra den nærmeste enden av kjeden. Snittet i kjeden nærmest utkjøringspunktet tas sist. Et umulig valg avvises, og meldingen navngir det. Dette gjelder også et startpunkt og et utkjøringspunkt på samme kjede mens andre kjeder gjenstår.

## På en modell med redusert nøyaktighet

En STEP-modell som er importert grovere enn det importøren lover, merkes med redusert nøyaktighet. 3D Pocket (lommeoperasjonen) og 3D Finish kontrolleres fortsatt mot den, med toleransene strammet inn like mye som den er grovere: strengere, aldri løsere. Når overskuddet bruker opp en hel toleranse (for 3D Finish, operasjonens egen Cusp height, altså kamhøyde), avviser postprosessoren operasjonen: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Kontrollene i Deburr (avgrading) leser ikke overskuddet ennå, så operasjonen avvises på alle modeller med redusert nøyaktighet: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

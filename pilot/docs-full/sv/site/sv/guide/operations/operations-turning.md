+++
title = "Operationer för svarvning"
description = "Ett avsnitt per typ av svarvning: vad den är till för, dess viktigaste inställningar och standardvärden, vilket verktyg den använder och vilka avvisningar du mest sannolikt stöter på."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för typerna i gruppen **Turning** i menyfliksområdet för [operationer](@/guide/operations/_index.md): Planskärning, Profilgrovbearbetning, Profilfärdigbearbetning, Spårgrovbearbetning, Spårfärdigbearbetning, Avstickning, Gängning, Fas, Kona, Flerstick, Form och Urborrning. Menyfliksområdet visar dem i ett dokument för svarv eller fräs-svarv (drivna verktyg). Om själva flikarna, se den sidan; om vad en avvisning innebär i allmänhet, se [Att läsa en avvisning](@/guide/reference/refusals.md).

> **Två betydelser av "mill-turn".**
>
> - **Fräs-svarv (drivna verktyg)**: en svarv, eller ett multitaskingcenter för svarvning, som också fräser med drivna verktyg i sin revolver, vanligen med en C-axel och ibland en Y-axel. Detta är den maskintyp som CamCraft kallar **Mill-turn**: den inbyggda `millturn.mch` (Multitasking 5-axis) och fliken **Mill-turning** i menyfliksområdet.
> - **Svarvning i en fräs**: en fräs som används som svarv. Detaljen roterar i fräsens spindel, svarvverktygen står på bordet och varje verktyg har sitt eget arbetsoffset. Uppställningsläget är tillgängligt via MCP, efter utredningen i #2580. Det tillåter svarvning och en centrisk Borr-operation, men avvisar fräsning och borrning av tvärhål. Det fullständiga arbetsflödet för användargränssnitt och postning är ännu inte tillgängligt.
>
> I den här guiden avser "mill-turn" alltid typen med drivna verktyg.

Längder anges i mm (tum i ett tumdokument), matningar i mm/min (in/min). Standardvärdena nedan är de som en nyskapad operation börjar med: matning 1200, nedmatning 300, säkerhetsavstånd 25 över detaljämnets topp, Z för detaljens topp vid modellens topp, den låga höjden (Z för detaljens botten eller Z för avstickningsplanet) vid modellens botten och tolerans 0.05. Planskärning är undantaget: den börjar vid detaljämnets topp och utför planskärning ned till modellens topp. En operation som har bytt typ behåller de tal den redan hade.

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

## Det som alla typer av svarvning har gemensamt

**Start- och utkörningspunkter.** En typ av svarvning utgår från modellen roterad kring sin axel: dess gräns är den svarvade profilens egen silhuett, avläst mellan de två höjderna, och inställningarna för begränsning gäller inte. Alla typer utom Gängning har en **Start point** och en **Exit point** på fliken Geometry, båda en punkt i svarvens (Z, X)-plan (MCP: `picks`, där varje val anger sitt `z`, och radien avläses kring svarvaxeln). Det första sticket börjar i startpunkten och det sista sticket lämnar vid utkörningspunkten. Om ingen punkt anges är banan densamma som tidigare. Gängning behåller sin egen startregel. En punkt som inte kan användas avvisas med ett meddelande som namnger operationen och punkten:

- Planskärning, Profilgrovbearbetning, Profilfärdigbearbetning, Fas, Kona och Flerstick (typerna med nosskär): punkten måste ligga i luften, utanför materialet, snabbmatningen till och från den får inte korsa stången, och matningen mellan punkten och sticket måste hålla nosen borta från detaljen. En omöjlig punkt avvisas med ett meddelande som namnger den.
- Spårgrovbearbetning och Spårfärdigbearbetning: bladregeln prövar bladets bredd, inte en enda cirkel. Följande avvisas: en punkt innanför stångens radie eller före stångens fria ände med halva bladbredden, en snabbmatning som korsar stången, en matning vars band vidrör detaljen plus bearbetningstillägget (så att en sida av bladet skulle gå genom en spårvägg), en matning som inte kommer i bladets längdriktning och en punkt på en bladbana som har en båge.
- Avstickning behåller skårans centrum, bladets båda sidor och den valda biten; den slutliga kontrollen av skåran körs på hela banan. Formsvarvning behåller kronprofilen och det radiella sticket vid varje dal, och en ändring i Z körs i luften vid den valda radien. Urborrning tar en radie på den radiella ansättningen eller tillbakadragningen mellan den centrerade nosen och väggen och, vid den centrerade nosradien, ett Z längs den axiella vägen. Urborrning kontrollerar nosen, huvudet och skaftet mot detaljen, det obearbetade detaljämnet och de utförda sticken, och avvisar en diagonal väg som den inte kan bevisa. Kontrollen av hela vändskäret omfattar fasta fixturer och roterande spännbackar, och postningen upprepar den mot fixturens aktuella placering. Ett val kan avvisas intill ett lokalt steg eftersom säkerhetsavståndets hölje för de utvändiga typerna är konservativt.

**Verktyget.** Varje typ kontrollerar sin verktygstyp: Planskärning, Profilgrovbearbetning, Profilfärdigbearbetning, Fas, Kona och Flerstick tar ett svarvskär; Spårgrovbearbetning, Spårfärdigbearbetning och Avstickning ett spårblad; Gängning ett gängskär; Form ett formstål; Urborrning en borrstång. Ett felaktigt verktyg avvisas med ett meddelande som namnger det ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Skärets nosradie, bladets bredd, gängskärets bredd och profilvinkel samt formstålets bandbredd och kronradie ställs in på verktyget, inte på operationen.

**Spindelaxeln.** Svarven programmerar varje diameter kring världens Z via arbetsoffsetet. En detalj vars axel lutar från världens Z, eller ligger vid sidan av origo, mer än vad postprocessorn kan skriva avvisas, före genereringen och igen i postprocessorn: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (detaljens rotationsaxel är inte svarvens spindel; rikta in detaljens axel med världens Z och flytta arbetsoffsetet till den).

**Ythastighet och matning per varv.** Ett svarvskär, spårblad, formstål eller en borrstång kan ange data för svarvning på verktygssidan: **Surface speed** (m/min, ft/min i ett tumdokument), **Feed per rev** (mm/rev) och ett eget **Max rpm**. När den är angiven postar alla typer av svarvning utom Gängning konstant ythastighet (G96); utan den postas verktygets varvtal (G97). Gängning körs alltid med konstant varvtal: ett synkroniserat stick kräver det. Förslaget på fliken Feeds läser av detaljämnets svängdiameter; när det tillämpas ställer det in matningarna i mm/min som postas som tabellens matning per varv.

**Varvtalstaket.** En uppställning kan ange det högsta nominella varvtalet för sin chuck eller spännhylsa (raden för fastspänningsdon på sidan Setups). Konstant ythastighet begränsas till det lägsta av maskinens gräns, verktygets gräns och denna gräns. Ett avsnitt med konstant varvtal över gränsen nekas vid postprocessningen och begränsas aldrig i tysthet: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (operationen roterar arbetsstycket över det högsta varvtal som uppställningens fastspänningsdon tillåter; sänk verktygets varvtal eller ange chuckens verkliga märkvärde).

**Stålhållaren.** Kroppen på ett verktyg som hålls i svarven kontrolleras vid varje rörelse mot detaljämnet så som det ser ut i just det ögonblicket; endast den skärande delen får vidröra materialet.

**Inte på arbetsspindeln.** En svarvpostprocessor roterar arbetsstycket för svarvningstyperna och för en operation Borra på spindelaxeln. En typ för fräsning som skickas till en svarvpostprocessor nekas ("a <kind> operation would be posted on the work spindle
- ..."), såvida inte dess bana anger en C-vinkel: det är arbete med drivna verktyg, där verktyget roterar och arbetsstycket hålls i C.

## Planskärning

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Sidovy av radiella stick vid planskärning av änden på en roterande stång.](../../../operation-paths.svg#Facing)

**Används till:** planskärning av stångens ände vinkelrätt mot axeln, med stegvis inmatning från detaljens överkant till planskärningsplanet. Välj den för att rensa änden före profilbearbetningen; en profiltyp svarvar längs stången, inte tvärs över dess ände.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Planskärningsplan Z | 25 över detaljämnets överkant / detaljämnets överkant / modellens överkant |
| Höjder | Skärdjup (axiell ansättning per steg) | 0.5 |
| Stick | Tolerans | 0.05 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Skärdjupet måste vara mindre än två gånger skärets hörnradie, annars blir åsen mellan stegen stående.

**Vanliga avvisningar:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (skärdjupet går utöver nosens räckvidd; minska skärdjupet); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (planskärning är en båge, inte en linje; med den angivna nosradien blir nosen en matematisk punkt, och en punkt kan inte utföra planskärning); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (inget att planskära; planskärningsplanet ligger i höjd med eller över överkanten på både detaljen och dess detaljämne); "the facing ladder would run ... stations - the stepdown is far too fine ..." (stegen för planskärning skulle få för många stationer; skärdjupet är alldeles för litet).

## Grovbearbetning av profil

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Sidovy av på varandra följande stick för grovbearbetning utanför en svarvad profil.](../../../operation-paths.svg#ProfileRough)

**Används till:** grovbearbetning av den yttre profilen nedåt i en stege av radiella steg, så att ett skikt lämnas kvar till ett stick för slutbearbetning. Välj den före Slutbearbetning av profil; välj Flerstick för grovbearbetning och finbearbetning i en och samma operation.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Höjder | Skärdjup (radiellt skal per steg) | 0.5 |
| Höjder | Bearbetningstillägg | 0.25 |
| Stick | Tolerans | 0.05 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Verktyget går in med instick vid fönstrets ena ände och glider ut vid den andra.

Grovbearbetning av profil godtar en rotationssymmetrisk detalj med en kona och rätvinkliga ansatser. En generering som nekade en sådan modell för att dess normaler inte hade någon gemensam rotationsaxel passar nu om den gemensamma punkten för fasetternas normaler inom den vanliga avståndstoleransen, och använder den nya anpassningen endast när varje ursprunglig kontakt ligger kvar inom den toleransen. Bärnings- och avvisningskontrollerna behåller sina gränser, och en detalj med en stor klump utanför axeln avvisas fortfarande med ett meddelande som namnger den.

**Vanliga avvisningar:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (skärdjupet går utöver nosens räckvidd: en kula med den angivna radien klarar bara ett tunnare skal; minska skärdjupet); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (det angivna bearbetningstillägget är material att ta bort; själva profilen hör till sticket för slutbearbetning); "nothing to turn - the height window holds no length of the bar" (inget att svarva; höjdfönstret innehåller ingen längd av stången); "the roughing ladder holds no rung" (stegen för grovbearbetning har inget steg); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (stegen för grovbearbetning skulle få för många radiella steg; skärdjupet är alldeles för litet).

## Slutbearbetning av profil

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Sidovy av ett stick för finbearbetning längs en svarvad profil.](../../../operation-paths.svg#ProfileFinish)

**Används till:** en enda åkning med skärets nos längs den färdiga profilen. Välj den efter Grovbearbetning av profil (eller efter ett detaljämne som redan ligger nära måttet).

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Det finns inget skärdjup: mönstret är en enda åkning.

**Vanliga avvisningar:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profilbearbetning är en båge, inte en linje; med den angivna nosradien blir nosen en matematisk punkt, och en punkt kan inte följa en profil); "nothing to turn - the height window holds no length of the bar" (inget att svarva; höjdfönstret innehåller ingen längd av stången); "the turned profile has nothing to ride" (den svarvade profilen har inget att följa).

## Grovbearbetning av spår

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Sidovy av på varandra följande instick med ett blad tvärs över ett spår.](../../../operation-paths.svg#GrooveRough)

**Används till:** att sticka ner ett spår med ett spårstickblad, instick för instick, så att ett skikt lämnas kvar på väggarna och botten. Välj den framför Grovbearbetning av profil där profilen har en motsläppning (ett spår som ett skär med nos inte kommer åt); slutbearbeta med Slutbearbetning av spår.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Höjder | Skärdjup | 0.5 |
| Höjder | Bearbetningstillägg | 0.25 |
| Stick | Tolerans | 0.05 |
| Matningar | Matning vid instick | 300 |

Bladets bredd är skåran: spåret skärs med insticksmitter fördelade tvärs över fönstret.

**Vanliga avvisningar:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (fönstret är smalare än bladet: ett spår får inte plats där det begärdes); "a blade of width ... cuts no band ..." (ett blad med den bredden skär inget band); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (det angivna bearbetningstillägget är material att ta bort; botten är botten, och negativt tillägg finns inte); "grooving needs a positive stepdown" (spårstickning kräver ett positivt skärdjup); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (förflyttningen av centrum skulle kräva för många stick; bladet är alldeles för smalt för fönstret).

## Slutbearbetning av spår

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Sidovy av instick med ett blad till den färdiga spårbottnen.](../../../operation-paths.svg#GrooveFinish)

**Används till:** ett instick per centrumläge till spårets botten, utan tillägg. Välj den efter Grovbearbetning av spår.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Matningar | Matning vid instick | 300 |

**Vanliga avvisningar:** avvisningarna för fönster och blad i Grovbearbetning av spår, samt "nothing to groove - the height window holds no length of the bar" (inget spår att sticka; höjdfönstret innehåller ingen längd av stången).

## Avstickning

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Sidovy av en radiell avstickningsbana mot spindelaxeln.](../../../operation-paths.svg#Part)

**Används till:** att sticka av den färdiga detaljen från stången med ett spårstickblad, vid avstickningsplanet. Stegen går nedåt genom stångens hela höjd, och det sista steget för spetsen till axeln. Välj den sist.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Avstickningsplan Z | 25 över detaljämnets överkant / modellens underkant |
| Höjder | Skärdjup (radiell ansättning per steg) | 0.5 |
| Stick | Tolerans | 0.05 |
| Stick | Detaljen är | Kapad bit |
| Stick | Materialtillägg på baksidan | 0 |
| Matningar | Matning vid instick | 300 |
| Stångmatare | Ladda stång före skärningen / Stångframmatning | av / Matarstopp |
| Stångmatare | Lossa detaljen efter skärningen / Överför till motspindeln | av / av |
| Stångmatare | Sondbudget | Av |

**The part is** väljer vilken bit som är den färdiga detaljen. **Cut-off piece** behåller biten som kapas av från den fria änden. **Chuck piece** behåller biten i chucken och skär av en stump från den fria änden. Hela skåran ligger kvar på spillsidan av avstickningsplanet.

**Back stock** flyttar hela skåran bort från avstickningsplanet. Detaljen behåller så mycket material på sin ändyta för ett senare stick för planskärning. Noll lägger bladets sidoyta på planet.

Fliken Stångmatare formar ingen verktygsbana: den anger vilka signaler det postade programmet ger kring skärningen. **Transfer to sub-spindle** nekas vid programspärren på en maskin som inte anger någon andra spindel. En **Probe budget** postar en mätning av den färdiga detaljen och stoppar postprocessningen när material står ovanför modellen med mer än den angivna budgeten.

**Vanliga avvisningar:** "nothing to part - the parting plane stands off the end of the bar" (inget att sticka av; avstickningsplanet ligger utanför stångens ände); "nothing to part - the parting plane stands in the air past the bar's top" (inget att sticka av; avstickningsplanet ligger i luften bortom stångens överkant); "parting needs a positive stepdown" (avstickning kräver ett positivt skärdjup).

## Gängning

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vy av synkroniserade spiralformade stick för gängning på en roterande stång.](../../../operation-paths.svg#Threading)

**Används till:** gängning med enpunktsverktyg av en modellerad gänga (en roterad V-sektion) med ett gängskär, i stick med ökande djup. Varje stick går mot chucken.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Stick | Stigning | 2 |
| Stick | Djup | 1.08 |
| Stick | Ansättning | 0.4 |
| Stick | Gängriktning | Höger |
| Matningar | Matning / Nedmatning | 1200 / 300 |

V-formens vinkel kommer från verktyget (dess profilvinkel), inte från operationen. Högergänga postas med M03; vänstergänga med M04, med skäret monterat för omvänd rotation. Gängning postar ett konstant varvtal (G97).

**Repeat each depth**, som är avstängt som standard under Passes, upprepar varje stick för grovbearbetning med samma djup, flank och fas på skruvlinjen. Det upprepar inte sticken för finbearbetning eller fjädringssticken i botten. Utdata med G32/G33 innehåller de upprepade sticken; G76-cyklerna i Fanuc och Tormach PathPilot nekar alternativet, eftersom deras cykler skär varje djup för grovbearbetning en enda gång.

Med postalternativet Fanuc **G76** beskriver arbetsmånen för slutbearbetning och antalet fjädringsstick de verifierade sticken. Den förvalda metriska gängan skriver nu `R0.4` i stället för `R0`, för att undvika ett extra stick på fullt djup. G32 är fortfarande standardutdata. G76 nekar alternerande ansättning, en gänga med ett enda stick eller en dubblerad flankvinkel som inte är 0, 29, 30, 55, 60 eller 80 grader. Den nekar också ett schema med avrundade programord som inte kan stämma med det verifierade antalet stick. Detta är kontroller i programvaran; hur Fanucs flankmatning med G76 beter sig behöver fortfarande provköras i styrsystemet. Läs programmet och bekräfta styrsystemets cykel före bearbetningen.

Beräkningskärnan för gänga nekar en stigning, ett djup eller en ansättning som inte är ändlig och positiv, och en matning eller matning vid instick som inte är ändlig, och namnger värdet. Den skriver inga rörelser för dem.

**Vanliga vägransmeddelanden:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (det finns inget att gänga – i fönstret finns ingen gängbotten under stångens yta: gängning skär en MODELLERAD gänga); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (skäret har ingen passning för denna gängstigning – V-formen är bredare än det spår som det skulle skära); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (en gänga med detta djup på en stång med denna krönradie går förbi axeln); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (gängans djup ligger inom dess egen tolerans, så botten kan inte skiljas från krönet – gör gängan djupare eller toleransen snävare); "the bar's axis stands ... degrees off the spindle ..." (stångens axel avviker i vinkel från spindeln); "the thread would run more than ... turns ..." (gängan skulle få fler varv än tillåtet); "threading needs a positive pitch" (gängning kräver en positiv gängstigning; eller djup, eller djupmatning).

## Fas

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Sidovy av ett svarvningsstick över en modellerad fas.](../../../operation-paths.svg#Chamfering)

**För:** att med ett svarvningsskär följa en fas som modellen redan har, i en angiven vinkel. Välj den framför Profile Finish (slutbearbetning av profil) för att skära en enda modellerad kona för sig, inom ett smalt fönster.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Stick | Vinkel från cylinder | 45° |
| Matningar | Matning / Nedmatning | 1200 / 300 |

**Vanliga vägransmeddelanden:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (modellen är inte en fas med den vinkeln i detta fönster – dess yta avviker från den angivna konan vid den positionen; modellera ytan eller minska fönstret till den); "a chamfer of ... degrees is a face - facing is its own kind" (en fas med den vinkeln är en plan yta – planskärning är en egen operationstyp); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (en fas med den vinkeln är en cylinder – operationstypen hanterar bara en kona).

## Kona

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Sidovy av ett svarvningsstick längs en modellerad kona.](../../../operation-paths.svg#TaperTurning)

**För:** att med ett svarvningsskär följa en modellerad kona mellan två angivna diametrar.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Stick | Nedre diameter / Övre diameter | 20 / 16 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Diametrarna är ett löfte som modellen måste hålla inom toleransen.

**Vanliga vägransmeddelanden:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (modellen är inte den angivna konan – dess yta avviker från konlinjen vid den positionen; grovbearbeta stången nära den, eller lägg in konan som profil i modellen); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (diametern är inget giltigt mått – konans ändar ligger på axeln eller ...); "a taper that stands on the axis at both ends is a line, not a part ..." (en kona som ligger på axeln i båda ändar är en linje, inte en detalj).

## Multi-Pass

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Sidovy av stick för grovbearbetning och färdigbearbetning längs en svarvad profil.](../../../operation-paths.svg#MultiPassTurning)

**För:** grovbearbetning och färdigbearbetning av den yttre profilen i en enda operation: först stegen av stick från Profile Rough, sedan färdigbearbetningsstick som delar upp det kvarlämnade materialet mellan sig. Välj den framför paret Profile Rough och Profile Finish när ett och samma verktyg gör båda.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Stick | Skärdjup | 0.5 |
| Stick | Bearbetningstillägg | 0.25 |
| Stick | Stick för färdigbearbetning | 3 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

**Vanliga vägransmeddelanden:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (svarvning i flera stick utan något stick för färdigbearbetning lämnar materialet kvar – det är slutbearbetningen som skapar profilen); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (så många stick för färdigbearbetning är en poleringssekvens, inte ett program för svarvning – operationstypen begränsar antalet stick i stegarna); vägransmeddelandena för skärdjup och bearbetningstillägg i Profile Rough (grovbearbetning av profil).

## Form

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Sidovy av ett formverktyg som sticker in i ett krökt spår.](../../../operation-paths.svg#FormTurning)

**För:** att sticka in en modellerad form (ett roterat spår med krökt botten) med ett formverktyg vars slipade krön stämmer med den. Välj den framför Groove Rough (grovbearbetning av spår) när botten är en båge som formverktyget har.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Det finns inget djup att ställa in: modellen anger det, och krönet kommer från verktyget.

**Vanliga vägransmeddelanden:** "nothing to form - no surface stands ... down from the bar in this window ..." (det finns inget att forma – ingen yta ligger så djupt under stångens yta i detta fönster); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (ett krön med den radien är ingen båge alls – en plan botten kräver ett brett stickblad); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (ett så brett band är slipat bortom räckvidden för sitt eget krön – slipa smalare eller gör krönet flackare); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (fönstret innehåller fler formade ytor än denna kärna kan lägga i ett program för en operation; dela fönstret); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (krönet med passning mot botten vid den positionen ligger på axeln eller går genom den – det är ett hål, och hål är ett arbete för urborrning).

## Urborrning

<!-- catalog:examples:start -->
**Exempelfall**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Sidovy av en borrstång som följer väggen i ett befintligt hål.](../../../operation-paths.svg#BoringTurning)

**För:** svarvning av innerväggen i ett hål som detaljen redan har, med en borrstång vars nos följer väggen. Välj den för en innerdiameter som modellen har; där modellen är massiv på axeln vägrar operationen, eftersom urborrning inte borrar.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Detaljens överkant Z / Detaljens underkant Z | 25 över detaljämnets överkant / modellens överkant / modellens underkant |
| Stick | Tolerans | 0.05 |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Måttet som urborrningen håller bestäms av borrstångens nosradie, som ställs in på verktyget.

**Vanliga vägransmeddelanden:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (det finns inget för urborrning – inget öppet hålrum finns i fönstret: vid den positionen är axeln massiv metall, och den här operationen lovar inte att borra); "the window's bottom stands within the nose's reach of the hole's floor ..." (fönstrets underkant ligger inom nosens räckvidd från hålets botten); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (fönstrets överkant ligger inom nosens räckvidd från ett tak – sänk övre Z till högst det angivna värdet); "nothing to bore - the window holds no wall off the axis" (det finns inget för urborrning – fönstret innehåller ingen vägg utanför axeln).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

+++
title = "Matningar och hastigheter"
description = "Ythastighet, spånbelastning, ingrepp och spånförtunning, samt var CamCraft lagrar och begränsar dem."
weight = 1
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Matningar och hastigheter är de två tal som avgör om ett skär blir snabbt, rent och möjligt att genomföra utan skador: hur fort verktyget roterar och hur fort det förflyttas.

## Principerna

**Surface speed** är hur fort skäreggen rör sig genom materialet vid verktygets ytterdiameter. Den beror på arbetsstyckets material och verktygsmaterialet, inte på verktygets storlek. **Spånbelastning** (matning per tand, `fz`) är hur mycket material varje skäregg tar per varv. För lite gör att eggen gnider i stället för att skära och orsakar slitage på den; för mycket överbelastar den.

De två formlerna som omvandlar dem till maskininställningar:

- spindelvarvtal: `n = Vc x 1000 / (pi x D)`, med `Vc` i m/min, `D` i mm och `n` i rpm (i tumenheter `n = Vc x 12 / (pi x D)` med `Vc` i fot per minut och `D` i tum);
- matningshastighet: `vf = fz x z x n`, där `z` är antalet skär.

**Ingrepp.** Radiellt ingrepp (`ae`, sidosteget) är hur stor del av diametern som skär i sidled; axiellt ingrepp (`ap`, skärdjupet) är hur djupt. Stort axiellt djup med litet radiellt ingrepp är det vanliga sättet att utnyttja hela skärlängden.

**Spånförtunning.** När det radiella ingreppet är mindre än halva diametern lämnar varje skäregg skäret innan den har tagit en spåna med full tjocklek. Den verkliga spånan är tunnare än `fz`. För ett skär med rätvinklig ansats är förhållandet `2 x sqrt(r - r^2)`, med `r = ae / D`. För att behålla den avsedda spåntjockleken vid små sidosteg, höj den programmerade matningen med det inversa värdet av detta förhållande. Kompenseringen har en gräns: vid mycket små sidosteg skenar faktorn, så den begränsas.

**Matning vid nedstick och ramp.** Vid nedstick belastas verktyget axiellt, där en ändfräs är svagast och spånen inte kan komma ut, så nedstickets matning är mycket lägre än skärmatningen. En inkörning längs en ramp eller skruvlinje fördelar nedgången över en längre bana.

**Avläsa skäret.** Ett stadigt, jämnt ljud är rätt. Ett skrik eller vibrationer (chatter) betyder att hastigheten eller ingreppet är fel. Spånen ska komma av som rena, jämnt färgade lockar. Blå eller mörka spån i stål, eller smälta, hopsvetsade spån i aluminium, betyder för mycket värme för matningen. Detta är ledtrådar för de första skären, inte siffror.

**En mindre styv maskin** behöver mindre ingrepp och lägre matning innan den behöver lägre hastighet. Mindre radiellt ingrepp är oftast den första ändringen.

## Vad CamCraft gör

På en operations flik **Feeds**:

- **Spindle speed** visas och kan redigeras som rpm, eller som ythastighet utifrån verktygets diameter: m/min i ett dokument i millimeter, fot per minut vid ytan (SFM) i ett dokument i tum. Varvtalet lagras på verktyget.
- **Feed** och **Plunge feed** är separata värden på operationen.
- **Climb milling** är en kryssruta (se [Verktygsbanestrategi](@/guide/fundamentals/toolpath-strategy.md)).
- Gruppen **Cutting data** innehåller dokumentets material för arbetsstycket, verktygets eggmaterial (HSS eller hårdmetall) och antalet skär. När alla tre är angivna visar **Suggested** ett startvarvtal och en startmatning enligt formlerna ovan. Inget ändras förrän du klickar på **Apply suggestion**, och tillämpningen är ett enda steg som kan ångras.
- `camcraft-tools speeds` avvisar en verktygsdiameter som är noll, negativ, inte ändlig eller större än 1000 mm, och en diameter som är så liten att spindelvarvtalet eller matningen ger aritmetiskt spill (overflow). Då skrivs inget värde ut. Meddelandet om avvisningen anger verktygsmaterialet och diametern. Kommandot accepterar en diameter större än 0 och upp till 1000 mm. Även **Suggest feeds and speeds** i verktygsbiblioteket avvisar en diameter som inte är större än noll.
- Förslagets värden kommer från en liten inbyggd tabell över grupper av arbetsstycksmaterial, däribland metaller, plaster och träbaserade material för överfräsning, med försiktiga startvärden. De är en utgångspunkt, inte en gräns. Förslaget håller sig inom spindelgränsen för uppställningens maskin. Om ingen maskin är monterad håller det sig inom gränsen i standardmaskinfilen, som är den som postprocessorn kontrollerar uppställningen mot, så att det föreslagna varvtalet går att postprocessa. Anmärkningarna säger då detta ("no machine is mounted on this setup: the post checks it against the default machine file", det vill säga att ingen maskin är monterad i uppställningen och att postprocessorn kontrollerar den mot standardmaskinfilen). Tabellen täcker inte alla verktygstyper: när den inte kan ge något förslag säger den det och anger verktygstypen vid namn.
- Kompensering för spånförtunning tillämpas bara där operationen anger en optimal ingreppsbelastning. Det gör adaptiv grovbearbetning.
- Svarvverktyg kan ange konstant ythastighet och matning per varv; postprocessorn skriver då konstant ythastighet med en begränsning av det högsta varvtalet.

**Gränser som CamCraft upprätthåller.** Förslaget begränsas till det spindelvarvtalsområde och det matningstak som anges för den monterade maskinen, och varje begränsning nämns i förslaget. Oberoende av detta vägrar programspärren att postprocessa en operation vars verktyg går över eller under maskinens angivna varvtal, och en operation vars uppskattade spindeleffekt överstiger maskinens angivna effekt (bara när maskin, material, antal skär och ingrepp alla är angivna; CamCraft påstår inget utifrån ett värde som inte är angivet).

En uppställning som roterar arbetsstycket kan också ange en **varvtalsgräns för fastspänningsdonet** (chuckens eller spännhylsans märkvärde). Vid konstant ythastighet blir varvtalstaket det lägsta av maskinens, verktygets och fastspänningsdonets. Vid konstant varvtal avvisas en operation som överskrider den gränsen, och operationen namnges; varvtalet sänks inte till gränsen, eftersom skärningen planerades för det varvtalet. Detta gäller även svarvning i en fräs med detaljen i spindeln, vilket kräver spännhylsans märkvärde. Vanlig fräsning roterar inte arbetsstycket. Se [Uppställningar](@/guide/set-up/setups.md) och [Fastspänningsdon](@/guide/set-up/workholding.md).

CamCraft mäter inte ljud eller spånfärg och modellerar inte maskinens styvhet. Det är vid det första skäret du får veta om värdena stämmer.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

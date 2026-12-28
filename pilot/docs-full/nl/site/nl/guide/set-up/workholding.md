+++
title = "Werkstukopspanning en werkstukhouders"
description = "Bankschroeven, opspanplaten, accessoires, klauwplaten en geïmporteerde werkstukhouders, en wat de controles ermee doen."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Een werkstukhouder is staal dat de machine niet mag raken. CamCraft neemt hem mee in de botsingscontroles: de controle vóór het posten leest de werkstukhouders live uit, zodat een gereedschap of gereedschapshouder dat een bek van een bankschroef of een klem zou raken, wordt geweigerd en bij naam genoemd voordat er iets wordt gepost. Door de werkstukopspanning te modelleren wordt een verificatie pas echt betrouwbaar. Een werkstukhouder wordt nooit bewerkt; een bewerking waarvan de bron een werkstukhouder is, wordt geweigerd.

Alles hieronder wordt toegevoegd op het knooppunt {{ <icon name="tree-fixture" /> }} **Fixtures** van de opspanning in de browser (elke opspanning heeft zijn eigen knooppunt), en elke plaatsing of wijziging is één stap voor ongedaan maken. Elke actie heeft ook een MCP-tool, die bij elke soort wordt genoemd.

## Ingebouwde bankschroeven

**Add built-in vise…** opent een dialoogvenster met een lijst met maten (bekbreedte) en een lijst **5-axis self-centering**. Een standaardbankschroef heeft een vaste bek en een beweegbare bek; een zelfcentrerende bankschroef sluit beide bekken naar zijn midden, zodat het ruwe materiaal gecentreerd ligt. **Place** zet de bankschroef op de machine, passend gemaakt op het ruwe materiaal van de opspanning: het dialoogvenster toont vóór het plaatsen waar de bankschroef terechtkomt en hoe ver de bekken opengaan, of meldt dat de opspanning nog geen ruw materiaal heeft (het biedt dan **Open the Stock page** aan). Als **Fit to the stock** is aangevinkt, accepteert **Turn about Z (yaw)** kwartslagen (`0`, `90`, `180` of `270` graden), zodat de bekken in de Y- of X-richting klemmen; als het ruwe materiaal bij de huidige draaiing te breed is en een draaiing van 90 graden wel zou passen, noemt de weigering die draaiing.

Op de rij van de bankschroef wijzigt **Jaw opening** met **Set opening** de opening, en sluit **Open to stock** de beweegbare bek tegen het ruwe materiaal. MCP: `add_builtin_vise` (met optioneel `turn_deg` wanneer `fit_to_stock` true is), `set_vise`.

## Accessoires

**Add accessory…** voegt parallelblokken, een 1-2-3-blok, een trapblok, een kikkerplaat of een zachte bek toe, elk gegenereerd uit enkele maten die u later kunt wijzigen. MCP: `add_accessory`, `set_accessory`.

Een zachte bek kan uitgaan van een van negen standaardvoorinstellingen: bekken van 4 in van 4 x 2 x 1 en 4 x 1.5 x 1, een bek van 5 in van 5.2 x 2 x 1, bekken van 6 in van 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 en 6 x 2.5 x 1, en bekken van 8 in van 8 x 3 x 1 en 8 x 3 x 1.5 (lengte x hoogte x dikte, in inch). De lijst is een hulpmiddel, geen catalogus van een leverancier. Een bek legt ook de hartafstanden van de bouten, de schroef (platte tekst van ten hoogste 40 tekens) en het materiaal vast, `aluminum` of `steel`. De hartafstanden van de bouten moeten positief zijn en kleiner dan de bekbreedte. Nog niets leest het materiaal uit. MCP `add_accessory` accepteert `preset`; `add_accessory` en `set_accessory` accepteren `bolt_centres`, `screw` en `material`. Oudere projecten worden ongewijzigd geladen.

![Ingebouwde bankschroef van zes inch die het materiaal op parallelstukken vasthoudt, met gereedschapsbanen voor vlakfrezen en contour die vrij blijven van de bekken](../../../images/guide/workholding-vise-toolpath.png)

Hetzelfde dialoogvenster voegt een klauwplaat voor de draaibank toe: een 3-klauwplaat, een 4-klauwplaat of een klauwplaat met spantang. Als **Fit to the stock** is aangevinkt, sluit de klauwplaat op het ronde materiaal van de opspanning, met het voorvlak tegen de onderkant van het materiaal; het vakje is bij het openen al aangevinkt wanneer het materiaal rond is. Een klauwplaat met klauwen heeft nog twee keuzes:

- **Grip**: **Outside** (de klauwen sluiten op het werkstuk) of **Inside (in a bore)** (de klauwen gaan open in de boring van het werkstuk; de gripdiameter is die boring en de klauwen lopen er vanaf die diameter naar binnen). Een grip aan de binnenkant wordt op positie geplaatst, omdat het materiaal de boring ervan niet vermeldt.
- **Step height** en **Step depth**: getrapte klauwen. Het werkstuk rust op de trap, dus het voorvlak van een passend gemaakte klauwplaat ligt de traphoogte onder het materiaal. Laat beide op 0 staan voor vlakke klauwen.

## Opspanplaten en modulaire bankschroeven

**Add fixture plate…** voegt een rasterplaat (gereedschapsplaat) toe: afmetingen, steek van de gaten, afstand tot het eerste gat en schroefdraad. Posities op het raster worden benoemd zoals een cel in een spreadsheet. Een rij van een opspanplaat biedt **Add mod vise pair…**: een vast bekblok en een verstelbaar bekblok die in gekozen rastergaten worden vastgeschroefd, met **Place pair**. **Edit jaw block…** heeft **Set figures** en **Re-fit to stock**. Van een geïmporteerde opspanplaat kan het raster worden gedetecteerd. Ingebouwde opspanplaten worden massief getekend (gaten gevuld), wat voor de controles de veilige kant is. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Geïmporteerde werkstukhouders en de bibliotheek

**Import fixture…** leest een mesh- of STEP-bestand in als werkstukhouder. De stappen voor een model van een leverancier (controle van de eenheden, oriëntatie, plaatsing) staan op de [pagina over werkstukhouders van leveranciers](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** bewaart een werkstukhouder (er wordt eerst gevraagd voordat een item met dezelfde naam wordt vervangen) en **Insert from library…** plaatst een bewaarde werkstukhouder in een andere opspanning of een ander document. MCP: `add_fixture`.

De bibliotheekvensters tonen bovenaan het bibliotheekbestand en houden hun knoppen in een vaste voettekstbalk. **Save fixture to library** heeft een selectievakje voor elke werkstukhouder van de opspanning, een keuze **Placed by** (**Model origin** of **Bottom centre**) en een optionele **Note**. **Insert from library** toont de bewaarde werkstukhouders met hun aantal facetten en notitie, en vraagt de referentiepositie (X, Y, Z en drie draaiingen) waar de werkstukhouder in de opspanning komt. De vragen **Replace in the library** en **Delete from the library** openen boven het venster: verwijderen wijzigt het bibliotheekbestand en kan niet ongedaan worden gemaakt. Enter beantwoordt geen van beide vragen; klik op **Replace** of **Delete**, en Cancel of Escape houdt het venster open en sluit alleen de vraag.

Plaats een werkstukhouder op zijn rij met **Place…** (X, Y, Z en yaw) of met **Locate part…**, dat een vlak of hoekpunt van het stuk koppelt aan een vlak of hoekpunt van de werkstukhouder (een tot drie koppelingen, zoals een bodem, een bek en een aanslag). Een plaatsing waarbij het stuk of het materiaal in de werkstukhouder komt te liggen, geeft een waarschuwing die beide noemt, met een punt nabij de overlapping. Het is een waarschuwing, geen weigering, omdat een bankschroef vaak gesloten op een nominaal stuk wordt getekend.

## Werkstukopspanning bij het draaien

Een klauwplaat is een ingebouwd accessoire (hierboven) of een werkstukhouder die is geïmporteerd of uit de bibliotheek komt. Laat **Fixed (does not turn with the part)** uitgevinkt voor een klauwplaat, die met het stuk meedraait. Vink het aan voor een losse kop of een tafel, die stilstaat terwijl een draaitafel het stuk draait, en die in het machinecoördinatenstelsel wordt gecontroleerd.

Een opspanning voor een draaibank of draai-freesmachine (aangedreven gereedschappen) heeft ook **Workholding max rpm** op de pagina Setups (**Apply rpm** / **Clear rpm**), het nominale maximum van de klauwplaat of spantang. Dit wordt als volgt gehandhaafd:

- Constante snijsnelheid (G96) wordt begrensd tot het laagste van de maxima van de machine, het gereedschap en de werkstukopspanning.
- Een bewerking met constant toerental (G97) die daarboven ligt, wordt bij het posten geweigerd en nooit stilzwijgend begrensd: de bewerking is met dat toerental gepland, dus de correctie is aan u.
- Het draaien van het werkstuk om de C-as (aangedreven gereedschappen) wordt beoordeeld door de C-snelheid van de machine aan de limiet te toetsen.

MCP: `set_workholding_max_rpm`.

De body van een beitelhouder voor de draaibank wordt ook getoetst aan de werkstukopspanning van de opspanning: de klauwen van de klauwplaat, die met het stuk meedraaien, en staal dat stilstaat, zoals een losse kop of een vaste bril. Wanneer een 4de as die het werkstuk om X draait als indextafel indexeert, controleert de post of het draaiende werkstuk vrij blijft van het vlak waarop de draaitafel is vastgeschroefd en van de vaste werkstukhouders erlangs. Bij een botsing weigert de post en noemt die de botsing bij naam, en stilstaand staal dat de zwaaicontrole niet kan lezen, wordt genoemd als niet beoordeeld.

## Bovenfreesmachine en plasma

CamCraft heeft geen model van een vacuümtafel of lamellentafel. Voor een vlakke plaat op een bovenfreesmachine legt [Sheet job](@/guide/check-and-post/machines.md) de plaat vast, waar het Z-nulpunt ligt (de bovenkant van de plaat of de opofferplaat), de toegave voor het doorfrezen tot in de opofferplaat en de veiligheidsafstand tot de klemmen. Werkstukhouders zijn staal dat moet worden vermeden, dus een schroef of een klem kan worden gemodelleerd als een geïmporteerde werkstukhouder of een accessoire, en niets houdt de plaat voor u vast.

## Wanneer het uitgangsmateriaal verandert

Een werkstukhouder wordt één keer op het uitgangsmateriaal gepast. Hij verplaatst niet wanneer u later de maat of de plaats van het uitgangsmateriaal wijzigt. Als een bankschroef, parallelblokken, een plaat, een blok of een klauwplaat dan los staat van het uitgangsmateriaal of erin staat, zegt de kaart Issues welke dat is en hoeveel het scheelt, en wordt het posten tegengehouden. Druk op **Seat on the stock**, of op **Part hangs here** als niets het stuk draagt en de klauwen het vasthouden. Wanneer het uitgangsmateriaal helemaal uit de enige bankschroef of van het enige blok is geschoven, geeft de regel de afstand: pas de werkstukhouder opnieuw op het uitgangsmateriaal, of verplaats hem daarheen. Een klauwplaat die niet op het nieuwe uitgangsmateriaal kan sluiten, bijvoorbeeld op een rechthoekig blok, houdt het posten ook tegen: gebruik een klauwplaat of uitgangsmateriaal dat past, of toon de werkelijke klauwen met een geïmporteerde werkstukhouder. Het aanligvlak van een geïmporteerde of getekende werkstukhouder wordt hier niet gecontroleerd: controleer het zelf.

## Werkstukhouders die op elkaar staan

Op de machine staat een blok of een bankschroef op wat eronder ligt. Wanneer het model een opening toont tussen een werkstukhouder onder het stuk en de werkstukhouder daaronder, staat de onderste op de machine hoger dan in het model, en een gang zou hem kunnen raken. Het posten wordt dan tegengehouden: "is modelled 2.000 mm over fixture ... and stands on nothing" (is boven de werkstukhouder gemodelleerd en staat nergens op). **Issues** toont dezelfde regel. Corrigeer de hoogten met **Place…**. Als de opening ook op de machine aanwezig is, druk dan op **Gap is right**. Dat antwoord geldt alleen voor deze afstand: een andere opening vraagt het opnieuw. Wanneer een raster te veel vlakken heeft om te lezen, noemt de melding elke werkstukhouder die niet is beoordeeld: vergelijk die hoogten met de machine voordat u bevestigt. De onderste werkstukhouder staat op de tafel en heeft geen antwoord nodig. Een pen, een bout of een moer die alleen in de plaat hangt, draagt niets: de melding zegt dan dat de werkstukhouder er "rests only on" (alleen op rust), "which is not shown to stand" (waarvan niet is aangetoond dat hij staat). Alleen een vlak, horizontaal contact telt. Een ronde staaf, een V-blok of een wig "touches ... on a line or a slope only" (raakt alleen langs een lijn of een helling) of toont een afstand, ook wanneer de hoogte klopt: vergelijk het met de machine en druk op **Gap is right**. Een klem met lucht eronder wordt niet beoordeeld. MCP: `confirm_fixture_gap`.

## Tweede opspanningen

**New setup** met **Carry stock and WCS over** aangevinkt kopieert het uitgangsmateriaal en de nulpuntverschuiving; plaats de kopie opnieuw om het opnieuw opspannen te beschrijven. Een opspanning waarvan de materiaalbron is wat de eerdere opspanning heeft overgelaten, leest haar werkstukhouders ten opzichte van die overgenomen body. Een bek van een bankschroef of een klem die in materiaal zit dat de eerdere opspanning heeft laten staan, wordt geweigerd: de werkstukhouder van de opspanning "stands inside the stock carried from" (staat in het materiaal dat is overgenomen van) de eerdere opspanning, dus verplaats de werkstukhouder of controleer de opspanwijze opnieuw.

Ook **Fit to the stock**, **Open to stock** en het passen van de parallelblokken, de klauwplaat en de modulaire bankschroef gebruiken die overgenomen body. Wanneer de eerste opspanning de bovenkant heeft gevlakt en de tweede het stuk omdraait, staat de bankschroef onder de gevlakte kant en sluiten de klauwen op wat ertussen staat. Als een bewerking van de eerdere opspanning verouderd is, wordt het passen geweigerd met een melding die dit bij naam noemt: genereer die eerst, of plaats de bankschroef op positie.

Een ingebouwde bankschroef in zo'n opspanning moet bij dat uitgangsmateriaal staan. Het stuk moet op de bodem van de bankschroef liggen, of op parallelblokken die op de bodem staan, en beide klauwen moeten het raken. Zo niet, dan zegt de kaart Issues wat er mis is en hoeveel het scheelt, slaagt de Fixture check niet en wordt het posten tegengehouden. Er zijn twee antwoorden:

- **Seat on the stock** verplaatst de bankschroef met zijn parallelblokken en sluit de klauwen, in één stap voor ongedaan maken. Niets beweegt voordat u erop drukt.
- **Part hangs here** zegt dat niets het stuk draagt en de klauwen het op deze hoogte vasthouden, bijvoorbeeld omdat u de parallelblokken eruit hebt gehaald. Het geldt alleen voor de hoogte. Wanneer het uitgangsmateriaal, de klauwen, de parallelblokken of de bankschroef veranderen, vraagt CamCraft het opnieuw.

Een stuk dat zonder bankschroef op een plaat, een blok of parallelblokken ligt, moet er een van raken. Een klem of een aanslag op de plaat verandert dat niet. De nestbodem van een zachte bek telt ook. CamCraft controleert nog niet waarop de werkstukhouders staan: wanneer een bankschroef of een blok met een opening boven een plaat staat, zegt de post dat u die hoogten moet controleren.

Wanneer de eerdere opspanning het stuk heeft losgesneden uit zijn frame, wordt alleen het deel met het stuk vastgehouden. Het frame zit nog in het uitgangsmateriaal van de opspanning: geef de opspanning haar eigen uitgangsmateriaal om te klemmen waar het frame stond. Het aanligvlak van een geïmporteerde bankschroef wordt niet gecontroleerd, en de post meldt dat. Vergelijk het model met de machine en druk op **I checked the seat**: de regel verdwijnt totdat het uitgangsmateriaal, een stuk of een werkstukhouder verandert. Een ronde staaf die ligt en in een eerdere opspanning is bewerkt, heeft hetzelfde antwoord, omdat zijn ronde kanten slechts tot op ongeveer een halve millimeter bekend zijn. Bij een grotere afwijking wordt het posten tegengehouden, en de melding geeft de afstand. MCP: `seat_fixture`.

Zachte bekken voor bewerking 2 zijn een accessoire in de tweede opspanning. Zie [Opspanningen](@/guide/set-up/setups.md).

## Veelvoorkomende weigeringen

| U deed | U ziet | Oplossing |
|---|---|---|
| Een gereedschap of gereedschapshouder raakt een werkstukhouder | de probleemregel `<operation>: <hit>` van de controle bij het posten, die de beweging en het geraakte staal noemt | verplaats de werkstukhouder, of wijzig de gereedschapsbaan of het gereedschap |
| Een werkstukhouder kan niet worden beoordeeld (een open mesh) | de werkstukhouder wordt beoordeeld aan de hand van zijn omhullende box, die bij twijfel eerder een botsing aangeeft | repareer de mesh, of accepteer de box |
| Een werkstukhouder in het stuk of het materiaal geplaatst | waarschuwing: het stuk "would sit inside the fixture" (zou in de werkstukhouder zitten), of het materiaal "would sink into the fixture" (zou in de werkstukhouder wegzakken) | plaats opnieuw of koppel opnieuw |
| Gepost met een werkstukhouder die in het stuk of in het onbewerkte uitgangsmateriaal is getekend | werkstukhouder "is drawn inside" (is getekend in) het stuk of het uitgangsmateriaal, met een punt | zet de werkstukhouder waar hij op de machine staat, of corrigeer de maat ervan, het model of het uitgangsmateriaal |
| Werkstukhouder van een latere opspanning getekend in uitgangsmateriaal dat een eerdere opspanning kan hebben bewerkt | "not checked for steel inside the work" (niet gecontroleerd op staal in het werk), met de werkstukhouder en het uitgangsmateriaal | controleer of de werkstukhouder staat waar het uitgangsmateriaal is weggefreesd |
| Klauw van de klauwplaat in het materiaal van een overgenomen opspanning | werkstukhouder "stands inside the stock carried from" (staat in het materiaal dat is overgenomen van) de eerdere opspanning | verplaats de werkstukhouder |
| Een werkstukhouder is boven een opening gemodelleerd | werkstukhouder "is modelled N mm over fixture ... and stands on nothing" (is boven een werkstukhouder gemodelleerd en staat nergens op) | corrigeer de hoogten, of druk op **Gap is right** in Issues |
| Bankschroef gepast voordat de eerdere opspanning de aanlegkant ervan vlakte | "the stock that 'NAME' leaves starts N mm over its floor" (het uitgangsmateriaal dat 'NAME' overlaat, begint boven de bodem ervan) | **Seat on the stock** op de regel ervan in Issues |
| Het uitgangsmateriaal gewijzigd nadat u de bankschroef hebt gepast | "the stock starts N mm over the parallels" (het uitgangsmateriaal begint boven de parallelblokken), of "a jaw stands N mm off the stock" (een bek staat los van het uitgangsmateriaal) | **Seat on the stock** op de regel ervan in Issues |
| Passen in een opspanning waarvan eerdere bewerkingen verouderd zijn | het uitgangsmateriaal dat de eerdere opspanning overlaat "is not known" (is niet bekend) | genereer die bewerking en pas daarna opnieuw |
| G97 boven de nominale waarde van de klauwplaat | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (draait het werkstuk met N rpm, boven het maximum van M rpm van de werkstukopspanning van opspanning 'NAME') | verlaag het toerental van het gereedschap, of geef de werkelijke nominale waarde van de klauwplaat op |
| Draaien om de C-as boven de nominale waarde, of geen C-snelheid opgegeven | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (draait het werkstuk om de C-as ... boven het maximum van de werkstukopspanning van opspanning 'NAME'), of "the machine states no C rate" (de machine geeft geen C-snelheid op) | geef de werkelijke nominale waarde van de klauwplaat of de C-snelheid van de machine op |
| De opening van een geïmporteerde werkstukhouder gewijzigd | "is not a built-in vise (an imported fixture has a fixed shape)" (is geen ingebouwde bankschroef; een geïmporteerde werkstukhouder heeft een vaste vorm) | modelleer de opening die u gaat gebruiken, of gebruik een ingebouwde bankschroef |
| Een limiet onder 1 rpm of boven de bovengrens | "a workholding maximum must be at least 1 rpm" | typ een werkelijke nominale waarde |

## Weggelaten

Het bewerken van zachte bekken en de centers van de losse kop hebben geen eigen model in CamCraft. Een uitsteeklengte die korter is dan de diepte van een bankschroef, blijkt alleen doordat de gereedschapshouder of het gereedschap de bek raakt, niet uit een eigen melding.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

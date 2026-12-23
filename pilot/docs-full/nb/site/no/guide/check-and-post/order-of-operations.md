+++
title = "Operasjonsrekkefølge"
description = "Hvordan du setter operasjonene i en jobb i rekkefølge, og hvordan CamCraft hjelper deg å kontrollere rekkefølgen."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Rekkefølgen i et program er en maskineringsbeslutning, og den er en av de viktigste ferdighetene i CAM. De samme operasjonene i en annen rekkefølge kan gi raskere snitt, holde bedre, gi en penere overflatefinish eller knekke et verktøy. CamCraft poster operasjonene i den rekkefølgen prosjekttreet viser dem, så rekkefølgen du velger, er rekkefølgen maskinen kjører.

## Prinsipper, og hvorfor

- **Planfresing først.** Planfresing gir en plan referanseflate og en kjent Z. Hver dybde som følger, måles fra en overflate du har skåret, ikke fra et grovt sagsnitt.
- **Grovbearbeiding før finkutt.** Grovbearbeiding fjerner det meste av materialet og lar det stå igjen et jevnt bearbeidingsmonn. Finkuttet skjærer deretter med en lett, konstant belastning, noe som holder utbøyningen og verktøyets slitasje stabil og overflaten jevn.
- **Tunge snitt mens delen er stiv.** Fjern hovedmengden mens emnet fortsatt er en massiv blokk. Tynne vegger, høye ribber og små bosser kommer sist, for når de først står alene, bøyer de seg, vibrerer og kan flytte seg under snittet.
- **Store verktøy først, deretter små verktøy til det de lot stå igjen.** En stor fres rydder raskt, men kommer ikke inn i trange hjørner. En mindre fres rydder deretter bare opp i det som er igjen, så den bruker lite tid i snitt og får mindre slitasje.
- **Hull i trinn.** Punktmerk eller senterbor først, slik at boret starter riktig, bor deretter, og bruk så brotsj, utboring, gjengetapp eller gjengefres. Om du skal bore før eller etter en lomme på samme sted, avhenger av sponfjerningen og av gjennombruddet: boring først gir lommefresen et starthull, mens boring etterpå betyr at boret møter en plan bunn i stedet for en avbrutt.
- **Avfasing og avgrading sist.** Bryt en kant først etter at flatene som danner den, er ferdig bearbeidet, ellers etterlater neste passering en ny grad eller fjerner fasen.
- **Verktøyskift kontra gruppering etter formelement.** Å utføre alle operasjoner for ett verktøy samlet sparer verktøyskift. Å utføre alle operasjoner for ett formelement samlet kan spare omposisjonering og holder grovbearbeidingen og finbearbeidingen av et formelement nær hverandre i tid. Ingen av delene vinner alltid: foretrekk færre skift, med mindre delen flytter seg eller kjøles ned mellom passeringene som må stemme overens.
- **Grupper etter oppspenning.** Gjør i den første oppspenningen alt det den andre trenger for å holde og posisjonere delen: en ren nullpunktflate, en rettvinklet kant, en styreboring. Se [Oppspenninger](@/guide/set-up/setups.md).
- **Dreiing.** Plandrei enden, grovdrei utsiden, finkutt utsiden, stikk spor, skjær gjenge og stikk deretter av. Utfør innvendig arbeid (boring og utboring) før delen svekkes av dype spor eller et langt utstikk.
- **Flerakse.** Grupper passeringene som har samme tiltvinkel eller indekseringsvinkel, og ordne indekseringene slik at roteringsaksen beveger seg så lite som mulig.

Dette er vaner, ikke lover. En tynn, lang del kan være best å ferdigbearbeide midt i programmet for å holde den stiv, og et mykt materiale trenger kanskje ikke noe eget finkutt i det hele tatt. Velg ut fra delen du har foran deg.

## Hvordan CamCraft støtter rekkefølgen

### Endre rekkefølgen

Dra en operasjon i prosjekttreet for å flytte den, eller kall MCP-verktøyet `reorder_operation` for å flytte en operasjon foran eller bak en annen operasjon i samme oppspenning. Begge kjører den samme kommandoen som kan angres, så ett angretrinn tilbakestiller flyttingen. Å flytte en operasjon til en annen oppspenning avvises: operasjonen tilhører én oppspenning, så opprett den der i stedet.

Rekkefølgen lagres med prosjektet og er den eneste programrekkefølgen. Postingen leser den, og det gjør også simuleringen og restmaterialet, så det du ser i prosjekttreet, er det som postes og simuleres. Se [Posting](@/guide/check-and-post/posting.md).

### Senere operasjoner ser de tidligere

For selve operasjonstypene, se [Operasjoner](@/guide/operations/_index.md).

CamCraft utfører snittene i emnet fortløpende i programrekkefølge, så en operasjon ser materialet som de tidligere har etterlatt:

- **3D Pocket** har alternativet **Rest roughing**: en avsluttende trinnserie som med halve trinnet tar snitt i det nivåpasseringene lot stå igjen.
- Kontrollene av rekkevidde og holder for **Drill** leser overflaten som de tidligere operasjonene i oppspenningen etterlater. Boring etter en lomme vurderes mot bunnen av lommen, ikke den opprinnelige toppen av emnet.
- En ny oppspenning kan hente emnet sitt fra det oppspenningen før den etterlater, slik at verifiseringen, restmaskineringen og fiksturkontrollene i den oppspenningen ser den maskinerte delen. Se [Overføre emnet til neste oppspenning](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

På grunn av dette kan flytting av en operasjon endre hva en annen gjør. Etter en endring av rekkefølgen må du regenerere operasjonene etter den og kontrollere resultatet.

### Avvisninger som avhenger av rekkefølgen

CamCraft avviser heller enn å ta snitt etter et dårlig program (se [Lese en avvisning](@/guide/reference/refusals.md)). Noen avvisninger følger av rekkefølgen, fordi de vurderer verktøyet mot materialet som står på det tidspunktet:

- Et bor med skjærelengde som ikke når bunnen av hullet, avvises med en melding som for eksempel "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (verktøyets skjærespor rekker så langt; forbi dette går skaftet med mating inn i uskåret emne, altså en kollisjon). Fordi kontrollen leser emnet fra de tidligere operasjonene, kan det å flytte boringen til etter en lomme som har senket overflaten, oppheve avvisningen, og det å flytte den til før lommen kan få den tilbake.
- Et skaft eller en holder som står i friluft, fordi en tidligere operasjon i oppspenningen har fjernet materialet der, blir ikke avvist. CamCraft kontrollerer på nytt hver avvisning av skaft eller holder mot det de tidligere operasjonene lot stå igjen, slik den gjør for hurtigganger og innstikk. En avvisning blir stående for en hurtiggang, en bevegelse med helling og den første bevegelsen i en syklus, og overalt der det tidligere materialet ikke kan leses. En holder over materiale som fortsatt står der, avvises fortsatt.
- En gjengetapp vurderes ved gjengekjernen. En gjengetapp med så grov stigning at det ikke blir igjen noen kjerne, avvises med en melding som nevner den ved navn ("tap leaves no thread core").

Rekkefølgen vurderes også. En gjengetapp eller en gjengefres leses mot emnet som programmet foran den etterlater: et hull som ingen tidligere operasjon i oppspenningen har åpnet dypt nok, avvises med en melding som nevner hullet ("the hole at (x, y) is not drilled yet"). Legg rekkefølgen punktmerking, boring og deretter gjenge med gjengefres eller gjengetapp, og bruk simuleringen til å bekrefte.

Et gjennomgående hull kan munne ut i fri luft under delen. Når boret har gått gjennom en ørebrakett og inn i et mellomrom, for eksempel mellomrommet mellom de to ørene på en gaffel eller luften under et overheng, kan gjengetappen eller gjengefresen gå ned i det mellomrommet. Kontrollen leser materialet som de tidligere operasjonene faktisk har latt stå over hullet, ikke bare toppoverflaten. Emne som ikke er åpnet av noe bor, avvises fortsatt.

### Simuleringen som kontroll

Gå trinnvis gjennom **Simulate** i programrekkefølge før posting, og bruk **Deviate** for å se hvor det står igjen materiale, eller hvor programmet har tatt snitt inn i delen. En feil rekkefølge viser seg ofte der først: et verktøy i ledig kutt, et finkutt som møter en tykk skulder, et bor som går inn i uskåret emne.

## Et gjennomarbeidet eksempel

En liten plate, 80 x 50 x 20 mm, med en lomme, fire gjennomgående hull og en avfaset ytterkant. Et første utkast, i den rekkefølgen operasjonene ble laget:

| # | Operasjon | Verktøy |
|---|---|---|
| 1 | Avfasing av ytterkanten | 90 graders fasfres |
| 2 | Lomme (finkutt, full dybde) | 6 mm endefres |
| 3 | Bor fire hull | 8 mm bor |
| 4 | Planfresing av toppen | 50 mm fres for planfresing |
| 5 | Lomme (grov) | 12 mm endefres |

Etter at rekkefølgen er endret i utforskeren (eller med `reorder_operation`):

| # | Operasjon | Verktøy |
|---|---|---|
| 1 | Planfresing av toppen | 50 mm fres for planfresing |
| 2 | Lomme (grov) | 12 mm endefres |
| 3 | Lomme (finkutt) | 6 mm endefres |
| 4 | Bor fire hull | 8 mm bor |
| 5 | Avfasing av ytterkanten | 90 graders fasfres |

Hvorfor den andre rekkefølgen er bedre:

- Planfresingen flyttes til starten, slik at alle senere dybder måles fra toppen etter snittet.
- Lommen er delt i grovbearbeiding og deretter finkutt. Den store fresen tar mesteparten, og den lille bare renser opp og tar finkuttet, i stedet for at den lille fresen gjør alt.
- Hullene kommer etter lommen, slik at boret ikke blir avbrutt av en grov lommevegg, og rekkevidden til boret kontrolleres mot overflaten som nå står.
- Fasen lages sist, etter at toppflaten og lommekantene den bryter, er ferdigbearbeidet, slik at ingen senere passering etterlater en grad på den.
- De store verktøyene kjøres først, og den ømfintlige finbearbeidingen kjøres sist.

For å komme fra den første listen til den andre flytter du "Face top" (planfresing av toppen) og grovbearbeidingen av lommen øverst, deretter finkuttet av lommen og boringen, og "Chamfer outer edge" (fas på ytterkanten) til slutten. Simuler deretter og kontroller resultatet før postprosessering.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

+++
title = "Kontinuerlig 4-akset: drejeakseoperationer"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow og Rotary Guided: færdigbearbejdning og skrubning på en drejeakse."
weight = 3
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Ved kontinuerlig 4-akset bearbejdning drejer drejeaksen, mens værktøjet tager snit. I CamCraft omfatter det fem **Rotary**-operationer: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow og Rotary Guided. De første tre bearbejder en omdrejningsform, f.eks. en aksel eller et knastråemne. Rotary Flow bearbejder båndet mellem valgte styrekæder; Rotary Guided kører gennemløb i maskindelens længde, styret af valgte styrekæder. Deres indstillinger, standardværdier og afvisninger findes i referencen [Operationer til fleraksebearbejdning](@/guide/multi-axis/operations-multiaxis.md); denne side dækker det, som referencen ikke gør: hvordan aksen passer sammen med maskinen, tilspænding, postprocessorer og en gennemgået opskrift.

## Sådan findes aksen

På fanen Passes angiver **Rotation axis** operationens akseretning. Uden en akse for operationen bruger CamCraft den monterede maskines drejeakselinje gennem nulpunktforskydningen. Hvis ingen af delene er angivet, tilpasser programmet aksen ud fra gitteret. Modellen skal stemme overens med den fundne akse. En uoverensstemmelse afvises med en meddelelse, der nævner den.

Placér nulpunktforskydningen på drejeaksens centerlinje. På et A-bord om X løber aksen langs X. Det postede bogstav kommer fra den monterede maskine: A på Doosan DNM, microARC 4 eller HRT210, og C på `millturn.mch`. Maskinkontrollen ved postning vurderer stadig rækkevidde og vandring.

## Tilspænding ved en drejeaksebevægelse

`tormach.cps` bruger tilspænding i invers tid (`G93`) til simultane A-om-X-bevægelser. Bevægelsens tid er den længste af to: den tid, værktøjet er om at køre langs den postede bane med operationens tilspænding, og den tid, A er om at dreje med den hastighed, som maskinfilen angiver. En bevægelse, der kun drejer A, forbliver i `G94` med F i grader pr. minut. `G94` kommer tilbage før hver bevægelse, der ikke er en `G93`-tilspænding, og ved sektionens afslutning. Maskinfilen skal angive A-hastigheden (`max_normal_speed`), ellers afviser postprocessoren. [Dit første kontinuerlige 4-aksede program](@/guide/getting-started/first-continuous-4axis-part.md) gennemgår et sådant program linje for linje.

`haas.cps` bruger den samme tidslov for en A om X, med tre forskelle, der stammer fra Haas' manualer. En bevægelse, der kun drejer A, er også en `G93`-bevægelse: i `G94` omsætter styringen F til en A-hastighed via Setting 34 (maskindelens diameter), som postprocessoren ikke kan se. En ilgang, der drejer A, er en `G93 G1` med maskinens hurtigste angivne lineære tilspænding, ikke en `G0`: i ilgang ankommer Haas-akserne på forskellige tidspunkter. F-ordet er højst 45000, det største `G93`-F, som Haas NGC-manualen tillader. Med indstillingen **Use rotary brake codes** kommer M11 før den første `G93`-bevægelse og M10 efter `G94`.

De andre medfølgende postprocessorer skriver et almindeligt F-ord uden omregning til invers tid eller grader pr. minut for en bevægelse med drejning. Hvor maskinfilen angiver en drejeakses hastighed, vurderer maskinkontrollen bevægelsen i forhold til den, og `fanuc-lathe.cps` afviser en ilgang på C-aksen, når maskinen ikke angiver en C-hastighed. For disse postprocessorer gælder, at en styring, der kræver tilspænding i invers tid til simultane bevægelser, ikke kan bruge det postede program, som det er.

## Postprocessorer til kontinuerlige drejeaksebevægelser

Postprocessorer med TCP-output skriver en drejeakse, der ændrer sig under skæring: `fanuc.cps` og `doosan-dnm.cps`. `tormach.cps` skriver en A om X, der ændrer sig inden for en operation, uden TCP: den omregner selv hvert punkt til bordets koordinatsystem, lader A tælle videre forbi 360 (PathPilot nulstiller ikke A efter en omgang) og skriver de bevægelser, der drejer A, i invers tid (`G93`), begrænset af tilspændingen og af maskinens angivne A-hastighed. `haas.cps` poster også kontinuerlige A-om-X-bevægelser uden TCP, med tilspændingsreglerne ovenfor. Postprocessorer, der ikke understøtter den tilstand, afviser den. Se [Maskiner, kinematik og TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Drejeakseoperationerne kører en radial feltkontrol: fræserens bånd mod den tilpassede overflade, materialet og maskindelen, for utilsigtede indskæringer. Hvis et gitter er importeret grovere end lovet, trækkes det overskydende fra kontrollens tilladte afvigelse, og ud over det afvises operationen. Materialet er opspændingens massive materialeemne.

## Endeflader og centrerpatronen

Rotary Parallel færdigbearbejder hele modellen, og det omfatter dens to endeflader, helt ind til aksen. En stang på en drejeakse holdes i den ene ende. Hvis modellen slutter dér, hvor stangen fortsætter ind i centrerpatronen, er et gennemløb på den endeflade et snit gennem stangen. Rotary Parallel læser derfor materialet. Hvor materialet fortsætter mere end én værktøjsdiameter forbi en ende af modellen, går kuglens centrum ikke forbi den ende: endefladen efterlades, og en note på operationen nævner enden. Hvor materialet slutter sammen med modellen eller fortsætter én værktøjsdiameter eller mindre, skæres endefladen helt ind til aksen. Gør materialet lige så langt som den virkelige stang, så CamCraft ser det materiale, der er der, og afprøv et program med et luftsnit. Ingen indstilling ændrer denne regel.

Rotary Offset bruger to omdrejninger af drejeaksen for hvert niveau, der tager snit. Den medfølgende microARC 4-fil angiver ingen vandringsgrænse for A og tillader kontinuerlig optælling af A. Den tidligere afvisning ved vandring uden for -360..360 gælder ikke længere. En brugerdefineret maskinfil kan angive vandring for A; postprocessoren afviser en tælling ud over den grænse. Dette verificerer ikke styringens indstillinger, kabler eller emneholdere på en virkelig maskine.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## En drejeakse i højre side af bordet

Gennemgangene ([indekseret](@/guide/getting-started/first-4axis-part.md) og [kontinuerlig](@/guide/getting-started/first-continuous-4axis-part.md)) placerer centrerpatronen i -X-enden: X0 er ved stangens frie endeflade, og stangen løber mod -X. En microARC 4 kan også sidde i højre side af bordet. Så er centrerpatronen i +X-enden, og stangen løber mod +X fra X0. Det, der ændres:

1. **Maskinfil.** Fortegnet på drejeaksens `axis`-vektor er omløbsretningen for A (`assets/machines/AGENTS.md`). I højre side er enheden vendt om, så enderne har byttet plads, og derfor drejer en positiv A maskindelen den modsatte vej om maskinens +X. Montér **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Det er filen til venstre side `tormach-770mx-microarc4.mch` med `"axis": [-1.0, 0.0, 0.0]` på delen `arc4`. Tormach-postprocessoren skifter fortegn på sine A-ord for denne fil: en vipning på 90 grader postes som `G0 A-90` (fastholdt af `a_reversed_a_vector_posts_the_angle_negated` i `crates/app/tests/tormach_fourth_axis.rs`). Afgør det ikke alene ud fra bordets side: afgør det med MDI-kontrollen nedenfor.
2. **Maskindelens orientering.** Placer stangens frie endeflade i G54 X0 og enden ved centrerpatronen i +X. Y0 og Z0 bliver på A-centerlinjen som før. Placer modellen og råemnet, så stangen går mod +X fra X0, som den sidder på maskinen. Rotary Parallel bearbejder ikke modellens endeflade ved centrerpatronen, nu enden i +X, når råemnet fortsætter forbi den med mere end én værktøjsdiameter; noten på operationen nævner enden. Gør råemnet lige så langt som den rigtige stang.
3. **Kontrollér omløbsretningen for A på maskinen.** Kør i MDI `G0 A90` fra A0, med værktøjet godt fri. Hvis den side, der vender mod maskinens forside (-Y), kommer op øverst, skal du bruge `tormach-770mx-microarc4.mch`. Hvis bagsiden (+Y) kommer op, skal du bruge filen til højre side. Postprocessér igen efter en ændring. Kør ikke programmet, før denne kontrol er bestået.

**Det giver postprocessoren.** Maskindelen fra [den indekserede gennemgang](@/guide/getting-started/first-4axis-part.md), vendt ende for ende over på højre side med filen til højre side, udlæser programmet til venstre side med ændret fortegn på hvert X-, Y-, I- og J-ord. Z-ordene ændres ikke. A-ordene til venstre side er `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. På højre side er de de samme, men fladen under stangen udlæses som `G0 A-180`. Det er den samme position som A180, men fra A90 drejer drejeaksen 270 grader den modsatte vej, ikke 90 grader. Z står på `G53 G0 Z0` før hver indeksering. Testen `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) fastholder dette.

Denne side har endnu ingen aflæsning fra simulatoren for et program til højre side og ingen for en PathPilot-indstilling, der også vender A om. Hvis du angiver en sådan indstilling på styringen, bliver A vendt om to gange (én gang i postprocessoren, én gang i styringen), så brug kun én af de to, og afprøv det med MDI-kontrollen ovenfor og et luftsnit.

## Opskrift: færdigbearbejdning af en aksel på et A-bord

1. Monter Doosan DNM- eller microARC 4-maskinen og den tilhørende postprocessor.
2. Importér akslen med dens akse langs X, og placer nulpunktforskydningen på drejeaksens centerlinje.
3. Tilføj **Rotary Offset** til skrubning: angiv den radiale **Stepdown** og den øverste og nederste station.
4. Tilføj **Rotary Parallel** med kugleværktøjet, Cusp height 0.05, føringsvinkel og sidevipning på nul.
5. Kør begge, og læs eventuelle afvisninger. Postprocessér med Doosan-postprocessoren.

Hvis du vil skrubbe med de samme gennemløb, som færdigbearbejder maskindelen, skal du angive en **Stepdown (radial)** på fanen Passes i en Rotary Parallel i stedet for Rotary Offset, med en **Stock to leave** til færdigbearbejdningen. Den tager så snit med sine gennemløb i niveauer, fra råemnets ydre radius ned til sletspånen, og springer de bevægelser over, der kun ville skære i luft. Færdigbearbejd med endnu en Rotary Parallel uden skæredybde. Se [Skæredybde i Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Vælg **Rotary Flow** i gruppen **Multi-axis** i desktopprogrammet, eller opret en `rotary_flow`-operation via MCP. Brug en kuglefræser som værktøj, og vælg ledekæder på modellen. To kæder afgrænser ét bånd; med tre eller flere bearbejdes på hinanden følgende bånd. Én skrueformet kæde kan definere en hel omdrejning. Operationen kontrollerer det volumen, kuglen overstryger, mod maskindelen. Dens betjeningselementer for akserne, indstillinger og afvisninger findes i [referencen for Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Hvis du vil skrubbe en maskindel, der ikke er rund (en oval, en maskindel med knaster, et skovlblad), ud af stangmateriale, skal du angive en **Stepdown (radial)** på fanen Passes. Operationen tager så snit i det samme mønster i niveauer, der hver holdes én skæredybde inden for niveauet ovenover, fra råemnets ydre radius ned til sletspånen, og springer de bevægelser over, der kun ville skære i luft. Et bånd, der ikke dækker hele råemnet, efterlader en væg ved siden af sig, som skaftet på et dybt niveau kan ramme: verificeringen blokerer så for postprocesseringen. Færdigbearbejd derefter med endnu en Rotary Flow uden skæredybde. Se [Skæredybde i Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Vælg **Rotary Guided** i gruppen **Multi-axis** i desktopprogrammet, ved siden af Rotary Flow, eller opret en `rotary_guided`-operation via MCP. Brug en kuglefræser som værktøj, og vælg en eller flere ledekæder på modellen, f.eks. en sporkant på en snoet stang. Hvert gennemløb går langs maskindelens længde i én retning, bøjet ligesom ledekæderne: ledekæderne styrer gennemløbene og afgrænser ikke området. Gennemløbene dækker maskindelen hele vejen rundt; et **Axial window** på fanen Passes begrænser dem langs aksen.

En gennemarbejdet opskrift på en stang, hvis snoning skifter omløbsretning:

1. Monter stangen på A-aksen som til Rotary Parallel, med et rundt råemne uden om den.
2. Tilføj **Rotary Guided** med et kugleværktøj (for eksempel en 6 mm kugle).
3. På fanen Geometry skal du vælge kantkæderne for ét spor: kanter, der løber langs stangen i gennemløbenes retning, ikke endesløjferne (dem tager Rotary Flow). Ctrl+klik tilføjer hvert stykke af sporkanten, og mærkaterne viser **Guide 1**. Vælg en anden kæde til **Guide 2**, hvor den første ikke rækker langs aksen; ledekæder med overlapning langs aksen skal sno sig ens, ellers afviser operationen dem og nævner dem ved navn.
4. Angiv **Cusp height** (eller en fastsat **Stepover**) og, hvis kun en del af længden skal bearbejdes, **Axial window**.
5. Generér. Noterne angiver, hvor snoningen skifter omløbsretning; A-aksen vender retning dér. Postprocessér med Tormach PathPilot-postprocessoren: det er den postprocessor, som referenceprogrammet og katalogeksemplet for denne type er fastlåst til.

Hvis du vil skrubbe stangen med de samme gennemløb før færdigbearbejdningen, skal du angive en **Stepdown (radial)** på fanen Passes i en første Rotary Guided, med en **Stock to leave** til færdigbearbejdningen. Den tager snit med gennemløbene i niveauer, der hver holdes én skæredybde inden for niveauet ovenover, fra råemnets ydre radius og nedefter, og springer luften over. Den kræver opspændingens råemne og en kuglefræser med centerskær. Færdigbearbejd derefter med endnu en Rotary Guided uden skæredybde. Se [Skæredybde i Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

En endesløjfe eller en anden ledekæde, der vender tilbage langs aksen, to ledekæder, der er i modstrid ved samme station, et fladt værktøj og en fastsat føringsvinkel eller sidevipning afvises, og de nævnes ved navn. Indstillingerne og den fulde liste findes i [referencen for Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Ikke implementeret

- Vikling af en 2D-tegning (graveringstekst eller et mønster) omkring en cylinder. Engrave og Trace tager snit i flade planer; ingen operation ruller en tegning ud på en drejeakse.
- Invers tid-tilspænding for vilkårlige drejeaksekonfigurationer. De kontinuerte tilstande for Tormach og Haas dækker et A-bord om X.
- En indstilling for en aksial grænse for Rotary Parallel. Råemnet alene afgør, hvilken endeflade der ikke bearbejdes.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

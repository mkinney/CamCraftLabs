+++
title = "Kontinuerlig 4-akse: operasjoner med roteringsakse"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow og Rotary Guided: finbearbeiding og grovbearbeiding på en roteringsakse."
weight = 3
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Ved kontinuerlig 4-aksebearbeiding dreier roteringsaksen mens verktøyet tar snitt. I CamCraft omfatter dette fem **Rotary**-operasjoner: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow og Rotary Guided. De tre første bearbeider en omdreiningsform, for eksempel en aksel eller et råemne til en kam. Rotary Flow bearbeider båndet mellom valgte styrekjeder; Rotary Guided kjører passeringer i delens lengderetning, styrt av valgte styrekjeder. Innstillingene, standardverdiene og avslagene deres står i referansen [Flerakseoperasjoner](@/guide/multi-axis/operations-multiaxis.md); denne siden dekker det referansen ikke tar med: hvordan aksen henger sammen med maskinen, mating, postprosessorer og et gjennomarbeidet eksempel.

## Hvordan aksen finnes

På fanen Passes angir **Rotation axis** operasjonens akseretning. Uten en akse for operasjonen bruker CamCraft den monterte maskinens roteringsakselinje gjennom nullpunktsforflytningen. Når ingen av delene er angitt, tilpasser programmet aksen ut fra gitternettet. Modellen må stemme overens med den fastsatte aksen. Et avvik avvises med en melding som navngir det.

Plasser nullpunktsforflytningen på roteringsaksens senterlinje. På et A-bord om X går aksen langs X. Bokstaven som postprosesseres, kommer fra den monterte maskinen: A på Doosan DNM, microARC 4 eller HRT210, og C på `millturn.mch`. Maskinkontrollen ved postprosessering vurderer fortsatt rekkevidde og vandring.

## Mating ved en bevegelse med roteringsaksen

`tormach.cps` bruker invers tidsmating (`G93`) for simultane A-om-X-bevegelser. Tiden for bevegelsen er den lengste av to: tiden verktøyet bruker langs den postprosesserte banen med operasjonens matehastighet, og tiden A bruker på å dreie med hastigheten som maskinfilen angir. En bevegelse som bare dreier A, blir værende i `G94` med F i grader per minutt. `G94` kommer tilbake før hver bevegelse som ikke er en `G93`-mating, og ved slutten av seksjonen. Maskinfilen må angi A-hastigheten (`max_normal_speed`), ellers avviser postprosessoren. [Ditt første program med kontinuerlig 4-akse](@/guide/getting-started/first-continuous-4axis-part.md) går gjennom et slikt program linje for linje.

`haas.cps` bruker den samme tidsregelen for en A om X, med tre forskjeller som kommer fra Haas sine håndbøker. En bevegelse som bare dreier A, er også en `G93`-bevegelse: i `G94` regner styringen om F til en A-hastighet ved hjelp av Setting 34 (delens diameter), som postprosessoren ikke kan se. En hurtiggang som dreier A, er en `G93 G1` med maskinens høyeste angitte lineære matehastighet, ikke en `G0`: i hurtiggang kommer Haas-aksene fram til ulik tid. F-ordet er høyst 45000, den største `G93`-F-verdien som Haas NGC-håndboken tillater. Med alternativet **Use rotary brake codes** kommer M11 før den første `G93`-bevegelsen og M10 etter `G94`.

De andre medfølgende postprosessorene skriver et vanlig F-ord uten omregning til invers tid eller grader per minutt for en bevegelse som dreier en roteringsakse. Der maskinfilen angir hastigheten for en roteringsakse, vurderer maskinkontrollen bevegelsen mot den, og `fanuc-lathe.cps` avviser en hurtiggang med C-aksen når maskinen ikke angir noen C-hastighet. Med disse postprosessorene kan en styring som krever invers tidsmating for simultane bevegelser, ikke bruke det postprosesserte programmet slik det er.

## Postprosessorer for kontinuerlige bevegelser med roteringsakse

Postprosessorer med TCP-utdata skriver en roteringsakse som endrer seg under skjæring: `fanuc.cps` og `doosan-dnm.cps`. `tormach.cps` skriver en A om X som endrer seg inne i en operasjon uten TCP: den regner selv om hvert punkt til maskinbordets koordinatsystem, lar A telle videre forbi 360 (PathPilot ruller ikke A over til null), og skriver bevegelsene som dreier A, i invers tid (`G93`), begrenset av matehastigheten og av maskinens angitte A-hastighet. `haas.cps` postprosesserer også kontinuerlige A-om-X-bevegelser uten TCP, med matingsreglene ovenfor. Postprosessorer som ikke støtter denne modusen, avviser den. Se [Maskiner, kinematikk og TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operasjonene med roteringsakse kjører en radial feltkontroll: freserens bånd mot den tilpassede overflaten, emnet og delen, for å finne innskjæringer. For et gitternett som er importert grovere enn lovet, trekkes det overskytende fra det avviket kontrollen tillater, og er det overskytende større enn dette, avvises operasjonen. Emnet er oppspenningens emnevolum.

## Endeflatene og chucken

Rotary Parallel finbearbeider hele modellen, og det omfatter de to endeflatene, helt inn til aksen. En stang på en roteringsakse holdes i den ene enden. Hvis modellen slutter der stangen fortsetter inn i chucken, vil en passering på den endeflaten være et snitt gjennom stangen. Rotary Parallel leser derfor emnet. Der emnet fortsetter forbi en ende av modellen med mer enn én verktøydiameter, går ikke sentrum av kulen forbi den enden: endeflaten blir stående, og et notat på operasjonen navngir enden. Der emnet slutter sammen med modellen, eller fortsetter med én verktøydiameter eller mindre, går snittet på endeflaten helt inn til aksen. Lag emnet like langt som den virkelige stangen, slik at CamCraft ser materialet som er der, og prøv ut et program med en prøvekjøring i luft, uten kontakt med materialet. Ingen innstilling endrer denne regelen.

Rotary Offset bruker to omdreininger av roteringsaksen for hvert nivå som gir snitt. Den medfølgende filen for microARC 4 angir ingen vandringsgrense for A og tillater kontinuerlig A-telling. Det tidligere avslaget for vandring utenfor -360..360 gjelder ikke lenger. En egendefinert maskinfil kan angi vandringen for A; postprosessoren avviser en telling forbi den grensen. Dette verifiserer ikke styringens innstillinger, kablene eller fiksturene på en virkelig maskin.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## En roteringsakse på høyre side av maskinbordet

Gjennomgangene ([indeksert](@/guide/getting-started/first-4axis-part.md) og [kontinuerlig](@/guide/getting-started/first-continuous-4axis-part.md)) setter chucken i -X-enden: X0 er ved den frie endeflaten på stangen, og stangen går mot -X. En microARC 4 kan også stå på høyre side av maskinbordet. Da er chucken i +X-enden, og stangen går mot +X fra X0. Dette endres:

1. **Maskinfil.** Fortegnet på roteringsaksens `axis`-vektor er retningssansen til A (`assets/machines/AGENTS.md`). På høyre side er enheten snudd ende for ende, slik at en positiv A dreier delen motsatt vei om maskinens +X. Monter **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Det er filen for venstre side `tormach-770mx-microarc4.mch` med `"axis": [-1.0, 0.0, 0.0]` på delen `arc4`. Tormach-postprosessoren snur fortegnet på A-ordene for denne filen: en vipping på 90 grader postprosesseres som `G0 A-90` (låst av `a_reversed_a_vector_posts_the_angle_negated` i `crates/app/tests/tormach_fourth_axis.rs`). Ikke avgjør dette bare ut fra hvilken side av maskinbordet enheten står på: avgjør det med MDI-kontrollen nedenfor.
2. **Orientering av delen.** Plasser den frie endeflaten på stangen ved G54 X0 og enden på chucksiden mot +X. Y0 og Z0 blir liggende på A-senterlinjen som før. Plasser modellen og emnet slik at stangen går mot +X fra X0, slik den sitter på maskinen. Rotary Parallel lar endeflaten på chucksiden av modellen, nå +X-enden, stå ubearbeidet når emnet fortsetter forbi den med mer enn én verktøydiameter; merknaden på operasjonen navngir enden. Gjør emnet like langt som den virkelige stangen.
3. **Kontroller dreieretningen til A på maskinen.** Kjør `G0 A90` fra A0 i MDI, med verktøyet i god avstand fra alt som dreier. Hvis siden som vender mot fronten av maskinen (-Y), kommer opp på toppen, bruker du `tormach-770mx-microarc4.mch`. Hvis baksiden (+Y) kommer opp, bruker du filen for høyre side. Postprosesser på nytt etter en endring. Ikke kjør programmet før denne kontrollen er bestått.

**Hva postprosessoren gir.** Delen fra [den indekserte gjennomgangen](@/guide/getting-started/first-4axis-part.md), snudd ende for ende over på høyre side med filen for høyre side, gir programmet for venstre side med motsatt fortegn på hvert X-, Y-, I- og J-ord. Z-ordene endres ikke. A-ordene for venstre side er `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. På høyre side er de de samme, men flaten under stangen postprosesseres som `G0 A-180`. Det er samme posisjon som A180, men fra A90 dreier roteringsaksen 270 grader den andre veien, ikke 90 grader. Z står på `G53 G0 Z0` før hver indeksering. Testen `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) låser dette.

Denne siden har ennå ingen simulatoravlesning for et program for høyre side, og heller ingen for en PathPilot-innstilling som også reverserer A. Hvis du angir en slik innstilling i styringen, reverseres A to ganger (én gang i postprosessoren og én gang i styringen), så bruk bare én av de to, og prøv det ut med MDI-kontrollen ovenfor og en prøvekjøring i luft, uten kontakt med materialet.

## Oppskrift: finbearbeiding av en aksel på et A-bord

1. Monter maskinen Doosan DNM eller microARC 4, og tilhørende postprosessor.
2. Importer akselen med aksen langs X, og plasser nullpunktsforflytningen på senterlinjen til roteringsaksen.
3. Legg til **Rotary Offset** for grovbearbeiding: angi radial **Stepdown** og øvre og nedre stasjon.
4. Legg til **Rotary Parallel** med kuleverktøyet, Cusp height 0.05, lead-tilting og sidetilting på null.
5. Kjør begge og les avvisningene, hvis det er noen. Postprosesser med Doosan-postprosessoren.

Hvis du vil grovbearbeide med de samme passeringene som finbearbeider delen, angir du en **Stepdown (radial)** på fanen Passes i en Rotary Parallel i stedet for Rotary Offset, med en **Stock to leave** for finkuttet. Den tar da passeringene i nivåer, fra emnets ytre radius ned til arbeidsmonnet, og hopper over bevegelsene som bare ville gått i luft. Avslutt med en ny Rotary Parallel uten kuttdybde. Se [Stepdown on Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Velg **Rotary Flow** i gruppen **Multi-axis** i skrivebordsappen, eller opprett en `rotary_flow`-operasjon gjennom MCP. Bruk et verktøy av typen kulefres, og velg føringskjeder på modellen. To kjeder avgrenser ett bånd; tre eller flere bearbeider påfølgende bånd. Én skrueformet kjede kan definere en hel omdreining. Operasjonen kontrollerer den sveipede kulen mot delen. Valgene for aksestyring, innstillingene og avvisningene står i [referansen for Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Hvis du vil grovbearbeide en del som ikke er rund (en oval, en del med lober, et blad) fra stangemne, angir du en **Stepdown (radial)** på fanen Passes. Operasjonen skjærer da det samme mønsteret i nivåer, der hvert holdes én kuttdybde innenfor nivået over, fra emnets ytre radius ned til arbeidsmonnet, og hopper over bevegelsene som bare ville gått i luft. Et bånd som ikke dekker hele emnet, etterlater en vegg ved siden av seg, som skaftet kan treffe på et dypt nivå: verifiseringen blokkerer da postprosesseringen. Avslutt deretter med en ny Rotary Flow uten kuttdybde. Se [Stepdown on Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Velg **Rotary Guided** i gruppen **Multi-axis** i skrivebordsappen, ved siden av Rotary Flow, eller opprett en `rotary_guided`-operasjon gjennom MCP. Bruk et verktøy av typen kulefres, og velg én eller flere føringskjeder på modellen, for eksempel en rillekant på en vridd stang. Hver passering går langs delens lengde i én retning, bøyd som føringene: føringene styrer passeringene og avgrenser ikke området. Passeringene dekker delen hele veien rundt; et **Axial window** på fanen Passes begrenser dem langs aksen.

En gjennomarbeidet oppskrift for en stang der vridningen skifter retning:

1. Monter stangen på A-aksen som for Rotary Parallel, med et rundt emne over den.
2. Legg til **Rotary Guided** med et kuleverktøy (for eksempel en 6 mm kule).
3. På fanen Geometry velger du kantkjedene til én rille: kanter som går langs stangen i passeringenes retning, ikke endesløyfene (dem tar Rotary Flow). Ctrl+klikk legger til hver del av rillekanten, og merkelappene viser **Guide 1**. Velg en andre kjede for **Guide 2** der den første ikke rekker langs aksen; føringer som overlapper langs aksen, må ha lik vridning, ellers avviser operasjonen dem og navngir dem.
4. Angi **Cusp height** (eller en oppgitt **Stepover**) og, for å bearbeide bare en del av lengden, **Axial window**.
5. Generer. Merknadene sier hvor vridningen skifter retning; A-aksen reverserer der. Postprosesser med Tormach PathPilot-postprosessoren: det er den postprosessoren som referanseprogrammet (golden) og katalogtilfellet for denne typen er låst til.

Hvis du vil grovbearbeide stangen med de samme passeringene før finkuttet, angir du en **Stepdown (radial)** på fanen Passes i en første Rotary Guided, med en **Stock to leave** for finkuttet. Den tar passeringene i nivåer, der hvert holdes én kuttdybde innenfor nivået over, fra emnets ytre radius og nedover, og hopper over bevegelsene i luft. Den krever oppspenningens emne og en kulefres som skjærer over senter. Avslutt deretter med en ny Rotary Guided uten kuttdybde. Se [Stepdown on Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

En endesløyfe eller en annen føring som snur tilbake langs aksen, to føringer som ikke stemmer overens på én stasjon, et flatt verktøy og en oppgitt lead-tilting eller sidetilting avvises, og meldingen navngir dem. Innstillingene og den fullstendige listen står i [referansen for Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Ikke implementert

- Å vikle en 2D-tegning (graveringstekst eller et mønster) rundt en sylinder. Engrave og Trace tar snitt i flate plan; ingen operasjon ruller ut en tegning på en roteringsakse.
- Invers tidsmating for vilkårlige konfigurasjoner av roteringsakser. De kontinuerlige modusene for Tormach og Haas dekker et A-bord om X.
- En innstilling for en aksial grense for Rotary Parallel. Emnet alene avgjør hvilken endeflate som blir stående ubearbeidet.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

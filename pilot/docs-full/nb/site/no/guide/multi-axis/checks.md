+++
title = "Kontroller av fleraksebearbeiding"
description = "Rekkevidde og vandring, tilttoleransen, kollisjon med verktøy og verktøyholder, sving ved indeksering, og hva som avvises eller bare gir en advarsel."
weight = 5
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Alt som en kontroll flagger som utrygt, blokkerer posten. Kontrollene nedenfor kjøres for fleraksebearbeiding. Hver av dem sier hva den dekker, og hva den ikke dekker.

## Maskinkontroll: rekkevidde og vandring per akse

Før et program postes, vurderer maskinkontrollen de bufrede bevegelsene i hver bearbeiding mot filen til den monterte maskinen, med én setning per problem. For tiltede bevegelser og bevegelser med roteringsakse sier den:

- bevegelsen tilter verktøyet, men maskinen oppgir ingen tiltende roteringsakse;
- bevegelsen kommanderer en bokstav for en roteringsakse som maskinen ikke oppgir noen akse for;
- den kommanderte vinkelen er utenfor vandringen til den roteringsaksen (den skriver ut området);
- en enslig roteringsakse om X kan ikke nå stillingen, vurdert ut fra verktøyaksen;
- en C-rotasjon av spindelen på en maskin uten C-akse, eller utenfor vandringen til aksen.

En maskin som ikke oppgir noen vandring for en akse, blir ikke kontrollert for den ("the unstated-limit law" (regelen om uoppgitte grenser)). Kontroller tallene i maskinfilen din mot maskinens håndbok. Hvis antallet problemer overstiger grensen for rapporten, blir resten talt opp.

En avvisning på grunn av vandring på en AC-maskin oppgir den opprinnelige bevegelsen i programmet, slik at du kan finne den i verktøybanen.

## Tilttoleranse

Rekkeviddereglene behandler et verktøy som loddrett når tilten fra +Z er innenfor 1e-9 radianer (`UPRIGHT_TILT_RAD`), slik at en bevegelse som bare er tiltet av flyttallsstøy (omtrent 1e-10 grader, slik en rotert oppspenning kan gi), vurderes som loddrett og ikke utløser en falsk kollisjon med verktøyholderen. En reell tilt som er større enn dette, vurderes etter reglene for tiltet verktøy.

## Kollisjon med skaft, verktøyholder og fikstur

Langs tiltede bevegelser kontrollerer verifikatoren verktøyets skaft og holder mot det uskårne emnet og delen, og fiksturbåndene mot verktøyet, i stillingen til hver bevegelse. Et treff rapporteres som et skafttreff (én gang per bevegelse). Shank avoid i de 5-aksede bearbeidingene flytter stillingen bort fra et slikt treff innenfor Max tilt-kjeglen før det rapporteres.

En Rotary Flow på en roterende A-akse får ikke lenger en falsk avvisning "spindle housing strikes a fixture" (spindelhuset treffer en fikstur) når den radiale stillingen krysser ekvator på A-linjen.

## Avspilling med en roteringsakse som roterer arbeidsstykket

På en maskin med en roteringsakse som roterer arbeidsstykket (for eksempel en A-akse på bordet), tegner simuleringsavspillingen den virkelige kinematikken. Delen, emnet og emneoppspenningen roterer om den oppgitte linjen for roteringsaksen. Verktøyet forblir loddrett. Tidligere versjoner tegnet verktøyet svingt om sin egen spiss. Dette er bare en endring i visningen: ingen kontroll leser den. Det sporede emnet som avspillingen viser i stedet for den enkle emneboksen, roterer også med arbeidsstykket, slik at boksen, delen og det sporede, bearbeidede emnet står i samme koordinatramme, i stedet for at emnet blir stående der det var mens delen roterer.

## Avspilling på en maskin med tiltehode

På en maskin med tiltehode der den ene roteringsaksen bærer den andre, skriver posten, og vandringskontrollen vurderer, leddvinklene som tiltkjeden løser. Simuleringsavspillingen leser den samme løsningen: båndet for roteringsaksen og tidene for hver etappe bruker leddvinklene, og avlesningen i avspillingskontrollen oppgir disse vinklene, ikke A- og B-bokstavene i strømmen. En maskin uten tiltkjede er uendret. Dette gjelder bare visningen og tidsestimatet; de postede ordene endres ikke.

<a id="index-swing"></a>

## Sving ved indeksering

Før en roteringsakse som roterer arbeidsstykket (en A- eller B-akse på bordet), indekserer, legger posten inn en retur av verktøyet til maskinens sikre Z. Postkontrollen sjekker deretter at verktøyspissen i den høyden går klar av radiusen som emnet, delene og emneoppspenningen som roterer med roteringsaksen, sveiper om linjen til roteringsaksen, med en margin på 5 mm. For liten sikkerhetsavstand avviser posten, og avvisningen navngir årsaken.

- Den trenger `nose_to_axis` for roteringsaksen (avstanden fra spindelnesen til senterlinjen ved sikker Z) i maskinfilen. En uoppgitt eller ugyldig verdi gir avvisning, fordi kontrollen ikke kan vise at rotasjonen går klar.
- Den måler sveipet fra oppspenningens dreiepunkt: et punkt på linjen til roteringsaksen (for to roteringsakser som roterer arbeidsstykket, punktet der linjene deres møtes). En oppspenning oppgir hvor dens WCS-origo ligger i forhold til dette dreiepunktet: WCS-origo minus dreiepunktet, i mm langs dokumentaksene. `[0, 0, 0]` oppgir at origo ligger på dreiepunktet.
  - **På oppspenningssiden.** Klikk på oppspenningens rad **Machine**. Under radene for roteringsaksens senterlinje viser **WCS origin from the rotary pivot** teksten `not stated` til oppspenningen angir verdien. Kryss av for **This setup states its WCS origin from the rotary pivot**: verdien starter på X 0, Y 0, Z 0 (origo i dreiepunktet), og siden sier fra om det. Skriv inn en annen X, Y eller Z i feltene, i dokumentets enhet. Hver endring er ett angretrinn, og fjerner du krysset i boksen, slettes verdien. Et felt avviser tekst som ikke er et endelig tall, og en verdi over 100000 mm, og forteller hvorfor; verdien forblir som den var.
  - **Via MCP.** `set_setup_wcs_from_pivot` tar imot `[x, y, z]`, og `null` sletter verdien. En koordinat som ikke er endelig eller er over 100000 mm, og et kall som ikke endrer noe, avvises. `get_rotary_stack` leser verdien tilbake som `stated_wcs_from_pivot`.

  Kontrollen av det sveipede arbeidsstykket mot monteringsflaten og de faste fiksturene (nedenfor) bruker det samme dreiepunktet. Postprosessoren avviser en oppspenning som ikke angir noe (`rotary pivot not stated`): en beregning rundt WCS-origo kan bli for høy eller for lav når arbeidsnullpunktet ligger på toppen av emnet eller på en plate.
- Den vurderer en vannrett roteringsakselinje (A om X, B om Y). En loddrett (C) beholder alle høyder. En skråstilt linje avvises med en melding som navngir den.
- Den gjelder ikke for en roteringsakse som bærer hodet (et vippehode).

Sperren kontrollerer også det sveipede arbeidsstykket mot roteringsaksens monteringsflate og faste fiksturer. Maskinens `axis_to_table` angir avstanden fra roteringsaksens senterlinje til monteringsflaten. En kollisjon gjør at postprosessoren avviser. En uoppgitt høyde på monteringsflaten, eller fast stål som radiuskontrollen ikke kan vurdere, gir et navngitt resultat "not judged" (ikke vurdert). Kontroller disse sikkerhetsavstandene selv; "not judged" betyr ikke at sikkerheten er godkjent.

## Avvist eller bare varslet

| Betingelse | Resultat |
|---|---|
| Vipping på en maskin uten vippende roteringsakse | Avvises av maskinkontrollen og postprosessoren |
| Vinkel på roteringsaksen utenfor maskinens vandring | Avvises |
| Vipping utenfor de indekserte eller simultane modusene som den valgte postprosessoren støtter | Avvises av postprosessoren; et talt varsel blokkerer postprosesseringen |
| For liten sikkerhetsavstand for svingen ved indeksering, eller `nose_to_axis` ikke angitt | Avvises med en melding som navngir årsaken |
| Skaft eller verktøyholder inne i delen eller emnet | Varsel som blokkerer postprosesseringen |
| Emnesimulering av et program med stilt verktøyorientering | "Not judged" (ikke vurdert), med navn: søylemotoren kan ikke vurdere et vippet verktøy, så det hevdes ikke at noe er godkjent |
| Sveipet arbeidsstykke mot en angitt monteringsflate eller en fast fikstur som sperren kan vurdere | En kollisjon gjør at postprosessoren avviser; ukjent geometri gir "not judged" (ikke vurdert) |
| Angitt spindelkropp mot fiksturgeometri | En oppdaget kollisjon blokkerer postprosesseringen |
| Spindel eller hele maskinkroppen mot delen og emnet | Kontrolleres ikke av kontrollen av spindel mot fikstur |

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

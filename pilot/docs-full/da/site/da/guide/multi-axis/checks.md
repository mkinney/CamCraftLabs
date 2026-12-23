+++
title = "Kontroller ved fleraksebearbejdning"
description = "Rækkevidde og vandring, vipningstolerancen, kollision med værktøj og værktøjsholder, sving ved indeksering, og hvad der afvises eller kun giver en advarsel."
weight = 5
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Alt, hvad en kontrol markerer som usikkert, blokerer postprocesseringen. Kontrollerne nedenfor køres ved fleraksebearbejdning. Hver enkelt angiver, hvad den dækker, og hvad den ikke dækker.

## Maskinkontrol: rækkevidde og vandring pr. akse

Før et program postprocesseres, bedømmer maskinkontrollen de cachede bevægelser i hver operation mod den monterede maskines fil, med én sætning pr. problem. For bevægelser med vipning og drejeakse melder den:

- bevægelsen vipper værktøjet, men maskinen angiver ingen vippende drejeakse;
- bevægelsen kommanderer et drejeaksebogstav, som maskinen ikke angiver nogen akse for;
- den kommanderede vinkel ligger uden for den pågældende drejeakses vandring (den udskriver området);
- en enkelt drejeakse om X kan ikke nå stillingen, bedømt ud fra værktøjsaksen;
- en C-drejning af spindlen på en maskine uden C-akse eller uden for dens vandring.

En maskine, der ikke angiver nogen vandring for en akse, kontrolleres ikke for den ("the unstated-limit law", reglen om uangivne grænser). Kontrollér tallene i din maskinfil mod maskinens manual. Hvis antallet af problemer overstiger rapportens loft, tælles resten.

En afvisning på grund af vandring på en AC-maskine nævner programmets oprindelige bevægelse, så du kan finde den i værktøjsbanen.

## Vipningstolerance

Reglerne for rækkevidde betragter et værktøj som opretstående, når dets vipning væk fra +Z er inden for 1e-9 radianer (`UPRIGHT_TILT_RAD`), så en bevægelse, der kun er vippet af flydende-tal-støj (omkring 1e-10 grader, som en roteret opspænding kan give), bedømmes som opretstående og ikke udløser en falsk kollision med værktøjsholderen. En reel vipning, der er større end det, går gennem behandlingen for vippet værktøj.

## Kollision med skaft, værktøjsholder og emneholder

Langs bevægelser med vipning kontrollerer verifikatoren værktøjets skaft og holder mod det uskårne råemne og maskindelen, og emneholderens bånd mod værktøjet, i hver bevægelses stilling. Et træf rapporteres som et skafttræf (én gang pr. bevægelse). Shank avoid i de 5-aksede operationer flytter stillingen væk fra et sådant træf inden for keglen for Max tilt, før det rapporteres.

En Rotary Flow på en A-akse, der drejer, får ikke længere en falsk afvisning med "spindle housing strikes a fixture" (spindelhuset rammer en emneholder), når den radiale stilling krydser ækvator for A-linjen.

## Afspilning med en drejeakse, der drejer emnet

På en maskine med en drejeakse, der drejer emnet (for eksempel et A-bord), tegner simuleringsafspilningen den virkelige kinematik. Maskindelen, råemnet og emneopspændingen drejer om den angivne drejeakselinje. Værktøjet forbliver opretstående. Tidligere versioner tegnede værktøjet svinget om dets egen spids. Dette er kun en ændring af visningen: ingen kontrol læser den. Det optegnede råemne, som afspilningen viser i stedet for den enkle råemneboks, drejer også med emnet, så boksen, maskindelen og det optegnede råemne med snit står i samme referenceramme, i stedet for at råemnet bliver stående, hvor det var, mens maskindelen drejer.

## Afspilning på en maskine med vippehoved

På en maskine med vippehoved, hvor den ene drejeakse bærer den anden, skriver postprocessoren de ledvinkler, som vippekæden beregner, og vandringskontrollen bedømmer dem. Simuleringsafspilningen læser den samme beregning: drejeaksebåndet og delstrækningernes tider bruger ledvinklerne, og aflæsningen ved afspilningsknapperne angiver disse vinkler, ikke strømmens A- og B-bogstaver. En maskine uden vippekæde er uændret. Dette gælder kun visningen og tidsestimatet; de postprocesserede ord ændres ikke.

<a id="index-swing"></a>

## Sving ved indeksering

Før en drejeakse, der drejer emnet (et A- eller B-bord), indekserer, foretager postprocessoren en tilbagekørsel af værktøjet til maskinens sikre Z. Postprocesseringens spærrekontrol kontrollerer derefter, at værktøjsspidsen i den højde går fri, med en margen på 5 mm, af den radius, som råemnet, maskindelene og emneopspændingen, der drejer med drejeaksen, bestryger omkring drejeaksens linje. For lille sikkerhedsafstand afviser postprocesseringen, og meddelelsen nævner det ved navn.

- Den kræver drejeaksens `nose_to_axis` (afstanden fra spindelnæsen til centerlinjen ved sikker Z) i maskinfilen. En uangivet eller ugyldig værdi giver afvisning, fordi spærrekontrollen ikke kan vise, at drejningen går fri.
- Den måler det bestrøgne område fra opspændingens pivotpunkt: et punkt på drejeaksens linje (for to drejeakser, der drejer emnet, det punkt, hvor deres linjer mødes). En opspænding angiver, hvor dens WCS-referencepunkt ligger i forhold til dette pivotpunkt: WCS-referencepunktet minus pivotpunktet, i mm langs dokumentets akser. `[0, 0, 0]` angiver, at referencepunktet ligger på pivotpunktet.
  - **På opspændingssiden.** Klik på opspændingens **Machine**-række. Under rækkerne for drejeaksens centerlinje viser **WCS origin from the rotary pivot** `not stated`, indtil opspændingen angiver værdien. Sæt hak i **This setup states its WCS origin from the rotary pivot**: værdien starter på X 0, Y 0, Z 0 (referencepunktet ligger på omdrejningspunktet), og siden siger det. Skriv en anden X, Y eller Z i felterne, i dokumentets enhed. Hver ændring er ét fortryd-trin, og hvis hakket i boksen fjernes, ryddes værdien. Et felt afviser tekst, der ikke er et endeligt tal, og en værdi over 100000 mm, og siger hvorfor; værdien forbliver, som den var.
  - **Over MCP.** `set_setup_wcs_from_pivot` modtager `[x, y, z]`, og `null` rydder værdien. En koordinat, der ikke er endelig eller er over 100000 mm, og et kald, der ikke ændrer noget, afvises. `get_rotary_stack` læser værdien tilbage som `stated_wcs_from_pivot`.

  Kontrollen af det område, som emnet overstryger, når det drejes, mod monteringsfladen og faste emneholdere (nedenfor) bruger det samme omdrejningspunkt. Postprocessoren afviser en opspænding, der intet angiver (`rotary pivot not stated`): en måling ud fra WCS-referencepunktet kan blive for høj eller for lav, når emnenulpunktet ligger på toppen af materialet eller på en plade.
- Den vurderer en vandret drejeakselinje (A om X, B om Y). En lodret (C) bevarer alle højder. En skrå linje afvises med en meddelelse, der nævner den.
- Den gælder ikke for en drejeakse, der bærer hovedet (et vippehoved).

Postkontrollen kontrollerer også det område, som emnet overstryger, når det drejes, mod drejeaksens monteringsflade og faste emneholdere. Maskinens `axis_to_table` angiver afstanden fra drejeaksens centerlinje til dens monteringsflade. En kollision får postningen til at blive afvist. En uangivet højde på monteringsfladen, eller fast stål, som radiuskontrollen ikke kan vurdere, giver resultatet "not judged" (ikke vurderet) med angivelse af navn. Kontrollér selv disse sikkerhedsafstande; "not judged" er ikke en sikkerhedsgodkendelse.

## Afvist eller kun advaret

| Betingelse | Resultat |
|---|---|
| Vipning på en maskine uden en vippende drejeakse | Afvist af maskinkontrollen og postprocessoren |
| Drejeaksens vinkel uden for maskinens vandring | Afvist |
| Vipning uden for de indekserede eller simultane tilstande, som den valgte postprocessor understøtter | Afvist af postprocessoren; en optalt advarsel blokerer postningen |
| Sikkerhedsafstanden ved indekseringssvinget er for lille, eller `nose_to_axis` er ikke angivet | Afvist med en meddelelse, der nævner det ved navn |
| Skaft eller værktøjsholder inde i maskindelen eller materialet | Advarsel, der blokerer postningen |
| Materialesimulering af et program med vinklet værktøj | "Not judged" (ikke vurderet), med angivelse af navn: søjlemotoren kan ikke vurdere et vippet værktøj, så der påstås ingen godkendelse |
| Det overstrøgne område mod en angivet monteringsflade eller en fast emneholder, som postkontrollen kan vurdere | En kollision får postningen til at blive afvist; ukendt geometri giver "not judged" (ikke vurderet) |
| Angivet spindelhus mod emneholdergeometri | En registreret kollision blokerer postningen |
| Spindel eller hele maskinkroppen mod maskindelen og materialet | Kontrolleres ikke af kontrollen mellem spindel og emneholder |

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

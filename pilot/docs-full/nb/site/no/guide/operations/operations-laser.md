+++
title = "Laserskjæring"
description = "Operasjonen Laser Profile (profil): snittspalte, snittretning, inn- og utkjøringer, holdetapper, effekt, laserskjæreren den krever, og de avvisningene du mest sannsynlig møter."
weight = 8
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for **Laser Profile (laserprofil)** (profil), den ene typen i gruppen **Laser** på båndet for [operasjoner](@/guide/operations/_index.md). For selve fanene og hva et klikk velger, se den siden; for hva en avvisning betyr generelt, se [Lese en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min), tider i sekunder og effekt i prosent av laserkildens maksimum.

Blått viser bevegelsen i operasjonen; grått viser arbeidsstykket. Skjemaet er ikke en generert NC-bane og har ingen målestokk.

## Maskinen, verktøyet og postprosessoren

**En laserskjærer.** Laser Profile (profil) krever en oppspenning der maskinen er en laserskjærer (maskintype `laser`, se [Maskiner](@/guide/check-and-post/machines.md)).

**Et laserhode.** Verktøyet er et **Laser head**, og diameteren er snittbredden. Startkatalogen har `LZ-KERF-020` (0.2 mm snittbredde). En annen verktøytype avvises ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (en laserprofil bruker et laserhode, og diameteren er snittbredden)).

**Postprosessoren Grbl 1.1 Laser.** Den medfølgende maskinmalen `Grbl laser cutter (template)` (maskinmodusen **Laser cutting**) angir postprosessoren `Grbl 1.1 Laser`, og det er den eneste postprosessoren en laserskjærer får. For hvert snitt skriver den en hurtiggang til gjennomslagspunktet, et gjennomslag med konstant effekt (`M3` med en `G4`-forsinkelse lik gjennomslagstiden, ingen når gjennomslagstiden er 0), deretter snittet med dynamisk effekt (`M4`), og `M5` før neste hurtiggang. S-ordet er effekten: full effekt er S1000 med mindre du endrer postalternativet `maxPower`. Programhodet ber deg sette `$32=1` (lasermodus) og `$30` til den verdien i styringen før kjøringen.

Postprosessoren avviser, med en melding som navngir det den gjelder, en seksjon som ikke har lasereffekt (en bane for fresing, plasma eller vannskjæring), en maskin som ikke er en laserskjærer, et turtall, kjølevæske, **In control**-korrigering (G41/G42), et snitt som endrer Z, en fast syklus og et snitt utenfor den oppgitte vandringen. En annen postprosessor på en laserskjærer avvises med en melding som navngir den. Emnesimuleringen vurderer ikke materialfjerning med laser.

## Laser Profile (laserprofil)

{{ <icon name="op-laser-profile" /> }} ![Sett ovenfra: strålen skjærer først hullet fra et gjennomslag inne i det, deretter plateomrisset fra et gjennomslag i avfallet.](../../../operation-paths.svg#LaserProfile)

**For:** å skjære deler ut av flat plate med en laserstråle: ett gjennomgående snitt per kontur, med forskyvning av snittspalten mot avfallssiden, innkjøringer som starter i avfallet, og hull som skjæres før omrisset som frigjør delen. Snittet følger de samme reglene som [Waterjet Profile (profil)](@/guide/operations/operations-waterjet.md).

**Valg:** de lukkede konturene og åpne strekkene som skal skjæres, i Geometry-fanen. Uten valg skjærer den den gjennomgående silhuetten av modellen. En hel plassert DXF-profil fungerer også som kilde: hver kjede i skissen leses gjennom plasseringen sin, snittspalten legges på avfallssiden (utenfor omrisset, inne i et hull), og hullene skjæres først. En ring som ikke er gyldig, avvises med en melding som navngir den. Valgte kjeder i en DXF-profil avvises fortsatt med en melding som navngir dem.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Snittbredde | Laserhode: diameteren til laserhodet |
| Geometry (geometri) | Korrigering | I datamaskinen (bane med forskyvning); eller i styringen (G41/G42) |
| Geometry (geometri) | Retning | Ytterkontur CW, hull CCW; eller omvendt: ytterkontur CCW, hull CW |
| Geometry (geometri) | Side for åpne strekk | På senterlinjen |
| Geometry (geometri) | Send buer som linjer | av (linjetoleranse 0.01 når på) |
| Heights (høyder) | Sikkerhetshøyde (stråle av) / Oversiden av platen / Undersiden av platen | fra oppspenningen |
| Passes (passeringer) | Hold med holdetapper | av |
| Lead in / Lead out (innkjøring / utkjøring) | Form på inn-/utkjøring | Bue |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøringslengde / Utkjøringslengde | 2 / 1 |
| Feeds (matehastigheter) | Matehastighet for snitt | 600 |
| Feeds (matehastigheter) | Effekt | 50 % |
| Feeds (matehastigheter) | Gjennomslagstid | 0.5 |

**Snittspalte.** Banen er strålens senter: hver skjærebevegelse ligger en halv snittbredde fra delen på avfallssiden. Ett gjennomgående snitt gjøres ved oversiden av platen; det er ingen dybdetrinn.

**Holdetapper.** **Hold with tabs** lar det stå uskårne åpninger med bredden **Tab width** som holder en del fast i platen. **Automatiske holdetapper** legger et antall holdetapper, eller en holdetapp for hver avstand, jevnt rundt hver ytterkontur, klar av skarpe hjørner. Med en avstand er ingen snitt mellom to holdetapper lengre enn avstanden: hvis en holdetapp må flyttes bort fra et hjørne, legger CamCraft til én holdetapp til. En holdetappposisjon holder konturen nærmest sin X, Y. En konturoverstyring gir konturen nærmest punktet sitt egne automatiske holdetapper, eller ingen. **Undertrykk en automatisk holdetapp** (Passes-fanen) utelater den automatiske holdetappen nærmest et punkt du oppgir, innenfor holdetappbredden pluss radiusen til snittspalten; de andre holdetappene beholder plassene sine. Et punkt som ikke angir noen automatisk holdetapp, eller to punkter som angir den samme, avvises med en melding som navngir dem. MCP `edit_operation` setter listen med `{"tabs": {"suppress": [[x, y]]}}`. **Startforskyvning for automatiske holdetapper** (Passes-fanen) flytter den første automatiske holdetappen på hver kontur så langt langs snittet fra midten av den lengste kanten; de andre følger etter, antallet forblir det samme, og forskyvningen fortsetter rundt konturen. 0 (standard) legger holdetappene der de alltid har ligget. MCP `edit_operation` setter den med `{"tabs": {"start_offset": 10}}`.

**Hjørnesløyfer og overskjæring.** Som i [Plasma Profile (profil)](@/guide/operations/operations-plasma.md) kan et utvendig hjørne der snittet dreier med en oppgitt vinkel eller mer, få en trekant- eller buesløyfe i avfallet, og **overskjæring** fortsetter snittet i hver lukkede kontur forbi startpunktet. De settes gjennom MCP (`corner_loops` og `overcut`), avvises med **In control**-korrigering, og vurderes mot delen og nabodelene med snittbredden medregnet. En sløyfe som ikke har plass, blir forkortet eller avvist med en melding som navngir den.

**Effekt.** Effekten er en prosentandel av kildens maksimum: mer enn 0 og høyst 100. Siden navngir en effekt utenfor dette området, og kommandoen avviser den.

**Mating.** Oppgi effekten og matehastigheten for materialet og platetykkelsen ut fra kildens snittdata. Standardverdiene er bare et utgangspunkt.

**Vanlige avvisninger:** "laser profile: no contour to cut" (laserprofil: ingen kontur å lage snitt i); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (laserprofil: effekten er utenfor tillatt område av kildens maksimum); "laser profile: the kerf width must be a positive number (it is ...)" (laserprofil: skjærespaltens bredde må være et positivt tall); "laser profile: the sheet's bottom (...) stands above its top (...)" (laserprofil: undersiden av platen ligger over oversiden).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

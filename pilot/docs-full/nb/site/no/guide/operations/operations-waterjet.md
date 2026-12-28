+++
title = "Vannskjæring"
description = "Operasjonen Waterjet Profile: snittbredde, snittretning, inn- og utkjøringer, holdetapper, vannskjæremaskinen og postprosessoren den krever, og avvisningene du mest sannsynlig møter."
weight = 7
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne siden er referansen for **Waterjet Profile (vannskjæringsprofil)**, den eneste typen i gruppen **Waterjet** på båndet for [operasjoner](@/guide/operations/_index.md). For selve fanene og hva et klikk velger, se den siden; for hva en avvisning betyr generelt, se [Lese en avvisning](@/guide/reference/refusals.md).

Lengder er i mm (tommer i et tommedokument), matehastigheter i mm/min (in/min), tider i sekunder.

Blått viser bevegelsen i operasjonen; stiplet oransje viser tilkjøring og retur; grått viser arbeidsstykket. Disse skissene er ikke genererte NC-baner og har ingen målestokk.

## Maskinen, verktøyet og postprosessoren

**En vannskjæremaskin.** Waterjet Profile krever en oppspenning der maskinen er en vannskjæremaskin (se [Maskiner](@/guide/check-and-post/machines.md)).

**En dyse.** Verktøyet er en **Waterjet nozzle**, og diameteren er snittbredden. En annen verktøytype avvises ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (en vannskjæringsprofil monterer en vannskjæringsdyse, ikke et annet verktøy - diameteren er snittbredden)).

**En postprosessor for vannskjæring.** Den generiske ISO-postprosessoren for abrasiv vannskjæring (`waterjet-iso.cps`) betjener bare vannskjæremaskiner. Den åpner og lukker strålen for hver kontur, og den kan sende buer som rette linjer til en styring uten G2/G3. Når en postprosessor uten strålekrokene møter en vannskjæringsseksjon, navngir postprosessoradvarslene den ("... does not define onJetOn / onJetOff - use a waterjet post").

## Waterjet Profile (vannskjæringsprofil)

{{ <icon name="op-waterjet-profile" /> }} ![Toppvisning av strålens bevegelse fra et gjennomslagspunkt i avfallet, langs en bueformet innkjøring og rundt den ytre profilen på platen.](../../../operation-paths.svg#WaterjetProfile)

**Til:** å skjære ut deler av flat plate: ett gjennomgående snitt per kontur, med forskyvning av snittfugen mot avfallssiden, innkjøringer som starter i avfallet, og hull som skjæres før ytterkonturen som frigjør delen.

**Valg:** de lukkede konturene og åpne løpene det skal tas snitt langs, i fanen Geometry. Uten valg tar den snitt langs modellens gjennomgående silhuett.

| Fane | Innstilling | Standard |
|---|---|---|
| Geometry (geometri) | Snittbredde | Dyse: dysens diameter |
| Geometry (geometri) | Korrigering | I datamaskinen (bane med forskyvning); eller i styringen (G41/G42) |
| Geometry (geometri) | Retning | Ytterkontur CW, hull CCW; eller omvendt: ytterkontur CCW, hull CW |
| Geometry (geometri) | Side for åpne strekk | På senterlinjen |
| Geometry (geometri) | Send buer som linjer | av (linjetoleranse 0.01 når på) |
| Heights (høyder) | Sikkerhetshøyde (stråle av) / Platens topp / Platens bunn | fra oppspenningen |
| Passes (passeringer) | Hold med holdetapper | av |
| Lead in / Lead out (innkjøring / utkjøring) | Form på inn-/utkjøring | Bue |
| Lead in / Lead out (innkjøring / utkjøring) | Innkjøringslengde / Utkjøringslengde | 3 / 2 |
| Feeds (matehastigheter) | Matehastighet for snitt | 100 |
| Feeds (matehastigheter) | Tid for gjennomslag / forsinkelse for slipemiddel | 1 / 0 |

**Snittfuge.** Banen er strålens sentrum: hver skjærebevegelse ligger en halv snittbredde ut fra delen på avfallssiden. Det lages ett gjennomgående snitt med banen i høyde med platens topp; det er ingen dybdetrinn.

**Holdetapper.** **Hold with tabs** lar det stå uskårne åpninger med bredden **Tab width** som holder en del fast i platen. **Automatiske holdetapper** legger et antall holdetapper, eller en holdetapp for hver avstand, jevnt rundt hver ytterkontur, klar av skarpe hjørner. Med en avstand er ingen snitt mellom to holdetapper lengre enn avstanden: hvis en holdetapp må flyttes bort fra et hjørne, legger CamCraft til én holdetapp til. En holdetappposisjon holder konturen nærmest sin X, Y. En konturoverstyring gir konturen nærmest punktet sitt egne automatiske holdetapper, eller ingen. **Undertrykk en automatisk holdetapp** (Passes-fanen) utelater den automatiske holdetappen nærmest et punkt du oppgir, innenfor holdetappbredden pluss radiusen til snittspalten; de andre holdetappene beholder plassene sine. Et punkt som ikke angir noen automatisk holdetapp, eller to punkter som angir den samme, avvises med en melding som navngir dem. MCP `edit_operation` setter listen med `{"tabs": {"suppress": [[x, y]]}}`. **Startforskyvning for automatiske holdetapper** (Passes-fanen) flytter den første automatiske holdetappen på hver kontur så langt langs snittet fra midten av den lengste kanten; de andre følger etter, antallet forblir det samme, og forskyvningen fortsetter rundt konturen. 0 (standard) legger holdetappene der de alltid har ligget. MCP `edit_operation` setter den med `{"tabs": {"start_offset": 10}}`.

**Hjørnesløyfer og overskjæring.** Som i [Plasma Profile (profil)](@/guide/operations/operations-plasma.md) kan et utvendig hjørne der snittet dreier med en oppgitt vinkel eller mer, få en trekant- eller buesløyfe i avfallet, og **overskjæring** fortsetter snittet i hver lukkede kontur forbi startpunktet. De settes gjennom MCP (`corner_loops` og `overcut`), avvises med **In control**-korrigering, og vurderes mot delen og nabodelene med snittbredden medregnet. En sløyfe som ikke har plass, blir forkortet eller avvist med en melding som navngir den.

**Inn- og utkjøringer.** Gjennomslaget gjøres i avfallet. En inn- eller utkjøring uten plass ved siden av delen forkortes, og et trangt hull får gjennomslag i sentrum.

**Matehastigheter.** Angi snittdataene for materialet og platetykkelsen fra dysens oppskrift. Standard matehastighet og gjennomslagstid er bare et trygt utgangspunkt.

**Vanlige avvisninger:** "waterjet profile: no contour to cut" (vannskjæringsprofil: ingen kontur å ta snitt langs); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (vannskjæringsprofil: platens bunn ligger over toppen); "the kerf width must be a positive number (it is ...)" (snittbredden må være et positivt tall); "the cut feed must be a positive number (it is ...)" (matehastigheten for snittet må være et positivt tall).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

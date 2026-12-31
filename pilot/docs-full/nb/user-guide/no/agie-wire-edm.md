> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprosesser en jobb for Agie Classic Cut 2S

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

CamCraft skriver den nominelle konturen, ressursmanifestet og emneskriptet direkte. Jobben åpnes med null erosjonstrinn. Den ber om kaldarbeidsstål (materiale 0001), Berco Cut-tråd på 0.25 mm og en ønsket overflatefinhet på Ra 0.30 µm. Kontroller den gjeldende arbeidsteknologien på den installerte styringen før du tilordner noen snittrinn. Styringen beregner forskyvningene og trimsnittene. CamCrafts forhåndsvisning av trådsenteret bruker et representativt gap på 0.005 mm for finbearbeiding.

## Postprosesser fra arbeidsområdet Wire EDM

1. Monter **AGIECUT Classic 2S (template)** som maskin for oppspenningen. Åpne **EDM** i maskinredigeringen og legg til en betingelse med ID **AGIE_QN2**, rolle **rough**, tråddiameter **0.25 mm** og forhåndsvisningsgap **0.005 mm**. Bruk denne endringen på den monterte maskinen. Velg **Agie Wire EDM (AgieVision)** i postprosessorvelgeren.
2. Definer et aksejustert, rektangulært emne på høyst 350 × 250 mm sett ovenfra. Velg en emnetykkelse på 15, 20, 40 eller 80 mm. Emnet og arbeidsnullpunktet må til sammen få plass innenfor dette området. Verifiser det installerte arbeidsnullpunktet og den tilgjengelige aksevandringen på Agie Control. CamCraft avviser profiler med en angitt grense for vandringen i X eller Y, fordi forhåndsvisningen ikke kan kontrollere hele banen som ligger i styringen, mot denne grensen. Plasser det første, uroterte arbeidsnullpunktet på toppen av emnet. XY-posisjonen bestemmer jobbkoordinatene.
3. Bruk ett modellert arbeidsstykke og opprett én **Wire Contour**. For to til ni stempler i samme emne følger du **Grupper fangede stempler** nedenfor. For en matriseåpning følger du **Velg en matriseåpning** nedenfor. For to åpninger i én plate følger du **Grupper to matriseåpninger i én plate** nedenfor. For et stempel velger du hele stempelmodellen. Bruk et stempel med rette sider, loddrette vegger og flate ender i emnets plan. Skråstilte flater støttes. La det være minst 0.4 mm emne rundt den nominelle polygonen. Spisse hjørner kan kreve mer emne: postprosessoren kontrollerer også skjæringspunktet mellom de to forskjøvne flatelinjene og området tråden sveiper over i det hjørnet. CamCraft kontrollerer hvert hjørne med den målte grovforskyvningen for den valgte emnetykkelsen. Emnemarginen inkluderer trådradiusen på 0.125 mm. Enkelte konturer med innadgående hjørner støttes. Et trangt innvendig hjørne underkjennes hvis grovforskyvningen for den valgte emnetykkelsen etterlater mer enn 0.002 mm i det nominelle hjørnepunktet. Korte segmenter og tettliggende flater underkjennes hvis nærliggende grovbaner kan møtes. Stempelet må ha en rett ytterflate som gjør at innføringen kan ligge helt på avfallssiden. Ekstra kropper, valgte delprofiler, hull og trinn avvises. Velg en tråd på 0.25 mm og betingelsen **AGIE_QN2**. Sett arbeidsplanene til toppen og bunnen av emnet, og angi hvordan stempelet fanges. Innstillingen for fanging bekrefter at stempelet er støttet når det frigjøres. Hold tråden loddrett. Konisk skjæring, fireakset bearbeiding, utbrenning, eksplisitte trimsnitt, holdetapper og fiksturmodeller støttes ikke.
4. Plasser senteret til et forboret trådinnføringshull på 2 mm i avfallet. Hele hullet må ligge innenfor emnet. Sørg for at det er mulig med en vinkelrett tilkjøring til et punkt på en rett flate, mellom flatens ender, med minst 3 mm innføring og minst 3 mm rett flate på hver side av innkjøringen. Generer operasjonen.
5. Åpne **Post**, velg **One program** og behold standardverdiene for de generelle postinnstillingene. Under **Wire EDM technology** setter du **Separation cut length (mm)** til **1.0**. For en lukket kontur lar null separasjonen stå uspesifisert og stopper postprosesseringen. For en åpen avkapping, se **Postprosesser en rett, åpen avkapping**. Denne lengden gjelder segmentet for separasjonssnittet som Agie Control genererer. Kontroller posisjonen, trimsnittene og frigjøringsrekkefølgen for det i styringens forhåndsvisning av jobben. Angi den overordnede mappen og et nytt **Job folder name**, for eksempel `PUNCH40`. Bruk opptil åtte store bokstaver eller sifre, der det første er en bokstav. Postprosessoren publiserer hele katalogen etter validering. Hvis du vil beholde en tidligere jobb, gir du den nye et annet navn.

### Velg en matriseåpning

Bruk en 20 mm tykk plate som beholdes, med én gjennomgående åpning, plane endeflater og loddrette vegger. Andre platetykkelser avvises: styringen har kontrollert matrisesyklusen bare ved 20 mm. I fanen **Geometry** i Wire Contour velger du **Edges** og dobbeltklikker på én kant av den øvre randen i åpningen for å ta hele randen, eller Ctrl+klikker eller Shift+klikker på de sammenhengende kantene én etter én. Sett trådsiden til **Die**, og slå på **Freed piece captured** når oppspenningen holder det frigjorte utfallsstykket. CamCraft sammenligner den valgte randen med platens åpning i full høyde. En blind lomme, en ytterkant eller en ufullstendig rand avvises.

De runde hjørnene til en volumkropp (en STEP-modell) skrives som buer. CamCraft leser hver bogen tilbake fra modellens gitternett, som Wire Contour gjør, og ISO-objektet har de samme `G03`-blokkene som for en tegning av åpningen. Så gjelder vilkårene i **Matriseåpning fra en DXF-kjede av linjer og buer**. Hvis buene ikke kan skrives, bruker CamCraft fasettene som rette vegger, og en underkjenning sier også hvorfor buene ikke ble skrevet.

En åpning av rette vegger må være konveks. Styringen forskyver en matrise mot innsiden av åpningen, så hvert hjørne i åpningen er et innvendig hjørne i platen. Hvert hjørne underkjennes hvis grovforskyvningen i raden for 20 mm (0.245 mm) etterlater mer enn 0.002 mm i det nominelle hjørnepunktet. Et rettvinklet hjørne underkjennes. Fasettene i et gitternett, som på de fasetterte endene i eksempelet, godkjennes når de er lange nok til å holde grovforskyvningshjørnene sine adskilt. La det være minst 0.4 mm plate og emne mellom hver vegg og emnekanten.

Plasser hele trådinnføringshullet på 2 mm innenfor åpningen. CamCraft kjører inn i den nærmeste rette veggen som har minst 3 mm innføring fra hullet og minst 3 mm rett vegg på hver side av den vinkelrette innkjøringen. Innkjøringspunktet holder seg minst 0.4 mm fra hver av de andre veggene. ISO-objektet lister den nominelle åpningen mot klokken fra innkjøringen, og oppspenningsskriptet angir matrisesiden (`c_die`).

### Grupper to matriseåpninger i én plate

Bruk én plate som beholdes, med nøyaktig to gjennomgående åpninger, én oppspenning, et emne på 20 mm og den samme trådbetingelsen **AGIE_QN2** for begge operasjonene. Platen må være den eneste modellen, uten noen plassert tegning. Opprett én **Wire Contour** for hver åpning. Velg den øvre randen i hver åpning, angi åpningens eget trådinnføringshull innenfor den, og bekreft fanging av utfallsstykket. Hver åpning må oppfylle reglene i **Velg en matriseåpning** ovenfor. La det være et fritt bånd av platen langs X eller Y mellom de to skjæreområdene. Skjæreområdet for hvert arbeid omfatter åpningen, dens trådinnføringshull, innføringen på 3 mm, det ytterste grovhjørnet og trådradiusen på 0.125 mm. Generer begge operasjonene og postprosesser til en ny jobbmappe med et navn på opptil sju tegn. CamCraft avviser et stempel og en matrise i samme gruppe, samme åpning valgt to ganger, en plate med et annet antall åpninger og AGIE_BERCO_RA035.

Kjør det originale eksempelet med to åpninger fra rotmappen til prosjektet.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Mappen `DUODI20` inneholder to ISO-filer, én SBR og én SBL. Det venstre arbeidet `CUT1` trer tråden ved X−35.5 Y0. Det høyre arbeidet `CUT2` trer tråden ved X24.5 Y0. Begge arbeidene angir matrisesiden (`c_die`) og viser til én CCB030-kvalitet. Tilordne TECCUT-raden til hvert arbeid.

I kontrollen på styringen i frakoblet modus viste hvert arbeid **Matrijs** og `CCB030[4]` etter TECCUT, med forskyvninger på 0.245, 0.155, 0.140 og 0.134 mm innover i åpningen. Den formelle kontrollen meldte ingen feil. Plottet skar hovedpasseringen i begge åpningene først, deretter de to separasjonene på 1 mm, og så de tre trimsnittene i `CUT1` og de tre trimsnittene i `CUT2`. Ingen snittbevegelse krysset platen mellom åpningene. Støtt begge utfallsstykkene før styringen frigir hver separasjonsstrekning. Kontroller hver forskyvning innover og frigjøringen av begge utfallsstykkene i styringens forhåndsvisning før du kjører jobben.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2-forskyvninger etter emnetykkelse

Agie Control beregnet disse forskyvningene av trådsenteret på de rette ytterflatene til et syntetisk, rektangulært stempel. Alle dimensjoner er i millimeter. AgieVision-jobben sender nominell geometri. Teknologien som ligger i styringen, legger på hver forskyvning. Postgjennomgangen oppgir forskyvningene for den valgte tykkelsen. Kontroller dem i styringen før GRAFICHECK og FORMALCHECK.

| Emnetykkelse | Grovsnitt | Trimsnitt 1 | Trimsnitt 2 | Trimsnitt 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Klaringskontrollen runder summen av grovforskyvningen og trådradiusen opp til nærmeste tidels millimeter. For disse fire tykkelsene gir dette 0.4 mm på en rett flate. I et spisst hjørne kontrollerer postprosessoren gjæringen for den aktuelle tykkelsen separat. Andre tykkelser avvises. De krever egne målinger på styringen.

### Be om Ra 0.35 µm for ett stempel på 20 mm

For ett stempel med lukket polygon i 20 mm kaldarbeidsstål kan du be om kvaliteten **CCB035** i stedet for CCB030. Legg til en montert maskinbetingelse med ID **AGIE_BERCO_RA035**, rollen **rough**, tråddiameter **0.25 mm** og forhåndsvisningsgap **0.005 mm**. Velg **AGIE_BERCO_RA035** i betingelsesfeltet for konturoperasjonen Wire Contour. Prosjektfilen beholder valget. Jobben ber om **Ra 0.35**, **Te 1.50** og **Tkm 1.00**, med hastighetsalternativet (**Snelheid** på styringen) aktivert og de to andre alternativene deaktivert. Jobben aktiverer ingen teknologi: etter importen viser arbeidet **CCB035[0]**. Alle andre filer i jobben er de samme som for CCB030.

På den frakoblede styringen viser TECCUT-toppteksten for denne forespørselen **TYPE:VS**, og TECCUT forhåndsvelger Ra 0.35-teknologien **`estbca25nsn060b035020`**. Identifiser teknologien ved dette navnet. Tallet i den første TECCUT-kolonnen er en samsvarsavstand som endres med forespørselen; det er ikke et radnummer. Med denne teknologien tilordnet har arbeidet **5 passeringer** (hovedsnittet og fire trimsnitt) med disse forskyvningene: **0.234, 0.189, 0.154, 0.139 og 0.129 mm**. Det siste trimsnittet går i samme retning som hovedsnittet og slutter på konturflaten. Hvis toppteksten, den forhåndsvalgte teknologien, antallet passeringer eller forskyvningene avviker, skal du stoppe og ikke utføre snittet. Ra er den forespurte verdien; bare et fysisk snitt kan måle overflaten.

CamCraft avviser AGIE_BERCO_RA035 for andre emnetykkelser, en matriseåpning, en åpen avkapping, en stempelgruppe og en DXF-sirkel eller en racerbaneform. Ingen fil skrives. Bruk AGIE_QN2 for disse jobbene.

Kjør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` til en ny `FINE20`-katalog.

### Be om Cobra Cut D 0.25 mm for ett 40 mm stempel

For ett stempel med lukket polygon i 40 mm kaldarbeidsstål kan du bruke Cobra Cut D 0.25 mm-tråd. Legg til en montert maskinbetingelse med rollen **rough**, tråddiameter **0.25 mm** og forhåndsvisningsgap **0.005 mm**, og velg den i betingelsesfeltet for konturoperasjonen Wire Contour. Hver betingelse ber om sitt eget kvalitetsnavn:

| Betingelse | Kvalitet | Forespørsel | Passes (passeringer) | Forskyvninger i mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tre alternativer deaktivert | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tre alternativer deaktivert | 3 | 0.245, 0.165, 0.140 |

Både stykket og arbeidet angir tråden **Cobra Cut D 0.25**. Jobben beholder separasjonen på 1 mm. CamCraft bruker den første forskyvningen i kvaliteten til kontrollene av sikkerhetsavstanden for grovpasseringen. Forskyvningene kommer fra to syntetiske frakoblede jobber. De er bevegelsesverdier; bare en fysisk del kan måle overflaten. Før du tilordner TECCUT, må du kontrollere at styringen viser Cobra Cut D 0.25, den forespurte kvaliteten og antallet passeringer. Hvis noe av dette avviker, skal du stoppe og ikke utføre snittet.

CamCraft avviser AGIE_COBRA_RA030 og AGIE_COBRA_RA070 for andre emnetykkelser, en matriseåpning, en åpen avkapping, en stempelgruppe og en DXF-sirkel eller en racerbaneform. Ingen fil skrives.

## Prøv det syntetiske stempelet

Kjør det medfølgende skriptet fra prosjektroten med et lokalt bygg av CamCraft Desktop CLI.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skriptet importerer et originalt rektangulært stempel på 40 × 20 × 20 mm, plasserer det i et emne på 80 × 60 × 20 mm og setter trædepunktet i X−30 Y0. Postkallet i skriptet velger separasjonssnittet med `options: {separationLengthMm: 1.0}`. Toppen av emnet er Z0 i jobben. Katalogen `PUNCH40` inneholder den nominelle konturen i `PUNCH40.ISO`, importreferansen for den i `PUNCH40.SBR` og stykket, startpunktet og den forespurte kvaliteten i `PUNCH40.SBL`. Målmapper som allerede finnes, avvises. Rediger utdatanavnet i skriptet for å lage en ny jobb.

For en skrå innkjøring kjører du `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` med et nytt `POLY20`-mål. Dette femkantede stempelet har en skrå innkjøringsflate med stigningsforholdet 3:4. Trædehullet i X−20.5 Y6 nærmer seg X−12.5 Y0 vinkelrett på midten av denne flaten.

Kjør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` for en innkjøringsflate på 7:10. Jobben `SLOPE20` beholder det borede hullet i X−20.5 Y6. Den vinkelrette innkjøringen faller mellom ISO-koordinater med fem desimaler. CamCraft kan flytte innkjøringen opptil 0.00001 mm mot avfallssiden og samtidig bevare innføringen, plassen til separasjonen og sikkerhetsavstanden for grovpasseringen. Begge jobbene åpnes med null erosjonstrinn, slik den rektangulære jobben gjør.

Kjør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` for et innadgående hakk som er 20 mm bredt og 1 mm dypt. Jobben `NOTCH20` har innkjøring i X−20 Y0 fra hullet i X−30 Y0. Den nominelle spissen på hakket ligger i X0 Y9. Jobben åpnes med null erosjonstrinn, slik de andre jobbene gjør.

Kjør `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` for en matriseåpning. Skriptet velger hele den øvre kanten på en plate på 60 × 60 × 20 mm i et emne på 70 × 70 × 20 mm. Åpningen med 38 sider har rette vegger i X±12.5 og fasetterte halvsirkelformede ender. Jobben `DIE20` kjører inn i veggen i X−12.5 Y0 fra hullet i X−5.5 Y0. Den åpnes med null erosjonstrinn. Oppspenningsskriptet for den er det samme som for stempelet, men med matrisesiden.

## Grupper fangede stempler

Bruk én oppspenning med et 20 mm emne og to til ni komplette modellerte stempler. Opprett en **Wire Contour** for hvert stempel. Velg stempelmodellen, trådsiden **Punch** og det samme trådverktøyet og den samme betingelsen **AGIE_QN2** for alle. Gi hver operasjon sitt eget trædehull, og bekreft fangingen separat for hvert stempel. Hver modell må være stempelet i én operasjon. En annen modell, en plassert tegning, en matriseåpning, en åpen avkapping eller en tiende operasjon avvises.

Hold et fritt belte langs X eller Y mellom de komplette skjæreområdene for alle stempelpar, også for to stempler som ikke følger rett etter hverandre i programmet. Området for hvert stempel omfatter volumkroppen, trædehullet, innføringen på 3 mm, det ytterste grovhjørnet i 20 mm-raden og trådradiusen på 0.125 mm. CamCraft avviser jobben når to områder ikke er atskilt, og meldingen oppgir navnene på de to arbeidene. Denne kontrollen kan avvise enkelte trygge nestede eller diagonale oppsett.

Velg et nytt jobbnavn med opptil sju bokstaver og sifre. Postprosessoren legger til ett siffer i navnet for hvert ISO-objekt, for eksempel `PAIR201.ISO` og `PAIR202.ISO`. Den ene SBR-filen lister alle ISO-objektene, og den ene SBL-filen har én gruppe med arbeidene `CUT1`, `CUT2` og så videre i programrekkefølge. Alle arbeidene bruker emnets origo og den ene forespurte kvaliteten. Hvert arbeid åpnes med null erosjonstrinn. Tilordne TECCUT til hvert arbeid. Kontroller rekkefølgen av profilpasseringer og separasjonssnitt og trædehullet for hvert arbeid i forhåndsvisningen på styringen. Styringen kan fullføre profilpasseringene for alle stemplene før den starter separasjonssnittene deres.

Kjør det originale eksempelet fra roten av repositoriet:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Det venstre rektangulære stempelet starter i X-30 Y0. Det høyre femsidede stempelet starter i X1 Y0. Kopier alle de fire filene i katalogen `PAIR20` samlet.

Eksempelet med tre stempler skriver en `TRIO20`-jobb med fem filer. Rutenetteksempelet plasserer ni rektangulære stempler med en deling på 32 mm på et emne på 120 × 100 × 20 mm og skriver elleve filer i katalogen `NINE20`. Hvert stempel starter 13 mm til venstre for sitt sentrum.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprosesser en rett, åpen avkapping

Bruk 20 mm kaldarbeidsstål, Berco Cut 0.25 mm og AGIE_QN2. Modeller volumkroppen som beholdes, som ett prisme i full høyde. Velg den rette veggkanten, parallell med X eller Y, som når motstående flater på det rektangulære emnet. Under **Geometry** velger du **Left** eller **Right** slik at snittsporet ligger på avfallssiden når den valgte kjeden følges. Fjern avmerkingen for **Start hole stated**. AgieVision-postprosessoren forlenger hver ende av det nominelle snittet 4 mm ut i luften, utenfor materialet. Den bruker en separat vinkelrett tilkjøring i hver ende.

Spenn fast begge de resulterende stykkene uavhengig av hverandre. Hold klemmene klar av hele trådbanen, de 4 mm lange endestykkene og begge tilkjøringene på 3 mm. Grovpasseringen skiller det avkappede stykket helt fra før tre trimsnitt til. Med bare en oppfanger kan det avkappede stykket bevege seg. Sentrer emnet på midtpunktene av de installerte slaglengdene i X og Y. Under **Passes** bekrefter du **Both pieces clamped through all passes** og **Stock centered in installed XY travel**. Postprosessoren kontrollerer endestykkene i luften, tilkjøringspunktene, arbeidsorigo og trådens omhyllingsområde mot den sentrerte vandringen på 350 × 250 mm. Den bruker grovforskyvningen i 20 mm-raden (0.245 mm) pluss trådradiusen på 0.125 mm. Bruk en sikkerhetsavstand for utløpet på 3.6 mm eller mindre.

Velg **Agie Wire EDM (AgieVision)**, sett **Separation cut length (mm)** til null og velg en ny utdatakatalog. Styringen veksler bevegelsesretningen over delen fra den ene passeringen til den neste. Etter TECCUT har de fire passeringene i 20 mm-raden en forskyvning på henholdsvis 0.245, 0.155, 0.140 og 0.134 mm mot avfallssiden. Undersøk den formelle kontrollen og de fire plottede snittpasseringene før maskinering.

Kjør ett av de to originale eksemplene fra roten av repositoriet:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Eksemplene velger motsatte sider av et syntetisk emne på 80 × 60 × 20 mm. Hvert av dem skriver én AgieVision-jobb, med navnet `LOWER20` eller `UPPER20`. Hver jobb åpnes med null erosjonstrinn og uten separasjonssnitt. Den venstre jobben har siden `c_left`, og den høyre jobben har `c_right`. Innkjøringspunktet `stp1` og utkjøringspunktet `stp2` ligger 4 mm utenfor motstående flater på emnet og 3 mm mot avfallssiden av linjen. Tilordne den tilhørende TECCUT-raden på styringen før den formelle kontrollen.

## Stempel fra en DXF-sirkel eller racerbaneform

Opprett et boksformet emne med 20 mm tykkelse, importer én DXF-profil og plasser den på toppen av emnet. Opprett et vertikalt **Wire Contour**-stempel med fastholdt stykke. Velg den lukkede kjeden som danner stempelets omriss i **Geometry**. Kjeden må være én DXF `CIRCLE`, eller en racetrack-form av to rette linjer og to tangerende, halvsirkelformede `ARC`-elementer med samme radius. De rette sidene må være minst 6 mm lange. Annen geometri i tegningen må holde seg klar av snittet.

Generatoren og trådlovene bruker en mangekant som omslutter hver sanne bue innenfor 0.000025 mm. AgieVision ISO-objektet har de nominelle buene: `G03`-blokker med de eksakte buesentrene som inkrementelle `I`- og `J`-verdier. Styringen bruker sin egen trådforskyvning. Oppspenningsskriptet er det samme som for det modellerte stempelet.

AgieVision-jobben har disse begrensningene:

- Racetrack-formen har rette sider parallelle med X eller Y. Plasser tredehullet minst 3 mm utenfor en rett side, med minst 3 mm av denne siden på hver side av den vinkelrette innkjøringen.
- Sirkelen har en radius fra 6 til 15 mm. Plasser tredehullet på en horisontal eller vertikal radius, minst 3 mm utenfor sirkelen. ISO-objektet starter i dette punktet på sirkelen og har to halvsirkler. Styringen utfører separasjonen på 1 mm langs sirkelen.
- Sentrene, radien og bueendene må ligge på ISO-rutenettet med fem desimaler.
- Emnet må ha minst 0.4 mm utenfor hvert ytterpunkt på buene, og hele hullet må ligge inne i emnet. Resten av tegningen må holde seg utenfor det samme området.

Matriseåpninger med buer, andre emnehøyder og grupper avvises. Kjør de originale eksemplene fra rotmappen i kodelageret, hvert med en ny målplassering:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

`RACE20`-jobben har en R10 racetrack-form, flyttet og dreid 90 grader, med sentrene for endebuene i X−6 Y1 og X10 Y1. `CIRCLE20`-jobben har en R10-sirkel med hullet i X−17 Y0. `NORTH15`-jobben har en R15-sirkel med hullet i X0 Y22.

## Stempel fra en konveks DXF-sløyfe av tangerende linjer og buer

En lukket DXF-kjede av `LINE`- og `ARC`-elementer som ikke er en sirkel eller en racetrack-form, kan også være et stempel. Velg kjeden som for en racetrack-form. Disse betingelsene gjelder:

- Hver forbindelse må være tangerende, og sløyfen må være konveks: hver bue dreier mot klokken rundt stempelet, med høyst 180 grader. Buene kan ha ulike radier fra 0.5 til 20 mm.
- Sløyfen har minst én rett side og høyst 128 segmenter.
- Minst én rett side er parallell med X eller Y. Plasser tredehullet minst 3 mm utenfor denne siden, med minst 3 mm av siden på hver side av den vinkelrette innkjøringen. De andre sidene kan være skrå.
- Alle forbindelser og buesentre må ligge på ISO-rutenettet med fem desimaler. Postprosessoren kontrollerer den eksakte kvadrerte radien i begge ender av hver bue og tangentretningen i hver forbindelse i rutenettenheter.
- Emnet må ha minst 0.4 mm utenfor hvert ytterpunkt på sløyfen, og hele hullet må ligge inne i emnet. Resten av tegningen må holde seg utenfor det samme området.

Generatoren og trådlovene bruker en mangekant med opptil 2,048 (to tusen og førtiåtte) hjørner som omslutter hver sanne bue innenfor 0.000025 mm. AgieVision ISO-objektet beholder hvert nominelle endepunkt og buesentrum. Styringen bruker sin egen trådforskyvning på hver bue og hver rette strekning.

Kjør de originale eksemplene fra rotmappen i kodelageret, hvert med en ny målplassering:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

`ROUND20`-jobben har fire hjørnebuer med vekslende radier på 6 og 4 mm, og hullet i X0 Y−21. `THREEARC`-jobben har tre R5-buer som spenner over omtrent 143.13, 126.87 og 90 grader, en skrå rett side, og hullet i X12 Y−12.

## Matriseåpning fra en DXF-kjede av linjer og buer

En lukket DXF-kjede av `LINE`- og `ARC`-elementer kan være én matriseåpning i en 20 mm plate. Åpningen kan ha innadgående partier: deler av platen kan stikke inn i den. Sett trådsiden til **Die**, velg kjeden som for et stempel, plasser tredehullet inne i åpningen og angi **Freed piece captured**. Disse betingelsene gjelder:

- Hver bue går tangentielt over i naboelementene. Bare to rette vegger kan møtes i et skarpt hjørne.
- Et skarpt hjørne der platen stikker inn i åpningen, godtas: styringen fører tråden rundt det. Et skarpt innvendig hjørne i platen blir ikke godkjent hvis grovforskyvningen (0.245 mm) etterlater mer enn 0.002 mm i hjørnepunktet. Bruk en avrunding der.
- En bue som dreier mot klokken i åpningen, som går mot klokken (en innvendig avrunding i platen), må ha en radius som er større enn grovforskyvningen, 0.245 mm. Styringen avviser ikke en mindre bue: den utelater buen fra hver passering med større forskyvning, og skjærer et skarpt hjørne. CamCraft avviser den. Alle buer har radier fra 0.5 til 20 mm.
- Vegger som ikke er naboer, holder en avstand på mer enn to grovforskyvninger pluss det lengste grovhjørnet, omtrent 1 til 1.2 mm.
- Minst én rett vegg er parallell med X eller Y. Plasser hullet inne i åpningen, minst 3 mm innenfor denne veggen, med minst 3 mm av veggen på hver side av den vinkelrette innkjøringen. Hele 2 mm-hullet ligger mer enn 1 mm fra alle vegger, og den rette innføringen holder seg mer enn 0.4 mm fra alle andre vegger. CamCraft kjører inn i den nærmeste veggen av denne typen.
- Alle forbindelser og buesentre må ligge på ISO-rutenettet med fem desimaler, med like kvadrerte radier i begge ender av hver bue. Styringen flytter sentrum i en bue der radiene avviker litt, og tegner ingen bane når de avviker mer.
- La det være minst 0.4 mm plate mellom emnekanten og hver vegg og hvert bueytterpunkt i åpningen. Annen tegningsgeometri må ikke berøre eller gå inn i åpningen.

ISO-objektet lister den nominelle åpningen mot klokken fra innkjøringen med `G01`-, `G02`- og `G03`-blokker og inkrementelle `I`/`J`-sentre. Oppspenningsskriptet er matriseoppspenningen (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

`REENT20`-jobben har R2-hjørner, en tann med to skarpe spisser på høyre vegg, en tunge med en rund R4-spiss på øvre vegg, og hullet i X0 Y−7. På en frakoblet kopi av styringsprogramvaren ble jobben importert med null trinn, fikk TECCUT-raden for 20 mm og besto FORMALCHECK. Plottet viste grovpasseringen inne i åpningen, en konsentrisk bue for hver avrunding, en rund sving ved hver tannspiss og separasjonen på 1 mm før innkjøringen.

## Åpne jobben i Agie Control

Hold alle filene i jobbmappen samlet. En stempelgruppe har ett ISO-objekt for hvert arbeid: importer hvert av dem. Åpne **Imp/exp** i filbehandleren i styringen, og importer ISO-objektet til **ISO Sys**. Importer deretter SBL-filen til **SBL Sys**, og behold den tilhørende SBR-filen ved siden av SBL-filen. Velg **New workpiece → Script Files** i arbeidsstykkelisten, velg den importerte SBL-filen og bekreft med **OK**.

Velg det nyopprettede stykket. Etter gjentatt import kan et tidligere stykke beholde maskineringstrinnene sine. Sammenhold ISO-geometrien og tredehullet i det nye arbeidet med oppspenningen. Kontroller at det nye arbeidet viser **[0]**. På dette tidspunktet skal **FORMALCHECK** melde udefinert teknologi.

1. Åpne **Work Details** på det nye arbeidet. Verifiser stål **0001**, tråd **Berco Cut 0.25**, emnehøyden du valgte (**15**, **20**, **40** eller **80 mm** for et stempel, **20 mm** for en matrise) og den gjeldende arbeidskvaliteten. De ønskede verdiene for **CCB030** er **Ra 0.30**, **Te 1.50** og **Tkm 1.00**, med tre alternativer deaktivert. For **CCB035** er ønsket Ra **0.35**, og hastighetsalternativet er aktivert. Kontroller de to alternativene som styringen viser. En kvalitet med samme navn som allerede ligger i styringen, kan ha andre verdier.
2. Hvis en synlig verdi avviker, bruker du **Quality → Define** på dette arbeidet for å velge de ønskede verdiene. Bekreft de gjeldende innstillingene før du går videre.
3. Åpne **Technology**, velg **TECCUT** og velg **Assign** på den tilhørende raden. Inspiser de genererte trinnene. Grov- og trimforskyvningene må stemme med raden for den valgte emnetykkelsen i [QN2-forskyvninger etter emnetykkelse](#qn2-offsets-by-stock-thickness), i den rekkefølgen. Postprosessorgjennomgangen oppgir de samme fire forskyvningene. For **CCB035** kontrollerer du i stedet teknologinavnet og de fem forskyvningene under **Be om Ra 0.35 µm for ett stempel på 20 mm**. En matriseplate og en åpen avkapping er alltid 20 mm tykke, så de bruker raden for 20 mm. For 20 mm emne er forskyvningene **0.245, 0.155, 0.140 og 0.134 mm**.
4. Kjør **FORMALCHECK**. Gå gjennom feil og advarsler. Lagre stykket og kjør **GRAFICHECK**. Kontroller det installerte XY-nullpunktet og vandringen, tilkjøringen fra hullet og korrigeringen: utenfor et stempel, innenfor en matriseåpning. Verifiser skillestrekningen på 1 mm, trimmerekkefølgen og støtten for når stempelet eller utfallet løsner. CamCraft beordrer ingen manuell pause før snittet som skjærer stykket løs.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=no&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=no&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).

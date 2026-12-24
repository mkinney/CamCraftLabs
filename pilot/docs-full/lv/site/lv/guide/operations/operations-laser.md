+++
title = "Lāzergriešana"
description = "Operācija Laser Profile: griezuma platums, griešanas virziens, pieejas un atvirzīšanas kustības, materiāla tiltiņi, jauda, tai nepieciešamā lāzergriešanas iekārta un atteikumi, ar kuriem visticamāk saskarsieties."
weight = 8
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par **Lāzera profils** — vienīgo veidu [operāciju](@/guide/operations/_index.md) lentes grupā **Laser**. Par pašām cilnēm un to, ko izvēlas klikšķis, skatiet minēto lapu; par to, ko atteikums nozīmē kopumā, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir norādīti mm (collu dokumentā — collās), padeves — mm/min (in/min), laiki — sekundēs, jauda — procentos no lāzera avota maksimālās jaudas.

Zilā krāsa rāda operācijas pārvietojumus; pelēkā rāda sagatavi. Shēma nav ģenerēta NC trajektorija, un tai nav mēroga.

## Darbgalds, instruments un postprocesors

**Lāzergriešanas iekārta.** Operācijai Laser Profile nepieciešams uzstādījums, kura darbgalds ir lāzergriešanas iekārta (darbgalda veids `laser`, skatiet [Darbgaldi](@/guide/check-and-post/machines.md)).

**Lāzera galva.** Instruments ir **Laser head**, un tā diametrs ir griezuma platums. Sākuma katalogā ir `LZ-KERF-020` (griezuma platums 0.2 mm). Cita veida instruments tiek noraidīts ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Postprocesors Grbl 1.1 Laser.** Komplektā iekļautā darbgalda veidne `Grbl laser cutter (template)` (darbgalda režīms **Laser cutting**) norāda postprocesoru `Grbl 1.1 Laser`, un tas ir vienīgais postprocesors, ko saņem lāzergriešanas iekārta. Katram griezumam tas ieraksta ātro pārvietojumu uz caurdedzināšanas punktu, caurdedzināšanu ar nemainīgu jaudu (`M3` ar `G4` aizturi, kas ilgst caurdedzināšanas laiku; aiztures nav, ja caurdedzināšanas laiks ir 0), tad griezumu ar dinamisku jaudu (`M4`) un `M5` pirms nākamā ātrā pārvietojuma. S vārds ir jauda: pilna jauda ir S1000, ja vien nemaināt postprocesora opciju `maxPower`. Programmas galvenē ir norādīts pirms palaišanas vadības sistēmā iestatīt `$32=1` (lāzera režīms) un iestatīt `$30` uz šo vērtību.

Postprocesors noraida, ziņojumā to nosaucot: sadaļu, kurai nav lāzera jaudas (frēzēšanas, plazmas vai ūdens strūklas trajektoriju), darbgaldu, kas nav lāzergriešanas iekārta, vārpstas ātrumu, dzesēšanas šķidrumu, **In control** kompensāciju (G41/G42), griezumu, kurā mainās Z, iebūvētu ciklu un griezumu ārpus norādītā ass gājiena. Cits postprocesors lāzergriešanas iekārtā tiek noraidīts, ziņojumā to nosaucot. Sagataves simulācija nevērtē materiāla noņemšanu ar lāzeru.

## Lāzera profils

{{ <icon name="op-laser-profile" /> }} ![Skats no augšas: stars vispirms izgriež caurumu, sākot ar caurdedzināšanu tā iekšpusē, pēc tam plāksnes ārējo kontūru, sākot ar caurdedzināšanu atgriezumā.](../../../operation-paths.svg#LaserProfile)

**Paredzēts:** detaļu izgriešanai no plakanas loksnes ar lāzera staru: viens caurejošs griezums katrai kontūrai, ar griezuma platuma nobīdi uz atgriezuma pusi, pieejas kustībām, kas sākas atgriezumā, un caurumiem, kas tiek izgriezti pirms ārējās kontūras, kura atbrīvo detaļu. Griezumam ir tie paši noteikumi kā operācijai [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Izvēle:** griežamās noslēgtās kontūras un atvērtie posmi cilnē Geometry. Bez izvēles tiek griezts modeļa caurejošais siluets. Par avotu var būt arī vesels izvietots DXF profils: katra skices ķēde tiek nolasīta ar tās izvietojumu, griezuma platums atrodas atgriezuma pusē (ārpus ārējās kontūras, cauruma iekšpusē), un caurumi tiek izgriezti vispirms. Nederīgs gredzens tiek noraidīts, ziņojumā to nosaucot. Atsevišķi izvēlētas DXF profila ķēdes joprojām tiek noraidītas, ziņojumā tās nosaucot.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Griezuma platums | Lāzera galva: lāzera galvas diametrs |
| Ģeometrija | Kompensācija | Datorā (nobīdīta trajektorija); vai vadības sistēmā (G41/G42) |
| Ģeometrija | Virziens | Ārējās kontūras CW, caurumi CCW; vai apgriezti: ārējās kontūras CCW, caurumi CW |
| Ģeometrija | Atvērtā posma puse | Uz viduslīnijas |
| Ģeometrija | Izvadīt lokus kā taisnes | izslēgts (ja ieslēgts, taišņu pielaide 0.01) |
| Augstumi | Drošais augstums (stars izslēgts) / Loksnes augša / Loksnes apakša | no uzstādījuma |
| Gājieni | Noturēt ar materiāla tiltiņiem | izslēgts |
| Lead in / Lead out | Pieejas un atvirzīšanas kustību forma | Loks |
| Lead in / Lead out | Pievirzīšanas garums / Atvirzīšanas garums | 2 / 1 |
| Padeves | Griešanas padeve | 600 |
| Padeves | Jauda | 50 % |
| Padeves | Caurdedzināšanas laiks | 0.5 |

**Griezuma platums.** Trajektorija ir stara centrs: katra griešanas kustība atrodas pusi griezuma platuma no detaļas, atgriezuma pusē. Loksnes augšā tiek veikts viens caurejošs griezums; dziļuma soļu nav.

**Tiltiņi.** **Hold with tabs** atstāj neizgrieztas spraugas **Tab width** platumā, kas notur detaļu loksnē. **Automatic tabs** vienmērīgi izvieto noteiktu skaitu tiltiņu vai pa tiltiņam ik pēc noteikta attāluma ap katru ārējo kontūru, neskarot asos stūrus. Ja norādīts attālums, neviens griezums starp diviem tiltiņiem nav garāks par šo attālumu: ja tiltiņš jāpārbīda nost no stūra, CamCraft pievieno vēl vienu tiltiņu. Tiltiņa pozīcija attiecas uz kontūru, kas ir vistuvāk tās X, Y. Kontūras individuālais iestatījums piešķir kontūrai, kas ir vistuvāk tā punktam, savus automātiskos tiltiņus vai nevienu. **Suppress an automatic tab** (cilne Passes) izlaiž automātisko tiltiņu, kas ir vistuvāk jūsu norādītajam punktam, tiltiņa platuma un griezuma rādiusa summas robežās; pārējie tiltiņi saglabā savas vietas. Punkts, kas nenorāda nevienu automātisko tiltiņu, vai divi punkti, kas norāda vienu un to pašu, tiek noraidīti ar paziņojumu, kurā tie nosaukti. MCP `edit_operation` iestata sarakstu ar `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (cilne Passes) pārbīda katras kontūras pirmo automātisko tiltiņu par šādu attālumu gar tās griezumu no tās garākās malas vidus; pārējie seko, skaits nemainās, un nobīde turpinās apkārt kontūrai. 0 (noklusējums) izvieto tiltiņus tur, kur tie vienmēr bijuši. MCP `edit_operation` to iestata ar `{"tabs": {"start_offset": 10}}`.

**Stūru cilpas un pārgriešana.** Tāpat kā [Plasma Profile](@/guide/operations/operations-plasma.md) operācijā, ārējam stūrim, kas pagriež griezumu par noteiktu leņķi vai vairāk, atgriezumā var pievienot trīsstūra vai loka cilpu, un **overcut** turpina katras slēgtās kontūras griezumu aiz tās sākuma. Tās iestata caur MCP (`corner_loops` un `overcut`), tās tiek noraidītas ar **In control** kompensāciju un tiek pārbaudītas attiecībā pret detaļu un tās kaimiņiem, ņemot vērā griezuma platumu. Cilpa, kurai nav vietas, tiek saīsināta vai noraidīta ar paziņojumu, kurā tā nosaukta.

**Jauda.** Jauda ir procenti no avota maksimālās jaudas: vairāk par 0 un ne vairāk kā 100. Lappuse nosauc jaudu, kas ir ārpus šī diapazona, un komanda to noraida.

**Padeves.** Norādiet jaudu un padevi atbilstoši materiālam un loksnes biezumam no avota griešanas datiem. Noklusējuma vērtības ir tikai sākumpunkts.

**Biežākie noraidījumi:** "laser profile: no contour to cut"; "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"; "laser profile: the kerf width must be a positive number (it is ...)"; "laser profile: the sheet's bottom (...) stands above its top (...)".

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

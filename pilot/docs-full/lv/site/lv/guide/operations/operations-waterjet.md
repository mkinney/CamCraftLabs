+++
title = "Ūdens strūklas griešana"
description = "Waterjet Profile operācija: griezuma platums, griešanas virziens, ieejas un izejas ceļi, tiltiņi, tai nepieciešamā ūdens strūklas mašīna un postprocesors, kā arī atteikumi, ar kuriem visticamāk saskarsieties."
weight = 7
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par **Ūdens strūklas profils**, vienīgo veidu [operāciju](@/guide/operations/_index.md) lentes **Waterjet** grupā. Par pašām cilnēm un to, ko atlasa klikšķis, skatiet minēto lapu; par to, ko vispār nozīmē atteikums, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir norādīti mm (collu dokumentā – collās), padeves – mm/min (in/min), laiks – sekundēs.

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

## Darbgalds, instruments un postprocesors

**Ūdens strūklas mašīna.** Waterjet Profile nepieciešams uzstādījums, kura mašīna ir ūdens strūklas griešanas mašīna (skatiet [Mašīnas](@/guide/check-and-post/machines.md)).

**Sprausla.** Instruments ir **Waterjet nozzle**, un tā diametrs ir griezuma platums. Cita veida instruments tiek noraidīts ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width").

**Ūdens strūklas postprocesors.** Vispārīgais ISO abrazīvās ūdens strūklas postprocesors (`waterjet-iso.cps`) paredzēts tikai ūdens strūklas mašīnām. Tas katrai kontūrai atver un aizver strūklu un var izvadīt lokus kā taisnes vadības sistēmai bez G2/G3. Ja postprocesors bez strūklas funkcijām (jet hooks) saņem ūdens strūklas sadaļu, postprocesora brīdinājumi to nosauc ("... does not define onJetOn / onJetOff - use a waterjet post").

## Ūdens strūklas profils

{{ <icon name="op-waterjet-profile" /> }} ![Skats no augšas uz strūklas gājienu no caurduršanas punkta atgriezumā pa loka ieejas ceļu un apkārt loksnes ārējam profilam.](../../../operation-paths.svg#WaterjetProfile)

**Paredzēts:** detaļu izgriešanai no plakanas loksnes: viens caurejošs griezums katrai kontūrai, griezuma platuma nobīde uz atgriezuma pusi, ieejas ceļi, kas sākas atgriezumā, un caurumi, ko izgriež pirms ārējās kontūras, kura atbrīvo detaļu.

**Atlase:** griežamās noslēgtās kontūras un atvērtās līniju virknes cilnē Geometry. Bez atlases tiek griezts modeļa caurejošais siluets.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Griezuma platums | Sprausla: sprauslas diametrs |
| Ģeometrija | Kompensācija | Datorā (nobīdīta trajektorija); vai vadības sistēmā (G41/G42) |
| Ģeometrija | Virziens | Ārējās kontūras CW, caurumi CCW; vai apgriezti: ārējās kontūras CCW, caurumi CW |
| Ģeometrija | Atvērtā posma puse | Uz viduslīnijas |
| Ģeometrija | Izvadīt lokus kā taisnes | izslēgts (ja ieslēgts, taišņu pielaide 0.01) |
| Augstumi | Drošais augstums (strūkla izslēgta) / loksnes augša / loksnes apakša | no uzstādījuma |
| Gājieni | Noturēt ar materiāla tiltiņiem | izslēgts |
| Lead in / Lead out | Pieejas un atvirzīšanas kustību forma | Loks |
| Lead in / Lead out | Pievirzīšanas garums / Atvirzīšanas garums | 3 / 2 |
| Padeves | Griešanas padeve | 100 |
| Padeves | Caurduršanas laiks / abrazīva aizture | 1 / 0 |

**Griezuma platums.** Trajektorija ir strūklas centrs: katra griešanas kustība atrodas pusi no griezuma platuma attālumā no detaļas, atkritumu pusē. Loksnes augšpuses līmenī tiek veikts viens caurejošs griezums; dziļuma soļu nav.

**Tiltiņi.** **Hold with tabs** atstāj neizgrieztas spraugas **Tab width** platumā, kas notur detaļu loksnē. **Automatic tabs** vienmērīgi izvieto noteiktu skaitu tiltiņu vai pa tiltiņam ik pēc noteikta attāluma ap katru ārējo kontūru, neskarot asos stūrus. Ja norādīts attālums, neviens griezums starp diviem tiltiņiem nav garāks par šo attālumu: ja tiltiņš jāpārbīda nost no stūra, CamCraft pievieno vēl vienu tiltiņu. Tiltiņa pozīcija attiecas uz kontūru, kas ir vistuvāk tās X, Y. Kontūras individuālais iestatījums piešķir kontūrai, kas ir vistuvāk tā punktam, savus automātiskos tiltiņus vai nevienu. **Suppress an automatic tab** (cilne Passes) izlaiž automātisko tiltiņu, kas ir vistuvāk jūsu norādītajam punktam, tiltiņa platuma un griezuma rādiusa summas robežās; pārējie tiltiņi saglabā savas vietas. Punkts, kas nenorāda nevienu automātisko tiltiņu, vai divi punkti, kas norāda vienu un to pašu, tiek noraidīti ar paziņojumu, kurā tie nosaukti. MCP `edit_operation` iestata sarakstu ar `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (cilne Passes) pārbīda katras kontūras pirmo automātisko tiltiņu par šādu attālumu gar tās griezumu no tās garākās malas vidus; pārējie seko, skaits nemainās, un nobīde turpinās apkārt kontūrai. 0 (noklusējums) izvieto tiltiņus tur, kur tie vienmēr bijuši. MCP `edit_operation` to iestata ar `{"tabs": {"start_offset": 10}}`.

**Stūru cilpas un pārgriešana.** Tāpat kā [Plasma Profile](@/guide/operations/operations-plasma.md) operācijā, ārējam stūrim, kas pagriež griezumu par noteiktu leņķi vai vairāk, atgriezumā var pievienot trīsstūra vai loka cilpu, un **overcut** turpina katras slēgtās kontūras griezumu aiz tās sākuma. Tās iestata caur MCP (`corner_loops` un `overcut`), tās tiek noraidītas ar **In control** kompensāciju un tiek pārbaudītas attiecībā pret detaļu un tās kaimiņiem, ņemot vērā griezuma platumu. Cilpa, kurai nav vietas, tiek saīsināta vai noraidīta ar paziņojumu, kurā tā nosaukta.

**Pieejas un atejas kustības.** Caurduršana notiek atkritumu materiālā. Pieejas vai atejas kustība, kurai blakus detaļai nepietiek vietas, tiek saīsināta, un šaurā caurumā caurduršana notiek tā centrā.

**Padeves.** Norādiet griešanas datus materiālam un loksnes biezumam pēc sprauslas receptes. Noklusējuma padeve un caurduršanas laiks ir tikai drošas sākuma vērtības.

**Biežākie atteikumi:** "waterjet profile: no contour to cut" (nav kontūras, ko griezt); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (loksnes apakša atrodas virs tās augšas); "the kerf width must be a positive number (it is ...)" (griezuma platumam jābūt pozitīvam skaitlim); "the cut feed must be a positive number (it is ...)" (griešanas padevei jābūt pozitīvam skaitlim).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

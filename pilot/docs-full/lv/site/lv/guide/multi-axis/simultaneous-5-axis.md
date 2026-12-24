+++
title = "5 asu vienlaicīgā"
description = "Swarf, plūsmas apstrāde, kontūru frēzēšana un rupjapstrāde ar kustīgu instrumenta asi: apsteidze, sānu sagāzums un sagāzuma ierobežojums."
weight = 4
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Vienlaicīgā 5 asu apstrādē **instrumenta ass pārvietojas attiecībā pret detaļu**, bet lineārās asis tai seko. Darbgalds var pagriezt galvu, sagatavi vai abas. CamCraft tam ir astoņas operācijas: 5-Axis Contour (piecu asu kontūru frēzēšana), 5-Axis Parallel (piecu asu paralēlā apstrāde), 5-Axis Flow (piecu asu plūsmas apstrāde), Swarf, Advanced Swarf, Multi-Axis Rough (daudzasu rupjapstrāde), Multi-Axis Contour (daudzasu kontūru frēzēšana) un Multi-Axis Deburr (daudzasu atskarpju noņemšana), visas grupā **Multi-axis**. Katras operācijas iestatījumi, noklusējumi, apsteidze, sānu sagāzums, maksimālais sagāzums, izvairīšanās no kāta sadursmes un atteikumi ir aprakstīti uzziņā [Daudzasu operācijas](@/guide/multi-axis/operations-multiaxis.md). Šajā lapā ir tas, kā tajā uzziņā nav: kas jānodrošina darbgaldam un postprocesoram, pārbaudes un recepte.

## Kas nepieciešams

- Darbgalds, kas sagāžas divos virzienos: `tilthead.mch` ir vienīgais komplektā iekļautais fails ar divām sasveramām griešanās asīm. Parauga abās pusēs balstītais sasveramais rotācijas galds `ac-trunnion-mach4.mch` sagāžas ar A un pagriež detaļu ar C, bet tā postprocesors `mach4.cps` noraida vienlaicīgu kustību. Doosan un microARC 4 failos ir viens A galds, kas pozu var sasniegt tikai plaknē, kura ir šķērsām asij A; darbgalda pārbaude noraida pozu, ko tas nevar sasniegt.
- Postprocesors, kas raksta TCP: `fanuc.cps` vai `doosan-dnm.cps`. Nevienam citam komplektā iekļautajam postprocesoram šī vienlaicīgā 5 asu režīma nav. Tormach un Haas postprocesori atbalsta nepārtrauktu apstrādi ar A ap X, kas ir cits režīms. Mach4 postprocesors atbalsta tikai indeksētu AC apstrādi. Haas postprocesors arī raksta vienlaicīgās apstrādes sadaļu A B abās pusēs balstītam sasveramam galdam bez TCP: tas pats aprēķina asu pozīcijas un raksta tās G93 apgrieztā laika režīmā (skatiet [Postprocesēšana](@/guide/check-and-post/posting.md)).

## Checks

Skatiet [Pārbaudes](@/guide/multi-axis/checks.md). Īsumā: darbgalda pārbaude vērtē pozētās kustības attiecībā pret griešanās asu gājienu, sasvērta instrumenta sasniedzamības likumi vērtē kātu un turētāju attiecībā pret detaļu un palīgierīcēm, un sagataves simulācija nevērtē programmas ar pozētu instrumentu.

## Recepte: līnijvirsmas sienas galapstrāde ar Swarf

1. Uzstādiet `tilthead.mch` ar `fanuc.cps` vai `doosan-dnm.cps`.
2. Importējiet detaļu ar līnijvirsmas sienu (lāpstiņu vai konisku sānu sienu).
3. Pievienojiet **Swarf** ar instrumentu, kas ir frēze ar lodveida galu. Apsteidzi un sānu sagāzumu atstājiet ar vērtību nulle, maksimālo sagāzumu (Max tilt) iestatiet uz 90 un atstājiet **Stepover** tukšu, lai to noteiktu grēdiņas augstums (Cusp height).
4. Palaidiet to. Ja modelis ir izliekts divos virzienos, atteikumā tas ir nosaukts; tā vietā izmantojiet **5-Axis Parallel**.
5. Palaidiet postprocesoru, pēc tam pirms griešanas izlasiet darbgalda pārbaudes rezultātu un visus brīdinājumus.

## Nav realizēts

- Vispārīga izvairīšanās no singularitātēm patvaļīgām darbgaldu konfigurācijām. Atbalstītais A/B asu risinātājs saglabā iepriekšējo stāvokli un noraida zara pārlēcienus griešanas laikā, bet nemodelē katras vadības sistēmas griešanās asu dinamiku.
- Pilnīga darbgalda ķermeņa sadursmju simulācija. Norādīts vārpstas ķermenis piedalās palīgierīču pārbaudēs; tas nepierāda, ka katrai darbgalda galvai, galdam, kabelim vai citam komponentam ir drošs attālums.
- Programmas ar pozētu instrumentu vērtēšana sagataves simulācijā.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

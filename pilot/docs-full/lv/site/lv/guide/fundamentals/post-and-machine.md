+++
title = "Postprocesora un darbgalda īpatnības"
description = "Sākuma ieraksts, mērvienības, instrumenta centra punkta izvade un pirmās programmas pārbaude jaunā darbgaldā."
weight = 8
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

**Postprocesors ir dialekts.** Vienu un to pašu instrumenta trajektoriju dažādām vadības sistēmām pieraksta atšķirīgi: kā izsauc instrumenta maiņu, kā pieraksta standarta ciklu, kādus vārdus vadības sistēma pieņem vienā rindā.

**Drošs sākuma ieraksts.** Programmai nevajadzētu būt atkarīgai no tā, ko atstājusi iepriekšējā. Pirmais ieraksts skaidri norāda režīmus: absolūto pozicionēšanu (G90), izslēgtu frēzes rādiusa kompensāciju (G40), atceltu instrumenta garuma kompensāciju (G49), atceltus standarta ciklus (G80), darba koordinātu sistēmas nulles punktu (G54 un tam radniecīgos) un plakni. Pēc tam instrumenta maiņa un garuma korekcija.

**Colla vai milimetrs.** Vadības sistēma, ko pēdējā programma atstājusi collu režīmā, milimetru skaitļus nolasa kā collas, un tā ir 25 reižu kļūda. Mērvienību norāda ar G20 (collas) vai G21 (milimetri) atsevišķā ierakstā pirms jebkādas kustības saskaņā ar RS-274.

**Ar instrumenta centra punktu (TCP) vai bez tā.** Darbgaldā ar sagāžamām asīm vadības sistēma var vai nu noturēt instrumenta galu programmētajā punktā, kamēr asis sagāžas (TCP, saukts arī par RTCP vai TCPM, ar tādu vārdu kā G43.4), vai arī programmu var rakstīt, izmantojot asu pozīcijas. Trīsasu darbgaldam nav ne viena, ne otra.

**Jauna darbgalda pirmā programma.** Vispirms izpildiet programmu gaisā, bez materiāla griešanas. Pārbaudiet mērvienības, salīdziniet darba koordinātu sistēmas nulles punkta un instrumentu garuma skaitliskās vērtības ar darbgaldā saglabātajām, pārbaudiet vārpstas griešanās virzienu un to, kā darbgalds veic instrumenta maiņu. Pēc tam pārejiet pie [programmas pārbaudes darbgaldā](@/guide/fundamentals/proving-out.md).

## Ko dara CamCraft

- **Iebūvētie postprocesori** ir skripti. Piemēri: Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera un Fanuc Lathe. Varat ielādēt arī savu. Uzstādījumā izvēlas tā postprocesoru un darbgaldu; skatiet [Uzstādījumi](@/guide/set-up/setups.md) un [Darbgaldu tipi](@/guide/check-and-post/machines.md).
- **Sākuma ieraksti.** Katrā operācijā Fanuc saimes postprocesors ieraksta absolūto koordinātu režīmu, darba koordinātu sistēmas nulles punktu, frēzes rādiusa kompensācijas izslēgšanu, atceltu instrumenta garuma korekciju un atceltus konservētos ciklus, pēc tam instrumenta maiņu un garuma korekciju. Gan Fanuc, gan Haas postprocesors norāda XY plakni.
- **Mērvienības.** Dokumenta iestatījums **Program units** izvēlas milimetrus vai collas attēlojumam un postprocesētajai programmai. Darbgalda apraksta fails tās neizvēlas. Fanuc un Haas postprocesori ieraksta G21 (milimetri) vai G20 (collas) atsevišķā ierakstā pirms jebkādas kustības. Carvera postprocesors noraida dokumentu collās, jo tā aparātprogrammatūra pieņem tikai milimetrus. Pārbaudiet pirmo ierakstu pret mērvienībām, ko sagaida jūsu vadības sistēma.
- **Sagāzta izvade.** Fanuc postprocesors aktivizē savu instrumenta centra punkta režīmu (G43.4), kad trajektorija sagāž instrumentu. Starpdatu plūsma ir specificēta tā, ka postprocesors, kas darbgaldu patur prizmatiskā režīmā, sagāztu ierakstu noraida, nevis interpretē to citādi ([plūsmas specifikācija](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Skatiet [Darbgaldu tipi](@/guide/check-and-post/machines.md) un [Daudzasu operācijas](@/guide/multi-axis/operations-multiaxis.md).
- **Darbgalda apraksta faili** norāda faktus (ass gājienu, darbvārpstas apgriezienu diapazonu, instrumentu mainītāju, stingro vītņgriešanu, dzesēšanas kodus), un programma tiek pārbaudīta pret norādītajiem faktiem. Darbgalda apraksta fails negarantē, ka reāls darbgalds ir drošs: pārbaudiet tā skaitļus pēc rokasgrāmatas. Jauna darbgalda dokumentēšana ir aprakstīta [darbgalda pievienošanas ceļvedī](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Postprocesora izvade vienmēr ir tikai pirmais melnraksts. Pirms pirmās programmas palaišanas izlasiet to rindu pa rindai, salīdzinot ar jūsu vadības sistēmas rokasgrāmatu. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

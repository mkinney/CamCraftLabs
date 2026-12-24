+++
title = "Skaidu izvadīšana un dzesēšanas šķidrums"
description = "Skaidu izvadīšana no dziļiem griezumiem un dzesēšanas iestatījumi, ko ieraksta CamCraft."
weight = 5
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Principi

**Skaidām jāizkļūst no griešanas zonas.** Skaida, kas paliek dziļā kabatā vai rievā, tiek griezta atkārtoti. Tas uzkarsē griezējšķautni, saskrāpē virsmu un var iestrēdzināt instrumentu. Risks pieaug līdz ar dziļumu, šaurās rievās (kur skaidām nav kur palikt) un lipīgos materiālos.

**Dziļas kabatas un rievas.** Grieziet pakāpēs ar ierobežotu dziļumu, nevis visā instrumenta darba garumā. Rievā skaidas var izkļūt tikai pa instrumenta spirālveida kanālu, tāpēc izmantojiet vieglāku griešanas režīmu, mazāku pielikšanas dziļumu vai instrumentu ar mazāku zobu skaitu.

**Pakāpeniskā urbšana.** Dziļā urbumā urbis starp pakāpēm tiek daļēji vai pilnībā izvilkts, lai izvadītu skaidas un dzesēšanas šķidrums varētu nonākt līdz galam. Urbumam, kas dziļāks par dažiem diametriem, tas parasti ir nepieciešams.

**Gaiss, migla vai šķidruma plūsma.** Dzesēšanas šķidruma plūsma dzesē un aizskalo skaidas, un tā ir piemērota tēraudam un dziļiem griezumiem. Migla ir vieglāka dzesēšana ar mazāku šķidruma daudzumu. Gaisa strūkla aizpūš skaidas un novērš termisko triecienu, ko cietsakausējumam rada dzesēšanas šķidruma padeve ar pārtraukumiem; to bieži izvēlas alumīnijam un plastmasām. Dzesēšana caur instrumentu pievada šķidrumu pie instrumenta gala dziļā caurumā.

## Ko dara CamCraft

- **Urbšana ar pārtraukumiem.** Urbšanas operācijas **Cycle** piedāvā **Peck** skaidu laušanai un **Deep peck (full retract)** pilnai urbja izvilkšanai starp iegremdēšanas soļiem, līdztekus urbšanas, vītņošanas un izvirpošanas cikliem. **Peck depth** nosaka soļa lielumu. **Dwell at bottom** attiecas uz cikliem, kas to atbalsta.
- **Stepdown** ierobežo viena līmeņa dziļumu kabatās un rievās.
- **Coolant** izvēlas katrai operācijai atsevišķi: **Off**, **Flood**, **Mist**, **Air** vai **Through tool**. Postprocesors operācijai ieslēdz paša darbgalda kodu. **Air** ir gaisa strūkla, kas aizpūš skaidas bez šķidruma. Izvēle, kurai darbgaldam nav norādīts kods, piemēram, gaiss darbgaldā bez gaisa ieraksta vai dzesēšana caur instrumentu darbgaldā, kuram tās nav, bloķē postprocesoru, ziņojumā nosaucot šo izvēli, nevis tiek ierakstīta uz minējuma pamata. Dzesēšanas režīmus deklarē darbgalda apraksta fails; skatiet [Darbgaldu tipi](@/guide/check-and-post/machines.md). Darbgaldā, kura vienīgā dzesēšana ir gaiss, jaunas operācijas sākas ar **Air**.
- **Noklusējums nāk no darbgalda.** Jauna operācija sākas ar dzesēšanu, ko tās darbgalda apraksta fails norāda kā noklusējumu. Grbl, grblHAL, TinyG un Sienci AltMill frēzēšanas darbgaldos jaunas operācijas sākas ar **Off**: vairumam hobija klases darbgaldu nav dzesēšanas šķidruma plūsmas, un to M8 kontakts bieži nav pievienots vai vada kaut ko citu. Flood un Mist joprojām ir pieejami darbgaldam, kuram tie ir. Darbgalda apraksta failā bez norādīta noklusējuma jaunas operācijas sākas ar **Flood** vai, ja tajā nav norādīta šķidruma plūsma, ar tā pirmo dzesēšanas veidu. Operācija saglabā tajā ierakstīto dzesēšanu, tāpēc esošam dokumentam postprocesors izvada to pašu, ko iepriekš.
- **Dokuments glabā savu darbgalda kopiju.** Dokumentā, kas saglabāts, pirms šis noklusējums pastāvēja, jaunas operācijas joprojām sākas ar **Flood**. Lai iegūtu darbgalda noklusējumu, izvēlieties darbgaldu vēlreiz darbgaldu atlasītājā.

CamCraft nemodelē skaidas, tāpēc tas nevar jums pateikt, ka rieva aizsērēs ar skaidām. Vērojiet pirmo griezumu.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

+++
title = "Zvláštnosti postprocesoru a stroje"
description = "Úvodní blok, jednotky, výstup se středovým bodem nástroje a kontrola prvního programu na novém stroji."
weight = 8
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

**Postprocesor je dialekt.** Tatáž dráha nástroje se pro různé řídicí systémy zapisuje různě: jak se vyvolá výměna nástroje, jak se zapisuje pevný cyklus, která slova řídicí systém přijímá na jednom řádku.

**Bezpečný úvodní blok.** Program by neměl záviset na tom, co po sobě zanechal předchozí program. První blok výslovně udává režimy: absolutní programování (G90), vypnutou korekci poloměru nástroje (G40), zrušenou délkovou korekci nástroje (G49), zrušené pevné cykly (G80), posunutí počátku (G54 a příbuzné) a rovinu. Potom následuje výměna nástroje a délkový ofset.

**Palce, nebo milimetry.** Řídicí systém, který po posledním programu zůstal v palcích, čte milimetrové hodnoty jako palce, což je 25násobná chyba. Jednotka se podle RS-274 udává pomocí G20 (palce) nebo G21 (milimetry) v samostatném bloku před jakýmkoli pohybem.

**Se středovým bodem nástroje (TCP), nebo bez něj.** U stroje s naklápěcími osami může řídicí systém buď držet špičku nástroje v naprogramovaném bodě, zatímco se osy naklápějí (TCP, nazývané také RTCP nebo TCPM, se slovem jako G43.4), nebo může být program zapsán v polohách os. Tříosý stroj nemá ani jedno.

**První program na novém stroji.** Nejprve proveďte řez naprázdno. Zkontrolujte jednotky, hodnoty posunutí počátku a délek nástrojů porovnejte s tím, co má uloženo stroj, ověřte směr otáčení vřetena a to, jak stroj provádí výměnu nástroje. Potom přejděte k [odzkoušení programu](@/guide/fundamentals/proving-out.md).

## Co dělá CamCraft

- **Vestavěné postprocesory** jsou skripty. Patří mezi ně například Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera a Fanuc Lathe. Můžete také načíst vlastní. Upnutí si volí svůj postprocesor a stroj; viz [Upnutí](@/guide/set-up/setups.md) a [Typy strojů](@/guide/check-and-post/machines.md).
- **Úvodní bloky.** Na začátku každé operace zapíše postprocesor z rodiny Fanuc absolutní režim, posunutí počátku, vypnutou korekci poloměru nástroje, zrušený délkový ofset a zrušené pevné cykly, potom výměnu nástroje a délkový ofset. Postprocesory Fanuc i Haas udávají rovinu XY.
- **Jednotky.** Nastavení **Program units** v dokumentu volí milimetry nebo palce pro zobrazení i pro vygenerovaný program. Soubor stroje je nevolí. Postprocesory Fanuc a Haas zapisují G21 (milimetry) nebo G20 (palce) v samostatném bloku před jakýmkoli pohybem. Postprocesor Carvera odmítne palcový dokument, protože jeho firmware přijímá jen milimetry. Zkontrolujte první blok vůči jednotkám, které očekává váš řídicí systém.
- **Výstup s naklopením.** Postprocesor Fanuc aktivuje svůj režim středového bodu nástroje (G43.4), když dráha naklápí nástroj. Mezilehlý datový proud je specifikován tak, aby postprocesor, který ponechává stroj v prizmatickém režimu, záznam s naklopením odmítl, místo aby ho vyložil jinak ([specifikace datového proudu](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Viz [Typy strojů](@/guide/check-and-post/machines.md) a [Operace pro víceosové obrábění](@/guide/multi-axis/operations-multiaxis.md).
- **Soubory strojů** uvádějí údaje (pojezdy os, rozsah otáček vřetena, výměník nástrojů, tuhé závitování, kódy chladicí kapaliny) a program se kontroluje vůči uvedeným údajům. Soubor stroje není zárukou, že skutečný stroj je bezpečný: zkontrolujte jeho hodnoty podle manuálu. Zdokumentování nového stroje popisuje [průvodce zaváděním stroje](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Výstup postprocesoru je vždy jen první návrh. Před spuštěním si první program přečtěte řádek po řádku s manuálem svého řídicího systému. Viz [Postprocesing](@/guide/check-and-post/posting.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=cs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

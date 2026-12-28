+++
title = "Posebnosti postprocesora i mašine"
description = "Početna rečenica, jedinice, izlaz u središnjoj tački alata i provjera prvog programa na novoj mašini."
weight = 8
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Principi

**Postprocesor je dijalekt.** Ista putanja alata piše se različito za različite upravljačke jedinice: kako se poziva izmjena alata, kako se piše fiksni ciklus, koje riječi upravljačka jedinica prihvata u jednom redu.

**Sigurna početna rečenica.** Program ne bi trebao zavisiti od onoga što je ostalo iza prethodnog. Prva rečenica izričito navodi modove: apsolutno pozicioniranje (G90), isključenu kompenzaciju radijusa alata (G40), otkazanu kompenzaciju dužine alata (G49), otkazane fiksne cikluse (G80), nultu tačku radnog predmeta (G54 i srodni kodovi) i ravan. Zatim slijede izmjena alata i korekcija dužine.

**Col ili milimetar.** Upravljačka jedinica koju je posljednji program ostavio u colovima čita milimetarske brojeve kao cole, što je greška od 25 puta. Jedinica se navodi pomoću G20 (col) ili G21 (milimetar), u zasebnoj rečenici prije bilo kakvog kretanja, prema RS-274.

**Središnja tačka alata (TCP) ili ne.** Na mašini s osama za zakretanje upravljačka jedinica može držati vrh alata u programiranoj tački dok se ose zakreću (TCP, naziva se i RTCP ili TCPM, s riječju kao što je G43.4), ili se program može napisati preko položaja osa. Troosna mašina nema ni jedno ni drugo.

**Prvi program na novoj mašini.** Najprije napravite rez u prazno, bez materijala. Provjerite jedinice, vrijednosti nulte tačke radnog predmeta i dužina alata u odnosu na ono što je upisano u mašini, smjer vretena i način na koji mašina izvodi izmjenu alata. Zatim pređite na [probno puštanje](@/guide/fundamentals/proving-out.md).

## Šta radi CamCraft

- **Ugrađeni postprocesori** su skripte. Primjeri su Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Možete učitati i vlastite. Stezanje bira svoj postprocesor i mašinu; pogledajte [Stezanja](@/guide/set-up/setups.md) i [Tipovi mašina](@/guide/check-and-post/machines.md).
- **Početne rečenice.** Kod svake operacije postprocesor iz porodice Fanuc ispisuje apsolutni način rada, nultu tačku radnog predmeta, isključenu kompenzaciju radijusa alata, poništenu korekciju dužine i poništene fiksne cikluse, a zatim izmjenu alata i korekciju dužine. Postprocesori za Fanuc i Haas navode XY ravan.
- **Jedinice.** Postavka dokumenta **Program units** bira milimetre ili inče za prikaz i za NC program generisan postprocesorom. Datoteka s opisom mašine to ne bira. Postprocesori za Fanuc i Haas ispisuju G21 (milimetri) ili G20 (inči) u zasebnoj rečenici prije bilo kakvog kretanja. Postprocesor za Carvera odbija dokument u inčima jer njegov firmware prihvata samo milimetre. Provjerite prvu rečenicu u odnosu na jedinice koje vaša upravljačka jedinica očekuje.
- **Izlaz sa zakretanjem.** Postprocesor za Fanuc aktivira svoj način rada s vođenjem po vrhu alata (tool centre point, G43.4) kada putanja uključuje zakretanje alata. Međutok je specificiran tako da postprocesor koji mašinu zadržava u prizmatičnom režimu odbija zapis sa zakretanjem, umjesto da ga drugačije protumači ([specifikacija toka](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Pogledajte [Tipovi mašina](@/guide/check-and-post/machines.md) i [Višeosne operacije](@/guide/multi-axis/operations-multiaxis.md).
- **Datoteke s opisom mašine** navode činjenice (hod osa, raspon broja obrtaja vretena, izmjenjivač alata, kruto urezivanje navoja, kodove za rashladno sredstvo), a program se provjerava u odnosu na navedene činjenice. Datoteka s opisom mašine nije garancija da je stvarna mašina sigurna: provjerite njene brojčane vrijednosti prema priručniku. Dokumentovanje nove mašine opisano je u [vodiču za uvođenje mašine](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Izlaz postprocesora uvijek je samo prva verzija. Prije pokretanja pročitajte prvi program red po red uz priručnik svoje upravljačke jedinice. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

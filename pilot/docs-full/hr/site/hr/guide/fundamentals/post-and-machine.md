+++
title = "Posebnosti postprocesora i stroja"
description = "Početni blok, jedinice, izlaz sa središnjom točkom alata i provjera prvog programa na novom stroju."
weight = 8
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Načela

**Postprocesor je dijalekt.** Ista se putanja alata za različite upravljačke jedinice zapisuje različito: kako se poziva izmjena alata, kako se piše ugrađeni ciklus, koje riječi upravljačka jedinica prihvaća u jednom retku.

**Siguran početni blok.** Program ne bi trebao ovisiti o onome što je ostalo nakon prethodnog. Prvi blok izričito navodi modove: apsolutno pozicioniranje (G90), isključenu kompenzaciju polumjera alata (G40), poništenu kompenzaciju duljine alata (G49), poništene ugrađene cikluse (G80), nultočku obratka (G54 i srodne) i ravninu. Zatim slijede izmjena alata i korekcija duljine.

**Inč ili milimetar.** Upravljačka jedinica koju je prethodni program ostavio u inčima čita milimetarske brojeve kao inče, što je pogreška od 25 puta. Jedinica se navodi naredbom G20 (inč) ili G21 (milimetar), u zasebnom bloku prije bilo kakvog gibanja, prema RS-274.

**Sa središnjom točkom alata (TCP) ili bez nje.** Na stroju s nagibnim osima upravljačka jedinica može držati vrh alata u programiranoj točki dok se osi naginju (TCP, naziva se i RTCP ili TCPM, s naredbom kao što je G43.4) ili se program može pisati u položajima osi. Stroj s tri osi nema ni jedno ni drugo.

**Prvi program na novom stroju.** Najprije ga izvedite u zraku, bez rezanja materijala. Provjerite jedinice, vrijednosti nultočke obratka i duljina alata usporedbom s onima koje su pohranjene u stroju, smjer vrtnje vretena i način na koji stroj izvodi izmjenu alata. Zatim prijeđite na [uhodavanje programa](@/guide/fundamentals/proving-out.md).

## Što CamCraft radi

- **Ugrađeni postprocesori** su skripte. Primjeri su Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Možete učitati i vlastiti. Stezanje bira svoj postprocesor i stroj; pogledajte [Stezanja](@/guide/set-up/setups.md) i [Vrste strojeva](@/guide/check-and-post/machines.md).
- **Početni blokovi.** Na svakoj operaciji postprocesor iz obitelji Fanuc zapisuje apsolutni način rada, nultočku obratka, isključenu kompenzaciju alata, poništenu korekciju duljine i poništene ugrađene cikluse, a zatim izmjenu alata i korekciju duljine. Postprocesori Fanuc i Haas oba navode ravninu XY.
- **Jedinice.** Postavka **Program units** u dokumentu bira milimetre ili inče za prikaz i postprocesirani NC program. Datoteka stroja ne bira jedinice. Postprocesori Fanuc i Haas zapisuju G21 (milimetri) ili G20 (inči) u zasebnom bloku prije bilo kakvog gibanja. Postprocesor Carvera odbija dokument u inčima jer njegov firmware prihvaća samo milimetre. Provjerite prvi blok u odnosu na jedinice koje vaša upravljačka jedinica očekuje.
- **Izlaz s nagnutim alatom.** Postprocesor Fanuc uključuje svoj način upravljanja vrhom alata (G43.4) kada putanja alata naginje alat. Međutok je specificiran tako da postprocesor koji stroj drži u prizmatičnom načinu rada odbija zapis s nagibom umjesto da ga drukčije protumači ([specifikacija toka](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Pogledajte [Vrste strojeva](@/guide/check-and-post/machines.md) i [Operacije za višeosnu obradu](@/guide/multi-axis/operations-multiaxis.md).
- **Datoteke stroja** navode činjenice (hod osi, raspon brzine vretena, izmjenjivač alata, kruto urezivanje navoja, kodove za rashladno sredstvo), a program se provjerava u odnosu na navedene činjenice. Datoteka stroja nije jamstvo da je stvarni stroj siguran: provjerite njezine brojeve prema priručniku. Dokumentiranje novog stroja opisano je u [vodiču za uvođenje stroja](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Izlaz postprocesora uvijek je tek prva verzija. Prije pokretanja pročitajte prvi program redak po redak uz priručnik svoje upravljačke jedinice. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=hr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

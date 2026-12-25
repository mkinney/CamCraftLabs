+++
title = "Sztywność, drgania i ugięcie"
description = "Dlaczego długie narzędzia, cienkie ścianki i luźne zamocowania źle się sprawdzają przy skrawaniu i co należy zmienić."
weight = 4
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

**Stosunek długości narzędzia do średnicy.** Narzędzie ugina się jak belka wspornikowa: ugięcie rośnie z sześcianem wysięgu i maleje z czwartą potęgą średnicy. Przy wysięgu większym niż około czterokrotność średnicy narzędzie wymaga lżejszych przejść, a powyżej mniej więcej sześciokrotności - znacznie lżejszych. Ugięte narzędzie wykonuje zbieżną ściankę, przez co część jest u dołu szersza niż u góry.

**Cienkie ścianki i dna.** Cienka ścianka odgina się od narzędzia, odsprężynowuje i jest wtedy skrawana ponownie, co powoduje drgania, niedokładny wymiar i chropowatą powierzchnię. Cienkie dno zachowuje się tak samo pod obciążeniem osiowym.

**Zostaw zapas półfabrykatu dla sztywności, a wykańczanie zostaw na koniec.** Obrabiaj zgrubnie, dopóki część jest jeszcze grubym, sztywnym blokiem. Pozostaw naddatek na obróbkę wykańczającą, a cienkie elementy obrób na wymiar w końcowym lekkim przejściu, najlepiej w kilku płytkich przejściach, tak aby ściankę podpierał nieobrobiony materiał poniżej narzędzia.

**Odkształcanie się części.** Skrawanie uwalnia naprężenia w materiale, a mocowanie może odkształcić cienką część. Obróbka zgrubna obu stron przed obróbką wykańczającą którejkolwiek z nich oraz poluzowanie i ponowne lekkie zamocowanie przed przejściem wykańczającym to częste sposoby, aby pozwolić części się ułożyć.

**Gdy występują drgania.** Drgania typu chatter to drgania samowzbudne: równy, regularny ton i falista powierzchnia. Zmieniaj po jednej rzeczy naraz: zmniejsz opasanie radialne, skróć wysięg, sprawdź mocowanie przedmiotu, a następnie nieznacznie zwiększ lub zmniejsz prędkość obrotową wrzeciona (prędkość, która pozwala uniknąć rezonansu, znajduje się metodą prób). Zmniejszenie posuwu przy tej samej prędkości obrotowej zwykle pogarsza sytuację, ponieważ wiór staje się zbyt cienki.

## Co robi CamCraft

- **Stock to leave** na karcie Passes to naddatek na obróbkę wykańczającą: obróbka zgrubna zatrzymuje się o tę wartość przed modelem, a późniejsza operacja go zbiera. Ustaw wykańczanie na końcu; zobacz [Kolejność operacji](@/guide/check-and-post/order-of-operations.md).
- **Mostki zarysu** (liczba, szerokość i wysokość mostków) utrzymują obrabianą po profilu część połączoną z półfabrykatem, gdy wycinany jest jej kontur zewnętrzny.
- **Szerokość frezowania, głębokość skrawania i opasanie** ustawia się osobno dla każdej operacji, więc lekkie przejście wykańczające na cienkiej ściance jest osobną operacją z własnymi ustawieniami.
- **Oprawki i wysięg** są zapisane w danych narzędzia, a kolizje z nimi są sprawdzane ([Dobór narzędzi](@/guide/fundamentals/tool-selection.md)).
- **Workholding** i uchwyty obróbkowe należą do zamocowania, a kolizje z uchwytami obróbkowymi są sprawdzane; zobacz [Mocowanie przedmiotu](@/guide/set-up/workholding.md).

CamCraft nie modeluje ugięcia narzędzia, uginania się części ani drgań. Nie może ostrzec, że ścianka jest zbyt cienka lub narzędzie zbyt długie do danego przejścia. Ta ocena oraz kontrola pierwszego skrawania należą do Ciebie.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

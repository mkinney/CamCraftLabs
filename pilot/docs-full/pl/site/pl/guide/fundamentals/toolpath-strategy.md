+++
title = "Strategia toru narzędzia"
description = "Adaptacyjna i konwencjonalna obróbka zgrubna, frezowanie współbieżne i przeciwbieżne, strategie obróbki wykańczającej i obróbka resztkowa."
weight = 3
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

**Konwencjonalna obróbka zgrubna** wybiera kieszeń równoległymi do siebie pierścieniami lub rastrem. W narożach i przy zamykaniu pierścienia narzędzie nagle wchodzi w większą ilość materiału, więc obciążenie gwałtownie rośnie. Posuw i głębokość trzeba dobrać do najgorszego punktu.

**Adaptacyjna obróbka zgrubna (ze stałym opasaniem)** kształtuje tor tak, aby opasanie narzędzia wszędzie pozostawało blisko ustalonego limitu, z łukami zamiast ostrych skrętów. Ponieważ obciążenie jest stałe, pozwala ona na głębsze przejście osiowe i większy posuw oraz rozkłada zużywanie na całą długość ostrzy.

**Frezowanie współbieżne a przeciwbieżne.** We frezowaniu współbieżnym narzędzie w punkcie styku obraca się zgodnie z kierunkiem posuwu: wiór na początku jest gruby, a na końcu cienki. Zwykle daje to lepszą powierzchnię i mniej tarcia oraz wciąga narzędzie w materiał, dlatego wymaga maszyny bez luzów. Przy frezowaniu przeciwbieżnym wiór na początku jest cienki, a na końcu gruby, a narzędzie jest odpychane. Obróbka zgrubna twardej zgorzeliny na powierzchni czasem przemawia za tą metodą. Zwykle domyślnie stosuje się frezowanie współbieżne.

**Dobór strategii obróbki wykańczającej do powierzchni.** Do stromych ścianek pasują przejścia prowadzone na stałych poziomach Z (waterline). Do łagodnie nachylonych i płaskich obszarów pasują przejścia prowadzone po powierzchni rastrem, ponieważ przy przejściach waterline odstęp rośnie, gdy powierzchnia się wypłaszcza. Do dna pasuje pojedyncze płaskie przejście. Większość części 3D wymaga obu sposobów: podziel je według nachylenia, aby każda strategia obrabiała te powierzchnie, do których się dobrze nadaje.

**Obróbka resztkowa.** Po dużym narzędziu materiał zostaje w narożach i wąskich miejscach. Późniejszą operację mniejszym narzędziem można ograniczyć tylko do tych obszarów, zamiast skrawać wszystko od nowa.

## Co robi CamCraft

- **Adaptive** to rodzaj operacji (2D). Ustawienie **Method** pozwala wybrać **Spiral** lub **Trochoidal**, a na karcie Passes są **Optimal load** i **Stock to leave**. Metoda Trochoidal oferuje także **Max engagement**, **Loop width** i **Return** (**Auto**, **Microlift** lub **Retract**). **Forward step** należy do osobnej operacji Trochoidal Slot. Kieszeń 3D ma również strategię adaptacyjną na każdym poziomie.
- **Climb milling** to pole wyboru na karcie Feeds w rodzajach operacji frezowania.
- **3D Finish** oferuje Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph i Flow. **Steep and shallow** dzieli powierzchnię według nachylenia, z osobnym ustawieniem dla każdej ze stron.
- **Rest roughing** to pole wyboru w kieszeni 3D: domykająca drabinka przejść skrawa to, co pozostawiają poziomy. Między zamocowaniami półfabrykat można przenieść z poprzedniego zamocowania, aby późniejsze kontrole widziały, co pozostawiło wcześniejsze.
- Obróbka wykańczająca Pencil prowadzi narzędzie po wklęsłych narożach, których nie wybiera większy kulisty frez odniesienia.

Pełna lista rodzajów operacji i ich ustawień znajduje się na stronie [Operacje](@/guide/operations/_index.md); ich kolejność omawia strona [Kolejność operacji](@/guide/check-and-post/order-of-operations.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

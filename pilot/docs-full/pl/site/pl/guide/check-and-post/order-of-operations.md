+++
title = "Kolejność operacji"
description = "Jak ustalić kolejność operacji w zadaniu i jak CamCraft pomaga ją sprawdzić."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Kolejność w programie to decyzja technologiczna i jedna z głównych umiejętności w CAM. Te same operacje w innej kolejności mogą dać szybsze przejścia, lepsze trzymanie przedmiotu, ładniejsze wykończenie albo złamać narzędzie. CamCraft postprocesuje operacje w kolejności pokazanej w przeglądarce, więc wybrana kolejność jest kolejnością, w jakiej pracuje maszyna.

## Zasady i ich uzasadnienie

- **Najpierw frezowanie planowe.** Planowanie tworzy jedną płaską bazę i znaną wartość Z. Każda kolejna głębokość jest mierzona od powierzchni uzyskanej własnym przejściem, a nie od surowej powierzchni po przejściu piły.
- **Obróbka zgrubna przed wykańczającą.** Obróbka zgrubna usuwa większość materiału i pozostawia równomierny naddatek. Przejście wykańczające pracuje potem z małym, stałym obciążeniem, co utrzymuje stałe ugięcie i zużywanie narzędzia oraz jednolitą powierzchnię.
- **Ciężkie przejścia, dopóki część jest sztywna.** Usuwaj główną objętość, dopóki półfabrykat jest jeszcze pełnym blokiem. Cienkie ścianki, wysokie żebra i małe nadlewy zostaw na koniec, ponieważ gdy stoją samodzielnie, uginają się, drgają i mogą się przemieszczać podczas przejścia.
- **Najpierw duże narzędzia, potem małe do tego, co zostało.** Duży frez szybko usuwa materiał, ale nie wejdzie w ciasne narożniki. Mniejsze narzędzie obrabia potem tylko resztki, więc krótko pracuje w przejściu i podlega mniejszemu zużywaniu.
- **Otwory etapami.** Najpierw nawierć punktowo lub wykonaj nakiełek, aby wiertło zaczęło prosto, potem wierć, a następnie wykonaj rozwiercanie, wytaczanie, gwintowanie gwintownikiem lub frezowanie gwintu. To, czy wiercić przed wybraniem kieszeni w tym samym miejscu, czy po nim, zależy od usuwania wiórów i przebicia na wylot: wiercenie najpierw daje frezowi do kieszeni otwór startowy, a wiercenie później oznacza, że wiertło trafia na płaskie dno zamiast na przerywane.
- **Fazowanie i gratowanie na końcu.** Załamuj krawędź dopiero po wykończeniu ścian, które ją tworzą, bo inaczej następne przejście zostawi nowy zadzior lub usunie fazę powstałą przez fazowanie.
- **Zmiany narzędzia a grupowanie według cech.** Wykonanie razem wszystkich operacji jednym narzędziem oszczędza zmiany narzędzia. Wykonanie razem wszystkich operacji dla jednej cechy może oszczędzić ponownego pozycjonowania i sprawia, że jej obróbka zgrubna i obróbka wykańczająca następują krótko po sobie. Żadne z tych podejść nie zawsze wygrywa: wybieraj mniej zmian, chyba że część przemieszcza się lub stygnie między przejściami, które muszą do siebie pasować.
- **Grupuj według zamocowań.** W pierwszym zamocowaniu wykonaj wszystko, czego drugie potrzebuje, aby utrzymać i ustalić położenie części: czystą ściankę bazową, krawędź pod kątem prostym, otwór bazujący. Zobacz [Zamocowania](@/guide/set-up/setups.md).
- **Toczenie.** Splanuj czoło, obrób zgrubnie średnicę zewnętrzną, wykończ ją, wykonaj rowek, gwint, a następnie odetnij część. Obróbkę wewnętrzną (wiercenie i wytaczanie) wykonaj, zanim część zostanie osłabiona głębokimi rowkami lub długim wysięgiem.
- **Obróbka wieloosiowa.** Grupuj przejścia o tym samym kącie pochylenia lub indeksowania i ustaw kolejność indeksowań tak, aby oś obrotowa pokonywała jak najkrótszą drogę.

To są nawyki, a nie prawa. Cienką, długą część lepiej czasem wykończyć w środku programu, aby zachowała sztywność, a miękki materiał może w ogóle nie wymagać osobnego przejścia wykańczającego. Wybieraj pod kątem części, którą masz przed sobą.

## Jak CamCraft wspiera ustalanie kolejności

### Zmiana kolejności

Przeciągnij operację w przeglądarce, aby ją przenieść, lub wywołaj narzędzie MCP `reorder_operation`, aby przenieść ją przed lub za inną operację tego samego zamocowania. Obie metody wykonują to samo polecenie z możliwością cofnięcia, więc jedno cofnięcie przywraca poprzedni układ. Przeniesienie operacji do innego zamocowania jest odrzucane: operacja należy do jednego zamocowania, więc zamiast tego utwórz ją w tym drugim.

Kolejność jest zapisywana razem z projektem i stanowi jedyną kolejność programu. Odczytuje ją postprocesowanie, a także symulacja i obliczanie pozostałego materiału, więc to, co widzisz w przeglądarce, jest tym, co zostaje wygenerowane przez postprocesor i zasymulowane. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md).

### Późniejsze operacje widzą wcześniejsze

Informacje o samych rodzajach operacji zawiera strona [Operacje](@/guide/operations/_index.md).

CamCraft wykonuje przejścia w półfabrykacie po kolei, zgodnie z kolejnością programu, więc każda operacja widzi materiał pozostawiony przez wcześniejsze:

- **3D Pocket** ma opcję **Rest roughing**: końcową serię poziomów, w której przejścia z połową kroku usuwają to, co pozostawiły przejścia poziomowe.
- Sprawdzenia zasięgu i oprawki w operacji **Drill** odczytują powierzchnię pozostawioną przez wcześniejsze operacje zamocowania. Wiercenie po kieszeni jest oceniane względem dna kieszeni, a nie pierwotnej góry półfabrykatu.
- Nowe zamocowanie może przejąć półfabrykat z tego, co pozostawia poprzednie zamocowanie, dzięki czemu weryfikacja, obróbka resztek i sprawdzenia uchwytu w tym zamocowaniu widzą obrobioną część. Zobacz [Przenoszenie półfabrykatu do następnego zamocowania](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Z tego powodu przeniesienie operacji może zmienić działanie innej operacji. Po zmianie kolejności wygeneruj ponownie operacje następujące po niej i sprawdź wynik.

### Odmowy zależne od kolejności

CamCraft woli odmówić, niż wykonać przejścia według złego programu (zobacz [Jak czytać odmowę](@/guide/reference/refusals.md)). Niektóre odmowy wynikają z kolejności, ponieważ oceniają narzędzie względem materiału, który stoi w danym momencie:

- Wiertło, którego część robocza z rowkami nie sięga dna otworu, jest odrzucane z komunikatem takim jak "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (narzędzie: poza zasięgiem rowków chwyt wchodzi posuwem w nieobrobiony półfabrykat, czyli kolizja). Ponieważ to sprawdzenie odczytuje półfabrykat po wcześniejszych operacjach, przeniesienie wiercenia za kieszeń, która obniżyła powierzchnię, może usunąć ten problem, a przeniesienie go przed kieszeń może go przywrócić.
- Chwyt lub oprawka, które znajdują się w wolnej przestrzeni, ponieważ wcześniejsza operacja zamocowania usunęła tam materiał, nie są uznawane za kolizyjne. CamCraft ponownie ocenia każde takie zakwestionowanie chwytu lub oprawki względem tego, co pozostawiły wcześniejsze operacje, tak jak robi to dla szybkich ruchów i zagłębiania. Zakwestionowanie pozostaje w mocy dla szybkiego ruchu, ruchu z pochyleniem i pierwszego ruchu cyklu oraz wszędzie tam, gdzie nie można odczytać wcześniejszego materiału. Oprawka nad materiałem, który nadal stoi, w dalszym ciągu powoduje odrzucenie.
- Gwintownik jest oceniany na rdzeniu swojego gwintu. Gwintownik o skoku gwintu zbyt dużym, aby pozostał rdzeń, jest odrzucany z komunikatem, który go wymienia z nazwy ("tap leaves no thread core" (gwintownik nie pozostawia rdzenia gwintu)).

Oceniana jest także kolejność. Gwintownik lub frez do gwintów jest sprawdzany względem półfabrykatu, który pozostawia poprzedzająca go część programu: otwór, którego żadna wcześniejsza operacja zamocowania nie otworzyła wystarczająco głęboko, jest odrzucany z komunikatem, który go wskazuje ("the hole at (x, y) is not drilled yet" (otwór w tym punkcie nie jest jeszcze wywiercony)). Ustaw kolejność: nawiercanie, wiercenie, a potem gwint frezem lub gwintownikiem, i potwierdź to symulacją.

Otwór przelotowy może wychodzić w wolną przestrzeń pod częścią. Gdy wiertło przeszło przez ucho do szczeliny, takiej jak szczelina między dwoma uchami widełek lub wolna przestrzeń pod nawisem, gwintownik lub frez do gwintów może zejść w tę szczelinę. Sprawdzenie odczytuje materiał, który wcześniejsze operacje rzeczywiście pozostawiły nad otworem, a nie tylko górną powierzchnię. Półfabrykat, którego nie otworzyło żadne wiertło, nadal powoduje odrzucenie.

### Symulacja jako sprawdzenie

Przed postprocesowaniem przejdź krok po kroku przez **Simulate** w kolejności programu i użyj **Deviate**, aby zobaczyć, gdzie pozostał materiał lub gdzie przejście programu weszło w część. Zła kolejność często ujawnia się tam najpierw: narzędzie wykonujące puste przejście, przejście wykańczające trafiające na gruby próg, wiertło wchodzące w nieobrobiony półfabrykat.

## Przykład krok po kroku

Mała płyta, 80 x 50 x 20 mm, z kieszenią, czterema otworami przelotowymi i sfazowaną krawędzią zewnętrzną. Pierwsza wersja, w kolejności tworzenia operacji:

| # | Operacja | Narzędzie |
|---|---|---|
| 1 | Fazowanie krawędzi zewnętrznej | Frez do fazowania 90 stopni |
| 2 | Kieszeń (wykańczanie, pełna głębokość) | Frez trzpieniowy 6 mm |
| 3 | Wiercenie czterech otworów | Wiertło 8 mm |
| 4 | Frezowanie planowe góry | Frez do frezowania planowego 50 mm |
| 5 | Kieszeń (zgrubnie) | Frez trzpieniowy 12 mm |

Po zmianie kolejności w przeglądarce (lub za pomocą `reorder_operation`):

| # | Operacja | Narzędzie |
|---|---|---|
| 1 | Frezowanie planowe góry | Frez do frezowania planowego 50 mm |
| 2 | Kieszeń (zgrubnie) | Frez trzpieniowy 12 mm |
| 3 | Kieszeń (wykańczanie) | Frez trzpieniowy 6 mm |
| 4 | Wiercenie czterech otworów | Wiertło 8 mm |
| 5 | Fazowanie krawędzi zewnętrznej | Frez do fazowania 90 stopni |

Dlaczego druga kolejność jest lepsza:

- Frezowanie planowe przechodzi na początek, więc każda późniejsza głębokość jest mierzona od obrobionej góry.
- Kieszeń jest podzielona na obróbkę zgrubną, a potem wykańczającą. Duży frez usuwa większość materiału, a mały tylko czyści i wykańcza, zamiast robić wszystko sam.
- Otwory są wykonywane po kieszeni, więc wiertłu nie przeszkadza zgrubnie obrobiona ścianka kieszeni, a jego zasięg jest sprawdzany względem powierzchni, która teraz istnieje.
- Fazowanie jest wykonywane na końcu, gdy górna ściana i krawędzie kieszeni, które ono załamuje, są już wykończone, więc żadne późniejsze przejście nie zostawi zadzioru na fazie.
- Duże narzędzia pracują najpierw, a delikatna obróbka wykańczająca jest wykonywana na końcu.

Aby przejść od pierwszej listy do drugiej, przenieś "Face top" (frezowanie planowe góry) i zgrubną obróbkę kieszeni na początek, następnie wykańczanie kieszeni i wiercenie, a "Chamfer outer edge" (fazowanie krawędzi zewnętrznej) na koniec. Potem przeprowadź symulację i sprawdź wynik przed postprocesowaniem.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

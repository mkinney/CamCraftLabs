+++
title = "Typowe przebiegi pracy"
description = "Przepisy na zadania: od frezowania planowego bloku po ponowne generowanie programu dla innej maszyny."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Krótkie przepisy, jak coś zrobić, po jednym na zadanie. To nie jest dokumentacja referencyjna: każdy przepis zawiera odnośnik do strony, która szczegółowo objaśnia dany ekran. Każdy przepis kończy się tak samo: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, a następnie {{ <icon name="act-post" /> }} **Post**, które odmawia działania, jeśli coś jest niebezpieczne, i podaje w komunikacie nazwę tego elementu (zobacz [Jak czytać odmowę](@/guide/reference/refusals.md)). Udane wygenerowanie programu przez postprocesor nie jest gwarancją; przeczytaj program i wykonaj przebieg próbny na sucho ([Generowanie przez postprocesor](@/guide/check-and-post/posting.md)).

Przepisy korzystają z jednej przykładowej części: `testdata/models/Milling-test.step` w repozytorium, to mały model STEP. Każda Twoja własna część w formacie STEP działa tak samo.

Wszystkie przepisy zaczynają się tak samo: {{ <icon name="folder-open" /> }} **Model**, aby zaimportować część, {{ <icon name="tree-stock" /> }} **Stock**, aby opisać blok, {{ <icon name="tree-wcs" /> }} **Origin**, aby umieścić przesunięcie punktu zerowego, {{ <icon name="tools" /> }} **Tools** > **New tool…**, aby utworzyć frezy ([Pierwsze uruchomienie](@/guide/getting-started/first-run.md)).

## Frezowanie planowe wierzchu półfabrykatu

1. Na stronie **Stock** wybierz Box i użyj **Fit to Models**, aby blok obejmował część. Fit to Models najpierw stosuje oś, kształt, położenie i obrót półfabrykatu wpisane roboczo na stronie, więc nie musisz wcześniej klikać Apply. Każda ściana prostopadłościanu ma własny naddatek: na wierzchu daj dodatkowy materiał, który chcesz usunąć przez frezowanie planowe.
2. W **Tools** > **New tool…** utwórz frez płaski lub frez do frezowania planowego, większy niż żądana szerokość przejścia.
3. Dodaj **Face** na karcie **2D**. Operacja skrawa od wierzchu półfabrykatu w dół do wierzchu części, krokami co 0.5 mm. Aby to zmienić, użyj **Cut Z** oraz, w sekcji **Levels**, pola **Stepdown** na stronie **Heights**. Na stronie **Passes** ustaw **Stepover (Y spacing)**.
4. Kliknij **Generate**, a następnie **Simulate**: narzędzie musi obrobić cały wierzch półfabrykatu. **Deviate** pokazuje pozostały materiał.

Więcej: [Operacje](@/guide/operations/_index.md).

## Obróbka bloku pod kąt prosty w dwóch zamocowaniach

1. Przygotuj pierwszą stronę jak wyżej: **Face**, a potem **Contour** po zewnętrznej stronie, pozostawiając na ostatnie przejście tyle materiału, ile chcesz zachować.
2. Setup > **Setups** > **New setup**, z zaznaczoną opcją **Carry stock and WCS over**. Nowe zamocowanie zaczyna od kopii półfabrykatu i przesunięcia punktu zerowego z pierwszego zamocowania.
3. Ustaw ponownie półfabrykat i przesunięcie punktu zerowego tak, aby opisywały obrócony blok (strona Settings zamocowania zawiera wyrównanie, w tym odwrócenia, takie jak **Flip over X**).
4. Na stronie Settings nowego zamocowania ustaw jako źródło półfabrykatu to, co pozostawia pierwsze zamocowanie, aby weryfikacja widziała blok po frezowaniu planowym i obróbce profilu.
5. Dodaj **Face** do uzyskania grubości końcowej. **Generate**, **Simulate**.
6. **Post** zapisuje program dla każdego zamocowania. CamCraft odrzuca przeniesiony półfabrykat, którego nie może zweryfikować, na przykład między zamocowaniami na różnych maszynach.

Więcej: [Zamocowania](@/guide/set-up/setups.md).

## Kieszeń i zarys części 2D

1. Zaimportuj model STEP i ustaw półfabrykat jak wyżej.
2. Dodaj **Pocket** na karcie **2D**. Na stronie **Geometry** wskaż w widoku ścianę dna kieszeni lub jej pętlę (kliknięcie wskazuje całą ścianę).
3. Na stronie **Heights** ustaw **Bottom Z** na dnie kieszeni oraz ustaw **Stepdown** w sekcji **Levels**. Na stronie **Passes** ustaw **Stepover** i **Stock to leave** tak, aby obróbka zgrubna pozostawiła materiał na przejście wykańczające.
4. Kliknij **Generate**. Na przejście wykańczające dodaj na tej samej geometrii drugą operację **Pocket** lub **Contour** z **Stock to leave** równym zero, a po zewnętrznym zarysie w ten sam sposób **Contour**. Aby wykończyć ściankę jednym narzędziem, możesz też włączyć **Finish in this operation** w **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** i **Spring passes**) zamiast dodawać drugą operację; zachowaj osobne operacje zgrubną i wykańczającą zawsze, gdy potrzebujesz innego narzędzia, innej strategii wejścia lub osobnego przejścia wykańczającego **Pocket**.
5. **Simulate** i **Deviate**; przyciski **Frame gouge** i **Frame rest** przenoszą widok na najgorsze miejsca.

## Wiercenie i gwintowanie wzoru otworów

1. Dodaj **Drill** na karcie **Drill**. Kliknij **Detect holes**, aby znaleźć otwory w modelu, albo wskaż otwory samodzielnie: kliknij **Pick holes** na karcie Geometry, następnie kliknij w widoku ściankę lub okrągłą krawędź otworu, aby go dodać, a kliknij otwór, który jest już na liście, aby go z niej usunąć. Każde wskazanie to jeden krok cofania. Kliknięcia działają w domyślnym trybie wyboru Models, a drugie kliknięcie dwukrotnego kliknięcia nie usuwa otworu z powrotem. Gdy skończysz, kliknij **Stop picking holes**. Bore i Thread mają ten sam przycisk; przez MCP to samo robią `add_picked_hole` i `remove_picked_hole`.
2. Wybierz cykl (**Cycle**): nawiercanie, wiercenie, wiercenie z dziobaniem, wiercenie głębokie lub gwintowanie. Dla wiercenia z dziobaniem ustaw **Peck depth**.
3. Dodaj po jednej operacji na każde narzędzie: najpierw wiertło punktowe, potem wiertło, a następnie gwintownik (lub operację **Thread** na karcie **2D** do frezowania gwintu).
4. **Generate** dla każdej z nich, **Simulate** i **Post**. Gwintowanie sztywne wymaga maszyny, która deklaruje jego obsługę; maszyna bez tej obsługi jest odrzucana z podaniem jej nazwy.

## Fazowanie i usuwanie zadziorów na krawędziach

1. Dodaj **Chamfer** na karcie **2D** dla wybranych przez siebie krawędzi lub **Deburr** na karcie **3D**, aby załamać wszystkie krawędzie.
2. Użyj narzędzia do fazowania lub małego frezu kulistego; jego rozmiar ustaw w **Tools**.
3. **Generate**, a potem **Deviate**, aby sprawdzić załamanie krawędzi względem modelu.

## Obróbka zgrubna i wykańczająca powierzchni w 3D

1. Dodaj **Adaptive** na karcie **2D** lub strategię obróbki zgrubnej 3D w **3D Pocket**, z **Stock to leave** na **Passes** pod obróbkę wykańczającą.
2. Dodaj **3D Finish** i wybierz strategię (parallel, scallop, waterline, pencil i inne). Użyj frezu kulistego.
3. Przy obróbce resztek użyj ustawienia **Rest roughing** w operacji zgrubnej, aby obrabiała to, co pozostawiła wcześniejsza operacja.
4. **Generate** dla każdej z nich, **Simulate**, **Deviate**: szukaj najpierw wcięć w część, a w drugiej kolejności pozostawionego materiału.

## Toczenie prostej części na tokarce

1. Kliknij przycisk trybu maszyny obok kart wstążki i wybierz **Turning**. Wstążka zawiera teraz kartę **Turn**.
2. Ustaw półfabrykat jako walec, a przesunięcie punktu zerowego na uchwycie lub na czole.
3. Dodaj **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** i **Part**, w tej kolejności, każdą z własnym narzędziem.
4. **Generate** dla każdej po kolei, **Simulate**, a potem **Post** z postprocesorem Fanuc Lathe.

## Wycinanie części z arkusza

Na ploterze frezującym (router): wykonaj pełną instrukcję krok po kroku z [Twoja pierwsza część na routerze](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, narożnik `G54`, `Drill`, `2D Pocket` i `2D Contour` z mostkami — **Tab count**, **Tab width** i **Tab height** w **Passes** — oraz uwagi dotyczące routera warsztatowego z RichAuto DSP A11).

Na stole plazmowym: kliknij przycisk trybu maszyny i wybierz **Plasma cutting**, dodaj **Plasma Profile** i ustaw **Compensation** oraz **Direction** na stronie tej operacji. Utwórz narzędzie palnika, podając **Kerf width**; **Pierce height** znajduje się na stronie operacji.

**Simulate** i **Post** jak zwykle.

## Ponowne przetworzenie zlecenia postprocesorem dla innej maszyny

1. Otwórz stronę **Machine** zamocowania i **Load machine (.mch)** lub wybierz inną maszynę, a potem wybierz jej postprocesor na stronie **Post**.
2. Wygeneruj ponownie nieaktualne operacje (**Regenerate all stale** lub **Generate** dla każdej z nich).
3. **Post**. Przeczytaj, co zostało odrzucone: odmowa z powodu limitu maszyny podaje nazwę osi lub ustawienia oraz limit. Popraw zamocowanie, nie limit.

## Korzystanie z biblioteki narzędzi

**Tools** może wyeksportować bibliotekę (**Export library…**), a **Import library…** wczytuje ją z powrotem, dzięki czemu narzędzia są używane ponownie w różnych zleceniach.

## Zapisywanie układu paneli

Po rozmieszczeniu paneli otwórz **View > Panels > Panel setups...**. Wpisz nazwę i wybierz **Save current setup**. Wybierz **Load** obok zapisanego układu, aby go przywrócić, lub **Delete**, aby go usunąć. **Reset layout** przywraca układ domyślny.

Zapisany układ zachowuje otwarte panele, rozmiary podziałów, kolejność kart, aktywne karty, zwinięte panele i położenia okien pływających.

Nie trzeba zapisywać ustawienia, aby panele zostały tam, gdzie je umieszczono. Przy zamykaniu CamCraft zachowuje układ z tej chwili i otwiera się z nim przy następnym uruchomieniu: panel Properties przeniesiony na lewo, pod Browser, nadal tam jest. **Open with the panels as they were at the last close** jest domyślnie włączone. Wyłącz tę opcję, aby uruchamiać program z układem domyślnym. Reset (**Reset layout** lub **Reset to default** w tym oknie) wykonany przed zamknięciem daje układ domyślny przy następnym uruchomieniu. Jeśli układu z ostatniego zamknięcia nie można odczytać, używane jest ostatnie zapisane lub wczytane ustawienie, a w przeciwnym razie układ domyślny, i pasek stanu podaje przyczynę.

Ustawienia paneli są ustawieniami aplikacji zapisanymi w `panel-setups.json`, oddzielnie od projektu. Wczytanie układu zmienia stan widoku i nie trafia do historii cofania.

## Jeszcze niedostępne

Import biblioteki narzędzi z innego systemu oraz tryb maszyny router (mostki działają dziś w operacji zarysu Contour na frezarce) nie są tu opisane, ponieważ nie ma ich jeszcze w `main`.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

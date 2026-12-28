+++
title = "Operacje"
description = "Rodzaje operacji, ich karty ustawień i generowanie torów narzędzia."
sort_by = "weight"
weight = 3
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Operacja to jeden etap obróbki: narzędzie, obszar do obrobienia i sposób jego obróbki. Wstążka pokazuje grupy operacji, które może wykonać zamontowana maszyna, więc dokument frezarki nie ma operacji toczenia, a dokument tokarki nie ma frezowania 3D. Centrum tokarsko-frezarskie (tokarka z narzędziami napędzanymi) pokazuje jedne i drugie.

## Rodzaje operacji

| Grupa | Operacje |
|---|---|
| Milling 2D (frezowanie) | Face (frezowanie planowe), Contour (zarys), Pocket (kieszeń), Slot (rowek), Trochoidal slot (rowek trochoidalny), Slot Undercut (podcięcie rowka), Trace (prowadzenie po linii), Adaptive (adaptacyjna), Offset (odsunięcie), Engrave (grawerowanie), V-Carve, Chamfer (fazowanie), Circular (kołowa), Thread (gwint) |
| Milling 3D (frezowanie) | 3D Pocket (kieszeń), 3D Finish (obróbka wykańczająca), Deburr (gratowanie) |
| Drilling (wiercenie) | Wiercenie, Wytaczanie, Sonda impulsowa |
| Multi-axis (obróbka wieloosiowa) | 5-Axis Contour, 5-Axis Parallel, Swarf, Adv. Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough, 5-Axis Flow, Multi-Axis Contour, Multi-Axis Deburr |
| Turning (toczenie) | Facing (toczenie czołowe), Profile Rough (profil zgrubnie), Profile Finish (profil wykańczająco), Groove Rough (rowek zgrubnie), Groove Finish (rowek wykańczająco), Part (odcinanie), Threading (gwintowanie), Chamfer (fazowanie), Taper (stożek), Multi-Pass (wiele przejść), Form (kształtowanie), Bore (wytaczanie) |
| Plazma | Plasma Profile (profil plazmowy), Center Punch (punktowanie) |
| Elektroerozja drutowa (Wire EDM) | Zarys drutowy |
| Elektroerozja wgłębna (Sinker EDM) | Drążenie wgłębne, Drążenie boczne |
| Waterjet (wycinarka wodna) | Profil strumieniem wody |
| Laser | Profil laserowy |

Każdy rodzaj frezowania 3D ma własną sekcję z ustawieniami, wartościami domyślnymi i typowymi odmowami na stronie [Operacje frezowania 3D](@/guide/operations/operations-3d.md).

Niektóre rodzaje mają kilka strategii. Rodzaje 3D obejmują adaptacyjną obróbkę zgrubną poziom po poziomie, strategie waterline, równoległą, scallop, radialną, spiralną, morph, flow i pencil oraz obróbkę wykańczającą powierzchni stromych i płaskich. Wiercenie obejmuje cykle nawiercania, wiercenia, wiercenia z dziobaniem, głębokiego wiercenia, gwintowania gwintownikiem i wytaczania, a **Detect holes** sam znajduje otwory w modelu. Operacje frezowania można też indeksować (3+2) do pochylonej płaszczyzny na maszynie z możliwością wychylania.

Każdy rodzaj frezowania 2D i obróbki otworów ma własną sekcję z ustawieniami, wartościami domyślnymi i typowymi odmowami na stronie [Operacje frezowania 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Karty ustawień

Strona operacji grupuje jej ustawienia na kartach. Dany rodzaj pokazuje tylko te karty, dla których ma ustawienia. Wyjątkiem jest 2D Contour: jego strona to jedna kolumna zwijanych grup z paskiem stanu u góry (zobacz [2D Contour](@/guide/operations/operations-2d.md#2d-contour)).

Dostępne są karty:

- **Geometry:** narzędzie i to, co ma być obrabiane. Wskaż ściany, krawędzie lub pętle w oknie widoku, a następnie ustaw ograniczenie obszaru, odsunięcie, wydłużenie oraz dodatkowe lub otwarte granice, jeśli dany rodzaj ma obszar. Gdy **Source** jest ustawione na Selection, przycisk **Align WCS (3-2-1)** pojawia się tylko dla rodzajów, które przyjmują wskazania bazy (płaska ściana, prostoliniowy łańcuch krawędzi oraz wierzchołek lub otwór). Rotary Flow, Rotary Guided, Multi-Axis Contour, Wire Contour, Sinker Burn i Sinker Side Burn nie przyjmują takich wskazań, więc nie pokazują przycisku.
- **Heights:** wysokości: odstępu bezpieczeństwa, powrotu, górna i dolna, oraz to, od czego każda z nich jest mierzona.
- **Passes:** szerokość frezowania, głębokość skrawania, naddatek na wykończenie i ustawienia strategii właściwe dla danego rodzaju.
- **Lead in / Lead out:** sposób, w jaki narzędzie wchodzi w przejście, przemieszcza się między poziomami i z niego wychodzi, oraz połączenia między przejściami.
- **Feeds:** prędkość obrotowa wrzeciona i prędkości posuwu.
- **Machine:** tylko w nielicznych rodzajach, które sterują własną funkcją maszyny.

Zmiany na stronie pozostają niezatwierdzone, dopóki nie klikniesz **Apply** lub {{ <icon name="act-generate" /> }} **Generate**. **Close** oraz przejście na inną stronę również je stosują; **Discard edits** w menu dodatkowym strony je odrzuca. Zastosowane zmiany można cofnąć skrótem Ctrl+Z (Cmd+Z w systemie macOS).

Każdy rodzaj toczenia ma własną sekcję z ustawieniami, wartościami domyślnymi i typowymi odmowami na stronie [Operacje toczenia](@/guide/operations/operations-turning.md).

## Co wskazuje kliknięcie

Przyciski **Pick** w stanie bezczynności mają delikatny odcień koloru zaznaczenia. Uzbrojony przycisk ma pełny kolor zaznaczenia i obrys. Oznacza to aktywny cel wskazywania. Najedź kursorem na zaznaczoną ścianę, krawędź lub naroże w oknie widoku, aby podświetlić odpowiedni wiersz na karcie Geometry.

Każda strona, która przyjmuje wskazanie w oknie widoku (geometria operacji, granice, wyrównanie zamocowania, przyleganie uchwytów obróbkowych, początek układu przedmiotu), stosuje tę samą zasadę:

- **Ściana to cała ściana.** Kliknięcie w dowolnym miejscu płaskiej ściany lub gładkiej zakrzywionej ścianki wskazuje ją w całości, nigdy jeden z trójkątów, z których narysowany jest model.
- **Kliknięcie wybiera jedną ścianę, a dwukrotne kliknięcie wybiera ściany styczne.** Zwykłe kliknięcie wybiera jedną ścianę pod kursorem. Dwukrotne kliknięcie dodaje ściany, które przechodzą z niej dalej bez załamania (zaokrąglenie i ścianki, które ono łączy), w tym samym kroku cofania co pierwsze kliknięcie. Informuje o tym podpowiedź trybu Face: "Click: one face · Double-click: tangent faces" (Kliknięcie: jedna ściana · Dwukrotne kliknięcie: ściany styczne). Zaznaczanie ramką wybiera po jednym elemencie dla każdej płaskiej lub zakrzywionej ściany. **Do not touch** działa według tej samej zasady: kliknięcie chroni jedną ścianę, a dwukrotne kliknięcie chroni pas ścian stycznych.
- **Krawędź to rzeczywista krawędź modelu:** miejsce, w którym dwie ściany spotykają się na załamaniu, albo otwarty brzeg arkusza. Linii między trójkątami wewnątrz ściany ani wokół gładkiej ścianki nigdy nie można wybrać.
- **Punkt to naroże**, w którym spotykają się krawędzie modelu, albo koniec otwartej krawędzi. Wierzchołek wewnątrz ściany lub na okrągłej krawędzi nie jest punktem.
- **Tylko to, co widać.** Kliknięcie wybiera powierzchnię znajdującą się z przodu, a krawędź lub naroże tylko wtedy, gdy są tam widoczne. Nic, co leży za częścią, nie zostanie wybrane przez nią; aby tam sięgnąć, obróć widok.
- **Tylko to, czego wymaga strona.** W pobliżu elementu naroże ma pierwszeństwo przed krawędzią, a krawędź przed ścianą, ale tylko spośród rodzajów, które przyjmuje strona: płaszczyznę wybiera się przez ścianę, więc wybór nigdy nie przyciąga się do krawędzi.

Tryb Edge wybiera ścianę między krawędziami, gdy pod kursorem nie ma krawędzi; Alt+click (Option+click w macOS) wybiera pojedynczy segment krawędzi zamiast całego łańcucha. Ta sama zasada dotyczy wyborów, których agent AI dokonuje przez MCP za pomocą identyfikatora elementu: identyfikator, którego nie dałoby się wybrać kliknięciem, zostaje odrzucony, a komunikat podaje jego nazwę.

## Kolejność

Operacje są przetwarzane przez postprocesor w kolejności, w jakiej wymienia je przeglądarka. To, jaką kolejność wybrać i dlaczego, opisano w sekcji [Kolejność operacji](@/guide/check-and-post/order-of-operations.md).

## Receptury skrawania

Receptura skrawania przechowuje ustawienia operacji, która dobrze skrawała, aby można było użyć ich ponownie na innej geometrii. Zawiera rodzaj operacji, jej narzędzie, wszystkie parametry (głębokości, głębokość skrawania na warstwę, posuwy, mostki, wejścia i wyjścia, rampy) oraz obowiązujący materiał przedmiotu obrabianego. Receptury są przechowywane w Twojej własnej bibliotece receptur, a nie w dokumencie.

- **Save:** kliknij prawym przyciskiem myszy operację w przeglądarce i wybierz **Save as Cut Recipe**. Wpisz **Recipe name** i kliknij **Save**. Jeśli nazwa już istnieje w bibliotece, program pyta przed zastąpieniem tej receptury.
- **Apply:** kliknij prawym przyciskiem myszy wiersz **Operations** i wybierz **Apply Cut Recipe…**. Wybierz recepturę, a następnie kliknij **Apply to Current Pick**, aby dodać operację na modelu lub geometrii wybranej przed otwarciem listy, albo **Apply to Stock**. Nowa operacja stanowi jeden krok cofania i nie zostaje wygenerowana, dopóki jej nie wygenerujesz.

Receptura zostaje odrzucona, a komunikat podaje jej nazwę, gdy jej narzędzia nie ma już w dokumencie albo gdy jej materiał nie jest obowiązującym materiałem; obowiązują również wszystkie kontrole nowej operacji. Przez MCP to samo robią `save_cut_recipe`, `list_cut_recipes` i `apply_cut_recipe`. W otwartym oknie wywołane przez agenta `save_cut_recipe`, `rename_cut_recipe` lub `delete_cut_recipe` czeka, aż zezwolisz na zapis pliku.

Ta receptura to nie to samo co dane skrawania narzędzia do cięcia strumieniem wody lub laserem (dla poszczególnych materiałów i grubości) na stronie [Maszyny](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generowanie

{{ <icon name="act-generate" /> }} **Generate** oblicza tor narzędzia i sprawdza go. Operacja może być w jednym z trzech stanów (pokazywanych przez jej ikonę w przeglądarce):

- {{ <icon name="badge-never" /> }} **Never generated:** operacja nigdy nie została wygenerowana.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** coś, od czego operacja zależy (model, półfabrykat, narzędzie, przesunięcie punktu zerowego lub jej własne ustawienia), zmieniło się od czasu jej wygenerowania. Wygeneruj ją ponownie.
- {{ <icon name="badge-ok" /> }} **Up to date:** tor narzędzia w pamięci podręcznej odpowiada danym wejściowym.

W aplikacji desktopowej tor narzędzia generuje się w tle. Podczas generowania karta u góry pośrodku widoku pokazuje **Generowanie** z nazwą operacji, "(2 of 5)", gdy na swoją kolej czeka więcej operacji, liczbę sekund, które upłynęły, pasek postępu i przycisk **Cancel generation**. Karta znika, gdy tor narzędzia jest gotowy, gdy generowanie zostaje odrzucone (przyczyna pozostaje na karcie **Issues**) albo gdy je anulujesz. Cancel zachowuje stary tor narzędzia i usuwa oczekujące operacje z kolejki generowania.

W tym czasie z okna nadal można korzystać: można obracać widok, zaznaczać i edytować. Jeśli podczas generowania operacji edytujesz ją, cofniesz zmianę lub usuniesz operację, jej wynik zostaje odrzucony, a komunikat prosi o ponowne wygenerowanie, dzięki czemu stary wynik nigdy nie nadpisuje nowszych ustawień. **Regenerate all stale** korzysta z tego samego procesu w tle i tej samej karty postępu. Cała partia zostaje zapisana jako jeden krok, który można cofnąć. **Cancel generation** zatrzymuje partię bez zastępowania starych torów narzędzia. Pojedyncze Generate uruchomione w tym czasie czeka na zakończenie partii.

Gdy CamCraft nie może obliczyć bezpiecznego toru dla jakiegoś fragmentu operacji {{ <icon name="badge-warning" /> }}, nie podaje toru częściowego ani zgadywanego: generowanie zatrzymuje się z komunikatem, który wskazuje nazwę błędnego ustawienia lub geometrii. Ruchy, które kontrole oznaczają jako niebezpieczne, są zaznaczone w widoku, a komunikat wskazujący miejsce można kliknąć, aby je wykadrować.

### Stan niepowodzenia, postęp i Cancel

Odrzucone generowanie daje czwarty stan, **Failed**: operacja zapisuje przyczynę i miejsce, pokazuje przyczynę tam, gdzie pokazuje stan operacji, i nigdy nie trafia do postprocesora. Co usuwa ten stan, opisano w sekcji [Jak czytać komunikat o odrzuceniu](@/guide/reference/refusals.md).

Podczas wykonywania zadania strona operacji i karta postępu pokazują, jak daleko ono zaszło. Operacja 3D pokazuje wartość procentową albo "step 7" (krok), gdy liczone są tylko kroki. Operacja 2D nie pokazuje procentów: karta u góry widoku pokazuje operację, liczbę sekund, które upłynęły, i pusty pasek, a wiersz stanu strony operacji informuje tylko "Generating" (Generowanie). Tylko wtedy, gdy generator zna łączną liczbę, pasek się wypełnia i pojawia się wartość procentowa. Wartość procentowa nigdy się nie cofa, a 100 % pokazuje dopiero wtedy, gdy tor narzędzia jest gotowy.

**Cancel generation** na nakładce zatrzymuje proces roboczy przy jego najbliższym punkcie kontrolnym. Anulowane zadanie nie zapisuje toru narzędzia ani wpisu w historii, więc operacja, która nigdy nie została wygenerowana, pozostaje niewygenerowana, a stary tor narzędzia zachowuje własne oznaczenie: aktualny lub nieaktualny. Cancel usuwa też zadania czekające w kolejce oraz rundę Regenerate All. Generator 2D jest zatrzymywany tylko w swoich dwóch punktach kontrolnych: anulowanie po drugim z nich odrzuca wynik, ale obliczenia mogą zakończyć się w tle. Otwarte problemy operacji, także tej ze stanem niepowodzenia, pokazuje również [karta Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Sprawdzanie

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }}, gdy ukryte) pokazuje jednocześnie wszystkie tory narzędzia z pamięci podręcznej.
- {{ <icon name="act-simulate" /> }} **Simulate** odtwarza program na półfabrykacie. Karta odtwarzania u dołu widoku ma przyciski wstecz, odtwarzania lub pauzy i naprzód, oś czasu z jednym nazwanym segmentem dla każdej operacji, czas, prędkość oraz **Stop**, który kończy symulację. Kliknij oś czasu lub przeciągnij po niej, aby przesunąć wskaźnik odtwarzania; kliknij nazwę operacji, aby przejść do jej początku. Przytrzymaj kursor myszy nad fragmentem osi czasu należącym do operacji, aby odczytać jej nazwę, czas oraz początek i koniec. Czasy wszystkich operacji sumują się do czasu całkowitego. Oś czasu nie uwzględnia wymian narzędzia, pauz ani zmian zamocowania. Są to czasy symulacji: wykorzystują prędkości maszyny, a szybki ruch do operacji wlicza się do tej operacji. Różnią się od szacunków na liście narzędzi, na stronie operacji, w karcie ustawczej i w MCP, które liczą własny tor każdej operacji przy szybkim ruchu 100 mm/s i dodają 20 s na każdą wymianę narzędzia. W oknie zbyt niskim, aby zmieścić kartę, Pause i Stop pozostają na małym pasku w prawym dolnym rogu widoku. **Next op** (Page Down) i **Previous op** (Page Up) wstrzymują odtwarzanie na początku operacji, z półfabrykatem w stanie, jaki pozostawiły wcześniejsze operacje. Odczyt podaje nazwę operacji i narzędzie, które skrawa, wraz z jego numerem T. Cienki znacznik na osi czasu pokazuje każdą wymianę narzędzia, a dymek każdego segmentu podaje numer T jego operacji. Gdy okno jest zbyt niskie, aby zmieścić elementy sterujące odtwarzaniem, mały pasek w prawym dolnym rogu widoku zachowuje **Pause** (lub **Play**) i **Stop**, więc odtwarzanie zawsze można zatrzymać.
- {{ <icon name="tree-stock" /> }} **Deviate** porównuje obrobiony półfabrykat z modelem i koloruje miejsca, w których pozostał materiał lub w których program wciął się w część. **Frame rest** i **Frame gouge** przenoszą widok do najgorszego miejsca każdego z tych dwóch rodzajów.

Rodzaje obróbki wieloosiowej, Probe, Plasma Profile, Waterjet Profile, Laser Profile oraz rodzaje EDM (Wire Contour, Sinker Burn, Sinker Side Burn) mają osobne opisy z ustawieniami, wartościami domyślnymi i typowymi odmowami: [Operacje obróbki wieloosiowej](@/guide/multi-axis/operations-multiaxis.md), [Sondowanie](@/guide/operations/operations-probing.md), [Cięcie plazmowe](@/guide/operations/operations-plasma.md), [Cięcie strumieniem wody](@/guide/operations/operations-waterjet.md), [Cięcie laserowe](@/guide/operations/operations-laser.md) oraz [Elektrodrążenie drutowe i wgłębne](@/guide/operations/operations-edm.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

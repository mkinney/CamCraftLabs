+++
title = "Klawiatura i mysz"
description = "Wszystkie skróty klawiszowe i gesty wskaźnika dla systemów Windows, Linux i macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona zawiera listę klawiszy i gestów wskaźnika, które CamCraft obecnie obsługuje. Każdy wiersz sprawdzono z kodem. Skróty używają klawisza poleceń danej platformy: Ctrl w systemach Windows i Linux, Cmd w macOS. Gdy w wierszu jest **Control**, chodzi o fizyczny klawisz Control na każdej platformie, a nie o Cmd. To, czego nie ma w żadnej tabeli, opisuje punkt [Jeszcze nieprzypisane](#not-bound-yet).

## Plik i edycja

| Czynność | Windows/Linux | macOS |
|---|---|---|
| Nowy dokument | Ctrl+N | Cmd+N |
| Otwórz model | Ctrl+I | Cmd+I |
| Otwórz projekt | Ctrl+O | Cmd+O |
| Zapisz | Ctrl+S | Cmd+S |
| Zapisz jako | Ctrl+Shift+S | Cmd+Shift+S |
| Postprocesowanie programu | Ctrl+P | Cmd+P |
| Zakończ | Ctrl+Q | Cmd+Q (tak samo działa Quit w menu aplikacji) |
| Cofanie | Ctrl+Z | Cmd+Z |
| Ponów | Ctrl+Y lub Ctrl+Shift+Y | Cmd+Y lub Cmd+Shift+Y |
| Kopiuj wybraną operację | Ctrl+C | Cmd+C |
| Wklej skopiowaną operację | Ctrl+V | Cmd+V |
| Usuń wybrany element | Delete | Fn+Delete (klawisz usuwania w przód; nie sprawdzono na sprzęcie) |
| Zatwierdź wpisaną wartość (pola parametrów i limitu ścianek siatki STEP) | Enter | Enter (Return) |

Nowy dokument, otwieranie, zapisywanie, przetwarzanie postprocesorem, zamykanie aplikacji, kopiowanie, wklejanie i usuwanie nie działają, gdy pole tekstowe przyjmuje znaki z klawiatury, więc wpisana litera nigdy nie otworzy okna dialogowego. Cofanie i ponawianie działają wszędzie.

Klawisze, które zmieniają dokument znajdujący się za oknem (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P i I), również nic nie robią, gdy otwarte jest okno biblioteki, edytora, ustawień lub monitu, takie jak Tool library, a wiersz stanu informuje, które okno przejmuje klawisz; klawisze File (New, Open, Save, Post, Quit) nadal działają.

## Okna i pytania

Escape zamyka okno leżące na wierzchu stosu: **Tips**, **Keyboard shortcuts**, **Panel setups**, okno wpisywania **Set API key** i podobne okna. Jedno naciśnięcie zamyka jedno okno, nigdy to pod nim, a gdy otwarte jest pytanie, Escape czeka. Zamknięcie okna **Set API key** niczego nie zapisuje.

Enter nigdy nie odpowiada na pytanie, które wymaga decyzji. W oknie **Unsaved changes** kliknij **Save**, **Don't Save** lub **Cancel**; w pytaniu o nadpisanie kliknij **Save As**, **Overwrite** lub **Cancel**. Escape i przycisk zamykania oznaczają **Cancel**.

## Operacje

| Czynność | Windows/Linux | macOS |
|---|---|---|
| Wygeneruj wybraną operację | Ctrl+G | Cmd+G |
| Symuluj | Ctrl+M | Cmd+M |
| Wyszukaj polecenia (poza polem tekstowym) | S | S |

## Widok

| Czynność | Windows/Linux | macOS |
|---|---|---|
| Dopasuj widok do całej sceny | F | F |
| Przełącz widok perspektywiczny i ortograficzny | P | P |
| Obróć widok o 15 stopni | Klawisze strzałek: w lewo, w prawo, w górę lub w dół | Tak samo |
| Obróć widok o 90 stopni | Shift z klawiszem strzałki | Tak samo |
| Powiększ lub pomniejsz o współczynnik 1.25 względem środka widoku | PageUp lub PageDown | Tak samo |
| Pomiar elementów: włącz lub zamknij (poza polem tekstowym) | I | I |
| Zwiększ skalę interfejsu | Ctrl+Plus lub Ctrl+Equals | Cmd+Plus lub Cmd+Equals |
| Zmniejsz skalę interfejsu | Ctrl+Minus | Cmd+Minus |
| Przywróć domyślną skalę interfejsu | Ctrl+0 | Cmd+0 |

## Mysz w oknie widoku

| Czynność | Windows/Linux | macOS |
|---|---|---|
| Orbit (ruch orbitalny) | Przeciągnij lewym przyciskiem (po przesunięciu o więcej niż 4 px) albo przeciągnij środkowym przyciskiem | Tak samo. Przeciąganie środkowym przyciskiem wymaga myszy ze środkowym przyciskiem |
| Przesuwanie widoku | Przeciągnij prawym przyciskiem | Tak samo |
| Powiększanie | Kółko myszy przewijające wierszami lub stronami, w kierunku kursora (zobacz ustawienia kółka poniżej) | Tak samo |
| Wybieranie (zaznacz model albo, w odpowiednich trybach, ścianę, krawędź lub wierzchołek) | Kliknij lewym przyciskiem bez przeciągania | Kliknij lewym przyciskiem bez przeciągania |
| Przejście do widoku standardowego z kompasu widoku | Kliknij lewym przyciskiem końcówkę osi (kliknij ją ponownie, aby przejść na przeciwną stronę) | Tak samo |
| Dopasowanie widoku do wszystkiego z kompasu widoku | Kliknij lewym przyciskiem **Home** | Tak samo |
| Obracanie widoku za pomocą kompasu widoku | Przeciągnij na kompasie | Tak samo |

Ustawienia kółka znajdują się w **Settings > Navigation**, pod mapowaniem myszy:

- **Reverse zoom direction**: domyślnie wyłączone. Odwraca kierunek powiększania kółkiem, gestem zsuwania i rozsuwania palców oraz przeciąganiem. **SolidWorks** włącza tę opcję po wybraniu tego mapowania.
- **Zoom to the cursor**: domyślnie włączone. Po wyłączeniu powiększanie odbywa się względem środka widoku.
- **Mouse wheel zoom speed**: domyślnie 1.00x, w zakresie od 0.25x do 4.00x. Skaluje każdy skok kółka.
- **Smooth wheel zoom**: domyślnie włączone. Po wyłączeniu każdy skok kółka jest stosowany w jednej klatce.

Klawisze strzałek oraz klawisze PageUp i PageDown działają tylko wtedy, gdy wskaźnik znajduje się nad widokiem, żadne pole ani żadna kontrolka nie ma fokusu klawiatury i nie jest otwarte żadne menu ani okienko wyskakujące. Odtwarzana symulacja zachowuje klawisze strzałek dla siebie. Otwarta symulacja zachowuje dla siebie klawisze PageUp i PageDown.

Wiersze „Obracanie widoku” i „Przesuwanie widoku” opisują własne mapowanie myszy CamCraft, które jest domyślne. Aby zmienić działanie środkowego i prawego przycisku, otwórz **Settings > Navigation** i wybierz **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD lub HFSS. Lista jest taka sama jak w SolidCraft, więc oba programy mogą korzystać z jednego mapowania. Wiersz pod listą opisuje, co robi mysz, a wiersz podpowiedzi w widoku odpowiada wybranemu mapowaniu. Przeciąganie lewym przyciskiem obraca widok w każdym mapowaniu, chyba że mapowanie przypisuje temu przeciąganiu inne działanie przy wciśniętym klawiszu Shift lub Alt. Wybór jest zapamiętywany dla użytkownika, a nie w projekcie.

Przyciski Orbit, Pan i Zoom włączają na stałe narzędzie dla **fizycznej myszy**. Narzędzie przejmuje przeciąganie dowolnym przyciskiem myszy. Gesty bezpośredniego dotyku i precyzyjnego gładzika nie korzystają z tak włączonego narzędzia myszy.

Zwykłe kliknięcie pustego miejsca w trybie modelu usuwa zaznaczenie. Kliknięcie prawym przyciskiem w oknie widoku nie otwiera menu; rozpoczyna przeciąganie prawym przyciskiem zgodne z mapowaniem myszy (domyślnie przesuwanie widoku), więc kliknięcie prawym przyciskiem bez ruchu nic nie robi.

## Ekran dotykowy i gładzik

Na ekranie dotykowym stuknięcie wybiera, a przeciągnięcie jednym palcem obraca widok, tak jak lewy przycisk. Dwa palce przesuwają widok, a zsuwanie lub rozsuwanie palców powiększa względem środka gestu. Gest dotykowy zachowuje sterowanie widokiem do chwili uniesienia ostatniego palca, więc uniesienie jednego palca nigdy nie rozpocznie przez pomyłkę obracania ani wybierania.

Na precyzyjnym gładziku w systemie Windows ruch dwoma palcami przesuwa widok, a zsuwanie lub rozsuwanie palców powiększa w kierunku wskaźnika. Kółko myszy nadal powiększa, tak jak wcześniej.

Podczas wykonywania gestu wiersz podpowiedzi w widoku pokazuje sterowanie dotykiem lub gładzikiem zamiast sterowania myszą ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom" (dotyk: stuknięcie wybiera, jeden palec obraca, dwa palce przesuwają, zsunięcie lub rozsunięcie palców powiększa)). Te ruchy zmieniają tylko widok: nie są krokami cofania.

Włączone na stałe narzędzie myszy nie zmienia tych działań dotykowych i działań touchpada. Kółko myszy, którego ruch dociera jako przewijanie o wiersze lub strony, zachowuje działanie Zoom myszy. Gdy palce są na ekranie, wejście należy do dotyku bezpośredniego, więc syntetyzowane przewijanie nie może dodać drugiego przesunięcia ani powiększenia.

## Przesuwanie i obracanie na pasku widoku

Gdy aktywne są uchwyty Move lub Rotate, przytrzymaj **Shift** podczas przeciągania uchwytu, aby przyciągać do kroku **Snap** z paska. Początkowy krok przesunięcia to 1 mm; początkowy krok obrotu to 90 stopni. Zmień Snap odpowiednio do zadania. Odległości przesunięcia są w jednostkach wyświetlanych w dokumencie; kąty w stopniach.

Aby wpisać wartość, wybierz X, Y lub Z na pasku widoku, wprowadź odległość lub kąt ze znakiem, a następnie naciśnij **Enter** lub wybierz **Set**. Gdy widoczne są oba zestawy uchwytów, najpierw wybierz **Move value** lub **Rotate value**. Wartość to względne przesunięcie lub obrót, a nie współrzędna absolutna. Prawidłowo wpisana wartość używa tego samego polecenia z możliwością cofnięcia co przeciągnięcie uchwytu. Nieprawidłowe lub nieskończone dane wejściowe są odrzucane bez przesuwania części.

## Klawisze modyfikujące przy wskazywaniu

W trybach Face, Edge i Vertex wskazania w widoku są dodawane do geometrii otwartej operacji. Zwykłe kliknięcie zastępuje wskazania.

| Czynność | Windows/Linux | macOS |
|---|---|---|
| Zastąpienie wskazań tym jednym | Kliknięcie | Kliknięcie |
| Dodanie ściany, wierzchołka lub krawędzi do wskazań | Ctrl+kliknięcie lub Shift+kliknięcie | Cmd+kliknięcie lub Shift+kliknięcie |
| Dodanie jednej krawędzi albo usunięcie jej, jeśli jest już wskazana (tryb Edge) | Ctrl+kliknięcie lub Shift+kliknięcie | Cmd+kliknięcie lub Shift+kliknięcie |
| Wskazanie całej pętli ściany, na której leży krawędź (tryb Edge) | Dwukrotne kliknięcie krawędzi | Dwukrotne kliknięcie krawędzi |
| Wskazanie jednego segmentu siatki zamiast całego łańcucha (tryb Edge, granice) | Alt+kliknięcie | Option+kliknięcie |
| Usunięcie krawędzi ze wskazań | Ctrl+kliknięcie lub Shift+kliknięcie wskazanej krawędzi | Cmd+kliknięcie lub Shift+kliknięcie wskazanej krawędzi |

Są to gesty wyboru z programu SolidCraft.

W granicy Ctrl lub Shift (Cmd lub Shift w macOS) przełącza wskazanie, dwukrotne kliknięcie krawędzi zamyka wskazania wokół ich pętli ściany, a Alt bierze jeden segment – to te same klawisze co powyżej. Dwukrotne kliknięcie ściany bierze ściany styczne. Kliknięcie z Ctrl, Cmd lub Shift już wskazanej ściany lub wierzchołka usuwa je ze wskazań, tak jak w przypadku krawędzi.

W macOS modyfikatorem wskazywania jest Cmd (klawisz poleceń platformy), dzięki czemu Control zachowuje swoje znaczenie kliknięcia dodatkowego.

## Wybieranie ścian lub krawędzi ramką

Otwórz operację i wybierz tryb wyboru Face lub Edge. Przytrzymaj Ctrl lub Shift (Cmd lub Shift w macOS) i przeciągnij lewym przyciskiem, aby dodać elementy do jej geometrii. W mapowaniu myszy wspólnym z SolidCraft (każde poza własnym mapowaniem CamCraft i OpenSCAD) także zwykłe przeciągnięcie lewym przyciskiem po pustym miejscu rysuje ramkę, a lewy przycisk nie porusza kamerą, tak jak w SolidCraft. We własnym mapowaniu CamCraft zwykłe przeciągnięcie lewym przyciskiem obraca widok. Ten gest jest niedostępny, gdy aktywne jest inne narzędzie do wskazywania geometrii: gdy trwa wskazywanie punktu startu lub wyjścia (Start/Exit) albo działa inne narzędzie do wskazywania, przeciągnięcie nie rysuje ramki i nigdy nie zastępuje geometrii obróbki operacji.

Przeciągnij w prawo, aby wybrać elementy leżące całkowicie wewnątrz ramki. Przeciągnij w lewo, aby wybrać elementy leżące wewnątrz niej lub jej dotykające. Ukryte elementy są pomijane, chyba że włączona jest opcja **Pick through**. Wybór dodaje jeden krok cofania.

## Menu prawego przycisku myszy

| Czynność | Windows/Linux | macOS |
|---|---|---|
| Operacja w przeglądarce: jej menu (polecenia i lista zmiany typu) | Kliknięcie wiersza prawym przyciskiem | Kliknięcie z klawiszem Control lub kliknięcie dwoma palcami |
| Model w przeglądarce: użycie go jako uchwytu obróbkowego lub zaprzestanie takiego użycia | Kliknięcie wiersza prawym przyciskiem | Tak samo |
| Wiersz Operations zamocowania: Paste | Kliknięcie wiersza prawym przyciskiem | Tak samo |
| Przycisk operacji na wstążce: przypięcie lub odpięcie | Kliknięcie przycisku prawym przyciskiem | Tak samo |
| Wiersz komunikatu o błędzie na stronie lub w oknie dialogowym: Copy message | Kliknięcie wiersza prawym przyciskiem | Tak samo |

## Czytniki ekranu i kolejność pól

Każde pole wejściowe na stronach operacji ma dostępną dla czytników ekranu nazwę: etykietę swojego wiersza. Pola strony operacji zachowują kolejność przechodzenia klawiszami Tab i Enter. Obejmuje to liczbę mostków i kąt stożka przy cięciu drutem, wektory i obroty orbitowania w drążeniu wgłębnym, warunek EDM, liczbę przejść gratowania i optymalne obciążenie.

W wąskim panelu Properties, na przykład przy 1280 x 720, przycisk **Set** budżetu ścianek STEP i przycisk **Edit** listy narzędzi zamocowania pozostają dostępne.

<a id="not-bound-yet"></a>

## Jeszcze nieprzypisane

Te działania nie mają dziś w aplikacji przypisania klawiatury ani myszy:

- Ctrl z klawiszami strzałek do przesuwania widoku.
- Skrót dla Paths i Deviate ani dla poleceń grupy Setup (Setup, Stock, Origin, Tools).
- Zaznaczenie wszystkiego (Cmd+A lub Ctrl+A) poza polem tekstowym.
- W domyślnym mapowaniu myszy: przesuwanie widoku przeciąganiem z Ctrl, Shift lub Alt albo samym środkowym przyciskiem. Inne mapowania to mają.
- Escape lub Enter w edytorze maszyny i edytorze kształtu narzędzia. Oba przechowują wpisywaną wersję roboczą, więc żaden klawisz jej nie zatwierdza ani nie odrzuca: użyj **Apply**, **Revert to mounted** lub przycisku zamknięcia.
- Kliknięcie środkowym przyciskiem bez przeciągania (nic nie robi).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

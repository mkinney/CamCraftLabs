+++
title = "Pierwsze uruchomienie"
description = "Okno, wstążka i pierwsza ścieżka narzędzia."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Najpierw wypróbuj w przeglądarce

Jeśli wydanie udostępnione w tej witrynie ma wersję przeglądarkową, [CamCraft w przeglądarce](@/app.md) otwiera ją bez instalowania czegokolwiek (wymaga przeglądarki z WebGL2: aktualnej wersji Chrome, Firefox, Edge lub Safari), można więc obejrzeć opisane niżej okno; jeśli wydanie jej nie ma, informuje o tym strona, do której prowadzi ten odnośnik, a strona główna podaje, który z tych przypadków zachodzi. Wersja przeglądarkowa otwiera model lub projekt za pomocą okna wyboru plików przeglądarki. Save i Save As pobierają projekt. Post pobiera program, gdy Output jest ustawione na jeden połączony program; zapis jednego pliku dla każdej operacji jest odrzucany. Karta zamocowania, lista narzędzi, STL obrobionego półfabrykatu i eksport biblioteki narzędzi także są pobierane jako pliki. Polecenia plików wymagające folderu lub okna wyboru, którego przeglądarka jeszcze nie ma (ostatnie pliki, pliki motywów, pliki uchwytów obróbkowych i biblioteka uchwytów obróbkowych oraz kilka eksportów, takich jak plik kontrolny Agie, DXF profilu i pliki oprawek), są wyszarzone albo odrzucane z podaniem przyczyny w wierszu stanu. Do rzeczywistej pracy należy zainstalować [wersję na komputer](@/guide/getting-started/install.md).

## Okno

Skróty na tej stronie są zapisane z klawiszem Ctrl. W systemie macOS zamiast niego należy naciskać Cmd (Cmd+N, Cmd+O itd.): CamCraft przypisuje je tam do klawisza Command.

- **Pasek aplikacji** to ciemny pas na samej górze. Po lewej stronie zawiera nazwę CamCraft i menu **File**, **Edit**, **View**, **Operations**, **Window** i **Help**; dalej szybkie akcje **Save**, **Undo** i **Redo**, przycisk **Home** (strona startowa, opisana niżej) oraz zakładkę otwartego dokumentu z przyciskiem zamykania. Po prawej stronie są **Donate**, **Feedback**, **Help** i **Settings**. Każde menu jest budowane z tej samej tabeli poleceń co wstążka, więc polecenie znajduje się tylko w jednym menu, a pozycja otwierająca okno dialogowe kończy się znakiem "…". Menu **Operations** zawiera pozycje Setups, Stock i Origin, po jednym podmenu dla każdej sekcji operacji, Generate oraz Simulate, Paths i Deviate. Menu **View** ma podmenu **Panels** (pokazywanie i ukrywanie paneli przeglądarki, właściwości, maszyn i AI Chat, układy paneli, przywracanie układu) oraz podmenu **Theme** (motywy, **Browse…** i tryby dla zaburzeń widzenia barw). Gdy okno jest zbyt wąskie, menu, które się nie mieszczą, przechodzą do menu **More**.
- **Wstążka** to karta pod paskiem aplikacji. Jej zakładki odpowiadają kolejności pracy: **Setup**, po jednej zakładce dla każdej sekcji operacji, którą maszyna może wykonać, **Simulate** i **Post**. Maszyna do frezowania ma zakładki Setup, 2D, 3D, Drill, Multi-axis, Simulate i Post; tokarka ma Setup, Drill, Turn, Simulate i Post. Otwarcie operacji wybiera zakładkę jej sekcji. Każda grupa ma nazwę pod swoimi przyciskami (na zakładce Setup: File, Setup, Edit i View; na zakładce sekcji: Create, Toolpath, Inspect i Output; na Simulate: Playback, Stock i View; na Post: Output i File). Kliknięcie nazwy grupy otwiera menu ze wszystkimi poleceniami tej grupy. W oknie o wysokości co najmniej 800 punktów przyciski mają podpisy; w niższym oknie rząd pokazuje same ikony, a podpowiedź każdego przycisku podaje jego polecenie. W wąskim oknie przyciski stają się węższe, następnie grupa zwija się do jednego przycisku, a potem do menu **»** na końcu rzędu; żadne polecenie nie jest pomijane. Klawisze Left i Right przełączają między zakładkami.
  - **Setup:** grupa File zawiera {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (import modelu, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) i **Save As** (Ctrl+Shift+S). Grupa Setup zawiera {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (przesunięcie punktu zerowego) i {{ <icon name="tools" /> }} **Tools**. Grupa Edit zawiera **Undo** (Ctrl+Z) i **Redo** (Ctrl+Y). Grupa View zawiera **Panels** i **Theme**. **Panels** pokazuje lub ukrywa Browser, Properties, Machines i AI Chat. **Panel setups...** zapisuje rozmieszczenia paneli; **Reset layout** przywraca układ domyślny.
  - **Tryb maszyny** (Milling – frezowanie, Turning – toczenie, Mill-turning – frezowanie z toczeniem) to jeden przycisk po lewej stronie rzędu zakładek. Aby przełączyć obszar roboczy, należy kliknąć ten przycisk, a następnie pozycję na liście.
  - **Zakładki operacji** zależą od trybu maszyny. Tryb frezowania (Milling) ma **2D**, **3D**, **Drill** i **Multi-axis**; tokarka ma **Turn**. Grupa Create zawiera listę operacji. Kliknięcie operacji prawym przyciskiem myszy pozwala ją przypiąć (najwyżej cztery przypięte). Grupa Toolpath zawiera {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) i **Delete**. Inspect zawiera {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) i {{ <icon name="act-frame-all" /> }} **Frame** (F). Output zawiera **Post** (Ctrl+P).
  - Zakładka sekcji pokazuje swoje operacje w rzędzie. Jeśli zakładka jest zbyt wąska, ostatnie z nich zwijają się pod przycisk **More**, który wyświetla listę wszystkich operacji. Wyszarzona operacja podaje przyczynę w podpowiedzi.
  - **Simulate:** tor narzędzia można odtworzyć poleceniem **Simulate**, porównać obrobiony półfabrykat poleceniem **Deviate**, pokazać **Paths** lub wykadrować scenę poleceniem **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** zapisuje program; **Save** i **Save As** zapisują projekt.
  - **Search commands** to pole na prawym końcu rzędu zakładek. Należy nacisnąć **S** (gdy żadne pole tekstowe nie przyjmuje klawiatury) lub kliknąć to pole, wpisać część nazwy, zakładki, grupy lub ścieżki menu i nacisnąć Enter albo kliknąć pozycję, aby uruchomić polecenie, niezależnie od tego, na której jest zakładce. Polecenie, którego nie można teraz uruchomić, jest na liście wyszarzone.
  - **Fold** zwija wstążkę do rzędu zakładek, dzięki czemu widok zyskuje miejsce po rzędzie poleceń; **Open** przywraca ten rząd. CamCraft zapamiętuje ten wybór na następne uruchomienie.
- **Przeglądarka** wyświetla zawartość dokumentu: {{ <icon name="tree-part" /> }} modele, {{ <icon name="tree-setup" /> }} zamocowania z ich {{ <icon name="tree-stock" /> }} półfabrykatem, {{ <icon name="tree-machine" /> }} maszyną, {{ <icon name="act-post" /> }} postprocesorem, {{ <icon name="tree-fixture" /> }} uchwytami obróbkowymi i {{ <icon name="tools" /> }} narzędziami oraz {{ <icon name="tree-op-group" /> }} operacje.
  - Każdy wiersz operacji ma słowo stanu: **current**, **never** (jeszcze nie wygenerowana), **stale**, **review**, **refused** (postprocesor ją odrzuca) lub **blocked**. Wiersz bez alarmu lub z ostrzeżeniem pokazuje swoje słowo na końcu wiersza; wiersz w stanie stale lub review albo wiersz z ostrzeżeniami ma też znak ostrzeżenia. Wiersz odrzucony lub zablokowany albo taki, którego generowanie się nie powiodło, ma zamiast słowa znak błędu i przycisk "Show ... in Issues" (z nazwą operacji). Przycisk otwiera kartę Issues na wierszu tej operacji, gdzie podana jest przyczyna. Tekst wyświetlany po najechaniu kursorem zaczyna się od słowa stanu i rodzaju operacji oraz zawiera ostrzeżenia z wiersza.
  - Wiersze zwija się ich strzałkami, a oko przy wierszu ukrywa go lub pokazuje. Przycisk opcji w wierszu zamocowania ustawia je jako aktywne. Kolejność w programie zmienia się, przeciągając operację: upuszczenie na górnych 30 procentach wiersza umieszcza ją przed tym wierszem, a upuszczenie na pozostałej części umieszcza ją po nim.
  - W drzewie działa klawiatura: klawisze strzałek przechodzą po wierszach, Left i Right zwijają i rozwijają, Enter otwiera wiersz tak jak kliknięcie, a F2 zmienia nazwę grupy modeli.
  - Narzędzia dokumentu obsługuje się w oknie **Tool library** – otwieranym komórką Tools na wstążce lub z menu View tej przeglądarki: wyświetla ono wszystkie narzędzia oraz pozwala otworzyć, edytować i usunąć wybrane narzędzie. Pod zamocowaniem pozycja **Tools in this setup** wyświetla narzędzia używane przez operacje tego zamocowania wraz z ich numerami narzędzi.
  - Gdy zamocowanie nie ma maszyny, wiersz Machine pokazuje **not set** ze znakiem ostrzeżenia; kliknięcie otwiera stronę maszyny.
  - Dopóki program nie ma żadnej operacji, wskazówka u dołu przeglądarki ma treść "Setup first: machine, stock and work zero, then the operations in program order." (Najpierw zamocowanie: maszyna, półfabrykat i punkt zerowy przedmiotu, potem operacje w kolejności programu.)
  - Ten sam stan, liczba ostrzeżeń i liczba odmów postprocesora są widoczne na pasku Properties, w pigułkach, w wierszu przeglądarki i w wierszu stanu. Operacja odrzucana przez postprocesor nigdy nie pokazuje "OK" ani "up to date".
- **Panel właściwości** pokazuje stronę tego, co zostało zaznaczone. Dla narzędzia pokazuje ustawienia tego narzędzia; bibliotekę narzędzi przegląda się w osobnym oknie **Tool library** (zob. [Narzędzia](@/guide/set-up/tools.md)).
- **Obszar widoku** pokazuje model, półfabrykat, tory narzędzia i symulację. Jest to miejsce, które zostawiają wolne karty przeglądarki i właściwości, a sam widok jest rysowany pod nimi. Nie ma on paska zakładek.
- **Komunikaty** pojawiają się jako małe powiadomienia w prawym dolnym rogu obszaru widoku. Zwykły komunikat znika po kilku sekundach; odmowa lub ostrzeżenie pozostaje do chwili zamknięcia. Odrzucone postprocesowanie i nieudany import pozostają także na karcie **Issues**.
- **Pasek stanu** na dole pokazuje po prawej stronie trzy etykiety: **jednostki**, **przesunięcie punktu zerowego** używane przez postprocesor zamocowania (na przykład G54 lub `preset 1` w postprocesorze Heidenhain) oraz **postprocesor**. Po najechaniu kursorem na etykietę można przeczytać, co to jest. Pasek nie pokazuje liczby operacji. **Regenerate all stale** działa w tle z kartą postępu i przyciskiem **Cancel**, a z okna można nadal korzystać.

### Karty, zwijanie i pigułki

Przeglądarka, panel właściwości i pozostałe panele to karty z zaokrąglonymi rogami, niewielkim odstępem między sobą i miękkim cieniem. Obszar roboczy korzysta z systemu paneli SolidCraft: kartę można otworzyć, zamknąć, zwinąć, zmienić jej rozmiar, ułożyć w stos i odczepić jako pływającą, a układ zapisać jako układ paneli (**View > Panels**). Układy paneli zapisane przez starszą wersję programu są konwertowane przy wczytywaniu. Układ, którego nie można skonwertować, zostaje odrzucony, a komunikat podaje jego nazwę; pozostaje wtedy układ domyślny. Wczytywanie nigdy nie nadpisuje zapisanego pliku, więc starsza wersja nadal może go odczytać.

Po zwinięciu boczna karta zostaje na swoim miejscu jako pasek nagłówka: uchwyt do przeciągania, tytuł ze stanem podanym tekstem i strzałka rozwijania, na górze swojej kolumny i na szerokość otwartej karty. Resztę kolumny zajmuje widok. Jedno kliknięcie strzałki otwiera kartę ponownie w tym samym miejscu i rozmiarze. Kliknięcie lub przeciągnięcie na zwiniętym pasku nie zaznacza niczego w widoku ani go nie obraca. Zwinięcie to stan widoku: nie jest poleceniem i niczego nie dodaje do Undo.

### W obszarze widoku

- **Pigułka Display** na dole pośrodku to pasek narzędzi obszaru widoku. Zawiera **Display** oraz domyślnie przyciski widoku: widok z przodu, z góry, z prawej i izometryczny, obracanie widoku, przesuwanie, powiększanie i dopasowanie wszystkiego do widoku. Torów narzędzia ani przełącznika widoku krawędziowego nie ma na domyślnym pasku. Tory narzędzia włącza się przyciskiem **Paths** w grupie Inspect na wstążce, a wygląd krawędziowy wybiera się w menu Display, w sekcji **Display mode**. Oba przyciski można przywrócić na pasek. Aby dodać przycisk (inne widoki, rzutowanie, tory narzędzia, widok krawędziowy, Generate, Simulate, Post), usunąć go, przenieść o jedno miejsce w lewo lub w prawo albo przywrócić przyciski domyślne, należy kliknąć pasek narzędzi prawym przyciskiem myszy lub otworzyć **Settings > Viewport toolbar**. Na pasku mieści się do 12 przycisków. Wybór jest zapamiętywany dla użytkownika, a nie w projekcie. Pozostałe narzędzia (Move, Rotate, wybieranie na wskroś, Orbit, Pan, Zoom, osie świata, rzutowanie) znajdują się w menu Display, w grupie **Tools** na jego górze. W wąskim widoku pigułka zmniejsza się do samego przycisku Display, a jego menu wymienia przyciski paska narzędzi jako wiersze. Pozostaje widoczna aż do widoku o szerokości 128 punktów i wysokości 260 punktów; poniżej tego rozmiaru widok nie pokazuje pigułki ani kompasu widoku.
- **Measure features** (wiersz w grupie **Look at** w menu Display, klawisz **I** lub **Measure** w Search commands) otwiera panel **Measure**. Wiersz jest zaznaczony, gdy narzędzie jest włączone; aby je zamknąć, należy wybrać go lub ponownie nacisnąć **I**. Kliknij ścianę, krawędź lub punkt na części, uchwycie obróbkowym albo półfabrykacie: jedno wskazanie odczytuje jego cechę (wysokość, pole i normalną ściany, średnicę i głębokość otworu, długość krawędzi, X Y Z punktu), a drugie wskazanie dodaje dX, dY, dZ, odległość w linii prostej oraz, dla dwóch równoległych płaskich ścian, odstęp między nimi. Odczyty są podawane w układzie współrzędnych obrabianego przedmiotu aktywnego zamocowania (domyślnie) lub w układzie World i informują, jak dokładna jest siatka modelu. Pomiar niczego nie zmienia i nie dodaje kroku cofania. Przez MCP te same odczyty zwraca `measure`.
- **Wiersz podpowiedzi** pod pigułką podaje aktywne urządzenie wejściowe. W spoczynku wymienia czynności myszy. Gest na ekranie dotykowym pokazuje dotknięcie, obracanie widoku jednym palcem, przesuwanie dwoma palcami i powiększanie przez zsuwanie i rozsuwanie palców. Gest na precyzyjnym gładziku pokazuje przesuwanie i powiększanie przez zsuwanie i rozsuwanie palców. Podczas przeciągania wiersz podaje też tryb kamery.
- **Legenda wysokości** u góry po lewej wymienia wysokości otwartej operacji, każdą z jej kolorem i wartością. Wysokość Z jest pokazywana w widoku jako płaska płaszczyzna. W operacji z osią obrotową wysokość będąca promieniem jest pokazywana jako przezroczysty walec wokół osi obrotu, a jej wartość zaczyna się od "R".
- **Legenda typów ruchu** u góry po lewej wymienia rodzaje ruchów w torach narzędzia pokazywanych w widoku (posuw, zagłębianie, szybki ruch), każdy z kolorem jego toru. Jest widoczna, gdy widoczne są tory, a także na zakładce Simulate. Ustępuje miejsca legendzie wysokości, gdy otwarta jest grupa Heights operacji, więc te dwie karty nigdy nie są widoczne jednocześnie.
- **Strzałki kierunku** na torze to małe wypełnione strzałki w drugim kolorze (morskim w ciemnym obszarze widoku). Ich rozmiar pozostaje mniej więcej taki sam przy każdym powiększeniu, a długi tor ma jedną strzałkę na długi odcinek posuwu.
- **Kompas widoku** u góry po prawej stronie widoku ma sześć końcówek osi. Kliknij końcówkę, aby patrzeć wzdłuż tej osi; kliknij ją ponownie, aby patrzeć z przeciwnej strony. **Home** kadruje całą scenę, a przeciąganie po kompasie obraca widok. Widok izometryczny to przycisk **Iso** na pasku narzędzi. Podpis pod kompasem podaje aktywne przesunięcie punktu zerowego i widok.
- **Widok domyślny** patrzy od strony operatora, z przodu i z góry (+X, -Y, +Z).
- Strona **WCS page** podaje w podpowiedzi wyszarzonego przycisku obrotu o ćwierć obrotu, dlaczego jest on wyszarzony. Wiersze Flip X, Flip Y i Flip Z wyglądają jak przyciski.

### Wygląd i kontrast

Interfejs korzysta z palety SolidCraft, krojów pisma IBM Plex i jego reguły kontrastu: tekst podstawowy ma w motywach wbudowanych kontrast co najmniej 4.5:1, a etykiety drugorzędne co najmniej 3:1. Zakładka otwartej operacji i aktywne przyciski główne mają ciemniejsze wypełnienie w kolorze akcentu, aby ich etykiety spełniały tę regułę. Pigułka **Donate** to zwykły element interfejsu na pasku aplikacji, w odcieniu samego paska, dzięki czemu **Generate** pozostaje jedyną akcją główną. Ostrzeżenia, błędy i komunikaty o powodzeniu zachowują własne kolory. Okna, okna dialogowe i menu mają cienkie obramowanie, bardziej zaokrąglone rogi i cień, a kontrolki formularzy (pola wyboru, przyciski, listy rozwijane, pola liczbowe) pochodzą z zestawu kontrolek interfejsu; pole liczbowe, które opuszcza się bez wpisywania, zachowuje dokładną wartość.

Aby przeczytać, co robi dany przycisk wstążki, należy najechać na niego kursorem. Wyszarzona operacja podaje w swojej podpowiedzi powód, na przykład "No tool yet - add one (Setup > Tools)" (brak narzędzia - należy je dodać) lub "No stock yet - set up stock first (Setup > Stock)" (brak półfabrykatu - najpierw należy go ustawić).

Wszystkie skróty klawiaturowe i gesty myszy dla systemów Windows, Linux i macOS są opisane na stronie [Klawiatura i mysz](@/guide/getting-started/keyboard-and-mouse.md).

### Strona startowa

Po uruchomieniu CamCraft bez podania pliku program otwiera ponownie projekt, który był otwarty przy ostatnim prawidłowym zamknięciu, jeśli włączona jest opcja **Reopen the last project at start** (Settings > Appearance). W przeciwnym razie zamiast paneli pokazuje stronę startową. Strona wymienia ostatnie projekty, od najnowszego. Kliknij projekt, aby go otworzyć. Plik projektu, którego już nie ma w tym miejscu, jest wyszarzony i oznaczony jako **(missing)**; po najechaniu na niego kursorem widać, gdzie się znajdował. Na stronie są też **Open project…**, **New project** i **Back to the project**.

Przycisk **Home** na pasku aplikacji w każdej chwili ponownie pokazuje tę stronę. Aby wrócić do dokumentu, naciśnij go ponownie lub wybierz **Back to the project**. Strona zamyka się sama, gdy zmienia się dokument, na przykład po otwarciu projektu. Otwarcie projektu z tej strony najpierw wymaga potwierdzenia, jeśli są niezapisane zmiany, tak jak przy każdym otwieraniu projektu. Wstążka pokazuje numer wersji, gdy jest na to miejsce.

### Otwieranie przykładowego projektu

Pakiet wydania zawiera przykładowe projekty w folderze `examples` obok programu. Wybierz {{ <icon name="file-import" /> }} **Open** w grupie File na zakładce **Setup**, następnie **Open example** i wskaż projekt. Lista pokazuje pliki projektów (`.cc` i `.camproj`) z tego folderu w kolejności nazw. Jeśli folder nie zawiera żadnego, pozycja ma treść **No example projects**. Tej pozycji nie ma, gdy brakuje folderu, oraz w wersji przeglądarkowej. Otwarcie przykładu najpierw wymaga potwierdzenia, jeśli są niezapisane zmiany, tak jak przy każdym otwieraniu projektu.

### Otwieranie pliku z wiersza poleceń

Plik wykonywalny wersji desktopowej przyjmuje w wierszu poleceń jeden plik:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Plik modelu jest importowany, a plik projektu otwierany. Ścieżce mogą towarzyszyć opcje. Plik niemożliwy do odczytania, nieznane rozszerzenie lub kilka ścieżek plików powodują komunikat stanu `open refused` i pozostawiają pusty projekt. Obsługiwane rozszerzenia i różnice względem narzędzia działającego bez okna opisano na stronie [Wiersz poleceń](@/guide/automate/cli.md#open-a-file-in-the-window). Otwarcie bez okna projektu, którego powiązany plik modelu zmienił się od ostatniego zapisu, mimo to otwiera projekt: zmieniony plik jest importowany ponownie, a otwarcie nie jest liczone jako nieudane.

### Co widać po otwarciu dokumentu

Po otwarciu dokumentu kamera kadruje otwartą część i półfabrykat, więc obracanie widoku odbywa się wokół części, a nie wokół celu poprzedniego widoku. Aby w dowolnej chwili ponownie wykadrować widok, naciśnij F. W przypadku tokarki obszar widoku układa oś wrzeciona od lewej do prawej, z suportem poprzecznym u góry (tokarko-frezarka, czyli tokarka z narzędziami napędzanymi, zachowuje widok frezowania). Zmienia to tylko widok, a nie przesunięcie punktu zerowego ani program wygenerowany przez postprocesor.

### Powiadomienia o aktualizacjach

Aplikacja desktopowa sprawdza GitHub Releases przy uruchamianiu, nie częściej niż raz na 24 godziny. Gdy znajdzie nowszą wersję, na wstążce pojawia się **Update available: vX.Y.Z**. Wybierz ten napis, aby otworzyć informacje o wydaniu w przeglądarce. Aby wyłączyć sprawdzanie przy uruchamianiu, wyczyść pole **Check for updates** w **Settings**.

### Informacje o programie

**Settings** zawiera sekcję **Informacje o programie**: czym jest CamCraft, odnośniki do opiekuna projektu i repozytorium, **Version**, **Build time** i **Source commit** kompilacji, odnośniki do informacji o komponentach innych firm i do licencji CamCraft oraz listę **Contributors** z publicznymi loginami GitHub. Lista jest zapisana w kompilacji i wyświetla się bez połączenia z siecią; kompilacja bez listy o tym informuje. Boty, opiekun projektu i loginy z listy rezygnacji (opt-out) nie są wymieniane. CamCraft jest niezależny od firmy Autodesk, która jest właścicielem znaku towarowego HSMWorks.

### Motywy i czytniki ekranu

Wstążka, podpisy jej grup, karty operacji i drzewo przeglądarki pobierają rozmiary i kolory z motywu, dzięki czemu tekst i symbole są czytelne zarówno w motywie Horizon Day, jak i Teal Night. Wiersze przeglądarki, ich przełączniki z ikoną oka i wiersze menu kontekstowego mają etykiety ułatwień dostępu, więc czytnik ekranu lub test automatyczny może je nazwać.

Lista motywów na stronie **Appearance** w **Settings** zaczyna się od **Dark** i **Light**, a dalej zawiera wbudowane motywy o wyglądzie SolidCraft, takie jak Nord, Gruvbox, Tokyo Night i SolidCraft 95. Krótkie listy motywów (**View > Theme** oraz przycisk motywu na wstążce) kończą się pozycją **More themes…**, która otwiera tę stronę. Motyw zmienia okna, menu i panele; widok 3D zachowuje tło motywu Dark lub Light, więc tory narzędzia, ruchy i ostrzeżenia wyglądają tak samo w każdym motywie. **Browse…** wczytuje plik motywu we własnym formacie CamCraft lub w formacie motywów SolidCraft. Motyw, którego aktywny tryb widzenia barw nie pozwala odczytać, jest odrzucany już przy wyborze, a komunikat podaje jego nazwę ("theme not selected: ..." (nie wybrano motywu)), i nic się nie zmienia.

### Szerokość linii i wygładzanie krawędzi

Otwórz **Settings** na pasku aplikacji, a następnie wybierz **Graphics**, aby ustawić sposób rysowania w obszarze widoku:

- **Line width** (1, 1.5, 2 lub 3 pt; domyślnie 1.5) ustawia szerokość torów narzędzia, płaszczyzn wysokości, konturów i osi. Te linie zawsze mają gładkie krawędzie.
- **Anti-aliasing** (Off, 2x lub 4x; domyślnie 4x) wygładza krawędzie modeli i półfabrykatu. Ustawienie 4x zużywa najwięcej pamięci graficznej; zmniejsz je na wolnym zintegrowanym układzie graficznym. Wartość, której urządzenie graficzne nie oferuje, jest widoczna, ale nie można jej wybrać.

Oba ustawienia są zachowywane na następne uruchomienie.

Okno **Settings** ma po lewej listę stron oraz pole wyszukiwania, które znajduje ustawienie na dowolnej stronie. Wybór jest widoczny od razu, ale zostaje zapisany dopiero po kliknięciu **Apply** lub **OK**. **Cancel** lub klawisz Esc cofa wszystkie zmiany. **Restore page defaults** przywraca na otwartej stronie ustawienia domyślne. Ustawienia nie są objęte historią cofania.

## Karta Issues

**Issues card** to okno informacji i błędów pod widokiem. Jest to karta w obszarze paneli, tak jak pozostałe, więc można ją zadokować, zwinąć i odłączyć jako pływającą. W nowym układzie jest początkowo zamknięta, a zamknięta karta ma postać pigułki. Jej wiersz zakładek ma trzy zakładki: **Issues**, z liczbą otwartych problemów; **Jobs**, z liczbą trwających i oczekujących generowań; oraz **Checks**. Karta otwiera się na zakładce Issues.

### Issues

Zakładka Issues ma po jednym wierszu dla każdego otwartego problemu. Każdy wiersz to karta zgłoszenia: jej tytuł to przyczyna ujęta w jednym zdaniu, podtytuł to słowo określające poziom (niepowodzenie, nieaktualne, do sprawdzenia lub uwaga), i ma ona jeden przycisk naprawy. Rozwiń wiersz, aby zobaczyć szczegóły; **Copy details** kopiuje całą przyczynę, a przyczyna jest też w tekście wyświetlanym po najechaniu kursorem na wiersz. Przycisk **Report** na karcie otwiera okno zgłaszania problemu. Jej przycisk **Delete** niczego nie usuwa: problem znika, gdy jego przyczyna zostanie usunięta, i informuje o tym wiersz stanu. Wiersze z niepowodzeniami są na początku, a liczba na zakładce obejmuje wszystkie wiersze.

| Przyczyna | Przycisk | Działanie |
|---|---|---|
| Narzędzie nie pasuje do operacji | **Choose tool** | Otwiera stronę operacji na wierszu Tool (narzędzie) |
| Postprocesor odrzuca operację | **Show warnings** | Otwiera stronę operacji |
| Ostatnie generowanie operacji nie powiodło się (zapisany stan Failed, zobacz [Jak czytać odmowę](@/guide/reference/refusals.md)) | **Regenerate** | Generuje operację ponownie, tak jak jej przycisk Generate |
| Otwarte jest okno **Post refused** | **Show refusal** | Przenosi to okno na wierzch |
| Tor narzędzia jest nieaktualny | **Regenerate** | Generuje operację ponownie, tak jak jej przycisk Generate |
| Operacja ma ostrzeżenia do przeczytania | **Show warnings** | Otwiera stronę operacji |
| Operacja ma tylko uwagi dotyczące wejścia | **Show warnings** | Otwiera stronę operacji |
| Zamocowanie nie ma przypisanej maszyny | **Choose machine** | Otwiera stronę Machine tego zamocowania |

Operacja, która nigdy nie była generowana, nie ma wiersza; przeglądarka pokazuje ją jako **never**. Wiersze odczytują ten sam stan operacji co przeglądarka, pasek Properties i wiersz stanu, więc te cztery miejsca nigdy nie są ze sobą sprzeczne. Karta jest jedynym miejscem, które podaje powód niepowodzenia: nieudane generowanie otwiera kartę na odpowiednim wierszu, a pasek i wiersz przeglądarki do niego odsyłają. Wiersz odmowy pozostaje po edycji dokumentu i dodaje komunikat "The document has changed since." (dokument od tego czasu się zmienił). Wiersz znika, gdy postprocesowanie się powiedzie, gdy zamkniesz okno **Post refused** albo gdy otworzysz lub rozpoczniesz inny dokument.

### Jobs

Zakładka Jobs ma jeden wiersz dla trwającego generowania: operację, czas jej trwania, stopień zaawansowania (procent albo krok, gdy generator nie podaje liczby wszystkich kroków), pasek postępu i **Cancel**. Każde oczekujące zadanie ma wiersz również z **Cancel**. Przycisk Cancel w wierszu zatrzymuje tylko to zadanie, a kolejka działa dalej; **Cancel generation** w nakładce widoku nadal zatrzymuje trwające zadanie i usuwa kolejkę. Pod nimi zakładka wymienia operacje nieudane i odrzucone (przy każdej widnieje "see Issues" (zobacz Issues)), niepowodzenie, którego nie rejestruje stan żadnej operacji, wraz z całą przyczyną, oraz ostatnie zakończone i anulowane generowania. Etykieta zakładki liczy osobno niepowodzenia i odrzucenia, na przykład "Jobs 0 · 1 failed". Trwające postprocesowanie zajmuje pierwszy wiersz.

### Checks

Zakładka Checks ma trzy wiersze: **Collision**, **Machine travel** i **Fixture**. Każdy pokazuje wynik: zaliczone, niezaliczone lub niewykonane. Kontrola jest zaliczona tylko wtedy, gdy każda operacja ma aktualny tor narzędzia i nic nie wykryto; w przeciwnym razie nie została wykonana i podaje, ile. Bez maszyny kontrole przesuwu i uchwytu obróbkowego nie są wykonywane. Wiersz Fixture liczy swoje bryły. Jeśli nie znajdzie kolizji, a pominie którąś bryłę, pokazuje **partly checked** oraz "Not checked: ghost (no geometry to read)." (nie sprawdzono: ghost, brak geometrii do odczytu). Niezaliczona kontrola jest widoczna w etykiecie zakładki ("Checks · 1 failed"). Blokada przed postprocesowaniem nadal obowiązuje.

### Pigułka Issues

Zwiń lub zamknij kartę, a zmieni się ona w **Issues pill** w lewym dolnym rogu widoku. Pigułka pokazuje napis "Issues", a po nim symbol i liczby w postaci tekstu, na przykład "1 failed · 1 note". Otwarte okno **Post refused** jest liczone osobno jako "refused" (odrzucone), więc liczba "failed" (niepowodzenia) jest równa liczbie operacji nieudanych i odrzuconych w pigułce przeglądarki. Jedno kliknięcie pigułki ponownie otwiera kartę. Przycisk zamykania pigułki nie usuwa jej ("Issues cannot be cleared" (problemów nie można wyczyścić)): problemy znikają, gdy zostaną usunięte ich przyczyny.

<a id="a-first-toolpath"></a>

## Pierwszy tor narzędzia

1. **Zaimportuj model.** Kliknij {{ <icon name="folder-open" /> }} **Model** i wybierz plik STL, OBJ lub STEP. Jeśli zaimportowana siatka ma dziury, strona modelu zawiera **Repair mesh**, które scala wierzchołki, wypełnia dziury i informuje, co zostało zmienione. Zamknięte powłoki STL i OBJ z normalnymi skierowanymi do wewnątrz są przy imporcie odwracane na zewnątrz, dzięki czemu kontrole bryły korzystają z zewnętrznej strony części. Zamknięta powłoka STEP, której siatka powstaje z brakującymi ściankami, może wczytać się jako **Incomplete** do przeglądania i przygotowania zamocowania. Jej strona wskazuje dziurę; każda operacja na niej jest odrzucana przez postprocesor. Wyeksportuj ponownie poprawny model lub zaimportuj plik STL; zwiększenie limitu liczby trójkątów nie naprawia brakujących ścianek.
2. **Ustaw półfabrykat.** Kliknij {{ <icon name="tree-stock" /> }} **Stock**. Półfabrykatem jest prostopadłościan, walec lub kopia modelu.
3. **Umieść przesunięcie punktu zerowego.** Kliknij {{ <icon name="tree-wcs" /> }} **Origin**, aby ustawić układ współrzędnych obrabianego przedmiotu (WCS), w którym zapisywany jest program.
4. **Dodaj narzędzie.** Kliknij {{ <icon name="tools" /> }} **Tools**, a następnie **New tool…**. Wpisz typ i wymiary frezu, a potem wybierz **Add tool**. Informacje o oprawkach, numerach narzędzi oraz imporcie i eksporcie bibliotek `.camtools` zawiera strona [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md).
5. **Dodaj operację.** Wybierz ją z grupy operacji, na przykład {{ <icon name="op-face" /> }} **Face** na karcie **2D**. Jej strona otwiera się z zakładkami: Geometry, Heights, Passes, Lead in / Lead out, Feeds (posuwy) (oraz Machine dla kilku rodzajów). Dany rodzaj pokazuje tylko te zakładki, dla których ma ustawienia.
6. **Wygeneruj.** Kliknij {{ <icon name="act-generate" /> }} **Generate** na dole strony. **Apply** zatwierdza zmienione ustawienia bez generowania; **Clear toolpath** usuwa tor, ale zachowuje operację.
7. **Sprawdź.** Użyj {{ <icon name="act-simulate" /> }} **Simulate**, aby odtworzyć program na półfabrykacie, oraz {{ <icon name="tree-stock" /> }} **Deviate**, aby porównać obrobiony półfabrykat z modelem.
8. {{ <icon name="device-floppy" /> }} **Save** – zapisz projekt (`.cc`), a następnie {{ <icon name="act-post" /> }} [przetwórz go postprocesorem](@/guide/check-and-post/posting.md).

Więcej zadań: [Typowe sposoby pracy](@/guide/getting-started/workflows.md).

Kompletne pierwsze części, każda na jednej maszynie: [Twoja pierwsza część na ploterze frezującym](@/guide/getting-started/first-router-part.md) (zlecenie obróbki materiałów płytowych na ploterze frezującym) oraz [Twoja pierwsza część 4-osiowa](@/guide/getting-started/first-4axis-part.md) (indeksowana obróbka 3+1 na Tormach 770MX z microARC 4). Na tej samej maszynie [Twój pierwszy program z ciągłą obróbką 4-osiową](@/guide/getting-started/first-continuous-4axis-part.md) opisuje postprocesowanie i wykonanie jako puste przejście programu, który obraca oś A podczas ruchów z posuwem.

## Cofanie

Każda zmiana w dokumencie jest poleceniem, więc Ctrl+Z i Ctrl+Y (Cmd+Z i Cmd+Y w systemie macOS) przechodzą kolejno przez importy, półfabrykat, narzędzia, ustawienia operacji i zamocowania. Zmiany motywu, przesuwanie widoku, najeżdżanie kursorem i pozycja odtwarzania symulacji nie należą do historii.

Przed zaimportowaniem modelu przeczytaj [Jednostki i współrzędne](@/guide/reference/units-and-coordinates.md): plik STL lub OBJ nie ma jednostki, a błąd o współczynniku 25.4 łatwo przeoczyć.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

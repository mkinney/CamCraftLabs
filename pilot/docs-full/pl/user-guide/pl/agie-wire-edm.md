> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Generowanie zadania dla Agie Classic Cut 2S

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

CamCraft zapisuje bezpośrednio nominalny zarys, manifest zasobów i skrypt detalu. Zadanie otwiera się bez żadnych kroków erozji. Żąda ono stali narzędziowej do pracy na zimno (materiał 0001), drutu Berco Cut 0.25 mm i docelowej chropowatości Ra 0.30 µm. Przed przypisaniem jakichkolwiek przejść tnących sprawdź na zainstalowanym sterowaniu technologię faktycznie obowiązującą dla danej pracy. Sterowanie oblicza korekcje i przejścia dogładzające. Podgląd środka drutu w CamCraft używa reprezentatywnej szczeliny obróbki wykańczającej 0.005 mm.

## Generowanie z obszaru roboczego Wire EDM

1. Zamontuj **AGIECUT Classic 2S (template)** jako maszynę zamocowania. W edytorze maszyny otwórz **EDM** i dodaj warunek o ID **AGIE_QN2**, roli **rough**, średnicy drutu **0.25 mm** i szczelinie podglądu **0.005 mm**. Zastosuj tę zmianę do zamontowanej maszyny. Na liście wyboru postprocesora wybierz **Agie Wire EDM (AgieVision)**.
2. Zdefiniuj prostopadłościenny półfabrykat wyrównany z osiami, o wymiarach w rzucie z góry nie większych niż 350 × 250 mm. Wybierz grubość półfabrykatu 15, 20, 40 lub 80 mm. Półfabrykat i początek układu przedmiotu muszą razem mieścić się w tym zakresie. Sprawdź w sterowaniu Agie Control ustawioną bazę przedmiotu i dostępny przesuw osi. CamCraft odrzuca profile z podanym limitem przesuwu X lub Y, ponieważ jego podgląd nie może sprawdzić pełnego toru rezydentnego względem tego limitu. Umieść pierwszy, nieobrócony początek układu przedmiotu na górnej powierzchni półfabrykatu. Jego położenie XY wyznacza współrzędne zadania.
3. Użyj jednego zamodelowanego przedmiotu obrabianego i utwórz jedną operację **Wire Contour**. Dla od dwóch do dziewięciu stempli na tym samym półfabrykacie postępuj zgodnie z częścią **Grupowanie przytrzymanych stempli** poniżej. Dla otworu matrycy postępuj zgodnie z częścią **Wybór otworu matrycy** poniżej. Dla dwóch otworów w jednej płycie postępuj zgodnie z częścią **Grupowanie dwóch otworów matrycy w jednej płycie** poniżej. Dla stempla wybierz kompletny model stempla. Użyj stempla o prostych bokach, pionowych ścianach i płaskich końcach w płaszczyznach półfabrykatu. Powierzchnie ustawione pod kątem są obsługiwane. Pozostaw co najmniej 0.4 mm półfabrykatu wokół nominalnego wielokąta. Ostre naroża mogą wymagać więcej półfabrykatu: postprocesor sprawdza również przecięcie dwóch linii ścian po korekcji oraz obszar zakreślany przez drut w tym narożu. CamCraft sprawdza każde naroże ze zmierzoną korekcją zgrubną dla wybranej grubości półfabrykatu. Margines półfabrykatu obejmuje promień drutu 0.125 mm. Niektóre zarysy wklęsłe są obsługiwane. Ciasne naroże wewnętrzne nie przechodzi kontroli, jeśli korekcja zgrubna dla wybranej grubości półfabrykatu pozostawia w nominalnym wierzchołku więcej niż 0.002 mm. Krótkie odcinki i blisko siebie położone ściany nie przechodzą kontroli, jeśli sąsiednie tory zgrubne mogłyby się spotkać. Stempel musi mieć prostą ścianę zewnętrzną, która pozwala, aby najazd pozostał w całości po stronie odpadu. Dodatkowe bryły, wybrane profile częściowe, otwory i stopnie są odrzucane. Wybierz drut 0.25 mm i warunek **AGIE_QN2**. Ustaw płaszczyzny pracy na górze i na dole półfabrykatu i określ, w jaki sposób stempel jest przytrzymywany. Ustawienie przytrzymania potwierdza, że stempel jest podparty w chwili uwolnienia. Utrzymuj drut pionowo. Stożek, obróbka czteroosiowa, wypalanie całego materiału, jawnie zadane przejścia dogładzające, mostki i modele uchwytów obróbkowych nie są obsługiwane.
4. Umieść w odpadzie środek wstępnie wywierconego otworu 2 mm do nawlekania drutu. Cały otwór musi leżeć wewnątrz półfabrykatu. Zapewnij prostopadłe dojście do prostej ściany w punkcie między jej końcami, z najazdem o długości co najmniej 3 mm i z co najmniej 3 mm prostej ściany po każdej stronie wejścia. Wygeneruj operację.
5. Otwórz **Post**, wybierz **One program** i pozostaw domyślne ogólne ustawienia postprocesora. W sekcji **Wire EDM technology** ustaw **Separation cut length (mm)** na **1.0**. Dla zarysu zamkniętego wartość zero pozostawia rozdzielenie nieokreślone i blokuje generowanie. W przypadku odcięcia otwartego zobacz **Postprocesowanie prostego otwartego odcięcia**. Ta długość dotyczy odcinka rozdzielającego, który generuje Agie Control. Sprawdź jego położenie, przejścia dogładzające i kolejność uwalniania w podglądzie zadania w sterowaniu. Podaj folder nadrzędny i nową nazwę w polu **Job folder name**, na przykład `PUNCH40`. Użyj maksymalnie ośmiu wielkich liter lub cyfr, zaczynając od litery. Postprocesor publikuje cały katalog po walidacji. Aby zachować wcześniejsze zadanie, nadaj nowemu inną nazwę.

### Wybór otworu matrycy

Użyj pozostającej płyty o grubości 20 mm z jednym otworem przelotowym, płaskimi powierzchniami czołowymi i pionowymi ścianami. Inne grubości płyt są odrzucane: cykl matrycy sprawdzono w sterowaniu tylko dla 20 mm. W karcie **Geometry** operacji Wire Contour wybierz **Edges** i kliknij dwukrotnie jedną krawędź górnego obrzeża otworu, aby wybrać całe obrzeże, albo wskazuj kolejno połączone z nią krawędzie, klikając z klawiszem Ctrl lub Shift. Ustaw stronę drutu na **Die** i ustaw **Freed piece captured**, gdy zamocowanie przytrzymuje uwolniony odpad. CamCraft porównuje wybrane obrzeże z otworem płyty na pełnej wysokości. Kieszeń nieprzelotowa, krawędź zewnętrzna i niekompletne obrzeże są odrzucane.

Zaokrąglone naroża bryły (model STEP) są zapisywane jako łuki. CamCraft odczytuje każdy łuk z powrotem z siatki modelu, tak jak robi to Wire Contour, a obiekt ISO ma te same bloki `G03` co dla rysunku otworu. Wtedy stosuje się warunki z **Otwór matrycy z łańcucha DXF złożonego z linii i łuków**. Jeśli łuki nie mogą zostać zapisane, CamCraft używa fasetek jako prostych ścianek, a odrzucenie mówi także, dlaczego łuki nie zostały zapisane.

Otwór o prostych ściankach musi być wypukły. W matrycy sterowanie stosuje korekcję w kierunku wnętrza otworu, więc każde naroże otworu jest narożem wewnętrznym płyty. Naroże nie przechodzi kontroli, jeśli korekcja zgrubna z wiersza 20 mm (0.245 mm) pozostawia w nominalnym wierzchołku więcej niż 0.002 mm. Naroże o kącie prostym nie przechodzi kontroli. Fasetki siatki, takie jak na fasetowanych końcach w przykładzie, przechodzą, gdy są wystarczająco długie, aby utrzymać swoje zgrubne naroża z dala od siebie. Pozostaw co najmniej 0.4 mm płyty i półfabrykatu między każdą ścianą a krawędzią półfabrykatu.

Umieść cały otwór 2 mm do nawlekania drutu wewnątrz otworu matrycy. CamCraft prowadzi wejście w najbliższą prostą ścianę, która ma co najmniej 3 mm najazdu od otworu do nawlekania i co najmniej 3 mm prostej ściany po każdej stronie prostopadłego wejścia. Punkt wejścia pozostaje co najmniej 0.4 mm od każdej z pozostałych ścian. Obiekt ISO zawiera nominalny otwór opisany przeciwnie do ruchu wskazówek zegara, począwszy od wejścia, a skrypt zamocowania podaje stronę matrycy (`c_die`).

### Grupowanie dwóch otworów matrycy w jednej płycie

Użyj jednej pozostającej płyty z dokładnie dwoma otworami przelotowymi, jednego zamocowania, półfabrykatu 20 mm i tego samego warunku drutu **AGIE_QN2** dla obu operacji. Płyta musi być jedynym modelem, bez umieszczonego rysunku. Utwórz jedną operację **Wire Contour** dla każdego otworu. Wybierz górne obrzeże każdego otworu, wprowadź wewnątrz tego otworu jego własny otwór do nawlekania drutu i potwierdź przytrzymanie jego odpadu. Każdy otwór musi spełniać zasady z części **Wybór otworu matrycy** powyżej. Pozostaw wolny pas płyty wzdłuż X lub Y między dwoma obszarami cięcia. Obszar cięcia każdej pracy obejmuje otwór, jego otwór do nawlekania drutu, najazd 3 mm, najdalsze naroże zgrubne i promień drutu 0.125 mm. Wygeneruj obie operacje i zapisz wynik postprocesora do nowego folderu zadania o nazwie liczącej maksymalnie siedem znaków. CamCraft odrzuca stempel i matrycę w jednej grupie, ten sam otwór wybrany dwukrotnie, płytę z inną liczbą otworów oraz AGIE_BERCO_RA035.

Uruchom z katalogu głównego projektu oryginalny przykład z dwoma otworami.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Folder `DUODI20` zawiera dwa pliki ISO, jeden SBR i jeden SBL. Lewa praca `CUT1` nawleka drut w X−35.5 Y0. Prawa praca `CUT2` nawleka drut w X24.5 Y0. Obie prace podają stronę matrycy (`c_die`) i odwołują się do jednej jakości CCB030. Przypisz wiersz TECCUT do każdej pracy.

Podczas sprawdzenia na sterowaniu offline każda praca po TECCUT pokazywała **Matrijs** i `CCB030[4]`, z korekcjami 0.245, 0.155, 0.140 i 0.134 mm do wnętrza jej otworu. Kontrola formalna nie zgłosiła błędów. Na wykresie najpierw wykonane zostało przejście główne obu otworów, następnie dwa rozdzielenia po 1 mm, a potem trzy przejścia dogładzające `CUT1` i trzy przejścia dogładzające `CUT2`. Żaden ruch tnący nie przeciął płyty między otworami. Podeprzyj oba odpady, zanim sterowanie zwolni którykolwiek odcinek rozdzielający. Przed uruchomieniem zadania sprawdź w podglądzie sterowania każdą korekcję do wewnątrz oraz uwolnienie obu odpadów.

<a id="qn2-offsets-by-stock-thickness"></a>

### Korekcje QN2 według grubości półfabrykatu

Agie Control obliczyło te korekcje środka drutu na prostych ścianach zewnętrznych syntetycznego prostokątnego stempla. Wszystkie wymiary podano w milimetrach. Zadanie AgieVision przesyła nominalną geometrię. Technologia rezydentna stosuje każdą korekcję. Przegląd wyników postprocesora podaje korekcje dla wybranej grubości. Sprawdź je w sterowaniu przed GRAFICHECK i FORMALCHECK.

| Grubość półfabrykatu | Rough (zgrubne) | Dogładzanie 1 | Dogładzanie 2 | Dogładzanie 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Kontrola odstępu bezpieczeństwa zaokrągla sumę korekcji zgrubnej i promienia drutu w górę do następnej dziesiątej części milimetra. Dla tych czterech grubości daje to 0.4 mm na prostej ścianie. W ostrym narożu postprocesor osobno sprawdza dla danej grubości punkt zbiegu linii po korekcji. Inne grubości są odrzucane. Wymagają one własnych pomiarów na sterowaniu.

### Żądanie Ra 0.35 µm dla jednego stempla 20 mm

Dla jednego stempla o zamkniętym wielokątnym obrysie ze stali narzędziowej do pracy na zimno o grubości 20 mm można zażądać jakości **CCB035** zamiast CCB030. Dodaj zamontowany warunek maszyny o ID **AGIE_BERCO_RA035**, roli **rough**, średnicy drutu **0.25 mm** i szczelinie podglądu **0.005 mm**. W polu warunku operacji Wire Contour wybierz **AGIE_BERCO_RA035**. Plik projektu zachowuje ten wybór. Zadanie żąda **Ra 0.35**, **Te 1.50** i **Tkm 1.00**, z włączoną opcją prędkości (**Snelheid** na sterowaniu) i wyłączonymi dwiema pozostałymi opcjami. Zadanie nie uaktywnia żadnej technologii: po imporcie praca pokazuje **CCB035[0]**. Wszystkie pozostałe pliki zadania są takie same jak dla CCB030.

Na sterowaniu w trybie offline nagłówek TECCUT dla tego żądania pokazuje **TYPE:VS**, a TECCUT wstępnie wybiera technologię Ra 0.35 **`estbca25nsn060b035020`**. Identyfikuj technologię po tej nazwie. Liczba w pierwszej kolumnie TECCUT to odległość dopasowania, która zmienia się wraz z żądaniem; nie jest to numer wiersza. Po przypisaniu tej technologii praca ma **5 przejść** (przejście główne i cztery wykańczające) z następującymi korekcjami: **0.234, 0.189, 0.154, 0.139 i 0.129 mm**. Ostatnie przejście wykańczające biegnie w tym samym kierunku co przejście główne i kończy się na powierzchni zarysu. Jeśli nagłówek, wstępnie wybrana technologia, liczba przejść lub korekcje są inne, zatrzymaj się i nie rozpoczynaj cięcia. Ra to wartość żądana; powierzchnię można zmierzyć tylko po rzeczywistym cięciu.

CamCraft odrzuca AGIE_BERCO_RA035 dla innych grubości półfabrykatu, otworu matrycy, otwartego odcięcia, grupy stempli oraz okręgu lub kształtu bieżni z DXF. Żaden plik nie jest zapisywany. Do tych zadań użyj AGIE_QN2.

Uruchom `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` z zapisem do nowego katalogu `FINE20`.

### Żądanie Cobra Cut D 0.25 mm dla jednego stempla 40 mm

Dla jednego stempla o zamkniętym wielokątnym obrysie ze stali narzędziowej do pracy na zimno o grubości 40 mm można użyć drutu Cobra Cut D 0.25 mm. Dodaj zamontowany warunek maszyny o roli **rough**, średnicy drutu **0.25 mm** i szczelinie podglądu **0.005 mm**, a następnie wybierz go w polu warunku operacji Wire Contour. Każdy warunek żąda własnej nazwy jakości:

| Condition (warunek) | Jakość | Żądanie | Passes (przejścia) | Korekcje w mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, trzy opcje wyłączone | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, trzy opcje wyłączone | 3 | 0.245, 0.165, 0.140 |

Zarówno element, jak i praca ustawiają drut **Cobra Cut D 0.25**. Zadanie zachowuje oddzielenie 1 mm. CamCraft używa pierwszej korekcji danej jakości do kontroli odstępu bezpieczeństwa dla przejścia zgrubnego. Korekcje pochodzą z dwóch syntetycznych zadań offline. Są to wartości ruchu; powierzchnię można zmierzyć tylko na rzeczywistej części. Przed przypisaniem TECCUT sprawdź, czy sterowanie pokazuje Cobra Cut D 0.25, żądaną jakość i liczbę przejść. Jeśli którakolwiek z tych pozycji się różni, zatrzymaj się i nie rozpoczynaj cięcia.

CamCraft odrzuca AGIE_COBRA_RA030 i AGIE_COBRA_RA070 dla innych grubości półfabrykatu, otworu matrycy, otwartego odcięcia, grupy stempli oraz okręgu lub kształtu bieżni z DXF. Żaden plik nie jest zapisywany.

## Wypróbuj syntetyczny stempel

Z katalogu głównego projektu uruchom dostarczony skrypt za pomocą lokalnej kompilacji desktopowego CLI CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skrypt importuje oryginalny prostokątny stempel 40 × 20 × 20 mm, umieszcza go w półfabrykacie 80 × 60 × 20 mm i ustawia punkt nawlekania w X−30 Y0. Jego wywołanie postprocesora wybiera przejście oddzielające za pomocą `options: {separationLengthMm: 1.0}`. Góra półfabrykatu to w zadaniu Z0. Katalog `PUNCH40` zawiera zarys nominalny w `PUNCH40.ISO`, jego odniesienie importu w `PUNCH40.SBR` oraz element, punkt startowy i żądaną jakość w `PUNCH40.SBL`. Istniejące miejsca docelowe są odrzucane. Aby utworzyć kolejne zadanie, zmień w skrypcie nazwę wyjściową.

W przypadku ukośnego wejścia uruchom `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` z nowym miejscem docelowym `POLY20`. Ten pięciokątny stempel ma pochyłą ściankę wejściową o nachyleniu 3:4. Od jego otworu do nawlekania w X−20.5 Y6 dojście do X−12.5 Y0 biegnie prostopadle do środka tej ścianki.

Uruchom `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript`, aby uzyskać ściankę wejściową o nachyleniu 7:10. Zadanie `SLOPE20` zachowuje wiercony otwór w X−20.5 Y6. Jego prostopadłe wejście wypada między współrzędnymi ISO o pięciu miejscach po przecinku. CamCraft może przesunąć wejście maksymalnie o 0.00001 mm w stronę odpadu, zachowując najazd, miejsce na oddzielenie i odstęp bezpieczeństwa dla przejścia zgrubnego. Oba zadania otwierają się z zerową liczbą kroków erozji, tak jak zadanie prostokątne.

Uruchom `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript`, aby uzyskać wklęsły karb o szerokości 20 mm i głębokości 1 mm. Zadanie `NOTCH20` wchodzi w X−20 Y0 z otworu w X−30 Y0. Nominalny wierzchołek karbu znajduje się w X0 Y9. Zadanie otwiera się z zerową liczbą kroków erozji, tak jak pozostałe zadania.

Uruchom `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript`, aby uzyskać otwór matrycy. Skrypt wybiera całą górną krawędź płyty 60 × 60 × 20 mm w półfabrykacie 70 × 70 × 20 mm. Otwór o 38 bokach ma proste ścianki w X±12.5 i półkoliste końce złożone z płaskich segmentów. Zadanie `DIE20` wchodzi w ściankę w X−12.5 Y0 z otworu w X−5.5 Y0. Otwiera się z zerową liczbą kroków erozji. Jego skrypt zamocowania to zamocowanie dla stempla ze stroną matrycy.

## Grupowanie przytrzymanych stempli

Użyj jednego zamocowania z półfabrykatem 20 mm i od dwóch do dziewięciu kompletnych wymodelowanych stempli. Utwórz **Wire Contour** dla każdego stempla. Dla wszystkich wybierz model stempla, stronę drutu **Punch** oraz to samo narzędzie drutowe i warunek **AGIE_QN2**. Każdej operacji nadaj własny otwór do nawlekania i potwierdź przytrzymanie osobno dla każdego stempla. Każdy model musi być stemplem jednej operacji. Inny model, umieszczony rysunek, otwór matrycy, otwarte odcięcie lub dziesiąta operacja są odrzucane.

Zachowaj wolny pas wzdłuż X lub Y między pełnymi obszarami cięcia każdej pary stempli, także dwóch stempli, które nie sąsiadują ze sobą w programie. Obszar każdego stempla obejmuje bryłę, otwór do nawlekania, najazd 3 mm, najdalszy narożnik przejścia zgrubnego z wiersza 20 mm i promień drutu 0.125 mm. CamCraft odrzuca zadanie, gdy dwa obszary nie są rozdzielone, a komunikat podaje nazwy obu prac. Ta kontrola może odrzucić niektóre bezpieczne układy zagnieżdżone lub ukośne.

Wybierz nową nazwę zadania złożoną z maksymalnie siedmiu liter i cyfr. Postprocesor dodaje do nazwy jedną cyfrę dla każdego obiektu ISO, na przykład `PAIR201.ISO` i `PAIR202.ISO`. Jeden plik SBR zawiera listę wszystkich obiektów ISO, a jeden plik SBL ma jedną grupę z pracami `CUT1`, `CUT2` i tak dalej w kolejności programu. Wszystkie prace używają początku układu półfabrykatu i jednej żądanej jakości. Każda praca otwiera się z zerową liczbą kroków erozji. Przypisz TECCUT do każdej pracy. W podglądzie sterowania sprawdź kolejność przejść po profilu i przejść oddzielających oraz otwór do nawlekania każdej pracy. Sterowanie może ukończyć przejścia po profilu wszystkich stempli, zanim rozpocznie ich przejścia oddzielające.

Uruchom oryginalny przykład z katalogu głównego repozytorium:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Lewy prostokątny stempel zaczyna się w X-30 Y0. Prawy pięcioboczny stempel zaczyna się w X1 Y0. Skopiuj razem wszystkie cztery pliki z katalogu `PAIR20`.

Przykład z trzema stemplami zapisuje zadanie `TRIO20` złożone z pięciu plików. Przykład z siatką rozmieszcza dziewięć prostokątnych stempli z podziałką 32 mm na półfabrykacie 120 × 100 × 20 mm i zapisuje jedenaście plików w katalogu `NINE20`. Każdy stempel zaczyna się 13 mm na lewo od swojego środka.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocesowanie prostego otwartego odcięcia

Użyj stali narzędziowej do pracy na zimno o grubości 20 mm, drutu Berco Cut 0.25 mm i AGIE_QN2. Wymodeluj pozostającą bryłę jako jeden graniastosłup o pełnej wysokości. Wybierz prostą krawędź ścianki, równoległą do X lub Y, która sięga przeciwległych ścianek prostokątnego półfabrykatu. W **Geometry** wybierz **Left** lub **Right** tak, aby przy przechodzeniu wybranego łańcucha szczelina cięcia leżała po stronie odpadu. Odznacz **Start hole stated**. Postprocesor AgieVision przedłuża każdy koniec nominalnego przejścia o 4 mm poza materiał, w powietrze. Na każdym końcu używa osobnego prostopadłego dojścia.

Zamocuj niezależnie oba powstające kawałki. Utrzymuj dociski z dala od całego toru drutu, odcinków przedłużających 4 mm i obu dojść 3 mm. Przejście zgrubne całkowicie oddziela odcinany kawałek przed trzema kolejnymi przejściami wykańczającymi. Sam chwytak, bez docisków, nie wystarcza: odcinany kawałek może się wtedy poruszyć. Wyśrodkuj półfabrykat względem punktów środkowych zainstalowanych skoków osi X i Y. W **Passes** potwierdź **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. Postprocesor sprawdza odcinki przedłużające w powietrzu, punkty dojścia, początek układu przedmiotu i obwiednię drutu względem wyśrodkowanego zakresu przesuwu 350 × 250 mm. Używa korekcji przejścia zgrubnego z wiersza 20 mm (0.245 mm) powiększonej o promień drutu 0.125 mm. Użyj odstępu bezpieczeństwa wybiegu nie większego niż 3.6 mm.

Wybierz **Agie Wire EDM (AgieVision)**, ustaw **Separation cut length (mm)** na zero i wybierz nowy katalog wyjściowy. W kolejnych przejściach sterowanie zmienia na przemian kierunek ruchu w poprzek części. Po TECCUT cztery przejścia z wiersza 20 mm mają korekcje 0.245, 0.155, 0.140 i 0.134 mm w stronę odpadu. Przed obróbką obejrzyj wynik kontroli formalnej i wykreślone cztery przejścia tnące.

Uruchom jeden z dwóch oryginalnych przykładów z katalogu głównego repozytorium:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Przykłady wybierają przeciwległe strony syntetycznego półfabrykatu 80 × 60 × 20 mm. Każdy zapisuje jedno zadanie AgieVision o nazwie `LOWER20` lub `UPPER20`. Każde zadanie otwiera się z zerową liczbą kroków erozji i bez przejścia oddzielającego. Lewe zadanie ma stronę `c_left`, a prawe zadanie ma `c_right`. Punkt wejścia `stp1` i punkt wyjścia `stp2` leżą 4 mm poza przeciwległymi ściankami półfabrykatu i 3 mm od linii po stronie odpadu. Przed kontrolą formalną przypisz na sterowaniu pasujący wiersz TECCUT.

## Stempel z okręgu lub kształtu bieżni z DXF

Utwórz półfabrykat w postaci prostopadłościanu o grubości 20 mm, zaimportuj jeden profil DXF i umieść go na górnej powierzchni półfabrykatu. Utwórz pionowy stempel **Wire Contour** z przytrzymaniem odcinanego elementu. W **Geometry** wybierz zamknięty łańcuch konturu stempla. Łańcuchem musi być jeden element DXF `CIRCLE` albo kształt bieżni złożony z dwóch linii prostych i dwóch stycznych, półkolistych elementów `ARC` o tym samym promieniu. Boki proste muszą mieć co najmniej 6 mm długości. Pozostała geometria rysunku nie może kolidować z przejściem.

Generator i prawa ruchu drutu używają wielokąta, który obejmuje każdy rzeczywisty łuk z dokładnością do 0.000025 mm. Obiekt ISO dla AgieVision zawiera łuki nominalne: bloki `G03` z dokładnymi środkami łuków jako przyrostowymi wartościami `I` i `J`. Sterowanie stosuje własną korekcję drutu. Skrypt zamocowania jest taki jak dla modelowanego stempla.

Zadanie AgieVision ma następujące ograniczenia:

- Kształt bieżni ma boki proste równoległe do X lub Y. Umieść otwór do nawlekania drutu co najmniej 3 mm na zewnątrz boku prostego, tak aby po każdej stronie prostopadłego wejścia było co najmniej 3 mm tego boku.
- Okrąg ma promień od 6 do 15 mm. Umieść otwór do nawlekania drutu na poziomym lub pionowym promieniu, co najmniej 3 mm poza okręgiem. Obiekt ISO zaczyna się w tym punkcie okręgu i ma dwa półokręgi. Sterowanie wykonuje oddzielenie o długości 1 mm wzdłuż okręgu.
- Środki, promień i końce łuków muszą leżeć na siatce ISO o pięciu miejscach dziesiętnych.
- Półfabrykat musi wystawać co najmniej 0.4 mm poza każde ekstremum łuku, a cały otwór musi znajdować się wewnątrz półfabrykatu. Reszta rysunku musi pozostać poza tym samym obszarem.

Otwory matryc z łukami, inne wysokości półfabrykatu i grupy są odrzucane. Uruchom oryginalne przykłady z katalogu głównego repozytorium, każdy z nowym miejscem docelowym:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Zadanie `RACE20` ma kształt bieżni R10, przesunięty i obrócony o 90 stopni, ze środkami zaokrągleń końcowych w X−6 Y1 i X10 Y1. Zadanie `CIRCLE20` ma okrąg R10 z otworem w X−17 Y0. Zadanie `NORTH15` ma okrąg R15 z otworem w X0 Y22.

## Stempel z wypukłej pętli DXF złożonej ze stycznych linii i łuków

Stemplem może być także zamknięty łańcuch DXF elementów `LINE` i `ARC`, który nie jest okręgiem ani kształtem bieżni. Wybierz łańcuch tak jak dla kształtu bieżni. Obowiązują następujące warunki:

- Każde połączenie musi być styczne, a pętla musi być wypukła: każdy łuk skręca wokół stempla przeciwnie do ruchu wskazówek zegara, o nie więcej niż 180 stopni. Łuki mogą mieć różne promienie od 0.5 do 20 mm.
- Pętla ma co najmniej jeden bok prosty i najwyżej 128 segmentów.
- Co najmniej jeden bok prosty jest równoległy do X lub Y. Umieść otwór do nawlekania drutu co najmniej 3 mm na zewnątrz tego boku, tak aby po każdej stronie prostopadłego wejścia było co najmniej 3 mm tego boku. Pozostałe boki mogą być ukośne.
- Wszystkie połączenia i środki łuków muszą leżeć na siatce ISO o pięciu miejscach dziesiętnych. Postprocesor sprawdza w jednostkach siatki dokładny kwadrat promienia na obu końcach każdego łuku oraz kierunek styczny w każdym połączeniu.
- Półfabrykat musi wystawać co najmniej 0.4 mm poza każde ekstremum pętli, a cały otwór musi znajdować się wewnątrz półfabrykatu. Reszta rysunku musi pozostać poza tym samym obszarem.

Generator i prawa ruchu drutu używają wielokąta o maksymalnej liczbie wierzchołków 2,048 (dwa tysiące czterdzieści osiem), który obejmuje każdy rzeczywisty łuk z dokładnością do 0.000025 mm. Obiekt ISO dla AgieVision zachowuje każdy nominalny punkt końcowy i środek łuku. Sterowanie stosuje własną korekcję drutu do każdego łuku i każdego odcinka prostego.

Uruchom oryginalne przykłady z katalogu głównego repozytorium, każdy z nowym miejscem docelowym:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Zadanie `ROUND20` ma cztery łuki narożne o naprzemiennych promieniach 6 i 4 mm oraz otwór w X0 Y−21. Zadanie `THREEARC` ma trzy łuki R5 o kątach rozwarcia około 143.13, 126.87 i 90 stopni, ukośny bok prosty oraz otwór w X12 Y−12.

## Otwór matrycy z łańcucha DXF złożonego z linii i łuków

Zamknięty łańcuch DXF elementów `LINE` i `ARC` może być jednym otworem matrycy w płycie o grubości 20 mm. Otwór może mieć wcięcia: części płyty mogą wchodzić w jego obszar. Ustaw stronę drutu na **Die**, wybierz łańcuch tak jak dla stempla, umieść otwór do nawlekania drutu wewnątrz otworu matrycy i ustaw **Freed piece captured**. Obowiązują następujące warunki:

- Każdy łuk łączy się stycznie z sąsiednimi elementami. Tylko dwie proste ścianki mogą spotykać się w ostrym narożniku.
- Ostry narożnik w miejscu, w którym płyta wchodzi w obszar otworu, jest akceptowany: sterowanie prowadzi drut dookoła niego. Ostry narożnik wewnętrzny płyty jest niedopuszczalny, jeśli korekcja przejścia zgrubnego (0.245 mm) pozostawia w wierzchołku więcej niż 0.002 mm. Zastosuj tam zaokrąglenie.
- Łuk skręcający przeciwnie do ruchu wskazówek zegara w otworze obieganym przeciwnie do ruchu wskazówek zegara (wewnętrzne zaokrąglenie płyty) musi mieć promień większy niż korekcja przejścia zgrubnego, 0.245 mm. Sterowanie nie odrzuca mniejszego łuku: pomija ten łuk w każdym przejściu o większej korekcji i wycina ostry narożnik. CamCraft go odrzuca. Wszystkie łuki mają promienie od 0.5 do 20 mm.
- Ścianki, które ze sobą nie sąsiadują, pozostają oddalone o więcej niż dwie korekcje przejścia zgrubnego plus najdłuższy narożnik zgrubny, czyli około 1 do 1.2 mm.
- Co najmniej jedna prosta ścianka jest równoległa do X lub Y. Umieść otwór do nawlekania drutu wewnątrz otworu matrycy, co najmniej 3 mm od tej ścianki, tak aby po każdej stronie prostopadłego wejścia było co najmniej 3 mm ścianki. Cały otwór 2 mm jest oddalony o więcej niż 1 mm od każdej ścianki, a prostoliniowy najazd pozostaje w odległości większej niż 0.4 mm od każdej innej ścianki. CamCraft wykonuje wejście na najbliższej takiej ściance.
- Wszystkie połączenia i środki łuków muszą leżeć na siatce ISO o pięciu miejscach dziesiętnych, z równymi kwadratami promieni na obu końcach każdego łuku. Sterowanie przesuwa środek łuku, którego promienie różnią się nieznacznie, a gdy różnią się bardziej, nie rysuje żadnego toru.
- Pozostaw co najmniej 0.4 mm płyty między każdą ścianką i każdym ekstremum łuku otworu a krawędzią półfabrykatu. Pozostała geometria rysunku nie może dotykać otworu ani wchodzić w jego obszar.

Obiekt ISO zawiera nominalny otwór zapisany przeciwnie do ruchu wskazówek zegara od wejścia, z blokami `G01`, `G02` i `G03` oraz przyrostowymi środkami `I`/`J`. Skrypt zamocowania to zamocowanie dla matrycy (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Zadanie `REENT20` ma narożniki R2, ząb z dwoma ostrymi wierzchołkami na prawej ściance, występ z zaokrąglonym końcem R4 na górnej ściance oraz otwór w X0 Y−7. Na kopii oprogramowania sterowania działającej offline zadanie zaimportowało się z zerową liczbą kroków, przyjęło wiersz TECCUT dla 20 mm i przeszło FORMALCHECK. Wykres pokazał przejście zgrubne wewnątrz otworu, współśrodkowy łuk dla każdego zaokrąglenia, łukowe obejście każdego wierzchołka zęba oraz oddzielenie 1 mm przed wejściem.

## Otwieranie zadania w sterowaniu Agie Control

Przechowuj razem wszystkie pliki z katalogu zadania. Grupa stempli ma po jednym obiekcie ISO dla każdej pracy: zaimportuj każdy z nich. W menedżerze plików sterowania otwórz **Imp/exp** i zaimportuj obiekt ISO do **ISO Sys**. Następnie zaimportuj SBL do **SBL Sys**, pozostawiając pasujący plik SBR obok SBL. Na liście przedmiotów obrabianych wybierz **New workpiece → Script Files**, zaznacz zaimportowany plik SBL i potwierdź przyciskiem **OK**.

Wybierz nowo utworzony detal. Po ponownym imporcie wcześniejszy detal może zachować swoje kroki obróbki. Porównaj geometrię ISO i otwór do nawlekania drutu nowej pracy z zamocowaniem. Sprawdź, czy nowa praca pokazuje **[0]**. Na tym etapie **FORMALCHECK** powinien zgłosić niezdefiniowaną technologię.

1. Otwórz **Work Details** w nowej pracy. Zweryfikuj stal **0001**, drut **Berco Cut 0.25**, wybraną wysokość półfabrykatu (**15**, **20**, **40** lub **80 mm** dla stempla, **20 mm** dla matrycy) oraz obowiązującą jakość pracy. Żądane wartości **CCB030** to **Ra 0.30**, **Te 1.50** i **Tkm 1.00**, przy trzech opcjach wyłączonych. Dla **CCB035** żądane Ra wynosi **0.35**, a opcja prędkości jest włączona. Sprawdź dwie opcje wyświetlane przez sterowanie. Jakość o tej samej nazwie zapisana na stałe w sterowaniu może zawierać inne wartości.
2. Jeśli któraś z widocznych wartości się różni, użyj **Quality → Define** w tej pracy, aby wybrać żądane wartości. Przed kontynuowaniem potwierdź obowiązujące ustawienia.
3. Otwórz **Technology**, wybierz **TECCUT** i kliknij **Assign** w odpowiednim wierszu. Sprawdź wygenerowane kroki. Korekcje zgrubna i wykańczające muszą być zgodne z wierszem dla wybranej grubości półfabrykatu w tabeli [Korekcje QN2 według grubości półfabrykatu](#qn2-offsets-by-stock-thickness), w tej kolejności. Przegląd postprocesora podaje te same cztery korekcje. Dla **CCB035** sprawdź zamiast tego nazwę technologii i pięć korekcji w punkcie **Żądanie Ra 0.35 µm dla jednego stempla 20 mm**. Płyta matrycowa i otwarte odcięcie mają zawsze grubość 20 mm, więc używają wiersza 20 mm. Dla półfabrykatu 20 mm korekcje wynoszą **0.245, 0.155, 0.140 i 0.134 mm**.
4. Uruchom **FORMALCHECK**. Przejrzyj błędy i ostrzeżenia. Zapisz element i uruchom **GRAFICHECK**. Sprawdź ustawioną na maszynie bazę XY i przesuw osi, dojście od otworu oraz korekcję: na zewnątrz stempla, do wewnątrz otworu matrycy. Zweryfikuj 1 mm odcinek rozdzielający, kolejność przejść wygładzających i podparcie na czas uwolnienia stempla lub odpadu. CamCraft nie zadaje ręcznej pauzy przed przejściem odcinającym.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=pl&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=pl&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).

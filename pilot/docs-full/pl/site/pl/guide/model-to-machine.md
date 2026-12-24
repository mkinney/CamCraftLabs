+++
title = "Od modelu do maszyny"
description = "Jak część przechodzi od modelu 3D do pracującej maszyny: CAD, CAM, postprocesor, sterowanie i maszyna oraz gdzie w tym wszystkim jest miejsce pliku maszyny (.mch) i postprocesora (.cps)."
weight = 0
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona odpowiada na pytania, które nowi użytkownicy zadają najpierw. Czym jest postprocesor? Czym różni się od pliku maszyny? Który postprocesor pasuje do mojego sterowania? Który plik mam przenieść z programu CAD? Gdzie w tym wszystkim jest miejsce druku 3D? Każda sekcja zawiera odnośnik do strony ze szczegółami.

<a id="the-five-steps"></a>

## Pięć etapów

Część przechodzi przez pięć etapów. Każdy etap przekazuje jedną rzecz następnemu.

| Etap | Działanie | Przykłady | Przekazuje dalej |
|---|---|---|---|
| 1. **CAD** | Rysuje kształt. Nie wie nic o narzędziach ani maszynach. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Ustawia półfabrykat, mocowanie przedmiotu, narzędzia i operacje. Generuje ścieżkę narzędzia, a następnie sprawdza ją pod kątem wcięć w część i kolizji. | CamCraft | Dane CL (wewnątrz projektu), zapisane jako `.cc` |
| 3. **Post** | Zamienia neutralną ścieżkę narzędzia na dialekt kodu G jednego sterowania: słowa, format liczb, nagłówek, wymiana narzędzia, chłodziwo. | Postprocesory `.cps` dostarczane z CamCraft | Kod G (`.nc` i inne rozszerzenia) |
| 4. **Sterowanie** | Czyta kod G wiersz po wierszu i napędza silniki. Każda marka mówi własnym dialektem i odrzuca to, czego nie zna. | PathPilot, Mach3 i Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Wykonywany program wraz z przesunięciami punktu zerowego i korekcjami narzędzi operatora |
| 5. **Machine** | Osie, wrzeciono lub drut, zmieniacz narzędzi, stół z osią obrotową. Jej rozmiar i limity decydują o tym, co jest możliwe. | Tormach, Sienci AltMill, Haas | Wióry (lub iskry) |

CamCraft obejmuje etapy 2 i 3. Program CAD obejmuje etap 1. Etapy 4 i 5 należą do warsztatu: sterowanie jest dostarczane razem z maszyną.

Postprocesor jest tłumaczem i niczym więcej. Jeśli ścieżka narzędzia jest błędna, postprocesor wiernie zapisze błędny kod. Dlatego CamCraft sprawdza program przed przetworzeniem go postprocesorem. Zobacz [Przetwarzanie postprocesorem](@/guide/check-and-post/posting.md) oraz [Postprocesor i osobliwości maszyn](@/guide/fundamentals/post-and-machine.md).

## Programowanie konwersacyjne: droga na skróty przy maszynie

**Programowanie konwersacyjne** pomija etapy od 1 do 3. Na sterowaniu operator wypełnia formularz prostego zadania (frezowanie planowe bloku, prostokątna kieszeń, wiercenie otworów na okręgu, nacięcie gwintu), a sterowanie samo zapisuje kod G. Nie ma modelu CAD, nie ma CAM ani postprocesora.

- **Sprawdza się przy:** szybkich pojedynczych sztukach i prostych kształtach. Przy maszynie idzie to szybko i nie jest potrzebny komputer.
- **Zamiast tego użyj CAD i CAM przy:** prawdziwych kształtach 3D, wielu operacjach, częściach powtarzalnych i wszystkim, co przed obróbką chcesz zasymulować i sprawdzić pod kątem wcięć w część.

Przykłady sterowań konwersacyjnych to PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS oraz część konwersacyjna sterowania wycinarki drutowej Sodick. Wiele warsztatów korzysta z obu metod: z programowania konwersacyjnego do szybkich prac, a z CAM do pozostałych. CamCraft nie zastępuje sterowania konwersacyjnego.

## Rodzaje maszyn CNC

Pięć etapów jest takich samych dla każdego rodzaju maszyny. Zmienia się sposób, w jaki maszyna usuwa materiał, a więc i to, jakich operacji, pliku maszyny i postprocesora potrzebujesz. [Typy maszyn](@/guide/check-and-post/machines.md) wymienia, na co pozwala każdy rodzaj.

| Typ | Usuwa materiał za pomocą | Przykładowe maszyny | W CamCraft |
|---|---|---|---|
| Frezarka (3-osiowa) | obracającego się frezu, część nieruchoma | Tormach 770MX i 1100MX, Haas VF-2, Makera Carvera, frezarki z LinuxCNC | Tak |
| Frezarka z 4. lub 5. osią | frezu oraz stołu z osią obrotową lub uchylnej głowicy | Tormach z microARC 4 | Tak: 3+1, 4 osie i 5 osi (zobacz [Obróbka wieloosiowa](@/guide/multi-axis/_index.md)) |
| Ploter frezujący | szybkiego wrzeciona nad dużym płaskim stołem | Sienci AltMill, Tormach 24R | Tak |
| Tokarka | nieruchomego narzędzia, część się obraca | Tormach 8L, 15L, 15LX | Tak: toczenie (zobacz [Toczenie](@/guide/operations/operations-turning.md)) |
| Plazma | łuku elektrycznego przez blachę | Tormach 1300PL | Tak (zobacz [Plazma](@/guide/operations/operations-plasma.md)) |
| Waterjet (wycinarka wodna) | strumienia wody pod wysokim ciśnieniem ze ścierniwem | Pliki maszyn do cięcia strumieniem wody, które piszesz samodzielnie | Operacja profilu Waterjet Profile i postprocesor `waterjet-iso.cps`. Żaden plik maszyny do cięcia strumieniem wody nie jest dostarczany. Zobacz [Cięcie strumieniem wody](@/guide/operations/operations-waterjet.md). |
| Elektroerozja drutowa (Wire EDM) | iskier z cienkiego drutu, część w wodzie | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Tak: zarys drutem (Wire Contour). Postprocesory do cięcia drutem są wymienione w [Przetwarzanie postprocesorem](@/guide/check-and-post/posting.md#post-processors). Zobacz [EDM](@/guide/operations/operations-edm.md). |
| Elektroerozja wgłębna (Sinker EDM) | iskier z kształtowej elektrody | Dowolna drążarka wgłębna ze słowami w stylu ISO | Ogólny szablon `sinker-edm.mch` i postprocesor `sinker-iso.cps`. Jego kody EDM uzupełniasz samodzielnie. |

## Druk 3D to inna droga

Aby **wydrukować** część zamiast ją wycinać, stosuje się łańcuch **CAD, następnie STL (lub 3MF), następnie slicer, następnie drukarka**. Slicer tnie model na warstwy i zapisuje kod G dla drukarki. Jest to **poza zakresem CamCraft**. CamCraft tworzy ścieżki narzędzia do obróbki skrawaniem i cięcia, a nie warstwy do druku.

- **Slicery o otwartym kodzie źródłowym:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Slicery komercyjne:** Simplify3D. Do drukarek żywicznych: Lychee Slicer i Chitubox.

Większość producentów drukarek wskazuje jeden z nich. Użyj tego, który ma profil dla Twojej drukarki.

<a id="design-files-native-and-neutral"></a>

## Pliki projektowe: natywne i neutralne

Każdy program CAD zapisuje własny plik **natywny**. Zawiera on pełną historię operacji modelowania (szkice, wyciągnięcia i zaokrąglenia, które nadal można edytować). Plik **neutralny**, taki jak STEP, zawiera tylko kształt końcowy, więc może go odczytać dowolny program.

| Plik | Pochodzenie | Typ | Czy otwiera się w CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natywny | Tak, bezpośrednio |
| `.step`, `.stp` | Dowolny program CAD (eksport) | Neutralny, tylko kształt | Tak, bezpośrednio |
| `.f3d` | Fusion | Natywny | Nie. CamCraft odrzuca go, podając jego nazwę. Wyeksportuj STEP lub przekonwertuj go za pomocą Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Natywny | Nie. Wyeksportuj STEP lub przekonwertuj go za pomocą Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natywny | Nie. Wyeksportuj STEP lub przekonwertuj go za pomocą Dutchman. |
| `.stl`, `.obj` | Druk 3D, skany | Tylko trójkąty | Tak, ale nie ma prawdziwych krzywych ani ścian. Zobacz [Pierwsze uruchomienie](@/guide/getting-started/first-run.md). |
| `.dxf` | Rysunki 2D | Profile 2D | Tak, jako profil na półfabrykacie. Zobacz [Umieszczanie profilu DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logo, szyldy | Grafika wektorowa 2D | Tak, jako profil na półfabrykacie, przez polecenia `import_svg` w MCP i w skryptach. W oknie aplikacji na komputer nie ma jeszcze pozycji menu dla SVG. |

Z cudzego programu CAD prowadzą dwie drogi:

- **Eksport STEP.** Zachowuje tylko kształt i działa wszędzie.
- **Konwersja za pomocą Dutchman.** Zachowuje edytowalną historię w SolidCraft.

**Dutchman** to osobny konwerter natywnych plików CAD na projekty SolidCraft. Odczytuje natywne pliki z kilku programów CAD i zapisuje projekt SolidCraft (`.sc`). Zachowuje edytowalne operacje tam, gdzie da się je odwzorować, a tam, gdzie się nie da, zachowuje ostateczny kształt. Następnie w SolidCraft edytuje się projekt, a CamCraft obrabia go. Dutchman jest na wczesnym etapie rozwoju: sprawdź w wyniku, co zostało przeniesione. Nie jest częścią CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Co obejmuje które etapy

| Pakiet | CAD | CAM | Postprocesor | Sterowanie | Maszyna | Uwaga |
|---|---|---|---|---|---|---|
| SolidCraft i CamCraft | Tak | Tak | Tak | | | Dwie aplikacje. CamCraft otwiera bezpośrednio pliki `.sc` i STEP i ma własne postprocesory w zestawie. |
| Fusion | Tak | Tak | Tak | | | Jedna aplikacja do projektowania, CAM i postprocesorów. |
| SolidWorks i dodatek CAM | Tak | Tak | Tak | | | CAD z SolidWorks. CAM i postprocesory z dodatku. |
| Tormach i PathPilot | | | | Tak | Tak | Sterowanie dostarcza producent maszyny. PathPilot bazuje na LinuxCNC. |
| Mach3 lub Mach4 | | | | Tak | | Program do sterowania z komputera PC, dla wielu maszyn hobbystycznych i modernizowanych. Wymaga płyty sterowania ruchem. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Plik maszyny i postprocesor: na jakie pytanie odpowiada każdy z nich

Oba pliki opisują stronę maszyny, ale dla różnych odbiorców. **Plik maszyny** jest dla CamCraft. **Postprocesor** jest dla sterowania.

**Plik maszyny (`.mch`): „Co ta maszyna fizycznie potrafi?”**

- Przesuwy i limity osi (X, Y, Z, osie obrotowe A i B, osie drutu U i V).
- Kinematyka: gdzie znajduje się oś obrotowa i w którą stronę się obraca.
- Zakres prędkości obrotowej i moc wrzeciona oraz limity posuwu.
- Pojemność zmieniacza narzędzi.
- W przypadku EDM drutowego: jej kody EDM i dane drutu.
- Który postprocesor CamCraft proponuje dla tej maszyny, jeśli plik go podaje.

CamCraft używa go do planowania i sprawdzania. Odrzuca tor, którego maszyna nie może osiągnąć. **Show work envelope** rysuje w widoku zakres przesuwu maszyny jako kontur. Przykładem jest `assets/machines/tormach-770mx-microarc4.mch`. Zobacz [Typy maszyn](@/guide/check-and-post/machines.md).

**Postprocesor (`.cps`): „Jak to sterowanie chce mieć to zapisane?”**

- Słowa G, M i T oraz to, które z nich sterowanie akceptuje.
- Format liczb (separator dziesiętny, cyfry, cale lub mm).
- Nagłówek programu, wymiana narzędzia, chłodziwo i koniec programu.
- Łuki (I/J lub R), cykle stałe i przesunięcia punktu zerowego.
- Szczegóły dialektu, na przykład Heidenhain Klartext a DIN/ISO.

Przykładem jest `assets/posts/tormach.cps`. Zobacz [Generowanie kodu postprocesorem](@/guide/check-and-post/posting.md#post-processors).

Jeden postprocesor może obsługiwać wiele maszyn. Na przykład kilka plików maszyn korzysta z tego samego postprocesora Tormach PathPilot. Dana maszyna potrzebuje postprocesora zgodnego z językiem jej sterowania. Sam plik maszyny nie oznacza, że istnieje pasujący postprocesor.

## Narzędzia: trzecia rzecz, której potrzebuje postprocesor

Oprócz części i maszyny CAM potrzebuje Twoich **narzędzi skrawających**: średnicy, liczby ostrzy, promienia naroża, długości i oprawki. Sterowanie ma własną **tabelę narzędzi**: numery gniazd oraz zmierzone przez siebie długości i średnice. Obie strony łączy **numer** narzędzia. Postprocesor zapisuje `T5 M6`, a sterowanie wyszukuje narzędzie 5.

| W CamCraft | Import i eksport |
|---|---|
| Wbudowany **katalog** popularnych narzędzi do wyboru | `.camtools`: własna biblioteka CamCraft, z oprawkami |
| Twoja **biblioteka**: zapisuj narzędzia i używaj ich ponownie w różnych projektach | `.csv`: tabela narzędzi Tormach PathPilot |
| **Oprawki**: wybierz z biblioteki oprawek lub narysuj profil oprawki | `.TCM`: biblioteka narzędzi Hurco WinMax |
| **Numery narzędzi**, które ustawiasz zgodnie z gniazdami w swojej maszynie | |

Import tabeli ze sterowania przenosi też jej numery narzędzi, dzięki czemu wygenerowane programy wywołują właściwe narzędzia. Kroki, tryby importu i ograniczenia opisuje strona [Narzędzia i biblioteki narzędzi](@/guide/set-up/tools.md).

## Co wchodzi do CamCraft i co z niego wychodzi

| | Import | Eksport |
|---|---|---|
| **Model części** | STEP, `.sc`, STL, OBJ | Pozostaje w projekcie |
| **Profile** | DXF, SVG | Pozostaje w projekcie |
| **Tools** | `.camtools`, `.csv` PathPilot, `.TCM` Hurco, modele brył narzędzi | `.camtools`, `.csv` PathPilot, `.TCM` Hurco |
| **Machine** | Pliki maszyn `.mch` | Edytowane i zapisywane w projekcie |
| **Fixtures** | Modele imadeł i uchwytów obróbkowych. Zobacz [Mocowanie przedmiotu](@/guide/set-up/workholding.md). | |
| **Program** | | G-code z wybranego postprocesora oraz karty ustawcze |
| **Projekt** | `.cc` (starsze pliki: `.camproj`) | `.cc` (wszystko powyższe w jednym pliku; plik `.camproj` nadal się otwiera) |

## Pary maszyna i postprocesor

Te pliki maszyn i postprocesory są dostarczane z CamCraft. Plik maszyny to punkt wyjścia: porównaj jego przesuwy osi, narzędzia i odstęp bezpieczeństwa ze swoją maszyną. Pełna lista znajduje się na stronie [Generowanie kodu postprocesorem](@/guide/check-and-post/posting.md#post-processors).

| Maszyna | Sterowanie | Plik maszyny | Postprocesor | Stan |
|---|---|---|---|---|
| Tormach 770MX z microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | W zestawie |
| Plazma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | W zestawie |
| Sienci AltMill 2x4, 4x4 i 4x8 | grblHAL | `sienci-altmill-4x4.mch` i pozostałe dwa rozmiary | `grblhal.cps` | W zestawie |
| Frezarki Haas | Haas | `haas-vf2.mch` i inne | `haas.cps` | W zestawie |
| Frezarka ze sterowaniem Heidenhain | Heidenhain TNC (DIN/ISO) | Brak dedykowanego | `heidenhain.cps` | W zestawie |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | W zestawie |
| Frezarka z LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | W zestawie |
| Frezarka z Mach3 | Mach3 | Szablony z epoki Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | W zestawie. Wybierz postprocesor ręcznie i sprawdź zainstalowane sterowanie. |
| Frezarka z Mach4 | Mach4 | Brak dedykowanego | `mach4.cps` | W zestawie |
| EDM drutowa Sodick ALC400G | **Niepotwierdzone.** Postprocesor napisano dla Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | W zestawie. Wybierz postprocesor ręcznie. Nie potwierdzono, że sterowanie ALC400G jest zgodne z postprocesorem dla Mark 21. |
| EDM drutowa Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | W zestawie. Tylko milimetry. Przed cięciem zastąp przykładowe wartości technologiczne (warunki obróbki, wysokości prowadników) wartościami dla swojego sterowania. |
| EDM drutowa Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Wersja robocza, niezweryfikowana na sterowaniu. Wprowadź przesuwy osi i zastąp przykładowe warunki obróbki. Przed pierwszym przejściem przeczytaj `docs/user-guide/brother-hs70a-first-test.md`. |

## Który postprocesor wybrać?

1. **Ustal swoje sterowanie.** Poszukaj marki i modelu na ekranie startowym lub tabliczce znamionowej sterowania: na przykład Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL lub Sodick LN2W. Marka maszyny nie wystarczy: jeden model frezarki typu router może być dostarczany z różnymi sterowaniami.
2. **Użyj dokładnego dopasowania.** Jeśli CamCraft ma postprocesor dla tego sterowania, użyj go. Użyj pasującego pliku maszyny, jeśli taki istnieje.
3. **W przeciwnym razie wybierz najbliższy dialekt.** Większość frezarek w stylu Fanuc odczytuje kod z postprocesora Fanuc. LinuxCNC i PathPilot są blisko spokrewnione. Siemens i Heidenhain mają własne postprocesory.
4. **Najpierw puste przejście.** Przy pierwszym użyciu postprocesora wykonaj puste przejście w powietrzu (wrzeciono wyłączone, Z podniesione). Zanotuj każdą linię, którą sterowanie odrzuca lub przy której zgłasza ostrzeżenie.
5. **Nadal nic nie pasuje?** Zapytaj na [Discordzie CamCraft](https://discord.gg/bBWjkAgX5) lub otwórz zgłoszenie. Podaj model sterowania i jego komunikaty. Opisz, czego oczekuje sterowanie. Nie przesyłaj programów utworzonych przez inne oprogramowanie CAM.

<a id="at-the-machine"></a>

## Przy maszynie

Program jest napisany. Zanim zaczniesz skrawać metal, przy sterowaniu trzeba wykonać trzy rzeczy.

1. **Wczytaj program.** Użyj pamięci USB, udziału sieciowego lub DNC. Niektóre maszyny obsługują kartę SD. PathPilot, Mach4 i LinuxCNC otwierają plik bezpośrednio. Sterowania przemysłowe mogą wymagać numeru programu lub określonej nazwy pliku.
2. **Ustaw przesunięcie punktu zerowego i długości narzędzi.**
   - **Przesunięcie punktu zerowego** (`G54` i pozostałe) określa, gdzie znajduje się punkt zerowy części. Wyznacz go czujnikiem krawędziowym lub sondą impulsową.
   - **Długości narzędzi** ustala się przez dotknięcie lub mierzy przyrządem do pomiaru narzędzi, a następnie zapisuje w tabeli narzędzi sterowania pod każdym numerem narzędzia.
   - Karta ustawcza CamCraft podaje, jakiego punktu zerowego i jakich narzędzi oczekuje program. Zobacz [Karty ustawcze](@/guide/set-up/setups.md#setup-sheets).
3. **Sprawdź program na maszynie.** Wykonaj **puste przejście** nad częścią (przebieg próbny). Następnie uruchom program w trybie **blok po bloku**, ze zmniejszoną **korekcją posuwu** przy pierwszych ruchach, i trzymaj rękę blisko przycisku feed hold. Sprawdź pierwsze zagłębianie i każdą wymianę narzędzia, zanim pozwolisz programowi pracować. Zobacz [Sprawdzanie programu na maszynie](@/guide/fundamentals/proving-out.md).

## Jak możesz pomóc, aby CamCraft obsługiwał Twoją maszynę

Większość nowych maszyn i postprocesorów pojawia się dzięki właścicielom, którzy mówią nam, jak działa ich sterowanie. Sprawdzenia na prawdziwych maszynach to najlepsze dowody, jakie możemy uzyskać.

**Prosimy o przesłanie:**

- **Twoja maszyna i sterowanie:** marka, model, model sterowania i wersja oprogramowania, z ekranu startowego lub tabliczki znamionowej.
- **Instrukcje producenta:** instrukcje programowania lub obsługi oraz listy kodów G, M i T od producenta maszyny lub sterowania, jako PDF lub odnośnik.
- **Co akceptuje Twoje sterowanie**, własnymi słowami. Na przykład: „zgłasza alarm przy G21”, „przed gwintowaniem wymaga Z0”, „łuki wymagają R, a nie I/J”.
- **Dokładne treści komunikatów alarmowych** oraz linię, która wywołała każdy z nich.
- **Wyniki pustych przejść i przebiegów próbnych** programów CamCraft, które Ci przesyłamy.
- **Dane liczbowe Twojej maszyny:** przesuwy osi, zakres prędkości wrzeciona, pojemność zmieniacza narzędzi, układ osi obrotowych, wysokości prowadników.

**Prosimy nie przesyłać:**

- Programów utworzonych przez inne oprogramowanie CAM.
- Plików postprocesorów z innych produktów CAM.
- Zrzutów ekranu ani dokumentów innego oprogramowania CAM.
- Niczego, co jest objęte umową NDA, ani plików, których nie wolno Ci przekazywać dalej.

CamCraft powstaje metodą clean room. Może uczyć się z dokumentów producenta maszyny i z zachowania Twojej maszyny. Nigdy nie uczy się z kodu ani z wyników innego produktu CAM.

Prześlij to na [Discord CamCraft](https://discord.gg/bBWjkAgX5) lub otwórz zgłoszenie w [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Słowa, które usłyszysz

Te terminy znajdują się też w [słowniku](@/guide/reference/glossary.md).

| Termin | Znaczenie |
|---|---|
| **STEP** (`.step`, `.stp`) | Neutralny format modeli 3D, który odczytuje większość programów CAD i CAM. |
| **Plik natywny** (`.f3d`, `.sldprt`) | Własny plik programu CAD, z edytowalną historią operacji. |
| **Dutchman** | Konwerter natywnych plików CAD na projekty SolidCraft. |
| **`.sc`** | Plik projektu SolidCraft. CamCraft otwiera go bezpośrednio. |
| **Dane CL** | Cutter location (położenie narzędzia): neutralna lista pozycji narzędzia, którą CAM tworzy przed użyciem jakiegokolwiek postprocesora. |
| **G-code** | Tekstowy program wykonywany przez sterowanie, po jednym ruchu lub poleceniu w linii. |
| **Dialekt** | Odmiana G-code danego sterowania. Dwa sterowania mogą różnie rozumieć to samo słowo. |
| **Work offset** (`G54` i inne) | Położenie punktu zerowego części na stole maszyny, ustawiane przez operatora przy maszynie. |
| **Korekcja narzędzia** (`H`, `D`) | Zmierzona długość i promień narzędzia, zapisane w sterowaniu pod jego numerem narzędzia. |
| **Numer gniazda lub numer narzędzia** | Numer `T` wywoływany przez program. Musi odpowiadać narzędziu załadowanemu w to miejsce w maszynie. |
| **Praca blok po bloku** | Sterowanie wykonuje jeden wiersz, a potem czeka. To bezpieczny sposób przechodzenia krok po kroku przez nowy program. |
| **Przebieg na sucho lub puste przejście** | Uruchomienie programu bez skrawania, aby bezpiecznie wykryć alarmy i błędne ruchy. |

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

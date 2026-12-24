+++
title = "API postprocesora"
description = "Manifest .cps, funkcje wywoływane (hooks), rekordy, funkcje pomocnicze i sposób debugowania."
weight = 8
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Postprocesor CamCraft to zwykły plik JavaScript z rozszerzeniem `.cps`. Silnik wykonuje go jeden raz, a następnie wywołuje jego funkcje (hooks) dla każdego rekordu wejściowego. Nie ma importów, wywołań systemu plików ani połączeń ze sterowaniem. Korzystaj z tego opisu, aby przeanalizować postprocesor wczytany przez **Load post (.cps)**.

Ta strona opisuje własny format CamCraft. Jej źródła to `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` i `crates/post/src/post/`. Bieżące zachowanie określa kod.

## Manifest

Wartości manifestu ustawiaj na najwyższym poziomie, przed funkcjami wywoływanymi (hooks). Logiczne flagi możliwości muszą mieć wartość `true`. Ustaw flagę dopiero wtedy, gdy postprocesor implementuje dane zachowanie i zostało ono przetestowane. Deklaracja nie implementuje obsługi po stronie sterowania.

| Właściwość | Wartość i przeznaczenie |
|---|---|
| `description` | Czytelna dla człowieka nazwa postprocesora, używana także w odmowach. |
| `vendor` | Tekst z nazwą autora lub dostawcy. Nowe postprocesory projektu używają `"Camcraft"`. |
| `legal` | Tekst z informacją prawną lub o pochodzeniu. |
| `certificationLevel` | Opisowe metadane zgodności; nie certyfikują bezpieczeństwa maszyny. |
| `minimumRevision` | Opisowe metadane wersji; nie wybierają semantyki silnika. |
| `extension` | Rozszerzenie pliku wyjściowego, na przykład `"nc"`, dla nazw plików generowanych przez aplikację. Samodzielne CLI używa jawnie podanej ścieżki wyjściowej. |
| `setCodePage` | Przypisanie metadanych zgodności używane przez istniejące postprocesory; nie konfiguruje kodera wyjścia. |
| `capabilities` | Maska liczbowa: 1 oznacza frezowanie, 2 toczenie. Aplikacja używa jej do oceny, którym wrzecionem steruje postprocesor. |
| `serves` | Rodzaj maszyny jako ciąg znaków lub tablica: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Wbudowane postprocesory mają także tożsamość w rejestrze. |
| `programUnits` | Obsługiwane jednostki programu, zwykle `"mm inch"` lub `"mm"`. Żądanie calowe wymaga `inch`. |
| `endUnits` | Słowa jednostek, na przykład `"G20 G21"` lub `"G700 G710"`; `"note"` pozwala zamiast nich na uwagę. Wymagane dla opcji EndUnits. |
| `coolantModes` | Odczytuje `Coolant` i zapisuje kod chłodziwa wybrany dla maszyny. Bez tego żądania chłodzenia innego niż zalewowe są odrzucane. |
| `afterModes` | Implementuje `AfterOperation`, w tym żądane zatrzymania lub ruchy do pozycji bazowej oraz zatrzymania przy zmianie zamocowania. |
| `liveTooling` | Implementuje radialną obróbkę narzędziami napędzanymi z ustawianiem kątów C wrzeciona. |
| `partInSpindle` | Zapisuje na frezarce sekcję z częścią we wrzecionie: `G43 H` półfabrykatu, przesunięcie punktu zerowego stanowiska na stole i `M3` lub `M4`, bez wymiany narzędzia, z X jako promieniem. |
| `axisInversion` | Implementuje lustrzany strumień X/Y silnika, w tym zmiany łuków i korekcji. Wymagane także przy odwróceniach układu współrzędnych obrabianego przedmiotu (WCS). |
| `probeAxisInversion` | Implementuje zweryfikowane sondowanie na lustrzanych osiach maszyny. |
| `threadHands` | Odczytuje `SpindleDirection` i zapisuje kierunek obrotów wrzeciona wymagany dla kierunku gwintu. |
| `workOffsetIndex` | Otrzymuje `WorkOffset` jako numer liczony od 1. Bez tego korekcje punktu zerowego 1–6 są przekazywane jako `G54`–`G59`. |
| `workOffsetMax` | Najwyższy obsługiwany numer korekcji punktu zerowego; domyślnie 6. Prawidłowa deklaracja to liczba całkowita od 1 do 1000. |
| `failOnWarning` | `true` powoduje odrzucenie całego programu, jeśli silnik lub skrypt zgłosi ostrzeżenie. |
| `continuousThreading` | Implementuje zagłębienia z łamaniem wióra jako jeden zsynchronizowany łańcuch. Instrukcja sterowania musi potwierdzać obsługę synchronizacji przez kolejne bloki. |
| `taperThreading` | Odczytuje `TaperThread` oraz `Taper` gwintu (zmianę średnicy na jednostkę długości wzdłuż gwintu) i zapisuje gwint stożkowy słowami sterowania dla stożka (przejścia `G32 X Z F` lub słowo `R` cyklu `G76` w postprocesorze tokarki Fanuc). Bez tego gwint stożkowy jest odrzucany, nigdy nie jest generowany jako walcowy. |
| `rotariesBeforeTraverse` | `true` informuje, że skrypt obraca osie obrotowe do orientacji każdej sekcji na bezpiecznej wysokości Z przed pierwszym przejazdem X/Y. Sprawdzenie pierwszego przejazdu odczytuje wtedy obrabiany przedmiot w orientacji samej operacji. Bez tej deklaracji sprawdzenie uwzględnia każdą orientację, jaką może pozostawić poprzedni program. Własny skrypt użytkownika, który ją deklaruje, otrzymuje uwagę przy torze. |
| `uprightReturn` | `true` informuje, że na początku każdej sekcji następującej po sekcji pochylonej, przed jej pierwszym przejazdem X/Y, skrypt wykonuje powrót na bezpieczną wysokość i obraca osie obrotowe do punktu zerowego. Bez tej deklaracji silnik odrzuca, wymieniając ją z nazwy, sekcję, która zaczyna się bez podanego kąta po sekcji, która pozostawiła oś obrotową poza punktem zerowym. |
| `uprightReturnModel` | Nazwa modelu maszyny, dla którego obowiązuje `uprightReturn`, w przypadku skryptu, który zapisuje oś obrotową tylko dla jednego modelu maszyny, na przykład `"FluidNC 4-axis"`. Na każdej innej maszynie silnik traktuje skrypt tak, jakby nie deklarował `uprightReturn`. Bez tej właściwości deklaracja obowiązuje na każdej maszynie. |
| `traverseAtAxisTop` | `true` informuje, że w każdej sekcji skrypt wykonuje powrót w osi narzędzia do górnej granicy jej przesuwu, zatrzymuje się, aby operator sprawdził wysokość wierzchołka narzędzia i tor X/Y, wykonuje pierwszy przejazd X/Y na tej górnej wysokości, a następnie schodzi do zaprogramowanego początku w kolumnie punktu startowego. Sprawdzenie pierwszego przejazdu podczas postprocesingu odczytuje wtedy wysokość odstępu bezpieczeństwa tylko względem górnej powierzchni półfabrykatu i względem uchwytów w tej kolumnie. Bez tej deklaracji sprawdzenie odczytuje wysokość odstępu bezpieczeństwa względem każdego uchwytu w zamocowaniu. Ta deklaracja jest przyjmowana tylko w postprocesorze dostarczanym z CamCraft: własny skrypt użytkownika jest odczytywany bez niej. Ustawia ją postprocesor Heidenhain Klartext. |
| `manualToolChange` | Lista trybów ręcznej wymiany narzędzia, dla których skrypt zapisuje zatrzymanie, aby operator mógł sprawdzić każdą wymianę narzędzia, na przykład `["manual-retract-top"]`. Są to tryby z `tooling.tool_change` maszyny: `manual` i `manual-retract-top`. Jeśli maszyna podaje tryb ręczny, którego skrypt nie wymienia, silnik odmawia, wymieniając ten tryb z nazwy wraz z postprocesorem i maszyną, zanim uruchomi jakąkolwiek funkcję (hook). Skrypt, który wymienia dany tryb, może także odmówić dla każdej maszyny, na której nie sprawdzono jego sekwencji zatrzymania, ponieważ powrót i zatrzymanie zależą od parametrów maszyny. |
| `trunnionInverseKinematics` | `true` informuje, że skrypt generuje jednoczesną sekcję 5-osiową na maszynie z dwiema osiami AC w stole bez RTCP (`controller.rtcp: false`). Silnik przelicza każdy blok na maszynowe `X Y Z A C` (B wynosi 0) i każdemu blokowi z posuwem nadaje posuw w odwrotności czasu jako `InverseTimeFeed` (min^-1, dla G93; null dla szybkiego ruchu i dla pierwszego bloku pozycjonującego). `FeedRate` pozostaje w mm/min. Silnik odrzuca, wymieniając z nazwy, łuk, cykl stały, korekcję frezu, rekord sondowania, gwintowania, palnika lub strumienia, niekompletną geometrię stołu uchylno-obrotowego oraz wyliczoną orientację poza podanym przesuwem liniowym. Bez tej deklaracji skrypt otrzymuje strumień bez zmian. |
| `trunnionDatum` | `true` informuje, że skrypt odczytuje osadzenie stołu uchylno-obrotowego z zamocowania (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, każde jako `X Y Z` w mm) i zapisuje każdy blok sekcji względem tej bazy przedmiotu. Brakujący PARAM zachowuje wartość domyślną: `A.pivot` z pliku maszyny, zerowe przesunięcie części, bazę w środku płyty osi C. Bez tej deklaracji silnik odrzuca, wymieniając ją z nazwy, sekcję, która podaje jedną z tych trzech wartości. Wyjątkiem jest sekcja jednoczesna generowana przez przebieg `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (domyślnie) lub `"crlf"`: zakończenie każdego wiersza programu. Silnik odczytuje tę wartość po `onClose`, więc `onOpen` może ją ustawić na podstawie zadeklarowanej opcji. Inne wartości są odrzucane z podaniem ich nazwy. |
| `linearizeArcs` | `true` zapisuje każdy rekord łuku jako proste cięciwy przez `onLinear`, dla sterowania bez G2/G3. Strzałka cięciwy to `chordTolerance` (mm, 0.01, gdy nie podano). Silnik odczytuje obie wartości po `onOpen`; `chordTolerance`, które nie jest liczbą dodatnią, jest odrzucane z podaniem nazwy. |
| `explains` | `"paren"` lub `"semi"`. Postprocesor musi dołączać `explain(...)` do swoich bloków. |
| `commentMax` | Maksymalna długość komentarza objaśniającego, wraz z ogranicznikami; domyślnie 60. Gdy Explain jest włączone, musi to być liczba całkowita od 8 do 255. |
| `explainWords` | Opcjonalne znaczenia dla dialektu: tekst, `""`, aby pominąć znaczenie, lub `{said: "...", takes: "S"}`, aby dołączyć słowo z wartością. |
| `explainTool` | `"station-offset"` dla tokarskich słów narzędzia, takich jak T0101; w przeciwnym razie używaj wspólnej interpretacji narzędzia. |
| `declaredOptions` | Opcje z określonym typem, wyświetlane przez aplikację hosta i przyjmowane przez CLI, MCP i skrypty. Zobacz niżej. |
| `wireEdm` | Implementuje sekcje cięcia drutem, w tym ich warunki obróbki EDM. |
| `floatingTapping` | Implementuje gwintowanie w oprawce pływającej, gdy zostało jawnie zażądane. Nie zamienia gwintowania sztywnego w gwintowanie z oprawką pływającą. |
| `tapChipBreak` | Zapisuje dziobanie przy gwintowaniu z łamaniem wióra (cykl gwintowania z `Q` większym od zera) w cyklu, który utrzymuje synchronizację wrzeciona i posuwu, albo odmawia, wymieniając je z nazwy. Bez tego gwintowanie z łamaniem wióra jest odrzucane. Ustawia to tylko postprocesor Fanuc: `Q` w `G84` po `M29 S`, przy włączonej opcji **Rigid tap M29 before G84**. |
| `fineBoring` | Implementuje cykl wytaczania dokładnego z jego zmierzonym przesunięciem bocznym. |
| `millSpindleReverse` | Implementuje M04 dla narzędzia do frezowania o lewym kierunku skrawania. |
| `leftHandTapping` | Odczytuje `TapHand left` i zapisuje cykl gwintowania lewego (G74 przy M04 w postprocesorze Haas). Bez tego gwintowanie lewym gwintownikiem jest odrzucane. |
| `wcsRotation` | Implementuje obrót układu współrzędnych obrabianego przedmiotu (WCS) po stronie sterowania. Maszyna również musi deklarować obsługę obrotu układu współrzędnych. |
| `toolChangeMacros` | Opcjonalne ciągi NC `{before: "...", after: "..."}` wokół pierwszej wymiany narzędzia i każdego innego numeru narzędzia. Powtórzone numery narzędzi nadal wywołują funkcję (hook). |

Zdefiniuj `workOffsetName(n)`, aby w interfejsie pokazać stosowaną przez sterowanie nazwę przesunięcia punktu zerowego o indeksie `n`. To funkcja pomocnicza do wyświetlania, a nie hook ruchu. W zamocowaniu z częścią we wrzecionie postprocesor wyprowadza każdą sekcję z przesunięciem punktu zerowego stanowiska jej narzędzia na stole, a nie z pozycji przesunięcia punktu zerowego przypisanej do zamocowania. Komunikat o odrzuceniu obróconego przesunięcia punktu zerowego wymienia to słowo stanowiska. Symulacja NC robi to samo dla aktywnego zamocowania z częścią we wrzecionie: program, który zawiera słowo stanowiska, jest odrzucany, a komunikat je wymienia (słowo, narzędzie na stole i zamocowanie; początek podany przez wywołującego nie znosi tej odmowy), natomiast słowo, którego nie podaje żadne używane stanowisko, jest odrzucane jako niezgodność, a komunikat wymienia słowa stanowisk. Postprocesor układa taką sekcję na południku XZ i odbija lustrzanie stanowisko `+X`, czego układ symulacji nie potrafi odwrócić. Wyprowadzany G-code się nie zmienia. Obrócone przesunięcie punktu zerowego w zamocowaniu z częścią we wrzecionie jest odrzucane z podaniem przyczyny: sekcja stanowiska na stole to położenie części widziane od strony narzędzia na stole i nie przenosi obrotu układu współrzędnych obrabianego przedmiotu. Symulacja NC również odrzuca obrócony układ współrzędnych obrabianego przedmiotu, ponieważ odwzorowuje tylko układ współrzędnych obrabianego przedmiotu ustawiony prosto (początek i znak osi, bez obrotu).

Niezadeklarowane `serves` nie dopuszcza obróbki plazmowej ani EDM. Na innych maszynach aplikacja sprawdza także, czy postprocesor używa dialektu frezowania, czy toczenia.

Każdy wpis `declaredOptions` ma `type` i pasującą wartość `default`. Typy to `boolean`, `integer`, `number`, `string` i `enum`. Pola opcjonalne to `title`, `description`, `group`, `min` i `max`. Typ wyliczeniowy wymaga niepustego pola `choices`: ciągów znaków lub obiektów `{id, title}`. Na przykład: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocesor odczytuje wynikową wartość jako `postOptions.pauses`. Nazwy opcji hosta, w tym `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` i `BetweenSetups`, są zarezerwowane.

## Kolejność i argumenty hooków

Podczas inicjalizacji wczytywany jest skrypt, sprawdzane są opcje i obsługiwane transformacje współrzędnych, a następnie udostępniane są `machine`, `program`, `programTools` i `postOptions`. Raz wywoływane jest `onOpen()`. Potem rekordy są przetwarzane w kolejności strumienia. Tabela opisuje zdarzenia, a nie wymóg wywołania każdego wiersza. `onClose()` wykonuje się raz po ostatnim rekordzie.

| Zdarzenie | Hooki i argumenty |
|---|---|
| Początek programu | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Parametr `SpindleSpeed` wywołuje następnie `onSpindleSpeed()` bez argumentów. |
| `TOOL` | `onToolChange(number, name)`, wewnątrz ewentualnych makr wymiany narzędzia. |
| Granice sekcji | `onSection()` i `onSectionEnd()`. Etykieta nie jest argumentem. |
| Ruch | Najpierw `onCommand(name)`: `Rapid`, `Linear` lub `Circular`; następnie `onRapid()`, `onLinear()` lub `onCircular()`. Zagłębianie używa `onPlunge()`, jeśli jest zdefiniowane, a w przeciwnym razie `onLinear()`. |
| Cycle (cykl) | `onCommand("Drilling")`, następnie `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` dla dodatniej przerwy czasowej oraz `onCycleEnd()`. |
| Ostrzeżenie | `onComment(text)`. Pozostaje to liczonym ostrzeżeniem, nawet jeśli hook niczego nie wyprowadza. |
| Compensation (korekcja) | `onRadiusCompensation(side)`, gdzie strona to `left`, `right` lub `off`. |
| Granice cyklu gwintowania | `onThreadCycle()` i `onThreadCycleEnd()`. Jawne przejścia ruchu nadal następują; postprocesor używający natywnego cyklu musi sam odfiltrować te przejścia. |
| Obsługa części | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Żądanie pomiaru | `onProbe()`. To coś innego niż ruch sondowania. |
| Ruch i wynik sondowania | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Nagłówek plazmy i palnik | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Znakowanie | `onMark()`: jeden znak w punkcie, w którym zakończył się ostatni rekord ruchu, pod nagłówkiem `PLASMA`, który podaje `MARK<ms>`. `properties.MarkDwell` to czas w sekundach. `properties.MarkHead` to `torch` lub `marker`; dla `marker` właściwość `machine.markingHead` podaje `dx`, `dy` (mm), `on` i `off` albo ma wartość `null`, gdy plik maszyny nie podaje głowicy znakującej. Silnik odrzuca `MARK`, gdy skrypt nie ma `onMark`, gdy żaden nagłówek nie podaje przerwy czasowej lub gdy palnik jest zapalony. |
| Blokada THC plazmy | `onThcOff()` włącza blokadę regulacji wysokości przed pierwszym ruchem objętym blokadą. `onThcOn()` kończy blokadę po jej ostatnim ruchu. Oba hooki nie przyjmują argumentów. |
| Przerwa czasowa palnika plazmowego | `onTorchDwell(seconds)`: zapalony palnik stoi nieruchomo przez `seconds` (od 0.001 do 60) w punkcie, w którym zakończył się ostatni rekord ruchu - to przerwa czasowa z reguły naroży na ostrym narożu. Silnik odrzuca `DWELL`, gdy skrypt nie ma `onTorchDwell` lub gdy żaden palnik nie jest zapalony. |
| Nazwany sygnał plazmy | `onSignalOn()` włącza sygnał przed pierwszym ruchem objętym sygnałem. `onSignalOff()` kończy go po jego ostatnim ruchu. Oba hooki nie przyjmują argumentów; nazwa znajduje się w `properties.Signal`. |
| Strumień wody (waterjet) | `onJetOn()` i `onJetOff()`: strumień otwiera się przed następnym rekordem ruchu i zamyka po poprzednim, pod nagłówkiem `WATERJET` sekcji. |
| Koniec programu | `onClose()` |

Tylko dosłowna wartość `false` zwrócona przez `onCommand` odfiltrowuje dany ruch lub cykl. Silnik liczy odfiltrowane rekordy i pokazuje je w śladzie. Odfiltrowany ruch nie przesuwa pozycji silnika: następny rekord zaczyna się w ostatnim punkcie, który zapisał program. Odfiltrowany cykl nadal rozpoczyna następny łańcuch przy otworze (X, Y, R). Program z odfiltrowanym rekordem jest niekompletny. Aplikacja go odrzuca i nie zapisuje pliku; komunikat o odmowie podaje liczbę i każdy `message()` postprocesora. Narzędzie programowe `post` również go odrzuca, chyba że podasz `--allow-swallowed`. Hooki cyklu życia, w tym zdarzenia sondowania i palnika, omijają `onCommand`. Większość hooków może nie istnieć, ale silnik odmawia, gdy brakuje hooków korekcji, chronionego sondowania lub sterowania palnikiem, a takie rekordy występują. Blokady THC i nazwane sygnały wymagają obu hooków swojej pary i zapalonego palnika. Inne nieobsługiwane zachowanie musi wywołać `message()` z jasno podaną przyczyną.

## Rekordy wejściowe

Strumień `.cnc` zaczyna się od `; HSMW-CNC v1`. Bez tego nagłówka parser przyjmuje starszy format `.cl`. Geometria używa całkowitych liczb mikrometrów; posuwy są wyrażone w mm/min pomnożonych przez 1000; słowa osi obrotowych używają tysięcznych części stopnia. Hooki otrzymują milimetry, mm/min, stopnie i sekundy. Parser porządkuje starsze znaczniki cykli według kolejności programu, zanim przypisze rekordom indeksy na potrzeby śladu.

| Rekord | Zawartość |
|---|---|
| `PARAM name value` | Wartość nazwana; ciągi znaków mogą zawierać spacje. Przy zapisie wartości rzeczywiste mają sześć miejsc dziesiętnych. |
| `WARN text` | Ostrzeżenie z weryfikacji, liczone i przekazywane do `onComment`. |
| `TOOL number name` | Numer narzędzia w bibliotece, liczony od 1, i jego nazwa. |
| `SECTION label` / `ENDSECTION` | Granice operacji. |
| `Rapid X i Y i Z i` | Absolutny punkt końcowy szybkiego ruchu. |
| `Feed X i Y i Z i F i` | Absolutny punkt końcowy ruchu z posuwem i posuw. |
| `Plunge X i Y i Z i F i` | Absolutny punkt końcowy zagłębiania i posuw. |
| `Arc CW` lub `Arc CCW`, a po nich XYZ/F i dwa słowa środka | `I J` wybiera XY, `I K` wybiera XZ, `J K` wybiera YZ. Środki są absolutne, mimo nazwy właściwości `IJKIncrement`. |
| Przyrostek ruchu `A i B i C i` | Zadane kąty narzędzia. Określają one położenie wierzchołka; nie oznaczają korekcji punktu obrotu. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Cykl stały. R to wysokość powrotu, ENTRY to wysokość wejścia, Q to głębokość dziobania, P to przerwa czasowa w milisekundach, AT to punkt zaczepienia łańcucha. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Włączenie lub anulowanie korekcji przy następnym ruchu. Bez WEAR następujący dalej tor jest zarysem części; z WEAR jest to tor środka frezu. |
| `THREAD …` / `THREAD END` | Opis natywnego cyklu gwintowania obejmujący jawne przejścia. Wymagane słowa wymieniono poniżej. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Obsługa części; stanowiska przekazania są numerowane od 1. |
| `PROBE i` | Żądanie tolerancji pomiaru. |
| `GUARD x y z F feed` | Chronione pozycjonowanie sondy impulsowej z zatrzymaniem przy kontakcie. |
| `TOUCH x y z EXPECT x y z F feed M index` | Cel sondy impulsowej, oczekiwany punkt zadziałania, posuw i indeks pomiaru. Użyj `-`, gdy nie ma pomiaru. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Przyrostowe odsunięcie po zadziałaniu sondy impulsowej, oczekiwany punkt końcowy i posuw. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Wynik sondy impulsowej: ustawienie przesunięcia punktu zerowego n (0–5) albo tylko potwierdzenie. Dla kolejnych mierzonych osi powtórz grupy AXIS. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Szczelina cięcia, wysokości, opóźnienie, tryb korekcji i posuwu dla sekcji. Niepodane wysokości i opóźnienie należą do automatyki sterownika. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcjonalnie `PARENTid SMALLfactor` | Rozpoczęcie zarysu; SMALL to współczynnik posuwu pomnożony przez 1000. |
| `TORCH OFF Cid` | Zakończenie tego samego zarysu. Gdy palnik jest zapalony, szybki ruch nie jest dozwolony. |
| `MARK` | Jeden znak (punktowanie środka) na końcu poprzedniego rekordu ruchu. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Blokada wysokości palnika plazmowego i nazwane sygnały. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Nagłówek sekcji cięcia strumieniem wody, przed jej `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Otwarcie lub zamknięcie strumienia dla jednego zarysu. |
| `START X i Y i Z i` / `END` | Starsze znaczniki pozycji, przetwarzane bez hooka. |

Typy cykli to `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` i `FINEBORE`. Parser przyjmuje też słowa z kluczem zapisane łącznie lub rozdzielnie, takie jak `X1000`, `X 1000`, `X:1000` lub `X=1000`. Rekordy gwintu wymagają `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; opcjonalne flagi to `ALT 1`, `REP 1`, `DIP 1` i `AIR 1` (szybki ruch dosuwu w cyklu odbywa się w wolnej przestrzeni, poza materiałem). LEAD to dziesiętna wartość skoku w milimetrach; ANGLE jest w stopniach. Pozostałe słowa geometryczne są w mikrometrach. HAND to `right` lub `left`.

## Właściwości dostępne dla hooków

`properties` (także `W`) zawiera zgromadzone parametry i wartości bieżącego rekordu. Przed użyciem sprawdź wartości opcjonalne. Brakujących słów osi obrotowych po prostu nie ma, nie mają one wartości zero. Przy wyprowadzaniu z przesunięciem punktu zerowego odejmij `OriginX/Y/Z` od pozycji absolutnych. Nie odejmuj początku od przyrostów. Silnik stosuje zadeklarowane transformacje układu współrzędnych obrabianego przedmiotu i osi maszyny przed wywołaniem hooków.

| Właściwości | Znaczenie |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punkt przed rekordem i jego punkt końcowy, w mm. Dla cyklu XYZ to środek XY i dolne Z. |
| `A`, `B`, `C` | Opcjonalne zadane kąty w stopniach. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Absolutny obiekt środka `{I,J}`, `{I,K}` lub `{J,K}`; płaszczyzna `XY`, `XZ`, `YZ`; kierunek `CW` lub `CCW`. |
| `FeedRate` | Posuw w mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identyfikacja i geometria narzędzia. Promień naroża jest podawany tylko wtedy, gdy jest dodatni. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; opcjonalne żądania `reverse` dla wrzeciona; opcjonalna praca `radial` narzędzia napędzanego. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks przesunięcia punktu zerowego lub starsze słowo G oraz początek zamocowania w mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Granice półfabrykatu i promień zataczania przy toczeniu w mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Odwrócone litery X/Y; kąt odchylenia układu współrzędnych obrabianego przedmiotu w stopniach; tryb obrotu `bake` lub `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Żądanie chłodziwa, działanie na końcu sekcji i nazwa następnego zamocowania przy zmianie zamocowania. Niepodane chłodziwo oznacza zalewanie; niepodane działanie oznacza kontynuację. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Wysokości sekcji w mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identyfikacja i komentarze; orientacja noża tokarskiego 1–9 określa również punkt odniesienia wierzchołka w sekcjach toczenia, których to dotyczy. |
| `command` | Nazwa ruchu lub zdarzenia cyklu życia. |
| `Advance`; `From`, `To`; `Tolerance` | Wysuw przy załadunku w mm, stanowiska przekazania, tolerancja pomiaru w mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Strona, promień w mm oraz `control` lub `wear`. |
| `CycleType`, `TappingMode` | Zamierzony rodzaj cyklu; FLOATINGTAP staje się `TAP` z `floating`, natomiast TAP używa `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Wysokości powrotu i wejścia cyklu, dziobanie w mm, przerwa czasowa w sekundach, posuw; posuw starszego cyklu może mieć wartość null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Posuw i najniższe Z rozwiniętego łańcucha; przesunięcie boczne przy wytaczaniu wykańczającym. Mogą mieć wartość null, gdy są niedostępne. |
| `LinearMovementIncludeOpts` | `{L:[1]}` dla zagłębiania. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Punkt końcowy i wymiary cyklu gwintowania. Kąty są w stopniach, długości w mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Wartości logiczne cyklu gwintowania. Poprzedzający PARAM może również podać ChipBreakDips. |
| `SetWorkOffset` | Miejsce zapisu wyniku sondy impulsowej: **numeracja od 0**, 0–5 dla G54–G59; -1 nie ustawia żadnego. Różni się to od WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nominalny punkt wyzwolenia przy dotknięciu sondą impulsową w mm, posuw próbkowania w mm/min i indeks pomiaru (-1 oznacza brak). Ochrona ruchu sondy impulsowej również używa Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Przyrostowe odsunięcie w mm przy wycofaniu sondy impulsowej. Jego punkt EXPECT aktualizuje pozycję w silniku. |
| `Axes` | Tablica wyników sondy impulsowej złożona z `{Axis, Expected, Measures}`: litera osi, oczekiwana współrzędna w mm i indeksy pomiarów. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Szerokość szczeliny cięcia w mm; `control`/`computer`; opcjonalne wysokości w mm i opóźnienie w sekundach; `auto`/`stated`; odwrócony kierunek. Czyszczone przy ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Identyfikator zarysu palnika, `outer`/`inner`/`open`, opcjonalny zarys nadrzędny i współczynnik posuwu. |
| `EdmCondition`, `WireSide` | Identyfikator warunków obróbki drutem i komentarz `die`/`punch`. Ruchy drutu opisują tor środka drutu. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Warunki drążenia wgłębnego, wartość pickup w mm, rodzaj i promień orbitowania. Obecny postprocesor dla drążarki wgłębnej odrzuca orbitowanie. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Kąt stożka w stopniach, przesunięcia górnej prowadnicy w mm lub opis parowania 4 osi. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Stożek programowany słowem kąta: `angle`, `mitre`/`cone`, zaprogramowana płaszczyzna Z, kąt ze znakiem. Tam, gdzie ma to zastosowanie, zastępują one U/V. |

## Zmienne globalne i funkcje pomocnicze preludium

`currentPosition` to pozycja `{X,Y,Z}` przed bieżącym rekordem ruchu. `program` zawiera `{number, numbered, comment}`; `programNumber` to ten sam numer. Domyślny numer to 1; domyślny komentarz jest pusty. `programTools` to tablica elementów `{number, name, diameter, kind}` do nagłówków. `postOptions` zawiera wybory aplikacji nadrzędnej i ustalone wartości zadeklarowanych opcji. Jako jednostki programu użyj `postOptions.Units` (domyślnie `mm`). Dla wyjścia w calach podziel długości i posuwy przez 25.4 oraz zapisz tryb jednostek przed ruchem. `machine.units` opisuje własne jednostki pliku maszyny.

`machine` udostępnia nazwę/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` i `safeRetractZ`. Rodzaj maszyny i dane EDM są dołączane, gdy ma to zastosowanie. Nieznana wysokość powrotu ma wartość null. Nigdy nie zakładaj, że Z0 maszyny jest bezpieczne. Wyjście RTCP wymaga obsługi geometrycznej po stronie maszyny.

| Funkcja pomocnicza | Działanie |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Dołącza do oczekującego wiersza. writeWord ignoruje null, undefined i puste ciągi znaków. |
| `writeln(s)` | Dołącza i wypisuje oczekujący niepusty wiersz. |
| `writeBlock(...parts)` | Wypisuje oczekujący wiersz, łączy niepuste części spacjami i emituje blok. |
| `writeAddress(letter, value, dp)` | Dołącza literę i sformatowaną liczbę; ignoruje wartości null/undefined. Nie dodaje spacji. |
| `writeComment(s)` | Emituje nawiasy; zastępuje spacjami nawiasy wewnątrz tekstu i znaki sterujące. |
| `writeBlankLine()`; `linesWritten()` | Emituje pusty wiersz; wypisuje oczekujący wiersz i zwraca liczbę wierszy wyjściowych. |
| `getProperty(k)`; `setProperty(k,v)` | Odczytuje lub zmienia bieżący obiekt właściwości. |
| `message(s)` | Dodaje ostrzeżenie. Nie emituje tekstu NC i wstrzymuje zapis przez aplikację. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Stała liczba miejsc po przecinku z usuniętymi końcowymi zerami; domyślnie 3 miejsca. Nieprawidłowe liczby są zamieniane na `"0"`; najpierw je sprawdź. Te funkcje nie przeliczają jednostek. |
| `formatFeed(v)` | Zaokrągla dodatni, skończony posuw do liczby całkowitej; wartości nieprawidłowe lub niedodatnie są zamieniane na `"0"`. |
| `setLanguageVersion(v)` | Przyjmowane i ignorowane. |
| `explain(...words)` | Komentarz objaśniający lub pusty tekst, gdy Explain jest wyłączone. Przyjmuje też jedną tablicę. Postprocesor musi sam go dołączyć. |
| `rotaryRate(letter)` | Limit posuwu osi obrotowej maszyny, a w razie jego braku limit szybkiego ruchu, w stopniach/min; 0, gdy nie podano. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Ogranicza posuw na podstawie długości liniowej w mm i par `[degrees, degrees/min]`. Tryb to `composite` lub `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Zwraca `{feed,capped}` lub `{refuse:text}` dla geometrii zapisywanej przez postprocesor. prev przechowuje poprzednie kąty; step i origin opisują zaokrąglanie na wyjściu. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Odczytuje zwrotnie zaokrąglony posuw w mm/min; tworzy ograniczone słowo F, zaokrąglone zachowawczo, lub pusty tekst poniżej użytecznego minimum. |

Bufor wyjściowy `OUT`, oczekujący wiersz `LINE` i tablica ostrzeżeń `MESSAGES` należą do silnika. Używaj funkcji pomocniczych, zamiast bezpośrednio zmieniać te bufory. Domyślny `onComment` powtarza tekst na wyjściu. Domyślne hooki części zapisują komentarze; domyślny `onProbe` zapisuje tolerancję jako komentarz. Te domyślne funkcje nie realizują obsługi podajnika, przekazania między stacjami ani protokołu pomiarowego.

Nie uzależniaj działania od czasu ani losowości. Takie same dane wejściowe muszą dawać takie same dane wyjściowe. Hooki mają ograniczone budżety pętli, rekurencji, stosu i danych wyjściowych. Przekroczenie limitu to błąd, a nie pozwolenie na opublikowanie częściowego programu.

## Odmowy: przyczyna i sposób usunięcia

Aplikacja sprawdza dokument przed uruchomieniem postprocesora. Odrzuca też wynik przy każdym ostrzeżeniu silnika. W razie odmowy pozostawia istniejący plik wyjściowy bez zmian. Samodzielne narzędzie inaczej obsługuje ostrzeżenia, co opisano poniżej. Komunikaty mogą zawierać nazwę operacji, zamocowania, maszyny lub postprocesora przed tekstem z tej tabeli. Odczytaj te nazwy, aby znaleźć ustawienie, którego dotyczy problem.

| Tekst komunikatu lub charakterystyczne słowa | Przyczyna i sposób usunięcia |
|---|---|
| `no operations to post` / `every operation is suppressed` | Utwórz operację lub włącz jedną z operacji do programu. |
| `fix the tool before posting` | Brak narzędzia lub narzędzie jest nieodpowiednie. Przed generowaniem wybierz prawidłowe narzędzie. |
| `no toolpath yet - generate it first` | Wygeneruj wskazaną operację. |
| `inputs moved since generation - regenerate before posting` | Zmieniły się dane wejściowe. Wygeneruj ponownie i zweryfikuj operację. |
| `post blocked -`, a po nim problemy wykryte przez weryfikację | Usuń wskazany problem: wcięcie w model, kolizję, limit, mocowanie przedmiotu, przegląd lub zamocowanie. Zobacz [Jak czytać odmowę](@/guide/reference/refusals.md). |
| Niezgodność rodzaju maszyny i postprocesora; `serves` | Wybierz postprocesor dla faktycznego rodzaju maszyny. Własny postprocesor musi deklarować rodzaje, które obsługuje. |
| Jednostka programu / `programUnits` | Wybierz obsługiwaną jednostkę programu lub przetestowany postprocesor dla tej jednostki. |
| `EndUnits` / `endUnits` | Usuń żądaną zmianę jednostek na końcu lub użyj postprocesora, który ją realizuje. |
| `Explain G-code is on` | Wyłącz Explain lub zaimplementuj obsługiwaną formę komentarza. Popraw nieprawidłową wartość commentMax lub tabelę objaśnień. |
| `does not declare coolantModes` | Użyj Flood lub postprocesora, który odczytuje żądane chłodziwo. Brakujący w maszynie kod chłodziwa także wymaga uzupełnienia. |
| `does not declare afterModes` | Użyj Continue, wybierz odpowiedni tryb Between setups (między zamocowaniami) lub użyj postprocesora, który zapisuje wymagane zatrzymanie/powrót do pozycji bazowej. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` lub `millSpindleReverse` | Postprocesor nie potrafi zapisać żądanego działania wrzeciona lub gwintu. Wybierz przetestowany postprocesor, który to obsługuje; nie dodawaj samej flagi. |
| `floatingTapping is not declared` / przesunięcie lub możliwość wytaczania dokładnego | Użyj postprocesora, który realizuje ten cykl. Przy wytaczaniu dokładnym sprawdź wygenerowane przesunięcie boczne. Postprocesor Fanuc zapisuje `G76` z `Q` tylko wtedy, gdy plik maszyny podaje `spindle.orientation: true` i `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` lub `-Y`, zgodnie z ustawieniem parametru No. 5101 sterowania), a przesunięcie operacji leży wzdłuż tego kierunku. |
| `does not declare tapChipBreak` | Użyj postprocesora Fanuc z włączoną opcją **Rigid tap M29 before G84** lub wybierz zwykły cykl gwintowania gwintownikiem. Nie dodawaj samej flagi: sterowanie musi utrzymywać synchronizację wrzeciona i posuwu podczas wycofywania gwintownika. |
| `work offset … is not a work offset number` | Ustaw numer korekcji jako liczbę całkowitą od 1 do 1000, z uwzględnieniem limitu postprocesora. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Wybierz korekcję obsługiwaną przez sterowanie/postprocesor lub użyj postprocesora, który ją obsługuje. |
| `axisInversion` / `probeAxisInversion` / odmowa z powodu odwróconej osi | Użyj postprocesora przetestowanego dla faktycznej konfiguracji osi. Popraw nieobsługiwaną definicję osi maszyny. |
| `WcsRotation Control` / `wcsRotation` | Użyj Bake into XY albo obsługiwanego sterowania i postprocesora. Obrotu wykonywanego przez sterowanie nie można łączyć z odwróconymi osiami. |
| `on a rotated work offset is not supported` | Dla wskazanego działania (próbkowanie, EDM, gwintowanie, narzędzie napędzane, oś obrotowa lub łuk poza płaszczyzną XY) użyj zamocowania bez obrotu. |
| `does not define onRadiusCompensation` | Użyj korekcji obliczanej przez komputer albo zaimplementuj hooki korekcji sterowania oraz bezpieczne dojścia i odejścia. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` lub `onProbeResult` | Użyj postprocesora z wymaganym protokołem chronionego próbkowania. Zwykły ruch z posuwem nie jest bezpiecznym zamiennikiem. |
| `wireEdm` / `does not serve a sinker EDM` | Wybierz właściwy postprocesor EDM i dostarcz dane maszyny dotyczące warunków i kodów. |
| Ostrzeżenie dotyczące palnika/nagłówka/zarysu | Popraw strumień: jeden nagłówek, zgodne identyfikatory ON/OFF, żadnego szybkiego ruchu przy zapalonym palniku i żadnego zapalonego palnika na końcu sekcji lub programu. Zaimplementuj oba hooki palnika. |
| `post blocked - … warning(s)` | Sprawdź każde ostrzeżenie, w tym WARN ze strumienia i wywołania message w skrypcie. Usuń przyczynę i uruchom postprocesor ponownie. |
| `post engine:` / błąd skryptu / błąd parsowania | Popraw wskazany wiersz źródłowy, rekord wejściowy, opcję lub dane maszyny. |
| `post output line limit exceeded` / limit pętli lub rekurencji | Usuń niekontrolowane rozwijanie lub rekurencję. Nie używaj częściowych danych wyjściowych. |

Postprocesory mogą też odmówić z powodu ograniczeń właściwych dla danego sterowania: prędkość obrotowa wrzeciona, bezpieczny powrót, odstęp bezpieczeństwa, posuw w cyklu stałym, obsługa gwintowania gwintownikiem lub warunki EDM. Na podstawie wskazanej informacji popraw maszynę lub operację. Dopóki zachowanie sterowania nie jest potwierdzone, pozostaw odmowę.

## Samodzielne uruchamianie postprocesora

Z pobranej kopii źródeł zbuduj tylko samodzielne narzędzie:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

W zainstalowanych wersjach można wywołać `post` bezpośrednio (`post.exe` w systemie Windows). Dodaj `--machine path/to/machine.mch`, aby podać dane maszyny. Dodaj `--option key=value` (można powtarzać) dla zadeklarowanych opcji; narzędzie sprawdza klucz, typ i zakres. `--units` przyjmuje tylko `mm` lub `inch`. `--program <n>` ustawia numer programu w słowie O (od 1 do 99999), a `--comment <text>` komentarz programu w wierszu słowa O. Na przykład `--option airTest=true` daje program Haas do testu z pustymi przejściami. Trzy ścieżki pozycyjne to zawsze: skrypt, strumień wejściowy, program wyjściowy.

Przeczytaj `example.nc`, listę ostrzeżeń i `trace.txt`. Blok śladu wskazuje rekord wejściowy i wiersze, które z niego powstały. Przy odfiltrowanym rekordzie widnieje `(no output)`; bloki nagłówka i końca nie mają indeksu rekordu. Diagnostyka JavaScript oznacza `user.cps` pozycjami w źródle numerowanymi od 1.

**To narzędzie nie przeprowadza weryfikacji dokumentu dopuszczającej zapis.** Zapisuje dane wyjściowe i zgłasza powodzenie, nawet gdy silnik zgłasza ostrzeżenia. Jest jeden wyjątek: gdy `onCommand` odfiltrował rekord, narzędzie nie zapisuje programu i zgłasza niepowodzenie. `--allow-swallowed` zapisuje niekompletny program; pochłonięty ruch nadal pozostaje w ostatnim zapisanym punkcie, a pochłonięty cykl nadal zaczyna się w pozycji otworu. Ostrzeżenia trafiają na stderr lub do `--log`, jeśli go podano, również przy tym niepowodzeniu, a ślad także jest zapisywany. Dziennik jest zapisywany tylko wtedy, gdy występują ostrzeżenia, więc stary dziennik może być nieaktualny; przy każdym uruchomieniu używaj nowych ścieżek. Błędy parsowania, skryptu, opcji i plików powodują niepowodzenie. Narzędzie zapisuje program, dziennik i ślad do pliku tymczasowego obok pliku docelowego, a następnie zmienia jego nazwę, zastępując plik docelowy. Jeśli zapis się nie powiedzie, błąd wskazuje plik, a program, który już był pod tą ścieżką, pozostaje bez zmian: pod jego nazwą nie zostaje zapisany do połowy program. Nie wysyłaj tych danych diagnostycznych na maszynę jako zweryfikowanego programu.

## Mały kompletny przykład

Ten postprocesor tworzy tekstowy ślad, a nie wykonywalny G-code. Celowo odmawia obsługi innych rodzajów ruchu, aby nieobsługiwany rekord pozostał widoczny. Zapisz go jako `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Zapisz to jako `example.cnc` i uruchom powyższe polecenie:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Dane wyjściowe to dokładnie te cztery wiersze, a każdy kończy się znakiem nowego wiersza:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

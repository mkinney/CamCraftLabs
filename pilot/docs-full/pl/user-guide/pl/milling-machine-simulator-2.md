> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Testowanie w Milling Machine Simulator 2

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

W grze Milling Machine Simulator 2 jest "Five-axis CNC mill" (pięcioosiowa frezarka CNC): pozioma frezarka w układzie Grob G550. CamCraft ma dla niej plik maszyny i generuje jej programy postprocesorem Fanuc. Ten przewodnik wyjaśnia, jak wygenerować program postprocesorem, jak uruchomić go w grze za pierwszym razem i co sprawdzić. Prace opisuje zgłoszenie #7522. Napisz tam, co widzisz.

CamCraft nie był jeszcze sprawdzany z tą grą. Traktuj każdy program jako nieprzetestowany, dopóki nie uruchomisz poniższego zestawu z pustymi przejściami.

## Maszyna

- **Plik maszyny:** `Horizontal 5-axis A/B (G550-style, MMS2)` w bibliotece maszyn (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Osie:** wrzeciono jest poziome, wzdłuż Z. X jest poziomo, Y skierowana w górę. Stół jest osadzony na wychylnym ramieniu (A, wokół X, od -45 do +225 deg). Stół osi obrotowej (B) porusza się razem z ramieniem i obraca się bez ograniczeń.
- **Przy A0 B0 stół jest zwrócony ku górze.** B obraca się wtedy wokół linii pionowej (Y). Przy A90 powierzchnia stołu jest zwrócona w stronę wrzeciona.
- **Przesuwy osi:** X 510, Y 825, Z 1350 mm (wartości, które pokazuje gra).
- **Sterowanie:** G-code w stylu Fanuc ze sterowaniem punktem środkowym narzędzia w 5 osiach (`G43.4`). Program podaje położenie wierzchołka narzędzia w przesunięciu punktu zerowego, a sterowanie obraca A i B oraz przemieszcza X, Y i Z tak, aby wierzchołek pozostawał na torze. Gra ustawia przesunięcie punktu zerowego przy A0 B0.

Wartości, które nie są znane, są oznaczone w pliku maszyny jako EXAMPLE albo nie są podane (patrz „Otwarte pytania”).

## Przygotowanie zadania w CamCraft

1. **Maszyna:** wybierz `Horizontal 5-axis A/B (G550-style, MMS2)` dla zamocowania. Postprocesor tej maszyny to `Fanuc`.
2. **Opcja postprocesora:** w opcjach postprocesora Fanuc (grupa "Behavior") ustaw **Tool offset words** na **Mounted tool**. Gra pobiera długość i promień narzędzia znajdującego się we wrzecionie, więc postprocesor zapisuje wtedy `G43`, `G43.4` i `G41`/`G42` bez słowa `H` i bez słowa `D`. Przy tej opcji postprocesor odrzuca korekcję zużywania: gra stosuje pełny promień narzędzia. Z wiersza poleceń: `--option toolOffsetWords=mounted`.
3. **Przesunięcie punktu zerowego (WCS):** X, Y i Z programu muszą przy A0 B0 być takie same jak w grze. Obróć układ współrzędnych obrabianego przedmiotu (WCS) danego zamocowania w następujący sposób:
   - oś X układu współrzędnych obrabianego przedmiotu biegnie wzdłuż osi X maszyny (od lewej do prawej, gdy stoisz przodem do stołu);
   - oś Y układu współrzędnych obrabianego przedmiotu jest skierowana w górę, od powierzchni stołu (dla części zamodelowanej z osią Z w górę oś Y tego układu to +Z modelu);
   - oś Z układu współrzędnych obrabianego przedmiotu jest skierowana od części w stronę wrzeciona (poziomo).

   Przed wygenerowaniem programu sprawdź w oknie widoku trójosiowy symbol układu współrzędnych obrabianego przedmiotu. Górna powierzchnia części jest wtedy osiągana przy A90. Operacja 3-osiowa przy A0 B0 wykonuje przejścia na tej powierzchni części, która jest zwrócona w stronę wrzeciona.
4. **Początek układu:** jeśli to możliwe, umieść początek układu współrzędnych obrabianego przedmiotu na osi B (w środku stołu osi obrotowej), na przykład w środku górnej powierzchni półfabrykatu. Własne sprawdzanie indeksowania w CamCraft zakłada, że linie A i B przechodzą przez początek układu. Wyjście `G43.4` od tego nie zależy: gra utrzymuje wierzchołek względem ustawionego przez Ciebie przesunięcia punktu zerowego.

## Postprocesor

Wygeneruj program postprocesorem jak zwykle i zapisz go jako plik `.nc`. Program:

- zaczyna się od `%` i numeru `O` oraz zapisuje `G21` (mm);
- włącza `G43.4` przed pierwszym ruchem z wychyleniem i zapisuje A oraz B w blokach `G00`/`G01`; posuw jest w mm/min (`G94`);
- zapisuje kąty A i B maszyny (dodatnie A obraca powierzchnię stołu w stronę wrzeciona, patrz „Otwarte pytania”);
- pozwala osi B przekroczyć 360 deg: B porusza się najkrótszą drogą od ostatniego kąta, więc przejście przez B 180 prowadzi dalej do 190, a nie z powrotem do -170;
- między operacjami podnosi Z za pomocą `G91 G28 Z0` i obraca A oraz B z powrotem do punktu zerowego. Jeśli B stoi wtedy na 270 lub 360, obraca się wstecz o tę wartość przy podniesionej osi Z.

CamCraft odmawia wygenerowania programu i wskazuje po nazwie:

- kąt A poza zakresem -45..225 deg;
- przejście, które obróciłoby A lub B o znacznie większy kąt, niż zmienia się jego oś narzędzia. Zdarza się to w pobliżu A90, gdzie B nie ma znaczenia: jeśli tor przechodzi nad linią środkową stołu z narzędziem ustawionym wzdłuż niej, B musi w tym miejscu wykonać pół obrotu. Podziel tor albo odchyl narzędzie od pionu;
- wychylony cykl stały (`G81`-`G89` przy `G43.4`).

## Wczytywanie do gry

Skopiuj plik `.nc` do folderu, z którego gra odczytuje programy, i otwórz go na frezarce pięcioosiowej. Gra pokazuje bloki na swoim ekranie.

## Pierwszy bezpieczny test: zestaw z pustymi przejściami

Najpierw użyj programów z `docs/tester-kits/horizontal-ab-5axis-mms2/`. Utrzymują one wierzchołek w odległości co najmniej 10 mm od sześcianu 100 mm i nigdy nie wykonują przejścia skrawającego. Przeczytaj plik README w tym folderze, aby dowiedzieć się, co robi każdy program.

1. Połóż na stole sześcian 100 mm, wyśrodkowany na osi B. Użyj narzędzia o średnicy najwyżej 10 mm i długości najwyżej 80 mm.
2. Przy A0 B0 ustaw G54 w środku górnej powierzchni sześcianu. **Przy pierwszym uruchomieniu ustaw Y w G54 o 100 mm wyżej niż ta powierzchnia.** Wszystko przebiega wtedy 100 mm nad sześcianem.
3. Uruchom `indexed_faces.nc` w **trybie blok po bloku** z **niskim ustawieniem regulacji posuwu i szybkiego ruchu**, jeśli gra ma te funkcje. Obserwuj każdy blok, zanim uruchomisz następny.
4. Jeśli pierwsze uruchomienie przebiegnie dobrze, ustaw Y w G54 z powrotem na powierzchni i uruchom program ponownie. Następnie w ten sam sposób uruchom `tcp_cone.nc`.

## Co sprawdzić

- **Program się wczytuje.** Daj nam znać, jeśli gra odrzuci `%`, wiersz `O0001`, `G43 Z200.` bez `H` lub jakikolwiek inny blok. Podaj ten wiersz.
- **Kierunek +A.** Przy pierwszym bloku `A90.` powierzchnia stołu musi obrócić się w stronę wrzeciona. Jeśli obraca się w przeciwną stronę, zatrzymaj program: znak osi A w pliku maszyny jest błędny dla tej gry.
- **Kierunek +B.** W `indexed_faces.nc` blok `B90.` ustawia w stronę wrzeciona tę ścianę sześcianu, która była od strony +X (przy A0 B0). Jeśli pojawi się ściana -X, znak osi B jest błędny.
- **Sterowanie punktem środkowym narzędzia.** W `tcp_cone.nc` wierzchołek musi pozostawać w jednym punkcie, gdy A i B się obracają. W `indexed_faces.nc` cztery kwadraty nad górną powierzchnią (B0, B90, B180, B-90) muszą leżeć w tym samym miejscu sześcianu.
- **B obraca się dalej.** B dochodzi do 270 przy bokach i do 360 przy stożku. Po dojściu do 180 nie może zawrócić.
- **Brak kolizji.** CamCraft sprawdził korpus narzędzia tylko względem sześcianu. Nie zna kształtu wychylnego ramienia, stołu ani obudowy wrzeciona. Obserwuj je, gdy A wychyla się w stronę -45 i w stronę 90.

## Czego CamCraft tutaj nie sprawdza

- `camcraft-sim` nie potrafi odczytać programów ze słowami A i B, więc symulacja półfabrykatu dla nich nie działa. Testy zestawu testera sprawdzają korpus narzędzia względem sześcianu za pomocą własnego modelu.
- Sprawdzanie maszyny w CamCraft ocenia przesuw osi A, gałąź położeń par obrotowych w każdym ruchu oraz X, Y i Z tak, jak podaje je program (wierzchołek w przesunięciu punktu zerowego). Nie ocenia położeń sań przy `G43.4`: gra przelicza położenie wierzchołka na położenia sań, a CamCraft nie wie, gdzie leżą środki osi obrotowych. Program, który przejdzie to sprawdzanie, może mimo to dojść w grze do granicy przesuwu sań.

## Otwarte pytania

Odpowiedz na nie w #7522. Każda odpowiedź zmienia plik maszyny, a niektóre zmieniają program.

1. Gdzie leży linia osi A względem punktu zerowego maszyny i gdzie jest środek stołu B? Jak wysoko nad środkiem B znajduje się wierzch stołu?
2. W którą stronę obraca się stół dla +A i dla +B?
3. Jakie są prędkości szybkiego ruchu i największy posuw osi X, Y, Z (mm/min) oraz A i B (deg/min)?
4. Gdzie odbywa się wymiana narzędzia? Gdzie jest Z0 maszyny: czy to pozycja powrotu, z dala od stołu?
5. Czy gra odrzuca, czy ignoruje słowo `H` przy `G43`/`G43.4` oraz słowo `D` przy `G41`/`G42`?
6. Czy wskazanie B po 360 deg zaczyna liczyć od nowa, czy zachowuje wartość wieloobrotową (na przykład 720)?
7. Jaka jest największa prędkość obrotowa wrzeciona i ile jest gniazd narzędziowych?
8. Czy gra akceptuje `%` i wiersz z numerem `O` na początku programu?

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

+++
title = "Jednostki i współrzędne"
description = "W jakiej jednostce jest każda liczba i względem jakiego układu mierzona jest każda współrzędna."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Większość błędów związanych z jednostkami i współrzędnymi bierze się z założenia, że dwie liczby mają wspólną jednostkę lub wspólny punkt zerowy, choć tak nie jest. Ta strona podaje dla każdego rodzaju liczby w CamCraft, w czym i od czego jest ona mierzona.

## Jednostka dokumentu i jednostka programu

Wewnątrz CamCraft każda długość jest zawsze w milimetrach. **Jednostka dokumentu** (milimetry lub cale, wybierane ustawieniem **Units** na stronie Setup > Stock) to tylko soczewka: zmienia sposób wyświetlania i wpisywania długości i posuwów oraz sposób, w jaki podają je komunikaty. Wartość wpisana w calach jest przy wprowadzaniu przeliczana na milimetry, a zapisana geometria i parametry nie zmieniają się, gdy przełączysz soczewkę z powrotem.

**Jednostka programu** to ta, w której zapisuje postprocesor, i jest nią jednostka dokumentu: każdy postprocesor otrzymuje ten wybór, nigdy wybór z pliku maszyny.

- Większość postprocesorów zapisuje programy w milimetrach lub calach. Ustaw dokument na cale i wygeneruj program w calach.
- Postprocesory Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM i Sodick LN2W zapisują tylko w milimetrach i odrzucają dokument calowy, wymieniając go w komunikacie z nazwy.
- Wybór jednostki końcowej na stronie **Post** ("Program's unit", "Inch (G20)", "mm (G21)") ustala tylko, które słowo jednostki postprocesor obsługujący tę funkcję zapisuje przed końcem programu, aby sterowanie nie pozostało w drugiej jednostce. Ustawienie domyślne pozostawia w mocy jednostkę samego programu.

Przed uruchomieniem pierwszego programu sprawdź w nim słowo jednostki i kilka współrzędnych.

<a id="imported-models"></a>

## Importowane modele

- **STEP** deklaruje w pliku swoją jednostkę długości. CamCraft odczytuje ją, zanim zbuduje jakąkolwiek geometrię: milimetry, metry i inne przedrostki SI oraz jednostki oparte na przeliczniku, takie jak cal, są przy imporcie przeliczane na milimetry. Podsumowanie importu na pasku stanu podaje jednostkę, na przykład `length unit: in (stated by the file)`. Plik, którego konteksty są ze sobą niezgodne lub którego jednostki CamCraft nie potrafi przeliczyć, jest odrzucany z komunikatem wymieniającym go z nazwy, zamiast zgadywania.
- **Plik STEP, który nie podaje jednostki długości,** nigdy nie jest odczytywany w odgadniętej jednostce. Aplikacja na komputer pyta o jednostkę, w której narysowano model: **Millimeters (mm)** lub **Inches (in)**. Następnie importuje plik w tej jednostce, a w podsumowaniu widnieje `stated at import`. **Cancel** nie importuje niczego. Pytanie pojawia się ponownie przy następnym imporcie tego pliku. Skrypt lub klient MCP podaje jednostkę za pomocą `units` (`"mm"` lub `"in"`); bez tego import jest odrzucany. Oprawka narzędziowa lub uchwyt obróbkowy z takiego pliku są odrzucane: wyeksportuj plik ponownie wraz z jednostką.
- **STL** i **OBJ** nie przenoszą jednostki. Moduły importu CamCraft nie stosują skalowania, więc liczby są przyjmowane tak, jak są zapisane, czyli jako milimetry. Model wyeksportowany w calach jest więc po imporcie 25.4 razy za mały.
- **Profile DXF i SVG** to rysunki 2D leżące na górnej powierzchni półfabrykatu danego zamocowania (`import_dxf` i `import_svg` przez MCP, `cam.importDxf` i `cam.importSvg` w skryptach). DXF podaje swoją jednostkę w `$INSUNITS`. SVG podaje swój rozmiar w `width` i `height` elementu `<svg>`: mm, cm, in, pt, pc lub px (96 px na cal), a `viewBox` określa jednostki rysunku. Rysunek, który nie podaje ani jednego, ani drugiego, jest odrzucany z komunikatem wymieniającym go z nazwy, dopóki nie podasz jednostki jednej jednostki rysunku (mm lub in); nigdy nie jest ona zgadywana. Oś Y w SVG jest skierowana w dół, więc CamCraft ją odwraca: rysunek wygląda tak jak w Inkscape lub Illustrator. Łuki kołowe pozostają łukami; krzywe Béziera i pozostałe elipsy stają się krótkimi odcinkami z dokładnością do 0.005 mm. Import stosuje przekształcenia grup i używa etykiet lub identyfikatorów grup najwyższego poziomu jako warstw szkicu. Przyrostek jednostki w rozmiarze takim jak `10MM` jest odczytywany bez względu na wielkość liter. Dla SVG bez rozmiaru fizycznego przekaż `units: "mm"` lub `units: "in"` w opcjach importu. Dla SVG z podanym rozmiarem pomiń `units`. Import pomija tekst, obrazy, ścieżki przycinania, maski i znaczniki, a ich liczbę podaje w odpowiedzi. Przed eksportem zamień w edytorze tekst na ścieżki. Wypełnienie i obrys nie są odczytywane: kształt z obrysem jest importowany jako jego linia środkowa, a nie jako kontur obrysu. Aby wyciąć po konturze, zamień w edytorze obrys na ścieżkę. Arkusz stylów może zawierać tylko reguły malowania i tekstu. Plik z regułą, która ukrywa, przesuwa lub zmienia rozmiar kształtu, z elementem animacji albo z odwołaniem do encji DOCTYPE jest odrzucany z komunikatem wymieniającym go z nazwy: import nigdy nie tworzy do wycięcia kształtu, który edytor pokazuje w innym rozmiarze lub którego nie pokazuje.
- **Sprawdź rozmiar po każdym imporcie.** Strona Stock podaje rozmiar i gabaryty modeli. Porównaj jeden znany Ci wymiar, na przykład płytę 2 in, która powinna mieć 50.8 mm (lub 2.0000 in przy dokumencie w calach). Wynik różniący się 25.4 razy oznacza, że jednostka pliku nie była taka, jak zakładano.
- **STEP facet budget** to największa liczba trójkątów, jaką jeden import STEP może utworzyć podczas teselacji (pole na stronie modelu; argument `facetBudget` funkcji `cam.import` w skryptach). Jest to ograniczenie jakości, a nie jednostka, ale zbyt nisko ustawiony limit daje zgrubny model. Wartość spoza dozwolonego zakresu jest odrzucana z komunikatem wymieniającym ją z nazwy, a limit jest zapisywany z modelem tylko wtedy, gdy różni się od domyślnego.

## Narzędzia, biblioteki narzędzi, maszyny i oprawki narzędziowe

- Plik **biblioteki narzędzi** (`format: camcraft-tools`) ma opcjonalne pole `units` na najwyższym poziomie. Programy odczytujące przyjmują tylko `mm` (lub brak `units`) i odrzucają wszystko inne ("lengths are mm"). Każda liczba w pliku jest w milimetrach, niezależnie od jednostki dokumentu.
- **Plik maszyny** (`.mch`) podaje własną jednostkę długości w `kinematics.default.units.length`: `mm` albo `inch` / `inches`. Gdy jest to cal, program odczytujący plik przy wczytywaniu mnoży każdą odległość i każdą wartość w odległości na minutę przez 25.4, więc przesuwy osi, bezpieczny powrót i podobne liczby są zapisane w jednostce pliku, a używane w milimetrach. Arkusz właściwości maszyny pokazuje liczby tak, jak są zapisane w pliku. `units.angle` to stopnie. Jednostka długości inna niż mm lub cal powoduje odrzucenie pliku.
- **Oprawki narzędziowe i uchwyty obróbkowe** to siatki, więc podlegają zasadzie dla modeli: liczby w siatce to milimetry, chyba że plik STEP deklaruje inaczej. Plik STEP, który nie deklaruje żadnej jednostki, jest tam odrzucany. Długości podawane w poleceniach narzędzi programowych i w poleceniach MCP to milimetry, a nie jednostka dokumentu.

## Układy odniesienia i współrzędne

1. **Układ modelu.** Współrzędne zaimportowanej geometrii (w milimetrach, po uwzględnieniu jednostki z pliku STEP).
2. **Układ zamocowania.** Każde zamocowanie może trzymać część inaczej: jego wyrównanie części to przekształcenie sztywne z układu modelu do zamocowania, określające, która ściana leży na stole lub która krawędź biegnie wzdłuż X. Półfabrykat, układ współrzędnych obrabianego przedmiotu (WCS) i uchwyty obróbkowe danego zamocowania są umieszczone w tym układzie.
3. **WCS (układ współrzędnych obrabianego przedmiotu).** Każde zamocowanie ma dokładnie jeden taki układ: początek i osie. Wskazania, które go ustawiają (role początku, X, Y, Z z elementów w oknie widoku albo siatka punktów zaczepienia), wszystkie dodają do kolejki to samo polecenie, które można cofnąć. Wysokości "from the work offset" (od przesunięcia punktu zerowego) odczytują ten sam WCS.
4. **Słowo przesunięcia punktu zerowego.** Słowa od `G54` do `G59` to tylko etykieta, którą postprocesor zapisuje dla układu WCS (układu współrzędnych obrabianego przedmiotu) danego zamocowania. Jej zmiana niczego nie przesuwa; nie wybiera żadnego zapisanego początku układu. Zamocowanie bez etykiety zapisuje `G54`. Program w jednym pliku, w którym dwa zamocowania wysyłają to samo słowo przy różnych położeniach, jest odrzucany, ponieważ sterowanie przechowuje jeden rejestr na słowo.
5. **Układ maszyny.** Własne współrzędne sterowania. Program jest zapisany we współrzędnych WCS (układu współrzędnych obrabianego przedmiotu): postprocesor odejmuje początek WCS od współrzędnych globalnych, a sterowanie podczas wykonywania programu dodaje z powrotem swoją zapisaną wartość `G54`. Punkt zerowy maszyny jest taki, jaki ustawisz w sterowaniu przez dotknięcie narzędziem.

Postprocesor przenosi translację oraz przesunięcie punktu zerowego obrócone wokół Z w tych postprocesorach i operacjach, które to obsługują (wliczone w XY albo jako obrót wykonywany przez samo sterowanie). Pochylone przesunięcie punktu zerowego jest odrzucane, a komunikat wymienia je po nazwie. Obrót wokół Z jest również odrzucany tam, gdzie nie został zweryfikowany, na przykład przy sondowaniu, EDM, toczeniu, pracy z osią obrotową, obróbce wieloosiowej i pochylonej obróbce 3+2; w tych przypadkach użyj wyrównania części w zamocowaniu.

**Dlaczego punkt zerowy Z jest ważny.** Każda wartość Z z postprocesora odnosi się do początku układu WCS (układu współrzędnych obrabianego przedmiotu). Jeśli początek leży na górze półfabrykatu, głębokość 5 mm zostaje zapisana jako `Z-5`; jeśli leży na stole, to samo przejście zostaje zapisane jako dodatnie Z. Wyznacz punkt zerowy w sterowaniu przez dotknięcie narzędziem w tym miejscu, w którym umieszczono początek WCS, bo inaczej program będzie przesunięty o różnicę.

## Półfabrykat

Półfabrykat to prostopadłościan, walec lub bryła utworzona z modelu, umieszczona w układzie zamocowania, tak jak układ WCS (układ współrzędnych obrabianego przedmiotu). Początek WCS to punkt zerowy, względem którego zapisywany jest program, a półfabrykat to tylko materiał; jedno nie określa drugiego. W przypadku prostopadłościanu lub walca ustawionego prosto (pod kątem prostym) względem zamocowania obrócenie części zachowuje naddatek półfabrykatu po każdej stronie, więc góra pozostaje górą. Drugie zamocowanie może zamiast tego przejąć materiał pozostawiony przez poprzednie zamocowanie.

## Osie obrotowe i tokarki

- Kąty są wszędzie podawane w stopniach: w plikach maszyn, przesuwach osi obrotowych i słowach programu.
- Wektor `axis` osi obrotowej podaje jej kierunek, a znak wektora określa jej zwrot: `[1, 0, 0]` oznacza, że dodatnie A obraca narzędzie względem części wokół +X zgodnie z regułą prawej dłoni. Maszyna, która obraca w przeciwną stronę, podaje `[-1, 0, 0]`, a postprocesor Tormach zmienia dla niej znak swoich słów A.
- Postprocesory tokarskie (Fanuc Lathe, Tormach lathe) używają X w wymiarze **średnicowym**: słowo X to dwukrotność promienia od osi wrzeciona, w płaszczyźnie G18 (ZX).

## Częste błędy

- Schemat lub skrypt podający agentowi błędną jednostkę odsunięcia oprawki narzędziowej umieściłby oprawkę z błędem o współczynnik 25.4: liczby w narzędziach programowych i w MCP to milimetry, niezależnie od tego, co pokazuje dokument.
- Plik STL lub OBJ w calach zaimportowany bez sprawdzenia rozmiaru (25.4 razy za mały).
- Mierzenie punktu zerowego Z od niewłaściwego miejsca albo oznaczenie zamocowania jako `G55`, gdy `G55` w sterowaniu nigdy nie zostało wyznaczone przez dotknięcie narzędziem.
- Odczytywanie liczb z pliku maszyny jako milimetrów, gdy w pliku jest `inch`.
- Odczytywanie słowa X na tokarce jako promienia.
- Odczytywanie liczby z komunikatu o odrzuceniu w niewłaściwej jednostce: sprawdź jednostkę podaną w komunikacie.

Zobacz także [Zamocowania](@/guide/set-up/setups.md) i [Postprocesowanie](@/guide/check-and-post/posting.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

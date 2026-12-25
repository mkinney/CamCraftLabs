+++
title = "Operacje frezowania 3D"
description = "Jedna sekcja na każdy rodzaj frezowania 3D: do czego służy, jego najważniejsze ustawienia i wartości domyślne, co się w nim wskazuje oraz odmowy, z którymi najpewniej się spotkasz."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona opisuje rodzaje operacji z grupy **Milling 3D** na wstążce [operacji](@/guide/operations/_index.md): 3D Pocket, 3D Finish i Deburr. Same karty i to, co wskazuje kliknięcie, opisuje tamta strona; ogólne znaczenie odmów opisuje strona [Jak czytać odmowę](@/guide/reference/refusals.md).

Długości są podane w mm (w calach w dokumencie calowym), posuwy w mm/min (in/min). Nowo utworzona operacja zaczyna z następującymi wartościami domyślnymi: posuw 1200, posuw zagłębiania 300, frezowanie współbieżne włączone, odstęp bezpieczeństwa 25 nad górą półfabrykatu, góra na górze modelu, dół na dole modelu, głębokość skrawania 5 i szerokość frezowania 3. Operacja, której zmieniono rodzaj, zachowuje liczby, które już miała. Nowa operacja 3D Pocket utworzona z narzędziem dobiera promień linii śrubowej wejścia jako 0.4 x promień narzędzia, zaokrąglony do 0.01 mm i ograniczony do promienia narzędzia. Bez narzędzia początkowy promień linii śrubowej wynosi 1.

Te trzy rodzaje operacji pracują na samym modelu: obszar ich pracy to cień modelu widziany z góry, a poziomy, powierzchnie i krawędzie pochodzą z faset modelu. Deburr może zawęzić swój zbiór krawędzi do wskazanych łańcuchów, jak opisano niżej. 3D Pocket i 3D Finish korzystają z ustawień granic Boundary na karcie Geometry (ograniczenie obszaru, odsunięcie, dodatkowe granice), aby obrabiać mniejszy obszar; **3D Pocket** obsługuje także chronione ściany i krawędzie **Do not touch** (ostrza, chwyt i oprawka narzędziowa omijają je w każdym przejściu, wejściu, uniesieniu przy powłoce, przejściu resztkowym i połączeniu szybkim ruchem, z zachowaniem skonfigurowanego odstępu bezpieczeństwa **Clearance** plus **Stock to leave**; po zaznaczeniu są podświetlane w oknie widoku). Deburr nie ma obszaru do ograniczenia.

**Niezgodna zmiana formatu pliku:** ochrona Do not touch używa formatu projektu w wersji 73. Kompilacje, które czytają tylko wersję 72 lub wcześniejszą, odmawiają otwarcia nowszego pliku, zamiast pominąć ochronę. Starsze projekty wczytują się z pustą ochroną. Jeśli potrzebujesz starszej kompilacji, zachowaj starszą kopię.

W zamocowaniu do frezowania wyrównanym do części operacje **3D Pocket**, **3D Adaptive** i **3D Finish** odczytują model, wysokości i ustawienia obszaru w układzie tego zamocowania. Obsługiwane są tam wskazane ściany źródłowe i ustawienia granic Boundary. Nie włącza to wychylenia płaszczyzny operacji ani innych niezweryfikowanych rodzajów operacji; one nadal kończą się odmową, która wymienia je z nazwy. Zobacz [Zamocowania](@/guide/set-up/setups.md).

Każdy rodzaj operacji sprawdza swoje narzędzie: 3D Pocket pracuje płaskim frezem trzpieniowym, frezem kulkowym lub frezem z promieniem naroża (bull-nose), 3D Finish frezem kulkowym (albo, tylko we wzorze Waterline, płaskim frezem trzpieniowym lub frezem z promieniem naroża), a Deburr frezem do fazowania. Niewłaściwe narzędzie powoduje odmowę, która wymienia je z nazwy ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a w dokumencie bez odpowiedniego narzędzia pojawia się polecenie, aby dodać je do biblioteki narzędzi.

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Przykłady**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Widok przejść obróbki zgrubnej na kolejnych poziomach wokół modelu 3D.](../../../operation-paths.svg#Pocket3D)

**Przeznaczenie:** obróbka zgrubna części 3D poziom po poziomie, od Top Z w dół do Bottom Z. Na każdym poziomie narzędzie usuwa materiał wokół tego, co wznosi się ponad ten poziom, więc poziomy odwzorowują kształt modelu, a nie jedno płaskie dno. Wybierz tę operację zamiast 2D Pocket, gdy część ma kształt 3D, i pozostaw naddatek, który zbierze 3D Finish.

**Wskazania:** nie są potrzebne; obróbka zgrubna obejmuje cały model. Operacje poprzedzające ją w programie są uwzględniane: skrawa tylko tam, gdzie po nich nadal stoi materiał.

Tor obróbki zgrubnej całego modelu czyści obszar aż do konturu półfabrykatu, łącznie z półfabrykatem daleko poza sylwetką modelu. Przy wycięciu otwartym z boku wybiega poza otwartą krawędź, aby nie zostawić grzbietu o szerokości promienia narzędzia. Inne części pozostają chronione; tor, który wcina się w którąś z nich, powoduje ostrzeżenie i nie można go postprocesować. Obszary wskazane i określone ustawieniami Boundary zachowują swoje podane granice. **3D Adaptive** używa tego samego toru obróbki zgrubnej ze swoją strategią adaptacyjną.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Heights (wysokości) | Hop below clearance (przeskok poniżej bezpiecznej wysokości; Retract Z) | wyłączone: każde połączenie wznosi się na wysokość odstępu bezpieczeństwa Clearance Z |
| Passes (przejścia) | Stepover (szerokość frezowania) | 3 |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0 |
| Passes (przejścia) | Strategy (strategia) | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes (przejścia) | Pass starts at (początek przejść) | Auto (Inside, Outside: odczytywane przez Waterline, Offset rings i poziomy zastępcze Adaptive) |
| Passes (przejścia) | Optimal load (% D) | około 14.6 (używane przez Adaptive i Offset rings) |
| Passes (przejścia) | Method (metoda, tylko Adaptive) | Spiral (Trochoidal) |
| Passes (przejścia) | Offset shells (powłoki odsunięte) | wyłączona |
| Passes (przejścia) | Rest roughing (obróbka zgrubna resztek) | wyłączona |
| Passes (przejścia) | Feed optimization (optymalizacja posuwu) | wyłączona |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Helix, promień dobrany do narzędzia (1 bez narzędzia); dostępne są także Plunge (zagłębianie), Ramp i Arc |
| Lead in (dobieg) / Lead out (wybieg) | Between passes (między przejściami) / Between levels (między poziomami) | Keep down (pozostań na dole) / Clearance plane (płaszczyzna odstępu bezpieczeństwa) |

Adaptive planuje każdy poziom przy stałym obciążeniu; poziom, którego planer nie przyjmie, jest obrabiany strategią Offset rings, a tor o tym informuje. Taki poziom zaczyna pierścienie tam, gdzie wskazuje **Pass starts at** (Inside lub Outside); przy ustawieniu Auto zachowuje kolejność Offset rings, a uwaga do toru podaje stronę. W Adaptive ustawienie **Method** wybiera Spiral lub Trochoidal. Trochoidal czyści każdy poziom pętlami, które pozostają wewnątrz obszaru tego poziomu. Pętle wchodzą w materiał własną linią śrubową wytaczania i łączą się po płaszczyźnie powrotu, więc na poziomie trochoidalnym ustawienia wejścia i połączeń nie są odczytywane. Poziom, którego pętle nie mogą obrobić, jest obrabiany według planu Spiral, a tor podaje jego Z. Powłoki odsunięte i obróbka zgrubna resztek zachowują Offset rings. **Offset shells** pozwala pierścieniom podążać za powierzchnią modelu między poziomami, więc stroma ścianka jest obrabiana jak przy strategii Waterline, a nie schodkowo. **Rest roughing** dodaje końcową serię poziomów o połowie kroku dla tego, co poziomy pozostawiają. **Feed optimization** przy cięższym skrawaniu zmniejsza posuw poniżej zaprogramowanego (nigdy nie zwiększa go powyżej).

**Największa szerokość frezowania.** Szerokość frezowania większa niż ta, którą czyści końcówka narzędzia, pozostawia grzbiety między rzędami w strategiach Zigzag i Auto albo słupek w środku pierścieni w strategii Waterline. Dlatego limit zależy od końcówki, a pierścienie przyjmują połowę szerokości frezowania rzędów:

| Narzędzie | Zigzag i Auto | Waterline |
|---|---|---|
| Frez trzpieniowy z płaskim czołem | średnica | połowa średnicy |
| Frez torusowy | płaska część (średnica minus dwa promienie naroża) lub 0.6 średnicy, zależnie od tego, która wartość jest większa | połowa tej wartości |
| Frez kulkowy | 0.6 średnicy | 0.3 średnicy |
| Frez składany o kącie przystawienia poniżej 90 stopni | płaska część na końcówce: 48.4 mm dla 45-stopniowego frezu do frezowania planowego, choć jego podana średnica to 60 mm | połowa płaskiej części na końcówce: 24.2 mm |

Frez kulkowy lub frez torusowy o dużym promieniu naroża pozostawia przy swoim limicie grzbiety o wysokości najwyżej jednej dziesiątej swojej średnicy.

Większa szerokość frezowania powoduje odmowę, która wymienia ją z nazwy ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (szerokość frezowania pozostawia pasy, których narzędzie nie może dosięgnąć)). Operacje Rotary Offset i Multi-Axis Rough mają te same limity.

Gdy **3D Adaptive** przechodzi awaryjnie na Offset rings, zgłasza ostrzeżenie **Adaptive fell back to Offset rings**, które liczy po jednym dla każdego poziomu zastępczego (i obszaru). Status na stronie operacji wymienia pod ostrzeżeniem każdą uwagę o przejściu awaryjnym: uwagi podają nazwę każdego obszaru i powód, dla którego planer adaptacyjny nie mógł go obrobić. Na przykład powłoka odsunięta zachowuje Offset rings, ponieważ uniesione ruchy powrotne planu adaptacyjnego są dowodzone na płaszczyźnie. Ostrzeżenie o przejściu awaryjnym ma charakter informacyjny: **postprocesowanie nie jest wstrzymywane**, ponieważ pierścienie nadal przechodzą weryfikację. Ostrzeżenie o kolizji lub wcięciu w część nadal blokuje postprocesowanie. Aby zmienić plan, sprawdź wymieniony obszar, dostosuj jego strategię lub parametry, a następnie wygeneruj ponownie.

**Przejazdy łączące obok pozostałego półfabrykatu.** Tam, gdzie wcześniejsza operacja pozostawiła półfabrykat na ściance (na przykład naddatek albo z powodu zbyt dużego narzędzia w narożniku), przejazd łączący, który schodzi w dół obok tej ścianki, nie przechodzi przez niego posuwem szybkim. Schodzi posuwem szybkim tuż nad pozostały półfabrykat i dalej porusza się z posuwem zagłębiania, po tej samej linii. Przy narzędziu kulistym lub torusowym liczy się także naroże narzędzia: szybki ruch, którego zaokrąglone naroże przeszłoby przez półfabrykat pozostały obok ścianki, jest wykonywany z posuwem w ten sam sposób. Informują o tym uwagi do toru, a Verify odrzuca i wskazuje z nazwy szybki ruch przez taki półfabrykat, który nadal znajduje się w programie.

**Częste odmowy:** "nothing to cut: the model fills the pocket at every level" (nie ma czego skrawać: model wypełnia kieszeń na każdym poziomie); "nothing left to cut - the operations ahead in the program already machined this area" (nie zostało nic do przejścia: wcześniejsze operacje w programie już obrobiły ten obszar); "helix radius must be positive and at most the tool radius" (promień linii śrubowej musi być dodatni i nie większy niż promień narzędzia); "optimal load must be in (0, 50] % of the tool diameter" (optymalne obciążenie musi mieścić się w dozwolonym przedziale procentowym średnicy narzędzia); "retract plane sits inside the material" (płaszczyzna powrotu leży wewnątrz materiału).

Gdy miejsce do obróbki pozostaje, ale frez się w nim nie mieści, komunikat odmowy podaje średnicę narzędzia i naddatek do pozostawienia. Użyj mniejszego narzędzia lub zmniejsz naddatek tylko wtedy, gdy pozwala na to zlecenie. Różni się to od przypadku, gdy model wypełnia każdy poziom i nie ma czego usuwać.

Przed wygenerowaniem pionowej operacji 3D Pocket CamCraft sprawdza, czy szerszy chwyt lub oprawka dosięgłyby materiału na poziomie **Bottom of Part Z**. Sam styk również powoduje odmowę. Komunikat wymienia narzędzie oraz pasmo jego chwytu lub oprawki: podnieś Bottom of Part Z albo użyj narzędzia o większym zasięgu. To ostrożne sprawdzenie głębokości nie uwzględnia wolnego miejsca z boku ani materiału usuniętego wcześniej, dlatego głęboka obróbka może zostać odrzucona nawet tam, gdzie z boku wydaje się być odstęp bezpieczeństwa.

3D Pocket przyjmuje punkt początkowy i punkt wyjścia. Na każdym poziomie narzędzie schodzi na pierwszym pierścieniu w punkcie najbliższym punktowi początkowemu. Rzędy zygzaka zaczynają się od bliższego końca. Operacja kończy się na ostatnim pierścieniu w punkcie najbliższym punktowi wyjścia. Niemożliwe wskazanie jest odrzucane z komunikatem, który je wymienia. Adaptive i Rest roughing odrzucają te wskazania z komunikatem, który je wymienia.

Okrągły poziom w strategii Adaptive otrzymuje krótką spiralę. Szum zaokrągleń przy odsuwaniu konturu nie daje już planu trzykrotnie za długiego.

Operacja resztkowa (3D Pocket, Multi-Axis Rough, resztkowa 2D Pocket lub 2D Adaptive) symuluje w swoim zadaniu w tle operacje, które ją poprzedzają. GUI i wywołania MCP nadal reagują, gdy operacja jest przygotowywana.

Gdy przejście wznawia się wewnątrz poziomu po przeskoku nad Retract Z lub Clearance Z (na przykład po drugiej stronie wyspy), CamCraft sprawdza, czy wcześniejszy prostoliniowy ruch skrawający na tej głębokości lub poniżej niej przeszedł już nad punktem wznowienia, co dowodzi, że cała tarcza narzędzia jest wolna od materiału (łuki nie dowodzą, że cała tarcza jest wolna). Jeśli nie dowiedziono, że cała tarcza jest wolna, a **Entry** nie ma wartości **Plunge**, CamCraft próbuje po kolei następujących sposobów zejścia, bez przecinania wcześniejszego ruchu i bez zagłębiania w pełny materiał: ustawionego w operacji **Entry** (**Helix**, **Ramp** lub **Arc**) z płaszczyzny przejścia powyżej; rampy zygzakowej wzdłuż przejścia (uwaga `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); albo prostego zagłębiania (uwaga `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Gdy **Entry** ma wartość **Plunge** przy narzędziu skrawającym w osi lub gdy dowiedziono, że cała tarcza jest wolna, przy wznowieniu następuje zagłębianie bez uwagi.

Jeśli w narzędziu opcja **Centre cutting (may plunge into solid)** jest wyłączona, przy wznowieniu przejścia wewnątrz poziomu sprawdzane jest także, czy wcześniejsze ruchy skrawające na tej głębokości lub poniżej niej usunęły materiał pod rdzeniem narzędzia (w promieniu połowy promienia narzędzia, czyli ćwierci średnicy narzędzia, od osi wznowienia). Gdy pod rdzeniem nadal jest pełny materiał, CamCraft próbuje użyć **Helix** lub rampy zygzakowej wzdłuż pierwszego przejścia i odrzuca operację, wymieniając ją z nazwy, jeśli żadne z nich się nie mieści (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Gdy wcześniejsze przejścia usunęły materiał pod rdzeniem, CamCraft i tak próbuje najpierw czystego **Helix** lub **Ramp**; jeśli żadne z nich się nie mieści, nie odrzuca operacji, lecz wykonuje zagłębianie nad oczyszczonym rdzeniem z uwagą `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Wskazane ściany ograniczają usuwanie materiału.** Operacja 3D Pocket z wybranymi ścianami czyści tylko obrys rzutu wskazanych ścian, wyznaczany tak jak w 3D Finish i przycięty do obszaru obróbki. Wybór, który nie może ograniczyć usuwania materiału, jest odrzucany z komunikatem, który go wymienia, a nie traktowany jako cały model: brak ściany, ścianka widziana krawędzią wzdłuż osi narzędzia, wskazania na kilku modelach lub obrys poza obszarem obróbki. Operacja 3D Pocket bez wskazań lub ze wskazaną całą bryłą czyści cały model. Kieszeń otwarta na krawędź części jest frezowana poza otwartą krawędź, tak jak w 2D Pocket; wcięcie węższe niż narzędzie jest odrzucane z komunikatem, który je wymienia.

**Narzędzie nieskrawające w osi (frez do frezowania planowego).** CamCraft wchodzi na każdy poziom w następującej kolejności: z wolnej przestrzeni, poza częścią, a potem posuwem z boku; w przeciwnym razie rampą; nigdy przez zagłębianie w metal. Operacja 3D Pocket na całym modelu rozpoczyna każdy poziom zagłębianiem w wolnej przestrzeni poza półfabrykatem przy każdym takim narzędziu, w planach Adaptive oraz w Offset rings i Waterline rozpoczynanych **Outside**. **Stock to leave** poszerza ten pas wolnej przestrzeni, więc przy pozostawionym naddatku wejście na poziom nadal następuje z wolnej przestrzeni. Wewnątrz poziomu przejście wznawiane po uniesieniu najpierw schodzi na najbliższym, w odległości do jednej średnicy narzędzia, końcu wcześniejszego prostoliniowego przejścia, gdzie obszar pod tarczą narzędzia jest już oczyszczony, i stamtąd wchodzi z posuwem; gdy nie dowiedziono istnienia takiego końca, obowiązuje opisana wyżej zasada wejścia. Przejazd łączący lub wznawiający nigdy nie przecina posuwu wykonanego już na głębokości tego poziomu. Narzędzie może też wykonać zagłębianie tam, gdzie wcześniejsza część programu (lub własny etap resztkowy operacji, w jego przejściu zgrubnym) usunęła wszystko pod jego tarczą, więc frez do frezowania planowego wykonujący obróbkę wykańczającą po zgrubnej schodzi prosto tam, gdzie obróbka zgrubna usunęła półfabrykat, zamiast schodzić rampą od góry.

Na poziomach Offset rings i Waterline rozpoczynanych **Outside** do pierścienia, do którego sięga wolna przestrzeń obok półfabrykatu, narzędzie wchodzi z boku: schodzi w dół w wolnej przestrzeni obok półfabrykatu i wchodzi po linii prostej od najbliższej krawędzi półfabrykatu, zamiast rampy lub linii śrubowej. Takie dojście jest stosowane tylko wtedy, gdy dowiedziono, że nie koliduje z konturem półfabrykatu w żadnym jego miejscu i nie przecina własnego przejścia tego poziomu; w przeciwnym razie pierścień zachowuje wejście opisane wyżej. Pierścienie tych poziomów są zapisywane przez postprocesor jako dopasowane łuki, a nie jako wiele krótkich odcinków.

Gdy opcja **Entry positions (pre-drilled)** jest włączona, na każdym poziomie zwykłej drabinki poziomów następuje zagłębianie prosto w dół w sprawdzony otwór operacji Drill wykonanej wcześniej w tym samym zamocowaniu; zobacz [Wejście w nawiercony otwór](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Poziomy Waterline obróbki zgrubnej kieszeni 3D w CamCraft usuwające półfabrykat nad zakrzywioną powierzchnią kopuły](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Przykłady**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Widok równoległych przejść obróbki wykańczającej biegnących po zakrzywionej powierzchni.](../../../operation-paths.svg#Finish3D)

**Zastosowanie:** obróbka wykańczająca powierzchni 3D frezem kulkowym, z zadaną tolerancją. Jeden rodzaj operacji obejmuje wszystkie wzory obróbki wykańczającej; wzór dobierz do ukształtowania powierzchni. Używaj tej operacji po obróbce zgrubnej części operacją 3D Pocket.

**Wskazania:** nie są potrzebne; tor obejmuje cały model. Przy ustawieniach Boundary tor dla całego modelu jest przycinany do obszaru, opuszcza go i wraca do niego przez płaszczyznę odstępu bezpieczeństwa.

**Do not touch** w **Geometry > Boundary > Boundaries** chroni w 3D Finish także ściany modelu i łańcuchy krawędzi. Wybierz **Pick protected**, wskaż elementy, wybierz **Done**, ustaw **Clearance**, a następnie naciśnij **Apply**. CamCraft ogranicza obszar obróbki wykańczającej tak, aby cały zespół narzędzia (ostrza, chwyt i oprawka) nie dotykał chronionych elementów od głębokości przejść aż do płaszczyzny odstępu bezpieczeństwa. Odstęp bezpieczeństwa dodaje się do dodatniej wartości **Stock to leave**. Końcowe sprawdzenie obejmuje przejścia, wejścia, uniesienia i przejazdy łączące posuwem szybkim; niebezpieczny tor jest odrzucany i nie można go przetworzyć postprocesorem. Chronione elementy pozostają podświetlone, dopóki operacja jest zaznaczona.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Top Z (górne Z) / Bottom Z (dolne Z) | góra modelu / dół modelu: płaszczyzna pierwszego pierścienia i płaszczyzna ostatniego poziomu |
| Heights (wysokości) | Hop below clearance (przeskok poniżej bezpiecznej wysokości; Retract Z) | wyłączona |
| Passes (przejścia) | Pattern (wzór) | Parallel |
| Passes (przejścia) | Cusp height (wysokość grzbietu) | 0.05 |
| Passes (przejścia) | Chord tolerance (tolerancja cięciwy) | Auto: jedna czwarta wysokości grzbietu |
| Passes (przejścia) | Stepover (szerokość frezowania) | Auto: z wysokości grzbietu i narzędzia według zależności dla grzbietów |
| Passes (przejścia) | Minimum step (minimalny krok) | Auto |
| Passes (przejścia) | Ramp between lines (rampa między liniami) / Ramp ring entries (wejścia rampą na pierścienie) | wył. / wył. |
| Passes (przejścia) | Ramp angle (kąt rampy, przy wejściu rampą) | 45° |
| Passes (przejścia) | Steep stepover (szerokość frezowania na stromych obszarach, tylko Steep and shallow) | Auto |
| Passes (przejścia) | Reference ball (kula odniesienia, tylko Pencil) | Brak: każdy wklęsły narożnik |
| Feeds (posuwy) | Boundary pass first (najpierw przejście po granicy, tylko Parallel) | wyłączona |
| Feeds (posuwy) | Boundary feed (posuw na granicy, przy przejściu po granicy) | Auto: posuw operacji |

**Boundary pass first** wykonuje jedno przejście wzdłuż krawędzi rastra Parallel przed jego liniami, z posuwem **Boundary feed**. Każda linia zaczyna się wtedy w materiale, który to przejście już obrobiło, więc zbiera tylko swoją szerokość frezowania. Przejście biegnie po prostokącie otaczającym linie rastra. Ma następujące ograniczenia:

- Działa tylko ze wzorem Parallel. Każdy inny wzór jest odrzucany, gdy pole jest zaznaczone.
- Wymaga narzędzia kulistego. Płaski frez trzpieniowy lub frez torusowy jest odrzucany, gdy pole jest zaznaczone.
- Prostokąt musi być krawędzią obszaru, który obrabiają linie. Obszar okrągły lub w kształcie litery L albo kierunek obrócony względem boków obszaru jest odrzucany: przejście zostawiłoby część krawędzi nieobrobioną. Komunikat wskazuje punkt, do którego przejście nie dochodzi.
- Punkty początkowy i wyjścia są odrzucane, gdy pole jest zaznaczone.
- Ustawienia granic, wskazane ściany i elementy **Do not touch** przycinają to przejście tak jak każdy inny ruch. Przejście nie biegnie wzdłuż krawędzi, którą tworzą. Jeśli wcinają się w raster, operacja jest odrzucana, gdy to pole jest zaznaczone: złagodź te ograniczenia albo odznacz pole.

Odznacz pole, aby wygenerować operację bez tego przejścia.

**Chord tolerance** ogranicza błąd, z jakim dopasowane linie i łuki odwzorowują model. Jest to ustawienie niezależne od **Cusp height**, które decyduje o odstępach między przejściami. Ten wiersz jest ukryty dla Pencil, Corner i Geodesic, które nie używają tego ustawienia.

Dla wzorów, które po płytkich przejściach dodają pierścienie na ściankach, domyślną wartością **Passes > Steep flanks** jest **Waterlines**. Wybierz **Leave uncut** (`waterlines: false`), aby pominąć pierścienie na bokach bardziej stromych niż 45°. Operacja ostrzega, że strome boki pozostają nieobrobione. Przed następną operacją sprawdź, ile materiału półfabrykatu pozostało. Generowanie odrzuca operację, jeśli nie ma żadnego płytkiego przejścia. Waterline, Blend i Morph wymagają tych pierścieni.

**Fill openings** ma domyślnie wartość **Off**: tor podąża za modelem, razem z otworami i wszystkim innym. Po podaniu szerokości zamknięte otwory i kieszenie, do których nie może wejść dysk o tej szerokości, zostają przykryte na swoim obrzeżu pokrywą, więc przejścia przebiegają nad nimi, a ich ścianki pozostają nieobrobione. Pokrywa przechodzi przez otwarcie zgodnie z otaczającą powierzchnią, więc przejścia pozostają nad nim gładkie. Tam, gdzie obrzeże jest zbyt wysokie, zbyt szerokie lub ma za mało punktów do takiego dopasowania, otwarcie zachowuje płaską pokrywę, a uwaga dotycząca toru podaje, dla ilu otwarć tak się stało. Kontrola wcięć w model nadal używa rzeczywistego modelu. Geodesic, Pencil i Corner nie potrafią wypełniać otwarć i są odrzucane, a komunikat wymienia je z nazwy; odznacz **Fill openings** albo wybierz inny wzór.

Gdy **Ramp ring entries** jest włączone, rampa pierścienia, której nie da się wykonać, powoduje odrzucenie operacji; nie jest zastępowana prostym zagłębianiem, ponieważ nic nie dowodzi, że zagłębianie omija pozostały materiał półfabrykatu. Komunikat o odmowie podaje wysokość odrzuconej rampy ("ramp entry at z ... refused"). Zastosuj dojście, którego bezpieczeństwo zostało wykazane, albo inną strategię obróbki wykańczającej.

**Gap link** (`gap_link`) określa, jak 3D Finish przechodzi przez przerwę między przebiegami po powierzchni. **Jump**, wartość domyślna, zachowuje przeskok z powrotem narzędzia. **Straight** próbuje utworzyć połączenie z posuwem roboczym na wysokości wierzchołka narzędzia z obu przebiegów i sprawdza względem modelu obszar zakreślany przez kulę. Tam, gdzie taka linia wcięłaby się w model, CamCraft zachowuje połączenie Jump. Straight nie gwarantuje więc ciągłego posuwu przez każdą przerwę. Ten wybór dotyczy przebiegów rastra; pierścienie geodezyjne zachowują swoje przeskoki. Starsze projekty zachowują Jump.

Gdy **Hop below clearance (Retract Z)** jest włączone, połączenie między dwoma pierścieniami na tym samym poziomie przebiega na wysokości powrotu. CamCraft sprawdza to połączenie względem modelu z użyciem obszaru zakreślanego przez kulę. Jeśli połączenie dotknęłoby modelu, przebiega zamiast tego na wysokości odstępu bezpieczeństwa. Zmienia się tylko wysokość tego połączenia. Połączenie, które omija model, zachowuje wysokość powrotu. Zejście do następnego pierścienia jest sprawdzane od wysokości, której używa to połączenie.

Dla narzędzia typu frez kulkowy nie ma głębokości skrawania: poziomy schodzą o 2 x sqrt(promień narzędzia x Cusp height), więc grzbiet pod kulą ma wysokość w przybliżeniu równą Cusp height (nieco większą przy dużej wartości Cusp height).

**Frez trzpieniowy płaski lub z promieniem naroża (tylko Waterline).** Wybierz wzór Waterline i podaj **Stepdown**. Każdy poziom od Top do Bottom jest obrabiany jako pełne pętle wokół części ruchami prostoliniowymi, zaplanowanymi z uwzględnieniem rzeczywistego kształtu frezu, więc na łagodnie nachylonych obszarach między poziomami pozostają ślady stopni. Narzędzie wykonuje szybki ruch nie niżej niż 1 mm nad najwyższym punktem modelu i półfabrykatu, a stamtąd porusza się w dół i w górę z posuwem. Poziomy są planowane na zaimportowanej siatce i względem niej sprawdzane, tak jak dla kuli: domyślna siatka STEP może odstawać do 0.005 mm do wnętrza od rzeczywistej powierzchni, więc tor, który nie narusza siatki, może wchodzić w model CAD co najwyżej na taką głębokość. Verify sprawdza te przejścia pod kątem wcięć w model z użyciem rzeczywistego frezu i mierzy pozostawiany przez nie materiał. Ślady stopni między poziomami są pokazywane jako uwaga o grzbietach i nie wstrzymują postprocesowania, więc czysty Waterline przechodzi przez postprocesor. Materiał pozostający w narożu ciaśniejszym niż frez jest wskazywany w komunikacie ("... mm left near move <n> where the flat or bull-nose cannot form the model") i wstrzymuje postprocesowanie: użyj narzędzia, którego promień mieści się w tym narożu. Każdy inny wzór odrzuca te narzędzia, a komunikat wymienia to z nazwy. Dla tych narzędzi są również odrzucane, z wymienieniem z nazwy w komunikacie: wypełnianie otwarć, wejścia po rampie, proste połączenia przez przerwy, podana tolerancja cięciwy, ustawienia obszaru, wskazane ściany, elementy 'Do not touch' oraz wskazania punktu startu lub wyjścia.

![Przejścia równoległej obróbki wykańczającej 3D w CamCraft płynnie biegnące po kulistej kopule, wykonywane narzędziem frez kulkowy](../../../images/guide/op-3d-finish-parallel.png)

Wzory, w kolejności z listy Pattern:

- **Waterline:** poziome pierścienie tylko na ściankach.
- **Parallel**, **Parallel - multi**, **Scallop:** najpierw linie po płaskich obszarach (wzdłuż jednej osi, obu osi lub po przekątnych), potem pierścienie obrabiają ścianki. **Ramp** to Parallel ze stale włączonymi pochyłymi wejściami.
- **Radial**, **Spiral**, **Morphed spiral:** cięciwy przez środek, jedna krzywa zwijająca się do środka lub ta krzywa z odstępami zależnymi od nachylenia pod nią.
- **Contour**, **Project:** współśrodkowe pętle konturu modelu albo ten kontur zrzutowany na powierzchnię.
- **Steep and shallow:** pierścienie omijają łagodnie nachylone obszary, a ścianki mają własny odstęp (Steep stepover).
- **Blend:** linie obejmują płaskie obszary, a pierścienie każdy przebieg na obszarach o nachyleniu powyżej 30 stopni, więc pas do 45 stopni jest obrabiany przez jedne i drugie, a schodkowa linia styku zostaje zebrana.
- **Flat:** tylko płaskie dna.
- **Pencil**, **Corner:** wzdłuż każdego wklęsłego naroża, z usunięciem tego, co zostawia tam grubsza kula odniesienia (Pencil) lub własna kula operacji (Corner).
- **Geodesic:** pierścienie rozchodzące się po powierzchni od otwartej krawędzi modelu. Zamknięta bryła nie ma otwartej krawędzi i jest odrzucana.
- **Morph:** pierścienie waterline oraz krzywa prowadząca w połowie odległości między każdą parą poziomów.
- **Flow:** linie wzdłuż naturalnego kierunku włókien samej powierzchni; na obszarach bez takiego kierunku przechodzą w prosty raster.

**Częste odmowy:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"; "3D finish tolerance ... mm reaches the scallop ceiling"; "no surface reaches within one ball radius of the requested depths"; "... needs ... levels (cap ...): refine the spacing or the tolerance"; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"; "geodesic needs an open boundary to march from - this model is a closed shell"; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"; "pencil reference diameter ... does not exceed the op's ball".

3D Finish przyjmuje punkt startu i punkt wyjścia. Wybierają one naroże rastra Parallel, w którym zaczyna się przejście i w którym kończy się jego ostatnie przejście. Wskazanie, którego raster nie może zachować, jest odrzucane, a komunikat wymienia je z nazwy. Przejście wykańczające, które kończy się na ściance, może wykonać powrót: kontrola nie traktuje już tego powrotu jako szybkiego ruchu w części.

<a id="deburr"></a>

## Deburr (gratowanie)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Widok toru narzędzia biegnącego wzdłuż odsłoniętych krawędzi modelu 3D.](../../../operation-paths.svg#Deburr)

**Przeznaczenie:** łamanie odsłoniętych krawędzi modelu frezem do fazowania: obrzeża otwartego modelu lub wypukłego załamania, w którym spotykają się dwie ściany. Stożek przylega do łamanej krawędzi. Wybierz tę operację zamiast 2D Chamfer do lekkiego załamania własnych krawędzi modelu na dowolnej wysokości; wybierz 2D Chamfer do fazowania o podanej szerokości i kącie na wskazanych krawędziach.

**Wskazania:** łańcuchy krawędzi wybierają tylko odsłonięte krawędzie należące do tych łańcuchów. Przy całym modelu lub wskazaniach niezawierających łańcucha krawędzi operacja gratowanie sama znajduje krawędzie. Wskazania ścian określają model; nie ograniczają przejazdu do danej ściany. Ustawienia granic są odrzucane: nie ma obszaru do ograniczenia. Wymiary i liczba przejść znajdują się na karcie Geometry; nie ma osobnej karty Passes ani Lead in / Lead out.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Break mode (tryb łamania krawędzi) | Constant width (lub Constant depth) |
| Geometry | Break width (szerokość załamania) | 0.5; widoczne w trybie Constant width |
| Geometry | Break depth (głębokość łamania krawędzi) | 0.25; widoczne w trybie Constant depth |
| Geometry | Break profile (profil łamania krawędzi) | Chamfer (fazowanie; Round jest odrzucane przy obecnym frezie do fazowania) |
| Geometry | Number of passes (liczba przejść) | 1 (od 1 do 100) |
| Geometry | Minimum edge angle (minimalny kąt krawędzi) | 40 stopni dla nowej operacji |
| Geometry | Skip round holes (pomijanie okrągłych otworów) | wyłączone; opcjonalnie minimalna i maksymalna średnica otworu |
| Geometry | Unreachable edges (nieosiągalne krawędzie) | Pomiń z uwagą (lub Odmów) |
| Heights (wysokości) | Window Top Z / Window Bottom Z | góra modelu / dół modelu |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Na karcie **Geometry** opcja **Constant width** utrzymuje stałą **szerokość cięciwy** fazowania w poprzek krawędzi. **Constant depth** utrzymuje stałą głębokość mierzoną prostopadle od pierwotnej krawędzi do powierzchni fazowania. Żadna z tych wartości nie jest bezpośrednim przesunięciem wierzchołka narzędzia w Z: CamCraft wyznacza styki stożka z obiema przyległymi ścianami. Obrzeże otwartego modelu korzysta z prostopadłej, wirtualnej drugiej ściany. Ściana bez prawidłowego styku ze stożkiem jest odrzucana, zamiast otrzymać przybliżone przejście.

Na przykład cięciwa 0.5 mm na krawędzi 90-degree daje prostopadłą głębokość załamania 0.25 mm. Ustaw **Number of passes** na 2, aby dojść do tego załamania w dwóch równych stopniach wielkości, od płytkiego do pełnego. Przed ponownym wejściem po każdym przejściu następuje powrót na odstęp bezpieczeństwa. **Constant width** pomija kliny ostrzejsze niż 30 stopni; **Constant depth** pomija kliny bardziej rozwarte niż 150 stopni. Uwagi do toru zgłaszają te pominięte krawędzie.

Płaszczyzny **Window Top Z / Window Bottom Z** ograniczają końcówkę narzędzia, a nie samą krawędź. Krawędź wychodząca poza okno jest przycinana wzdłuż własnej linii. Każde przejście musi się zmieścić: "a pass leaves the tip window" (przejście wychodzi poza okno końcówki) oznacza, że trzeba poszerzyć okno lub użyć mniejszej liczby przejść. **Round** pozostaje niedostępne z frezem do fazowania o ostrym stożku: "a Round break profile needs a ball-tipped cutter" (profil załamania Round wymaga frezu z kulistą końcówką); wybierz **Chamfer**.

**Niezgodna wstecz zmiana pliku:** format projektu w wersji 76 zapisuje nowy sposób wymiarowania załamania. Wczytanie operacji gratowania z wersji 75 lub wcześniejszej mnoży jej dawną szerokość przez sqrt(2), przeliczając dawne cofnięcie na szerokość cięciwy na krawędzi 90-degree, i wybiera jedno przejście fazowania Chamfer w trybie Constant width. Na przykład dawna szerokość 0.5 mm staje się w przybliżeniu 0.7071 mm. Starsze kompilacje nie mogą odczytać nowszego formatu projektu; w razie potrzeby zachowaj starszą kopię i przed postprocesowaniem wygeneruj operację gratowania ponownie, aby sprawdzić jej rzeczywiste styki ze ścianami.

Na karcie Geometry opcja **Exclude the picked edges** dodaje wybrane łańcuchy krawędzi do listy wykluczonych. Wykluczone krawędzie pozostają ostre, także wtedy, gdy są jednocześnie wybrane do obróbki. Brakujący wykluczony łańcuch powoduje odmowę, która podaje jego nazwę.

Minimalny kąt krawędzi usuwa z automatycznego zestawu krawędzi płytkie wypukłe załamania powierzchni. Filtr otworów pomija, czyli pozostawia bez obróbki, rozpoznane krawędzie okrągłych otworów, których średnica mieści się w podanym zakresie. Te dwa filtry nie usuwają krawędzi wybranej jawnie. Każda pominięta grupa daje uwagę do toru. Starsze pliki bez minimalnego kąta zachowują zero stopni, więc ich automatyczny zestaw krawędzi się nie zmienia. Zapisany wybór łańcuchów krawędzi obrabia teraz tylko te krawędzie i wymaga jednorazowego ponownego wygenerowania.

Ustawienie **Unreachable edges** dotyczy krawędzi bardziej stromych, niż stożek może dosięgnąć. **Skip with note** pozostawia je i zgłasza liczbę pominiętych. **Refuse** zatrzymuje generowanie, podaje ich liczbę i nie pozostawia żadnego toru. Krawędzie poza oknem wysokości nie są liczone. Przed postprocesowaniem przeczytaj uwagi.

**Częste odmowy:** "Deburr rides its cone over the edge - it needs a chamfer mill" (gratowanie prowadzi stożek po krawędzi - wymaga frezu do fazowania); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (załamanie sięga w górę boku stożka dalej, niż pozwala długość ostrza narzędzia); "deburr found no exposed edge inside the programmed window" (gratowanie nie znalazło odsłoniętej krawędzi w zaprogramowanym oknie); "deburr clearance plane below the window top - the plunge would start inside the cut" (płaszczyzna odstępu bezpieczeństwa gratowania leży poniżej góry okna - zagłębianie zaczęłoby się wewnątrz przejścia).

Gratowanie przyjmuje punkt startowy i punkt wyjścia. Łańcuch najbliższy punktowi startowemu jest obrabiany jako pierwszy, od swojego najbliższego końca. Łańcuch najbliższy punktowi wyjścia jest obrabiany jako ostatni. Niemożliwy wybór powoduje odmowę, która go wskazuje po nazwie. Dotyczy to także punktu startowego i punktu wyjścia na jednym łańcuchu, gdy pozostają inne łańcuchy.

## Na modelu o obniżonej dokładności

Model STEP zaimportowany mniej dokładnie, niż obiecuje importer, jest oznaczany jako model o obniżonej dokładności. Operacje 3D Pocket i 3D Finish są nadal sprawdzane względem niego, z tolerancjami zaostrzonymi o tyle, o ile jest mniej dokładny: bardziej rygorystycznie, nigdy łagodniej. Gdy nadmiar zużywa całą tolerancję (dla 3D Finish jest to własna wartość Cusp height tej operacji), postprocesor odrzuca operację: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (model zaimportowano zbyt zgrubnie, aby go zweryfikować; zaimportuj ponownie z większym limitem ścianek STEP). Kontrole gratowania jeszcze nie odczytują tego nadmiaru, więc gratowanie jest odrzucane na każdym modelu o obniżonej dokładności: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (tego rodzaju operacji nie można względem niego zweryfikować; zaimportuj ponownie z większym limitem ścianek STEP).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

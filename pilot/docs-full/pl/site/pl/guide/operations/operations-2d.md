+++
title = "Operacje frezowania 2D"
description = "Po jednej sekcji dla każdego rodzaju frezowania 2D i obróbki otworów: do czego służy, jego najważniejsze ustawienia i wartości domyślne, co się w nim wybiera oraz odmowy, które można napotkać najczęściej."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona to dokumentacja referencyjna rodzajów operacji z grup **Milling 2D** i **Drilling** na wstążce [operacji](@/guide/operations/_index.md) (operację Probe opisano na stronie [Sondowanie](@/guide/operations/operations-probing.md)). Same karty oraz to, co wskazuje kliknięcie, opisano na tamtej stronie; ogólne znaczenie odmowy wyjaśnia strona [Jak czytać odmowę](@/guide/reference/refusals.md).

Długości są podane w mm (w calach w dokumencie calowym), a posuwy w mm/min (in/min). Nowo utworzona operacja rozpoczyna z następującymi wartościami domyślnymi: posuw 1200, posuw zagłębiania 300, włączone frezowanie współbieżne, odstęp bezpieczeństwa 25 nad górą półfabrykatu, góra na górze modelu, dół na dole modelu, głębokość skrawania 5, szerokość frezowania 3 oraz, jeśli dany rodzaj ją ma, płaszczyzna powrotu 10 nad górą półfabrykatu. Operacja, której rodzaj zmieniono, zachowuje wartości, które już miała. Operacje Pocket, 2D Adaptive i 2D Offset utworzone z narzędziem ustawiają wielkość linii śrubowej wejścia na 0.4 x promień narzędzia.

Każdy rodzaj operacji sprawdza swoje narzędzie. Operacje Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular i Bore pracują frezem trzpieniowym płaskim lub z promieniem naroża; operacja Slot z parametrem **Floor radius** (rowek o zaokrąglonym dnie) pracuje frezem trzpieniowym kulistym; Trace i Engrave przyjmują dowolny frez lub narzędzie w kształcie stożka; V-Carve przyjmuje wyłącznie frez do fazowania (V-bit); Slot Undercut przyjmuje wyłącznie frez do rowków teowych, frez do rowków wpustowych, frez na jaskółczy ogon lub frez typu lollipop. Niewłaściwe narzędzie jest odrzucane komunikatem, który wymienia je z nazwy ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a gdy dokument nie ma odpowiedniego narzędzia, pojawia się komunikat, aby dodać je do biblioteki narzędzi.

Za pomocą Ctrl+kliknięcia można zbudować wybór elementu z wielu krawędzi. CamCraft przyjmuje pierwszą krawędź, nawet jeśli sama nie może ona wyznaczyć obszaru; ukończony wybór sprawdza **Generate**. Aktywny wiersz Boundary przyjmuje ściany i krawędzie niezależnie od trybu wskazywania ustawionego na pasku narzędzi. Jego otwarta granica może zawierać oddzielne łańcuchy, które zachowują obszar między nimi. Łańcuchy przecinające się, stykające się lub niejednoznaczne są odrzucane; operacja Contour nadal prowadzi narzędzie po jednym otwartym łańcuchu granicznym. Granice Include i Exclude muszą pozostać zamknięte. Granicą Include lub Exclude może być też zamknięty łańcuch albo cała warstwa umieszczonego szkicu DXF. Otwarty łańcuch w tym miejscu jest odrzucany komunikatem, który go nazywa ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Granica albo ogranicza tor, albo jest odrzucana. W operacji czyszczącej, takiej jak 2D Pocket, granica Include leżąca w całości wewnątrz już obrobionego obszaru "adds no area, so it limits nothing" (nie dodaje obszaru, więc niczego nie ogranicza) i przy generowaniu jest odrzucana komunikatem, który ją nazywa: aby utrzymać przejście wewnątrz tej pętli, należy zamiast tego ustawić ją jako **Boundary**. Granica widziana z boku wzdłuż osi narzędzia operacji nie ogranicza tam żadnego obszaru i jest odrzucana przy jej ustawianiu. Tor narzędzia zapisany przed wprowadzeniem tej reguły jest jeden raz oznaczany jako **Stale** i generuje się ponownie.

W **Geometry > Boundary > Tool** pole **Inside boundary offset** przesuwa wskazaną krawędź lub pętlę ściany przed zastosowaniem ograniczenia narzędzia: wartość dodatnia powiększa obszar na zewnątrz, a ujemna go zmniejsza. Pole **Outside boundary offset** przesuwa tylko ograniczenie otwartej granicy od strony półfabrykatu; wskazana krawędź pozostaje na miejscu. Na przykład korekcja Outside boundary offset -2 mm przyciąga puste przejścia o 2 mm do wewnątrz, nie przesuwając krawędzi od strony części. Zamknięty obszar nie ma strony zewnętrznej, więc to ustawienie nie ma tam żadnego wpływu. Granice przecinające się lub niejednoznaczne nadal powodują odmowę; należy poprawić wskazania, zamiast dodawać korekcję.

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

<a id="dxf-profiles"></a>

## Profile DXF

Profil DXF należy do półfabrykatu danego zamocowania; nie jest modelem bryłowym. Zobacz [Umieszczanie profilu DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Operacja 2D może wskazać ten profil jako swoje źródło. **Operacje 2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive i 2D Offset generują tor ze wskazanych łańcuchów lub warstw.** Pozostałe rodzaje operacji 2D, w tym Face, odmawiają komunikatem z nazwą i nie tworzą toru narzędzia. Operacje 2D Contour, 2D Chamfer, Trace i Engrave generują też tor z całego profilu. Fazowanie (Chamfer) wymaga zamkniętych narysowanych łańcuchów: otwarty rysunek nie wyznacza strony materiału. Aby wykonać fazowanie otwartej krawędzi części, należy zamiast tego wskazać tę krawędź na modelu; otwarta krawędź modelu przyjmuje stronę od ścianki pod nią. Operacje Contour, Trace i Engrave obsługują też otwarte łańcuchy, z własnymi ograniczeniami. Cały profil jest odrzucany jako źródło operacji 2D Pocket, Adaptive i Offset. Zamiast niego należy wskazać właściwe zamknięte łańcuchy lub warstwę. Operacje Slot i Trochoidal slot wymagają jednego wskazanego obrysu rowka lub jednej linii osiowej, a nie całego profilu. Jedna operacja obrabia jeden łańcuch: należy utworzyć po jednej operacji dla każdego rowka z warstwy. Linia osiowa może być prosta lub zakrzywiona (odcinki i styczne łuki, zobacz Slot poniżej). Zamknięty łańcuch jest zawsze odczytywany jako obrys rowka, nigdy jako linia osiowa. Operacja Wire Contour, spoza grupy frezowania, obsługuje jeden wskazany zamknięty łańcuch, z zastrzeżeniem kontroli drutu i półfabrykatu. Profil nie ma góry ani dołu modelu: należy użyć odniesień wysokości od półfabrykatu lub stałych. Pochylone operacje 3+2 na profilach są odrzucane.

W przypadku operacji [2D Chamfer](#2d-chamfer) narysowany łańcuch nie daje przyzwolenia na fazowanie części, która ma zostać zachowana. Kontrola nakładania się, obejmująca cały wybór, korzysta z próbkowanych obszarów, z opisaną niżej tolerancją dla krzywych i siatki. Nie jest to dokładny test przecięć pierwotnych krzywych. Odrzucane są również łańcuchy identyczne oraz zagnieżdżone łańcuchy o wspólnej granicy. Kontrole te są wykonywane przed generowaniem przy każdej korekcji wierzchołka i dla każdej strony materiału, w tym Auto. Próbkowane obszary rozłączne, ściśle zagnieżdżone, stykające się krawędzią i stykające się w punkcie pozostają dopuszczalne, z zastrzeżeniem opisanych niżej kontroli strony, narzędzia i miejsca na korekcję. Krzywe analitycznie zagnieżdżone, leżące bliżej siebie niż błąd ich próbkowania, mogą mieć przecinające się próbkowane granice i zostać odrzucone. Drobne artefakty siatki mogą też zmienić rzeczywiste zetknięcie w odmowę z powodu pokrywających się granic; nie ma gwarancji, że dla każdego rzeczywistego zetknięcia lub każdej zagnieżdżonej krzywej tor zostanie wygenerowany.

## Floor stock (naddatek na dnie)

W **Heights** w operacji **Face**, **2D Contour (zarys)** lub **2D Pocket** można ustawić **Floor stock (naddatek na dnie)**, aby skorygować ostatni poziom skrawania. Wartość dodatnia pozostawia materiał powyżej **Bottom Z** lub **Cut Z**. Wartość ujemna powoduje skrawanie poniżej tej wysokości tam, gdzie pozwalają na to kontrole części, półfabrykatu i uchwytu obróbkowego. Wartość zero zachowuje zwykłe poziomy skrawania. **Stock to leave** nadal określa radialny naddatek na ściance. CamCraft odrzuca ostatni poziom leżący na wysokości **Top Z** operacji lub powyżej niej. Przy niezerowym naddatku w operacji **Face** należy włączyć **Stage down to Cut Z** oraz ustawić **Top Z** i **Stepdown**. **Top Z** daje programowi CamCraft jednoznaczną granicę dla ostatniego przejścia. W operacji **Face** na jednej płaszczyźnie, bez **Top Z**, należy pozostawić **Floor stock (naddatek na dnie)** równe zero.

Starsze projekty i receptury skrawania bez zapisanego **Floor stock (naddatek na dnie)** wczytują się z wartością zero. Biblioteka zawierająca jakikolwiek niezerowy naddatek używa receptur skrawania w wersji 2. Starszy CamCraft odrzuca całą bibliotekę, dopóki którakolwiek receptura w niej ma niezerowy naddatek. Biblioteka wyłącznie z zerowymi naddatkami używa wersji 1.

## Face (frezowanie planowe)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Widok z góry równoległych przejść frezowania planowego po górze półfabrykatu.](../../../operation-paths.svg#Face)

**Zastosowanie:** usuwanie półfabrykatu znajdującego się nad częścią, zwykle jako pierwsza operacja. Nowe frezowanie planowe wykonuje przejścia warstwami od góry półfabrykatu w dół do góry części. Punkt początkowy i wyjście mają ustawienie **Automatic**. W otwartej grupie **Geometry** **Pick start** lub **Pick exit** i kliknięcie części lub półfabrykatu zapisują punkt; generator przyciąga go do narożnika ściany. **Type X Y** zaczyna od narożnika automatycznego. Tę operację należy wybrać zamiast kieszeni, gdy obszarem do usunięcia jest cała góra półfabrykatu, a nie region wewnątrz części.

**Wskazania:** nie są potrzebne. Domyślnie frezowanie planowe obejmuje cały obrys półfabrykatu; wskazania ograniczają je do mniejszego obszaru.

Po wskazaniu ściany legenda wysokości w oknie widoku pokazuje wiersz **Picked face** pod **Cut**: wysokość ściany i półfabrykat nad nią. Wiersz nie zmienia żadnej wysokości. Jeśli wskazanie nie wyznacza płaszczyzny, wiersz podaje przyczynę i informuje, co należy wskazać zamiast tego. Na przykład "open body" (otwarta bryła) ma dziurę w siatce: należy naprawić siatkę lub wskazać ścianę zamkniętej bryły. W wąskim widoku wiersz zajmuje dwie linie albo pokazuje tylko wysokość lub przyczynę.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Cut Z | góra modelu + 0 (góra półfabrykatu + 0, gdy nie wczytano części) |
| Heights (wysokości) | Stage down to Cut Z (Top Z, Stepdown) | włączone: Top Z puste (od góry półfabrykatu), głębokość skrawania 0.5 mm |
| Heights (wysokości) | Floor stock (naddatek na dnie) | 0 |
| Passes (przejścia) | Stepover (szerokość frezowania, odstęp w Y) | 3 |
| Passes (przejścia) | Holes (otwory) | Lift over (lub Cut across air, lift over islands; Cut straight through) |
| Passes (przejścia) | Pass starts at (początek przejść) | Auto, nieużywane: rzędy biegną od krawędzi do krawędzi, więc nie ma kolejności od wewnątrz ani od zewnątrz |

Na karcie **Passes** należy włączyć **Arc turns at row ends**, aby zaokrąglić nawroty między rzędami frezowania planowego. Przy **Arc radius = half the row spacing** nawrót jest półokręgiem tam, gdzie się on mieści. Aby ustawić mniejszy **Arc radius**, należy odznaczyć to pole wyboru. Tam, gdzie jest miejsce, CamCraft łączy dwa ćwierćłuki ruchem prostym poza obszarem frezowania planowego.

Opcja **Do not touch** znajduje się w **Geometry > Boundary > Boundaries**. Wybierz **Pick protected**, wskaż ściany modelu lub łańcuchy krawędzi, a następnie wybierz **Done** i naciśnij **Apply**. **Clearance** dodaje odstęp bezpieczeństwa wokół całego zespołu narzędzia (rowki wiórowe, chwyt i oprawka). Rzędy frezowania planowego kończą się przed elementami chronionymi, gdy na każdym poziomie zostaje bezpieczne miejsce; materiał w tym obszarze pozostaje nieobrobiony. Gdy element chroniony blokuje jeden lub więcej niższych poziomów frezowania planowego, tak że frezowanie planowe zatrzymałoby się powyżej **Cut Z**, CamCraft odrzuca operację, podając jej nazwę w komunikacie (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), zamiast zakończyć ją wcześniej z samą uwagą. Gdy na żadnym poziomie nie ma bezpiecznego miejsca na frezowanie planowe, CamCraft odmawia z komunikatem `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Elementy chronione pozostają podświetlone, dopóki operacja jest zaznaczona.

**Największa szerokość frezowania.** Operacja frezowania planowego odrzuca szerokość frezowania większą niż ta, którą jej narzędzie czyści w jednym rzędzie: między dwoma rzędami zostałoby żebro. Frez trzpieniowy czyści pas o szerokości swojej średnicy. Frez toroidalny czyści swoją płaską część, czyli średnicę pomniejszoną o dwa promienie naroża: frez toroidalny 10 mm o promieniu naroża 1 mm dopuszcza najwyżej 8 mm. Głowica do frezowania planowego z płytkami wymiennymi czyści swoją średnicę skrawania na czubku (DC) pomniejszoną o dwa promienie wierzchołka, a nie większą średnicę u góry przejścia: głowica 45 stopni o DC 50 i promieniu wierzchołka 0.8 mm dopuszcza najwyżej 48.4 mm. Nowa operacja frezowania planowego zaczyna od 3 mm dla każdego narzędzia, dlatego dla freza trzpieniowego 2 mm ustaw mniejszą szerokość frezowania. Frezowanie planowe, które wymaga tylko jednego rzędu, nie odczytuje szerokości frezowania.

**Czego nie sięga płaska część.** Frez toroidalny lub frez o kącie przystawienia mniejszym niż kąt prosty zostawia materiał powyżej Cut Z tam, gdzie jego płaska część nie sięga: wzdłuż ścianki, wzdłuż krawędzi powierzchni obrabianej w jednym rzędzie i szerszej niż płaska część freza oraz obok otworu, nad którym narzędzie przechodzi bez podnoszenia. Operacja jest wtedy oznaczona jako niekompletna, a jej uwaga podaje wymiar: szerokość pasa, wysokość i szerokość grzbietu w narożu albo pole powierzchni obok otworów. Płaski frez trzpieniowy nie zostawia takiego grzbietu.

**Częste odmowy:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (szerokość frezowania zostawia pasy, do których narzędzie nie sięga; podana jest największa wartość dla tego narzędzia); "staged facing needs a positive stepdown" (etapowe frezowanie planowe wymaga dodatniej głębokości skrawania); "Top Z (first cut level) is below Cut Z" (Top Z, czyli poziom pierwszego przejścia, leży poniżej Cut Z); "clearance plane not above the first cut level" (płaszczyzna odstępu bezpieczeństwa nie leży powyżej poziomu pierwszego przejścia); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (nie można wykonać frezowania planowego do Cut Z z ominięciem elementów chronionych).

<a id="2d-contour"></a>

## 2D Contour (zarys)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Widok z góry na jeden profil z korekcją, prowadzony wokół ścianki.](../../../operation-paths.svg#Contour)

**Zastosowanie:** jedna ścianka, wewnętrzna lub zewnętrzna, obrabiana na kolejnych poziomach: profile, nadlewy i otwory. Wybierz tę operację zamiast kieszeni, gdy trzeba obrobić tylko ściankę.

**Wskazania:** ściany lub zamknięte łańcuchy krawędzi tworzące ściankę; otwarty łańcuch można dodać jako otwartą granicę.

**Strona zarysu.** Operacja 2D Contour ma stronę jednokolumnową, bez kart. Pasek stanu u góry pokazuje jedno słowo określające stan: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** lub **Blocked**. Poniżej sześć zwijanych grup zawiera ustawienia: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** i **Accuracy and output**. Zwinięta grupa pokazuje w jednym wierszu podsumowanie swoich wartości, a grupa z problemem pokazuje znak ostrzegawczy. Każdy wiersz wysokości (**Clearance**, **Retract**, **Top**, **Bottom**) pokazuje pod sobą wynik jako Z w przesunięciu punktu zerowego danego zamocowania; gdy nie można podać Z w przesunięciu punktu zerowego (układ współrzędnych obrabianego przedmiotu obrócony, odwrócony lub z częścią we wrzecionie), wiersz pokazuje globalne Z i podaje powód. **Generate**, **Apply** i **Close** znajdują się na dole strony; **Rename**, **Clear toolpath**, **Discard edits** i **Delete operation** są w jej menu dodatkowym.

**Finish in this operation** (grupa Passes) wykonuje sekwencję wykańczającą po przejściu zgrubnym. Gdy opcja jest wyłączona, operacja nie ma zapisu wykańczania. Po włączeniu zaczyna od: **Finish allowance** (`A`) 0.25 mm (materiał radialny, który przejścia obróbki wykańczającej usuwają ponad **Stock to leave** `S`), **Finishing passes** (`N`) 1 (od 1 do 64) oraz **Spring passes** 0 (od 0 do 4).

- **Pasma radialne:** pasmo zgrubne skrawa na `S + A`, każde przejście obróbki wykańczającej `i` (`1..=N`) skrawa na `S + A * ((N - i) / N)`, tak że ostatnie przejście obróbki wykańczającej trafia na `S`, a każde przejście sprężynujące powtarza ten końcowy tor po ściance na `S`. Końcowy **Stock to leave** (`S`) pozostaje na ściance i dnie. Na przykład `S = 0` mm, `A = 0.30` mm, `N = 2` i `1` przejście sprężynujące dają naddatki pasm `0.30, 0.15, 0, 0` mm: pasmo zgrubne zostawia `0.30` mm, przejście 1 obróbki wykańczającej zostawia `0.15` mm, przejście 2 obróbki wykańczającej skrawa do `0` mm (`S`), a przejście sprężynujące powtarza ten tor po ściance na `0` mm. Przy `S = 0.10` mm oraz tych samych `A`, `N` i przejściu sprężynującym każde pasmo jest większe o `0.10` mm (`0.40, 0.25, 0.10, 0.10`) i po wszystkich przejściach pozostaje `0.10` mm naddatku końcowego; naddatek wykańczający `A` to materiał między pasmem zgrubnym a `S`, a nie naddatek końcowy.
- **Posuw wykańczający:** **Override finish feed** (grupa Tool) po włączeniu kopiuje bieżącą wartość **Feed** do **Finish feed**, a następnie utrzymuje ją niezależnie od późniejszych zmian **Feed**; po wyłączeniu przejścia obróbki wykańczającej i przejścia sprężynujące ponownie dziedziczą **Feed**. Nadpisana wartość pozostaje w operacji, gdy sekwencja jest wyłączona.
- **Dojścia, powroty i odmowy:** każde pasmo korzysta ponownie z ustawień dojścia i odejścia danej operacji, a między pasmami radialnymi wykonuje powrót na płaszczyznę odstępu bezpieczeństwa. Obowiązują dotychczasowe ograniczenia korekcji promienia narzędzia (G41/G42), a jeśli dalszego pasma nie można czysto obrobić, operacja zostaje odrzucona z podaniem jej nazwy.
- **Kiedy użyć osobnej operacji:** użyj osobnych operacji zgrubnej i wykańczającej, gdy obróbka wykańczająca wymaga innego narzędzia lub innej strategii wejścia, a do wybierania obszaru kieszeni użyj osobnego przejścia wykańczającego **2D Pocket**, zamiast powtarzać tor wybierający obszar. Apply przesyła wartości przez tę samą możliwą do cofnięcia edycję co MCP, a błędna wartość zostaje odrzucona z podaniem jej nazwy.

Dla umieszczonego profilu DXF każdy otwarty łańcuch szkicu ma w **Per-chain overrides** wybór **Centerline**, **Left** lub **Right**. Left i Right umieszczają środek narzędzia w odległości od łańcucha równej promieniowi frezu plus **Stock to leave**. Kierunek łańcucha wyznacza należący do niego pierwszy element prymitywny w kolejności importu. Obiekty bezpośrednie poprzedzają rozwinięte INSERT; własne elementy bloku poprzedzają zagnieżdżone INSERT. Odbicie lustrzane jest stosowane przed tym wyborem. Elementy prymitywne o mieszanych kierunkach nie mają jednego kierunku rysowania, dlatego sprawdź zgłoszone punkty końcowe i podgląd. Left i Right używają tego kierunku po zastosowaniu **Reverse**; zmiana ustawienia frezowania współbieżnego w operacji zmienia kierunek skrawania, a nie wybraną fizyczną stronę. Centerline zachowuje dotychczasowe prowadzenie po łańcuchu. Jawny wybór Left/Right ma dla tego łańcucha pierwszeństwo przed ustawieniem Side operacji. Zamknięte łańcuchy szkicu zachowują wybory Auto, Inside i Outside.

Ponowne wskazanie geometrii lub zmiana źródła usuwa odziedziczone wybory Left/Right dla łańcuchów, które nie są już wybrane; Undo przywraca źródło razem z jego wyborami. Stare, nieaktywne wiersze Inside/Outside lub Reverse nie mają żadnego skutku. Jawnie podany wiersz Left/Right musi wskazywać wybrany otwarty łańcuch; w przeciwnym razie zostaje odrzucony z podaniem nazwy, także po otwarciu projektu. Jeśli wybranego profilu nie można odczytać, CamCraft zachowuje jego wybory i zgłasza błąd odczytu, zamiast po cichu je usuwać.

MCP używa tego samego ustawienia w `set_operation_geometry`: wskazanie `sketch_chain` może zawierać `"side":"left"` lub `"side":"right"`, z opcjonalnym `"reverse":true`. Dla otwartej linii osiowej pomiń `side` lub podaj `null`. Dla otwartego łańcucha szkicu `list_features` zwraca `drawn_start` i `drawn_end` we współrzędnych globalnych. Wybierz Left/Right, patrząc od `drawn_start` w stronę `drawn_end`, a następnie zastosuj Reverse. Dla zamkniętego łańcucha oba pola mają wartość null. Starsze pola `start` i `end` zachowują swoją kanoniczną kolejność dla istniejących klientów oraz niezmienionego przejazdu po linii osiowej bez ustawionej strony; nie określają kierunku rysowania na rysunku. Inside/Outside dla otwartego łańcucha i Left/Right dla zamkniętego łańcucha są odrzucane z podaniem nazwy łańcucha. Te wybory dla poszczególnych łańcuchów nie zmieniają ustawień strony materiału w **Boundaries** i nie dotyczą operacji fazowania 2D Chamfer.

Łańcuch szkicu z wybraną stroną, który sam się styka, wraca po własnym śladzie lub ma zapętlone odsunięcie, zostaje odrzucony z podaniem nazwy łańcucha. Jego główny przejazd, zagłębianie, dojścia, odejścia i ich przedłużenia muszą na głębokości przejścia omijać wybrane zamknięte ścianki i otwarte ścianki z wybraną stroną o promień frezu plus **Stock to leave**. Dopuszczalne odchylenie przy muśnięciu to mniejsza z dwóch wartości: 0.01 mm lub połowa tego odsunięcia; rzeczywisty kontakt nadal powoduje odmowę. Dojście lub odejście, które przecina inny odcinek tej ścianki, zostaje odrzucone nawet w zadaniach z samym półfabrykatem. Tory łańcuchów zamkniętych są również sprawdzane względem otwartych ścianek z wybraną stroną, z uwzględnieniem wysokości góry ich źródła, gdy jest ona przenoszona do przejścia. Komunikat odmowy podaje nazwę ścianki i obrabianego łańcucha albo informuje, że chodzi o grupę, gdy kilka zamkniętych pętli jest obrabianych w jednym przejściu. Otwarte linie osiowe bez ustawionej strony nie są ściankami i zachowują zadany ruch, ale ich końcowe przejścia również muszą omijać ściankę z wybraną stroną w tej samej operacji. Do zamierzonego przecięcia użyj osobnej operacji po linii osiowej. Bez otwartego łańcucha z wybraną stroną dotychczasowe działanie się nie zmienia. Linie osiowe bez ustawionej strony zachowują też dotychczasowe komunikaty odmowy. Dla takiego przejazdu odrzucane są również mostki oraz wskazania punktów startu i wyjścia na źródle. Nadal obowiązują dotychczasowe sprawdzenia korekcji w sterowaniu i korekcji zużycia dla otwartych łańcuchów; dojścia, odejścia, poziomy głębokości, wejścia i połączenia działają jak dotychczas. Przed postprocesowaniem sprawdź podgląd i wygenerowany tor.

Te dodatkowe kontrole ścianek korzystają z przybliżenia cięciwami, a nie z dokładnej odległości od krzywej. Dla łuków CL wymagana strzałka cięciwy wynosi 0.001 mm; dla próbek łańcuchów DXF wymagane jest 0.0001-0.0005 mm, zależnie od tolerancji operacji. Każdy mechanizm próbkowania ogranicza łuk do 1024 segmentów. Gdy te wymagane błędy są osiągnięte, rzeczywisty odstęp bezpieczeństwa może być o około 0.0015 mm mniejszy niż wynik z próbkowania, poza dopuszczalnym muśnięciem ścianki. Na bardzo dużym łuku ograniczenia próbkowania mogą sprawić, że cięciwy będą mniej dokładne. Kontrola wymaga wtedy większego odstępu bezpieczeństwa, więc ta granica nadal obowiązuje. Pionowy (XZ lub YZ) łuk wejścia może zostać odrzucony tuż nad materiałem, w zakresie dwukrotności jego własnego błędu cięciwy. Jeśli cięciwy otwartego łańcucha z wybraną stroną odbiegają zbyt mocno, aby sprawdzić jego własny przejazd, łańcuch zostaje odrzucony, a komunikat podaje jego nazwę. Należy wtedy podzielić tę krzywą na krótsze łuki. Zamknięty łańcuch nie jest odrzucany tylko z tego powodu, lecz dopiero wtedy, gdy w jego pobliżu znajdzie się przejście z wybraną stroną.

Zmiana zaimportowanej geometrii, warstw lub kolejności rysowania w rysunku źródłowym powoduje, że operacja z łańcuchem Left/Right staje się nieaktualna. Dotyczy to także łańcuchów, które nie zostały wybrane, oraz zmian, które zachowują identyfikatory wszystkich łańcuchów. Należy wygenerować ją ponownie.

Przy opcji **Do not touch** podgląd nadal pokazuje nominalny przejazd. Odczytuje on chronione elementy, aby jego decyzja zgadzała się z decyzją generowania; polecenie Generate sprawdza tor skrawania, który pozostaje po przycięciu go przez obszary chronione. W zamocowaniu z pochylonym przesunięciem punktu zerowego podgląd może pokazywać przejazd, który polecenie Generate odrzuci.

| Grupa | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Side (strona) | Auto (Inside, Outside); Auto może przyjąć Inside na podstawie wskazanych pierścieni i informuje o tym |
| Heights (wysokości) | Retract (powrót, między przejściami) | góra półfabrykatu + 10 |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Heights (wysokości) | Floor stock (naddatek na dnie) | 0 |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0 |
| Passes (przejścia) | Tab count / width / height (liczba / szerokość / wysokość mostków) | 0 / 5 / 1 |
| Lead in (dobieg) / Lead out (wybieg) | Lead in/out (dobieg/wybieg) | Linear, długość 8 (None, Arc, Tangential, Perpendicular) |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Zagłębianie, promień linii śrubowej 1 |
| Accuracy and output (dokładność i dane wyjściowe) | Tolerance (tolerancja) | 0.01 |

Mostek nie może być wyższy niż przejście. Przy włączonych mostkach wysokość mostka większa niż głębokość przejścia (Top Z minus Bottom Z) zostaje odrzucona, a komunikat ją wskazuje, na przykład "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", dzięki czemu przeskok nad mostkiem nigdy nie wzniesie się ponad płaszczyznę odstępu bezpieczeństwa.

**Położenia mostków.** Domyślnie mostki są rozmieszczone równomiernie na obwodzie każdego zamkniętego pierścienia. Aby umieścić każdy mostek tam, gdzie wymaga tego zadanie, należy podać jego położenie jako punkt X/Y modelu: w MCP `edit_operation` z `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (liczba musi być równa liczbie położeń); plik projektu przechowuje je pod `picks.tabs`, a taki plik jest zapisywany jako wersja 104, aby starszy CamCraft go odrzucił, zamiast rozmieścić mostki równomiernie. Strona Contour pokazuje na razie tylko liczbę mostków. Każde położenie należy do najbliższego mu zamkniętego pierścienia - należy wskazać punkt na ściance lub obok niej, w odległości nie większej niż półtorej średnicy narzędzia plus naddatek od toru freza - i tam zostaje wyśrodkowany jeden mostek. Każdy pierścień, na którym liczba mostków dałaby mostki - każdy pierścień obrabiany poniżej wierzchu mostka, a w przypadku zarysu całego modelu pierścienie z każdego pasma głębokości - wymaga co najmniej jednego położenia: pierścień bez niego mógłby uwolnić swoją część, dlatego zarys zostaje odrzucony, a lokalizacja podana przy odmowie oznacza ten pierścień. Tylko pierścień, na którym nie mieści się żaden mostek, pozostaje cały pod wierzchem mostka, tak jak przy podaniu liczby mostków. Komunikat o odmowie wskazuje mostek przez jego numer na liście. Mostek podlega tej samej zasadzie co mostek z liczby: pod wierzchem mostka pozostaje nieobrobiona jego szerokość plus średnica narzędzia, więcej tam, gdzie narożnik lub dobieg albo wybieg wymaga tego dla zachowania szerokości, a mostek nigdy nie jest przesuwany. Położenie, którego ta zasada nie może spełnić, zostaje odrzucone z jego wskazaniem i nic nie jest obrabiane: położenie poza wszystkimi pierścieniami, dwa mostki, które zachodzą na siebie lub zrastają się w jeden, mostek dłuższy niż jego pierścień, pierścień nieobrabiany poniżej wierzchu mostka, mostek, w który wcina się inne przejście. Punkt początkowy ustawiony jednocześnie z podanymi położeniami, pochylony zarys (3+2), źródło w postaci szkicu DXF, otwarte odcinki i elementy **Do not touch** na razie powodują odrzucenie podanych położeń; wskazywanie ich w widoku i lista na stronie Contour pojawią się w następnym etapie.

**Side Auto na wskazanym pierścieniu** odczytuje część na poziomie samego pierścienia. Sprawdza tuż pod górą i tuż nad dołem zakresu wysokości wskazanych elementów i ustala, po której stronie jest materiał. Dlatego przejście po krawędzi otworu nieprzelotowego jest prowadzone od wewnątrz, mimo że widziane z góry dno otworu wypełnia kontur części. Jeśli oba poziomy dają różne wyniki lub materiał jest po obu stronach, Auto odmawia i wskazuje pierścień: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Wtedy należy samodzielnie ustawić Side. Jeśli na żadnym poziomie nie ma materiału po żadnej stronie (część z blachy), decyduje kontur części.

Wskazany pierścień, którego wybrana strona na każdym poziomie leży wewnątrz części, również zostaje odrzucony, zamiast obrabiać tylko górną płaszczyznę w powietrzu. Na przykład Outside na ściance otworu: komunikat wskazuje pierścień, górę części i sposób naprawy: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Operacja Contour na całym modelu działa bez zmian. Gdy zarys całego modelu pozostawia półfabrykat stojący między przeciągnięciami dwóch konturów, uwaga podaje miejsce i wysokość ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Tor narzędzia pozostaje taki sam; należy usunąć ten półfabrykat operacją kieszeni lub sprawdzić, czy ścianka jest dość wytrzymała, aby stać i się nie odłamać.

Otwarty odcinek wskazany na części jest obrabiany po swojej stronie od powietrza, z odsunięciem o promień narzędzia plus naddatek. Natomiast dla odcinka wskazanego na półfabrykacie kierunek odsunięcia wybiera **Side**: Inside odsuwa w stronę półfabrykatu, a Outside od niego. Auto odsuwa od części; wymaga części, której strona jest jednoznaczna na każdym poziomie. Niejednoznaczna strona zostaje odrzucona. Przed postprocesowaniem należy sprawdzić wygenerowany tor. CamCraft odrzuca otwarty odcinek, którego strona od powietrza się zmienia lub którego odsunięcie wcina się w zachowywaną część. Odcinek ze źródłem na części, obok którego nie ma materiału części, zachowuje przejazd po linii środkowej, a uwagi do toru o tym informują.

Na karcie **Passes** należy włączyć **Arc turns at corners**, aby zaokrąglać narożniki skręcające w stronę powietrza. Narożniki skręcające w stronę części pozostają ostre, a uwagi do toru je wskazują. **Arc radius = tool radius** to ustawienie automatyczne. Należy je odznaczyć, aby wpisać **Arc radius**.

Wejście **Ramp** po stronie wewnętrznej schodzi wzdłuż dobiegu i pierścienia pod kątem wejścia. Nieustawiony kąt wejścia oznacza 3 stopnie, niezależnie od kąta połączenia. Jeśli na taką rampę jest za mało miejsca, tor zgłasza zastosowane zastępstwo i używa posuwu zagłębiania. Należy przeczytać wygenerowane uwagi o wejściu.

Na zarysie zewnętrznym **Ramp** również schodzi na każdy poziom wzdłuż dobiegu i pierścienia. **Helix** korzysta z tej samej rampy, a nie z obiegu po linii śrubowej; uwaga do toru jednokrotnie wyjaśnia to zastąpienie. Domyślne ustawienie **Plunge** pozostaje bez zmian. Gdy na danym poziomie stoją mostki albo dobieg i pierścień są zbyt krótkie dla kąta rampy, tor wykonuje zamiast tego na dobiegu płytkie zejście muskające i podaje przyczynę. Należy sprawdzić te uwagi i wygenerowane zejście. Nie gwarantuje to rampy między każdymi pierścieniami na tej samej głębokości.

Wejście **Arc** na zarysie zewnętrznym schodzi obok ścianki po łuku, który kończy się w kierunku pierwszego przejścia. Szybki ruch zatrzymuje się na wysokości **Plunge height** nad górą półfabrykatu (domyślnie 2 mm), tak jak przy pozostałych wejściach. Następnie narzędzie zjeżdża do początku łuku z posuwem zagłębiania. Cały łuk jest wykonywany z posuwem skrawania, łącznie z jego stromą początkową częścią. Aby wykonywać łuk wolniej, należy ustawić **Entry feeds > Ramp / helix / arc feed**.

Rampa na zakrzywionym lub łukowym dobiegu pozostaje w powietrzu wzdłuż dobiegu, gdy opadanie się tam mieści, a na pierścień przechodzi tylko wtedy, gdy dobieg jest pusty lub zbyt krótki. Łukowe odcinki rampy są zapisywane jako łuki śrubowe z tolerancją operacji, a nie jako wiele krótkich prostych cięciw; kąt rampy jest zachowany na obu. Zastępuje to wcześniejszą rampę, która biegła dalej aż na ściankę.

Przy korekcji w sterowaniu lub korekcji zużycia (**In control (G41/G42)** lub **Wear (G41/G42)** w **Accuracy and output > Cutter compensation > Compensation**) wejścia Ramp i Helix (**Entry > Type**) lub przejścia między poziomami (**Linking > Level to level**) są odrzucane z podaniem ich nazwy (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Ponieważ rampa schodzi wzdłuż dobiegu i pierścienia, zanim zadziała G41/G42, rejestr promienia freza lub zużycia w sterowaniu nie ma zastosowania do tego zejścia, które mogłoby wciąć się w gotową ściankę. Należy użyć wejścia i przejścia między poziomami **Plunge** lub **Arc** albo przełączyć na korekcję **In computer**; nie należy usuwać kontroli korekcji po to, aby uzyskać tor.

**Korekcja w sterowaniu i korekcja zużycia na otwartym zarysie.** **In control** i **Wear** działają także na otwartym zarysie, którego strona materiału jest znana: na łańcuchu szkicu ustawionym na Left lub Right, na otwartej granicy z ograniczeniem Inside lub Outside oraz na otwartym ciągu krawędzi wskazanym na części, obok którego jest materiał. Otwarta linia środkowa nie ma ścianki, od której można by wyznaczyć korekcję, i nadal jest odrzucana z komunikatem, który ją wymienia: łańcuch szkicu bez ustawionej strony, otwarta granica na swojej linii środkowej (ograniczenie On) lub ciąg, obok którego nie ma materiału części. Dla nich należy wybrać **In computer**. G41/G42 włącza się przy wejściu, a G40 anuluje korekcję przy wyjściu, dlatego dobiegi i wybiegi potrzebują miejsca: dobieg lub wybieg Perpendicular albo Linear o długości co najmniej równej promieniowi narzędzia lub, przy dobiegu lub wybiegu Arc albo Tangential, przedłużenie **Before lead-in** i **After lead-out** (**Lead in / Lead out > Extensions**), każde co najmniej równe promieniowi narzędzia. Dobieg lub wybieg Linear wychodzi poza otwarte końce w wolną przestrzeń, więc do wąskiego otwartego rowka nadal można wejść i z niego wyjść po równoległych liniach. Mostki, zaokrąglenia narożników, **Overlap past the start**, połączenia bez wycofania narzędzia, wejścia Ramp i Helix oraz pochylone (3+2) zamocowania są nadal odrzucane przy korekcji w sterowaniu i korekcji zużycia, podobnie jak przycięcie przez **Do not touch** oraz narożnik wewnętrzny lub łuk zbyt ciasny dla frezu w trybie korekcji w sterowaniu.

<div class="guide-pair">

![Tor narzędzia zarysu 2D bez dobiegu, zagłębiający się bezpośrednio na narożniku przedmiotu obrabianego](../../../images/guide/op-2d-lead-before.png) *Przed: przy Lead ustawionym na None następuje zagłębianie bezpośrednio na zarysie.*

![Tor narzędzia zarysu 2D z dobiegiem po łuku o wielkości sześciu milimetrów, przechodzącym stycznie w ściankę](../../../images/guide/op-2d-lead-after.png) *Po: dobieg Arc wchodzi stycznie z miejsca wolnego od półfabrykatu.*

</div>

**Typowe odmowy:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (otwór jest węższy niż narzędzie – przełącz Side na Outside lub wybierz mniejsze narzędzie); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (nie można wykonać przejścia przez szczelinę w (x, y): jest węższa niż średnica narzędzia); "a Contour's open boundary must be an open chain" (otwarta granica operacji zarysu Contour musi być otwartym łańcuchem); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (wybrana korekcja nie obsługuje wybranego wejścia ani przejścia między poziomami).

Operacja zarysu 2D Contour przyjmuje powierzchnie i krawędzie **Do not touch** (grupa Geometry, **Boundaries**). Całe narzędzie omija je podczas przejść, dobiegów i wybiegów, połączeń i zagłębiania. Przejście, które nie może ich ominąć, jest odrzucane z komunikatem, który je wymienia.

**Sekwencja wykańczająca.** Przy włączonym **Finish in this operation** (grupa Passes) operacja zarysu Contour wykonuje sekwencję wykańczającą na wskazanych zamkniętych pierścieniach, na wskazanych otwartych ciągach oraz dla źródeł obejmujących cały model i półfabrykat. Przejście w paśmie zgrubnym pozostawia naddatek na wykończenie powiększony o **Finish allowance**. Następnie przejścia obróbki wykańczającej schodzą w równych częściach do naddatku na wykończenie, a każde przejście wygładzające skrawa przy tym naddatku. Dno w każdym paśmie pozostaje z naddatkiem na wykończenie. Pasmo zgrubne jest skrawane z **Feed**; pasma wykańczające i wygładzające są skrawane z **Finish feed** lub z Feed, gdy nie ustawiono osobnej wartości, a posuwy dobiegów i wybiegów są zgodne z posuwem swojego pasma. Każde pasmo jest planowane od nowa, z własnymi dobiegami, wybiegami i poziomami głębokości, a między pasmami narzędzie podnosi się na płaszczyznę odstępu bezpieczeństwa. Jedno pasmo radialne jest obrabiane w całości, ze wszystkimi swoimi pierścieniami, ciągami i poziomami głębokości, zanim rozpocznie się następne. Pasmo, którego nie można obrobić, powoduje odrzucenie operacji z komunikatem, który podaje to pasmo i jego odległość od ścianki części, na przykład `rough band 1 of 2 at 6.0000 mm from the wall`.

Jedna lista wskazań może zawierać zamknięte pierścienie razem z otwartymi ciągami. Każde pasmo radialne wykonuje wtedy przejścia najpierw po swoich pierścieniach, a potem po ciągach, a między nimi narzędzie podnosi się na płaszczyznę odstępu bezpieczeństwa. Mostki, elementy **Do not touch**, korekcja w sterowaniu lub korekcja zużycia, pochylenie 3+2 oraz źródło w postaci szkicu DXF są w tej sekwencji odrzucane z komunikatem, który je wymienia, i nie są obrabiane jako pojedyncze przejście.

**Punkt startowy na otwartym ciągu.** Punkt startowy wskazany na otwartym ciągu części lub półfabrykatu jest przyjmowany na tym końcu ciągu, na którym zaczyna się przejście. Jest to punkt ciągu, a nie punkt toru narzędzia. Wskazanie na drugim końcu, wzdłuż ciągu lub w punkcie startowym, który mógłby należeć do dwóch końców, jest odrzucane z komunikatem, który podaje koniec do wskazania.

**Nieczytelne części są odrzucane.** Operacja zarysu Contour nie zgłasza już przejścia ani komunikatu "the part is solid below it" (część poniżej jest pełna), gdy nie można odczytać przekroju części na danej głębokości. Tory dla całego modelu, dla części, dla elementów omijanych i dla elementów wskazanych są odrzucane z komunikatem, który podaje, że nie można odczytać przekroju (na przykład otwarta lub niemanifoldowa powłoka). Obrys zewnętrzny, z którego po normalizacji nic nie zostaje, nie jest już uznawany za wolny obszar. Napraw lub ponownie zaimportuj model, a następnie wygeneruj jeszcze raz.

**Narzędzia nieskrawające w osi.** Narzędzie, które nie skrawa w osi, zagłębia się na dobiegu lub z poziomu na poziom tylko tam, gdzie cała jego tarcza nie koliduje z zadeklarowanym półfabrykatem zamocowania. CamCraft sprawdza to względem zachowawczej obwiedni półfabrykatu, powiększonej o błąd siatki półfabrykatu (pręt okrągły obejmuje rzeczywisty okrąg między cięciwami siatki). Bez zadeklarowanego półfabrykatu lub tam, gdzie tarcza nachodzi na obwiednię, zagłębianie jest odrzucane z komunikatem, który je wymienia, i tak samo odrzucany jest półfabrykat, którego dokładność siatki jest nieznana.

**Wysokość rozpoczęcia posuwu.** Grupę **Feed start** na karcie Lead in / Lead out, gdzie zagłębianie przechodzi z posuwu szybkiego na posuw roboczy, odczytują tylko operacja zarysu 2D Contour i operacja kieszeni 2D Pocket. Każdy inny rodzaj operacji odrzuca podaną wysokość z komunikatem, który ją wymienia (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** jest nadal akceptowane w każdym rodzaju operacji. Projekt zapisany przez wcześniejsze wydanie z wysokością podaną w innym rodzaju operacji otwiera się z wysokością odczytaną jako Auto i z uwagą przy wczytywaniu, która wymienia tę operację.

## 2D Pocket

<!-- catalog:examples:start -->
**Przykłady**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Widok z góry na przejścia czyszczące wnętrze kieszeni.](../../../operation-paths.svg#Pocket)

**Zastosowanie:** czyszczenie wnętrza zamkniętego obszaru aż do dna, z pozostawieniem wysp. **Detect pockets / slots** na stronie Model znajduje kieszenie i tworzy po jednej dla każdego wiersza.

**Wskazania:** powierzchnia dna lub zamknięty łańcuch krawędzi; otwarty łańcuch jest odrzucany jako granica włączenia lub wyłączenia.

Na profilu DXF wskaż zamknięte łańcuchy lub warstwę profilu. Łańcuch wewnątrz innego wskazanego łańcucha tego samego profilu jest wyspą. Łańcuchy z różnych profili nigdy nie tworzą wysp jeden w drugim. Wskazana pętla jednego profilu, która leży wokół wyspy innego profilu, czyści także tę wyspę. Otwarte łańcuchy i częściowo nakładające się łańcuchy są przy wskazaniu odrzucane z komunikatem, który je wymienia. Kieszeń na łańcuchach DXF nie przyjmuje pochylenia. Usuń pochylenie. Wysokości ustaw na podstawie półfabrykatu, ponieważ profil DXF nie ma wysokości modelu. 2D Adaptive i 2D Offset przyjmują te same wskazania.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Passes (przejścia) | Strategy (strategia) | Auto (Zigzag, Waterline, Offset rings); Auto wybiera Waterline dla okrągłego konturu, a w pozostałych przypadkach Zigzag |
| Passes (przejścia) | Stepover (szerokość frezowania) | 3 |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0 |
| Passes (przejścia) | Optimal load (% D) | około 14.6 (używane przez Offset rings) |
| Passes (przejścia) | Pass starts at (początek przejść) | Auto (Inside, Outside); używane przez Waterline i Offset rings |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Heights (wysokości) | Floor stock (naddatek na dnie) | 0 |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Helix, promień 1 (Plunge, Ramp, Arc) |

**Krok zbyt mały, aby zapisać go w programie.** Odstęp przejść (szerokość frezowania lub krok wynikający z **Optimal load**) musi wynosić co najmniej 0.001 mm, czyli tyle, ile najmniejszy krok, jaki może pokazać współrzędna zapisana przez postprocesor. Mniejszy krok dałby w programie ruchy, które zaokrąglają się do tego samego słowa, dlatego jest odrzucany z komunikatem, który go wymienia, zanim powstanie jakakolwiek geometria ("stepover ... mm is below the 0.001 mm posting lattice" lub "optimal-load step ...").

**Ramp bez kąta rampy.** Wejście **Ramp** bez ustawionego kąta rampy schodzi pod kątem 3 stopni wzdłuż pierwszego przejścia, nigdy bardziej stromo. Tam, gdzie taka rampa się nie mieści, zastępuje ją linia śrubowa, a uwaga do toru to podaje. Tam, gdzie nie mieści się także żadna linia śrubowa, operacja jest odrzucana z komunikatem, który ją wymienia ("entry refused: no ramp at the default ramp angle and no helix fits" (wejście odrzucone: nie mieści się ani rampa o domyślnym kącie, ani linia śrubowa)); spróbuj mniejszego promienia linii śrubowej lub innego wejścia. Wejście nigdy nie zastępuje rampy zagłębianiem w pełny półfabrykat.

![Zaznaczona operacja kieszeni 2D z panelem parametrów Passes i wielopoziomowym torem narzędzia kieszeni w oknie widoku](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Zygzakowy tor narzędzia kieszeni 2D z dużą szerokością frezowania wynoszącą cztery i pół milimetra, pozostawiającą duży odstęp przejść](../../../images/guide/op-2d-stepover-before.png) *Przed: większa szerokość frezowania (4.5 mm) rozsuwa przejścia dalej od siebie.*

![Zygzakowy tor narzędzia kieszeni 2D z małą szerokością frezowania wynoszącą jeden i osiem dziesiątych milimetra, wypełniający dno gęstymi przejściami](../../../images/guide/op-2d-stepover-after.png) *Po: mniejsza szerokość frezowania (1.8 mm) układa przejścia gęsto na całym dnie.*

</div>

<div class="guide-pair">

![Tor narzędzia waterline kieszeni 2D z bezpośrednim pionowym wejściem z zagłębianiem prosto w dno kieszeni](../../../images/guide/op-2d-entry-before.png) *Przed: wejście Plunge zagłębia się prosto wzdłuż Z.*

![Tor narzędzia waterline kieszeni 2D z wejściem po linii śrubowej, stopniowo schodzącym na każdą głębokość kieszeni](../../../images/guide/op-2d-entry-after.png) *Po: wejście Helix schodzi spiralnie po zaprogramowanym promieniu.*

</div>

**Pass starts at** (karta Passes) określa, gdzie zaczyna się każdy poziom pierścieni. Jest to ta sama opcja co w 2D Offset:

- **Auto** skrawa pierścienie od środka obszaru na zewnątrz. Gdy obszar ma wyspę, a jego zewnętrzna krawędź leży na całym obwodzie poza półfabrykatem, Auto zaczyna od zewnętrznej krawędzi, tak jak **Outside**. Wtedy przejście na wskroś nie odcina paska półfabrykatu między wyspą a krawędzią półfabrykatu.
- **Outside** zaczyna od zewnętrznej krawędzi obszaru i postępuje do środka. Przy ograniczeniu Outside zewnętrzną krawędzią jest krawędź półfabrykatu.
- **Inside** zaczyna od ścianki wyspy lub części i postępuje na zewnątrz.

Kolejność pierścieni mają tylko strategie pierścieniowe (Waterline, Offset rings). Przy przejściach pierścieniowych wokół części łącznik pierścieni, który nie może pozostać na głębokości, podnosi się na płaszczyznę **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** podnosi na wysokość odstępu bezpieczeństwa, a **Retract plane** lub **Keep down** podnosi na płaszczyznę powrotu, przy czym płaszczyzna jest podana w zbiorczej uwadze o podniesieniach. Wybranie **Helix**, **Ramp** lub **Plunge** przy **Inside** lub **Outside** w strategii Waterline lub Offset rings zachowuje to wejście i zgłasza jedno ostrzeżenie doradcze (`entry_not_recommended`) zalecające **Arc**. Wiersze Zigzag i obróbka resztek zachowują własną kolejność i dotychczasowe łączniki. Gdy ustawisz dla nich Inside lub Outside, uwagi do toru informują, że ta opcja nie jest używana.

**Do not touch** dotyczy także operacji 2D Pocket, w tym obróbki resztek. W **Geometry > Boundary > Boundaries** wybierz **Pick protected** i wskaż ściany modelu lub łańcuchy krawędzi. Wybierz **Done**, ustaw **Clearance** i wybierz **Apply**. Strefa zakazana chroni ostrza, chwyt i oprawkę narzędziową podczas przejść, wejść, łączników bez podnoszenia, łączników wykonywanych szybkim ruchem i końcowego podniesienia na odstęp bezpieczeństwa. Odstęp bezpieczeństwa (Clearance) dodaje dodatkowy dystans do **Stock to leave**. Przejście, dla którego nie ma bezpiecznego miejsca, jest odrzucane z podaniem nazwy; sprawdź materiał półfabrykatu pozostały wokół chronionych elementów. Narzędzie MCP `set_operation_do_not_touch` ustawia tę samą ochronę.

Zaplanowane odciążenie naroża, do którego nie może dotrzeć żadne przejście, nie jest wykonanym przejściem. Uwagi do operacji wskazują to naroże granicy: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Każde pominięte naroże jest wymieniane raz, nawet jeśli dotyczy to kilku poziomów. W tym narożu pozostaje materiał. Sprawdź tor i w razie potrzeby zmień narzędzie, granicę lub wybór odciążenia; przed postprocesowaniem wygeneruj ponownie i zweryfikuj.

**Entry positions (pre-drilled)** (karta Lead in / Lead out): tekst podpowiedzi przełącznika mówi, że narzędzie zagłębia się pionowo w otwór nawiercony wstępnie przez wcześniejszą operację wiercenia w tym zamocowaniu, gdy otwór daje narzędziu wolne miejsce aż do danego poziomu; na pozostałych poziomach obowiązuje metoda Entry ustawiona powyżej przełącznika.

**Ostrzeżenie o niemieszczeniu się narzędzia podczas edycji:** gdy narzędzie operacji 2D Pocket nie ma żadnego położenia wewnątrz dokładnie tego obszaru, w którym Generate wykona przejścia (po odjęciu promienia narzędzia i **Stock to leave**), CamCraft ostrzega już podczas edycji, zamiast czekać na odmowę przy generowaniu. Ta sama wskazówka pojawia się w aplikacji na karcie **Geometry** operacji oraz jako pole `warning` najwyższego poziomu w odpowiedziach MCP `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Edycja nadal się udaje i można ją cofnąć. Ostrzeżenie nie jest zgłaszane, gdy narzędzie się mieści (na przykład przy ograniczeniu **Outside**, przy którym przejście zaczyna się poza materiałem), gdy włączona jest obróbka resztek lub gdy obszaru dla generatora nie da się zbudować podczas edycji (na przykład pochylony układ 3+2, obrócony układ współrzędnych obrabianego przedmiotu lub zarys ze szkicu), dzięki czemu prawidłowa kieszeń nigdy nie wywołuje ostrzeżenia na podstawie zgrubnego oszacowania.

**Częste odmowy:** "pocket is narrower than the tool" (kieszeń jest węższa niż narzędzie) (dla pasa wokół części, którego źródłem jest półfabrykat, komunikat odmowy podaje pas półfabrykatu, średnicę narzędzia, naddatek pozostawiany na każdej ściance i, dla pasa prostokątnego, minimalną szerokość boku oraz proponuje mniejsze narzędzie, większy zapas półfabrykatu lub operację 2D Contour); "stepover leaves bands the tool cannot reach" (przy tej szerokości frezowania zostają pasy, do których narzędzie nie dociera); wybór, który "projects to a line from above and bounds no area" (w widoku z góry rzutuje się na linię i nie ogranicza żadnego obszaru).

Operacje Pocket, 2D Adaptive i 2D Offset mogą też używać dwóch otwartych krawędzi części jako ścianek pasa. Kontur półfabrykatu zamyka jego końce. Obie ścianki muszą leżeć na tej samej wysokości i biec obok siebie bez przecinania się. **Extend past** wydłuża otwarte końce pasa wzdłuż ścianek, nie poszerzając go. Przy zerowym wydłużeniu środek narzędzia zatrzymuje się o promień przed krawędzią półfabrykatu, po jej wewnętrznej stronie; wydłużenie o co najmniej jeden promień sprawia, że narzędzie przechodzi całkowicie przez tę krawędź. Mieszane wybory krawędzi otwartych i zamkniętych, niejednoznaczne pasy oraz ograniczenie narzędzia On lub Outside są odrzucane.

Nieprzelotowy rowek w kształcie litery U może wykorzystać swoją powierzchnię dna lub wszystkie trzy krawędzie obrzeża. Dwie ścianki boczne i zamknięty koniec wyznaczają rowek; kontur półfabrykatu zamyka jego otwarty wylot. **Extend past** otwiera ten wylot poza krawędź półfabrykatu. Brak ścianki, różne wysokości ścianek lub niejednoznaczny wylot powodują odmowę.

**Arc turns at corners and links** zaokrągla naroża w operacjach z rodziny kieszeni. Jeśli opcjonalna wartość **Arc radius** nie jest podana, domyślnie jest równa promieniowi narzędzia. Podany promień musi wynosić co najmniej 0.01 mm i nie może być większy niż promień narzędzia. Uwagi do toru informują o materiale pozostałym w narożach wskutek zaokrąglenia. Metoda Trochoidal operacji Adaptive odrzuca tę opcję, ponieważ jej pętle już zapewniają ruch po łuku.

**Rest machining** na karcie **Passes** pozwala mniejszym narzędziem zebrać to, co pozostawiła wcześniejsza obróbka zgrubna. Włącz tę opcję, wybierz **Rest stock from > Previous operations**, a następnie **Apply**. CamCraft odczytuje na każdej głębokości przejścia materiał półfabrykatu pozostawiony przez wcześniejsze operacje w tym zamocowaniu; ukrywa wprowadzane wymiary poprzedniego narzędzia. **Rest allowance** powiększa obszar resztek tak, aby zachodził na wcześniejsze przejście. Na przykład wykonaj obróbkę zgrubną kieszeni frezem 12 mm, a następnie dodaj po niej operację Pocket z frezem 6 mm, aby oczyścić pozostałe naroża. Wygeneruj program po kolei. Jeśli wcześniejsze operacje nic nie usunęły na tych głębokościach, obrabiana jest cała kieszeń; jeśli nic nie zostało, generowanie zgłasza "no rest material" (brak materiału resztkowego).

Obróbka resztek obsługuje strategie Waterline, Offset rings i Zigzag; Auto używa Waterline. Dawna strategia Pocket Adaptive jest odrzucana. Brakujące lub nieaktualne wcześniejsze tory narzędzia są odrzucane z podaniem nazwy: "generate the program in order" (wygeneruj program po kolei) lub "regenerate the program in order" (wygeneruj program ponownie po kolei). Wcześniejsza wstrzymana operacja z zapisanym przejściem również powoduje odmowę; wyłącz jej wstrzymanie lub wybierz **Entered tool**, która opiera się na wpisanych przez Ciebie wymiarach zamiast odczytywać poprzednie przejścia. Obróbka resztek po poprzednich operacjach jest odrzucana dla pochylonej operacji Pocket; usuń pochylenie lub użyj Entered tool. Wejścia w otwór nawiercony wstępnie nie można łączyć z obróbką resztek; wyłącz jedną z tych opcji.

**Otwór przez dno nie jest wyspą.** Otwór, który otwiera się we wskazanym dnie kieszeni, jest obrabiany z przejściem nad nim, a nie pozostawiany jako wyspa: pogłębianie walcowe nad otworem przelotowym jest obrabiane jako kieszeń narzędziem, które mieści się w tym pogłębianiu walcowym, a w rowku z otworami w dnie nie pozostają w poprzek żadne żebra. **Detect pockets / slots** (oraz narzędzie MCP `detect_pockets`) liczą jako wyspy tylko te wewnętrzne pierścienie, w których materiał wystaje ponad dno, a pozostałe wymieniają jako `holes`.

**W otwartej kieszeni przejście wychodzi poza jej otwartą krawędź.** Operacja 2D Pocket na wskazanym dnie wychodzi poza każdą otwartą krawędź, za którą nie ma materiału części: środek narzędzia wychodzi za krawędź o pół promienia narzędzia, więc frez wystaje poza nią o półtora promienia i nie zostawia naskórka wzdłuż krawędzi ani materiału w narożach, w których spotyka ją ścianka. **Stock to leave** dotyczy tylko ścianek, a nie otwartej krawędzi. Zamknięta kieszeń pozostaje bez zmian, podobnie jak obszar narysowany samodzielnie za pomocą **Boundaries**. Otwarte wycięcie nieco szersze niż narzędzie jest obrabiane; wycięcie węższe niż narzędzie jest odrzucane z podaniem nazwy (tak samo jak wskazane otwarte dno z ostrym narożem wewnętrznym o kącie poniżej około 84 stopni). Operacja 3D Pocket stosuje tę samą zasadę na wskazanych ścianach.

<a id="pre-drilled-entry"></a>

### Wejście w otwór nawiercony wstępnie

Przy włączonej opcji **Entry positions (pre-drilled)** operacje 2D Pocket, 2D Adaptive, 3D Pocket i Slot zagłębiają się pionowo w otwór wykonany przez operację Drill poprzedzającą je w tym samym zamocowaniu. Każdy inny rodzaj operacji odrzuca ten przełącznik z podaniem nazwy. Otwór jest wykorzystywany tylko wtedy, gdy zostanie potwierdzone, że:

- wywiercony otwór ma co najmniej średnicę narzędzia powiększoną o 0.1 mm z każdej strony;
- w materiale półfabrykatu pozostawionym przez wcześniejszą część programu jest wolne miejsce pod tarczą narzędzia, aż do poziomu, na który następuje wejście;
- stożek wierzchołka wiertła liczy się tylko tam, gdzie jest szerszy niż ta tarcza.

Niepotwierdzony otwór nigdy nie jest traktowany jako pusta przestrzeń. Gdy żaden otwór nie jest potwierdzony (brak wcześniejszej operacji Drill, zbyt wąskie wiertło, otwór kończący się powyżej poziomu, narzędzie nieskrawające przez środek, ustawienie 3+2), obowiązuje wybrana przez Ciebie metoda wejścia (Entry), a uwaga do toru podaje powód.

- **2D Pocket:** używany jest potwierdzony otwór, z którego narzędzie może wyjść dalszym przejściem; każdy poziom zagłębia się w nim.
- **Slot:** tor wzdłuż rowka jest dzielony w punkcie najbliższym otworowi: przejście po odcinku końcowym jest wykonywane do przodu, a następnie, po nowym wejściu w otwór, przejście po odcinku początkowym jest wykonywane wstecz. Rowek o zaokrąglonym dnie (**Floor radius** większy niż 0) jeszcze nie odczytuje otworów i informuje o tym, podając nazwę.
- **2D Adaptive:** plan Spiral rozrasta się od otworu, przyjmując tarczę narzędzia jako swój otwór początkowy, a każdy poziom zagłębia się w nim bez linii śrubowej i bez rampy. Wymaga to otworu potwierdzonego jako otwarty aż do poziomu ostatniego przejścia, środka leżącego co najmniej 0.05 mm w głąb obszaru środka frezu, narzędzia skrawającego przez środek i ustawienia **Pass starts at** na Auto. Obróbka resztek, metoda Trochoidal i elementy **Do not touch** jeszcze nie odczytują otworów i każde z nich informuje o tym w uwadze.
- **3D Pocket:** w zwykłym układzie poziomów każdy poziom zagłębia się w otwór, który jest otwarty do płaszczyzny tego poziomu, którego środek leży wewnątrz obszaru środka frezu na tym poziomie i z którego jedna cięciwa w tym obszarze dochodzi do planu bez przecinania zaplanowanego przejścia. **Pass starts at** ustawione na Inside lub Outside oraz poziomy obsługiwane przez plan HSM zachowują własne wejście.

**Ręcznie wpisany punkt wejścia (2D Pocket).** Otwór, którego nie wykonała żadna operacja Drill, można podać ręcznie przez MCP `edit_operation` z parametrem `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` i `hole_exists`). Punkt jest przyjmowany tylko przy jawnym wyborze `hole_exists: true`, który oznacza, że otwór naprawdę tam jest, i tylko w operacji 2D Pocket z włączonym wejściem przez wstępnie wywiercony otwór. Bez tego wyboru, w operacji innego rodzaju lub z liczbą nienadającą się do użycia punkt jest odrzucany komunikatem, który wymienia go z nazwy. Podczas generowania punkt jest odrzucany z podaniem liczb, gdy średnica jest mniejsza niż średnica narzędzia powiększona o 0.1 mm z każdej strony, gdy jego środek leży poza obszarem, w którym kieszeń wykonuje przejścia, gdy `bottom_z` leży powyżej najgłębszego przejścia, gdy kieszeń jest ustawiona w 3+2 lub gdy kolumna zagłębiania tego punktu wchodzi w strefę wykluczoną **Do not touch**. Punkt, który przejdzie tę kontrolę, dołącza do otworów z wcześniejszych operacji Drill; tor ma jedną uwagę, która wymienia ten punkt i mówi, że opiera się on na wyborze użytkownika, ponieważ żadna operacja go nie potwierdza. Po edycji punktu tor staje się nieaktualny.

## 2D Adaptive

<!-- catalog:examples:start -->
**Przykłady**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Widok z góry zapętlonych przejść w kieszeni z małym opasaniem radialnym.](../../../operation-paths.svg#Adaptive2D)

**Zastosowanie:** obróbka zgrubna kieszeni ze stałym obciążeniem bocznym narzędzia, dzięki czemu może ono pracować głębiej i szybciej, niż pozwala na to stała szerokość frezowania. Wybierz tę operację zamiast operacji Pocket do twardych materiałów lub głębokiej obróbki zgrubnej; to mechanizm operacji Pocket, w którym odstęp przejść wynika z obciążenia.

**Wybór geometrii:** jak w operacji Pocket. Na profilu DXF obowiązują zasady wyboru i odmowy operacji 2D Pocket.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Passes (przejścia) | Optimal load (% D) | około 14.6 |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0 |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Linia śrubowa, promień 1 |

Pierścienie Adaptive i Offset rozstawiają przejścia według wartości **Optimal load** x średnica narzędzia, a nie według szerokości frezowania. Wywołanie MCP lub skryptu, które podaje `stepover` dla 2D Adaptive albo dla operacji kieszeni 2D lub 3D z pierścieniami Adaptive lub Offset, jest odrzucane komunikatem, który wymienia ten parametr z nazwy: ustaw `optimal_load` (szerokość frezowania / średnica narzędzia, najwyżej 0.5) i pomiń `stepover`. Szerokość frezowania zapisana przez wcześniejsze wywołanie nie jest odrzucana.

Wejście po linii śrubowej jest utrzymywane na tyle płytkie, aby pierwsze okrążenie po nim mieściło się w limicie obciążenia planera. Większy skok jest ograniczany do tego limitu, a tor narzędzia to zgłasza ("adaptive: helix pitch held at ... mm"). Gdy limit wymaga więcej zwojów, niż można zapisać w postprocesorze dla linii śrubowej, kieszeń jest odrzucana komunikatem, który wymienia ją z nazwy; użyj wejścia po rampie lub przez zagłębianie albo głębszego poziomu.

Trochoidalne przejścia czyszczące w 2D i 3D Adaptive są sprawdzane względem limitu opasania. Jeśli przejście czyszczące przekracza ten limit, automatycznie schodzi w dół kolejnymi krokami głębokości, a tor narzędzia pokazuje ostrzeżenie informacyjne z nazwą.

Przy włączonej opcji **Entry positions (pre-drilled)** plan Spiral może zaczynać się w potwierdzonym wywierconym otworze z wcześniejszej operacji Drill w tym zamocowaniu; zobacz [Wejście przez wstępnie wywiercony otwór](#pre-drilled-entry).

**Method** pozwala wybrać Spiral lub Trochoidal. Trochoidal prowadzi narzędzie wzdłuż linii środkowych kieszeni, także po równoległych odgałęzieniach wokół wysp, a potem czyści naroża. Przy **Method = Trochoidal** pojawiają się następujące dodatkowe ustawienia:

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Passes (przejścia) | Max engagement (maks. opasanie) | 90 stopni; krok do przodu zmniejsza się, aby utrzymać ten limit |
| Passes (przejścia) | Loop width (szerokość pętli) | Całe dostępne miejsce; opcjonalnie można ograniczyć pas, po którym przemieszczają się środki pętli |
| Passes (przejścia) | Return (powrót) | Auto: mikrouniesienie 0.3 mm, jeśli pozwala na to odstęp bezpieczeństwa, w przeciwnym razie powrót (Retract) |
| Passes (przejścia) | Microlift height (wysokość mikrouniesienia) | 0.3 mm, gdy wybrano mikrouniesienie |
| Feeds (posuwy) | Return feed (posuw powrotny) | Posuw roboczy; opcjonalnie można podać inny posuw |

Maks. opasanie musi być większe niż 0 i nie większe niż 180 stopni. Podana szerokość pętli musi być dodatnia; dostępny kanał ogranicza jej rzeczywistą szerokość. Mikrouniesienie powyżej wysokości odstępu bezpieczeństwa jest odrzucane. Wybierz wycofanie (Retract), gdy ruch powrotny musi unieść się wyżej. Te ustawienia nie dotyczą Spiral.

**Pass starts at** (karta Passes) określa, gdzie zaczyna się każdy poziom. To ta sama opcja co w 2D Offset:

- **Auto** to plan, według którego 2D Adaptive zawsze wykonywało przejścia.
- **Outside** zaczyna od zewnętrznej krawędzi obszaru i postępuje do wewnątrz. Tam, gdzie obszar sięga poza krawędź półfabrykatu i jest miejsce na wejście w powietrzu, plan adaptacyjny wykonuje przejścia w tym pasie od strony powietrza do wewnątrz i kończy na ściance części. Tam, gdzie tak nie jest (na przykład przy ograniczeniu Outside, które kończy się w miejscu styku narzędzia z półfabrykatem, albo w zamkniętej kieszeni), pierścienie Offset wykonują przejścia w obszarze od jego zewnętrznej krawędzi do wewnątrz, a uwagi operacji to zgłaszają.
- **Inside** zaczyna w środku kieszeni bez wysp i rozszerza się na zewnątrz aż do jej ścianki (plan adaptacyjny). W obszarze z wyspami lub z częścią wewnątrz przejścia są wykonywane pierścieniami Offset od ścianki wyspy lub części na zewnątrz, a uwagi to zgłaszają.

Metoda Trochoidal nie ma kolejności pierścieni: odrzuca opcje Inside i Outside.

**Do not touch** (karta Geometry, **Boundaries**): jak w 2D Offset, przy obu metodach. 2D Adaptive planuje jeden obszar dla wszystkich poziomów, więc jego strefa wykluczona obejmuje każdy poziom od dna aż do wysokości odstępu bezpieczeństwa. Obok chronionego elementu, który jest niższy niż góra przejścia, zostawia więcej półfabrykatu niż 2D Offset, które wyznacza strefę wykluczoną poziom po poziomie.

**Typowe odmowy:** jak w operacji Pocket. Przy **Method = Trochoidal** także ustawienie **Pass starts at** inne niż Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Widok z góry koncentrycznych, równolegle odsuniętych przejść wewnątrz kieszeni.](../../../operation-paths.svg#Offset2D)

**Zastosowanie:** obróbka zgrubna kieszeni koncentrycznymi pierścieniami od granicy do wewnątrz ze stałą szerokością frezowania. Wybierz tę operację zamiast Adaptive, gdy zamiast stałego obciążenia potrzebny jest równomierny wzór odsuniętych torów.

**Wybór geometrii:** jak w operacji Pocket. **Ustawienia:** Stepover (szerokość frezowania) 3, Stepdown (głębokość skrawania) 5, Stock to leave (naddatek) 0, Entry (wejście) Helix o promieniu 1.

Na profilu DXF operacja 2D Offset przyjmuje ten sam wybór geometrii co operacja 2D Pocket.

**Znany problem w 0.26.0:** **Inside** i **Outside** w 2D Offset mogą tworzyć liniowe przejścia po rampie i uniesienia zamiast zamierzonych pierścieni na stałym poziomie. Sprawdź te tory przed uruchomieniem postprocesora; użyj **Auto**, jeśli problem dotyczy zadania. Ta informacja o wydaniu obowiązuje do czasu udostępnienia kompilacji z poprawkami.

**Pass starts at** (karta Passes) określa, gdzie zaczyna się każdy poziom:

- **Auto** wykonuje przejścia po pierścieniach zamkniętej kieszeni od środka obszaru na zewnątrz. W takiej kolejności 2D Offset zawsze wykonywało przejścia. Wokół części **Auto** wybiera Inside lub Outside (patrz niżej).
- **Outside** zaczyna od zewnętrznej krawędzi obszaru i postępuje do wewnątrz. Każdy pierścień leży o jedną szerokość frezowania do wewnątrz od poprzedniego. Ścianka części jest ostatnia. Przy ograniczeniu Outside zewnętrzną krawędzią jest krawędź półfabrykatu: każdy poziom zaczyna się poza półfabrykatem i kończy na ściance części. Użyj tej opcji, aby uniknąć rowków na pełnej szerokości w półfabrykacie.
- **Inside** zaczyna od ścianki części lub wyspy i postępuje na zewnątrz. Każdy pierścień biegnie wzdłuż ścianek, a zewnętrzna krawędź jest ostatnia.
- Tam, gdzie odsunięte pierścienie dwóch płatów się łączą, pierścienie nie wykonują już w miejscu połączenia przejścia na pełnej szerokości.
- Niektóre przejścia nadal obejmują pełną szerokość narzędzia. Tor narzędzia pokazuje wtedy ostrzeżenie **Pass start**, które wymienia dany przypadek:
  - **Outside** w zamkniętej kieszeni: pierwszy pierścień biegnie wzdłuż ścianki kieszeni.
  - **Inside** przy ograniczeniu Outside: pierwszy pierścień biegnie wzdłuż ścianki części.
  - **Inside** wokół wyspy: pierwszy pierścień biegnie wzdłuż ścianki wyspy.
  - Miejsce węższe niż narzędzie plus jedna szerokość frezowania albo półfabrykat, do którego krawędź początkowa nie sięga.
- Materiał wewnątrz otworu (otwór w pustym nadlewie, półfabrykat wewnątrz części w kształcie pierścienia) jest obrabiany od własnej krawędzi. Przy **Inside** nie ma otworu, od którego można zacząć, więc przejścia są wykonywane od środka na zewnątrz, tak jak w **Auto**, a uwaga to zgłasza.
- Jeśli pierścienie prowadzone od strony początkowej zostawiłyby niezebrany materiał, przejścia w tym obszarze są wykonywane w kolejności **Auto**, a ostrzeżenie **Pass start** podaje, jak dużą powierzchnię pierścienie by zostawiły.

Tam, gdzie obszar otacza część (ograniczenie Outside), Auto, Inside i Outside wykonują przejścia po tych samych pierścieniach. Pierścienie powstają przez odsunięcie konturu części i są przycięte do obszaru, do którego może dotrzeć środek narzędzia. Tam, gdzie łączą się pierścienie z dwóch stron części, pierścienie wypełniające o mniejszym kroku wykonują przejścia w pasie między nimi. Wybór zmienia tylko stronę początkową i kolejność pierścieni:

- **Inside** wykonuje najpierw przejście przy ściance części i postępuje na zewnątrz.
- **Outside** wykonuje przejścia po tych samych pierścieniach w odwrotnej kolejności. Zewnętrzna krawędź jest pierwsza, a ścianka części ostatnia. Żaden pierścień nie kończy się na ściance części.
- **Auto** wybiera Outside, gdy półfabrykat jest znany, a zewnętrzna krawędź obszaru na całym obwodzie znajduje się w powietrzu. W każdym innym przypadku wybiera Inside.

Każde przejście na pełnej szerokości narzędzia jest wymienione w uwagach do toru. Przeczytaj te uwagi przed uruchomieniem postprocesora.

**Start** i **Exit** (grupa Entry and exit) określają, gdzie na każdym poziomie następuje wejście i wyjście. Kliknij **Type X Y** i wpisz współrzędne X i Y modelu albo kliknij **Pick start** lub **Pick exit**, a następnie kliknij w oknie widoku.

- Pierwszy pierścień każdego poziomu zaczyna się w swoim punkcie najbliższym punktowi początkowemu. Tam następuje zagłębianie, ruch po linii śrubowej lub po rampie. Wejście Arc schodzi w powietrzu poza półfabrykatem, a jego łuk łączy się tam z pierścieniem. **Pass starts at** wybiera, który pierścień jest pierwszy.
- Ostatni pierścień każdego poziomu biegnie dalej do swojego punktu najbliższego punktowi wyjścia i tam narzędzie się unosi.
- Punkt może leżeć w odległości do 1.5 średnicy narzędzia od swojego pierścienia. Punkt położony dalej albo wejście, które się tam nie mieści, zostaje odrzucone, a komunikat wymienia je z nazwy. Punkt nie jest przesuwany.
- Pochylona (3+2) operacja 2D Offset nie przyjmuje tych punktów.

**Approach distance** (karta **Lead in / Lead out**, grupa **Approach**) ma zastosowanie, gdy **Pass starts at** ma wartość **Inside** lub **Outside**. Jest to odległość na zewnątrz krawędzi półfabrykatu, w której narzędzie schodzi poza materiałem na głębokość przejścia, zanim dosunie się do pierwszego przejścia. Wartość domyślna to 2 mm, a zero jest dozwolone. Dla Auto ten wiersz jest ukryty. Operacje 2D Pocket i 2D Adaptive mają taki sam wiersz. Edycja to jeden krok cofania, a plik projektu zachowuje tę wartość. Agenci ustawiają ją jako `links.approach.approach_distance` za pomocą `edit_operation` lub `add_operation`. Wartość ujemna zostaje odrzucona, a komunikat wymienia ją z nazwy: "the approach distance outside the stock must be zero or a positive length in mm" (odległość dojścia na zewnątrz półfabrykatu musi być zerem lub dodatnią długością w mm).

**Połączenia pierścieni w płaszczyźnie i nazwane uniesienia:** w przejściach Waterline i Offset rings wokół części (w 2D Offset, 2D Pocket i awaryjnych pierścieniach 2D Adaptive) z **Pass starts at** ustawionym na **Inside**, **Outside** lub **Auto** pierścienie pozostają na głębokości i łączą się w płaszczyźnie przejścia. Przy **Inside** i **Outside**, gdy krawędź półfabrykatu leży blisko zakrzywionej ścianki części, CamCraft odczytuje ściankę części jako jedną ściankę (z tolerancją granicy 10 um, która obejmuje różnice spłaszczania łuków po obu stronach), zamiast wydzielać drobne odcinki ścianki; pozwala to uniknąć unoszenia narzędzia i przenoszenia go nad częścią do drobnych odcinków oraz zagłębiania się tam w materiał. CamCraft wykazuje poprawność albo prostej cięciwy wykonywanej z posuwem poza materiałem lub przez materiał już zebrany, albo przejazdu wzdłuż krawędzi obszaru w zakresie **Max stay-down distance**, który nie skrawa pełną szerokością narzędzia. Narzędzie unosi się tylko wtedy, gdy nie można wykazać poprawności żadnego połączenia w płaszczyźnie, zgodnie z **Lead in / Lead out > Linking > Between passes**: unosi się na wysokość odstępu bezpieczeństwa, gdy **Between passes** ma wartość **Clearance plane**, albo na płaszczyznę powrotu, gdy **Between passes** ma wartość **Retract plane** lub **Keep down**. Uniesienia są grupowane według przyczyny i płaszczyzny. Każda grupa dodaje jedną uwagę, która podaje płaszczyznę (`the tool lifted to the clearance height` lub `the tool lifted to the retract plane`), liczbę uniesień, położenie pierwszego uniesienia i przyczynę (wyjście poza wolny obszar, kolizja z uchwytem obróbkowym Do not touch, przecięcie planowanego przejścia, skrawanie nieobrobionego półfabrykatu pełną szerokością narzędzia, przekroczenie maksymalnej odległości przejazdu bez unoszenia albo brak potwierdzonego obszaru). Zamknięte kieszenie, rzędy Zigzag i spirale Adaptive zachowują dotychczasowe połączenia.

**Wejście Arc poza materiałem:** w przejściach pierścieniowych wokół części z **Pass starts at** ustawionym na **Inside** lub **Outside** (albo **Auto** po jego rozstrzygnięciu) wybór **Entry > Type = Arc** daje wejście **Arc**, przy którym narzędzie zagłębia się poza materiałem, na zewnątrz prostopadłościanu półfabrykatu o promień narzędzia plus **Approach distance**, schodzi z posuwem na głębokość przejścia i w płaszczyźnie przejścia dochodzi do pierwszego pierścienia stycznym łukiem G17. **Arc radius** domyślnie równa się średnicy narzędzia (`Auto`), a **Arc sweep** domyślnie wynosi 90 degrees (`Auto`, maksymalnie 90 degrees); jeśli promień nominalny się nie mieści, CamCraft próbuje maksymalnie czterech kolejnych zmniejszeń o połowę i dodaje uwagę, gdy używa mniejszego promienia. Promień nominalny i te cztery mniejsze promienie dają najwyżej pięć prób. Gdy przy **Outside** z **Arc** nie mieści się żadne wejście spoza materiału, generowanie kończy się odmową, a komunikat wymienia jej powód z nazwy (`entry refused: no air room for an Outside entry...`), zamiast przejścia awaryjnie na linię śrubową lub rampę; przy ponownym wejściu po uniesieniu nad materiał CamCraft próbuje najpierw dojścia spoza materiału, potem zagłębienia na dno już obrobione na tej głębokości, i odmawia, wymieniając powód z nazwy, jeśli nie mieści się żadne z nich. Wolne miejsce poza materiałem wyznacza cała sylwetka półfabrykatu widziana wzdłuż narzędzia, więc liczy się też cienki kołnierz półfabrykatu z modelu: 2D Offset oraz 2D Adaptive, który awaryjnie przechodzi na swoje pierścienie, nigdy nie schodzą przez niego w dół. Gdy żadne dojście spoza materiału nie sięga do części za kołnierzem, poziom zostaje odrzucony, a komunikat wymienia powód z nazwy ("no air room for an Outside entry" – brak wolnego miejsca na wejście Outside). Jednostronny kołnierz szerszy niż bryła powoduje odmowę dla **Outside**, a 2D Offset z **Auto** w pobliżu takiego kołnierza również odmawia, bez awaryjnego przejścia na Inside. Przy **Inside** z **Arc**, gdy nie mieści się żadne wejście spoza materiału, CamCraft używa wejścia zastępczego Helix lub Ramp i podaje jego nazwę (ostrzeżenie informacyjne `entry_stand_in`) albo odmawia, wymieniając powód z nazwy, jeśli nie mieści się żadne z nich.

**Ostrzeżenie o zagłębieniu zastępczym:** w 2D Pocket i innych płaskich układach poziomów, gdy wybrane wejście (linia śrubowa, rampa lub łuk) nie mieści się na danym poziomie, zastępuje je osiowe zagłębienie z posuwem zagłębiania. Operacja ma wtedy jedno ostrzeżenie informacyjne (`stand_in_dive` przez MCP), które podaje liczbę takich poziomów i wskazuje pierwszy ruch; uwagi do toru narzędzia wskazują, gdzie następuje każde zagłębienie. Wcześniej informowały o tym tylko uwagi. Postprocesowanie nie jest wstrzymywane, ponieważ przejście nadal jest zweryfikowane. Użyj mniejszego promienia linii śrubowej, kąta rampy lub promienia łuku albo szerszego obszaru, aby wybrane wejście się zmieściło, a jeśli zachowujesz wejście zastępcze, użyj narzędzia, które może frezować wgłębnie.

**Automatyczne przełączenie na Arc w 2D Offset:** zmiana **Pass starts at** z **Auto** na **Inside** lub **Outside**, gdy **Entry > Type** ma nadal domyślną wartość **Helix**, automatycznie przełącza **Entry** na **Arc** po wybraniu **Apply** lub **Generate** (jeden krok Undo przywraca zarówno **Auto**, jak i **Helix**). To samo przełączenie działa w MCP `add_operation` i `edit_operation`, gdy pominięto `"entry"`. CamCraft zachowuje wybrane przez Ciebie wejście, gdy `"entry"` ustawiono jawnie w tym samym wywołaniu MCP, gdy zastosowano recepturę przejścia, gdy wcześniej wybrano **Plunge** lub **Ramp**, gdy wracasz do **Auto** albo gdy ponownie wybierzesz **Helix** po przejściu na **Inside** lub **Outside**.

**Jawnie wybrane wejście Helix, Ramp lub Plunge:** wszystkie cztery typy wejścia (**Plunge**, **Ramp**, **Helix** i **Arc**) można nadal wybrać w **Lead in / Lead out > Entry > Type**. Gdy **Pass starts at** ma wartość **Inside** lub **Outside** i pozostawisz **Helix**, **Ramp** lub **Plunge**, CamCraft wykonuje wybrane wejście zgodnie z wyborem (nie ma automatycznego awaryjnego przejścia na rampę w ślepym zaułku), pokazuje zalecenie Arc bezpośrednio pod **Type** na stronie **Lead in / Lead out** operacji **2D Offset** i przy generowaniu zgłasza jedno nieblokujące ostrzeżenie informacyjne (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). To ostrzeżenie informacyjne nie wstrzymuje postprocesowania, gdy przejście zostanie zweryfikowane.

**Do not touch** (karta Geometry, **Boundaries**): wybierz powierzchnie lub łańcuchy krawędzi, które mają być chronione przed każdym przejściem, zagłębianiem, rampą, linią śrubową, przejazdem bez unoszenia i połączeniem wykonywanym szybkim ruchem, z uwzględnieniem całego zespołu narzędzia (ostrza, chwyt i oprawka narzędziowa). **Clearance** ustawia dodatkowy odstęp 3D, ponad **Stock to leave**. Chronione powierzchnie i krawędzie pozostają podświetlone w oknie widoku, gdy operacja jest zaznaczona.

**Zmiana formatu pliku niezgodna wstecz:** operacje z ochroną wymagają formatu projektu w wersji 73. Starsza kompilacja, która obsługuje tylko wersję 72 lub wcześniejszą, odrzuca nowszy plik. Nie może go otworzyć i zignorować ochrony. Starsze projekty wczytują się bez wybranych elementów chronionych. Zachowaj starszą kopię, jeśli musisz wrócić do starszej kompilacji.

**Typowe odmowy:** jak w operacji Pocket; wybranie elementu, który już należy do geometrii obrabianej tej operacji lub do granicy Include; albo brak miejsca na bezpieczne przejście wokół chronionego elementu.

## Slot (rowek)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Widok z góry prostych przejść między punktami końcowymi rowka.](../../../operation-paths.svg#Slot)

**Zastosowanie:** prosty rowek o zadanej szerokości między dwoma punktami. Rowek wpisuje się ręcznie albo przejmuje z odpowiedniej wybranej geometrii rowka; **Detect pockets / slots** może go utworzyć wzdłuż linii osiowej rozpoznanego rowka.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Slot width (szerokość rowka) | 4 |
| Geometry | Extend past A (przedłużenie za A) / Extend past B (przedłużenie za B) | 0 / 0 |
| Geometry | Floor radius (promień dna) | 0 (płaskie dno) |
| Passes (przejścia) | Stepover (szerokość frezowania) / Stock to leave (naddatek) | 3 / 0 |
| Passes (przejścia) | Pass starts at (początek przejść) | Auto (stałe) |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Zagłębianie, promień linii śrubowej 1 |

Operacja Slot wykonuje jedno ciągłe przejście na każdej głębokości. Biegnie po linii osiowej, gdy szerokość skrawania jest równa średnicy narzędzia. Szersze przejście łączy rzędy i kończy się okrążeniem wzdłuż ścianek.

**Zakrzywiona linia osiowa z profilu DXF.** Wybierz jeden otwarty łańcuch linii i stycznych łuków. Końce rowka są przejmowane z końców łańcucha, a wpisana szerokość zostaje zachowana. Operacje Slot i Trochoidal slot podążają za łańcuchem, a obszarem obróbki jest kanał, który szerokość zakreśla wzdłuż niego. Następujące przypadki są odrzucane, a komunikat wymienia je z nazwy: ostre naroże w łańcuchu ("the picked centerline has a sharp corner" – wybrana linia osiowa ma ostre naroże), łuk ciaśniejszy niż połowa szerokości rowka ("the picked centerline bends at a radius of ..." – wybrana linia osiowa zakrzywia się promieniem ...) oraz rowek węższy niż narzędzie. Na zakrzywionej linii osiowej nie są jeszcze dostępne: przedłużenia na końcach, zaokrąglone dno, wybieranie punktu początkowego lub punktu wyjścia, wejście w nawiercony wcześniej otwór ani łukowe nawroty na końcach rzędów. Na łuku operacja Trochoidal slot może odrzucić pętle wypełniające cały kanał ("the centre line turns too tightly for loops this wide" – linia osiowa skręca zbyt ciasno dla tak szerokich pętli): ustaw szerokość pętli nieco mniejszą niż kanał.

Na karcie **Passes** włącz **Arc turns at row ends**, aby zaokrąglić naroża w miejscach łączenia rzędów rowka. **Arc radius = tool radius** to ustawienie automatyczne. Wyłącz je, aby wpisać **Arc radius**. Rowek z jednym rzędem nie ma nawrotu do zaokrąglenia. W szerszych rowkach przeczytaj uwagi do toru o materiale pozostawionym przez zaokrąglanie.

W operacjach Face, 2D Contour i Slot łukowe nawroty są domyślnie wyłączone. Jawnie podany promień musi wynosić co najmniej 0.01 mm i najwyżej tyle, ile promień narzędzia.

Pola A i B znajdują się w osobnej sekcji **Manual** na karcie Geometry; pole Slot width (szerokość rowka) i wiersze przedłużeń pozostają poza nią. Gdy w operacji otwarta jest karta Geometry, nic nie jest wskazane, a panel Properties jest widoczny, okno widoku oznacza A i B krzyżykami i rysuje linię między nimi. Znaczniki podążają za każdą edycją, zanim wybierzesz Apply. Służą tylko do wyświetlania; dopiero zatwierdzona edycja jest zmianą parametru, którą można cofnąć.

**Kontrola szerokości i naddatku podczas edycji:** zmiana **Slot width**, **Stock to leave** lub **Floor radius** (promień dna) powoduje sprawdzenie, czy narzędzie się mieści, w chwili zatwierdzenia edycji (w aplikacji po **Apply**, a przez MCP przy `edit_operation`), i pozostawia dokument bez zmian, jeśli narzędzie nie może się zmieścić. Dostępne miejsce to `width - 2 * stock_to_leave`; przejście po linii środkowej na pełną szerokość, w którym średnica narzędzia jest równa temu miejscu, jest dozwolone, a każde szersze narzędzie jest odrzucane z komunikatem, który podaje jego nazwę (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less` albo `no tool fits - make the stock to leave smaller`, gdy `width - 2 * stock_to_leave <= 0`). Edycja niezwiązanych pól, takich jak posuwy lub wysokości, w istniejącym wąskim rowku nadal się udaje, dzięki czemu starsze operacje można dalej edytować.

**Częste odmowy:** "slot is narrower than the tool" (rowek jest węższy niż narzędzie); "slot width must be positive" (szerokość rowka musi być dodatnia); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (narzędzie jest za szerokie dla rowka: wybierz narzędzie o podanej szerokości lub mniejsze).

**Floor radius** tworzy rowek z zaokrąglonym dnem (rowek o dnie w kształcie łuku), wykonywany kulistym frezem trzpieniowym. Zero oznacza płaskie dno. Bottom Z to najniższy punkt zaokrąglonego dna: końcówka kuli osiąga go na linii środkowej, a środek kuli leży o jeden promień kuli powyżej. Promień dna równy promieniowi kuli daje jedno przejście wzdłuż linii środkowej na każdej głębokości. Większy promień dna daje rzędy oddalone od siebie o nie więcej niż **Stepover**. Jeden rząd zawsze leży na linii środkowej, a rzędy po obu stronach są jego lustrzanym odbiciem. Każdy rząd jest skrawany do głębokości, na której kula dotyka dna, a między rzędami narzędzie unosi się na wysokość odstępu bezpieczeństwa. Mniejsza wartość Stepover pozostawia niższe grzbiety na dnie. **Stock to leave** pozostaje na ściankach i na zaokrąglonym dnie, mierzony prostopadle do dna.

Na obu końcach każdy rząd biegnie na pełnej głębokości aż do zaokrąglonej ścianki końcowej. Zaokrąglony przekrój poprzeczny ciągnie się więc aż do ścianki końcowej: koniec dna nie ma kształtu obrotowego (kulistego). Jeśli część wymaga kulistego zakończenia, użyj operacji 3D.

Odrzucane z komunikatem, który wymienia przyczynę po nazwie: kulisty frez trzpieniowy na płaskim dnie (naroża dna pozostają nieobrobione), płaski frez trzpieniowy lub frez torusowy na zaokrąglonym dnie, promień dna mniejszy niż promień kuli, promień dna mniejszy niż połowa szerokości rowka oraz rowek zbyt płytki dla swojego zaokrąglonego dna.

Gdy włączone jest **Entry positions (pre-drilled)**, operacja Slot wykonuje zagłębianie w otwór, którego drożność potwierdza operacja wiercenia wykonywana przed nią w tym samym zamocowaniu; w przeciwnym razie obowiązuje wybrany przez Ciebie sposób wejścia (Entry), a uwaga wyjaśnia dlaczego. Zobacz [Wejście we wstępnie nawiercony otwór](#pre-drilled-entry).

**Extend past A** i **Extend past B** wydłużają przejście poza każdy z końców, wzdłuż długości rowka. Wartości muszą być skończone i nieujemne. Przedłużenia nadal podlegają kontrolom części. Przedłużenie wchodzące w materiał, który ma pozostać, blokuje postprocesowanie.

## Trochoidal slot (rowek trochoidalny)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Widok z góry nakładających się pętli przesuwających się wzdłuż rowka.](../../../operation-paths.svg#TrochoidalSlot)

**Zastosowanie:** rowek szerszy niż narzędzie, wybierany małymi przejściami pętlowymi, które utrzymują małe opasanie narzędzia. Wybierz tę operację zamiast operacji Slot w twardym materiale lub wtedy, gdy przejście rowkujące na pełną szerokość przeciążyłoby narzędzie.

**Geometria:** wpisywana tak jak w operacji Slot.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Slot width (szerokość rowka) | 16 |
| Geometry | Loop width (szerokość pętli) | Całe dostępne miejsce (szerokość pomniejszona o narzędzie) |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Passes (przejścia) | Forward step (krok do przodu) | 1 |
| Passes (przejścia) | Max engagement (maks. opasanie) | 90 deg |
| Passes (przejścia) | Return (powrót) | Microlift, wysokość 0.3 (lub powrót Retract) |
| Passes (przejścia) | Smoothing radius (promień wygładzania) | 1 |
| Passes (przejścia) | Pass starts at (początek przejść) | Auto (stałe) |
| Feeds (posuwy) | Return feed (posuw powrotny) | 2 x posuw skrawania |

Na każdej głębokości narzędzie wykonuje otwór wejściowy, a następnie skrawa nakładające się pętle wzdłuż rowka. Powrót Microlift przebiega z powrotem po właśnie wykonanym łuku na nieco wyższym Z. Przejście postępuje w tej kolejności, dzięki czemu każda pętla zaczyna się od materiału usuniętego przez poprzednie przejście.

**Najdłuższy krok do przodu.** Między dwiema pętlami na ściance zostaje mały grzbiet, a odstęp od otworu wejściowego do pierwszej pętli jest jeszcze większy: w szerokim kanale jest większy niż jeden promień narzędzia. Operacja odrzuca krok do przodu, którego grzbiety są wyższe niż 6.7 % średnicy narzędzia (0.67 mm dla narzędzia 10 mm), i podaje najdłuższy krok, który się mieści. Krok o długości jednego promienia narzędzia mieści się w wąskim kanale; szeroki kanał wymaga krótszego kroku, a w bardzo szerokim kanale żaden krok do przodu się nie mieści – komunikat odmowy wskazuje większe narzędzie albo operację kieszeni (Pocket) lub Adaptive. Domyślny limit opasania 90 stopni skraca dłuższy krok. Uwaga podaje grzbiet, gdy warto wykonać obróbkę wykańczającą po zarysie.

**Częste odmowy:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanał jest zbyt wąski, aby narzędzie mogło wykonywać w nim pętle – wykonaj go jako zwykły rowek operacją Slot); "a loop width of ... leaves the channel" (pętla o tej szerokości wychodzi poza kanał); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (przy tym kroku do przodu zostają pasy, do których narzędzie nie sięga; warunek dotyczący grzbietu jest spełniony tylko do podanej długości kroku dla tego narzędzia i kanału; w bardzo szerokim kanale żaden krok do przodu go nie spełnia – taki kanał wytnie większe narzędzie albo operacja kieszeni Pocket lub Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (przy takim mikrouniesieniu powrót odbywałby się posuwem powyżej płaszczyzny odstępu bezpieczeństwa – aby przeskoczyć wyżej, użyj powrotu Retract).

<a id="slot-undercut"></a>

## Slot Undercut (podcięcie rowka)

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Widok w przekroju frezu, który schodzi w dół na zewnątrz ścianki, przesuwa się posuwem w bok pod stropem i wycofuje się.](../../../operation-paths.svg#SlotUndercut)

**Zastosowanie:** ta część rowka, która u dołu jest szersza niż u wylotu: rowek teowy, rowek pod wpust, jaskółczy ogon, okrągły rowek z podcięciem. Głowica frezu jest szersza niż jego szyjka, więc frez nie może wejść w rowek od góry. Schodzi w dół na zewnątrz ścianki, na głębokości wchodzi posuwem bocznym w rowek, wykonuje tam każde przejście, wycofuje się posuwem tą samą drogą i dopiero wtedy się unosi.

**Narzędzie:** frez do rowków teowych, do rowków pod wpust, do jaskółczego ogona lub frez lizakowy. W bibliotece narzędzi średnica to średnica głowicy, długość ostrzy to wysokość głowicy, a średnica i długość chwytu to średnica i długość szyjki. Kąt wierzchołkowy frezu do jaskółczego ogona to kąt między jego powierzchnią dolną a powierzchnią boczną (60 dla jaskółczego ogona 60 stopni). Długość ostrzy frezu lizakowego kończy się tam, gdzie szyjka wychodzi z kuli.

**Geometria:** wpisywana. A i B to końce linii środkowej rowka. Wybrzuszenie 0 to rowek prosty; każda inna wartość sprawia, że linia środkowa jest łukiem od A do B (tangens jednej czwartej jego kąta, dodatni przeciwnie do ruchu wskazówek zegara).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Bulge (wybrzuszenie) | 0 (prosty) |
| Geometry | Undercut width (szerokość podcięcia) | 20 |
| Geometry | Entry run-in (dobieg wejścia) | 15 |
| Geometry | Neck slot width (szerokość rowka pod szyjkę) | 0 (nic powyżej szyjki) |
| Heights (wysokości) | Bottom Z (dolne Z) | dno podcięcia (wierzchołek frezu) |
| Passes (przejścia) | Stepover (szerokość frezowania) | 3 |

Szerokość podcięcia mierzy się w najszerszym punkcie frezu: na obwodzie frezu do rowków teowych lub pod wpust, na narożu wierzchołkowym frezu do jaskółczego ogona, na równiku frezu lizakowego. Pierwsze przejście biegnie po linii środkowej. Każda kolejna para przejść poszerza podcięcie o wartość Stepover.

**Największa szerokość frezowania.** Operacja Slot Undercut (podcięcie rowka) odrzuca szerokość frezowania, która pozostawia pasek materiału między dwoma przejściami. Frez do rowków teowych lub pod wpust czyści płaski pas na swoim dnie: średnicę głowicy minus dwa promienie naroża, więc frez 10 mm o promieniu naroża 1 mm przyjmuje najwyżej 8 mm. Frez do jaskółczego ogona czyści węższy koniec swojej głowicy: frez 20 mm, 60 stopni, z głowicą o wysokości 5 mm, przyjmuje najwyżej 14.226 mm. Frez lizakowy przyjmuje najwyżej średnicę swojej kulki; kulka pozostawia grzbiety na dnie, a gdy są wysokie, wymienia je uwaga. Rowek zbyt wąski, aby mógł w nim powstać pasek, przyjmuje dowolną szerokość frezowania.

Dobieg wejścia to odległość od A, wstecz wzdłuż linii rowka, do punktu, w którym frez schodzi w dół i wychodzi w górę. Umieść ten punkt poza półfabrykatem albo w kieszeni wykonanej przez wcześniejszą operację.

Najpierw wykonaj rowek pod szyjkę operacją Slot i podaj jego szerokość jako szerokość rowka pod szyjkę. Jaskółczy ogon lub rowek pod wpust otwarty od góry nie wymaga rowka pod szyjkę.

**Kontrole wstrzymujące postprocesowanie:** ruch w Z, gdy materiał znajduje się w głowicy frezu lub nad nią ("moves the undercut cutter in Z with material in or over its head" – ruch frezu do podcięć w Z z materiałem w głowicy lub nad nią); szyjka lub oprawka w materiale powyżej głowicy ("shank/ holder ... collides with the uncut stock" – chwyt lub oprawka koliduje z nieobrobionym półfabrykatem), co jest skutkiem braku rowka pod szyjkę lub zbyt wąskiego rowka; głowica lub szyjka wewnątrz części.

**Częste odmowy:** "entry slot ... mm is too narrow for the ... mm cutter neck" (rowek wejściowy jest zbyt wąski dla szyjki frezu); "undercut width ... mm is narrower than the ... mm cutter head" (szerokość podcięcia jest mniejsza niż głowica frezu); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (szerokość frezowania pozostawia pasy, których narzędzie nie może dosięgnąć); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (operacja Podcięcie rowka wykonuje przejścia frezem do rowków teowych, pod wpust, do jaskółczego ogona lub lizakowym).

**Symulacja:** widok półfabrykatu usuwa rzeczywisty kształt głowicy i szyjki, więc podcięcie jest widoczne pod stropem. Kontrola programu, wykonywana przed postprocesowaniem, odczytuje półfabrykat od góry i pozostawia półfabrykat w miejscu podcięcia bez zmian; podcięcie oceniają zamiast niej powyższe kontrole.

## Trace

<!-- catalog:examples:start -->
**Przykłady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Widok z góry toru po linii środkowej, biegnącego wzdłuż wskazanego łańcucha.](../../../operation-paths.svg#Trace)

**Zastosowanie:** prowadzenie środka narzędzia dokładnie po wskazanych krawędziach na zadanej głębokości: rowki, rysowane linie, cięcie wzdłuż łańcucha. Nie stosuje się żadnej korekcji narzędzia, więc można użyć dowolnego frezu lub narzędzia w kształcie stożka.

**Wskazania:** łańcuchy krawędzi, otwarte lub zamknięte. **Ustawienia:** Top Z, Bottom Z i głębokość skrawania (Stepdown) 5 na karcie Heights, posuwy na karcie Feeds. Nie ma karty Passes. **Częsta odmowa:** "empty trace region" (pusty obszar śladu), gdy nie wskazano niczego, czego można użyć.

Aby oznaczyć półfabrykat bez części 3D, umieść szkic na półfabrykacie i wskaż profil, pojedyncze łańcuchy lub warstwę. Trace i Engrave podążają wzdłuż otwartych i zamkniętych łańcuchów i zachowują łuki kołowe. Narzędzie unosi się między osobnymi pociągnięciami. Weryfikacja sprawdza oznaczenie względem półfabrykatu i może zablokować postprocesowanie, jeśli przejście jest niebezpieczne.

**Do not touch** na **Geometry > Boundary > Boundaries** (granice) chroni ściany modelu lub łańcuchy krawędzi. Wybierz **Pick protected**, zakończ wskazywanie i naciśnij **Apply**. Trace dzieli przejścia robocze wokół elementów chronionych i sprawdza wejścia, uniesienia oraz połączenia posuwem szybkim względem całego zespołu narzędziowego. **Clearance** (odstęp bezpieczeństwa) zwiększa dystans; całkowicie zablokowane przejście jest odrzucane z komunikatem, który wymienia je z nazwy. Odmowa wymienia z nazwy każdy element chroniony, z którym styka się narzędzie, a nie tylko pierwszy, więc można poprawić je wszystkie za jednym razem. Nie umieszczaj tego samego elementu jednocześnie w wyborze do obróbki i w wyborze chronionym.

Operacja Trace ma **Start point** i **Exit point**, wpisywane we współrzędnych X i Y modelu (te same wiersze co w operacji 2D Contour) albo ustawiane przez `edit_operation` w MCP. Pętla najbliższa punktowi początkowemu jest trasowana jako pierwsza, od miejsca, w którym punkt się z nią styka; pętla najbliższa punktowi wyjścia jest trasowana jako ostatnia i kończy się tam, gdzie styka się z nią punkt wyjścia. Wskazanie przesuwa tylko punkty początkowe pętli zamkniętych i zmienia kolejność pętli, więc przejście jest takie samo jak bez wskazań. Wskazanie zostaje odrzucone z podaniem jego nazwy, gdy jest poza zasięgiem (dalej od pętli niż 1.5 średnicy narzędzia), gdy leży w tej samej odległości od dwóch miejsc, gdy jedna pętla zamknięta nie może pomieścić zarówno początku, jak i wyjścia, oraz w operacji Trace pochylonej lub wskazanej ze szkicu.

## Engrave (grawerowanie)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Widok z góry na tor grawerowania biegnący po linii środkowej znakowania.](../../../operation-paths.svg#Engrave)

**Zastosowanie:** takie samo prowadzenie po linii środkowej jak w operacji Trace, pod nazwą przeznaczoną do grawerowania tekstów i oznaczeń frezem V. Operację Engrave należy wybrać, gdy zadaniem jest znakowanie, a Trace, gdy jest to rowek funkcjonalny; tor jest taki sam.

**Wskazania i ustawienia:** jak w operacji Trace.

Opcja **Do not touch** w **Geometry > Boundary > Boundaries** (granice) działa także w operacji Engrave. Należy wskazać chronione powierzchnie modelu lub łańcuchy krawędzi i ustawić odstęp bezpieczeństwa **Clearance** tak jak w operacji Trace. Tor zostawia wokół nich przerwy i utrzymuje ostrza, chwyt i oprawkę z dala od nich, także przy wejściach, podniesieniach i przejazdach łączących wykonywanych szybkim ruchem. Przejście, dla którego brak bezpiecznego miejsca, zostaje odrzucone. Aby zatwierdzić wskazania, należy wybrać **Apply**.

Operacja Engrave ma **Start point** i **Exit point** takie jak Trace, z tym samym zasięgiem 1.5 średnicy narzędzia i tymi samymi odmowami: pętla najbliższa punktowi początkowemu jest wykonywana jako pierwsza, od miejsca, w którym punkt się z nią styka, a pętla najbliższa punktowi wyjścia jako ostatnia. Wskazanie użyte razem z elementami **Do not touch**, w operacji Engrave z kresek szkicu lub w operacji Engrave pochylonej (3+2) zostaje odrzucone z podaniem nazwy, a nie pominięte. Bez wskazania tor pozostaje bez zmian.

<a id="typed-text"></a>

### Tekst wpisywany

Aby wygrawerować numer części lub etykietę, należy wpisać ten tekst na stronie operacji Engrave. Na liście **Source** należy wybrać **New text…**. Pod wierszem Source otwiera się formularz: tekst, wysokość wielkich liter, odstęp między literami, współrzędne X i Y na półfabrykacie oraz kąt. **Pick on stock** wypełnia X i Y na podstawie punktu na wierzchu półfabrykatu. **Engrave this text** umieszcza tekst jako profil na wierzchu półfabrykatu i ustawia go jako Source tej operacji, w jednym kroku cofania.

Formularz odrzuca te same dane co strona Stock i wskazuje każdą z nich: pusty tekst, znak bez glifu (także małe litery), wysokość lub odstęp poza zakresem albo brak półfabrykatu. Odrzucony tekst pozostaje w formularzu do poprawienia.

Gdy Source jest tekstem wpisanym, **Update text** zmienia ten profil w jednym kroku cofania. Nowe miejsce oznacza przesunięcie profilu; nowy tekst, wysokość lub odstęp powodują ponowne utworzenie profilu pod tą samą nazwą. Profil jest zwykłym profilem półfabrykatu: jest widoczny na liście w **Stock → Profiles** i może go używać także inna operacja. Aktualizacja zmienia go dla każdej operacji, która go używa, i operacje te trzeba wygenerować ponownie. **Close text** zamyka formularz; **Edit text** otwiera go ponownie. Formularz zna wartości tekstu utworzonego w bieżącej sesji; po ponownym otwarciu projektu należy wybrać **New text…**, aby utworzyć nowy.

## V-Carve

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Widok z góry na wierzchołek freza V biegnący po linii środkowej wskazanego konturu.](../../../operation-paths.svg#VCarve)

**Zastosowanie:** wycinanie liter, logo i innych zamkniętych kształtów stożkiem freza V. Wierzchołek biegnie po linii środkowej każdego wskazanego konturu i schodzi tym głębiej, im szerszy jest kształt w danym miejscu, tak że stożek dotyka obu ścianek jednocześnie. Należy wybrać tę operację zamiast Engrave, gdy kształt ma szerokość, a nie jest tylko pojedynczą kreską.

Linia środkowa to **oś środkowa**: środki okręgów, które mieszczą się wewnątrz konturu i dotykają jego ścianek. Ich lokalny promień i kąt wierzchołkowy freza V wyznaczają głębokość wierzchołka poniżej Top Z. Na przykład frez V 90 stopni w prostej kresce o szerokości 2 mm wymaga około 1 mm głębokości (tor zostawia mały naddatek na ściance); w węższej kresce narzędzie podnosi się ku powierzchni. **Bottom Z** na karcie **Heights** ogranicza tę głębokość. Jeśli Bottom Z leży tylko 0.5 mm poniżej Top Z, w tej kresce zostaje nieoczyszczone dno, chyba że włączona jest opcja **Flat clearing** na karcie **Passes**. Należy wskazać zamknięte kontury i frez V; poniższe odmowy dotyczące narzędzia i brakującej wysokości określają, co trzeba poprawić.

**Narzędzie:** frez do fazowania (frez V). Jego kąt wierzchołkowy wyznacza stożek, a jego część skrawająca musi obejmować najgłębsze przejście.

**Wskazania:** zamknięte kontury. Frez V wykonuje przejścia wewnątrz nich.

Gdy źródłem jest cały model, frez V wykonuje przejścia wewnątrz konturu, który model ma na wysokości Top Z. Użyj do tego modelu zawierającego same litery, w którym każdy otwór w literze (jak w O) jest otwarty do samego spodu modelu. Część, w której litery są wygrawerowane lub która ma niżej położoną płaską ścianę obok konturu, jest odrzucana: V-Carve skrawałoby jej gotową górną powierzchnię. Zamiast tego wskaż krawędzie grawerunku.

Gdy źródłem jest półfabrykat, frez V wykonuje przejścia wewnątrz konturu półfabrykatu. Półfabrykat, w którym znajduje się taka część, także jest odrzucany, gdy V-Carve schodzi na tyle głęboko, że sięga części. To samo dotyczy części ze skośną lub zaokrągloną ścianą powyżej Bottom. Komunikat wymienia tę część po nazwie. Aby wykonać V-Carve tylko w półfabrykacie nad częścią, ustaw Bottom powyżej części.

Wskazanie na półfabrykacie, na przykład jego górnej ściany, podlega tej samej regule, gdy wskazany obszar obejmuje górną ścianę takiej części, także wskazanej części obok półfabrykatu. Krawędzie grawerunku oraz tło wokół wypukłych liter są obrabiane przez V-Carve. Ustaw Bottom na dno grawerunku albo na tło: głębsze Bottom jest odrzucane. Frez V musi też podążać za ściankami grawerunku. Gdy ścianka jest mniej stroma niż bok freza V albo gdy we wskazanym zagłębieniu stoi stroma ściana, operacja V-Carve jest odrzucana, a komunikat podaje głębokość przejścia. Frez V o większym kącie może podążać za mniej stromą ścianką. Gdzie dwie ścianki spotykają się w narożniku części skierowanym do wnętrza grawerunku, muszą być bardziej strome niż bok freza. Ustaw Top na wysokość części obok wskazanego konturu: gdy część jest tam wyższa niż Top, bok freza V ją skrawa i operacja V-Carve jest odrzucana.

Siatka modelu lub części w półfabrykacie musi pokazywać, która jej strona jest zewnętrzna. Bryła, której trójkąty mają orientację w obu kierunkach lub która ma otwartą powłokę, jest odrzucana, ponieważ grawerunek w niej może zostać pominięty. Szczelina w siatce szersza niż 0.005 mm tworzy otwartą powłokę. Odrzucany jest także model z zamkniętą pustą przestrzenią powyżej Bottom. Napraw siatkę lub wyeksportuj model ponownie albo wskaż krawędzie grawerunku. To samo dotyczy wskazania na półfabrykacie, które obejmuje górną ścianę takiej części.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Top Z | wierzch modelu (głębokość początkowa) |
| Heights (wysokości) | Bottom Z (dolne Z) | 2 poniżej Top Z (maksymalna głębokość wierzchołka) |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Passes (przejścia) | Flat clearing (czyszczenie płaskie) | wyłączona |
| Passes (przejścia) | Floor stepover (szerokość frezowania dna) | 0.25 (widoczne tylko przy włączonym czyszczeniu płaskim) |

Tam, gdzie kształt jest szerszy niż stożek na maksymalnej głębokości, wierzchołek zatrzymuje się na Bottom Z. Czyszczenie płaskie wykonuje wtedy przejścia wyrównujące to dno na płasko, z szerokością frezowania dna; gdy jest wyłączone, w szerokich miejscach zostaje materiał, do którego stożek nie sięga.

**Największa szerokość frezowania na dnie.** Czyszczenie płaskiego dna odrzuca szerokość frezowania na dnie, która może pozostawić żebro o pełnej głębokości. Limit to połowa szerokości przejścia, jaką stożek skrawa na maksymalnej głębokości: frez V 90 stopni na głębokości 2 mm przyjmuje najwyżej 1.990 mm. Ostra końcówka pozostawia małe grzbiety przy każdym kroku bocznym; gdy są wysokie, wymienia je uwaga.

**Częste odmowy:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve wykonuje przejścia stożkiem freza V i wymaga freza do fazowania); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (część skrawająca stożka jest krótsza niż maksymalna głębokość tej operacji V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (szerokość frezowania na dnie pozostawia pasy, których narzędzie nie może dosięgnąć); "V-Carve needs Top of Part Z: set the height" (V-Carve wymaga wysokości góry części: należy ją ustawić); "this model has a flat floor ... mm under Top beside that outline" (model ma obok tego konturu płaskie dno poniżej Top); "this model closes a hole of that outline under Top" (model zamyka otwór tego konturu poniżej Top); "the model has a body with facets that are wound both ways" (model ma bryłę z trójkątami o orientacji w obu kierunkach), "with an open shell" (z otwartą powłoką), "with an edge that more than two facets share" (z krawędzią wspólną dla więcej niż dwóch trójkątów), "with no volume" (bez objętości) lub "that is wound inside-out" (o orientacji wywróconej na lewą stronę) (także zamknięta pusta przestrzeń powyżej Bottom of Part Z: ustaw Bottom powyżej niej); "the picked recess has a steep finished face that the V-bit cannot follow" (wskazane zagłębienie ma stromą gotową ścianę, za którą frez V nie może podążać); "this part stands over Top of Part Z beside the picked area" (ta część wystaje ponad Top of Part Z obok wskazanego obszaru).

<a id="2d-chamfer"></a>

## 2D Chamfer (fazowanie)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Przekrój: stożek narzędzia do fazowania przylegający do powierzchni fazowania.](../../../operation-paths.svg#Chamfer2D)

**Zastosowanie:** załamywanie górnej krawędzi frezem do fazowania w jednym przejściu: stożek narzędzia przylega do powierzchni fazowania. Należy wybrać tę operację zamiast operacji Gratowanie, gdy potrzebne jest fazowanie o podanej szerokości na krawędziach 2D.

**Wskazania:** krawędzie lub ściany, których górna krawędź ma być poddana fazowaniu. Potrzebne jest narzędzie ze stożkiem (do fazowania), którego stożek odpowiada kątowi.

Operacja 2D Chamfer z pionowym narzędziem na pętlach zamkniętych, z korekcją wierzchołka równą zero, ma **Start point** i **Exit point**, na stronie operacji i przez MCP. Każda pętla nadal jest obrabiana przejściem po pełnym obwodzie, we własnym kierunku, z wejściem i wyjściem we wskazanym miejscu styku. Gdy oba wskazania trafiają na różne pętle, pętla początkowa jest wykonywana jako pierwsza, a pętla wyjścia jako ostatnia. Dwa oddzielne miejsca na jednej pętli, przebiegi otwarte lub mieszane, dane ze szkicu, pochylone narzędzie i korekcja wierzchołka są odrzucane z podaniem nazwy.

W pionowym zamocowaniu z półfabrykatem operację można oprzeć na umieszczonym profilu DXF lub wybranych zamkniętych łańcuchach ze szkicu, bez modelu części. **Auto** odczytuje zagnieżdżenie w każdym profilu: pętle zewnętrzne to krawędzie nadlewów, a otwory to krawędzie otworów. **Inside** i **Outside** używają określonej strony materiału. Każdy wybrany łańcuch musi być zamknięty i zachowywać niepusty obszar na siatce 0.000001 mm. Łańcuch otwarty lub zapadnięty na siatce powoduje odrzucenie całego wyboru z podaniem nazwy, zamiast po cichu zniknąć obok innego łańcucha.

Szkic nie daje zgody na przejście wcinające się w część, która ma zostać zachowana. Obowiązują dotychczasowe kontrole stożka, zasięgu, korekcji wierzchołka, odstępu bezpieczeństwa i postprocesu. Kołowe łańcuchy ze szkicu korzystają z dopasowania łuków XY ograniczonego tolerancją i mogą dawać w postprocesie G2/G3; boki proste pozostają liniowe. Przed wygenerowaniem jakiegokolwiek toru każda wybrana para jest sprawdzana dla wszystkich korekcji wierzchołka i stron materiału. Łańcuchy pokrywające się, kolidujące próbkowane granice oraz zawarte w sobie łańcuchy o wspólnej krawędzi są odrzucane z podaniem obu nazw. Wybór innej strony nie omija tej kontroli.

Kontrola korzysta z próbkowanych konturów zaokrąglonych do siatki, a nie z dokładnych relacji między pierwotnymi krzywymi. Spójna granica, która w jakimś miejscu leży ściśle na zewnątrz innego obszaru, a w innym wchodzi do jego wnętrza dalej niż dopuszczalny margines pary, powoduje odmowę, nawet jeśli porządkowanie po operacjach logicznych gubi jej cienki przycięty obszar. Obowiązują także dotychczasowe kontrole głębokości przecięcia i wnikania do wnętrza. Nieprawidłowa lub przepełniająca zakres sprawdzana arytmetyka siatki powoduje odmowę z podaniem nazwy.

Dopuszczalny margines pary to suma rzeczywistych błędów cięciwy obu łańcuchów, zapasów na arytmetykę umieszczania i 0.000016 mm na efekty siatki. Zadany błąd cięciwy wynosi od 0.0001 do 0.0005 mm, ale limit 1,024 (tysiąc dwudziestu czterech) kroków może sprawić, że rzeczywisty błąd dużego łuku będzie większy. Przy tolerancji 0.01 jednakowe okręgi R4 mają margines około 0.001012884 mm, a jednakowe okręgi R200 około 0.001898476 mm. Niektóre przecięcia mniejsze niż ten margines nadal są akceptowane; nie każde nałożenie zostaje wykryte.

Stykanie się i ścisłe zagnieżdżenie nie zawsze są akceptowane. W szczególności:

- Okręgi R4 nakładające się o 0.0001 mm mogą mieć rozdzielne próbki i przejść przez postproces.
- Kształt narysowany wewnątrz innego, stykający się z nim lub z bardzo małą szczeliną, może zostać odrzucony, gdy próbkowanie dowolnego obsługiwanego typu krzywej na odcinki proste powoduje przecięcie konturów jeszcze przed zaokrągleniem do siatki. Przy tolerancji 0.01 mm okręgi R4 w `(0,0)` i R2 w `(1.19994,1.59992)` mają na rysunku szczelinę 0.0001 mm, a mimo to ich próbkowane kontury przecinają się i są odrzucane. Nie ma obiecanej największej szczeliny ani gwarancji, że każda większa szczelina zadziała; duże krzywe przy limicie 1,024 (tysiąc dwudziestu czterech) kroków mogą mieć większe błędy próbkowania.
- Bardzo małe rzeczywiste styki prostych krawędzi mogą po zaokrągleniu dać pokrywające się granice na siatce i spowodować odmowę.
- Kształt o prostych bokach **w postaci narysowanej** może stykać się z innym od wewnątrz albo mieć dodatnią szczelinę mniejszą niż oczko siatki, a po zaokrągleniu częściowo wyjść na zewnątrz. Jeśli ten sam spójny kontur sięga do wnętrza dalej, niż wynosi margines, zostaje odrzucony. Mała narysowana szczelina może zaniknąć; nie podaje się dokładnej największej zanikającej szczeliny ani gwarancji dla każdego styku lub kształtu zagnieżdżonego. Dotyczy to zaokrąglania do siatki, niezależnie od próbkowania krzywych. Styki wyłącznie zewnętrzne oraz próbkowany kształt, który po zaokrągleniu pozostaje wewnątrz, nie są z powodu tego ograniczenia zaokrąglania dodatkowo odrzucane.

Przypadki kontrolne na siatce ze ścianką prostą, ze skośną krawędzią pozostającą wewnątrz, z kształtami rozdzielnymi i zagnieżdżonymi można wygenerować i przetworzyć postprocesorem. Przypadki kontrolne z łukiem i skośną ścianką również przechodzą przez postprocesor przy domyślnej tolerancji łączenia i przy tolerancji 0.00001 mm. Przypadek kontrolny z wewnętrznym stykiem okręgów na osi generuje się, ale istniejące zgłoszenie "cross in XY at shared depth" blokuje jego postprocesowanie. Wewnętrzny skos poza siatką oraz wewnętrzny styk okręgów w kierunku niepróbkowanym są odrzucane. Są to konkretne przypadki kontrolne, a nie obietnica dotycząca każdego rysunku o takim samym ogólnym opisie. Należy sprawdzić komunikat o odmowie, w którym podano nazwę, oraz wygenerowany ruch; samo wygenerowanie nie gwarantuje zgody na postprocesowanie.

Przy niezerowej korekcji wierzchołka przejazd z korekcją, który nakłada się na sąsiedni wybrany przejazd, również jest odrzucany z podaniem nazwy łańcucha; margines próbkowania nie łagodzi istniejącej kontroli odstępu bezpieczeństwa. Istniejący test pasm korekcji także ma ograniczenie wynikające z siatki: nakładanie się pasm lub szczelina mniejsze niż oczko siatki mogą zaniknąć przy zaokrąglaniu. Dla ścianek w X=0 i X=2 oraz minimalnego promienia stożka 1.0000002 mm idealne nakładanie się pasm o 0.0000004 mm jest poniżej rozdzielczości tej siatki. Nowa kontrola wyboru nie zmienia tego istniejącego ograniczenia. Ustawienia granicy **Boundary** należy pozostawić domyślne: stożek narzędzia do fazowania leży na wskazanej ściance, więc jego przejazdu nie można odsunąć ani przyciąć. Ta istniejąca odmowa dotyczy tak samo źródeł z modelu, jak i ze szkicu; zamiast tego należy wybrać inne łańcuchy.

Przez MCP należy podać nazwę profilu jako źródło w `add_operation` albo użyć `list_features` i `set_operation_geometry`, aby wybrać identyfikatory jego łańcuchów lub warstw. Strona i kierunek pozostają parametrami operacji. Przed postprocesowaniem należy wygenerować i zweryfikować. Zapisanie i ponowne otwarcie zachowują wybrane łańcuchy i tor. Nowy składnik stempla, dotyczący tylko operacji fazowania ze szkicu, sprawia, że tory zapisane przez wcześniejsze kompilacje PR są nieaktualne, więc stary, nakładający się tor nie może przejść przez postprocesor tylko dlatego, że jego dane wejściowe się nie zmieniły. Należy wygenerować go ponownie z nowymi kontrolami wyboru. Fazowanie ze szkicu tworzy także jednorazowo odcisk dokładnej geometrii elementów podstawowych każdego użytego rysunku. Zastąpienie rysunku innym o tej samej nazwie nie może już pozostawić starego toru jako aktualnego tylko dlatego, że identyfikatory łańcuchów się nie zmieniły. Edycja dowolnej innej części tego samego rysunku także może sprawić, że operacja będzie nieaktualna; należy wygenerować ją ponownie. Identyfikatory łańcuchów używane do wyboru pozostają stałe. Stemple operacji fazowania z modelu, gratowania i innych operacji pozostają bez zmian.

Aby wykonać fazowanie tylko części pętli krawędzi bryły modelu, należy wskazać jeden lub więcej otwartych łańcuchów. Połączone wskazania tworzą jeden przebieg. Oddzielne łańcuchy otrzymują oddzielne przebiegi. Frez wchodzi w każdy przebieg i wychodzi z niego po stronie wolnej od materiału. Każdy przebieg wymaga ścianki modelu na głębokości fazowania. Gdy **Top of Part Z** znajduje się powyżej wskazanej krawędzi, a na głębokości fazowania pod nim nie ma ścianki, przebieg odczytuje zamiast tego ściankę tuż pod wskazaną krawędzią, a stożek pracuje od własnej wysokości krawędzi. Przebieg bez ścianki w żadnym z tych miejsc jest odrzucany: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Dla otwartych łańcuchów należy pozostawić wyłączone ustawienia granicy **Boundary** kształtujące obszar.

**Do not touch** na karcie Geometry chroni powierzchnie modelu lub łańcuchy krawędzi przed operacją 2D Chamfer (fazowanie). Należy wybrać **Pick protected**, wskazać elementy i kliknąć **Apply**. Ustawienie **Clearance** (odstęp bezpieczeństwa) dodaje dodatkowy dystans. Pozostałe ustawienia granicy (Boundary) nadal nie mają zastosowania. Przejazd stożka to wskazana krawędź, więc nie jest on przesuwany ani przycinany wokół elementu. Każde przejście, zagłębianie i łącznik są sprawdzane względem całego narzędzia: stożka, części z rowkami nad nim, chwytu i oprawki. Stożek jest traktowany jako stożek, a nie jako opisany na nim walec. Przy zamocowaniu pionowym łączniki wykonywane jako szybki ruch wznoszą się ponad chroniony element. Przejazd, który mimo to zbliża się bardziej, niż pozwala odstęp bezpieczeństwa, jest odrzucany komunikatem z nazwą elementu (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) i nic nie przechodzi przez postprocesor. Aby wykonać fazowanie tylko tych krawędzi, które zachowują odstęp, należy wskazać otwarte łańcuchy. Powierzchni samej fazowanej krawędzi nie można chronić: stożek ją skrawa, a komunikat o odmowie ją wymienia.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Chamfer width (szerokość fazowania) | 0.8 |
| Geometry | Chamfer angle (kąt fazowania) | 45° |
| Geometry | Side (strona) | Auto |
| Geometry | Tolerance (tolerancja) | 0.01 |

Dna nie ustawia się: wynika ono z szerokości i kąta. Nie ma karty Passes.

**Częste odmowy:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (ta operacja fazowania prowadzi swoją powierzchnię na stożku i wymaga frezu do fazowania); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (fazowanie pod danym kątem wymaga stożka o odpowiednim kącie, a wskazane narzędzie ma inny kąt); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (długość ostrza na stożku nie sięga głębokości, na której leży ta powierzchnia).

Przy zamkniętym przejściu ze źródła z modelu operacja 2D Chamfer (fazowanie) zapisuje łuki z interpolacją kołową (G2/G3) tam, gdzie dopasowanie mieści się w tolerancji.

## Obróbka kołowa (Circular)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Widok z góry na koncentryczne przejścia wybierające okrągłą kieszeń.](../../../operation-paths.svg#Circular)

**Zastosowanie:** okrągła kieszeń o zadanym środku i promieniu, frezowana pierścieniami, z dnem płaskim lub kopulastym (**Vault - dome floor**). Należy wybrać tę operację zamiast Pocket, gdy okrąg wynika z wymiaru, a nie z powierzchni modelu.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Center X (środek X) / Center Y (środek Y) | 0 / 0 |
| Geometry | Radius (promień) | 25 |
| Geometry | Vault - dome floor (dno kopulaste) | wyłączona |
| Passes (przejścia) | Stepover (szerokość frezowania) / Stock to leave (naddatek) | 3 / 0 |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 5 |
| Lead in (dobieg) / Lead out (wybieg) | Entry (wejście) | Zagłębianie, promień linii śrubowej 1 |

Płaska operacja Circular wykonuje wszystkie pierścienie jednego poziomu w jednym przejściu na głębokości, z jednym wejściem na każdy poziom, na pierwszym pierścieniu w kolejności ustawionej w **Pass starts at**. Łącznik z jednego pierścienia do następnego to posuw radialny w płaszczyźnie przejścia, którego bezpieczeństwo potwierdza reguła pierścieni, więc narzędzie nie unosi się i nie wchodzi ponownie przy każdym pierścieniu. Łącznik, którego bezpieczeństwa nie można potwierdzić, jest zamiast tego wykonywany z uniesieniem, a uwaga przy torze podaje przyczynę. Promienie pierścieni i łuki każdego pierścienia nie zmieniają się.

Płaska operacja Circular przyjmuje punkt początkowy i punkt wyjścia (karta Geometry albo kliknięcie w oknie widoku). Każdy punkt jest odczytywany jako półprosta od środka okręgu; liczą się tylko jego X i Y. Pierwszy pierścień w kolejności **Pass starts at** zaczyna się na półprostej początkowej, a każdy następny pierścień zaczyna się na półprostej przeciwnej. Na ostatnim poziomie ostatni pierścień skrawa pełny obrót, a następnie biegnie dalej, w kierunku przejścia, do półprostej wyjścia. Punkt w środku, poza okręgiem, w sklepieniowej operacji Circular lub w wychylonej operacji Circular powoduje odmowę, która wymienia ten punkt z nazwy. Gdy żaden punkt nie jest ustawiony, tor się nie zmienia.

Przy wybiegu **Perpendicular** ostatni pierścień każdego poziomu odchodzi od ścianki z posuwem skrawania, prosto ku środkowi okręgu, zanim narzędzie się uniesie. W pierścieniu zbyt małym na wybieg nie ma miejsca na odejście w bok: narzędzie wysuwa się wtedy z posuwem prosto w górę z własnego przejścia, a tor to sygnalizuje. Gdy wybieg nie jest ustawiony, tor się nie zmienia.

Łącznik z uniesieniem wraca w dół za pomocą wybranego wejścia Ramp lub Helix. Gdy nie jest to możliwe, narzędzie wykonuje zamiast tego zagłębianie. Jeśli to zagłębianie trafia w słup materiału, którego nie usunęło żadne wcześniejsze przejście, tor ostrzega komunikatem `EntryStandIn` (zliczając każde takie zagłębianie), a uwaga brzmi "plunged into material at the plunge feed" (zagłębienie w materiał z posuwem zagłębiania). Ostrzeżenie ma charakter informacyjny: postprocesowanie nie jest wstrzymywane. Narzędzie, które nie skrawa w osi, nigdy nie wykonuje takiego zagłębiania; jego łączniki z uniesieniem wracają w dół ruchem śrubowym. Środek odbiegający od siatki mikrometrowej o ułamek mikrometra łączy swoje pierścienie w płaszczyźnie tak jak każdy inny.

Dno **Vault** zachowuje kolejność pierścień po pierścieniu: każdy pierścień ma własną sekwencję głębokości, a operacja Circular wznosi się pionowo do płaszczyzny odstępu bezpieczeństwa **Clearance** ustawionej w **Heights**, przemieszcza się na tej wysokości i wchodzi w następny pierścień. Na przykład przy Top Z 0 i Clearance Z 10 mm przejazd między pierścieniami dna kopulastego odbywa się na Z 10, nawet gdy pierścienie skrawają poniżej Z 0. Ustawienie, w którym "clearance plane below the first cut level" (płaszczyzna bezpieczeństwa leży poniżej pierwszego poziomu przejścia), jest odrzucane; przed generowaniem należy podnieść Clearance.

**Częste odmowy:** "circle radius must be positive" (promień okręgu musi być dodatni); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (szerokość frezowania nie może przekraczać promienia frezu, bo ostatni pierścień mógłby zostawić nieobrobiony rdzeń).

## Gwint (Thread)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Widok śrubowego ruchu narzędzia wokół gwintu wewnętrznego.](../../../operation-paths.svg#Thread)

**Zastosowanie:** frezowanie gwintu wewnętrznego frezem do gwintów ruchem śrubowym. Należy wybrać tę operację zamiast cyklu gwintowania gwintownikiem przy dużych gwintach, twardych materiałach lub na maszynie bez wrzeciona do gwintowania sztywnego. Skok gwintu wynika z narzędzia.

**Wskazania:** otwory, wyszukiwane za pomocą **Detect holes**. Narzędzie: frez do gwintów (narzędzie typu gwintownik z zapisanym skokiem gwintu).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Bottom Z (dolne Z) | własne dno każdego otworu (nadpisanie opcjonalne) |
| Passes (przejścia) | Radial infeed per pass (dosuw radialny na przejście) | 0.1 |
| Feeds (posuwy) | Climb milling (frezowanie współbieżne) | włączone (gwint prawy) |

**Gwint pod pogłębianiem walcowym** jest wykonywany od dna pogłębiania walcowego w dół, w węższym otworze pod nim. Trzy przypadki są odrzucane komunikatem z nazwą i współrzędnymi X Y otworu: otwór, który nie biegnie nieprzerwanie w dół aż do dna gwintu ("thread milling cuts only a bore it can see" - frezowanie gwintu obrabia tylko otwór, który widzi); gwint sięgający do stopnia, gdy wąski otwór ma nad dnem gwintu głębokość mniejszą niż jeden skok gwintu; oraz stopień wchodzący do wnętrza średnicy zewnętrznej gwintu, gdzie zęby frezu by go skrawały.

**Otwór przelotowy** jest gwintowany aż do wyjścia. Frez wychodzi poza wyjście o **Break-through** (karta Heights). Domyślnie jest to jedna podziałka gwintu lub ćwierć skoku dla gwintu o więcej niż 4 początkach, ponieważ łuk wejścia (lead-in) wznosi się o ćwierć skoku, zanim zacznie się gwint. Jeśli podasz mniejszy Break-through niż to wzniesienie, operacja ma uwagę, która podaje, jaka część otworu przy wyjściu pozostaje bez gwintu. Frez potrzebuje tyle wolnego miejsca pod częścią.

**Częste odmowy:** "thread milling needs at least one hole" (frezowanie gwintu wymaga co najmniej jednego otworu); "a thread mill needs a positive pitch to time its helix against" (frez do gwintów wymaga dodatniego skoku gwintu, aby zsynchronizować ruch śrubowy); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (dosuw musi mieścić się między zerem a głębokością gwintu wynikającą z tego skoku gwintu); "the thread at (...) reaches into the step ..." (gwint sięga do stopnia); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (stopień nad gwintem wchodzi do wnętrza jego średnicy zewnętrznej).

## Wiercenie (Drill)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Widok z boku na osiowy ruch wiercenia i powrót.](../../../operation-paths.svg#Drill)

**Zastosowanie:** wiercenie, nawiercanie, gwintowanie gwintownikiem i wytaczanie cyklami stałymi. **Detect holes** wypełnia listę otworów na podstawie modelu; nowa operacja Drill jest na początku pusta i odmawia generowania, dopóki nie ma otworów.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | R plane (płaszczyzna R, tu zaczyna się posuw) (`top_z` w MCP) | góra modelu + 2 mm |
| Heights (wysokości) | Bottom Z (dolne Z) | własne dno każdego otworu; **Override the hole floors**, aby ustawić dno samodzielnie |
| Passes (przejścia) | Cycle (cykl) | Auto: decyduje narzędzie (gwintownik gwintuje, wytaczadło wytacza, wiertło dobiera cykl według głębokości w materiale w stosunku do swojej średnicy); albo Spot (nawiercanie), Drill (wiercenie), Peck (dziobanie), Tap (rigid) (gwintowanie sztywne), Bore (wytaczanie), Back bore (wytaczanie wsteczne), Tap (floating holder) (gwintowanie, oprawka pływająca), Ream (rozwiercanie), Fine bore (wytaczanie dokładne), Deep peck (full retract) (głębokie dziobanie, pełny powrót), Tap (rigid, chip break) (gwintowanie sztywne, z łamaniem wióra) |
| Passes (przejścia) | Peck depth (głębokość dziobania) | Auto (według cyklu) |
| Passes (przejścia) | Dwell at bottom (przerwa czasowa na dnie) | 0 s |

Narzędzia: wiertło, gwintownik lub wytaczadło.

W MCP (`add_operation`, `edit_operation` i `list_operation_types`) `top_z` to płaszczyzna R cykli wiercenia: wysokość, na której kończy się szybki ruch i zaczyna się ruch z posuwem, a nie wlot otworu. W nowej operacji Drill `top_z` ma domyślnie wartość 2 mm powyżej góry modelu, aby narzędzie dojeżdżało z zachowaniem odstępu od powierzchni, a gwintownik miał dobieg. Jeśli ustawisz płaszczyznę R na górze otworu, CamCraft nadal wygeneruje i przetworzy operację postprocesorem oraz doda uwagę (`R plane on hole top:`) z ostrzeżeniem, że nie ma odstępu na dojście ani dobiegu gwintownika.

Auto mierzy głębokość każdego otworu od jego wlotu, a nie od płaszczyzny R. Pusta przestrzeń między płaszczyzną R a otworem się nie liczy. Wiertło otrzymuje cykl wiercenia (`G81`) do głębokości jednej średnicy w materiale, cykl dziobania z łamaniem wióra (`G73`) do czterech średnic, a powyżej tej wartości dziobanie z pełnym powrotem (`G83`). Wybierz **Deep peck (full retract)**, aby uzyskać `G83` w dowolnym otworze, na przykład w ciągliwym materiale, w którym wióry się zbijają.

Wybierz **Tap (rigid, chip break)** (`chip_break_tap` w MCP) dla gwintownika, który musi łamać wiór w głębokim otworze lub w materiale dającym długi, ciągnący się wiór. Gwintownik nacina jeden odcinek o długości **Peck depth**, wycofuje się z gwintu i nacina dalej. Jest to bezpieczne tylko na sterowaniu, które utrzymuje synchronizację wrzeciona i posuwu podczas wycofywania gwintownika. Dlatego ten cykl nigdy nie jest wybierany automatycznie i wymaga wpisanej głębokości dziobania: ustawienie Auto jest odrzucane z komunikatem, który je wymienia. Zapisuje go tylko postprocesor Fanuc, jako `Q` w `G84` po `M29 S`, i tylko przy włączonej opcji **Rigid tap M29 before G84**. Każdy inny postprocesor odrzuca operację, wymieniając ją z nazwy, i nie zapisuje żadnego pliku. O tym, jak daleko sięga każde wycofanie, decyduje sterowanie (krótki odcinek lub do płaszczyzny R; parametr Fanuc 5200 bit 5). Tor narzędzia i symulacja pokazują każde wycofanie do płaszczyzny R, czyli dłuższy z tych dwóch wariantów.

Wiercenie odrzuca wysokość przeskoku, dno, głębokość dziobania lub wyznaczone dno, które nie są liczbą skończoną, wskazując je z nazwy, zanim zaplanuje dziobanie. Operacja Cross Drill sprawdza też względem promienia półfabrykatu każdy szybki ruch, który przechodzi w posuw, i odrzuca szybki ruch, który przecina wrzeciono lub umieszcza krawędź wiertła wewnątrz promienia półfabrykatu.

Otwory poprzeczne to obróbka narzędziami napędzanymi: wymagają tokarki lub centrum tokarsko-frezarskiego z głowicą rewolwerową. Na frezarce, przecinarce plazmowej, waterjet, laserze, elektrodrążarce drutowej lub wgłębnej **Generate** odrzuca operację Cross Drill, wymieniając ją z nazwy ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). **Detect holes** na frezarce pomija otwór radialny i informuje, gdzie on jest i co zrobić: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (otwór radialny został pominięty: maszyna jest frezarką bez głowicy rewolwerowej - wywierć go w zamocowaniu, w którym jest zwrócony w stronę narzędzia).

Operacja wiercenia poprzecznego (Cross Drill) może używać modelu o obniżonej wierności, gdy błąd jego siatki pozostawia dodatnią tolerancję weryfikacji. CamCraft zwiększa wymagane odsunięcie, wejście, zasięg i odstęp bezpieczeństwa oprawki, aby uwzględnić ten błąd. Zaostrza też kontrole szybkich ruchów: radialnych i względem części. Jeśli błąd wykorzystuje całą tolerancję, zaimportuj model ponownie z większym limitem kroków.

Cykl **Bore** (rozwinięte wytaczanie: wejście z posuwem, potem wyjście szybkim ruchem) wymaga zatrzymania wrzeciona przed powrotem. Heidenhain, TinyG i Carvera nie potrafią tego zrobić, dlatego odrzucają ten cykl, z przerwą czasową lub bez niej: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". Zwykłe wiercenie pozostaje dostępne w tych postprocesorach. Wybierz inny postprocesor lub inny cykl.

Wykrywanie otworów nie łączy współosiowych otworów w osobnych płytach. Dwa otwory leżące w jednej linii po dwóch stronach zamkniętej pustej przestrzeni (ściana szersza niż ściany po obu jej stronach, tak że żadne proste narzędzie nie sięga do niej z żadnego końca) to dwa otwory, każdy nieprzelotowy przy tej przestrzeni, a nie jeden stopniowany otwór przelotowy biegnący przez pustkę.

W operacjach Drill, Bore i Thread każda grupa Start point (punkt startowy) i Exit point (punkt wyjścia) ma przycisk **Pick**: kliknięcie otworu wpisuje środek tego otworu. Kliknięcie poza otworem niczego nie wpisuje, o czym informuje wiersz stanu. Operacja Drill, która gwintuje (**Tap (rigid)**, **Tap (floating holder)** lub Auto z gwintownikiem), odrzuca otwór, którego nic nie wywierciło. CamCraft odczytuje surowy półfabrykat wewnątrz okręgu średnicy mniejszej gwintu, od góry do najniższego punktu gwintownika, a tam, gdzie surowy półfabrykat stoi na przeszkodzie, również półfabrykat, który pozostawiają wcześniejsze operacje tego zamocowania. Otwór, który nadal jest zamknięty, jest odrzucany z komunikatem, który go wskazuje i podaje jego położenie, wysokość stojącą na przeszkodzie oraz średnicę mniejszą do wywiercenia: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap". Jeśli wcześniej nic nie wycięto lub wcześniejszego programu nie można odczytać, otwór nie jest uznawany za otwarty. Zamocowanie bez półfabrykatu nigdy nie jest traktowane jako pusta przestrzeń, więc tylko wcześniejszy program może tam otworzyć otwór. Przeniesienie operacji Drill za gwintowanie oznacza operację gwintowania jako nieaktualną.

Operacje Drill, Bore i Thread nie zgłaszają już wcięcia w część przy każdym ruchu, gdy otwór nieprzelotowy ma cienkie dno leżące nad niżej położonym otworem, a narzędzie mieści się w otworze. Cienkie dno nie powoduje już, że otwór poniżej jest pokazywany jako ścianka tego otworu. Ścianka, która stoi w otworze, taka jak płaska ścianka otworu w kształcie litery D, lub otwór w modelu węższy od zadeklarowanego, nadal wstrzymuje postprocesor.

**Typowe odmowy:** "no holes to drill"; "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model"; "tap leaves no thread core" (gwintownik nie pozostawia rdzenia gwintu); gwintowanie otworu, który nie został wywiercony.

## Bore (wytaczanie)

<!-- catalog:examples:start -->
**Przykłady**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Widok interpolacji kołowej wewnątrz otworu.](../../../operation-paths.svg#Bore)

**Zastosowanie:** wybieranie i obróbka wykańczająca otworu frezem trzpieniowym mniejszym niż otwór. Strategia **Rings** wykonuje szerokie otwory w koncentrycznych pierścieniach, poziom po poziomie: na każdym poziomie narzędzie zagłębia się w środku, radialne przejścia otwierają każdy pas pierścienia, a ostatni pierścień wykańcza ściankę. Strategia **Helical** wykonuje pogłębianie walcowe lub otwór o średnicy do dwukrotności średnicy narzędzia bez operacji zagłębiania (patrz niżej). Wybierz operację Bore zamiast cyklu wytaczania w operacji Drill, gdy nie ma wytaczadła o właściwym rozmiarze.

**Wybór:** otwory znalezione za pomocą **Detect holes**.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Stepdown (głębokość skrawania; dla Helical: podziałka linii śrubowej) | 5 |
| Heights (wysokości) | Bottom Z (dolne Z) | własne dno każdego otworu |
| Passes (przejścia) | Strategy (strategia) | Rings (poziom po poziomie) |
| Passes (przejścia) | Spring pass (przejście sprężynujące, tylko Helical) | wyłączona |
| Passes (przejścia) | Pass starts at (początek przejścia, tylko Rings) | Auto |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0 |
| Passes (przejścia) | Tolerance (tolerancja) | 0.01 |

**Pass starts at** ustala kolejność pierścieni na każdym poziomie. **Auto** skrawa od środka na zewnątrz i kończy na ściance. Otwór nie ma ścianki wewnętrznej, więc **Inside** daje tę samą kolejność. **Outside** najpierw skrawa pierścień przy ściance, a następnie pracuje w kierunku środka. Każdy poziom nadal zaczyna się od zagłębienia w środku.

**Typowe odmowy:** "boring needs at least one hole" (wytaczanie wymaga co najmniej jednego otworu); "clearance plane below a hole entry" (płaszczyzna odstępu bezpieczeństwa poniżej wejścia do otworu).

W otworze nieprzelotowym rozstaw pierścieni uwzględnia zasięg frezu przy dnie, dzięki czemu frez z promieniem naroża nie pozostawia wewnętrznego grzbietu na dnie. Małe otwory zachowują pojedynczy pierścień, gdy jego pasy na dnie stykają się ze sobą. Plan wymagający więcej niż 4,096 (cztery tysiące dziewięćdziesiąt sześć) pierścieni jest odrzucany przed generowaniem; sprawdź rozmiary otworu i narzędzia.

Strona operacji Bore ma grupę **Entry**: zagłębianie (domyślnie), **Ramp** lub **Helix**. Kąt rampy dojścia i kąt linii śrubowej ograniczają każde zejście. Wejście po rampie lub linii śrubowej działa nawet w otworze o 0.025 mm szerszym niż narzędzie. Wejście Arc jest odrzucane z komunikatem, który je wymienia.

Wejście **Ramp** w operacji Bore porusza się zygzakiem wzdłuż pierwszego radialnego przejścia. Nieustawiony kąt wejścia oznacza 3 stopnie. Osobny kąt połączenia nie czyni go bardziej stromym. Jeśli to przejście jest zbyt krótkie, tor informuje, że zamiast tego stosuje zagłębianie z posuwem zagłębiania; powrotne zejście do pierścienia również jest wymienione w uwagach o wejściu.

### Strategia Helical

Na karcie Passes ustaw **Strategy** na **Helical**. Dla każdego otworu narzędzie przemieszcza się nad otwór na wysokości odstępu bezpieczeństwa i schodzi na wysokość zagłębiania nad materiałem. Następnie skrawa jedną ciągłą linię śrubową, z krawędzią frezu na gotowej ściance, stamtąd aż do dna otworu. Na dnie wykonuje jeden pełny płaski okrąg, aby usunąć stopień po rampie. Potem odsuwa się od ścianki do środka i wykonuje powrót. **Spring pass** dodaje drugi okrąg na dnie bez dodatkowej głębokości. W otworze przelotowym linia śrubowa biegnie dalej poniżej dna o wartość przebicia.

Na karcie Heights głębokość skrawania nosi nazwę **Helix pitch**: to obniżenie na każdy zwój linii śrubowej. **Climb milling** na karcie Feeds ustawia kierunek (frezowanie współbieżne to ruch przeciwny do ruchu wskazówek zegara, G3). Linia śrubowa używa posuwu rampy z karty Lead-in, jeśli go ustawisz, a w przeciwnym razie posuwu skrawania. Gdy włączone jest ograniczenie **Engagement** na karcie Lead-in, posuw na linii śrubowej i posuw na pierwszym okręgu po dnie są skalowane do tego ograniczenia, a uwagi do toru o tym informują. Przejście sprężynujące zachowuje posuw skrawania. Połączenia między poziomami z karty Lead-in nie mają zastosowania, ponieważ linia śrubowa nie ma poziomów.

Jedna linia śrubowa oczyszcza dno tylko wtedy, gdy wewnętrzna krawędź frezu sięga środka. Dla płaskiego frezu trzpieniowego największy otwór to dwukrotność średnicy narzędzia (plus dwukrotność naddatku do pozostawienia): frez trzpieniowy Ø6 wykonuje otwory do Ø12. **Detect holes** pomija szerszy otwór i podaje jego nazwę. Dla takiego otworu użyj strategii Rings lub większego narzędzia.

Frez, który nie skrawa przez środek, ma w swojej osi nieskrawający rdzeń (ćwierć jego średnicy, ta sama zasada co przy zagłębianiu). Linia śrubowa obrabia oś otworu tylko wtedy, gdy okrąg przy ściance pozostaje od tej osi co najmniej w takiej odległości, więc najmniejszy otwór dla takiego frezu to jego średnica plus połowa jego średnicy (plus dwukrotność naddatku do pozostawienia): Ø9 dla frezu trzpieniowego Ø6. Narzędzie skrawające przez środek nie ma takiego ograniczenia.

**Pass starts at** nie ma zastosowania do strategii Helical, ponieważ przy jednej linii śrubowej na otwór nie ma kolejności pierścieni. Pozostaw ustawienie **Auto**.

Przykład: pogłębianie walcowe pod M6, Ø11 x 7 głębokości, płaskim frezem trzpieniowym Ø6 ze skokiem linii śrubowej 1 mm. Narzędzie zaczyna linię śrubową 2 mm nad materiałem (domyślna wysokość zagłębiania) i wykonuje dziewięć zwojów do dna. Następnie wykonuje jeden okrąg po dnie.

**Odmowy strategii Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (otwór jest zbyt szeroki dla jednej linii śrubowej tym frezem: linia śrubowa pozostawia rdzeń na dnie); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (linia śrubowa w otworze opada zbyt stromo: ustaw głębokość skrawania, czyli skok linii śrubowej, na podaną wartość lub mniejszą) (wartość jest zaokrąglona w dół, więc możesz ją wpisać tak, jak jest pokazana). Linia śrubowa o nachyleniu większym niż 15 stopni jest bliska zagłębianiu. Występuje to w otworze tylko niewiele szerszym od narzędzia. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (otwór jest zbyt mały dla linii śrubowej frezem, który nie skrawa przez środek); "Pass starts at ... is not available with the Helical strategy" (to ustawienie nie jest dostępne w strategii Helical).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

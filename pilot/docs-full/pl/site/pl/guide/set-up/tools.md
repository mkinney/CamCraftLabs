+++
title = "Narzędzia i biblioteki narzędzi"
description = "Twórz narzędzia, ustawiaj oprawki i numery narzędzi oraz wymieniaj biblioteki narzędzi CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

<a id="create-and-edit-a-tool"></a>

## Tworzenie i edycja narzędzia

Otwórz {{ <icon name="tools" /> }} **Tools** po lewej stronie wstążki. Wybierz **New...**, następnie **New tool…**, nadaj narzędziu unikatową nazwę i wybierz jego typ. Wprowadź wartości dotyczące części skrawającej, rowków wiórowych, chwytu, oprawki, prędkości obrotowej i posuwu. Wybierz **Add tool**, aby je zapisać.

**Tools** otwiera osobne okno **Tool library**, a nie zadokowany panel. Możesz trzymać je otwarte obok rzutni, gdy Properties pokazuje inny obiekt. Dawnej zadokowanej karty Tool library już nie ma. **View > Tool library…** także otwiera to okno. Na karcie **Cutting tools** wybierz **Document**, aby zobaczyć narzędzia zlecenia, lub **Catalog**, aby zobaczyć narzędzia wbudowane. Filtry typu i nazwy narzędzia działają dla obu źródeł. **My library** pokazuje Twoje własne części składowe narzędzi (zobacz [Części składowe narzędzi i stosy](#tool-components-and-stacks)).

Na każdej stronie okno ma jeden nagłówek i jedną stopkę. Nagłówek zawiera przejście wstecz, nazwę strony oraz karty **Cutting tools** i **Holders**. Stopka pokazuje wskazówkę i przyciski strony: **Close** na liście albo **Duplicate**, **More**, **Revert** i **Apply** przy otwartym narzędziu. Nowe narzędzie ma tam **Cancel** i **Add tool**.

**Duplicate** jest niedostępny, dopóki edytor przechowuje wersję roboczą, która nie została zastosowana: pola narzędzia, wybór oprawki lub kontur oprawki Custom, zaimportowaną lub ponownie umieszczoną bryłę albo stos części składowych różniący się od zapisanego. Tekst wyświetlany po wskazaniu przycisku wymienia każdą wersję roboczą z niezastosowanymi zmianami. **Apply** zatwierdza je wszystkie. Kliknięcie niedostępnego przycisku nic nie robi i zachowuje wersję roboczą. Po zastosowaniu wersji roboczej Duplicate znowu działa. **Export…** i **Save to My tools** w **More** czekają z tego samego powodu: zapisują przechowywane narzędzie, a nie wpisane przez Ciebie wartości.

Lista narzędzi ma jeden wiersz nagłówka z jednym polem wyszukiwania, **Search tools**. Wyszukiwanie przeszukuje nazwę, typ, średnicę, oprawkę, numer narzędzia, numer części i dostawcę. Nagłówek pokazuje "N of M tools" (N z M narzędzi). Pasek po lewej pokazuje poszczególne kategorie narzędzi. Lista ma kolumnę **Recipes** i kolumnę **in document**.

Kliknij nagłówek kolumny, aby posortować listę: pierwsze kliknięcie sortuje od A do Z, następne od Z do A, a trzecie przywraca pierwotną kolejność. Nagłówki od **T** do **Recipes** sortują; kolumny rysunku i oznaczeń nie sortują. Sortowanie zmienia tylko widok: nie zmienia żadnego narzędzia i niczego nie dodaje do Undo.

Na liście Document kolumna **Holder** informuje, jaką oprawkę ma narzędzie:

| Oprawka | Narzędzie ma | Długość bazowa |
|---|---|---|
| Nazwę, na przykład "BT40 ER32 x 115" | oprawkę z biblioteki | długość bazowa plus wysięg |
| **Drawn** | narysowany profil oprawki | **Unknown** |
| **Body** i nazwę pliku | zaimportowaną bryłę | **Unknown** lub kreska w przypadku bryły tokarskiej |
| **Assembly** | stos części składowych | kreska: otwórz narzędzie, aby zobaczyć jego stos |
| **No holder** | brak oprawki | kreska |

Narysowany profil i zaimportowana bryła nie określają długości bazowej, a CamCraft nie zgaduje jej na podstawie konturu. Wskaż komórkę Holder, aby zobaczyć, czego używają kontrole kolizji. W przypadku narzędzia do frezowania z wartością **No holder** używają one walca oprawki wynikającego z wymiarów narzędzia, a tekst podaje jego rozmiar.

Aby zmienić narzędzie dokumentu w tym oknie, zaznacz je na liście Document i wybierz **Edit...**. Narzędzie zajmuje całe okno, z rysunkiem obok pól; **‹ List** wraca do listy. Pola znajdują się w sekcjach **Tool**, **Geometry**, **Holder**, **Cutting data** i **Details** (grupa materiałowa i dane katalogowe). Zmień pola i wybierz **Apply**: liczby, oprawka i nazwa stanowią jeden krok cofania. Jeśli którakolwiek z tych zmian zostanie odrzucona, nic nie jest zapisywane, a każda wpisana wartość pozostaje. Gdy opuścisz narzędzie przez **‹ List**, inną stronę lub **Close**, Twoje zmiany także są stosowane. **Revert** je odrzuca. Okno przechowuje własną wersję roboczą; wpisywanie w nim nie nadpisuje osobnej wersji roboczej w Properties. Zaznaczenie narzędzia w oknie nie przełącza Properties na to narzędzie.

Otwarte narzędzie pokazuje nazwę, numer narzędzia, rowki wiórowe, kąt pochylenia linii śrubowej, materiał narzędzia i zdolność skrawania w osi. Pokazuje też wysięg oraz wynikającą z niego długość bazową. Kontrola zakresu mocowania informuje, gdy chwyt wykracza poza zakres mocowania oprawki. Wysięg odpowiada długości narzędzia poza oprawką (rowki wiórowe i chwyt razem), dopóki nie wpiszesz własnej wartości. Nigdy nie może być większy niż ta długość: strona informuje o tym, gdy krótsze narzędzie go zmniejsza. Widok domyślny to rysunek narzędzia z boku w skali.

Gdy dodajesz narzędzie na maszynie z zarezerwowanymi gniazdami, okno pokazuje ten sam kolejny numer narzędzia, który nadaje **Add tool**. Jeśli na maszynie wszystkie gniazda sondy impulsowej są zajęte, pojawia się odmowa z informacją, co zrobić. Jeśli prędkość narzędzia wykracza poza zakres wrzeciona zamontowanej maszyny, okno i narzędzie MCP `add_tool` ostrzegają od razu. Kontrola maszyny wskazuje sposób naprawy: zmień prędkość narzędzia albo zastosuj dane skrawania.

Nadal możesz zaznaczyć narzędzie dokumentu w przeglądarce, aby edytować jego ustawienia w Properties. **Edit tool shape** otwiera dotychczasowe okno kształtu; jeśli Properties pokazuje inne narzędzie, najpierw przełącza się na to narzędzie, aby można było edytować jego kształt. Zmiany i importy trafiają do historii cofania. Zmiana geometrii może sprawić, że operacje używające tego narzędzia staną się nieaktualne. Przed postprocesowaniem wygeneruj te operacje ponownie.

Źródło **Catalog** w oknie Tool library oferuje narzędzia wbudowane. Wybierz **Add** obok dostępnej pozycji, aby skopiować ją do dokumentu. Kopię można potem edytować. Sekcja **Details** edytora przechowuje grupę materiałową, numer części, dostawcę, powłokę i uwagi; kąt pochylenia linii śrubowej znajduje się w sekcji **Geometry**. Są przenoszone razem z narzędziem w projekcie i w bibliotece. Import dopasowuje narzędzia według nazwy, nie według numeru części.

Gwintownik zapisuje swój kierunek gwintu. Edytor gwintownika ma pole wyboru **Left-hand tap**. Wskazówka przy wierszu informuje, że postprocesor, który nie deklaruje `leftHandTapping`, odrzuca ten gwintownik przy postprocesowaniu. Starsze narzędzia są prawe. Postprocesor Haas zapisuje lewe gwintowanie sztywne jako G74 z M04. Żaden z pozostałych wbudowanych postprocesorów nie zapisuje cyklu gwintowania lewego, więc CamCraft odrzuca na nim lewy gwintownik przy postprocesowaniu, zanim zostanie zapisany jakikolwiek plik NC. Komunikat podaje nazwę operacji: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Kod wynikowy dla prawych gwintów pozostaje bez zmian. Kierunek jest przenoszony razem z narzędziem w projektach, bibliotekach narzędzi i przy cofaniu.

Narzędzie skrawające także zapisuje swój kierunek skrawania. Każdy rodzaj narzędzia, który obraca się we wrzecionie, ma wiersz **Left-hand cutter (M4)**. Dla narzędzia lewotnącego postprocesor zapisuje `M4`. Postprocesor, który nie potrafi odwrócić obrotów wrzeciona, odrzuca narzędzie lewotnące, podając w komunikacie jego nazwę, zarówno przy tworzeniu, jak i przy postprocesowaniu. Zmiana kierunku sprawia, że operacje używające tego narzędzia stają się nieaktualne. Projekt z narzędziem lewotnącym wymaga pliku projektu w wersji 83 lub nowszej.

Wybierz **Edit tool shape**, aby otworzyć `Tool shape: <name>`. Najpierw znajduje się biblioteka oprawek, a po niej karty **Body** i **Profile**. Tam edytuje się importowane bryły i narysowane profile; ustawienia narzędzia pozostają w Properties. **Close** zamyka okno kształtu i zachowuje narzędzie.

Podgląd z boku rysuje pasma oprawki używane przez kontrolę kolizji. W przypadku niezmienionej przez Ciebie domyślnej oprawki maszyny obejmuje on zachowawcze minimum w postaci walca z parametrów, którego używają kontrole. Widok 3D bryły pojawia się, gdy przycisk Pick jest aktywny i czeka na wskazanie wierzchołka lub osi.

Podgląd 3D w oknie Tool library rysuje śrubowe rowki wiórowe na każdym narzędziu z częścią skrawającą: na frezach walcowo-czołowych, kulistych i z promieniem naroża, na frezie stożkowym (do fazowania), na frezach do rowków wpustowych, rowków teowych, jaskółczych ogonów i typu lizak, na frezie kształtowym, frezach do gwintów, wiertle krętym i gwintowniku. Liczba ostrzy i kąt linii śrubowej pochodzą z danych narzędzia. Narzędzia tokarskie, sonda impulsowa, elektroda oraz narzędzia wiązkowe i drutowe zachowują zwykły model obrotowy. Rowki wiórowe są tylko elementem obrazu: kontrole kolizji, wcięć i kontrola Verify, symulacja oraz ścieżki narzędzia nadal używają pełnej obrotowej obwiedni narzędzia. Motyw nadaje kolory oprawce, chwytowi i rowkom wiórowym za pomocą kluczy `tool_model_holder`, `tool_model_shank` i `tool_model_flute`.

**Waterjet nozzle** to rodzaj narzędzia do maszyn do cięcia strumieniem wody (zobacz [Typy maszyn](@/guide/check-and-post/machines.md)).

**Frezy do rowków teowych, rowków wpustowych i jaskółczych ogonów** wykonują podcięcie w operacji [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut). Średnica to średnica głowicy, długość części skrawającej to wysokość głowicy, a średnica i długość chwytu to średnica i długość szyjki. Frez do jaskółczych ogonów ma także **Flank angle**, czyli kąt między jego dolną powierzchnią a powierzchnią boczną, oraz **Corner radius**, czyli promień naroża przy wierzchołku. Głowica jest najszersza na równiku tego naroża, o jeden promień naroża powyżej wierzchołka; promień naroża równy 0 oznacza ostre naroże. Geometria podcięcia, kontrole wcięć i symulacja półfabrykatu odczytują promień naroża, a edytor narzędzia go pokazuje.

**Lollipop cutter** ma kulistą głowicę na węższej szyjce. Średnica to średnica kuli. Długość części skrawającej określa, w którym miejscu szyjka odchodzi od kuli, a nie wysokość kuli: kula sięga na wysokość jednej średnicy powyżej wierzchołka. Kula 10 mm z szyjką 4 mm przyjmuje długość części skrawającej od 5 mm do około 9.583 mm; długość części skrawającej 10 mm jest odrzucana. Średnica i długość chwytu to średnica i długość szyjki, a podany frez musi zawierać całą kulę. Kontrole wcięć i symulacja półfabrykatu oceniają całą kulę.

**Centre cutting** określa, czy frez może wykonywać zagłębianie w materiał. Ustaw tę opcję zgodnie ze specyfikacją rzeczywistego narzędzia. Narzędzia do toczenia mają także ustawienia orientacji lub naroża dotykanego przy pomiarze. Opisują one punkt, który jest dotykany na maszynie; zobacz [Toczenie](@/guide/operations/operations-turning.md).

### Narzędzia tokarskie z katalogu

Pięć narzędzi tokarskich z wbudowanego katalogu (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` i `TD-1732-60`) ma jako materiał narzędzia podany węglik, więc działają dla nich podpowiedzi danych skrawania. `TN-1600-0R8` zaczyna od 2500 rpm, co mieści się w limicie wrzeciona maszyny Tormach 15L Slant-PRO, więc pierwsza operacja toczenia poprzecznego na tej maszynie przechodzi przez postprocesor.

## Dane skrawania dla drewna i tworzyw sztucznych

Na karcie **Feeds** operacji otwórz **Cutting data** i wybierz **Workpiece material**. Do wyboru są między innymi **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** i **HDPE**. Na liście jest także metal **Copper (C11000)** z własnymi wierszami danych skrawania. Podaj też **Tool material** i **Flutes** narzędzia. Podpowiedź pokazuje prędkość skrawania, posuw na ostrze, obroty wrzeciona (rpm) i posuw. **Apply suggestion** zapisuje obroty wrzeciona i posuw jako jedną zmianę, którą można cofnąć; najpierw zastosuj lub wycofaj wszelkie inne zmiany na stronie operacji.

Na przykład dla kieszeni w sklejce obrabianej węglikowym frezem trzpieniowym wybierz Plywood, Carbide i rzeczywistą liczbę ostrzy frezu. Przed zastosowaniem przeczytaj proponowane obroty (rpm) i posuw oraz ewentualne uwagi o limitach maszyny. Tabele materiałów dla frezarek górnowrzecionowych dobierają posuw na ostrze na podstawie średnicy frezu. Limit wrzeciona zmienia proponowane obroty i przelicza posuw dla tych obrotów, aby zachować posuw na ostrze; odczyt informuje, kiedy tak się dzieje. To są wartości początkowe: sprawdź je ze specyfikacją frezu i maszyny.

Brak materiału, materiału narzędzia lub liczby ostrzy powoduje wyświetlenie **No suggestion** wraz z przyczyną. Uzupełnij wskazaną daną; CamCraft jej nie zgaduje. Grupa **Cutting data** w edytorze narzędzia zawiera także **Add material row** do zapisywania własnych obrotów (rpm) i posuwu dla każdego materiału. **Apply** zapisuje te wiersze. Powtórzony materiał albo niedodatnie obroty lub posuw są odrzucane z komunikatem, który podaje nazwę narzędzia. Wiersze i wybór materiału są przenoszone razem z projektem.

## Receptury

W oknie Tool library sekcja **Cutting data** otwartego narzędzia zawiera po jednej recepturze dla każdego obrabianego materiału. Receptura to prędkość obrotowa wrzeciona i posuw narzędzia dla danego materiału. Sekcja wyjaśnia to u góry. Wiersz materiału półfabrykatu jest oznaczony gwiazdką. Każdy wiersz pokazuje także prędkość skrawania i posuw na ostrze wynikające z jego prędkości obrotowej i posuwu.

- **Add material…** dodaje wiersz dla materiału, dla którego narzędzie nie ma wiersza.
- **Suggest feeds and speeds** wypełnia wiersz na podstawie tabel danych skrawania.
- **Copy recipes from tool…** kopiuje wiersze z innego narzędzia.

Wybierz **Apply**, aby zachować wiersze. Sprawdź każdą proponowaną wartość ze specyfikacją frezu i maszyny.

<a id="holders-and-profiles"></a>

## Oprawki i profile

Narzędzie do frezowania bez własnej bryły korzysta z walca oprawki określonego przez jego średnicę i długość. Karta **Profile** w edytorze udostępnia **Draw holder** i **Draw cutter**. Własny profil oprawki to tabela położeń osiowych, promieni i opcjonalnych promieni łuków. Wybierz **Apply profile**, aby go zapisać. **Draw cutter** edytuje zarys frezu, szyjki i chwytu; wybierz **Apply cutter**, aby zapisać ten zarys.

**Holder library** pod profilem oprawki zawiera wbudowane oprawki BT30, BT40, CAT40, Tormach TTS i oprawki z chwytem walcowym. Wybierz **Library holder**, ustaw długość bazową i wysięg, a następnie wybierz **Apply holder**. Długość bazowa biegnie od linii bazowej wrzeciona do czoła oprawki. Wysięg biegnie od wierzchołka narzędzia do czoła oprawki. Okno wyboru sprawdza pasowanie chwytu narzędzia w wybranym mocowaniu. Narzędzie przechowuje zastosowaną oprawkę pod jej nazwą z biblioteki, a Properties pokazują średnicę i długość oprawki z tej pozycji. Tabela profilu pokazuje jej zarys. Jeśli zmienisz punkt i wybierzesz **Apply profile**, oprawka stanie się profilem własnym.

Oprawka z biblioteki jest odwołaniem: nazwa jej pozycji, długość bazowa i wysięg są przenoszone razem z narzędziem. Poprawiona pozycja biblioteki trafia więc do narzędzi, które się do niej odwołują. Nieznana pozycja lub nieprawidłowe pasowanie są odrzucane z komunikatem podającym nazwę; CamCraft nie podstawia innej oprawki. Zastosowanie niezmienionego zarysu zachowuje odwołanie. Edycja punktu zmienia oprawkę na własną.

**Zmiana formatu pliku naruszająca zgodność:** odwołania do oprawek wymagają formatu projektu w wersji 70 lub nowszej oraz `.camtools` w wersji 4 lub nowszej. Starsze wydania, które obsługują tylko projekt w wersji 69 lub bibliotekę narzędzi w wersji 3, odrzucają te nowsze pliki. Starsza narysowana kopia wczytuje się jako profil własny o tym samym zarysie. Starszy walec oprawki zachowuje własne wymiary; żadne z nich nie jest po cichu zamieniane na odwołanie do biblioteki.

Biblioteka oprawek zawiera teraz więcej stożków i oprawek:

- Oprawki HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 i ISO30 do frezarek górnowrzecionowych, każda w wersji z uchwytem tulejkowym ER i z bocznym mocowaniem Weldon. Każdy stożek HSK jest też mocowaniem wrzeciona, które można wskazać w pliku maszyny.
- Oprawki BT50 i CAT50 z końcówkami ER i Weldon.
- Oprawki SK50 (od ER16 do ER50, Weldon) oraz uchwyty tulejkowe ER50 na stożkach BT40, CAT40, SK40, BT50, CAT50 i SK50.
- Uchwyty termokurczliwe DIN 69882-8 na każdym stożku z wyjątkiem TTS, HSK-A125 i HSK-E25. Okno wyboru grupuje je w jedną pozycję "<taper> Shrink", na przykład "HSK-A100 Shrink".
- Hydrauliczne uchwyty rozprężne na HSK-A63, o średnicy otworu mocującego od 6 do 32 mm. Okno wyboru pokazuje jeden wiersz, "HSK-A63 Hydraulic". Korpus jest narysowany jako jeden prosty walec szerszy niż rzeczywisty uchwyt, więc kontrola myli się na korzyść bezpieczeństwa.
- Wbudowane tulejki ER od ER11 do ER40. Wbudowany uchwyt ER, tulejka i wbudowane narzędzie monolityczne tworzą zestaw narzędziowy.

Karta **Holders** w oknie Tool library otwiera stronę **Holders**. Jej pole wyszukiwania, **Search taper, clamp, size or name**, przeszukuje stożek, mocowanie, rozmiar i nazwę. Oprawki z biblioteki znajdują się w zwijanych sekcjach, po jednej dla każdego stożka; własne oprawki są na osobnej liście. Kliknij oprawkę albo naciśnij Enter lub Space na wierszu z fokusem, aby zobaczyć jej dane i narzędzia, które jej używają. Wbudowanej oprawki nie można edytować. Wybierz **Copy as user holder**, aby utworzyć oprawkę, którą można edytować. Oprawka użytkownika otwiera się w formularzu: stożek, mocowanie, zakres mocowania, długość bazowa i średnice. Rysunek pokazuje końcówkę wrzeciona i zakres chwytów. **Apply** aktualizuje każde narzędzie używające tej oprawki w jednym kroku cofania. CamCraft odrzuca zmianę, która narusza pasowanie narzędzia, i podaje nazwę tego narzędzia.

W formularzu **Body diameter** to średnica najszerszej stalowej części korpusu poniżej kołnierza. Edytuje się ją tylko w oprawce termokurczliwej: korpus ER lub Weldon jest tak szeroki jak jego końcówka, więc w takim przypadku edytuj **Nose diameter**. **Largest diameter** jest tylko do odczytu i pokazuje wartość z rysunku: kołnierz albo korpus, zależnie od tego, który jest szerszy. Oprawki termokurczliwej, której korpus jest zakryty przez kołnierz, nie można odczytać z powrotem z korpusem mniejszym niż jej stalowa część: formularz i narzędzie MCP `edit_user_holder` odrzucają ją, podając jej nazwę, albo oprawka otwiera się w edytorze części składowych.

**Export…** zapisuje oprawki użytkownika z dokumentu do pliku oprawek (`.camcomponents`). **Import…** odczytuje taki plik i dodaje zawarte w nim oprawki jako oprawki użytkownika w dokumencie, w jednym kroku cofania. Narzędzia MCP `export_holders` i `import_holders` robią to samo.

Formularz oprawki użytkownika pozwala też edytować kontur punkt po punkcie. **Edit outline…** otwiera siatkę **Outline points**: po jednym wierszu na każdy punkt, z jego **Height** i **Radius** w mm oraz ikoną kosza do jego usunięcia. **Add point** dodaje wiersz, a **Cancel outline** porzuca edycję. Każda komórka przyjmuje długość od 0 do 1000 mm; wartość, która nie jest długością lub wykracza poza ten zakres, zostaje odrzucona z podaniem nazwy komórki (na przykład "Point 3 radius must be from 0 to 1000 mm") i niczego nie zmienia. Dwa punkty leżące na osi oraz każdy punkt, po którego usunięciu zostałyby mniej niż trzy punkty, nie mają ikony kosza. **Apply outline** przyjmuje także wartość, którą nadal wpisujesz; jest to jeden krok cofania i aktualizuje każde narzędzie, które używa tej oprawki. **Import model (STEP)…** pobiera kontur z pliku `.step` lub `.stp`. W przypadku oprawki zaciskającej chwyt (tulejka ER, otwór Weldon lub otwór termokurczliwy) kontur musi obejmować oprawkę od powierzchni czołowej nosa aż do linii bazowej, a na tym odcinku jego promień musi być większy niż promień największego chwytu, który ta oprawka zaciska. Kontur lub bryła STEP, które leżą wewnątrz otworu zaciskającego, są odrzucane z komunikatem podającym nazwę, wysokość i promień, i nic nie zostaje zastosowane. Oba przyciski są nieaktywne, dopóki pola zawierają niezastosowane zmiany.

Sprawdź wymiary z rzeczywistym złożeniem. Wpis w bibliotece nie jest pomiarem oprawki zamontowanej na Twojej maszynie.

<a id="imported-and-modular-tool-bodies"></a>

## Importowane i modułowe bryły narzędzi

Dodaj narzędzie przed zaimportowaniem bryły. W **Body** wybierz **Import body…** i wskaż model oprawki lub złożenia w formacie STEP, STL lub OBJ. Dla narzędzia mocowanego we wrzecionie ustaw **Tool axis (model direction, tip to spindle)** i **Tip offset (model origin above the tip)**. **Pick tip** i **Pick axis** pozwalają wskazać je na podglądzie. Wybierz **Apply body**, aby zapisać ustawienie. Obracanie widoku, przybliżanie i wskazywanie zmieniają podgląd do chwili zastosowania.

Oprawka do toczenia używa kierunku radialnego i kierunku wrzeciona oraz punktu wierzchołka w układzie toczenia. Dla wytaczadła można wybrać układ jego bryły. Przed zastosowaniem bryły sprawdź podgląd i wszelkie ustawienia strefy płytki.

Importowana bryła może zawierać wiele modułowych elementów. Sekcja **Assembly** zawiera listę wszystkich elementów i ich nazwanych układów współrzędnych. Wybierz **Attach piece…**, aby dodać adapter lub jednostkę mocującą w formacie STEP, STL lub OBJ. Puste pola **Target CSYS** i **Piece CSYS** oznaczają żądanie automatycznego wiązania jednoznacznej pary `MCS` i `CSW` według ISO 13399. Aby rozstrzygnąć niejednoznaczne wiązanie, wybierz **Target piece** i wpisz nazwy obu układów współrzędnych. Lista elementów używa indeksów zaczynających się od zera. **Remove** usuwa jeden element jako zmianę, którą można cofnąć; nie może usunąć ostatniego elementu.

Pliki STL i OBJ nie przenoszą nazwanych układów współrzędnych STEP. Jeśli przy automatycznym składaniu brakuje odpowiednich układów, użyj odpowiednich modeli STEP z nazwanymi układami współrzędnych lub opcji jawnego pozycjonowania udostępnianych przez [MCP](@/guide/automate/mcp.md). CamCraft odrzuca brakujące lub niejednoznaczne wiązania, zamiast zgadywać. Połączona bryła jest zapisywana razem z projektem i biblioteką narzędzi.

**Clear body** usuwa zastosowaną bryłę. Narzędzie do frezowania wraca wtedy do walca oprawki. Narzędzie do toczenia bez bryły nie ma ocenianej oprawki. Przeczytaj ostrzeżenia operacji oraz [odmowy](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Części składowe narzędzi i stosy

Narzędzie można zbudować z części składowych: na przykład z oprawki, tulejki zaciskowej i korpusu frezu albo z oprawki tokarskiej i płytki. Lista części składowych tworzących narzędzie to jego stos części składowych. Dokument przechowuje tabelę wspólnych części składowych. Edycja jednej części składowej aktualizuje w jednym kroku cofania każde narzędzie, które jej używa, a operacje tych narzędzi przechodzą w stan Stale. CamCraft odmawia usunięcia części składowej używanej przez narzędzie oraz przyjęcia stosu, którego części do siebie nie pasują, a w komunikacie podaje nazwę.

CamCraft odczytuje kody płytek ISO 1832 i kody oprawek ISO 5608. Sprawdza pasowanie płytki w gnieździe oprawki oraz pasowanie chwytu w złączu. Każda niezgodność ma nazwaną przyczynę.

W oknie biblioteki narzędzi:

- Karta **Tool** pokazuje **Component stack** (stos części składowych) narzędzia. **Apply stack** stosuje go jako jeden krok cofania. **Detach to standalone tool** zachowuje narzędzie bez jego powiązań z częściami składowymi.
- Stos pokazuje długość bazową, średnicę skrawania i promień naroża całego stosu. **Swap** wstawia w miejsce jednej części inną, pasującą część, w jednym kroku cofania.
- Źródło **My library** pokazuje Twoją bibliotekę części składowych i tabelę części składowych dokumentu. **Show compatible parts** pokazuje tylko części pasujące do wybranej części.
- Edytor części składowych edytuje nazwę, kod płytki i długość bazową oprawki. Jego przycisk **Apply** aktualizuje w jednym kroku cofania każde narzędzie zbudowane z tej części.

Wieloostrzowe głowice do frezowania planowego i frezy trzpieniowe z płytkami wymiennymi pobierają cały rekord narzędzia z części składowych dokumentu: liczbę ostrzy, długość ostrza, skrawanie przez środek, materiał narzędzia i wiersze parametrów skrawania. Jedna edycja wspólnej płytki aktualizuje każde takie narzędzie.

Wytaczadło w tulei VDI z otworem okrągłym lub Weldon również tworzy narzędzie do toczenia. Stos znajduje się na stanowisku osiowym, orientacja wynika z kierunku (prawy lub lewy) gniazda i płytki, a wytaczadło opiera się o ogranicznik w otworze podany dla tulei albo jest ustawione na swoim podanym wysięgu. Wysięg to wartość **Stick-out** w wierszu wytaczadła: odległość od powierzchni czołowej nosa przy otworze do punktu skrawania. Działa to także w otworze przelotowym bez ogranicznika; podany ogranicznik ogranicza wtedy tylko to, jak głęboko może wejść wytaczadło. Podany wysięg ma pierwszeństwo przed ogranicznikiem w otworze; adapter w otworze również może mieć podany wysięg. Wartości stosu pokazują wysięg i jego stosunek do średnicy wytaczadła. Strefy odstępu bezpieczeństwa są odczytywane na bryłach całego stosu, tulei i wytaczadła razem, z wytaczadłem na podanym wysięgu. Wysięg równy 0 lub mniejszy, wysięg, przy którym w otworze nie zostaje żadna część chwytu, albo wysięg wypychający chwyt poza ogranicznik w otworze jest odrzucany z komunikatem, który go wymienia. Otwór, który nie biegnie wzdłuż osi tulei, blok VDI oraz stos, w którym jedna część składowa ma bryłę tokarską, a inna jej nie ma, są odrzucane z komunikatem, który je wymienia; zobacz [Jak czytać odmowę](@/guide/reference/refusals.md).

CamCraft ostrzega również, niczego nie blokując, gdy wytaczadło lub adapter w otworze okrągłym lub Weldon wystaje na więcej niż 4 x średnica jego chwytu (D) albo gdy w otworze zaciśnięte jest mniej niż 3 x D jego chwytu. Są to zalecane granice, które CamCraft podaje dla stalowego wytaczadła. Stos pokazuje ostrzeżenie (na przykład "overhang 4.6 x D exceeds 4 x D"), a odpowiedź MCP `get_tool_assembly` podaje listę `warnings` dla tego gniazda. Chwyt o nieznanej średnicy nie otrzymuje ostrzeżenia. Sprawdź dla swojego wytaczadła rzeczywiste granice podane przez jego producenta.

Narzędzie do toczenia można zbudować z oprawki tokarskiej lub wytaczadła oraz płytki. **Component stack** (stos części składowych) oferuje oprawki tokarskie i płytki o zgodnym z nimi pasowaniu. Pokazuje promień wierzchołka, orientację i okrąg wpisany. Stos określa punkt wierzchołka położony w środku promienia wierzchołka, orientację (od 1 do 8), promień wierzchołka i jedną bryłę odstępu bezpieczeństwa dla całego stosu. Edycja płytki aktualizuje każde narzędzie, które jej używa.

Projekt zapisuje swoją tabelę części składowych i stos części składowych każdego narzędzia (wersja pliku projektu 84). Twoje własne części składowe znajdują się w bibliotece części składowych użytkownika, `components.camcomponents`, obok wbudowanych oprawek i narzędzi startowych. **Save to My library** dodaje do niej część składową. Zmiana w bibliotece trafia do projektu tylko wtedy, gdy wybierzesz **Sync from library**, co jest jednym krokiem cofania. Otwarcie projektu nigdy samo nie stosuje zmiany z biblioteki.

Biblioteka części składowych przechowuje również, jako wpisy opcjonalne, dane części składowej dotyczące frezu do frezowania oraz parametry pracy płytki. **Sync from library** kopiuje do dokumentu wartości podane we wpisie bibliotecznym, poprzez tę samą edycję części składowej i w jednym kroku cofania z narzędziami, które od niej zależą. Starszy wpis biblioteczny, w którym brakuje pola, pozostawia wartość z dokumentu. Biblioteka nadal odmawia przyjęcia bryły tokarskiej i rekordu siatki.

**My library** wyświetla "My library is empty" i podaje ścieżkę, w której pierwszy zapis utworzy plik, dopóki ten plik nie istnieje. **Change location…** w tym wierszu otwiera okno wyboru folderu i przenosi **My library** do wybranego folderu; **Default location** przywraca położenie domyślne. Wybór jest zachowywany po ponownym uruchomieniu. CamCraft najpierw sprawdza nowy folder: ścieżka względna, brakujący folder lub znajdujący się w nim plik biblioteki, którego nie da się odczytać, powodują odmowę z komunikatem "My library location not changed: ...", a dotychczasowe miejsce pozostaje. Nowy folder bez pliku biblioteki otrzymuje kopię Twoich własnych wpisów; stary plik pozostaje nienaruszony.

**Body from file…** w edytorze części składowych ustawia bryłę części składowej z pliku STEP, STL lub OBJ, jako jeden krok cofania, w którym każde narzędzie zbudowane z tej części składowej jest wyznaczane na nowo. Wybierz sposób oceny bryły: Spindle (wrzeciono) lub Lathe (tokarka). Plik STEP zawiera własne układy współrzędnych ISO 13399; dla pliku STL lub OBJ grupa **Mesh body** przyjmuje dla każdego układu nazwę, początek, oś Z i oś X (**Add frame**, **Remove frame**). Grupa pokazuje zapisaną nazwę pliku i układy jako tekst tylko do odczytu. Odmowa jest wyświetlana w wierszu błędów edytora z przedrostkiem "mesh body not set:" (nie ustawiono bryły z siatki). Ręczna edycja bryły usuwa zapis o pliku. W wersji przeglądarkowej ten przycisk jest nieaktywny, tak jak **Attach piece…**.

Agenty używają tych samych poleceń przez `list_tool_components` i inne narzędzia [MCP](@/guide/automate/mcp.md).

## Receptury dla palnika plazmowego

Palnik plazmowy może mieć receptury danych skrawania dla materiału i dokładnej grubości płyty. Receptura przechowuje posuw przejścia, szerokość szczeliny cięcia oraz opcjonalne dane przebijania i wysokości. Projekty, biblioteki narzędzi i definicje narzędzi MCP zachowują te wiersze. Strona narzędzia je zachowuje, ale nie pokazuje ich jako zwykłych wierszy materiałów ani nie oferuje jeszcze edytora receptur.

Zapisana receptura nie zmienia jeszcze operacji ani wygenerowanego programu. Pola, walidację i obecne ograniczenia opisuje rozdział [Zapisane receptury palnika](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Import i eksport

**Export library…** zapisuje wszystkie narzędzia dokumentu do pliku `.camtools`, tabeli narzędzi Tormach PathPilot `.csv` lub biblioteki Hurco WinMax `.TCM` (wybór przez filtr zapisu lub rozszerzenie). Jeśli wybrana nazwa pliku nie ma rozszerzenia, CamCraft dodaje `.camtools`. Formatem natywnym jest JSON z `format: "camcraft-tools"`, polem `version`, `units: "mm"` i tablicą `tools` rekordów `{name, definition}`. Przy zapisie wybierana jest wersja wymagana przez zapisane dane narzędzi; biblioteka z odwołaniami do oprawek wymaga co najmniej wersji 4. Biblioteka z frezem lewotnącym wymaga wersji 7. Wersja 8 przenosi części składowe narzędzi i stosy narzędziowe. Import dodaje części składowe narzędzi w tym samym kroku cofania i ponownie używa części składowej o tej samej zawartości. Odrzuca inną część składową o tym samym identyfikatorze. Długości w `.camtools` pozostają w milimetrach, nawet gdy na ekranie używane są cale. Numery narzędzi w sterowniku należą do dokumentu i nie są zapisywane w definicjach `.camtools`.

**Import library…** przyjmuje pliki `.camtools` lub `.json` w tym formacie natywnym, tabele narzędzi frezarskich Tormach PathPilot `.csv` oraz biblioteki narzędzi Hurco WinMax `.TCM`. Przyjmuje także samą tablicę JSON rekordów `{name, definition}`, takich jak narzędzia wymienione przez MCP `get_job`. Samo rozszerzenie `.json` nie sprawia, że biblioteka innego dostawcy jest zgodna. Formaty bibliotek Fusion i HSMWorks nie są obsługiwane.

Wybierz tryb importu przed otwarciem pliku:

| Tryb | Działanie |
| --- | --- |
| **Add (rename duplicates)** | Zachowuje istniejące narzędzia. Pomija identyczne narzędzie. Zmienia nazwę innego narzędzia o już używanej nazwie na `Name (2)`, potem na następny wolny przyrostek. |
| **Update same-named** | Aktualizuje w miejscu narzędzia o pasujących nazwach. Zachowuje ich numery w sterowniku i odwołania z operacji. Dodaje nowe nazwy. |
| **Replace library** | Aktualizuje pasujące nazwy i dodaje nowe. Usuwa z dokumentu narzędzia, których nie ma w pliku, chyba że używa ich jakaś operacja. |

**Import tool holders** (w **Settings > Tools and import**; menu **Import…** zawiera odnośnik do tej opcji) określa, czy importowane bryły są dołączane do narzędzi. Opcja jest domyślnie zaznaczona i zapamiętywana jako preferencja użytkownika. W trybie Add jej odznaczenie powoduje dodanie samych rekordów narzędzi. W trybie Update lub Replace jej odznaczenie zachowuje istniejącą oprawkę w dokumencie; plik bez bryły także zachowuje tę oprawkę. Zachowana oprawka musi pasować do nowo importowanego narzędzia. Zmiana bryły przez import może sprawić, że operacje staną się nieaktualne.

Ta sama sekcja aplikacji desktopowej ma wiersz **cadmpeg program**: pełną ścieżkę do konwertera cadmpeg dla natywnych plików CAD. Pozostaw pole puste, aby przeszukać PATH. Ścieżka musi być bezwzględna; odrzucona ścieżka jest wymieniana w wierszu stanu i niczego nie zmienia. Żaden format natywny nie jest jeszcze za jego pomocą konwertowany.

Cały plik i planowany import są sprawdzane przed jakąkolwiek zmianą. Import to jeden krok cofania. Wynik podaje, które narzędzia dodano, przemianowano, pominięto, zaktualizowano, zastąpiono lub usunięto oraz które oprawki zostały wczytane. Informacje o wymianie danych bez interfejsu graficznego zawierają [CLI](@/guide/automate/cli.md) i [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabele narzędzi maszyny (Tormach PathPilot i Hurco WinMax)

CamCraft importuje i eksportuje tabele narzędzi sterownika, dzięki czemu numery narzędzi i średnice w zadaniu zgadzają się z maszyną lub symulatorem bez ponownego wpisywania każdego wiersza.

### Tormach PathPilot (.csv)

**Przenoszenie narzędzi z PathPilot do CamCraft:**

1. Na sterowniku PathPilot (lub w PathPilot Hub) otwórz kartę **Offsets** (korekcje) i wybierz **Export**.
2. Wpisz nazwę pliku i zapisz plik `.csv`. Na maszynie skopiuj plik na pamięć USB z karty **File**.
3. W CamCraft dopasuj jednostki dokumentu (**mm** lub **Inches**) do jednostek maszyny PathPilot (albo przekaż `"units"` w wywołaniach MCP/skryptów).
4. Otwórz **Tool library**, wybierz tryb importu (użyj **Replace library**, jeśli zastępujesz istniejący zestaw narzędzi o tych samych numerach `T`) i wybierz **Import library…**, aby wskazać plik `.csv`.

CamCraft odczytuje z każdego wypełnionego wiersza numer narzędzia (1–1000), średnicę, opis i opcjonalne oznaczenia (`R:` promień naroża, `loc:` długość ostrzy, `<n>FL` liczba ostrzy, materiał i numer Tormach `[part]`). Zachowuje `Description` z PathPilot jako nazwę narzędzia i pomija puste miejsca narzędzi. Wartości `Z offset` z PathPilot są wartościami zastępczymi maszyny i nie są traktowane jako wysięg narzędzia; ujemne wartości `Max RPM` (takie jak `-2.0` dla sondy impulsowej) to znaczniki, a nie prędkości obrotowe wrzeciona. Przed generowaniem ścieżek narzędzia uzupełnij w CamCraft brakujące pola, takie jak ostrza, długość ostrzy, prędkości obrotowe i posuwy oraz geometria oprawki.

**Wysyłanie narzędzi z CamCraft do PathPilot Hub lub na maszynę:**

1. Przypisz każdemu narzędziu numer w sterowniku, który ma trafić do programu z postprocesora (`1`–`1000`). Podczas postprocesowania CamCraft zapisuje te numery narzędzi w sterowniku jako `T<n>` (oraz korekcje długości `H<n>`).
2. W **Tool library** wybierz **Export library…** i zapisz z rozszerzeniem `.csv` (używając jednostek dokumentu zgodnych z maszyną PathPilot lub profilem Hub). CamCraft zapisuje wymagany wiersz nagłówka `Mill Tool Table` i kolumny `Tool number,Description,Z offset,Diameter,...` z wyzerowanymi korekcjami.
3. W PathPilot lub PathPilot Hub otwórz kartę **Offsets** (korekcje), wybierz **Import** i wskaż wyeksportowany plik `.csv`, aby symulator lub maszyna miały te same numery narzędzi i średnice co wygenerowany program `.nc`. Przed obróbką zmierz przez dotknięcie (touch off) lub wprowadź w sterowniku korekcje Z narzędzi.

### Hurco WinMax (.TCM)

**Import library…** odczytuje także biblioteki narzędzi Hurco WinMax `.TCM` w formacie XML, zachowując numery narzędzi, nazwy, średnice, liczby ostrzy, długości ostrzy i narzędzi, kąty, promienie wierzchołka, skoki gwintu, nazwy producentów oraz `AbsoluteGaugeLength` (jako długość bazową oprawki). Kody Hurco `ToolType` są ściśle przypisywane do rodzajów narzędzi CamCraft; każdy typ narzędzia WinMax, dla którego CamCraft nie ma odpowiadającego rodzaju (takie jak frezy tarczowe do rowków pod wpusty czółenkowe (keyseat), frezy typu jaskółczy ogon, frezy do zaokrąglania krawędzi lub pogłębiacze wsteczne), jest odrzucany z podaniem jego nazwy, a nie zgadywany.

**Export library…** z rozszerzeniem `.TCM` zapisuje XML w UTF-8 z BOM i zakończeniami wierszy CRLF, zawierający tylko te pola geometrii narzędzia, którymi zarządza CamCraft. Stan sterowania (`UsedTime`, `Flags`, `GeometryFlags` i indeksy korekcji sondy impulsowej) jest pomijany, aby import do WinMax nie zerował danych o trwałości narzędzi ani danych sondy impulsowej. Przyjmowanie wyeksportowanych częściowych plików `.TCM` przez sterowanie WinMax 9.01 nadal wymaga sprawdzenia na maszynie.

To, co plik podaje jako `AbsoluteGaugeLength`, zależy od oprawki narzędzia:

| Oprawka | `AbsoluteGaugeLength` |
| --- | --- |
| Brak bryły oprawki | Długość oprawki narzędzia, wpisana przy narzędziu |
| Oprawka z biblioteki (wybrana lub domyślna dla maszyny) | Długość bazowa z biblioteki |
| Bryła oprawki tokarskiej (wytaczadło) | Długość oprawki narzędzia, wpisana przy narzędziu |
| Narysowany profil oprawki, importowana bryła oprawki, stos części składowych | Brak pliku: eksport odrzuca narzędzie |

Narysowana lub zaimportowana oprawka albo zestaw części składowych nie podaje długości pomiarowej (gauge length), a nie wiadomo, co sterowanie WinMax robi z narzędziem, któremu brakuje tego elementu. Eksport odrzuca takie narzędzie, wymieniając je z nazwy, i nie zapisuje żadnego pliku. Wyeksportuj je do `.camtools`, który zachowuje oprawkę w całości.

Eksport odrzuca także narzędzie, którego średnicy oprawki plik nie może przenieść: import nadaje narzędziu z długością bazową oprawkę o średnicy równej dwukrotności średnicy chwytu, co najmniej 20 mm. Szersza oprawka, na przykład oprawka z biblioteki, jest odrzucana z podaniem jej nazwy; aby ją zachować, użyj `.camtools`.

## Numeracja narzędzi

**Tool number** ustawia numer w sterowniku maszyny. Zero oznacza pozycję narzędzia na liście narzędzi dokumentu, liczoną od jedynki. Numer podany jawnie musi mieścić się w zakresie od 1 do 99999. Maszyna może określać mniejszy limit sterownika (`tooling.max_tool_number`, zobacz [Maszyny](@/guide/check-and-post/machines.md)); każdy postprocesor odrzuca numer narzędzia powyżej tego limitu. Numer narzędzia wyznacza słowo `T` w programie oraz numer korekcji długości tam, gdzie dany postprocesor go używa. Narzędzia importowane z tabeli PathPilot `.csv` lub Hurco `.TCM` zachowują numery w sterowniku ze swojego pliku (`T<n>`), a import to jeden krok, który można cofnąć.

Dwa różne narzędzia nie mogą mieć tego samego jawnie podanego numeru. Późniejsza kontrola w postprocesorze wykrywa także kolizję między numerem podanym jawnie a automatycznym numerem z pozycji na liście. Kontrola dotyczy narzędzi używanych na każdej maszynie, w tym narzędzi używanych przez różne zamocowania na tej maszynie. Przed postprocesowaniem przypisz różne numery zgodne z tabelą narzędzi rzeczywistej maszyny.

## Typowe odmowy

| Komunikat lub warunek | Czynność |
| --- | --- |
| `the document has no tools to export` | Przed eksportem dodaj narzędzie. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, nieobsługiwana wersja lub nieobsługiwane jednostki | Użyj prawidłowego pliku `.camtools`, PathPilot `.csv` lub Hurco `.TCM`. Zachowaj wiersz 1 pliku PathPilot bez zmian. |
| Narzędzie występuje dwa razy, nie ma nazwy lub ma nieprawidłowe wymiary | Popraw wskazany rekord. Rozmiary muszą być skończone i prawidłowe dla danego typu narzędzia. |
| Typ narzędzia Hurco nie ma odpowiadającego mu rodzaju narzędzia w CamCraft | Usuń lub przekonwertuj wskazany, nieobsługiwany typ narzędzia Hurco (na przykład frez do rowków wpustowych, frez na jaskółczy ogon lub pogłębiacz wsteczny). |
| `tool number T<n> is already '<other>'s` | Użyj trybu **Replace library** lub najpierw zmień numer kolidującego narzędzia w dokumencie. |
| `nothing to import` | Każde importowane narzędzie jest już zgodne z dokumentem. Żadna zmiana nie jest potrzebna. |
| `replace would remove tool` | Zachowaj to narzędzie w bibliotece lub przypisz inne narzędzie do wskazanej operacji. |
| Zachowana lub importowana bryła nie pasuje | Popraw wymiary lub położenie narzędzia i bryły. Import niczego nie wprowadza. |
| Brak wiązania lub jest ono niejednoznaczne | Podaj wymagane układy odniesienia i wybierz wskazane układy współrzędnych celu i elementu. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Użyj postprocesora Haas, który zapisuje gwintowanie lewym gwintownikiem jako G74. W każdym innym postprocesorze użyj prawego gwintownika lub wykonaj gwint w inny sposób. |
| `would both post as T` | Nadaj dwóm wskazanym narzędziom różne numery w sterowaniu. |

Te kontrole nie zastępują pomiaru, poprawnej tabeli narzędzi maszyny ani [uruchomienia próbnego programu](@/guide/fundamentals/proving-out.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

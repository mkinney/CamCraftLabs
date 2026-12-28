+++
title = "Mocowanie przedmiotu i uchwyty obróbkowe"
description = "Imadła, płyty, akcesoria, uchwyty tokarskie i importowane uchwyty obróbkowe oraz to, co robią z nimi kontrole."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Uchwyt obróbkowy to stal, w którą maszyna nie może uderzyć. CamCraft uwzględnia go w kontrolach kolizji: bramka postprocesora odczytuje uchwyty obróbkowe na bieżąco, więc narzędzie lub oprawka, które uderzyłyby w szczękę imadła lub docisk, powodują odmowę z podaniem nazwy, zanim cokolwiek zostanie wygenerowane przez postprocesor. Dzięki zamodelowaniu mocowania przedmiotu weryfikacja staje się godna zaufania. Uchwyt obróbkowy nigdy nie jest obrabiany; operacja, której źródłem jest uchwyt obróbkowy, zostaje odrzucona.

Wszystko poniżej dodaje się w węźle {{ <icon name="tree-fixture" /> }} **Fixtures** danego zamocowania w przeglądarce (każde zamocowanie ma własne), a każde umieszczenie lub edycja to jeden krok cofania. Każda czynność ma też narzędzie MCP, wymienione przy każdym rodzaju.

## Wbudowane imadła

**Add built-in vise…** otwiera okno dialogowe z listą rozmiarów (szerokość szczęk) i listą **5-axis self-centering**. Standardowe imadło ma szczękę stałą i szczękę ruchomą; imadło samocentrujące zamyka obie szczęki względem swojego środka, więc półfabrykat leży wycentrowany. **Place** umieszcza je na maszynie, dopasowane do półfabrykatu danego zamocowania: przed umieszczeniem okno dialogowe pokazuje, gdzie znajdzie się imadło i jak szeroko otworzą się szczęki, albo informuje, że zamocowanie nie ma jeszcze półfabrykatu (udostępnia wtedy **Open the Stock page**). Gdy zaznaczone jest **Fit to the stock**, **Turn about Z (yaw)** przyjmuje obroty o ćwierć (`0`, `90`, `180` lub `270` stopni), tak aby szczęki zaciskały wzdłuż Y lub X; jeśli przy bieżącym obrocie półfabrykat jest za szeroki, a po obrocie o 90 stopni by się zmieścił, komunikat o odmowie podaje ten obrót.

W wierszu imadła **Jaw opening** wraz z **Set opening** służy do edycji rozwarcia, a **Open to stock** dosuwa szczękę ruchomą do półfabrykatu. MCP: `add_builtin_vise` (z opcjonalnym `turn_deg`, gdy `fit_to_stock` ma wartość true), `set_vise`.

## Akcesoria

**Add accessory…** dodaje podkładki równoległe, blok 1-2-3, blok schodkowy, docisk listwowy lub szczękę miękką, a każdy z tych elementów jest generowany na podstawie kilku wymiarów, które można później edytować. MCP: `add_accessory`, `set_accessory`.

Szczękę miękką można utworzyć na podstawie jednego z dziewięciu gotowych, standardowych zestawów wymiarów: szczęki 4 in o wymiarach 4 x 2 x 1 i 4 x 1.5 x 1, szczęka 5 in o wymiarach 5.2 x 2 x 1, szczęki 6 in o wymiarach 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 i 6 x 2.5 x 1 oraz szczęki 8 in o wymiarach 8 x 3 x 1 i 8 x 3 x 1.5 (długość x wysokość x grubość, w calach). Lista jest udogodnieniem, a nie katalogiem producenta. Szczęka przechowuje też rozstaw śrub (odległość między ich osiami), śrubę (zwykły tekst o długości najwyżej 40 znaków) i materiał: `aluminum` lub `steel`. Rozstaw śrub musi być dodatni i mniejszy niż szerokość szczęki. Materiał nie jest jeszcze nigdzie odczytywany. MCP `add_accessory` przyjmuje `preset`; `add_accessory` i `set_accessory` przyjmują `bolt_centres`, `screw` i `material`. Starsze projekty wczytują się bez zmian.

![Wbudowane imadło sześciocalowe trzymające półfabrykat na podkładkach równoległych, ze ścieżkami narzędzia frezowania planowego i zarysu omijającymi szczęki](../../../images/guide/workholding-vise-toolpath.png)

To samo okno dialogowe dodaje uchwyt tokarski: uchwyt 3-szczękowy, uchwyt 4-szczękowy lub uchwyt tulejkowy. Gdy zaznaczone jest **Fit to the stock**, uchwyt zaciska się na okrągłym półfabrykacie danego zamocowania, a jego czoło znajduje się przy spodzie półfabrykatu; pole jest już zaznaczone po otwarciu okna, gdy półfabrykat jest okrągły. Uchwyt szczękowy ma dwie dodatkowe opcje:

- **Grip**: **Outside** (szczęki zaciskają się na przedmiocie) lub **Inside (in a bore)** (szczęki rozwierają się w otworze przedmiotu; średnicą mocowania jest ten otwór, a szczęki biegną od niego do wewnątrz). Mocowanie od wewnątrz umieszcza się przez podanie położenia, ponieważ półfabrykat nie określa swojego otworu.
- **Step height** i **Step depth**: szczęki stopniowane. Przedmiot opiera się na stopniu, więc czoło dopasowanego uchwytu znajduje się o wysokość stopnia poniżej półfabrykatu. Dla gładkich szczęk pozostaw obie wartości równe 0.

## Płyty mocujące i imadła modułowe

**Add fixture plate…** dodaje płytę z siatką otworów (narzędziową): rozmiar, podziałka otworów, odsunięcie pierwszego otworu i gwint. Pozycje na siatce są nazywane tak jak komórki arkusza kalkulacyjnego. Wiersz płyty udostępnia **Add mod vise pair…**: stały blok szczękowy i blok nastawny, przykręcone do wybranych otworów siatki, za pomocą **Place pair**. **Edit jaw block…** zawiera **Set figures** i **Re-fit to stock**. W importowanej płycie można wykryć jej siatkę. Wbudowane płyty są rysowane jako pełne (z wypełnionymi otworami), co dla kontroli jest bezpieczniejszym wariantem. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importowane uchwyty obróbkowe i biblioteka

**Import fixture…** wczytuje siatkę lub plik STEP jako uchwyt obróbkowy. Kroki dla modelu od producenta (sprawdzenie jednostek, orientacja, umieszczenie) opisano na [stronie o uchwytach od producentów](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** zachowuje uchwyt obróbkowy (przed zastąpieniem pozycji o tej samej nazwie program pyta o potwierdzenie), a **Insert from library…** umieszcza zapisany uchwyt w innym zamocowaniu lub dokumencie. MCP: `add_fixture`.

Okna biblioteki pokazują u góry plik biblioteki, a ich przyciski znajdują się w stałej stopce. **Save fixture to library** ma pole wyboru dla każdego uchwytu obróbkowego w zamocowaniu, opcję **Placed by** (**Model origin** lub **Bottom centre**) i opcjonalne pole **Note**. **Insert from library** wyświetla zapisane uchwyty obróbkowe z liczbą ścianek i notatką oraz przyjmuje bazę (X, Y, Z i trzy obroty), w której uchwyt trafia do zamocowania. Pytania **Replace in the library** i **Delete from the library** otwierają się nad oknem: usunięcie edytuje plik biblioteki i nie można go cofnąć. Enter nie odpowiada na żadne z tych pytań; kliknij **Replace** lub **Delete**, a Cancel lub Escape pozostawia okno otwarte i zamyka tylko pytanie.

Umieść uchwyt obróbkowy z poziomu jego wiersza za pomocą **Place…** (X, Y, Z i odchylenie (yaw)) lub **Locate part…**, które wiąże ścianę lub wierzchołek części ze ścianą lub wierzchołkiem uchwytu (od jednego do trzech wiązań, na przykład dno, szczęka i ogranicznik). Umieszczenie, przy którym część lub półfabrykat znajdzie się wewnątrz uchwytu obróbkowego, wywołuje ostrzeżenie podające nazwy obu oraz punkt w pobliżu nakładania się. Jest to ostrzeżenie, a nie odmowa, ponieważ imadło często jest narysowane jako zamknięte na części o wymiarach nominalnych.

## Mocowanie przy toczeniu

Uchwyt tokarski to wbudowane akcesorium (powyżej) albo importowany lub biblioteczny uchwyt obróbkowy. Dla uchwytu tokarskiego, który obraca się razem z częścią, pozostaw **Fixed (does not turn with the part)** niezaznaczone. Zaznacz to pole dla konika lub stołu, który stoi nieruchomo, gdy oś obrotowa obraca część, i jest sprawdzany w układzie maszyny.

Zamocowanie tokarskie lub tokarsko-frezarskie (z narzędziami napędzanymi) ma także na stronie Setups pole **Workholding max rpm** (**Apply rpm** / **Clear rpm**), czyli znamionowe maksimum uchwytu tokarskiego lub tulejki. Jest ono egzekwowane w następujący sposób:

- Stała prędkość skrawania (G96) jest ograniczana do najniższej z wartości maksymalnych maszyny, narzędzia i mocowania przedmiotu.
- Operacja ze stałymi obrotami (G97) powyżej tego maksimum jest odrzucana przez postprocesor, nigdy nie jest po cichu ograniczana: przejście zaplanowano przy tych obrotach, więc poprawka należy do Ciebie.
- Obracanie przedmiotu w osi C (narzędzia napędzane) jest oceniane przez porównanie prędkości osi C maszyny z limitem.

MCP: `set_workholding_max_rpm`.

Korpus oprawki tokarskiej jest również oceniany względem mocowania przedmiotu w danym zamocowaniu: szczęk uchwytu tokarskiego, które obracają się razem z częścią, oraz nieruchomej stali, takiej jak konik lub podtrzymka. Gdy 4. oś, która obraca przedmiot wokół X, wykonuje indeksowanie, postprocesor sprawdza, czy obracający się przedmiot omija powierzchnię, do której przykręcona jest oś obrotowa, oraz nieruchome uchwyty obróbkowe wzdłuż niej. Uderzenie powoduje odmowę postprocesowania z podaniem nazwy, a nieruchoma stal, której kontrola przestrzeni obrotu nie może odczytać, jest wymieniana jako nieoceniona.

## Frezarka bramowa i plazma

CamCraft nie ma modelu stołu próżniowego ani listew. Dla płaskiego arkusza na frezarce bramowej [Zadanie arkuszowe](@/guide/check-and-post/machines.md) określa arkusz, położenie punktu zerowego Z (góra arkusza lub płyta podkładowa), dopuszczalne zagłębienie w płytę podkładową przy przecinaniu na wylot oraz odstęp bezpieczeństwa od docisków. Uchwyty obróbkowe to stal, którą trzeba omijać, więc śrubę lub docisk można zamodelować jako importowany uchwyt obróbkowy lub akcesorium, a nic nie trzyma arkusza za Ciebie.

## Gdy zmienia się półfabrykat

Uchwyt obróbkowy jest dopasowywany do półfabrykatu jeden raz. Nie przesuwa się, gdy później zmienisz rozmiar lub położenie półfabrykatu. Jeśli imadło, podkładki równoległe, płyta, blok lub uchwyt tokarski odstaje wtedy od półfabrykatu albo w niego wchodzi, karta Issues podaje, który to element i o ile, a postprocesowanie jest wstrzymane. Naciśnij **Seat on the stock** albo **Part hangs here**, jeśli nic nie podpiera części, a trzymają ją szczęki. Gdy półfabrykat przesunął się całkowicie poza jedyne imadło lub z jedynego bloku, wiersz podaje odległość: dopasuj ponownie uchwyt obróbkowy do półfabrykatu albo przesuń go tam. Uchwyt tokarski, który nie może się zamknąć na nowym półfabrykacie, na przykład na prostokątnym bloku, także wstrzymuje postprocesowanie: użyj uchwytu tokarskiego lub półfabrykatu, które do siebie pasują, albo pokaż rzeczywiste szczęki za pomocą importowanego uchwytu obróbkowego. Powierzchnia oparcia importowanego lub narysowanego uchwytu obróbkowego nie jest tu sprawdzana: sprawdź ją samodzielnie.

## Uchwyty obróbkowe stojące jeden na drugim

Na maszynie blok lub imadło stoi na tym, co znajduje się pod nim. Gdy model pokazuje szczelinę między uchwytem obróbkowym pod częścią a uchwytem obróbkowym pod nim, ten niższy jest na maszynie wyżej niż w modelu i przejście mogłoby do niego dotrzeć. Wygenerowanie programu w postprocesorze zostaje wtedy wstrzymane: "is modelled 2.000 mm over fixture ... and stands on nothing" (jest zamodelowany nad uchwytem obróbkowym i na niczym nie stoi). **Issues** pokazuje ten sam wiersz. Popraw wysokości za pomocą **Place…**. Jeśli szczelina występuje także na maszynie, naciśnij **Gap is right**. Ta odpowiedź dotyczy tylko tej odległości: przy innej szczelinie pytanie pojawi się ponownie. Gdy siatka ma zbyt wiele ścian, aby ją odczytać, komunikat wymienia każdy uchwyt obróbkowy, który nie został oceniony: przed potwierdzeniem porównaj te wysokości z maszyną. Najniższy uchwyt obróbkowy stoi na stole i nie wymaga odpowiedzi. Kołek, śruba lub nakrętka, które tylko wiszą w płycie, niczego nie podpierają: komunikat podaje wtedy, że uchwyt obróbkowy "rests only on" (spoczywa tylko na) takim elemencie, "which is not shown to stand" (o którym nie wykazano, że na czymś stoi). Liczy się tylko płaski, poziomy styk. Okrągły pręt, pryzma lub klin "touches ... on a line or a slope only" (dotyka tylko wzdłuż linii lub na skosie) albo pokazuje odległość, również wtedy, gdy jego wysokość jest prawidłowa: porównaj go z maszyną i naciśnij **Gap is right**. Docisk, pod którym jest pusta przestrzeń, nie jest oceniany. MCP: `confirm_fixture_gap`.

## Drugie zamocowania

**New setup** z zaznaczonym **Carry stock and WCS over** kopiuje półfabrykat i przesunięcie punktu zerowego; umieść kopię ponownie, aby opisać ponowne zamocowanie. Zamocowanie, którego źródłem półfabrykatu jest to, co pozostawiło wcześniejsze zamocowanie, odczytuje swoje uchwyty obróbkowe względem tej przeniesionej bryły. Szczęka imadła lub docisk znajdujące się wewnątrz materiału pozostawionego przez wcześniejsze zamocowanie powodują odmowę: uchwyt obróbkowy zamocowania "stands inside the stock carried from" (stoi wewnątrz półfabrykatu przeniesionego z) wcześniejszego zamocowania, więc przesuń uchwyt lub ponownie sprawdź mocowanie.

**Fit to the stock**, **Open to stock** oraz dopasowania podkładek równoległych, uchwytu tokarskiego i imadła modułowego również korzystają z tej przeniesionej bryły. Gdy w pierwszym zamocowaniu splanowano górę, a w drugim część jest odwrócona, imadło stoi pod splanowaną stroną, a szczęki zaciskają się na tym, co znajduje się między nimi. Jeśli któraś operacja wcześniejszego zamocowania jest nieaktualna, dopasowanie zostaje odrzucone z komunikatem wymieniającym ją z nazwy: najpierw ją wygeneruj albo ustaw imadło przez podanie położenia.

Wbudowane imadło w takim zamocowaniu musi stać przy tym półfabrykacie. Część musi leżeć na dnie imadła albo na podkładkach równoległych stojących na dnie, a obie szczęki muszą jej dotykać. Jeśli tak nie jest, karta Issues podaje, co jest nie tak i o ile, kontrola Fixture check nie przechodzi, a post jest wstrzymany. Są dwie odpowiedzi:

- **Seat on the stock** przesuwa imadło wraz z podkładkami równoległymi i zamyka szczęki w jednym kroku cofania. Nic się nie przesuwa, dopóki tego nie naciśniesz.
- **Part hangs here** oznacza, że nic nie podpiera części, a szczęki trzymają ją na tej wysokości, na przykład dlatego, że wyjęto podkładki równoległe. Ta odpowiedź dotyczy tylko wysokości. Gdy zmieni się półfabrykat, szczęki, podkładki równoległe lub imadło, CamCraft pyta ponownie.

Część, która leży na płycie, bloku lub podkładkach równoległych bez imadła, musi dotykać jednego z nich. Docisk ani zderzak na płycie tego nie zmienia. Dno gniazda w szczęce miękkiej też się liczy. CamCraft nie sprawdza jeszcze, na czym stoją uchwyty obróbkowe: gdy między imadłem lub blokiem a płytą pod nim jest szczelina, post każe sprawdzić te wysokości.

Gdy wcześniejsze zamocowanie odcięło część od otaczającej ją ramy, trzymany jest tylko kawałek z częścią. Rama nadal należy do półfabrykatu bieżącego zamocowania: nadaj bieżącemu zamocowaniu własny półfabrykat, aby zacisnąć tam, gdzie stała rama. Osadzenie importowanego imadła nie jest sprawdzane i post o tym informuje. Porównaj model z maszyną i naciśnij **I checked the seat**: ten wiersz znika do czasu zmiany półfabrykatu, części lub uchwytu obróbkowego. Dla leżącego okrągłego pręta obrabianego we wcześniejszym zamocowaniu odpowiedź jest taka sama, ponieważ jego okrągłe boki są znane tylko z dokładnością około pół milimetra. Większe odchylenie wstrzymuje post i jest podawane wraz z odległością. MCP: `seat_fixture`.

Szczęki miękkie do op 2 są akcesorium w drugim zamocowaniu. Zobacz [Zamocowania](@/guide/set-up/setups.md).

## Typowe odmowy

| Czynność | Widzisz | Rozwiązanie |
|---|---|---|
| Narzędzie lub oprawka sięga do uchwytu obróbkowego | wiersz problemu z kontroli `<operation>: <hit>`, który podaje ruch i uderzony element stalowy | przesuń uchwyt obróbkowy albo zmień ścieżkę narzędzia lub narzędzie |
| Nie można ocenić uchwytu obróbkowego (otwarta siatka) | uchwyt obróbkowy jest oceniany według prostopadłościanu otaczającego, który myli się raczej w stronę kolizji | napraw siatkę albo zaakceptuj prostopadłościan otaczający |
| Umieszczono uchwyt obróbkowy wewnątrz części lub półfabrykatu | ostrzeżenie: część "would sit inside the fixture" (znalazłaby się wewnątrz uchwytu obróbkowego) albo półfabrykat "would sink into the fixture" (zagłębiłby się w uchwyt obróbkowy) | umieść go ponownie albo ponownie ustaw wiązanie |
| Postprocesowanie z uchwytem obróbkowym narysowanym w części lub w nieobrobionym półfabrykacie | uchwyt obróbkowy "is drawn inside" (jest narysowany wewnątrz) części lub półfabrykatu, z podanym punktem | ustaw uchwyt obróbkowy tam, gdzie stoi na maszynie, albo popraw jego rozmiar, model lub półfabrykat |
| Uchwyt obróbkowy późniejszego zamocowania narysowany w półfabrykacie, który mógł zostać usunięty przez przejścia wcześniejszego zamocowania | "not checked for steel inside the work" (nie sprawdzono, czy wewnątrz obrabianego przedmiotu jest stal), z uchwytem obróbkowym i półfabrykatem | upewnij się, że uchwyt obróbkowy stoi tam, gdzie przejścia usunęły półfabrykat |
| Szczęka uchwytu tokarskiego wewnątrz półfabrykatu przeniesionego do zamocowania | uchwyt obróbkowy "stands inside the stock carried from" (stoi wewnątrz półfabrykatu przeniesionego z) wcześniejszego zamocowania | przesuń uchwyt obróbkowy |
| Uchwyt obróbkowy zamodelowano nad szczeliną | uchwyt obróbkowy "is modelled N mm over fixture ... and stands on nothing" | popraw wysokości albo naciśnij **Gap is right** w Issues |
| Imadło dopasowano, zanim we wcześniejszym zamocowaniu splanowano stronę, którą część ma w nim osiąść | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** w jego wierszu w Issues |
| Zmieniono półfabrykat po dopasowaniu imadła | "the stock starts N mm over the parallels" (półfabrykat zaczyna się N mm nad podkładkami równoległymi) lub "a jaw stands N mm off the stock" (szczęka odstaje N mm od półfabrykatu) | **Seat on the stock** w jego wierszu w Issues |
| Dopasowanie w zamocowaniu, którego wcześniejsze operacje są nieaktualne | półfabrykat pozostawiany przez wcześniejsze zamocowanie "is not known" (nie jest znany) | wygeneruj tę operację, a potem dopasuj ponownie |
| G97 powyżej dopuszczalnych obrotów uchwytu tokarskiego | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (obraca przedmiot powyżej maksimum mocowania przedmiotu dla danego zamocowania) | zmniejsz obroty narzędzia albo podaj rzeczywiste dopuszczalne obroty uchwytu tokarskiego |
| Toczenie z osią C powyżej dopuszczalnych obrotów albo nie podano prędkości osi C | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (obraca przedmiot w osi C powyżej maksimum mocowania przedmiotu dla danego zamocowania) albo "the machine states no C rate" (dla maszyny nie podano prędkości osi C) | podaj rzeczywiste dopuszczalne obroty uchwytu tokarskiego albo prędkość osi C maszyny |
| Zmieniono rozwarcie zaimportowanego uchwytu obróbkowego | "is not a built-in vise (an imported fixture has a fixed shape)" (to nie jest wbudowane imadło; zaimportowany uchwyt obróbkowy ma stały kształt) | zamodeluj rozwarcie, którego będziesz używać, albo użyj wbudowanego imadła |
| Limit poniżej 1 rpm lub powyżej górnej granicy | "a workholding maximum must be at least 1 rpm" | wpisz rzeczywiste dopuszczalne obroty |

## Pominięte

Obróbka miękkich szczęk i kły konika nie mają w CamCraft własnego modelu. Wysięg mniejszy niż głębokość imadła ujawnia się tylko jako uderzenie oprawki lub narzędzia w szczękę, a nie jako osobny komunikat.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=pl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

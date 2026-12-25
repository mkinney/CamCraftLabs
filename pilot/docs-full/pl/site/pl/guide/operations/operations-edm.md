+++
title = "Elektrodrążenie drutowe i wgłębne"
description = "Operacje Wire Contour, Sinker Burn i Sinker Side Burn: wymagana przez nie maszyna EDM i warunki obróbki, ich ustawienia i wartości domyślne oraz odmowy, które najprawdopodobniej napotkasz."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona jest opisem referencyjnym rodzajów EDM na wstążce [operacji](@/guide/operations/_index.md): **Wire Contour**, jedynego rodzaju w grupie **Wire EDM**, oraz **Sinker Burn** i **Sinker Side Burn** (z podpisem **Side Burn**), dwóch rodzajów w grupie **Sinker EDM**. Informacje o samych kartach i o tym, co wybiera kliknięcie, znajdziesz na tamtej stronie; ogólne znaczenie odmowy opisuje strona [Odczytywanie odmowy](@/guide/reference/refusals.md).

Długości są w mm (w calach w dokumencie calowym); posuwy są w mm/min. Najpierw opisano rodzaje drutowe; rodzaje wgłębne następują od sekcji [Sinker EDM](#sinker-edm).

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Elektrodrążenie drutowe: maszyna, drut i postprocesor

**Elektrodrążarka drutowa.** Wire Contour wymaga zamocowania, którego plik maszyny deklaruje rodzaj `wire_edm`. Biblioteka zawiera maszynę **Sodick ALC400G**; jej przesuw osi i limit stożka są podane. Dostarczany jest z nią także przykładowy zestaw startowy: trzy warunki, wysokości prowadników i automatyczne nawlekanie (zobacz **Warunki** poniżej). Te przykłady pozwalają wygenerować i przetworzyć postprocesorem pierwszą operację Wire Contour. Nie są to dane firmy Sodick: zastąp je, zanim zaczniesz ciąć. Dla innej maszyny dostarcz plik z jej własnymi danymi (klucze opisano na stronie [Typy maszyn](@/guide/check-and-post/machines.md)). Grupa **Wire EDM** na wstążce pojawia się tylko wtedy, gdy zamontowana jest taka maszyna. Na każdej innej maszynie operacja jest odrzucana ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), a elektrodrążarka drutowa z kolei nie przyjmuje żadnego innego rodzaju ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Bez narzędzia z biblioteki.** Drut nie jest narzędziem z biblioteki narzędzi: jego średnica i szczelina iskrowa pochodzą z **warunku** EDM maszyny, który jest jedynym źródłem obu wartości. Operacja, która wskazuje narzędzie, jest odrzucana ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Warunki.** Plik maszyny wymienia swoje warunki w `edm.conditions`; każdy ma `id`, a dla przejścia drutem także `gap` (na stronę) i `wire_diameter`, wzięte z instrukcji Twojej maszyny. CamCraft odczytuje tylko te dwie liczby; moc i płukanie pozostają po stronie sterowania, które dobiera je według identyfikatora warunku.

Plik **Sodick ALC400G** zawiera trzy przykładowe warunki dla drutu 0.25 mm: `C110` (zgrubny, szczelina 0.04 mm), `C120` (wygładzający, szczelina 0.02 mm) i `C130` (wykańczający, szczelina 0.01 mm). Każdy ma uwagę "EXAMPLE - not a Sodick figure" (przykład, nie są to dane firmy Sodick). Plik podaje też przykładowe wysokości prowadników (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) oraz `edm.awt: true`, więc postprocesor Sodick zapisuje T91 / T90. Aby zastąpić przykłady:

1. Skopiuj `sodick-alc400g.mch` i nadaj kopii własną nazwę modelu.
2. W `edm.conditions` wpisz po jednym wierszu dla każdego warunku z tabeli Twojego sterowania: jego numer C jako `id`, jego szczelinę iskrową na stronę jako `gap` i jego drut jako `wire_diameter`.
3. Usuń przykładowe wiersze, których nie ma w Twojej tabeli.
4. Ustaw `edm.lower_guide_z` i `edm.upper_guide_z` na wysokości swoich prowadników. Ustaw `edm.awt` na `false`, jeśli Twoja maszyna nie ma automatycznego nawlekania drutu.
5. Przypisz kopię do zamocowania. Operacja, która wskazuje usunięty przykładowy identyfikator, jest odrzucana z podaniem jego nazwy.

**Postprocesowanie i kontrole.** Wbudowane postprocesory **Generic ISO Wire EDM** i **Sodick Wire EDM (Mark 21)** obsługują maszyny drutowe. Postprocesor użytkownika `.cps` może zadeklarować `wireEdm = true`; jego manifest i obsługa maszyny są sprawdzane przed postprocesowaniem. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md). Kody i warunki EDM maszyny muszą pochodzić z instrukcji rzeczywistego sterowania. Program sprawdza szczelinę cięcia drutem, profil, punkt nawlekania, plan uwalniania i podane limity maszyny. Simulate nie usuwa materiału z półfabrykatu przy obróbce drutem: ocenę przeprowadzają kontrole drutu.

Postprocesor Sodick obsługuje tylko pionowe przejścia 2-osiowe. Odrzuca, podając nazwę operacji: stożek, profile 4-osiowe, nieobsługiwane ruchy ze słowem kąta oraz korekcje G41/G42 z rejestrem H po stronie sterowania. CamCraft weryfikuje wygenerowany przez siebie tor środka drutu, a nie korekcję wybraną osobno na sterowaniu. Korekcje dla przejść wygładzających po tym samym torze nie są obsługiwane. Gdy maszyna drutowa ma w edytorze maszyny podane ustawienia **Tank** (z zanurzeniem lub bez) i **Flushing** (wysokie lub niskie), postprocesor Sodick zapisuje T94 / T89 i T84 / T85 po każdym nawleczeniu, przed słowem warunku; jeśli nie są podane, nie są programowane i ustawia się je na sterowaniu. Słowa napełniania i opróżniania wanny, pompy płukania i napędu drutu nigdy nie są zapisywane. Wynik postprocesora Sodick pozostaje niezweryfikowany na rzeczywistym sterowaniu.

<a id="wire-contour"></a>

## Zarys drutowy

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Widok z góry ruchu drutu od otworu startowego wokół profilu matrycy.](../../../operation-paths.svg#WireContour)

**Zastosowanie:** wycinanie jednego profilu na wskroś przedmiotu obrabianego drutem pionowym lub pochylonym. **Matryca** zachowuje otwór (drut biegnie wewnątrz profilu, a rdzeń wypada); **stempel** zachowuje część (drut biegnie na zewnątrz profilu). Przejście zaczyna się w otworze startowym, prowadzi prosto do toru, obchodzi raz profil przeciwnie do ruchu wskazówek zegara i wraca tą samą drogą, którą przyszło.

**Wybór:** jeden zamknięty profil do wycięcia, na karcie Geometry. Bez wyboru wycinana jest przelotowa sylwetka modelu, która musi wtedy być pojedynczym konturem. Otwarte odcięcie używa jednego otwartego ciągu, który na obu końcach dochodzi do krawędzi półfabrykatu, oraz strony **Left** lub **Right**. **Run-out clearance** określa, jak daleko punkt nawlekania i wybieg leżą poza półfabrykatem.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Side (strona) | Matryca - drut biegnie wewnątrz profilu; lub Stempel - drut biegnie na zewnątrz profilu |
| Geometry | Start hole stated (podany otwór startowy) | wyłączona |
| Geometry | Start hole X (otwór startowy X) / Start hole Y (otwór startowy Y) | 0 / 0 przy pierwszym zaznaczeniu |
| Geometry | Sharp inside corners at the wire radius (ostre naroża wewnętrzne o promieniu drutu) | domyślnie wyłączone |
| Geometry | Taper angle (kąt stożka) | 0 stopni (pionowo) |
| Geometry | 4-axis (profil górny i dolny) | wyłączona |
| Heights (wysokości) | Top of workpiece (góra przedmiotu obrabianego) | góra modelu |
| Heights (wysokości) | Bottom of workpiece (dół przedmiotu obrabianego) | dół modelu |
| Passes (przejścia) | Condition (warunek) | (nie wybrano) |

Nie ma karty Lead in / Lead out ani karty Feeds (posuwy): dobieg to linia prosta od otworu startowego, a generator sterowania ustala szybkość cięcia na podstawie warunków obróbki.

**Szczelina cięcia.** Tor to środek drutu: biegnie w odległości równej promieniowi drutu + szczelinie iskrowej od profilu, po stronie, którą podasz. Strona nigdy nie jest zgadywana na podstawie geometrii. Uwagi do wygenerowanego toru podają stronę, korekcję i jej dwa składniki, szerokość szczeliny cięcia (dwukrotność korekcji) oraz otwór startowy.

**Korekcja.** Wire Contour ma tryb korekcji: komputer, sterowanie lub zużycie. Przy korekcji komputerowej postprocesor zapisuje tor środka drutu. Przy korekcji w sterowaniu postprocesor, który ją obsługuje (postprocesor Sodick LN2W), zapisuje zarys części i pozwala sterowaniu zastosować korekcję drutu przez G41 / G42. Reguły dotyczące drutu w każdym trybie nadal oceniają tor środka drutu. Postprocesor, który nie potrafi zapisać korekcji w sterowaniu, odrzuca ją, wymieniając ją z nazwy.

**Zasięg prowadnic.** Część, której początek układu znajduje się na jej spodzie, przechodzi przez postprocesor, gdy dolna prowadnica jest w Z0. Kontrola zasięgu prowadnic nie traktuje błędu zaokrąglenia liczb zmiennoprzecinkowych jako odstępu, a jej komunikaty nigdy nie wypisują "-0.000".

**Otwór startowy.** Wpisz jego X i Y; nie wskazuje się go w oknie widoku. W przypadku matrycy jest to otwór w wypadającym rdzeniu, wewnątrz profilu; w przypadku stempla jest to otwór lub krawędź półfabrykatu na zewnątrz profilu. W obu przypadkach musi być oddalony od profilu o więcej niż korekcja szczeliny cięcia.

**Wysokości.** Jedno przejście przez przedmiot obrabiany. Profil jest odczytywany na górze, a tor jest programowany na płaszczyźnie dolnej; dół musi leżeć poniżej góry.

**Condition.** Lista Condition oferuje warunki obróbki zadeklarowane przez zamontowaną maszynę. Warunek, którego maszyna już nie deklaruje, pozostaje wyświetlany jako "... (not stated by the machine)" (niezadeklarowany przez maszynę), dopóki nie wybierzesz innego.

**Przejścia i uwalnianie.** **Add skim** dodaje przejście po przejściu zgrubnym. Dla każdego przejścia wykańczającego wybierz warunki obróbki, znacznik odwrócenia i kolejność na liście. Do zmiany tej kolejności służą przyciski przesuwania i usuwania. Przejść wykańczających nie można łączyć ze stożkiem, obróbką 4-osiową, mostkami ani wypalaniem. **Freed piece captured** oznacza, że chwytak, magnes lub układ przytrzymujący maszyny chwyta uwolniony element. Alternatywnie **Hold with tabs** wymaga jawnie podanej liczby, szerokości, położeń na profilu oraz **Tab cut-off condition**. **Burn out the pocket (no core)** usuwa wnętrze pierścieniami o kolejnych korekcjach; **Wall clearance** musi wynosić co najmniej tyle, ile korekcja szczeliny cięcia. Niekompletny plan uwalniania jest odrzucany.

**Closing overlap** (profile zamknięte) prowadzi przejście poza jego punkt zamknięcia na podaną długość przed wybiegiem, dzięki czemu na początku nie zostaje ślad. Przejście wykańczające ma taki sam naddany odcinek zakładki. Ustawienie to jest odrzucane przy mostkach, na przebiegu otwartym i przy ujemnej długości. Dla przebiegu otwartego strona **Centre** wycina szczelinę wzdłuż linii przebiegu: szczelina cięcia wypala obie strony i żadna strona nie jest zachowywana. Przejścia wykańczające działają także na przebiegach otwartych. Każde z nich wchodzi ponownie z wolnej przestrzeni poza materiałem, na początkowym końcu przebiegu. Odwrócone przejście wykańczające na przebiegu otwartym jest odrzucane komunikatem, który wymienia je z nazwy.

**Stożek.** Dodatni **Taper angle** poszerza profil w dół od płaszczyzny górnej; ujemny go zwęża. Maszyna musi mieć zadeklarowany maksymalny stożek. Ustawienie niezerowego stożka jest odrzucane po naciśnięciu Apply, jeśli brakuje `edm.max_taper_deg`, kąt przekracza tę wartość lub maszyna U/V nie ma płaszczyzn prowadnic. Maszyny U/V korzystają z geometrii swoich prowadnic. Sterowania programujące kąt słowem NC wymagają natomiast jawnie podanego w `edm.taper_angle` kierunku dodatniego kąta i reguły naroży, a także kodów stożka. CamCraft modeluje reguły naroży `mitre` i `cone`. Dobieg przy regule cone, który trafia w naroże, jest odrzucany; przesuń otwór startowy. Sterowanie programujące kąt słowem NC nie może ciąć różnych profili górnego i dolnego.

**Profile 4-osiowe.** Wskaż jeden profil górny na płaszczyźnie górnej i jeden profil dolny na płaszczyźnie dolnej. Wybierz parowanie według długości łuku lub **By sync points** i ustaw **Twist tolerance**. Pary punktów synchronizacji można wpisać lub zebrać za pomocą **Pick sync points in the viewport**: kliknij wierzchołek profilu górnego, a następnie wierzchołek profilu dolnego. **Apply** zapisuje pary. Wachlarz może utrzymywać jeden punkt końcowy w miejscu, podczas gdy drugi przemierza odcinek. Skrzyżowana kolejność par, identyczne tworzące i niejednoznaczny pełny obrót w jednym punkcie końcowym są odrzucane. Osobne przebiegi otwarte nie są łączone w profil; wybierz ścianę lub jeden zamknięty łańcuch krawędzi.

Tam, gdzie dwa profile skręcają się względem siebie, prosty drut nie może leżeć w powierzchni między nimi: odstaje od niej maksymalnie o tolerancję skręcenia. **Stand off** określa, gdzie. **Only where the surface twists** (domyślnie) tnie każdy prosty odcinek na wymiar i odsuwa drut tylko na skręceniu. **The same all round** odsuwa każdy odcinek tak daleko, jak wymaga tego najgorszy z nich. Skręcenie wymagające więcej niż tolerancja jest odrzucane w miejscu, w którym występuje.

**Verify tolerance.** Kontrola przed przetworzeniem przez postprocesor odczytuje fasetki modelu. Fasetki modelu rozpiętego między profilami wystają poza jego rzeczywistą powierzchnię maksymalnie o tolerancję cięciwy, z jaką model podzielono na fasetki, więc prawidłowe przejście 4-osiowe może zostać odczytane jako wcięcie w część o kilka mikrometrów. Podaj tę tolerancję jako **Verify tolerance** tego przejścia: kontrola pozwoli wtedy szczelinie cięcia wejść w fasetki o tyle i nie więcej, a raport poda największy odczyt, który przepuściła. 0 (domyślnie) sprawdza fasetki w ich obecnej postaci. Wcięcie w część jest zawsze odrzucane z podaniem największego odczytu na dowolnej wysokości, więc można sprawdzić, czy tłumaczy je tolerancja modelu. Wartość musi być mniejsza niż korekcja szczeliny cięcia i wynosić najwyżej 0.25 mm.

Przejście, dla którego ustawiono **Taper angle**, jest oceniane według tolerancji cięciwy gwarantowanej przez sam importer, 0.005 mm. Model zaimportowany z obniżoną wiernością nigdy nie poszerza tej tolerancji: zgrubny model sprawia, że kontrola jest ostrzejsza, a nie łagodniejsza. Model, którego dokładności CamCraft nie zna (projekt zapisany, zanim CamCraft zaczął zapisywać wierność siatki), jest odrzucany komunikatem, który wymienia ten model z nazwy; zaimportuj go ponownie, aby kontrola znała jego dokładność.

**Naroża wewnętrzne.** Na karcie **Geometry** opcja **Sharp inside corners at the wire radius** jest domyślnie wyłączona: naroże, rowek lub przewężenie, do którego szczelina cięcia nie może dotrzeć, jest odrzucane. Włącz ją tylko wtedy, gdy własny promień naroża pozostawiany przez drut jest dopuszczalny. W ostrym narożu wewnętrznym tor zachowuje odległość równą promieniowi drutu + szczelinie iskrowej, a uwagi do toru podają największą niewyciętą resztkę i jej położenie. Na przykład drut 0.25 mm ze szczeliną iskrową 0.02 mm zostawia promień naroża 0.145 mm. To dopuszczenie obejmuje ostre naroża o kącie 60 stopni lub większym; nie obejmuje dowolnych wąskich rowków ani naroży o kącie ostrym. Odmowa z tekstem "even with sharp inside corners stated" (nawet przy zadeklarowanych ostrych narożach wewnętrznych) oznacza, że pozostałość przekracza ten promień drutu + szczelinę. Rozewrzyj naroże do co najmniej 60 stopni, zaokrąglij je w modelu lub wybierz warunki obróbki z cieńszym drutem.

Uwaga wymienia też wąskie wcięcia: płytkie wcięcie lub rowek węższy niż dwukrotność sumy promienia drutu i szczeliny pozostaje niewycięty, a uwaga informuje o tym, podając tę szerokość. Przy przejściach wykańczających uwaga podaje, co pozostawia ostatnie przejście, ponieważ żadne przejście nie biegnie bliżej profilu niż ostatnie; kończy się tekstem "(after the last pass, skim N)" (po ostatnim przejściu wykańczającym) i zastępuje uwagę z przejścia zgrubnego.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Zamontuj **AGIECUT Classic 2S (template)** i skonfiguruj ją zgodnie z zainstalowaną maszyną. W ustawieniach **EDM** maszyny dodaj warunki obróbki zgrubnej `AGIE_QN2` dla stali narzędziowej do pracy na zimno (materiał 0001) i drutu Berco Cut 0.25 mm. Ustaw szczelinę podglądu na 0.005 mm. Użyj prostopadłościennego półfabrykatu mieszczącego się w zakresie XY 350 × 250 mm, z pierwszym, nieobróconym początkiem układu przedmiotu na górze półfabrykatu. Szczelina podglądu określa położenie drutu w CamCraft. Sterowanie wykonuje korekcję nominalnego zarysu na podstawie własnej technologii.

Wygeneruj pionową operację **Wire Contour** i wybierz **Agie Wire EDM (AgieVision)** w **Post**. Wybierz **One program** i nowy katalog zadania. Ustaw **Separation cut length (mm)** na 1.0 dla przejść zamkniętych i na 0 dla otwartego odcięcia. Zadanie otwiera się z zerową liczbą kroków erozji. Przechowuj razem jego pliki ISO, SBR i SBL. Przejrzyj uzyskiwaną jakość i przypisz w sterowaniu odpowiednią technologię TECCUT. Przed cięciem sprawdź rzeczywistą bazę, przesuw osi i korekcje w FORMALCHECK i GRAFICHECK. W przypadku przejść zamkniętych sprawdź oddzielenie i podparcie każdego uwalnianego elementu.

### Grubość półfabrykatu i korekcje dla QN2

Dla modelowanego stempla QN2 przyjmuje podane niżej zmierzone grubości półfabrykatu. Matryca, proste odcięcie, grupa dwóch stempli i stempel łukowy z DXF wymagają półfabrykatu o grubości 20 mm. Wymiary w tabeli są w milimetrach.

| Grubość półfabrykatu | Rough (zgrubne) | Dogładzanie 1 | Dogładzanie 2 | Dogładzanie 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft sprawdza naroża, używając zmierzonej korekcji przejścia zgrubnego dla wybranej grubości. Margines prostej ściany obejmuje promień drutu i po zaokrągleniu w górę wynosi przy tych grubościach 0.4 mm. Ostre naroża zewnętrzne mogą wymagać więcej miejsca. Postprocesor odrzuca grubości spoza tabeli.

### Modelowany stempel z narożami wewnętrznymi

Użyj jednej zamkniętej, pionowej bryły o płaskich końcach leżących w płaszczyznach półfabrykatu. Wybierz cały stempel i ustaw **Side** na **Punch**. Potwierdź **Freed piece captured**. Umieść cały otwór do nawlekania 2 mm w odpadzie wewnątrz półfabrykatu. Prostopadły dobieg wymaga co najmniej 3 mm od otworu i co najmniej 3 mm prostej ściany po każdej stronie wejścia.

Wcięcie do wewnątrz może przejść kontrolę, jeśli korekcja zgrubna dochodzi do każdego naroża nominalnego z dokładnością do 0.002 mm. CamCraft sprawdza też, czy na każdym segmencie zmieszczą się jego połączenia w narożach i czy obszar zakreślany przez drut omija niesąsiadujące ściany. Odrzuca wcięcie, które jest zbyt ciasne, oraz stempel bez wolnego najazdu od ściany zewnętrznej.

### Wypukły otwór przelotowy

Na karcie **Geometry** wybierz całą górną krawędź jednego wypukłego otworu przelotowego w pionowej płycie 20 mm i ustaw **Side** na **Die**. Potwierdź **Freed piece captured**, gdy zamocowanie przytrzymuje wycięty rdzeń. CamCraft porównuje wybraną krawędź z otworem na pełnej wysokości i odrzuca nieprzelotowe dno, niepełną krawędź oraz zewnętrzną krawędź płyty.

Umieść cały otwór do nawlekania o średnicy 2 mm wewnątrz otworu przelotowego. Najazd musi dochodzić do prostej ścianki od wnętrza otworu i omijać pozostałe ścianki. CamCraft sprawdza pozostającą płytę i dochodzenie do naroży z korekcją zgrubną 0.245 mm. Naroże pod kątem prostym nie przechodzi kontroli dochodzenia. Zadanie określa stronę matrycy, więc sterowanie przesuwa tor o korekcję do wnętrza otworu.

### Proste otwarte odcięcie

Na karcie **Geometry** wybierz jedną prostą krawędź, równoległą do osi X lub Y, pozostającej bryły o pełnej wysokości, sięgającą przeciwległych ścian półfabrykatu 20 mm. Wybierz **Left** lub **Right**, aby szczelina cięcia znalazła się po stronie odpadu, i odznacz **Start hole stated**. Ustaw **Run-out clearance** na najwyżej 3.6 mm.

Na karcie **Passes** potwierdź **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. Postprocesor przedłuża przejście o 4 mm poza materiał na każdym końcu i umieszcza osobne punkty wejścia i wyjścia 3 mm w stronę odpadu. Sprawdza naroża półfabrykatu i przesuw osi z uwzględnieniem korekcji zgrubnej i promienia drutu. Zamocowanie zapisuje wybraną stronę i dwa punkty końcowe poza materiałem, z zerowym oddzieleniem.

### Dwa stemple w jednym zadaniu

Użyj dwóch operacji **Wire Contour** na tym samym półfabrykacie 20 mm i w tym samym zamocowaniu. Dla każdej operacji wybierz inny kompletny stempel. Użyj tego samego drutu i warunku QN2. Określ otwór do nawlekania i potwierdź przytrzymanie dla każdego stempla. Między obszarami cięcia musi być wyraźna przerwa wzdłuż osi X lub Y. Każdy obszar obejmuje stempel, jego otwór i najazd, najdalej wysunięte naroże toru zgrubnego oraz promień drutu. CamCraft odrzuca całe zadanie, jeśli obszarów nie można rozdzielić wzdłuż żadnej z osi.

Użyj nazwy zadania o długości do siedmiu wielkich liter lub cyfr, zaczynającej się od litery. Zadanie ma dwa obiekty ISO, jeden SBR i jeden SBL. Przypisz technologię i sprawdź w sterowaniu kolejność zwalniania dla każdej pracy.

### Stempel z DXF w kształcie koła lub toru wyścigowego

Zaimportuj plik DXF, umieść go na górze półfabrykatu i na karcie **Geometry** wybierz jeden zamknięty łańcuch dla przytrzymywanego pionowego stempla (**Punch**). Użyj półfabrykatu 20 mm i QN2. Koło wymaga promienia od 6 do 15 mm oraz poziomego lub pionowego najazdu radialnego. Kształt toru wyścigowego wymaga dwóch równych stycznych półokręgów i dwóch prostych boków równoległych do osi X lub Y, każdy o długości co najmniej 6 mm. Umieść otwór co najmniej 3 mm od profilu i wprowadź drut w kształt toru wyścigowego przez prosty bok, zachowując co najmniej 3 mm prostej ścianki po każdej stronie wejścia.

Postprocesor wymaga, aby środki, promienie i punkty końcowe leżały na siatce ISO z pięcioma miejscami po przecinku. Sprawdza, czy przejście zgrubne omija resztę rysunku i mieści się w półfabrykacie. Podgląd używa wielokąta opisanego na łukach. Obiekt ISO AgieVision zapisuje nominalne łuki `G03` przeciwnie do ruchu wskazówek zegara, z przyrostowymi środkami `I` i `J`.

### Żądanie CCB035 dla jednego stempla

Dla jednego zamkniętego stempla wielokątnego ze stali 20 mm, ciętego drutem Berco Cut 0.25 mm, dodaj warunek zgrubny `AGIE_BERCO_RA035` z tą samą szczeliną podglądu 0.005 mm i wybierz go na karcie **Passes**. Zadanie żąda **CCB035** z Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm i włączoną opcją prędkości. Otwiera się z zerową liczbą kroków erozji. Z tym warunkiem odrzucane są inne grubości, otwory matryc, otwarte odcięcia, grupy stempli i stemple łukowe z DXF.

Przed przypisaniem technologii sprawdź, czy TECCUT pokazuje `TYPE:VS` i wstępnie wybiera `estbca25nsn060b035020`. Sprawdź po kolei pięć wartości korekcji: 0.234, 0.189, 0.154, 0.139 i 0.129 mm. CamCraft używa pierwszej korekcji do sprawdzania odstępów w przejściu zgrubnym. Zatrzymaj się, jeśli technologia lub wartości korekcji są inne. Ra 0.35 µm to żądana chropowatość powierzchni.

### Żądanie Cobra Cut D 0.25 mm dla jednego stempla 40 mm

Dla jednego zamkniętego stempla wielokątnego ze stali 40 mm, ciętego drutem Cobra Cut D 0.25 mm, dodaj warunek zgrubny `AGIE_COBRA_RA030` (jakość **CCD030**, Ra 0.30 µm, 4 przejścia) lub `AGIE_COBRA_RA070` (jakość **CCD070**, Ra 0.70 µm, 3 przejścia) z tą samą szczeliną podglądu 0.005 mm. Zarówno detal (piece), jak i praca (work) ustawiają drut Cobra. Sprawdź po kolei wartości korekcji: 0.250, 0.170, 0.145 i 0.135 mm dla CCD030; 0.245, 0.165 i 0.140 mm dla CCD070. Z tymi warunkami odrzucane są inne grubości, otwory matryc, otwarte odcięcia, grupy stempli i stemple łukowe z DXF.

### Kontrola nominalna na Classic Cut 2S

Użyj **Setup → Post → Agie nominal inspection**, aby utworzyć z jednego zamkniętego otworu DXF zamocowanie do kontroli. Użyj półfabrykatu referencyjnego 10 mm z punktem zerowym Z przedmiotu na jego górze oraz narzędzia drutowego 0.25 mm. Podaj środek otworu do nawlekania o średnicy 3 mm, który w całości mieści się wewnątrz otworu DXF. Wybierz zapisaną operację i użyj **Export Agie inspection setup**.

Eksport AgieVision zawiera geometrię nominalną i zero kroków roboczych. Użyj go do sprawdzenia geometrii w sterowaniu. Polecenia CLI i MCP oraz komunikaty kontrolne sterowania opisuje [procedura eksportu kontrolnego](@/guide/automate/mcp.md#agie-nominal-inspection).

## Odmowy operacji Wire Contour

Po naciśnięciu **Apply** lub przy tworzeniu, dotyczące warunku:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (operacja Wire Contour wymaga elektrodrążarki drutowej w swoim zamocowaniu – warunki EDM maszyny podają średnicę drutu i szczelinę iskrową);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (operacja Wire Contour nie wskazuje warunku EDM) – wybierz warunek na karcie Passes; "it states none - add edm.conditions to the machine file" oznacza, że plik maszyny nie wymienia żadnego;
- "machine ... states no EDM condition \"...\" (it states ...)" – tego identyfikatora nie ma w pliku maszyny;
- "machine ...: EDM condition \"...\" states no gap" (lub "no wire_diameter") – dodaj brakującą liczbę do tego warunku.

Po naciśnięciu **Generate**, dotyczące geometrii i otworu startowego (każdy zaczyna się od "wire contour:"):

- "no profile to cut" (brak profilu do wycięcia);
- Otwarty profil ze stroną Die lub Punch: dla obsługiwanego otwartego przejścia użyj Left lub Right. Wiele zamkniętych profili wymaga osobnych operacji i punktów startowych.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil przecina sam siebie – tor drutu nie może przecinać własnej szczeliny cięcia);
- Profil bez pola powierzchni albo przewężenie, rowek lub naroże wewnętrzne ciaśniejsze, niż pozwala na to szczelina cięcia: popraw profil lub użyj warunku z cieńszym drutem.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nie podano otworu startowego – zamknięty profil tnie się od punktu nawlekania; drutu nie można przewlec przez pełny materiał) – zaznacz **Start hole stated** i podaj X oraz Y;
- Otwór startowy na torze lub w obrębie korekcji o szczelinę cięcia: odsuń otwór dalej od profilu. W matrycy drut nawleka się wewnątrz wycinanego rdzenia; w stemplu – poza częścią, która zostaje.
- "the workpiece's bottom (...) does not stand below its top (...)" (spód przedmiotu obrabianego nie leży poniżej jego góry).

Komunikat, który wskazuje miejsce, można kliknąć, aby wykadrować to miejsce. Inne komunikaty opisuje rozdział [Rozwiązywanie problemów](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Elektroerozja wgłębna (Sinker EDM)

Elektrodrążarka wgłębna (die-sink) wypala gniazdo, wprowadzając kształtową elektrodę w przedmiot w dół osi Z; kształt czoła elektrody jest odwzorowywany w części, powiększony o szczelinę iskrową. CamCraft ma dwa rodzaje operacji wgłębnych: **Sinker Burn**, czyli zagłębianie na głębokość (z opcjonalnym ruchem orbitalnym przy dnie), oraz **Sinker Side Burn**, czyli takie samo zagłębianie, po którym następuje jeden ruch boczny odsuwający jedną ściankę na zewnątrz.

**Elektrodrążarka wgłębna.** Oba rodzaje wymagają zamocowania, którego plik maszyny deklaruje rodzaj `sinker_edm`, a plik ten musi określać oś Z ("Z axis: required for a sinker EDM machine"). Nie jest dostarczany żaden plik elektrodrążarki wgłębnej. Grupa **Sinker EDM** na wstążce pojawia się tylko wtedy, gdy zamontowana jest taka maszyna. Na każdej innej maszynie operacja jest odrzucana ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), a elektrodrążarka wgłębna nie przyjmuje prac frezowania, toczenia, cięcia plazmowego ani drutowych.

**Elektroda jest narzędziem z biblioteki.** W przeciwieństwie do drutu elektroda jest narzędziem rodzaju **Sinker electrode** w bibliotece narzędzi. Jej czoło może być prostokątnym blokiem o ostrych narożach lub zamkniętym konturem wyciągniętym wzdłuż osi Z. Polecenie MCP `electrode_from_faces` tworzy elektrodę ze ścian gniazda, w tym dla zaokrąglonych kieszeni, kształtów L i obróconych prostokątów. Użyj `list_features`, aby zidentyfikować poziome dno i każdą płaską pionową ściankę. Podaj te wybrane elementy, wartość `undersize` albo identyfikator `condition` maszyny (nie oba naraz), `stub` oprawki i odległość `pickup`. Opcjonalny promień `orbit` również zmniejsza kontur elektrody. Kontrola wypalania uwzględnia na utworzonym czole szczelinę iskrową z warunku. Na stronie narzędzia:

| Pole narzędzia | Znaczenie |
|---|---|
| Electrode X size (rozmiar X elektrody) | rozmiar czoła drążącego wzdłuż osi X |
| Electrode Y size (rozmiar Y elektrody) | rozmiar czoła drążącego wzdłuż osi Y |
| Flute length (długość ostrza) | długość elektrody poniżej oprawki: największa głębokość, na jaką może drążyć bez zagłębienia oprawki w materiale |
| Shank length (długość chwytu) | korekcja punktu pobrania: od górnej powierzchni elektrody w górę do punktu pobrania, od którego mierzy ją sterowanie |

W przypadku elektrody z bryły X i Y to wymiary gabarytowe konturu. Projekt i biblioteka narzędzi zachowują ten kontur; zmiana wymiaru bez pasującego konturu jest odrzucana. Podgląd narzędzia pozostaje prostokątny, więc nie pokazuje rzeczywistego przekroju bryły.

Elektroda nie obraca wrzeciona, więc jej prędkość obrotowa wynosi 0 i nie ma ona promienia naroża. Narzędzie jest odrzucane, gdy deklaruje inaczej:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)"; (elektroda drążąca nie obraca wrzeciona – jej prędkość obrotowa musi być zerowa);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size"; (elektroda drążąca podaje wymiar Y jako szerokość; jej średnica to wymiar X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled". (powierzchnia czołowa elektrody drążącej ma ostre naroża – promień naroża nie jest modelowany).

Operacja drążenia wgłębnego przyjmuje tylko elektrodę drążącą i żaden inny rodzaj operacji jej nie przyjmuje: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (brak elektrody drążącej wśród narzędzi – operacja Sinker Burn pracuje taką elektrodą; dodaj ją do biblioteki narzędzi) lub "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (to narzędzie jest innego rodzaju; operacja Sinker Burn pracuje elektrodą drążącą).

**Warunki.** Plik maszyny wymienia swoje warunki w `edm.conditions`, tak jak dla drążarki drutowej EDM. Warunek drążenia wgłębnego podaje `gap` (szczelinę iskrową na stronę, powyżej 0 i najwyżej 0.5 mm) i może podawać `undersize` (wymagane zaniżenie elektrody na stronę, najwyżej 1 mm, nie mniejsze niż szczelina); nigdy nie podaje `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Wypalanie odczytuje tylko szczelinę: końcówka elektrody zatrzymuje się o tę wartość nad dnem wypalania.

**Orbity.** Sinker Burn może wykonać ruch orbitalny na dnie. Plik maszyny określa, które wzory oferuje jej sterowanie, w `edm.orbits` (każdy to `kind` – `circular`, `vector` lub `planetary` – oraz właściwe dla sterowania `word` dla niego), a także największy dozwolony promień orbity, `edm.max_orbit_radius`. Żadnej z tych rzeczy nie przyjmuje się domyślnie: maszyna, która nie wymienia orbit, nie przyjmuje żadnej, a maszyna, która nie podaje maksimum, również nie przyjmuje żadnej.

**Postprocesowanie.** Postprocesor "Sinker EDM (ISO)" obsługuje drążarkę wgłębną EDM i jako jedyny to robi: każdy inny postprocesor zatrzymuje się z komunikatem "... does not serve ..., a sinker EDM machine". Sam zapisuje słowa ruchu, a wszystkie kody EDM pobiera z `edm.codes` w pliku maszyny – słowo jednostek (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcjonalnie `{f}`) oraz `end`. Kod, którego maszyna nie podaje, zatrzymuje postprocesor, a komunikat wymienia nazwę tego kodu. Zapisuje prosty Sinker Burn oraz posuwy boczne wzdłuż osi dla Sinker Side Burn. Posuw boczny musi zachowywać stałe Z i dodatnią prędkość posuwu. Maszyna musi udostępniać `edm.codes.side` z `{x}`, `{y}`, `{z}` i `{f}`. Ruch boczny mniejszy niż rozdzielczość programu jest odrzucany. Warunek, którego `edm.conditions` maszyny nie wymienia, oraz orbita są odrzucane, a komunikat wymienia je z nazwy. Nie sprawdzono na rzeczywistym sterowaniu EDM.

**Weryfikacja.** Werdykt programu usuwa materiał z półfabrykatu powierzchnią czołową elektrody, powiększoną o szczelinę iskrową, przy każdym ruchu. Elektroda z bryły używa swojego rzeczywistego konturu; elektroda prostokątna używa swojego prostopadłościanu. Widok półfabrykatu nie rysuje jeszcze elektrody drążącej i informuje o tym: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (widok półfabrykatu nie ma jeszcze elementu elektrody drążącej – wypalanie ocenia werdykt programu).

## Sinker Burn

<!-- catalog:examples:start -->
**Przykłady**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Widok z boku elektrody zagłębiającej się w gniazdo i wycofującej się.](../../../operation-paths.svg#SinkerBurn)

**Zastosowanie:** wypalanie gniazda o kształcie powierzchni czołowej elektrody, prosto w dół w osi Z. Elektroda ruchem szybkim dojeżdża do płaszczyzny dojścia nad punktem wypalania, ruchem z posuwem schodzi na głębokość wypalania (jej końcówka znajduje się o szczelinę iskrową nad dnem wypalania), opcjonalnie wykonuje tam ruch orbitalny, aby poszerzyć gniazdo na boki, i ruchem szybkim wraca w górę. Wybierz tę operację dla nieprzelotowego gniazda, żebra lub drobnego elementu kształtu niedostępnego dla narzędzia do frezowania; jedna operacja to jedno zagłębianie w jednym punkcie.

**Wskazania:** punkt wypalania wpisuje się jako X i Y; jest to środek powierzchni czołowej elektrody. Orbita ma też opcjonalne wiersze **Orbit start stated** i **Orbit exit stated** z wpisywanymi współrzędnymi X i Y. Sinker Side Burn ma wiersze **Side move start stated** i **Side move exit stated**. Są to punkty wpisywane, a nie wskazywane w oknie widoku. Proste zagłębianie bez orbity nie przyjmuje punktów początkowych ani punktów wyjścia.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Burn at X (wypalanie w X) / Burn at Y (wypalanie w Y) | 0 / 0 |
| Geometry | EDM condition (warunek EDM) | (puste) – wpisz identyfikator warunku maszyny |
| Heights (wysokości) | Approach plane (płaszczyzna dojścia) | płaszczyzna odstępu bezpieczeństwa z wersji roboczej |
| Heights (wysokości) | Work top (góra przedmiotu) | góra modelu |
| Heights (wysokości) | Cavity floor datum (baza dna gniazda) | dół modelu |
| Passes (przejścia) | Depth from (głębokość od) | Góra przedmiotu (głębokość w dół); lub Dno gniazda (odstęp w górę); lub Końcówka elektrody (w dół od dojścia) |
| Passes (przejścia) | Depth (głębokość) | 5 mm |
| Passes (przejścia) | Orbit (ruch orbitalny) | Brak (zwykłe zagłębianie); lub Kołowa, Wektorowa, Planetarna |
| Passes (przejścia) | Orbit radius (promień orbity) | 0.1 mm przy pierwszym wyborze wzoru |
| Passes (przejścia) | Vectors (wektory, tylko Vector) | 4, od 1 do 72 |
| Passes (przejścia) | Turns (zwoje, tylko Planetary) | 1, od 1 do 20 |
| Feeds (posuwy) | Servo feed (posuw serwo) | 50 mm/min |

Nie ma karty Lead in / Lead out: elektroda wchodzi prosto w dół.

**Głębokość.** Głębokość jest odczytywana od wybranej bazy: w dół od góry przedmiotu, w górę od bazy dna gniazda (nad nią pozostaje odstęp; 0 wypala dokładnie do niej) lub w dół od płaszczyzny dojścia. Niezależnie od wyboru dno wypalania nie może przekroczyć bazy dna gniazda ani najniższego punktu modelu i musi leżeć poniżej góry przedmiotu.

**Orbita.** Orbita kołowa obiega jeden raz okrąg o promieniu orbity na dnie wypalania; orbita wektorowa wychodzi i wraca wzdłuż podanej liczby równo rozłożonych kierunków; orbita planetarna rozwija się spiralnie na zewnątrz przez podaną liczbę zwojów, a potem obiega okrąg. Każda wraca do środka przed powrotem w górę. Wzór musi być jednym z wymienionych przez maszynę, a promień musi mieścić się w jej maksimum.

Uwagi wygenerowanego toru podają głębokość i bazę, dno wypalania i Z końcówki, szczelinę iskrową i bazę dna gniazda oraz wzór, promień i liczbę ruchów orbity.

**Wymiarowanie zgrubne i wykańczające.** **Electrode pass** wybiera Single electrode (pojedyncza elektroda), Rough (zgrubna, o zaniżonym wymiarze) lub Finish (wykańczająca, na wymiar). Rough i Finish podają też **Finished cavity X/Y**. Zaniżenie z warunku określa wymiar elektrody. Kontrola wymiaru uwzględnia podwojoną sumę szczeliny iskrowej i promienia orbity XY. Rough musi pozostać wewnątrz gotowego gniazda; Finish musi osiągnąć jego wymiar. Odstęp końcówki od dna to zaniżenie minus promień orbity. Wykańczająca orbita wektorowa wymaga liczby kierunków podzielnej przez cztery, aby dotrzeć do wszystkich czterech ścian. Orbita, która wypala za dużo lub nie doprowadza wykończenia do wymiaru, jest odrzucana.

**Warstwy i zużycie.** **Layer step** może podzielić zagłębianie na warstwy. **Measured wear** i **Measured over** podają długość utraconą na wypalonej głębokości. Obie wartości są wymagane razem. Zmierzone zużycie ma pierwszeństwo przed wskaźnikiem z warunku; bez obu z nich wypalanie nie ma korekcji. Uwagi toru podają wskaźnik, krok warstwy, najgłębsze zadane położenie końcówki i pozostałą długość elektrody. Korekcja nadal podlega kontrolom dna i długości elektrody.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Przykłady**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Widok z boku elektrody zagłębiającej się, przesuwającej się w stronę jednej ściany i wracającej.](../../../operation-paths.svg#SinkerSideBurn)

**Zastosowanie:** przesunięcie jednej ściany wypalonego gniazda na zewnątrz o niewielką wartość, po zagłębianiu. Elektroda zagłębia się jak w Sinker Burn, następnie z posuwem przesuwa się w bok wzdłuż jednej osi o podaną wartość, wraca do środka i ruchem szybkim wyjeżdża w górę. Wybierz tę operację, aby wykończyć jeden bok gniazda lub nadać mu wymiar elektrodą o zaniżonym wymiarze; aby równomiernie powiększyć gniazdo z każdej strony, użyj zamiast tego Sinker Burn z orbitą.

Karty Geometry, Heights i Feeds (posuwy) oraz **Depth from** i **Depth** na karcie Passes są takie jak w Sinker Burn, z tymi samymi wartościami domyślnymi. Zamiast orbity karta Passes zawiera:

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Passes (przejścia) | Burn wall (wypalana ściana) | ściana +X; lub ściana -X, ściana +Y, ściana -Y |
| Passes (przejścia) | Wall moves by (przesunięcie ściany o) | 0.1 mm |
| Passes (przejścia) | Electrode undersize (zaniżenie elektrody) | 0.2 mm (na stronę) |

**Dopuszczalne przesunięcie.** Elektroda jest mniejsza od gotowego gniazda o wartość zaniżenia z każdej strony; szczelina iskrowa wykorzystuje już część tej wartości. Ściana może więc przesunąć się najwyżej o zaniżenie pomniejszone o szczelinę z warunku. Większy ruch wypaliłby materiał części i jest odrzucany z komunikatem, który go wymienia; nigdy nie jest skracany automatycznie. Wartości początkowe to wersja robocza do edycji, a nie wartości dla Twojej maszyny.

Uwagi wygenerowanego toru podają ruch i jego ścianę, Z wypalania i Z końcówki, zaniżenie, szczelinę iskrową i pozostałe dopuszczalne przesunięcie.

Side Burn oferuje też **Layer step**, **Measured wear** i **Measured over**. Stosowane jest tylko zmierzone zużycie osiowe; sam wskaźnik zużycia z warunku nie koryguje drążenia bocznego. Ruch boczny i powrót odbywają się na ostatniej skorygowanej pozycji końcówki. Zużycie boczne nie wydłuża ruchu bocznego.

## Odmowy przy drążeniu wgłębnym

Przy **Apply** lub tworzeniu – wartości liczbowe drążenia bocznego (każdy komunikat zaczyna się od "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount"; (wartość boczna nie przesuwa żadnej ściany – podaj dodatnią, skończoną wartość);
- "an electrode undersize of ... per side is not a finite, non-negative number"; (zaniżenie elektrody na stronę nie jest skończoną, nieujemną liczbą);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side"; (ruch boczny wypala materiał części – przekracza zaniżenie elektrody na stronę);
- po podaniu nazwy warunku – także odmowy dotyczące warunku i dopuszczalnego przesunięcia, wymienione poniżej w części o Generate.

Przy **Generate** – dotyczące maszyny i warunku (komunikaty drążenia bocznego zawierają "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..."; (Sinker Burn wypala na drążarce wgłębnej EDM; maszyna w tym zamocowaniu jest innego rodzaju);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (operacja Sinker Burn nie wskazuje warunku EDM – wskaż jeden z warunków maszyny; jego szczelina iskrowa wyznacza położenie elektrody) - wpisz go na karcie Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (maszyna nie ma sekcji EDM, więc nie ma też tego warunku) - dodaj do pliku maszyny sekcję `edm` z `conditions`;
- "machine ... states no EDM condition \"...\"" (maszyna nie podaje takiego warunku EDM) - tego identyfikatora nie ma w pliku maszyny;
- "machine ...: EDM condition \"...\" states no gap" (warunek EDM nie podaje szczeliny) - dodaj szczelinę do tego warunku.

Dotyczące ruchu orbitalnego (tylko Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (maszyna nie wymienia takiego ruchu orbitalnego w edm.orbits – drąż bez ruchu orbitalnego albo wybierz wzór oferowany przez maszynę);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (maszyna nie podaje maksymalnego promienia orbity – nie można względem niego sprawdzić ruchu orbitalnego);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (promień orbity przekracza maksymalny promień orbity maszyny);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (ruch orbitalny o tym promieniu niczego nie przemieszcza – podaj dodatni promień).

Dotyczące głębokości i elektrody (każdy zaczyna się od "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (przy tej głębokości nic nie zostanie wydrążone – podaj dodatnią głębokość);
- "the servo feed ... must be positive" (posuw serwo musi być dodatni);
- "the cavity floor datum (...) stands above the work top (...)" (baza dna gniazda leży powyżej góry przedmiotu obrabianego);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (głębokość sięga poza bazę dna gniazda) - drąż płycej albo obniż bazę, jeśli gniazdo rzeczywiście jest głębsze;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (głębokość sięga poza dno modelu);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (dno drążenia nie wchodzi w przedmiot obrabiany);
- "the approach plane Z ... must stand above the work top Z ..." (płaszczyzna dojścia musi leżeć powyżej góry przedmiotu obrabianego) - podnieś płaszczyznę dojścia na karcie Heights;
- Szczelina iskrowa tak duża jak głębokość drążenia: drąż głębiej albo wybierz mniejszą szczelinę, aby elektroda weszła w przedmiot obrabiany.
- Drążenie głębsze niż długość elektrody: użyj dłuższej elektrody albo drąż płycej, aby oprawka pozostała nad przedmiotem obrabianym.

Dotyczące dopuszczalnego przesunięcia ścianki przy drążeniu bocznym (każdy zaczyna się od "sinker side burn:"):

- Szczelina większa niż niedomiar elektrody: wybierz warunek, którego szczelina mieści się w niedomiarze.
- Przesunięcie większe niż niedomiar pomniejszony o szczelinę: przesuń ściankę o mniej albo użyj elektrody o większym niedomiarze.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (operacja Sinker Side Burn porusza się wzdłuż jednej osi i nie przyjmuje ruchu orbitalnego; ruch orbitalny wykonaj operacją Sinker Burn).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

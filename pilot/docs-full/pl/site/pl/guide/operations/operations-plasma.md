+++
title = "Cięcie plazmowe"
description = "Operacja Plasma Profile: szczelina cięcia, kierunek cięcia, dobiegi i wybiegi, małe otwory, wymagany stół plazmowy i postprocesor oraz najczęściej spotykane odmowy."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona jest opisem referencyjnym operacji **Plasma Profile** i **Center Punch** w grupie **Plasma** na wstążce [operacji](@/guide/operations/_index.md). Same karty i to, co wybiera kliknięcie, opisano na tamtej stronie; ogólne znaczenie odmowy opisano w sekcji [Jak czytać odmowę](@/guide/reference/refusals.md).

Długości są w mm (w dokumencie calowym w calach), posuwy w mm/min (in/min).

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

## Maszyna, narzędzie i postprocesor

**Stół plazmowy.** Plasma Profile wymaga zamocowania, w którym maszyną jest stół plazmowy, na przykład wbudowany **Tormach 1300PL**; frezarka, tokarka lub tokarko-frezarka (z napędzanymi narzędziami) są odrzucane ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Z kolei stół plazmowy nie przyjmuje operacji innego rodzaju ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Palnik.** Narzędziem jest palnik plazmowy, a jego średnica to szerokość szczeliny cięcia. Wszystko inne jest odrzucane ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); palnik nie ma podanych obrotów ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Postprocesor plazmowy.** Postprocesor **Tormach PathPilot Plasma** obsługuje stoły plazmowe i tylko je. Kontrola maszyny ocenia przesuw X/Y i posuw względem stołu oraz odrzuca słowo wrzeciona, ruch pochylony lub obrócony oraz większą liczbę narzędzi, niż mieści stół. Z to podnośnik palnika: sterowanie ustawia wysokość przebijania i wysokość przejścia, więc głębokość skrawania i przesuw Z nie są oceniane, a symulacja 3D półfabrykatu nie działa dla palnika. Przejście przelotowe oceniają zamiast tego zasady plazmowe na bramce postprocesora (poniżej).

## Plasma Profile

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Widok z góry na ruch palnika od punktu przebijania wzdłuż dobiegu i zewnętrznego profilu płyty.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile przyjmuje punkt startu i punkt wyjścia. Przebijanie następuje na początku dobiegu, który kończy się w punkcie startu. Wybieg i wyłączenie palnika następują w punkcie wyjścia. Wybór, dla którego nie da się dotrzymać zasady plazmowej, jest odrzucany, a komunikat podaje jego nazwę.

<a id="stored-torch-recipes"></a>

### Zapisane receptury palnika

Palnik plazmowy może przechowywać receptury parametrów przejścia według materiału i dokładnej grubości płyty. Każda receptura określa posuw przejścia i szerokość szczeliny cięcia. Może też zawierać wysokości przejścia, przebijania i przeniesienia łuku, opóźnienie przebijania, procent i przerwę czasową dla przeskoku nad jeziorkiem (puddle jump), natężenie prądu, napięcie łuku, zdolność przebijania oraz znacznik startu od krawędzi. Puste wartości opcjonalne oznaczają własną tabelę sterownika; żadne wartości z tabel cięcia nie są dostarczane ani wywnioskowane.

Receptury trafiają do programu przez projekt, bibliotekę narzędzi lub definicję narzędzia MCP. Edytor narzędzi je zachowuje, ale nie ma jeszcze edytora receptur. **Zapisane receptury nie ustawiają jeszcze parametrów operacji, torów narzędzia ani danych wyjściowych postprocesora.** Nadal ustawiaj jawnie operację lub tabelę sterownika.

Błędna receptura jest odrzucana, a komunikat podaje nazwę narzędzia. Grubość, szerokość szczeliny cięcia i posuw muszą być dodatnie. Powtórzone wpisy dla tego samego materiału i grubości są odrzucane. Płyta grubsza niż podana zdolność przebijania wymaga startu od krawędzi. Sam materiał nigdy nie wybiera receptury dla grubości i nie jest używana najbliższa grubość.

### Ustawienia operacji

**Zastosowanie:** wycinanie części z płaskiej płyty: jedno przejście przelotowe na każdy zarys, ze szczeliną cięcia odsuniętą na stronę odpadu, dobiegami i wybiegami po łuku, otworami wycinanymi przed konturem zewnętrznym, którego przejście uwalnia część, oraz wolniejszym przejściem z przebijaniem w środku dla małych otworów.

**Wybory:** zamknięte zarysy i otwarte ciągi do wycięcia, na karcie Geometry. Bez wyboru operacja wycina sylwetkę przelotową modelu. Zamknięty zarys jest wycinany ze szczeliną cięcia po stronie odpadu; otwarty ciąg jest wycinany po linii środkowej, bez strony szczeliny i bez dobiegów ani wybiegów.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Geometry | Kerf width (szerokość szczeliny cięcia) | Palnik: średnica palnika |
| Geometry | Compensation (korekcja) | W komputerze (tor z korekcją); lub W sterowaniu (G41/G42) |
| Geometry | Direction (kierunek) | Zewnętrzne CW, otwory CCW; lub Odwrotnie: zewnętrzne CCW, otwory CW |
| Heights (wysokości) | Clearance (wysokość bezpieczna, palnik wyłączony) | 25 nad górną powierzchnią półfabrykatu |
| Heights (wysokości) | Top of plate (góra płyty) / Bottom of plate (dół płyty) | góra modelu / dół modelu |
| Heights (wysokości) | Pierce height (wysokość przebijania) / Cut height (wysokość cięcia) | Sterownik (puste) |
| Passes (przejścia) | Small hole below (mały otwór poniżej) | 32 |
| Passes (przejścia) | Small hole feed (posuw dla małych otworów) | 65 % |
| Passes (przejścia) | Overburn (przepalenie za start) | 0 |
| Passes (przejścia) | Hold with tabs (przytrzymanie mostkami) | wyłączona |
| Lead in (dobieg) / Lead out (wybieg) | Lead-in length (długość dobiegu) / Lead-out length (długość wybiegu) | 5 / 3 |
| Feeds (posuwy) | Cut feed (posuw cięcia) / Pierce delay (opóźnienie przebijania) | AutoFS (puste: tabela materiałów sterownika) |

**Szczelina cięcia.** Tor to środek palnika: każdy ruch z zapalonym łukiem przebiega w odległości połowy szczeliny od części, po stronie odpadu. **In control** wyprowadza kontur części z G41/G42 i pozwala, aby sterowanie wykonało odsunięcie; wymaga to prostych dobiegów i wybiegów o długości co najmniej promienia szczeliny.

**Kierunek.** Domyślnie zarysy zewnętrzne są wycinane zgodnie z ruchem wskazówek zegara, a otwory przeciwnie do ruchu wskazówek zegara, dzięki czemu prostopadła krawędź po łuku plazmowym przypada na część, a skosowana na odpad. **Reversed** zamienia oba kierunki, a tor to sygnalizuje.

**Dobiegi i wybiegi.** Łuki po stronie odpadu. Dobieg lub wybieg, na który nie ma miejsca obok części, jest skracany, a tor to podaje ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Miejsce jest sprawdzane wzdłuż całego dobiegu lub wybiegu, cięciwa po cięciwie, więc cienka sąsiednia część leżąca między dwoma jego punktami nigdy nie zostanie przecięta: dobieg lub wybieg jest skracany albo, gdy żadna długość się nie mieści, odrzucany z podaniem nazwy. Ten sam test obowiązuje dla dobiegów i wybiegów przy cięciu wodą i laserem, dla dobiegu małego otworu i dla linii przebijania.

**Małe otwory.** Otwór o średnicy poniżej **Small hole below** lub poniżej 1.5x grubości płyty ma dobieg z okolic swojego środka, nie ma wybiegu (zamiast niego **Overburn** biegnie dalej za punkt startu) i jest wycinany z posuwem równym **Small hole feed** posuwu przejścia.

**Mostki.** **Hold with tabs** pozostawia nieprzecięte przerwy o wartości **Tab width**, które trzymają część w płycie, tak aby nie mogła się przechylić w górę na palnik. **Automatic tabs** rozmieszcza określoną liczbę mostków albo po jednym mostku co zadany rozstaw, równomiernie wokół każdego zarysu zewnętrznego, z dala od ostrych naroży. Przy zadanym rozstawie żadne przejście między dwoma mostkami nie jest dłuższe niż rozstaw: jeśli mostek musi zostać odsunięty od naroża, CamCraft dodaje jeszcze jeden mostek. Mostek o zadanej pozycji trzyma zarys najbliższy swojemu X, Y. Nadpisanie ustawień zarysu daje zarysowi najbliższemu swojemu punktowi własne mostki automatyczne albo żadnych. Zarys z mostkami jest wycinany odcinkami: palnik gaśnie przy każdym mostku i jest ponownie zajarzany za nim, z prostymi dobiegami i wybiegami. Mostek na małym otworze lub na zarysie z punktem startu albo wyjścia jest odrzucany z podaniem nazwy. Każdy odcinek przyjmuje długości dobiegu i wybiegu swojego zarysu, łącznie z ich nadpisaniem; styl dobiegu lub wybiegu, który przechodziłby przez mostek, jest układany prostopadle do przejścia. Przy starcie od krawędzi każdy odcinek zaczyna się osobno poza krawędzią płyty, a odcinek, do którego nie da się dojść żadnym prostym torem od krawędzi płyty, jest odrzucany z podaniem nazwy.

**Wyłączanie pojedynczego mostka automatycznego.** Wiersze mostków na karcie Passes pokazują **Suppress an automatic tab**, gdy zarys ma mostki automatyczne. Podaj punkt: mostek automatyczny, którego środek przerwy leży najbliżej tego punktu, w granicach szerokości mostka powiększonej o promień szczeliny cięcia, zostaje pominięty, a pozostałe mostki zachowują swoje miejsca. **Remove suppressed tab** usuwa ten punkt. Punkt, który nie wskazuje żadnego mostka automatycznego, dwa punkty wskazujące ten sam mostek, punkt o wartościach nieskończonych lub nieliczbowych oraz wyłączenie w operacji bez mostków automatycznych są odrzucane z podaniem nazwy. MCP `edit_operation` ustawia listę za pomocą `{"tabs": {"suppress": [[x, y]]}}`, a pusta lista ją czyści.

**Przesuwanie mostków automatycznych.** **Automatic tabs start offset** (karta Passes, widoczne, gdy zarys ma mostki automatyczne) przesuwa pierwszy mostek automatyczny każdego zarysu o tę odległość wzdłuż jego przejścia, przeciwnie do ruchu wskazówek zegara, od środka najdłuższej krawędzi zarysu. Pozostałe mostki następują z tą samą podziałką, a ich liczba się nie zmienia. Przesunięcie zawija się wokół zarysu, a każdy mostek nadal jest odsuwany od ostrego naroża lub mostka ręcznego, tak jak wcześniej. 0 (wartość domyślna) układa mostki tam, gdzie były zawsze. Wartość, która nie jest liczbą, wartość ujemna, wartość powyżej 100000 mm oraz przesunięcie bez mostków automatycznych są odrzucane z podaniem nazwy. MCP `edit_operation` ustawia je za pomocą `{"tabs": {"start_offset": 10}}`.

**Pętle narożne i nadcięcie.** Każde naroże zewnętrzne, które zmienia kierunek przejścia o zadany kąt lub więcej, może otrzymać pętlę w odpadzie, w kształcie trójkąta lub łuku: przejście biegnie prosto dalej za naroże, zawraca w odpadzie i wraca na następną krawędź, tak aby palnik nie zwalniał i nie robił przerwy czasowej na części w narożu. **Nadcięcie** prowadzi przejście każdego zamkniętego zarysu dalej za jego punkt startu; wybieg zaczyna się od końca nadcięcia. Obie funkcje ustawia się przez MCP (`corner_loops` z `min_angle`, `size` i `shape` oraz `overcut` w mm); karta Passes ich nie pokazuje. Każda pętla jest sprawdzana względem części i jej sąsiadów powiększonych o promień szczeliny cięcia. Pętla, na którą nie ma miejsca, jest skracana (łącznie cztery próby, najpierw podany rozmiar), a uwagi do toru to podają; jeśli żadna próba się nie mieści, operacja jest odrzucana z podaniem nazwy. Uwaga do toru podaje największy zasięg ułożonych pętli: sprawdź go względem krawędzi płyty i docisków. Obie funkcje są odrzucane przy korekcji **In control**. Zarys z mostkami nie otrzymuje pętli ani nadcięcia, a mały otwór nie otrzymuje pętli (mały otwór zachowuje **Overburn**). Punkt wyjścia w cięciu plazmowym musi leżeć na końcu nadcięcia lub za nim.

**Reguły toru i punkty akcji.** Wiersze na karcie Passes i karcie Lead in / Lead out pokazują i pozwalają edytować reguły zmieniające posuw wzdłuż przejścia. Każda reguła to wiersz z przełącznikiem; jej wiersze są widoczne tylko wtedy, gdy jest włączona, a współczynnik posuwu jest pokazywany jako procent posuwu przejścia.

- **Lock THC on small holes** blokuje sterowanie wysokością palnika na małych otworach.
- **Corner rule:** narożnik o kącie poniżej **Corner under angle** jest cięty z posuwem **Corner feed**, od odległości **Corner before** przed narożnikiem do odległości **Corner after** za nim, z opcjonalną blokadą **Corner THC lock**. **Corner dwell** (domyślnie wyłączone) zatrzymuje zapalony palnik w każdym takim narożniku na przerwę czasową **Corner dwell time**, od 0.001 do 60 s. Postprocesor plazmy Tormach PathPilot zapisuje tam `G4 P<seconds>`; postprocesor, który nie potrafi zapisać przerwy czasowej, odrzuca ją i podaje jej nazwę. Przerwy czasowej w narożniku nie można łączyć z pętlami narożnymi.
- **Cut end rule:** ostatni odcinek przejścia o długości **Cut end distance** jest wykonywany z posuwem **Cut end feed**, z opcjonalną blokadą.
- **Lead-in rule** (karta Lead in / Lead out): dobieg jest wykonywany z **Lead-in feed**, z opcjonalną blokadą.
- **Action points:** **Add action point** podaje punkt (X, Y), długość, współczynnik posuwu, blokadę THC i opcjonalną nazwę sygnału (A-Z, 0-9, `_`). Punkt działa na odcinek przejścia najbliższy jego położeniu, na swojej długości. Przechowywanych jest najwyżej 256 punktów; **Remove action point** usuwa jeden.

Reguły wymagają korekcji szczeliny cięcia liczonej przez komputer, a nie G41/G42. Apply zatwierdza je jako jedną edycję, którą można cofnąć.

**Wysokości i posuwy.** Jedno przejście na wylot przy wierzchu płyty; nie ma kroków w głębokości. Puste pola wysokości, posuwu i opóźnienia przebijania pozostawia się sterownikowi (AutoFS); podana wartość musi być dodatnia ("a stated feed must be positive - leave it blank for the controller's" (podany posuw musi być dodatni - pozostaw pole puste, aby użyć posuwu sterownika)).

**Prawa plazmy.** Generowanie odrzuca każdy ruch z zapalonym palnikiem, którego szczelina cięcia sięgnęłaby części, oraz każdą krawędź, do której szczelina nigdy nie może dotrzeć. Na bramce postprocesora błędna kolejność przejść i skrzyżowanie przejść powodują odmowę; skrzyżowanie ze szczeliną i przechylenie odciętego elementu dają ostrzeżenie, wymienione w wierszu:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (zarys: ruch wprowadziłby szczelinę cięcia w część w pobliżu X... Y... - odrzucono);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (zarys: palnik nigdy nie zbliża się na szerokość szczeliny do krawędzi części w pobliżu X... Y... - rowek, wcięcie lub rowek wpustowy węższy niż szczelina cięcia zostaje przez korekcję pominięty, a nie wycięty; poszerz go ponad szerokość szczeliny lub użyj węższej szczeliny);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (kolejność przejść: zarys jest cięty po zarysie, który go obejmuje - otwór po swoim konturze zewnętrznym (lub wyspa po swoim otworze) wcina się w część już uwolnioną);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (skrzyżowanie przejść: przejście jednego zarysu przecina przejście drugiego - szczelina cięcia biegnie przez część już wyciętą);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (skrzyżowanie ze szczeliną: zarys zbliża się na szerokość szczeliny do przejścia innego zarysu - sterowanie wysokością palnika może spowodować zapadnięcie palnika w otwartą szczelinę).

Te dwa ostrzeżenia nie wstrzymują postprocesora. Verify wymienia każde z nich jako znalezisko rodzaju `plasma_kerf_crossing` lub `plasma_tip_up`, z `blocks_post: false`. Ten sam tekst znajduje się w ostrzeżeniach operacji. Przeczytaj je przed postprocesowaniem: czysty wynik weryfikacji nie oznacza, że nie ma ostrzeżeń plazmy.

**Częste odmowy:** "plasma profile: no contour to cut" (profil plazmowy: brak zarysu do cięcia); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (wybrany zarys przecina sam siebie - tor przejścia nie może przecinać własnej szczeliny cięcia); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (wybrany zarys nie ma pola powierzchni (pierścień o zerowej długości lub współliniowy) - nie ma czego obcinać dookoła); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (korekcja w sterowaniu wymaga prostego dobiegu o długości co najmniej promienia szczeliny cięcia - sterowanie buduje na nim korekcję; podawana jest też długość dobiegu); "the clearance plane (...) must stand above the cut plane (...)" (płaszczyzna odstępu bezpieczeństwa musi leżeć powyżej płaszczyzny przejścia); "plasma profile: the plate's bottom (...) stands above its top (...)" (profil plazmowy: spód płyty leży powyżej jej wierzchu).

## Center Punch

<!-- catalog:examples:start -->
**Przykłady**

Brak jeszcze przykładu w katalogu.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Widok z góry na głowicę w środku każdego małego okręgu, z jednym znakiem w każdym środku i bez znaku w dużym okręgu.](../../../operation-paths.svg#CenterPunch)

Center Punch znaczy środek każdego otworu, który jest zbyt mały na czyste przebijanie. Wiertło obrabia później oznaczone miejsce. Ta operacja niczego nie tnie.

- **Geometry.** Wybierz okręgi lub użyj modelu: kandydatem jest każdy zamknięty okrąg konturu modelu. **Minimum diameter** i **Maximum diameter** wyznaczają przedział. Okrąg o średnicy z tego przedziału otrzymuje jeden znak w swoim środku. Pozostałe okręgi i inne zarysy nie otrzymują znaku. Jeśli żaden okrąg nie mieści się w przedziale, operacja zostaje odrzucona, a komunikat podaje jej nazwę.
- **Dwell.** Czas przerwy czasowej dla każdego znaku, od 0.001 s do 60 s.
- **Mark with.** **Torch** zapala palnik na czas przerwy czasowej: postprocesor zapisuje `M200`, `M209 P<dwell>`, `G15`, `G16` i `M205`, bez ruchu tnącego. **Marking head** używa drugiej głowicy maszyny. Tę głowicę określa plik maszyny (zobacz [Maszyny](../../check-and-post/machines/)). Postprocesor wysyła palnik do położenia znaku pomniejszonego o korekcję głowicy i zapisuje kod włączenia głowicy, `G4 P<dwell>` oraz jej kod wyłączenia. Palnik się nie zapala.

Umieść Center Punch przed przejściami jego zamocowania. Program jest generowany w kolejności drzewa. Center Punch umieszczony po Plasma Profile (profil plazmowy) zostaje odrzucony na bramce postprocesora, a komunikat podaje jego nazwę: przejście uwolniło już część, więc późniejsze znakowanie nie jest bezpieczne.

Kontrola maszyny ocenia, dokąd palnik przemieszcza się dla każdego znaku, z uwzględnieniem korekcji głowicy. Znak, który wyprowadza palnik poza przesuw osi X lub Y, zostaje odrzucony, a komunikat podaje nazwę. Głowica znakująca, której nie określa plik maszyny, również zostaje odrzucona z podaniem nazwy.

Zamocowania dla cięcia wodą i laserem nie mają jeszcze tej operacji.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

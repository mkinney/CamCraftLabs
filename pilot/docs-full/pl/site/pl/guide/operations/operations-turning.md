+++
title = "Operacje toczenia"
description = "Po jednym rozdziale na każdy rodzaj toczenia: do czego służy, jego najważniejsze ustawienia i wartości domyślne, narzędzie, którego wymaga, oraz odmowy, które można napotkać najczęściej."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Ta strona opisuje rodzaje operacji z grupy **Turning** na wstążce [operacji](@/guide/operations/_index.md): Facing, Profile Rough, Profile Finish, Groove Rough, Groove Finish, Part, Threading, Chamfer, Taper, Multi-Pass, Form i Bore. Wstążka pokazuje je w dokumencie tokarki lub mill-turn (z narzędziami napędzanymi). Same karty opisano na tamtej stronie; co ogólnie oznacza odmowa, wyjaśnia [Jak czytać odmowę](@/guide/reference/refusals.md).

> **Dwa znaczenia terminu „mill-turn”.**
>
> - **Mill-turn (z narzędziami napędzanymi)**: tokarka lub wielozadaniowe centrum do toczenia, które również frezuje narzędziami napędzanymi w głowicy rewolwerowej, zwykle z osią C, a czasem z osią Y. Jest to rodzaj maszyny, który CamCraft nazywa **Mill-turn**: wbudowany plik `millturn.mch` (Multitasking 5-axis) oraz karta **Mill-turning** na wstążce.
> - **Toczenie na frezarce**: frezarka używana jako tokarka. Część obraca się we wrzecionie frezarki, noże tokarskie stoją na stole, a każde narzędzie ma własne przesunięcie punktu zerowego. Ten tryb zamocowania jest dostępny przez MCP, zgodnie z badaniami z #2580. Pozwala na toczenie i wiercenie (Drill) w osi, ale odmawia frezowania i wiercenia otworów poprzecznych. Pełny przebieg pracy w interfejsie i postprocesowaniu nie jest jeszcze dostępny.
>
> W tym przewodniku „mill-turn” zawsze oznacza rodzaj z napędzanymi narzędziami.

Długości są podane w mm (w calach w dokumencie calowym), a posuwy w mm/min (in/min). Poniższe wartości domyślne to te, z którymi zaczyna nowo utworzona operacja: posuw 1200, posuw zagłębiania 300, odstęp bezpieczeństwa 25 nad górą półfabrykatu, górna wysokość części Top of Part Z na górze modelu, dolna wysokość (Bottom of Part Z lub płaszczyzna Parting Plane Z) na dole modelu oraz tolerancja 0.05. Wyjątkiem jest toczenie czołowe: zaczyna się na górze półfabrykatu i toczy czoło w dół do góry modelu. Operacja, której zmieniono rodzaj, zachowuje liczby, które miała wcześniej.

Kolor niebieski pokazuje ruch w operacji; przerywany pomarańczowy pokazuje dojście i powrót; szary pokazuje przedmiot obrabiany. Te schematy nie są wygenerowanymi torami NC i nie mają skali.

## Cechy wspólne wszystkich rodzajów toczenia

**Punkty startu i wyjścia.** Dany rodzaj toczenia pracuje na modelu obróconym wokół jego osi: jego ograniczeniem jest własna sylwetka toczonego profilu, odczytana między dwiema wysokościami, a ustawienia granicy nie mają zastosowania. Każdy rodzaj oprócz gwintowania przyjmuje na karcie Geometry **Start point** i **Exit point**, każdy jako punkt w płaszczyźnie tokarki (Z, X) (MCP: `picks`, gdzie każde wskazanie podaje swoje `z`, a promień jest odczytywany wokół osi toczenia). Pierwsze przejście zaczyna się w punkcie startu, a ostatnie kończy się w punkcie wyjścia. Jeśli nie podano punktu, tor jest taki sam jak wcześniej. Gwintowanie zachowuje własną regułę startu. Punkt, którego nie można użyć, jest odrzucany z komunikatem wymieniającym operację i ten punkt:

- Operacje Facing, Profile Rough, Profile Finish, Chamfer, Taper i Multi-Pass (rodzaje z płytką o zaokrąglonym wierzchołku): punkt musi leżeć w wolnej przestrzeni, poza materiałem, szybki ruch do niego i od niego nie może przecinać pręta, a posuw między punktem a przejściem musi utrzymywać wierzchołek poza częścią. Niemożliwy punkt jest odrzucany z komunikatem, który go wymienia.
- Groove Rough i Groove Finish: reguła ostrza sprawdza szerokość ostrza, a nie jeden okrąg. Odrzucane są: punkt wewnątrz promienia pręta lub przed swobodnym końcem pręta o połowę szerokości ostrza, szybki ruch przecinający pręt, posuw, którego pas dotyka części powiększonej o naddatek (tak że bok ostrza przeszedłby przez ściankę rowka), posuw, który nie biegnie wzdłuż długości ostrza, oraz punkt na torze ostrza zawierającym łuk.
- Odcinanie zachowuje środek szczeliny cięcia, obie boczne powierzchnie ostrza i wybrany kawałek; końcowe sprawdzenie szczeliny obejmuje cały tor. Toczenie kształtowe zachowuje profil wypukłości i radialne przejście w każdym wgłębieniu, a zmiana w Z odbywa się poza materiałem, na wybranym promieniu. Wytaczanie przyjmuje promień na radialnym dojściu lub wycofaniu między wyśrodkowanym wierzchołkiem a ścianką oraz, na promieniu wyśrodkowanego wierzchołka, Z na drodze osiowej. Wytaczanie sprawdza wierzchołek, głowicę i chwyt względem części, surowego półfabrykatu i wykonanych już przejść i odrzuca drogę ukośną, której bezpieczeństwa nie potrafi wykazać. Sprawdzenie pełnej płytki obejmuje nieruchome uchwyty obróbkowe i wirujące szczęki, a postprocesowanie powtarza je dla bieżącego położenia uchwytu. Wskazanie obok lokalnego uskoku może zostać odrzucone, ponieważ obwiednia odstępu bezpieczeństwa dla rodzajów zewnętrznych jest zachowawcza.

**Narzędzie.** Każdy rodzaj sprawdza rodzaj swojego narzędzia: Facing, Profile Rough, Profile Finish, Chamfer, Taper i Multi-Pass wymagają płytki tokarskiej; Groove Rough, Groove Finish i Part – ostrza do rowków; Threading – płytki do gwintów; Form – noża kształtowego; Bore – wytaczadła. Niewłaściwe narzędzie jest odrzucane z komunikatem, który wymienia je z nazwy ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). Promień wierzchołka płytki, szerokość ostrza, szerokość płytki do gwintów i kąt zarysu gwintu oraz szerokość pasa i promień wypukłości noża kształtowego ustawia się w narzędziu, a nie w operacji.

**Oś wrzeciona.** W programie tokarki każda średnica jest programowana wokół globalnej osi Z poprzez przesunięcie punktu zerowego. Część, której oś jest odchylona od globalnej osi Z lub odsunięta od początku układu o więcej, niż postprocesor potrafi zapisać, jest odrzucana przed generowaniem i ponownie w postprocesorze: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Prędkość skrawania i posuw na obrót.** Płytka tokarska, ostrze do rowków, nóż kształtowy lub wytaczadło mogą mieć na stronie narzędzia podane dane toczenia: **Surface speed** (m/min, ft/min w dokumencie calowym), **Feed per rev** (mm/rev) oraz własne **Max rpm**. Gdy są podane, każdy rodzaj toczenia oprócz gwintowania jest postprocesowany ze stałą prędkością skrawania (G96); bez nich w programie zapisywane są obroty narzędzia (G97). Gwintowanie zawsze odbywa się ze stałymi obrotami: wymaga tego przejście zsynchronizowane. Podpowiedź na karcie Feeds odczytuje średnicę obrotu półfabrykatu; po zastosowaniu ustawia posuwy w mm/min, które są postprocesowane jako posuw na obrót z tabeli.

**Górny limit obrotów.** Zamocowanie może określać znamionowe maksymalne obroty swojego uchwytu lub tulei zaciskowej (wiersz mocowania przedmiotu na stronie Setups). Stała prędkość skrawania jest ograniczana do najniższego z limitów: maszyny, narzędzia i tego właśnie limitu. Fragment ze stałymi obrotami powyżej tego limitu postprocesor odrzuca, nigdy nie obniża ich po cichu: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (operacja obraca przedmiot z obrotami przekraczającymi maksimum mocowania w tym zamocowaniu; należy zmniejszyć obroty narzędzia lub podać rzeczywiste dopuszczalne obroty uchwytu).

**Oprawka.** Korpus narzędzia zamocowanego na tokarce jest przy każdym ruchu sprawdzany względem półfabrykatu w jego stanie z danej chwili; materiału może dotykać tylko strefa skrawająca.

**Nie na wrzecionie przedmiotu.** Postprocesor tokarski obraca przedmiot dla rodzajów operacji toczenia oraz dla operacji Drill na osi wrzeciona. Rodzaj operacji frezowania wysłany do postprocesora tokarskiego jest odrzucany ("a <kind> operation would be posted on the work spindle
- ..."), chyba że jej tor określa kąt C: jest to wtedy praca narzędziem napędzanym, w której narzędzie się obraca, a przedmiot jest trzymany w osi C.

## Facing (toczenie czołowe)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Widok z boku radialnych przejść toczenia czołowego na końcu obracającego się pręta.](../../../operation-paths.svg#Facing)

**Zastosowanie:** toczenie czołowe końca pręta prostopadle do osi, z wcinaniem krok po kroku od góry części do płaszczyzny toczenia czołowego. Należy je wybrać, aby oczyścić koniec przed obróbką profilu; rodzaj operacji profilowej toczy wzdłuż pręta, a nie w poprzek jego końca.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Facing Plane Z (płaszczyzna toczenia czołowego Z) | 25 nad górą półfabrykatu / góra półfabrykatu / góra modelu |
| Heights (wysokości) | Stepdown (głębokość skrawania, osiowy dosuw na stopień) | 0.5 |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Głębokość skrawania musi być mniejsza niż dwukrotność promienia naroża płytki, w przeciwnym razie między stopniami pozostanie grzbiet.

**Typowe odmowy:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (głębokość skrawania przekracza zasięg naroża; należy ją zmniejszyć); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (toczenie czołowe wymaga łuku, nie linii; taki promień naroża to punkt matematyczny, a punktem nie można toczyć czoła); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nie ma czego planować: płaszczyzna toczenia czołowego leży na wysokości góry części i jej półfabrykatu lub powyżej); "the facing ladder would run ... stations - the stepdown is far too fine ..." (drabinka toczenia czołowego miałaby zbyt wiele pozycji; głębokość skrawania jest o wiele za mała).

## Profile Rough (obróbka zgrubna profilu)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Widok z boku kolejnych przejść obróbki zgrubnej na zewnątrz toczonego profilu.](../../../operation-paths.svg#ProfileRough)

**Zastosowanie:** obróbka zgrubna profilu zewnętrznego po drabince radialnych stopni, z pozostawieniem warstwy na przejście wykańczające. Należy ją wybrać przed operacją Profile Finish; operację Multi-Pass należy wybrać, gdy obróbka zgrubna i obróbka wykańczająca mają być wykonane w jednej operacji.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Heights (wysokości) | Stepdown (głębokość skrawania, radialna warstwa na stopień) | 0.5 |
| Heights (wysokości) | Stock to leave (naddatek na wykończenie) | 0.25 |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Narzędzie zagłębia się na jednym końcu okna i wysuwa się na drugim.

Operacja Profile Rough przyjmuje część obrotową ze stożkiem i odsadzeniami pod kątem prostym. Generowanie, które odrzucało taki model, ponieważ jego normalne nie miały wspólnej osi obrotu, teraz ponownie dopasowuje wspólny punkt normalnych faset w zwykłej tolerancji odległości i używa nowego dopasowania tylko wtedy, gdy każdy pierwotny styk mieści się w tej tolerancji. Kontrole przylegania i kontrole odmowy zachowują swoje limity, a część z dużym występem poza osią jest nadal odrzucana z komunikatem, który ją wymienia.

**Typowe odmowy:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (głębokość skrawania przekracza zasięg naroża; należy ją zmniejszyć); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (taki naddatek oznaczałby materiał do usunięcia, a sam profil należy do przejścia wykańczającego); "nothing to turn - the height window holds no length of the bar" (nie ma czego toczyć: okno wysokości nie obejmuje żadnej długości pręta); "the roughing ladder holds no rung" (drabinka obróbki zgrubnej nie ma żadnego stopnia); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (drabinka obróbki zgrubnej miałaby zbyt wiele radialnych stopni; głębokość skrawania jest o wiele za mała).

## Profile Finish (obróbka wykańczająca profilu)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Widok z boku jednego przejścia obróbki wykańczającej wzdłuż toczonego profilu.](../../../operation-paths.svg#ProfileFinish)

**Zastosowanie:** jeden przejazd naroża płytki wzdłuż gotowego profilu. Należy ją wybrać po operacji Profile Rough (lub po półfabrykacie, którego kształt jest już bliski gotowemu).

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Nie ma tu głębokości skrawania: całym wzorem ruchu jest jeden przejazd.

**Typowe odmowy:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (profilowanie wymaga łuku, nie linii; taki promień naroża to punkt matematyczny, a punkt nie może prowadzić się po profilu); "nothing to turn - the height window holds no length of the bar" (nie ma czego toczyć: okno wysokości nie obejmuje żadnej długości pręta); "the turned profile has nothing to ride" (toczony profil nie ma po czym prowadzić narzędzia).

## Groove Rough (obróbka zgrubna rowka)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Widok z boku kolejnych zagłębień noża do rowków w poprzek rowka.](../../../operation-paths.svg#GrooveRough)

**Zastosowanie:** wcinanie rowka nożem do rowków, zagłębienie po zagłębieniu, z pozostawieniem warstwy na ściankach i dnie. Należy ją wybrać zamiast operacji Profile Rough tam, gdzie profil ma podcięcie (rowek, do którego płytka z narożem nie może dotrzeć); do wykończenia służy operacja Groove Finish.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Heights (wysokości) | Stepdown (głębokość skrawania) | 0.5 |
| Heights (wysokości) | Stock to leave (naddatek na wykończenie) | 0.25 |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Plunge feed (posuw zagłębiania) | 300 |

Szerokość noża to szerokość szczeliny cięcia: rowek powstaje z przejść, których środki są rozłożone w poprzek okna.

**Typowe odmowy:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (okno jest węższe niż nóż: rowek nie zmieści się w żądanym miejscu); "a blade of width ... cuts no band ..." (nóż o takiej szerokości nie wycina żadnego pasa); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (taki naddatek oznaczałby materiał do usunięcia: dno jest dnem, ujemny naddatek nie istnieje); "grooving needs a positive stepdown" (rowkowanie wymaga dodatniej głębokości skrawania); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (rozkład środków wymagałby zbyt wielu przejść; nóż jest o wiele za wąski dla tego okna).

## Groove Finish (obróbka wykańczająca rowka)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Widok z boku zagłębień noża do gotowego dna rowka.](../../../operation-paths.svg#GrooveFinish)

**Zastosowanie:** jedno zagłębienie na każdą pozycję środka do dna rowka, bez naddatku. Należy ją wybrać po operacji Groove Rough.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Plunge feed (posuw zagłębiania) | 300 |

**Typowe odmowy:** odmowy dotyczące okna i noża z operacji Groove Rough oraz "nothing to groove - the height window holds no length of the bar" (nie ma gdzie wykonać rowka: okno wysokości nie obejmuje żadnej długości pręta).

## Part (odcinanie)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Widok z boku jednego radialnego toru odcinania w kierunku osi wrzeciona.](../../../operation-paths.svg#Part)

**Zastosowanie:** odcięcie gotowej części od pręta nożem do rowków, w płaszczyźnie odcięcia. Drabinka schodzi przez całą wysokość pręta, a ostatni stopień doprowadza wierzchołek ostrza do osi. Tę operację należy wybrać jako ostatnią.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Parting Plane Z (płaszczyzna odcięcia Z) | 25 nad górą półfabrykatu / dół modelu |
| Heights (wysokości) | Stepdown (głębokość skrawania, radialny dosuw na stopień) | 0.5 |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Passes (przejścia) | The part is (częścią gotową jest) | Odcięty kawałek |
| Passes (przejścia) | Back stock (naddatek z tyłu) | 0 |
| Feeds (posuwy) | Plunge feed (posuw zagłębiania) | 300 |
| Bar feeder (podajnik prętów) | Load bar before the cut (załadowanie pręta przed przejściem) / Bar advance (wysuw pręta) | wył. / Zderzak podajnika |
| Bar feeder (podajnik prętów) | Unload part after the cut (rozładunek części po przejściu) / Transfer to sub-spindle (przekazanie na wrzeciono przechwytujące) | wył. / wył. |
| Bar feeder (podajnik prętów) | Probe budget (budżet sondy impulsowej) | Wył. |

**The part is** określa, który kawałek jest gotową częścią. **Cut-off piece** zachowuje kawałek odcięty od wolnego końca. **Chuck piece** zachowuje kawałek w uchwycie i odcina krótki odpad od wolnego końca. Cała szczelina cięcia pozostaje po odpadowej stronie płaszczyzny odcięcia.

**Back stock** odsuwa całą szczelinę cięcia od płaszczyzny odcięcia. Część zachowuje tyle materiału na swojej powierzchni czołowej na późniejsze przejście toczenia czołowego. Wartość zero ustawia boczną powierzchnię noża na tej płaszczyźnie.

Karta podajnika prętów nie kształtuje żadnego toru narzędzia: określa, jakie sygnały wygenerowany program wysyła w związku z przejściem odcinającym. **Transfer to sub-spindle** jest odrzucane na bramce programu dla maszyny, która nie deklaruje drugiego wrzeciona. **Probe budget** dodaje do programu pomiar gotowej części i wstrzymuje postprocesor, gdy materiał wystaje ponad model o więcej niż ta wartość.

**Typowe odmowy:** "nothing to part - the parting plane stands off the end of the bar" (nie ma czego odcinać: płaszczyzna odcięcia leży poza końcem pręta); "nothing to part - the parting plane stands in the air past the bar's top" (nie ma czego odcinać: płaszczyzna odcięcia leży w pustej przestrzeni powyżej góry pręta); "parting needs a positive stepdown" (odcinanie części wymaga dodatniej głębokości skrawania).

## Threading (gwintowanie)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Widok zsynchronizowanych śrubowych przejść gwintowania na obracającym się pręcie.](../../../operation-paths.svg#Threading)

**Zastosowanie:** toczenie jednoostrzowe zamodelowanego gwintu (obrotowy przekrój w kształcie V) płytką do gwintów, w przejściach o rosnącej głębokości. Każde przejście biegnie w kierunku uchwytu.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Passes (przejścia) | Pitch (skok gwintu) | 2 |
| Passes (przejścia) | Depth (głębokość) | 1.08 |
| Passes (przejścia) | Infeed (dosuw) | 0.4 |
| Passes (przejścia) | Hand (kierunek gwintu) | Prawy |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Kąt zarysu V wynika z narzędzia (z jego kąta profilu), a nie z operacji. Gwint prawy jest zapisywany w programie z M03, a lewy z M04, z płytką zamocowaną do obrotów w przeciwnym kierunku. Gwintowanie zapisuje w programie stałe obroty (G97).

**Repeat each depth**, domyślnie wyłączone na karcie Passes, powtarza każde przejście obróbki zgrubnej na tej samej głębokości, przy tym samym boku zarysu i w tej samej fazie linii śrubowej. Nie powtarza przejść obróbki wykańczającej ani przejść wygładzających na dnie gwintu. Wyjście G32/G33 zawiera te powtórzone przejścia; cykle G76 w Fanuc i Tormach PathPilot odrzucają tę opcję, ponieważ wykonują każdą głębokość zgrubną tylko raz.

Przy opcji postprocesora Fanuc **G76** naddatek na wykończenie i liczba przejść wygładzających opisują zweryfikowane przejścia. Domyślny gwint metryczny zapisuje teraz `R0.4` zamiast `R0`, aby uniknąć dodatkowego przejścia na pełnej głębokości. G32 pozostaje wyjściem domyślnym. G76 odrzuca dosuw naprzemienny, gwint jednoprzejściowy oraz podwojony kąt boku inny niż 0, 29, 30, 55, 60 lub 80 stopni. Odrzuca także rozkład przejść z zaokrąglonymi wartościami słów programu, który nie może dać zweryfikowanej liczby przejść. Są to kontrole programowe; zachowanie cyklu G76 z dosuwem po boku w Fanuc nadal wymaga próby na sterowaniu. Przed obróbką należy przeczytać program i potwierdzić działanie cyklu w sterowaniu.

Jądro gwintowania odrzuca skok gwintu, głębokość lub dosuw, które nie są skończone i dodatnie, a także posuw lub posuw zagłębiania, który nie jest skończony, wymieniając w komunikacie nazwę tej wartości. Nie zapisuje dla nich żadnych ruchów.

**Częste odmowy:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nie ma czego gwintować – w oknie nie ma żadnego dna bruzdy leżącego ... poniżej powierzchni pręta: gwintowanie nacina ZAMODELOWANY gwint); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (płytka o szerokości ... nie mieści się w skoku gwintu ... – ostrze V jest szersze niż rowek, który ma naciąć); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (gwint o głębokości ... na pręcie o promieniu wierzchołków ... wychodzi poza oś); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (gwint o głębokości ... mieszczącej się w jego własnej tolerancji nie ma dna bruzdy, które można odróżnić od wierzchołka – pogłęb gwint albo zacieśnij tolerancję); "the bar's axis stands ... degrees off the spindle ..." (oś pręta jest odchylona o ... stopni od wrzeciona); "the thread would run more than ... turns ..." (gwint miałby więcej niż ... zwojów); "threading needs a positive pitch" (gwintowanie wymaga dodatniego skoku gwintu) (albo głębokości lub dosuwu).

## Chamfer (fazowanie)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Widok z boku przejścia toczenia: fazowanie w poprzek zamodelowanej fazy.](../../../operation-paths.svg#Chamfering)

**Zastosowanie:** fazowanie płytką tokarską, prowadzoną pod podanym kątem po fazie, którą model już ma. Wybierz tę operację zamiast Profile Finish, aby osobno obrobić jeden zamodelowany stożek w wąskim oknie.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Passes (przejścia) | Angle from cylinder (kąt od walca) | 45° |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

**Częste odmowy:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (model nie jest w tym oknie fazą pod kątem ... stopni – jego powierzchnia odbiega o ... od zadanego stożka w położeniu ...; zamodeluj powierzchnię fazy albo zawęź okno do niej); "a chamfer of ... degrees is a face - facing is its own kind" (fazowanie pod kątem ... stopni to powierzchnia czołowa – toczenie czołowe to osobny rodzaj operacji); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (fazowanie pod kątem ... stopni to walec – ten rodzaj operacji obsługuje tylko stożek).

## Taper (stożek)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Widok z boku przejścia toczenia wzdłuż zamodelowanego stożka.](../../../operation-paths.svg#TaperTurning)

**Zastosowanie:** prowadzenie płytki tokarskiej po zamodelowanym stożku między dwiema podanymi średnicami.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Passes (przejścia) | Bottom Diameter (średnica dolna) / Top Diameter (średnica górna) | 20 / 16 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Średnice to obietnica, której model musi dotrzymać w granicach tolerancji.

**Częste odmowy:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (model nie jest zadanym stożkiem – jego powierzchnia odbiega o ... od linii stożka w położeniu ...; obrób zgrubnie pręt w jej pobliżu albo wprowadź profil stożka do modelu); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (średnica ... to nie wymiar – końce stożka leżą na osi lub ...); "a taper that stands on the axis at both ends is a line, not a part ..." (stożek, którego oba końce leżą na osi, to linia, a nie część).

## Multi-Pass (wiele przejść)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Widok z boku przejść obróbki zgrubnej i obróbki wykańczającej wzdłuż toczonego profilu.](../../../operation-paths.svg#MultiPassTurning)

**Zastosowanie:** obróbka zgrubna i obróbka wykańczająca profilu zewnętrznego w jednej operacji: najpierw drabinka przejść Profile Rough, a potem przejścia wykańczające, które dzielą między siebie pozostawiony naddatek. Wybierz tę operację zamiast pary Profile Rough i Profile Finish, gdy jedno narzędzie wykonuje obie obróbki.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Passes (przejścia) | Stepdown (głębokość skrawania) | 0.5 |
| Passes (przejścia) | Stock to leave (naddatek na wykończenie) | 0.25 |
| Passes (przejścia) | Finishing passes (przejścia obróbki wykańczającej) | 3 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

**Częste odmowy:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (toczenie wieloprzejściowe bez przejścia obróbki wykańczającej pozostawia materiał półfabrykatu – profil należy do obróbki wykańczającej); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (tyle przejść obróbki wykańczającej to sekwencja polerowania, a nie program toczenia – ten rodzaj operacji ogranicza drabinki do najwyżej sześćdziesięciu czterech przejść); odmowy Profile Rough dotyczące głębokości skrawania i naddatku na wykończenie.

## Form (kształtowanie)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Widok z boku noża kształtowego (narzędzia) wcinającego się w zakrzywiony rowek.](../../../operation-paths.svg#FormTurning)

**Zastosowanie:** wcinanie zamodelowanego kształtu (obrotowego rowka z zakrzywionym dnem) nożem kształtowym, którego szlifowana korona ostrza odpowiada temu kształtowi. Wybierz tę operację zamiast Groove Rough, gdy dno jest łukiem, który ma ten nóż.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Nie ustawia się żadnej głębokości: określa ją model, a korona ostrza wynika z narzędzia.

**Częste odmowy:** "nothing to form - no surface stands ... down from the bar in this window ..." (nie ma czego kształtować – w tym oknie żadna powierzchnia nie leży ... poniżej powierzchni pręta); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (korona o promieniu ... to w ogóle nie łuk – płaskie dno to praca dla szerokiego ostrza); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (pas o szerokości ... wyszlifowano poza zasięg jego własnej korony ... – zeszlifuj węższy pas albo płytszą koronę); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (okno zawiera tyle powierzchni kształtowych: ... – to więcej, niż to jądro zaprogramuje w jednej operacji; podziel okno); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (korona pasująca do zagłębienia w położeniu ... leży na osi lub przez nią przechodzi – to otwór, a otwory wykonuje się wytaczaniem).

## Bore (wytaczanie)

<!-- catalog:examples:start -->
**Przykłady**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Widok z boku wytaczadła prowadzonego wzdłuż ścianki istniejącego otworu.](../../../operation-paths.svg#BoringTurning)

**Zastosowanie:** toczenie wewnętrznej ścianki otworu, który część już ma, wytaczadłem prowadzonym wierzchołkiem po ściance. Wybierz tę operację dla średnicy wewnętrznej, którą ma model; jeżeli model jest pełny w osi, operacja odmawia, ponieważ wytaczanie nie wierci.

| Karta | Ustawienie | Domyślnie |
|---|---|---|
| Heights (wysokości) | Clearance Z (bezpieczna wysokość Z) / Top of Part Z (góra części Z) / Bottom of Part Z (dół części Z) | 25 nad górą półfabrykatu / góra modelu / dół modelu |
| Passes (przejścia) | Tolerance (tolerancja) | 0.05 |
| Feeds (posuwy) | Feed (posuw) / Plunge feed (posuw zagłębiania) | 1200 / 300 |

Wymiar, który utrzymuje otwór, wynika z promienia wierzchołka wytaczadła, ustawionego w narzędziu.

**Częste odmowy:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nie ma czego poddać wytaczaniu – w oknie nie ma otwartej pustej przestrzeni otworu: w położeniu ... w osi jest pełny metal, a ta operacja nie obiecuje wiercenia); "the window's bottom stands within the nose's reach of the hole's floor ..." (dół okna leży w zasięgu wierzchołka od dna otworu); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (góra okna leży w zasięgu wierzchołka od górnej powierzchni wewnętrznej – obniż górne Z do wartości nie większej niż ...); "nothing to bore - the window holds no wall off the axis" (nie ma czego poddać wytaczaniu – okno nie zawiera żadnej ścianki oddalonej od osi).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

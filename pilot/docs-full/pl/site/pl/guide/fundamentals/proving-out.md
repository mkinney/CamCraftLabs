+++
title = "Uruchamianie próbne programu"
description = "Symulacja, weryfikacja i znaczenie jej odmów, przebieg próbny na sucho, praca blok po bloku i kontrola pierwszej sztuki."
weight = 7
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

Program to twierdzenie, że tor jest bezpieczny i usuwa właściwy materiał. Sprawdź go etapami, z których każdy jest tańszy niż kolizja:

1. **Simulate** obróbkę półfabrykatu i porównaj wynik z modelem.
2. **Przebieg próbny na sucho** na maszynie z wyłączonym wrzecionem i narzędziem znacznie powyżej części (na przykład z podniesioną korekcją Z), z obserwacją całego toru, czy nie dzieje się nic nieoczekiwanego.
3. **Blok po bloku** przy pierwszych przejściach: po jednym wierszu, ze zmniejszoną korektą posuwu i posuwu szybkiego, z ręką na przycisku stop, obserwując pozostałą drogę do przebycia.
4. **Pierwsza sztuka.** Obrób jedną część, zmierz ją i dopiero potem uruchom serię.

Oprogramowanie sprawdza fakty o modelu, półfabrykacie, narzędziu i maszynie, które mu podano. Nie widzi docisku, którego zapomniano wprowadzić, ani błędnej długości narzędzia.

## Co robi CamCraft

- **Simulate** odtwarza program na półfabrykacie. **Deviate** koloruje miejsca, w których pozostał materiał lub w których program wciął się w część, a **Frame rest** i **Frame gouge** przechodzą do najgorszego miejsca każdego z tych rodzajów. **Paths** pokazuje razem tory zapisane w pamięci podręcznej.
- **Weryfikacja** uruchamia się przy **Post**. Zapisuje program tylko wtedy, gdy każda operacja jest wygenerowana i aktualna, żadna nie ma ostrzeżenia blokującego, a cały program przechodzi kontrolę: nie ma wcięcia w część, żaden ruch nie uderza w uchwyt obróbkowy, żaden szybki ruch nie przechodzi przez półfabrykat i żaden ruch nie przekracza limitu podanego dla zamontowanej maszyny. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md).
- **Co oznacza odmowa.** Komunikat wymienia operację i problem. Odmowa z powodu wcięcia oznacza, że symulowany frez usunął materiał modelu; odmowa z powodu ostrzeżenia wymienia oflagowane ruchy, które są zaznaczone w oknie widoku. Tabela częstych komunikatów znajduje się w sekcjach [Odczytywanie odmowy](@/guide/reference/refusals.md) i [Rozwiązywanie problemów](@/guide/reference/troubleshooting.md).
- **Dlaczego odmowa, a nie ostrzeżenie.** Ostrzeżenie w oknie dialogowym bywa odklikiwane, a program i tak jest postprocesowany. Tam, gdzie wynik mógłby wprowadzić narzędzie w część lub w uchwyt obróbkowy, CamCraft niczego nie zapisuje i pozostawia każdy istniejący plik bez zmian. Uwagi informacyjne są wyświetlane przy operacji i nie wstrzymują postprocesowania. Przykłady to jakość grzbietów, odległość wyszukiwania sondy impulsowej, zasięg ostrzy, wybór wejścia i opasanie. Przeczytaj te uwagi przed skrawaniem; uwaga nie zastępuje kontroli kolizji.
- **"Not judged" (nieocenione) to nie to samo co "fine" (w porządku).** Skanowanie ukrytego materiału, które wyczerpie swój limit, jest zgłaszane jako nieocenione i wstrzymuje postprocesowanie. Nigdy nie jest liczone jako zerowa ilość pozostałego materiału. Jeśli symulacja półfabrykatu dla programu nie może się zakończyć, podaje przyczynę. Postprocesowanie może być kontynuowane tylko wtedy, gdy aktualne kontrole operacji obejmują program, a pozostałe wymagane kontrole są zaliczone; w przeciwnym razie następuje odmowa. W trybie Envelope przejście po linii prostej z pionową osią narzędzia, wykonywane płaskim frezem trzpieniowym lub frezem z promieniem naroża, jest sprawdzane pod kątem wcięć względem bryły modelu; każde przejście po łuku lub z pochyloną osią narzędzia tymi narzędziami jest dla bezpieczeństwa odrzucane jako wcięcie. W przypadku 3D Finish Waterline z tymi frezami Envelope mierzy następnie pozostały półfabrykat: ślady stopni między poziomami są pokazywane jako uwaga o grzbietach, a półfabrykat w narożu ciaśniejszym niż frez jest wskazywany (rodzaj MCP `rest_unformed`) i wstrzymuje postprocesowanie. Dla każdego innego przejścia frezem płaskim lub z promieniem naroża Envelope nie mierzy pozostałego półfabrykatu. Po zakończeniu kontroli geometrii przy pionowej osi narzędzia zgłasza `flat or bull-nose rest unmeasured from move <n>` (rodzaj MCP `rest_unjudged`) i wstrzymuje postprocesowanie, zamiast przyjmować, że pozostały półfabrykat jest zerowy. Przejście po łuku lub z pochyloną osią narzędzia, którego nie można ocenić, zgłasza natomiast wcięcie, bez tego ostrzeżenia o pozostałym materiale. (3D Finish przyjmuje płaski frez trzpieniowy lub frez z promieniem naroża tylko we wzorze Waterline; pozostałe operacje frezowania w trybie Envelope nadal wymagają narzędzi typu frez kulkowy.)
- **Półfabrykat, do którego kula nie sięga.** Przy przejściu frezem kulowym z pionową osią narzędzia półfabrykat ukryty pod materiałem samej części - zamknięty otwór poprzeczny, podcięcie - którego kula nie może dotknąć w żadnym położeniu przy dojściu od góry bez skrawania części znajdującej się nad nim, jest wskazywany wraz z głębokością i miejscem (rodzaj MCP `beyond_reach`) i nie wstrzymuje postprocesowania: musi go obrobić inne zamocowanie lub frez do podcięć. Przy przejściu z pochyloną osią narzędzia ten półfabrykat pozostaje pozostałym półfabrykatem tego przejścia i wstrzymuje postprocesowanie; w przypadku frezu kulowego z szyjką zasięg kończy się na szyjce, więc półfabrykat pod nawisem, pod który szyjka mogłaby przejść, także wstrzymuje postprocesowanie.
- **Setup sheets** zawierają dla operatora listę narzędzi każdego zamocowania w kolejności wymiany, z szacowanym czasem.

Zielony wynik kontroli nie jest gwarancją. Dla każdego nowego programu wykonaj opisane wyżej kroki: przebieg na sucho, pracę blok po bloku i kontrolę pierwszej sztuki.

## Symulacja półfabrykatu w CamCraft

Poniższe punkty opisują, co robi symulacja półfabrykatu w tym wydaniu:

- Gdy wiersz Stock aktywnego zamocowania jest ukryty w przeglądarce Browser, wiersz pod przyciskami sterującymi symulacją wyświetla: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Półfabrykat jest ukryty, więc usuwanie materiału nie jest pokazywane. Aby je zobaczyć, pokaż wiersz Stock w przeglądarce Browser.)
- Gdy program ma więcej niż jedno zamocowanie, symulacja pokazuje nieobrobiony półfabrykat. Służy to tylko do wyświetlania. Karta odtwarzania wyświetla "Uncut stock shown (display only)" (Pokazany nieobrobiony półfabrykat (tylko podgląd)), a wiersz nad widokiem wskazuje półfabrykat, którego używają operacje, na przykład "the operations of Setup2 use what Setup1 leaves behind" (operacje drugiego zamocowania używają tego, co pozostawia pierwsze). Strona ustawień takiego zamocowania również to podaje.
- Silnik polowy skrawa w kawałkach długie przejścia i głębokie zagłębiania szerokiego narzędzia. Krótki ruch szerokiego narzędzia również skrawa. Wcześniej silnik polowy odrzucał ruchy, które silnik kolumnowy skrawał.
- Bok półfabrykatu dłuższy od całkowitej liczby komórek o kilka najmniejszych kroków liczby zmiennoprzecinkowej nie otrzymuje dodatkowej kolumny, warstwy ani komórki werdyktu.
- Obrobione dno leżące na sieci punktów próbkowania jest przekształcane metodą maszerujących czworościanów w siatkę tworzącą poprawną zamkniętą bryłę, także wtedy, gdy jego próbki mają bardzo małe wartości o obu znakach.
- Kontrola zamkniętości siatki odrzuca krawędź należącą do czterech lub więcej trójkątów, a nie tylko do nieparzystej ich liczby. W przypadku takiej siatki następuje przejście na metodę maszerujących czworościanów.
- Eksport półfabrykatu zapisuje siatkę obrobionego półfabrykatu jako zamkniętą bryłę, także tam, gdzie jej wierzchołki leżą bliżej siebie niż wynosi precyzja zmiennoprzecinkowa pliku STL. Przed zapisem scala i sprawdza wierzchołki, które łączą się w pliku.
- Pionowy szybki ruch przy frezowaniu, który przecina gotową część, jest blokowany. Starsze pamięci podręczne obróbki wykańczającej trzeba wygenerować ponownie.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Zarys 2D Contour na całym modelu

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Operacja **2D Contour** (zarys) bez wybranych ścian ani krawędzi prowadzi przejście wokół całej części. Gdy część poniżej Top Z rozszerza się na zewnątrz (odsadzenie, stopień, fazowanie), zarys podąża za każdym niższym, szerszym konturem w dół do Bottom Z.

## Nowy kontur jest skrawany stopniowo od Top Z w dół

Operacja zarysu nie zna konturu półfabrykatu. Przyjmuje, że materiał na zewnątrz części sięga do Top Z albo do góry półfabrykatu, gdy półfabrykat wystaje ponad Top Z. Kontur, który wychodzi poza każde wcześniej wykonane przejście, jest skrawany od Top Z w dół, po jednej głębokości skrawania naraz. Pierwsze przejście nowego konturu nigdy nie jest zagłębione w materiale na poziomie, na którym ten kontur się pojawia.

## Cienki pasek przy fazowaniu o bardzo małym przyroście

Kontur, który wychodzi mniej niż 0.05 mm poza wcześniej wykonane przejścia, nie jest skrawany stopniowo od Top Z. Jest skrawany tylko na swoim poziomie. To przejście zbiera również cienki pasek na zewnątrz wcześniejszych przejść, na pełnej wysokości od Top Z w dół do tego przejścia, w jednym przejściu.

Dzieje się tak przy fazowaniu o bardzo małym przyroście lub przy niewielkim pochyleniu: każde pasmo głębokości rozszerza się wtedy o mniej niż 0.05 mm. Zmierzony przypadek: okrągłe fazowanie, które rozszerza się o 0.02 mm na każdy mm głębokości, przy głębokości skrawania 2 mm zostawia paski o szerokości 0.04 mm. Przejście w ostatnim paśmie zbiera swój pasek o wysokości 20 mm, od Top Z w dół do Bottom Z.

Radialne opasanie przy takim przejściu wynosi mniej niż 0.05 mm, jak przy lekkim przejściu wykańczającym, ale na całej długości ostrzy, która uczestniczy w przejściu. Jeśli Twoje narzędzie lub materiał tego nie wytrzyma, użyj mniejszej głębokości skrawania albo wykonaj fazowanie osobną operacją.

## Uwagi zgłaszane przez operację zarysu

- "the outline changes between Z a and Z b but has no floor level there" (kontur zmienia się między Z a i Z b, ale nie ma tam poziomu dna): ściana między dwoma pasmami głębokości nie ma poziomu, na którym narzędzie może stanąć z dala od części. Ta ściana nie jest skrawana: nie powstaje dla niej przejście. Użyj mniejszej głębokości skrawania.
- "the ring at (x, y) has no floor level between Z a and Z b" (pierścień w (x, y) nie ma poziomu dna między Z a i Z b): to samo dla jednego konturu w paśmie, w którym przejścia obejmują inne kontury.
- "stock stays near (x, y) between the sweeps of two outlines" (półfabrykat zostaje w pobliżu (x, y) między przejściami dwóch konturów): operacja zarysu nie usuwa półfabrykatu między przejściami wokół dwóch konturów.
- "levels below skipped" (pominięto niższe poziomy): kontur kończy się na pełnym materiale części i żadne późniejsze pasmo nie obejmuje przejściem poziomów poniżej. Tam, gdzie nie da się wyznaczyć przekroju części, operacja zarysu zamiast tego zatrzymuje się w tym miejscu i wskazuje je w komunikacie. Otwór, który zwęża się w dół, nie daje takiej uwagi: węższy otwór jest skrawany w następnym paśmie.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

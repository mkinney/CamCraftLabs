> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Gdzie jest początek układu przedmiotu i jak go zmienić

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Każde zamocowanie ma jeden początek układu współrzędnych obrabianego przedmiotu (WCS). Jest to punkt, który program nazywa X0 Y0 Z0, i punkt, który wyznaczasz na maszynie przez dotknięcie narzędziem. Jeśli punkt zerowy przedmiotu ustawiony na maszynie i początek układu w CamCraft nie są tym samym punktem, program skrawa w niewłaściwym miejscu, na przykład w powietrzu nad częścią. Sprawdź to przed pierwszym przejściem skrawającym.

## Gdzie CamCraft podaje położenie początku układu

- **The WCS page** (kliknij w przeglądarce wiersz **WCS** danego zamocowania). Linia pod nagłówkiem podaje słownie, gdzie znajduje się początek układu współrzędnych obrabianego przedmiotu, na przykład `G54 origin: top of stock, front-left corner - the program's zero point`.
- **The setup sheet** ma te same słowa w swojej linii `origin:`, pod numerami układu współrzędnych obrabianego przedmiotu.
- **The viewport** rysuje początek układu jako trójkę osi układu współrzędnych obrabianego przedmiotu.

Te słowa określają położenie początku układu względem bryły półfabrykatu, a gdy nie ma półfabrykatu, względem obrysu modelu. Lewo i prawo biegną wzdłuż X, przód i tył wzdłuż Y (stoisz z przodu, przy -Y), a dół i góra wzdłuż Z. Początek, który nie leży w narożniku, w środku krawędzi ani w środku bryły, jest zamiast tego podawany jako odległości od lewego boku, przodu i góry bryły.

Te słowa zawsze opisują półfabrykat tak, jak leży na stole maszyny, widziany od przodu maszyny. Dotyczy to także zamocowania, w którym część jest wyrównana lub zamocowana ponownie (odwrócona lub obrócona), oraz obróconego początku układu przedmiotu: bryła półfabrykatu jest umieszczona na stole, a obrócenie początku układu zmienia osie programu, a nie narożnik, w którym leży punkt zerowy.

Początek układu nowego zamocowania znajduje się w początku układu globalnego, dopóki go nie umieścisz.

## Jak go zmienić

Na stronie układu współrzędnych obrabianego przedmiotu można:

- kliknąć jeden z dziewięciu punktów **Anchor on** (po wybraniu jego poziomu Z), co od razu umieszcza początek układu; albo
- wpisać **X / Y / Z origin** oraz kąty, a następnie kliknąć **Set origin** na dole strony, obok **Close**. Przycisk jest wyszarzony, dopóki żadna wpisana wartość nie czeka na zastosowanie.

Dopóki wpisane wartości nie są jeszcze zastosowane, stopka pokazuje **Origin not applied**. Zamknięcie strony ich nie stosuje. Obroty o ćwierć obrotu i **Level** działają od razu.

Lista rozwijana przesunięcia punktu zerowego (G54-G59) pod stroną wybiera tylko słowo, które zapisuje postprocesor. Nie przesuwa początku układu.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

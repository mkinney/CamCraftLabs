> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operacja Probe (sonda impulsowa): gdzie każdy postprocesor zapisuje wynik

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Operacja Probe dotyka części sondą impulsową i mierzy ją. W trybach **Bore** (otwór) i **Boss** (nadlew) mierzy środek elementu w X i Y, a także błąd średnicy w X i Y: zmierzoną szerokość minus średnicę nominalną, w jednostce programu (mm lub cal). Błąd dodatni oznacza, że element jest większy od nominalnego, a błąd ujemny, że jest mniejszy.

Program przechowuje każdą wartość w parametrze sterowania. Tabela podaje parametry dla każdego postprocesora. Przy otworze lub nadlewie odchyłki środka to dwa pierwsze parametry (X, potem Y), a błędy średnicy to dwa następne.

| Postprocesor | Odchyłka środka X, Y | Błąd średnicy X, Y | Gdzie odczytać wartości |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Wiersz `DEBUG` dla każdej wartości, bez zatrzymania |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Wiersz `DEBUG` dla każdej wartości, bez zatrzymania |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Tylko pomiar: wskazuje je zatrzymanie `#3006` |
| Haas | `#190`, `#191` | `#192`, `#193` | Tylko pomiar: wskazuje je zatrzymanie `#3006` |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Tylko pomiar: wskazuje je zatrzymanie `#3006` |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Tylko pomiar: wskazuje je zatrzymanie `#3006` |
| Mazak | `#190`, `#191` | `#192`, `#193` | Tylko pomiar: wskazuje je komentarz zatrzymania przed `M00` |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Tylko pomiar: wskazuje je `MSG` przed `M0` |

- W postprocesorze Haas pierwszym parametrem jest opcja postprocesora `probeResultVar` (190, gdy nie jest ustawiona). Błędy średnicy następują po odchyleniach: przy `probeResultVar` równym 500 są to `#502` i `#503`. Wartość, która trafiłaby poza zmienne wspólne (`#100`-`#199`, `#500`-`#999`) lub na zmienną zadziałania sondy, jest odrzucana przy postprocesowaniu.
- Sterowania typu Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) oraz Siemens 840D wyświetlają komunikat tylko przy zatrzymaniu. Gdy operacja ustawia przesunięcie punktu zerowego, program nie zatrzymuje się, aby pokazać wartości: odczytaj parametry na stronie zmiennych sterowania.
- Błąd średnicy jest tylko raportowany. Nie jest sprawdzany względem tolerancji i nie zmienia przesunięcia punktu zerowego ani korekcji narzędzia.
- Rowek lub prostokąt mierzony tylko w jednej osi ma jedno odchylenie i jeden błąd średnicy: dla rowka Y są to `#190` i `#191`.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

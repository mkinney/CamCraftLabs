+++
title = "Posuwy i prędkości"
description = "Prędkość skrawania, posuw na ostrze, opasanie i pocienienie wióra oraz to, gdzie CamCraft je przechowuje i ogranicza."
weight = 1
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Posuwy i prędkości to dwie liczby, które decydują o tym, czy przejście jest szybkie, czyste i możliwe do wytrzymania: jak szybko narzędzie się obraca i jak szybko się przemieszcza.

## Zasady

**Surface speed** to szybkość, z jaką krawędź skrawająca przemieszcza się przez materiał na zewnętrznej średnicy narzędzia. Zależy od materiału obrabianego i materiału narzędzia, a nie od rozmiaru narzędzia. **Posuw na ostrze** (posuw na ząb, `fz`) określa, ile materiału zbiera każde ostrze na jeden obrót. Zbyt mała wartość powoduje tarcie zamiast skrawania i zużywanie krawędzi; zbyt duża ją przeciąża.

Dwa wzory, które przekładają je na ustawienia maszyny:

- prędkość obrotowa wrzeciona: `n = Vc x 1000 / (pi x D)`, gdzie `Vc` w m/min, `D` w mm, a `n` w rpm (w jednostkach calowych `n = Vc x 12 / (pi x D)`, gdzie `Vc` w stopach na minutę, a `D` w calach);
- posuw: `vf = fz x z x n`, gdzie `z` to liczba ostrzy.

**Opasanie.** Opasanie radialne (`ae`, czyli szerokość frezowania) określa, jaka część średnicy bierze udział w przejściu w kierunku bocznym; opasanie osiowe (`ap`, czyli głębokość skrawania) określa, jak głębokie jest przejście. Duża głębokość osiowa przy małym opasaniu radialnym to typowy sposób na wykorzystanie pełnej długości ostrzy.

**Pocienienie wióra.** Gdy opasanie radialne jest mniejsze niż połowa średnicy, każde ostrze wychodzi z materiału, zanim zbierze wiór o pełnej grubości. Rzeczywisty wiór jest cieńszy niż `fz`. Dla przejścia tworzącego odsadzenie pod kątem prostym stosunek ten wynosi `2 x sqrt(r - r^2)`, gdzie `r = ae / D`. Aby zachować zamierzoną grubość wióra przy małych szerokościach frezowania, zwiększ programowany posuw, mnożąc go przez odwrotność tego stosunku. Korekcja ma swoje ograniczenie: przy bardzo małych szerokościach frezowania współczynnik rośnie bez opamiętania, dlatego jest ograniczany.

**Posuwy przy zagłębianiu i wejściu po rampie.** Zagłębianie obciąża narzędzie osiowo, czyli tam, gdzie frez trzpieniowy jest najsłabszy, a wióry nie mają jak uciec, dlatego posuw przy zagłębianiu jest znacznie mniejszy niż posuw skrawania. Wejście po rampie lub po linii śrubowej rozkłada zejście w dół na dłuższy tor.

**Ocena przejścia.** Równy, jednostajny dźwięk jest prawidłowy. Pisk lub drgania samowzbudne oznaczają, że prędkość lub opasanie są niewłaściwe. Wióry powinny schodzić jako czyste, jednolicie zabarwione zwoje. Niebieskie lub ciemne wióry ze stali albo stopione, zgrzane wióry z aluminium oznaczają za dużo ciepła jak na dany posuw. To wskazówki dla pierwszych przejść, a nie liczby.

**Mniej sztywna maszyna** wymaga mniejszego opasania i mniejszego posuwu, zanim będzie wymagała mniejszej prędkości. Zwykle pierwszą zmianą jest mniejsze opasanie radialne.

## Co robi CamCraft

Na karcie **Feeds** operacji:

- **Spindle speed** jest wyświetlana i edytowalna w obr/min albo jako prędkość skrawania na średnicy narzędzia: w m/min w dokumencie milimetrowym, w stopach na minutę (SFM) w dokumencie calowym. Prędkość jest zapisana w narzędziu.
- **Feed** i **Plunge feed** to osobne liczby w operacji.
- **Climb milling** to pole wyboru (zobacz [Strategia toru narzędzia](@/guide/fundamentals/toolpath-strategy.md)).
- Grupa **Cutting data** zawiera materiał przedmiotu obrabianego z dokumentu, materiał ostrza narzędzia (HSS lub węglik) i liczbę ostrzy. Gdy wszystkie trzy są podane, **Suggested** pokazuje początkowe obr/min i posuw obliczone z powyższych wzorów. Nic się nie zmienia, dopóki nie klikniesz **Apply suggestion**, a zastosowanie propozycji jest jednym krokiem, który można cofnąć.
- `camcraft-tools speeds` odrzuca średnicę narzędzia, która jest zerowa, ujemna, nie jest liczbą skończoną lub jest większa niż 1000 mm, a także średnicę tak małą, że prędkość obrotowa wrzeciona lub posuw powodują przepełnienie. Nie wypisuje wtedy żadnej wartości. Komunikat o odmowie podaje materiał narzędzia i średnicę. Polecenie przyjmuje średnicę większą niż 0 i nie większą niż 1000 mm. Funkcja **Suggest feeds and speeds** w bibliotece narzędzi również odrzuca średnicę, która nie jest większa od zera.
- Liczby w propozycji pochodzą z niewielkiej wbudowanej tabeli grup materiałów przedmiotu obrabianego, obejmującej metale, tworzywa sztuczne i materiały drewnopochodne obrabiane na frezarkach typu router, z zachowawczymi wartościami początkowymi. Są punktem wyjścia, a nie limitem. Propozycja nie przekracza limitu wrzeciona maszyny z danego zamocowania. Gdy nie zamontowano żadnej maszyny, nie przekracza limitu z domyślnego pliku maszyny, czyli tego, względem którego postprocesor sprawdza zamocowanie, więc sugerowane obr/min przechodzą przez postprocesor. Uwagi informują o tym ("no machine is mounted on this setup: the post checks it against the default machine file" (w tym zamocowaniu nie zamontowano maszyny: postprocesor sprawdza je względem domyślnego pliku maszyny)). Tabela nie obejmuje każdego rodzaju narzędzia: gdy nie może nic zaproponować, informuje o tym, wymieniając ten rodzaj z nazwy.
- Korekcja pocieniania wióra jest stosowana tylko tam, gdzie operacja określa optymalne obciążenie wynikające z opasania. Czyszczenie adaptacyjne je określa.
- Narzędzia tokarskie mogą określać stałą prędkość skrawania i posuw na obrót; postprocesor zapisuje wtedy stałą prędkość skrawania z ograniczeniem maksymalnych obr/min.

**Limity egzekwowane przez CamCraft.** Propozycja jest ograniczana do podanego zakresu obrotów wrzeciona i maksymalnego posuwu zamontowanej maszyny, a każde takie ograniczenie jest wymienione w propozycji. Niezależnie od tego bramka programu odmawia postprocesowania operacji, której narzędzie pracuje z obr/min powyżej lub poniżej wartości podanych dla maszyny, oraz operacji, której szacowana moc wrzeciona przekracza podaną moc maszyny (tylko gdy podano maszynę, materiał, liczbę ostrzy i opasanie; CamCraft niczego nie stwierdza na podstawie niepodanej liczby).

Zamocowanie, w którym obraca się przedmiot obrabiany, może też określać **limit obr/min mocowania przedmiotu** (dopuszczalne obroty uchwytu lub tulei zaciskowej). Przy stałej prędkości skrawania maksymalnymi obr/min staje się najniższa z wartości: maszyny, narzędzia i mocowania przedmiotu. Przy stałych obr/min operacja przekraczająca ten limit jest odrzucana z podaniem jej nazwy, a obroty nie są obcinane, ponieważ przejście zaplanowano przy tej prędkości. Dotyczy to także toczenia na frezarce z częścią zamocowaną we wrzecionie, które wymaga podania dopuszczalnych obrotów tulei zaciskowej. Zwykłe frezowanie nie obraca przedmiotu obrabianego. Zobacz [Zamocowania](@/guide/set-up/setups.md) i [Mocowanie przedmiotu](@/guide/set-up/workholding.md).

CamCraft nie mierzy dźwięku ani koloru wiórów i nie modeluje sztywności maszyny. Dopiero przy pierwszym przejściu dowiesz się, czy liczby są odpowiednie.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=pl&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

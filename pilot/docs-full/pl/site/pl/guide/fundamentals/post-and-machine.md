+++
title = "Postprocesor i osobliwości maszyn"
description = "Blok startowy, jednostki, wyjście w punkcie środkowym narzędzia i sprawdzanie pierwszego programu na nowej maszynie."
weight = 8
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

## Zasady

**Postprocesor to dialekt.** Ten sam tor narzędzia zapisuje się różnie dla różnych sterowań: jak wywołuje się wymianę narzędzia, jak zapisuje się cykl stały, jakie słowa sterowanie przyjmuje w jednym wierszu.

**Bezpieczny blok startowy.** Program nie powinien zależeć od tego, co zostawił po sobie poprzedni. Pierwszy blok jawnie określa tryby: programowanie absolutne (G90), korekcja promienia narzędzia wyłączona (G40), korekcja długości narzędzia anulowana (G49), cykle stałe anulowane (G80), przesunięcie punktu zerowego (G54 i pokrewne) oraz płaszczyzna. Następnie wymiana narzędzia i korekcja długości.

**Cale czy milimetry.** Sterowanie pozostawione przez ostatni program w trybie calowym odczytuje liczby milimetrowe jako cale, co daje błąd 25-krotny. Jednostkę określa G20 (cale) lub G21 (milimetry), w osobnym bloku przed jakimkolwiek ruchem, zgodnie z RS-274.

**Punkt środkowy narzędzia (TCP) lub bez niego.** Na maszynie z osiami wychylnymi sterowanie może utrzymywać wierzchołek narzędzia w zaprogramowanym punkcie podczas wychylania osi (TCP, nazywane też RTCP lub TCPM, ze słowem takim jak G43.4) albo program można napisać w położeniach osi. Maszyna trzyosiowa nie ma żadnego z tych dwóch wariantów.

**Pierwszy program na nowej maszynie.** Najpierw wykonaj puste przejście. Sprawdź jednostki, wartości przesunięcia punktu zerowego i długości narzędzi względem tego, co ma zapisane maszyna, kierunek obrotów wrzeciona oraz sposób, w jaki maszyna obsługuje wymianę narzędzia. Następnie przejdź do [uruchamiania próbnego](@/guide/fundamentals/proving-out.md).

## Co robi CamCraft

- **Wbudowane postprocesory** to skrypty. Należą do nich na przykład Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Można też wczytać własny. Zamocowanie określa swój postprocesor i maszynę; zobacz [Zamocowania](@/guide/set-up/setups.md) i [Typy maszyn](@/guide/check-and-post/machines.md).
- **Bloki startowe.** Przy każdej operacji postprocesor z rodziny Fanuc zapisuje tryb absolutny, przesunięcie punktu zerowego, wyłączenie korekcji promienia narzędzia, anulowanie korekcji długości i anulowanie cykli stałych, a następnie wymianę narzędzia i korekcję długości. Postprocesory Fanuc i Haas określają płaszczyznę XY.
- **Jednostki.** Ustawienie **Program units** dokumentu wybiera milimetry lub cale dla wyświetlania i programu wyjściowego z postprocesora. Plik maszyny ich nie wybiera. Postprocesory Fanuc i Haas zapisują G21 (milimetry) lub G20 (cale) w osobnym bloku przed jakimkolwiek ruchem. Postprocesor Carvera odrzuca dokument calowy, ponieważ oprogramowanie układowe tej maszyny przyjmuje tylko milimetry. Sprawdź, czy pierwszy blok jest zgodny z jednostkami, których oczekuje Twoje sterowanie.
- **Wyjście z wychyleniem.** Postprocesor Fanuc włącza tryb punktu środkowego narzędzia (G43.4), gdy tor wychyla narzędzie. Strumień pośredni jest tak zdefiniowany, że postprocesor, który utrzymuje maszynę w trybie pryzmatycznym, odrzuca rekord z wychyleniem, zamiast go reinterpretować ([specyfikacja strumienia](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Zobacz [Typy maszyn](@/guide/check-and-post/machines.md) i [Operacje: obróbka wieloosiowa](@/guide/multi-axis/operations-multiaxis.md).
- **Pliki maszyn** podają fakty (przesuw osi, zakres obrotów wrzeciona, zmieniacz narzędzi, gwintowanie sztywne, kody chłodziwa), a program jest sprawdzany względem podanych faktów. Plik maszyny nie gwarantuje, że rzeczywista maszyna jest bezpieczna: sprawdź zawarte w nim liczby z instrukcją. Dokumentowanie nowej maszyny opisano w [przewodniku po wprowadzaniu nowej maszyny](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Wynik postprocesora to zawsze pierwsza wersja robocza. Przed uruchomieniem przeczytaj pierwszy program wiersz po wierszu, porównując go z instrukcją swojego sterowania. Zobacz [Postprocesowanie](@/guide/check-and-post/posting.md).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

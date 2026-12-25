> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Testowanie postprocesora Brother HS-70A

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Postprocesor `brother-hs-wire.cps` ("Brother HS Wire EDM") i plik maszyny `brother-hs70a.mch` ("Brother HS-70A") napisano na podstawie instrukcji firmy Brother, a nie na podstawie działającego sterowania (#7518). Nikt jeszcze nie uruchomił ich wyników na HS-70A. Ta strona wyjaśnia pierwszemu testerowi krok po kroku, jak bezpiecznie sprawdzić program i co zgłosić.

Źródła i stronę dla każdej informacji podano w `docs/decisions/7518-brother-hs-wire-post.md`.

## Co zapisuje postprocesor

Kwadratowy stempel 20 x 20 mm, przetworzony postprocesorem z opcjami domyślnymi, daje ten program (wzorcowy plik `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Korekcja 0.165 mm odpowiada przykładowym warunkom obróbki (drut 0.25 mm, szczelina 0.04 mm).

- `G92 X Y` oznacza "the wire stands on this point now" (drut stoi teraz w tym punkcie). Ustawiasz tam drut przed startem cyklu (ruch ręczny, wyszukanie krawędzi lub centrowanie w otworze, drut pionowo), tak jak instrukcja obsługi HS-70A opisuje to dla punktu początkowego obróbki.
- Program zatrzymuje się (`M00`), aby można było nawlec drut i wczytać warunki obróbki, a potem ponownie, aby można było obciąć drut i usunąć odpad.
- Nie ma słowa `F`: prędkość cięcia wynika z warunków obróbki.
- Nie ma `G41` / `G42`: korekcja drutu (promień drutu plus szczelina iskrowa) jest już uwzględniona w torze. Ustaw korekcję w sterowaniu na zero albo nie wywołuj rejestru korekcji.
- Łuki to `G2` / `G3` z `I J` mierzonymi od początku łuku.

## Przed pierwszym testem

1. Otwórz edytor maszyny (Machine editor) dla "Brother HS-70A". Wprowadź przesuwy osi X, Y, U i V swojej maszyny. Instrukcje ich nie podają, więc plik ich nie zawiera.
2. Zastąp przykładowe warunki obróbki `1` i `2`: ustaw średnicę drutu i szczelinę iskrową tych warunków, które wczytasz w sterowaniu. Korekcja toru to połowa średnicy drutu plus szczelina. Przy przykładowych liczbach wymiar części będzie błędny.
3. Wygeneruj postprocesorem program dla kwadratowego stempla 20 x 20 mm (Wire Contour, strona Punch, punkt początkowy 10 mm na zewnątrz kwadratu) na płaskiej płycie odpadowej o grubości około 10 mm.

## Krok 1 - sprawdź program na ekranie sterowania (bez ruchu)

1. Wczytaj plik do sterowania (jak to zrobić, zobacz pytania poniżej). Aby wczytać lub edytować program, kluczyk ochrony danych musi być w położeniu OFF.
2. Przeczytaj program na ekranie PROGRAM. Zwróć uwagę na alarmy, gdy sterowanie go odczytuje. Zapisz numer i tekst każdego alarmu.
3. Włącz blokadę maszyny ([M.LCK]) i uruchom program w trybie MEM. Osie się nie poruszają. Sprawdź na ekranie graficznym lub ekranie pozycji, że:
   - tor jest kwadratem 20 x 20, a nie 20 x 20 µm, i nie jest 1000 razy za duży (kwestia kropki dziesiętnej);
   - punkt początkowy jest tam, gdzie podaje komentarz w programie;
   - program zatrzymuje się na każdym `M00`;
   - przebieg kończy się na `M02` bez alarmu.
4. Wyłącz blokadę maszyny.

## Krok 2 - przebieg na sucho z nienawleczonym drutem

1. Podnieś Z tak, aby górna dysza była z bezpiecznym zapasem nad płytą.
2. Nie nawlekaj drutu. Pozostaw wyłączone zasilanie obróbkowe ([ELEC]) i wodę.
3. Ustaw prowadniki w punkcie początkowym.
4. Uruchom program w trybie MEM z małym posuwem (tryb przebiegu próbnego lub najmniejsza prędkość stołu). Przy każdym `M00` naciśnij ponownie [START].
5. Obserwuj, czy prowadniki poruszają się po kwadracie. Jeśli dysza zbliży się do docisku, zatrzymaj przyciskiem [HOLD].

## Krok 3 - wytnij kwadrat w materiale odpadowym

1. Użyj łagodnych warunków obróbki z własnej tabeli warunków (mała moc).
2. Nawlecz drut w punkcie początkowym, drut pionowo.
3. Uruchom program. Przy pierwszym `M00` wczytaj warunki obróbki, a następnie naciśnij [START].
4. Po przejściu, przy drugim `M00`, obetnij drut i usuń odpad.
5. Zmierz kwadrat. Zgłoś zmierzony wymiar oraz użyty drut, szczelinę i korekcję.

## Opcje postprocesora do wypróbowania, gdy sterowanie odrzuca słowo

| Opcja | Domyślnie | Wypróbuj, gdy |
|---|---|---|
| Format liczb | Kropka dziesiętna (`X12.5`) | Kwadrat jest 1000 razy za mały lub sterowanie odrzuca kropkę: wybierz Integer um (`X12500`) |
| Punkt początkowy | `G92 X Y` | Sterowanie odrzuca `G92`: wybierz Work offset (przesunięcie punktu zerowego) i ustaw w sterowaniu punkt zerowy przedmiotu |
| Zapisuj G21 / G20 | włączone | Sterowanie odrzuca `G21` |
| Zapisuj wiersz O | włączone | Sterowanie odrzuca wiersz `O` w pliku |
| Wywołanie warunków obróbki | Zatrzymanie `M00` i uwaga | Potwierdzisz, że `G210 U<n>` wywołuje zapisane warunki obróbki |
| Zakończenie wiersza | LF | Transfer wymaga CR LF |

## Otwarte pytania

Prosimy odpowiedzieć na każde pytanie w zgłoszeniu lub w PR, z tekstem alarmu, jeśli wystąpił.

1. Czy HS-70A odczytuje kropkę dziesiętną (`X12.5`), czy całkowite µm (`X12500`)?
2. Czy akceptuje `G21` i `G20`?
3. Czy akceptuje `G92 X Y`? Jeśli nie, który kod ustawia punkt początkowy?
4. Czy akceptuje `%` i wiersz `O` w pliku?
5. Który kod wywołuje zapisane warunki obróbki (`G210 U<n>`)? A może warunki ustawia się tylko na ekranie?
6. Z AWT: który kod M nawleka drut (M522?), a który kod M go obcina?
7. Który kod włącza stożek i które słowo podaje kąt? (Dopóki to nie jest znane, postprocesor odmawia obsługi stożka.)
8. Czy w Twoim warsztacie używa się `G41` / `G42 H<n>` (korekcji drutu w sterowaniu)?
9. Czy sterowanie akceptuje `M01`? (Postprocesor zapisuje `M00` przy każdym zatrzymaniu.)
10. Jak programy trafiają do sterowania (Ethernet, RS-232C, dyskietka, USB)? Jakie zakończenie wiersza, szybkość transmisji i parzystość?
11. Jakie są skoki osi X, Y, U, V i Z oraz maksymalny kąt stożka?
12. Czy funkcja fazowania/zaokrąglania naroży jest domyślnie włączona?

Po zakończeniu testu zgłoś go za pomocą formularza zgłoszenia "Machine support report" (raport o obsłudze maszyny).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

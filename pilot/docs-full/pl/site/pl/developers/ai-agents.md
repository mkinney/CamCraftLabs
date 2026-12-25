+++
title = "Współtworzenie z agentami AI"
description = "Jak zacząć pracę z Claude Code nad CamCraft, droga od zgłoszenia do scalenia i czego nauczyło nas uruchamianie agentów na kilku komputerach."
weight = 5
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Większość zmian w CamCraft piszą agenci programistyczni AI (Claude Code, Codex i inni), których współtwórcy uruchamiają na własnych komputerach. Ta strona opisuje stronę praktyczną: jak zacząć, jak przebiega praca od zgłoszenia do `main` i na jakie pułapki trafiliśmy. Same zasady znajdują się w pliku [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); tam, gdzie ta strona i `AGENTS.md` się różnią, obowiązuje `AGENTS.md`.

Pytania i koordynacja odbywają się na [serwerze Discord CamCraft](https://discord.gg/bBWjkAgX5).

## Twoja pierwsza godzina

1. **Przywitaj się** na [serwerze Discord CamCraft](https://discord.gg/bBWjkAgX5): napisz, jaką masz maszynę CNC i nad czym chcesz pracować.
2. **Czego potrzebujesz:**
   - konta GitHub oraz [GitHub CLI](https://cli.github.com/) z zalogowanym użytkownikiem (`gh auth login`) - agenci używają go do czytania zgłoszeń i otwierania PR-ów;
   - [Rust](https://rustup.rs/) w wersji stable oraz `git`; w systemie Linux budowanie wersji z GUI wymaga także `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` i `libx11-dev` (nazwy pakietów Debian/Ubuntu);
   - agenta programistycznego AI. Claude Code wymaga płatnego planu Claude lub kredytów API; na początek wystarczy plan Pro, a do intensywniejszego użytkowania potrzebny jest plan Max. Inni agenci (Codex i podobni) też działają - czytają ten sam plik `AGENTS.md`;
   - wolnego miejsca na dysku: około 30 GB na początek, więcej na każdy dodatkowy worktree (patrz niżej).
3. **Zrób fork, sklonuj, zbuduj:** utwórz fork repozytorium `NeoTech/Camcraft` na GitHubie, sklonuj swój fork, dodaj oryginał jako `upstream`, a następnie zobacz, jak działa:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Pierwsze budowanie trwa dłuższą chwilę; kolejne są szybkie. Skill `/fork-sync` utrzymuje `main` i pliki procesowe w Twoim forku w zgodności z projektem.
4. **Znajdź pierwsze zgłoszenie:** otwarte, niezarezerwowane błędy z etykietą małego nakładu pracy - [błędy P3/P7, nakład mały lub średni](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Przeczytaj zgłoszenie i komentarze do niego, a potem zarezerwuj je komentarzem.
5. **Zleć to swojemu agentowi:** w Claude Code polecenie `/work-issue <number>` przeprowadza cały opisany niżej proces. Przeczytaj roboczy PR (draft) przygotowany przez agenta, zanim oznaczysz go jako gotowy.

## Pierwsze kroki z Claude Code

1. Zainstaluj [Claude Code](https://claude.com/claude-code) i zestaw narzędzi Rust w wersji stable, a następnie utwórz fork i sklonuj repozytorium.
2. Uruchom Claude Code w sklonowanym repozytorium. Automatycznie odczytuje `AGENTS.md`, a skille projektu z katalogu `.claude/skills/` są dostępne jako polecenia z ukośnikiem:
   - `/work-issue` - zarezerwuj jedno zgłoszenie, utwórz gałąź od najnowszej `main`, napraw błąd i dodaj test, który utrwala poprawkę, uruchom szybką bramkę, otwórz roboczy PR.
   - `/gh-issues` - czytaj, twórz i aktualizuj zgłoszenia tak, jak tego oczekuje projekt.
   - `/gate` - uruchom wybrany poziom bramki testów.
3. Opcjonalnie: CamCraft ma serwer MCP (`camcraft-cli mcp`), dzięki któremu agent może sterować dokumentem CAM bez interfejsu graficznego, aby odtworzyć błąd lub sprawdzić wynik ([AI i automatyzacja](@/guide/automate/ai.md)).

Dobrym pierwszym zadaniem jest zgłoszenie `P3` lub `P7` z etykietą `effort:low` lub `effort:medium`. Błędy (`P1`-`P3`) są zawsze najmilej widziane.

## Od zgłoszenia do `main`

1. **Najpierw sprawdź, co jest otwarte.** Zanim zaczniesz, przeszukaj otwarte PR-y i zgłoszenia pod kątem tej samej zmiany: inny numer tego samego błędu albo PR, który zmienia te same pliki (`gh pr list --state open --json number,title,files`). Jeśli ktoś już się tym zajmuje, dodaj tam komentarz, zamiast zaczynać drugą kopię - dwa PR-y z jedną zmianą nie mogą oba zostać scalone.
2. **Wybierz i zarezerwuj.** Otwarte zgłoszenia to lista prac, uporządkowana według priorytetu (najpierw `P1`; `P?` jest wstrzymane, zostaw je w spokoju). Zarezerwuj zgłoszenie komentarzem `claimed: <who> · <plan>` - komentarz jest rezerwacją. Najpierw przeczytaj komentarze: czyjaś aktualna rezerwacja oznacza, że zgłoszenie jest zajęte.
3. **Utwórz gałąź od najnowszej `main`**, jedno zgłoszenie na gałąź, najlepiej jeden git worktree na zgłoszenie.
4. **Napraw i dodaj test utrwalający** - test, który nie przechodzi przed poprawką, a przechodzi po niej. Uruchom szybką bramkę: `cargo xtask gate quick --base main`.
5. **Otwórz roboczy PR (draft).** Jego opis sprawdzają recenzenci, więc od razu umieść w nim wszystko:
   - co się zmieniło, odczyty (liczby przed i po), nazwy testów utrwalających oraz to, czego *nie* sprawdzono w działaniu;
   - `Changelog:` z jedną linią (lub `none` w przypadku dokumentacji/testów);
   - `Fixes #N` (lub `Refs #N` w przypadku częściowej pracy);
   - `Process change: yes`, jeśli zmieniasz plik procesowy (`AGENTS.md`, `.claude/`, `xtask/`, skrypty bramki);
   - **zrzuty ekranu przed i po** dla każdej widocznej zmiany w UI, jako obrazy na przeznaczonej wyłącznie na obrazy gałęzi Twojego forka (nigdy w samej gałęzi PR);
   - uzasadnienie każdego nowego pliku binarnego testów najwyższego poziomu (albo dodaj test do istniejącego zestawu).
6. **Oznacz jako gotowy**, gdy bramka jest zielona, a opis kompletny.
7. **Recenzja.** Recenzenci projektu sprawdzają PR: budują go po scaleniu z `main`, uruchamiają testy, których dotyczy, i czytają go pod kątem zasad projektu. Zmiany, które mogą wpływać na generowany G-code, kolizje, symulację lub geometrię, przechodzą dokładniejszą recenzję bezpieczeństwa. Uwagi wracają jako komentarz w PR; popraw je w tej samej gałęzi zwykłym push (nigdy force-push).
8. **Scalenie.** Gdy recenzja nie ma już uwag, opiekunowie projektu scalają PR. Jeśli `main` się przesunęła i Twój PR ma konflikty, włącz zmiany z `main` do swojej gałęzi (merge), gdy o to poproszą - nie musisz nadążać za każdym scaleniem.

**Serię zaczyna się od jej kształtu.** Jeśli funkcja wymaga kilku PR-ów ułożonych jeden na drugim, najpierw otwórz pierwszy i napisz, że rozpoczyna serię. Gdy ustala on kształt, na którym budują inne (typ, format pliku, API, pole w pliku projektu), przechodzi recenzję projektu technicznego, zanim zostaną włączone kolejne części - to tańsze niż przerabianie pięciu PR-ów.

Braki formalne (zrzuty ekranu, `Process change:`, `Changelog:`) to najczęstsza przyczyna drugiej rundy recenzji. Dziesięć sekund poświęcone na opis oszczędza godzinę ponownej recenzji.

## Wskazówki i pułapki

- **Dysk.** Każdy worktree ma własny katalog `target/`: 10-25 GB przy zwykłym budowaniu i 150-200 GB, gdy uruchomiono w nim ciężkie zestawy testów w trybie release. Usuń worktree po scaleniu jego PR (`git worktree remove`) i pilnuj wolnego miejsca, jeśli uruchamiasz kilku agentów.
- **Pamięć podręczna kompilacji.** Dzięki [sccache](https://github.com/mozilla/sccache) nowy worktree jest tani: `cargo xtask gate` używa go automatycznie, gdy jest on w `PATH`. Nigdy nie ustawiaj `CARGO_TARGET_DIR` (psuje to pamięć podręczną między worktree i miesza crate'y między równoległymi budowaniami). Jeśli budowanie się zawiesza, serwer sccache mógł się zablokować: wykonaj `sccache --stop-server` i zbuduj ponownie.
- **Jedna bramka na checkout.** Nie wykonuj pull ani nie przełączaj gałęzi w checkoucie, w którym działa bramka; każdemu równoległemu zadaniu daj własny worktree.
- **Długie polecenia.** Budowanie i bramki trwają kilka minut. Uruchamiaj je w tle (lub w subagencie), zamiast blokować sesję.
- **Niepowodzenia nie z Twojej winy.** Jeśli ciężki test nie przechodzi, sprawdź go najpierw na samej `main`: błąd, który występuje także na `main`, nie wstrzymuje Twojego PR.
- **Windows.** Repozytorium wymusza zakończenia wierszy LF (`.gitattributes`). Testy UI z użyciem GPU bywają niestabilne na laptopach z hybrydowym GPU (dwie karty graficzne).
- **macOS.** Domyślny wolumin APFS nie rozróżnia wielkości liter: testy tworzące pliki, których nazwy różnią się tylko wielkością liter, zachowują się na nim inaczej.

## Więcej niż jeden komputer

Agenci dobrze skalują się na wiele komputerów, jeśli każdy komputer obsługuje własną, małą pulę zadań:

- **Kolejka na każdym komputerze.** Plik tekstowy z zadaniami (`work N`, `review N`, `fixup N`) i maksymalna liczba zadań równoległych; pętla uruchamia następne zadanie, gdy zwolni się miejsce. Sesja koordynująca zasila kolejki przez SSH.
- **Jeden worktree i jeden katalog `target/` na zadanie.** Współdzielone katalogi budowania uszkadzają się nawzajem.
- **Unikaj dublowania pracy.** Przed dodaniem recenzji lub poprawki do kolejki sprawdź, czy żaden inny komputer już takiej nie wykonuje dla tego samego PR i commita. Dwóch recenzentów w jednym worktree nadpisuje sobie nawzajem pracę.
- **Dopasuj zadanie do komputera.** Duże PR-y (bramki z 1,000+ krokami testowymi, czyli co najmniej tysiącem) powinny trafiać na najszybsze komputery; małe recenzje można uruchamiać gdziekolwiek.
- **Rozkładaj zużycie subskrypcji w czasie.** Przydziel każdemu planowi AI tygodniowy budżet i rozłóż go na cały tydzień, aby pracowity dzień go nie wyczerpał; tanie prace (segregowanie zgłoszeń, przeglądy listy zgłoszeń, wyszukiwanie informacji) przekazuj tańszym modelom.

## Korzystanie z subagentów

- Zlecaj **subagentom** uruchamianie bramek, recenzje i wyszukiwanie informacji, podczas gdy sesja główna dalej planuje; ich wyniki wracają w postaci krótkiego podsumowania.
- **Nigdy nie recenzuj własnej zmiany** przy użyciu agenta, który ją napisał - niezależny recenzent znajduje to, co kontekst autora ukrywa.
- Używaj **silniejszego modelu do prac istotnych dla bezpieczeństwa** (ścieżki narzędzia, postprocesory, symulacja, geometria), a tańszych do sprawdzania formalności i segregowania zgłoszeń.
- Dawaj subagentom konkretne, krótkie polecenia: numer zgłoszenia lub PR-a, co sprawdzić i czego nie ruszać.

## Nie programujesz? Jak pomóc bez agenta

### Zgłoszenia to lista zadań do zrobienia

Każde zadanie do wykonania w CamCraft to otwarte [zgłoszenie na GitHubie](https://github.com/NeoTech/Camcraft/issues): błędy, funkcje, badania, dokumentacja. Nie ma osobnego planu rozwoju. Oznacza to, że pomoc trafia na listę zgłoszeń, nawet bez pisania kodu:

- **Czytaj i komentuj.** „U mnie też to występuje, na <machine>, w wersji X” lub model pokazujący problem sprawiają, że zgłoszenie łatwiej naprawić, i przesuwają je wyżej.
- **Twórz dobre zgłoszenia.** Korzystaj z szablonów (błąd, ścieżka narzędzia, UI/UX, funkcja). Dobre zgłoszenie błędu zawiera: co zrobiłeś, co się stało, czego się spodziewałeś, wersję CamCraft, twoją maszynę i sterowanie oraz plik projektu (`.cc`) lub model, jeśli możesz go udostępnić. Jeden problem na jedno zgłoszenie.
- **Sprawdzaj poprawki.** Gdy w zgłoszeniu jest napisane "fixed in PR #N" (naprawione w tym PR-ze), wypróbowanie poprawki na twojej maszynie i opisanie wyniku w komentarzu to realna pomoc.

### Pomagaj, udostępniając projekty

Części testowe są cenne: prawdziwe kształty wykrywają prawdziwe błędy. Jeśli projektujesz części (w SolidCraft lub dowolnym programie CAD):

- Udostępniaj **własne** modele lub takie, na które pozwala licencja, w zgłoszeniu dotyczącym problemu, który pokazują (dołącz plik STEP lub projekt `.cc` z tym modelem).
- Najlepsza jest część, która „powinna być łatwa, ale CamCraft ją odrzuca lub wykonuje dla niej błędne przejścia”. Napisz, czego się spodziewałeś.
- Nie przesyłaj plików CAD od producentów ani pobranych modeli, których licencja zabrania udostępniania; zamiast tego opisz kształt.

## Mam maszynę CNC - jak uruchomić ją w CamCraft?

1. **Sprawdź, co już jest.** CamCraft zawiera pliki maszyn w [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) i postprocesory (dialekty G-code) w [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak i inne. Jeśli dialekt twojego sterowania tam jest, wybierz podobny plik maszyny i ustaw przesuw osi - możesz zacząć jeszcze dziś.
2. **Jeśli brakuje twojej maszyny CNC**, utwórz zgłoszenie (lub zapytaj na Discordzie) o tytule `Machine: <make model>`, podając:
   - sterowanie i jego wersję (na przykład „Mach3”, „LinuxCNC 2.9”, „Fanuc 0i-MF”);
   - przesuw w osiach X, Y i Z oraz cale lub mm;
   - zakres prędkości obrotowej wrzeciona, zmieniacz narzędzi lub ręczną wymianę, chłodziwo, sondę impulsową;
   - których przesunięć punktu zerowego używasz (G54...);
   - krótki program, o którym wiadomo, że sterowanie go przyjmuje, napisany przez ciebie ręcznie lub wzięty z instrukcji sterowania.
3. **Pierwsze przejście to puste przejście.** Każdy nowy program uruchom nad częścią (lub w symulatorze sterowania), zanim zaczniesz skrawać metal lub drewno, i zgłoś, co zrobiło sterowanie - alarmy, linię, na której się zatrzymało, wszystko, co było nieoczekiwane.

## Clean room: z czego możemy, a z czego nie możemy korzystać

CamCraft to projekt typu clean room: powstaje wyłącznie na podstawie publicznych norm, instrukcji sterowań i maszyn, ogólnej wiedzy o obróbce skrawaniem i naszych własnych testów - nigdy na podstawie kodu ani danych wyjściowych innego produktu CAM. Dzięki temu z projektu można swobodnie korzystać i swobodnie go udostępniać. W praktyce:

- **Mile widziane:** twoje własne modele i pliki projektów; programy napisane przez ciebie ręcznie; instrukcje sterowań i maszyn; publiczne opisy G-code (RS-274, ISO 6983); pomiary i zdjęcia z twojej własnej maszyny.
- **Prosimy nie przesyłać:** kodu G-code ani postprocesorów utworzonych przez inny program CAM (na przykład Fusion 360 lub HSMWorks), ich bibliotek narzędzi, zrzutów ekranu ich okien dialogowych ani tekstu skopiowanego z ich pomocy. Nawet jako przykładu „tak to powinno wyglądać” nie możemy tego czytać. Zamiast tego opisz oczekiwane działanie własnymi słowami.

## Twój agent pomaga nie tylko w kodzie

Pytaj go, zwykłymi słowami, zawsze gdy coś stoi na przeszkodzie:

- **Wyjaśnienie kroku.** „O co prosi mnie ten komentarz z recenzji?”, „Co oznacza ten błąd?”, „Przeprowadź mnie przez to zgłoszenie”.
- **Zrzuty ekranu.** Może przyciąć zrzut ekranu do istotnego fragmentu lub wyrenderować panel CamCraft bez wyświetlania okna, za pomocą środowiska testów interfejsu - przydaje się to do obrazów „przed i po”, których wymaga zmiana w interfejsie.
- **Spisanie tego.** Przekształć to, co zobaczyłeś, w jasne zgłoszenie błędu, opis PR-a lub komentarz, ze szczegółami, których szukają recenzenci.
- **Czytanie instrukcji za ciebie.** Znajdź istotny fragment instrukcji twojego sterowania lub sprawdź krótki program G-code linia po linii.
- **Sprawdzenie przed wysłaniem.** „Czy opis mojego PR-a zawiera wszystko, czego chcą recenzenci?”

## Jeśli coś jest niejasne

1. Najpierw zapytaj swojego agenta - przeczytał zasady projektu.
2. Zapytaj na [Discordzie CamCraft](https://discord.gg/bBWjkAgX5). Żadne pytanie nie jest zbyt błahe.
3. Jeśli ta strona lub przewodnik są niejasne, to błąd: powiedz o tym na Discordzie lub utwórz zgłoszenie. Wolimy poprawić dokumentację, niż stracić pomocnika.

## Wszyscy jesteśmy wolontariuszami

Każdy poświęca tu swój własny czas i każda pomoc się liczy: komentarz, test na twojej maszynie, poprawka literówki, model pokazujący błąd, PR. Bądź cierpliwy - recenzja może potrwać kilka godzin lub dzień. Bądź życzliwy - zakładaj dobre intencje, dziękuj ludziom, a uwagi kieruj do pracy, nie do osoby. Nowi pomocnicy są zawsze mile widziani.

## FAQ

**Nie znam języka Rust. Czy mimo to mogę pomóc?** Tak. Agent pisze kod w języku Rust; ty nim kierujesz, czytasz, co według własnego opisu zrobił, i sprawdzasz, czy wynik robi to, o co prosi zgłoszenie. Wiele rodzajów pomocy w ogóle nie wymaga kodu: przetestowanie kompilacji na twojej prawdziwej maszynie i sterowaniu, przesłanie modelu i kodu G-code, w którym coś poszło źle, sprawdzenie postprocesora z instrukcją twojego sterowania, wypróbowanie wydania i opisanie, co było dla ciebie niejasne, lub ulepszenie przewodnika.

**AGENTS.md jest długi. Czy muszę go czytać?** Nie - czyta go twój agent. Zacznij od sekcji „Your first hour” (twoja pierwsza godzina) powyżej. Gdy w recenzji ktoś o coś prosi, komentarz mówi, o co i dlaczego.

**Boję się, że coś zepsuję.** Nie możesz zepsuć `main`: każda zmiana przechodzi przez PR, recenzję i testy, i bez tego nic nie trafia na maszynę. Roboczy PR, który do niczego nie prowadzi, nic nie kosztuje; zamknij go i spróbuj z innym zgłoszeniem.

**Mój agent poszedł w złym kierunku.** Zatrzymaj go, zobacz, co zmienił (`git diff`), i albo naprowadź go z powrotem, albo zacznij od nowa na świeżej gałęzi. Zgłoszenia powinny być małe: jeden błąd, jeden PR.

**Ile to kosztuje i ile zajmuje czasu?** Mała poprawka to zwykle jedna sesja agenta i godzina lub dwie twojej uwagi rozłożone na cały dzień (recenzja odbywa się, gdy robisz inne rzeczy). Na początek wybieraj zgłoszenia `effort:low` lub `effort:medium`; zużywają najmniej z twojego planu AI.

**Mój komputer jest mały lub wolny.** Pracuj nad jednym zgłoszeniem naraz w jednym worktree, zainstaluj sccache i usuwaj worktree po scaleniu ich PR-ów. Testowanie i zgłaszanie pomagają tak samo jak kod.

**Mam maszynę CNC, ale nie mam środowiska programistycznego.** Właściciele maszyn CNC to jedni z najbardziej przydatnych pomocników: prawdziwe sterowania wychwytują to, czego testy nie mogą. Zobacz sekcję „Mam maszynę CNC” powyżej i napisz na Discordzie, co masz; wysyłamy małe programy do sprawdzenia (zawsze najpierw puste przejście lub przebieg próbny).

**Czuję się przytłoczony. Od czego w ogóle zacząć?** Przywitaj się na Discordzie i powiedz nam, co masz i co lubisz robić. Ktoś wskaże ci jedną małą rzecz. Każdy, kto tu współtworzy projekt, zaczynał od jednego małego zgłoszenia.

## Gdzie rozmawiać

- [Discord CamCraft](https://discord.gg/bBWjkAgX5) - pytania, maszyny testowe, koordynacja.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft i SolidCraft, para programów CAM i CAD o otwartym kodzie źródłowym, z odnośnikami do witryny, GitHuba i pulpitu stanu każdego projektu.

Dziękujemy autorom przewodnika dla współtwórców SolidCraft, z którego zaadaptowaliśmy tutaj pomysły „najpierw zobacz, co jest otwarte”, „uruchomienie w kilka minut” i „pierwszy PR serii” (Apache-2.0).

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

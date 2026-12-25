+++
title = "Przejście z innego systemu CAM"
description = "Co można przenieść do CamCraft z obecnego systemu CAM, jak to zrobić i co trzeba wykonać od nowa."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

CamCraft odczytuje własne formaty oraz formaty neutralne. Nie odczytuje plików bibliotek narzędzi, plików projektów ani postprocesorów żadnego innego systemu CAM i nic w tym przewodniku tego od niego nie wymaga. Część i listę narzędzi przenosisz w prostych formatach, a resztę tworzysz od nowa. Ta strona opisuje ten proces, zaczynając od narzędzi.

## Aktualizacja do 0.26.0

CamCraft 0.26.0 zapisuje projekty w formacie **78**. Otwiera obsługiwane starsze projekty i konwertuje je przy wczytywaniu. Starsze kompilacje, w tym 0.25.0, odmawiają otwarcia projektu zapisanego przez 0.26.0. Zachowaj starszą kopię, jeśli inna osoba nadal potrzebuje starszej kompilacji. Ta zmiana formatu obejmuje znaczenie szerokości cięciwy w gratowaniu, kolejność tworzenia zamocowań i zapisane rezerwacje narzędzi.

Przed postprocesowaniem starszego projektu wygeneruj ponownie każdą operację **przecinania**. Rzaz leży teraz w całości po stronie pręta względem płaszczyzny odcięcia; wcześniejszego toru z pamięci podręcznej nie można przetworzyć postprocesorem, dopóki nie zostanie ponownie wygenerowany.

Późniejsze wydania ponownie zmieniały format projektu. Informacje o wydaniu wymieniają każdą zmianę, a starszy CamCraft odrzuca nowszy projekt.

W przypadku pliku **STEP** bez jednostki długości aplikacja komputerowa pyta, czy model narysowano w **millimetres** (milimetrach), czy w **inches** (calach). Wybierz zamierzoną jednostkę; wybranie Cancel niczego nie importuje. CamCraft nie zakłada już milimetrów. Import przez MCP i ze skryptu musi podawać `units` (`"mm"` lub `"in"`). Obowiązujące zasady dotyczące jednostek oraz ograniczenia dla oprawek i uchwytów obróbkowych opisuje [Jednostki i współrzędne](@/guide/reference/units-and-coordinates.md#imported-models).

## Narzędzia

Droga wygląda tak: wyeksportuj listę narzędzi z obecnego systemu CAM w neutralnej postaci (większość systemów potrafi zapisać listę narzędzi w CSV lub w arkuszu kalkulacyjnym), przyporządkuj jej kolumny do pól narzędzia w CamCraft, zapisz plik biblioteki narzędzi CamCraft i zaimportuj go.

Tabela narzędzi Tormach PathPilot (`.csv`) lub tabela Hurco WinMax (`.TCM`) nie wymaga takiego pliku: CamCraft importuje ją bezpośrednio. Zobacz [Tabele narzędzi maszyny](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Plik biblioteki narzędzi

Biblioteka narzędzi to plik JSON we własnym formacie CamCraft `camcraft-tools`, w wersji 1. Aplikacja proponuje rozszerzenie `.camtools`; nazwa `.json` też działa. Plik wygląda tak:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` musi być dokładnie taki, jak pokazano. `version` ma w tej prostej postaci wartość 1; CamCraft odczytuje wersje od 1 do 11 (narzędzie z podanym `max_chip_load` sprawia, że plik ma wersję 11). `units` jest opcjonalne, a jeśli występuje, musi mieć wartość `"mm"`: każda długość w pliku jest podana w milimetrach, niezależnie od jednostek wyświetlanych przez aplikację. Przed zapisaniem pliku przelicz na milimetry wartości z calowych kart narzędziowych.
- Każde narzędzie wymaga niepustej, niepowtarzalnej wartości `name`. Powtórzona nazwa, brak definicji lub definicja, która nie przechodzi kontroli poprawności CamCraft, powoduje odrzucenie całego pliku, a komunikat podaje nazwę błędnej pozycji; nic nie zostaje zaimportowane częściowo.
- Akceptowana jest także sama lista obiektów `{name, definition}` bez koperty.

`definition` narzędzia zawiera poniższe pola. Każde pole jest wymagane, chyba że oznaczono je jako opcjonalne; wpisz `0` tam, gdzie pole nie dotyczy danego rodzaju narzędzia:

| Pole | Znaczenie |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, rodzaje do toczenia `turning`, `groove`, `thread` i `form` oraz inne; dla rodzaju, którego tu nie wymieniono, skopiuj słowo z eksportu narzędzia tego rodzaju (patrz niżej). |
| `diameter` | Średnica skrawania, mm. Musi być większa od 0 i nie większa niż 500. |
| `corner_r` | Promień naroża, mm. `0` dla płaskiego frezu trzpieniowego; najwyżej połowa średnicy. |
| `tip_angle` | Pełny kąt wierzchołkowy w stopniach, odczytywany dla wierteł (na przykład `118`). Opcjonalne, domyślnie `0`. |
| `pitch` | Skok gwintu w mm na obrót, odczytywany dla gwintowników. Opcjonalne, domyślnie `0`. |
| `flute_len` | Długość rowków skrawających, mm. |
| `shank_d`, `shank_len` | Średnica i długość chwytu, mm. |
| `holder_d`, `holder_len` | Średnica i długość walca oprawki, mm: prosta bryła oprawki używana przy sprawdzaniu kolizji. |
| `material_group` | Etykieta tekstowa materiału, dla którego przeznaczone są sugerowane parametry skrawania. |
| `rpm`, `feed` | Sugerowana prędkość obrotowa wrzeciona (rpm) i posuw (mm/min). |

Pola opcjonalne to między innymi `flutes` (liczba ostrzy, odczytywana przy sugerowaniu posuwu na ostrze) i `number` (numer narzędzia w sterowaniu; bez niego narzędzie trafia do programu z numerem równym jego pozycji na liście).

Najszybciej zobaczysz wszystkie pola potrzebnego rodzaju, gdy dodasz w aplikacji jedno takie narzędzie, uruchomisz **Export library...** na stronie **Tool library** i otworzysz plik; eksport to czytelnie sformatowany JSON, który można przeczytać i ręcznie edytować.

### Przykład krok po kroku: z CSV do `camcraft-tools`

Załóżmy, że eksport listy narzędzi wygląda tak (długości w mm; nazwy kolumn są takie, jakie zapisuje Twój system, a przyporządkowujesz je tylko raz):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Odpowiadający mu plik CamCraft zawiera te same trzy narzędzia:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Zwróć uwagę, o czym trzeba było zdecydować przy konwersji. Kolumna `stick_out` stała się polem `shank_len`; w CSV nie ma wymiarów oprawki, więc skrypt wstawia jeden domyślny walec oprawki (tutaj 40 mm na 50 mm), który potem zastępujesz swoimi rzeczywistymi oprawkami; `tip_angle` to kąt wierzchołkowy wiertła, którego CSV nie zawierał, więc skrypt podaje 118 stopni. Sprawdź każdą z tych wartości z kartą narzędziową.

Konwersję wykonuje krótki skrypt. To Python 3, bez dodatkowych pakietów:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Uruchom go poleceniem `python convert.py tools.csv shop.camtools`. Jeśli karta narzędziowa jest w calach, w skrypcie pomnóż długości przez 25.4 i posuwy (cale na minutę) przez 25.4. Sprawdź wynik skryptu, importując go: CamCraft odrzuca plik, którego nie rozumie, i podaje narzędzie oraz pole, w którym jest błąd.

### Importowanie biblioteki

Na stronie **Tool library** wybierz **Import library...** i wskaż plik. Wybór trybu obok przycisku określa, co zrobić z nazwami, które dokument już zawiera:

- **Add (rename duplicates)**: nigdy nie nadpisuje. Narzędzie identyczne z już posiadanym jest pomijane; narzędzie o tej samej nazwie, które się różni, zostaje dodane pod nową nazwą, na przykład `Name (2)`.
- **Update same-named**: narzędzie o tej samej nazwie przejmuje na miejscu definicję z pliku i zachowuje swój numer narzędzia, więc operacje, które go używają, pozostają z nim powiązane i są oznaczone jako nieaktualne, dopóki ich nie wygenerujesz ponownie. Nazwy, których brakuje w dokumencie, są dodawane.
- **Replace library**: plik staje się całym zestawem narzędzi dokumentu. Narzędzia, których brakuje w pliku, są usuwane; jeśli któregoś z nich używa operacja, cały import zostaje odrzucony i nic się nie zmienia.

Import raportuje, co zrobił (dodane, przemianowane, pominięte, zaktualizowane, a dla Replace także usunięte), i każdy import to jeden krok cofania. Ten sam import jest dostępny ze skryptu jako `cam.importTools(path, "add" | "update" | "replace")`, a `cam.exportTools(path)` zapisuje narzędzia dokumentu z powrotem do pliku biblioteki, który jest też wygodną kopią zapasową. Skrypt uruchamia się poleceniem `camcraft-cli script`; dostępne polecenia skryptowe wymieniono w `assets/scripts/cam.d.ts`.

### Oprawki

Narzędzie ma na początku zwykły walec oprawki wyznaczony przez `holder_d` i `holder_len`. Narzędzie może też mieć narysowany profil oprawki lub wstawiony model oprawki, ustawiany w sekcji Body edytora narzędzia (**Import body...**). Plik biblioteki przenosi takie bryły pod kluczem `body` i domyślnie je importuje (`holders` ma w `cam.importTools` wartość true; podaj `false`, aby je pominąć, a podsumowanie policzy wtedy pominięte oprawki). Model oprawki zaimportowany z pliku STEP od dostawcy podlega tym samym kontrolom jednostek i położenia, które opisano w [przewodniku po uchwytach obróbkowych od dostawców](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Sprawdź przed obróbką

Po zaimportowaniu porównaj kilka narzędzi z kartą narzędziową: średnicę, długość rowków, wysięg i numer narzędzia. Najważniejsze są numery narzędzi. Narzędzie bez `number` trafia do programu z numerem równym jego pozycji na liście, a CamCraft odmawia wygenerowania postprocesorem programu, w którym dwa narzędzia otrzymałyby ten sam numer.

## Modele

Wczytaj część poleceniem **File > Model**. Preferowanym formatem jest STEP; akceptowane są też siatki STL i OBJ. Model jest przechowywany w milimetrach. Plik STEP, który deklaruje cale, jest odczytywany w calach i wyświetlany w milimetrach, dlatego sprawdź jeden znany wymiar z rysunkiem: jeśli różni się 25.4 razy, popraw plik, zanim przejdziesz dalej.

Model STEP jest przekształcany w siatkę trójkątów. Ograniczeniem tej siatki jest budżet ścianek STEP, domyślnie 30 milionów trójkątów. Model zbyt duży dla tego budżetu jest importowany w postaci zredukowanej, a CamCraft informuje, jak dokładnie przybliżono jego powierzchnie: kontrole względem niego są ostrzejsze, a operacje na modelu zbyt zgrubnym, by go sprawdzić, są odrzucane na etapie postprocesora. Aby to usunąć, zaimportuj model ponownie z większym budżetem: przed importem ustaw **STEP facet budget (next import)** na stronie modelu albo przekaż budżet ze skryptu, `cam.import(path, name, facetBudget)`. W obu przypadkach przyjmowane są wartości od 1 000 do 60 000 000.

## Maszyny i postprocesory

W **Setup** wybierz wbudowaną maszynę i postprocesor najbliższe Twojej maszynie; zobacz [Zamocowania](@/guide/set-up/setups.md) i [Postprocesing](@/guide/check-and-post/posting.md). CamCraft dostarcza pliki maszyn (`.mch`) dla ogólnych frezarek, tokarki i centrum tokarsko-frezarskiego (tokarki z narzędziami napędzanymi) oraz dla kilku maszyn Tormach i innych, a także postprocesory (skrypty `.cps`) dla Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera i Fanuc Lathe. Dla maszyny, która nie ma takiego pliku, przewodnik dla współtwórców [Wdrażanie maszyny](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) opisuje, co zapisuje plik maszyny i skąd pochodzą zawarte w nim dane.

Postprocesora z obecnego systemu nie da się przenieść, a jego danych wyjściowych nie należy kopiować. Odtwórz maszynę w pliku `.mch` na podstawie instrukcji swojej maszyny i użyj lub napisz postprocesor CamCraft. Z plików maszyn i postprocesorów innego systemu nic nie jest importowane.

Pierwszy program wygenerowany przez CamCraft dla maszyny sprawdza się jak przy każdym nowym postprocesorze: przeczytaj G-code, wykonaj przebieg próbny z wyłączonym wrzecionem i podniesioną osią Z, a następnie uruchom go blok po bloku, zanim cokolwiek obrobi. Przejście kontroli CamCraft nie jest świadectwem, że Twoja maszyna jest bezpieczna.

## Pojęcia

Twój obecny system ma dla nich własne nazwy; w CamCraft są to:

| Pojęcie | W CamCraft |
|---|---|
| Sposób zamocowania i orientacja części | **Zamocowanie**, w razie potrzeby z własną maszyną i postprocesorem |
| Układ współrzędnych przedmiotu obrabianego | **Przesunięcie punktu zerowego** zamocowania, ustawiane w **Setup > Origin** |
| Surowy materiał | **Stock**, który może być przejęty z wcześniejszego zamocowania |
| Krok skrawania | **operation** na liście zamocowania |
| Narzędzie skrawające | **tool** w bibliotece narzędzi, z numerem w sterowaniu |
| Generator pliku NC | **Postprocesor** (`.cps`), uruchamiany z danymi maszyny z pliku `.mch` |

CamCraft odmawia wygenerowania kodu postprocesorem, gdy nie potrafi wykazać, że program jest bezpieczny względem znanych mu modelu, półfabrykatu, uchwytów obróbkowych i danych maszyny. Może się to wydawać bardziej rygorystyczne niż to, do czego przywykłeś; zobacz [Kiedy CamCraft odmawia](@/guide/reference/refusals.md).

## Czego nie da się przenieść

Istniejące tory narzędzia i programy NC nie są importowane. Operacje generuje się od nowa w CamCraft na podstawie części, a program ponownie przechodzi przez postprocesor. Posuwy, prędkości obrotowe i wszystkie parametry operacji wprowadza się od nowa; trzymaj przy tym obok ekranu starą kartę ustawczą. Maszyny i postprocesory tworzy się od nowa, jak opisano powyżej.

## Lista kontrolna pierwszego zlecenia

1. Zainstaluj i sprawdź aplikację ([Instalacja](@/guide/getting-started/install.md), [Pierwsze uruchomienie](@/guide/getting-started/first-run.md)).
2. Zaimportuj listę narzędzi i porównaj ją ze swoim arkuszem narzędziowym.
3. Zaimportuj część i sprawdź jeden wymiar wraz z jego jednostką.
4. Ustaw maszynę, postprocesor, półfabrykat i przesunięcie punktu zerowego ([Zamocowania](@/guide/set-up/setups.md)).
5. Dodaj operacje i wygeneruj je; przeczytaj komunikaty diagnostyczne.
6. Uruchom postprocesor ([Postprocesing](@/guide/check-and-post/posting.md)). Odmowa to wynik, a nie usterka: przeczytaj ją ([Odmowy](@/guide/reference/refusals.md)).
7. Przeczytaj G-code. Wykonaj przebieg próbny na sucho z wyłączonym wrzecionem i podniesioną osią Z, a następnie, przed cięciem materiału, uruchom program na sterowaniu w trybie blok po bloku.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28pl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28pl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

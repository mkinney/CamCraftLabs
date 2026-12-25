> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Używanie pliku STEP uchwytu obróbkowego lub imadła od producenta

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

Producenci płyt mocujących, płyt podstawowych i imadeł modułowych publikują modele STEP swojego osprzętu. Ta strona pokazuje, jak wczytać taki model do CamCraft jako uchwyt obróbkowy, obrócić go do właściwej orientacji, umieścić na maszynie i zapisać w bibliotece uchwytów. Poniższe etykiety to te, które wyświetla aplikacja.

## 1. Otwórz model: jednostki i skala

1. Wybierz **File > Model** (Ctrl+O) i wskaż plik `.step` (lub `.stp`).
2. Plik STEP, który deklaruje cale, jest odczytywany w calach i wyświetlany w milimetrach. Sprawdź jeden znany wymiar z rysunkiem producenta (na przykład całkowitą długość płyty). Jeśli różni się on 25.4 raza, jednostka w pliku nie jest taka, jak podaje rysunek; zanim przejdziesz dalej, poproś producenta o model metryczny lub poprawiony.
3. Strona **Post** zamocowania ma wybór **Program units**: **Millimeters** lub **Inches**. Zmienia on sposób wyświetlania i wpisywania liczb oraz jednostkę programu generowanego przez postprocesor. Sam model jest zawsze przechowywany w milimetrach.
4. Złożenie STEP, które przez swoje wystąpienia przesuwa, obraca lub powiela część, jest odrzucane, a komunikat podaje nazwę bryły. CamCraft nie stosuje jeszcze rozmieszczeń ze złożeń (#6707). Przed #6707 taka część była wczytywana w niewłaściwym miejscu albo tylko w jednym egzemplarzu. Poproś producenta o model w postaci jednej części albo wyeksportuj go z programu CAD jako jedną część bez struktury złożenia.

## 2. Ustaw go tak, aby stał na stole

Model musi stać na stole maszyny powierzchnią montażową w dół.

1. Zaznacz zaimportowany model w drzewie przeglądarki, aby otworzyć jego stronę **Model**. Przyciski **Turn X+ / X- / Y+ / Y- / Z+ / Z-** obracają model o ćwierć obrotu wokół osi globalnych i działają od razu.
2. Dla dowolnego innego kąta wpisz **Tilt about X (roll)**, **Tilt about Y (pitch)** i **Turn about Z (yaw)** w stopniach (oraz **X**, **Y**, **Z**, aby go przesunąć), a następnie naciśnij **Apply**. Każda zmiana to jeden krok cofania. (Obroty i elementy sterowania **Align WCS (3-2-1)** na **Setup > Origin** przesuwają układ współrzędnych obrabianego przedmiotu danego zamocowania, a nie model. Nie używaj ich do stawiania uchwytu obróbkowego.)
3. Zanim przejdziesz dalej, obejrzyj model od góry: część powinna stać tak, jak będzie stać na maszynie.

## 3. Oznacz go jako uchwyt obróbkowy

1. W drzewie przeglądarki otwórz menu modelu i wybierz **Use as fixture** (lub **Stop using as fixture**, aby to cofnąć).
2. Uchwyt obróbkowy jest sprawdzany pod kątem kolizji ze ścieżkami narzędzia. Nie jest obrabiany: CamCraft odrzuca operację, której źródłem jest uchwyt obróbkowy.
3. Aby dodać uchwyt obróbkowy bezpośrednio z pliku, otwórz węzeł **Fixtures** danego zamocowania i wybierz **Import fixture…**.

## 4. Umieść go na maszynie

1. Otwórz **Setup > Setups**, znajdź uchwyt obróbkowy w sekcji **Fixtures** i w jego wierszu wybierz **Locate part…**.
2. Wybierz od jednego do trzech przylegań: ścianę lub wierzchołek części, a następnie ścianę lub wierzchołek uchwytu obróbkowego, na którym spoczywa. Typowe przylegania to dno, stała szczęka i zderzak (trzy punkty, 3-2-1).
3. W razie potrzeby ustaw odsunięcie w milimetrach lub obrót w stopniach, a następnie wybierz **Apply locate**. CamCraft odrzuca rozmieszczenie, które umieszcza część wewnątrz uchwytu obróbkowego, i podaje przyczynę.
4. To samo rozmieszczanie można rozpocząć z wiersza **Locate in fixture** części na stronie modelu.

## 5. Zapisz go w bibliotece i użyj ponownie

1. W węźle **Fixtures** danego zamocowania wybierz **Save fixture to library…**. CamCraft pyta przed zastąpieniem pozycji o tej samej nazwie.
2. W innym zamocowaniu lub dokumencie otwórz węzeł **Fixtures**, wybierz **Insert from library…**, a następnie wskaż pozycję.

## 6. Ograniczenia, o których warto wiedzieć

- **Niezmienne rozwarcie szczęk.** Model imadła od producenta ma jedno rozwarcie szczęk. Zamodeluj go z rozwarciem, którego będziesz używać, albo użyj wbudowanych imadeł parametrycznych (dodanych w PR #802, #788).
- **Siatka otworów płyty mocującej.** Wbudowane płyty mocujące umieszczają uchwyty obróbkowe na siatce otworów w jednym kroku (dodane w PR #823, #819). Aby umieścić uchwyt, który nie znajduje się na siatce płyty, użyj **Locate part…**.
- **Sprawdź odstępy bezpieczeństwa.** Model jest tylko tak dokładny, jak plik od producenta. Przed pierwszym przejściem sprawdź odstęp bezpieczeństwa na rzeczywistym osprzęcie.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

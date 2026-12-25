> **Praca w toku.** To jest podgląd tłumaczenia, a nie oficjalna dokumentacja. Właściwą dokumentację znajdziesz pod adresem <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Tworzenie motywu

> Ta strona jest tłumaczeniem maszynowym. Nie sprawdził go jeszcze żaden rodzimy użytkownik języka. Jeśli różni się od strony angielskiej, obowiązuje strona angielska.

`assets/themes/theme.json.example` zawiera listę wszystkich ustawień, które może określać plik motywu. Każde ustawienie ma swoją wartość domyślną (motyw ciemny).

1. Skopiuj `theme.json.example` pod nową nazwą kończącą się na `.json`, w tym samym folderze. Aplikacja pokazuje na liście tylko pliki `.json`, więc przykładu nigdy na niej nie ma.
2. Zmień `descriptor.name`. Ustaw `base` na `dark` lub `light`.
3. Zmień wartości, które chcesz. Usuń ustawienia, których nie chcesz zmieniać: ustawienie pominięte w pliku zachowuje wartość z `base`. Jest jeden wyjątek: kolory kostki widoku, znacznika, osi i najechania wskaźnikiem (od `cube_edge` do `viewport_hover`) zależą od `viewport`. Jeśli `viewport` sprawia, że widok 3D jest jasny przy ciemnej bazie albo ciemny przy jasnej bazie, każdy z tych kolorów pominięty w pliku przyjmuje wartość z drugiego wbudowanego motywu.
4. Wybierz motyw w przełączniku motywów.

Program wczytujący odrzuca plik, podając jego nazwę, gdy kolor nie ma postaci `#rrggbb` ani `#rrggbbaa`, gdy nazwa ustawienia jest nieznana lub gdy tekst jest nieczytelny na swoim tle. Wartość geometrii spoza zakresu jest ograniczana do tego zakresu.

## Kolory (`colors`)

| Ustawienie | Co zmienia |
|---|---|
| `ink` | Tło okien i paneli |
| `ink_alt` | Tło wstążki, przeglądarki i nagłówków |
| `well` | Pola wprowadzania i puste zagłębienia |
| `text` | Tekst podstawowy |
| `text_dim` | Tekst drugorzędny |
| `text_faint` | Tekst nieaktywny i tekst podpowiedzi |
| `border` | Linie między obszarami |
| `accent` | Kolor wyróżnienia zaznaczenia i najechania wskaźnikiem |
| `accent_hover` | Kolor wyróżnienia, gdy wskaźnik jest nad elementem |
| `field_bg` | Tło pola wprowadzania |
| `field_hover` | Tło pola wprowadzania pod wskaźnikiem |
| `field_active` | Tło pola wprowadzania podczas jego edycji |
| `selection_bg` | Zaznaczenie tekstu i podświetlenie na otwartej liście |
| `selection_stroke` | Obrys zaznaczenia |
| `viewport` | Tło widoku 3D |
| `ribbon_ink` | Kolor zwykłego glifu na wstążce |
| `handle_shade` | Cień pod uchwytem przesuwania lub obracania, pod jego odczytem i pod triadami początku układu |
| `handle_text` | Tekst odczytu uchwytu przesuwania lub obracania w widoku 3D |
| `pick_rim` | Obwódka wskazanego punktu w widoku 3D |
| `cube_edge` | Obrys ściany kostki widoku i przycisku nawigacji |
| `cube_label` | Etykieta ściany kostki widoku |
| `cube_glyph_on` | Glif włączonego przycisku nawigacji |
| `cube_glyph_off` | Glif wyłączonego przycisku nawigacji |
| `viewport_hint` | Podpowiedź dotycząca sterowania widokiem w rogu widoku 3D |
| `marker_stem` | Trzonek znacznika narzędzia podczas odtwarzania |
| `marker_ring` | Pierścień znacznika narzędzia podczas odtwarzania |
| `marker_dot` | Środkowa kropka znacznika narzędzia podczas odtwarzania |
| `axis_x` | Oś X przycisku Axes i uchwytu |
| `axis_y` | Oś Y przycisku Axes i uchwytu |
| `axis_z` | Oś Z przycisku Axes i uchwytu |
| `viewport_hover` | Kropka najechania wskaźnikiem na kostce widoku i wskazywana nim fasetka obrabianej części |
| `overlay_panel` | Tło panelu postępu generowania nad widokiem 3D |
| `overlay_edge` | Obrys panelu postępu generowania |
| `overlay_text` | Tekst panelu postępu generowania oraz ramka i tekst podpowiedzi o upuszczeniu pliku |
| `overlay_track` | Tor paska postępu generowania |
| `drop_veil` | Zasłona na widoku 3D, gdy plik jest przeciągany nad oknem |
| `empty_hint` | Tekst pustego widoku 3D |
| `pick_halo` | Ciemna poświata pod wybraną krawędzią i przy wskazaniu kursorem wiersza na liście Geometry |
| `plate_hole` | Krzyżyki otworów oraz nazwy wierszy i kolumn płyty mocującej |
| `plate_dowel` | Romby kołków ustalających płyty mocującej |
| `gcode_line` | Ruch z wybranej linii G-code w widoku 3D |
| `tool_ground` | Tło podglądów narzędzia, oprawki i profilu |
| `tool_axis` | Oś symetrii w podglądzie narzędzia |
| `tool_grid` | Linie poziomów w podglądzie profilu narzędzia |
| `tool_flute` | Pas skrawający w podglądzie narzędzia |
| `tool_shank` | Chwyt w podglądzie narzędzia i na miniaturze w bibliotece |
| `tool_body` | Korpus oprawki w podglądzie narzędzia lub oprawki |
| `tool_edge` | Obrys w podglądzie narzędzia lub oprawki |
| `tool_holder` | Obrys oprawki w profilu narzędzia i w podglądzie narzędzia; jej wypełnienie ma ten kolor i jest częściowo przezroczyste |
| `tool_note` | Uwagi i etykiety w podglądach narzędzia i oprawki |
| `tool_dim` | Linie wymiarowe w widokach oprawki i w widokach z boku |
| `thumb_flute` | Część skrawająca na miniaturze w bibliotece narzędzi |
| `tool_model_flute` | Część skrawająca (rowki wiórowe) w podglądzie 3D narzędzia, cieniowana przez światło |
| `tool_model_shank` | Chwyt w podglądzie 3D narzędzia, cieniowany przez światło |
| `tool_model_holder` | Oprawka w podglądzie 3D narzędzia, cieniowana przez światło |
| `bad_ink` | Odrzucona wartość lub frez, który nie może pracować: tekst i obrys |
| `warn_ink` | Ostrzeżenie dotyczące zespołu narzędziowego |
| `mount_axis` | Oś wrzeciona na stronie korpusu narzędzia oraz strzałka kierunku wzdłużnego tokarki |
| `mount_radial` | Radialna strzałka tokarki na stronie korpusu narzędzia |
| `mount_tip` | Punkt wierzchołka narzędzia na stronie korpusu narzędzia |
| `mount_origin` | Pierścień początku układu modelu na stronie korpusu narzędzia |
| `mount_hint` | Tekst podpowiedzi wyboru na stronie korpusu narzędzia |
| `close_hover` | Wypełnienie przycisku zamykania pływającego okna po wskazaniu go kursorem |
| `close_ink` | Krzyżyk na przycisku zamykania wskazanym kursorem |

Motyw nie ustawia kolorów, które niosą znaczenie: kolorów ocen symulacji (czysto, resztki, wcięcie w materiał, nieocenione), rodzajów ruchu (posuw, szybki ruch, zagłębianie), zaznaczenia, ról granic oraz tekstów ostrzeżeń, błędów i braków na stronach. Każdy tryb widzenia barw (View preferences) ma własny stały zestaw, a każdy zestaw jest testowany tak, aby te kolory pozostawały rozróżnialne dla danego rodzaju wzroku. Plik motywu z takim kluczem jest odrzucany z komunikatem "unknown token" (nieznany token).

## Geometria (`geometry`, w punktach)

Aby powiększyć lub pomniejszyć cały interfejs, nie zmieniaj tych rozmiarów. Użyj **Settings > Appearance > UI scale** (od 75 % do 250 %) albo Ctrl+Plus, Ctrl+Minus i Ctrl+0. Skala interfejsu zmienia jednocześnie tekst, ikony i odstępy, a aplikacja zapamiętuje ją na następne uruchomienie.

| Ustawienie | Co zmienia | Zakres |
|---|---|---|
| `radius_widget` | Promień naroża elementów sterowania i komórek wstążki | od 0 do 12 |
| `radius_window` | Promień naroża okien | od 0 do 24 |
| `radius_menu` | Promień naroża menu i list | od 0 do 24 |
| `item_spacing_x`, `item_spacing_y` | Odstęp między elementami | od 0 do 32 |
| `button_padding_x`, `button_padding_y` | Wewnętrzny margines przycisku | od 0 do 32 |
| `control_height` | Minimalna wysokość pola wprowadzania | od 12 do 64 |
| `row_height` | Wysokość wiersza drzewa przeglądarki | od 12 do 64 |
| `cell_h` | Wysokość komórki wstążki | od 24 do 96 |
| `cell_w` | Największa szerokość komórki wstążki | od 24 do 96 |
| `glyph_px` | Bok ikony na wstążce | od 8 do 64 |
| `font_label` | Podpis pod ikoną na wstążce | od 6 do 32 |
| `font_label_min` | Najmniejszy rozmiar podpisu na wstążce, który jest za długi dla swojej komórki. Nigdy nie jest większy niż `font_label` | od 6 do 32 |
| `font_caption` | Podpis grupy na wstążce | od 6 do 32 |
| `font_row` | Etykieta wiersza przeglądarki | od 6 do 32 |
| `font_row_suffix` | Przyrostek wiersza przeglądarki | od 6 do 32 |
| `ribbon_tab_h` | Wysokość rzędu kart wstążki | od 12 do 48 |
| `ribbon_cell_top_gap` | Odstęp od rzędu kart do komórek | od 0 do 24 |
| `ribbon_caption_gap` | Odstęp od ramki komórki do rzędu podpisów | od 0 do 24 |
| `ribbon_caption_row_h` | Wysokość rzędu podpisów | od 12 do 48 |
| `ribbon_bottom_gap` | Odstęp pod rzędem podpisów | od 0 do 24 |
| `tree_glyph_px` | Bok ikony w drzewie przeglądarki | od 8 do 64 |
| `tree_inset_x` | Lewe wcięcie korzenia drzewa przeglądarki | od 0 do 32 |
| `tree_indent` | Wcięcie dla każdego poziomu drzewa przeglądarki | od 0 do 32 |
| `tree_eye_reserve` | Szerokość zarezerwowana na ikonę oka (widoczność) w wierszu przeglądarki | od 12 do 64 |
| `tree_pad_x`, `tree_pad_y` | Wewnętrzny margines nagłówka i wiersza przeglądarki | od 0 do 32 |
| `tree_suffix_gap` | Odstęp od etykiety wiersza przeglądarki do jej przyrostka | od 0 do 32 |
| `tree_header_boost` | Dodatkowy rozmiar czcionki nagłówka przeglądarki | od 0 do 12 |
| `highlight_stroke_px` | Grubość aktywnej kreski (linii) interfejsu, linii podświetlenia wiersza i linii miejsca upuszczenia | od 0.5 do 8 |
| `window_margin` | Odstęp między krawędzią pływającego okna a jego zawartością | od 0 do 24 |
| `status_h` | Wysokość dolnego paska stanu | od 16 do 64 |
| `ribbon_tab_pad_x` | Odstęp po każdej stronie nazwy karty wstążki | od 2 do 32 |
| `ribbon_tab_gap` | Odstęp między dwiema kartami wstążki | od 0 do 24 |
| `ribbon_tab_stroke` | Grubość podkreślenia aktywnej karty wstążki | od 1 do 8 |

Przyciski i etykiety grup na wstążce mają rozmiary ze wstążki zestawu SolidCraft (#5889). Ustawienia `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` i `ribbon_bottom_gap` nadal wczytują się z pliku motywu, ale wstążka ich nie używa.

Ustawienia kart operacji `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` i `font_op_tab` już nie istnieją (#5962). Plik motywu, który je zawiera, nadal się wczytuje. CamCraft je ignoruje i odnotowuje każde z nich.

---

**Zaproponuj zmianę:** [popraw tłumaczenie](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28pl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c) lub [popraw tekst angielski](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28pl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=pl&commit=c39e07785e426121553c175251da5c02a643dd0c).

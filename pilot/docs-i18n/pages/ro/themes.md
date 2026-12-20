> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația reală, mergeți la <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Face o temă

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă se deosebește de pagina în engleză, pagina în engleză este cea corectă.

`assets/themes/theme.json.example` listează fiecare setare pe care un fișier de temă o poate seta. Fiecare setare are valoarea ei implicită (tema închisă la culoare).

1. Copiază `theme.json.example` într-un nume nou care se termină în `.json`, în același dosar. Aplicația listează doar fișiere `.json`, așa că nu listează niciodată exemplul.
2. Schimbă `descriptor.name`. Setează `base` la `dark` sau `light`.
3. Schimbă valorile pe care le vrei. Șterge setările pe care nu vrei să le schimbi: o setare pe care fișierul o omite păstrează valoarea lui `base`. Există o excepție: cubul de vedere, markerul, axa și culorile de hover (`cube_edge` până la `viewport_hover`) urmează `viewport`. Dacă `viewport` face vederea 3D deschisă pe o bază închisă, sau închisă pe o bază deschisă, fiecare dintre aceste culori pe care fișierul le omite ia valoarea celeilalte teme încorporate.
4. Selectați tema în comutatorul de teme.

Încărcătorul refuză un fișier pe nume când o culoare nu este `#rrggbb` sau `#rrggbbaa`, când un nume de setare nu este cunoscut sau când textul nu este lizibil pe fondul lui. O valoare de geometrie în afara intervalului ei este limitată la interval.

## Culori (`colors`)

| Setare | Ce schimbă |
|---|---|
| `ink` | Fondul ferestrei și al panoului |
| `ink_alt` | Fondul panglicii, al browserului și al antetului |
| `well` | Câmpuri de introducere și cavități goale |
| `text` | Textul corpului |
| `text_dim` | Text secundar |
| `text_faint` | Text dezactivat și de indiciu |
| `border` | Linii între zone |
| `accent` | Accentul selecției și al hover-ului |
| `accent_hover` | Accentul când indicatorul este peste el |
| `field_bg` | Fondul câmpului de introducere |
| `field_hover` | Fondul câmpului de introducere sub indicator |
| `field_active` | Fondul câmpului de introducere când este editat |
| `selection_bg` | Selecția de text și evidențierea listei deschise |
| `selection_stroke` | Conturul unei selecții |
| `viewport` | Fondul zonei de vedere 3D |
| `ribbon_ink` | Culoarea unei glife simple a panglicii |
| `handle_shade` | Umbra sub un mâner de mișcare sau rotire, citirea lui și triadele de origine |
| `handle_text` | Textul citirii unui mâner de mișcare sau rotire în vederea 3D |
| `pick_rim` | Bordura unui punct ales în vederea 3D |
| `cube_edge` | Conturul unei fețe a cubului de vedere și al unui buton de navigare |
| `cube_label` | Eticheta unei fețe a cubului de vedere |
| `cube_glyph_on` | Glifa unui buton de navigare activat |
| `cube_glyph_off` | Glifa unui buton de navigare dezactivat |
| `viewport_hint` | Indiciu de control în colțul zonei de vedere 3D |
| `marker_stem` | Tulpina markerului sculei în timpul redării |
| `marker_ring` | Inelul markerului sculei în timpul redării |
| `marker_dot` | Punctul de centru al markerului sculei în timpul redării |
| `axis_x` | Axa X a butonului Axes și a unui mâner |
| `axis_y` | Axa Y a butonului Axes și a unui mâner |
| `axis_z` | Axa Z a butonului Axes și a unui mâner |
| `viewport_hover` | Punct de hover pe cubul de vedere și fațeta evidată a piesei prelucrate |
| `overlay_panel` | Fondul panoului de progres a generării peste vederea 3D |
| `overlay_edge` | Conturul panoului de progres a generării |
| `overlay_text` | Textul panoului de progres a generării și cadrul și textul indiciului de aruncare a fișierului |
| `overlay_track` | Urmă pentru bara de progres a generării |
| `drop_veil` | Veil peste vederea 3D când un fișier este tras peste fereastră |
| `empty_hint` | Textul din zona de vedere 3D goală |
| `pick_halo` | Halo închis sub o muchie aleasă și sub hover-ul rândului din lista Geometry |
| `plate_hole` | Crucile găurilor și numele rândurilor și coloanelor unei plăci de dispozitiv de prindere |
| `plate_dowel` | Diamondurile de știft ale unei plăci de dispozitiv de prindere |
| `gcode_line` | Mișcarea liniei G-code selectate, în vederea 3D |
| `tool_ground` | Fondul previzualizărilor de sculă, portsculă și profil |
| `tool_axis` | Linia de centru a unei previzualizări de sculă |
| `tool_grid` | Liniile de nivel ale previzualizării profilului sculei |
| `tool_flute` | Banda de așchiere a unei previzualizări de sculă |
| `tool_shank` | Coada unei previzualizări de sculă și a unei miniaturi de bibliotecă |
| `tool_body` | Corpul portsculei unei previzualizări de sculă sau de portsculă |
| `tool_edge` | Conturul unei previzualizări de sculă sau de portsculă |
| `tool_holder` | Conturul portsculei în profilul sculei și în previzualizarea sculei; umplerea lui este această culoare, parțial transparentă |
| `tool_note` | Note și etichete în previzualizările de sculă și de portsculă |
| `tool_dim` | Liniile de cotă ale portsculei și ale vederilor laterale |
| `thumb_flute` | Piesa de așchiere a unei miniaturi de bibliotecă de scule |
| `tool_model_flute` | Piesa de așchiere (canale elicoidale) a previzualizării 3D a sculei, umbrită de lumină |
| `tool_model_shank` | Coada previzualizării 3D a sculei, umbrită de lumină |
| `tool_model_holder` | Portscula previzualizării 3D a sculei, umbrită de lumină |
| `bad_ink` | O valoare refuzată sau o sculă care nu poate lucra: text și contur |
| `warn_ink` | O avertizare a ansamblului de scule |
| `mount_axis` | Axă a arborelui principal a paginii corpului sculei și săgeata axială a strunjitorului |
| `mount_radial` | Săgeată radială a strunjitorului a paginii corpului sculei |
| `mount_tip` | Punctul vârfului sculei a paginii corpului sculei |
| `mount_origin` | Inelul de origine al modelului a paginii corpului sculei |
| `mount_hint` | Textul indiciului de alegere a paginii corpului sculei |
| `close_hover` | Umplutura de hover a butonului de închidere al unei ferestre plutitoare |
| `close_ink` | Crucea de pe un buton de închidere evidat |

O temă nu setează culorile care poartă un sens: culorile de verdict ale unei simulări (curat, adaos de prelucrare, gouge, nejuducat), tipurile de mișcare (avans, deplasare rapidă, pătrundere), selecția, rolurile de limitare și textul de avertizare, eroare și lipsă al paginilor. Fiecare mod de vedere a culorilor (View preferences) are ansamblul lui fix și fiecare ansamblu este testat astfel încât aceste culori rămân despărțite pentru acel ochi. Un fișier de temă cu o astfel de cheie este refuzat cu "unknown token".

## Geometrie (`geometry`, în puncte)

Pentru a face întreaga interfață mai mare sau mai mică, nu schimbați aceste dimensiuni. Folosiți **Settings > Appearance > UI scale** (75 % până la 250 %), sau Ctrl+Plus, Ctrl+Minus și Ctrl+0. Scara UI schimbă textul, pictogramele și distanțarea împreună, iar aplicația o păstrează pentru următoarea pornire.

| Setare | Ce schimbă | Interval |
|---|---|---|
| `radius_widget` | Raza de colț a controlurilor și a celulelor panglicii | de la 0 la 12 |
| `radius_window` | Raza de colț a ferestrelor | de la 0 la 24 |
| `radius_menu` | Raza de colț a meniurilor și listelor | de la 0 la 24 |
| `item_spacing_x`, `item_spacing_y` | Distanța dintre elemente | de la 0 la 32 |
| `button_padding_x`, `button_padding_y` | Spațiul interior al butoanelor | de la 0 la 32 |
| `control_height` | Înălțimea minimă a unui câmp de introducere a datelor | de la 12 la 64 |
| `row_height` | Înălțimea unui rând din arborele browserului | de la 12 la 64 |
| `cell_h` | Înălțimea unei celule a panglicii | de la 24 la 96 |
| `cell_w` | Lățimea maximă a unei celule a panglicii | de la 24 la 96 |
| `glyph_px` | Marginea glifei panglicii | de la 8 la 64 |
| `font_label` | Legenda de sub o glifă a panglicii | de la 6 la 32 |
| `font_label_min` | Dimensiunea minimă a unei legende de panglică prea lungă pentru celula ei. Nu este niciodată mai mare decât `font_label` | de la 6 la 32 |
| `font_caption` | Legenda grupului din panglică | de la 6 la 32 |
| `font_row` | Eticheta rândului browserului | de la 6 la 32 |
| `font_row_suffix` | Sufixul rândului browserului | de la 6 la 32 |
| `ribbon_tab_h` | Înălțimea rândului de filă al panglicii | de la 12 la 48 |
| `ribbon_cell_top_gap` | Distanța de la rândul de filă la celule | de la 0 la 24 |
| `ribbon_caption_gap` | Distanța de la caseta celulei la rândul legendei | de la 0 la 24 |
| `ribbon_caption_row_h` | Înălțimea rândului legendei | de la 12 la 48 |
| `ribbon_bottom_gap` | Distanța de sub rândul legendei | de la 0 la 24 |
| `tree_glyph_px` | Marginea unei glife din arborele browserului | de la 8 la 64 |
| `tree_inset_x` | Spațiul din stânga lăsat al rădăcinii arborelui browserului | de la 0 la 32 |
| `tree_indent` | Indentarea pentru fiecare nivel al arborelui browserului | de la 0 la 32 |
| `tree_eye_reserve` | Lățimea păstrată pentru ochiul de vizibilitate al unui rând de browser | de la 12 la 64 |
| `tree_pad_x`, `tree_pad_y` | Spațiul interior al unui antet și al unui rând de browser | de la 0 la 32 |
| `tree_suffix_gap` | Distanța de la eticheta unui rând de browser la sufixul lui | de la 0 la 32 |
| `tree_header_boost` | Dimensiunea suplimentară a fontului unui antet de browser | de la 0 la 12 |
| `highlight_stroke_px` | Lățimea liniei unei reguli active, a unui rând evidențiat și a unei ținte de plasare | de la 0.5 la 8 |
| `window_margin` | Spațiul dintre marginea unei ferestre plutitoare și conținutul ei | de la 0 la 24 |
| `status_h` | Înălțimea benzii de stare de jos | de la 16 la 64 |
| `ribbon_tab_pad_x` | Spațiu pe fiecare parte a unui nume de filă din panglică | de la 2 la 32 |
| `ribbon_tab_gap` | Distanța dintre două file din panglică | de la 0 la 24 |
| `ribbon_tab_stroke` | Grosimea liniei de sub fila activă a panglicii | de la 1 la 8 |

Butoanele și etichetele grupurilor panglicii folosesc dimensiunile panglicii din kitul SolidCraft (#5889). Setările `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` și `ribbon_bottom_gap` se încarcă încă dintr-un fișier de temă, dar panglica nu le folosește.

Setările de filă ale operației `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` și `font_op_tab` nu mai există (#5962). Un fișier de temă care le are se încarcă încă. CamCraft le ignoră și notează pe fiecare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ro&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Creați o temă

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

`assets/themes/theme.json.example` enumeră fiecare setare pe care o poate stabili un fișier de temă. Fiecare setare are valoarea sa implicită (tema întunecată).

1. Copiați `theme.json.example` cu un nume nou care se termină în `.json`, în același folder. Aplicația afișează numai fișiere `.json`, deci nu afișează niciodată exemplul.
2. Modificați `descriptor.name`. Setați `base` la `dark` sau `light`.
3. Modificați valorile pe care le doriți. Ștergeți setările pe care nu doriți să le modificați: o setare pe care fișierul o omite păstrează valoarea din `base`. Există o excepție: culorile pentru cubul de vedere, marcaj, axă și survolare (de la `cube_edge` la `viewport_hover`) urmează `viewport`. Dacă `viewport` face vederea 3D deschisă pe o bază întunecată sau întunecată pe o bază deschisă, fiecare dintre aceste culori pe care fișierul le omite ia valoarea celeilalte teme încorporate.
4. Selectați tema în comutatorul de teme.

Încărcătorul refuză fișierul și îi indică numele atunci când o culoare nu este `#rrggbb` sau `#rrggbbaa`, când un nume de setare nu este cunoscut sau când textul nu este lizibil pe fundalul său. O valoare de geometrie din afara intervalului său este limitată la interval.

## Culori (`colors`)

| Setare | Ce modifică |
|---|---|
| `ink` | Fundalul ferestrei și al panourilor |
| `ink_alt` | Fundalul panglicii, al navigatorului și al antetului |
| `well` | Câmpuri de introducere și adâncituri goale |
| `text` | Textul principal |
| `text_dim` | Text secundar |
| `text_faint` | Text dezactivat și text de indiciu |
| `border` | Linii între zone |
| `accent` | Accent de selecție și survolare |
| `accent_hover` | Accent când indicatorul este deasupra |
| `field_bg` | Fundalul câmpului de introducere |
| `field_hover` | Fundalul câmpului de introducere sub indicator |
| `field_active` | Fundalul câmpului de introducere în timpul editării |
| `selection_bg` | Evidențierea selecției de text și a listei deschise |
| `selection_stroke` | Conturul unei selecții |
| `viewport` | Fundalul vederii 3D |
| `ribbon_ink` | Cerneala unui simbol simplu din panglică |
| `handle_shade` | Umbra de sub un mâner de mutare sau rotire, valoarea afișată a acestuia și triadele de origine |
| `handle_text` | Textul valorii afișate pentru un mâner de mutare sau rotire în vederea 3D |
| `pick_rim` | Marginea unui punct selectat în vederea 3D |
| `cube_edge` | Conturul unei fețe a cubului de vedere și al unui buton de navigare |
| `cube_label` | Eticheta unei fețe a cubului de vedere |
| `cube_glyph_on` | Simbolul unui buton de navigare activat |
| `cube_glyph_off` | Simbolul unui buton de navigare dezactivat |
| `viewport_hint` | Indiciu de control în colțul vederii 3D |
| `marker_stem` | Tija marcajului sculei în timpul redării |
| `marker_ring` | Inelul marcajului sculei în timpul redării |
| `marker_dot` | Punctul central al marcajului sculei în timpul redării |
| `axis_x` | Axa X a butonului Axes și a unui mâner |
| `axis_y` | Axa Y a butonului Axes și a unui mâner |
| `axis_z` | Axa Z a butonului Axes și a unui mâner |
| `viewport_hover` | Punctul de survolare de pe cubul de vedere și fațeta survolată a piesei prelucrate |
| `overlay_panel` | Fundalul panoului de progres al generării peste vederea 3D |
| `overlay_edge` | Conturul panoului de progres al generării |
| `overlay_text` | Textul panoului de progres al generării, precum și cadrul și textul indiciului de plasare a fișierului |
| `overlay_track` | Pista din bara de progres a generării |
| `drop_veil` | Vălul peste vederea 3D în timp ce un fișier este tras peste fereastră |
| `empty_hint` | Textul vederii 3D goale |
| `pick_halo` | Haloul întunecat de sub o muchie selectată și de sub rândul survolat din lista Geometry |
| `plate_hole` | Crucile găurilor și numele rândurilor și coloanelor unei plăci de prindere |
| `plate_dowel` | Romburile pentru știfturi ale unei plăci de prindere |
| `gcode_line` | Deplasarea liniei G-code selectate, în vederea 3D |
| `tool_ground` | Fundalul previzualizărilor de sculă, portsculă și profil |
| `tool_axis` | Linia de axă a unei previzualizări de sculă |
| `tool_grid` | Liniile de nivel ale previzualizării profilului sculei |
| `tool_flute` | Banda de așchiere a unei previzualizări de sculă |
| `tool_shank` | Coada unei previzualizări de sculă și a unei miniaturi din bibliotecă |
| `tool_body` | Corpul portsculei în previzualizarea unei scule sau a unei portscule |
| `tool_edge` | Conturul unei previzualizări de sculă sau portsculă |
| `tool_holder` | Conturul portsculei în profilul sculei și în previzualizarea sculei; umplerea acestuia are această culoare, parțial transparentă |
| `tool_note` | Note și etichete în previzualizările de sculă și portsculă |
| `tool_dim` | Liniile de cotă ale vederilor de portsculă și laterale |
| `thumb_flute` | Partea așchietoare a unei miniaturi din biblioteca de scule |
| `tool_model_flute` | Partea așchietoare (canale elicoidale) a previzualizării 3D a sculei, umbrită de lumină |
| `tool_model_shank` | Coada previzualizării 3D a sculei, umbrită de lumină |
| `tool_model_holder` | Portscula previzualizării 3D a sculei, umbrită de lumină |
| `bad_ink` | O valoare refuzată sau o sculă așchietoare care nu poate funcționa: text și contur |
| `warn_ink` | Un avertisment al ansamblului de sculă |
| `mount_axis` | Axa arborelui principal a paginii corpului sculei și săgeata longitudinală a strungului |
| `mount_radial` | Săgeata radială a strungului de pe pagina corpului sculei |
| `mount_tip` | Punctul vârfului sculei de pe pagina corpului sculei |
| `mount_origin` | Inelul originii modelului de pe pagina corpului sculei |
| `mount_hint` | Textul indiciu de selectare de pe pagina corpului sculei |
| `close_hover` | Umplerea la trecerea cursorului peste butonul de închidere al unei ferestre flotante |
| `close_ink` | Crucea de pe un buton de închidere peste care trece cursorul |

O temă nu setează culorile care poartă o semnificație: culorile de verdict ale unei simulări (curat, material rămas, supraașchiere, neevaluat), tipurile de mișcare (avans, deplasare rapidă, pătrundere), selecția, rolurile limitărilor și textul de avertisment, eroare și lipsă al paginilor. Fiecare mod de vedere cromatică (Preferințe de vizualizare) are propriul set fix, iar fiecare set este testat astfel încât aceste culori să rămână distincte pentru acel ochi. Un fișier de temă cu o astfel de cheie este refuzat cu "unknown token" (simbol necunoscut).

## Geometrie (`geometry`, în puncte)

Pentru a mări sau micșora întreaga interfață cu utilizatorul, nu modificați aceste dimensiuni. Folosiți **Settings > Appearance > UI scale** (75 % până la 250 %) sau Ctrl+Plus, Ctrl+Minus și Ctrl+0. Scara interfeței modifică împreună textul, pictogramele și spațierea, iar aplicația o păstrează pentru următoarea pornire.

| Setare | Ce modifică | Interval |
|---|---|---|
| `radius_widget` | Raza de colț a elementelor de control și a celulelor panglicii | 0 până la 12 |
| `radius_window` | Raza de colț a ferestrelor | 0 până la 24 |
| `radius_menu` | Raza de colț a meniurilor și listelor | 0 până la 24 |
| `item_spacing_x`, `item_spacing_y` | Spațiul dintre elemente | 0 până la 32 |
| `button_padding_x`, `button_padding_y` | Spațierea interioară a butoanelor | 0 până la 32 |
| `control_height` | Înălțimea minimă a unui câmp de introducere | 12 până la 64 |
| `row_height` | Înălțimea unui rând din arborele navigatorului | 12 până la 64 |
| `cell_h` | Înălțimea unei celule a panglicii | 24 până la 96 |
| `cell_w` | Lățimea maximă a unei celule a panglicii | 24 până la 96 |
| `glyph_px` | Latura unei pictograme a panglicii | 8 până la 64 |
| `font_label` | Eticheta de sub o pictogramă a panglicii | 6 până la 32 |
| `font_label_min` | Cea mai mică dimensiune a unei etichete a panglicii care este prea lungă pentru celula sa. Nu este niciodată mai mare decât `font_label` | 6 până la 32 |
| `font_caption` | Eticheta unui grup al panglicii | 6 până la 32 |
| `font_row` | Eticheta unui rând din navigator | 6 până la 32 |
| `font_row_suffix` | Sufixul unui rând din navigator | 6 până la 32 |
| `ribbon_tab_h` | Înălțimea rândului de file al panglicii | 12 până la 48 |
| `ribbon_cell_top_gap` | Distanța de la rândul de file la celule | 0 până la 24 |
| `ribbon_caption_gap` | Distanța de la caseta celulei la rândul de etichete | 0 până la 24 |
| `ribbon_caption_row_h` | Înălțimea rândului de etichete | 12 până la 48 |
| `ribbon_bottom_gap` | Distanța de sub rândul de etichete | 0 până la 24 |
| `tree_glyph_px` | Latura unei pictograme din arborele navigatorului | 8 până la 64 |
| `tree_inset_x` | Retragerea din stânga a rădăcinii arborelui navigatorului | 0 până la 32 |
| `tree_indent` | Indentarea pentru fiecare nivel al arborelui navigatorului | 0 până la 32 |
| `tree_eye_reserve` | Lățimea rezervată pentru ochiul de vizibilitate al unui rând din navigator | 12 până la 64 |
| `tree_pad_x`, `tree_pad_y` | Spațierea interioară a unui antet și a unui rând din navigator | 0 până la 32 |
| `tree_suffix_gap` | Distanța de la eticheta unui rând din navigator la sufixul său | 0 până la 32 |
| `tree_header_boost` | Dimensiunea suplimentară a fontului antetului navigatorului | 0 până la 12 |
| `highlight_stroke_px` | Grosimea liniei pentru o linie de separare activă, o evidențiere de rând și o țintă de plasare | 0.5 până la 8 |
| `window_margin` | Spațiul dintre marginea unei ferestre flotante și conținutul acesteia | 0 până la 24 |
| `status_h` | Înălțimea benzii de stare inferioare | 16 până la 64 |
| `ribbon_tab_pad_x` | Spațiul de pe fiecare parte a numelui unei file a panglicii | 2 până la 32 |
| `ribbon_tab_gap` | Distanța dintre două file ale panglicii | 0 până la 24 |
| `ribbon_tab_stroke` | Grosimea sublinierii filei active a panglicii | 1 până la 8 |

Butoanele și etichetele de grup ale panglicii folosesc dimensiunile panglicii kitului SolidCraft (#5889). Setările `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` și `ribbon_bottom_gap` se încarcă în continuare dintr-un fișier de temă, dar panglica nu le folosește.

Setările filei de operație `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` și `font_op_tab` nu mai există (#5962). Un fișier de temă care le conține se încarcă în continuare. CamCraft le ignoră și o notează pe fiecare.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28ro%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28ro%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

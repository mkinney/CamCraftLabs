> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Crear un tema

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

`assets/themes/theme.json.example` enumera tots els paràmetres que pot definir un fitxer de tema. Cada paràmetre té el seu valor per defecte (el tema fosc).

1. Copieu `theme.json.example` amb un nom nou que acabi en `.json`, a la mateixa carpeta. L'aplicació només llista fitxers `.json`, de manera que mai no llista l'exemple.
2. Canvieu `descriptor.name`. Establiu `base` a `dark` o `light`.
3. Canvieu els valors que vulgueu. Suprimiu els paràmetres que no vulgueu canviar: un paràmetre que el fitxer omet conserva el valor de `base`. Hi ha una excepció: els colors del cub de vista, del marcador, dels eixos i del pas del cursor (de `cube_edge` a `viewport_hover`) segueixen `viewport`. Si `viewport` fa que la vista 3D sigui clara sobre una base fosca, o fosca sobre una base clara, cadascun d'aquests colors que el fitxer omet pren el valor de l'altre tema integrat.
4. Seleccioneu el tema al selector de temes.

El carregador rebutja un fitxer, indicant-ne el nom, quan un color no és `#rrggbb` ni `#rrggbbaa`, quan no es coneix el nom d'un paràmetre o quan el text no és llegible sobre el seu fons. Un valor de geometria fora del seu interval es limita a l'interval.

## Colors (`colors`)

| Paràmetre | Què canvia |
|---|---|
| `ink` | Fons de les finestres i dels taulers |
| `ink_alt` | Fons de la cinta, del navegador i de la capçalera |
| `well` | Camps d'entrada i zones enfonsades buides |
| `text` | Text principal |
| `text_dim` | Text secundari |
| `text_faint` | Text desactivat i d'indicació |
| `border` | Línies entre àrees |
| `accent` | Color d'accent de la selecció i del pas del cursor |
| `accent_hover` | Color d'accent quan el punter hi és a sobre |
| `field_bg` | Fons dels camps d'entrada |
| `field_hover` | Fons d'un camp d'entrada sota el punter |
| `field_active` | Fons d'un camp d'entrada mentre s'edita |
| `selection_bg` | Selecció de text i ressaltat de la llista oberta |
| `selection_stroke` | Contorn d'una selecció |
| `viewport` | Fons de la vista 3D |
| `ribbon_ink` | Tinta d'un glif simple de la cinta |
| `handle_shade` | Ombra sota una nansa de desplaçament o de gir, la seva lectura i els tríedres d'origen |
| `handle_text` | Text de lectura d'una nansa de desplaçament o de gir a la vista 3D |
| `pick_rim` | Vora d'un punt seleccionat a la vista 3D |
| `cube_edge` | Contorn d'una cara del cub de vista i d'un botó de navegació |
| `cube_label` | Etiqueta d'una cara del cub de vista |
| `cube_glyph_on` | Glif d'un botó de navegació activat |
| `cube_glyph_off` | Glif d'un botó de navegació desactivat |
| `viewport_hint` | Indicació dels controls a la cantonada de la vista 3D |
| `marker_stem` | Tija del marcador de l'eina durant la reproducció |
| `marker_ring` | Anella del marcador de l'eina durant la reproducció |
| `marker_dot` | Punt central del marcador de l'eina durant la reproducció |
| `axis_x` | Eix X del botó Axes i d'una nansa |
| `axis_y` | Eix Y del botó Axes i d'una nansa |
| `axis_z` | Eix Z del botó Axes i d'una nansa |
| `viewport_hover` | Punt del cursor al cub de vista i faceta de la peça mecanitzada que hi ha sota el cursor |
| `overlay_panel` | Fons del tauler de progrés de la generació sobre la vista 3D |
| `overlay_edge` | Contorn del tauler de progrés de la generació |
| `overlay_text` | Text del tauler de progrés de la generació, i marc i text de la indicació per deixar anar fitxers |
| `overlay_track` | Carril de la barra de progrés de la generació |
| `drop_veil` | Vel sobre la vista 3D mentre s'arrossega un fitxer per damunt de la finestra |
| `empty_hint` | Text de la vista 3D buida |
| `pick_halo` | Halo fosc sota una aresta seleccionada i sota l'element de la llista Geometry que té el punter a sobre |
| `plate_hole` | Creus dels forats i noms de les files i columnes d'una placa amb forats per a utillatges |
| `plate_dowel` | Rombes dels passadors d'una placa amb forats per a utillatges |
| `gcode_line` | El moviment de la línia de codi G seleccionada, a la vista 3D |
| `tool_ground` | Fons de les previsualitzacions d'eina, portaeines i perfil |
| `tool_axis` | Línia central d'una previsualització d'eina |
| `tool_grid` | Línies de nivell de la previsualització del perfil de l'eina |
| `tool_flute` | Franja de tall d'una previsualització d'eina |
| `tool_shank` | Mànec d'una previsualització d'eina i d'una miniatura de la biblioteca |
| `tool_body` | Cos del portaeines en una previsualització d'eina o de portaeines |
| `tool_edge` | Contorn d'una previsualització d'eina o de portaeines |
| `tool_holder` | Contorn del portaeines al perfil de l'eina i a la previsualització de l'eina; el seu farciment és d'aquest color, parcialment transparent |
| `tool_note` | Notes i etiquetes a les previsualitzacions d'eina i de portaeines |
| `tool_dim` | Línies de cota de les vistes del portaeines i lateral |
| `thumb_flute` | Zona de tall d'una miniatura de la biblioteca d'eines |
| `tool_model_flute` | Part de tall (llavis) de la previsualització 3D de l'eina, ombrejada per la llum |
| `tool_model_shank` | Mànec de la previsualització 3D de l'eina, ombrejat per la llum |
| `tool_model_holder` | Portaeines de la previsualització 3D de l'eina, ombrejat per la llum |
| `bad_ink` | Un valor rebutjat o una fresa que no pot treballar: text i contorn |
| `warn_ink` | Un avís del conjunt de l'eina |
| `mount_axis` | Eix de gir del capçal a la pàgina del cos de l'eina, i la fletxa longitudinal del torn |
| `mount_radial` | Fletxa radial del torn a la pàgina del cos de l'eina |
| `mount_tip` | Punt de la punta de l'eina a la pàgina del cos de l'eina |
| `mount_origin` | Anell de l'origen del model a la pàgina del cos de l'eina |
| `mount_hint` | Text d'ajuda per a la selecció a la pàgina del cos de l'eina |
| `close_hover` | Farciment del botó de tancar d'una finestra flotant quan el punter és a sobre |
| `close_ink` | La creu d'un botó de tancar quan el punter és a sobre |

Un tema no defineix els colors que tenen un significat: els colors del veredicte d'una simulació (net, material restant, tall no desitjat dins de la peça, no avaluat), els tipus de moviment (avanç, moviment ràpid, penetració), la selecció, les funcions de les corbes límit, i el text d'avís, d'error i d'absència de les pàgines. Cada mode de visió del color (View preferences) té el seu propi conjunt fix, i cada conjunt està provat perquè aquests colors es continuïn distingint amb aquell tipus de visió. Un fitxer de tema amb una clau d'aquestes es rebutja amb "unknown token".

## Geometria (`geometry`, en punts)

Per fer tota la interfície més gran o més petita, no canvieu aquestes mides. Feu servir **Settings > Appearance > UI scale** (75 % a 250 %), o bé Ctrl+Plus, Ctrl+Minus i Ctrl+0. L'escala de la interfície canvia alhora el text, les icones i l'espaiat, i l'aplicació la conserva per a la pròxima arrencada.

| Paràmetre | Què canvia | Interval |
|---|---|---|
| `radius_widget` | Radi de cantonada dels controls i de les cel·les de la cinta | 0 a 12 |
| `radius_window` | Radi de cantonada de les finestres | 0 a 24 |
| `radius_menu` | Radi de cantonada dels menús i les llistes | 0 a 24 |
| `item_spacing_x`, `item_spacing_y` | Separació entre elements | 0 a 32 |
| `button_padding_x`, `button_padding_y` | Marge interior dels botons | 0 a 32 |
| `control_height` | Alçada mínima d'un camp d'entrada | 12 a 64 |
| `row_height` | Alçada d'una fila de l'arbre del navegador | 12 a 64 |
| `cell_h` | Alçada d'una cel·la de la cinta | 24 a 96 |
| `cell_w` | Amplada màxima d'una cel·la de la cinta | 24 a 96 |
| `glyph_px` | Costat d'una icona de la cinta | 8 a 64 |
| `font_label` | Rètol sota una icona de la cinta | 6 a 32 |
| `font_label_min` | Mida mínima d'un rètol de la cinta que és massa llarg per a la seva cel·la. No és mai més gran que `font_label` | 6 a 32 |
| `font_caption` | Rètol d'un grup de la cinta | 6 a 32 |
| `font_row` | Etiqueta d'una fila del navegador | 6 a 32 |
| `font_row_suffix` | Sufix d'una fila del navegador | 6 a 32 |
| `ribbon_tab_h` | Alçada de la fila de pestanyes de la cinta | 12 a 48 |
| `ribbon_cell_top_gap` | Separació entre la fila de pestanyes i les cel·les | 0 a 24 |
| `ribbon_caption_gap` | Separació entre el requadre de la cel·la i la fila de rètols | 0 a 24 |
| `ribbon_caption_row_h` | Alçada de la fila de rètols | 12 a 48 |
| `ribbon_bottom_gap` | Separació sota la fila de rètols | 0 a 24 |
| `tree_glyph_px` | Costat d'una icona de l'arbre del navegador | 8 a 64 |
| `tree_inset_x` | Sagnat esquerre de l'arrel de l'arbre del navegador | 0 a 32 |
| `tree_indent` | Sagnat de cada nivell de l'arbre del navegador | 0 a 32 |
| `tree_eye_reserve` | Amplada reservada per a l'ull de visibilitat d'una fila del navegador | 12 a 64 |
| `tree_pad_x`, `tree_pad_y` | Marge interior d'una capçalera i d'una fila del navegador | 0 a 32 |
| `tree_suffix_gap` | Separació entre l'etiqueta d'una fila del navegador i el seu sufix | 0 a 32 |
| `tree_header_boost` | Mida addicional de la lletra d'una capçalera del navegador | 0 a 12 |
| `highlight_stroke_px` | Gruix d'una línia de separació activa, del ressaltat d'una fila i d'una destinació on deixar anar | 0.5 a 8 |
| `window_margin` | Espai entre la vora d'una finestra flotant i el seu contingut | 0 a 24 |
| `status_h` | Alçada de la franja d'estat inferior | 16 a 64 |
| `ribbon_tab_pad_x` | Espai a cada costat del nom d'una pestanya de la cinta | 2 a 32 |
| `ribbon_tab_gap` | Separació entre dues pestanyes de la cinta | 0 a 24 |
| `ribbon_tab_stroke` | Gruix del subratllat de la pestanya activa de la cinta | 1 a 8 |

Els botons i les etiquetes de grup de la cinta fan servir les mides de la cinta del kit SolidCraft (#5889). Els paràmetres `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` i `ribbon_bottom_gap` encara es carreguen des d'un fitxer de tema, però la cinta no els fa servir.

Els paràmetres de la pestanya d'operació `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` i `font_op_tab` ja no existeixen (#5962). Un fitxer de tema que els tingui encara es carrega. CamCraft els ignora i n'anota cadascun.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

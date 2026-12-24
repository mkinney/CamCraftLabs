> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Crear un tema

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

`assets/themes/theme.json.example` enumera todos os axustes que un ficheiro de tema pode definir. Cada axuste ten o seu valor predeterminado (o tema escuro).

1. Copie `theme.json.example` cun nome novo que remate en `.json`, no mesmo cartafol. A aplicación só lista os ficheiros `.json`, polo que nunca lista o exemplo.
2. Cambie `descriptor.name`. Estableza `base` en `dark` ou `light`.
3. Cambie os valores que queira. Elimine os axustes que non queira cambiar: un axuste que o ficheiro omite conserva o valor de `base`. Hai unha excepción: as cores do cubo de vista, do marcador, dos eixes e de pasada do punteiro (de `cube_edge` a `viewport_hover`) dependen de `viewport`. Se `viewport` fai que a vista 3D sexa clara nunha base escura, ou escura nunha base clara, cada unha destas cores que o ficheiro omite toma o valor do outro tema incorporado.
4. Seleccione o tema no selector de temas.

O cargador rexeita un ficheiro, e indica o seu nome, cando unha cor non é `#rrggbb` nin `#rrggbbaa`, cando non se coñece o nome dun axuste ou cando o texto non é lexible sobre o seu fondo. Un valor de xeometría fóra do seu intervalo limítase ao intervalo.

## Cores (`colors`)

| Axuste | Que cambia |
|---|---|
| `ink` | Fondo de xanelas e paneis |
| `ink_alt` | Fondo da cinta, do navegador e das cabeceiras |
| `well` | Campos de entrada e ocos baleiros |
| `text` | Texto principal |
| `text_dim` | Texto secundario |
| `text_faint` | Texto desactivado e de indicación |
| `border` | Liñas entre zonas |
| `accent` | Cor de realce da selección e do paso do punteiro |
| `accent_hover` | Cor de realce cando o punteiro está enriba |
| `field_bg` | Fondo dos campos de entrada |
| `field_hover` | Fondo dun campo de entrada baixo o punteiro |
| `field_active` | Fondo dun campo de entrada mentres se edita |
| `selection_bg` | Selección de texto e realce nas listas abertas |
| `selection_stroke` | Contorno dunha selección |
| `viewport` | Fondo da vista 3D |
| `ribbon_ink` | Tinta dunha icona simple da cinta |
| `handle_shade` | Sombra baixo un tirador de movemento ou de xiro, a súa lectura de valores e as tríades da orixe |
| `handle_text` | Texto da lectura de valores dun tirador de movemento ou de xiro na vista 3D |
| `pick_rim` | Bordo dun punto seleccionado na vista 3D |
| `cube_edge` | Contorno dunha cara do cubo de vista e dun botón de navegación |
| `cube_label` | Rótulo dunha cara do cubo de vista |
| `cube_glyph_on` | Icona dun botón de navegación activado |
| `cube_glyph_off` | Icona dun botón de navegación desactivado |
| `viewport_hint` | Indicación dos controis na esquina da vista 3D |
| `marker_stem` | Haste do marcador da ferramenta durante a reprodución |
| `marker_ring` | Anel do marcador da ferramenta durante a reprodución |
| `marker_dot` | Punto central do marcador da ferramenta durante a reprodución |
| `axis_x` | Eixe X do botón Axes e dun tirador |
| `axis_y` | Eixe Y do botón Axes e dun tirador |
| `axis_z` | Eixe Z do botón Axes e dun tirador |
| `viewport_hover` | Punto que se mostra ao pasar o punteiro polo cubo de vista e faceta da peza mecanizada que está baixo o punteiro |
| `overlay_panel` | Fondo do panel de progreso da xeración sobre a vista 3D |
| `overlay_edge` | Contorno do panel de progreso da xeración |
| `overlay_text` | Texto do panel de progreso da xeración, e o marco e o texto da indicación para soltar ficheiros |
| `overlay_track` | Carril da barra de progreso da xeración |
| `drop_veil` | Veo sobre a vista 3D mentres se arrastra un ficheiro sobre a xanela |
| `empty_hint` | Texto da vista 3D baleira |
| `pick_halo` | Halo escuro baixo unha aresta seleccionada e baixo a fila da lista Geometry cando o punteiro está enriba |
| `plate_hole` | Cruces dos furados e nomes das filas e columnas dunha placa de suxeición |
| `plate_dowel` | Rombos dos pasadores dunha placa de suxeición |
| `gcode_line` | O movemento da liña de código G seleccionada, na vista 3D |
| `tool_ground` | Fondo das vistas previas de ferramenta, portaferramentas e perfil |
| `tool_axis` | Liña central dunha vista previa de ferramenta |
| `tool_grid` | Liñas de nivel da vista previa do perfil da ferramenta |
| `tool_flute` | Banda de corte dunha vista previa de ferramenta |
| `tool_shank` | Mango nunha vista previa de ferramenta e nunha miniatura da biblioteca |
| `tool_body` | Corpo do portaferramentas nunha vista previa de ferramenta ou de portaferramentas |
| `tool_edge` | Contorno dunha vista previa de ferramenta ou de portaferramentas |
| `tool_holder` | Contorno do portaferramentas no perfil da ferramenta e na vista previa da ferramenta; o seu recheo é desta cor, parcialmente transparente |
| `tool_note` | Notas e etiquetas nas vistas previas de ferramenta e de portaferramentas |
| `tool_dim` | Liñas de cota das vistas do portaferramentas e das vistas laterais |
| `thumb_flute` | Zona cortante dunha miniatura da biblioteca de ferramentas |
| `tool_model_flute` | Zona cortante (labios) da vista previa 3D da ferramenta, sombreada pola luz |
| `tool_model_shank` | Mango na vista previa 3D da ferramenta, sombreado pola luz |
| `tool_model_holder` | Portaferramentas na vista previa 3D da ferramenta, sombreado pola luz |
| `bad_ink` | Un valor rexeitado ou unha ferramenta de corte que non pode funcionar: texto e contorno |
| `warn_ink` | Un aviso da ensamblaxe da ferramenta |
| `mount_axis` | Eixo do husillo da páxina do corpo da ferramenta, e a frecha lonxitudinal do torno |
| `mount_radial` | Frecha radial do torno na páxina do corpo da ferramenta |
| `mount_tip` | Punto da punta da ferramenta na páxina do corpo da ferramenta |
| `mount_origin` | Anel da orixe do modelo na páxina do corpo da ferramenta |
| `mount_hint` | Texto da indicación de selección na páxina do corpo da ferramenta |
| `close_hover` | Recheo do botón de peche dunha xanela flotante cando o punteiro está enriba |
| `close_ink` | A cruz dun botón de peche cando o punteiro está enriba |

Un tema non define as cores que teñen un significado: as cores de veredicto dunha simulación (limpo, material restante, corte non desexado, non avaliado), os tipos de movemento (avance, avance rápido, penetración), a selección, as funcións dos límites, e o texto de aviso, de erro e de datos ausentes das páxinas. Cada modo de visión das cores (preferencias de vista) ten o seu propio conxunto fixo, e cada conxunto está probado para que estas cores se distingan con ese tipo de visión. Un ficheiro de tema que teña unha chave deste tipo rexéitase con "unknown token" (elemento descoñecido).

## Xeometría (`geometry`, en puntos)

Para facer toda a interface máis grande ou máis pequena, non cambie estes tamaños. Use **Settings > Appearance > UI scale** (de 75 % a 250 %), ou Ctrl+Plus, Ctrl+Minus e Ctrl+0. A escala da interface cambia á vez o texto, as iconas e o espazado, e a aplicación consérvaa para o seguinte inicio.

| Axuste | Que cambia | Intervalo |
|---|---|---|
| `radius_widget` | Raio das esquinas dos controis e das celas da cinta | De 0 a 12 |
| `radius_window` | Raio das esquinas das xanelas | De 0 a 24 |
| `radius_menu` | Raio das esquinas dos menús e das listas | De 0 a 24 |
| `item_spacing_x`, `item_spacing_y` | Separación entre elementos | De 0 a 32 |
| `button_padding_x`, `button_padding_y` | Marxe interior dos botóns | De 0 a 32 |
| `control_height` | Altura mínima dun campo de entrada | De 12 a 64 |
| `row_height` | Altura dunha fila da árbore do navegador | De 12 a 64 |
| `cell_h` | Altura dunha cela da cinta | De 24 a 96 |
| `cell_w` | Largura máxima dunha cela da cinta | De 24 a 96 |
| `glyph_px` | Lado dun glifo da cinta | De 8 a 64 |
| `font_label` | Lenda baixo un glifo da cinta | De 6 a 32 |
| `font_label_min` | Tamaño mínimo dunha lenda da cinta que é demasiado longa para a súa cela. Nunca é maior que `font_label` | De 6 a 32 |
| `font_caption` | Lenda dun grupo da cinta | De 6 a 32 |
| `font_row` | Etiqueta dunha fila do navegador | De 6 a 32 |
| `font_row_suffix` | Sufixo dunha fila do navegador | De 6 a 32 |
| `ribbon_tab_h` | Altura da fila de lapelas da cinta | De 12 a 48 |
| `ribbon_cell_top_gap` | Separación entre a fila de lapelas e as celas | De 0 a 24 |
| `ribbon_caption_gap` | Separación entre o recadro da cela e a fila de lendas | De 0 a 24 |
| `ribbon_caption_row_h` | Altura da fila de lendas | De 12 a 48 |
| `ribbon_bottom_gap` | Separación por baixo da fila de lendas | De 0 a 24 |
| `tree_glyph_px` | Lado dun glifo da árbore do navegador | De 8 a 64 |
| `tree_inset_x` | Sangría esquerda da raíz da árbore do navegador | De 0 a 32 |
| `tree_indent` | Sangría de cada nivel da árbore do navegador | De 0 a 32 |
| `tree_eye_reserve` | Largura reservada para o ollo de visibilidade dunha fila do navegador | De 12 a 64 |
| `tree_pad_x`, `tree_pad_y` | Marxe interior dunha cabeceira e dunha fila do navegador | De 0 a 32 |
| `tree_suffix_gap` | Separación entre a etiqueta dunha fila do navegador e o seu sufixo | De 0 a 32 |
| `tree_header_boost` | Tamaño adicional do tipo de letra dunha cabeceira do navegador | De 0 a 12 |
| `highlight_stroke_px` | Grosor da liña dunha raia activa, do realce dunha fila e dun destino para soltar | De 0.5 a 8 |
| `window_margin` | Espazo entre o bordo dunha xanela flotante e o seu contido | De 0 a 24 |
| `status_h` | Altura da franxa de estado inferior | De 16 a 64 |
| `ribbon_tab_pad_x` | Espazo a cada lado do nome dunha lapela da cinta | De 2 a 32 |
| `ribbon_tab_gap` | Separación entre dúas lapelas da cinta | De 0 a 24 |
| `ribbon_tab_stroke` | Grosor do subliñado da lapela activa da cinta | De 1 a 8 |

Os botóns e as etiquetas de grupo da cinta usan os tamaños da cinta do kit SolidCraft (#5889). Os axustes `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` e `ribbon_bottom_gap` aínda se cargan desde un ficheiro de tema, pero a cinta non os usa.

Os axustes das lapelas de operación `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` e `font_op_tab` xa non existen (#5962). Un ficheiro de tema que os teña aínda se carga. CamCraft ignóraos e anota cada un deles.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28gl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28gl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

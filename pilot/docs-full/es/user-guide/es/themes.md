> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Crear un tema

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

`assets/themes/theme.json.example` enumera todos los ajustes que puede definir un archivo de tema. Cada ajuste tiene su valor predeterminado (el tema oscuro).

1. Copie `theme.json.example` con un nombre nuevo que termine en `.json`, en la misma carpeta. La aplicación solo enumera archivos `.json`, por lo que nunca muestra el ejemplo en la lista.
2. Cambie `descriptor.name`. Asigne a `base` el valor `dark` o `light`.
3. Cambie los valores que desee. Elimine los ajustes que no quiera cambiar: un ajuste que el archivo omite conserva el valor de `base`. Hay una excepción: los colores del cubo de vista, del marcador, de los ejes y de paso del puntero (de `cube_edge` a `viewport_hover`) siguen a `viewport`. Si `viewport` hace que la vista 3D sea clara sobre una base oscura, u oscura sobre una base clara, cada uno de estos colores que el archivo omite toma el valor del otro tema integrado.
4. Seleccione el tema en el selector de temas.

El cargador rechaza un archivo, e indica su nombre, cuando un color no es `#rrggbb` ni `#rrggbbaa`, cuando no se conoce el nombre de un ajuste o cuando el texto no se puede leer sobre su fondo. Un valor de geometría fuera de su intervalo se limita a ese intervalo.

## Colores (`colors`)

| Ajuste | Qué cambia |
|---|---|
| `ink` | Fondo de ventanas y paneles |
| `ink_alt` | Fondo de la cinta, el navegador y el encabezado |
| `well` | Campos de entrada y huecos vacíos |
| `text` | Texto principal |
| `text_dim` | Texto secundario |
| `text_faint` | Texto desactivado y de sugerencia |
| `border` | Líneas entre zonas |
| `accent` | Color de realce de la selección y del paso del puntero |
| `accent_hover` | Color de realce cuando el puntero está encima |
| `field_bg` | Fondo de los campos de entrada |
| `field_hover` | Fondo de un campo de entrada bajo el puntero |
| `field_active` | Fondo de un campo de entrada mientras se edita |
| `selection_bg` | Selección de texto y resaltado en las listas abiertas |
| `selection_stroke` | Contorno de una selección |
| `viewport` | Fondo de la vista 3D |
| `ribbon_ink` | Color de un icono simple de la cinta |
| `handle_shade` | Sombra bajo un manipulador de desplazamiento o de giro, su indicador de valor y los triedros de origen |
| `handle_text` | Texto del indicador de valor de un manipulador de desplazamiento o de giro en la vista 3D |
| `pick_rim` | Borde de un punto seleccionado en la vista 3D |
| `cube_edge` | Contorno de una cara del cubo de vista y de un botón de navegación |
| `cube_label` | Rótulo de una cara del cubo de vista |
| `cube_glyph_on` | Icono de un botón de navegación activado |
| `cube_glyph_off` | Icono de un botón de navegación desactivado |
| `viewport_hint` | Indicación de manejo en la esquina de la vista 3D |
| `marker_stem` | Vástago del marcador de la herramienta durante la reproducción |
| `marker_ring` | Anillo del marcador de la herramienta durante la reproducción |
| `marker_dot` | Punto central del marcador de la herramienta durante la reproducción |
| `axis_x` | Eje X del botón Axes y de un manipulador |
| `axis_y` | Eje Y del botón Axes y de un manipulador |
| `axis_z` | Eje Z del botón Axes y de un manipulador |
| `viewport_hover` | Punto que aparece al pasar el puntero por el cubo de vista y faceta de la pieza mecanizada situada bajo el puntero |
| `overlay_panel` | Fondo del panel de progreso de la generación sobre la vista 3D |
| `overlay_edge` | Contorno del panel de progreso de la generación |
| `overlay_text` | Texto del panel de progreso de la generación, y el marco y el texto del aviso para soltar archivos |
| `overlay_track` | Carril de la barra de progreso de la generación |
| `drop_veil` | Velo sobre la vista 3D mientras se arrastra un archivo sobre la ventana |
| `empty_hint` | Texto de la vista 3D vacía |
| `pick_halo` | Halo oscuro bajo una arista seleccionada y bajo el resaltado de una fila de la lista Geometry al pasar el puntero |
| `plate_hole` | Cruces de los agujeros y nombres de las filas y columnas de una placa base |
| `plate_dowel` | Rombos de los pasadores cilíndricos de una placa base |
| `gcode_line` | El movimiento de la línea de código G seleccionada, en la vista 3D |
| `tool_ground` | Fondo de las vistas previas de la herramienta, del portaherramientas y del perfil |
| `tool_axis` | Línea de eje de una vista previa de herramienta |
| `tool_grid` | Líneas de nivel de la vista previa del perfil de la herramienta |
| `tool_flute` | Banda de corte de una vista previa de herramienta |
| `tool_shank` | Mango de una vista previa de herramienta y de una miniatura de la biblioteca |
| `tool_body` | Cuerpo del portaherramientas en una vista previa de herramienta o de portaherramientas |
| `tool_edge` | Contorno de una vista previa de herramienta o de portaherramientas |
| `tool_holder` | Contorno del portaherramientas en el perfil de la herramienta y en la vista previa de la herramienta; su relleno es este color, parcialmente transparente |
| `tool_note` | Notas y etiquetas en las vistas previas de la herramienta y del portaherramientas |
| `tool_dim` | Líneas de cota de las vistas del portaherramientas y de las vistas laterales |
| `thumb_flute` | Zona de corte de una miniatura de la biblioteca de herramientas |
| `tool_model_flute` | Zona de corte (canales) de la vista previa 3D de la herramienta, sombreada por la luz |
| `tool_model_shank` | Mango de la vista previa 3D de la herramienta, sombreado por la luz |
| `tool_model_holder` | Portaherramientas de la vista previa 3D de la herramienta, sombreado por la luz |
| `bad_ink` | Un valor rechazado o una herramienta de corte que no puede funcionar: texto y contorno |
| `warn_ink` | Una advertencia del conjunto de herramienta |
| `mount_axis` | Eje del husillo de la página del cuerpo de la herramienta, y la flecha longitudinal del torno |
| `mount_radial` | Flecha radial del torno en la página del cuerpo de la herramienta |
| `mount_tip` | Punto de la punta de la herramienta en la página del cuerpo de la herramienta |
| `mount_origin` | Anillo del origen del modelo en la página del cuerpo de la herramienta |
| `mount_hint` | Texto de ayuda para la selección en la página del cuerpo de la herramienta |
| `close_hover` | Relleno del botón de cierre de una ventana flotante al pasar el puntero |
| `close_ink` | La cruz de un botón de cierre cuando el puntero está encima |

Un tema no define los colores que tienen un significado: los colores de veredicto de una simulación (limpio, material restante, sobrecorte, sin evaluar), los tipos de movimiento (avance, movimiento rápido, penetración), la selección, las funciones de los límites y el texto de advertencia, de error y de elementos ausentes de las páginas. Cada modo de visión del color (View preferences, preferencias de vista) tiene su propio conjunto fijo, y cada conjunto se prueba para que estos colores se sigan distinguiendo para ese tipo de visión. Un archivo de tema con una clave así se rechaza con "unknown token".

## Geometría (`geometry`, en puntos)

Para agrandar o reducir toda la interfaz, no cambie estos tamaños. Use **Settings > Appearance > UI scale** (75 % a 250 %), o Ctrl+Plus, Ctrl+Minus y Ctrl+0. La escala de la interfaz cambia a la vez el texto, los iconos y el espaciado, y la aplicación la conserva para el siguiente arranque.

| Ajuste | Qué cambia | Intervalo |
|---|---|---|
| `radius_widget` | Radio de las esquinas de los controles de la interfaz y de las celdas de la cinta | 0 a 12 |
| `radius_window` | Radio de las esquinas de las ventanas | 0 a 24 |
| `radius_menu` | Radio de las esquinas de los menús y las listas | 0 a 24 |
| `item_spacing_x`, `item_spacing_y` | Separación entre elementos | 0 a 32 |
| `button_padding_x`, `button_padding_y` | Relleno interior de los botones | 0 a 32 |
| `control_height` | Altura mínima de un campo de entrada | 12 a 64 |
| `row_height` | Altura de una fila del árbol del navegador | 12 a 64 |
| `cell_h` | Altura de una celda de la cinta | 24 a 96 |
| `cell_w` | Ancho máximo de una celda de la cinta | 24 a 96 |
| `glyph_px` | Lado de un icono de la cinta | 8 a 64 |
| `font_label` | Rótulo bajo un icono de la cinta | 6 a 32 |
| `font_label_min` | Tamaño mínimo de un rótulo de la cinta que es demasiado largo para su celda. Nunca es mayor que `font_label` | 6 a 32 |
| `font_caption` | Rótulo de un grupo de la cinta | 6 a 32 |
| `font_row` | Etiqueta de una fila del navegador | 6 a 32 |
| `font_row_suffix` | Sufijo de una fila del navegador | 6 a 32 |
| `ribbon_tab_h` | Altura de la fila de pestañas de la cinta | 12 a 48 |
| `ribbon_cell_top_gap` | Separación entre la fila de pestañas y las celdas | 0 a 24 |
| `ribbon_caption_gap` | Separación entre el recuadro de la celda y la fila de rótulos | 0 a 24 |
| `ribbon_caption_row_h` | Altura de la fila de rótulos | 12 a 48 |
| `ribbon_bottom_gap` | Separación bajo la fila de rótulos | 0 a 24 |
| `tree_glyph_px` | Lado de un icono del árbol del navegador | 8 a 64 |
| `tree_inset_x` | Margen izquierdo de la raíz del árbol del navegador | 0 a 32 |
| `tree_indent` | Sangría de cada nivel del árbol del navegador | 0 a 32 |
| `tree_eye_reserve` | Ancho reservado para el ojo de visibilidad de una fila del navegador | 12 a 64 |
| `tree_pad_x`, `tree_pad_y` | Relleno interior de un encabezado y de una fila del navegador | 0 a 32 |
| `tree_suffix_gap` | Separación entre la etiqueta de una fila del navegador y su sufijo | 0 a 32 |
| `tree_header_boost` | Tamaño adicional de la fuente de un encabezado del navegador | 0 a 12 |
| `highlight_stroke_px` | Grosor de línea de una línea divisoria activa, del resaltado de una fila y de un destino para soltar | 0.5 a 8 |
| `window_margin` | Espacio entre el borde de una ventana flotante y su contenido | 0 a 24 |
| `status_h` | Altura de la franja de estado inferior | 16 a 64 |
| `ribbon_tab_pad_x` | Espacio a cada lado del nombre de una pestaña de la cinta | 2 a 32 |
| `ribbon_tab_gap` | Separación entre dos pestañas de la cinta | 0 a 24 |
| `ribbon_tab_stroke` | Grosor del subrayado de la pestaña activa de la cinta | 1 a 8 |

Los botones y las etiquetas de grupo de la cinta usan los tamaños de la cinta del kit SolidCraft (#5889). Los ajustes `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` y `ribbon_bottom_gap` todavía se cargan desde un archivo de tema, pero la cinta no los usa.

Los ajustes de las pestañas de operación de mecanizado `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` y `font_op_tab` ya no existen (#5962). Un archivo de tema que los tenga se sigue cargando. CamCraft los ignora y anota cada uno.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

> **Lavori in corso.** Questa è un'anteprima della traduzione, non la documentazione ufficiale. Per la documentazione vera e propria, andare a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Creare un tema

> Questa pagina è una traduzione automatica. Nessun madrelingua l'ha ancora controllata. Se differisce dalla pagina inglese, è corretta la pagina inglese.

`assets/themes/theme.json.example` elenca tutte le impostazioni che un file di tema può definire. Ogni impostazione ha il suo valore predefinito (il tema scuro).

1. Copiare `theme.json.example` con un nuovo nome che termina in `.json`, nella stessa cartella. L'applicazione elenca solo i file `.json`, quindi non elenca mai l'esempio.
2. Modificare `descriptor.name`. Impostare `base` su `dark` o `light`.
3. Modificare i valori desiderati. Eliminare le impostazioni che non si vogliono modificare: un'impostazione omessa dal file mantiene il valore di `base`. C'è un'eccezione: i colori del cubo di vista, dell'indicatore, degli assi e del passaggio del puntatore (da `cube_edge` a `viewport_hover`) seguono `viewport`. Se `viewport` rende la vista 3D chiara su una base scura, o scura su una base chiara, ognuno di questi colori omesso dal file assume il valore dell'altro tema integrato.
4. Selezionare il tema nel selettore dei temi.

Il caricatore rifiuta un file, indicandone il nome, quando un colore non è `#rrggbb` o `#rrggbbaa`, quando il nome di un'impostazione non è noto o quando il testo non è leggibile sul suo sfondo. Un valore di geometria fuori dal proprio intervallo viene riportato entro l'intervallo.

## Colori (`colors`)

| Impostazione | Che cosa modifica |
|---|---|
| `ink` | Sfondo delle finestre e dei pannelli |
| `ink_alt` | Sfondo della barra multifunzione, del browser e delle intestazioni |
| `well` | Campi di immissione e rientranze vuote |
| `text` | Testo principale |
| `text_dim` | Testo secondario |
| `text_faint` | Testo disattivato e dei suggerimenti |
| `border` | Linee tra le aree |
| `accent` | Colore di evidenza per la selezione e il passaggio del puntatore |
| `accent_hover` | Colore di evidenza quando il puntatore vi passa sopra |
| `field_bg` | Sfondo dei campi di immissione |
| `field_hover` | Sfondo del campo di immissione sotto il puntatore |
| `field_active` | Sfondo del campo di immissione mentre viene modificato |
| `selection_bg` | Selezione del testo ed evidenziazione negli elenchi aperti |
| `selection_stroke` | Contorno di una selezione |
| `viewport` | Sfondo della vista 3D |
| `ribbon_ink` | Inchiostro di un'icona semplice della barra multifunzione |
| `handle_shade` | Ombra sotto una maniglia di spostamento o rotazione, il relativo valore visualizzato e le terne dell'origine |
| `handle_text` | Testo del valore visualizzato di una maniglia di spostamento o rotazione nella vista 3D |
| `pick_rim` | Bordo di un punto selezionato nella vista 3D |
| `cube_edge` | Contorno di una faccia del cubo di vista e di un pulsante di navigazione |
| `cube_label` | Etichetta di una faccia del cubo di vista |
| `cube_glyph_on` | Icona di un pulsante di navigazione attivato |
| `cube_glyph_off` | Icona di un pulsante di navigazione disattivato |
| `viewport_hint` | Suggerimento sui comandi nell'angolo della vista 3D |
| `marker_stem` | Stelo dell'indicatore dell'utensile durante la riproduzione |
| `marker_ring` | Anello dell'indicatore dell'utensile durante la riproduzione |
| `marker_dot` | Punto centrale dell'indicatore dell'utensile durante la riproduzione |
| `axis_x` | Asse X del pulsante Axes e di una maniglia |
| `axis_y` | Asse Y del pulsante Axes e di una maniglia |
| `axis_z` | Asse Z del pulsante Axes e di una maniglia |
| `viewport_hover` | Punto di passaggio del puntatore sul cubo di vista e faccetta del pezzo lavorato sotto il puntatore |
| `overlay_panel` | Sfondo del pannello di avanzamento della generazione sopra la vista 3D |
| `overlay_edge` | Contorno del pannello di avanzamento della generazione |
| `overlay_text` | Testo del pannello di avanzamento della generazione, e cornice e testo del suggerimento per il rilascio dei file |
| `overlay_track` | Traccia della barra di avanzamento della generazione |
| `drop_veil` | Velo sopra la vista 3D mentre un file viene trascinato sopra la finestra |
| `empty_hint` | Testo della vista 3D vuota |
| `pick_halo` | Alone scuro sotto uno spigolo selezionato e sotto la riga dell'elenco Geometry al passaggio del puntatore |
| `plate_hole` | Croci dei fori e nomi di righe e colonne di una piastra di fissaggio |
| `plate_dowel` | Rombi dei perni di riferimento di una piastra di fissaggio |
| `gcode_line` | Il movimento della riga G-code selezionata, nella vista 3D |
| `tool_ground` | Sfondo delle anteprime di utensile, portautensile e profilo |
| `tool_axis` | Linea d'asse dell'anteprima di un utensile |
| `tool_grid` | Linee di livello dell'anteprima del profilo utensile |
| `tool_flute` | Fascia tagliente nell'anteprima di un utensile |
| `tool_shank` | Gambo nell'anteprima di un utensile e in una miniatura della libreria |
| `tool_body` | Corpo del portautensile nell'anteprima di un utensile o di un portautensile |
| `tool_edge` | Contorno dell'anteprima di un utensile o di un portautensile |
| `tool_holder` | Contorno del portautensile nell'anteprima del profilo utensile e dell'utensile; il suo riempimento è di questo colore, parzialmente trasparente |
| `tool_note` | Note ed etichette nelle anteprime di utensile e portautensile |
| `tool_dim` | Linee di quota delle viste del portautensile e laterali |
| `thumb_flute` | Parte tagliente nella miniatura di un utensile della libreria |
| `tool_model_flute` | Parte tagliente (scanalature) dell'anteprima 3D dell'utensile, ombreggiata dalla luce |
| `tool_model_shank` | Gambo dell'anteprima 3D dell'utensile, ombreggiato dalla luce |
| `tool_model_holder` | Portautensile dell'anteprima 3D dell'utensile, ombreggiato dalla luce |
| `bad_ink` | Un valore rifiutato o una fresa che non può lavorare: testo e contorno |
| `warn_ink` | Un avviso del complesso utensile |
| `mount_axis` | Asse del mandrino nella pagina del corpo utensile e freccia longitudinale del tornio |
| `mount_radial` | Freccia radiale del tornio nella pagina del corpo utensile |
| `mount_tip` | Punto della punta dell'utensile nella pagina del corpo utensile |
| `mount_origin` | Anello dell'origine del modello nella pagina del corpo utensile |
| `mount_hint` | Testo del suggerimento di selezione nella pagina del corpo utensile |
| `close_hover` | Riempimento al passaggio del mouse del pulsante di chiusura di una finestra mobile |
| `close_ink` | La croce su un pulsante di chiusura quando il mouse vi passa sopra |

Un tema non imposta i colori che hanno un significato: i colori dell'esito di una simulazione (pulito, materiale residuo, sovrataglio, non valutato), i tipi di movimento (avanzamento, rapido, penetrazione), la selezione, i ruoli dei contorni di limitazione e il testo di avvisi, errori ed elementi mancanti delle pagine. Ogni modalità di visione dei colori (preferenze di vista) ha un proprio insieme fisso, e ogni insieme è verificato affinché questi colori restino distinguibili per quel tipo di visione. Un file di tema con una chiave di questo tipo viene rifiutato con "unknown token".

## Geometria (`geometry`, in punti)

Per ingrandire o ridurre l'intera interfaccia, non modificare queste dimensioni. Usare **Settings > Appearance > UI scale** (da 75 % a 250 %), oppure Ctrl+Plus, Ctrl+Minus e Ctrl+0. La scala dell'interfaccia modifica insieme testo, icone e spaziature, e l'app la conserva per l'avvio successivo.

| Impostazione | Che cosa modifica | Intervallo |
|---|---|---|
| `radius_widget` | Raggio di arrotondamento sugli spigoli dei comandi e delle celle della barra multifunzione | da 0 a 12 |
| `radius_window` | Raggio di arrotondamento sugli spigoli delle finestre | da 0 a 24 |
| `radius_menu` | Raggio di arrotondamento sugli spigoli di menu ed elenchi | da 0 a 24 |
| `item_spacing_x`, `item_spacing_y` | Spazio tra gli elementi | da 0 a 32 |
| `button_padding_x`, `button_padding_y` | Margine interno dei pulsanti | da 0 a 32 |
| `control_height` | Altezza minima di un campo di immissione | da 12 a 64 |
| `row_height` | Altezza di una riga dell'albero del browser | da 12 a 64 |
| `cell_h` | Altezza di una cella della barra multifunzione | da 24 a 96 |
| `cell_w` | Larghezza massima di una cella della barra multifunzione | da 24 a 96 |
| `glyph_px` | Lato di un glifo della barra multifunzione | da 8 a 64 |
| `font_label` | Didascalia sotto un glifo della barra multifunzione | da 6 a 32 |
| `font_label_min` | Dimensione minima di una didascalia della barra multifunzione troppo lunga per la sua cella. Non è mai maggiore di `font_label` | da 6 a 32 |
| `font_caption` | Didascalia dei gruppi della barra multifunzione | da 6 a 32 |
| `font_row` | Etichetta di riga del browser | da 6 a 32 |
| `font_row_suffix` | Suffisso di riga del browser | da 6 a 32 |
| `ribbon_tab_h` | Altezza della riga delle schede della barra multifunzione | da 12 a 48 |
| `ribbon_cell_top_gap` | Spazio dalla riga delle schede alle celle | da 0 a 24 |
| `ribbon_caption_gap` | Spazio dal riquadro delle celle alla riga delle didascalie | da 0 a 24 |
| `ribbon_caption_row_h` | Altezza della riga delle didascalie | da 12 a 48 |
| `ribbon_bottom_gap` | Spazio sotto la riga delle didascalie | da 0 a 24 |
| `tree_glyph_px` | Lato di un glifo dell'albero del browser | da 8 a 64 |
| `tree_inset_x` | Rientro sinistro della radice dell'albero del browser | da 0 a 32 |
| `tree_indent` | Rientro per ogni livello dell'albero del browser | da 0 a 32 |
| `tree_eye_reserve` | Larghezza riservata all'icona a occhio per la visibilità di una riga del browser | da 12 a 64 |
| `tree_pad_x`, `tree_pad_y` | Margine interno di un'intestazione e di una riga del browser | da 0 a 32 |
| `tree_suffix_gap` | Spazio dall'etichetta di una riga del browser al suo suffisso | da 0 a 32 |
| `tree_header_boost` | Dimensione aggiuntiva del carattere di un'intestazione del browser | da 0 a 12 |
| `highlight_stroke_px` | Spessore del tratto di una linea attiva, di un'evidenziazione di riga e di una destinazione di rilascio | da 0.5 a 8 |
| `window_margin` | Spazio tra il bordo di una finestra mobile e il suo contenuto | da 0 a 24 |
| `status_h` | Altezza della barra di stato in basso | da 16 a 64 |
| `ribbon_tab_pad_x` | Spazio su ciascun lato del nome di una scheda della barra multifunzione | da 2 a 32 |
| `ribbon_tab_gap` | Spazio tra due schede della barra multifunzione | da 0 a 24 |
| `ribbon_tab_stroke` | Spessore della sottolineatura della scheda attiva della barra multifunzione | da 1 a 8 |

I pulsanti e le etichette dei gruppi della barra multifunzione usano le dimensioni della barra multifunzione del kit SolidCraft (#5889). Le impostazioni `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` e `ribbon_bottom_gap` vengono ancora caricate da un file di tema, ma la barra multifunzione non le usa.

Le impostazioni delle schede delle lavorazioni `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` e `font_op_tab` non esistono più (#5962). Un file di tema che le contiene viene ancora caricato. CamCraft le ignora e le segnala una per una.

---

**Proporre una modifica:** [correggere la traduzione](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28it%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) o [correggere il testo inglese](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28it%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=it&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

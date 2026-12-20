> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Ein Theme erstellen

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

`assets/themes/theme.json.example` listet jede Einstellung auf, die eine Theme-Datei setzen kann. Jede Einstellung hat ihren Standardwert (das dunkle Theme).

1. Kopieren Sie `theme.json.example` im selben Ordner unter einem neuen Namen, der auf `.json` endet. Die App listet nur `.json`-Dateien auf, daher listet sie das Beispiel nie auf.
2. Ändern Sie `descriptor.name`. Setzen Sie `base` auf `dark` oder `light`.
3. Ändern Sie die gewünschten Werte. Löschen Sie die Einstellungen, die Sie nicht ändern möchten: Eine Einstellung, die die Datei weglässt, behält den Wert von `base`. Es gibt eine Ausnahme: Die Farben von Ansichtswürfel, Marker, Achse und Hover (`cube_edge` bis `viewport_hover`) folgen `viewport`. Wenn `viewport` die 3D-Ansicht auf einer dunklen Basis hell oder auf einer hellen Basis dunkel macht, nimmt jede dieser Farben, die die Datei weglässt, den Wert des anderen eingebauten Themes an.
4. Wählen Sie das Theme im Theme-Umschalter.

Der Loader lehnt eine Datei namentlich ab, wenn eine Farbe nicht `#rrggbb` oder `#rrggbbaa` ist, wenn ein Einstellungsname nicht bekannt ist oder wenn der Text auf seinem Untergrund nicht lesbar ist. Ein Geometriewert außerhalb seines Bereichs wird auf den Bereich begrenzt.

## Farben (`colors`)

| Einstellung | Was sie ändert |
|---|---|
| `ink` | Untergrund von Fenster und Panel |
| `ink_alt` | Untergrund von Ribbon, Browser und Kopfzeile |
| `well` | Eingabefelder und leere Vertiefungen |
| `text` | Fließtext |
| `text_dim` | Sekundärtext |
| `text_faint` | Deaktivierter Text und Hinweistext |
| `border` | Linien zwischen Bereichen |
| `accent` | Akzent für Auswahl und Hover |
| `accent_hover` | Akzent, wenn der Zeiger darüber steht |
| `field_bg` | Untergrund des Eingabefelds |
| `field_hover` | Untergrund des Eingabefelds unter dem Zeiger |
| `field_active` | Untergrund des Eingabefelds während der Bearbeitung |
| `selection_bg` | Textauswahl und Hervorhebung der geöffneten Liste |
| `selection_stroke` | Umriss einer Auswahl |
| `viewport` | Untergrund der 3D-Ansicht |
| `ribbon_ink` | Farbe eines einfachen Ribbon-Glyphs |
| `handle_shade` | Schatten unter einem Verschiebe- oder Drehgriff, seiner Anzeige und den Triaden des Ursprungs |
| `handle_text` | Anzeigetext eines Verschiebe- oder Drehgriffs in der 3D-Ansicht |
| `pick_rim` | Rand eines gewählten Punkts in der 3D-Ansicht |
| `cube_edge` | Umriss einer Fläche des Ansichtswürfels und einer Navigationsschaltfläche |
| `cube_label` | Beschriftung einer Fläche des Ansichtswürfels |
| `cube_glyph_on` | Glyph einer eingeschalteten Navigationsschaltfläche |
| `cube_glyph_off` | Glyph einer ausgeschalteten Navigationsschaltfläche |
| `viewport_hint` | Bedienhinweis in der Ecke der 3D-Ansicht |
| `marker_stem` | Stiel des Werkzeugmarkers während der Wiedergabe |
| `marker_ring` | Ring des Werkzeugmarkers während der Wiedergabe |
| `marker_dot` | Mittelpunkt des Werkzeugmarkers während der Wiedergabe |
| `axis_x` | X-Achse der Achsen-Schaltfläche und eines Griffs |
| `axis_y` | Y-Achse der Achsen-Schaltfläche und eines Griffs |
| `axis_z` | Z-Achse der Achsen-Schaltfläche und eines Griffs |
| `viewport_hover` | Hover-Punkt auf dem Ansichtswürfel und die überfahrene Facette des bearbeiteten Bauteils |
| `overlay_panel` | Untergrund des Fortschrittspanels der Erzeugung über der 3D-Ansicht |
| `overlay_edge` | Umriss des Fortschrittspanels der Erzeugung |
| `overlay_text` | Text des Fortschrittspanels der Erzeugung sowie Rahmen und Text des Hinweises zum Ablegen von Dateien |
| `overlay_track` | Spur des Fortschrittsbalkens der Erzeugung |
| `drop_veil` | Schleier über der 3D-Ansicht, während eine Datei über das Fenster gezogen wird |
| `empty_hint` | Text der leeren 3D-Ansicht |
| `pick_halo` | Dunkler Hof unter einer gewählten Kante und unter dem Hover einer Zeile der Geometrieliste |
| `plate_hole` | Lochkreuze sowie Zeilen- und Spaltennamen einer Aufspannplatte |
| `plate_dowel` | Passstift-Rauten einer Aufspannplatte |
| `gcode_line` | Die Bewegung der gewählten G-Code-Zeile in der 3D-Ansicht |
| `tool_ground` | Untergrund der Vorschauen von Werkzeug, Werkzeughalter und Kontur |
| `tool_axis` | Mittellinie einer Werkzeugvorschau |
| `tool_grid` | Höhenlinien der Kontur-Vorschau des Werkzeugs |
| `tool_flute` | Schneidband einer Werkzeugvorschau |
| `tool_shank` | Schaft einer Werkzeugvorschau und eines Bibliotheks-Vorschaubilds |
| `tool_body` | Körper des Werkzeughalters in einer Vorschau von Werkzeug oder Werkzeughalter |
| `tool_edge` | Umriss einer Vorschau von Werkzeug oder Werkzeughalter |
| `tool_holder` | Umriss des Werkzeughalters in der Werkzeugkontur- und Werkzeugvorschau; seine Füllung hat diese Farbe, teilweise transparent |
| `tool_note` | Hinweise und Beschriftungen in den Vorschauen von Werkzeug und Werkzeughalter |
| `tool_dim` | Bemaßungslinien der Werkzeughalter- und Seitenansichten |
| `thumb_flute` | Schneidteil eines Werkzeugbibliotheks-Vorschaubilds |
| `tool_model_flute` | Schneidteil (Spannuten) der 3D-Werkzeugvorschau, vom Licht schattiert |
| `tool_model_shank` | Schaft der 3D-Werkzeugvorschau, vom Licht schattiert |
| `tool_model_holder` | Werkzeughalter der 3D-Werkzeugvorschau, vom Licht schattiert |
| `bad_ink` | Ein abgelehnter Wert oder ein Fräser, der nicht arbeiten kann: Text und Umriss |
| `warn_ink` | Eine Warnung der Werkzeugbaugruppe |
| `mount_axis` | Spindelachse der Seite Werkzeugkörper und der Längspfeil der Drehmaschine |
| `mount_radial` | Radialpfeil der Drehmaschine der Seite Werkzeugkörper |
| `mount_tip` | Punkt der Werkzeugspitze der Seite Werkzeugkörper |
| `mount_origin` | Ring des Modell-Ursprungs der Seite Werkzeugkörper |
| `mount_hint` | Hinweistext zur Auswahl der Seite Werkzeugkörper |
| `close_hover` | Hover-Füllung der Schließen-Schaltfläche eines schwebenden Fensters |
| `close_ink` | Das Kreuz auf einer überfahrenen Schließen-Schaltfläche |

Ein Theme setzt nicht die Farben, die eine Bedeutung tragen: die Urteilsfarben einer Simulation (sauber, Restmaterial, Überschnitt, nicht beurteilt), die Bewegungsarten (Vorschub, Eilgang, Eintauchen), die Auswahl, die Grenzrollen sowie den Text für Warnung, Fehler und Fehlendes der Seiten. Jeder Farbsehmodus (Ansichtseinstellungen) hat seinen eigenen festen Satz, und jeder Satz wird so getestet, dass diese Farben für dieses Auge auseinanderbleiben. Eine Theme-Datei mit einem solchen Schlüssel wird mit "unknown token" (unbekanntes Token) abgelehnt.

## Geometrie (`geometry`, in Punkten)

Um die gesamte Oberfläche größer oder kleiner zu machen, ändern Sie diese Größen nicht. Verwenden Sie **Settings > Appearance > UI scale** (75 % bis 250 %) oder Ctrl+Plus, Ctrl+Minus und Ctrl+0. Die UI-Skalierung ändert Text, Symbole und Abstände gemeinsam, und die App behält sie für den nächsten Start.

| Einstellung | Was sie ändert | Bereich |
|---|---|---|
| `radius_widget` | Eckenradius von Bedienelementen und Ribbon-Zellen | 0 bis 12 |
| `radius_window` | Eckenradius von Fenstern | 0 bis 24 |
| `radius_menu` | Eckenradius von Menüs und Listen | 0 bis 24 |
| `item_spacing_x`, `item_spacing_y` | Abstand zwischen Elementen | 0 bis 32 |
| `button_padding_x`, `button_padding_y` | Innenabstand von Schaltflächen | 0 bis 32 |
| `control_height` | Mindesthöhe eines Eingabefelds | 12 bis 64 |
| `row_height` | Höhe einer Zeile des Browserbaums | 12 bis 64 |
| `cell_h` | Höhe einer Ribbon-Zelle | 24 bis 96 |
| `cell_w` | Größte Breite einer Ribbon-Zelle | 24 bis 96 |
| `glyph_px` | Kantenlänge eines Ribbon-Glyphs | 8 bis 64 |
| `font_label` | Beschriftung unter einem Ribbon-Glyph | 6 bis 32 |
| `font_label_min` | Kleinste Größe einer Ribbon-Beschriftung, die für ihre Zelle zu lang ist. Sie ist nie größer als `font_label` | 6 bis 32 |
| `font_caption` | Beschriftung einer Ribbon-Gruppe | 6 bis 32 |
| `font_row` | Beschriftung einer Browser-Zeile | 6 bis 32 |
| `font_row_suffix` | Suffix einer Browser-Zeile | 6 bis 32 |
| `ribbon_tab_h` | Höhe der Ribbon-Reiterzeile | 12 bis 48 |
| `ribbon_cell_top_gap` | Abstand von der Reiterzeile zu den Zellen | 0 bis 24 |
| `ribbon_caption_gap` | Abstand vom Zellenfeld zur Beschriftungszeile | 0 bis 24 |
| `ribbon_caption_row_h` | Höhe der Beschriftungszeile | 12 bis 48 |
| `ribbon_bottom_gap` | Abstand unter der Beschriftungszeile | 0 bis 24 |
| `tree_glyph_px` | Kantenlänge eines Glyphs des Browserbaums | 8 bis 64 |
| `tree_inset_x` | Linker Einzug der Wurzel des Browserbaums | 0 bis 32 |
| `tree_indent` | Einrückung für jede Ebene des Browserbaums | 0 bis 32 |
| `tree_eye_reserve` | Für das Sichtbarkeitsauge einer Browser-Zeile reservierte Breite | 12 bis 64 |
| `tree_pad_x`, `tree_pad_y` | Innenabstand von Browser-Kopfzeile und Browser-Zeile | 0 bis 32 |
| `tree_suffix_gap` | Abstand von der Beschriftung einer Browser-Zeile zu ihrem Suffix | 0 bis 32 |
| `tree_header_boost` | Zusätzliche Größe der Schrift der Browser-Kopfzeile | 0 bis 12 |
| `highlight_stroke_px` | Linienbreite einer aktiven Linie, einer Zeilenhervorhebung und eines Ablageziels | 0.5 bis 8 |
| `window_margin` | Abstand zwischen dem Rand eines schwebenden Fensters und seinem Inhalt | 0 bis 24 |
| `status_h` | Höhe der unteren Statusleiste | 16 bis 64 |
| `ribbon_tab_pad_x` | Abstand auf jeder Seite eines Ribbon-Reiternamens | 2 bis 32 |
| `ribbon_tab_gap` | Abstand zwischen zwei Ribbon-Reitern | 0 bis 24 |
| `ribbon_tab_stroke` | Stärke der Unterstreichung des aktiven Ribbon-Reiters | 1 bis 8 |

Die Schaltflächen und Gruppenbeschriftungen des Ribbons verwenden die Größen des Ribbons des SolidCraft-Kits (#5889). Die Einstellungen `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` und `ribbon_bottom_gap` werden weiterhin aus einer Theme-Datei geladen, aber das Ribbon verwendet sie nicht.

Die Einstellungen des Reiters für Arbeitsgänge `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` und `font_op_tab` gibt es nicht mehr (#5962). Eine Theme-Datei, die sie enthält, wird weiterhin geladen. CamCraft ignoriert sie und vermerkt jede einzelne.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28de%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=de&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28de%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=de&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).

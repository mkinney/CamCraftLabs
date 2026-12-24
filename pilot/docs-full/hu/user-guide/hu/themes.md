> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Téma készítése

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Az `assets/themes/theme.json.example` felsorolja az összes beállítást, amelyet egy témafájl megadhat. Minden beállításnak megvan az alapértelmezett értéke (a sötét téma).

1. Másolja a `theme.json.example` fájlt ugyanabban a mappában egy új, `.json` végződésű névre. Az alkalmazás csak a `.json` fájlokat listázza, így a példát soha nem listázza.
2. Módosítsa a `descriptor.name` értékét. Állítsa a `base` értékét `dark` vagy `light` értékre.
3. Módosítsa a kívánt értékeket. Törölje azokat a beállításokat, amelyeket nem akar módosítani: a fájlból kihagyott beállítás megtartja a `base` értékét. Egy kivétel van: a nézetkocka, a jelölő, a tengelyek és a rámutatás színei (a `cube_edge` beállítástól a `viewport_hover` beállításig) a `viewport` beállítást követik. Ha a `viewport` a 3D nézetet sötét alapon világossá, vagy világos alapon sötétté teszi, akkor ezek közül minden, a fájlból kihagyott szín a másik beépített téma értékét veszi fel.
4. Válassza ki a témát a témaváltóban.

A betöltő elutasítja a fájlt, és megnevezi azt, ha egy szín nem `#rrggbb` vagy `#rrggbbaa` formátumú, ha egy beállításnév ismeretlen, vagy ha a szöveg nem olvasható a hátterén. A tartományán kívül eső geometriai érték a tartomány határára korlátozódik.

## Színek (`colors`)

| Beállítás | Mit módosít |
|---|---|
| `ink` | Ablakok és panelek háttere |
| `ink_alt` | A menüszalag, a böngésző és a fejléc háttere |
| `well` | Beviteli mezők és üres mélyedések |
| `text` | Törzsszöveg |
| `text_dim` | Másodlagos szöveg |
| `text_faint` | Letiltott és súgószöveg |
| `border` | Területek közötti vonalak |
| `accent` | Kijelölés és rámutatás kiemelőszíne |
| `accent_hover` | Kiemelőszín, amikor a mutató fölötte van |
| `field_bg` | Beviteli mező háttere |
| `field_hover` | Beviteli mező háttere a mutató alatt |
| `field_active` | Beviteli mező háttere szerkesztés közben |
| `selection_bg` | Szövegkijelölés és a nyitott lista kiemelése |
| `selection_stroke` | Kijelölés körvonala |
| `viewport` | A 3D nézet háttere |
| `ribbon_ink` | Egyszerű menüszalag-ikon rajzolatának színe |
| `handle_shade` | Árnyék a mozgató vagy forgató fogantyú, annak értékkijelzése és az origó tengelyhármasai alatt |
| `handle_text` | A mozgató vagy forgató fogantyú értékkijelzésének szövege a 3D nézetben |
| `pick_rim` | A 3D nézetben kijelölt pont pereme |
| `cube_edge` | A nézetkocka egy lapjának és egy navigációs gombnak a körvonala |
| `cube_label` | A nézetkocka egy lapjának felirata |
| `cube_glyph_on` | Bekapcsolt navigációs gomb ikonja |
| `cube_glyph_off` | Kikapcsolt navigációs gomb ikonja |
| `viewport_hint` | Kezelési súgó a 3D nézet sarkában |
| `marker_stem` | A szerszámjelölő szára lejátszás közben |
| `marker_ring` | A szerszámjelölő gyűrűje lejátszás közben |
| `marker_dot` | A szerszámjelölő középpontja lejátszás közben |
| `axis_x` | Az Axes gomb és egy fogantyú X tengelye |
| `axis_y` | Az Axes gomb és egy fogantyú Y tengelye |
| `axis_z` | Az Axes gomb és egy fogantyú Z tengelye |
| `viewport_hover` | A nézetkockán a rámutatást jelző pont és a megmunkált alkatrész rámutatott háromszöglapja |
| `overlay_panel` | A generálás előrehaladását mutató panel háttere a 3D nézet fölött |
| `overlay_edge` | A generálás előrehaladását mutató panel körvonala |
| `overlay_text` | A generálás folyamatjelző paneljének szövege, valamint a fájlbehúzási tipp kerete és szövege |
| `overlay_track` | A generálás folyamatjelző sávjának háttérsávja |
| `drop_veil` | Fátyol a 3D nézet fölött, miközben egy fájlt húznak az ablak fölé |
| `empty_hint` | Az üres 3D nézet szövege |
| `pick_halo` | Sötét udvar a kijelölt él alatt, valamint a Geometry lista egy sora fölé vitt mutatónál megjelenő kiemelés alatt |
| `plate_hole` | Egy felfogólap furatkeresztjei, valamint sor- és oszlopnevei |
| `plate_dowel` | Egy felfogólap illesztőcsapjait jelölő rombuszok |
| `gcode_line` | A kijelölt G-kód-sor mozgása a 3D nézetben |
| `tool_ground` | A szerszám-, a szerszámtartó- és a profilelőnézetek háttere |
| `tool_axis` | A szerszámelőnézet középvonala |
| `tool_grid` | A szerszámprofil előnézetének szintvonalai |
| `tool_flute` | A szerszámelőnézet vágósávja |
| `tool_shank` | A szerszámelőnézet és a könyvtári miniatűr szára |
| `tool_body` | A szerszám vagy a szerszámtartó előnézetének tartóteste |
| `tool_edge` | A szerszám vagy a szerszámtartó előnézetének körvonala |
| `tool_holder` | A szerszámtartó körvonala a szerszámprofilban és a szerszámelőnézetben; a kitöltése ez a szín, részben átlátszóan |
| `tool_note` | Megjegyzések és feliratok a szerszám- és a szerszámtartó-előnézetekben |
| `tool_dim` | A szerszámtartó-nézet és az oldalnézet méretvonalai |
| `thumb_flute` | A szerszámkönyvtári miniatűr vágórésze |
| `tool_model_flute` | A 3D szerszámelőnézet vágórésze (hornyai), a fény szerint árnyalva |
| `tool_model_shank` | A 3D szerszámelőnézet szára, a fény szerint árnyalva |
| `tool_model_holder` | A 3D szerszámelőnézet szerszámtartója, a fény szerint árnyalva |
| `bad_ink` | Elutasított érték vagy működésre képtelen vágószerszám: szöveg és körvonal |
| `warn_ink` | A szerszámösszeállítás egy figyelmeztetése |
| `mount_axis` | Az alkalmazás szerszámtest-oldalán a főorsó tengelye és az eszterga hosszirányú nyila |
| `mount_radial` | Az alkalmazás szerszámtest-oldalán az eszterga sugárirányú nyila |
| `mount_tip` | Az alkalmazás szerszámtest-oldalán a szerszámcsúcs pontja |
| `mount_origin` | Az alkalmazás szerszámtest-oldalán a modellorigó gyűrűje |
| `mount_hint` | Az alkalmazás szerszámtest-oldalán a kijelölési tipp szövege |
| `close_hover` | Lebegő ablak bezárás gombjának kitöltése, amikor a mutató fölötte áll |
| `close_ink` | A kereszt a bezárás gombon, amikor a mutató fölötte áll |

A téma nem állítja be a jelentést hordozó színeket: a szimuláció minősítési színeit (tiszta, maradékanyag, túlvágás, nem értékelt), a mozgástípusokat (előtolás, gyorsmenet, bemerülés), a kijelölést, a határolások szerepeit, valamint az oldalak figyelmeztető, hiba- és hiányjelző szövegeit. Minden színlátási módnak (View preferences) saját rögzített készlete van, és minden készletet teszteltek, hogy ezek a színek az adott látású szem számára megkülönböztethetők maradjanak. Az ilyen kulcsot tartalmazó témafájlt a program "unknown token" (ismeretlen token) üzenettel utasítja el.

## Geometria (`geometry`, pontban)

A teljes felhasználói felület nagyításához vagy kicsinyítéséhez ne ezeket a méreteket módosítsa. Használja a **Settings > Appearance > UI scale** beállítást (75 %–250 %), vagy a Ctrl+Plus, Ctrl+Minus és Ctrl+0 billentyűket. A felület léptéke együtt módosítja a szöveget, az ikonokat és a térközöket, és az alkalmazás a következő indításkor is megőrzi.

| Beállítás | Mit módosít | Tartomány |
|---|---|---|
| `radius_widget` | A vezérlőelemek és a menüszalagcellák sarokrádiusza | 0–12 |
| `radius_window` | Az ablakok sarokrádiusza | 0–24 |
| `radius_menu` | A menük és listák sarokrádiusza | 0–24 |
| `item_spacing_x`, `item_spacing_y` | Az elemek közötti térköz | 0–32 |
| `button_padding_x`, `button_padding_y` | A gombok belső margója | 0–32 |
| `control_height` | A beviteli mező legkisebb magassága | 12–64 |
| `row_height` | A böngészőfa egy sorának magassága | 12–64 |
| `cell_h` | A menüszalagcella magassága | 24–96 |
| `cell_w` | A menüszalagcella legnagyobb szélessége | 24–96 |
| `glyph_px` | A menüszalagikon élhossza | 8–64 |
| `font_label` | A menüszalagikon alatti felirat | 6–32 |
| `font_label_min` | A cellájához képest túl hosszú menüszalag-felirat legkisebb mérete. Soha nem nagyobb, mint `font_label` | 6–32 |
| `font_caption` | A menüszalagcsoport felirata | 6–32 |
| `font_row` | A böngészősor felirata | 6–32 |
| `font_row_suffix` | A böngészősor utótagja | 6–32 |
| `ribbon_tab_h` | A menüszalag lapfülsorának magassága | 12–48 |
| `ribbon_cell_top_gap` | A lapfülsor és a cellák közötti térköz | 0–24 |
| `ribbon_caption_gap` | A cellakeret és a feliratsor közötti térköz | 0–24 |
| `ribbon_caption_row_h` | A feliratsor magassága | 12–48 |
| `ribbon_bottom_gap` | A feliratsor alatti térköz | 0–24 |
| `tree_glyph_px` | A böngészőfa ikonjának élhossza | 8–64 |
| `tree_inset_x` | A böngészőfa gyökerének bal oldali behúzása | 0–32 |
| `tree_indent` | A böngészőfa egyes szintjeinek behúzása | 0–32 |
| `tree_eye_reserve` | A böngészősor láthatósági szem ikonja számára fenntartott szélesség | 12–64 |
| `tree_pad_x`, `tree_pad_y` | A böngésző fejlécének és sorának belső margója | 0–32 |
| `tree_suffix_gap` | A böngészősor felirata és utótagja közötti térköz | 0–32 |
| `tree_header_boost` | A böngészőfejléc betűtípusának többletmérete | 0–12 |
| `highlight_stroke_px` | Az aktív elválasztó vonal, a sorkiemelés és az ejtési cél vonalvastagsága | 0.5–8 |
| `window_margin` | A lebegő ablak széle és tartalma közötti hely | 0–24 |
| `status_h` | Az alsó állapotsáv magassága | 16–64 |
| `ribbon_tab_pad_x` | A menüszalag-lapfül nevének két oldalán lévő hely | 2–32 |
| `ribbon_tab_gap` | Két menüszalag-lapfül közötti térköz | 0–24 |
| `ribbon_tab_stroke` | Az aktív menüszalag-lapfül aláhúzásának vastagsága | 1–8 |

A menüszalag gombjai és csoportfeliratai a SolidCraft készlet menüszalagjának méreteit használják (#5889). A `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` és `ribbon_bottom_gap` beállítás továbbra is betöltődik a témafájlból, de a menüszalag nem használja őket.

A `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` és `font_op_tab` műveletlapfül-beállítás már nem létezik (#5962). Az ezeket tartalmazó témafájl továbbra is betöltődik. A CamCraft figyelmen kívül hagyja őket, és mindegyiket feljegyzi.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

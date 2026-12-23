> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Vytvoření motivu

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Soubor `assets/themes/theme.json.example` uvádí všechna nastavení, která lze v souboru motivu nastavit. Každé nastavení má svou výchozí hodnotu (tmavý motiv).

1. Zkopírujte `theme.json.example` pod nový název končící na `.json` do stejné složky. Aplikace vypisuje pouze soubory `.json`, takže vzorový soubor nikdy neuvede.
2. Změňte `descriptor.name`. Nastavte `base` na `dark` nebo `light`.
3. Změňte hodnoty, které chcete. Odstraňte nastavení, která měnit nechcete: nastavení, které v souboru chybí, si ponechá hodnotu z `base`. Existuje jedna výjimka: barvy pohledové kostky, značky, os a zvýraznění při najetí ukazatelem (`cube_edge` až `viewport_hover`) se řídí podle `viewport`. Pokud `viewport` udělá 3D zobrazení světlým na tmavém základu, nebo tmavým na světlém základu, každá z těchto barev, která v souboru chybí, převezme hodnotu z druhého vestavěného motivu.
4. Vyberte motiv v přepínači motivů.

Zavaděč odmítne soubor a uvede jeho název, když některá barva není ve tvaru `#rrggbb` nebo `#rrggbbaa`, když není znám název některého nastavení nebo když text není čitelný na svém pozadí. Geometrická hodnota mimo svůj rozsah se omezí na tento rozsah.

## Barvy (`colors`)

| Nastavení | Co mění |
|---|---|
| `ink` | Pozadí oken a panelů |
| `ink_alt` | Pozadí pásu karet, prohlížeče a záhlaví |
| `well` | Vstupní pole a prázdné zapuštěné plochy |
| `text` | Základní text |
| `text_dim` | Sekundární text |
| `text_faint` | Text zakázaných prvků a nápověd |
| `border` | Čáry mezi oblastmi |
| `accent` | Zvýrazňovací barva výběru a najetí ukazatelem |
| `accent_hover` | Zvýrazňovací barva, když je nad prvkem ukazatel |
| `field_bg` | Pozadí vstupního pole |
| `field_hover` | Pozadí vstupního pole pod ukazatelem |
| `field_active` | Pozadí vstupního pole během jeho úpravy |
| `selection_bg` | Výběr textu a zvýraznění v otevřeném seznamu |
| `selection_stroke` | Obrys výběru |
| `viewport` | Pozadí 3D zobrazení |
| `ribbon_ink` | Barva kresby běžné ikony na pásu karet |
| `handle_shade` | Stín pod úchytem pro posun nebo otočení, jeho číselným údajem a trojosými kříži počátku |
| `handle_text` | Text číselného údaje úchytu pro posun nebo otočení ve 3D zobrazení |
| `pick_rim` | Lem vybraného bodu ve 3D zobrazení |
| `cube_edge` | Obrys stěny pohledové kostky a navigačního tlačítka |
| `cube_label` | Popisek stěny pohledové kostky |
| `cube_glyph_on` | Ikona zapnutého navigačního tlačítka |
| `cube_glyph_off` | Ikona vypnutého navigačního tlačítka |
| `viewport_hint` | Nápověda k ovládání v rohu 3D zobrazení |
| `marker_stem` | Dřík značky nástroje během přehrávání |
| `marker_ring` | Kroužek značky nástroje během přehrávání |
| `marker_dot` | Středová tečka značky nástroje během přehrávání |
| `axis_x` | Osa X tlačítka Axes a úchytu |
| `axis_y` | Osa Y tlačítka Axes a úchytu |
| `axis_z` | Osa Z tlačítka Axes a úchytu |
| `viewport_hover` | Tečka při najetí na pohledovou kostku a faseta obrobené součásti pod ukazatelem |
| `overlay_panel` | Pozadí panelu průběhu generování nad 3D zobrazením |
| `overlay_edge` | Obrys panelu průběhu generování |
| `overlay_text` | Text panelu průběhu generování a rámeček a text nápovědy pro přetažení souboru |
| `overlay_track` | Dráha ukazatele průběhu generování |
| `drop_veil` | Závoj přes 3D zobrazení, zatímco se nad oknem přetahuje soubor |
| `empty_hint` | Text prázdného 3D zobrazení |
| `pick_halo` | Tmavá záře pod vybranou hranou a pod řádkem v seznamu Geometry, na který ukazuje kurzor |
| `plate_hole` | Křížky otvorů a názvy řad a sloupců upínací desky |
| `plate_dowel` | Kosočtverce kolíkových otvorů upínací desky |
| `gcode_line` | Pohyb vybraného řádku G-kódu ve 3D zobrazení |
| `tool_ground` | Pozadí náhledů nástroje, držáku a profilu |
| `tool_axis` | Osa náhledu nástroje |
| `tool_grid` | Výškové linky náhledu profilu nástroje |
| `tool_flute` | Pás řezné části v náhledu nástroje |
| `tool_shank` | Stopka v náhledu nástroje a v miniatuře v knihovně |
| `tool_body` | Těleso držáku v náhledu nástroje nebo držáku |
| `tool_edge` | Obrys v náhledu nástroje nebo držáku |
| `tool_holder` | Obrys držáku v profilu nástroje a v náhledu nástroje; jeho výplň má tuto barvu a je částečně průhledná |
| `tool_note` | Poznámky a popisky v náhledech nástroje a držáku |
| `tool_dim` | Kótovací čáry rozměrů v zobrazení držáku a v bočním zobrazení |
| `thumb_flute` | Řezná část v miniatuře knihovny nástrojů |
| `tool_model_flute` | Řezná část (drážky) ve 3D náhledu nástroje, stínovaná světlem |
| `tool_model_shank` | Stopka ve 3D náhledu nástroje, stínovaná světlem |
| `tool_model_holder` | Držák ve 3D náhledu nástroje, stínovaný světlem |
| `bad_ink` | Odmítnutá hodnota nebo řezný nástroj, který nemůže pracovat: text a obrys |
| `warn_ink` | Varování u sestavy nástroje |
| `mount_axis` | Osa vřetena na stránce tělesa nástroje a šipka podélného směru soustruhu |
| `mount_radial` | Šipka radiálního směru soustruhu na stránce tělesa nástroje |
| `mount_tip` | Bod špičky nástroje na stránce tělesa nástroje |
| `mount_origin` | Kroužek počátku modelu na stránce tělesa nástroje |
| `mount_hint` | Text nápovědy k výběru na stránce tělesa nástroje |
| `close_hover` | Výplň zavíracího tlačítka plovoucího okna při najetí kurzorem |
| `close_ink` | Křížek na zavíracím tlačítku, na kterém je kurzor |

Motiv nenastavuje barvy, které nesou význam: barvy verdiktu simulace (čisté, zbytkový materiál, zaříznutí, neposouzeno), druhy pohybů (pracovní posuv, rychloposuv, zanoření), výběr, role hranic a texty varování, chyb a chybějících údajů na stránkách. Každý režim barevného vidění (View preferences) má vlastní pevnou sadu a každá sada je otestována, aby tyto barvy zůstaly pro dané vidění rozlišitelné. Soubor motivu s takovým klíčem je odmítnut se zprávou "unknown token" (neznámý token).

## Geometrie (`geometry`, v bodech)

Chcete-li celé uživatelské rozhraní zvětšit nebo zmenšit, tyto velikosti neměňte. Použijte **Settings > Appearance > UI scale** (75 % až 250 %) nebo Ctrl+Plus, Ctrl+Minus a Ctrl+0. Měřítko uživatelského rozhraní mění text, ikony a rozestupy společně a aplikace si ho zapamatuje pro příští spuštění.

| Nastavení | Co mění | Rozsah |
|---|---|---|
| `radius_widget` | Poloměr zaoblení rohů ovládacích prvků a buněk pásu karet | 0 až 12 |
| `radius_window` | Poloměr zaoblení rohů oken | 0 až 24 |
| `radius_menu` | Poloměr zaoblení rohů nabídek a seznamů | 0 až 24 |
| `item_spacing_x`, `item_spacing_y` | Mezera mezi položkami | 0 až 32 |
| `button_padding_x`, `button_padding_y` | Vnitřní okraj tlačítek | 0 až 32 |
| `control_height` | Minimální výška vstupního pole | 12 až 64 |
| `row_height` | Výška řádku stromu prohlížeče | 12 až 64 |
| `cell_h` | Výška buňky pásu karet | 24 až 96 |
| `cell_w` | Největší šířka buňky pásu karet | 24 až 96 |
| `glyph_px` | Délka hrany ikony v pásu karet | 8 až 64 |
| `font_label` | Popisek pod ikonou v pásu karet | 6 až 32 |
| `font_label_min` | Nejmenší velikost popisku v pásu karet, který je pro svou buňku příliš dlouhý. Nikdy není větší než `font_label` | 6 až 32 |
| `font_caption` | Popisek skupiny v pásu karet | 6 až 32 |
| `font_row` | Popisek řádku prohlížeče | 6 až 32 |
| `font_row_suffix` | Přípona řádku prohlížeče | 6 až 32 |
| `ribbon_tab_h` | Výška řádku s kartami pásu karet | 12 až 48 |
| `ribbon_cell_top_gap` | Mezera od řádku karet k buňkám | 0 až 24 |
| `ribbon_caption_gap` | Mezera od rámečku buněk k řádku popisků | 0 až 24 |
| `ribbon_caption_row_h` | Výška řádku popisků | 12 až 48 |
| `ribbon_bottom_gap` | Mezera pod řádkem popisků | 0 až 24 |
| `tree_glyph_px` | Délka hrany ikony ve stromu prohlížeče | 8 až 64 |
| `tree_inset_x` | Levé odsazení kořene stromu prohlížeče | 0 až 32 |
| `tree_indent` | Odsazení pro každou úroveň stromu prohlížeče | 0 až 32 |
| `tree_eye_reserve` | Šířka vyhrazená pro ikonu oka (viditelnost) v řádku prohlížeče | 12 až 64 |
| `tree_pad_x`, `tree_pad_y` | Vnitřní okraj záhlaví a řádku prohlížeče | 0 až 32 |
| `tree_suffix_gap` | Mezera od popisku řádku prohlížeče k jeho příponě | 0 až 32 |
| `tree_header_boost` | Zvětšení písma záhlaví prohlížeče | 0 až 12 |
| `highlight_stroke_px` | Šířka čáry aktivní linky, zvýraznění řádku a cíle přetažení | 0.5 až 8 |
| `window_margin` | Prostor mezi okrajem plovoucího okna a jeho obsahem | 0 až 24 |
| `status_h` | Výška spodního stavového pruhu | 16 až 64 |
| `ribbon_tab_pad_x` | Prostor na každé straně názvu karty pásu karet | 2 až 32 |
| `ribbon_tab_gap` | Mezera mezi dvěma kartami pásu karet | 0 až 24 |
| `ribbon_tab_stroke` | Tloušťka podtržení aktivní karty pásu karet | 1 až 8 |

Tlačítka a popisky skupin v pásu karet používají velikosti pásu karet ze sady SolidCraft (#5889). Nastavení `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` a `ribbon_bottom_gap` se ze souboru motivu stále načítají, ale pás karet je nepoužívá.

Nastavení karet operací `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` a `font_op_tab` už neexistují (#5962). Soubor motivu, který je obsahuje, se stále načte. CamCraft je ignoruje a každé z nich zaznamená.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

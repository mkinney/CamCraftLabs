> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Gör ett tema

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

`assets/themes/theme.json.example` listar varje inställning som en temafil kan ange. Varje inställning har sitt standardvärde (det mörka temat).

1. Kopiera `theme.json.example` till ett nytt namn som slutar på `.json`, i samma mapp. Appen listar endast `.json`-filer, så den listar aldrig exemplet.
2. Ändra `descriptor.name`. Sätt `base` till `dark` eller `light`.
3. Ändra de värden du vill. Ta bort de inställningar du inte vill ändra: en inställning som filen utelämnar behåller värdet för `base`. Det finns ett undantag: färgerna för vykub, markör, axel och hovring (`cube_edge` till `viewport_hover`) följer `viewport`. Om `viewport` gör 3D-vyn ljus på en mörk bas, eller mörk på en ljus bas, tar var och en av dessa färger som filen utelämnar värdet från det andra inbyggda temat.
4. Välj temat i temaväxlaren.

Inläsaren avvisar filen och anger dess namn när en färg inte är `#rrggbb` eller `#rrggbbaa`, när ett inställningsnamn inte är känt, eller när texten inte är läsbar mot sin bakgrund. Ett geometrivärde utanför sitt intervall kläms till intervallet.

## Färger (`colors`)

| Inställning | Vad den ändrar |
|---|---|
| `ink` | Fönster- och panelbakgrund |
| `ink_alt` | Bakgrund för menyband, bläddrare och rubrik |
| `well` | Inmatningsfält och tomma fördjupningar |
| `text` | Brödtext |
| `text_dim` | Sekundär text |
| `text_faint` | Inaktiverad text och tipstext |
| `border` | Linjer mellan områden |
| `accent` | Accent för markering och hovring |
| `accent_hover` | Accent när pekaren är över den |
| `field_bg` | Bakgrund för inmatningsfält |
| `field_hover` | Bakgrund för inmatningsfält under pekaren |
| `field_active` | Bakgrund för inmatningsfält medan det redigeras |
| `selection_bg` | Textmarkering och markering av öppen lista |
| `selection_stroke` | Kontur för en markering |
| `viewport` | Bakgrund för 3D-vyn |
| `ribbon_ink` | Bläck för en enkel menybandsglyf |
| `handle_shade` | Skugga under ett flytt- eller vridhandtag, dess avläsning och origotriaderna |
| `handle_text` | Avläsningstext för ett flytt- eller vridhandtag i 3D-vyn |
| `pick_rim` | Kant på en plockad punkt i 3D-vyn |
| `cube_edge` | Kontur för en sida på vykuben och för en navigeringsknapp |
| `cube_label` | Etikett för en sida på vykuben |
| `cube_glyph_on` | Glyf för en navigeringsknapp som är på |
| `cube_glyph_off` | Glyf för en navigeringsknapp som är av |
| `viewport_hint` | Tips om reglagen i hörnet av 3D-vyn |
| `marker_stem` | Stam för verktygsmarkören under uppspelning |
| `marker_ring` | Ring för verktygsmarkören under uppspelning |
| `marker_dot` | Centrumprick för verktygsmarkören under uppspelning |
| `axis_x` | X-axel för Axlar-knappen och för ett handtag |
| `axis_y` | Y-axel för Axlar-knappen och för ett handtag |
| `axis_z` | Z-axel för Axlar-knappen och för ett handtag |
| `viewport_hover` | Hovringsprick på vykuben och den hovrade facetten på den bearbetade detaljen |
| `overlay_panel` | Bakgrund för förloppspanelen för generering över 3D-vyn |
| `overlay_edge` | Kontur för förloppspanelen för generering |
| `overlay_text` | Text i förloppspanelen för generering samt ram och text för tipset om filsläpp |
| `overlay_track` | Spår för förloppsindikatorn för generering |
| `drop_veil` | Slöja över 3D-vyn medan en fil dras över fönstret |
| `empty_hint` | Text i den tomma 3D-vyn |
| `pick_halo` | Mörk halo under en plockad kant och under radhovring i geometrilistan |
| `plate_hole` | Hålkors samt rad- och kolumnnamn på en fixturplatta |
| `plate_dowel` | Styrpinnens romber på en fixturplatta |
| `gcode_line` | Rörelsen för den valda G-kodraden, i 3D-vyn |
| `tool_ground` | Bakgrund för förhandsvisningarna av verktyg, verktygshållare och profil |
| `tool_axis` | Centrumlinje för en verktygsförhandsvisning |
| `tool_grid` | Nivålinjer för förhandsvisningen av verktygsprofilen |
| `tool_flute` | Skärband för en verktygsförhandsvisning |
| `tool_shank` | Skaft för en verktygsförhandsvisning och för en biblioteksminiatyr |
| `tool_body` | Verktygshållarens kropp i en förhandsvisning av verktyg eller verktygshållare |
| `tool_edge` | Kontur för en förhandsvisning av verktyg eller verktygshållare |
| `tool_holder` | Verktygshållarens kontur i verktygsprofilen och verktygsförhandsvisningen; dess fyllning är den här färgen, delvis transparent |
| `tool_note` | Noter och etiketter i förhandsvisningarna av verktyg och verktygshållare |
| `tool_dim` | Måttlinjer i verktygshållarvyn och sidovyerna |
| `thumb_flute` | Skärande del av en miniatyr i verktygsbiblioteket |
| `tool_model_flute` | Skärande del (spånspår) av 3D-förhandsvisningen av verktyget, skuggad av ljuset |
| `tool_model_shank` | Skaft på 3D-förhandsvisningen av verktyget, skuggat av ljuset |
| `tool_model_holder` | Verktygshållare på 3D-förhandsvisningen av verktyget, skuggad av ljuset |
| `bad_ink` | Ett avvisat värde eller ett skärverktyg som inte kan arbeta: text och kontur |
| `warn_ink` | En varning för det sammansatta verktyget |
| `mount_axis` | Spindelaxel på sidan för verktygskroppen, och svarvens längsgående pil |
| `mount_radial` | Svarvens radiella pil på sidan för verktygskroppen |
| `mount_tip` | Prick för verktygsspetsen på sidan för verktygskroppen |
| `mount_origin` | Ring för modellens origo på sidan för verktygskroppen |
| `mount_hint` | Plocktipstext på sidan för verktygskroppen |
| `close_hover` | Hovringsfyllning för ett flytande fönsters stängningsknapp |
| `close_ink` | Korset på en hovrad stängningsknapp |

Ett tema anger inte färgerna som bär en betydelse: bedömningsfärgerna för en simulering (ren, kvarvarande, inskärning i detaljen, inte bedömd), rörelseslagen (matning, snabbmatning, dykning), markeringen, begränsningsrollerna och varnings-, fel- och saknad text på sidorna. Varje färgseendeläge (Vyinställningar) har sin egen fasta uppsättning, och varje uppsättning testas så att dessa färger hålls isär för det ögat. En temafil med en sådan nyckel avvisas med "unknown token" (okänd token).

## Geometri (`geometry`, i punkter)

För att göra hela UI större eller mindre, ändra inte de här storlekarna. Använd **Settings > Appearance > UI scale** (75 % till 250 %), eller Ctrl+Plus, Ctrl+Minus och Ctrl+0. UI-skalan ändrar text, ikoner och avstånd tillsammans, och appen sparar den så att den gäller även vid nästa start.

| Inställning | Vad den ändrar | Intervall |
|---|---|---|
| `radius_widget` | Hörnradie för reglage och menyfliksceller | 0 till 12 |
| `radius_window` | Hörnradie för fönster | 0 till 24 |
| `radius_menu` | Hörnradie för menyer och listor | 0 till 24 |
| `item_spacing_x`, `item_spacing_y` | Mellanrum mellan objekt | 0 till 32 |
| `button_padding_x`, `button_padding_y` | Knapputfyllnad | 0 till 32 |
| `control_height` | Minsta höjd för ett inmatningsfält | 12 till 64 |
| `row_height` | Höjd för en rad i bläddrarträdet | 12 till 64 |
| `cell_h` | Höjd för en menyflikscell | 24 till 96 |
| `cell_w` | Största bredd för en menyflikscell | 24 till 96 |
| `glyph_px` | Kant för en menyfliksglyf | 8 till 64 |
| `font_label` | Bildtext under en menyfliksglyf | 6 till 32 |
| `font_label_min` | Minsta storlek för en bildtext i menyfliken som är för lång för sin cell. Den är aldrig större än `font_label` | 6 till 32 |
| `font_caption` | Bildtext för menyfliksgrupp | 6 till 32 |
| `font_row` | Etikett för bläddrarrad | 6 till 32 |
| `font_row_suffix` | Suffix för bläddrarrad | 6 till 32 |
| `ribbon_tab_h` | Höjd för flikraden i menyfliken | 12 till 48 |
| `ribbon_cell_top_gap` | Mellanrum från flikraden till cellerna | 0 till 24 |
| `ribbon_caption_gap` | Mellanrum från cellrutan till bildtextraden | 0 till 24 |
| `ribbon_caption_row_h` | Höjd för bildtextraden | 12 till 48 |
| `ribbon_bottom_gap` | Mellanrum under bildtextraden | 0 till 24 |
| `tree_glyph_px` | Kant för en glyf i bläddrarträdet | 8 till 64 |
| `tree_inset_x` | Vänster inskott för bläddrarträdets rot | 0 till 32 |
| `tree_indent` | Indrag för varje nivå i bläddrarträdet | 0 till 32 |
| `tree_eye_reserve` | Bredd som hålls för synlighetsögat på en bläddrarrad | 12 till 64 |
| `tree_pad_x`, `tree_pad_y` | Utfyllnad för bläddrarens rubrik och rad | 0 till 32 |
| `tree_suffix_gap` | Mellanrum från en bläddrarrads etikett till dess suffix | 0 till 32 |
| `tree_header_boost` | Extra storlek för bläddrarens rubriktypsnitt | 0 till 12 |
| `highlight_stroke_px` | Linjebredd för en aktiv linje, en radmarkering och ett släppmål | 0.5 till 8 |
| `window_margin` | Utrymme mellan kanten på ett flytande fönster och dess innehåll | 0 till 24 |
| `status_h` | Höjd för den nedre statusremsan | 16 till 64 |
| `ribbon_tab_pad_x` | Utrymme på varje sida av namnet på en flik i menyfliken | 2 till 32 |
| `ribbon_tab_gap` | Mellanrum mellan två flikar i menyfliken | 0 till 24 |
| `ribbon_tab_stroke` | Tjocklek på understrecket för den aktiva fliken i menyfliken | 1 till 8 |

Menyflikens knappar och gruppetiketter använder storlekarna hos SolidCraft-kitets menyflik (#5889). Inställningarna `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` och `ribbon_bottom_gap` läses fortfarande in från en temafil, men menyfliken använder dem inte.

Operationsflikens inställningar `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` och `font_op_tab` finns inte längre (#5962). En temafil som har dem läses fortfarande in. CamCraft ignorerar dem och noterar var och en.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

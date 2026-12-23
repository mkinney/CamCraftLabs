> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Een thema maken

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

`assets/themes/theme.json.example` vermeldt elke instelling die een themabestand kan zetten. Elke instelling heeft zijn standaardwaarde (het donkere thema).

1. Kopieer `theme.json.example` naar een nieuwe naam die eindigt op `.json`, in dezelfde map. De app vermeldt alleen `.json`-bestanden, dus zij vermeldt het voorbeeld nooit.
2. Wijzig `descriptor.name`. Zet `base` op `dark` of `light`.
3. Wijzig de waarden die u wilt. Verwijder de instellingen die u niet wilt wijzigen: een instelling die het bestand weglaat behoudt de waarde van `base`. Er is één uitzondering: de kleuren van de weergavekubus, de markering, de as en de hover (`cube_edge` tot `viewport_hover`) volgen `viewport`. Als `viewport` de 3D-weergave licht maakt op een donkere basis, of donker op een lichte basis, krijgt elk van deze kleuren die het bestand weglaat de waarde van het andere ingebouwde thema.
4. Selecteer het thema in de themaschakelaar.

De lader weigert het bestand en noemt de naam ervan wanneer een kleur niet `#rrggbb` of `#rrggbbaa` is, wanneer een instellingsnaam niet bekend is, of wanneer de tekst niet leesbaar is tegen zijn ondergrond. Een geometriewaarde buiten zijn bereik wordt tot het bereik afgeklemd.

## Kleuren (`colors`)

| Instelling | Wat het wijzigt |
|---|---|
| `ink` | Ondergrond van venster en paneel |
| `ink_alt` | Ondergrond van lint, browser en kop |
| `well` | Invoervelden en lege uitsparingen |
| `text` | Hoofdtekst |
| `text_dim` | Secundaire tekst |
| `text_faint` | Uitgeschakelde tekst en hinttekst |
| `border` | Lijnen tussen gebieden |
| `accent` | Accent van selectie en hover |
| `accent_hover` | Accent wanneer de aanwijzer erover staat |
| `field_bg` | Ondergrond van het invoerveld |
| `field_hover` | Ondergrond van het invoerveld onder de aanwijzer |
| `field_active` | Ondergrond van het invoerveld terwijl het wordt bewerkt |
| `selection_bg` | Tekstselectie en markering van een open lijst |
| `selection_stroke` | Omtrek van een selectie |
| `viewport` | Ondergrond van de 3D-weergave |
| `ribbon_ink` | Inkt van een gewone glyph van het lint |
| `handle_shade` | Schaduw onder een verplaats- of draaihandgreep, zijn uitlezing en de triades van de oorsprong |
| `handle_text` | Uitlezingstekst van een verplaats- of draaihandgreep in de 3D-weergave |
| `pick_rim` | Rand van een gekozen punt in de 3D-weergave |
| `cube_edge` | Omtrek van een vlak van de weergavekubus en van een navigatieknop |
| `cube_label` | Label van een vlak van de weergavekubus |
| `cube_glyph_on` | Glyph van een navigatieknop die aan staat |
| `cube_glyph_off` | Glyph van een navigatieknop die uit staat |
| `viewport_hint` | Bedieningshint in de hoek van de 3D-weergave |
| `marker_stem` | Steel van de gereedschapsmarkering tijdens het afspelen |
| `marker_ring` | Ring van de gereedschapsmarkering tijdens het afspelen |
| `marker_dot` | Middenstip van de gereedschapsmarkering tijdens het afspelen |
| `axis_x` | X-as van de knop Axes en van een handgreep |
| `axis_y` | Y-as van de knop Axes en van een handgreep |
| `axis_z` | Z-as van de knop Axes en van een handgreep |
| `viewport_hover` | Hoverstip op de weergavekubus en het aangewezen facet van het bewerkte stuk |
| `overlay_panel` | Ondergrond van het voortgangspaneel van het genereren over de 3D-weergave |
| `overlay_edge` | Omtrek van het voortgangspaneel van het genereren |
| `overlay_text` | Tekst van het voortgangspaneel van het genereren, en het kader en de tekst van de hint voor het neerzetten van een bestand |
| `overlay_track` | Spoor van de voortgangsbalk van het genereren |
| `drop_veil` | Sluier over de 3D-weergave terwijl een bestand over het venster wordt gesleept |
| `empty_hint` | Tekst van de lege 3D-weergave |
| `pick_halo` | Donkere halo onder een gekozen rand en onder de rij-hover van de Geometry-lijst |
| `plate_hole` | Gatkruizen en rij- en kolomnamen van een opspanplaat |
| `plate_dowel` | Paspenruiten van een opspanplaat |
| `gcode_line` | De beweging van de geselecteerde G-code-regel, in de 3D-weergave |
| `tool_ground` | Achtergrond van de voorbeelden van snijgereedschap, gereedschapshouder en profiel |
| `tool_axis` | Hartlijn van een voorbeeld van het snijgereedschap |
| `tool_grid` | Niveaulijnen van het voorbeeld van het profiel van het snijgereedschap |
| `tool_flute` | Snijband van een voorbeeld van het snijgereedschap |
| `tool_shank` | Schacht van een voorbeeld van het snijgereedschap en van een bibliotheekminiatuur |
| `tool_body` | Lichaam van de gereedschapshouder in een voorbeeld van een snijgereedschap of gereedschapshouder |
| `tool_edge` | Omtrek van een voorbeeld van een snijgereedschap of gereedschapshouder |
| `tool_holder` | Omtrek van de gereedschapshouder in het profiel van het snijgereedschap en in het voorbeeld van het snijgereedschap; de vulling is deze kleur, deels transparant |
| `tool_note` | Notities en labels in de voorbeelden van het snijgereedschap en de gereedschapshouder |
| `tool_dim` | Maatlijnen van de gereedschapshouder en de zijaanzichten |
| `thumb_flute` | Snijdend deel van een miniatuur in de bibliotheek van snijgereedschap |
| `tool_model_flute` | Snijdend deel (spaangroeven) van het 3D-voorbeeld van het snijgereedschap, door het licht beschaduwd |
| `tool_model_shank` | Schacht van het 3D-voorbeeld van het snijgereedschap, door het licht beschaduwd |
| `tool_model_holder` | Gereedschapshouder van het 3D-voorbeeld van het snijgereedschap, door het licht beschaduwd |
| `bad_ink` | Een geweigerde waarde of een frees die niet kan werken: tekst en omtrek |
| `warn_ink` | Een waarschuwing van de samenstelling van het snijgereedschap |
| `mount_axis` | Spilas van de pagina van het lichaam van het snijgereedschap, en de langspijl van de draaibank |
| `mount_radial` | De radiaal geplaatste pijl van de draaibank op de pagina van het lichaam van het snijgereedschap |
| `mount_tip` | Stip van de punt van het snijgereedschap op de pagina van het lichaam van het snijgereedschap |
| `mount_origin` | Ring van de modeloorsprong op de pagina van het lichaam van het snijgereedschap |
| `mount_hint` | Hinttekst voor het aanwijzen op de pagina van het lichaam van het snijgereedschap |
| `close_hover` | Hover-vulling van de sluitknop van een zwevend venster |
| `close_ink` | Het kruis op een sluitknop bij zweven |

Een thema stelt de kleuren die een betekenis dragen niet in: de beoordelingskleuren van een simulatie (schoon, restmateriaal, insnijding in het stuk, niet beoordeeld), de soorten beweging (voeding, ijlgang, insteken), de selectie, de rollen van de begrenzing, en de waarschuwingstekst, de fouttekst en de ontbrekende tekst van de pagina's. Elke kleurzienmodus (weergavevoorkeuren) heeft een eigen vaste set, en elke set wordt getest zodat deze kleuren voor dat oog uit elkaar blijven. Een themabestand met zo'n sleutel wordt geweigerd met "unknown token" (onbekend token).

## Geometrie (`geometry`, in punten)

Om de hele UI groter of kleiner te maken, wijzig deze maten niet. Gebruik **Settings > Appearance > UI scale** (75 % tot 250 %), of Ctrl+Plus, Ctrl+Minus en Ctrl+0. De UI-schaal wijzigt tekst, pictogrammen en tussenruimte samen, en de app bewaart die voor de volgende start.

| Instelling | Wat het wijzigt | Bereik |
|---|---|---|
| `radius_widget` | Afrondingsstraal van besturingselementen en lintcellen | 0 tot 12 |
| `radius_window` | Afrondingsstraal van vensters | 0 tot 24 |
| `radius_menu` | Afrondingsstraal van menu's en lijsten | 0 tot 24 |
| `item_spacing_x`, `item_spacing_y` | Tussenruimte tussen elementen | 0 tot 32 |
| `button_padding_x`, `button_padding_y` | Opvulling van een knop | 0 tot 32 |
| `control_height` | Minimumhoogte van een invoerveld | 12 tot 64 |
| `row_height` | Hoogte van een rij van de browserboom | 12 tot 64 |
| `cell_h` | Hoogte van een lintcel | 24 tot 96 |
| `cell_w` | Grootste breedte van een lintcel | 24 tot 96 |
| `glyph_px` | Zijde van een lintglief | 8 tot 64 |
| `font_label` | Bijschrift onder een lintglief | 6 tot 32 |
| `font_label_min` | Kleinste grootte van een lintbijschrift dat te lang is voor de cel. Het is nooit groter dan `font_label` | 6 tot 32 |
| `font_caption` | Bijschrift van een lintgroep | 6 tot 32 |
| `font_row` | Label van een browserrij | 6 tot 32 |
| `font_row_suffix` | Achtervoegsel van een browserrij | 6 tot 32 |
| `ribbon_tab_h` | Hoogte van de tabbladrij van het lint | 12 tot 48 |
| `ribbon_cell_top_gap` | Tussenruimte van de tabbladrij tot de cellen | 0 tot 24 |
| `ribbon_caption_gap` | Tussenruimte van het celvak tot de bijschriftrij | 0 tot 24 |
| `ribbon_caption_row_h` | Hoogte van de bijschriftrij | 12 tot 48 |
| `ribbon_bottom_gap` | Tussenruimte onder de bijschriftrij | 0 tot 24 |
| `tree_glyph_px` | Zijde van een glief van de browserboom | 8 tot 64 |
| `tree_inset_x` | Linker inzet van de wortel van de browserboom | 0 tot 32 |
| `tree_indent` | Inspringing voor elk niveau van de browserboom | 0 tot 32 |
| `tree_eye_reserve` | Breedte vrijgehouden voor het zichtbaarheidsoog van een browserrij | 12 tot 64 |
| `tree_pad_x`, `tree_pad_y` | Opvulling van een browserkop en een browserrij | 0 tot 32 |
| `tree_suffix_gap` | Tussenruimte van het label van een browserrij tot het achtervoegsel ervan | 0 tot 32 |
| `tree_header_boost` | Extra grootte van het lettertype van een browserkop | 0 tot 12 |
| `highlight_stroke_px` | Lijndikte van een actieve lijn, een rijmarkering en een neerzetdoel | 0.5 tot 8 |
| `window_margin` | Ruimte tussen de rand van een zwevend venster en de inhoud ervan | 0 tot 24 |
| `status_h` | Hoogte van de onderste statusstrook | 16 tot 64 |
| `ribbon_tab_pad_x` | Ruimte aan elke zijde van een naam van een linttabblad | 2 tot 32 |
| `ribbon_tab_gap` | Tussenruimte tussen twee linttabbladen | 0 tot 24 |
| `ribbon_tab_stroke` | Dikte van de onderstreping van het actieve linttabblad | 1 tot 8 |

De knoppen en groepslabels van het lint gebruiken de maten van het lint van de SolidCraft-kit (#5889). De instellingen `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` en `ribbon_bottom_gap` worden nog uit een themabestand geladen, maar het lint gebruikt ze niet.

De instellingen van het bewerkingstabblad `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` en `font_op_tab` bestaan niet meer (#5962). Een themabestand dat ze bevat, wordt nog geladen. CamCraft negeert ze en noteert elk ervan.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

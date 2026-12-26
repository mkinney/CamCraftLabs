> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Lag et tema

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

`assets/themes/theme.json.example` viser alle innstillingene som en temafil kan angi. Hver innstilling har sin standardverdi (det mørke temaet).

1. Kopier `theme.json.example` til et nytt navn som slutter på `.json`, i samme mappe. Appen viser bare `.json`-filer, så den viser aldri eksempelet.
2. Endre `descriptor.name`. Sett `base` til `dark` eller `light`.
3. Endre verdiene du vil endre. Slett innstillingene du ikke vil endre: en innstilling som filen utelater, beholder verdien fra `base`. Det finnes ett unntak: fargene for visningskuben, markøren, aksene og pekerfremhevingen (`cube_edge` til `viewport_hover`) følger `viewport`. Hvis `viewport` gjør 3D-visningen lys på en mørk base, eller mørk på en lys base, får hver av disse fargene som filen utelater, verdien fra det andre innebygde temaet.
4. Velg temaet i temavelgeren.

Lasteren avviser en fil og oppgir filnavnet når en farge ikke er `#rrggbb` eller `#rrggbbaa`, når et innstillingsnavn er ukjent, eller når teksten ikke er leselig mot bakgrunnen. En geometriverdi utenfor sitt område begrenses til området.

## Farger (`colors`)

| Innstilling | Hva den endrer |
|---|---|
| `ink` | Bakgrunn for vinduer og paneler |
| `ink_alt` | Bakgrunn for båndet, utforskeren og overskriftene |
| `well` | Inndatafelt og tomme fordypninger |
| `text` | Brødtekst |
| `text_dim` | Sekundærtekst |
| `text_faint` | Deaktivert tekst og hinttekst |
| `border` | Linjer mellom områder |
| `accent` | Aksentfarge for utvalg og pekerfremheving |
| `accent_hover` | Aksentfarge når pekeren er over den |
| `field_bg` | Bakgrunn for inndatafelt |
| `field_hover` | Bakgrunn for inndatafelt under pekeren |
| `field_active` | Bakgrunn for inndatafelt mens det redigeres |
| `selection_bg` | Tekstmarkering og fremheving i åpne lister |
| `selection_stroke` | Omriss av et utvalg |
| `viewport` | Bakgrunn for 3D-visningen |
| `ribbon_ink` | Strekfarge for et vanlig symbol på båndet |
| `handle_shade` | Skygge under et håndtak for flytting eller rotering, verdivisningen for det og aksekryssene ved origo |
| `handle_text` | Tekst i verdivisningen for et håndtak for flytting eller rotering i 3D-visningen |
| `pick_rim` | Kant rundt et valgt punkt i 3D-visningen |
| `cube_edge` | Omriss av en flate på visningskuben og av en navigasjonsknapp |
| `cube_label` | Etikett på en flate på visningskuben |
| `cube_glyph_on` | Symbol på en navigasjonsknapp som er på |
| `cube_glyph_off` | Symbol på en navigasjonsknapp som er av |
| `viewport_hint` | Betjeningshint i hjørnet av 3D-visningen |
| `marker_stem` | Stammen på verktøymarkøren under avspilling |
| `marker_ring` | Ringen på verktøymarkøren under avspilling |
| `marker_dot` | Midtpunktet på verktøymarkøren under avspilling |
| `axis_x` | X-aksen for Axes-knappen og for et håndtak |
| `axis_y` | Y-aksen for Axes-knappen og for et håndtak |
| `axis_z` | Z-aksen for Axes-knappen og for et håndtak |
| `viewport_hover` | Pekerpunktet på visningskuben og fasetten under pekeren på den maskinerte delen |
| `overlay_panel` | Bakgrunn for fremdriftspanelet for generering over 3D-visningen |
| `overlay_edge` | Omriss av fremdriftspanelet for generering |
| `overlay_text` | Teksten i fremdriftspanelet for generering, og rammen og teksten i hintet om å slippe en fil |
| `overlay_track` | Sporet til fremdriftslinjen for generering |
| `drop_veil` | Sløret over 3D-visningen mens en fil dras over vinduet |
| `empty_hint` | Teksten i den tomme 3D-visningen |
| `pick_halo` | Mørk glorie under en valgt kant og under en rad i Geometry-listen når pekeren er over den |
| `plate_hole` | Hullkryssene og rad- og kolonnenavnene på en oppspenningsplate |
| `plate_dowel` | Rombene som markerer styrepinnene på en oppspenningsplate |
| `gcode_line` | Bevegelsen til den valgte G-kodelinjen, i 3D-visningen |
| `tool_ground` | Bakgrunnen i forhåndsvisningene av verktøy, verktøyholder og profil |
| `tool_axis` | Senterlinjen i en forhåndsvisning av et verktøy |
| `tool_grid` | Nivålinjene i forhåndsvisningen av verktøyprofilen |
| `tool_flute` | Skjærebåndet i en forhåndsvisning av et verktøy |
| `tool_shank` | Skaftet i en forhåndsvisning av et verktøy og i et miniatyrbilde i biblioteket |
| `tool_body` | Holderkroppen i en forhåndsvisning av et verktøy eller en verktøyholder |
| `tool_edge` | Omrisset i en forhåndsvisning av et verktøy eller en verktøyholder |
| `tool_holder` | Omrisset av verktøyholderen i verktøyprofilen og i forhåndsvisningen av verktøyet; fyllet har denne fargen, delvis gjennomsiktig |
| `tool_note` | Merknader og etiketter i forhåndsvisningene av verktøy og verktøyholder |
| `tool_dim` | Dimensjonslinjene i holdervisningen og sidevisningen |
| `thumb_flute` | Skjærende del i et miniatyrbilde i verktøybiblioteket |
| `tool_model_flute` | Skjærende del (sponsporene) i 3D-forhåndsvisningen av verktøyet, skyggelagt av lyset |
| `tool_model_shank` | Skaftet i 3D-forhåndsvisningen av verktøyet, skyggelagt av lyset |
| `tool_model_holder` | Verktøyholderen i 3D-forhåndsvisningen av verktøyet, skyggelagt av lyset |
| `bad_ink` | En avvist verdi eller et skjæreverktøy som ikke kan fungere: tekst og omriss |
| `warn_ink` | En advarsel om verktøysammenstillingen |
| `mount_axis` | Spindelaksen på siden for verktøykroppen, og pilen for dreiebenkens langsretning |
| `mount_radial` | Dreiebenkens radiale pil på siden for verktøykroppen |
| `mount_tip` | Punktet for verktøyspissen på siden for verktøykroppen |
| `mount_origin` | Ringen for modellens origo på siden for verktøykroppen |
| `mount_hint` | Hinteksten for valg på siden for verktøykroppen |
| `close_hover` | Fyllet på lukkeknappen til et flytende vindu når pekeren er over den |
| `close_ink` | Krysset på en lukkeknapp når pekeren er over den |

Et tema angir ikke fargene som har en betydning: vurderingsfargene i en simulering (ren, restmateriale, overskjæring, ikke vurdert), bevegelsestypene (mating, hurtiggang, nedstikk), utvalget, rollene til begrensningene og teksten for advarsel, feil og manglende innhold på sidene. Hver fargesynsmodus (View preferences) har sitt eget faste sett, og hvert sett er testet slik at disse fargene kan skilles fra hverandre med den typen fargesyn. En temafil med en slik nøkkel blir avvist med "unknown token" (ukjent token).

## Geometri (`geometry`, i punkter)

Ikke endre disse størrelsene for å gjøre hele brukergrensesnittet større eller mindre. Bruk **Settings > Appearance > UI scale** (75 % til 250 %), eller Ctrl+Plus, Ctrl+Minus og Ctrl+0. UI-skaleringen endrer tekst, ikoner og avstander samtidig, og appen husker den og bruker den også ved neste oppstart.

| Innstilling | Hva den endrer | Område |
|---|---|---|
| `radius_widget` | Hjørneradius på kontroller og celler i båndet | 0 til 12 |
| `radius_window` | Hjørneradius på vinduer | 0 til 24 |
| `radius_menu` | Hjørneradius på menyer og lister | 0 til 24 |
| `item_spacing_x`, `item_spacing_y` | Mellomrom mellom elementer | 0 til 32 |
| `button_padding_x`, `button_padding_y` | Innvendig marg i knapper | 0 til 32 |
| `control_height` | Minste høyde på et inndatafelt | 12 til 64 |
| `row_height` | Høyden på en rad i utforskertreet | 12 til 64 |
| `cell_h` | Høyden på en celle i båndet | 24 til 96 |
| `cell_w` | Største bredde på en celle i båndet | 24 til 96 |
| `glyph_px` | Sidekanten på et symbol i båndet | 8 til 64 |
| `font_label` | Bildeteksten under et symbol i båndet | 6 til 32 |
| `font_label_min` | Minste størrelse på en bildetekst i båndet som er for lang for cellen sin. Den er aldri større enn `font_label` | 6 til 32 |
| `font_caption` | Bildeteksten til en gruppe i båndet | 6 til 32 |
| `font_row` | Etiketten på en rad i utforskeren | 6 til 32 |
| `font_row_suffix` | Suffikset på en rad i utforskeren | 6 til 32 |
| `ribbon_tab_h` | Høyden på faneraden i båndet | 12 til 48 |
| `ribbon_cell_top_gap` | Mellomrommet fra faneraden til cellene | 0 til 24 |
| `ribbon_caption_gap` | Mellomrommet fra celleboksen til bildetekstraden | 0 til 24 |
| `ribbon_caption_row_h` | Høyden på bildetekstraden | 12 til 48 |
| `ribbon_bottom_gap` | Mellomrommet under bildetekstraden | 0 til 24 |
| `tree_glyph_px` | Sidekanten på et symbol i utforskertreet | 8 til 64 |
| `tree_inset_x` | Venstre innrykk for roten i utforskertreet | 0 til 32 |
| `tree_indent` | Innrykk for hvert nivå i utforskertreet | 0 til 32 |
| `tree_eye_reserve` | Bredden som er satt av til synlighetsøyet på en rad i utforskeren | 12 til 64 |
| `tree_pad_x`, `tree_pad_y` | Innvendig marg i en overskrift og en rad i utforskeren | 0 til 32 |
| `tree_suffix_gap` | Mellomrommet fra etiketten på en rad i utforskeren til suffikset | 0 til 32 |
| `tree_header_boost` | Ekstra størrelse på skriften i en overskrift i utforskeren | 0 til 12 |
| `highlight_stroke_px` | Linjebredden på en aktiv skillelinje, en radutheving og et slippmål | 0.5 til 8 |
| `window_margin` | Avstanden mellom kanten på et flytende vindu og innholdet | 0 til 24 |
| `status_h` | Høyden på statuslinjen nederst | 16 til 64 |
| `ribbon_tab_pad_x` | Plassen på hver side av et fanenavn i båndet | 2 til 32 |
| `ribbon_tab_gap` | Mellomrommet mellom to faner i båndet | 0 til 24 |
| `ribbon_tab_stroke` | Tykkelsen på understrekingen av den aktive fanen i båndet | 1 til 8 |

Knappene og gruppeetikettene i båndet bruker størrelsene fra båndet i SolidCraft-settet (#5889). Innstillingene `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` og `ribbon_bottom_gap` lastes fortsatt inn fra en temafil, men båndet bruker dem ikke.

Innstillingene for operasjonsfaner `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` og `font_op_tab` finnes ikke lenger (#5962). En temafil som har dem, lastes fortsatt inn. CamCraft ignorerer dem og noterer hver enkelt.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28no%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28no%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

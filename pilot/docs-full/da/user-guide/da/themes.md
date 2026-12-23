> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Lav et tema

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

`assets/themes/theme.json.example` viser hver indstilling, som en temafil kan sætte. Hver indstilling har sin standardværdi (det mørke tema).

1. Kopiér `theme.json.example` til et nyt navn, der ender på `.json`, i samme mappe. Appen viser kun `.json`-filer, så den viser aldrig eksemplet.
2. Ret `descriptor.name`. Sæt `base` til `dark` eller `light`.
3. Ret de værdier, du vil ændre. Slet de indstillinger, du ikke vil ændre: en indstilling, som filen udelader, beholder værdien fra `base`. Der er én undtagelse: farverne for visningsterningen, værktøjsmarkøren, akserne og hover (`cube_edge` til `viewport_hover`) følger `viewport`. Hvis `viewport` gør 3D-visningen lys på en mørk base eller mørk på en lys base, får hver af disse farver, som filen udelader, værdien fra det andet indbyggede tema.
4. Vælg temaet i temaskifteren.

Indlæseren afviser en fil og nævner den ved navn, når en farve ikke er `#rrggbb` eller `#rrggbbaa`, når et indstillingsnavn er ukendt, eller når teksten ikke kan læses mod sin baggrund. En geometriværdi uden for sit område begrænses til området.

## Farver (`colors`)

| Indstilling | Hvad den ændrer |
|---|---|
| `ink` | Baggrund for vinduer og paneler |
| `ink_alt` | Baggrund for bånd, browser og overskrifter |
| `well` | Indtastningsfelter og tomme fordybninger |
| `text` | Brødtekst |
| `text_dim` | Sekundær tekst |
| `text_faint` | Deaktiveret tekst og tiptekst |
| `border` | Linjer mellem områder |
| `accent` | Accentfarve for markering og hover |
| `accent_hover` | Accentfarve, når markøren er over den |
| `field_bg` | Baggrund for indtastningsfelter |
| `field_hover` | Baggrund for et indtastningsfelt under markøren |
| `field_active` | Baggrund for et indtastningsfelt, mens det redigeres |
| `selection_bg` | Tekstmarkering og fremhævning i åbne lister |
| `selection_stroke` | Omrids af en markering |
| `viewport` | Baggrund for 3D-visningen |
| `ribbon_ink` | Stregfarve for et almindeligt ikon i båndet |
| `handle_shade` | Skygge under et flytte- eller drejehåndtag, dets værdivisning og aksekorsene i nulpunkterne |
| `handle_text` | Tekst i værdivisningen for et flytte- eller drejehåndtag i 3D-visningen |
| `pick_rim` | Kant om et valgt punkt i 3D-visningen |
| `cube_edge` | Omrids af en side på visningsterningen og af en navigationsknap |
| `cube_label` | Etiket på en side af visningsterningen |
| `cube_glyph_on` | Ikon på en navigationsknap, der er slået til |
| `cube_glyph_off` | Ikon på en navigationsknap, der er slået fra |
| `viewport_hint` | Betjeningstip i hjørnet af 3D-visningen |
| `marker_stem` | Stilken på værktøjsmarkøren under afspilning |
| `marker_ring` | Ringen på værktøjsmarkøren under afspilning |
| `marker_dot` | Midterprikken på værktøjsmarkøren under afspilning |
| `axis_x` | X-akse på knappen Axes og på et håndtag |
| `axis_y` | Y-akse på knappen Axes og på et håndtag |
| `axis_z` | Z-akse på knappen Axes og på et håndtag |
| `viewport_hover` | Hover-prikken på visningsterningen og den facet på den bearbejdede del, som markøren er over |
| `overlay_panel` | Baggrund for statuspanelet for generering over 3D-visningen |
| `overlay_edge` | Omrids af statuspanelet for generering |
| `overlay_text` | Teksten i statuspanelet for generering samt rammen og teksten i tippet om at slippe en fil |
| `overlay_track` | Sporet i statuslinjen for generering |
| `drop_veil` | Slør over 3D-visningen, mens en fil trækkes hen over vinduet |
| `empty_hint` | Teksten i den tomme 3D-visning |
| `pick_halo` | Mørk glorie under en valgt kant og under rækken i Geometry-listen, når markøren holdes over den |
| `plate_hole` | Hulkryds samt række- og kolonnenavne på en opspændingsplade |
| `plate_dowel` | Dyvelromber på en opspændingsplade |
| `gcode_line` | Bevægelsen i den valgte G-code-linje, i 3D-visningen |
| `tool_ground` | Baggrunden i forhåndsvisningerne af værktøj, holder og profil |
| `tool_axis` | Centerlinjen i en forhåndsvisning af et værktøj |
| `tool_grid` | Niveaulinjerne i forhåndsvisningen af værktøjets profil |
| `tool_flute` | Det skærende bånd i en forhåndsvisning af et værktøj |
| `tool_shank` | Skaftet i en forhåndsvisning af et værktøj og i en miniature i biblioteket |
| `tool_body` | Holderens legeme i en forhåndsvisning af et værktøj eller en holder |
| `tool_edge` | Omridset i en forhåndsvisning af et værktøj eller en holder |
| `tool_holder` | Holderens omrids i værktøjets profil og i forhåndsvisningen af værktøjet; udfyldningen har denne farve og er delvist gennemsigtig |
| `tool_note` | Noter og etiketter i forhåndsvisningerne af værktøj og holder |
| `tool_dim` | Mållinjer i visningerne af holderen og fra siden |
| `thumb_flute` | Den skærende del i en miniature i værktøjsbiblioteket |
| `tool_model_flute` | Den skærende del (skærene) i 3D-forhåndsvisningen af værktøjet, skyggelagt af lyset |
| `tool_model_shank` | Skaftet i 3D-forhåndsvisningen af værktøjet, skyggelagt af lyset |
| `tool_model_holder` | Holderen i 3D-forhåndsvisningen af værktøjet, skyggelagt af lyset |
| `bad_ink` | En afvist værdi eller en fræser, der ikke kan fungere: tekst og omrids |
| `warn_ink` | En advarsel om værktøjets sammensatte enhed |
| `mount_axis` | Spindelaksen på siden for værktøjets legeme og drejebænkens pil for langsretningen |
| `mount_radial` | Drejebænkens radiale pil på siden for værktøjets legeme |
| `mount_tip` | Prikken for værktøjsspidsen på siden for værktøjets legeme |
| `mount_origin` | Ringen for modellens referencepunkt på siden for værktøjets legeme |
| `mount_hint` | Vejledningsteksten om valg på siden for værktøjets legeme |
| `close_hover` | Udfyldningen i et svævende vindues lukkeknap, når markøren holdes over den |
| `close_ink` | Krydset på en lukkeknap, som markøren holdes over |

Et tema fastlægger ikke de farver, der har en betydning: farverne for vurderingen i en simulering (ren, restmateriale, overskæring, ikke vurderet), bevægelsestyperne (tilspænding, ilgang, indstikning), markeringen, begrænsningernes roller samt teksten for advarsler, fejl og manglende indhold på siderne. Hver farvesynstilstand (View preferences) har sit eget faste farvesæt, og hvert sæt er testet, så disse farver kan skelnes fra hinanden med den pågældende type farvesyn. En temafil med en sådan nøgle afvises med "unknown token".

## Geometri (`geometry`, i punkter)

Hvis hele brugerfladen skal være større eller mindre, må du ikke ændre disse størrelser. Brug **Settings > Appearance > UI scale** (75 % til 250 %) eller Ctrl+Plus, Ctrl+Minus og Ctrl+0. Skaleringen af brugerfladen ændrer tekst, ikoner og afstande samlet, og appen gemmer den til næste start.

| Indstilling | Hvad den ændrer | Område |
|---|---|---|
| `radius_widget` | Hjørneradius på betjeningselementer og båndceller | 0 til 12 |
| `radius_window` | Hjørneradius på vinduer | 0 til 24 |
| `radius_menu` | Hjørneradius på menuer og lister | 0 til 24 |
| `item_spacing_x`, `item_spacing_y` | Mellemrum mellem elementer | 0 til 32 |
| `button_padding_x`, `button_padding_y` | Indvendig margen i knapper | 0 til 32 |
| `control_height` | Mindste højde på et indtastningsfelt | 12 til 64 |
| `row_height` | Højden på en række i browsertræet | 12 til 64 |
| `cell_h` | Højden på en båndcelle | 24 til 96 |
| `cell_w` | Største bredde på en båndcelle | 24 til 96 |
| `glyph_px` | Sidelængden på et ikon i båndet | 8 til 64 |
| `font_label` | Teksten under et ikon i båndet | 6 til 32 |
| `font_label_min` | Mindste størrelse på en tekst i båndet, der er for lang til sin celle. Den er aldrig større end `font_label` | 6 til 32 |
| `font_caption` | Teksten for en gruppe i båndet | 6 til 32 |
| `font_row` | Etiketten på en række i browseren | 6 til 32 |
| `font_row_suffix` | Suffikset på en række i browseren | 6 til 32 |
| `ribbon_tab_h` | Højden på båndets fanerække | 12 til 48 |
| `ribbon_cell_top_gap` | Mellemrum fra fanerækken til cellerne | 0 til 24 |
| `ribbon_caption_gap` | Mellemrum fra cellefeltet til tekstrækken | 0 til 24 |
| `ribbon_caption_row_h` | Højden på tekstrækken | 12 til 48 |
| `ribbon_bottom_gap` | Mellemrum under tekstrækken | 0 til 24 |
| `tree_glyph_px` | Sidelængden på et ikon i browsertræet | 8 til 64 |
| `tree_inset_x` | Venstre indrykning af browsertræets rod | 0 til 32 |
| `tree_indent` | Indrykning for hvert niveau i browsertræet | 0 til 32 |
| `tree_eye_reserve` | Bredden, der er reserveret til synlighedsøjet i en række i browseren | 12 til 64 |
| `tree_pad_x`, `tree_pad_y` | Indvendig margen i en overskrift og en række i browseren | 0 til 32 |
| `tree_suffix_gap` | Mellemrum fra etiketten på en række i browseren til dens suffiks | 0 til 32 |
| `tree_header_boost` | Ekstra størrelse på skriften i en overskrift i browseren | 0 til 12 |
| `highlight_stroke_px` | Stregbredden for en aktiv skillelinje, en fremhævet række og et område, hvor man kan slippe | 0.5 til 8 |
| `window_margin` | Afstanden mellem kanten af et svævende vindue og dets indhold | 0 til 24 |
| `status_h` | Højden på statusfeltet nederst | 16 til 64 |
| `ribbon_tab_pad_x` | Plads på hver side af navnet på en fane i båndet | 2 til 32 |
| `ribbon_tab_gap` | Mellemrum mellem to faner i båndet | 0 til 24 |
| `ribbon_tab_stroke` | Tykkelsen på understregningen af den aktive fane i båndet | 1 til 8 |

Båndets knapper og gruppeetiketter bruger størrelserne fra båndet i SolidCraft-kittet (#5889). Indstillingerne `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` og `ribbon_bottom_gap` indlæses stadig fra en temafil, men båndet bruger dem ikke.

Indstillingerne `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` og `font_op_tab` for operationsfanerne findes ikke længere (#5962). En temafil, der indeholder dem, kan stadig indlæses. CamCraft ignorerer dem og noterer hver enkelt.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28da%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28da%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

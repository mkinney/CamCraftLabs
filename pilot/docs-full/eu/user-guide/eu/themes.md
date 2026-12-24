> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Sortu gai bat

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

`assets/themes/theme.json.example` fitxategiak gai-fitxategi batek ezar dezakeen ezarpen bakoitza zerrendatzen du. Ezarpen bakoitzak bere balio lehenetsia du (gai iluna).

1. Kopiatu `theme.json.example` karpeta berean, `.json` amaiera duen izen berri batekin. Aplikazioak `.json` fitxategiak bakarrik zerrendatzen ditu; beraz, ez du inoiz adibidea zerrendatzen.
2. Aldatu `descriptor.name`. Ezarri `base` aukeran `dark` edo `light`.
3. Aldatu nahi dituzun balioak. Ezabatu aldatu nahi ez dituzun ezarpenak: fitxategiak ematen ez duen ezarpen batek `base` gaiaren balioa mantentzen du. Salbuespen bat dago: bista-kuboaren, markatzailearen, ardatzen eta erakuslea gainean jartzean agertzen diren koloreek (`cube_edge` eta `viewport_hover` artekoak) `viewport` ezarpenari jarraitzen diote. `viewport` ezarpenak 3D bista argi egiten badu oinarri ilun batean, edo ilun oinarri argi batean, fitxategiak ematen ez dituen kolore horietako bakoitzak integratutako beste gaiaren balioa hartzen du.
4. Hautatu gaia gai-aldatzailean.

Kargatzaileak fitxategia baztertzen du, haren izena adieraziz, kolore bat `#rrggbb` edo `#rrggbbaa` ez denean, ezarpen-izen bat ezezaguna denean edo testua bere hondoaren gainean irakurgarria ez denean. Bere tartetik kanpo dagoen geometria-balio bat tartera mugatzen da.

## Koloreak (`colors`)

| Ezarpena | Zer aldatzen duen |
|---|---|
| `ink` | Leihoaren eta panelen hondoa |
| `ink_alt` | Zintaren, arakatzailearen eta goiburuaren hondoa |
| `well` | Sarrera-eremuak eta barrunbe hutsak |
| `text` | Gorputz-testua |
| `text_dim` | Bigarren mailako testua |
| `text_faint` | Desgaitutako testua eta argibide-testua |
| `border` | Eremuen arteko lerroak |
| `accent` | Hautapenaren eta erakuslea gainean jartzearen azentu-kolorea |
| `accent_hover` | Azentu-kolorea erakuslea gainean dagoenean |
| `field_bg` | Sarrera-eremuaren hondoa |
| `field_hover` | Sarrera-eremuaren hondoa erakuslearen azpian |
| `field_active` | Sarrera-eremuaren hondoa editatzen ari den bitartean |
| `selection_bg` | Testu-hautapenaren eta irekitako zerrendaren nabarmentzea |
| `selection_stroke` | Hautapen baten ingerada |
| `viewport` | 3D bistaren hondoa |
| `ribbon_ink` | Zintako ikono arrunt baten tinta |
| `handle_shade` | Mugitzeko edo biratzeko helduleku baten, haren balio-adierazlearen eta jatorriko triedroen azpiko itzala |
| `handle_text` | 3D bistako mugitzeko edo biratzeko helduleku baten balio-adierazlearen testua |
| `pick_rim` | 3D bistan hautatutako puntu baten ertza |
| `cube_edge` | Bista-kuboaren aurpegi baten eta nabigazio-botoi baten ingerada |
| `cube_label` | Bista-kuboaren aurpegi baten etiketa |
| `cube_glyph_on` | Aktibatuta dagoen nabigazio-botoi baten ikonoa |
| `cube_glyph_off` | Desaktibatuta dagoen nabigazio-botoi baten ikonoa |
| `viewport_hint` | 3D bistaren izkinako maneiatze-argibidea |
| `marker_stem` | Erremintaren markatzailearen zurtoina erreprodukzioan |
| `marker_ring` | Erremintaren markatzailearen eraztuna erreprodukzioan |
| `marker_dot` | Erremintaren markatzailearen erdiko puntua erreprodukzioan |
| `axis_x` | Axes botoiaren eta helduleku baten X ardatza |
| `axis_y` | Axes botoiaren eta helduleku baten Y ardatza |
| `axis_z` | Axes botoiaren eta helduleku baten Z ardatza |
| `viewport_hover` | Erakuslea gainean jartzean bista-kuboan agertzen den puntua eta mekanizatutako piezan erakuslearen azpian dagoen faceta |
| `overlay_panel` | 3D bistaren gaineko sortze-aurrerapenaren panelaren hondoa |
| `overlay_edge` | Sortze-aurrerapenaren panelaren ingerada |
| `overlay_text` | Sortze-prozesuaren aurrerapen-paneleko testua, eta fitxategia jaregiteko argibidearen markoa eta testua |
| `overlay_track` | Sortze-prozesuaren aurrerapen-barraren erreia |
| `drop_veil` | 3D bistaren gaineko estalkia, fitxategi bat leihoaren gainean arrastatzen den bitartean |
| `empty_hint` | 3D bista hutsaren testua |
| `pick_halo` | Halo iluna hautatutako ertz baten azpian eta Geometry zerrendako errenkada baten gainean kurtsorea jartzean agertzen den nabarmentzearen azpian |
| `plate_hole` | Finkapenetarako plaka zulodun baten zuloen gurutzeak eta errenkaden eta zutabeen izenak |
| `plate_dowel` | Finkapenetarako plaka zulodun baten larakoen erronboak |
| `gcode_line` | Hautatutako G-code lerroaren mugimendua, 3D bistan |
| `tool_ground` | Erremintaren, erreminta-etxearen eta profilaren aurrebisten atzealdea |
| `tool_axis` | Erreminta-aurrebista baten erdiko lerroa |
| `tool_grid` | Erremintaren profilaren aurrebistako maila-lerroak |
| `tool_flute` | Erreminta-aurrebista baten zerrenda ebakitzailea |
| `tool_shank` | Erreminta-aurrebista baten eta liburutegiko koadro txiki baten kirtena |
| `tool_body` | Erreminta edo erreminta-etxe baten aurrebistako erreminta-etxearen gorputza |
| `tool_edge` | Erreminta edo erreminta-etxe baten aurrebistaren ingerada |
| `tool_holder` | Erreminta-etxearen ingerada, erremintaren profilean eta erremintaren aurrebistan; haren betegarria kolore hau da, partzialki gardena |
| `tool_note` | Erremintaren eta erreminta-etxearen aurrebistetako oharrak eta etiketak |
| `tool_dim` | Erreminta-etxearen bistako eta alboko bistako kota-lerroak |
| `thumb_flute` | Erreminta-liburutegiko koadro txiki baten zati ebakitzailea |
| `tool_model_flute` | Erremintaren 3D aurrebistako zati ebakitzailea (hortzak), argiak itzaleztatua |
| `tool_model_shank` | Erremintaren 3D aurrebistako kirtena, argiak itzaleztatua |
| `tool_model_holder` | Erremintaren 3D aurrebistako erreminta-etxea, argiak itzaleztatua |
| `bad_ink` | Baztertutako balio bat edo funtziona ezin dezakeen ebakitzaile bat: testua eta ingerada |
| `warn_ink` | Erremintaren muntaketari buruzko abisu bat |
| `mount_axis` | Erreminta-gorputzaren orriko ardatz nagusiaren (spindle) ardatza, eta tornuaren luzetarako gezia |
| `mount_radial` | Erreminta-gorputzaren orriko tornuaren gezi erradiala |
| `mount_tip` | Erreminta-gorputzaren orriko erreminta-puntaren puntua |
| `mount_origin` | Erreminta-gorputzaren orriko ereduaren jatorriaren eraztuna |
| `mount_hint` | Erreminta-gorputzaren orriko hautatzeko argibidearen testua |
| `close_hover` | Leiho flotagarri baten ixteko botoiaren betegarria, kurtsorea gainean dagoenean |
| `close_ink` | Ixteko botoiaren gurutzea, kurtsorea gainean dagoenean |

Gai batek ez ditu ezartzen esanahia duten koloreak: simulazio baten emaitzaren koloreak (garbi, kendu gabe geratu den materiala, erremintak piezan nahi gabe egindako ebaketa, ebatzi gabe), mugimendu motak (aitzinapena, abiadura handiko desplazamendua, murgiltzea), hautapena, mugen rolak, eta orrietako abisu-testua, errore-testua eta falta denaren testua. Kolore-ikusmenaren modu bakoitzak (bistaren hobespenak) bere multzo finkoa du, eta multzo bakoitza probatuta dago kolore horiek ikusmen mota horretarako bereizita gera daitezen. Halako gako bat duen gai-fitxategia baztertu egiten da "unknown token" mezuarekin.

## Geometria (`geometry`, puntutan)

Erabiltzaile-interfaze osoa handiagoa edo txikiagoa egiteko, ez aldatu tamaina hauek. Erabili **Settings > Appearance > UI scale** (75 % eta 250 % artean), edo Ctrl+Plus, Ctrl+Minus eta Ctrl+0. Interfazearen eskalak testua, ikonoak eta tarteak batera aldatzen ditu, eta aplikazioak hurrengo abiarazterako gordetzen du.

| Ezarpena | Zer aldatzen duen | Barrutia |
|---|---|---|
| `radius_widget` | Kontrol grafikoen eta zintako gelaxken izkinen erradioa | 0tik 12ra |
| `radius_window` | Leihoen izkinen erradioa | 0tik 24ra |
| `radius_menu` | Menuen eta zerrenden izkinen erradioa | 0tik 24ra |
| `item_spacing_x`, `item_spacing_y` | Elementuen arteko tartea | 0tik 32ra |
| `button_padding_x`, `button_padding_y` | Botoien barne-tartea | 0tik 32ra |
| `control_height` | Sarrera-eremu baten gutxieneko altuera | 12tik 64ra |
| `row_height` | Arakatzailearen zuhaitzeko errenkada baten altuera | 12tik 64ra |
| `cell_h` | Zintako gelaxka baten altuera | 24tik 96ra |
| `cell_w` | Zintako gelaxka baten zabalera handiena | 24tik 96ra |
| `glyph_px` | Zintako glifo baten aldea | 8tik 64ra |
| `font_label` | Zintako glifo baten azpiko epigrafea | 6tik 32ra |
| `font_label_min` | Bere gelaxkarako luzeegia den zintako epigrafe baten tamainarik txikiena. Ez da inoiz `font_label` baino handiagoa | 6tik 32ra |
| `font_caption` | Zintako taldearen epigrafea | 6tik 32ra |
| `font_row` | Arakatzaileko errenkadaren etiketa | 6tik 32ra |
| `font_row_suffix` | Arakatzaileko errenkadaren atzizkia | 6tik 32ra |
| `ribbon_tab_h` | Zintako fitxen errenkadaren altuera | 12tik 48ra |
| `ribbon_cell_top_gap` | Fitxen errenkadatik gelaxketara dagoen tartea | 0tik 24ra |
| `ribbon_caption_gap` | Gelaxken koadrotik epigrafeen errenkadara dagoen tartea | 0tik 24ra |
| `ribbon_caption_row_h` | Epigrafeen errenkadaren altuera | 12tik 48ra |
| `ribbon_bottom_gap` | Epigrafeen errenkadaren azpiko tartea | 0tik 24ra |
| `tree_glyph_px` | Arakatzailearen zuhaitzeko glifo baten aldea | 8tik 64ra |
| `tree_inset_x` | Arakatzailearen zuhaitzaren erroaren ezkerreko tartea | 0tik 32ra |
| `tree_indent` | Arakatzailearen zuhaitzeko maila bakoitzaren koska | 0tik 32ra |
| `tree_eye_reserve` | Arakatzaileko errenkada baten ikusgaitasun-begirako gordetako zabalera | 12tik 64ra |
| `tree_pad_x`, `tree_pad_y` | Arakatzaileko goiburu eta errenkada baten barne-tartea | 0tik 32ra |
| `tree_suffix_gap` | Arakatzaileko errenkada baten etiketatik haren atzizkira dagoen tartea | 0tik 32ra |
| `tree_header_boost` | Arakatzaileko goiburuaren letra-tipoaren tamaina gehigarria | 0tik 12ra |
| `highlight_stroke_px` | Marra aktibo baten, errenkada-nabarmentze baten eta jaregite-helburu baten lerro-zabalera | 0.5etik 8ra |
| `window_margin` | Leiho flotagarri baten ertzaren eta haren edukiaren arteko tartea | 0tik 24ra |
| `status_h` | Beheko egoera-zerrendaren altuera | 16tik 64ra |
| `ribbon_tab_pad_x` | Zintako fitxa baten izenaren alde bakoitzeko tartea | 2tik 32ra |
| `ribbon_tab_gap` | Zintako bi fitxaren arteko tartea | 0tik 24ra |
| `ribbon_tab_stroke` | Zintako fitxa aktiboaren azpimarraren lodiera | 1etik 8ra |

Zintako botoiek eta talde-etiketek SolidCraft kit-aren zintaren tamainak erabiltzen dituzte (#5889). `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` eta `ribbon_bottom_gap` ezarpenak oraindik kargatzen dira gai-fitxategi batetik, baina zintak ez ditu erabiltzen.

Eragiketen fitxen `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` eta `font_op_tab` ezarpenak ez daude jada (#5962). Haiek dituen gai-fitxategi bat oraindik kargatzen da. CamCraft-ek ez ikusi egiten die, eta bakoitza jakinarazten du.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

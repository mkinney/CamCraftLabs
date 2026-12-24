> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Motīva izveide

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

`assets/themes/theme.json.example` ir uzskaitīti visi iestatījumi, ko var norādīt motīva failā. Katram iestatījumam ir tā noklusējuma vērtība (tumšais motīvs).

1. Nokopējiet `theme.json.example` tajā pašā mapē ar jaunu nosaukumu, kas beidzas ar `.json`. Lietotne uzskaita tikai `.json` failus, tāpēc parauga failu tā nekad neuzskaita.
2. Nomainiet `descriptor.name`. Iestatiet `base` uz `dark` vai `light`.
3. Nomainiet vajadzīgās vērtības. Izdzēsiet iestatījumus, kurus nevēlaties mainīt: ja failā iestatījums ir izlaists, tas saglabā `base` vērtību. Ir viens izņēmums: skata kuba, marķiera, asu un kursora uzvirzīšanas krāsas (no `cube_edge` līdz `viewport_hover`) seko iestatījumam `viewport`. Ja `viewport` padara 3D skatu gaišu uz tumšas bāzes vai tumšu uz gaišas bāzes, katra no šīm krāsām, kas failā ir izlaista, iegūst otra iebūvētā motīva vērtību.
4. Izvēlieties motīvu motīvu pārslēdzējā.

Ielādētājs noraida failu, ziņojumā nosaucot to, ja krāsa nav formā `#rrggbb` vai `#rrggbbaa`, ja iestatījuma nosaukums nav zināms vai ja teksts uz sava fona nav salasāms. Ģeometrijas vērtība ārpus tās diapazona tiek ierobežota līdz diapazona robežai.

## Krāsas (`colors`)

| Iestatījums | Ko tas maina |
|---|---|
| `ink` | Loga un paneļu fons |
| `ink_alt` | Lentes, pārlūka un galvenes fons |
| `well` | Ievades lauki un tukši padziļinājumi |
| `text` | Pamatteksts |
| `text_dim` | Sekundārais teksts |
| `text_faint` | Atspējotu elementu un padomu teksts |
| `border` | Līnijas starp apgabaliem |
| `accent` | Atlases un kursora uzvirzīšanas akcenta krāsa |
| `accent_hover` | Akcenta krāsa, kad rādītājs atrodas virs tās |
| `field_bg` | Ievades lauka fons |
| `field_hover` | Ievades lauka fons zem rādītāja |
| `field_active` | Ievades lauka fons rediģēšanas laikā |
| `selection_bg` | Teksta atlases un atvērta saraksta izcēlums |
| `selection_stroke` | Atlases kontūra |
| `viewport` | 3D skata fons |
| `ribbon_ink` | Vienkāršas lentes ikonas krāsa |
| `handle_shade` | Ēna zem pārvietošanas vai pagriešanas roktura, tā rādījuma un sākumpunkta asu trijniekiem |
| `handle_text` | Pārvietošanas vai pagriešanas roktura rādījuma teksts 3D skatā |
| `pick_rim` | Izvēlēta punkta apmale 3D skatā |
| `cube_edge` | Skata kuba skaldnes un navigācijas pogas kontūra |
| `cube_label` | Skata kuba skaldnes uzraksts |
| `cube_glyph_on` | Ieslēgtas navigācijas pogas ikona |
| `cube_glyph_off` | Izslēgtas navigācijas pogas ikona |
| `viewport_hint` | Vadīklu padoms 3D skata stūrī |
| `marker_stem` | Instrumenta marķiera kāts atskaņošanas laikā |
| `marker_ring` | Instrumenta marķiera gredzens atskaņošanas laikā |
| `marker_dot` | Instrumenta marķiera centra punkts atskaņošanas laikā |
| `axis_x` | Pogas Axes un roktura X ass |
| `axis_y` | Pogas Axes un roktura Y ass |
| `axis_z` | Pogas Axes un roktura Z ass |
| `viewport_hover` | Kursora uzvirzīšanas punkts uz skata kuba un apstrādātās detaļas facete zem kursora |
| `overlay_panel` | Ģenerēšanas norises paneļa fons virs 3D skata |
| `overlay_edge` | Ģenerēšanas norises paneļa kontūra |
| `overlay_text` | Ģenerēšanas norises paneļa teksts, kā arī faila nomešanas norādes rāmis un teksts |
| `overlay_track` | Ģenerēšanas norises joslas celiņš |
| `drop_veil` | Plīvurs pār 3D skatu, kamēr fails tiek vilkts pāri logam |
| `empty_hint` | Tukša 3D skata teksts |
| `pick_halo` | Tumšs oreols zem izvēlētas šķautnes un zem Geometry saraksta rindas, virs kuras ir rādītājs |
| `plate_hole` | Stiprinājumu plāksnes urbumu krustiņi un rindu un kolonnu nosaukumi |
| `plate_dowel` | Stiprinājumu plāksnes pozicionēšanas tapu rombi |
| `gcode_line` | Izvēlētās G-code rindas pārvietojums 3D skatā |
| `tool_ground` | Instrumenta, turētāja un profila priekšskatījumu fons |
| `tool_axis` | Instrumenta priekšskatījuma viduslīnija |
| `tool_grid` | Instrumenta profila priekšskatījuma līmeņu līnijas |
| `tool_flute` | Instrumenta priekšskatījuma griezējdaļas josla |
| `tool_shank` | Kāts instrumenta priekšskatījumā un bibliotēkas sīktēlā |
| `tool_body` | Turētāja ķermenis instrumenta vai turētāja priekšskatījumā |
| `tool_edge` | Instrumenta vai turētāja priekšskatījuma kontūra |
| `tool_holder` | Turētāja kontūra instrumenta profilā un instrumenta priekšskatījumā; tās aizpildījums ir šajā krāsā, daļēji caurspīdīgs |
| `tool_note` | Piezīmes un apzīmējumi instrumenta un turētāja priekšskatījumos |
| `tool_dim` | Turētāja skata un sānskata izmēru līnijas |
| `thumb_flute` | Griezējdaļa instrumentu bibliotēkas sīktēlā |
| `tool_model_flute` | 3D instrumenta priekšskatījuma griezējdaļa (asmeņi), ēnota atbilstoši apgaismojumam |
| `tool_model_shank` | 3D instrumenta priekšskatījuma kāts, ēnots atbilstoši apgaismojumam |
| `tool_model_holder` | 3D instrumenta priekšskatījuma turētājs, ēnots atbilstoši apgaismojumam |
| `bad_ink` | Noraidīta vērtība vai griezējs, kas nevar strādāt: teksts un kontūra |
| `warn_ink` | Instrumenta kopsalikuma brīdinājums |
| `mount_axis` | Darbvārpstas ass instrumenta ķermeņa lapā un virpas garenvirziena bultiņa |
| `mount_radial` | Virpas radiālā bultiņa instrumenta ķermeņa lapā |
| `mount_tip` | Instrumenta gala punkts instrumenta ķermeņa lapā |
| `mount_origin` | Modeļa sākumpunkta gredzens instrumenta ķermeņa lapā |
| `mount_hint` | Izvēles norādes teksts instrumenta ķermeņa lapā |
| `close_hover` | Peldoša loga aizvēršanas pogas aizpildījums, kad virs tās ir rādītājs |
| `close_ink` | Krustiņš uz aizvēršanas pogas, kad virs tās ir rādītājs |

Tēma nenosaka krāsas, kurām ir nozīme: simulācijas vērtējuma krāsas (tīrs, atlikušais materiāls, nevēlama iegriešanās detaļā, nav vērtēts), pārvietojumu veidus (padeve, ātrā pārvietošana, iegremdēšana), atlasi, robežu lomas, kā arī lapu brīdinājuma, kļūdas un trūkuma tekstu. Katram krāsu redzes režīmam (skata iestatījumi, View preferences) ir savs nemainīgs komplekts, un katrs komplekts ir pārbaudīts, lai šīs krāsas attiecīgajai redzei paliktu atšķiramas. Tēmas fails ar šādu atslēgu tiek noraidīts ar "unknown token" (nezināms marķieris).

## Ģeometrija (`geometry`, punktos)

Lai visu lietotāja saskarni padarītu lielāku vai mazāku, nemainiet šos izmērus. Izmantojiet **Settings > Appearance > UI scale** (75 % līdz 250 %) vai Ctrl+Plus, Ctrl+Minus un Ctrl+0. Saskarnes mērogs vienlaikus maina tekstu, ikonas un atstarpes, un lietotne to saglabā nākamajai palaišanas reizei.

| Iestatījums | Ko tas maina | Diapazons |
|---|---|---|
| `radius_widget` | Vadīklu un lentes šūnu stūra rādiuss | 0 līdz 12 |
| `radius_window` | Logu stūra rādiuss | 0 līdz 24 |
| `radius_menu` | Izvēlņu un sarakstu stūra rādiuss | 0 līdz 24 |
| `item_spacing_x`, `item_spacing_y` | Atstarpe starp elementiem | 0 līdz 32 |
| `button_padding_x`, `button_padding_y` | Pogu iekšējā atkāpe | 0 līdz 32 |
| `control_height` | Ievades lauka mazākais augstums | 12 līdz 64 |
| `row_height` | Pārlūka koka rindas augstums | 12 līdz 64 |
| `cell_h` | Lentes šūnas augstums | 24 līdz 96 |
| `cell_w` | Lentes šūnas lielākais platums | 24 līdz 96 |
| `glyph_px` | Lentes ikonas malas garums | 8 līdz 64 |
| `font_label` | Paraksts zem lentes ikonas | 6 līdz 32 |
| `font_label_min` | Mazākais izmērs lentes parakstam, kas ir pārāk garš savai šūnai. Tas nekad nav lielāks par `font_label` | 6 līdz 32 |
| `font_caption` | Lentes grupas paraksts | 6 līdz 32 |
| `font_row` | Pārlūka rindas nosaukums | 6 līdz 32 |
| `font_row_suffix` | Pārlūka rindas piedēklis | 6 līdz 32 |
| `ribbon_tab_h` | Lentes cilņu rindas augstums | 12 līdz 48 |
| `ribbon_cell_top_gap` | Atstarpe no cilņu rindas līdz šūnām | 0 līdz 24 |
| `ribbon_caption_gap` | Atstarpe no šūnas rāmja līdz parakstu rindai | 0 līdz 24 |
| `ribbon_caption_row_h` | Parakstu rindas augstums | 12 līdz 48 |
| `ribbon_bottom_gap` | Atstarpe zem parakstu rindas | 0 līdz 24 |
| `tree_glyph_px` | Pārlūka koka ikonas malas garums | 8 līdz 64 |
| `tree_inset_x` | Pārlūka koka saknes atkāpe no kreisās puses | 0 līdz 32 |
| `tree_indent` | Atkāpe katram pārlūka koka līmenim | 0 līdz 32 |
| `tree_eye_reserve` | Platums, kas rezervēts pārlūka rindas redzamības actiņai | 12 līdz 64 |
| `tree_pad_x`, `tree_pad_y` | Pārlūka galvenes un rindas iekšējā atkāpe | 0 līdz 32 |
| `tree_suffix_gap` | Atstarpe no pārlūka rindas nosaukuma līdz tā piedēklim | 0 līdz 32 |
| `tree_header_boost` | Pārlūka galvenes fonta papildu izmērs | 0 līdz 12 |
| `highlight_stroke_px` | Līnijas platums aktīvai atdalītājlīnijai, rindas izcēlumam un nomešanas mērķim | 0.5 līdz 8 |
| `window_margin` | Atstarpe starp peldoša loga malu un tā saturu | 0 līdz 24 |
| `status_h` | Apakšējās statusa joslas augstums | 16 līdz 64 |
| `ribbon_tab_pad_x` | Atstarpe katrā pusē lentes cilnes nosaukumam | 2 līdz 32 |
| `ribbon_tab_gap` | Atstarpe starp divām lentes cilnēm | 0 līdz 24 |
| `ribbon_tab_stroke` | Aktīvās lentes cilnes pasvītrojuma biezums | 1 līdz 8 |

Lentes pogas un grupu nosaukumi izmanto SolidCraft komplekta lentes izmērus (#5889). Iestatījumi `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` un `ribbon_bottom_gap` joprojām tiek ielādēti no tēmas faila, bet lente tos neizmanto.

Operāciju cilņu iestatījumi `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` un `font_op_tab` vairs nepastāv (#5962). Tēmas fails, kurā tie ir, joprojām tiek ielādēts. CamCraft tos ignorē un atzīmē katru no tiem.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Napravite temu

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

`assets/themes/theme.json.example` navodi svaku postavku koju datoteka teme može zadati. Svaka postavka ima svoju zadanu vrijednost (tamna tema).

1. Kopirajte `theme.json.example` pod novim nazivom koji završava na `.json`, u istoj mapi. Aplikacija prikazuje samo `.json` datoteke, tako da primjer nikada ne prikazuje.
2. Promijenite `descriptor.name`. Postavite `base` na `dark` ili `light`.
3. Promijenite vrijednosti koje želite. Izbrišite postavke koje ne želite mijenjati: postavka koju datoteka izostavi zadržava vrijednost iz `base`. Postoji jedan izuzetak: boje kocke pogleda, oznake, osa i prelaska pokazivačem (od `cube_edge` do `viewport_hover`) prate `viewport`. Ako `viewport` učini 3D prikaz svijetlim na tamnoj osnovi ili tamnim na svijetloj osnovi, svaka od ovih boja koju datoteka izostavi preuzima vrijednost iz druge ugrađene teme.
4. Izaberite temu u izborniku tema.

Učitavač odbija datoteku, navodeći njen naziv, kada neka boja nije `#rrggbb` ili `#rrggbbaa`, kada naziv neke postavke nije poznat ili kada tekst nije čitljiv na svojoj pozadini. Geometrijska vrijednost izvan svog raspona ograničava se na taj raspon.

## Boje (`colors`)

| Postavka | Šta mijenja |
|---|---|
| `ink` | Pozadina prozora i panela |
| `ink_alt` | Pozadina trake s alatima (ribbon), preglednika i zaglavlja |
| `well` | Polja za unos i prazna udubljenja |
| `text` | Osnovni tekst |
| `text_dim` | Sporedni tekst |
| `text_faint` | Tekst onemogućenih stavki i savjeta |
| `border` | Linije između područja |
| `accent` | Naglasna boja izbora i prelaska pokazivačem |
| `accent_hover` | Naglasna boja kada je pokazivač iznad nje |
| `field_bg` | Pozadina polja za unos |
| `field_hover` | Pozadina polja za unos ispod pokazivača |
| `field_active` | Pozadina polja za unos dok se uređuje |
| `selection_bg` | Isticanje izbora teksta i otvorene liste |
| `selection_stroke` | Obris izbora |
| `viewport` | Pozadina 3D prikaza |
| `ribbon_ink` | Boja obične ikone na traci (ribbon) |
| `handle_shade` | Sjena ispod ručice za pomjeranje ili okretanje, njenog očitanja i trijada koordinatnog početka |
| `handle_text` | Tekst očitanja ručice za pomjeranje ili okretanje u 3D prikazu |
| `pick_rim` | Rub izabrane tačke u 3D prikazu |
| `cube_edge` | Obris lica kocke pogleda i navigacijskog dugmeta |
| `cube_label` | Oznaka lica kocke pogleda |
| `cube_glyph_on` | Ikona navigacijskog dugmeta koje je uključeno |
| `cube_glyph_off` | Ikona navigacijskog dugmeta koje je isključeno |
| `viewport_hint` | Savjet o komandama u uglu 3D prikaza |
| `marker_stem` | Drška oznake alata tokom reprodukcije |
| `marker_ring` | Prsten oznake alata tokom reprodukcije |
| `marker_dot` | Središnja tačka oznake alata tokom reprodukcije |
| `axis_x` | X osa dugmeta Axes i ručice |
| `axis_y` | Y osa dugmeta Axes i ručice |
| `axis_z` | Z osa dugmeta Axes i ručice |
| `viewport_hover` | Tačka prelaska pokazivačem na kocki pogleda i faceta obrađenog dijela iznad koje je pokazivač |
| `overlay_panel` | Pozadina panela napretka generisanja preko 3D prikaza |
| `overlay_edge` | Obris panela napretka generisanja |
| `overlay_text` | Tekst panela napretka generisanja, te okvir i tekst uputstva za ispuštanje datoteke |
| `overlay_track` | Podloga trake napretka generisanja |
| `drop_veil` | Veo preko 3D prikaza dok se datoteka prevlači preko prozora |
| `empty_hint` | Tekst praznog 3D prikaza |
| `pick_halo` | Tamni oreol ispod odabrane ivice i pri prelasku pokazivačem preko reda na listi Geometry |
| `plate_hole` | Križići rupa i nazivi redova i kolona na ploči s mrežom rupa za stezanje |
| `plate_dowel` | Rombovi čivija na ploči s mrežom rupa za stezanje |
| `gcode_line` | Kretanje iz odabranog reda G-koda, u 3D prikazu |
| `tool_ground` | Pozadina pregleda alata, držača i profila |
| `tool_axis` | Osna linija u pregledu alata |
| `tool_grid` | Linije nivoa u pregledu profila alata |
| `tool_flute` | Rezni pojas u pregledu alata |
| `tool_shank` | Drška u pregledu alata i na sličici u biblioteci |
| `tool_body` | Tijelo držača u pregledu alata ili držača |
| `tool_edge` | Vanjska kontura u pregledu alata ili držača |
| `tool_holder` | Kontura držača u pregledu profila alata i pregledu alata; njena ispuna je ove boje, djelimično prozirna |
| `tool_note` | Napomene i oznake u pregledima alata i držača |
| `tool_dim` | Kotne linije u pogledima držača i bočnim pogledima |
| `thumb_flute` | Rezni dio na sličici u biblioteci alata |
| `tool_model_flute` | Rezni dio (zubi) u 3D pregledu alata, sjenčen svjetlom |
| `tool_model_shank` | Drška u 3D pregledu alata, sjenčena svjetlom |
| `tool_model_holder` | Držač u 3D pregledu alata, sjenčen svjetlom |
| `bad_ink` | Odbijena vrijednost ili rezni alat koji ne može raditi: tekst i vanjska kontura |
| `warn_ink` | Upozorenje o sklopu alata |
| `mount_axis` | Osa obrtanja glavnog vretena na stranici tijela alata i strelica uzdužnog smjera za strug |
| `mount_radial` | Radijalna strelica za strug na stranici tijela alata |
| `mount_tip` | Tačka vrha alata na stranici tijela alata |
| `mount_origin` | Prsten koordinatnog početka modela na stranici tijela alata |
| `mount_hint` | Tekst uputstva za odabir na stranici tijela alata |
| `close_hover` | Ispuna dugmeta za zatvaranje plutajućeg prozora kada je pokazivač iznad njega |
| `close_ink` | Križić na dugmetu za zatvaranje kada je pokazivač iznad njega |

Tema ne određuje boje koje nose značenje: boje ocjena simulacije (čisto, preostali materijal, neželjeno zasijecanje, nije ocijenjeno), vrste kretanja (posmak, brzi hod, aksijalno spuštanje), odabir, uloge granica, te tekst upozorenja, grešaka i nedostajućih stavki na stranicama. Svaki način za vid boja (View preferences) ima vlastiti fiksni skup boja, i svaki skup je ispitan tako da se te boje međusobno razlikuju za takav vid. Datoteka teme s takvim ključem odbija se uz poruku "unknown token" (nepoznat token).

## Geometrija (`geometry`, u tačkama)

Da biste povećali ili smanjili cijeli korisnički interfejs, nemojte mijenjati ove veličine. Koristite **Settings > Appearance > UI scale** (75 % do 250 %) ili Ctrl+Plus, Ctrl+Minus i Ctrl+0. Skaliranje interfejsa istovremeno mijenja tekst, ikone i razmake, a aplikacija ga zadržava i za sljedeće pokretanje.

| Postavka | Šta mijenja | Raspon |
|---|---|---|
| `radius_widget` | Radijus zaobljenja uglova kontrola i ćelija vrpce | 0 do 12 |
| `radius_window` | Radijus zaobljenja uglova prozora | 0 do 24 |
| `radius_menu` | Radijus zaobljenja uglova menija i lista | 0 do 24 |
| `item_spacing_x`, `item_spacing_y` | Razmak između stavki | 0 do 32 |
| `button_padding_x`, `button_padding_y` | Unutrašnji razmak dugmadi | 0 do 32 |
| `control_height` | Najmanja visina polja za unos | 12 do 64 |
| `row_height` | Visina reda u stablu preglednika | 12 do 64 |
| `cell_h` | Visina ćelije vrpce | 24 do 96 |
| `cell_w` | Najveća širina ćelije vrpce | 24 do 96 |
| `glyph_px` | Dužina stranice simbola na vrpci | 8 do 64 |
| `font_label` | Natpis ispod simbola na vrpci | 6 do 32 |
| `font_label_min` | Najmanja veličina natpisa na vrpci koji je predugačak za svoju ćeliju. Nikada nije veća od `font_label` | 6 do 32 |
| `font_caption` | Natpis grupe na vrpci | 6 do 32 |
| `font_row` | Oznaka reda u pregledniku | 6 do 32 |
| `font_row_suffix` | Sufiks reda u pregledniku | 6 do 32 |
| `ribbon_tab_h` | Visina reda s karticama vrpce | 12 do 48 |
| `ribbon_cell_top_gap` | Razmak od reda s karticama do ćelija | 0 do 24 |
| `ribbon_caption_gap` | Razmak od okvira ćelije do reda s natpisima | 0 do 24 |
| `ribbon_caption_row_h` | Visina reda s natpisima | 12 do 48 |
| `ribbon_bottom_gap` | Razmak ispod reda s natpisima | 0 do 24 |
| `tree_glyph_px` | Dužina stranice simbola u stablu preglednika | 8 do 64 |
| `tree_inset_x` | Lijevi uvlak korijena stabla preglednika | 0 do 32 |
| `tree_indent` | Uvlačenje za svaki nivo stabla preglednika | 0 do 32 |
| `tree_eye_reserve` | Širina rezervisana za ikonu oka za vidljivost u redu preglednika | 12 do 64 |
| `tree_pad_x`, `tree_pad_y` | Unutrašnji razmak zaglavlja i reda preglednika | 0 do 32 |
| `tree_suffix_gap` | Razmak od oznake reda u pregledniku do njenog sufiksa | 0 do 32 |
| `tree_header_boost` | Dodatna veličina fonta zaglavlja preglednika | 0 do 12 |
| `highlight_stroke_px` | Debljina linije aktivne crte, isticanja reda i cilja za ispuštanje | 0.5 do 8 |
| `window_margin` | Prostor između ivice plutajućeg prozora i njegovog sadržaja | 0 do 24 |
| `status_h` | Visina donje statusne trake | 16 do 64 |
| `ribbon_tab_pad_x` | Prostor sa svake strane naziva kartice na vrpci | 2 do 32 |
| `ribbon_tab_gap` | Razmak između dvije kartice na vrpci | 0 do 24 |
| `ribbon_tab_stroke` | Debljina podvlake aktivne kartice na vrpci | 1 do 8 |

Dugmad i oznake grupa na vrpci koriste veličine vrpce iz SolidCraft kompleta (#5889). Postavke `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` i `ribbon_bottom_gap` i dalje se učitavaju iz datoteke teme, ali ih vrpca ne koristi.

Postavke kartica operacija `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` i `font_op_tab` više ne postoje (#5962). Datoteka teme koja ih sadrži i dalje se učitava. CamCraft ih zanemaruje i svaku od njih zabilježi.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28bs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28bs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

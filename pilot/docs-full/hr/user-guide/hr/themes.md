> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Izrada teme

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

`assets/themes/theme.json.example` navodi sve postavke koje datoteka teme može postaviti. Svaka postavka ima svoju zadanu vrijednost (tamna tema).

1. Kopirajte `theme.json.example` pod novim nazivom koji završava na `.json`, u istu mapu. Aplikacija prikazuje samo datoteke `.json`, pa primjer nikada ne prikazuje.
2. Promijenite `descriptor.name`. Postavite `base` na `dark` ili `light`.
3. Promijenite vrijednosti koje želite. Izbrišite postavke koje ne želite mijenjati: postavka koju datoteka izostavi zadržava vrijednost iz `base`. Postoji jedna iznimka: boje kocke pogleda, markera, osi i prelaska pokazivačem (od `cube_edge` do `viewport_hover`) prate `viewport`. Ako `viewport` čini 3D prikaz svijetlim na tamnoj osnovi ili tamnim na svijetloj osnovi, svaka od tih boja koju datoteka izostavi preuzima vrijednost druge ugrađene teme.
4. Odaberite temu u izborniku za promjenu teme.

Učitavač odbija datoteku, uz navođenje njezina naziva, kada boja nije `#rrggbb` ni `#rrggbbaa`, kada naziv postavke nije poznat ili kada tekst nije čitljiv na svojoj pozadini. Geometrijska vrijednost izvan svog raspona ograničava se na taj raspon.

## Boje (`colors`)

| Postavka | Što mijenja |
|---|---|
| `ink` | Pozadina prozora i ploča |
| `ink_alt` | Pozadina vrpce, preglednika i zaglavlja |
| `well` | Polja za unos i prazna udubljenja |
| `text` | Osnovni tekst |
| `text_dim` | Sekundarni tekst |
| `text_faint` | Tekst onemogućenih stavki i savjeta |
| `border` | Crte između područja |
| `accent` | Boja isticanja odabira i prelaska pokazivačem |
| `accent_hover` | Boja isticanja kada je pokazivač iznad nje |
| `field_bg` | Pozadina polja za unos |
| `field_hover` | Pozadina polja za unos ispod pokazivača |
| `field_active` | Pozadina polja za unos dok se uređuje |
| `selection_bg` | Označavanje odabranog teksta i isticanje na otvorenom popisu |
| `selection_stroke` | Kontura odabira |
| `viewport` | Pozadina 3D prikaza |
| `ribbon_ink` | Boja crteža običnog glifa na vrpci |
| `handle_shade` | Sjena ispod ručke za pomicanje ili zakretanje, njezina očitanja i trijeda ishodišta |
| `handle_text` | Tekst očitanja ručke za pomicanje ili zakretanje u 3D prikazu |
| `pick_rim` | Obrub odabrane točke u 3D prikazu |
| `cube_edge` | Kontura plohe kocke pogleda i navigacijskog gumba |
| `cube_label` | Natpis na plohi kocke pogleda |
| `cube_glyph_on` | Glif navigacijskog gumba koji je uključen |
| `cube_glyph_off` | Glif navigacijskog gumba koji je isključen |
| `viewport_hint` | Savjet o upravljanju u kutu 3D prikaza |
| `marker_stem` | Drška markera alata tijekom reprodukcije |
| `marker_ring` | Prsten markera alata tijekom reprodukcije |
| `marker_dot` | Središnja točka markera alata tijekom reprodukcije |
| `axis_x` | Os X gumba Axes i ručke |
| `axis_y` | Os Y gumba Axes i ručke |
| `axis_z` | Os Z gumba Axes i ručke |
| `viewport_hover` | Točka prelaska pokazivačem na kocki pogleda i faceta obrađenog dijela iznad koje je pokazivač |
| `overlay_panel` | Pozadina ploče s napretkom generiranja preko 3D prikaza |
| `overlay_edge` | Kontura ploče s napretkom generiranja |
| `overlay_text` | Tekst okvira napretka generiranja te okvir i tekst naznake za ispuštanje datoteke |
| `overlay_track` | Podloga trake napretka generiranja |
| `drop_veil` | Veo preko 3D prikaza dok se datoteka povlači preko prozora |
| `empty_hint` | Tekst praznog 3D prikaza |
| `pick_halo` | Tamni obrub ispod odabranog brida i pri prelasku pokazivača preko retka popisa Geometry |
| `plate_hole` | Križići provrta te nazivi redaka i stupaca stezne ploče s rasterom provrta |
| `plate_dowel` | Rombovi cilindričnih zatika stezne ploče s rasterom provrta |
| `gcode_line` | Gibanje odabranog retka G-koda u 3D prikazu |
| `tool_ground` | Pozadina pretpregleda alata, držača alata i profila |
| `tool_axis` | Središnja crta pretpregleda alata |
| `tool_grid` | Razinske crte pretpregleda profila alata |
| `tool_flute` | Rezni pojas pretpregleda alata |
| `tool_shank` | Drška u pretpregledu alata i na sličici u biblioteci |
| `tool_body` | Tijelo držača alata u pretpregledu alata ili držača alata |
| `tool_edge` | Kontura u pretpregledu alata ili držača alata |
| `tool_holder` | Kontura držača alata u profilu alata i pretpregledu alata; njezina je ispuna ove boje, djelomično prozirna |
| `tool_note` | Napomene i oznake u pretpregledima alata i držača alata |
| `tool_dim` | Linije kota na pogledima držača alata i bočnim pogledima |
| `thumb_flute` | Rezni dio na sličici u biblioteci alata |
| `tool_model_flute` | Rezni dio (zubi) u 3D pretpregledu alata, sjenčan svjetlom |
| `tool_model_shank` | Drška u 3D pretpregledu alata, sjenčana svjetlom |
| `tool_model_holder` | Držač alata u 3D pretpregledu alata, sjenčan svjetlom |
| `bad_ink` | Odbijena vrijednost ili rezni alat koji ne može raditi: tekst i kontura |
| `warn_ink` | Upozorenje o sklopu alata |
| `mount_axis` | Os rotacije vretena na stranici tijela alata i strelica uzdužnog smjera za tokarilicu |
| `mount_radial` | Radijalna strelica za tokarilicu na stranici tijela alata |
| `mount_tip` | Točka vrha alata na stranici tijela alata |
| `mount_origin` | Prsten ishodišta modela na stranici tijela alata |
| `mount_hint` | Tekst naputka za odabir na stranici tijela alata |
| `close_hover` | Ispuna gumba za zatvaranje plutajućeg prozora pri prelasku pokazivača |
| `close_ink` | Križić na gumbu za zatvaranje kada je pokazivač iznad njega |

Tema ne postavlja boje koje nose značenje: boje ocjena simulacije (čisto, preostali materijal, neželjeno zarezivanje alata u dio, neocijenjeno), vrste gibanja (posmak, brzi hod, poniranje), odabir, uloge granica obrade te tekstove upozorenja, pogrešaka i nedostajućih stavki na stranicama. Svaki način za vid boja (View preferences) ima vlastiti nepromjenjivi skup, a svaki je skup ispitan tako da se te boje za taj način vida međusobno razlikuju. Datoteka teme s takvim ključem odbija se uz poruku "unknown token" (nepoznat token).

## Geometrija (`geometry`, u točkama)

Da biste povećali ili smanjili cijelo korisničko sučelje, nemojte mijenjati ove veličine. Upotrijebite **Settings > Appearance > UI scale** (75 % do 250 %) ili Ctrl+Plus, Ctrl+Minus i Ctrl+0. Mjerilo korisničkog sučelja zajedno mijenja tekst, ikone i razmake, a aplikacija ga zadržava za sljedeće pokretanje.

| Postavka | Što mijenja | Raspon |
|---|---|---|
| `radius_widget` | Polumjer kutova elemenata sučelja i ćelija vrpce | 0 do 12 |
| `radius_window` | Polumjer kutova prozora | 0 do 24 |
| `radius_menu` | Polumjer kutova izbornika i popisa | 0 do 24 |
| `item_spacing_x`, `item_spacing_y` | Razmak između stavki | 0 do 32 |
| `button_padding_x`, `button_padding_y` | Unutarnji razmak gumba | 0 do 32 |
| `control_height` | Najmanja visina polja za unos | 12 do 64 |
| `row_height` | Visina retka stabla u pregledniku | 12 do 64 |
| `cell_h` | Visina ćelije vrpce | 24 do 96 |
| `cell_w` | Najveća širina ćelije vrpce | 24 do 96 |
| `glyph_px` | Duljina stranice ikone na vrpci | 8 do 64 |
| `font_label` | Natpis ispod ikone na vrpci | 6 do 32 |
| `font_label_min` | Najmanja veličina natpisa na vrpci koji je predugačak za svoju ćeliju. Nikada nije veća od `font_label` | 6 do 32 |
| `font_caption` | Natpis grupe na vrpci | 6 do 32 |
| `font_row` | Oznaka retka u pregledniku | 6 do 32 |
| `font_row_suffix` | Sufiks retka u pregledniku | 6 do 32 |
| `ribbon_tab_h` | Visina retka kartica vrpce | 12 do 48 |
| `ribbon_cell_top_gap` | Razmak od retka kartica do ćelija | 0 do 24 |
| `ribbon_caption_gap` | Razmak od okvira ćelije do retka s natpisom | 0 do 24 |
| `ribbon_caption_row_h` | Visina retka s natpisom | 12 do 48 |
| `ribbon_bottom_gap` | Razmak ispod retka s natpisom | 0 do 24 |
| `tree_glyph_px` | Duljina stranice ikone u stablu preglednika | 8 do 64 |
| `tree_inset_x` | Lijevi odmak korijena stabla preglednika | 0 do 32 |
| `tree_indent` | Uvlaka za svaku razinu stabla preglednika | 0 do 32 |
| `tree_eye_reserve` | Širina rezervirana za ikonu oka za vidljivost u retku preglednika | 12 do 64 |
| `tree_pad_x`, `tree_pad_y` | Unutarnji razmak zaglavlja i retka preglednika | 0 do 32 |
| `tree_suffix_gap` | Razmak od oznake retka u pregledniku do njezina sufiksa | 0 do 32 |
| `tree_header_boost` | Dodatna veličina fonta zaglavlja preglednika | 0 do 12 |
| `highlight_stroke_px` | Debljina aktivne linije sučelja, isticanja retka i odredišta za ispuštanje | 0.5 do 8 |
| `window_margin` | Razmak između ruba plutajućeg prozora i njegova sadržaja | 0 do 24 |
| `status_h` | Visina donje statusne trake | 16 do 64 |
| `ribbon_tab_pad_x` | Razmak sa svake strane naziva kartice vrpce | 2 do 32 |
| `ribbon_tab_gap` | Razmak između dviju kartica vrpce | 0 do 24 |
| `ribbon_tab_stroke` | Debljina crte ispod aktivne kartice vrpce | 1 do 8 |

Gumbi i oznake grupa na vrpci koriste veličine vrpce iz kompleta SolidCraft (#5889). Postavke `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` i `ribbon_bottom_gap` i dalje se učitavaju iz datoteke teme, ali ih vrpca ne koristi.

Postavke kartica operacija `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` i `font_op_tab` više ne postoje (#5962). Datoteka teme koja ih sadrži i dalje se učitava. CamCraft ih zanemaruje i bilježi svaku od njih.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28hr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28hr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

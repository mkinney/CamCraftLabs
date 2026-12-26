> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Teeman luominen

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

`assets/themes/theme.json.example` sisältää luettelon kaikista asetuksista, jotka teematiedostossa voi määrittää. Jokaisella asetuksella on oletusarvonsa (tumma teema).

1. Kopioi `theme.json.example` samaan kansioon uudella nimellä, jonka pääte on `.json`. Sovellus luetteloi vain `.json`-tiedostot, joten esimerkkiä se ei koskaan näytä luettelossa.
2. Muuta `descriptor.name`. Aseta kohdan `base` arvoksi `dark` tai `light`.
3. Muuta haluamasi arvot. Poista asetukset, joita et halua muuttaa: tiedostosta puuttuva asetus säilyttää `base`-arvon mukaisen arvon. Yksi poikkeus on: näkymäkuution, merkin, akselien ja osoituksen värit (`cube_edge` – `viewport_hover`) määräytyvät asetuksen `viewport` mukaan. Jos `viewport` tekee 3D-näkymästä vaalean tummalla pohjateemalla tai tumman vaalealla pohjateemalla, jokainen näistä väreistä, joka puuttuu tiedostosta, saa arvonsa toisesta sisäänrakennetusta teemasta.
4. Valitse teema teeman vaihtimesta.

Lataaja hylkää tiedoston ja mainitsee sen nimeltä, kun jokin väri ei ole muotoa `#rrggbb` tai `#rrggbbaa`, kun jonkin asetuksen nimeä ei tunneta tai kun teksti ei erotu luettavasti taustastaan. Sallitun alueensa ulkopuolella oleva geometria-arvo rajataan alueelle.

## Värit (`colors`)

| Asetus | Mitä se muuttaa |
|---|---|
| `ink` | Ikkunoiden ja paneelien tausta |
| `ink_alt` | Valintanauhan, selaimen ja otsikon tausta |
| `well` | Syöttökentät ja tyhjät syvennykset |
| `text` | Leipäteksti |
| `text_dim` | Toissijainen teksti |
| `text_faint` | Käytöstä poistettu teksti ja vihjeteksti |
| `border` | Alueiden väliset viivat |
| `accent` | Valinnan ja osoituksen korostusväri |
| `accent_hover` | Korostusväri, kun osoitin on sen päällä |
| `field_bg` | Syöttökentän tausta |
| `field_hover` | Syöttökentän tausta osoittimen alla |
| `field_active` | Syöttökentän tausta muokkauksen aikana |
| `selection_bg` | Tekstivalinnan ja avoimen luettelon korostus |
| `selection_stroke` | Valinnan ääriviiva |
| `viewport` | 3D-näkymän tausta |
| `ribbon_ink` | Valintanauhan tavallisen kuvakkeen väri |
| `handle_shade` | Varjo siirto- tai kääntökahvan, sen lukeman ja alkupisteen koordinaattiristien alla |
| `handle_text` | Siirto- tai kääntökahvan lukeman teksti 3D-näkymässä |
| `pick_rim` | Valitun pisteen reunus 3D-näkymässä |
| `cube_edge` | Näkymäkuution sivun ja navigointipainikkeen ääriviiva |
| `cube_label` | Näkymäkuution sivun nimi |
| `cube_glyph_on` | Päällä olevan navigointipainikkeen kuvake |
| `cube_glyph_off` | Pois päältä olevan navigointipainikkeen kuvake |
| `viewport_hint` | Ohjausvihje 3D-näkymän kulmassa |
| `marker_stem` | Työkalun merkin varsi toiston aikana |
| `marker_ring` | Työkalun merkin rengas toiston aikana |
| `marker_dot` | Työkalun merkin keskipiste toiston aikana |
| `axis_x` | Axes-painikkeen ja kahvan X-akseli |
| `axis_y` | Axes-painikkeen ja kahvan Y-akseli |
| `axis_z` | Axes-painikkeen ja kahvan Z-akseli |
| `viewport_hover` | Näkymäkuution osoituspiste ja koneistetun kappaleen osoitettu fasetti |
| `overlay_panel` | 3D-näkymän päällä näkyvän luonnin edistymispaneelin tausta |
| `overlay_edge` | Luonnin edistymispaneelin ääriviiva |
| `overlay_text` | Luonnin edistymispaneelin teksti sekä tiedoston pudotusvihjeen kehys ja teksti |
| `overlay_track` | Luonnin edistymispalkin ura |
| `drop_veil` | 3D-näkymän peittävä huntu, kun tiedostoa vedetään ikkunan päällä |
| `empty_hint` | Tyhjän 3D-näkymän teksti |
| `pick_halo` | Tumma hehku valitun särmän alla ja Geometry-luettelon rivin alla, kun osoitin on rivin päällä |
| `plate_hole` | Kiinnityslevyn reikäristit sekä rivien ja sarakkeiden nimet |
| `plate_dowel` | Kiinnityslevyn kohdistustappien vinoneliöt |
| `gcode_line` | Valitun G-koodirivin liike 3D-näkymässä |
| `tool_ground` | Työkalun, työkalunpitimen ja profiilin esikatselujen tausta |
| `tool_axis` | Työkalun esikatselun keskiviiva |
| `tool_grid` | Työkalun profiilin esikatselun tasoviivat |
| `tool_flute` | Työkalun esikatselun lastuava vyöhyke |
| `tool_shank` | Työkalun varsi työkalun esikatselussa ja kirjaston pienoiskuvassa |
| `tool_body` | Pitimen runko työkalun tai työkalunpitimen esikatselussa |
| `tool_edge` | Työkalun tai työkalunpitimen esikatselun ääriviiva |
| `tool_holder` | Työkalunpitimen ääriviiva työkalun profiilissa ja työkalun esikatselussa; sen täyttö on tätä väriä, osittain läpinäkyvänä |
| `tool_note` | Huomautukset ja merkinnät työkalun ja työkalunpitimen esikatseluissa |
| `tool_dim` | Työkalunpidin- ja sivunäkymien mittaviivat |
| `thumb_flute` | Työkalukirjaston pienoiskuvan lastuava osuus |
| `tool_model_flute` | Työkalun 3D-esikatselun lastuava osuus (lastu-urat), valon varjostamana |
| `tool_model_shank` | Työkalun varsi työkalun 3D-esikatselussa, valon varjostamana |
| `tool_model_holder` | Työkalun 3D-esikatselun työkalunpidin, valon varjostamana |
| `bad_ink` | Hylätty arvo tai terä, joka ei voi toimia: teksti ja ääriviiva |
| `warn_ink` | Työkalukokoonpanon varoitus |
| `mount_axis` | Työkalun rungon sivun karan akseli ja sorvin pitkittäissuunnan nuoli |
| `mount_radial` | Työkalun rungon sivun sorvin säteissuunnan nuoli |
| `mount_tip` | Työkalun rungon sivun työkalun kärjen piste |
| `mount_origin` | Työkalun rungon sivun mallin alkupisteen rengas |
| `mount_hint` | Työkalun rungon sivun poimintavihjeen teksti |
| `close_hover` | Kelluvan ikkunan sulkupainikkeen täyttöväri, kun osoitin on sen päällä |
| `close_ink` | Rasti sulkupainikkeessa, kun osoitin on sen päällä |

Teema ei määritä värejä, joilla on jokin merkitys: simuloinnin arviovärit (puhdas, jäännösmateriaali, ylileikkaus, ei arvioitu), liiketyypit (syöttö, pikaliike, pisto), valinta, rajoituskäyrien roolit sekä sivujen varoitus-, virhe- ja puuttumistekstit. Jokaisella värinäkötilalla (View preferences) on oma kiinteä värisarjansa, ja jokainen sarja on testattu niin, että nämä värit erottuvat toisistaan kyseisellä värinäöllä. Teematiedosto, jossa on tällainen avain, hylätään viestillä "unknown token".

## Geometria (`geometry`, pisteinä)

Kun haluat suurentaa tai pienentää koko käyttöliittymää, älä muuta näitä kokoja. Käytä asetusta **Settings > Appearance > UI scale** (75 %–250 %) tai näppäimiä Ctrl+Plus, Ctrl+Minus ja Ctrl+0. Käyttöliittymän skaalaus muuttaa tekstiä, kuvakkeita ja välejä yhdessä, ja sovellus säilyttää sen seuraavaan käynnistykseen.

| Asetus | Mitä se muuttaa | Arvoalue |
|---|---|---|
| `radius_widget` | Säädinten ja valintanauhan solujen kulman pyöristyssäde | 0–12 |
| `radius_window` | Ikkunoiden kulman pyöristyssäde | 0–24 |
| `radius_menu` | Valikoiden ja luetteloiden kulman pyöristyssäde | 0–24 |
| `item_spacing_x`, `item_spacing_y` | Kohteiden väli | 0–32 |
| `button_padding_x`, `button_padding_y` | Painikkeen sisämarginaali | 0–32 |
| `control_height` | Syöttökentän vähimmäiskorkeus | 12–64 |
| `row_height` | Selaimen puurakenteen rivin korkeus | 12–64 |
| `cell_h` | Valintanauhan solun korkeus | 24–96 |
| `cell_w` | Valintanauhan solun suurin leveys | 24–96 |
| `glyph_px` | Valintanauhan kuvakkeen sivun pituus | 8–64 |
| `font_label` | Kuvateksti valintanauhan kuvakkeen alla | 6–32 |
| `font_label_min` | Pienin koko valintanauhan kuvatekstille, joka on liian pitkä soluunsa. Se ei ole koskaan suurempi kuin `font_label` | 6–32 |
| `font_caption` | Valintanauhan ryhmän kuvateksti | 6–32 |
| `font_row` | Selaimen rivin nimi | 6–32 |
| `font_row_suffix` | Selaimen rivin jälkiliite | 6–32 |
| `ribbon_tab_h` | Valintanauhan välilehtirivin korkeus | 12–48 |
| `ribbon_cell_top_gap` | Väli välilehtiriviltä soluihin | 0–24 |
| `ribbon_caption_gap` | Väli solun ruudusta kuvatekstiriviin | 0–24 |
| `ribbon_caption_row_h` | Kuvatekstirivin korkeus | 12–48 |
| `ribbon_bottom_gap` | Väli kuvatekstirivin alapuolella | 0–24 |
| `tree_glyph_px` | Selaimen puurakenteen kuvakkeen sivun pituus | 8–64 |
| `tree_inset_x` | Selaimen puurakenteen juuren vasen sisennys | 0–32 |
| `tree_indent` | Sisennys selaimen puurakenteen kullekin tasolle | 0–32 |
| `tree_eye_reserve` | Selaimen rivin näkyvyyssilmälle varattu leveys | 12–64 |
| `tree_pad_x`, `tree_pad_y` | Selaimen otsikon ja rivin sisämarginaali | 0–32 |
| `tree_suffix_gap` | Väli selaimen rivin nimestä sen jälkiliitteeseen | 0–32 |
| `tree_header_boost` | Selaimen otsikon fontin lisäkoko | 0–12 |
| `highlight_stroke_px` | Aktiivisen korostusviivan, rivin korostuksen ja pudotuskohteen viivanleveys | 0.5–8 |
| `window_margin` | Tila kelluvan ikkunan reunan ja sen sisällön välissä | 0–24 |
| `status_h` | Alareunan tilapalkin korkeus | 16–64 |
| `ribbon_tab_pad_x` | Tila valintanauhan välilehden nimen kummallakin puolella | 2–32 |
| `ribbon_tab_gap` | Kahden valintanauhan välilehden väli | 0–24 |
| `ribbon_tab_stroke` | Valintanauhan aktiivisen välilehden alleviivauksen paksuus | 1–8 |

Valintanauhan painikkeet ja ryhmien nimet käyttävät SolidCraft-paketin valintanauhan kokoja (#5889). Asetukset `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` ja `ribbon_bottom_gap` latautuvat edelleen teematiedostosta, mutta valintanauha ei käytä niitä.

Työvaiheiden välilehtien asetuksia `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` ja `font_op_tab` ei enää ole (#5962). Teematiedosto, jossa ne ovat, latautuu edelleen. CamCraft ohittaa ne ja ilmoittaa niistä jokaisen.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).

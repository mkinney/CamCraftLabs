+++
title = "Tekoälyagentit (MCP)"
description = "Anna tekoälyagentin ohjata CamCraftia: käyttöönotto, ajotilat, työkalut, kumoaminen ja turvallisuus."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

CamCraft sisältää [Model Context Protocol](https://modelcontextprotocol.io) (MCP) -palvelimen. Siihen yhdistetty tekoälyagentti voi rakentaa työn samalla tavalla kuin sinä ikkunassa: tuoda mallin, määrittää aihion, lisätä työkaluja ja työvaiheita, generoida työkaluradat, tarkastaa ne, tulostaa NC-ohjelman postprosessorilla ja kumota tekemänsä. Jokainen agentin tekemä muutos suorittaa saman kumottavissa olevan komennon, jota ikkuna käyttää, joten tarkastukset ja kumoamishistoria toimivat täsmälleen samalla tavalla.

## Palvelimen käynnistäminen

Palvelin on osa komentorivityökalua:

```
camcraft-cli mcp
```

Se käyttää JSON-RPC 2.0 -protokollaa vakiosyötteen ja vakiotulosteen kautta, yksi viesti riviä kohden (MCP:n stdio-siirtotapa), joten stdout-virtaan ei koskaan tulosteta mitään muuta. Tavallisesti sitä ei ajeta käsin: MCP-asiakasohjelma käynnistää sen aliprosessina ja keskustelee sen kanssa.

### Ajotilat

| Tila | Käynnistys | Mitä agentti ohjaa |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Yksi asiakirja, jota palvelin pitää muistissa. Ei ikkunaa. |
| **Liitetty avoimeen sovellukseen** | Käynnistä sovellus komennolla `camcraft-ui --mcp-port <port>` (tai aseta `CAMCRAFT_MCP_PORT`), minkä jälkeen asiakasohjelma ajaa komennon `camcraft-cli mcp --connect 127.0.0.1:<port>` | Avoimessa ikkunassa oleva asiakirja reaaliajassa: näet agentin työskentelyn, ja sen vaiheet tallentuvat ikkunan kumoamishistoriaan. |

Liitetty tila on pois käytöstä, ellet pyydä sitä. Sovellus kuuntelee vain silmukkaosoitetta (127.0.0.1), palvelee yhtä asiakasta kerrallaan ja katkaisee oletusarvoisesti yhteyden asiakkaaseen, joka ei lähetä yhtään kokonaista riviä 300 sekuntiin. Myös aktiivinen `--mcp-port`-istunto väistyy 30 minuutin kuluttua (tai `--mcp-idle-timeout`-ajan kuluttua, kun se on pidempi), jos toinen asiakas odottaa yhteyttä. Jonossa oleva asiakas, joka lähetti viestin ennen siistiä sulkemista, lasketaan edelleen odottavaksi, koska TCP ei pysty erottamaan siistiä sulkemista kirjoituspuolen puolisulkemisesta (write-side half-close), joka odottaa vastausta. Portti `0` valitsee vapaan portin.

Aseta `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`, jos haluat pidemmän joutoajan. `CAMCRAFT_MCP_IDLE_TIMEOUT` antaa saman arvon; komentorivivalinta on etusijalla. Käytä ei-negatiivisia kokonaisia sekunteja, jotka mahtuvat 64-bittiseen etumerkittömään kokonaislukuun. `0` poistaa joutoajan vanhenemisen käytöstä, myös käyttöliittymäyhteyden todennuksen jälkeen, ja poistaa käytöstä 30 minuutin istunnon väistymisen. Tyhjä ympäristömuuttuja käyttää oletusarvoa. Virheellinen arvo pysäyttää käynnistyksen ja antaa nimetyn virheen. Käyttöliittymäyhteys vaatii edelleen kelvollisen hello-viestin viiden sekunnin kuluessa. Rivirajat, yhden asiakkaan omistajuus ja sammutus pysyvät ennallaan. Aseta tämä valinta sovellukselle, ei stdio-sillalle. Silta ei muodosta yhteyttä automaattisesti uudelleen, kun sovellus sulkee yhteyden.

<a id="setting-up-an-mcp-client"></a>

### MCP-asiakasohjelman käyttöönotto

Käytä asiakasohjelmassasi **paikallista stdio**-palvelinta. Asiakasohjelma käynnistää ohjelman `camcraft-cli`; älä anna sovelluksen TCP-osoitetta HTTP- tai SSE-URL-osoitteena. Liitetty tila käyttää edelleen CLI:tä stdio-siltana.

Nämä ohjeet on tarkastettu version v0.26.0 jälkeistä CamCraftin lähdekoodia ja linkitettyä asiakasohjelmien dokumentaatiota vasten. Asiakasohjelmien valikot voivat muuttua.

#### Asennetun suoritettavan tiedoston etsiminen

Käytä koko polkua, älä pelkkää komentoa, joka riippuu asiakasohjelman PATH-muuttujasta. Säilytä koko asennus resursseineen.

| Käyttöjärjestelmä ja asennus | CLI:n polku | Sovelluksen polku liitettyä tilaa varten |
|---|---|---|
| macOS, sovellus siirretty kansioon `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows-asennusohjelma, käyttäjäkohtainen oletuskansio | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windowsin siirrettävä zip-paketti | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB tai RPM | `/usr/lib/camcraft/camcraft-cli` (käärittynä myös komentoon `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (käärittynä myös komentoon `/usr/bin/camcraft`) |
| Linuxin tarball-paketti | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS:ssä sovelluksen eri sijainti muuttaa polun alkuosan. Windows-asennusohjelma tekee oletusarvoisesti käyttäjäkohtaisen asennuksen. Sen **all users** -tila ehdottaa sen sijaan kansiota `%ProgramFiles%\camcraft`. Kumman tahansa kansion voi vaihtaa. Käytä todellista kansiota, joka näkyy pikakuvakkeen kohteessa. Laajenna `%LOCALAPPDATA%` tai `%ProgramFiles%` koko poluksi, ennen kuin lisäät sen asiakasohjelman merkintään; nämä taulukon lyhenteet eivät ole asiakasohjelmasta toiseen siirrettäviä muuttujia. Siirrettävän arkiston voi purkaa minne tahansa. AppImage-, Flatpak- tai Snap-paketissa käytä kyseisen paketin käynnistystapaa; älä oleta, että sen sisäisellä suoritettavalla tiedostolla on sama polku kuin tarball-paketissa.

Windows- ja Linux-kansioissa tarvitaan `assets/posts` ja `assets/machines` suoritettavan tiedoston viereen. macOS-paketti säilyttää ne kohdassa `Contents/Resources/assets`. Symboliset linkit asennettuun suoritettavaan tiedostoon ovat tuettuja versiosta v0.25.0 alkaen. Pelkkä binääritiedoston **kopio** ei ole asennus: se ei löydä näitä resursseja. Älä siirrä sitä pois kansiostaan.

Alla olevissa esimerkeissä käytetään macOS-polkua. Korvaa se ennen käyttöä oman asennuksesi polulla. JSONissa Windowsin kenoviivat on suojattava, esimerkiksi `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. TOMLissa literaalimerkkijono, kuten `'C:\CAM Tools\CamCraft\camcraft-cli.exe'`, ei tarvitse kahdennettuja kenoviivoja. Älä lisää komentotulkin lainausmerkkejä JSON- tai TOML-komentoarvon sisään.

#### Headless- tai liitetyn tilan valinta

| Asiakasohjelma | Headless-määritys | Liitetyn tilan määritys |
|---|---|---|
| Claude Code | `claude mcp add`, viimeisenä argumenttina `mcp`, esitetty alla | Sama komento, jossa on `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Sama merkintä, jossa on `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Sama TOML-taulukko, jossa on `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Sama merkintä, jossa on `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

**Liitettyä** tilaa varten käynnistä ensin asennettu sovellus. macOS:n Terminal-ohjelmassa:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linuxissa laita asennetun sovelluksen koko polku lainausmerkkeihin samalla tavalla. Windowsin PowerShellissä käytä kutsuoperaattoria ja omaa todellista polkuasi, esimerkiksi:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Pidä tämä sovellus auki. Käytä samaa porttia asiakasohjelman määrityksessä. Katkaise muiden liitettyjen asiakasohjelmien yhteys: sovellus palvelee vain yhtä kerrallaan. Jos portti on `0`, lue valittu portti sovelluksen lokista ja korvaa sillä alla oleva `7777`. Headless-tila ei tarvitse sovellusta eikä jaa avoimen ikkunan asiakirjaa tai kumoamishistoriaa. Jokaisella headless-prosessilla on oma asiakirjansa muistissa. Tallenna projekti erikseen, jos sinun täytyy säilyttää myöhemmät muokkaukset prosessin päättymisen jälkeen.

#### Claude Code

Suorita komentotulkissa **yksi** näistä komennoista. Valitsimet ennen merkintää `--` kuuluvat Claude Codelle; sen jälkeen tulevat komento ja argumentit kuuluvat CamCraftille. User-laajuus tallentaa merkinnän tiedostoon `~/.claude.json`, ja se on voimassa kaikissa projekteissa.

Headless-tila:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Liitettynä:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windowsissa käytä samaa komentoa ja Windowsin suoritettavan tiedoston polkua lainausmerkeissä. Älä lisää polun eteen merkkiä `&`: sen käynnistää Claude Code, ei PowerShell. Kun haluat vaihtaa tilaa, poista vanha merkintä komennolla `claude mcp remove --scope user camcraft` ja lisää sitten toinen muoto. Aloita uusi Claude Code -istunto. Tarkista yhteyden tila ja työkalujen käyttöoikeudet komennolla `claude mcp get camcraft` tai `/mcp`. Katso [Claude Coden MCP-viite](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Avaa **Settings > Developer > Edit Config**. Yhdistä merkintä `camcraft` olemassa olevaan `mcpServers`-objektiin; säilytä muut palvelimesi.

| Käyttöjärjestelmä | Määritystiedosto |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Headless-tila:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Liitettynä, kun sovelluksen kuuntelija on käynnistetty:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Tallenna, lopeta Claude Desktop kokonaan ja avaa se uudelleen. Tarkista CamCraftin työkalut kohdasta **Connectors**. CamCraft itse ei tarvitse Node.js- tai `npx`-käärettä. Katso virallinen [paikallisen palvelimen käyttöönotto-opas](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Yhdistä **yksi** taulukko tiedostoon `~/.codex/config.toml` (tai oman `CODEX_HOME`-hakemistosi alla olevaan määritykseen). Älä määrittele samaa taulukkoa kahdesti. Merkintä voi olla myös luotetun projektin tiedostossa `.codex/config.toml`.

Headless-tila:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Liitettynä:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Aloita uusi Codex-istunto. `codex mcp list` näyttää rekisteröidyt palvelimet; tarkista käytettävissä olevat työkalut pääteasiakasohjelmassa komennolla `/mcp`. Katso [Codexin MCP-viite](https://developers.openai.com/codex/mcp).

#### Cursor

Käytä projektissa tiedostoa `.cursor/mcp.json` tai tiedostoa `~/.cursor/mcp.json` tämän tietokoneen kaikille projekteille. Yhdistä palvelin olemassa olevaan objektiin. Nämä ovat paikallisen editorin tai komentorivin asetuksia, eivät isännöidyn Cloud Agentin määritys.

Headless-tila:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Liitettynä:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Tallenna tiedosto. Tarkista palvelin Cursorin MCP-asetuksista, ota se käyttöön ja yhdistä se tarvittaessa uudelleen. Pidä työkalujen hyväksyntä käytössä ensimmäisen tarkistuksen ajan. Katso [Cursorin MCP-viite](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Yhteyden vianmääritys

| Oire | Tarkistus ja toimenpide |
|---|---|
| Suoritettavaa tiedostoa ei löydy, `ENOENT` tai prosessi ei käynnisty | Tarkista koko polku asiakasohjelman ympäristöstä käsin. Pidä välilyönnit yhden komentomerkkijonon sisällä. Käytä Windowsissa tiedostoa `camcraft-cli.exe`. Päätteen PATH voi poiketa työpöytäasiakasohjelman PATH-muuttujasta. |
| `no posts folder found` tai `no machines folder found` | Palauta täydellinen paketti. Käytä sen asennettua suoritettavaa tiedostoa tai symbolista linkkiä, älä kopioitua binääritiedostoa. Pelkkä onnistunut työkaluluettelo ei todista, että postprosessorin resurssit ovat paikallaan. |
| `camcraft-cli: mcp --connect ...` ilmoittaa, että yhteys evättiin | Käynnistä sovellus ensin valitsimella `--mcp-port 7777`. Käytä samaa porttia. Älä määritä HTTP/SSE-yhteyttä. |
| Liitetty asiakasohjelma odottaa tai yhteys katkeaa | Katkaise toisen asiakasohjelman yhteys. Yhdistä uudelleen viiden minuutin joutoaikakatkaisun jälkeen. Tarkista sovelluksen loki ja asiakasohjelman MCP-loki. |
| Ei työkaluja määrityksen muokkaamisen jälkeen | Tarkista JSON/TOML-syntaksi, käynnistä asiakasohjelma uudelleen tai yhdistä se uudelleen ja tarkista sen palvelimen tila ja käyttöoikeudet. |
| Työkalu hylkää tiedostopolun | Lue ilmoituksessa mainittu syy. Käytä absoluuttista polkua siinä tietokoneessa, jossa palvelin on käynnissä. Tarkista käyttöoikeus ja työkalun rajoitukset. Käynnissä olevassa sovelluksessa `open_project` ja `new_document` kieltäytyvät korvaamasta avointa asiakirjaa; käytä sovelluksessa File > Open tai File > New. Älä lievennä hylkäystä saadaksesi testin menemään läpi. |

## Mitä agentti voi tehdä

Tavallinen työnkulku on `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Palvelimen vastaus asiakasohjelman ensimmäiseen viestiin kertoo saman, ja `get_job` palauttaa koko asiakirjan milloin tahansa. Ajantasainen ja määräävä työkaluluettelo on se, minkä asiakasohjelman `tools/list`-kutsu palauttaa; alla olevat ryhmät ovat nykyisen `main`-haaran työkalut.

| Osa-alue | Työkalut |
|---|---|
| Asiakirja ja historia | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Ohje | `list_tips` |
| Mallit, malliryhmät ja jaetut geometriat | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF- ja SVG-profiilit | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Kaiverrusteksti | `insert_text` |
| Pikatoiminnot (muodot mittojen perusteella) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Ääriviivafontin teksti (suljetut muodot) | `insert_outline_text` |
| Asetukset ja nollapisteen siirrot | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Kappaleen kiinnitysvälineet ja kappaleen kiinnitys | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Työkalut ja työkalunpitimet | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Materiaalit ja lastuamistiedot | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Asetuslomake | `export_setup_sheet_pdf` |
| Simulointityö | `export_sim_job` |
| Työkalujen rungot ja numerot | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Työkalukomponentit ja työkalukokoonpanot | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Työvaiheet | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Kuviokansiot | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Reikäkuviot lukuarvoista (ei mallia) | `add_hole_pattern` |
| Levyn nestaus (tilaton asettelu) | `nest_sheet` |
| Yhden poimitun reiän lisääminen reikäluetteloon tai poistaminen siitä | `add_picked_hole`, `remove_picked_hole` |
| Tasomaisen työvaiheen kallistettu taso (3+2) yhdestä poimitusta tasaisesta pinnasta | `set_tilt_from_face` |
| Geometrian poiminta | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Generointi, todentaminen, postprosessori | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agien nimellismittatarkastus | `create_agie_inspection`, `export_agie_inspection` |
| Kosketusjärjestelmän mittaustulosten tuonti | `import_probe_results` |

Asiakirjavälilehtien työkalut toimivat vain liitetyssä, käynnissä olevassa ikkunassa. `list_documents` palauttaa pysyvät tunnisteet ja ilmaisee aktiivisen välilehden. `activate_document` ja `close_document` kieltäytyvät, kun postprosessori on käynnissä tai pysähtymässä. Muut MCP-työkalut kohdistuvat aktiiviseen välilehteen; agentille ei ilmoiteta, kun välilehteä vaihdetaan käyttöliittymässä. Odottamaan jätetty työ odottaa, kunnes sen välilehti on taas aktiivinen.

Jaettu geometria on nimetty poimintaluettelo, jonka työvaiheet voivat tulevaisuudessa jakaa; työvaiheet eivät voi vielä linkittää sellaiseen. `create_shared_geometry` ottaa parametrin `picks` (`list_features`-tunnisteet kappalemalleissa tai DXF-profiileissa; täsmälleen samat toistot jätetään pois) ja valinnaisen nimikkeen ja antaa geometrialle pysyvän `GeometryN`-avaimen. Uudelleennimeämis- ja poistotyökalut ottavat avaimen tai nimikkeen. Uudelleennimeäminen säilyttää avaimen ja poiminnat; poisto ei koske mihinkään malliin, ja kumoaminen palauttaa sen poiminnat. Jokainen muutos on yksi kumoamisvaihe, ja virheellinen poiminta, tyhjä tai jo käytössä oleva nimike tai tuntematon nimi hylätään ilman muutoksia, ja ilmoitus nimeää hylätyn kohteen. `list_shared_geometries` on vain lukeva. Jaetut geometriat tallennetaan projektitiedostoon; vanhempi ohjelmaversio ei voi avata projektia, jossa on sellainen.

`list_tips` palauttaa ohjevinkit datana. Se on vain lukeva eikä muuta asiakirjaa eikä kumoamishistoriaa. Samat neljä vinkkiä ovat ikkunassa kohdassa **Help > Tips**, ja aloitussivu voi näyttää yhden vinkin tavallisten toimintojen alapuolella. Aloitussivun vinkki on piilotettu, kun generointi, tuonti, tekoälytyö tai aihion esilaskenta on käynnissä. **Don't show again** säilytetään käyttäjäkohtaisissa asetuksissa, ja **Help > Tips** pysyy käytettävissä ja voi palauttaa aloitussivun vinkin. **Show me** avaa vinkin ohjesivun.

`finish_setup_guide` tekee uuden asetuksen yhdellä kutsulla. Sen valinnainen `builtin` tai `path` antaa asetukselle oman koneen, ja sen valinnainen `post` (sisäänrakennetun postprosessorin nimi kohteesta `list_posts`) antaa sille oman postprosessorin; jos `post` jätetään pois, asetus käyttää asiakirjan postprosessoria. Kutsu, joka asettaa postprosessorin, kysyy ensin, kuten mikä tahansa postprosessorin muutos.

`list_operation_types` palauttaa kunkin työvaihetyypin parametrit sekä niiden tyypit ja oletusarvot; `list_tool_catalog` ja `list_holder_library` palauttavat sisäänrakennetut työkalut ja työkalunpitimet, joita agentti voi lisätä. `list_tool_catalog` ottaa suodattimen: `kind` (esimerkiksi `"drill"`), `min_diameter` / `max_diameter` -alue millimetreinä (mm), `query` (nimessä oleva teksti) ja `compact: true` lyhyitä rivejä varten. Koko luettelo on liian pitkä AI Chat -paneelin vastauksen enimmäispituuteen.

`import_model` vastaa tiedoilla `source` sekä sen tiedoston `path` ja `sha256`, johon malli on linkitetty, sekä ensimmäisessä tuonnissa että päivityksessä. Se hyväksyy SolidCraftin `.sc`- ja `.solidcraft`-tiedostot. Päivitys antaa myös tiedon `changes`, merkitsee mallin työvaiheet vanhentuneiksi eikä generoi niitä tai aja postprosessoria. `set_model_link` kuuluu perustyökalusarjaan, jonka AI Chat -paneeli lähettää paikalliselle mallille.

`turn_part` kääntää asetuksen kappaleita samalla tavalla kuin Setups-sivun kääntörivit. `deg` on kolme kulmaa akselien X, Y ja Z ympäri: kappaleet kääntyvät näihin kulmiin **asti** mallinnetusta asennosta lukien, tai parametrilla `by: true` näiden kulmien **verran** nykyisestä asennostaan. `pivot` pitää WCS-alkupisteessä olevan kappaleen pisteen siinä (`wcs_origin`, oletus) tai pitää kappaleiden rajojen keskipisteen paikallaan (`part_centre`). `setup` nimeää asetuksen; ilman sitä käytetään aktiivista asetusta. Yksi kutsu on yksi kumoamisvaihe. Kutsu hylätään, ja ilmoitus nimeää syyn, jos asetus on tuntematon, `deg` ei ole kolme lukua, kääntöpiste on jokin muu, asetuksessa ei ole kappaletta tai kääntö ei muuta mitään.

`add_operation` ja `edit_operation` ottavat parametrin `rest.source` kummalla tahansa sanalla, jotka `list_operation_types` luettelee: `entered_tool` tai `previous_operations`. Avain, jota rest-ryhmässä ei ole, kuten `rest.previous_tool`, hylätään edelleen, ja ilmoitus nimeää sen.

`Drill`-työvaiheessa `top_z` on poraustyökiertojen R-taso (kohta, jossa pikaliike päättyy ja syöttöliike alkaa, ei reiän suu). Uudessa `Drill`-työvaiheessa parametrin `top_z` oletus on 2 mm mallin yläpinnan yläpuolella (tai 2 mm aihion yläpinnan yläpuolella, kun käytetään kohdetta `add_hole_pattern`). Kun `top_z` asetetaan reiän yläreunaan, työvaihe generoidaan ja ajetaan postprosessorilla silti, ja mukaan tulee huomautus `R plane on hole top:`.

`Contour`-työvaiheessa `add_operation` ja `edit_operation` ottavat valinnaiset parametrit `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, oletukset `0.25`, `1`, `0`) ja `finish_feed` (positiivinen, mm/min). Arvon `"finish": {}` antaminen ottaa silitysjakson käyttöön oletusarvoillaan, `"finish": null` poistaa sen, `"finish_feed": null` poistaa syötön ohituksen, jolloin silitys- ja joustonpoistokerrat perivät arvon `feed`, ja kumman tahansa avaimen pois jättäminen säilyttää sen nykyisen arvon.

`add_accessory` ottaa pehmeälle kiinnitysleualle parametrin `preset`, joka on yksi yhdeksästä vakiokoosta (katso [Kappaleen kiinnitys](@/guide/set-up/workholding.md)). `add_accessory` ja `set_accessory` ottavat pehmeälle kiinnitysleualle parametrit `bolt_centres`, `screw` ja `material`; `null` tyhjentää pulttien keskipisteet tai ruuvin. Tuntematon esiasetus, `preset` muuntyyppisessä lisävarusteessa ja tuntematon materiaali hylätään, ja ilmoitus nimeää hylätyn kohteen.

### Työkaluviite ja paikallisen mallin kehote

`camcraft-cli mcp reference` tulostaa Markdown-taulukon kaikista MCP-työkaluista argumentteineen ja täydellisine kuvauksineen. Se lukee saman taulukon kuin `tools/list`, joten se ei koskaan ole vanhentunut. `camcraft-cli mcp prompt` tulostaa paikalliselle mallille tiiviin kehotteen (esimerkiksi Ollaman, LM Studion tai `llama-server`-palvelimen kautta): työskentelysäännöt ja sen jälkeen yhden rivin kutakin työkalua kohti. AI Chat -paneelin Local Prompt-JSON -esiasetus lähettää samat säännöt.

### Kohdistus ja alkupisteet

`align_part_cylinder` ottaa lieriön seinämän `pick`-valinnan, joka saadaan komennolla `list_features`. Valitse `target: "x"`, `"y"` tai `"z"` (oletus Z). Valinnainen `flip` kääntää akselin suunnan; `angle_deg` kiertää kohdistettua kappaletta akselin ympäri. Tämä muuttaa kappaleen kohdistusta, ei WCS:ää.

`place_setup_origin` säilyttää WCS:n kierron. Aseta `source`-arvoksi `model_box` tai `stock_box` ja lisäksi `point: "corner"` tai `"centre"`. Käytä arvoa `source: "vertex"` ja kärkipisteen `pick`-valintaa, kun haluat sijoittaa sen piirteeseen. Molemmat MCP-työkalut hyväksyvät nimetyn `setup`-argumentin; jos se jätetään pois, käytetään aktiivista asetusta. Jokainen muutos on yksi kumoamisaskel.

### Postprosessorin valinnat

`get_post_options {}` lukee dokumentin valinnat. Anna `setup`, kun haluat lukea nimetyn asetuksen voimassa olevat valinnat ja `follows_document`-tilan. `set_post_options` käyttää samaa nimenomaista kohdetta: ilman `setup`-argumenttia muutetaan dokumenttia, vaikka jokin toinen asetus olisi aktiivinen. Pois jätetyt kentät säilyttävät nykyiset arvonsa.

Esimerkiksi `set_post_options {"setup":"Finish","per_op":true}` antaa Finish-asetukselle omat valinnat. `set_post_options {"setup":"Finish","follow":true}` palauttaa sen seuraamaan dokumenttia. Älä yhdistä argumenttia `follow: true` valintakenttiin. Valintoja ovat muun muassa `skip_stops`, `per_op`, `threading` (`g32` tai `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` ja `explain`. Katso hyväksytyt arvot kohdasta `tools/list`.

`detect_holes` ilmoittaa `skipped`-kentässä reiät, joita se ei luo: lue kenttä ennen kuin oletat, että jokaisesta reiästä tuli työvaihe. Hylättyä väljennystä (Bore) ei korvata huomaamatta Drill-työvaiheella. Kun käytössä on `model`, jokaisella reiällä on pohjan tieto `floor`: `through`, `confirmed` tai `unresolved` (reikä päättyy avoimeen tilaan, ei pohjaan).

### Ulkoinen NC-simulointi

`simulate_gcode` on käytettävissä headless-tilan MCP:n kautta paikallisen stdio-yhteyden yli. Anna luotettu paikallinen tavallinen UTF-8-tiedosto, joka on palvelimen työhakemiston alla. Polun tarkistus on luotettuja syötteitä koskeva käytäntö. Hakemistomerkintä voi muuttua tarkistuksen ja avaamisen välillä. Tiedostojen enimmäiskoko on 16 MiB, ja jäsentimen raja on 100,000 (satatuhatta) liikettä. Valmiit työkierrot lasketaan niiden arvioidun laajennetun liikemäärän mukaan ennen kuin ne suoritetaan. Anna `path` ja todellinen `initial_position_mm` muodossa `[X, Y, Z]` ensimmäisen liikkeen työkoordinaatistossa. Käytä argumenttia `tool_map`, kun haluat sitoa ohjelman työkalun numeron dokumentin työkaluun, esimerkiksi `{"7":"EM-0400-2FL"}`. Muut T-numerot käyttävät dokumentin työkalujen numeroita. Anna `setup`, kun haluat valita nimetyn asetuksen, tai jätä se pois, jolloin käytetään aktiivista asetusta. `dialect` on oletusarvoisesti `rs274`. Katso tuetut jyrsinnän ISO G-koodimurteet kohdasta `tools/list`. PICOMAX Klartext ei kuulu tämän MCP-työkalun piiriin.

Vastaus sisältää osioiden ja liikkeiden lukumäärät, näytteistetyn aihion ja poikkeaman, kun asetuksella on tavoitemalli. Havainnoissa on lähderivien numerot, kun ne ovat saatavilla. Koko ohjelmaa koskevat ongelmat ja huomautukset kuvaavat tarkistuksia, joilla ei ole lähderiviä tai joita ei voitu tehdä. Kappaleen kiinnitysvälineet arvioidaan niiden suljettujen hilaverkkojen mukaan, kuten komennossa `verify`, joten työkalu voi kulkea koneruuvipuristimen raon läpi. Kappaleen kiinnitysväline, jolla ei ole suljettua hilaverkkoa, arvioidaan sen rajaavan laatikon mukaan. Raportti ei muuta dokumenttia eikä sen generoituja työvaiheita.

### Postprosessorin komentosarjat

`list_posts {}` luettelee sisäänrakennetut postprosessorit ja käyttäjän `.cps`-tiedostot. Jokaisella rivillä ilmoitetaan tuetut konetyypit, ohjelman yksiköt, tiedostopääte ja määritellyt valinnat. `select_post {"post":"Haas"}` valitsee dokumentin postprosessorin yhdellä kumoamisaskeleella. Anna mukautetulle komentosarjalle `.cps`-polku tai oletusta varten `null`.

`preview_post` suorittaa komentosarjan ja palauttaa ohjelman tekstin kirjoittamatta tiedostoa. Anna `source` tai `path` sekä `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Jätä `sample` pois, kun haluat käyttää dokumentin työvaiheita ja niihin asennettuja koneita. Anna `machine` vain näytettä varten. Komentosarjan virhe palauttaa arvon `ok: false` ja virherivin, joka lasketaan yhdestä alkaen. `findings` antaa varoitukset samassa muodossa kuin komennon `verify` havainnot.

Kun ohjelman portti tai varoitus hylkää komennon `post` tai `preview_post`, vastaus säilyttää tekstinsä ja lisää jäsennellyn sisällön: `reason` (sama teksti) ja `findings` samassa muodossa kuin komennon `verify` havainnot. Kirjoitettu `post` luettelee omat varoituksensa kentässä `findings`.

`save_post_script {"file":"my-post","source":"..."}` tallentaa kohteeseen `CAMCRAFT_POSTS` tai käyttäjän datakansion alikansioon `camcraft/posts`. Anna pelkkä tiedostonimi. Käytä argumenttia `"overwrite": true`, kun haluat korvata olemassa olevan tiedoston. Käynnissä oleva sovellus kysyy ennen postprosessorin tallentamista tai valitsemista. Ota tallennus käyttöön käynnistämällä headless-palvelin (`camcraft-cli mcp`) valitsimella `--allow-post-save`.

`get_readback {}` suorittaa dokumenttiin asennetun postprosessorin kirjoittamatta tiedostoa. Se voi tarkistaa yhden sisäänrakennetun Heidenhain Klartext -postprosessorin tuottaman ohjelman tuetussa koordinaatistossa. Neuvoa-antavassa raportissa ilmoitetaan `verdict`, `blocks_post`, `findings` ja pois jätettyjen havaintojen määrä (`more`). Jokaisessa havainnossa ilmoitetaan sääntö, vakavuus, ohjelman rivi tai `null` sekä viesti. Jos tulostetta ei tueta, tulos on `not-checked` ja raportissa ilmoitetaan syy. Jos postprosessori hylkää ohjelman, MCP-työkalu palauttaa tämän hylkäyksen. `post`-vastaus sisältää `readback`-raportin sen kirjoittamasta ohjelmasta, myös silloin, kun dokumentin postprosessorin sijasta käytetään toista, korvaavaa postprosessoria.

<a id="agie-nominal-inspection"></a>

### Agien nimellismittatarkastus

Asenna Classic 2S -malli aktiiviseen asetukseen. Sijoita DXF 10 mm:n viitelaatikon yläpinnalle ja aseta työkappaleen Z-alkupiste sen yläpintaan. Tunnista suljettu ketju komennolla `list_features`. Anna komennolle `create_agie_inspection` ketjun tunnus, piirroksen nimi, työvaiheen nimi, 0.25 mm:n lankatyökalu ja 3 mm:n reiän keskipiste. Aloituskoordinaatit ovat maailmakoordinaatiston XY-koordinaatteja millimetreinä. Työvaiheella ei ole kipinätyöstön työstöarvoja, ja se voidaan tallentaa ja avata uudelleen.

Kutsu komentoa `export_agie_inspection` ja anna tallennetun työvaiheen nimi sekä uusi hakemisto. Hakemiston nimen viimeisestä osasta saadaan isoilla kirjaimilla kirjoitettu DOS-tiedostonimen runko. CLI:n vastaava komento on `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Työpöytäsovelluksen luontilomake on kohdassa **Setup → Post → Agie nominal inspection**. Valitse tallennettu työvaihe, jotta voit käyttää toimintoa **Export Agie inspection setup**.

Tuo ISO-geometria ja pidä sen SBR SBL:n vieressä komentosarjan tuonnin aikana. Luo uusi kappale ja varmista, että työstöaskelia on nolla. Natiivikappaleen pituus ja leveys ovat nolla, koska fyysisen aihion XY-mittoja ei tunneta. Muoto käyttää projektin työkappaleen nollapistettä. Fyysisen aihion Z-mitta ja liikealue ilman ilmoitettuja koneen raja-arvoja jäävät varmistamatta. Työ valitsee ohjaimen oletusarvoisen kohtisuoran tuloliikkeen. Kappaleen kiinnitys, todelliset sisäänajo- ja ulosajoradat sekä voimassa olevat kipinätyöstöasetukset jäävät varmistamatta.

Offline-tilassa olevassa Classic 2S:ssä työn muodollinen tarkistus ilmoittaa, että teknologiaa ei ole määritetty (`Technologie: te definiëren`). Koko kappaleen tarkistus ilmoittaa lisäksi, että sen mitat ovat liian pienet (`Dimensions X, Y, Z: Waarde te laag`), koska tarkastuskappaleen tuntemattomaksi pituudeksi ja leveydeksi on kirjattu nolla.

### Simulointityö

`export_sim_job` kirjoittaa yhden asetuksen simulointityön uuteen tai tyhjään hakemistoon `directory`; `setup` tarvitaan, kun projektissa on useampi kuin yksi asetus. Vienti on sama kuin komennossa [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), jonka kohdalla luetellaan tiedostot ja hylkäykset. Se ei muuta mitään dokumenttia.

### Työkalukirjastot ja koneiden työkalutaulukot

`import_tool_library` ja `export_tool_library` hyväksyvät natiivit `.camtools`-tiedostot sekä Tormach PathPilotin `.csv`-työkalutaulukot ja Hurco WinMaxin `.TCM`-kirjastot. Anna valinnaiset argumentit `format` (`"auto"`, `"camtools"`, `"pathpilot"` tai `"hurco"`) ja `units` (`"mm"` tai `"inch"`; ohjaimen taulukoissa oletuksena ovat dokumentin yksiköt). Hurcon `.TCM`-vienti hylkää työkalun, jonka pidin ei ilmoita mittapituutta (piirretty profiili, tuotu runko, komponenttipino): vie tällainen työkalu `.camtools`-tiedostoon. Katso kenttien vastaavuudet ja hylkäykset kohdasta [Työkalut ja työkalukirjastot](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Työkalukomponentit ja työkalukokoonpanot

Kääntöteräpalatyökalu voidaan koota komponenteista: työkalunpitimestä tai sovittimesta, teräpalapaikoilla varustetusta terärungosta ja teräpalasta. `list_tool_components` luettelee sisäänrakennetut komponentit, oman komponenttikirjastosi ja dokumentin komponentit. Argumentilla `compatible_with` se jättää luetteloon vain annettuun komponenttiin sopivat komponentit, esimerkiksi terärungot, joihin teräpala sopii. `set_tool_assembly` pinoaa dokumentin komponentit työkaluksi, ja työkalun halkaisija, kulman pyöristyssäde ja pitimen runko määräytyvät pinon perusteella. `get_tool_assembly` lukee pinon takaisin. `upsert_tool_component` muokkaa jaettua komponenttia, ja jokainen siitä koottu työkalu muuttuu samassa kumoamisaskeleessa. `set_tool_component_mesh` antaa komponentille kappaleen STEP-, STL- tai OBJ-tiedostosta, ja se sijoitetaan kiinnityskoordinaatistonsa mukaan samalla tavalla kuin karan tai sorvin kappale. `edit_user_holder` muokkaa pidintä sen muodon perusteella (kartio, kiristys, reikä, mittalinjapituus, nokka ja suurin halkaisija) yhdellä kumoamisaskeleella, kuten pitimen lomake. `sync_tool_component` tuo komponentin kirjastoversion dokumenttiin. `save_library_component` ja `delete_library_component` muuttavat komponenttikirjastosi tiedostoa. Ne ovat tiedostomuokkauksia, eikä niitä voi kumota. Sisäänrakennetut komponentit ovat vain luku -muotoisia.

### Generointi taustalla ja peruuttaminen

**Headless**-tilassa (`camcraft-cli mcp`) `generate` suoritetaan taustalla työsäikeessä (nimeämätön `generate {}` käsittelee yhden työvaiheen kerrallaan ohjelmajärjestyksessä ja ohittaa työvaiheet, jotka ovat jo ajan tasalla tai jotka poistettiin ennen niiden vuoroa). Liitetty tila (`--connect`) pysyy synkronisena.

Hylätty työvaihe ei pysäytä nimeämätöntä `generate`-kutsua: jokainen myöhempi työvaihe generoidaan silti, ja jokainen generointi on todellinen, kumottavissa oleva askel, kuten sovelluksessa. Kutsu vastaa tämän jälkeen virheellä, joka nimeää jokaisen hylätyn työvaiheen, yksi rivi kutakin kohti ohjelmajärjestyksessä, ja jonka viimeisellä rivillä `generated: A, B` ovat ne työvaiheet, jotka se generoi. Nimetty `generate` generoi uudelleen nimeämänsä työvaiheet niiden tilasta riippumatta. `cam.generate()` toimii komentosarjassa samalla tavalla. Jos haluat muodostaa uudelleen kaikki työvaiheet, olivatpa ne ajan tasalla tai eivät, katso [Generoi kaikki uudelleen](@/guide/automate/mcp-regenerate-all.md).

Kun headless-tilan `generate`-työsäie on käynnissä:

- Muut kutsut saavat vastauksen heti istuntosäikeessä, joten JSON-RPC-vastaukset voivat saapua eri järjestyksessä kuin pyynnöt (vastaavuus tunnistetaan kentästä `id`).
- `get_job` lukee käytössä olevan dokumentin heti ja ilmoittaa työvaiheen nykyisen tilan (`"never"` tai `"stale"`), kunnes työsäie valmistuu ja liittää radan dokumenttiin (`"ok"`).
- `save_project` vastaa heti ja kirjoittaa dokumentin sellaisena kuin se sillä hetkellä on, ilman työstörataa, jota ei ole vielä liitetty dokumenttiin (tavalliset vain luku -tiedostoja ja vanhentuneita tiedostoja koskevat `overwrite`-säännöt ovat edelleen voimassa).
- Toinen `generate` hylätään, kun työsäie on käynnissä, myös silloin, kun peruutettu työsäie on vielä pysähtymässä (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` ja `new_document` hylätään, kun työsäie on käynnissä (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Kohteena olevan työvaiheen muokkaaminen tai kumoaminen on sallittua sen työsäikeen ollessa käynnissä, mutta kun työsäie valmistuu, CamCraft tarkistaa, että työvaihe ja välimuistissa oleva rata vastaavat yhä sitä, mitä generointia varten valmisteltiin. Jos ne ovat muuttuneet, tulos hylätään ja `generate` vastaa virheellä (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Kohteena olevan työvaiheen poistaminen sen työsäikeen ollessa käynnissä (`delete_operation`, sen lisäyksen `undo` tai uudelleennimeäminen) pysäyttää generoinnin. Sen poistanut kutsu vastaa ensin. Sitten `generate` vastaa heti virheellä (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), jossa on rivi `not generated: A, B` niistä jonossa olevista työvaiheista, jotka jäävät generoimatta. Työsäie peruutetaan alla kuvatulla tavalla, ja se vapauttaa paikkansa, kun se saavuttaa seuraavan peruutuskohtansa.
- JSON-RPC-ilmoituksen `notifications/cancelled` lähettäminen arvolla `{ "requestId": <id> }` peruuttaa vastaavan headless-tilan `generate`-kutsun: jäljellä olevat jonossa olevat työvaiheet poistetaan jonosta, ilmoitukseen tai peruutetun pyynnön tunnisteeseen ei lähetetä vastausta, ja keskeneräinen tulos hylätään koskematta asiakirjaan tai kumoamishistoriaan. Tuetut generaattorit tarkistavat peruutuksen yhteistoiminnallisesti, jotta ne voivat pysähtyä aikaisin ja vapauttaa työsäikeen paikan: 3D Pocket -taskutyöstön portaikko ja vedenpintarenkaat jokaisella Z-tasolla, rasteriperhe (Parallel, Scallop, Blend ja Swarf) seuraavalla rivillään, Morph-lofttaus seuraavalla tasollaan, Pencil- ja Corner-työstökerrat seuraavan reunan tai jakson kohdalla, varmentimen työkalun varren ja työkalunpitimen tarkistus jokaisella lastuamiskorkeudella sekä generointityön aloituksen ja jäännöstyöstön jälkeiset rajakohdat. Peruutettu generaattori ei palauta työstörataa. Muut työstökerrat suorittavat nykyisen vaiheensa loppuun ennen paikan vapauttamista, joten toinen `generate` voidaan hylätä jonkin aikaa. Kun vakiosyötteessä tulee EOF, palvelin odottaa ennen lopettamista, että käynnissä oleva työsäie, jota ei ole peruutettu, valmistuu ja kirjoittaa vastauksensa.

### Levyille sijoittelu

`nest_sheet` sijoittelee 2D-kappaleet suorakulmaisille levyille ja vastaa antamalla asettelun tilattomana ehdotuksena: levykohtaiset sijoitukset, lukumäärät ja käyttöasteen sekä sijoittamatta jääneet kappaleet ratkaisijan ilmoittaman syyn kanssa. Jokaisessa sijoituksessa ilmoitetaan `tx`, `ty`, `angle_deg` ja `mirrored`. Tee muunnokset tässä järjestyksessä: peilaa X (`x` arvoksi `-x`), kun `mirrored` on asetettu, kierrä sitten vastapäivään kappaleen koordinaatiston alkupisteen ympäri arvon `angle_deg` verran ja siirrä lopuksi arvojen `tx` ja `ty` verran. Kun peilattua kappaletta kierretään 90 tai 270 astetta, eri järjestys antaa eri sijainnin.

## Esimerkki-istunto

Jokainen kutsu on `tools/call`; alla olevia vastauksia on lyhennetty.

1. `import_model { "path": "bracket.step" }` - malli lisätään asiakirjaan.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - aihio aktiiviselle asetukselle. Särmiö- tai lieriöaihio säilyttää asetuksen särmiö- tai lieriöaihion paikan (esimerkiksi kutsun `fit_stock` jälkeen); sijoita se antamalla `origin` ([x, y, z], mm). Asetus, jolla ei ole vielä aihiota tai jonka aihio on tehty mallista, alkaa alkupisteestä. Mallista tehty aihio on mallinsa päällä, eikä se hyväksy argumenttia `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - työkalu liitetään asiakirjaan.
4. `list_operation_types {}` ja sitten `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - työvaihe, jonka lähtöarvoina ovat työvaihetyypin oletusarvot. Sitä ei ole vielä generoitu.
5. `generate {}` - työstöradat jokaiselle työvaiheelle, joka ei ole ajan tasalla.
6. `verify {}` - työvaihekohtaiset havainnot ja ohjelmatason postprosessoriportti; `"ok"` on tosi vain, kun postprosessori kirjoittaisi ohjelman.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - kirjoitettujen tiedostojen nimet tai hylkäämisen syyt.
8. `undo {}` - peruu viimeisimmän muutoksen, jos tulos ei ole se, mitä halusit.

## AI Chat -paneeli

Ikkunassa on telakoitava paneeli, jossa voit keskustella tekoälymallin kanssa poistumatta sovelluksesta. Avaa se valinnasta **View > Panels > AI Chat**; se avautuu Properties-paneelin viereen. Se kutsuu samoja MCP-työkaluja kuin ulkopuolinen agentti, joten jokainen muokkaus on kumottavissa oleva komento, johon kohdistuvat samat tarkistukset.

Mitä paneeli tarjoaa:

- **Provider** ja **Model**. Palveluntarjoajat ovat Anthropic (Cloud), OpenAI (ChatGPT-mallit), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON ja Local Q&A (Read-Only). **Choose model** näyttää palveluntarjoajan mallit. Sen alla olevat rivit kertovat, missä palveluntarjoaja toimii ja mitä malli pystyy tekemään.
- **Offline only** hylkää kaikki pilvipalvelujen esiasetukset ennen kuin mitään lähetetään.
- **Attach selection** lähettää nykyisen valintasi kehotteen mukana. Se on pois päältä, kunnes rastitat sen. **Attach screenshot** ei ole käytettävissä: paneeli ilmoittaa, että näkymän kuvakaappaus ei ole saatavilla.
- **Prompt**-kenttä sekä **Send** ja **Cancel**. Jokainen mallin kutsuma työkalu näkyy korttina, jossa on sen tila.
- Malli, joka voi käyttää työkaluja, suorittaa useimmat niistä suoraan, mutta kysyy ensin luvan työkalulle, joka ajaa postprosessorin, poistaa jotakin (jokainen `delete_`-työkalu), korvaa asiakirjan, lukee tai kirjoittaa tiedoston (mikä tahansa kutsu, jossa on `path` tai `output`) tai muuttaa konetta, postprosessoria, kehtoa (trunnion), levytyötä, kappale karassa -tilaa tai kappaleen kiinnityksen luokitusta. Esimerkkejä: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** ja **load_machine**. Paikallinen malli ilman työkalutukea ja **Local Prompt-JSON** kysyvät luvan ennen jokaista työkalua, joka muuttaa asiakirjaa. **Local Q&A (Read-Only)** ei suorita työkaluja ja näyttää ilmoituspalkin. Vahvistuskehotteessa näkyvät **Confirmation required**, työkalu ja sen argumentit sekä painikkeet **Allow** ja **Deny**. Deny kertoo mallille, että käyttäjä kieltäytyi.
- **Undo Turn** peruu yhden keskusteluvuoron kaikki muutokset yhdellä napsautuksella. Se ei ole käytettävissä, ja se kieltäytyy, kun olet tehnyt myöhemmän muokkauksen käsin.

Natiivin työpöytäsovelluksen paneeli muodostaa yhteyden pilvipalveluntarjoajiin ja paikalliseen Ollamaan. Avaimet haetaan ensin ympäristömuuttujista tai käyttöjärjestelmän avainnipusta paneelin kohdan **Set API key...** kautta. Kaikki paneelin paikalliset esiasetukset käyttävät Ollamaa, eikä paneelissa ole päätepistekenttää. Katso sivulta [Tekoälyn käyttö CamCraftin kanssa](@/guide/automate/ai.md) palveluntarjoajan käyttöönotto, ulkoiset asiakasohjelmat, nykyiset rajoitukset ja neljä läpikäytyä CAM-tehtävää.

## Kumoaminen ja tekeminen uudelleen

Jokainen muutoksia tekevä työkalu on yksi kumoamisaskel, ja `undo` / `redo` kulkevat samaa historiaa kuin Ctrl+Z / Ctrl+Y. Liitetyssä tilassa se on avoimen ikkunan historia, joten voit kumota agentin tekemän vaiheen käsin, ja agentti voi kumota sinun tekemäsi.

## Hylkäämiset

Työkalu, joka ei pysty tekemään sitä, mitä siltä pyydettiin, vastaa virheellä, jossa mainitaan työkalun nimi ja syy, esimerkiksi `edit_operation: ...`, eikä asiakirja muutu. Argumentti, jota työkalu ei tunne, hylätään eikä sitä ohiteta, joten kirjoitusvirhe ei koskaan näytä tulokselta "done" (valmis). Samat syyt pätevät kuin ikkunassa: katso [Hylkäämisilmoituksen lukeminen](@/guide/reference/refusals.md). Odottamaton sisäinen vika siepataan ja ilmoitetaan hylkäämisenä; se ei lopeta istuntoa.

`save_project` viimeksi avatun tai tallennetun tiedoston päälle hylätään, jos kyseinen levyllä oleva tiedosto on muuttunut sen jälkeen, kun istunto avasi tai tallensi sen. Siihen on voinut kirjoittaa esimerkiksi toinen CamCraft-ikkuna, `git pull` tai työtoveri jaetussa kansiossa. Virheilmoituksessa mainitaan tiedoston nimi. Tallenna toiseen tiedostopolkuun tai korvaa tiedosto kutsumalla työkalua uudelleen argumentilla `overwrite: true`. Ikkunassa Save näyttää samassa tapauksessa kehotteen.

Jotkin muokkaukset onnistuvat ja palauttavat ylimmän tason `warning`-kentän hylkäämisen sijaan. **2D Pocket** -taskutyövaiheessa `add_operation`, `edit_operation`, `set_tool` ja `set_operation_area` sisältävät kentän `"warning"`, kun työkalulle ei ole yhtään sijaintia täsmälleen sillä alueella, jonka `generate` lastuaa (kun työkalun säde ja `stock_to_leave` on vähennetty). Se varoittaa, että `generate` hylkää alueen työkalua kapeampana. Sen sijaan **Slot**-työvaiheen `edit_operation`-muokkaus, joka muuttaa arvoa `width`, `stock_to_leave` tai `floor_radius` niin, että työkalu on leveämpi kuin `width - 2 * stock_to_leave`, hylätään kokonaan, ja asiakirja pysyy muuttumattomana.

## Turvallisuus

Agenttiin pätevät samat säännöt kuin sinuun. `verify` ilmoittaa, mikä estäisi postprosessorin ajon, ja `post` kieltäytyy ja ilmoittaa syyt, kun työvaihe on vanhentunut, työvaiheen omat tarkistukset ovat löytäneet jotakin vaarallista, simulointi löytää ylileikkauksen tai koneen raja-arvo ylittyy. Agentti ei voi mitenkään ohittaa näitä tarkistuksia. Postprosessorin kirjoittama ohjelma koeajetaan silti tavalliseen tapaan: tarkasta se G-koodin katseluohjelmassa ja koeaja se koneella (koeajo ilmassa materiaalin yläpuolella, lause kerrallaan, syötön säätö pienemmälle) ennen materiaalin lastuamista. Katso [Postprosessorin ajo](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Ensimmäinen tarkistus

Tarkista ensin asiakasohjelmasta CamCraft-palvelimen tila ja työkaluluettelo. Työkalujen luettelointi (`tools/list`) ei vaadi pyyntöä mallille eikä maksullista kutsua palveluntarjoajalle. Jos käytät agentille annettavaa kehotetta, agentin palveluntarjoaja voi laskuttaa kyseisestä keskustelusta:

> Käytä vain CamCraft-palvelinta. Luettele sen työkalut ja kutsu sitten `list_operation_types` argumentilla `{}`. Ilmoita käytettävissä olevat työvaihetyypit. Älä tuo, muokkaa, luo, tallenna tai aja postprosessorilla mitään.

Onnistuminen tarkoittaa, että saat työkaluluettelon, joka ei ole tyhjä, sekä tuloksen, jossa on työvaihetyypit, parametrit ja oletusarvot, eikä vain sitä, että malli sanoo yhdistäneensä. Liitetyssä tilassa kutsu lisäksi `get_job` ja vertaa sen antamaa asetusta avoimeen ikkunaan. Tämä kutsu vain lukee. Headless-tilassa tyhjä, itsenäinen työ on normaali. Kumpikaan tarkistus ei todista, että koneistusohjelma on turvallinen. Jos tarkistus epäonnistuu, lue [Yhteysongelmien selvittäminen](#connection-diagnostics) ennen kuin pyydät mitään muokkausta.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=fi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

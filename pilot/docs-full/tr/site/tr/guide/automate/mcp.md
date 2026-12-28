+++
title = "Yapay zeka ajanları (MCP)"
description = "Bir yapay zeka ajanının CamCraft'ı yönetmesini sağlayın: kurulum, çalışma modları, araçlar, geri alma ve güvenlik."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Çalışma sürüyor.** Bu bir çeviri önizlemesidir, resmî belge değildir. Gerçek belgeler için <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md> adresine gidin.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Bu sayfa bir makine çevirisidir. Henüz ana dili Türkçe olan biri tarafından kontrol edilmedi. İngilizce sayfadan farklıysa İngilizce sayfa doğrudur.

CamCraft bir [Model Context Protocol](https://modelcontextprotocol.io) (MCP) sunucusu içerir. Buna bağlı bir yapay zeka ajanı, bir işi pencerede sizin yapacağınız şekilde oluşturabilir: model içe aktarabilir, ham parçayı ayarlayabilir, alet ve operasyon ekleyebilir, alet yolları üretebilir, bunları doğrulayabilir, NC programını post edebilir ve yaptıklarını geri alabilir. Ajanın yaptığı her değişiklik, pencerenin kullandığı aynı geri alınabilir komutu çalıştırır; bu nedenle denetimler ve geri alma geçmişi aynı şekilde davranır.

## Sunucuyu başlatma

Sunucu, komut satırı aracının bir parçasıdır:

```
camcraft-cli mcp
```

Standart giriş ve çıkış üzerinden, her satırda bir ileti olacak şekilde JSON-RPC 2.0 ile haberleşir (MCP stdio aktarımı); bu nedenle stdout'a başka hiçbir şey yazdırılmaz. Normalde onu elle çalıştırmazsınız: bir MCP istemcisi onu alt süreç olarak başlatır ve onunla haberleşir.

### Çalışma modları

| Mod | Başlatma | Ajanın yönettiği şey |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Sunucunun bellekte tuttuğu tek bir belge. Pencere yoktur. |
| **Açık uygulamaya bağlı** | Uygulamayı `camcraft-ui --mcp-port <port>` ile başlatın (veya `CAMCRAFT_MCP_PORT` ayarlayın), ardından istemci `camcraft-cli mcp --connect 127.0.0.1:<port>` komutunu çalıştırır | Açık penceredeki belge, canlı olarak: ajanın çalışmasını izlersiniz ve adımları pencerenin geri alma geçmişine eklenir. |

Siz istemediğiniz sürece bağlı mod kapalıdır. Uygulama yalnızca geri döngü adresini (127.0.0.1) dinler, her seferinde tek bir istemciye hizmet verir ve varsayılan olarak 300 saniye boyunca tam bir satır göndermeyen istemcinin bağlantısını keser. Başka bir istemci bağlanmak için bekliyorsa etkin bir `--mcp-port` oturumu da 30 dakika sonra (veya daha uzunsa `--mcp-idle-timeout` süresinden sonra) yerini bırakır. Temiz bir kapatmadan önce ileti göndermiş, kuyruktaki bir istemci hâlâ bekliyor sayılır, çünkü TCP temiz bir kapatmayı, yanıt bekleyen bir yazma tarafı yarı kapatmasından ayırt edemez. `0` numaralı port, boş bir port seçer.

Daha uzun bir boşta kalma süresi için `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` kullanın. `CAMCRAFT_MCP_IDLE_TIMEOUT` aynı değeri sağlar; ikisi birlikte verilirse komut satırı seçeneği geçerli olur. 64 bitlik işaretsiz tamsayıya sığan, negatif olmayan tam saniye değerleri kullanın. `0`, UI bağlantısında kimlik doğrulamasından sonrası da dahil olmak üzere boşta kalma zaman aşımını devre dışı bırakır; oturumun 30 dakika sonra yerini bırakmasını da devre dışı bırakır. Boş bir ortam değişkeni varsayılan değeri kullanır. Geçersiz bir değer, adı belirtilen bir hatayla başlatmayı durdurur. UI bağlantısı yine beş saniye içinde geçerli bir hello iletisi gerektirir. Satır sınırları, tek istemcili sahiplik ve kapanma davranışı değişmez. Bu seçeneği stdio köprüsünde değil, uygulamada ayarlayın. Uygulama bir bağlantıyı kapattığında köprü otomatik olarak yeniden bağlanmaz.

<a id="setting-up-an-mcp-client"></a>

### Bir MCP istemcisini ayarlama

İstemcinizde bir **yerel stdio** sunucusu kullanın. İstemci `camcraft-cli` programını başlatır; uygulamanın TCP adresini HTTP veya SSE URL'si olarak girmeyin. Bağlı mod da CLI'yi stdio köprüsü olarak kullanır.

Bu talimatlar, v0.26.0 sonrasındaki CamCraft kaynak koduna ve bağlantısı verilen istemci belgelerine göre denetlenmiştir. İstemci menüleri değişebilir.

#### Kurulu yürütülebilir dosyayı bulma

İstemcinin PATH değişkenine bağlı yalın bir komut değil, tam yolu kullanın. Varlık dosyaları (assets) dahil kurulumun tamamını koruyun.

| İşletim sistemi ve kurulum | CLI yolu | Bağlı mod için uygulama yolu |
|---|---|---|
| macOS, uygulama `/Applications` klasörüne taşınmış | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows yükleyicisi, kullanıcıya özel varsayılan klasör | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows taşınabilir zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB veya RPM | `/usr/lib/camcraft/camcraft-cli` (`/usr/bin/camcraft-cli` sarmalayıcısı da vardır) | `/usr/lib/camcraft/camcraft-ui` (`/usr/bin/camcraft` sarmalayıcısı da vardır) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS'ta uygulamanın farklı bir konumda olması yolun ön ekini değiştirir. Windows yükleyicisi varsayılan olarak kullanıcıya özel kurulum yapar. Yükleyicinin **all users** modu ise bunun yerine `%ProgramFiles%\camcraft` klasörünü önerir. Her iki klasör de değiştirilebilir. Kısayolun hedefindeki gerçek klasörü kullanın. `%LOCALAPPDATA%` veya `%ProgramFiles%` ifadesini bir istemci kaydına yazmadan önce tam yola genişletin; tablodaki bu kısaltmalar taşınabilir istemci değişkenleri değildir. Taşınabilir arşiv herhangi bir yere açılabilir. AppImage, Flatpak veya Snap için ilgili paketin başlatma mekanizmasını kullanın; paketin içindeki yürütülebilir dosyanın tarball yolunda olduğunu varsaymayın.

Windows ve Linux klasörlerinde yürütülebilir dosyanın yanında `assets/posts` ve `assets/machines` bulunmalıdır. macOS paketi bunları `Contents/Resources/assets` altında tutar. Kurulu yürütülebilir dosyaya verilen sembolik bağlantılar v0.25.0 sürümünden beri desteklenir. Yalnızca ikili dosyanın bir **kopyası** kurulum sayılmaz: bu varlık dosyalarını bulamaz. Onu klasörünün dışına taşımayın.

Aşağıdaki örnekler macOS yolunu kullanır. Kullanmadan önce bunu kendi kurulum yolunuzla değiştirin. JSON'da Windows ters eğik çizgilerini kaçış karakteriyle yazın, örneğin `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. TOML'da `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` gibi değişmez bir dizede ters eğik çizgileri ikilemek gerekmez. JSON veya TOML komut değerinin içine kabuk tırnakları koymayın.

#### Headless veya bağlı modu seçme

| İstemci | Headless yapılandırması | Bağlı mod yapılandırması |
|---|---|---|
| Claude Code | Son bağımsız değişkeni `mcp` olan `claude mcp add`, aşağıda gösterilmiştir | Aynı komut, ancak `mcp --connect 127.0.0.1:7777` kullanılarak |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | Aynı kayıt, ancak `args: ["mcp", "--connect", "127.0.0.1:7777"]` kullanılarak |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | Aynı tablo, ancak `args = ["mcp", "--connect", "127.0.0.1:7777"]` kullanılarak |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | Aynı kayıt, ancak `args: ["mcp", "--connect", "127.0.0.1:7777"]` kullanılarak |

**Bağlı** mod için önce kurulu uygulamayı başlatın. Bir macOS Terminal penceresinde:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linux'ta, kurulu uygulamanın tam yolunu aynı şekilde tırnak içine alın. Windows PowerShell'de çağrı işlecini ve kendi gerçek yolunuzu kullanın, örneğin:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Bu uygulamayı açık tutun. İstemci yapılandırmasında aynı bağlantı noktasını kullanın. Bağlı diğer istemcilerin bağlantısını kesin: uygulama aynı anda yalnızca birine hizmet verir. `0` bağlantı noktası için, seçilen bağlantı noktasını uygulamanın günlüğünden okuyun ve aşağıdaki `7777` değerinin yerine yazın. Arayüzsüz (headless) kip uygulama gerektirmez ve açık pencerenin belgesini veya geri alma geçmişini paylaşmaz. Her arayüzsüz süreç, kendi belgesini bellekte tutar. Süreç kapandıktan sonra da sonraki düzenlemeleri saklamanız gerekiyorsa projeyi açıkça kaydedin.

#### Claude Code

Bu komutlardan **birini** kabuğunuzda çalıştırın. `--` işaretinden önceki seçenekler Claude Code'a, sonrasındaki komut ve bağımsız değişkenler ise CamCraft'a aittir. Kullanıcı kapsamı, girdiyi tüm projeler için geçerli olacak şekilde `~/.claude.json` dosyasında saklar.

Arayüzsüz:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Bağlı:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windows'ta aynı komutu, tırnak içine alınmış bir Windows yürütülebilir dosya yolu ile kullanın. Bu yolun önüne `&` koymayın: onu PowerShell değil, Claude Code başlatır. Kip değiştirmek için eski girdiyi `claude mcp remove --scope user camcraft` komutuyla kaldırın, ardından diğer biçimi ekleyin. Yeni bir Claude Code oturumu başlatın. Bağlantı durumunu ve araç izinlerini incelemek için `claude mcp get camcraft` veya `/mcp` komutunu kullanın. Bkz. [Claude Code MCP başvurusu](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

**Settings > Developer > Edit Config** öğesini açın. `camcraft` girdisini mevcut `mcpServers` nesnesine ekleyerek birleştirin; diğer sunucularınızı koruyun.

| İşletim sistemi | Yapılandırma dosyası |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Arayüzsüz:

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

Bağlı, uygulamanın dinleyicisi başlatıldıktan sonra:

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

Kaydedin, Claude Desktop'tan tamamen çıkın ve ardından yeniden açın. CamCraft araçları için **Connectors** bölümünü inceleyin. CamCraft'ın kendisi Node.js veya `npx` sarmalayıcısı gerektirmez. Resmî [yerel sunucu kurulum kılavuzu](https://modelcontextprotocol.io/docs/develop/connect-local-servers) sayfasına bakın.

#### Codex

**Tek** bir tabloyu `~/.codex/config.toml` dosyasına (veya özel `CODEX_HOME` dizininizdeki yapılandırmaya) ekleyerek birleştirin. Aynı tabloyu iki kez tanımlamayın. Güvenilen bir projenin `.codex/config.toml` dosyası da bu girdiyi içerebilir.

Arayüzsüz:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Bağlı:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Yeni bir Codex oturumu başlatın. `codex mcp list` komutu kayıtlı sunucuları gösterir; kullanılabilir araçları incelemek için terminal istemcisinde `/mcp` komutunu kullanın. Bkz. [Codex MCP başvurusu](https://developers.openai.com/codex/mcp).

#### Cursor

Projede `.cursor/mcp.json` dosyasını veya bu bilgisayardaki tüm projeler için `~/.cursor/mcp.json` dosyasını kullanın. Sunucuyu mevcut nesneye ekleyerek birleştirin. Bunlar yerel düzenleyici/CLI ayarlarıdır; barındırılan bir Cloud Agent kurulumu değildir.

Arayüzsüz:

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

Bağlı:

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

Dosyayı kaydedin. Sunucuyu Cursor'ın MCP ayarlarında inceleyin, etkinleştirin ve gerekirse yeniden bağlayın. İlk kontrol sırasında araç onayını etkin tutun. Bkz. [Cursor MCP başvurusu](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Bağlantı sorunlarını teşhis etme

| Belirti | Kontrol ve yapılacak işlem |
|---|---|
| Yürütülebilir dosya bulunamadı, `ENOENT` veya süreç başlatılamıyor | Tam yolu istemcinin ortamından kontrol edin. Boşlukları tek bir komut dizesi içinde tutun. Windows'ta `camcraft-cli.exe` kullanın. Bir terminalin PATH değişkeni, bir masaüstü istemcisinin PATH değişkeninden farklı olabilir. |
| `no posts folder found` veya `no machines folder found` | Paketin tamamını geri yükleyin. Kopyalanmış bir ikili dosyayı değil, paketin kurulu yürütülebilir dosyasını veya bir sembolik bağlantıyı kullanın. Araç listesinin başarıyla alınması, post dosyalarının mevcut olduğunu tek başına kanıtlamaz. |
| `camcraft-cli: mcp --connect ...` bağlantının reddedildiğini bildiriyor | Önce uygulamayı `--mcp-port 7777` ile başlatın. Bağlantı noktasını eşleştirin. HTTP/SSE yapılandırmayın. |
| Bağlı istemci bekliyor veya bağlantısı kesiliyor | Diğer istemcinin bağlantısını kesin. Beş dakikalık boşta kalma zaman aşımından sonra yeniden bağlanın. Uygulama günlüğünü ve istemcinin MCP günlüğünü kontrol edin. |
| Yapılandırma düzenlendikten sonra araç yok | JSON/TOML söz dizimini kontrol edin, istemciyi yeniden başlatın veya yeniden bağlayın ve sunucu durumunu ve izinlerini inceleyin. |
| Bir araç bir dosya yolunu reddediyor | Ret iletisinde belirtilen nedeni okuyun. Sunucuyu çalıştıran bilgisayardaki bir mutlak yol kullanın. Erişimi ve aracın kısıtlamalarını kontrol edin. Canlı `open_project` ve `new_document` araçları, açık belgenin yerine başka bir belge açılmasını reddeder; uygulamada File > Open veya File > New komutunu kullanın. Bir testin geçmesini sağlamak için bir reddi zayıflatmayın. |

## Bir ajan neler yapabilir

Olağan akış şöyledir: `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Sunucunun istemcinin ilk iletisine verdiği yanıt da bunu söyler ve `get_job` her an belgenin tamamını döndürür. Güncel ve esas alınacak araç listesi, istemcinin `tools/list` çağrısının döndürdüğü listedir; aşağıdaki gruplar güncel `main` dalındaki araçlardır.

| Alan | Araçlar |
|---|---|
| Belge ve geçmiş | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Yardım | `list_tips` |
| Modeller, model grupları ve paylaşılan geometriler | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF ve SVG profilleri | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Gravür metni | `insert_text` |
| Hızlı işlemler (ölçülerle şekiller) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Dış hat yazı tipiyle metin (kapalı şekiller) | `insert_outline_text` |
| Bağlamalar ve iş parçası sıfır noktaları | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Bağlama aparatları ve iş parçası bağlama | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Aletler ve takım tutucular | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Malzemeler ve kesim verileri | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Bağlama föyü | `export_setup_sheet_pdf` |
| Sim işi | `export_sim_job` |
| Alet gövdeleri ve numaraları | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Alet parçaları ve montajları | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operasyonlar | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Dizi klasörleri | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Sayılardan delik dizileri (model olmadan) | `add_hole_pattern` |
| Sac yerleştirme (durum tutmayan yerleşim) | `nest_sheet` |
| Seçilen tek bir deliği delik listesine ekleme veya listeden çıkarma | `add_picked_hole`, `remove_picked_hole` |
| Seçilen tek bir düz yüzden, bir düzlemsel operasyonun eğik düzlemi (3+2) | `set_tilt_from_face` |
| Geometri seçimi | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Oluşturma, doğrulama, post | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie nominal muayenesi | `create_agie_inspection`, `export_agie_inspection` |
| Tarama sistemi ölçüm sonuçlarını içe aktarma | `import_probe_results` |

Belge sekmesi araçları yalnızca bağlı, canlı bir pencerede çalışır. `list_documents` kalıcı kimlikler döndürür ve etkin sekmeyi belirtir. `activate_document` ve `close_document`, bir post çalışırken veya durmaktayken isteği reddeder. Diğer MCP araçları etkin sekme üzerinde işlem yapar; grafik arayüzde yapılan sekme değişiklikleri ajana bildirilmez. Bekletilen işler, sekmeleri yeniden etkin olana kadar bekler.

Paylaşılan geometri, operasyonların ortak kullanabileceği, adlandırılmış bir seçim listesidir; operasyonlar henüz buna bağlanamaz. `create_shared_geometry`, `picks` (parça modelleri veya DXF profilleri üzerindeki `list_features` kimlikleri; birebir tekrarlar atılır) ve isteğe bağlı bir etiket alır ve geometriye kalıcı bir `GeometryN` anahtarı verir. Yeniden adlandırma ve silme araçları anahtarı veya etiketi alır. Yeniden adlandırma anahtarı ve seçimleri korur; silme hiçbir modele dokunmaz ve geri alma, seçimlerini geri getirir. Her değişiklik tek bir geri alma adımıdır; hatalı bir seçim, boş ya da kullanımda olan bir etiket veya bilinmeyen bir ad, hiçbir değişiklik yapılmadan reddedilir ve ret iletisi sorunlu öğeyi adıyla belirtir. `list_shared_geometries` salt okunurdur. Paylaşılan geometriler proje dosyasına kaydedilir; bunlardan birini içeren bir proje daha eski bir sürümle açılamaz.

`list_tips`, Help ipuçlarını veri olarak döndürür. Salt okunurdur; ne belgeyi ne de geri alma geçmişini değiştirir. Aynı dört ipucu pencerede **Help > Tips** altında bulunur ve başlangıç sayfası, olağan eylemlerin altında bir ipucu gösterebilir. Bir oluşturma, bir içe aktarma, yapay zekâ çalışması veya bir ham parça ön hesaplaması sürerken başlangıç sayfasındaki ipucu gizlenir. **Don't show again** seçimi kullanıcıya özel tercihlerde saklanır; **Help > Tips** kullanılabilir kalır ve başlangıç sayfasındaki ipucunu geri getirebilir. **Show me**, bir ipucunun kılavuz sayfasını açar.

`finish_setup_guide` tek çağrıda yeni bir bağlama oluşturur. İsteğe bağlı `builtin` veya `path` bağlamaya kendi tezgahını verir, isteğe bağlı `post` (`list_posts` listesindeki yerleşik bir post adı) ise ona kendi post işlemcisini verir; `post` verilmezse belgenin postu kullanılır. Post ayarlayan bir çağrı, post ile ilgili her değişiklikte olduğu gibi önce onay ister.

`list_operation_types` her operasyon türünün parametrelerini, bunların veri türlerini ve varsayılan değerlerini döndürür; `list_tool_catalog` ve `list_holder_library` ise bir ajanın ekleyebileceği yerleşik aletleri ve takım tutucuları döndürür. `list_tool_catalog` bir filtre alır: `kind` (örneğin `"drill"`), mm cinsinden bir `min_diameter` / `max_diameter` aralığı, `query` (addaki metin) ve kısa satırlar için `compact: true`. Kataloğun tamamı, yapay zekâ sohbet panelinin yanıt sınırı için fazla uzundur.

`import_model`, hem ilk içe aktarmada hem de güncellemede `source` ile, yani modelin bağlı olduğu dosyanın `path` ve `sha256` değerleriyle yanıt verir. SolidCraft `.sc` ve `.solidcraft` dosyalarını kabul eder. Güncelleme ayrıca `changes` bilgisini verir, modelin operasyonlarını güncelliğini yitirmiş duruma getirir ve oluşturma veya post işlemi yapmaz. `set_model_link`, AI Chat panelinin yerel bir modele gönderdiği temel araç kümesine dahildir.

`turn_part`, bir bağlamanın parçalarını Setups sayfasındaki döndürme satırlarının yaptığı gibi döndürür. `deg`, X, Y ve Z etrafındaki üç açıdır: parçalar, modellendikleri konumdan itibaren bu açılara **getirilir** veya `by: true` ile şu anki konumlarından bu açılar **kadar** döndürülür. `pivot`, parçanın WCS orijinindeki noktasını yerinde tutar (`wcs_origin`, varsayılan) veya parçaların sınır kutusunun merkezini yerinde tutar (`part_centre`). `setup` bağlamayı adıyla belirtir; verilmezse etkin bağlama kullanılır. Bir çağrı tek bir geri alma adımıdır. Bilinmeyen bir bağlama, üç sayıdan oluşmayan bir `deg`, başka bir pivot, parçası olmayan bir bağlama ve hiçbir şeyi değiştirmeyen bir döndürme için çağrı reddedilir ve ret iletisi sorunu adıyla belirtir.

`add_operation` ve `edit_operation`, `rest.source` alanını `list_operation_types` listesindeki iki sözcükten biriyle alır: `entered_tool` veya `previous_operations`. rest grubunda bulunmayan bir anahtar, örneğin `rest.previous_tool`, yine reddedilir ve ret iletisi anahtarın adını belirtir.

Bir `Drill` operasyonunda `top_z`, delme döngülerinin R düzlemidir (hızlı hareketin bittiği ve ilerleme hareketinin başladığı yerdir, delik ağzı değildir). Yeni bir `Drill` operasyonunda `top_z` varsayılan olarak model üstünün 2 mm yukarısıdır (veya `add_hole_pattern` için ham parça üstünün 2 mm yukarısı). `top_z` bir deliğin üstüne ayarlanırsa yine de oluşturma ve post işlemi yapılır ve bir `R plane on hole top:` notu eklenir.

Bir `Contour` operasyonu için `add_operation` ve `edit_operation`, isteğe bağlı `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, varsayılanlar `0.25`, `1`, `0`) ve `finish_feed` (pozitif mm/min) alır. `"finish": {}` verilmesi finiş paso sırasını varsayılan değerleriyle etkinleştirir, `"finish": null` bu sırayı kaldırır, `"finish_feed": null` ilerleme geçersiz kılmasını temizler, böylece finiş pasoları ve yaylanma pasoları `feed` değerini devralır; bu iki anahtardan birinin verilmemesi ise onun mevcut değerini korur.

`add_accessory`, yumuşak çene için `preset` alır; bu, dokuz standart boyuttan biridir (bkz. [İş parçası bağlama](@/guide/set-up/workholding.md)). `add_accessory` ve `set_accessory`, yumuşak çene için `bolt_centres`, `screw` ve `material` alır; `null`, cıvata merkezlerini veya vidayı temizler. Bilinmeyen bir ön ayar, başka bir aksesuar türünde `preset` ve bilinmeyen bir malzeme reddedilir ve ret iletisi öğeyi adıyla belirtir.

### Araç başvurusu ve yerel model istemi

`camcraft-cli mcp reference`, her aracı argümanları ve tam açıklamasıyla birlikte gösteren bir Markdown tablosu yazdırır. `tools/list` ile aynı tabloyu okur, bu yüzden hiçbir zaman güncelliğini yitirmez. `camcraft-cli mcp prompt`, yerel bir model için (örneğin Ollama, LM Studio veya `llama-server` üzerinden) kısa bir istem yazdırır: önce çalışma kuralları, ardından her araç için bir satır. AI Chat panelinin Local Prompt-JSON ön ayarı aynı kuralları gönderir.

### Hizalama ve orijinler

`align_part_cylinder`, `list_features` içinden bir silindir duvarı `pick` değeri alır. `target: "x"`, `"y"` veya `"z"` seçeneğini seçin (varsayılan Z). İsteğe bağlı `flip` ekseni ters çevirir; `angle_deg` hizalanmış parçayı bu eksen etrafında döndürür. Bu işlem WCS'yi değil, parça hizalamasını değiştirir.

`place_setup_origin`, WCS dönüşünü korur. `source` değerini `model_box` veya `stock_box` olarak ayarlayın ve `point: "corner"` veya `"centre"` ile kullanın. Orijini bir unsurun üzerine yerleştirmek için `source: "vertex"` seçeneğini bir köşe noktası `pick` değeriyle kullanın. Her iki araç da adı verilen bir `setup` kabul eder; verilmezse etkin kurulum kullanılır. Her değişiklik tek bir geri alma adımıdır.

### Post seçenekleri

`get_post_options {}` belge seçeneklerini okur. Adı verilen bir kurulumun çözümlenmiş seçeneklerini ve `follows_document` durumunu okumak için `setup` verin. `set_post_options` aynı açık hedefi kullanır: `setup` verilmezse, başka bir kurulum etkin olsa bile belge değişir. Verilmeyen alanlar mevcut değerlerini korur.

Örneğin `set_post_options {"setup":"Finish","per_op":true}`, Finish kurulumuna kendi seçeneklerini verir. `set_post_options {"setup":"Finish","follow":true}` onu yeniden belgeyi izlemeye döndürür. `follow: true` değerini seçenek alanlarıyla birlikte kullanmayın. Seçenekler arasında şunlar bulunur: `skip_stops`, `per_op`, `threading` (`g32` veya `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` ve `explain`. Kabul edilen değerler için `tools/list` çıktısını okuyun.

`detect_holes`, oluşturmadığı delikleri `skipped` alanında bildirir: her deliğin bir operasyona dönüştüğünü varsaymadan önce bu alanı okuyun. Reddedilen bir Bore (delik büyütme) operasyonu sessizce Drill (delme) ile değiştirilmez. `model` ile her deliğin bir `floor` değeri vardır: `through`, `confirmed` veya `unresolved` (boşluğa açılan bir çıkış, taban değil).

### Harici NC simülasyonu

`simulate_gcode`, yerel stdio üzerinden headless MCP ile kullanılabilir. Sunucunun çalışma dizini altında bulunan, güvenilir, yerel, normal bir UTF-8 dosyası verin. Yol denetimi, güvenilir girdiler için bir kuraldır. Bir dizin girdisi, denetim ile açma arasında değişebilir. Dosyalar 16 MiB ile ve ayrıştırıcının 100,000 (yüz bin) hareketlik bütçesiyle sınırlıdır. Hazır döngüler, çalışmadan önce tahmini açılımlarına göre sayılır. `path` ile gerçek `initial_position_mm` değerini, ilk hareketin iş parçası koordinat sisteminde `[X, Y, Z]` olarak verin. Bir program alet numarasını bir belge aletine bağlamak için `tool_map` kullanın, örneğin `{"7":"EM-0400-2FL"}`. Diğer T numaraları belgedeki alet numaralarını kullanır. Adı verilen bir kurulumu seçmek için `setup` verin veya etkin kurulumu kullanmak için vermeyin. `dialect` varsayılan olarak `rs274` değerini alır. Desteklenen frezeleme ISO G kodu lehçeleri için `tools/list` çıktısına bakın. PICOMAX Klartext bu aracın kapsamı dışındadır.

Yanıt; bölüm ve hareket sayılarını, örneklenmiş ham parçayı ve kurulumun bir hedefi varsa sapmayı içerir. Bulgular, mevcut olduğunda kaynak satır numaralarını taşır. Program genelindeki sorunlar ve notlar, kaynak satırı olmayan veya yapılamayan denetimleri açıklar. Bağlama aparatları, `verify` işleminde olduğu gibi kapalı ağlarına göre değerlendirilir; bu yüzden bir alet mengenedeki boşluktan geçebilir. Kapalı ağı olmayan bir bağlama aparatı, sınırlayıcı kutusuna göre değerlendirilir. Rapor, belgeye ve oluşturulmuş operasyonlarına dokunmaz.

### Post betikleri

`list_posts {}` yerleşik postları ve kullanıcının `.cps` dosyalarını listeler. Her satır desteklenen tezgah türlerini, program birimlerini, dosya uzantısını ve bildirilen seçenekleri verir. `select_post {"post":"Haas"}` belgenin postunu tek bir geri alma adımıyla seçer. Özel bir betik için bir `.cps` yolu, varsayılan için `null` verin.

`preview_post` bir betiği çalıştırır ve dosya yazmadan program metnini döndürür. `source` veya `path` ile birlikte bir `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`) verin. Belgenin operasyonlarını ve bunlara bağlı tezgahları kullanmak için `sample` vermeyin. `machine` değerini yalnızca bir örnek için verin. Betik hatası, `ok: false` ile birden başlayarak sayılan hata satırını döndürür. `findings`, uyarıları `verify` bulgularıyla aynı biçimde verir.

Program geçidi veya bir uyarı `post` veya `preview_post` çağrısını reddettiğinde yanıt, metnini korur ve yapılandırılmış içerik ekler: `reason` (aynı metin) ve `verify` bulgularıyla aynı biçimde `findings`. Yazılan bir `post`, kendi uyarılarını `findings` içinde listeler.

`save_post_script {"file":"my-post","source":"..."}`, `CAMCRAFT_POSTS` altına veya kullanıcı veri klasöründeki `camcraft/posts` altına kaydeder. Yalın bir dosya adı verin. Mevcut bir dosyanın yerine yazmak için `"overwrite": true` kullanın. Canlı uygulama, bir postu kaydetmeden veya seçmeden önce sorar. Kaydetmeyi etkinleştirmek için headless sunucuyu (`camcraft-cli mcp`) `--allow-post-save` ile başlatın.

`get_readback {}`, belgeye bağlı postu dosya yazmadan çalıştırır. Yerleşik Heidenhain Klartext postundan çıkan tek bir programı, desteklenen bir koordinat sisteminde denetleyebilir. Bilgilendirme amaçlı rapor `verdict`, `blocks_post`, `findings` ve atlanan bulguların sayısını (`more`) verir. Her bulgu bir kural, önem derecesi, program satırı veya `null` ve bir ileti verir. Desteklenmeyen çıktıda karar `not-checked` olur ve rapor nedenini verir. Post programı reddederse araç bu reddi döndürür. `post` yanıtı, post geçersiz kılma kullanıldığında da dahil olmak üzere, yazdığı program için bir `readback` raporu içerir.

<a id="agie-nominal-inspection"></a>

### Agie nominal muayenesi

Classic 2S şablonunu etkin kuruluma bağlayın. 10 mm'lik bir referans kutusunun üst yüzüne bir DXF yerleştirin ve iş Z orijinini kutunun üstüne ayarlayın. Kapalı zinciri belirlemek için `list_features` kullanın. Zincirin kimliğini, teknik resim adını, operasyon adını, 0.25 mm'lik tel aletini ve 3 mm'lik deliğin merkezini `create_agie_inspection` aracına verin. Başlangıç koordinatları milimetre cinsinden dünya XY koordinatlarıdır. Operasyonun işleme koşulu yoktur; kaydedilip yeniden açılabilir.

Kaydedilen operasyonun adı ve yeni bir dizin ile `export_agie_inspection` çağırın. Dizin adının son bölümü, büyük harfli DOS dosya adının gövdesini sağlar. CLI karşılığı `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>` komutudur. Masaüstündeki oluşturma formu **Setup → Post → Agie nominal inspection** altındadır. **Export Agie inspection setup** komutunu kullanmak için kaydedilen operasyonu seçin.

ISO geometrisini içe aktarın ve betikle içe aktarma sırasında SBR dosyasını SBL dosyasının yanında tutun. Yeni bir parça oluşturun ve çalışma adımı sayısının sıfır olduğunu doğrulayın. Fiziksel ham parçanın XY ölçüsü bilinmediği için yerel parçanın uzunluğu ve genişliği sıfırdır. Kontur, projenin iş parçası sıfır noktasını kullanır. Fiziksel ham parçanın Z değeri ve belirtilmiş tezgah sınırı olmayan eksen hareket mesafesi doğrulanmamış kalır. İş, kontrol ünitesinin dik yaklaşma (lead) varsayılanını seçer. Parçanın tutulması, gerçek giriş ve çıkış yolları ile fiilen geçerli erozyon ayarları doğrulanmamış kalır.

Çevrimdışı Classic 2S üzerinde işin biçimsel denetimi, teknolojinin tanımsız olduğunu bildirir (`Technologie: te definiëren`). Parçanın tamamının denetlenmesi ayrıca ölçülerinin çok küçük olduğunu bildirir (`Dimensions X, Y, Z: Waarde te laag`), çünkü kontrol parçası bilinmeyen uzunluğu ve genişliği için sıfır kaydeder.

### Sim işi

`export_sim_job`, tek bir kurulumun simülasyon işini yeni veya boş bir `directory` dizinine yazar; projede birden fazla kurulum varsa `setup` gereklidir. Bu, dosyaları ve ret durumlarını listeleyen [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job) ile aynı dışa aktarmadır. Hiçbir belgeyi değiştirmez.

### Alet kütüphaneleri ve tezgah alet tabloları

`import_tool_library` ve `export_tool_library`, yerel `.camtools` dosyalarının yanı sıra Tormach PathPilot `.csv` alet tablolarını ve Hurco WinMax `.TCM` kütüphanelerini kabul eder. İsteğe bağlı olarak `format` (`"auto"`, `"camtools"`, `"pathpilot"` veya `"hurco"`) ve `units` (`"mm"` veya `"inch"`; kumanda tablolarında varsayılan olarak belge birimleri) verin. Hurco `.TCM` dışa aktarması, tutucusu referans çizgisi boyu belirtmeyen bir aleti (çizilmiş bir profil, içe aktarılmış bir gövde, bir parça dizilimi) reddeder: böyle bir aleti `.camtools` biçiminde dışa aktarın. Alan eşlemesi ve ret durumları için [Aletler ve alet kütüphaneleri](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) bölümüne bakın.

### Alet parçaları ve montajları

Kesici uçlu bir alet, parçalardan oluşturulabilir: bir alet tutucu veya adaptör, kesici uç yuvaları olan bir kesici gövdesi ve bir kesici uç. `list_tool_components` yerleşik parçaları, parça kütüphanenizi ve belgenin parçalarını listeler. `compatible_with` ile yalnızca verilen bir parçaya uyan parçaları tutar, örneğin bir kesici ucu kabul eden kesici gövdelerini. `set_tool_assembly` belge parçalarını bir alet üzerinde üst üste dizer; aletin çapı, köşe radyüsü ve tutucu gövdesi bu dizilimden belirlenir. `get_tool_assembly` dizilimi geri okur. `upsert_tool_component` paylaşılan bir parçayı düzenler ve ondan oluşturulan her alet aynı geri alma adımında değişir. `set_tool_component_mesh` bir parçaya STEP, STL veya OBJ dosyasından gövdesini verir; gövde, bir milde veya torna gövdesinde olduğu gibi montaj koordinat sistemine göre yerleştirilir. `edit_user_holder` bir tutucuyu, tutucu formunda olduğu gibi şekline göre (koni, sıkma, delik, referans çizgisi boyu, burun ve en büyük çap) tek bir geri alma adımında düzenler. `sync_tool_component` bir parçanın kütüphanedeki kopyasını belgeye alır. `save_library_component` ve `delete_library_component` parça kütüphanesi dosyanızı değiştirir. Bunlar dosya düzenlemeleridir ve geri alınamaz. Yerleşik parçalar salt okunurdur.

### Arka planda oluşturma ve iptal

**Headless** modunda (`camcraft-cli mcp`) `generate`, arka plandaki bir çalışan iş parçacığında çalışır (adsız `generate {}` için program sırasıyla, her seferinde bir operasyon; zaten güncel olan veya sırası gelmeden kaldırılan operasyonlar atlanır). Bağlı mod (`--connect`) senkron kalır.

Reddedilen bir operasyon, adsız bir `generate` çağrısını durdurmaz: sonraki her operasyon yine oluşturulur ve uygulamada olduğu gibi her oluşturma gerçek, geri alınabilir bir adımdır. Çağrı daha sonra, reddedilen her operasyonu program sırasıyla birer satırda adıyla belirten ve son satırında oluşturduğu operasyonları `generated: A, B` biçiminde veren bir hatayla yanıt verir. Adlı bir `generate` çağrısı, adını verdiği operasyonları durumları ne olursa olsun yeniden oluşturur. Bir betikteki `cam.generate()` de aynı şekilde çalışır. Güncel olsun olmasın her operasyonu yeniden oluşturmak için [Tümünü yeniden oluştur](@/guide/automate/mcp-regenerate-all.md) sayfasına bakın.

Headless bir `generate` çalışanı çalışırken:

- Diğer çağrılar oturum iş parçacığında hemen yanıtlanır; bu yüzden JSON-RPC yanıtları istek sırasının dışında gelebilir (`id` ile eşleştirilir).
- `get_job` canlı belgeyi hemen okur ve çalışan işini bitirip yolu belgeye yazana (`"ok"`) kadar operasyonun mevcut durumunu (`"never"` veya `"stale"`) bildirir.
- `save_project` hemen yanıt verir ve belgeyi, henüz yazılmamış alet yolu olmadan, o anki haliyle kaydeder (olağan salt okunur ve eski dosya `overwrite` kuralları yine geçerlidir).
- Bir worker etkinken ikinci bir `generate` reddedilir; iptal edilmiş bir worker henüz durmaktayken de reddedilir (`generate: another generate is running (<name>) - wait for its worker to finish`).
- Bir worker çalışırken `open_project` ve `new_document` reddedilir (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Hedef operasyonu, worker'ı çalışırken düzenlemeye veya geri almaya izin verilir; ancak worker bitirdiğinde CamCraft, operasyonun ve önbellekteki takım yolunun hazırlanmış olanla hâlâ eşleştiğini denetler. Bunlar değişmişse sonuç atılır ve `generate` bir hatayla yanıt verir (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Hedef operasyonu, worker'ı çalışırken silmek (`delete_operation`, eklenmesinin bir `undo` işlemiyle geri alınması veya yeniden adlandırma) üretimi durdurur. Operasyonu kaldıran çağrı önce yanıt verir. Ardından `generate` hemen bir hatayla yanıt verir (`generate: <name> - stopped: the operation was deleted or renamed while it generated`); bu hatada, geride bıraktığı sıradaki operasyonlar için bir `not generated: A, B` satırı bulunur. Worker aşağıdaki gibi iptal edilir ve bir sonraki iptal noktasına ulaştığında yuvasını boşaltır.
- `{ "requestId": <id> }` ile JSON-RPC bildirimi `notifications/cancelled` göndermek, eşleşen bir headless `generate` çağrısını iptal eder: sırada kalan operasyonlar temizlenir, bildirim veya iptal edilen istek kimliği için yanıt gönderilmez ve işlenmekte olan her sonuç, belgeye veya geri alma geçmişine dokunulmadan atılır. Desteklenen üreteçler, erken durup worker yuvasını boşaltmak için iptali işbirlikçi biçimde denetler: her Z seviyesinde 3D Pocket cep operasyonunun kademeleri ve waterline halkaları, raster ailesi (Parallel, Scallop, Blend ve Swarf) bir sonraki çizgisinde, Morph loft bir sonraki seviyesinde, Pencil ve Corner pasoları bir sonraki kenarında veya parça yolunda, doğrulayıcının sap ve alet tutucu denetimi her kesim yüksekliğinde ve bir üretim işinin başlangıç ve rest sonrası aşama geçişlerinde. İptal edilen bir üreteç takım yolu döndürmez. Diğer pasolar yuvayı bırakmadan önce o anki adımlarını bitirir; bu yüzden ikinci bir `generate` bir süre reddedilebilir. Standart girdide EOF olduğunda sunucu, çıkmadan önce iptal edilmemiş etkin worker'ın bitirip yanıtını yazmasını bekler.

### Sac yerleştirme (nesting)

`nest_sheet`, 2D parçaları dikdörtgen saclara yerleştirir ve yerleşim planını durum tutmayan bir öneri olarak yanıtlar: sac başına yerleştirmeler, adetler ve kullanım oranı ile yerleştirilemeyen parçalar ve çözücünün belirttiği nedeni. Her yerleştirme `tx`, `ty`, `angle_deg` ve `mirrored` değerlerini belirtir. Bunları şu sırayla uygulayın: `mirrored` ayarlıysa X'i aynalayın (`x` değerinden `-x` değerine), ardından parça koordinatlarının orijini etrafında saat yönünün tersine `angle_deg` kadar döndürün, sonra `tx` ve `ty` kadar taşıyın. Dönme açısı 90 veya 270 derece olan aynalanmış bir parça için farklı bir sıra farklı bir konum verir.

## Örnek oturum

Her çağrı bir `tools/call` çağrısıdır; aşağıdaki yanıtlar kısaltılmıştır.

1. `import_model { "path": "bracket.step" }` - model belgeye eklenir.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - etkin bağlama için ham parça. Kutu veya silindir, bağlamanın kutu veya silindir ham parçasının yerini korur (örneğin `fit_stock` sonrasında); yerleştirmek için `origin` ([x, y, z], mm) verin. Henüz ham parçası olmayan veya ham parçası bir modelden gelen bağlama orijinde başlar. Modelden gelen ham parça kendi modelinin üzerinde durur ve `origin` kabul etmez.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - alet belgeye eklenir.
4. `list_operation_types {}`, ardından `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - türün varsayılan değerleriyle başlatılan bir operasyon. Henüz üretilmemiştir.
5. `generate {}` - güncel olmayan her operasyon için takım yolları.
6. `verify {}` - operasyon başına bulgular ve program düzeyindeki post geçidi; `"ok"` yalnızca bir post yazılacaksa true olur.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - yazılan dosyaların adları veya ret nedenleri.
8. `undo {}` - sonuç istediğiniz gibi değilse son değişikliği geri alır.

## AI Chat paneli

Pencerede, uygulamadan çıkmadan bir yapay zekâ modeliyle konuşmak için bir yuvalanabilir bölme bulunur. Bölmeyi **View > Panels > AI Chat** yolundan açın; Properties'in yanında açılır. Dışarıdaki bir agent ile aynı MCP araçlarını çağırır; böylece her düzenleme, aynı denetimlere tabi, geri alınabilir bir komuttur.

Bölmenin sundukları:

- **Provider** ve **Model**. Sağlayıcılar şunlardır: Anthropic (Cloud), OpenAI (ChatGPT modelleri), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON ve Local Q&A (Read-Only). **Choose model**, sağlayıcının modellerini listeler. Altındaki satırlar, sağlayıcının nerede çalıştığını ve modelin neler yapabildiğini belirtir.
- **Offline only**, herhangi bir bulut ön ayarını daha hiçbir şey gönderilmeden reddeder.
- **Attach selection**, geçerli seçiminizi istemle birlikte gönderir. Siz işaretleyene kadar kapalıdır. **Attach screenshot** devre dışıdır: bölme, görünüm alanının ekran görüntüsünü alma özelliğinin kullanılamadığını belirtir.
- **Send** ve **Cancel** bulunan bir **Prompt** kutusu. Modelin çağırdığı her araç, durumunu gösteren bir kart olarak görünür.
- Araç kullanabilen bir model bu araçların çoğunu doğrudan çalıştırır; ancak post alan, bir şey silen (her `delete_` aracı), açık belgenin yerine başka bir belge getiren, bir dosya okuyan veya yazan (`path` ya da `output` içeren her çağrı) veya makineyi, postu, trunnion'u, sac işini, iş milinde parça modunu ya da iş parçası bağlama değerini değiştiren bir araç için önce onay ister. Örnekler: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** ve **load_machine**. Araç kullanamayan yerel bir model ve **Local Prompt-JSON**, belgede değişiklik yapan her araçtan önce onay ister. **Local Q&A (Read-Only)** hiçbir araç çalıştırmaz ve bir uyarı şeridi gösterir. Onay istemi **Confirmation required** metnini, aracı ve bağımsız değişkenlerini **Allow** ve **Deny** ile birlikte gösterir. Deny, modele kullanıcının reddettiğini bildirir.
- **Undo Turn**, bir sohbet turunun tüm değişikliklerini tek tıklamayla geri alır. Sonradan elle bir düzenleme yaptığınızda devre dışı kalır ve işlemi reddeder.

Yerel masaüstü bölmesi bulut sağlayıcılarına ve yerel Ollama'ya bağlanır. Anahtarlar önce ortam değişkenlerinden, yoksa paneldeki **Set API key...** aracılığıyla işletim sisteminin anahtar zincirinden gelir. Paneldeki tüm yerel ön ayarlar Ollama kullanır ve panelde uç nokta alanı yoktur. Sağlayıcı kurulumu, harici istemciler, mevcut sınırlamalar ve çözümlü dört CAM görevi için [CamCraft ile yapay zekâ kullanımı](@/guide/automate/ai.md) sayfasına bakın.

## Geri alma ve yineleme

Değişiklik yapan her araç tek bir geri alma adımıdır ve `undo` / `redo`, Ctrl+Z / Ctrl+Y ile aynı geçmişte ilerler. Bağlı modda bu, açık pencerenin geçmişidir; böylece bir agent'ın adımını elle geri alabilirsiniz, agent da sizinkini geri alabilir.

## Retler

İsteneni yapamayan bir araç, aracı ve nedeni belirten bir hatayla yanıt verir, örneğin `edit_operation: ...`, ve belge değişmeden kalır. Aracın tanımadığı bir bağımsız değişken yok sayılmaz, reddedilir; böylece bir yazım hatası hiçbir zaman "yapıldı" gibi görünmez. Pencerenin verdiği nedenlerin aynısı geçerlidir: bkz. [Bir reddi okumak](@/guide/reference/refusals.md). Beklenmeyen bir iç hata yakalanır ve ret olarak bildirilir; oturumu sonlandırmaz.

Son açılan veya kaydedilen dosyanın üzerine `save_project`, oturum bu dosyayı açtıktan veya kaydettikten sonra diskteki dosya değiştiyse reddedilir. Örneğin dosyayı ikinci bir CamCraft penceresi, bir `git pull` veya paylaşılan klasördeki bir iş arkadaşınız yazmış olabilir. Hata, dosyanın adını belirtir. Farklı bir yola kaydedin ya da dosyayı değiştirmek için aracı `overwrite: true` ile yeniden çağırın. Pencerede Save aynı durum için bir soru iletişim kutusu gösterir.

Bazı düzenlemeler ret yerine en üst düzeyde bir `warning` alanıyla başarılı olur. Bir **2D Pocket** cep operasyonu için `generate` komutunun kesim yapacağı tam bölgede (alet yarıçapı ve `stock_to_leave` çıkarıldıktan sonra) aletin girebileceği hiçbir konum yoksa `add_operation`, `edit_operation`, `set_tool` ve `set_operation_area` bir `"warning"` içerir; bu, `generate` komutunun bölgeyi aletten dar olduğu gerekçesiyle reddedeceği konusunda uyarır. Buna karşılık, `width`, `stock_to_leave` veya `floor_radius` değerini, alet `width - 2 * stock_to_leave` değerinden geniş kalacak şekilde değiştiren bir **Slot** `edit_operation` düzenlemesi doğrudan reddedilir ve belge değişmeden kalır.

## Güvenlik

Bir agent sizinle aynı kurallara tabidir. `verify`, postu neyin engelleyeceğini bildirir; bir operasyon güncel değilse, bir operasyonun kendi denetimleri güvensiz bir durum bulduysa, simülasyon aletin parçayı istenmeden oyduğunu (gouge) bulursa veya bir makine sınırı aşılırsa `post` nedenlerini belirterek reddeder. Bir agent'ın bu denetimleri atlamasının hiçbir yolu yoktur. Post alınmış bir program yine de her zamanki yöntemle kanıtlanır: malzemede kesime başlamadan önce programı G-code görüntüleyicide gözden geçirin ve makinede deneyin (boş kesim, tek tümce, ilerleme hızı override'ı kısılmış). Bkz. [Post alma](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## İlk kontrol

Önce istemcinin CamCraft sunucu durumunu ve araç listesini inceleyin. Araçları listelemek (`tools/list`) model isteği veya ücretli bir sağlayıcı çağrısı gerektirmez. Bir agent istemi kullanırsanız, sağlayıcısı bu konuşmayı faturalandırabilir:

> Yalnızca CamCraft sunucusunu kullan. Araçlarını listele, ardından `list_operation_types` aracını `{}` ile çağır. Kullanılabilir operasyon türlerini bildir. Hiçbir şeyi içe aktarma, düzenleme, oluşturma, kaydetme veya post etme.

Başarı, yalnızca modelin bağlandığını söylemesi değil, boş olmayan bir araç listesi ve operasyon türlerini, parametreleri ve varsayılan değerleri içeren bir sonuç demektir. Bağlı modda ayrıca `get_job` çağırın ve dönen bağlamayı açık pencereyle karşılaştırın. Bu işlem salt okunurdur. Headless modda boş ve bağımsız bir iş normaldir. Bu denetimlerin hiçbiri bir işleme programının güvenli olduğunu kanıtlamaz. Denetim başarısız olursa, herhangi bir düzenleme istemeden önce [Bağlantı tanılaması](#connection-diagnostics) bölümünü okuyun.

---

**Değişiklik önerin:** [çeviriyi düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28tr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) veya [İngilizce metni düzeltin](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28tr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=tr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

+++
title = "Ejen AI (MCP)"
description = "Benarkan ejen AI mengendalikan CamCraft: penyediaan, mod jalankan, alat MCP, buat asal dan keselamatan."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

CamCraft menyertakan pelayan [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Ejen AI yang disambungkan kepadanya boleh membina kerja dengan cara yang sama seperti anda di dalam tetingkap: mengimport model, menetapkan bahan kerja, menambah mata alat dan operasi, menjana laluan mata alat pemotong, mengesahkannya, menghasilkan program NC melalui pascapemproses, dan membuat asal apa yang telah dilakukannya. Setiap perubahan yang dibuat oleh ejen menjalankan perintah boleh buat asal yang sama seperti yang digunakan oleh tetingkap, jadi semakan dan sejarah buat asal berkelakuan sama.

## Memulakan pelayan

Pelayan ini ialah sebahagian daripada alat baris perintah:

```
camcraft-cli mcp
```

Ia berkomunikasi menggunakan JSON-RPC 2.0 melalui input dan output piawai, satu mesej setiap baris (pengangkutan stdio MCP), jadi tiada apa-apa yang lain pernah dicetak pada stdout. Anda biasanya tidak menjalankannya secara manual: klien MCP memulakannya sebagai proses anak dan berkomunikasi dengannya.

### Mod jalankan

| Mod | Cara memulakan | Apa yang dikendalikan oleh ejen |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Satu dokumen yang disimpan dalam memori oleh pelayan. Tiada tetingkap. |
| **Tersambung ke aplikasi yang terbuka** | Mulakan aplikasi dengan `camcraft-ui --mcp-port <port>` (atau tetapkan `CAMCRAFT_MCP_PORT`), kemudian klien menjalankan `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokumen dalam tetingkap yang terbuka, secara langsung: anda memerhati ejen bekerja, dan langkah-langkahnya direkodkan dalam sejarah buat asal tetingkap itu. |

Mod tersambung dimatikan melainkan anda memintanya. Aplikasi hanya mendengar pada alamat gelung balik (127.0.0.1), melayan satu klien pada satu masa, dan secara lalai memutuskan sambungan klien yang tidak menghantar baris lengkap selama 300 saat. Sesi `--mcp-port` yang aktif juga memberi laluan selepas 30 minit (atau selepas `--mcp-idle-timeout` apabila itu lebih lama) jika klien lain menunggu untuk bersambung. Klien dalam giliran yang menghantar mesej sebelum penutupan bersih masih dikira sebagai menunggu, kerana TCP tidak dapat membezakan penutupan bersih daripada separuh-tutup sebelah tulis (write-side half-close) yang menunggu jawapan. Port `0` memilih port yang bebas.

Tetapkan `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` untuk tempoh melahu yang lebih panjang. `CAMCRAFT_MCP_IDLE_TIMEOUT` membekalkan nilai yang sama; pilihan baris perintah diutamakan. Gunakan bilangan saat bulat bukan negatif yang muat dalam integer tanpa tanda 64-bit. `0` melumpuhkan tamat tempoh melahu, termasuk selepas pengesahan pada pautan UI, dan melumpuhkan pemberian laluan sesi 30 minit. Pemboleh ubah persekitaran yang kosong menggunakan nilai lalai. Nilai yang tidak sah menghentikan permulaan dengan ralat yang menamakannya. Pautan UI masih memerlukan hello yang sah dalam masa lima saat. Had baris, pemilikan oleh satu klien dan penutupan kekal tidak berubah. Tetapkan pilihan ini pada aplikasi, bukan pada jambatan stdio. Jambatan itu tidak menyambung semula secara automatik apabila aplikasi menutup sambungan.

<a id="setting-up-an-mcp-client"></a>

### Menyediakan klien MCP

Gunakan pelayan **stdio setempat** dalam klien anda. Klien memulakan `camcraft-cli`; jangan masukkan alamat TCP aplikasi sebagai URL HTTP atau SSE. Mod tersambung masih menggunakan CLI sebagai jambatan stdio.

Arahan ini telah disemak terhadap kod sumber CamCraft selepas v0.26.0 dan dokumentasi klien yang dipautkan. Menu klien boleh berubah.

#### Cari fail boleh laku yang dipasang

Gunakan laluan penuh, bukan arahan tanpa laluan yang bergantung pada PATH klien. Kekalkan pemasangan yang lengkap, termasuk asetnya.

| OS dan pemasangan | Laluan CLI | Laluan aplikasi untuk mod bersambung |
|---|---|---|
| macOS, aplikasi dipindahkan ke `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Pemasang Windows, folder lalai bagi setiap pengguna | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip mudah alih Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| DEB atau RPM Linux | `/usr/lib/camcraft/camcraft-cli` (juga dibalut oleh `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (juga dibalut oleh `/usr/bin/camcraft`) |
| Tarball Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Pada macOS, lokasi aplikasi yang berbeza mengubah awalan laluan. Pemasang Windows secara lalai memasang untuk pengguna semasa sahaja. Mod **all users** pula mencadangkan `%ProgramFiles%\camcraft`. Kedua-dua folder itu boleh diubah. Gunakan folder sebenar daripada sasaran pintasan. Kembangkan `%LOCALAPPDATA%` atau `%ProgramFiles%` kepada laluan penuh sebelum meletakkannya dalam entri klien; singkatan dalam jadual ini bukan pemboleh ubah klien yang mudah alih. Arkib mudah alih boleh diekstrak di mana-mana sahaja. Bagi AppImage, Flatpak atau Snap, gunakan mekanisme pelancaran pakej tersebut; jangan anggap fail boleh laku dalamannya mempunyai laluan yang sama seperti tarball.

Folder Windows dan Linux memerlukan `assets/posts` dan `assets/machines` di sebelah fail boleh laku. Berkas macOS menyimpannya di bawah `Contents/Resources/assets`. Pautan simbolik ke fail boleh laku yang dipasang disokong sejak v0.25.0. **Salinan** fail binari sahaja bukan satu pemasangan: ia tidak dapat mencari aset tersebut. Jangan alihkannya keluar daripada foldernya.

Contoh di bawah menggunakan laluan macOS. Gantikannya dengan laluan pemasangan anda sebelum digunakan. Dalam JSON, gunakan aksara lepas (escape) untuk garis condong terbalik Windows, contohnya `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. Dalam TOML, rentetan literal seperti `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` tidak memerlukan garis condong terbalik berganda. Jangan letakkan tanda petik shell di dalam nilai arahan JSON atau TOML.

#### Pilih headless atau bersambung

| Klien | Konfigurasi headless | Konfigurasi bersambung |
|---|---|---|
| Claude Code | `claude mcp add` dengan argumen terakhir `mcp`, ditunjukkan di bawah | Arahan yang sama dengan `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Entri yang sama dengan `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Jadual yang sama dengan `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Entri yang sama dengan `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Untuk mod **bersambung**, mulakan aplikasi yang dipasang dahulu. Dalam Terminal macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Pada Linux, petik laluan penuh aplikasi yang dipasang dengan cara yang sama. Dalam Windows PowerShell, gunakan operator panggilan dan laluan sebenar anda, contohnya:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Biarkan aplikasi ini terbuka. Gunakan port yang sama dalam konfigurasi klien. Putuskan sambungan klien lain yang bersambung: aplikasi melayani satu klien pada satu masa. Untuk port `0`, baca port yang dipilih daripada log aplikasi dan gantikan `7777` di bawah. Mod headless tidak memerlukan aplikasi dan tidak berkongsi dokumen atau sejarah buat asal tetingkap yang terbuka. Setiap proses headless memiliki dokumennya sendiri dalam memori. Simpan projek secara jelas jika anda perlu mengekalkan suntingan kemudian selepas proses itu tamat.

#### Claude Code

Jalankan **satu** daripada arahan ini dalam shell anda. Pilihan sebelum `--` ialah milik Claude Code; arahan dan argumen selepasnya ialah milik CamCraft. Skop pengguna menyimpan entri dalam `~/.claude.json`, merentas semua projek.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Bersambung:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Pada Windows, gunakan arahan yang sama dengan laluan fail boleh laku Windows yang dipetik. Jangan letakkan `&` di hadapan laluan itu: Claude Code, bukan PowerShell, yang melancarkannya. Untuk menukar mod, buang entri lama dengan `claude mcp remove --scope user camcraft`, kemudian tambah bentuk yang satu lagi. Mulakan sesi Claude Code baharu. Gunakan `claude mcp get camcraft` atau `/mcp` untuk memeriksa status sambungan dan kebenaran alat. Lihat [rujukan MCP Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Buka **Settings > Developer > Edit Config**. Gabungkan entri `camcraft` ke dalam objek `mcpServers` yang sedia ada; kekalkan pelayan anda yang lain.

| OS | Fail konfigurasi |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Headless:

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

Bersambung, selepas memulakan pendengar aplikasi:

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

Simpan, keluar sepenuhnya daripada Claude Desktop, kemudian bukanya semula. Periksa **Connectors** untuk alat CamCraft. CamCraft sendiri tidak memerlukan pembalut Node.js atau `npx`. Lihat [panduan persediaan pelayan tempatan](https://modelcontextprotocol.io/docs/develop/connect-local-servers) yang rasmi.

#### Codex

Gabungkan **satu** jadual ke dalam `~/.codex/config.toml` (atau konfigurasi di bawah `CODEX_HOME` tersuai anda). Jangan isytiharkan jadual yang sama dua kali. `.codex/config.toml` milik projek yang dipercayai juga boleh menyimpan entri ini.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Bersambung:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Mulakan sesi Codex baharu. `codex mcp list` menunjukkan pelayan yang didaftarkan; gunakan `/mcp` dalam klien terminal untuk memeriksa alat yang tersedia. Lihat [rujukan MCP Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Gunakan `.cursor/mcp.json` dalam projek, atau `~/.cursor/mcp.json` untuk semua projek pada komputer ini. Gabungkan pelayan ke dalam objek yang sedia ada. Ini ialah tetapan editor/CLI tempatan, bukan persediaan Cloud Agent yang dihoskan.

Headless:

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

Bersambung:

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

Simpan fail. Periksa pelayan dalam tetapan MCP Cursor, dayakannya dan sambungkannya semula jika perlu. Kekalkan kelulusan alat didayakan semasa pemeriksaan pertama. Lihat [rujukan MCP Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnostik sambungan

| Gejala | Pemeriksaan dan tindakan |
|---|---|
| Fail boleh laku tidak ditemui, `ENOENT`, atau proses gagal dimulakan | Periksa laluan penuh daripada persekitaran klien. Kekalkan ruang di dalam satu rentetan arahan. Gunakan `camcraft-cli.exe` pada Windows. PATH terminal boleh berbeza daripada PATH klien desktop. |
| `no posts folder found` atau `no machines folder found` | Pulihkan pakej yang lengkap. Gunakan fail boleh laku yang dipasang atau pautan simbolik, bukan binari yang disalin. Hakikat bahawa senarai alat berjaya diperoleh belum cukup untuk membuktikan bahawa aset pascapemproses wujud. |
| `camcraft-cli: mcp --connect ...` melaporkan sambungan ditolak | Mulakan aplikasi dengan `--mcp-port 7777` dahulu. Padankan port. Jangan konfigurasikan HTTP/SSE. |
| Klien bersambung menunggu atau terputus | Putuskan sambungan klien yang satu lagi. Sambung semula selepas tamat masa melahu selama lima minit. Periksa log aplikasi dan log MCP klien. |
| Tiada alat selepas suntingan konfigurasi | Periksa sintaks JSON/TOML, mulakan semula atau sambungkan semula klien, dan periksa status pelayan serta kebenarannya. |
| Sesuatu alat menolak laluan fail | Baca sebab yang dinyatakan. Gunakan laluan mutlak pada komputer yang menjalankan pelayan. Periksa akses dan sekatan alat tersebut. `open_project` dan `new_document` dalam mod langsung enggan menggantikan dokumen yang terbuka; gunakan File > Open atau File > New dalam aplikasi. Jangan longgarkan penolakan supaya ujian lulus. |

## Apa yang boleh dilakukan oleh ejen

Aliran biasa ialah `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Balasan pelayan kepada mesej pertama klien menyatakan perkara yang sama, dan `get_job` mengembalikan seluruh dokumen pada bila-bila masa. Senarai alat semasa yang berautoriti ialah apa sahaja yang dikembalikan oleh panggilan `tools/list` klien; kumpulan di bawah ialah alat dalam `main` semasa.

| Bidang | Alat |
|---|---|
| Dokumen dan sejarah | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Bantuan | `list_tips` |
| Model, kumpulan model dan geometri kongsi | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profil DXF dan SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Teks ukiran | `insert_text` |
| Operasi pantas (bentuk mengikut dimensi) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Teks fon garis bentuk (bentuk tertutup) | `insert_outline_text` |
| Persediaan dan ofset kerja | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Lekapan dan pemegangan benda kerja | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Mata alat dan pemegang alat | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Bahan dan data pemotongan | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Helaian persediaan kerja | `export_setup_sheet_pdf` |
| Kerja simulasi | `export_sim_job` |
| Jasad dan nombor mata alat | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Komponen dan pemasangan mata alat | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operasi | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Folder corak | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Corak lubang daripada nombor (tanpa model) | `add_hole_pattern` |
| Penyarangan kepingan (susun atur tanpa keadaan) | `nest_sheet` |
| Satu lubang yang dipilih, dimasukkan ke dalam atau dikeluarkan daripada senarai lubang | `add_picked_hole`, `remove_picked_hole` |
| Satah condong (3+2) bagi operasi planar daripada satu muka rata yang dipilih | `set_tilt_from_face` |
| Memilih geometri | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Jana, sahkan, pascaproses | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Pemeriksaan nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Import pengukuran kuar | `import_probe_results` |

Alat tab dokumen hanya berfungsi dalam tetingkap langsung yang bersambung. `list_documents` mengembalikan ID yang stabil dan mengenal pasti tab yang aktif. `activate_document` dan `close_document` enggan bertindak semasa pascapemprosesan sedang berjalan atau sedang berhenti. Alat MCP yang lain menyasarkan tab aktif; pertukaran tab GUI tidak dimaklumkan kepada ejen. Kerja yang ditangguhkan menunggu sehingga tabnya aktif semula.

Geometri kongsi ialah senarai pilihan bernama yang akan boleh dikongsi oleh operasi; operasi belum boleh dipautkan kepadanya lagi. `create_shared_geometry` menerima `picks` (ID `list_features` pada model bahagian atau profil DXF; ulangan yang sama tepat digugurkan) dan label pilihan, serta memberikan geometri itu kunci `GeometryN` yang stabil. Alat menamakan semula dan memadam menerima kunci atau label. Menamakan semula mengekalkan kunci dan pilihan; memadam tidak menyentuh mana-mana model, dan buat asal mengembalikan pilihannya. Setiap perubahan ialah satu langkah buat asal, dan pilihan yang tidak sah, label yang kosong atau sudah digunakan, atau nama yang tidak diketahui akan ditolak dengan mesej yang menamakannya, tanpa sebarang perubahan. `list_shared_geometries` adalah baca sahaja. Geometri kongsi disimpan dalam fail projek; projek yang mengandunginya tidak boleh dibuka oleh binaan yang lebih lama.

`list_tips` mengembalikan petua Bantuan sebagai data. Ia baca sahaja dan tidak mengubah dokumen mahupun sejarah buat asal. Empat petua yang sama terdapat dalam **Help > Tips** di tetingkap, dan halaman mula boleh menunjukkan satu petua di bawah tindakan biasa. Petua halaman mula disembunyikan semasa penjanaan, import, kerja AI atau prapengiraan bahan kerja sedang berjalan. **Don't show again** disimpan dalam keutamaan bagi setiap pengguna, dan **Help > Tips** kekal tersedia serta boleh memulihkan petua halaman mula. **Show me** membuka halaman panduan bagi sesuatu petua.

`finish_setup_guide` membuat persediaan baharu dalam satu panggilan. `builtin` atau `path` yang bersifat pilihan memberikan persediaan itu mesinnya sendiri, dan `post` yang bersifat pilihan (nama pascapemproses terbina dalam daripada `list_posts`) memberikannya pascapemprosesnya sendiri; jika `post` ditinggalkan, persediaan itu mengikut pascapemproses dokumen. Panggilan yang menetapkan pascapemproses akan meminta pengesahan dahulu, seperti mana-mana perubahan pascapemproses.

`list_operation_types` mengembalikan parameter bagi setiap jenis operasi, jenis data dan nilai lalainya; `list_tool_catalog` dan `list_holder_library` mengembalikan mata alat dan pemegang alat terbina dalam yang boleh ditambah oleh ejen. `list_tool_catalog` menerima penapis: `kind` (contohnya `"drill"`), julat `min_diameter` / `max_diameter` dalam mm, `query` (teks dalam nama) dan `compact: true` untuk baris pendek. Keseluruhan katalog terlalu panjang untuk had balasan panel sembang AI.

`import_model` menjawab dengan `source`, iaitu `path` dan `sha256` bagi fail yang dipautkan kepada model, pada import pertama dan pada kemas kini. Ia menerima fail SolidCraft `.sc` dan `.solidcraft`. Kemas kini juga memberikan `changes`, menjadikan operasi model itu lapuk, dan tidak menjana atau melakukan pascapemprosesan. `set_model_link` tergolong dalam set alat teras yang dihantar oleh panel AI Chat kepada model tempatan.

`turn_part` memusingkan bahagian-bahagian dalam sesuatu persediaan seperti yang dilakukan oleh baris pusingan pada halaman Setups. `deg` ialah tiga sudut mengelilingi X, Y dan Z: bahagian dipusingkan **ke** sudut tersebut daripada keadaan asal dimodelkan, atau, dengan `by: true`, **sebanyak** sudut tersebut daripada kedudukannya sekarang. `pivot` mengekalkan titik bahagian yang berada pada titik asal WCS (`wcs_origin`, nilai lalai) atau mengekalkan pusat sempadan bahagian-bahagian itu pada tempatnya (`part_centre`). `setup` menamakan persediaan; tanpanya, persediaan yang aktif digunakan. Satu panggilan ialah satu langkah buat asal. Panggilan ditolak, dengan mesej yang menyebut nama perkara yang salah, bagi persediaan yang tidak dikenali, `deg` yang bukan tiga nombor, pivot yang lain, persediaan tanpa bahagian, dan pusingan yang tidak mengubah apa-apa.

`add_operation` dan `edit_operation` menerima `rest.source` dengan mana-mana satu daripada dua perkataan yang disenaraikan oleh `list_operation_types`, iaitu `entered_tool` atau `previous_operations`. Kunci yang tiada dalam kumpulan rest, seperti `rest.previous_tool`, masih ditolak dengan mesej yang menyebut namanya.

Bagi operasi `Drill`, `top_z` ialah satah R bagi kitaran penggerudian (tempat pergerakan pantas berhenti dan pergerakan pada kadar suapan bermula, bukan mulut lubang). `Drill` yang baharu menetapkan `top_z` secara lalai pada 2 mm di atas bahagian atas model (atau 2 mm di atas bahagian atas bahan kerja untuk `add_hole_pattern`). Jika `top_z` ditetapkan pada bahagian atas lubang, operasi masih dijana dan dipascaproses, dengan nota `R plane on hole top:`.

Bagi operasi `Contour`, `add_operation` dan `edit_operation` menerima `finish` pilihan (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, nilai lalai `0.25`, `1`, `0`) dan `finish_feed` (mm/min positif). Menghantar `"finish": {}` mengaktifkan urutan itu dengan nilai lalainya, `"finish": null` membuangnya, `"finish_feed": null` mengosongkan nilai ganti kadar suapan supaya laluan kemasan akhir dan laluan ulangan pada kedalaman yang sama mewarisi `feed`, dan meninggalkan mana-mana kunci itu mengekalkan nilai semasanya.

`add_accessory` menerima `preset` untuk rahang lembut, iaitu satu daripada sembilan saiz standard (lihat [Kaedah memegang benda kerja](@/guide/set-up/workholding.md)). `add_accessory` dan `set_accessory` menerima `bolt_centres`, `screw` dan `material` untuk rahang lembut; `null` mengosongkan tetapan pusat bolt atau tetapan skru. Pratetapan yang tidak dikenali, `preset` pada jenis aksesori lain dan bahan yang tidak dikenali ditolak dengan mesej yang menyebut namanya.

### Rujukan alat dan gesaan model tempatan

`camcraft-cli mcp reference` mencetak jadual Markdown bagi setiap alat, dengan argumennya dan huraian penuhnya. Ia membaca jadual yang sama seperti `tools/list`, jadi ia tidak pernah lapuk. `camcraft-cli mcp prompt` mencetak gesaan padat untuk model tempatan (contohnya melalui Ollama, LM Studio atau `llama-server`): peraturan kerja, kemudian satu baris bagi setiap alat. Pratetapan Local Prompt-JSON pada panel AI Chat menghantar peraturan yang sama.

### Penjajaran dan titik asal

`align_part_cylinder` menerima `pick` dinding silinder daripada `list_features`. Pilih `target: "x"`, `"y"` atau `"z"` (lalai Z). `flip` pilihan menterbalikkan arah paksi; `angle_deg` memusingkan bahagian yang telah dijajarkan mengelilingi paksi itu. Ini mengubah penjajaran bahagian, bukan WCS.

`place_setup_origin` mengekalkan putaran WCS. Tetapkan `source` kepada `model_box` atau `stock_box`, dengan `point: "corner"` atau `"centre"`. Gunakan `source: "vertex"` dengan `pick` bucu untuk meletakkannya pada sesuatu ciri. Kedua-dua alat menerima `setup` yang dinamakan; jika ditinggalkan, persediaan yang aktif digunakan. Setiap perubahan ialah satu langkah buat asal.

### Pilihan pascapemproses

`get_post_options {}` membaca pilihan dokumen. Berikan `setup` untuk membaca pilihan yang telah diselesaikan bagi persediaan yang dinamakan serta keadaan `follows_document`. `set_post_options` menggunakan sasaran eksplisit yang sama: tanpa `setup`, dokumen diubah, walaupun persediaan lain sedang aktif. Medan yang ditinggalkan mengekalkan nilai semasanya.

Contohnya, `set_post_options {"setup":"Finish","per_op":true}` memberikan Finish pilihannya sendiri. `set_post_options {"setup":"Finish","follow":true}` mengembalikannya supaya mengikut dokumen. Jangan gabungkan `follow: true` dengan medan pilihan. Pilihan tersebut termasuk `skip_stops`, `per_op`, `threading` (`g32` atau `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` dan `explain`. Baca `tools/list` untuk nilai yang diterima.

`detect_holes` melaporkan lubang yang tidak diciptanya dalam medan `skipped`: baca medan itu sebelum anda menganggap bahawa setiap lubang telah menjadi operasi. Operasi menggerek yang ditolak tidak digantikan secara senyap dengan operasi gerudi. Dengan `model`, setiap lubang mempunyai `floor`: `through`, `confirmed`, atau `unresolved` (jalan keluar ke ruang kosong, bukan permukaan dasar).

### Simulasi NC luaran

`simulate_gcode` tersedia melalui MCP tanpa antara muka (headless) menerusi stdio tempatan. Berikan fail biasa UTF-8 tempatan yang dipercayai di bawah direktori kerja pelayan. Semakan laluan fail ialah konvensyen untuk input yang dipercayai. Entri direktori boleh berubah antara semakan dengan pembukaan fail. Fail dihadkan kepada 16 MiB dan belanjawan penghurai sebanyak 100,000 pergerakan. Kitaran tetap dikira mengikut anggaran pengembangannya sebelum dijalankan. Hantar `path` dan `initial_position_mm` yang sebenar sebagai `[X, Y, Z]` dalam sistem koordinat kerja yang digunakan oleh pergerakan pertama. Gunakan `tool_map` untuk mengikat nombor mata alat atur cara kepada mata alat dokumen, contohnya `{"7":"EM-0400-2FL"}`. Nombor T yang lain menggunakan nombor mata alat dokumen. Berikan `setup` untuk memilih persediaan yang dinamakan atau tinggalkannya untuk menggunakan persediaan yang aktif. `dialect` secara lalai ialah `rs274`. Lihat `tools/list` untuk dialek kod G ISO pengisaran yang disokong. PICOMAX Klartext berada di luar skop alat ini.

Respons itu merangkumi bilangan seksyen dan pergerakan, stok bahan kerja yang disampel, dan sisihan apabila persediaan mempunyai sasaran. Penemuan membawa nombor baris sumber apabila tersedia. Masalah dan nota bagi seluruh atur cara menerangkan semakan yang tiada baris sumber atau yang tidak dapat dibuat. Lekapan dinilai berdasarkan jejaring tertutupnya, seperti dalam `verify`, jadi mata alat boleh melalui celah pada ragum. Lekapan tanpa jejaring tertutup dinilai berdasarkan kotak sempadannya. Laporan itu tidak mengubah dokumen mahupun operasi dokumen itu yang telah dijana.

### Skrip pascapemproses

`list_posts {}` menyenaraikan pascapemproses terbina dalam dan fail `.cps` pengguna. Setiap baris memberikan jenis mesin yang disokong, unit atur cara, sambungan fail dan pilihan yang diisytiharkan. `select_post {"post":"Haas"}` memilih pascapemproses dokumen dalam satu langkah buat asal. Berikan laluan `.cps` untuk skrip tersuai atau `null` untuk lalai.

`preview_post` menjalankan skrip dan mengembalikan teks atur cara tanpa menulis fail. Berikan `source` atau `path`, dan `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Tinggalkan `sample` untuk menggunakan operasi dokumen dan mesin yang dipasang padanya. Berikan `machine` untuk sampel sahaja. Ralat skrip mengembalikan `ok: false` dan baris ralat, dikira bermula dari satu. `findings` memberikan amaran dalam bentuk penemuan `verify`.

Apabila pintu semakan atur cara (program gate) atau amaran menolak `post` atau `preview_post`, jawapan mengekalkan teksnya dan menambah kandungan berstruktur: `reason` (teks yang sama) dan `findings`, dalam bentuk penemuan `verify`. `post` yang ditulis menyenaraikan amarannya sendiri dalam `findings`.

`save_post_script {"file":"my-post","source":"..."}` menyimpan di bawah `CAMCRAFT_POSTS`, atau di bawah `camcraft/posts` dalam folder data pengguna. Berikan nama fail biasa. Gunakan `"overwrite": true` untuk menggantikan fail yang sedia ada. Aplikasi yang sedang berjalan bertanya sebelum menyimpan atau memilih pascapemproses. Mulakan pelayan tanpa antara muka (`camcraft-cli mcp`) dengan `--allow-post-save` untuk membolehkan penyimpanan.

`get_readback {}` menjalankan pascapemproses yang dipasang pada dokumen tanpa menulis fail. Ia boleh memeriksa satu atur cara daripada pascapemproses Heidenhain Klartext terbina dalam dalam kerangka yang disokong. Laporan nasihat itu memberikan `verdict`, `blocks_post`, `findings` dan bilangan penemuan yang ditinggalkan (`more`). Setiap penemuan memberikan peraturan, tahap keterukan, baris atur cara atau `null`, dan mesej. Bagi output yang tidak disokong, keputusannya ialah `not-checked` dan laporan itu memberikan sebabnya. Jika pascapemproses menolak atur cara itu, alat tersebut mengembalikan penolakan itu. Respons `post` merangkumi laporan `readback` untuk atur cara yang ditulisnya, termasuk apabila penggantian pascapemproses digunakan.

<a id="agie-nominal-inspection"></a>

### Pemeriksaan nominal Agie

Pasang templat Classic 2S pada persediaan yang aktif. Letakkan DXF di atas kotak rujukan 10 mm dan tetapkan titik asal Z benda kerja di bahagian atasnya. Gunakan `list_features` untuk mengenal pasti rantaian tertutup. Hantar ID rantaian itu, nama lukisan, nama operasi, mata alat dawai 0.25 mm dan pusat lubang 3 mm kepada `create_agie_inspection`. Koordinat mula ialah XY dunia dalam milimeter. Operasi itu tidak mempunyai set tetapan penjana untuk pemesinan dan boleh disimpan serta dibuka semula.

Panggil `export_agie_inspection` dengan nama operasi yang disimpan dan direktori baharu. Bahagian terakhir nama direktori memberikan nama asas fail DOS dalam huruf besar. Perintah CLI yang setara ialah `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Borang penciptaan versi desktop berada di bawah **Setup → Post → Agie nominal inspection**. Pilih operasi yang disimpan untuk menggunakan **Export Agie inspection setup**.

Import geometri ISO dan kekalkan SBR-nya di sebelah SBL semasa import skrip. Cipta kepingan baharu dan sahkan terdapat sifar langkah kerja. Kepingan asli itu mempunyai panjang dan lebar sifar kerana XY bahan kerja fizikal tidak diketahui. Kontur itu menggunakan datum kerja projek. Z bahan kerja fizikal, dan jarak gerakan paksi yang tiada had mesin dinyatakan, kekal belum disahkan. Kerja itu memilih tetapan lalai pengawal bagi laluan masuk/keluar kontur (lead) yang serenjang. Cara memegang benda kerja, laluan kemasukan dan keluar yang sebenar, serta tetapan hakisan yang berkuat kuasa kekal belum disahkan.

Pada Classic 2S luar talian, pemeriksaan rasmi kerja itu melaporkan teknologi yang tidak ditakrifkan (`Technologie: te definiëren`). Pemeriksaan seluruh kepingan juga melaporkan bahawa dimensinya terlalu kecil (`Dimensions X, Y, Z: Waarde te laag`), kerana kepingan pemeriksaan itu merekodkan sifar untuk panjang dan lebarnya yang tidak diketahui.

### Kerja simulasi

`export_sim_job` menulis kerja simulasi bagi satu persediaan ke `directory` yang baharu atau kosong; `setup` diperlukan apabila projek mempunyai lebih daripada satu persediaan. Ia eksport yang sama seperti [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), yang menyenaraikan fail dan penolakan. Ia tidak mengubah mana-mana dokumen.

### Pustaka mata alat dan jadual mata alat mesin

`import_tool_library` dan `export_tool_library` menerima fail `.camtools` asli serta jadual mata alat `.csv` Tormach PathPilot dan pustaka `.TCM` Hurco WinMax. Hantar `format` pilihan (`"auto"`, `"camtools"`, `"pathpilot"` atau `"hurco"`) dan `units` (`"mm"` atau `"inch"`, secara lalai mengikut unit dokumen untuk jadual pengawal). Eksport Hurco `.TCM` menolak mata alat yang pemegang mata alatnya tidak menyatakan panjang tolok (profil yang dilukis, jasad yang diimport, tindanan komponen): eksport mata alat sedemikian ke `.camtools`. Lihat [Mata alat dan pustaka mata alat](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) untuk pemetaan medan dan penolakan.

### Komponen dan pemasangan mata alat

Mata alat boleh indeks boleh dibina daripada komponen: pemegang mata alat atau penyesuai, jasad pemotong dengan dudukan sisipan, dan sisipan. `list_tool_components` menyenaraikan komponen terbina dalam, pustaka komponen anda dan komponen dalam dokumen. Dengan `compatible_with`, ia hanya mengekalkan komponen yang sepadan dengan sesuatu komponen yang diberikan, contohnya jasad pemotong yang menerima sesuatu sisipan. `set_tool_assembly` menyusun komponen dokumen pada mata alat, dan diameter mata alat, jejari selekoh serta jasad pemegang mata alat ditentukan oleh susunan itu. `get_tool_assembly` membaca semula susunan itu. `upsert_tool_component` menyunting komponen yang dikongsi, dan setiap mata alat yang dibina daripadanya berubah dalam langkah buat asal yang sama. `set_tool_component_mesh` memberikan jasad kepada komponen daripada fail STEP, STL atau OBJ; jasad itu ditempatkan mengikut rangka pemasangannya, dengan cara yang sama seperti jasad pengumpar atau jasad mesin larik ditempatkan. `edit_user_holder` menyunting pemegang mata alat mengikut bentuknya (tirus, pengapit, lubang gerek, panjang tolok, muncung dan diameter terbesar), seperti yang dilakukan oleh borang pemegang, dalam satu langkah buat asal. `sync_tool_component` membawa salinan pustaka sesuatu komponen ke dalam dokumen. `save_library_component` dan `delete_library_component` mengubah fail pustaka komponen anda. Kedua-duanya ialah suntingan fail dan tidak boleh dibuat asal. Komponen terbina dalam ialah baca sahaja.

### Penjanaan latar belakang dan pembatalan

Dalam mod **Headless** (`camcraft-cli mcp`), `generate` berjalan pada utas pekerja di latar belakang (satu operasi pada satu masa mengikut urutan atur cara bagi `generate {}` tanpa nama, dengan melangkau operasi yang sudah terkini atau yang telah dibuang sebelum gilirannya). Mod bersambung (`--connect`) kekal segerak.

Operasi yang ditolak tidak menghentikan `generate` tanpa nama: setiap operasi yang berikutnya tetap dijana, dan setiap penjanaan ialah satu langkah sebenar yang boleh dibuat asal, seperti dalam aplikasi. Panggilan itu kemudian menjawab dengan ralat yang menamakan setiap operasi yang ditolak, satu baris setiap satu mengikut urutan atur cara, dan satu baris terakhir `generated: A, B` dengan operasi yang berjaya dijananya. `generate` yang dinamakan menjana semula operasi yang dinamakannya, tanpa mengira keadaannya. `cam.generate()` dalam skrip berfungsi dengan cara yang sama. Untuk membina semula setiap operasi, sama ada terkini atau tidak, lihat [Jana semula semua](@/guide/automate/mcp-regenerate-all.md).

Semasa pekerja `generate` dalam mod headless sedang berjalan:

- Panggilan lain dijawab serta-merta pada utas sesi, jadi balasan JSON-RPC boleh tiba tidak mengikut urutan permintaan (dipadankan melalui `id`).
- `get_job` membaca dokumen semasa secara langsung dengan serta-merta dan melaporkan status semasa operasi (`"never"` atau `"stale"`) sehingga pekerja selesai dan memasukkan laluan alat ke dalam dokumen (`"ok"`).
- `save_project` menjawab serta-merta dan menulis dokumen sebagaimana keadaannya sekarang tanpa laluan alat yang belum dimasukkan (peraturan biasa baca sahaja dan `overwrite` untuk fail lapuk masih terpakai).
- `generate` yang kedua ditolak semasa pekerja sedang aktif, termasuk semasa pekerja yang telah dibatalkan masih dalam proses berhenti (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` dan `new_document` ditolak semasa pekerja sedang berjalan (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Menyunting atau membuat asal operasi sasaran semasa pekerjanya sedang berjalan dibenarkan, tetapi apabila pekerja itu selesai, CamCraft menyemak bahawa operasi dan laluan alat dalam cache masih sepadan dengan apa yang telah disediakan; jika ia telah berubah, hasilnya dibuang dan `generate` menjawab dengan ralat (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Memadamkan operasi sasaran semasa pekerjanya sedang berjalan (`delete_operation`, `undo` terhadap penambahannya, atau penukaran nama) menghentikan penjanaan. Panggilan yang membuangnya dijawab dahulu. Kemudian `generate` menjawab serta-merta dengan ralat (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), dengan satu baris `not generated: A, B` bagi operasi dalam giliran yang ditinggalkannya. Pekerja dibatalkan seperti di bawah dan membebaskan slotnya apabila ia sampai ke titik pembatalan yang seterusnya.
- Menghantar pemberitahuan JSON-RPC `notifications/cancelled` dengan `{ "requestId": <id> }` membatalkan `generate` headless yang sepadan: operasi yang masih dalam giliran dikosongkan, tiada respons dihantar untuk pemberitahuan itu atau untuk id permintaan yang dibatalkan, dan sebarang hasil yang masih dalam proses dibuang tanpa menyentuh dokumen atau sejarah buat asal. Penjana yang menyokong pembatalan memeriksanya secara kerjasama untuk berhenti awal dan membebaskan slot pekerja: tangga 3D Pocket dan gelang kontur pada aras Z tetap pada setiap aras Z, keluarga raster (Parallel, Scallop, Blend dan Swarf) pada garisan seterusnya, loft Morph pada aras seterusnya, laluan Pencil dan Corner pada tepi atau larian seterusnya, pemeriksaan batang dan pemegang mata alat oleh pengesah pada setiap ketinggian pemotongan, serta sempadan permulaan dan post-rest bagi sesuatu kerja penjanaan. Penjana yang dibatalkan tidak mengembalikan sebarang laluan alat. Laluan lain menyelesaikan langkah semasanya sebelum melepaskan slot, jadi `generate` yang kedua boleh ditolak buat seketika. Apabila EOF diterima pada input standard, pelayan menunggu pekerja aktif yang tidak dibatalkan selesai dan menulis balasannya sebelum keluar.

### Penyarangan kepingan

`nest_sheet` menyusun bahagian 2D pada kepingan berbentuk segi empat tepat dan menjawab dengan susun atur itu sebagai cadangan tanpa keadaan: penempatan bagi setiap kepingan, bilangan dan kadar penggunaan, serta bahagian yang tidak ditempatkan berserta sebab daripada penyelesai. Setiap penempatan menyatakan `tx`, `ty`, `angle_deg` dan `mirrored`. Gunakannya mengikut urutan ini: cerminkan X (`x` kepada `-x`) apabila `mirrored` ditetapkan, kemudian pusingkan lawan arah jam di sekeliling titik asal koordinat bahagian sebanyak `angle_deg`, kemudian alihkan sebanyak `tx` dan `ty`. Bagi bahagian yang dicerminkan pada 90 atau 270 darjah, urutan yang berbeza memberikan kedudukan yang berbeza.

## Contoh sesi

Setiap panggilan ialah `tools/call`; jawapan di bawah telah dipendekkan.

1. `import_model { "path": "bracket.step" }` - model ditambahkan ke dalam dokumen.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - bahan kerja untuk persediaan aktif. Kotak atau silinder mengekalkan tempat bahan kerja kotak atau silinder bagi persediaan itu (contohnya selepas `fit_stock`); berikan `origin` ([x, y, z], mm) untuk menempatkannya. Persediaan yang belum mempunyai bahan kerja, atau yang mempunyai bahan kerja daripada model, bermula di titik asal. Bahan kerja daripada model terletak pada modelnya dan menolak `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - mata alat dimasukkan ke dalam dokumen.
4. `list_operation_types {}`, kemudian `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operasi yang diisi dengan nilai lalai bagi jenisnya. Ia belum dijana lagi.
5. `generate {}` - laluan alat untuk setiap operasi yang tidak terkini.
6. `verify {}` - penemuan bagi setiap operasi dan pintu kawalan pascapemproses pada peringkat atur cara; `"ok"` adalah benar hanya apabila hasil pascapemproses akan ditulis.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - nama fail yang ditulis, atau sebab penolakan.
8. `undo {}` - membatalkan perubahan terakhir jika hasilnya bukan seperti yang anda kehendaki.

## Panel AI Chat

Tetingkap mempunyai anak tetingkap dok untuk berbual dengan model AI tanpa meninggalkan aplikasi. Buka melalui **View > Panels > AI Chat**; ia dibuka di sebelah Properties. Ia memanggil alat MCP yang sama seperti ejen luar, jadi setiap suntingan ialah perintah yang boleh dibuat asal dengan pemeriksaan yang sama.

Apa yang ditawarkan oleh anak tetingkap ini:

- **Provider** dan **Model**. Pembekalnya ialah Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON dan Local Q&A (Read-Only). **Choose model** menyenaraikan model pembekal. Baris di bawahnya menyatakan tempat pembekal dijalankan dan apa yang boleh dilakukan oleh model itu.
- **Offline only** menolak sebarang pratetap awan sebelum apa-apa dihantar.
- **Attach selection** menghantar pilihan semasa anda bersama prom. Ia dimatikan sehingga anda menandakannya. **Attach screenshot** dilumpuhkan: anak tetingkap menyatakan bahawa tangkapan skrin port pandang tidak tersedia.
- Kotak **Prompt** dengan **Send** dan **Cancel**. Setiap alat yang dipanggil oleh model dipaparkan sebagai kad dengan statusnya.
- Model yang mempunyai alat menjalankan kebanyakannya secara terus, tetapi bertanya dahulu bagi alat yang menjalankan pascapemproses, memadamkan sesuatu (setiap alat `delete_`), menggantikan dokumen, membaca atau menulis fail (sebarang panggilan dengan `path` atau `output`), atau mengubah mesin, pascapemproses, trunnion, kerja kepingan, mod bahagian dalam pengumpar atau penarafan kaedah memegang benda kerja. Contoh: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** dan **load_machine**. Model tempatan tanpa alat, dan **Local Prompt-JSON**, bertanya sebelum setiap alat yang mengubah dokumen. **Local Q&A (Read-Only)** tidak menjalankan sebarang alat dan memaparkan sepanduk. Gesaan memaparkan **Confirmation required**, alat itu dan argumennya, dengan **Allow** dan **Deny**. Deny memberitahu model bahawa pengguna telah menolak.
- **Undo Turn** mengembalikan semua perubahan bagi satu giliran sembang dengan satu klik. Ia dilumpuhkan, dan menolak, sebaik sahaja anda telah membuat suntingan kemudian secara manual.

Anak tetingkap desktop natif bersambung dengan pembekal awan dan Ollama tempatan. Kunci diambil daripada pemboleh ubah persekitaran dahulu, atau daripada rantai kunci OS melalui **Set API key...** dalam panel. Semua pratetap panel tempatan menggunakan Ollama, dan panel tidak mempunyai medan titik akhir. Lihat [Gunakan AI dengan CamCraft](@/guide/automate/ai.md) untuk penyediaan pembekal, klien luar, had semasa dan empat tugasan CAM dengan contoh penyelesaian.

## Buat asal dan buat semula

Setiap alat yang mengubah dokumen ialah satu langkah buat asal, dan `undo` / `redo` menelusuri sejarah yang sama seperti Ctrl+Z / Ctrl+Y. Dalam mod bersambung, itu ialah sejarah tetingkap yang dibuka, jadi anda boleh membuat asal langkah ejen secara manual, dan ejen boleh membuat asal langkah anda.

## Penolakan

Alat yang tidak dapat melakukan apa yang diminta menjawab dengan ralat yang menamakan alat itu dan sebabnya, contohnya `edit_operation: ...`, dan dokumen tidak berubah. Argumen yang tidak dikenali oleh alat itu ditolak dan bukannya diabaikan, jadi kesilapan menaip tidak sekali-kali dibaca sebagai "done" (selesai). Sebab yang sama seperti yang diberikan oleh tetingkap turut terpakai: lihat [Membaca penolakan](@/guide/reference/refusals.md). Kerosakan dalaman yang tidak dijangka ditangkap dan dilaporkan sebagai penolakan; ia tidak menamatkan sesi.

`save_project` ke atas fail yang terakhir dibuka atau disimpan ditolak apabila fail pada cakera itu telah berubah selepas sesi membuka atau menyimpannya. Contohnya, tetingkap CamCraft kedua, `git pull` atau rakan sekerja dalam folder kongsi telah menulisnya. Ralat itu menamakan fail tersebut. Simpan ke laluan yang berlainan, atau panggil alat itu sekali lagi dengan `overwrite: true` untuk menggantikan fail. Dalam tetingkap, Save memaparkan gesaan bagi kes yang sama.

Sesetengah suntingan berjaya dengan medan `warning` pada peringkat teratas, bukannya ditolak. Bagi **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` dan `set_operation_area` menyertakan `"warning"` apabila mata alat tidak mempunyai sebarang kedudukan di dalam kawasan tepat bagi pemotongan yang akan dibuat oleh `generate` (selepas menolak jejari mata alat dan `stock_to_leave`), sebagai amaran bahawa `generate` akan menolaknya kerana kawasan itu lebih sempit daripada mata alat. Sebaliknya, `edit_operation` bagi **Slot** yang mengubah `width`, `stock_to_leave` atau `floor_radius` sehingga mata alat lebih lebar daripada `width - 2 * stock_to_leave` akan ditolak terus dan dokumen tidak berubah.

## Keselamatan

Ejen tertakluk pada peraturan yang sama seperti anda. `verify` melaporkan perkara yang akan menghalang pascapemprosesan, dan `post` menolak dengan menyatakan sebabnya apabila sesuatu operasi sudah lapuk, semakan operasi itu sendiri menemui sesuatu yang tidak selamat, simulasi menemui pemotongan yang termasuk ke dalam bahagian, atau had mesin dilampaui. Tiada cara bagi ejen untuk melangkau semakan ini. Atur cara yang telah dipascaproses masih perlu dibuktikan dengan cara biasa: periksanya dalam pemapar G-code, dan buktikannya pada mesin (pemotongan udara, blok tunggal, override kadar suapan diturunkan) sebelum memotong bahan. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Semakan pertama

Periksa dahulu status pelayan CamCraft dan senarai alat pada klien. Penyenaraian alat (`tools/list`) tidak memerlukan permintaan kepada model atau panggilan berbayar kepada penyedia. Jika anda menggunakan prom ejen, penyedia ejen itu boleh mengenakan bayaran untuk perbualan tersebut:

> Gunakan pelayan CamCraft sahaja. Senaraikan alatnya, kemudian panggil `list_operation_types` dengan `{}`. Laporkan jenis operasi yang tersedia. Jangan import, sunting, jana, simpan atau pascaproses apa-apa.

Kejayaan bermaksud senarai alat yang tidak kosong dan hasil yang mengandungi jenis operasi, parameter dan nilai lalai, bukan sekadar model mengatakan bahawa ia telah bersambung. Dalam mod bersambung, panggil juga `get_job` dan bandingkan persediaannya dengan tetingkap yang terbuka. Panggilan ini baca sahaja. Dalam mod tanpa antara muka (headless), kerja bebas yang kosong adalah perkara biasa. Kedua-dua semakan ini tidak membuktikan bahawa sesuatu atur cara pemesinan adalah selamat. Jika semakan gagal, baca [Diagnostik sambungan](#connection-diagnostics) sebelum meminta sebarang suntingan.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

+++
title = "Agen AI (MCP)"
description = "Biarkan agen AI mengendalikan CamCraft: penyiapan, mode jalan, alat, undo, dan keamanan."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

CamCraft menyertakan server [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Agen AI yang terhubung ke server ini dapat menyusun job dengan cara yang sama seperti Anda di jendela aplikasi: mengimpor model, mengatur benda kerja, menambahkan pahat dan operasi, membuat lintasan pahat, memverifikasinya, melakukan post program NC, dan membatalkan apa yang telah dilakukannya. Setiap perubahan yang dibuat agen menjalankan perintah yang dapat di-undo yang sama dengan yang dipakai jendela aplikasi, sehingga pemeriksaan dan riwayat undo berperilaku identik.

## Menjalankan server

Server ini merupakan bagian dari alat baris perintah:

```
camcraft-cli mcp
```

Server ini berkomunikasi dengan JSON-RPC 2.0 melalui input dan output standar, satu pesan per baris (transport stdio MCP), sehingga tidak ada hal lain yang pernah dicetak ke stdout. Biasanya Anda tidak menjalankannya secara manual: klien MCP memulainya sebagai proses anak dan berkomunikasi dengannya.

### Mode jalan

| Mode | Cara memulai | Yang dikendalikan agen |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Satu dokumen yang disimpan di memori oleh server. Tanpa jendela. |
| **Terhubung ke aplikasi yang terbuka** | Jalankan aplikasi dengan `camcraft-ui --mcp-port <port>` (atau atur `CAMCRAFT_MCP_PORT`), lalu klien menjalankan `camcraft-cli mcp --connect 127.0.0.1:<port>` | Dokumen di jendela yang terbuka, secara langsung: Anda melihat agen bekerja, dan langkah-langkahnya masuk ke riwayat undo jendela tersebut. |

Mode terhubung nonaktif kecuali Anda memintanya. Aplikasi hanya mendengarkan pada alamat loopback (127.0.0.1), melayani satu klien setiap kali, dan secara default memutus klien yang tidak mengirim satu baris lengkap selama 300 detik. Sesi `--mcp-port` yang aktif juga dilepaskan setelah 30 menit (atau setelah `--mcp-idle-timeout` jika nilai itu lebih lama) apabila klien lain menunggu untuk terhubung. Klien dalam antrean yang sudah mengirim pesan sebelum penutupan bersih tetap dihitung sebagai menunggu, karena TCP tidak dapat membedakan penutupan bersih dari penutupan separuh pada sisi tulis (write-side half-close) yang menunggu jawaban. Port `0` memilih port yang bebas.

Atur `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` untuk batas waktu menganggur yang lebih panjang. `CAMCRAFT_MCP_IDLE_TIMEOUT` memberikan nilai yang sama; opsi tersebut yang diutamakan. Gunakan detik berupa bilangan bulat non-negatif yang muat dalam integer tak bertanda 64-bit. `0` menonaktifkan kedaluwarsa karena menganggur, termasuk setelah autentikasi pada koneksi UI, dan menonaktifkan pelepasan sesi setelah 30 menit. Variabel lingkungan yang kosong memakai nilai default. Nilai yang tidak valid menghentikan proses awal dengan galat yang disebutkan namanya. Koneksi UI tetap mewajibkan hello yang valid dalam lima detik. Batas baris, kepemilikan oleh satu klien, dan proses shutdown tidak berubah. Atur opsi ini pada aplikasi, bukan pada jembatan stdio. Jembatan tidak menyambung ulang secara otomatis ketika aplikasi menutup koneksi.

<a id="setting-up-an-mcp-client"></a>

### Menyiapkan klien MCP

Gunakan server **stdio lokal** di klien Anda. Klien menjalankan `camcraft-cli`; jangan masukkan alamat TCP aplikasi sebagai URL HTTP atau SSE. Mode terhubung tetap memakai CLI sebagai jembatan stdio.

Petunjuk ini telah diperiksa terhadap kode sumber CamCraft setelah v0.26.0 dan dokumentasi klien yang ditautkan. Menu klien dapat berubah.

#### Menemukan file eksekusi yang terpasang

Gunakan path lengkap, bukan perintah tanpa path yang bergantung pada PATH milik klien. Pertahankan instalasi secara utuh, termasuk aset-asetnya.

| OS dan instalasi | Path CLI | Path aplikasi untuk mode tersambung |
|---|---|---|
| macOS, aplikasi dipindahkan ke `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Penginstal Windows, folder bawaan per pengguna | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Zip portabel Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| DEB atau RPM Linux | `/usr/lib/camcraft/camcraft-cli` (juga dibungkus oleh `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (juga dibungkus oleh `/usr/bin/camcraft`) |
| Tarball Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Di macOS, lokasi aplikasi yang berbeda mengubah awalan path. Penginstal Windows secara bawaan menginstal per pengguna. Mode **all users** miliknya mengusulkan `%ProgramFiles%\camcraft` sebagai gantinya. Kedua folder tersebut dapat diubah. Gunakan folder sebenarnya dari target pintasan. Jabarkan `%LOCALAPPDATA%` atau `%ProgramFiles%` menjadi path lengkap sebelum memasukkannya ke entri klien; singkatan dalam tabel ini bukan variabel klien yang portabel. Arsip portabel dapat diekstrak di mana saja. Untuk AppImage, Flatpak, atau Snap, gunakan mekanisme peluncuran paket tersebut; jangan menganggap file eksekusi internalnya memiliki path yang sama dengan tarball.

Folder Windows dan Linux memerlukan `assets/posts` dan `assets/machines` di samping file eksekusi. Bundel macOS menyimpannya di bawah `Contents/Resources/assets`. Tautan simbolik ke file eksekusi yang terinstal didukung sejak v0.25.0. **Salinan** file biner saja bukanlah instalasi: salinan itu tidak dapat menemukan aset-aset tersebut. Jangan memindahkannya keluar dari foldernya.

Contoh di bawah ini menggunakan path macOS. Ganti dengan path instalasi Anda sebelum digunakan. Dalam JSON, beri escape pada garis miring terbalik Windows, misalnya `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. Dalam TOML, string literal seperti `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` tidak memerlukan garis miring terbalik ganda. Jangan menaruh tanda kutip shell di dalam nilai perintah JSON atau TOML.

#### Pilih headless atau tersambung

| Klien | Konfigurasi headless | Konfigurasi tersambung |
|---|---|---|
| Claude Code | `claude mcp add` dengan argumen terakhir `mcp`, ditampilkan di bawah | Perintah yang sama dengan `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Entri yang sama dengan `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Tabel yang sama dengan `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Entri yang sama dengan `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Untuk mode **tersambung**, jalankan dahulu aplikasi yang terinstal. Di Terminal macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Di Linux, apit path lengkap aplikasi yang terinstal dengan tanda kutip dengan cara yang sama. Di Windows PowerShell, gunakan operator panggil (call operator) dan path Anda yang sebenarnya, misalnya:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Biarkan aplikasi ini tetap terbuka. Gunakan port yang sama dalam konfigurasi klien. Putuskan klien tersambung lainnya: aplikasi hanya melayani satu klien pada satu waktu. Untuk port `0`, baca port yang dipilih dari log aplikasi dan gantikan `7777` di bawah. Mode headless tidak memerlukan aplikasi dan tidak berbagi dokumen atau riwayat undo milik jendela yang terbuka. Setiap proses headless memiliki dokumennya sendiri di memori. Simpan proyek secara eksplisit jika Anda perlu mempertahankan hasil edit berikutnya setelah proses tersebut berakhir.

#### Claude Code

Jalankan **satu** dari perintah berikut di shell Anda. Opsi sebelum `--` adalah milik Claude Code; perintah dan argumen setelahnya adalah milik CamCraft. Cakupan pengguna (user scope) menyimpan entri di `~/.claude.json`, berlaku untuk semua proyek.

Headless:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Tersambung:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Di Windows, gunakan perintah yang sama dengan path file eksekusi Windows yang diapit tanda kutip. Jangan awali path tersebut dengan `&`: Claude Code, bukan PowerShell, yang menjalankannya. Untuk beralih mode, hapus entri lama dengan `claude mcp remove --scope user camcraft`, lalu tambahkan bentuk yang lain. Mulai sesi Claude Code baru. Gunakan `claude mcp get camcraft` atau `/mcp` untuk memeriksa status koneksi dan izin alat. Lihat [referensi MCP Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Buka **Settings > Developer > Edit Config**. Gabungkan entri `camcraft` ke dalam objek `mcpServers` yang sudah ada; pertahankan server Anda yang lain.

| OS | Berkas konfigurasi |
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

Tersambung, setelah menjalankan listener aplikasi:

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

Simpan, keluar sepenuhnya dari Claude Desktop, lalu buka kembali. Periksa **Connectors** untuk melihat alat CamCraft. CamCraft sendiri tidak memerlukan pembungkus Node.js atau `npx`. Lihat [panduan penyiapan server lokal](https://modelcontextprotocol.io/docs/develop/connect-local-servers) yang resmi.

#### Codex

Gabungkan **satu** tabel ke dalam `~/.codex/config.toml` (atau konfigurasi di bawah `CODEX_HOME` kustom Anda). Jangan mendeklarasikan tabel yang sama dua kali. Berkas `.codex/config.toml` milik proyek tepercaya juga dapat memuat entri ini.

Headless:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Tersambung:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Mulai sesi Codex baru. `codex mcp list` menampilkan server yang terdaftar; gunakan `/mcp` di klien terminal untuk memeriksa alat yang tersedia. Lihat [referensi MCP Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Gunakan `.cursor/mcp.json` di dalam proyek, atau `~/.cursor/mcp.json` untuk semua proyek di komputer ini. Gabungkan server ke dalam objek yang sudah ada. Ini adalah pengaturan editor/CLI lokal, bukan penyiapan Cloud Agent yang di-hosting.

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

Tersambung:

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

Simpan berkas. Periksa server di pengaturan MCP Cursor, aktifkan, dan sambungkan ulang jika perlu. Biarkan persetujuan alat tetap aktif selama pemeriksaan pertama. Lihat [referensi MCP Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnostik koneksi

| Gejala | Pemeriksaan dan tindakan |
|---|---|
| File eksekusi tidak ditemukan, `ENOENT`, atau proses gagal dimulai | Periksa path lengkap dari lingkungan klien. Pertahankan spasi di dalam satu string perintah. Gunakan `camcraft-cli.exe` di Windows. PATH di terminal dapat berbeda dari PATH klien desktop. |
| `no posts folder found` atau `no machines folder found` | Pulihkan paket secara lengkap. Gunakan file eksekusi yang terinstal atau tautan simbolik, bukan file biner salinan. Daftar alat yang berhasil ditampilkan saja tidak membuktikan bahwa aset post tersedia. |
| `camcraft-cli: mcp --connect ...` melaporkan koneksi ditolak | Jalankan dahulu aplikasi dengan `--mcp-port 7777`. Samakan portnya. Jangan mengonfigurasi HTTP/SSE. |
| Klien tersambung menunggu atau terputus | Putuskan klien yang lain. Sambungkan ulang setelah batas waktu diam lima menit. Periksa log aplikasi dan log MCP klien. |
| Tidak ada alat setelah konfigurasi diedit | Periksa sintaks JSON/TOML, mulai ulang atau sambungkan ulang klien, lalu periksa status server dan izinnya. |
| Sebuah alat menolak path berkas | Baca alasan yang disebutkan. Gunakan path absolut di komputer yang menjalankan server. Periksa hak akses dan pembatasan pada alat tersebut. `open_project` dan `new_document` dalam mode langsung (live) menolak mengganti dokumen yang terbuka; gunakan File > Open atau File > New di aplikasi. Jangan melonggarkan penolakan agar suatu pengujian lolos. |

## Apa yang dapat dilakukan agen

Alur yang biasa adalah `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Balasan server terhadap pesan pertama klien menyatakan hal yang sama, dan `get_job` mengembalikan seluruh dokumen kapan saja. Daftar alat yang terkini dan menjadi acuan adalah apa pun yang dikembalikan oleh panggilan `tools/list` dari klien; kelompok di bawah ini adalah alat yang ada di `main` saat ini.

| Area | Alat |
|---|---|
| Dokumen dan riwayat | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Bantuan | `list_tips` |
| Model, grup model, dan geometri bersama | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profil DXF dan SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Teks gravir | `insert_text` |
| Operasi cepat (bentuk berdasarkan dimensi) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Teks font outline (bentuk tertutup) | `insert_outline_text` |
| Setting benda kerja dan titik nol kerja | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Fixture dan pencekaman benda kerja | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Pahat dan pemegang pahat | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Bahan dan parameter pemotongan | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Lembar setting benda kerja | `export_setup_sheet_pdf` |
| Job simulasi | `export_sim_job` |
| Bodi dan nomor pahat | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Komponen dan rakitan pahat | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Operasi | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Folder pola | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Pola lubang dari angka (tanpa model) | `add_hole_pattern` |
| Nesting lembaran (tata letak tanpa status) | `nest_sheet` |
| Memasukkan atau mengeluarkan satu lubang terpilih dari daftar lubang | `add_picked_hole`, `remove_picked_hole` |
| Bidang miring (3+2) pada operasi planar dari satu muka datar yang dipilih | `set_tilt_from_face` |
| Pemilihan geometri | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Buat lintasan, verifikasi, post | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Inspeksi nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Impor hasil pengukuran probe | `import_probe_results` |

Alat tab dokumen hanya bekerja pada jendela langsung (live) yang tersambung. `list_documents` mengembalikan ID yang stabil dan menunjukkan tab yang aktif. `activate_document` dan `close_document` menolak selama post sedang berjalan atau sedang dihentikan. Alat MCP lainnya bekerja pada tab aktif; perpindahan tab di GUI tidak diberitahukan kepada agen. Pekerjaan yang ditangguhkan menunggu sampai tabnya aktif kembali.

Geometri bersama adalah daftar pilihan bernama yang nantinya dapat dipakai bersama oleh operasi; saat ini operasi belum dapat ditautkan ke geometri tersebut. `create_shared_geometry` menerima `picks` (ID `list_features` pada model komponen atau profil DXF; pengulangan yang sama persis dibuang) dan label opsional, serta memberi geometri tersebut kunci `GeometryN` yang stabil. Alat ganti nama dan alat hapus menerima kunci atau label. Ganti nama mempertahankan kunci dan pilihan; hapus tidak mengubah model apa pun, dan undo mengembalikan pilihannya. Setiap perubahan merupakan satu langkah undo, dan pilihan yang salah, label yang kosong atau sudah dipakai, atau nama yang tidak dikenal akan ditolak dengan pesan yang menyebutkan namanya, tanpa perubahan apa pun. `list_shared_geometries` hanya membaca. Geometri bersama disimpan di berkas proyek; proyek yang memuatnya tidak dapat dibuka oleh build yang lebih lama.

`list_tips` mengembalikan tips Help sebagai data. Alat ini hanya membaca dan tidak mengubah dokumen maupun riwayat undo. Empat tips yang sama ada di **Help > Tips** di jendela, dan halaman awal dapat menampilkan satu tips di bawah tindakan biasa. Tips di halaman awal disembunyikan selama pembuatan lintasan, impor, pekerjaan AI, atau prakalkulasi benda kerja sedang berjalan. **Don't show again** disimpan dalam preferensi per pengguna, dan **Help > Tips** tetap tersedia serta dapat memulihkan tips di halaman awal. **Show me** membuka halaman panduan untuk suatu tips.

`finish_setup_guide` membuat setting benda kerja baru dalam satu panggilan. `builtin` atau `path` yang opsional memberi setting benda kerja tersebut mesinnya sendiri, dan `post` yang opsional (nama post bawaan dari `list_posts`) memberinya post processor sendiri; jika `post` tidak diisi, post milik dokumen yang diikuti. Panggilan yang menetapkan post akan meminta persetujuan dahulu, sama seperti setiap perubahan post.

`list_operation_types` mengembalikan parameter setiap jenis operasi beserta tipe dan nilai bawaannya; `list_tool_catalog` dan `list_holder_library` mengembalikan pahat dan pemegang pahat bawaan yang dapat ditambahkan agen. `list_tool_catalog` menerima filter: `kind` (misalnya `"drill"`), rentang `min_diameter` / `max_diameter` dalam mm, `query` (teks dalam nama), dan `compact: true` untuk baris ringkas. Seluruh katalog terlalu panjang untuk batas balasan panel obrolan AI.

`import_model` menjawab dengan `source`, yaitu `path` dan `sha256` dari berkas yang ditautkan ke model, pada impor pertama maupun pada pembaruan. Alat ini menerima berkas SolidCraft `.sc` dan `.solidcraft`. Pembaruan juga memberikan `changes`, membuat operasi pada model tersebut menjadi usang, dan tidak membuat lintasan atau menjalankan post. `set_model_link` termasuk dalam set alat inti yang dikirim panel AI Chat ke model lokal.

`turn_part` memutar komponen pada suatu setting benda kerja seperti yang dilakukan baris putar di halaman Setups. `deg` adalah tiga sudut terhadap X, Y, dan Z: komponen diputar **ke** sudut tersebut dari posisi sebagaimana dimodelkan, atau, dengan `by: true`, diputar **sebesar** sudut tersebut dari posisinya sekarang. `pivot` mempertahankan titik komponen yang berada pada titik nol WCS (`wcs_origin`, default) atau mempertahankan pusat batas komponen tetap di tempatnya (`part_centre`). `setup` menyebutkan nama setting benda kerja; tanpanya, setting benda kerja yang aktif dipakai. Satu pemanggilan adalah satu langkah urungkan. Pemanggilan ditolak, dengan pesan yang menyebut namanya, untuk setting benda kerja yang tidak dikenal, `deg` yang bukan tiga angka, pivot lain, setting benda kerja tanpa komponen, dan putaran yang tidak mengubah apa pun.

`add_operation` dan `edit_operation` menerima `rest.source` dengan salah satu dari dua kata yang dicantumkan `list_operation_types`, yaitu `entered_tool` atau `previous_operations`. Kunci yang tidak dimiliki grup rest, misalnya `rest.previous_tool`, tetap ditolak dengan pesan yang menyebut namanya.

Untuk operasi `Drill`, `top_z` adalah bidang R dari siklus pengeboran (tempat gerakan cepat berhenti dan gerakan dengan kecepatan pemakanan dimulai, bukan mulut lubang). `Drill` baru secara default mengatur `top_z` ke 2 mm di atas bagian atas model (atau 2 mm di atas bagian atas benda kerja untuk `add_hole_pattern`). Jika `top_z` diatur pada bagian atas lubang, operasi tetap di-generate dan di-post, dengan catatan `R plane on hole top:`.

Untuk operasi `Contour`, `add_operation` dan `edit_operation` menerima `finish` opsional (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, default `0.25`, `1`, `0`) dan `finish_feed` (mm/min positif). Memberikan `"finish": {}` mengaktifkan urutan tersebut dengan nilai defaultnya, `"finish": null` menghapusnya, `"finish_feed": null` menghapus penggantian kecepatan pemakanan sehingga lintasan finishing dan penyayatan akhir ulang (spring pass) mewarisi `feed`, dan tidak menyertakan salah satu kunci akan mempertahankan nilainya saat ini.

`add_accessory` menerima `preset` untuk rahang lunak, yaitu salah satu dari sembilan ukuran standar yang tersedia (lihat [Pencekaman benda kerja](@/guide/set-up/workholding.md)). `add_accessory` dan `set_accessory` menerima `bolt_centres`, `screw`, dan `material` untuk rahang lunak; `null` menghapus nilai pusat baut atau menghapus sekrupnya. Preset yang tidak dikenal, `preset` pada jenis aksesori lain, dan bahan yang tidak dikenal ditolak dengan pesan yang menyebut namanya.

### Referensi alat dan prompt model lokal

`camcraft-cli mcp reference` mencetak tabel Markdown berisi setiap alat, beserta argumen dan deskripsi lengkapnya. Perintah ini membaca tabel yang sama dengan `tools/list`, sehingga isinya tidak pernah usang. `camcraft-cli mcp prompt` mencetak prompt ringkas untuk model lokal (misalnya melalui Ollama, LM Studio, atau `llama-server`): aturan kerja, lalu satu baris per alat. Preset Local Prompt-JSON pada panel AI Chat mengirim aturan yang sama.

### Penyelarasan dan titik nol

`align_part_cylinder` menerima `pick` dinding silinder dari `list_features`. Pilih `target: "x"`, `"y"`, atau `"z"` (default Z). `flip` opsional membalik arah sumbu; `angle_deg` memutar komponen yang sudah diselaraskan terhadap sumbu tersebut. Ini mengubah penyelarasan komponen, bukan WCS.

`place_setup_origin` mempertahankan rotasi WCS. Atur `source` ke `model_box` atau `stock_box`, dengan `point: "corner"` atau `"centre"`. Gunakan `source: "vertex"` dengan `pick` berupa verteks untuk menempatkannya pada fitur. Kedua alat menerima `setup` bernama; jika tidak disertakan, setting benda kerja yang aktif dipakai. Setiap perubahan adalah satu langkah urungkan.

### Opsi post

`get_post_options {}` membaca opsi dokumen. Berikan `setup` untuk membaca opsi hasil akhir dari suatu setting benda kerja bernama beserta status `follows_document`. `set_post_options` memakai target eksplisit yang sama: tanpa `setup`, yang diubah adalah dokumen, meskipun setting benda kerja lain sedang aktif. Bidang yang tidak disertakan mempertahankan nilainya saat ini.

Misalnya, `set_post_options {"setup":"Finish","per_op":true}` memberi Finish opsinya sendiri. `set_post_options {"setup":"Finish","follow":true}` mengembalikannya agar mengikuti dokumen. Jangan gabungkan `follow: true` dengan bidang opsi. Opsinya mencakup `skip_stops`, `per_op`, `threading` (`g32` atau `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups`, dan `explain`. Baca `tools/list` untuk nilai yang diterima.

`detect_holes` melaporkan lubang yang tidak dibuatnya di bidang `skipped`: baca bidang itu sebelum Anda menganggap bahwa setiap lubang sudah menjadi operasi. Operasi boring (Bore) yang ditolak tidak diam-diam diganti dengan operasi mengebor (Drill). Dengan `model`, setiap lubang memiliki `floor`: `through`, `confirmed`, atau `unresolved` (jalan keluar ke ruang kosong, bukan dasar lubang).

### Simulasi NC eksternal

`simulate_gcode` tersedia melalui MCP headless lewat stdio lokal. Berikan berkas biasa UTF-8 lokal yang tepercaya di bawah direktori kerja server. Pemeriksaan jalur berkas hanyalah konvensi untuk masukan tepercaya. Entri direktori dapat berubah di antara saat pemeriksaan dan saat pembukaan. Berkas dibatasi hingga 16 MiB dan anggaran parser 100,000 (seratus ribu) gerakan. Siklus tetap (canned cycle) dihitung menurut perkiraan hasil penguraiannya sebelum dijalankan. Berikan `path` dan `initial_position_mm` yang sebenarnya sebagai `[X, Y, Z]` dalam kerangka koordinat benda kerja dari gerakan pertama. Gunakan `tool_map` untuk menghubungkan nomor pahat program dengan pahat dokumen, misalnya `{"7":"EM-0400-2FL"}`. Nomor T lainnya memakai nomor pahat dokumen. Berikan `setup` untuk memilih setting benda kerja bernama, atau jangan sertakan untuk memakai setting benda kerja yang aktif. `dialect` secara default adalah `rs274`. Lihat `tools/list` untuk dialek G-code ISO frais yang didukung. PICOMAX Klartext berada di luar cakupan alat ini.

Respons mencakup jumlah bagian dan jumlah gerakan, benda kerja hasil sampling, serta deviasi jika setting benda kerja memiliki target. Temuan menyertakan nomor baris sumber jika tersedia. Masalah dan catatan yang berlaku untuk seluruh program menjelaskan pemeriksaan yang tidak memiliki baris sumber atau tidak dapat dilakukan. Fixture dinilai berdasarkan mesh tertutupnya, seperti pada `verify`, sehingga pahat dapat melewati celah pada ragum. Fixture tanpa mesh tertutup dinilai berdasarkan kotak batasnya. Laporan ini tidak mengubah dokumen maupun operasi yang sudah di-generate.

### Skrip post

`list_posts {}` mencantumkan post bawaan dan berkas `.cps` milik pengguna. Setiap baris memberikan jenis mesin yang didukung, satuan program, ekstensi berkas, dan opsi yang dideklarasikan. `select_post {"post":"Haas"}` memilih post dokumen dalam satu langkah urungkan. Berikan jalur `.cps` untuk skrip kustom atau `null` untuk default.

`preview_post` menjalankan skrip dan mengembalikan teks program tanpa menulis berkas. Berikan `source` atau `path`, dan `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Jangan sertakan `sample` untuk memakai operasi dokumen beserta mesin yang terpasang padanya. Berikan `machine` hanya untuk sampel. Kesalahan skrip mengembalikan `ok: false` dan baris kesalahan, dihitung mulai dari satu. `findings` memberikan peringatan dalam bentuk temuan dari `verify`.

Ketika gerbang program atau sebuah peringatan menolak `post` atau `preview_post`, jawaban tetap memuat teksnya dan menambahkan konten terstruktur: `reason` (teks yang sama) dan `findings`, dalam bentuk temuan dari `verify`. `post` yang berhasil ditulis mencantumkan peringatannya sendiri dalam `findings`.

`save_post_script {"file":"my-post","source":"..."}` menyimpan di bawah `CAMCRAFT_POSTS`, atau di bawah `camcraft/posts` di folder data pengguna. Berikan nama berkas saja. Gunakan `"overwrite": true` untuk menimpa berkas yang sudah ada. Aplikasi yang sedang berjalan meminta persetujuan sebelum menyimpan atau memilih post. Jalankan server headless (`camcraft-cli mcp`) dengan `--allow-post-save` untuk mengaktifkan penyimpanan.

`get_readback {}` menjalankan post yang terpasang pada dokumen tanpa menulis berkas. Alat ini dapat memeriksa satu program dari post Heidenhain Klartext bawaan dalam kerangka koordinat yang didukung. Laporan yang bersifat saran ini memberikan `verdict`, `blocks_post`, `findings`, dan jumlah temuan yang tidak disertakan (`more`). Setiap temuan memberikan aturan, tingkat keparahan, baris program atau `null`, dan pesan. Untuk keluaran yang tidak didukung, vonisnya adalah `not-checked` dan laporan memberikan alasannya. Jika post menolak program, alat ini mengembalikan penolakan tersebut. Respons `post` menyertakan laporan `readback` untuk program yang ditulisnya, termasuk ketika penggantian post dipakai.

<a id="agie-nominal-inspection"></a>

### Inspeksi nominal Agie

Pasang templat Classic 2S pada setting benda kerja yang aktif. Tempatkan DXF di bagian atas kotak referensi 10 mm dan atur titik nol Z kerja di bagian atasnya. Gunakan `list_features` untuk mengidentifikasi rantai tertutup. Berikan ID rantai itu, nama gambar kerja, nama operasi, pahat kawat 0.25 mm, dan pusat lubang 3 mm kepada `create_agie_inspection`. Koordinat awal adalah XY global dalam milimeter. Operasi ini tidak memiliki kondisi pemesinan dan dapat disimpan serta dibuka kembali.

Panggil `export_agie_inspection` dengan nama operasi yang tersimpan dan direktori baru. Bagian terakhir dari nama direktori menjadi nama dasar berkas DOS dalam huruf besar. Padanan CLI-nya adalah `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Formulir pembuatan di aplikasi desktop ada di bawah **Setup → Post → Agie nominal inspection**. Pilih operasi yang tersimpan untuk menggunakan **Export Agie inspection setup**.

Impor geometri ISO dan simpan SBR-nya di samping SBL selama impor skrip. Buat benda baru dan pastikan jumlah langkah kerjanya nol. Benda native tersebut memiliki panjang dan lebar nol karena XY benda kerja fisik tidak diketahui. Kontur memakai titik nol kerja proyek. Z benda kerja fisik dan jarak gerak yang batas mesinnya tidak dinyatakan tetap belum diverifikasi. Pekerjaan ini memilih default lead tegak lurus milik kontroler. Pencekaman, jalur masuk dan keluar yang sebenarnya, serta pengaturan erosi yang berlaku tetap belum diverifikasi.

Pada Classic 2S offline, pemeriksaan formal pekerjaan tersebut melaporkan teknologi yang belum ditentukan (`Technologie: te definiëren`). Pemeriksaan seluruh benda juga melaporkan bahwa Dimensinya terlalu kecil (`Dimensions X, Y, Z: Waarde te laag`), karena benda inspeksi mencatat nol untuk panjang dan lebarnya yang tidak diketahui.

### Job simulasi

`export_sim_job` menulis pekerjaan simulasi (sim job) dari satu setting benda kerja ke `directory` yang baru atau kosong; `setup` diperlukan jika proyek memiliki lebih dari satu setting benda kerja. Ekspornya sama dengan [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), yang mencantumkan berkas-berkas dan penolakannya. Perintah ini tidak mengubah dokumen apa pun.

### Pustaka pahat dan tabel pahat mesin

`import_tool_library` dan `export_tool_library` menerima berkas `.camtools` native serta tabel pahat `.csv` Tormach PathPilot dan pustaka `.TCM` Hurco WinMax. Berikan `format` opsional (`"auto"`, `"camtools"`, `"pathpilot"`, atau `"hurco"`) dan `units` (`"mm"` atau `"inch"`, dengan default satuan dokumen untuk tabel kontroler). Ekspor `.TCM` Hurco menolak pahat yang pemegangnya tidak menyatakan panjang ukur (gauge length) (profil yang digambar, bodi yang diimpor, susunan komponen): ekspor pahat seperti itu ke `.camtools`. Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) untuk pemetaan bidang dan penolakan.

### Komponen dan rakitan pahat

Pahat indexable dapat disusun dari komponen: pemegang pahat atau adaptor, bodi pemotong dengan dudukan sisipan, dan sebuah sisipan (insert). `list_tool_components` mendaftar komponen bawaan, pustaka komponen Anda, dan komponen di dalam dokumen. Dengan `compatible_with`, daftar itu hanya menyisakan komponen yang cocok dengan suatu komponen tertentu, misalnya bodi pemotong yang dapat dipasangi suatu sisipan. `set_tool_assembly` menumpuk komponen dokumen pada sebuah pahat, dan diameter pahat itu, radius sudutnya, serta bodi pemegangnya mengikuti tumpukan itu. `get_tool_assembly` membaca kembali tumpukan tersebut. `upsert_tool_component` mengedit komponen yang dipakai bersama, dan setiap pahat yang disusun darinya berubah dalam satu langkah urungkan yang sama. `set_tool_component_mesh` memberi sebuah komponen bodinya dari file STEP, STL, atau OBJ, yang ditempatkan menurut kerangka pemasangannya, dengan cara yang sama seperti bodi spindel atau bodi mesin bubut. `edit_user_holder` mengedit pemegang pahat menurut bentuknya (tirus, penjepit, lubang, panjang dari garis ukur, hidung, dan diameter terbesar), seperti pada formulir pemegang pahat, dalam satu langkah urungkan. `sync_tool_component` mengambil salinan pustaka dari sebuah komponen ke dalam dokumen. `save_library_component` dan `delete_library_component` mengubah file pustaka komponen Anda. Keduanya merupakan pengeditan file dan tidak dapat diurungkan. Komponen bawaan hanya dapat dibaca.

### Pembuatan di latar belakang dan pembatalan

Dalam mode **Headless** (`camcraft-cli mcp`), `generate` berjalan pada thread pekerja di latar belakang (satu operasi setiap kali sesuai urutan program untuk `generate {}` tanpa nama, dengan melewati operasi yang sudah mutakhir atau yang dihapus sebelum gilirannya). Mode terhubung (`--connect`) tetap sinkron.

Operasi yang ditolak tidak menghentikan `generate` tanpa nama: setiap operasi berikutnya tetap dibuat, dan setiap pembuatan merupakan langkah nyata yang dapat diurungkan, seperti di aplikasi. Panggilan tersebut kemudian menjawab dengan error yang menyebut setiap operasi yang ditolak, masing-masing satu baris sesuai urutan program, serta baris terakhir `generated: A, B` berisi operasi yang berhasil dibuatnya. `generate` dengan nama membuat ulang operasi yang disebutnya, apa pun statusnya. `cam.generate()` dalam skrip bekerja dengan cara yang sama. Untuk membangun ulang setiap operasi, baik yang mutakhir maupun tidak, lihat [Buat ulang semua](@/guide/automate/mcp-regenerate-all.md).

Selama pekerja `generate` headless berjalan:

- Panggilan lain langsung dijawab pada thread sesi, sehingga balasan JSON-RPC dapat tiba tidak sesuai urutan permintaan (dicocokkan berdasarkan `id`).
- `get_job` langsung membaca dokumen aktif dan melaporkan status operasi saat ini (`"never"` atau `"stale"`) sampai pekerja selesai dan menempatkan lintasan (`"ok"`).
- `save_project` langsung menjawab dan menulis dokumen sebagaimana keadaannya saat ini tanpa lintasan pahat yang belum ditempatkan (aturan `overwrite` yang biasa untuk file hanya-baca dan file usang tetap berlaku).
- `generate` kedua ditolak selama ada pekerja yang aktif, termasuk selama pekerja yang dibatalkan masih dalam proses berhenti (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` dan `new_document` ditolak selama ada pekerja yang berjalan (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Mengedit atau mengurungkan operasi target selama pekerjanya berjalan diperbolehkan, tetapi ketika pekerja selesai, CamCraft memeriksa apakah operasi dan lintasan yang tersimpan di cache masih sesuai dengan yang disiapkan; jika sudah berubah, hasilnya dibuang dan `generate` menjawab dengan error (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Menghapus operasi target selama pekerjanya berjalan (`delete_operation`, `undo` atas penambahannya, atau penggantian nama) menghentikan pembuatan tersebut. Panggilan yang menghapusnya dijawab lebih dahulu. Kemudian `generate` langsung menjawab dengan error (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), disertai baris `not generated: A, B` untuk operasi dalam antrean yang ditinggalkannya. Pekerja dibatalkan seperti dijelaskan di bawah dan membebaskan slotnya ketika mencapai titik pembatalan berikutnya.
- Mengirim notifikasi JSON-RPC `notifications/cancelled` dengan `{ "requestId": <id> }` membatalkan `generate` headless yang cocok: operasi yang tersisa dalam antrean dikosongkan, tidak ada respons yang dikirim untuk notifikasi tersebut maupun untuk request id yang dibatalkan, dan hasil apa pun yang sedang diproses dibuang tanpa menyentuh dokumen atau riwayat urungkan. Generator yang mendukung memeriksa pembatalan secara kooperatif agar berhenti lebih awal dan membebaskan slot pekerja: tangga 3D Pocket dan cincin waterline pada setiap level Z, keluarga raster (Parallel, Scallop, Blend, dan Swarf) pada garis berikutnya, loft Morph pada level berikutnya, lintasan Pencil dan Corner pada tepi atau rangkaian berikutnya, pemeriksaan shank dan pemegang pahat oleh verifikator pada setiap ketinggian potong, serta pada batas awal dan batas setelah-rest dari suatu pekerjaan pembuatan. Generator yang dibatalkan tidak mengembalikan lintasan pahat apa pun. Lintasan lainnya menyelesaikan langkahnya saat ini sebelum melepaskan slot, sehingga `generate` kedua dapat ditolak untuk sementara waktu. Saat EOF pada standard input, server menunggu pekerja aktif yang tidak dibatalkan sampai selesai dan menulis balasannya sebelum keluar.

### Nesting lembaran

`nest_sheet` menata komponen 2D pada lembaran persegi panjang dan menjawab dengan tata letak tersebut sebagai usulan tanpa status (stateless): penempatan per lembaran, jumlah dan tingkat pemanfaatan, serta komponen yang tidak ditempatkan beserta alasan dari solver. Setiap penempatan menyatakan `tx`, `ty`, `angle_deg`, dan `mirrored`. Terapkan dalam urutan ini: cerminkan X (`x` menjadi `-x`) bila `mirrored` disetel, lalu putar berlawanan arah jarum jam terhadap titik nol koordinat komponen sebesar `angle_deg`, lalu geser sejauh `tx` dan `ty`. Untuk komponen yang dicerminkan pada 90 atau 270 derajat, urutan yang berbeda menghasilkan posisi yang berbeda.

## Contoh sesi

Setiap panggilan adalah `tools/call`; jawaban di bawah ini dipersingkat.

1. `import_model { "path": "bracket.step" }` - model ditambahkan ke dokumen.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - benda kerja untuk setting benda kerja yang aktif. Kotak atau silinder mempertahankan tempat benda kerja kotak atau silinder milik setting benda kerja tersebut (misalnya setelah `fit_stock`); berikan `origin` ([x, y, z], mm) untuk menempatkannya. Setting benda kerja yang belum memiliki benda kerja, atau yang benda kerjanya berasal dari model, dimulai di titik nol. Benda kerja yang berasal dari model berada pada modelnya dan menolak `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - pahat ditambahkan ke dokumen.
4. `list_operation_types {}`, lalu `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - operasi yang diisi dengan nilai default jenisnya. Lintasan pahat untuk operasi ini belum dibuat.
5. `generate {}` - lintasan pahat untuk setiap operasi yang tidak mutakhir.
6. `verify {}` - temuan per operasi dan gerbang post tingkat program; `"ok"` bernilai true hanya bila hasil post akan ditulis.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - nama file yang ditulis, atau alasan penolakan.
8. `undo {}` - membatalkan perubahan terakhir jika hasilnya tidak seperti yang Anda inginkan.

## Panel AI Chat

Jendela memiliki panel dok untuk berbicara dengan model AI tanpa keluar dari aplikasi. Buka dari **View > Panels > AI Chat**; panel terbuka di samping Properties. Panel ini memanggil alat MCP yang sama seperti agen dari luar, sehingga setiap pengeditan merupakan perintah yang dapat diurungkan dengan pemeriksaan yang sama.

Yang ditawarkan panel ini:

- **Provider** dan **Model**. Penyedianya adalah Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON, dan Local Q&A (Read-Only). **Choose model** mendaftar model milik penyedia. Baris-baris di bawahnya menyatakan di mana penyedia berjalan dan apa yang dapat dilakukan model.
- **Offline only** menolak setiap preset cloud sebelum apa pun dikirim.
- **Attach selection** mengirim pilihan Anda saat ini bersama prompt. Opsi ini nonaktif sampai Anda mencentangnya. **Attach screenshot** dinonaktifkan: panel menyatakan bahwa pengambilan tangkapan layar viewport tidak tersedia.
- Kotak **Prompt** dengan **Send** dan **Cancel**. Setiap alat yang dipanggil model tampil sebagai kartu beserta statusnya.
- Model yang memiliki alat menjalankan sebagian besar alat tersebut secara langsung, tetapi meminta persetujuan lebih dahulu untuk alat yang melakukan post, menghapus sesuatu (setiap alat `delete_`), mengganti dokumen, membaca atau menulis file (setiap panggilan dengan `path` atau `output`), atau mengubah mesin, post, trunnion, pekerjaan lembaran, mode komponen di spindel, atau rating pencekam benda kerja. Contohnya: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library**, dan **load_machine**. Model lokal tanpa alat, dan **Local Prompt-JSON**, meminta persetujuan sebelum setiap alat yang mengubah dokumen. **Local Q&A (Read-Only)** tidak menjalankan alat apa pun dan menampilkan spanduk. Permintaan persetujuan menampilkan **Confirmation required**, alat beserta argumennya, dengan **Allow** dan **Deny**. Deny memberi tahu model bahwa pengguna menolak.
- **Undo Turn** mengembalikan semua perubahan dari satu giliran obrolan dengan satu klik. Tombol ini dinonaktifkan, dan menolak, setelah Anda melakukan pengeditan berikutnya secara manual.

Panel desktop native terhubung ke penyedia cloud dan Ollama lokal. Kunci diambil lebih dahulu dari variabel lingkungan, atau dari keychain OS melalui **Set API key...** di panel. Semua preset panel lokal menggunakan Ollama, dan panel tidak memiliki kolom endpoint. Lihat [Menggunakan AI dengan CamCraft](@/guide/automate/ai.md) untuk penyiapan penyedia, klien eksternal, batasan saat ini, dan empat contoh tugas CAM yang dikerjakan.

## Urungkan dan ulangi

Setiap alat yang mengubah data merupakan satu langkah urungkan, dan `undo` / `redo` menelusuri riwayat yang sama seperti Ctrl+Z / Ctrl+Y. Dalam mode terhubung, itu adalah riwayat jendela yang terbuka, sehingga Anda dapat mengurungkan langkah agen secara manual, dan agen dapat mengurungkan langkah Anda.

## Penolakan

Alat yang tidak dapat melakukan apa yang diminta menjawab dengan error yang menyebut alat tersebut dan alasannya, misalnya `edit_operation: ...`, dan dokumen tidak berubah. Argumen yang tidak dikenal alat ditolak, bukan diabaikan, sehingga salah ketik tidak pernah terbaca sebagai "done" (selesai). Berlaku alasan yang sama seperti yang diberikan jendela: lihat [Membaca penolakan](@/guide/reference/refusals.md). Kesalahan internal yang tidak terduga ditangkap dan dilaporkan sebagai penolakan; hal itu tidak mengakhiri sesi.

`save_project` yang menimpa file yang terakhir dibuka atau disimpan akan ditolak bila file tersebut di disk berubah setelah sesi membuka atau menyimpannya. Misalnya, jendela CamCraft kedua, `git pull`, atau rekan kerja di folder bersama telah menulisnya. Error tersebut menyebut nama file. Simpan ke jalur lain, atau panggil alat itu lagi dengan `overwrite: true` untuk mengganti file. Di jendela, Save menampilkan prompt untuk kasus yang sama.

Sebagian pengeditan berhasil dengan field `warning` di tingkat teratas, bukan ditolak. Untuk **2D Pocket**, `add_operation`, `edit_operation`, `set_tool`, dan `set_operation_area` menyertakan `"warning"` ketika pahat tidak memiliki posisi di dalam daerah persis yang akan dipotong oleh `generate` (setelah dikurangi radius pahat dan `stock_to_leave`), untuk memperingatkan bahwa `generate` akan menolaknya karena lebih sempit daripada pahat. Sebaliknya, `edit_operation` pada **Slot** yang mengubah `width`, `stock_to_leave`, atau `floor_radius` sehingga pahat lebih lebar daripada `width - 2 * stock_to_leave` langsung ditolak dan dokumen tidak berubah.

## Keselamatan

Agen terikat pada aturan yang sama dengan Anda. `verify` melaporkan apa yang akan menghalangi post, dan `post` menolak dengan menyebutkan alasannya ketika sebuah operasi sudah usang, pemeriksaan milik operasi itu menemukan sesuatu yang tidak aman, simulasi menemukan pahat memotong benda kerja di tempat yang tidak semestinya, atau batas mesin terlampaui. Agen tidak dapat melewati pemeriksaan ini dengan cara apa pun. Program hasil post tetap harus dibuktikan dengan cara biasa: periksa di penampil G-code, dan buktikan di mesin (gerak makan tanpa memotong bahan, single block, override kecepatan pemakanan diturunkan) sebelum memotong bahan. Lihat [Posting](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Pemeriksaan pertama

Periksa dahulu status server CamCraft dan daftar alat pada klien. Pengambilan daftar alat (`tools/list`) tidak memerlukan permintaan ke model atau panggilan berbayar ke penyedia. Jika Anda menggunakan prompt agen, penyedianya dapat menagih biaya untuk percakapan tersebut:

> Gunakan hanya server CamCraft. Cantumkan alat-alatnya, lalu panggil `list_operation_types` dengan `{}`. Laporkan jenis operasi yang tersedia. Jangan impor, ubah, hasilkan, simpan, atau post apa pun.

Berhasil berarti ada daftar alat yang tidak kosong dan hasil yang berisi jenis operasi, parameter, dan nilai bawaan, bukan sekadar model yang mengatakan bahwa ia sudah terhubung. Dalam mode terhubung (attached), panggil juga `get_job` dan bandingkan setting benda kerjanya dengan jendela yang terbuka. Ini hanya membaca. Dalam mode headless, pekerjaan independen yang kosong adalah hal normal. Kedua pemeriksaan itu tidak membuktikan bahwa program pemesinan aman. Jika gagal, baca [Diagnostik koneksi](#connection-diagnostics) sebelum meminta pengeditan apa pun.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

+++
title = "Gunakan AI dengan CamCraft"
description = "Sediakan AI Chat atau ejen MCP luaran, buat kerja CAM, buat asal suntingan dan sahkan pascapemprosesan."
weight = 3
aliases = ["guide/ai/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Gunakan **AI Chat** untuk model di dalam aplikasi, atau sambungkan ejen MCP luaran ke tetingkap yang terbuka. Kedua-duanya menggunakan perintah dokumen dan semakan keselamatan. Jawapan AI ialah satu cadangan. Periksa kad alatnya, geometri dan laluan mata alat pemotong (toolpath) sebelum anda menerima sesuatu atur cara.

## Sediakan panel dalam aplikasi

Gunakan aplikasi desktop asli. Buka **View > Panels > AI Chat**. Pilih **Provider**, pilih model daripada **Choose model** atau taipkan namanya dalam **Model**, dan taip dalam **Prompt**. Pilih **Send** untuk memulakan satu giliran. **Cancel** menghentikan kerja selanjutnya; selepas itu, periksa kad alat yang telah selesai.

### Penyedia awan

Kunci API ialah rahsia yang membolehkan CamCraft menggunakan akaun penyedia anda. Rahsiakannya, seperti kata laluan. Jangan letakkannya dalam prompt sembang atau fail projek. Penggunaan awan boleh dikenakan bayaran, berasingan daripada langganan sembang.

Pilih **Provider** awan, kemudian pilih **Set API key...**. Tampal kunci itu ke dalam medan kata laluan dan pilih **Save key** (atau **Cancel key entry** untuk menutup tanpa menyimpan). CamCraft menyimpan kunci itu dalam keychain OS. Medan itu dikosongkan selepas simpan, batal atau pertukaran penyedia. CamCraft tidak pernah memaparkan kunci yang disimpan. Untuk menggantikannya, gunakan **Set API key...** sekali lagi.

Status dipaparkan apabila anda memilih penyedia. **Ready (key from keychain)** atau **Ready (key from environment; overrides the keychain)** bermaksud CamCraft menemui kunci. Ia tidak membuktikan bahawa kunci itu berfungsi atau akaun itu mempunyai kredit. **No key - Set API key...** bermaksud anda mesti menambah kunci. **Test** kekal dinyahdayakan sehingga CamCraft menemui kunci. Pilih **Test** untuk menyemak capaian dengan permintaan kecil kepada model yang dipilih. CamCraft membuang ruang kosong di sekeliling teks **Model**. **Model** yang kosong menggunakan model lalai penyedia dan memaparkan ID itu sebagai petunjuk medan. Hasilnya menamakan model yang telah diuji. Jika anda menyunting **Model** selepas ujian, status memaparkan `Model changed. Click Test to test this model.`. Buka **API key help** dalam panel untuk pautan kunci, pengebilan dan had perbelanjaan penyedia. Ujian yang gagal menunjukkan punca (contohnya kunci yang ditolak, model yang tidak diketahui, pengebilan, had kadar atau rangkaian), model dan hos, perkara yang perlu dicuba, serta teks ralat daripada penyedia. Kunci itu tidak pernah dipaparkan. Log aplikasi menerima teks yang sama, jadi anda boleh menambahkannya pada laporan pepijat. Penyedia boleh mengenakan bayaran untuk permintaan ini. Nyahtanda **Offline only** dalam **Settings > AI** sebelum ujian awan. **Remove** memadamkan entri keychain sahaja. Ia tidak membatalkan kunci di pihak penyedia atau membuang pemboleh ubah persekitaran.

#### Dapatkan kunci Anthropic

1. Log masuk ke [konsol Anthropic](https://platform.claude.com/settings/keys), kemudian buka **Settings > API keys**.
2. Pilih **Create key**. Namakannya, contohnya, **CamCraft on my Mac**. Ini membantu anda membatalkan kunci ini sahaja kelak. Jika konsol bertanya **Where does your code run?**, pilih **Somewhere else - Use an API key**. Pilihan lain tidak memberikan kunci.
3. Salin kunci itu dengan segera. Ia bermula dengan `sk-ant-`, dan konsol memaparkannya sekali sahaja.
4. Tampalkannya ke dalam **Set API key...** dalam CamCraft dan simpan.
5. Rahsiakannya. Padamkannya pada halaman kunci API yang sama untuk membatalkannya.
6. Semak [pengebilan](https://platform.claude.com/settings/billing) dan [had perbelanjaan](https://platform.claude.com/settings/spend-limits) sebelum digunakan. Permintaan awan menggunakan kredit.

Lihat [arahan kunci API](https://platform.claude.com/docs/en/get-api-key) daripada Anthropic.

#### Dapatkan kunci OpenAI

1. Log masuk ke [halaman kunci API OpenAI](https://platform.openai.com/api-keys).
2. Cipta kunci rahsia. Namakannya, contohnya, **CamCraft on my Mac**.
3. Salinnya dengan segera. Simpan rahsia itu apabila halaman memaparkannya.
4. Tampalkannya ke dalam **Set API key...** dalam CamCraft dan simpan.
5. Rahsiakannya. Padamkannya pada halaman kunci API yang sama untuk membatalkannya.
6. Semak [pengebilan API](https://platform.openai.com/settings/organization/billing/overview) dan [had](https://platform.openai.com/settings/organization/limits) sebelum digunakan. Langganan ChatGPT tidak membekalkan kredit API.

#### Dapatkan kunci Gemini

Langganan aplikasi Gemini tidak termasuk kunci API. Cipta kunci itu dalam Google AI Studio dengan akaun Google anda.

1. Log masuk ke [Google AI Studio](https://aistudio.google.com/api-keys).
2. Cipta kunci API untuk projek Google Cloud anda. Berikan nama yang mengenal pasti komputer ini.
3. Salin kunci itu dan rahsiakannya.
4. Tampalkannya ke dalam **Set API key...** dalam CamCraft dan simpan.
5. Padam kunci itu pada halaman kunci API yang sama untuk membatalkannya.
6. Baca [pengebilan Gemini API](https://ai.google.dev/gemini-api/docs/billing). Semak pengebilan dan kuota projek sebelum digunakan.

#### Kunci persekitaran dan pemilihan model

| Pilihan penyedia | Kelayakan | Model lalai | Penyediaan |
|---|---|---|---|
| Anthropic (Awan) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Pilih pratetap ini untuk menggunakan model lalai, atau pilih atau taip ID model Claude yang lain dalam **Model**. |
| OpenAI (model ChatGPT) | OPENAI_API_KEY | `gpt-6.2-sol` | Menggunakan Responses API. Model yang hanya menyokong Chat Completions tidak boleh digunakan. |
| Gemini (Awan) | GEMINI_API_KEY | `gemini-4-hydrogen` | Pilih pratetap ini untuk menggunakan model lalai, atau pilih atau taip ID model Google Gemini yang lain. |

Nyahtanda **Offline only** dalam **Settings > AI** untuk menggunakan penyedia awan. Hantar permintaan baca sahaja: “Baca kerja semasa dan beritahu saya persediaan (setup) yang mana aktif. Jangan ubah apa-apa.” Semak bahawa persediaan yang dikembalikan sepadan dengan Browser.

Aplikasi ini membaca pemboleh ubah persekitaran yang tidak kosong dahulu, kemudian keychain OS. Kunci persekitaran mengatasi kunci yang disimpan, termasuk kunci gantian yang anda simpan. Buang pemboleh ubah itu daripada persekitaran pelancaran aplikasi untuk menggunakan kunci yang disimpan. Mulakan semula aplikasi selepas mengubah persekitaran pelancarannya. Aplikasi yang dimulakan dari Dock biasanya tidak menerima pemboleh ubah daripada shell anda.

Perkhidmatan keychain ialah **camcraft-ai**. Akaunnya ialah **anthropic**, **openai** dan **gemini**. Storan asli menggunakan macOS Keychain, Windows Credential Manager, atau freedesktop Secret Service pada Linux. CamCraft melaporkan kegagalan capaian keychain dengan menyebut namanya. Kunci tidak disimpan dalam projek CAM atau fail keutamaan.

#### Prom kebenaran keychain OS

Pada **Send** yang pertama selepas anda menyimpan kunci, macOS boleh menyatakan bahawa CamCraft mahu menggunakan maklumat sulit yang disimpan dalam **camcraft-ai**. Ia boleh meminta kata laluan keychain **login**. Ini biasanya kata laluan log masuk Mac anda. Masukkannya dalam prom macOS, jangan sekali-kali dalam medan kunci CamCraft. Pilih **Always Allow** untuk membenarkan bacaan seterusnya. **Allow** membenarkan satu bacaan, jadi macOS boleh bertanya lagi pada **Send** yang berikutnya. Semakan kesediaan atau **Test** juga boleh menyebabkan prom ini muncul.

CamCraft tidak ditandatangani kod. Selepas kemas kini, macOS boleh bertanya lagi kerana aplikasi itu telah berubah. Ini dijangka berlaku.

Windows menyimpan kunci dalam **Credential Manager**. Windows boleh meminta kebenaran atau pengesahan akaun, atau ia boleh membenarkan capaian tanpa prom. Linux menggunakan **Secret Service**, seperti gelang kunci desktop. Desktop boleh meminta anda membuka kunci gelang kunci atau meluluskan capaian. Jika tiada Secret Service tersedia, CamCraft melaporkan bahawa storan tidak tersedia.

### Ollama dan mod luar talian sahaja

Pasang Ollama daripada [halaman muat turun](https://ollama.com/download), kemudian mulakannya. Ikut [panduan mula pantas](https://docs.ollama.com/quickstart) untuk memasang model. Contohnya, jalankan `ollama pull ornith-1.5:35b` dalam Terminal. Pilih model yang muat dalam memori komputer anda.

Ollama berjalan pada http://localhost:11434. Panel menggunakan titik akhirnya yang serasi dengan OpenAI di http://localhost:11434/v1. CamCraft tidak memulakan Ollama. Mulakan aplikasi Ollama atau jalankan `ollama serve` terlebih dahulu. Jika aplikasi Ollama ada dalam bar menu anda, pelayan sudah pun berjalan. Jika aplikasi itu tidak berjalan, mulakan pelayan dengan `ollama serve`. Semak pelayan dengan `curl http://localhost:11434/api/version` atau `ollama list`. Pada Linux, `systemctl status ollama` menyemak perkhidmatan yang dipasang. Status menyatakan nama pelayan yang tidak tersedia atau model yang tidak dipasang sebelum anda menghantar prom. Selagi pelayan tidak tersedia, CamCraft menyemaknya semula setiap 5 saat. **Test** memaparkan **Testing...** dan kemudian keputusan lulus atau gagal. Mulakan Ollama jika pelayan tidak tersedia. Pasang model yang tepat seperti dinamakan dalam **Model** jika model itu tiada, kemudian pilih **Test** sekali lagi.

1. Pilih **Offline local (Ollama)** (atau **Local Prompt-JSON** atau **Local Q&A (Read-Only)**).
2. Biarkan **Model** kosong (`Automatic: installed tool-capable model`), atau pilih model yang dipasang daripada **Choose model**, atau taipkan namanya yang tepat dalam **Model**. Pilih **Get Ollama models** untuk melayari pustaka Ollama, atau buka **Ollama setup** untuk pautan muat turun dan pemasangan.
3. Tandakan **Offline only** dalam **Settings > AI**. AI Chat mempunyai pautan kepadanya.
4. Hantar permintaan baca sahaja di atas.

Apabila **Model** kosong pada pratetap tempatan, **Send** memanggil `GET /api/tags` dan menyemak setiap model yang dipasang mengikut urutan pelayan dengan `POST /api/show`. CamCraft memilih model dipasang yang pertama yang menyokong alat, sambil mengekalkan mod pengesahan bagi pratetap yang dipilih. Nama yang dinyatakan secara jelas dalam **Model** kekal seperti yang dimasukkan dan tidak pernah digantikan secara automatik. Jika siasatan keupayaan bagi satu model gagal, CamCraft menyemak model dipasang yang selebihnya. Penemuan berhenti pada 5 s bagi setiap permintaan dan 20 s secara keseluruhan. Apabila penemuan menyemak semua model yang dipasang tanpa menjumpai model yang mampu menggunakan alat, CamCraft melaporkan sebabnya dan mencadangkan `ollama pull ornith-1.5:35b`. Jika peruntukan masa keseluruhan tamat, CamCraft meminta anda memasukkan nama model dalam **Model**. Jika permintaan senarai model gagal, CamCraft meminta anda memulakan Ollama dan menghantar semula. Jika permintaan sembang gagal selepas pemilihan automatik, ralat menyatakan nama `automatic model` yang telah dipilih.

Tetapkan pemboleh ubah persekitaran ini sebelum `ollama serve`:

| Pemboleh ubah | Kesan |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Menukar port. Klien akan memerlukan `http://127.0.0.1:11500/v1`. Panel belum mempunyai medan titik akhir; kekalkan alamat lalai untuk CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Mendedahkan pelayan kepada komputer lain. Sesiapa sahaja pada rangkaian itu boleh menggunakannya. Panel tempatan CamCraft hanya bersambung ke loopback; ia belum boleh bersambung ke pelayan GPU jauh. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Memberikan lebih banyak ruang konteks kepada senarai alat. Gunakannya jika komputer mempunyai memori yang mencukupi. Konteks yang kecil boleh memotong alat-alat tersebut. |
| `OLLAMA_KEEP_ALIVE=30m` | Mengekalkan model dimuatkan antara mesej. Ini mengelakkan pemuatan semula pada setiap Send. |

Dengan **Offline local (Ollama)**, CamCraft bertanya kepada Ollama pada setiap **Send** tentang apa yang boleh dilakukan oleh model yang dinamakan. Model yang mempunyai alat mengubah projek. Model tanpa alat mencadangkan perubahan, dan anda mengesahkan setiap satu. Model yang tidak boleh bersembang akan ditolak, dan mesej menyebut namanya. **Local Prompt-JSON** sentiasa bertanya sebelum setiap suntingan dokumen. **Local Q&A (Read-Only)** tidak menjalankan sebarang alat dan memaparkan sepanduk. Kedua-dua ini mengekalkan modnya untuk setiap model Ollama.

Set alat tempatan merangkumi `rename_operation`, `edit_tool` dan `set_work_material`. Oleh itu, model tempatan boleh menamakan semula operasi, menyunting mata alat dan menetapkan jenis bahan yang dimesin. Alat-alat ini mengekalkan semakan, pengesahan dan buat asal seperti biasa.

**Offline only** berada dalam **Settings > AI** dan disimpan dalam keutamaan aplikasi. Ia menyekat pratetap awan sebelum permintaan meninggalkan aplikasi. Klien HTTP juga mengehadkan sambungan kepada titik akhir loopback. Ia tidak mengkonfigurasikan ejen luaran: tetapkan model dan dasar rangkaian ejen itu secara berasingan.

### Persekitaran masa jalan tempatan lain: had semasa

Pustaka penyedia mentakrifkan titik akhir ini:

| Masa jalan | Titik akhir | Had persediaan dalam panel yang dihantar bersama produk |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Alamat asas masa jalan ini ialah http://127.0.0.1:8888. Tiada pratetap panel yang boleh dipilih. |
| LM Studio | http://localhost:1234/v1 | Tiada pratetap panel yang boleh dipilih. |
| llama-server | http://127.0.0.1:8080/v1 | Pratetap panggilan alat dalam pustaka menjangkakan masa jalan dimulakan dengan **--jinja**. Tiada pratetap panel yang boleh dipilih. |

Panel tidak mempunyai medan titik akhir. Ketiga-tiga pilihan panel tempatan bersambung ke Ollama. Memulakan Unsloth Studio, LM Studio atau llama-server tidak menjadikan panel bersambung kepadanya. Tiada persediaan panel yang disokong untuk masa jalan ini dalam versi ini. Gunakan ejen MCP luaran yang serasi jika ia menyokong masa jalan anda. Konfigurasikan sambungan itu dalam ejen luaran. Bendera **--jinja** milik llama-server, bukan milik CamCraft.

### Apa yang dihantar oleh satu giliran sembang Native

Dalam mod Native, setiap giliran menghantar senarai alat dan prom sistem pendek yang terdiri daripada tiga bahagian: peraturan MCP yang dikongsi (teks yang dicetak oleh `camcraft-cli mcp prompt`), peraturan sembang, dan satu baris tentang dokumen yang terbuka. Peraturan sembang menyatakan bahawa `params` ialah satu objek rata yang tidak sekali-kali dibungkus dalam nama jenis, bahawa `source` ialah `"stock"` atau nama model atau profil daripada dokumen, supaya menggunakan `edit_operation` dan bukannya padam dan tambah, serta supaya bertanya kepada anda sebelum memadam. Baris dokumen menamakan unit, model, profil, mata alat dan operasi (operasi beserta jenisnya), paling banyak dua puluh nama dalam setiap senarai dan kemudian "and N more (see get_job)" (dan N lagi). Prom dihadkan kepada 4,000 aksara kerana ia disertakan dalam setiap permintaan. Dengan nama-nama ini, model kurang meneka nama dan bentuk parameter. Mod Prompt-JSON dan Read-Only tidak berubah.

Pada **Offline local (Ollama)**, mod sesuatu giliran mengikut model. Sebelum membina muatan alat, dan selagi pratetap tidak menetapkan mod, pekerja (worker) bertanya kepada Ollama tentang model sekali bagi setiap giliran: model yang mempunyai alat mendapat Native, dan model sembang tanpa alat mendapat Prompt-JSON. Ralat siasatan menghentikan giliran, dan model yang tidak boleh bersembang akan ditolak, dan mesej menyebut namanya. **Local Prompt-JSON** dan **Local Q&A (Read-Only)** mengekalkan mod masing-masing, dan siasatan tidak pernah memilih baca sahaja. Senarai penyedia mempunyai satu baris OpenAI, **OpenAI (ChatGPT models)**.

### Pelayan MCP luaran dalam keutamaan

Fail keutamaan boleh menyenaraikan pelayan MCP luaran dalam `externalMcpServers`. Setiap entri mempunyai `id` (ruang nama bagi alatnya, yang kemudiannya dibaca sebagai `<id>__<tool>`), `command` yang dimulakan secara terus tanpa shell, `args` miliknya, dan `enabled`, yang dimatikan secara lalai; CamCraft hanya memulakan entri yang mempunyai `enabled: true`. CamCraft mempunyai klien stdio untuk pelayan tersebut, tetapi tiada halaman tetapan untuknya dan panel sembang belum menggunakannya. Proses anak mendapat persekitaran yang telah dikosongkan: hanya senarai pendek nama yang dilepaskan (PATH, HOME, USER, LANG, folder sementara dan paparan, beserta padanan Windows masing-masing), serta nama yang disenaraikan oleh entri dalam `passEnv`. `passEnv` hanya mengandungi nama pemboleh ubah, tidak sekali-kali nilai. Baris arahan yang nampaknya membawa rahsia akan ditolak. Entri juga boleh mengandungi `trustedHash`, `allowCloudData` dan `allowReadOnlyAuto`; CamCraft menyimpannya dan belum bertindak berdasarkannya. Entri yang ditolak oleh CamCraft tidak dimasukkan dalam senarai yang digunakan oleh CamCraft, dengan satu nota apabila keutamaan dimuatkan. Fail itu mengekalkan teks entri tersebut, tanpa perubahan, sehingga anda sendiri menyunting senarai itu.

## Menyambungkan ejen luaran

Ikuti [Menyediakan klien MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) untuk laluan fail boleh laku yang dipasang dan contoh lengkap mod headless atau attached bagi Claude Code, Claude Desktop, Codex CLI dan Cursor. Halaman itu juga menerangkan fail konfigurasi, penggunaan tanda petik, mula semula dan kegagalan sambungan. Klien lain, seperti Gemini CLI atau Antigravity CLI, memerlukan sokongan MCP stdio tempatan; gunakan arahan konfigurasi semasa mereka dengan jambatan yang sama.

Pilih mod **attached** untuk kerja yang boleh anda perhatikan. Persediaan ini memulakan `camcraft-ui --mcp-port 7777`, kemudian klien memulakan `camcraft-cli mcp --connect 127.0.0.1:7777` dengan laluan yang dipasang. Ejen berkongsi dokumen yang terbuka dan sejarah buat asalnya. Mod headless memegang dokumen yang berasingan, bukan dokumen dalam tetingkap. Sahkan sambungan dengan [semakan pertama](#first-check) sebelum membuat suntingan. Aplikasi mendengar pada loopback sahaja dan melayani satu klien pada satu masa. Putuskan sambungan klien pertama sebelum menyambungkan klien lain. Klien yang melahu diputuskan sambungannya selepas lima minit tanpa permintaan yang lengkap.

### Penskripan headless

Untuk dokumen bebas tanpa tetingkap aplikasi, daftarkan pelayan yang sama dengan hanya argumen **mcp**, atau mulakan:

```text
camcraft-cli mcp
```

Pelayan membaca satu mesej JSON-RPC bagi setiap baris daripada input standard. Ia menulis balasan protokol ke output standard. Skrip mesti mengekalkan proses itu hidup sepanjang keseluruhan kerja, menghantar permintaan mengikut urutan, dan menyemak setiap balasan sebelum menghantar permintaan yang bergantung padanya.

Mulakan sesi (initialize), hantar pemberitahuan initialized, kemudian minta skema langsung:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Contoh di bawah ialah permintaan `tools/call` secara individu. Ejen luaran biasanya membuat permintaan itu untuk anda. Skrip headless boleh menghantarnya secara terus. Mod headless tidak mempunyai gesaan pengesahan panel, jadi pengendali skrip mesti mengawal laluan fail dan posting. Simpan projek sebelum proses tamat jika anda perlu menyimpan dokumennya.

## Empat tugas CAM dengan contoh penyelesaian

Gunakan pendakap STEP yang mempunyai lantai poket satah untuk contoh ini. Semak unit, penjajaran dan dimensinya sebelum anda bermula. Bahan kerja contoh ialah 100 × 60 × 25 mm, berpusat dalam XY, dari Z=0 hingga Z=25. Ia mesti merangkumi bahagian sebenar anda. Laraskan dimensi ini dan WCS mengikut blank dan lekapan anda. Gunakan dokumen baharu untuk latihan ini.

Setiap blok JSON di bawah ialah permintaan yang berasingan. Gantikan laluan model, nama katalog dan ID ciri dengan nilai sebenar daripada sesi anda. Permintaan tersebut menunjukkan argumen alat; ia tidak menyatakan bahawa sesuatu pendakap, mata alat atau mesin tertentu adalah selamat.

## 1. Import model dan cipta persediaan serta bahan kerja

Gesaan panel: “Import bracket.step sebagai bracket. Cipta persediaan bernama Top. Tetapkan bahan kerja berbentuk kotak 100 kali 60 kali 25 mm. Letakkan titik asal kerja di pusat atasnya. Tunjukkan hasilnya kepada saya dan berhenti sebelum anda menambah operasi.”

Import tersebut meminta akses fail. Periksa laluannya dan pilih **Allow**, atau **Deny** jika ia salah.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Semak persediaan aktif, penempatan model, bahan kerja dan WCS dalam tetingkap. Persediaan yang diisytiharkan akan menjadi aktif. Perintah bahan kerja dan WCS bertindak pada persediaan tersebut. Kedudukan model yang berbeza memerlukan penempatan bahan kerja atau penjajaran yang berbeza; dimensi kotak sahaja tidak menjajarkan bahagian.

## 2. Buat poket pada muka yang dipilih, jana laluan alat dan baca amaran

Pilih lantai poket yang satah dalam ruang pandang. Tandakan **Attach selection** sebelum menghantar: “Tambah 2D Pocket bernama Pocket floor pada muka ini. Gunakan pengisar hujung katalog yang sesuai. Jananya, sahkannya, dan laporkan setiap amaran. Jangan pascaproses.”

Baca pilihan yang sebenar dan periksa mata alat serta parameter yang tersedia:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Gunakan nama katalog sebenar bagi mata alat yang muat dalam poket. Operasi **2D Pocket** yang dipaparkan menggunakan jenis **Pocket**. Sahkan parameter semasanya dalam senarai operasi yang dikembalikan.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Salin **model** dan **id** muka yang dipilih daripada **geometry_picks**. Sebagai alternatif, gunakan baris muka yang sepadan daripada `list_features`. Gantikan ID di bawah; jangan sekali-kali meneka ID. Jangan salin **name** paparan ke dalam medan ID. Mod tanpa antara muka tidak mempunyai pilihan ruang pandang, jadi gunakan senarai ciri dan periksa geometri yang dimaksudkan sebelum penjanaan.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Baca setiap entri **findings**: **op**, **move**, **kind**, **message** dan **blocks_post**. Penemuan peringkat program boleh tidak mempunyai operasi atau gerakan. Panggilan alat yang selesai dengan jayanya tidak membuktikan bahawa program itu selamat. Selesaikan penemuan yang menyekat dan periksa laluan yang dijana di atas bahagian. Lihat [Membaca penolakan](@/guide/reference/refusals.md).

## 3. Ubah parameter dan buat asal giliran

Baca `get_job` dan skema parameter bagi jenis tersebut dahulu. Catat kadar suapan semasa. Dalam giliran panel yang berasingan, minta: “Ubah kadar suapan Pocket floor kepada 300 mm/min. Jangan buat suntingan lain. Beritahu saya nilai sebelumnya dan nilai baharunya.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Semak nilai baharu dan status lapuk. Pilih **Undo Turn** pada giliran yang telah selesai itu untuk memulihkan semua perubahannya sekali gus. Butang ini tersedia hanya selagi suntingan giliran itu kekal sebagai entri sejarah yang terkini. Suntingan manual yang dibuat kemudian akan melumpuhkannya; jangan harapkan ia menulis ganti kerja yang dibuat kemudian. Baca kerja itu sekali lagi untuk mengesahkan kadar suapan asal.

Bagi ejen luaran, `undo` menarik balik perintah terakhir, bukan giliran sembang yang dinamakan. Dalam contoh satu suntingan ini, satu panggilan memulihkan kadar suapan:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Jangan hantar panggilan itu juga selepas menggunakan **Undo Turn**. Ia akan membuat asal perintah yang lebih awal. Jana semula dan sahkan selepas perubahan parameter atau buat asal pada bila-bila masa operasi itu lapuk.

## 4. Sahkan program dan pascaproses kod G dengan pengesahan panel

Pilih mesin yang betul dan pascapemproses untuk pengawal sebenar terlebih dahulu. Gunakan halaman persediaan dan mesin untuk memeriksa jarak gerakan paksi, mata alat, pemegang alat, lekapan, ofset titik sifar bahan kerja dan had. Perubahan mesin juga memerlukan kelulusan. Jangan gunakan pascapemproses yang mudah semata-mata untuk menghilangkan penolakan.

Gesaan panel: “Jana semula kerja dan sahkan seluruh program. Terangkan setiap penemuan. Jika ia lulus, cadangkan untuk menulis bracket.nc dengan pascapemproses yang saya pilih. Tunggu pengesahan saya.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Semak hasil **ok** bagi seluruh program, masalah **gate** dan **findings**. Selesaikan semua penemuan yang menyekat terlebih dahulu. Contoh seterusnya menggunakan Fanuc hanya apabila ia sepadan dengan mesin dan pengawal yang dipilih; jika tidak, gantikannya dengan nama pascapemproses terbina dalam atau laluan .cps anda yang betul.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panel menunjukkan **Confirmation required**, alat dan argumennya. Periksa destinasi dan pascapemproses. **Allow** membenarkan permintaan ini; **Deny** menolaknya. Pascapemprosesan sentiasa memerlukan kelulusan dalam aplikasi yang sedang berjalan. Kelulusan tidak memintas get pascaproses. Operasi yang lapuk, pemotongan terlebih ke dalam bahagian, perlanggaran atau had mesin yang dilampaui tetap menyebabkan output ditolak.

Semak laluan fail yang dikembalikan. Periksa program NC dalam pemapar kod G dan lakukan uji lari program itu pada mesin mengikut prosedur biasa bengkel sebelum memotong. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md).

## Privasi dan penyelesaian masalah

Permintaan awan menghantar gesaan, perihalan alat, serta perbualan dan hasil alat kepada pembekal yang dipilih. Model boleh membaca butiran dokumen melalui alatnya. Gunakan pembekal awan hanya untuk data yang anda dibenarkan hantar kepadanya. **Attach selection** ialah pilihan yang perlu anda aktifkan sendiri. **Attach screenshot** dilumpuhkan kerana tangkapan ruang pandang tidak tersedia. Mod “Offline only” mengawal pengangkutan dalam aplikasi, bukan program lain atau aktiviti rangkaiannya.

| Gejala | Perkara yang perlu diperiksa |
|---|---|
| Model tidak dapat memanggil alat | CamCraft menggunakan perubahan yang dicadangkan bagi model Ollama tanpa alat, dan anda mengesahkan setiap satunya. Pilih model yang mempunyai alat untuk menjalankannya secara terus. |
| Tetingkap konteks yang kecil kehilangan butiran terdahulu | Bekerja dalam giliran pendek dengan satu tugas. Minta kerja semasa sekali lagi dan periksa balasan alat. Jangan anggap jawapan yang tidak lengkap sebagai suntingan yang telah selesai. |
| Ralat sambungan ditolak atau “could not be reached” (tidak dapat dihubungi) | Mulakan masa jalan setempat atau pendengar aplikasi terlebih dahulu. Semak hos dan port yang tepat. Praset setempat panel memerlukan Ollama pada port 11434. Jambatan MCP menggunakan port aplikasi yang berasingan, iaitu 7777 dalam panduan ini. |
| HTTP 401 atau 403, atau kunci ditolak | Semak pemboleh ubah persekitaran atau akaun rantai kunci yang dinamakan, akses pembekal dan ID model. Kunci persekitaran yang lapuk mengatasi rantai kunci. Mulakan semula selepas mengubah persekitaran pelancaran. Jangan tampal kunci ke dalam perbualan. |
| “offline-only mode blocks cloud provider” | Pilih praset setempat, atau kosongkan Offline only apabila penggunaan awan memang dimaksudkan. |
| Alat ditolak | Baca sebab yang dinyatakannya dan periksa dokumen semasa. Panggilan alat yang gagal bukan suntingan yang berjaya. |
| Ejen yang bersambung ke tetingkap yang sedang berjalan tidak dapat membuka projek | Buka sendiri dengan File > Open. Sesi yang bersambung ke tetingkap yang sedang berjalan menolak penggantian dokumen melalui `open_project`. |

Sesetengah alat baca, seperti `list_features`, menerima `compact` untuk memastikan balasan kekal kecil, dan model setempat mendapat set alat teras yang lebih kecil. Panduan ini menerangkan kawalan, bendera dan alat yang telah dikeluarkan.

<a id="first-check"></a>

## Semakan pertama

Bagi klien luaran, periksa status pelayan CamCraft dan senarai alatnya terlebih dahulu. Penyenaraian alat (`tools/list`) tidak memerlukan permintaan model atau panggilan pembekal berbayar. Jika anda menggunakan gesaan ejen, pembekalnya boleh mengenakan bayaran bagi perbualan itu:

> Gunakan pelayan CamCraft sahaja. Senaraikan alatnya, kemudian panggil `list_operation_types` dengan `{}`. Laporkan jenis operasi yang tersedia. Jangan import, sunting, jana, simpan atau pascaproses apa-apa.

Kejayaan bermaksud senarai alat yang tidak kosong dan hasil yang mengandungi jenis operasi, parameter dan nilai lalai, bukan sekadar model menyatakan bahawa ia telah bersambung. Dalam mod bersambung, panggil juga `get_job` dan bandingkan persediaannya dengan tetingkap yang terbuka. Ini adalah baca sahaja. Dalam mod tanpa antara muka, kerja bebas yang kosong adalah perkara biasa. Kedua-dua semakan ini tidak membuktikan bahawa program pemesinan adalah selamat. Untuk kegagalan, gunakan [Diagnostik sambungan](@/guide/automate/mcp.md#connection-diagnostics). Bagi panel dalam aplikasi, gunakan gesaan kerja semasa baca sahaja dalam persediaan pembekalnya di atas; konfigurasi klien luaran tidak mengkonfigurasikan AI Chat.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

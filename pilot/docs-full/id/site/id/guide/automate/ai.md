+++
title = "Menggunakan AI dengan CamCraft"
description = "Siapkan AI Chat atau agen MCP eksternal, buat pekerjaan CAM, batalkan perubahan, dan konfirmasikan posting."
weight = 3
aliases = ["guide/ai/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Gunakan **AI Chat** untuk model di dalam aplikasi, atau hubungkan agen MCP eksternal ke jendela yang terbuka. Keduanya menggunakan perintah dokumen dan pemeriksaan keselamatan. Jawaban AI adalah usulan. Periksa kartu alatnya, geometri, dan lintasan pahat sebelum Anda menerima sebuah program.

## Menyiapkan panel di dalam aplikasi

Gunakan aplikasi desktop native. Buka **View > Panels > AI Chat**. Pilih **Provider**, pilih model dari **Choose model** atau ketik namanya di **Model**, lalu ketik di **Prompt**. Pilih **Send** untuk memulai satu giliran. **Cancel** menghentikan pekerjaan selanjutnya; setelah itu, periksa kartu alat yang sudah selesai.

### Penyedia cloud

Kunci API adalah rahasia yang memungkinkan CamCraft menggunakan akun penyedia Anda. Jaga kerahasiaannya, seperti kata sandi. Jangan memasukkannya ke prompt chat atau file proyek. Penggunaan cloud dapat dikenai biaya, terpisah dari langganan chat.

Pilih **Provider** cloud, lalu pilih **Set API key...**. Tempelkan kunci ke kolom kata sandi dan pilih **Save key** (atau **Cancel key entry** untuk menutup tanpa menyimpan). CamCraft menyimpan kunci di keychain sistem operasi. Kolom tersebut dikosongkan setelah penyimpanan, pembatalan, atau penggantian penyedia. CamCraft tidak pernah menampilkan kunci yang tersimpan. Untuk menggantinya, gunakan **Set API key...** lagi.

Status muncul saat Anda memilih penyedia. **Ready (key from keychain)** atau **Ready (key from environment; overrides the keychain)** berarti CamCraft menemukan sebuah kunci. Status ini tidak membuktikan bahwa kunci tersebut berfungsi atau bahwa akun memiliki kredit. **No key - Set API key...** berarti Anda harus menambahkan kunci. **Test** tetap nonaktif sampai CamCraft menemukan kunci. Pilih **Test** untuk memeriksa akses dengan permintaan kecil ke model yang dipilih. CamCraft menghapus spasi di sekitar teks **Model**. **Model** yang kosong menggunakan model default penyedia dan menampilkan ID tersebut sebagai petunjuk di kolom. Hasilnya menyebutkan model yang diuji. Jika Anda mengubah **Model** setelah pengujian, status berbunyi `Model changed. Click Test to test this model.`. Buka **API key help** di panel untuk tautan kunci penyedia, penagihan, dan batas pengeluaran. Pengujian yang gagal menampilkan penyebabnya (misalnya kunci yang ditolak, model yang tidak dikenal, penagihan, batas laju, atau jaringan), model dan host, apa yang dapat dicoba, serta teks kesalahan dari penyedia. Kunci tidak pernah ditampilkan. Log aplikasi mendapat teks yang sama, sehingga Anda dapat menambahkannya ke laporan bug. Penyedia dapat menagih permintaan ini. Nonaktifkan **Offline only** di **Settings > AI** sebelum pengujian cloud. **Remove** hanya menghapus entri keychain. Tindakan ini tidak mencabut kunci di penyedia dan tidak menghapus variabel lingkungan.

#### Mendapatkan kunci Anthropic

1. Masuk ke [konsol Anthropic](https://platform.claude.com/settings/keys), lalu buka **Settings > API keys**.
2. Pilih **Create key**. Beri nama, misalnya, **CamCraft on my Mac**. Ini membantu Anda mencabut hanya kunci ini di kemudian hari. Jika konsol menanyakan **Where does your code run?**, pilih **Somewhere else - Use an API key**. Pilihan lainnya tidak memberikan kunci.
3. Segera salin kunci tersebut. Kunci diawali dengan `sk-ant-`, dan konsol hanya menampilkannya satu kali.
4. Tempelkan ke **Set API key...** di CamCraft dan simpan.
5. Jaga kerahasiaannya. Hapus kunci di halaman kunci API yang sama untuk mencabutnya.
6. Periksa [penagihan](https://platform.claude.com/settings/billing) dan [batas pengeluaran](https://platform.claude.com/settings/spend-limits) sebelum digunakan. Permintaan cloud menggunakan kredit.

Lihat [petunjuk kunci API](https://platform.claude.com/docs/en/get-api-key) dari Anthropic.

#### Mendapatkan kunci OpenAI

1. Masuk ke [halaman kunci API OpenAI](https://platform.openai.com/api-keys).
2. Buat kunci rahasia. Beri nama, misalnya, **CamCraft on my Mac**.
3. Segera salin kunci tersebut. Simpan rahasia itu saat halaman menampilkannya.
4. Tempelkan ke **Set API key...** di CamCraft dan simpan.
5. Jaga kerahasiaannya. Hapus kunci di halaman kunci API yang sama untuk mencabutnya.
6. Periksa [penagihan API](https://platform.openai.com/settings/organization/billing/overview) dan [batas](https://platform.openai.com/settings/organization/limits) sebelum digunakan. Langganan ChatGPT tidak menyediakan kredit API.

#### Mendapatkan kunci Gemini

Langganan aplikasi Gemini tidak mencakup kunci API. Buat kunci di Google AI Studio dengan akun Google Anda.

1. Masuk ke [Google AI Studio](https://aistudio.google.com/api-keys).
2. Buat kunci API untuk proyek Google Cloud Anda. Beri nama yang mengidentifikasi komputer ini.
3. Salin kunci tersebut dan jaga kerahasiaannya.
4. Tempelkan ke **Set API key...** di CamCraft dan simpan.
5. Hapus kunci di halaman kunci API yang sama untuk mencabutnya.
6. Baca [penagihan Gemini API](https://ai.google.dev/gemini-api/docs/billing). Periksa penagihan dan kuota proyek sebelum digunakan.

#### Kunci lingkungan dan pemilihan model

| Pilihan penyedia | Kredensial | Model default | Penyiapan |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Pilih preset ini untuk menggunakan default, atau pilih atau ketik ID model Claude lain di **Model**. |
| OpenAI (model ChatGPT) | OPENAI_API_KEY | `gpt-6.2-sol` | Menggunakan Responses API. Model yang hanya mendukung Chat Completions tidak dapat digunakan. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Pilih preset ini untuk menggunakan default, atau pilih atau ketik ID model Google Gemini lain. |

Nonaktifkan **Offline only** di **Settings > AI** untuk menggunakan penyedia cloud. Kirim permintaan yang hanya membaca: “Baca pekerjaan saat ini dan beri tahu saya setting benda kerja mana yang aktif. Jangan ubah apa pun.” Periksa bahwa setting benda kerja yang dikembalikan cocok dengan Browser.

Aplikasi terlebih dahulu membaca variabel lingkungan yang tidak kosong, lalu keychain sistem operasi. Kunci lingkungan mengalahkan kunci yang tersimpan, termasuk kunci pengganti yang Anda simpan. Hapus variabel tersebut dari lingkungan peluncuran aplikasi untuk menggunakan kunci yang tersimpan. Mulai ulang aplikasi setelah mengubah lingkungan peluncurannya. Aplikasi yang dimulai dari Dock biasanya tidak menerima variabel dari shell Anda.

Layanan keychain-nya adalah **camcraft-ai**. Akunnya adalah **anthropic**, **openai**, dan **gemini**. Penyimpanan native menggunakan macOS Keychain, Windows Credential Manager, atau Secret Service freedesktop di Linux. CamCraft melaporkan kegagalan akses keychain dengan menyebutkan nama kegagalannya. Kunci tidak disimpan di proyek CAM atau file preferensi.

#### Permintaan izin keychain sistem operasi

Pada **Send** pertama setelah Anda menyimpan kunci, macOS dapat menyatakan bahwa CamCraft ingin menggunakan informasi rahasia yang tersimpan di **camcraft-ai**. macOS dapat meminta kata sandi keychain **login**. Ini biasanya kata sandi login Mac Anda. Masukkan kata sandi tersebut pada permintaan dari macOS, jangan pernah di kolom kunci CamCraft. Pilih **Always Allow** untuk mengizinkan pembacaan berikutnya. **Allow** hanya mengizinkan satu kali pembacaan, sehingga macOS dapat bertanya lagi pada **Send** berikutnya. Pemeriksaan kesiapan atau **Test** juga dapat memunculkan permintaan ini.

CamCraft tidak memiliki tanda tangan kode. Setelah pembaruan, macOS dapat bertanya lagi karena aplikasinya berubah. Hal ini memang wajar.

Windows menyimpan kunci di **Credential Manager**. Windows dapat meminta izin atau autentikasi akun, atau dapat mengizinkan akses tanpa permintaan. Linux menggunakan **Secret Service**, seperti keyring desktop. Desktop dapat meminta Anda membuka kunci keyring atau menyetujui akses. Jika tidak ada Secret Service yang tersedia, CamCraft melaporkan bahwa penyimpanan tidak tersedia.

### Ollama dan mode hanya luring

Pasang Ollama dari [halaman unduhan](https://ollama.com/download), lalu jalankan. Ikuti [panduan memulai cepat](https://docs.ollama.com/quickstart) untuk memasang model. Misalnya, jalankan `ollama pull ornith-1.5:35b` di Terminal. Pilih model yang muat di memori komputer Anda.

Ollama berjalan di http://localhost:11434. Panel menggunakan endpoint Ollama yang kompatibel dengan OpenAI di http://localhost:11434/v1. CamCraft tidak menjalankan Ollama. Jalankan dahulu aplikasi Ollama atau jalankan `ollama serve`. Jika aplikasi Ollama ada di bilah menu Anda, server sudah berjalan. Jika aplikasi tidak berjalan, jalankan server dengan `ollama serve`. Periksa dengan `curl http://localhost:11434/api/version` atau `ollama list`. Di Linux, `systemctl status ollama` memeriksa layanan yang terpasang. Status menyebutkan server yang tidak tersedia atau model yang belum terpasang sebelum Anda mengirim prompt. Selama server tidak tersedia, CamCraft memeriksanya lagi setiap 5 detik. **Test** menampilkan **Testing...** lalu hasil berhasil atau gagal. Jalankan Ollama jika server tidak tersedia. Pasang model yang namanya persis seperti di **Model** jika model itu belum ada, lalu pilih **Test** lagi.

1. Pilih **Offline local (Ollama)** (atau **Local Prompt-JSON** atau **Local Q&A (Read-Only)**).
2. Biarkan **Model** kosong (`Automatic: installed tool-capable model`), atau pilih model yang terpasang dari **Choose model**, atau ketik nama persisnya di **Model**. Pilih **Get Ollama models** untuk menelusuri pustaka Ollama, atau buka **Ollama setup** untuk tautan unduhan dan pemasangan.
3. Centang **Offline only** di **Settings > AI**. AI Chat memiliki tautan ke pengaturan itu.
4. Kirim permintaan hanya-baca di atas.

Jika **Model** kosong pada preset lokal, **Send** memanggil `GET /api/tags` dan memeriksa setiap model terpasang sesuai urutan server dengan `POST /api/show`. CamCraft memilih model terpasang pertama yang mendukung alat, sambil mempertahankan mode konfirmasi dari preset yang dipilih. Nama yang ditulis secara eksplisit di **Model** tetap seperti yang dimasukkan dan tidak pernah diganti secara otomatis. Jika pemeriksaan kemampuan satu model gagal, CamCraft memeriksa model terpasang yang tersisa. Pencarian model berhenti pada 5 s per permintaan dan 20 s secara total. Jika pencarian telah memeriksa semua model terpasang tanpa menemukan model yang mampu memakai alat, CamCraft melaporkan alasannya dan menyarankan `ollama pull ornith-1.5:35b`. Jika batas waktu total habis, CamCraft meminta Anda memasukkan nama model di **Model**. Jika permintaan daftar model gagal, CamCraft meminta Anda menjalankan Ollama dan mengirim lagi. Jika permintaan chat gagal setelah pemilihan otomatis, pesan kesalahan menyebutkan `automatic model` yang dipilih.

Atur variabel lingkungan berikut sebelum `ollama serve`:

| Variabel | Efek |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Mengubah port. Klien akan memerlukan `http://127.0.0.1:11500/v1`. Panel belum memiliki kolom endpoint; pertahankan alamat default untuk CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Membuka server untuk komputer lain. Siapa pun di jaringan tersebut dapat menggunakannya. Panel lokal CamCraft hanya terhubung ke loopback; panel ini belum dapat terhubung ke server GPU jarak jauh. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Memberi daftar alat ruang konteks yang lebih besar. Gunakan jika komputer memiliki memori yang cukup. Konteks yang kecil dapat memotong daftar alat. |
| `OLLAMA_KEEP_ALIVE=30m` | Menjaga model tetap dimuat di antara pesan. Ini menghindari pemuatan ulang pada setiap Send. |

Dengan **Offline local (Ollama)**, CamCraft menanyakan kepada Ollama pada setiap **Send** apa yang dapat dilakukan oleh model yang disebutkan. Model yang mendukung alat mengubah proyek. Model tanpa dukungan alat mengusulkan perubahan, dan Anda mengonfirmasi setiap perubahan. Model yang tidak dapat melakukan chat ditolak, dan pesan penolakan menyebutkan nama model itu. **Local Prompt-JSON** selalu bertanya sebelum setiap pengeditan dokumen. **Local Q&A (Read-Only)** tidak menjalankan alat apa pun dan menampilkan banner. Kedua pilihan ini mempertahankan modenya untuk setiap model Ollama.

Kumpulan alat lokal mencakup `rename_operation`, `edit_tool` dan `set_work_material`. Karena itu, model lokal dapat mengganti nama operasi, mengedit pahat, dan mengatur bahan benda kerja. Alat-alat ini tetap memiliki pemeriksaan, konfirmasi, dan undo seperti biasa.

**Offline only** ada di **Settings > AI** dan disimpan dalam preferensi aplikasi. Pengaturan ini memblokir preset cloud sebelum permintaan keluar dari aplikasi. Klien HTTP juga membatasi koneksi ke endpoint loopback. Pengaturan ini tidak mengonfigurasi agen eksternal: atur model dan kebijakan jaringan agen tersebut secara terpisah.

### Runtime lokal lainnya: batasan saat ini

Pustaka penyedia mendefinisikan endpoint berikut:

| Runtime | Endpoint | Batasan penyiapan di panel yang disertakan |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Alamat dasar runtime ini adalah http://127.0.0.1:8888. Tidak ada preset panel yang dapat dipilih. |
| LM Studio | http://localhost:1234/v1 | Tidak ada preset panel yang dapat dipilih. |
| llama-server | http://127.0.0.1:8080/v1 | Preset pemanggilan alat di pustaka mengharuskan runtime dijalankan dengan **--jinja**. Tidak ada preset panel yang dapat dipilih. |

Panel tidak memiliki kolom endpoint. Ketiga pilihan lokal di panel terhubung ke Ollama. Menjalankan Unsloth Studio, LM Studio atau llama-server tidak membuat panel terhubung ke runtime tersebut. Di versi ini tidak ada penyiapan panel yang didukung untuk runtime ini. Gunakan agen MCP eksternal yang kompatibel jika agen itu mendukung runtime Anda. Konfigurasikan koneksi tersebut di agen eksternal. Flag **--jinja** adalah milik llama-server, bukan milik CamCraft.

### Apa yang dikirim dalam satu giliran chat Native

Dalam mode Native, setiap giliran mengirim daftar alat dan prompt sistem singkat yang terdiri dari tiga bagian: aturan MCP bersama (teks yang dicetak `camcraft-cli mcp prompt`), aturan chat, dan satu baris tentang dokumen yang terbuka. Aturan chat menyatakan bahwa `params` adalah satu objek datar yang tidak pernah dibungkus dalam nama jenisnya, bahwa `source` adalah `"stock"` atau nama model atau profil dari dokumen, agar menggunakan `edit_operation` sebagai ganti menghapus lalu menambahkan, dan agar bertanya kepada Anda sebelum menghapus. Baris dokumen menyebutkan satuan, model, profil, pahat, dan operasi (operasi beserta jenisnya), paling banyak dua puluh nama dalam setiap daftar, lalu "and N more (see get_job)". Prompt dibatasi hingga 4,000 (empat ribu) karakter karena ikut dikirim pada setiap permintaan. Dengan nama-nama ini, model lebih sedikit menebak nama dan bentuk parameter. Mode Prompt-JSON dan Read-Only tidak diubah.

Pada **Offline local (Ollama)**, mode suatu giliran mengikuti model. Sebelum menyusun payload alat, dan selama preset tidak menetapkan mode tertentu, worker menanyakan kepada Ollama tentang model tersebut satu kali untuk setiap giliran: model yang mendukung alat mendapat Native, dan model chat tanpa dukungan alat mendapat Prompt-JSON. Kesalahan pada pemeriksaan kemampuan menghentikan giliran, dan model yang tidak dapat melakukan chat ditolak, dengan nama model disebutkan dalam pesan penolakan. **Local Prompt-JSON** dan **Local Q&A (Read-Only)** mempertahankan modenya sendiri, dan pemeriksaan kemampuan tidak pernah memilih mode hanya-baca. Daftar penyedia memiliki satu baris OpenAI, **OpenAI (ChatGPT models)**.

### Server MCP eksternal dalam preferensi

File preferensi dapat mencantumkan server MCP eksternal di `externalMcpServers`. Setiap entri memiliki `id` (namespace untuk alat-alatnya, yang kemudian terbaca sebagai `<id>__<tool>`), `command` yang dijalankan langsung tanpa shell, `args` miliknya, dan `enabled`, yang secara default nonaktif; CamCraft hanya menjalankan entri dengan `enabled: true`. CamCraft memiliki klien stdio untuk server tersebut, tetapi belum ada halaman pengaturan untuknya dan panel chat belum menggunakannya. Proses anak mendapat lingkungan yang sudah dikosongkan: hanya daftar pendek nama yang diteruskan (PATH, HOME, USER, LANG, folder sementara dan display, beserta padanannya di Windows), ditambah nama-nama yang dicantumkan entri di `passEnv`. `passEnv` hanya berisi nama variabel, tidak pernah berisi nilai. Baris perintah yang tampaknya memuat rahasia akan ditolak. Sebuah entri juga boleh memuat `trustedHash`, `allowCloudData` dan `allowReadOnlyAuto`; CamCraft menyimpannya dan belum bertindak berdasarkan nilai-nilai tersebut. Entri yang ditolak CamCraft tidak dimasukkan ke dalam daftar yang digunakan CamCraft, disertai catatan saat preferensi dimuat. File tetap menyimpan teks entri tersebut, tanpa diubah, sampai Anda sendiri mengedit daftarnya.

## Menghubungkan agen eksternal

Ikuti [Menyiapkan klien MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) untuk path file eksekusi yang terpasang serta contoh headless atau attached yang lengkap untuk Claude Code, Claude Desktop, Codex CLI dan Cursor. Halaman tersebut juga menjelaskan file konfigurasi, penggunaan tanda kutip, mulai ulang, dan kegagalan koneksi. Klien lain, seperti Gemini CLI atau Antigravity CLI, memerlukan dukungan MCP stdio lokal; gunakan petunjuk konfigurasinya yang terbaru dengan bridge yang sama.

Pilih mode **terhubung (attached)** untuk pekerjaan yang dapat Anda amati. Penyiapan ini menjalankan `camcraft-ui --mcp-port 7777`, lalu klien menjalankan `camcraft-cli mcp --connect 127.0.0.1:7777` dengan path yang terpasang. Agen berbagi dokumen yang terbuka beserta riwayat undo-nya. Mode headless memegang dokumen terpisah, bukan dokumen yang ada di jendela. Pastikan koneksinya dengan [pemeriksaan pertama](#first-check) sebelum melakukan pengeditan. Aplikasi hanya mendengarkan di loopback dan melayani satu klien pada satu waktu. Putuskan klien pertama sebelum menghubungkan klien lain. Klien yang menganggur diputus setelah lima menit tanpa permintaan yang lengkap.

### Scripting headless

Untuk dokumen mandiri tanpa jendela aplikasi, daftarkan server yang sama hanya dengan argumen **mcp**, atau jalankan:

```text
camcraft-cli mcp
```

Server membaca satu pesan JSON-RPC per baris dari input standar. Server menulis balasan protokol ke output standar. Skrip harus menjaga proses tetap hidup selama seluruh pekerjaan, mengirim permintaan secara berurutan, dan memeriksa setiap balasan sebelum mengirim permintaan yang bergantung padanya.

Inisialisasi sesi, kirim notifikasi initialized, lalu minta skema yang berlaku saat itu:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Contoh di bawah ini adalah permintaan `tools/call` satu per satu. Biasanya agen eksternal yang membuatnya untuk Anda. Skrip headless dapat mengirimnya secara langsung. Mode headless tidak memiliki prompt konfirmasi di panel, sehingga operator skrip harus mengendalikan path file dan posting. Simpan proyek sebelum proses berakhir jika Anda perlu menyimpan dokumennya.

## Empat contoh pengerjaan tugas CAM

Untuk contoh ini, gunakan braket STEP dengan permukaan dasar pocket yang datar. Periksa satuan, penyelarasan, dan Dimensi braket sebelum Anda mulai. Benda kerja contoh berukuran 100 × 60 × 25 mm, berpusat di XY, dari Z=0 hingga Z=25. Benda kerja harus melingkupi komponen Anda yang sebenarnya. Sesuaikan Dimensi ini dan WCS dengan bahan awal dan fixture Anda. Gunakan dokumen baru untuk latihan ini.

Setiap blok JSON di bawah adalah permintaan terpisah. Ganti jalur model, nama katalog, dan ID fitur dengan nilai nyata dari sesi Anda. Permintaan tersebut menunjukkan argumen alat; permintaan itu tidak menyatakan bahwa bracket, pisau potong, atau mesin tertentu aman.

## 1. Impor model serta buat setting benda kerja dan benda kerja

Prompt panel: “Impor bracket.step sebagai bracket. Buat setting benda kerja bernama Top. Tetapkan benda kerja berbentuk kotak 100 kali 60 kali 25 mm. Letakkan titik nol kerja di tengah atasnya. Tunjukkan hasilnya kepada saya dan berhenti sebelum Anda menambahkan operasi.”

Proses impor meminta akses file. Periksa jalur filenya, lalu pilih **Allow**, atau **Deny** jika jalurnya salah.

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

Periksa setting benda kerja yang aktif, penempatan model, benda kerja, dan WCS di jendela aplikasi. Setting benda kerja yang dideklarasikan menjadi aktif. Perintah benda kerja dan WCS berlaku pada setting benda kerja tersebut. Posisi model yang berbeda memerlukan penempatan benda kerja atau penyelarasan yang berbeda; dimensi kotak saja tidak menyelaraskan komponen.

## 2. Buat pocket pada muka yang dipilih, hasilkan lintasan pahat, dan baca peringatan

Pilih permukaan dasar pocket yang planar di viewport. Centang **Attach selection** sebelum mengirim: “Tambahkan 2D Pocket bernama Pocket floor pada muka ini. Gunakan end mill katalog yang sesuai. Hasilkan lintasannya, verifikasi, dan laporkan setiap peringatan. Jangan lakukan post.”

Baca pilihan yang sebenarnya, lalu periksa alat potong dan parameter yang tersedia:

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

Gunakan nama katalog yang nyata untuk pisau potong yang muat di dalam pocket. Operasi yang ditampilkan sebagai **2D Pocket** memakai jenis **Pocket**. Periksa parameter yang berlaku saat ini untuk jenis tersebut pada daftar operasi yang dikembalikan.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Salin **model** dan **id** milik muka yang dipilih dari **geometry_picks**. Sebagai alternatif, gunakan baris muka yang cocok dari `list_features`. Ganti ID di bawah; jangan pernah menebaknya. Jangan salin **name** tampilan ke kolom ID. Mode headless tidak memiliki pilihan viewport, jadi gunakan daftar fitur dan periksa geometri yang dimaksud sebelum pembuatan lintasan.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Baca setiap entri **findings**: **op**, **move**, **kind**, **message**, dan **blocks_post**. Temuan tingkat program bisa saja tidak memiliki operasi atau gerakan. Pemanggilan alat yang selesai dengan sukses tidak membuktikan bahwa program aman. Selesaikan temuan yang memblokir dan periksa lintasan yang dihasilkan di atas komponen. Lihat [Membaca penolakan](@/guide/reference/refusals.md).

## 3. Ubah parameter dan batalkan giliran

Baca dahulu `get_job` dan skema parameter untuk jenis operasi tersebut. Catat kecepatan pemakanan saat ini. Dalam giliran panel yang terpisah, minta: “Ubah kecepatan pemakanan Pocket floor menjadi 300 mm/min. Jangan lakukan perubahan lain. Beri tahu saya nilai sebelumnya dan nilai barunya.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Periksa nilai baru dan status kedaluwarsa (stale). Pilih **Undo Turn** pada giliran yang sudah selesai itu untuk memulihkan semua perubahannya sekaligus. Tombol ini hanya tersedia selama perubahan dari giliran tersebut masih menjadi entri riwayat terbaru. Perubahan manual yang dilakukan setelahnya menonaktifkan tombol itu; jangan berharap tombol itu akan menimpa pekerjaan yang lebih baru. Baca lagi pekerjaannya untuk memastikan kecepatan pemakanan semula.

Bagi agen eksternal, `undo` membatalkan perintah terakhir, bukan giliran chat tertentu yang disebutkan. Dalam contoh dengan satu perubahan ini, satu pemanggilan memulihkan kecepatan pemakanan:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Jangan kirim juga pemanggilan itu setelah memakai **Undo Turn**. Pemanggilan itu akan membatalkan perintah yang lebih awal. Hasilkan ulang dan verifikasi setelah perubahan parameter atau pembatalan setiap kali operasi berstatus kedaluwarsa (stale).

## 4. Verifikasi program dan buat G-code (post) dengan konfirmasi panel

Pilih dahulu mesin dan post yang benar untuk kontroler yang sebenarnya. Gunakan halaman setting benda kerja dan halaman mesin untuk memeriksa jarak gerak maksimum sumbu, alat potong, pemegang pahat, fixture, titik nol kerja, dan limit. Perubahan pada mesin juga memerlukan persetujuan. Jangan memakai post yang sekadar praktis hanya untuk menghilangkan penolakan.

Prompt panel: “Hasilkan ulang pekerjaan dan verifikasi seluruh program. Jelaskan setiap temuan. Jika lolos, usulkan penulisan bracket.nc dengan post yang saya pilih. Tunggu konfirmasi saya.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Periksa hasil **ok** untuk seluruh program, masalah **gate**, dan **findings**. Selesaikan dahulu semua temuan yang memblokir. Contoh berikutnya memakai Fanuc hanya jika sesuai dengan mesin dan kontroler yang dipilih; jika tidak, ganti dengan nama post bawaan yang benar atau jalur file .cps milik Anda.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Panel menampilkan **Confirmation required**, alat beserta argumennya. Periksa tujuan penulisan dan post. **Allow** mengizinkan permintaan ini; **Deny** menolaknya. Di aplikasi yang sedang berjalan, post selalu memerlukan persetujuan. Persetujuan tidak meniadakan pemeriksaan oleh gerbang post. Operasi yang kedaluwarsa (stale), gouge (pahat memotong komponen di tempat yang tidak seharusnya), tabrakan, atau limit mesin yang terlampaui tetap membuat keluaran ditolak.

Periksa jalur file yang dikembalikan. Periksa program NC di penampil G-code dan uji coba program itu di mesin dengan prosedur bengkel yang biasa sebelum memotong. Lihat [Post](@/guide/check-and-post/posting.md).

## Privasi dan pemecahan masalah

Permintaan cloud mengirimkan prompt, deskripsi alat, serta isi percakapan dan hasil alat ke penyedia yang dipilih. Model dapat membaca detail dokumen melalui alat-alatnya. Gunakan penyedia cloud hanya untuk data yang boleh Anda kirimkan kepadanya. **Attach selection** hanya aktif jika Anda memilihnya. **Attach screenshot** dinonaktifkan karena tangkapan viewport tidak tersedia. Mode offline-only mengatur transport di dalam aplikasi, bukan program lain atau aktivitas jaringannya.

| Gejala | Yang perlu diperiksa |
|---|---|
| Model tidak dapat memanggil alat | Untuk model Ollama tanpa dukungan alat, CamCraft menggunakan usulan perubahan, dan Anda mengonfirmasi setiap usulan. Pilih model yang mendukung alat untuk menjalankannya secara langsung. |
| Jendela konteks yang kecil kehilangan detail sebelumnya | Bekerjalah dalam giliran singkat dengan satu tugas. Minta lagi pekerjaan saat ini dan periksa balasan alat. Jangan anggap jawaban yang tidak lengkap sebagai perubahan yang sudah selesai. |
| Galat koneksi ditolak atau “could not be reached” (tidak dapat dihubungi) | Jalankan dahulu runtime lokal atau listener aplikasi. Periksa host dan port yang tepat. Preset lokal pada panel memerlukan Ollama di port 11434. Jembatan MCP memakai port aplikasi yang terpisah, yaitu 7777 dalam panduan ini. |
| HTTP 401 atau 403, atau kunci ditolak | Periksa variabel lingkungan atau akun keychain yang disebutkan, akses ke penyedia, dan ID model. Kunci lama di variabel lingkungan lebih diutamakan daripada keychain. Mulai ulang setelah mengubah lingkungan peluncuran. Jangan tempelkan kunci ke dalam percakapan. |
| “offline-only mode blocks cloud provider” (mode offline-only memblokir penyedia cloud) | Pilih preset lokal, atau hapus centang Offline only jika Anda memang bermaksud menggunakan cloud. |
| Alat ditolak | Baca alasan yang disebutkan dan periksa dokumen saat ini. Pemanggilan alat yang gagal bukan perubahan yang berhasil. |
| Agen live tidak dapat membuka proyek | Buka sendiri proyek itu dengan File > Open. Sesi live menolak penggantian dokumen melalui `open_project`. |

Beberapa alat baca, seperti `list_features`, menerima `compact` agar balasannya tetap ringkas, dan model lokal mendapat set alat inti yang lebih kecil. Panduan ini menjelaskan elemen antarmuka, flag, dan alat yang sudah dirilis.

<a id="first-check"></a>

## Pemeriksaan pertama

Untuk klien eksternal, periksa dahulu status server CamCraft dan daftar alatnya pada klien tersebut. Pencantuman daftar alat (`tools/list`) tidak memerlukan permintaan ke model atau pemanggilan penyedia berbayar. Jika Anda memakai prompt agen, penyedianya dapat menagih biaya untuk percakapan itu:

> Gunakan hanya server CamCraft. Cantumkan alat-alatnya, lalu panggil `list_operation_types` dengan `{}`. Laporkan jenis operasi yang tersedia. Jangan impor, ubah, hasilkan, simpan, atau post apa pun.

Berhasil berarti ada daftar alat yang tidak kosong dan hasil yang berisi jenis operasi, parameter, dan nilai bawaan, bukan sekadar model yang mengatakan bahwa ia sudah terhubung. Dalam mode attached, panggil juga `get_job` dan bandingkan setting benda kerjanya dengan jendela yang terbuka. Ini bersifat hanya-baca. Dalam mode headless, pekerjaan independen yang kosong adalah hal normal. Kedua pemeriksaan itu tidak membuktikan bahwa program pemesinan aman. Jika gagal, gunakan [Diagnostik koneksi](@/guide/automate/mcp.md#connection-diagnostics). Untuk panel di dalam aplikasi, gunakan prompt hanya-baca tentang pekerjaan saat ini pada bagian penyiapan penyedianya di atas; konfigurasi klien eksternal tidak mengonfigurasi AI Chat.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

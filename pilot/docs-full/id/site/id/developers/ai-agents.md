+++
title = "Berkontribusi dengan agen AI"
description = "Memulai dengan Claude Code di CamCraft, alur dari issue hingga merge, dan apa yang kami pelajari saat menjalankan agen di beberapa mesin."
weight = 5
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Sebagian besar perubahan CamCraft ditulis oleh agen pengodean AI (Claude Code, Codex, dan lainnya) yang dijalankan kontributor di mesin mereka sendiri. Halaman ini membahas sisi praktisnya: cara memulai, bagaimana pekerjaan mengalir dari sebuah issue ke `main`, dan jebakan yang kami temui. Aturannya sendiri ada di [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); jika halaman ini dan `AGENTS.md` berbeda, `AGENTS.md` yang benar.

Pertanyaan dan koordinasi dilakukan di [CamCraft Discord](https://discord.gg/bBWjkAgX5).

## Satu jam pertama Anda

1. **Sapa kami** di [CamCraft Discord](https://discord.gg/bBWjkAgX5): mesin CNC apa yang Anda miliki, dan apa yang ingin Anda kerjakan.
2. **Yang Anda butuhkan:**
   - akun GitHub, dan [GitHub CLI](https://cli.github.com/) yang sudah login (`gh auth login`) - agen memakainya untuk membaca issue dan membuka PR;
   - [Rust](https://rustup.rs/) versi stable, dan `git`; di Linux, build GUI juga memerlukan `pkg-config`, `libwayland-dev`, `libxkbcommon-dev`, dan `libx11-dev` (nama paket Debian/Ubuntu);
   - agen pengodean AI. Claude Code memerlukan paket Claude berbayar atau kredit API; paket Pro cukup untuk memulai, sedangkan pemakaian yang lebih berat memerlukan paket Max. Agen lain (Codex dan sejenisnya) juga bisa digunakan - semuanya membaca `AGENTS.md` yang sama;
   - ruang disk kosong: sekitar 30 GB untuk memulai, ditambah ruang lagi untuk setiap worktree tambahan (lihat di bawah).
3. **Fork, clone, build:** fork `NeoTech/Camcraft` di GitHub, clone fork Anda, tambahkan repositori asli sebagai `upstream`, lalu lihat programnya berjalan:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Build pertama memakan waktu cukup lama; build berikutnya cepat. Skill `/fork-sync` menjaga `main` dan file proses di fork Anda tetap selaras dengan proyek.
4. **Cari issue pertama:** bug yang masih terbuka, belum diklaim, dan berlabel upaya kecil - [bug P3/P7, upaya rendah atau sedang](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Baca issue beserta komentarnya, lalu klaim dengan sebuah komentar.
5. **Minta agen Anda mengerjakannya:** di Claude Code, `/work-issue <number>` menjalankan seluruh alur di bawah ini. Baca PR draf buatannya sebelum Anda menandainya siap.

## Memulai dengan Claude Code

1. Instal [Claude Code](https://claude.com/claude-code) dan toolchain Rust stable, lalu fork dan clone repositorinya.
2. Jalankan Claude Code di dalam clone. Claude Code membaca `AGENTS.md` secara otomatis, dan skill proyek di `.claude/skills/` tersedia sebagai perintah slash:
   - `/work-issue` - klaim satu issue, buat branch dari `main` terbaru, perbaiki dengan uji pengunci (pinning test), jalankan gate cepat, buka PR draf.
   - `/gh-issues` - baca, ajukan, dan perbarui issue sesuai cara yang diharapkan proyek.
   - `/gate` - jalankan satu tingkat gate pengujian.
3. Opsional: CamCraft memiliki server MCP (`camcraft-cli mcp`), sehingga agen dapat mengendalikan dokumen CAM secara headless untuk mereproduksi bug atau memeriksa hasil ([AI dan otomatisasi](@/guide/automate/ai.md)).

Tugas pertama yang baik adalah issue `P3` atau `P7` dengan `effort:low` atau `effort:medium`. Bug (`P1`-`P3`) selalu paling diterima dengan senang hati.

## Dari issue ke `main`

1. **Lihat dulu apa yang sedang terbuka.** Sebelum mulai, cari di PR dan issue yang terbuka apakah ada perubahan yang sama: nomor lain untuk bug yang sama, atau PR yang mengubah file yang sama (`gh pr list --state open --json number,title,files`). Jika sudah ada yang menanganinya, beri komentar di sana alih-alih memulai salinan kedua - dua PR untuk satu perubahan tidak dapat keduanya masuk.
2. **Pilih dan klaim.** Issue yang terbuka adalah daftar pekerjaan, diurutkan menurut prioritas (`P1` lebih dulu; `P?` sedang ditunda, jangan disentuh). Klaim sebuah issue dengan menulis komentar `claimed: <who> · <plan>` - komentar adalah klaim. Baca komentarnya lebih dulu: klaim orang lain yang masih aktif berarti issue tersebut sudah diambil.
3. **Buat branch dari `main` terbaru**, satu issue per branch, idealnya satu git worktree per issue.
4. **Perbaiki dengan uji pengunci (pinning test)** - uji yang gagal sebelum perbaikan dan lulus sesudahnya. Jalankan gate cepat: `cargo xtask gate quick --base main`.
5. **Buka PR draf.** Isi PR diperiksa oleh peninjau, jadi sertakan semuanya sejak pertama kali:
   - apa yang berubah, hasil pembacaan (angka, sebelum dan sesudah), nama uji pengunci, dan apa yang *tidak* diuji;
   - `Changelog:` dengan satu baris (atau `none` untuk dokumentasi/uji);
   - `Fixes #N` (atau `Refs #N` untuk pekerjaan yang baru sebagian);
   - `Process change: yes` jika Anda mengubah file proses (`AGENTS.md`, `.claude/`, `xtask/`, skrip gate);
   - **tangkapan layar sebelum/sesudah** untuk setiap perubahan UI yang terlihat, sebagai gambar di branch khusus gambar pada fork Anda (jangan pernah di branch PR itu sendiri);
   - alasan untuk setiap biner uji tingkat atas yang baru (atau tambahkan uji tersebut ke suite yang sudah ada).
6. **Tandai PR siap** jika gate sudah hijau dan isi PR sudah lengkap.
7. **Tinjauan.** Peninjau proyek memeriksanya: mereka membuat build dari PR yang digabungkan dengan `main`, menjalankan uji yang tersentuh olehnya, dan membacanya berdasarkan aturan proyek. Perubahan yang dapat memengaruhi G-code yang di-post, tabrakan, simulasi, atau geometri mendapat tinjauan keselamatan yang lebih mendalam. Temuan disampaikan sebagai komentar PR; perbaiki di branch yang sama dengan push biasa (jangan pernah force-push).
8. **Merge.** Setelah tinjauan bersih, maintainer melakukan merge. Jika `main` sudah berubah dan PR Anda mengalami konflik, merge `main` ke branch Anda saat diminta - Anda tidak perlu mengejar setiap merge.

**Sebuah rangkaian dimulai dari bentuknya.** Jika sebuah fitur memerlukan beberapa PR bertumpuk, buka PR pertama lebih dulu dan nyatakan bahwa PR itu memulai sebuah rangkaian. Jika PR itu menetapkan bentuk yang menjadi dasar bagi yang lain (tipe, format file, API, field file proyek), PR itu mendapat tinjauan desain sebelum bagian-bagian berikutnya masuk - lebih murah daripada mengerjakan ulang lima PR.

Kelengkapan administrasi yang kurang (tangkapan layar, `Process change:`, `Changelog:`) adalah penyebab paling umum adanya putaran tinjauan kedua. Sepuluh detik untuk isi PR menghemat satu jam tinjauan ulang.

## Tips dan jebakan

- **Disk.** Setiap worktree memiliki `target/` sendiri: 10-25 GB untuk build normal, dan 150-200 GB setelah lane berat dalam mode release dijalankan di dalamnya. Hapus worktree setelah PR-nya di-merge (`git worktree remove`), dan pantau ruang kosong jika Anda menjalankan beberapa agen.
- **Cache kompilasi.** [sccache](https://github.com/mozilla/sccache) membuat worktree baru jadi murah: `cargo xtask gate` memakainya secara otomatis jika sccache ada di `PATH`. Jangan pernah mengatur `CARGO_TARGET_DIR` (hal itu merusak cache antar-worktree dan mencampur crate di antara build yang berjalan bersamaan). Jika build macet, server sccache mungkin tersangkut: jalankan `sccache --stop-server` lalu build lagi.
- **Satu gate per checkout.** Jangan melakukan pull atau berpindah branch di sebuah checkout selagi gate berjalan di sana; berikan worktree sendiri untuk setiap job yang berjalan bersamaan.
- **Perintah yang lama.** Build dan gate memakan waktu bermenit-menit. Jalankan di latar belakang (atau di subagen) alih-alih memblokir sesi.
- **Kegagalan yang bukan disebabkan oleh Anda.** Jika sebuah uji berat gagal, periksa dulu di `main` tanpa perubahan apa pun: kegagalan yang juga terjadi di `main` tidak menghalangi PR Anda.
- **Windows.** Repositori menetapkan akhir baris LF (`.gitattributes`). Uji UI GPU bisa tidak stabil pada laptop dengan GPU hibrida (dua adaptor grafis).
- **macOS.** Volume APFS bawaan tidak membedakan huruf besar dan kecil: uji yang membuat file dengan nama yang hanya berbeda pada huruf besar/kecil akan berperilaku berbeda di sana.

## Lebih dari satu komputer

Agen dapat diperluas dengan baik ke banyak mesin jika masing-masing menjalankan kumpulan job kecilnya sendiri:

- **Satu antrean per mesin.** Sebuah file teks berisi job (`work N`, `review N`, `fixup N`) dan jumlah maksimum job yang berjalan bersamaan; sebuah loop memulai job berikutnya saat ada slot yang kosong. Sebuah sesi koordinator mengisi antrean melalui SSH.
- **Satu worktree dan satu `target/` per job.** Direktori build yang dipakai bersama akan saling merusak.
- **Hindari pekerjaan ganda.** Sebelum memasukkan tinjauan atau perbaikan ke antrean, pastikan tidak ada mesin lain yang sedang menjalankan tinjauan atau perbaikan untuk PR dan commit yang sama. Dua peninjau dalam satu worktree akan saling menimpa.
- **Sesuaikan pekerjaan dengan mesinnya.** PR besar (gate dengan 1,000+ (seribu lebih) langkah uji) sebaiknya dijalankan di mesin tercepat; review kecil bisa dijalankan di mana saja.
- **Atur laju pemakaian langganan.** Beri setiap paket AI anggaran mingguan dan sebarkan pemakaiannya sepanjang minggu, agar satu hari yang sibuk tidak menghabiskannya; kirim pekerjaan murah (triase, penyisiran issue, riset) ke model yang lebih murah.

## Menggunakan subagen

- Biarkan **subagen** menjalankan gate, review, dan riset sementara sesi utama terus menyusun rencana; hasilnya kembali sebagai ringkasan singkat.
- **Jangan pernah mereview perubahan Anda sendiri** dengan agen yang menulisnya - reviewer independen menemukan hal yang tersembunyi oleh konteks si penulis.
- Gunakan **model yang lebih kuat untuk pekerjaan tingkat keselamatan** (lintasan pahat, post processor, simulasi, geometri) dan model yang lebih murah untuk pemeriksaan kelengkapan administrasi dan triase.
- Buat arahan untuk subagen secara spesifik: nomor issue atau PR, apa yang harus diperiksa, dan apa yang tidak boleh disentuh.

## Bukan programmer? Cara membantu tanpa agen

### Issue adalah daftar pekerjaan yang menunggu

Setiap pekerjaan di CamCraft adalah [GitHub issue](https://github.com/NeoTech/Camcraft/issues) yang terbuka: bug, fitur, riset, dokumentasi. Tidak ada roadmap terpisah. Artinya, daftar issue adalah tempat bantuan disalurkan, bahkan tanpa menulis kode:

- **Baca dan beri komentar.** "Saya juga mengalaminya, di <machine>, pada versi X" atau model yang memperlihatkan masalahnya membuat issue lebih mudah diperbaiki dan menaikkan prioritasnya.
- **Ajukan issue yang baik.** Gunakan templat (bug, lintasan pahat, UI/UX, fitur). Laporan bug yang baik memuat: apa yang Anda lakukan, apa yang terjadi, apa yang Anda harapkan, versi CamCraft, mesin dan kontroler Anda, serta file proyek (`.cc`) atau modelnya jika Anda bisa membagikannya. Satu masalah per issue.
- **Periksa perbaikan.** Jika sebuah issue menyatakan "fixed in PR #N" (diperbaiki di PR #N), mencobanya di mesin Anda dan mengomentari hasilnya adalah bantuan yang nyata.

### Berkontribusi dengan desain

Komponen uji sangat berharga: bentuk nyata menemukan bug nyata. Jika Anda mendesain komponen (di SolidCraft atau CAD apa pun):

- Bagikan model **milik Anda sendiri**, atau model yang lisensinya mengizinkan hal itu, pada issue tempat model tersebut memperlihatkan masalah (lampirkan STEP, atau proyek `.cc` yang memuatnya).
- Komponen yang "seharusnya mudah tetapi CamCraft menolaknya atau salah potong" adalah jenis yang terbaik. Sebutkan apa yang Anda harapkan terjadi.
- Jangan unggah CAD dari vendor atau model unduhan yang lisensinya melarang pembagian; sebagai gantinya, jelaskan bentuknya.

## Saya punya mesin CNC - bagaimana cara membuatnya berfungsi di CamCraft?

1. **Periksa apa yang sudah ada.** CamCraft menyertakan file mesin di [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) dan post processor (dialek G-code) di [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak, dan lainnya. Jika dialek kontroler Anda ada di sana, pilih file mesin yang mirip dan atur jarak gerak maksimum sumbu Anda - Anda bisa mulai hari ini.
2. **Jika mesin CNC Anda belum ada**, buka issue (atau tanyakan di Discord) berjudul `Machine: <make model>` dengan:
   - kontroler dan versinya (misalnya "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - jarak gerak maksimum sumbu di X, Y, dan Z, serta inci atau mm;
   - rentang putaran spindel, pengganti pahat atau penggantian manual, cairan pendingin, probe;
   - titik nol benda kerja mana yang Anda gunakan (G54...);
   - program pendek yang sudah diketahui diterima oleh kontroler, yang Anda tulis secara manual atau Anda ambil dari manual kontroler.
3. **Potong pertama adalah potong udara (air cut).** Jalankan setiap program baru di atas komponen (atau di simulator kontroler) sebelum Anda mulai potong logam atau kayu, dan laporkan apa yang dilakukan kontroler - alarm, baris tempatnya berhenti, apa pun yang tidak terduga.

## Clean room: apa yang boleh dan tidak boleh kami gunakan

CamCraft adalah proyek clean-room: ia dibangun hanya dari standar publik, manual kontroler dan mesin, pengetahuan pemesinan umum, dan pengujian kami sendiri - tidak pernah dari kode atau keluaran produk CAM lain. Hal itu menjaga proyek ini tetap bebas digunakan dan dibagikan. Dalam praktiknya:

- **Kami terima:** model dan file proyek milik Anda sendiri; program yang Anda tulis secara manual; manual kontroler dan mesin; referensi G-code publik (RS-274, ISO 6983); hasil pengukuran dan foto dari mesin Anda sendiri.
- **Mohon jangan kirim:** G-code atau post processor yang dihasilkan oleh program CAM lain (misalnya Fusion 360 atau HSMWorks), tool library (daftar pahat tersimpan) dari program tersebut, tangkapan layar kotak dialognya, atau teks yang disalin dari bantuannya. Bahkan sebagai contoh "beginilah seharusnya tampilannya", kami tidak boleh membacanya. Sebagai gantinya, jelaskan perilaku yang Anda inginkan dengan kata-kata Anda sendiri.

## Agen Anda membantu lebih dari sekadar kode

Tanyakan kepadanya, dengan bahasa sederhana, setiap kali ada yang menghambat:

- **Jelaskan suatu langkah.** "Apa yang diminta komentar review ini dari saya?", "Apa arti pesan kesalahan ini?", "Pandu saya memahami issue ini."
- **Tangkapan layar.** Agen dapat memangkas tangkapan layar ke bagian yang penting, atau me-render panel CamCraft secara headless melalui harness uji UI - berguna untuk gambar sebelum/sesudah yang diperlukan oleh perubahan UI.
- **Tuliskan.** Ubah apa yang Anda lihat menjadi laporan bug, deskripsi PR, atau komentar yang jelas, dengan rincian yang dicari reviewer.
- **Membaca manual untuk Anda.** Mencari bagian yang penting dari manual kontroler Anda, atau memeriksa program G-code pendek baris demi baris.
- **Periksa sebelum mengirim.** "Apakah isi PR saya sudah memuat semua yang diinginkan reviewer?"

## Jika ada yang tidak jelas

1. Tanyakan dulu kepada agen Anda - ia sudah membaca aturan proyek.
2. Bertanyalah di [Discord CamCraft](https://discord.gg/bBWjkAgX5). Tidak ada pertanyaan yang terlalu sepele.
3. Jika halaman ini atau panduannya tidak jelas, itu adalah bug: sampaikan di Discord atau buka issue. Kami lebih memilih memperbaiki dokumentasi daripada kehilangan seorang pembantu.

## Kami semua sukarelawan

Semua orang di sini menyumbangkan waktunya sendiri, dan setiap bantuan berarti: komentar, pengujian di mesin Anda, perbaikan salah ketik, model yang memperlihatkan bug, PR. Bersabarlah - review bisa memakan waktu beberapa jam atau satu hari. Bersikaplah baik - berprasangka baiklah, ucapkan terima kasih, dan tujukan masukan pada pekerjaannya, bukan orangnya. Pembantu baru selalu disambut.

## FAQ

**Saya tidak menguasai Rust. Apakah saya tetap bisa membantu?** Ya. Agen yang menulis kode Rust; Anda mengarahkannya, membaca apa yang menurut laporannya sudah dikerjakan, dan memeriksa apakah hasilnya melakukan apa yang diminta issue. Banyak bantuan yang sama sekali tidak memerlukan kode: menguji build pada mesin dan kontroler Anda yang sebenarnya, mengirim model dan G-code yang bermasalah, memeriksa post processor terhadap manual kontroler Anda, mencoba sebuah rilis dan menyampaikan apa yang membingungkan Anda, atau menyempurnakan panduan.

**AGENTS.md itu panjang. Apakah saya harus membacanya?** Tidak - agen Anda yang membacanya. Mulailah dengan "Satu jam pertama Anda" di atas. Jika sebuah review meminta sesuatu, komentarnya menjelaskan apa dan mengapa.

**Saya khawatir akan merusak sesuatu.** Anda tidak bisa merusak `main`: setiap perubahan melewati PR, review, dan pengujian, dan tidak ada yang sampai ke mesin tanpa melalui itu. Draft PR yang tidak berlanjut tidak menimbulkan kerugian apa pun; tutup saja dan coba issue lain.

**Agen saya melenceng ke arah yang salah.** Hentikan, lihat apa yang diubahnya (`git diff`), lalu arahkan kembali atau mulai lagi di branch baru. Jaga agar issue tetap kecil: satu bug, satu PR.

**Berapa biayanya, dan berapa lama waktunya?** Perbaikan kecil biasanya berupa satu sesi agen dan satu atau dua jam perhatian Anda yang tersebar dalam satu hari (review berlangsung sementara Anda mengerjakan hal lain). Pada awalnya pilih issue `effort:low` atau `effort:medium`; issue tersebut paling sedikit memakai paket AI Anda.

**Komputer saya kecil atau lambat.** Kerjakan satu issue pada satu waktu dalam satu worktree, pasang sccache, dan hapus worktree setelah PR-nya di-merge. Menguji dan melaporkan sama membantunya dengan menulis kode.

**Saya punya mesin CNC tetapi tidak punya lingkungan pengembangan.** Pemilik mesin CNC termasuk pembantu yang paling berguna: kontroler nyata menangkap hal yang tidak bisa ditangkap oleh pengujian. Lihat "Saya punya mesin CNC" di atas, dan sampaikan di Discord apa yang Anda miliki; kami mengirim program kecil untuk diperiksa (selalu lakukan potong udara atau dry-run terlebih dahulu).

**Saya kewalahan. Harus mulai dari mana?** Sapa kami di Discord dan ceritakan apa yang Anda miliki dan apa yang Anda sukai. Seseorang akan menunjukkan satu hal kecil untuk Anda. Setiap kontributor di sini memulai dengan satu issue kecil.

## Tempat berdiskusi

- [Discord CamCraft](https://discord.gg/bBWjkAgX5) - pertanyaan, mesin uji, koordinasi.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft dan SolidCraft, pasangan CAM dan CAD sumber terbuka, dengan tautan ke situs, GitHub, dan dasbor status masing-masing proyek.

Terima kasih kepada panduan kontributor SolidCraft, yang gagasannya tentang "lihat dulu apa yang sedang terbuka", "berjalan dalam hitungan menit", dan "PR pertama dari sebuah seri" kami adaptasi di sini (Apache-2.0).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

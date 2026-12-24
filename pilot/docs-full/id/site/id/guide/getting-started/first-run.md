+++
title = "Menjalankan pertama kali"
description = "Jendela, ribbon, dan lintasan pahat pertama."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Mencobanya di browser lebih dulu

Jika rilis situs ini memiliki versi browser, [CamCraft di browser](@/app.md) membukanya tanpa perlu memasang apa pun (diperlukan browser dengan WebGL2: Chrome, Firefox, Edge, atau Safari versi terkini), sehingga Anda dapat melihat-lihat jendela yang dijelaskan di bawah; jika tidak ada, halaman itu menyatakannya, dan halaman depan menyebutkan mana yang berlaku. Versi browser membuka model atau proyek dengan pemilih file milik browser. Save dan Save As mengunduh proyek. Post mengunduh program jika Output disetel ke satu program gabungan; satu file untuk setiap operasi ditolak. Lembar setting benda kerja, daftar pahat, STL benda kerja hasil pemesinan, dan ekspor pustaka pahat juga diunduh sebagai file. Perintah file yang memerlukan folder atau pemilih yang belum dimiliki browser (file terbaru, file tema, file fixture dan pustaka fixture, serta beberapa ekspor seperti file inspeksi Agie, DXF profil, dan file pemegang pahat) ditampilkan abu-abu, atau ditolak dengan alasannya di baris status. Untuk pekerjaan sungguhan, pasang [versi desktop](@/guide/getting-started/install.md).

## Jendela

Pintasan di halaman ini ditulis dengan Ctrl. Di macOS, tekan Cmd sebagai gantinya (Cmd+N, Cmd+O, dan seterusnya): di sana CamCraft mengikatnya ke tombol command.

- **Bilah aplikasi** adalah strip gelap di bagian paling atas. Di sisi kirinya terdapat nama CamCraft dan menu **File**, **Edit**, **View**, **Operations**, **Window**, dan **Help**; lalu aksi cepat **Save**, **Undo**, dan **Redo**, tombol **Home** (halaman awal, lihat di bawah), dan sebuah tab untuk dokumen yang terbuka dengan tombol tutup. Di sisi kanannya terdapat **Donate**, **Feedback**, **Help**, dan **Settings**. Setiap menu dibangun dari tabel perintah yang sama dengan ribbon, sehingga satu perintah hanya ada di satu menu, dan baris yang membuka dialog diakhiri dengan "…". **Operations** memuat Setups, Stock, dan Origin, satu submenu untuk setiap bagian operasi, Generate, serta Simulate, Paths, dan Deviate. **View** memiliki submenu **Panels** (menampilkan atau menyembunyikan panel browser, properties, machines, dan AI Chat, panel setups, reset layout) dan submenu **Theme** (tema-tema, **Browse…**, dan mode penglihatan warna). Jika jendela terlalu sempit, menu yang tidak muat dipindahkan ke balik menu **More**.
- **Ribbon** adalah kartu di bawah bilah aplikasi. Tab-tabnya mengikuti urutan pekerjaan: **Setup**, satu tab untuk setiap bagian operasi yang dapat dijalankan mesin, **Simulate**, dan **Post**. Mesin frais memiliki Setup, 2D, 3D, Drill, Multi-axis, Simulate, dan Post; mesin bubut memiliki Setup, Drill, Turn, Simulate, dan Post. Membuka suatu operasi akan memilih tab bagiannya. Setiap grup memiliki nama di bawah tombol-tombolnya (di tab Setup: File, Setup, Edit, dan View; di tab bagian: Create, Toolpath, Inspect, dan Output; di Simulate: Playback, Stock, dan View; di Post: Output dan File). Klik nama grup untuk membuka menu berisi semua perintah grup tersebut. Pada jendela dengan tinggi minimal 800 poin, tombol-tombol memiliki label; pada jendela yang lebih rendah, baris hanya menampilkan ikon, dan tip setiap tombol menyebutkan perintahnya. Pada jendela yang sempit, tombol-tombol menjadi lebih sempit, lalu satu grup dilipat menjadi satu tombol, kemudian masuk ke menu **»** di ujung baris; tidak ada perintah yang dihilangkan. Tombol Left dan Right berpindah antar-tab.
  - **Setup:** grup File memiliki {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (mengimpor model, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (proyek, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S), dan **Save As** (Ctrl+Shift+S). Grup Setup memiliki {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (titik nol benda kerja), dan {{ <icon name="tools" /> }} **Tools**. Grup Edit memiliki **Undo** (Ctrl+Z) dan **Redo** (Ctrl+Y). Grup View memiliki **Panels** dan **Theme**. **Panels** menampilkan atau menyembunyikan Browser, Properties, Machines, dan AI Chat. **Panel setups...** menyimpan susunan panel; **Reset layout** memulihkan tata letak bawaan.
  - **Mode mesin** (Milling (frais), Turning (pembubutan), Mill-turning (frais-bubut)) adalah satu tombol di sisi kiri baris tab. Klik tombol itu, lalu sebuah baris, untuk mengganti ruang kerja.
  - **Tab operasi** bergantung pada mode mesin. Mode frais memiliki **2D**, **3D**, **Drill**, dan **Multi-axis**; mesin bubut memiliki **Turn**. Grup Create memuat daftar operasi. Klik kanan sebuah operasi untuk menyematkannya (maksimal empat sematan). Grup Toolpath memiliki {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) dan **Delete**. Inspect memiliki {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M), dan {{ <icon name="act-frame-all" /> }} **Frame** (F). Output memiliki **Post** (Ctrl+P).
  - Tab bagian menampilkan operasinya dalam satu baris. Jika tab terlalu sempit, operasi-operasi terakhir dilipat ke balik pintu **More** yang memuat semuanya. Operasi yang berwarna abu-abu menjelaskan alasannya di tooltip-nya.
  - **Simulate:** putar lintasan pahat dengan **Simulate**, bandingkan benda kerja hasil pemesinan dengan **Deviate**, tampilkan **Paths**, atau bingkai adegan dengan **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** menulis program; **Save** dan **Save As** menyimpan proyek.
  - **Search commands** adalah kolom di ujung kanan baris tab. Tekan **S** (saat tidak ada kolom teks yang sedang menerima ketikan keyboard) atau klik kolom itu, ketik sebagian dari nama, tab, grup, atau jalur menu, lalu tekan Enter atau klik sebuah baris untuk menjalankan perintah, di tab mana pun perintah itu berada. Perintah yang tidak dapat dijalankan saat ini ditampilkan abu-abu dalam daftar.
  - **Fold** melipat ribbon menjadi baris tabnya saja sehingga tampilan mendapat tambahan ruang sebesar baris perintah; **Open** mengembalikannya. CamCraft menyimpan pilihan tersebut untuk saat dijalankan berikutnya.
- **Browser** memuat daftar isi dokumen: model {{ <icon name="tree-part" /> }}, setting benda kerja {{ <icon name="tree-setup" /> }} beserta benda kerja {{ <icon name="tree-stock" /> }}, mesin {{ <icon name="tree-machine" /> }}, post {{ <icon name="act-post" /> }}, fixture {{ <icon name="tree-fixture" /> }} dan pahat {{ <icon name="tools" /> }}, serta operasi {{ <icon name="tree-op-group" /> }}.
  - Setiap baris operasi memiliki kata status: **current**, **never** (belum dibuat), **stale**, **review**, **refused** (post menolaknya), atau **blocked**. Baris yang tenang atau berperingatan menampilkan katanya di ujung baris; baris stale atau review, atau baris yang memiliki peringatan, juga diberi tanda peringatan. Baris yang refused atau blocked, atau yang pembuatannya gagal, diberi tanda kesalahan dan tombol "Show ... in Issues" (dengan nama operasi) sebagai pengganti kata tersebut. Tombol itu membuka kartu Issues pada barisnya, tempat alasannya dijelaskan. Teks yang muncul saat kursor diarahkan diawali dengan kata status dan jenis operasi, serta memuat peringatan baris tersebut.
  - Baris dilipat dengan panahnya, dan ikon mata pada sebuah baris menyembunyikan atau menampilkannya. Tombol radio pada baris setting benda kerja menjadikannya setting benda kerja yang aktif. Seret sebuah operasi untuk mengubah urutan program: menjatuhkannya pada 30 persen bagian atas sebuah baris menempatkannya sebelum baris itu, dan menjatuhkannya pada bagian selebihnya menempatkannya sesudah baris itu.
  - Keyboard berfungsi di pohon: tombol panah berpindah antarbaris, Left dan Right melipat dan membuka lipatan, Enter membuka baris seperti halnya klik, dan F2 mengganti nama grup model.
  - Pahat milik dokumen diurus di jendela **Tool library** - sel Tools pada ribbon, atau menu View di Browser ini: jendela itu mencantumkan setiap pahat serta membuka, mengedit, dan menghapus pahat. Di bawah sebuah setting benda kerja, **Tools in this setup** mencantumkan pahat yang digunakan oleh operasi pada setting benda kerja itu, beserta nomor pahatnya.
  - Baris Machine menampilkan **not set** dengan tanda peringatan jika setting benda kerja tidak memiliki mesin; satu klik membuka halaman mesin.
  - Selama program belum memiliki operasi, petunjuk di bagian bawah browser berbunyi "Setup first: machine, stock and work zero, then the operations in program order." (Setting benda kerja dahulu: mesin, benda kerja, dan titik nol benda kerja, lalu operasi menurut urutan program.)
  - Status, jumlah peringatan, dan jumlah penolakan post yang sama ditampilkan di pita Properties, pil, baris browser, dan baris status. Operasi yang ditolak oleh post tidak pernah menampilkan "OK" atau "up to date" (mutakhir).
- **Panel properti** menampilkan halaman dari apa pun yang Anda pilih. Untuk sebuah pahat, panel ini menampilkan pengaturan pahat tersebut; penelusuran daftar pahat dilakukan di jendela **Tool library** yang terpisah (lihat [Pahat](@/guide/set-up/tools.md)).
- **Viewport** menampilkan model, benda kerja, lintasan pahat, dan simulasi. Viewport adalah ruang yang tidak ditempati oleh kartu browser dan kartu properti, dan digambar di bawah kartu-kartu itu. Viewport tidak memiliki bilah tab.
- **Pesan** ditampilkan sebagai pemberitahuan kecil di kanan bawah viewport. Pesan biasa hilang setelah beberapa detik; penolakan atau peringatan tetap ada sampai Anda menutupnya. Post yang ditolak dan impor yang gagal juga tetap tercantum di kartu **Issues**.
- **Strip status** di bagian bawah menampilkan tiga chip di sebelah kanan: **satuan**, **titik nol** yang digunakan post pada setting benda kerja (misalnya G54, atau `preset 1` pada post Heidenhain), dan **post**. Arahkan kursor ke sebuah chip untuk membaca keterangannya. Strip ini tidak menampilkan jumlah operasi. **Regenerate all stale** berjalan di latar belakang dengan kartu kemajuan dan **Cancel**, dan jendela tetap dapat digunakan.

### Kartu, lipatan, dan pil

Browser, panel properti, dan panel lainnya berupa kartu dengan sudut membulat, celah kecil di antaranya, dan bayangan lembut. Ruang kerja berjalan pada host panel SolidCraft: Anda dapat membuka, menutup, melipat, mengubah ukuran, menumpuk, dan mengapungkan kartu, serta menyimpan tata letaknya sebagai susunan panel (**View > Panels**). Susunan panel yang disimpan oleh build lama dikonversi saat dimuat. Susunan yang tidak dapat dikonversi ditolak dengan menyebutkan namanya, dan tata letak bawaan tetap dipakai; pemuatan tidak pernah menulis ulang file yang tersimpan, sehingga build lama masih dapat membacanya.

Lipat sebuah kartu samping, dan kartu itu tetap di tempatnya sebagai strip judulnya: pegangan, judul beserta statusnya dalam bentuk teks, dan panah untuk membentangkan, di bagian atas kolomnya dan selebar kartu yang terbuka. Sisa kolom diberikan kepada tampilan. Satu klik pada panah membuka kembali kartu di tempat dan ukuran yang sama. Klik atau seretan pada strip yang terlipat tidak memilih atau memutar pandangan di tampilan. Lipatan adalah keadaan tampilan: lipatan bukan perintah dan tidak menambahkan apa pun ke Undo.

### Di viewport

- **Pil Display** di bagian tengah bawah adalah toolbar viewport. Pil ini memuat **Display** dan, secara bawaan, kontrol tampilan: tampilan depan, atas, kanan, dan isometrik, orbit, pan, zoom, dan fit all. Lintasan pahat dan sakelar wireframe tidak ada di bilah bawaan. Tampilkan lintasan pahat dengan **Paths** di grup Inspect pada ribbon, dan pilih tampilan wireframe di menu Display, di bawah **Display mode**. Anda dapat mengembalikan kedua tombol itu ke bilah. Klik kanan toolbar, atau buka **Settings > Viewport toolbar**, untuk menambahkan tombol (tampilan lain, proyeksi, lintasan pahat, wireframe, Generate, Simulate, Post), menghapus tombol, memindahkan tombol ke kiri atau ke kanan, atau memulihkan tombol bawaan. Bilah ini memuat paling banyak 12 tombol. Pilihan tersebut disimpan untuk Anda, bukan di dalam proyek. Alat lainnya (Move, Rotate, pick through, Orbit, Pan, Zoom, sumbu dunia, proyeksi) ada di menu Display, di grup **Tools** di bagian atasnya. Pada tampilan yang sempit, pil menyusut menjadi tombol Display saja, dan menunya mencantumkan tombol-tombol toolbar sebagai baris. Pil tetap terlihat sampai tampilan selebar 128 poin dan setinggi 260 poin; di bawah ukuran itu, tampilan tidak menampilkan pil maupun kompas tampilan.
- **Measure features** (sebuah baris pada grup **Look at** di menu Display, tombol **I**, atau **Measure** di Search commands) membuka panel **Measure**. Baris itu dicentang selama alat ini aktif; pilih baris itu atau tekan **I** lagi untuk menutup alat. Klik sebuah muka, tepi, atau titik pada komponen, fixture, atau benda kerja: satu pilihan membaca fiturnya (tinggi, luas, dan normal sebuah muka, diameter dan kedalaman sebuah lubang, panjang sebuah tepi, X Y Z sebuah titik), dan pilihan kedua menambahkan dX, dY, dZ, jarak lurus, dan, untuk dua muka datar yang sejajar, celah di antaranya. Hasil pembacaan dinyatakan dalam WCS setting benda kerja yang aktif (bawaan) atau dalam World, dan menyebutkan seberapa teliti jala model tersebut. Pengukuran tidak mengubah apa pun dan tidak menambahkan langkah undo. Melalui MCP, `measure` memberikan hasil pembacaan yang sama.
- **Baris petunjuk** di bawah pil menyebutkan input yang aktif. Saat diam, baris ini mencantumkan aksi mouse. Gestur layar sentuh menampilkan ketukan, orbit dengan satu jari, pan dengan dua jari, dan zoom cubit. Gestur trackpad presisi menampilkan pan dan zoom cubit. Baris ini juga menyebutkan mode kamera selama penyeretan berlangsung.
- **Keterangan ketinggian** di kiri atas mencantumkan ketinggian dari operasi yang terbuka, masing-masing dengan warna dan nilainya. Ketinggian Z ditampilkan di tampilan sebagai bidang datar. Pada operasi putar, ketinggian yang berupa radius ditampilkan sebagai silinder tembus pandang mengelilingi sumbu rotasi, dan nilainya diawali dengan "R".
- **Keterangan Move types** di kiri atas mencantumkan jenis gerakan dari lintasan pahat yang ditampilkan di tampilan (Feed atau asutan, Plunge, Rapid atau gerakan cepat), masing-masing dengan warna jalurnya. Keterangan ini muncul saat jalur ditampilkan, dan pada tab Simulate. Keterangan ini memberi tempat kepada keterangan ketinggian selama grup Heights pada sebuah operasi terbuka, sehingga kedua kartu tidak pernah muncul bersamaan.
- **Panah arah** pada jalur adalah panah kecil berisi penuh dengan warna kedua (hijau kebiruan pada viewport gelap). Ukurannya tetap kurang lebih sama pada setiap tingkat zoom, dan jalur yang panjang memiliki satu panah untuk satu rentang asutan yang panjang.
- **Kompas tampilan** di kanan atas tampilan memiliki enam ujung sumbu. Klik sebuah ujung untuk melihat sepanjang sumbu itu; klik lagi untuk melihat dari sisi yang berlawanan. **Home** membingkai seluruh adegan, dan seretan pada kompas memutar pandangan mengelilingi model. Tampilan isometrik adalah tombol **Iso** pada toolbar. Keterangan di bawah kompas menyebutkan titik nol yang aktif dan tampilannya.
- **Tampilan bawaan** melihat dari sisi operator, dari depan dan atas (+X, -Y, +Z).
- **WCS page** menyebutkan, dalam teks hover pada tombol seperempat putaran yang berwarna abu-abu, mengapa tombol itu tidak aktif. Baris Flip X, Flip Y, dan Flip Z terlihat seperti tombol.

### Tampilan dan kontras

Antarmuka menggunakan palet SolidCraft, jenis huruf IBM Plex, dan aturan kontrasnya: teks isi memiliki keterbacaan sekurang-kurangnya 4.5:1 dan label sekunder sekurang-kurangnya 3:1 pada tema bawaan. Tab operasi yang terbuka dan tombol utama yang aktif menggunakan warna isian aksen yang lebih gelap agar labelnya memenuhi aturan itu. Pil **Donate** adalah kontrol bilah aplikasi biasa, dengan warna bilah itu sendiri, sehingga **Generate** tetap menjadi satu-satunya aksi utama. Peringatan, kesalahan, dan keberhasilan tetap memakai warnanya sendiri. Jendela, dialog, dan menu memiliki garis tepi setipis rambut, sudut yang lebih bulat, dan bayangan, dan kontrol formulirnya (kotak centang, tombol, daftar tarik-turun, bidang angka) berasal dari kit; bidang angka yang Anda tinggalkan tanpa mengetik tetap mempertahankan nilai persisnya.

Arahkan kursor ke tombol ribbon mana pun untuk membaca fungsinya. Operasi yang berwarna abu-abu menyebutkan alasannya dalam tooltip, misalnya "No tool yet - add one (Setup > Tools)" (belum ada pahat) atau "No stock yet - set up stock first (Setup > Stock)" (belum ada benda kerja; tentukan dahulu).

Semua pintasan keyboard dan gestur mouse, untuk Windows, Linux, dan macOS, ada di halaman [Keyboard dan mouse](@/guide/getting-started/keyboard-and-mouse.md).

### Halaman awal

Saat Anda menjalankan CamCraft tanpa menyebut nama file, CamCraft membuka kembali proyek yang terbuka saat terakhir kali aplikasi ditutup dengan normal jika **Reopen the last project at start** aktif (Settings > Appearance). Jika tidak, CamCraft menampilkan halaman awal sebagai pengganti panel-panel. Halaman ini memuat daftar proyek terbaru Anda, dengan yang paling baru di urutan teratas. Klik sebuah proyek untuk membukanya. File proyek yang sudah tidak ada di tempatnya ditampilkan berwarna abu-abu dan ditandai **(missing)**; arahkan penunjuk ke atasnya untuk melihat lokasi sebelumnya. Halaman ini juga memiliki **Open project…**, **New project**, dan **Back to the project**.

Tombol **Home** pada bilah aplikasi menampilkan kembali halaman tersebut kapan saja. Tekan lagi tombol itu, atau pilih **Back to the project**, untuk kembali ke dokumen Anda. Halaman ini tertutup sendiri ketika dokumen berganti, misalnya saat sebuah proyek dibuka. Membuka proyek dari halaman ini akan bertanya terlebih dahulu jika ada perubahan yang belum disimpan, seperti pada setiap pembukaan proyek. Ribbon menampilkan nomor versi jika ada ruang.

### Membuka proyek contoh

Paket rilis menyertakan proyek contoh dalam folder `examples` di samping program. Pilih {{ <icon name="file-import" /> }} **Open** pada grup File di tab **Setup**, lalu **Open example**, dan pilih sebuah proyek. Daftar tersebut menampilkan file proyek (`.cc` dan `.camproj`) di folder itu menurut urutan nama. Jika folder tidak berisi satu pun, entrinya bertuliskan **No example projects**. Entri tersebut tidak ada jika foldernya tidak ditemukan dan pada build peramban. Membuka contoh akan bertanya terlebih dahulu jika ada perubahan yang belum disimpan, seperti pada setiap pembukaan proyek.

### Membuka file dari baris perintah

Program eksekusi desktop menerima satu file pada baris perintah:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

File model akan diimpor; file proyek akan dibuka. Opsi dapat disertakan bersama path file. File yang tidak dapat dibaca, ekstensi yang tidak dikenal, atau beberapa path file akan memunculkan pesan status `open refused` dan menyisakan proyek kosong. Lihat [Baris perintah](@/guide/automate/cli.md#open-a-file-in-the-window) untuk ekstensi yang didukung dan perbedaannya dengan alat headless. Pembukaan secara headless atas proyek yang file model tertautnya berubah sejak penyimpanan terakhir tetap membuka proyek tersebut: file yang berubah diimpor lagi, dan pembukaan itu tidak dihitung sebagai gagal.

### Yang Anda lihat setelah membuka dokumen

Membuka dokumen akan mengarahkan kamera sehingga komponen dan benda kerja yang dibuka terbingkai, jadi gerakan orbit berputar mengelilingi komponen dan bukan mengelilingi target tampilan lama. Tekan F untuk membingkai ulang kapan saja. Pada mesin bubut, viewport menempatkan sumbu spindel dari kiri ke kanan dengan eretan melintang di atas (mill-turn, yaitu mesin bubut dengan pahat berputar bertenaga, tetap memakai tampilan frais). Ini hanya mengubah tampilan, bukan titik nol kerja atau program hasil post-processor.

### Pemberitahuan pembaruan

Aplikasi desktop memeriksa GitHub Releases saat dijalankan, paling banyak sekali dalam 24 jam. Jika menemukan versi yang lebih baru, **Update available: vX.Y.Z** muncul di ribbon. Pilih tulisan tersebut untuk membuka catatan rilis di peramban Anda. Untuk mematikan pemeriksaan saat aplikasi dijalankan, hapus centang **Check for updates** di **Settings**.

### About

**Settings** memiliki bagian **About**: apa itu CamCraft, tautan pengelola dan repositori, **Version**, **Build time**, dan **Source commit** dari build tersebut, tautan ke pemberitahuan pihak ketiga dan lisensi CamCraft, serta daftar **Contributors** berisi nama login GitHub publik. Daftar ini disimpan di dalam build dan tampil secara offline; build yang tidak memilikinya akan menyatakan hal itu. Bot, pengelola, dan login yang ada pada daftar opt-out tidak dicantumkan. CamCraft tidak berafiliasi dengan Autodesk, pemilik merek dagang HSMWorks.

### Tema dan pembaca layar

Ribbon, judul grupnya, tab operasi, dan pohon browser mengambil ukuran dan warnanya dari tema, sehingga teks dan ikon terbaca jelas baik di Horizon Day maupun Teal Night. Baris browser, tombol mata (tampil/sembunyi) pada baris tersebut, dan baris menu konteks memiliki label aksesibilitas, sehingga pembaca layar atau pengujian otomatis dapat menyebut namanya.

Daftar tema pada halaman **Appearance** di **Settings** memuat **Dark** dan **Light** terlebih dahulu, lalu tema bawaan bergaya SolidCraft, seperti Nord, Gruvbox, Tokyo Night, dan SolidCraft 95. Daftar tema ringkas (**View > Theme** dan tombol tema di ribbon) diakhiri dengan **More themes…**, yang membuka halaman tersebut. Tema mengubah jendela, menu, dan panel; tampilan 3D tetap memakai latar Dark atau Light, sehingga lintasan pahat, gerakan, dan peringatan terbaca sama di setiap tema. **Browse…** memuat file tema dalam format CamCraft sendiri atau dalam format tema SolidCraft. Tema yang tidak dapat dibaca oleh mode penglihatan warna yang aktif akan ditolak saat dipilih, dengan pesan yang menyebut nama tema itu ("theme not selected: ..."), dan tidak ada yang berubah.

### Tebal garis dan anti-aliasing

Buka **Settings** pada bilah aplikasi, lalu pilih **Graphics** untuk mengatur cara viewport menggambar:

- **Line width** (1, 1.5, 2 atau 3 pt; 1.5 adalah bawaan) mengatur tebal garis lintasan pahat, bidang ketinggian, garis kontur, dan sumbu. Garis-garis ini selalu memiliki tepi yang halus.
- **Anti-aliasing** (Off, 2x atau 4x; 4x adalah bawaan) menghaluskan tepi model dan benda kerja. 4x memakai memori grafis paling banyak; turunkan pada cip grafis terintegrasi yang lambat. Nilai yang tidak disediakan oleh perangkat grafis tetap ditampilkan, tetapi tidak dapat dipilih.

Kedua pilihan tersebut disimpan untuk saat aplikasi dijalankan berikutnya.

Jendela **Settings** memiliki daftar halaman di sebelah kiri dan kolom pencarian yang dapat menemukan pengaturan di semua halaman. Suatu pilihan langsung terlihat hasilnya, tetapi baru disimpan ketika Anda mengklik **Apply** atau **OK**. **Cancel**, atau Esc, membatalkan semua perubahan. **Restore page defaults** mengembalikan halaman yang sedang terbuka ke nilai bawaannya. Pengaturan tidak tercatat dalam riwayat undo.

## Kartu Issues

**Issues card** adalah jendela informasi dan kesalahan di bawah tampilan. Ini adalah kartu pada panel host seperti kartu lainnya, sehingga Anda dapat menambatkan, melipat, dan mengapungkannya. Pada tata letak baru, kartu ini awalnya tertutup, dan kartu yang tertutup ditampilkan sebagai pil. Baris tabnya memiliki tiga tab: **Issues**, dengan jumlah masalah yang masih terbuka; **Jobs**, dengan jumlah proses generate yang sedang berjalan dan yang menunggu; serta **Checks**. Kartu ini terbuka pada tab Issues.

### Issues

Tab Issues memiliki satu baris untuk setiap masalah yang masih terbuka. Setiap baris adalah sebuah kartu laporan: judulnya adalah penyebab dalam satu kalimat, subjudulnya adalah kata untuk tingkatnya (failed, stale, review, atau note), dan baris itu memiliki satu tombol perbaikan. Bentangkan baris untuk melihat detailnya; **Copy details** menyalin seluruh penyebab, dan penyebab itu juga ada pada teks yang muncul saat penunjuk diarahkan ke baris. Tombol **Report** pada kartu membuka jendela untuk melaporkan masalah. Tombol **Delete** pada kartu tidak menghapus apa pun: suatu masalah hilang ketika penyebabnya sudah diperbaiki, dan baris status menyatakan hal itu. Baris failed berada paling atas, dan angka pada tab menghitung semua baris.

| Penyebab | Tombol | Fungsinya |
|---|---|---|
| Pahat tidak sesuai untuk operasi tersebut | **Choose tool** | Membuka halaman operasi pada baris Tool (pahat) |
| Post-processor menolak operasi tersebut | **Show warnings** | Membuka halaman operasi |
| Proses generate terakhir untuk operasi tersebut gagal (status Failed yang tersimpan, lihat [Membaca penolakan](@/guide/reference/refusals.md)) | **Regenerate** | Men-generate ulang operasi tersebut, seperti yang dilakukan tombol Generate pada operasi itu |
| Sebuah jendela **Post refused** sedang terbuka | **Show refusal** | Membawa jendela tersebut ke depan |
| Lintasan pahat sudah usang | **Regenerate** | Men-generate ulang operasi tersebut, seperti yang dilakukan tombol Generate pada operasi itu |
| Operasi memiliki peringatan yang perlu dibaca | **Show warnings** | Membuka halaman operasi |
| Operasi hanya memiliki catatan gerakan masuk | **Show warnings** | Membuka halaman operasi |
| Suatu setting benda kerja belum memiliki mesin | **Choose machine** | Membuka halaman Machine milik setting benda kerja tersebut |

Operasi yang belum pernah di-generate tidak memiliki baris; browser menampilkannya sebagai **never**. Baris-baris ini membaca status operasi yang sama dengan browser, pita Properties, dan baris status, sehingga keempatnya tidak pernah berbeda. Kartu ini adalah satu-satunya tempat yang menjelaskan alasan suatu kegagalan: proses generate yang gagal akan membuka kartu pada barisnya, dan pita serta baris browser mengarahkan ke sana. Baris penolakan tetap ada setelah Anda mengedit dokumen, dan baris itu menambahkan "The document has changed since." (dokumen sudah berubah sejak saat itu). Baris tersebut hilang ketika proses post berhasil, ketika Anda menutup jendela **Post refused**, atau ketika Anda membuka atau memulai dokumen lain.

### Jobs

Tab Jobs memiliki satu baris untuk proses generate yang sedang berjalan: operasinya, waktu yang sudah berjalan, sejauh mana kemajuannya (persentase, atau langkah jika generator tidak memberikan total), sebuah bilah kemajuan, dan **Cancel**. Setiap pekerjaan yang menunggu juga memiliki baris dengan **Cancel**. Cancel pada suatu baris hanya menghentikan pekerjaan itu, dan antrean tetap berlanjut; **Cancel generation** pada overlay tampilan tetap menghentikan pekerjaan yang sedang berjalan dan membuang antrean. Di bawahnya, tab ini memuat daftar operasi yang gagal dan yang ditolak (masing-masing bertuliskan "see Issues" (lihat Issues)), kegagalan yang tidak dicatat oleh status operasi mana pun, beserta seluruh penyebabnya, serta hasil akhir terbaru dari proses yang selesai di-generate dan yang dibatalkan. Label tab menghitung yang gagal dan yang ditolak secara terpisah, misalnya "Jobs 0 · 1 failed". Proses post yang sedang berjalan menempati baris pertama.

### Checks

Tab Checks memiliki tiga baris: **Collision**, **Machine travel**, dan **Fixture**. Setiap baris menunjukkan lulus, gagal, atau tidak dijalankan. Pemeriksaan lulus hanya jika setiap operasi memiliki lintasan pahat yang mutakhir dan tidak ada yang ditemukan; jika tidak, pemeriksaan itu tidak dijalankan, dan disebutkan berapa jumlahnya. Tanpa mesin, pemeriksaan travel dan fixture tidak dijalankan. Baris Fixture menghitung bodinya. Jika tidak menemukan tabrakan tetapi melewati suatu bodi, baris itu menampilkan **partly checked** dan "Not checked: ghost (no geometry to read)." (tidak diperiksa karena tidak ada geometri untuk dibaca). Pemeriksaan yang gagal ditampilkan pada label tab ("Checks · 1 failed"). Gerbang post tetap berlaku.

### Pil Issues

Lipat atau tutup kartu itu, maka kartu menjadi **Issues pill** di kiri bawah tampilan. Pil tersebut bertuliskan "Issues", lalu sebuah glif dan jumlahnya sebagai teks, misalnya "1 failed · 1 note". Jendela **Post refused** yang masih terbuka dihitung terpisah sebagai "refused", sehingga jumlah "failed" sama dengan jumlah operasi yang gagal dan ditolak pada pil di browser. Satu klik pada pil membuka kartu itu kembali. Tombol tutup pada pil tidak menghapusnya ("Issues cannot be cleared"): masalah hilang setelah penyebabnya diperbaiki.

<a id="a-first-toolpath"></a>

## Lintasan pahat pertama

1. **Impor model.** Klik {{ <icon name="folder-open" /> }} **Model** lalu pilih file STL, OBJ, atau STEP. Jika mesh yang diimpor memiliki lubang, halaman model menyediakan **Repair mesh**, yang mengelas verteks, mengisi lubang, dan melaporkan apa yang diubahnya. Shell STL dan OBJ tertutup dengan arah winding ke dalam dibalik ke arah luar saat diimpor, sehingga pemeriksaan solidnya memakai sisi luar komponen. Shell tertutup STEP yang di-mesh dengan dinding yang hilang dapat dimuat sebagai **Incomplete** untuk dilihat dan untuk setting benda kerja. Halamannya menyebutkan lubang tersebut; setiap operasi padanya ditolak di post. Ekspor ulang model yang utuh atau impor STL; menaikkan batas facet tidak memperbaiki dinding yang hilang.
2. **Tetapkan benda kerja.** Klik {{ <icon name="tree-stock" /> }} **Stock**. Benda kerja dapat berupa kotak, silinder, atau salinan sebuah model.
3. **Tempatkan titik nol benda kerja.** Klik {{ <icon name="tree-wcs" /> }} **Origin** untuk menetapkan sistem koordinat benda kerja (WCS) yang dipakai untuk menulis program.
4. **Tambahkan pahat.** Klik {{ <icon name="tools" /> }} **Tools**, lalu **New tool…**. Isi jenis dan ukuran pahat, lalu pilih **Add tool**. Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md) untuk pemegang pahat, nomor pahat, serta impor dan ekspor pustaka `.camtools`.
5. **Tambahkan operasi.** Pilih satu dari grup operasi, misalnya {{ <icon name="op-face" /> }} **Face** pada tab **2D**. Halamannya terbuka dengan beberapa tab: Geometry, Heights, Passes, Lead in / Lead out, Feeds (asutan) (dan Machine untuk beberapa jenis). Suatu jenis operasi hanya menampilkan tab yang pengaturannya dimilikinya.
6. **Hasilkan.** Klik {{ <icon name="act-generate" /> }} **Generate** di bagian bawah halaman. **Apply** menyimpan pengaturan yang diubah tanpa menghasilkan lintasan; **Clear toolpath** menghapus lintasan tetapi tetap mempertahankan operasi.
7. **Periksa.** Gunakan {{ <icon name="act-simulate" /> }} **Simulate** untuk memutar program terhadap benda kerja, dan {{ <icon name="tree-stock" /> }} **Deviate** untuk membandingkan benda kerja hasil pemesinan dengan model.
8. {{ <icon name="device-floppy" /> }} **Save** proyek (`.cc`), lalu {{ <icon name="act-post" /> }} [post](@/guide/check-and-post/posting.md) proyek tersebut.

Tugas lainnya: [Alur kerja umum](@/guide/getting-started/workflows.md).

Panduan lengkap komponen pertama, masing-masing pada satu mesin: [Komponen router pertama Anda](@/guide/getting-started/first-router-part.md) (pekerjaan router untuk bahan lembaran) dan [Komponen 4-axis pertama Anda](@/guide/getting-started/first-4axis-part.md) (pengerjaan 3+1 terindeks pada Tormach 770MX dengan microARC 4). Pada mesin yang sama, [Program 4-axis kontinu pertama Anda](@/guide/getting-started/first-continuous-4axis-part.md) melakukan post dan menjalankan tanpa memotong bahan (air cut) sebuah program yang memutar sumbu A selama gerakan asutan.

## Urungkan

Setiap perubahan pada dokumen adalah sebuah perintah, sehingga Ctrl+Z dan Ctrl+Y (Cmd+Z dan Cmd+Y di macOS) menelusuri impor, benda kerja, pahat, pengaturan operasi, dan setting benda kerja secara bertahap. Perubahan tema, pemindahan tampilan, pengarahan kursor, dan posisi pemutaran simulasi tidak termasuk dalam riwayat.

Sebelum mengimpor model, baca [Satuan dan koordinat](@/guide/reference/units-and-coordinates.md): file STL atau OBJ tidak memiliki satuan, dan kesalahan 25.4 kali mudah terlewat.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

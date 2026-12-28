+++
title = "Keyboard dan mouse"
description = "Semua pintasan keyboard dan gerakan penunjuk, untuk Windows, Linux, dan macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini mencantumkan tombol dan gerakan penunjuk yang saat ini diikat oleh CamCraft. Setiap baris telah diperiksa terhadap kode. Tombol-tombol ini memakai tombol perintah platform: Ctrl di Windows dan Linux, Cmd di macOS. Jika suatu baris menyebut **Control**, tombol yang dimaksud adalah tombol Control fisik di setiap platform, bukan Cmd. Apa pun yang tidak ada dalam tabel tercantum di [Belum diikat](#not-bound-yet).

## File dan Edit

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Dokumen baru | Ctrl+N | Cmd+N |
| Buka model | Ctrl+I | Cmd+I |
| Buka proyek | Ctrl+O | Cmd+O |
| Simpan | Ctrl+S | Cmd+S |
| Simpan sebagai | Ctrl+Shift+S | Cmd+Shift+S |
| Melakukan post program | Ctrl+P | Cmd+P |
| Keluar | Ctrl+Q | Cmd+Q (Quit di menu aplikasi melakukan hal yang sama) |
| Urungkan | Ctrl+Z | Cmd+Z |
| Ulangi | Ctrl+Y atau Ctrl+Shift+Y | Cmd+Y atau Cmd+Shift+Y |
| Salin operasi yang dipilih | Ctrl+C | Cmd+C |
| Tempel operasi yang disalin | Ctrl+V | Cmd+V |
| Hapus item yang dipilih | Delete | Fn+Delete (tombol forward-delete; belum diperiksa pada perangkat keras) |
| Terapkan nilai yang diketik (kolom parameter dan step-budget) | Enter | Enter (Return) |

Perintah baru, buka, simpan, post, keluar, salin, tempel, dan hapus tidak melakukan apa pun selama sebuah kolom teks menerima input keyboard, sehingga huruf yang diketik tidak pernah membuka dialog. Urungkan dan ulangi berfungsi di mana saja.

Tombol yang mengubah dokumen di balik sebuah jendela (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P, dan I) juga tidak melakukan apa pun selama jendela pustaka, editor, pengaturan, atau prompt terbuka, seperti pustaka pahat, dan baris status menyebutkan jendela mana yang menahan tombol tersebut; tombol File (New, Open, Save, Post, Quit) tetap berfungsi.

## Jendela dan dialog konfirmasi

Escape menutup jendela teratas dalam suatu tumpukan: **Tips**, **Keyboard shortcuts**, **Panel setups**, entri **Set API key**, dan jendela serupa. Satu kali tekan menutup satu jendela, tidak pernah jendela di bawahnya, dan Escape menunggu selama ada dialog konfirmasi yang terbuka. Menutup entri **Set API key** tidak menyimpan apa pun.

Enter tidak pernah menjawab dialog yang meminta keputusan. Pada **Unsaved changes**, klik **Save**, **Don't Save**, atau **Cancel**; pada dialog penimpaan file, klik **Save As**, **Overwrite**, atau **Cancel**. Escape dan tombol tutup berarti **Cancel**.

## Operasi

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Hasilkan operasi yang dipilih | Ctrl+G | Cmd+G |
| Simulasikan | Ctrl+M | Cmd+M |
| Cari perintah (di luar kolom teks) | S | S |

## Tampilan

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Paskan seluruh adegan ke tampilan | F | F |
| Beralih antara perspektif dan ortografik | P | P |
| Putar pandangan sebesar 15 derajat | Tombol panah: Left, Right, Up, atau Down | Sama |
| Putar pandangan sebesar 90 derajat | Shift dengan tombol panah | Sama |
| Perbesar atau perkecil dengan faktor 1.25, terhadap pusat pandangan | PageUp atau PageDown | Sama |
| Ukur fitur: aktifkan atau tutup (di luar bidang teks) | I | I |
| Perbesar skala antarmuka | Ctrl+Plus atau Ctrl+Equals | Cmd+Plus atau Cmd+Equals |
| Perkecil skala antarmuka | Ctrl+Minus | Cmd+Minus |
| Atur ulang skala antarmuka | Ctrl+0 | Cmd+0 |

## Mouse di viewport

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Orbit | Seret dengan tombol kiri (setelah bergerak lebih dari 4 px), atau seret dengan tombol tengah | Sama. Menyeret dengan tombol tengah memerlukan tombol tengah |
| Geser (Pan) | Seret dengan tombol kanan | Sama |
| Zoom | Roda mouse bertipe baris atau halaman, ke arah kursor (lihat pengaturan roda di bawah) | Sama |
| Pilih (memilih model, atau muka, tepi, atau titik sudut dalam mode tersebut) | Klik kiri tanpa menyeret | Klik kiri tanpa menyeret |
| Langsung pindah ke pandangan standar dari kompas pandangan | Klik kiri ujung sumbu (klik lagi untuk sisi yang berlawanan) | Sama |
| Tampilkan semuanya dalam bingkai dari kompas pandangan | Klik kiri **Home** | Sama |
| Orbit dari kompas pandangan | Seret pada kompas | Sama |

Pengaturan roda ada di **Settings > Navigation**, di bawah pemetaan mouse:

- **Reverse zoom direction**: nonaktif secara default. Opsi ini membalik arah zoom dengan roda, cubitan, dan seretan. **SolidWorks** mengaktifkannya saat Anda memilih pemetaan tersebut.
- **Zoom to the cursor**: aktif secara default. Jika nonaktif, zoom dilakukan terhadap pusat pandangan.
- **Mouse wheel zoom speed**: 1.00x secara default, dari 0.25x hingga 4.00x. Nilai ini menskalakan setiap takik roda.
- **Smooth wheel zoom**: aktif secara default. Jika nonaktif, setiap takik diterapkan dalam satu frame.

Tombol panah serta tombol PageUp dan PageDown hanya bekerja saat penunjuk berada di atas pandangan, tidak ada bidang atau elemen kontrol yang memegang fokus keyboard, dan tidak ada menu atau popup yang terbuka. Simulasi yang sedang diputar tetap memakai tombol panah. Simulasi yang sedang terbuka tetap memakai PageUp dan PageDown.

Baris Orbit dan Pan adalah pemetaan mouse milik CamCraft sendiri, yaitu default. Untuk mengubah fungsi tombol tengah dan kanan, buka **Settings > Navigation** lalu pilih **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD, atau HFSS. Daftarnya sama dengan milik SolidCraft, sehingga kedua program dapat memakai satu pemetaan. Baris di bawah daftar menjelaskan fungsi mouse, dan baris petunjuk di pandangan mengikuti pemetaan tersebut. Seretan kiri memutar pandangan (orbit) pada setiap pemetaan, kecuali jika pemetaan memberi seretan itu aksi lain saat Shift atau Alt ditahan. Pilihan tersebut disimpan untuk Anda, bukan di dalam proyek.

Tombol Orbit, Pan, dan Zoom mengunci sebuah alat untuk **physical mouse**. Alat tersebut menguasai seretan mouse dengan tombol mouse mana pun. Gestur sentuhan langsung dan trackpad presisi tidak memakai alat mouse terkunci ini.

Klik biasa pada ruang kosong dalam mode model menghapus pilihan. Klik kanan di viewport tidak membuka menu; klik ini memulai seretan kanan pada pemetaan mouse (secara default menggeser pandangan), sehingga klik kanan tanpa gerakan tidak melakukan apa pun.

## Layar sentuh dan touchpad

Pada layar sentuh, ketukan memilih dan seretan satu jari memutar pandangan (orbit), seperti fungsi tombol kiri. Dua jari menggeser pandangan, dan cubitan melakukan zoom terhadap pusat gestur. Gestur sentuh tetap memegang kendali atas pandangan sampai jari terakhir diangkat, sehingga mengangkat satu jari tidak pernah memulai orbit atau pemilihan secara tidak sengaja.

Pada touchpad presisi Windows, gerakan dua jari menggeser pandangan, dan cubitan melakukan zoom ke arah penunjuk. Roda mouse tetap melakukan zoom, seperti sebelumnya.

Selama gestur berlangsung, baris petunjuk di pandangan menampilkan kontrol sentuh atau touchpad sebagai pengganti kontrol mouse ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom") (sentuh: ketuk untuk memilih, satu jari untuk orbit, dua jari untuk menggeser, cubit untuk zoom). Gerakan ini hanya mengubah pandangan: gerakan tersebut bukan langkah urung (undo).

Alat mouse yang terkunci tidak mengubah aksi sentuh dan touchpad ini. Roda mouse yang terbaca sebagai guliran baris atau halaman tetap melakukan aksi Zoom mouse. Sentuhan langsung menguasai input selama jari berada di layar, sehingga guliran sintetis tidak dapat menambahkan geseran atau zoom kedua.

## Memindahkan dan memutar di bilah viewport

Saat gagang Move atau Rotate aktif, tahan **Shift** sambil menyeret gagang agar mengikuti langkah **Snap** pada bilah. Langkah pemindahan awal adalah 1 mm; langkah rotasi awal adalah 90 derajat. Ubah Snap sesuai kebutuhan pekerjaan. Jarak pemindahan mengikuti satuan yang ditampilkan dokumen; sudut memakai derajat.

Untuk memasukkan nilai dengan diketik, pilih X, Y, atau Z di bilah viewport, masukkan jarak atau sudut bertanda, lalu tekan **Enter** atau pilih **Set**. Jika kedua set gagang terlihat, pilih **Move value** atau **Rotate value** terlebih dahulu. Nilai tersebut adalah pemindahan atau putaran relatif, bukan koordinat absolut. Entri yang valid memakai perintah yang sama dan dapat diurungkan seperti seretan gagang. Input yang tidak valid atau tidak berhingga ditolak tanpa memindahkan komponen.

## Tombol pengubah saat memilih

Pilihan di viewport ditambahkan ke geometri operasi yang terbuka dalam mode Face (muka), Edge (tepi), dan Vertex (titik sudut). Klik biasa mengganti pilihan.

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Ganti pilihan dengan yang ini | Klik | Klik |
| Tambahkan muka, titik sudut, atau tepi ke pilihan | Ctrl+klik atau Shift+klik | Cmd+klik atau Shift+klik |
| Tambahkan satu tepi, atau hapus jika sudah dipilih (mode Edge) | Ctrl+klik atau Shift+klik | Cmd+klik atau Shift+klik |
| Pilih seluruh loop muka tempat tepi tersebut berada (mode Edge) | Klik ganda tepi | Klik ganda tepi |
| Pilih satu segmen mesh, bukan seluruh rantai (mode Edge, garis batas) | Alt+klik | Option+klik |
| Hapus sebuah tepi dari pilihan | Ctrl+klik atau Shift+klik pada tepi yang dipilih | Cmd+klik atau Shift+klik pada tepi yang dipilih |

Ini adalah gestur pemilihan SolidCraft.

Pada garis batas, Ctrl atau Shift (Cmd atau Shift di macOS) mengalihkan status sebuah pilihan, klik ganda pada tepi menutup pilihan mengelilingi loop mukanya, dan Alt mengambil satu segmen, dengan tombol yang sama seperti di atas. Klik ganda pada muka mengambil muka-muka yang tangen. Ctrl+klik, Cmd+klik, atau Shift+klik pada muka atau titik sudut yang sudah dipilih akan mengeluarkannya kembali dari pilihan, seperti pada tepi.

Di macOS, tombol pengubah untuk memilih adalah Cmd (tombol perintah platform), sehingga Control tetap bebas untuk fungsinya sebagai klik sekunder.

## Memilih muka atau tepi dengan kotak

Buka sebuah operasi dan pilih mode pemilihan Face (muka) atau Edge (tepi). Tahan Ctrl atau Shift (Cmd atau Shift di macOS) dan seret dengan tombol kiri untuk menambahkan fitur ke geometrinya. Pada pemetaan mouse yang sama dengan SolidCraft (semua kecuali milik CamCraft sendiri dan OpenSCAD), seretan kiri biasa pada ruang kosong juga menggambar kotak, dan tombol kiri tidak menggerakkan kamera, seperti di SolidCraft. Pada pemetaan milik CamCraft sendiri, seretan kiri biasa memutar pandangan (orbit). Gestur ini tidak tersedia saat pemilih geometri lain sedang aktif: selama pemilihan titik Start/Exit atau pemilih lain sedang mengumpulkan pilihan, seretan tidak menggambar kotak dan tidak pernah mengganti geometri pemesinan operasi.

Seret ke kanan untuk memilih fitur yang seluruhnya berada di dalam kotak. Seret ke kiri untuk memilih fitur yang berada di dalam atau menyentuh kotak. Fitur tersembunyi tidak disertakan kecuali **Pick through** aktif. Pemilihan ini menambah satu langkah urung (undo).

## Menu klik kanan

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Operasi di browser: menunya (perintah dan daftar pengubahan jenis) | Klik kanan baris | Control+klik atau klik dua jari |
| Model di browser: gunakan atau berhenti menggunakannya sebagai fixture | Klik kanan baris | Sama |
| Baris Operations pada sebuah setting benda kerja: Paste | Klik kanan baris | Sama |
| Tombol operasi di ribbon: sematkan atau lepas sematannya | Klik kanan tombol | Sama |
| Baris pesan kesalahan pada halaman atau dialog: Copy message | Klik kanan baris tersebut | Sama |

## Pembaca layar dan urutan bidang

Setiap input pada halaman operasi memiliki nama yang dapat diakses oleh pembaca layar: label barisnya. Bidang-bidang pada halaman operasi mengikuti urutan bidang Tab dan Enter. Ini mencakup jumlah tab (jembatan kecil penahan benda kerja) dan sudut tirus pada wire, vektor orbit dan putaran pada sinker, kondisi EDM, jumlah lintasan deburring, dan beban optimal.

Di panel Properties yang sempit, misalnya pada 1280 x 720, tombol **Set** pada batas jumlah faset STEP dan tombol **Edit** pada daftar pahat setting benda kerja tetap dapat dijangkau.

<a id="not-bound-yet"></a>

## Belum memiliki pintasan

Hal-hal berikut saat ini belum memiliki pintasan keyboard atau mouse di aplikasi:

- Ctrl dengan tombol panah untuk menggeser pandangan.
- Pintasan untuk Paths dan Deviate, atau untuk perintah grup Setup (Setup, Stock, Origin, Tools).
- Pilih semua (Cmd+A atau Ctrl+A) di luar bidang teks.
- Pada pemetaan mouse default: menggeser pandangan dengan seretan Ctrl, Shift, atau Alt, atau dengan tombol tengah saja. Pemetaan lain memiliki fungsi ini.
- Escape atau Enter di editor mesin dan editor bentuk pahat. Keduanya menyimpan draf yang Anda ketik, sehingga tidak ada tombol keyboard yang menerapkan atau membuangnya: gunakan **Apply**, **Revert to mounted**, atau tombol tutup.
- Klik tengah tanpa seretan (tidak melakukan apa pun).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

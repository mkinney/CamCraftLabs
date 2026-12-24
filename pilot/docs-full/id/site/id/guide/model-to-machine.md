+++
title = "Dari Model ke Mesin"
description = "Bagaimana sebuah komponen berjalan dari model 3D ke mesin yang bergerak: CAD, CAM, post, kontrol, dan mesin, serta di mana file mesin (.mch) dan post (.cps) berperan."
weight = 0
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Halaman ini menjawab pertanyaan yang pertama kali diajukan pengguna baru. Apa itu post? Apa bedanya dengan file mesin? Post mana yang cocok untuk kontrol saya? File mana yang saya bawa dari program CAD? Di mana posisi pencetakan 3D? Setiap bagian menautkan ke halaman yang memuat rinciannya.

<a id="the-five-steps"></a>

## Lima langkah

Sebuah komponen melewati lima langkah. Setiap langkah meneruskan satu hal ke langkah berikutnya.

| Langkah | Fungsinya | Contoh | Yang diteruskan |
|---|---|---|---|
| 1. **CAD** | Menggambar bentuk. Tidak tahu apa pun tentang pahat atau mesin. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Menentukan benda kerja, pencekam benda kerja, pahat, dan operasi. Menghasilkan lintasan pahat, lalu memeriksanya terhadap gouge (pahat memotong terlalu dalam ke benda kerja) dan tabrakan. | CamCraft | Data CL (di dalam proyek), disimpan sebagai `.cc` |
| 3. **Post** | Mengubah lintasan pahat netral menjadi dialek G-code milik satu kontrol: word, format angka, header, penggantian pahat, cairan pendingin. | Post `.cps` yang disertakan bersama CamCraft | G-code (`.nc` dan ekstensi lainnya) |
| 4. **Kontrol** | Membaca G-code baris demi baris dan menggerakkan motor. Setiap merek memakai dialeknya sendiri dan menolak apa yang tidak dikenalnya. | PathPilot, Mach3 dan Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Program yang sedang berjalan, dengan offset dari operator |
| 5. **Machine** | Sumbu, spindel atau kawat, pengganti pahat, meja putar. Ukuran dan limitnya menentukan apa yang mungkin dilakukan. | Tormach, Sienci AltMill, Haas | Geram (atau percikan api) |

CamCraft mencakup langkah 2 dan 3. Program CAD mencakup langkah 1. Langkah 4 dan 5 menjadi urusan bengkel: kontrol disertakan bersama mesin.

Post hanyalah penerjemah, tidak lebih. Jika lintasan pahat salah, post dengan setia menulis kode yang salah. Karena itulah CamCraft memeriksa program sebelum melakukan posting. Lihat [Posting](@/guide/check-and-post/posting.md) dan [Kekhasan post dan mesin](@/guide/fundamentals/post-and-machine.md).

## Konversasional: jalan pintas di mesin

**Pemrograman konversasional** melewati langkah 1 sampai 3. Di kontrol, operator mengisi formulir untuk pekerjaan sederhana (meratakan muka sebuah blok, membuat pocket persegi panjang, mengebor lingkaran baut, memotong ulir) dan kontrol menulis sendiri G-code-nya. Tidak ada model CAD, tidak ada CAM, dan tidak ada post.

- **Cocok untuk:** pekerjaan satuan yang cepat dan bentuk sederhana. Caranya cepat dikerjakan di mesin, dan tidak memerlukan komputer.
- **Sebaliknya, gunakan CAD dan CAM untuk:** bentuk 3D yang sesungguhnya, banyak operasi, komponen berulang, dan apa pun yang ingin Anda simulasikan serta periksa dari pahat yang memotong terlalu dalam sebelum Anda memotong.

Contoh kontrol konversasional adalah PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS, dan sisi konversasional dari kontrol wire Sodick. Banyak bengkel menggunakan keduanya: konversasional untuk pekerjaan cepat, CAM untuk selebihnya. CamCraft tidak menggantikan kontrol konversasional.

## Jenis-jenis mesin CNC

Kelima langkah itu sama untuk setiap jenis mesin. Yang berbeda adalah cara mesin membuang bahan, sehingga berbeda pula operasi, file mesin, dan post yang Anda perlukan. [Jenis mesin](@/guide/check-and-post/machines.md) mencantumkan apa saja yang dimungkinkan oleh setiap jenis.

| Jenis | Membuang bahan dengan | Contoh mesin | Di CamCraft |
|---|---|---|---|
| Mesin frais (3 sumbu) | pahat yang berputar, komponen diam | Tormach 770MX dan 1100MX, Haas VF-2, Makera Carvera, mesin frais LinuxCNC | Ya |
| Mesin frais dengan sumbu ke-4 atau ke-5 | pahat ditambah meja putar atau kepala yang dapat dimiringkan | Tormach dengan microARC 4 | Ya: 3+1, 4 sumbu, dan 5 sumbu (lihat [Multi-sumbu](@/guide/multi-axis/_index.md)) |
| Router | spindel cepat di atas meja datar yang besar | Sienci AltMill, Tormach 24R | Ya |
| Mesin bubut | pahat diam, komponen berputar | Tormach 8L, 15L, 15LX | Ya: pembubutan (lihat [Pembubutan](@/guide/operations/operations-turning.md)) |
| Plasma | busur listrik menembus pelat logam | Tormach 1300PL | Ya (lihat [Plasma](@/guide/operations/operations-plasma.md)) |
| Waterjet | semburan air dan abrasif bertekanan tinggi | File mesin waterjet yang Anda tulis sendiri | Operasi Waterjet Profile dan post `waterjet-iso.cps`. Tidak ada file mesin waterjet yang disertakan. Lihat [Waterjet](@/guide/operations/operations-waterjet.md). |
| Wire EDM | percikan listrik dari kawat tipis, komponen berada di dalam air | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Ya: Wire Contour (kontur kawat). Post untuk wire tercantum di bawah [Posting](@/guide/check-and-post/posting.md#post-processors). Lihat [EDM](@/guide/operations/operations-edm.md). |
| Sinker EDM | percikan listrik dari elektroda berbentuk | Semua sinker dengan word bergaya ISO | Templat generik `sinker-edm.mch` dan post `sinker-iso.cps`. Anda mengisi sendiri kode EDM-nya. |

## Pencetakan 3D adalah jalur yang berbeda

Untuk **mencetak** komponen alih-alih memotongnya, rangkaiannya adalah **CAD, lalu STL (atau 3MF), lalu slicer, lalu printer**. Slicer memotong model menjadi lapisan-lapisan dan menulis G-code untuk printer. Hal ini **di luar cakupan CamCraft**. CamCraft membuat lintasan pahat untuk pemotongan, bukan lapisan untuk pencetakan.

- **Slicer sumber terbuka:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Slicer komersial:** Simplify3D. Untuk printer resin: Lychee Slicer dan Chitubox.

Sebagian besar pembuat printer mengarahkan Anda ke salah satu dari ini. Gunakan yang memiliki profil untuk printer Anda.

<a id="design-files-native-and-neutral"></a>

## File desain: native dan netral

Setiap program CAD menyimpan file **native**-nya sendiri. File itu memuat seluruh riwayat fitur (sketsa, ekstrusi, dan fillet yang masih dapat Anda edit). File **netral** seperti STEP hanya memuat bentuk akhir, sehingga program apa pun dapat membacanya.

| File | Asal | Jenis | Dapat dibuka di CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Native | Ya, secara langsung |
| `.step`, `.stp` | Program CAD apa pun (ekspor) | Netral, hanya bentuk | Ya, secara langsung |
| `.f3d` | Fusion | Native | Tidak. CamCraft menolaknya dan menyebutkan namanya. Ekspor STEP, atau konversikan dengan Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Native | Tidak. Ekspor STEP, atau konversikan dengan Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Native | Tidak. Ekspor STEP, atau konversikan dengan Dutchman. |
| `.stl`, `.obj` | Pencetakan 3D, hasil pindaian | Hanya segitiga | Ya, tetapi tidak ada kurva atau muka yang sesungguhnya. Lihat [Penggunaan pertama](@/guide/getting-started/first-run.md). |
| `.dxf` | Gambar kerja 2D | Profil 2D | Ya, sebagai profil pada benda kerja. Lihat [Menempatkan profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logo, papan tanda | Gambar vektor 2D | Ya, sebagai profil pada benda kerja, melalui perintah `import_svg` pada MCP dan skrip. Jendela desktop belum memiliki item menu SVG. |

Ada dua jalur dari program CAD milik orang lain:

- **Ekspor STEP.** Cara ini hanya mempertahankan bentuk, dan berfungsi di mana saja.
- **Konversikan dengan Dutchman.** Cara ini mempertahankan riwayat yang dapat diedit di SolidCraft.

**Dutchman** adalah konverter terpisah dari file CAD native ke desain SolidCraft. Dutchman membaca file native dari beberapa program CAD dan menulis desain SolidCraft (`.sc`). Dutchman mempertahankan fitur yang dapat diedit jika fitur itu bisa dipetakan, dan mempertahankan bentuk akhir jika tidak bisa. Kemudian SolidCraft mengedit desain tersebut dan CamCraft memesinnya menjadi komponen. Dutchman masih dalam tahap pengembangan awal: periksa hasilnya untuk mengetahui apa saja yang berhasil dipindahkan. Dutchman bukan bagian dari CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Siapa mencakup langkah yang mana

| Paket perangkat lunak | CAD | CAM | Post | Kontrol | Mesin | Catatan |
|---|---|---|---|---|---|---|
| SolidCraft dan CamCraft | Ya | Ya | Ya | | | Dua aplikasi. CamCraft membuka `.sc` dan STEP secara langsung serta menyertakan post buatannya sendiri. |
| Fusion | Ya | Ya | Ya | | | Satu aplikasi untuk desain, CAM, dan post. |
| SolidWorks dan add-in CAM | Ya | Ya | Ya | | | CAD dari SolidWorks. CAM dan post dari add-in. |
| Tormach dan PathPilot | | | | Ya | Ya | Pembuat mesin menyertakan kontrolnya. PathPilot berbasis LinuxCNC. |
| Mach3 atau Mach4 | | | | Ya | | Program kontrol berbasis PC untuk banyak mesin hobi dan mesin retrofit. Program ini memerlukan motion board. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## File mesin dan post: apa yang dijawab masing-masing

Kedua file menjelaskan sisi mesin, tetapi untuk pembaca yang berbeda. **File mesin** ditujukan bagi CamCraft. **Post** ditujukan bagi kontrol.

**File mesin (`.mch`): "Apa yang secara fisik dapat dilakukan mesin ini?"**

- Jarak gerak dan limit sumbu (X, Y, Z, sumbu putar A dan B, kawat U dan V).
- Kinematika: di mana letak sumbu putar dan ke arah mana sumbu itu berputar.
- Rentang kecepatan putar spindel dan daya spindel, serta limit kecepatan pemakanan.
- Kapasitas pengganti pahat.
- Untuk wire EDM: kode EDM dan data kawatnya.
- Post mana yang ditawarkan CamCraft untuk mesin itu, jika file tersebut menyebutkannya.

CamCraft menggunakannya untuk merencanakan dan memeriksa. CamCraft menolak lintasan yang tidak dapat dijangkau mesin. **Show work envelope** menggambar jarak gerak mesin sebagai garis kontur di tampilan. Contohnya adalah `assets/machines/tormach-770mx-microarc4.mch`. Lihat [Jenis mesin](@/guide/check-and-post/machines.md).

**Post (`.cps`): "Bagaimana kontrol ini ingin program ditulis?"**

- Word G, M, dan T, serta mana saja yang diterima kontrol.
- Format angka (titik desimal, jumlah digit, inci atau mm).
- Header program, penggantian pahat, cairan pendingin, dan akhir program.
- Busur (I/J atau R), siklus tetap (canned cycle), dan titik nol benda kerja (work offset).
- Rincian dialek, seperti Heidenhain Klartext dibandingkan dengan DIN/ISO.

Contohnya adalah `assets/posts/tormach.cps`. Lihat [Posting](@/guide/check-and-post/posting.md#post-processors).

Satu post dapat melayani banyak mesin. Beberapa file mesin memakai bersama post Tormach PathPilot, misalnya. Sebuah mesin memerlukan post yang sesuai dengan bahasa kontrolnya. Adanya file mesin saja tidak berarti post yang cocok tersedia.

## Pahat: hal ketiga yang diperlukan post

Selain komponen dan mesin, CAM memerlukan **pahat** Anda: diameter, mata sayat, radius sudut, panjang, dan pemegang pahat. Kontrol memiliki **tabel pahat** sendiri: nomor pocket, serta panjang dan diameter yang diukurnya. **Nomor** pahat menghubungkan keduanya. Post menulis `T5 M6`, dan kontrol mencari pahat 5.

| Di CamCraft | Impor dan ekspor |
|---|---|
| **Katalog** bawaan berisi pahat umum yang dapat dipilih | `.camtools`: pustaka milik CamCraft sendiri, lengkap dengan pemegang pahat |
| **Pustaka** Anda: simpan pahat dan gunakan kembali di berbagai proyek | `.csv`: tabel pahat Tormach PathPilot |
| **Pemegang pahat**: pilih dari pustaka pemegang pahat, atau gambar profil pemegang pahat | `.TCM`: pustaka pahat Hurco WinMax |
| **Nomor pahat** yang Anda atur agar sesuai dengan pocket pada mesin Anda | |

Mengimpor tabel dari kontroler turut membawa nomor pahatnya, sehingga program hasil posting memanggil pahat yang benar. Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md) untuk langkah-langkah, mode impor, dan batasannya.

## Apa yang masuk ke dan keluar dari CamCraft

| | Impor | Ekspor |
|---|---|---|
| **Model komponen** | STEP, `.sc`, STL, OBJ | Tetap di dalam proyek |
| **Profil** | DXF, SVG | Tetap di dalam proyek |
| **Tools** | `.camtools`, `.csv` PathPilot, `.TCM` Hurco, model bodi pahat | `.camtools`, `.csv` PathPilot, `.TCM` Hurco |
| **Machine** | File mesin `.mch` | Diedit dan disimpan di dalam proyek |
| **Fixtures** | Model ragum dan fixture. Lihat [Pencekaman benda kerja](@/guide/set-up/workholding.md). | |
| **Program** | | G-code melalui post yang dipilih, dan lembar penyetelan |
| **Proyek** | `.cc` (file lama: `.camproj`) | `.cc` (semua hal di atas dalam satu file; file `.camproj` masih dapat dibuka) |

## Pasangan mesin dan post

File mesin dan post berikut disertakan bersama CamCraft. File mesin adalah titik awal: cocokkan jarak gerak, pahat, dan jarak aman di dalamnya dengan mesin Anda yang sebenarnya. [Posting](@/guide/check-and-post/posting.md#post-processors) memuat daftar lengkapnya.

| Mesin | Kontrol | File mesin | Post | Status |
|---|---|---|---|---|
| Tormach 770MX dengan microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Disertakan |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Disertakan |
| Sienci AltMill 2x4, 4x4, dan 4x8 | grblHAL | `sienci-altmill-4x4.mch` dan dua ukuran lainnya | `grblhal.cps` | Disertakan |
| Mesin frais Haas | Haas | `haas-vf2.mch` dan lainnya | `haas.cps` | Disertakan |
| Mesin frais dengan kontrol Heidenhain | Heidenhain TNC (DIN/ISO) | Tidak ada yang khusus | `heidenhain.cps` | Disertakan |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Disertakan |
| Mesin frais LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Disertakan |
| Mesin frais Mach3 | Mach3 | Templat era Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Disertakan. Pilih post secara manual dan periksa kontrol yang terpasang. |
| Mesin frais Mach4 | Mach4 | Tidak ada yang khusus | `mach4.cps` | Disertakan |
| Wire EDM Sodick ALC400G | **Belum dikonfirmasi.** Post ini ditulis untuk Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Disertakan. Pilih post secara manual. Belum dikonfirmasi bahwa kontrol ALC400G cocok dengan post Mark 21. |
| Wire EDM Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Disertakan. Hanya milimeter. Ganti nilai teknologi contoh (kondisi, tinggi pemandu) dengan nilai dari kontrol Anda sebelum Anda memotong. |
| Wire EDM Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Masih berupa draf, belum diverifikasi pada kontrol. Masukkan jarak gerak sumbu dan ganti kondisi contoh. Baca `docs/user-guide/brother-hs70a-first-test.md` sebelum potongan pertama. |

## Post mana yang harus saya pilih?

1. **Kenali kontrol Anda.** Lihat merek dan model pada layar awal atau pelat nama kontrol: misalnya Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL, atau Sodick LN2W. Merek mesin saja tidak cukup: satu model router bisa dikirim dengan kontrol yang berbeda.
2. **Gunakan yang persis cocok.** Jika CamCraft memiliki post untuk kontrol tersebut, gunakan post itu. Gunakan file mesin yang sesuai jika ada.
3. **Jika tidak ada, pilih dialek yang paling dekat.** Sebagian besar mesin frais bergaya Fanuc membaca post Fanuc. LinuxCNC dan PathPilot berkerabat dekat. Siemens dan Heidenhain memiliki post sendiri.
4. **Potong udara dahulu.** Saat pertama kali mencoba sebuah post, lakukan pemotongan di udara (spindel mati, Z dinaikkan). Catat setiap baris yang ditolak atau diberi peringatan oleh kontrol.
5. **Masih tidak ada yang cocok?** Tanyakan di [Discord CamCraft](https://discord.gg/bBWjkAgX5) atau buka sebuah issue. Sebutkan model kontrol dan pesan-pesannya. Jelaskan apa yang diinginkan kontrol tersebut. Jangan kirim program yang dibuat oleh perangkat lunak CAM lain.

<a id="at-the-machine"></a>

## Di mesin

Program sudah ditulis. Ada tiga hal yang dilakukan di kontrol sebelum Anda memotong logam.

1. **Muat program.** Gunakan USB stick, network share, atau DNC. Beberapa mesin menerima kartu SD. PathPilot, Mach4, dan LinuxCNC membuka file secara langsung. Kontrol industri bisa memerlukan nomor program atau nama file tertentu.
2. **Atur titik nol benda kerja dan panjang pahat.**
   - **Titik nol benda kerja** (`G54` dan lainnya) menyatakan di mana titik nol komponen berada. Temukan dengan edge finder atau probe.
   - **Panjang pahat** diukur dengan cara touch off, atau diukur dengan tool setter, dan disimpan di tabel pahat pada kontrol di bawah setiap nomor pahat.
   - Lembar setting CamCraft menyatakan titik nol mana dan pahat mana yang diharapkan program. Lihat [Lembar setting](@/guide/set-up/setups.md#setup-sheets).
3. **Buktikan.** Jalankan **potong udara** di atas komponen (dry run). Lalu jalankan dalam **single block** dengan **feed override** (pengatur kecepatan pemakanan) diturunkan untuk gerakan-gerakan pertama, dan siapkan tangan di dekat feed hold. Periksa gerak makan lurus ke bawah yang pertama dan setiap penggantian pahat sebelum Anda membiarkan program berjalan. Lihat [Pembuktian program](@/guide/fundamentals/proving-out.md).

## Cara Anda membantu CamCraft mendukung mesin Anda

Sebagian besar mesin dan post baru berasal dari pemilik yang memberi tahu kami apa yang dilakukan kontrol mereka. Pemeriksaan pada mesin nyata adalah bukti terbaik yang bisa kami peroleh.

**Silakan bagikan:**

- **Mesin dan kontrol Anda:** merek, model, model kontrol, dan versi perangkat lunak, dari layar awal atau pelat nama.
- **Manual dari pembuat:** manual pemrograman atau pengoperasian serta daftar kode G, M, dan T dari pembuat mesin atau kontrol, berupa PDF atau tautan.
- **Apa yang diterima kontrol Anda**, dengan kata-kata Anda sendiri. Misalnya: "it alarms on G21" (alarm muncul pada kode tersebut), "it wants Z0 before threading" (meminta posisi nol sebelum penguliran), "arcs need R, not I/J" (busur memerlukan R, bukan I/J).
- **Pesan alarm yang persis**, beserta baris yang menyebabkan masing-masing pesan.
- **Hasil potong udara dan dry run** dari program CamCraft yang kami kirimkan kepada Anda.
- **Angka-angka mesin Anda:** jarak gerak, rentang putaran spindel, kapasitas pengganti pahat, tata letak sumbu putar, ketinggian guide.

**Mohon jangan bagikan:**

- Program yang dibuat oleh perangkat lunak CAM lain.
- File post processor dari produk CAM lain.
- Tangkapan layar atau dokumen dari perangkat lunak CAM lain.
- Apa pun yang terikat NDA, atau file yang tidak boleh Anda teruskan.

CamCraft dibangun secara clean-room. CamCraft dapat belajar dari dokumen pembuat mesin dan dari perilaku mesin Anda. CamCraft tidak pernah belajar dari kode atau keluaran produk CAM lain.

Kirimkan ke [Discord CamCraft](https://discord.gg/bBWjkAgX5), atau buka sebuah issue di [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Istilah yang akan Anda dengar

Istilah-istilah ini juga ada di [glosarium](@/guide/reference/glossary.md).

| Istilah | Arti |
|---|---|
| **STEP** (`.step`, `.stp`) | Format model 3D netral yang dibaca oleh sebagian besar program CAD dan CAM. |
| **File native** (`.f3d`, `.sldprt`) | File milik sebuah program CAD sendiri, dengan riwayat fitur yang dapat diedit. |
| **Dutchman** | Pengonversi dari file CAD native ke desain SolidCraft. |
| **`.sc`** | File desain SolidCraft. CamCraft membukanya secara langsung. |
| **Data CL** | Cutter location (lokasi pahat): daftar netral posisi pahat yang dibuat CAM sebelum post apa pun. |
| **G-code** | Program teks yang dijalankan kontrol, satu gerakan atau perintah per baris. |
| **Dialek** | Ragam G-code khas satu kontrol. Dua kontrol bisa berbeda pendapat tentang kata yang sama. |
| **Work offset** (`G54` dan lainnya) | Lokasi titik nol komponen di atas meja, diatur oleh operator di mesin. |
| **Kompensasi panjang dan radius pahat** (`H`, `D`) | Panjang dan radius pahat hasil pengukuran, disimpan di kontrol di bawah nomor pahatnya. |
| **Nomor pocket atau nomor pahat** | Nomor `T` yang dipanggil program. Nomor ini harus cocok dengan pahat yang dipasang di tempat tersebut pada mesin. |
| **Single block** | Kontrol menjalankan satu baris, lalu menunggu. Ini cara yang aman untuk menelusuri program baru langkah demi langkah. |
| **Dry run atau potong udara** | Menjalankan program tanpa memotong, untuk menemukan alarm dan gerakan yang salah dengan aman. |

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

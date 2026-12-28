+++
title = "Operasi"
description = "Jenis-jenis operasi, tab pengaturannya, dan pembuatan lintasan pahat."
sort_by = "weight"
weight = 3
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Operasi adalah satu langkah pemesinan: sebuah pahat, area yang akan dipotong, dan cara memotongnya. Ribbon menampilkan grup operasi yang dapat dijalankan oleh mesin yang terpasang, sehingga dokumen mesin frais tidak memiliki operasi pembubutan dan dokumen mesin bubut tidak memiliki frais 3D. Mesin mill-turn (mesin bubut dengan pahat berputar bertenaga) menampilkan keduanya.

## Jenis operasi

| Grup | Operasi |
|---|---|
| Frais 2D | Face, Contour, Pocket, Slot, Trochoidal slot, Slot Undercut, Trace, Adaptive, Offset, Engrave, V-Carve, Chamfer, Circular, Thread |
| Frais 3D | 3D Pocket, 3D Finish, Deburr |
| Pengeboran | Drill, Bore, Probe |
| Multi-sumbu | 5-Axis Contour, 5-Axis Parallel, Swarf, Adv. Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough, 5-Axis Flow, Multi-Axis Contour, Multi-Axis Deburr |
| Pembubutan | Facing, Profile Rough, Profile Finish, Groove Rough, Groove Finish, Part, Threading, Chamfer, Taper, Multi-Pass, Form, Bore |
| Plasma | Plasma Profile, Center Punch |
| Wire EDM | Wire Contour |
| Sinker EDM | Sinker Burn, Side Burn |
| Waterjet | Waterjet Profile |
| Laser | Laser Profile |

Setiap jenis frais 3D memiliki bagiannya sendiri, berisi pengaturan, nilai bawaan, dan penolakan yang umum, di [Operasi frais 3D](@/guide/operations/operations-3d.md).

Beberapa jenis memiliki beberapa strategi. Jenis 3D mencakup roughing adaptif per level, waterline, paralel, scallop, radial, spiral, morph, flow, pencil, dan finishing steep/shallow. Drill mencakup siklus spot, mengebor, peck drilling, dalam, tap, dan boring, serta **Detect holes** menemukan lubang pada model untuk Anda. Operasi frais juga dapat diindeks (3+2) ke bidang miring pada mesin yang dapat miring.

Setiap jenis frais 2D dan lubang memiliki bagiannya sendiri, berisi pengaturan, nilai bawaan, dan penolakan yang umum, di [Operasi frais 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Tab pengaturan

Halaman sebuah operasi mengelompokkan pengaturannya dalam tab. Suatu jenis hanya menampilkan tab yang memiliki pengaturan untuknya. 2D Contour adalah pengecualian: halamannya berupa satu kolom grup lipat dengan pita status di bagian atas (lihat [2D Contour](@/guide/operations/operations-2d.md#2d-contour)).

Tab-tabnya adalah:

- **Geometry:** pahat dan apa yang akan dipotong. Pilih muka, tepi, atau loop di viewport, lalu atur containment, offset, perpanjangan, serta batas tambahan atau terbuka jika jenis operasi tersebut memiliki area. Dengan **Source** diatur ke Selection, tombol **Align WCS (3-2-1)** hanya tampil untuk jenis yang menerima pilihan datum (sebuah muka datar, rantai tepi lurus, dan sebuah verteks atau lubang). Rotary Flow, Rotary Guided, Multi-Axis Contour, Wire Contour, Sinker Burn, dan Sinker Side Burn tidak menerima pilihan seperti itu, sehingga tidak menampilkan tombol.
- **Heights:** ketinggian clearance, retract, atas, dan bawah, serta dari mana masing-masing diukur.
- **Passes:** step over, kedalaman potong, allowance, dan pengaturan strategi khusus jenis operasi tersebut.
- **Lead in / Lead out:** cara pahat masuk, berpindah antarlevel, dan keluar dari pemotongan, serta gerakan penghubung antarpemotongan.
- **Feeds:** putaran spindel dan kecepatan pemakanan.
- **Machine:** hanya pada sedikit jenis yang menggerakkan fungsi mesin tersendiri.

Perubahan pada halaman masih tertunda sampai Anda mengklik **Apply** atau {{ <icon name="act-generate" /> }} **Generate**. **Close** dan perpindahan ke halaman lain juga menerapkannya; **Discard edits** pada menu tambahan di halaman tersebut membuangnya. Perubahan yang sudah diterapkan dapat dibatalkan dengan Ctrl+Z (Cmd+Z di macOS).

Setiap jenis pembubutan memiliki bagiannya sendiri, berisi pengaturan, nilai bawaan, dan penolakan yang umum, di [Operasi pembubutan](@/guide/operations/operations-turning.md).

## Apa yang dipilih oleh klik

Tombol **Pick** memakai rona pilihan yang samar saat tidak aktif. Tombol yang siaga memakai warna pilihan penuh dan garis tepi. Ini menandai target pemilihan yang aktif. Arahkan kursor ke muka, tepi, atau sudut yang terpilih di viewport untuk menyorot barisnya pada tab Geometry.

Setiap halaman yang menerima pilihan dari viewport (geometri operasi, batas, penyelarasan setting benda kerja, mate fixture, titik nol kerja) mengikuti aturan yang sama:

- **Muka berarti seluruh muka.** Mengklik di mana saja pada muka datar, atau pada dinding lengkung yang halus, memilih seluruhnya, tidak pernah salah satu segitiga yang dipakai untuk menggambar model.
- **Satu klik mengambil satu muka; klik ganda mengambil muka yang tangen.** Klik biasa memilih satu muka di bawah kursor. Klik ganda menambahkan muka yang bersambung darinya tanpa lipatan tajam (sebuah fillet dan dinding-dinding yang disambungnya), dalam langkah urungkan yang sama dengan klik pertama. Petunjuk mode Face menyatakannya: "Click: one face · Double-click: tangent faces". Pemilihan kotak mengambil satu item untuk setiap muka datar atau lengkung. **Do not touch** mengikuti aturan yang sama: satu klik melindungi satu muka, dan klik ganda melindungi rangkaian muka yang tangen.
- **Tepi adalah tepi model yang nyata:** tempat dua muka bertemu pada lipatan tajam, atau batas terbuka suatu lembaran. Garis di antara segitiga di dalam suatu muka, atau di sekeliling dinding halus, tidak pernah dapat dipilih.
- **Titik adalah sudut** tempat tepi-tepi model bertemu, atau ujung dari tepi terbuka. Verteks di dalam suatu muka atau di sepanjang tepi bulat bukanlah titik.
- **Hanya yang dapat Anda lihat.** Klik mengambil permukaan yang berada di depan, dan mengambil tepi atau sudut hanya jika terlihat di sana. Tidak ada yang di belakang komponen yang dipilih menembusnya; putar tampilan untuk menjangkaunya.
- **Hanya yang diminta halaman.** Di dekat suatu fitur, sudut diutamakan daripada tepi dan tepi daripada muka, tetapi hanya di antara jenis yang diterima halaman: bidang dipilih melalui sebuah muka, sehingga pilihannya tidak pernah menempel ke tepi.

Mode tepi memilih muka di antara tepi-tepi ketika tidak ada tepi di bawah kursor; Alt+klik (Option+klik pada macOS) memilih satu segmen tepi saja, bukan seluruh rantai. Aturan yang sama berlaku untuk pilihan yang dibuat agen AI melalui MCP berdasarkan id fitur: id yang tidak mungkin dipilih dengan klik akan ditolak, dan penolakannya menyebut id tersebut.

## Urutan

Operasi di-post sesuai urutan daftarnya di browser. Urutan mana yang dipilih, dan alasannya, dibahas di [Urutan operasi](@/guide/check-and-post/order-of-operations.md).

## Resep potong

Resep potong menyimpan pengaturan operasi yang memotong dengan baik, sehingga Anda dapat menggunakannya lagi pada geometri lain. Resep ini memuat jenis operasi, pahatnya, semua parameter (kedalaman, kedalaman potong, kecepatan pemakanan, tab, lead, ramp) dan bahan benda kerja yang berlaku. Resep disimpan di pustaka resep milik Anda sendiri, bukan di dokumen.

- **Save:** klik kanan sebuah operasi di browser lalu pilih **Save as Cut Recipe**. Ketik **Recipe name** dan klik **Save**. Jika nama tersebut sudah ada di pustaka, Anda akan ditanya sebelum resep itu diganti.
- **Apply:** klik kanan baris **Operations** lalu pilih **Apply Cut Recipe…**. Pilih sebuah resep, lalu klik **Apply to Current Pick** untuk menambahkan operasi pada model atau geometri yang Anda pilih sebelum membuka daftar, atau **Apply to Stock**. Operasi baru tersebut merupakan satu langkah undo dan belum dibuat lintasannya sampai Anda menjalankan generate.

Resep ditolak, dengan menyebut namanya, jika pahatnya sudah tidak ada di dokumen, atau jika bahannya bukan bahan yang berlaku; semua pemeriksaan untuk operasi baru juga berlaku. Melalui MCP, `save_cut_recipe`, `list_cut_recipes` dan `apply_cut_recipe` melakukan hal yang sama. Di jendela yang terbuka, `save_cut_recipe`, `rename_cut_recipe` atau `delete_cut_recipe` dari agen menunggu sampai Anda mengizinkan penulisan file.

Resep ini tidak sama dengan data potong pahat waterjet atau laser (per bahan dan ketebalan) di halaman [Mesin](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Pembuatan lintasan

{{ <icon name="act-generate" /> }} **Generate** menghitung lintasan pahat dan memeriksanya. Sebuah operasi dapat berada dalam salah satu dari tiga keadaan (ditunjukkan oleh ikonnya di browser):

- {{ <icon name="badge-never" /> }} **Never generated:** lintasan pahat belum pernah dibuat.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** sesuatu yang menjadi dasarnya (model, benda kerja, pahat, titik nol kerja, atau pengaturannya sendiri) telah berubah sejak lintasan dibuat. Jalankan generate lagi.
- {{ <icon name="badge-ok" /> }} **Up to date:** lintasan pahat yang tersimpan di cache sesuai dengan masukannya.

Di aplikasi desktop, lintasan pahat dibuat di latar belakang. Selama proses berjalan, sebuah kartu di bagian tengah atas viewport menampilkan **Pembuatan lintasan** beserta nama operasi, "(2 of 5)" jika ada operasi lain yang menunggu giliran, jumlah detik yang sudah berjalan, bilah kemajuan dan tombol **Cancel generation**. Kartu tersebut hilang ketika lintasan pahat selesai dibuat, ketika pembuatan ditolak (alasannya tetap ada di kartu **Issues**), atau ketika Anda membatalkan. Cancel mempertahankan lintasan pahat lama dan membuang operasi yang sedang menunggu.

Sementara itu jendela tetap dapat digunakan: Anda dapat memutar tampilan, memilih dan mengedit. Jika Anda mengedit, melakukan undo atau menghapus operasi saat lintasannya sedang dibuat, hasilnya dibuang dan sebuah pesan meminta Anda menjalankan generate lagi, sehingga hasil lama tidak pernah menimpa pengaturan yang lebih baru. **Regenerate all stale** menggunakan pekerja latar belakang dan kartu kemajuan yang sama. Seluruh batch diterapkan sebagai satu langkah yang dapat di-undo. **Cancel generation** menghentikan batch tanpa mengganti lintasan pahat lama. Generate tunggal yang Anda mulai sementara itu akan menunggu sampai batch selesai.

Jika CamCraft tidak dapat menghitung lintasan yang aman untuk suatu bagian dari operasi {{ <icon name="badge-warning" /> }}, CamCraft tidak memberikan lintasan yang hanya sebagian atau hasil tebakan: pembuatan berhenti dengan pesan yang menyebut pengaturan atau geometri yang bermasalah. Gerakan yang ditandai tidak aman oleh pemeriksaan diberi tanda di viewport, dan pesan yang menyebut suatu tempat dapat diklik untuk menampilkan tempat tersebut.

### Keadaan Failed, kemajuan dan Cancel

Pembuatan yang ditolak menghasilkan keadaan keempat, **Failed**: operasi menyimpan alasan dan lokasinya, menampilkan alasan tersebut di tempat keadaan operasi ditampilkan, dan tidak pernah di-post. Lihat [Membaca penolakan](@/guide/reference/refusals.md) untuk mengetahui apa yang menghapus keadaan ini.

Selama suatu pekerjaan berjalan, halaman operasi dan kartu kemajuan menunjukkan sejauh mana prosesnya. Operasi 3D menampilkan persentase, atau "step 7" jika hanya langkah yang dihitung. Operasi 2D tidak menampilkan persentase: kartu di bagian atas tampilan menunjukkan operasi, jumlah detik yang sudah berjalan dan bilah kosong, dan baris status di halaman operasi hanya menampilkan "Generating". Bilah terisi, dan persentase ditampilkan, hanya jika generator mengetahui totalnya. Persentase tidak pernah mundur, dan baru menunjukkan 100 % ketika lintasan pahat selesai dibuat.

**Cancel generation** pada overlay menghentikan pekerja pada pemeriksaan berikutnya. Pekerjaan yang dibatalkan tidak menulis lintasan pahat maupun entri riwayat, sehingga operasi yang belum pernah dibuat lintasannya tetap demikian, dan lintasan pahat lama tetap mempertahankan statusnya sendiri, masih berlaku atau stale. Cancel juga menghapus pekerjaan yang menunggu dalam antrean dan putaran Regenerate All. Generator 2D hanya dihentikan pada dua titik pemeriksaannya: pembatalan setelah pemeriksaan kedua membuang hasilnya, tetapi perhitungan mungkin tetap diselesaikan di latar belakang. Masalah yang masih terbuka pada suatu operasi, termasuk operasi yang gagal, juga ditampilkan di [Kartu Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Pemeriksaan

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} jika disembunyikan) menampilkan semua lintasan pahat yang tersimpan di cache sekaligus.
- {{ <icon name="act-simulate" /> }} **Simulate** menjalankan program terhadap benda kerja. Kartu pemutaran di bagian bawah tampilan memiliki tombol mundur, putar atau jeda dan maju, garis waktu dengan satu segmen bernama untuk setiap operasi, waktu, kecepatan, serta **Stop**, yang keluar dari simulasi. Klik atau seret pada garis waktu untuk memindahkan penunjuk putar; klik nama operasi untuk menuju ke awalnya. Arahkan mouse ke bagian garis waktu milik suatu operasi untuk membaca namanya, waktunya, serta awal dan akhirnya. Waktu semua operasi dijumlahkan menjadi waktu total. Garis waktu tidak menghitung penggantian pahat, jeda atau pergantian setting benda kerja. Ini adalah waktu simulasi: waktu ini menggunakan laju mesin, dan gerakan cepat menuju suatu operasi dihitung dalam operasi tersebut. Waktu ini berbeda dari perkiraan pada daftar pahat, halaman operasi, lembar setting benda kerja dan di MCP, yang menghitung lintasan masing-masing operasi sendiri dengan gerakan cepat 100 mm/s dan menambahkan 20 s untuk setiap penggantian pahat. Pada jendela yang terlalu pendek untuk kartu tersebut, Pause dan Stop tetap ada di bilah kecil di kanan bawah tampilan. **Next op** (Page Down) dan **Previous op** (Page Up) menjeda pemutaran di awal suatu operasi, dengan benda kerja sebagaimana ditinggalkan oleh operasi-operasi sebelumnya. Teks pembacaan menyebutkan operasi dan pahat yang memotong, beserta nomor T-nya. Tanda tipis pada garis waktu menunjukkan setiap penggantian pahat, dan tooltip setiap segmen memberikan nomor T operasinya. Jika jendela terlalu pendek untuk kontrol pemutaran, bilah kecil di kanan bawah tampilan tetap menyediakan **Pause** (atau **Play**) dan **Stop**, sehingga Anda selalu dapat menghentikan pemutaran.
- {{ <icon name="tree-stock" /> }} **Deviate** membandingkan benda kerja yang sudah dimesin dengan model dan mewarnai tempat bahan masih tersisa atau tempat program memotong ke dalam komponen. **Frame rest** dan **Frame gouge** mengarahkan tampilan ke titik terburuk masing-masing.

Jenis multi-axis, Probe, Plasma Profile, Waterjet Profile, Laser Profile dan jenis EDM (Wire Contour, Sinker Burn, Sinker Side Burn) masing-masing memiliki referensi sendiri, berisi pengaturan, nilai bawaan dan penolakan yang umum: [Operasi multi-axis](@/guide/multi-axis/operations-multiaxis.md), [Probing](@/guide/operations/operations-probing.md), [Pemotongan plasma](@/guide/operations/operations-plasma.md), [Pemotongan waterjet](@/guide/operations/operations-waterjet.md), [Pemotongan laser](@/guide/operations/operations-laser.md) dan [Wire EDM dan sinker EDM](@/guide/operations/operations-edm.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

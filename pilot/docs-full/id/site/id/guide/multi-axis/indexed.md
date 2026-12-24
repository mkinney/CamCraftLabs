+++
title = "Pengerjaan terindeks: 3+1 dan 3+2"
description = "Putar sumbu putar ke sudut tetap, lalu potong dengan operasi 3 sumbu biasa."
weight = 2
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Pada pengerjaan terindeks, sumbu putar tetap diam selama pahat memotong. Pahat atau komponen ditahan pada satu orientasi selama seluruh operasi, sehingga proses potong itu sendiri adalah pengerjaan 3 sumbu biasa. Gunakan cara ini untuk beberapa muka dari satu komponen dalam satu setting benda kerja, untuk menjangkau muka yang bersudut, dan agar dapat memakai pahat yang lebih pendek pada fitur yang dalam.

CamCraft memiliki satu kontrol untuk kedua jenis tersebut: grup **Tilted plane (3+2)** pada operasi planar. Ini bukan mode mesin tersendiri.

## Cara mengaturnya

1. Pasang file mesin dengan sumbu putar yang Anda perlukan (lihat [daftar file bawaan](@/guide/multi-axis/_index.md)).
2. Tambahkan operasi planar. Operasi berikut menerima kemiringan: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer, dan Circular. Pengeboran, operasi 3D dan multi-sumbu, pembubutan, Trochoidal Slot, Probe, dan Plasma tidak memilikinya.
3. Di propertinya, centang **Tilted plane (3+2)**. Atur **Tool axis A** dan **Tool axis B** (derajat) serta **Plane origin** X, Y, dan Z (titik tempat bidang potong ditambatkan, dalam mm koordinat global). A dibatasi pada -90..90 dan B pada -180..180 saat perintah dibuat; nilai lain ditolak. C diserahkan kepada mesin.
4. Setiap gerakan operasi mempertahankan satu pose tersebut. Pilihan geometri, offset, dan garis batas operasi dibaca pada bidang miring, dengan X dan Y milik bidang itu sendiri.

Setiap operasi membawa kemiringannya sendiri, sehingga satu setting benda kerja dapat memuat beberapa indeks: atur kemiringan yang berbeda pada tiap operasi. Mengubah kemiringan adalah penyuntingan parameter biasa yang dapat dibatalkan (undo).

**3+1** adalah kemiringan dengan A diatur dan B nol pada mesin dengan satu meja A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** mengatur A dan B sekaligus pada mesin dengan dua sumbu putar (`tilthead.mch`).

## Titik nol kerja (work offset) pada setiap indeks

Pada mesin dengan meja putar, titik nol kerja ditempatkan dalam kerangka koordinat setting benda kerja, dan post-processor terindeks memutar meja mengelilingi garis sumbu putar. `tormach.cps` dan `haas.cps` menulis lintasan miringnya dalam kerangka terindeks, sehingga Y0 dan Z0 titik nol kerja harus berada pada garis sumbu A; masing-masing menyatakan hal ini dalam catatan pada indeks pertama. Pemeriksaan ayunan indeks memakai asumsi yang sama: titik nol WCS berada pada garis sumbu putar. Setting benda kerja yang titik nol WCS-nya berada di tempat lain (sisi pertama dengan titik nol kerja pada permukaan atas benda kerja) menyatakan seberapa jauh titik nol itu dari pivot, dan pemeriksaan mengukur dari sana ([Ayunan indeks](@/guide/multi-axis/checks.md#index-swing)).

Cara sebuah indeks ditulis ke G-code bergantung pada post-processor:

- `tormach.cps` menulis A tersendiri, sebagai `G0 A..` setelah penarikan ke Z aman mesin, pada awal sebuah bagian program. Pada muka terindeks, ia tidak menulis word A pada gerakan potong. Ia menolak kemiringan B atau C, A yang melewati jarak gerak yang dinyatakan, busur dalam keadaan miring (lintasan miring berupa tali busur), gerakan selain `G0` / `G1` lurus yang memutar A, dan kemiringan pada mesin tanpa A yang berputar pada sumbu X. A yang berputar di dalam suatu operasi ditulis dalam `G93` (lihat [4 sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` menulis A dengan cara yang sama, sebagai `G53 G0 Z` ke Z aman mesin lalu `G0 A..` tersendiri, pada awal sebuah bagian program, dengan `M11` sebelumnya dan `M10` sesudahnya bila opsi **Use rotary brake codes** aktif. Ia memutar A kembali ke 0 pada akhir program. Ia menolak kemiringan B atau C, A yang melewati jarak gerak yang dinyatakan, busur, siklus tetap, atau gerakan probe pada A yang diindeks maupun yang memutar A, A yang berputar di dalam suatu operasi pada mesin yang tidak menyatakan laju A, dan kemiringan pada mesin tanpa A yang berputar pada sumbu X. A yang berputar di dalam suatu operasi ditulis dalam `G93` (lihat [4 sumbu kontinu](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` dan `doosan-dnm.cps` dengan `machine.rtcp` bernilai true mengaktifkan `G43.4` dan menulis sudut-sudutnya (lihat [Mesin, kinematika, dan TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` mendukung pengerjaan AC terindeks tipe meja-meja dengan data pivot hasil pengukuran. Ia menolak gerakan sumbu putar simultan. Gunakan contoh trunnion hanya setelah mengganti Dimensi rekaannya dengan nilai hasil pengukuran.
- Post-processor lain menolak kemiringan.

## DXF dalam setting benda kerja 3+2

Bila setting benda kerja kedua membawa benda kerja dari model dan memutarnya dengan penyelarasan komponen (misalnya A -90), muka atas lama benda kerja berdiri pada sisinya. `import_dxf` ke dalam setting benda kerja tersebut meletakkan profil pada bidang atas milik setting itu sendiri: tingginya adalah Z tertinggi dari benda kerja yang telah diputar dalam kerangka koordinat setting, yaitu bagian atas benda kerja yang ditampilkan `get_job`. Bidang tersebut harus datar dalam kerangka koordinat setting, sehingga putarannya hanya pada Z. Titik nol XY dan putaran pada Z adalah milik benda kerja sebelum penyelarasan, sehingga penyelarasan tidak menggeser profil. Benda kerja dari model yang miring tanpa penyelarasan yang menjelaskan kemiringannya, dan benda kerja tanpa bagian atas yang berhingga, akan ditolak, dengan pesan yang menyebut namanya. `import_svg`, `insert_text`, dan `insert_outline_text` menyebutkan alasan yang sama bila benda kerja tidak memiliki bagian atas yang datar. Benda kerja yang tegak dan setiap setting benda kerja 3 sumbu biasa mempertahankan penempatannya.

## Apa yang diperiksa

- Pemeriksaan mesin saat post: kemiringan pada mesin yang tidak menyatakan adanya sumbu putar yang dapat memiringkan pahat atau komponen, sudut di luar jarak gerak sumbu putar, dan pose yang tidak dapat dicapai oleh satu-satunya sumbu putar mesin masing-masing disebutkan dan memblokir post.
- Kompensasi pahat di sisi kontrol tidak berlaku pada 2D Contour yang dimiringkan: pilih **In computer**.
- Shank pahat dan pemegang pahat terhadap komponen dan fixture di sepanjang gerakan miring.
- Ayunan indeks: lihat [Pemeriksaan](@/guide/multi-axis/checks.md).

![Contoh facing terindeks CamCraft yang tidak aman dengan peringatan gouge di atas benda kerja persegi panjang](../../../images/guide/op-indexed-3plus2.png)

**Contoh tidak aman. Jangan di-post atau dikerjakan di mesin.** Tangkapan layar menunjukkan lintasan versi sebelumnya untuk `Indexed Face1` dalam `examples/guide-multiaxis.camproj`. Tampak **30 peringatan gouge** di tempat pahat masuk ke permukaan jadi yang dilindungi dan **1 peringatan first-traverse-low**. Setelah penggantian pahat, gerakan cepat pertama dapat melintasi bagian mana pun dari benda kerja. Pada tangkapan layar, sudut tertinggi berada 11.114 mm di sepanjang sumbu pahat yang miring dari titik nol bidang, sedangkan ketinggian aman (clearance) hanya 10 mm di sepanjang sumbu tersebut.

Operasi yang tersimpan kini mengatur ketinggian aman (clearance) ke 34 mm dan Top Z ke 30 mm, dengan kedalaman potong 1.5 mm. Dalam acuan ketinggian operasi tersebut, sudut tertinggi benda kerja berada pada 31.114 mm. Potongan pertama membuang paling banyak 1.114 mm benda kerja, dan ketinggian aman berada di atas sudut itu. Lintasan yang dibuat ulang masih memiliki **51 peringatan gouge** di tempat lintasan memotong permukaan jadi yang dilindungi. Post-processor menolak proyek selama peringatan ini masih ada.

Untuk setting benda kerja pemesinan, atur ketinggian aman (clearance) di atas benda kerja dan semua fixture. Selaraskan bidang miring dan titik nolnya dengan muka yang dituju, lalu perbaiki kedalaman potong dan garis batas pemotongan agar pahat tidak mengenai model jadi yang dilindungi. Buat ulang lintasan pahat dan pastikan tidak ada peringatan gouge atau tabrakan sebelum melakukan post atau pemesinan. Program berpose miring yang dilaporkan simulasi benda kerja sebagai "not judged" belum lulus pemeriksaan keselamatan. Lihat [Pemeriksaan](@/guide/multi-axis/checks.md).

## Resep: blok tiga sisi, 3+1

Pada mesin dengan meja A (misalnya file Tormach microARC 4).

1. Klem blok pada sumbu putar dan tempatkan titik nol kerja pada garis sumbunya.
2. Operasi 1: 2D Pocket atau Face pada bagian atas, tanpa kemiringan (A0).
3. Operasi 2: salin operasi itu, centang **Tilted plane (3+2)**, A = 90, B = 0, dan atur Plane origin ke titik pada muka tersebut.
4. Operasi 3: sama, dengan A = -90.
5. Jalankan setiap operasi, lalu Post.

Pada meja dengan satu sumbu A, pengaturan bidang miring di CamCraft ini menjangkau sudut A dari -90 hingga 90 derajat. Untuk mencapai muka yang berlawanan, gunakan setting benda kerja kedua dengan penyelarasan komponen **Flip over X**. Gunakan operasi planar tanpa bidang miring dalam setting benda kerja yang diselaraskan itu; menggabungkan penyelarasan setting benda kerja dengan bidang miring akan ditolak.

## Resep: lubang bersudut, 3+2

Operasi mengebor (Drill) CamCraft tidak membawa kemiringan, sehingga lubang yang tidak vertikal dipotong sebagai lingkaran: pada mesin dengan tilt-head, tambahkan operasi **Circular** (pocket melingkar dengan pusat dan radius yang ditentukan), centang **Tilted plane (3+2)**, atur A dan B agar sumbu pahat searah dengan lubang, tempatkan titik nol bidang (Plane origin) pada titik masuk lubang, dan atur kedalamannya. Siklus mengebor pada sudut miring belum diimplementasikan.

## Belum diimplementasikan

- Siklus mengebor miring.
- Penilaian program miring dalam simulasi benda kerja: program berpose dilaporkan "not judged" dengan menyebut namanya, bukan dinilai seolah-olah pahat berdiri tegak. Pemeriksaan jangkauan dan tangkai pahat di atas tetap dijalankan.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

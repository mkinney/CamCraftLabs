+++
title = "Alur kerja umum"
description = "Resep tugas, mulai dari facing sebuah blok hingga post ulang untuk mesin lain."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Resep panduan singkat, satu untuk setiap tugas. Resep ini bukan referensi: masing-masing menautkan halaman yang menjelaskan layarnya secara mendalam. Setiap resep berakhir dengan cara yang sama: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, lalu {{ <icon name="act-post" /> }} **Post**, yang akan menolak dan menyebutkan nama hal yang bermasalah jika ada sesuatu yang tidak aman (lihat [Membaca penolakan](@/guide/reference/refusals.md)). Post yang lolos bukanlah jaminan; baca programnya dan lakukan dry run ([Posting](@/guide/check-and-post/posting.md)).

Resep-resep ini memakai satu komponen contoh: `testdata/models/Milling-test.step` di repositori, sebuah model STEP kecil. Komponen STEP apa pun milik Anda juga dapat dipakai dengan cara yang sama.

Semua resep dimulai dengan cara yang sama: {{ <icon name="folder-open" /> }} **Model** untuk mengimpor komponen, {{ <icon name="tree-stock" /> }} **Stock** untuk mendeskripsikan blok, {{ <icon name="tree-wcs" /> }} **Origin** untuk menempatkan titik nol kerja, {{ <icon name="tools" /> }} **Tools** > **New tool…** untuk membuat pahat ([Menjalankan pertama kali](@/guide/getting-started/first-run.md)).

## Frais muka bagian atas benda kerja

1. Di halaman **Stock** pilih Box, lalu gunakan **Fit to Models** agar blok menutupi komponen. Fit to Models terlebih dahulu menerapkan sumbu, bentuk, posisi, dan putaran benda kerja yang sudah Anda rancang di halaman tersebut, sehingga Anda tidak perlu mengklik Apply sebelumnya. Setiap muka kotak memiliki sisa bahan untuk pengerjaan berikutnya (allowance) sendiri: beri muka atas bahan lebih yang ingin Anda buang dengan frais muka.
2. Buat pisau frais datar atau frais muka di **Tools** > **New tool…**, yang lebih besar daripada lebar lintasan yang Anda inginkan.
3. Tambahkan **Face** pada tab **2D**. Operasi ini memotong dari bagian atas benda kerja turun sampai bagian atas komponen, dengan langkah 0.5 mm. Untuk mengubahnya, gunakan **Cut Z** dan, di bawah **Levels**, **Stepdown** pada **Heights**. Pada **Passes**, atur **Stepover (Y spacing)**.
4. Klik **Generate**, lalu **Simulate**: pahat harus membersihkan seluruh bagian atas benda kerja. **Deviate** menampilkan bahan yang masih tersisa.

Selengkapnya: [Operasi](@/guide/operations/_index.md).

## Membuat blok tegak lurus dalam dua setting benda kerja

1. Siapkan sisi pertama seperti di atas: **Face**, lalu **Contour** di sekeliling bagian luar, dengan menyisakan bahan sebanyak yang ingin Anda sediakan untuk lintasan akhir.
2. Setup > **Setups** > **New setup**, dengan **Carry stock and WCS over** dicentang. Setting benda kerja yang baru dimulai dari salinan benda kerja dan titik nol kerja milik setting yang pertama.
3. Tempatkan ulang benda kerja dan titik nol kerja untuk mendeskripsikan blok yang sudah dibalik (halaman Settings milik setting benda kerja memuat penyelarasan, termasuk pembalikan seperti **Flip over X**).
4. Pada halaman Settings milik setting benda kerja yang baru, atur sumber benda kerja ke hasil yang ditinggalkan setting pertama, sehingga verifikasi melihat blok yang sudah difrais muka dan dibentuk profilnya.
5. Tambahkan **Face** sampai ketebalan akhir. **Generate**, **Simulate**.
6. **Post** menulis program untuk setiap setting benda kerja. CamCraft menolak benda kerja yang diteruskan dari setting sebelumnya jika tidak dapat memverifikasinya, misalnya antara setting benda kerja pada mesin yang berbeda.

Selengkapnya: [Setting benda kerja](@/guide/set-up/setups.md).

## Membuat pocket dan kontur pada komponen 2D

1. Impor model STEP dan atur benda kerja seperti di atas.
2. Tambahkan **Pocket** pada tab **2D**. Pada **Geometry**, pilih muka dasar pocket atau loop-nya di viewport (satu klik memilih seluruh muka).
3. Pada **Heights** atur **Bottom Z** di dasar pocket, dan atur **Stepdown** di bawah **Levels**. Pada **Passes** atur **Stepover** dan **Stock to leave** agar roughing menyisakan bahan untuk lintasan finishing.
4. Klik **Generate**. Tambahkan **Pocket** kedua atau **Contour** pada geometri yang sama dengan **Stock to leave** bernilai nol untuk lintasan finishing, dan **Contour** di sekeliling bagian luar dengan cara yang sama. Untuk finishing dinding dengan satu pahat, Anda juga dapat mengaktifkan **Finish in this operation** di **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes**, dan **Spring passes**) alih-alih menambahkan operasi kedua; tetap gunakan operasi pengkasaran dan finishing yang terpisah setiap kali Anda memerlukan pahat yang berbeda, strategi gerakan masuk yang berbeda, atau lintasan finishing **Pocket** tersendiri.
5. **Simulate** dan **Deviate**; tombol **Frame gouge** dan **Frame rest** membawa tampilan ke titik-titik terburuk.

## Mengebor dan mengetap pola lubang

1. Tambahkan **Drill** pada tab **Drill**. Klik **Detect holes** untuk menemukan lubang pada model, atau pilih sendiri lubangnya: klik **Pick holes** pada tab Geometry, lalu klik dinding lubang atau tepi bulatnya di tampilan untuk menambahkannya, dan klik lubang yang ada di daftar untuk mengeluarkannya. Setiap pemilihan merupakan satu langkah undo. Klik tersebut berfungsi dalam mode pemilihan Models bawaan, dan klik kedua dari klik ganda tidak mengeluarkan lubang itu lagi. Klik **Stop picking holes** jika sudah selesai. Bore (boring) dan Thread (ulir) memiliki tombol yang sama; melalui MCP, `add_picked_hole` dan `remove_picked_hole` melakukan hal yang sama.
2. Pilih siklus (**Cycle**): spot, drill (mengebor), peck (peck drilling), deep, atau tap. Untuk peck, atur **Peck depth**.
3. Tambahkan satu operasi untuk setiap pahat: spot drill (bor pendek dan kaku untuk titik awal lubang) terlebih dahulu, lalu mata bor, lalu tap (atau operasi **Thread** pada tab **2D** untuk memfrais ulir).
4. **Generate** masing-masing, **Simulate**, lalu **Post**. Rigid tapping memerlukan mesin yang menyatakan mendukungnya; mesin tanpa dukungan itu ditolak, dan pesan penolakannya menyebut nama mesin tersebut.

## Membuat chamfer dan deburring pada tepi

1. Tambahkan **Chamfer** pada tab **2D** untuk tepi yang Anda pilih, atau **Deburr** pada tab **3D** untuk menumpulkan semua tepi.
2. Gunakan pahat chamfer atau pisau frais ujung bola kecil; atur ukurannya di **Tools**.
3. **Generate**, lalu **Deviate** untuk memeriksa penumpulan tepi terhadap model.

## Roughing dan finishing 3D pada permukaan

1. Tambahkan **Adaptive** pada tab **2D** atau strategi roughing 3D di bawah **3D Pocket**, dengan **Stock to leave** pada **Passes** untuk finishing.
2. Tambahkan **3D Finish** dan pilih strategi (paralel, scallop, waterline, pencil, dan lainnya). Gunakan pisau frais ujung bola.
3. Untuk pemesinan sisa material, gunakan pengaturan **Rest roughing** pada operasi roughing agar operasi itu mengerjakan apa yang ditinggalkan operasi sebelumnya.
4. **Generate** masing-masing, **Simulate**, **Deviate**: cari gouge (pahat memotong terlalu dalam) terlebih dahulu, material sisa kemudian.

## Membubut komponen sederhana pada mesin bubut

1. Klik tombol mode mesin di samping tab ribbon dan pilih **Turning**. Ribbon kini menyertakan tab **Turn**.
2. Atur benda kerja sebagai silinder dan tempatkan titik nol kerja di cekam atau pada permukaan ujung (face) benda kerja.
3. Tambahkan **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading**, dan **Part**, dalam urutan tersebut, masing-masing dengan pahatnya sendiri.
4. **Generate** masing-masing secara berurutan, **Simulate**, lalu **Post** dengan post Fanuc Lathe.

## Memotong komponen dari lembaran

Pada router: ikuti panduan lengkap di [Komponen router pertama Anda](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, sudut `G54`, `Drill`, `2D Pocket`, dan `2D Contour` dengan jembatan penahan (tab) — **Tab count**, **Tab width**, dan **Tab height** di bawah **Passes** — ditambah catatan router bengkel RichAuto DSP A11).

Pada meja plasma: klik tombol mode mesin dan pilih **Plasma cutting**, tambahkan **Plasma Profile**, lalu atur **Compensation** dan **Direction** pada halamannya. Buat alat potong obor dengan **Kerf width**; **Pierce height** ada di halaman operasi.

**Simulate** dan **Post** seperti biasa.

## Melakukan post ulang suatu pekerjaan untuk mesin lain

1. Buka halaman **Machine** milik setting benda kerja dan **Load machine (.mch)**, atau pilih mesin lain, kemudian pilih post-nya di halaman **Post**.
2. Buat ulang operasi yang sudah usang (**Regenerate all stale**, atau **Generate** pada masing-masing).
3. **Post**. Baca apa yang ditolak: penolakan karena limit mesin menyebut sumbu atau pengaturan beserta limitnya. Perbaiki setting benda kerja, bukan limitnya.

## Menggunakan pustaka pahat

**Tools** dapat mengekspor pustaka (**Export library…**) dan **Import library…** membacanya kembali, sehingga pahat dapat digunakan ulang di berbagai pekerjaan.

## Menyimpan susunan panel

Buka **View > Panels > Panel setups...** setelah menyusun panel. Masukkan nama dan pilih **Save current setup**. Pilih **Load** di samping susunan tersimpan untuk memulihkannya, atau **Delete** untuk menghapusnya. **Reset layout** kembali ke susunan bawaan.

Susunan yang disimpan mempertahankan panel yang terbuka, ukuran pembagian, urutan tab, tab aktif, panel yang diciutkan, dan posisi jendela mengambang.

Anda tidak memerlukan susunan tersimpan agar panel tetap berada di tempat Anda meletakkannya. Saat CamCraft ditutup, susunan pada saat itu disimpan, dan saat dijalankan berikutnya CamCraft terbuka dengan susunan tersebut: panel Properties yang Anda pindahkan ke kiri, di bawah Browser, masih ada di sana. **Open with the panels as they were at the last close** aktif secara bawaan. Nonaktifkan opsi ini untuk memulai dengan tata letak bawaan. Reset (**Reset layout**, atau **Reset to default** di jendela ini) sebelum Anda menutup akan menghasilkan tata letak bawaan saat dijalankan berikutnya. Jika susunan dari penutupan terakhir tidak dapat dibaca, susunan terakhir yang Anda simpan atau muat akan digunakan, jika tidak ada maka tata letak bawaan, dan baris status menyebutkan alasannya.

Susunan panel adalah pengaturan aplikasi di `panel-setups.json`, terpisah dari proyek. Memuat suatu susunan mengubah keadaan tampilan dan tidak masuk ke riwayat undo.

## Belum tersedia

Mengimpor pustaka pahat dari sistem lain, dan mode mesin router (jembatan penahan (tab) sudah dapat digunakan saat ini pada operasi kontur (Contour) untuk mesin frais), tidak dijelaskan di sini karena belum ada di `main`.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

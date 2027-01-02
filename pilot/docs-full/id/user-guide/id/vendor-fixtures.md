> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Menggunakan STEP fixture atau ragum dari vendor

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Vendor pelat fixture, subplate, dan ragum modular menerbitkan model STEP dari peralatan fisik mereka. Halaman ini menunjukkan cara memasukkan salah satunya ke CamCraft sebagai fixture, memutarnya ke orientasi yang benar, menempatkannya pada mesin, dan menyimpannya ke pustaka fixture. Label di bawah ini adalah label yang ditampilkan aplikasi.

## 1. Buka model: satuan dan skala

1. Pilih **File > Model** (Ctrl+O) lalu pilih file `.step` (atau `.stp`).
2. File STEP yang menyatakan satuan inci dibaca dalam inci dan ditampilkan dalam milimeter. Periksa satu dimensi yang sudah diketahui terhadap gambar kerja dari vendor (misalnya, panjang keseluruhan sebuah pelat). Jika selisihnya sebesar 25.4 kali, satuan file tersebut tidak sesuai dengan yang tertulis pada gambar kerja; mintalah model metrik atau model yang sudah diperbaiki kepada vendor sebelum melanjutkan.
3. Halaman **Post** pada setting benda kerja memiliki pilihan **Program units**, yaitu **Millimeters** atau **Inches**. Pilihan ini mengubah cara angka ditampilkan dan diketik, serta satuan program hasil posting. Model itu sendiri selalu disimpan dalam milimeter.
4. Perakitan STEP yang memindahkan, memutar, atau mengulang sebuah komponen melalui occurrence-nya akan ditolak, dan pesannya menyebutkan nama bodi tersebut. CamCraft belum menerapkan penempatan perakitan (#6707). Sebelum #6707, komponen semacam itu masuk di tempat yang salah, atau hanya satu salinan. Mintalah vendor memberikan model sebagai satu komponen, atau ekspor dari program CAD sebagai satu komponen tanpa struktur perakitan.

## 2. Atur orientasinya agar duduk di atas meja

Model harus duduk dengan muka pemasangannya menghadap ke bawah, di atas meja mesin.

1. Pilih model yang diimpor di pohon browser untuk membuka halaman **Model**-nya. Tombol **Turn X+ / X- / Y+ / Y- / Z+ / Z-** memutar model seperempat putaran terhadap sumbu global (world) dan langsung diterapkan.
2. Untuk sudut lainnya, ketik **Tilt about X (roll)**, **Tilt about Y (pitch)**, dan **Turn about Z (yaw)** dalam derajat (serta **X**, **Y**, **Z** untuk memindahkannya), lalu tekan **Apply**. Setiap perubahan merupakan satu langkah urungkan (undo). (Kontrol putar dan **Align WCS (3-2-1)** pada **Setup > Origin** memindahkan sistem koordinat benda kerja milik setting benda kerja, bukan model. Jangan gunakan kontrol tersebut untuk menegakkan fixture.)
3. Lihat model dari atas sebelum melanjutkan: komponen harus berdiri seperti posisinya nanti saat duduk di mesin.

## 3. Tandai sebagai fixture

1. Di pohon browser, buka menu model dan pilih **Use as fixture** (atau **Stop using as fixture** untuk membatalkannya).
2. Fixture diperiksa terhadap tabrakan dengan lintasan pahat. Fixture tidak dikerjakan dengan mesin: CamCraft menolak operasi yang sumbernya adalah fixture.
3. Untuk menambahkan fixture langsung dari file, buka simpul **Fixtures** pada setting benda kerja dan pilih **Import fixture…**.

## 4. Tempatkan pada mesin

1. Buka **Setup > Setups**, cari fixture di bagian **Fixtures**, lalu pilih **Locate part…** pada barisnya.
2. Pilih satu hingga tiga mate: sebuah muka atau verteks pada komponen, lalu muka atau verteks fixture tempatnya duduk. Mate yang umum adalah permukaan dasar, rahang tetap, dan stopper (tiga titik, 3-2-1).
3. Jika perlu, atur offset (jarak geser) dalam milimeter atau putaran dalam derajat, lalu pilih **Apply locate**. CamCraft menolak penempatan yang membuat komponen berada di dalam fixture dan menjelaskan alasannya.
4. Penempatan yang sama dapat dimulai dari baris **Locate in fixture** milik komponen pada halaman model.

## 5. Simpan ke pustaka dan gunakan kembali

1. Pada simpul **Fixtures** milik setting benda kerja, pilih **Save fixture to library…**. CamCraft bertanya dahulu sebelum mengganti entri yang bernama sama.
2. Di setting benda kerja atau dokumen lain, buka simpul **Fixtures** dan pilih **Insert from library…**, lalu pilih entrinya.

## 6. Batasan yang perlu diketahui

- **Bukaan rahang tidak dapat diubah.** Model ragum dari vendor hanya memiliki satu bukaan rahang. Buat modelnya pada bukaan yang akan Anda gunakan, atau gunakan ragum parametrik bawaan (dirilis dalam PR #802, #788).
- **Kisi lubang pelat fixture.** Pelat fixture bawaan menempatkan fixture pada kisi lubang dalam satu langkah (dirilis dalam PR #823, #819). Gunakan **Locate part…** untuk menempatkan fixture yang tidak berada pada kisi pelat.
- **Periksa jarak bebas.** Keakuratan model hanya setara dengan keakuratan file dari vendor. Periksa jarak bebas terhadap peralatan fisik yang sebenarnya sebelum potongan pertama.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=id&commit=485ba2026fa8702e87091060be95f53cab10e857) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=id&commit=485ba2026fa8702e87091060be95f53cab10e857).

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Menggunakan STEP lekapan atau ragum daripada vendor

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Vendor plat lekapan, plat tapak dan ragum modular menerbitkan model STEP bagi perkakasan mereka. Halaman ini menunjukkan cara membawa masuk model sedemikian ke dalam CamCraft sebagai lekapan, memusingkannya ke orientasi yang betul, meletakkannya pada mesin, dan menyimpannya ke pustaka lekapan. Label di bawah ialah label yang dipaparkan oleh aplikasi.

## 1. Buka model: unit dan skala

1. Pilih **File > Model** (Ctrl+O) dan pilih fail `.step` (atau `.stp`).
2. Fail STEP yang mengisytiharkan inci dibaca dalam inci dan dipaparkan dalam milimeter. Periksa satu dimensi yang diketahui berbanding lukisan vendor (contohnya, panjang keseluruhan plat). Jika ia tersasar sebanyak 25.4 kali ganda, unit fail itu bukan seperti yang dinyatakan pada lukisan; minta model metrik atau model yang telah dibetulkan daripada vendor sebelum meneruskan.
3. Halaman **Post** bagi persediaan mempunyai pilihan **Program units**, iaitu **Millimeters** atau **Inches**. Pilihan ini mengubah cara nombor dipaparkan dan ditaip, serta unit atur cara yang di-post. Model itu sendiri sentiasa disimpan dalam milimeter.
4. Pemasangan STEP yang menggerakkan, memusingkan atau mengulang sesuatu bahagian melalui kemunculannya (occurrences) ditolak, dan mesej tersebut menyebut nama jasad berkenaan. CamCraft belum lagi menggunakan penempatan pemasangan (#6707). Sebelum #6707, bahagian sedemikian dibawa masuk di tempat yang salah, atau hanya satu salinan sahaja. Minta model itu daripada vendor sebagai satu bahagian, atau eksport daripada perisian CAD sebagai satu bahagian tanpa struktur pemasangan.

## 2. Halakan model supaya terletak di atas meja mesin

Model mesti terletak dengan muka pelekapnya menghadap ke bawah, di atas meja mesin.

1. Pilih model yang diimport dalam pepohon pelayar untuk membuka halaman **Model** miliknya. Butang **Turn X+ / X- / Y+ / Y- / Z+ / Z-** memutarkan model sebanyak suku pusingan mengelilingi paksi dunia dan digunakan serta-merta.
2. Untuk sudut lain, taip **Tilt about X (roll)**, **Tilt about Y (pitch)** dan **Turn about Z (yaw)** dalam darjah (serta **X**, **Y**, **Z** untuk menggerakkannya), kemudian tekan **Apply**. Setiap perubahan ialah satu langkah buat asal. (Kawalan pusingan dan **Align WCS (3-2-1)** pada **Setup > Origin** menggerakkan sistem koordinat bahan kerja bagi persediaan, bukan model. Jangan gunakannya untuk menegakkan lekapan.)
3. Lihat model dari atas sebelum meneruskan: bahagian itu hendaklah berdiri sebagaimana ia akan terletak pada mesin.

## 3. Tandakan model sebagai lekapan

1. Dalam pepohon pelayar, buka menu model dan pilih **Use as fixture** (atau **Stop using as fixture** untuk membatalkannya).
2. Lekapan diperiksa untuk perlanggaran dengan laluan mata alat pemotong. Ia tidak dimesin: CamCraft menolak operasi yang sumbernya ialah lekapan.
3. Untuk menambah lekapan terus daripada fail, buka nod **Fixtures** bagi persediaan dan pilih **Import fixture…**.

## 4. Letakkan lekapan pada mesin

1. Buka **Setup > Setups**, cari lekapan dalam ruangan **Fixtures** dan pilih **Locate part…** pada barisnya.
2. Pilih satu hingga tiga kekangan pasangan: muka atau bucu bahagian, kemudian muka atau bucu lekapan tempat ia diletakkan. Kekangan pasangan yang lazim ialah permukaan dasar, rahang tetap dan penahan (tiga titik, 3-2-1).
3. Tetapkan ofset dalam milimeter atau pusingan dalam darjah jika perlu, kemudian pilih **Apply locate**. CamCraft menolak penempatan yang meletakkan bahagian di dalam lekapan dan menyatakan sebabnya.
4. Penempatan yang sama boleh dimulakan daripada baris **Locate in fixture** bagi bahagian pada halaman model.

## 5. Simpan ke pustaka dan gunakan semula

1. Pada nod **Fixtures** bagi persediaan, pilih **Save fixture to library…**. CamCraft bertanya terlebih dahulu sebelum menggantikan entri yang sama nama.
2. Dalam persediaan atau dokumen lain, buka nod **Fixtures** dan pilih **Insert from library…**, kemudian pilih entri tersebut.

## 6. Had yang perlu diketahui

- **Bukaan rahang tidak berubah.** Model ragum daripada vendor mempunyai satu bukaan rahang sahaja. Modelkannya pada bukaan yang akan anda gunakan, atau gunakan ragum parametrik terbina dalam (dikeluarkan dalam PR #802, #788).
- **Grid lubang plat lekapan.** Plat lekapan terbina dalam meletakkan lekapan pada grid lubang dalam satu langkah (dikeluarkan dalam PR #823, #819). Gunakan **Locate part…** untuk meletakkan lekapan yang tidak berada pada grid plat.
- **Periksa kelegaan.** Model hanya setepat fail vendor. Periksa kelegaan berbanding perkakasan sebenar sebelum pemotongan pertama.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

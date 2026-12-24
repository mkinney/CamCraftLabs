+++
title = "Pembuangan geram dan cairan pendingin"
description = "Mengeluarkan geram dari pemotongan yang dalam, dan pengaturan cairan pendingin yang ditulis CamCraft."
weight = 5
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

**Geram harus keluar dari area potong.** Geram yang tertinggal di pocket atau alur yang dalam akan terpotong lagi. Hal itu memanaskan mata potong, menggores permukaan, dan dapat membuat pahat macet. Risikonya meningkat seiring kedalaman, pada alur sempit (tempat geram tidak punya jalan keluar), dan pada bahan yang lengket.

**Pocket dan alur yang dalam.** Potong secara bertahap dengan kedalaman terbatas, bukan sepanjang seluruh bagian pemotong pahat. Pada alur, geram hanya punya saluran galur untuk keluar, jadi gunakan pemotongan yang lebih ringan, kedalaman potong yang lebih kecil, atau pahat dengan mata potong yang lebih sedikit.

**Peck drilling.** Pada lubang yang dalam, mata bor ditarik sebagian, atau sepenuhnya, di antara setiap langkah peck drilling agar geram terbuang dan cairan pendingin dapat mencapai ujungnya. Lubang yang kedalamannya lebih dari beberapa kali diameter biasanya memerlukannya.

**Udara, kabut, atau flood.** Cairan pendingin flood mendinginkan dan membilas geram, serta cocok untuk baja dan pemotongan dalam. Kabut lebih ringan. Semburan udara membersihkan geram dan menghindari kejut termal pada karbida akibat cairan pendingin yang terputus-putus, pilihan yang umum untuk aluminium dan plastik. Cairan pendingin through-tool (lewat dalam pahat) mengalirkan cairan ke ujung pahat di dalam lubang yang dalam.

## Yang dilakukan CamCraft

- **Peck drilling.** **Cycle** pada operasi mata bor menyediakan **Peck** untuk pematahan geram dan **Deep peck (full retract)** untuk penarikan penuh di antara langkah peck drilling, di samping siklus pengeboran, pengetapan, dan boring. **Peck depth** mengatur besar pertambahan kedalaman. **Dwell at bottom** berlaku untuk siklus yang mendukungnya.
- **Stepdown** membatasi kedalaman per tingkat pada pocket dan alur.
- **Coolant** adalah pilihan per operasi: **Off**, **Flood**, **Mist**, **Air**, atau **Through tool**. Post mengaktifkan kode milik mesin itu sendiri untuk operasi tersebut. **Air** adalah semburan udara yang membersihkan geram tanpa cairan. Pilihan yang tidak memiliki kode pada mesin, seperti udara pada mesin tanpa entri udara, atau cairan pendingin through-tool pada mesin yang tidak memilikinya, akan memblokir post dengan pesan yang menyebut nama pilihan itu, alih-alih ditulis berdasarkan tebakan. Mode cairan pendingin dideklarasikan oleh file mesin; lihat [Jenis mesin](@/guide/check-and-post/machines.md). Mesin yang satu-satunya cairan pendinginnya adalah udara memulai operasi baru dengan **Air**.
- **Nilai bawaan berasal dari mesin.** Operasi baru dimulai dengan cairan pendingin yang dinyatakan oleh file mesinnya sebagai bawaan. Router Grbl, grblHAL, TinyG, dan Sienci AltMill memulai operasi baru dengan **Off**: sebagian besar router hobi tidak memiliki cairan pendingin flood, dan pin M8-nya sering kali tidak tersambung atau menggerakkan hal lain. Flood dan Mist tetap tersedia untuk router yang memilikinya. File mesin yang tidak menyatakan nilai bawaan memulai operasi baru dengan **Flood**, atau dengan cairan pendingin pertamanya jika tidak menyatakan flood. Operasi mempertahankan cairan pendingin yang disimpannya, sehingga dokumen yang sudah ada di-post seperti sebelumnya.
- **Dokumen menyimpan salinan mesinnya sendiri.** Dokumen yang disimpan sebelum nilai bawaan ini ada tetap memulai operasi baru dengan **Flood**. Pilih kembali mesin di pemilih mesin untuk mendapatkan nilai bawaannya.

CamCraft tidak memodelkan geram, sehingga tidak dapat memberi tahu Anda bahwa suatu alur akan tersumbat geram. Amati pemotongan pertama.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

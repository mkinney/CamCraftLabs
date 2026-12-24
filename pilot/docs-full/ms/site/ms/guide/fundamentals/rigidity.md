+++
title = "Ketegaran, getaran (chatter) dan pesongan"
description = "Mengapa mata alat panjang, dinding nipis dan persediaan longgar menghasilkan pemotongan yang buruk, dan apa yang perlu diubah."
weight = 4
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

**Panjang mata alat berbanding diameter.** Mata alat membengkok seperti rasuk julur: pesongan bertambah mengikut kuasa tiga juntaiannya dan berkurang mengikut kuasa empat diameternya. Apabila juntaian melebihi kira-kira empat kali diameternya, mata alat memerlukan pemotongan yang lebih ringan, dan apabila melebihi kira-kira enam kali, ia memerlukan pemotongan yang jauh lebih ringan. Mata alat yang terpesong memotong dinding yang tirus, menyebabkan bahagian lebih lebar di bawah daripada di atas.

**Dinding dan permukaan dasar yang nipis.** Dinding nipis melentur menjauhi mata alat, melenting kembali lalu mengalami pemotongan semula, yang menyebabkan getaran (chatter), saiz yang tidak tepat dan kemasan yang kasar. Permukaan dasar yang nipis mengalami perkara yang sama di bawah beban paksi.

**Tinggalkan sebahagian bahan tanpa dipotong untuk ketegaran, dan buat kemasannya paling akhir.** Lakukan larikan kasar semasa bahagian itu masih berupa blok yang tebal dan tegar. Tinggalkan basi untuk kemasan, dan buat pemotongan ciri nipis mengikut saiz dalam larikan akhir yang ringan, sebaik-baiknya dalam beberapa larikan cetek supaya dinding disokong oleh bahan yang belum dipotong di bawah mata alat.

**Pergerakan bahagian.** Pemotongan melepaskan tegasan dalam bahan, dan pengapitan boleh mengherotkan bahagian yang nipis. Melakukan larikan kasar pada kedua-dua belah sebelum membuat kemasan pada mana-mana belah, serta melonggarkan dan mengapit semula dengan ringan sebelum larikan kemasan akhir, ialah cara lazim untuk membiarkan bahagian itu stabil.

**Apabila berlaku ketar (chatter).** Ketar ialah getaran yang teruja dengan sendirinya: nada bunyi yang sekata dan permukaan yang beralun. Ubah satu perkara pada satu masa: kurangkan sentuhan pemotong dalam arah jejarian, pendekkan juntaian, periksa kaedah memegang benda kerja, kemudian ubah kelajuan pengumpar naik atau turun sedikit (kelajuan yang mengelakkan resonans dicari melalui percubaan). Kadar suapan yang lebih rendah pada kelajuan yang sama biasanya memburukkan keadaan kerana serpihan menjadi terlalu nipis.

## Apa yang dilakukan oleh CamCraft

- **Stock to leave** pada tab Passes ialah basi kemasan: larikan kasar berhenti sebelum sampai ke model sebanyak jumlah itu, dan operasi yang kemudian membuat kemasannya. Letakkan kemasan pada urutan terakhir; lihat [Urutan operasi](@/guide/check-and-post/order-of-operations.md).
- **Contour tabs** (bilangan, lebar dan tinggi jambatan kecil bahan penahan bahagian) memastikan bahagian yang dipotong profilnya kekal melekat pada bahan kerja semasa pemotongan garis bentuknya.
- **Jarak sisi antara laluan, kedalaman pemotongan (stepdown) dan sentuhan pemotong** ditetapkan bagi setiap operasi, jadi larikan kemasan akhir yang ringan pada dinding nipis ialah operasi berasingan dengan tetapannya sendiri.
- **Pemegang alat dan juntaian** disimpan pada mata alat, dan perlanggaran dengannya diperiksa ([Pemilihan mata alat](@/guide/fundamentals/tool-selection.md)).
- **Workholding** dan lekapan tergolong dalam persediaan, dan perlanggaran dengan lekapan diperiksa; lihat [Kaedah memegang benda kerja](@/guide/set-up/workholding.md).

CamCraft tidak memodelkan pesongan mata alat, lenturan bahagian atau ketar. Ia tidak dapat memberi amaran bahawa dinding terlalu nipis atau mata alat terlalu panjang untuk sesuatu pemotongan. Pertimbangan itu, serta pemeriksaan pemotongan pertama, adalah tanggungjawab anda.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

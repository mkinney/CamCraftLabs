+++
title = "Penyingkiran serpihan dan bahan pendingin"
description = "Mengeluarkan serpihan daripada pemotongan dalam, dan tetapan bahan pendingin yang ditulis oleh CamCraft."
weight = 5
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

**Serpihan mesti keluar daripada pemotongan.** Serpihan yang kekal di dalam poket atau alur yang dalam akan dipotong semula. Hal itu memanaskan mata pemotong, mencalarkan permukaan dan boleh menyebabkan mata alat tersekat. Risikonya meningkat dengan kedalaman, dengan alur yang sempit (tempat serpihan tiada ruang untuk keluar) dan dengan bahan yang melekit.

**Poket dan alur yang dalam.** Lakukan pemotongan secara berperingkat dengan kedalaman terhad, bukannya pada keseluruhan panjang bahagian pemotong. Alur hanya menyediakan saluran lurah mata alat untuk serpihan keluar, jadi gunakan pemotongan yang lebih ringan, kedalaman pemotongan (stepdown) yang lebih kecil atau mata alat dengan bilangan lurah (flute) yang lebih sedikit.

**Menggerudi berperingkat.** Dalam lubang yang dalam, gerudi ditarik balik sebahagian atau sepenuhnya di antara setiap peringkat penggerudian supaya serpihan disingkirkan dan bahan pendingin dapat sampai ke hujungnya. Lubang yang lebih dalam daripada beberapa kali diameter biasanya memerlukannya.

**Udara, kabus atau limpahan.** Bahan pendingin limpahan menyejukkan dan membilas serpihan, serta sesuai untuk keluli dan pemotongan dalam. Kabus lebih ringan. Semburan udara membersihkan serpihan dan mengelakkan kejutan terma akibat bahan pendingin yang terputus-putus pada karbida, satu pilihan yang lazim untuk aluminium dan plastik. Bahan pendingin melalui mata alat menyalurkan cecair ke hujung lubang yang dalam.

## Apa yang dilakukan oleh CamCraft

- **Penggerudian berperingkat.** **Cycle** pada operasi gerudi menawarkan **Peck** untuk pemecahan serpihan dan **Deep peck (full retract)** untuk penarikan keluar sepenuhnya antara peringkat, di samping kitaran menggerudi, mengulir dengan tap dan menggerek. **Peck depth** menetapkan nilai kenaikan. **Dwell at bottom** digunakan pada kitaran yang menyokongnya.
- **Stepdown** mengehadkan kedalaman bagi setiap aras dalam poket dan alur.
- **Coolant** ialah pilihan bagi setiap operasi: **Off**, **Flood**, **Mist**, **Air** atau **Through tool**. Pascapemproses menghidupkan kod mesin itu sendiri untuk operasi tersebut. **Air** ialah semburan udara yang membersihkan serpihan tanpa cecair. Pilihan yang tidak mempunyai kod yang dinyatakan oleh mesin, seperti udara pada mesin tanpa entri udara, atau bahan pendingin melalui mata alat pada mesin yang tidak memilikinya, menyekat pascapemproses dengan menyebut nama pilihan itu, dan bukannya ditulis secara tekaan. Mod bahan pendingin diisytiharkan oleh fail mesin; lihat [Jenis mesin](@/guide/check-and-post/machines.md). Mesin yang satu-satunya bahan pendinginnya ialah udara memulakan operasi baharu pada **Air**.
- **Nilai lalai datang daripada mesin.** Operasi baharu bermula dengan bahan pendingin yang dinyatakan oleh fail mesinnya sebagai lalai. Router Grbl, grblHAL, TinyG dan Sienci AltMill memulakan operasi baharu pada **Off**: kebanyakan router hobi tidak mempunyai bahan pendingin limpahan, dan pin M8 pada router itu selalunya tidak disambungkan atau memacu sesuatu yang lain. Flood dan Mist tetap ditawarkan untuk router yang memilikinya. Fail mesin yang tidak menyatakan nilai lalai memulakan operasi baharu pada **Flood**, atau pada bahan pendingin pertamanya apabila fail itu tidak menyatakan flood. Sesuatu operasi mengekalkan bahan pendingin yang disimpannya, jadi dokumen sedia ada menjana kod (post) seperti sebelumnya.
- **Dokumen menyimpan salinan mesinnya sendiri.** Dokumen yang disimpan sebelum nilai lalai ini wujud masih memulakan operasi baharu pada **Flood**. Pilih semula mesin itu dalam pemilih mesin untuk mendapatkan nilai lalainya.

CamCraft tidak memodelkan serpihan, jadi ia tidak dapat memberitahu anda bahawa sesuatu alur akan tersumbat dengan serpihan. Perhatikan pemotongan pertama.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

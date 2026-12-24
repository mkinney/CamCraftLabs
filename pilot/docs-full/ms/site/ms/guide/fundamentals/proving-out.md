+++
title = "Membuktikan atur cara"
description = "Simulasi, penentusahan dan maksud penolakannya, larian kering, blok tunggal dan pemeriksaan artikel pertama."
weight = 7
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Prinsip

Atur cara ialah satu dakwaan bahawa sesuatu laluan alat itu selamat dan membuang bahan yang betul. Buktikannya secara berperingkat, setiap satu lebih murah daripada satu kemalangan mesin:

1. **Simulate** pemotongan bahan kerja, dan bandingkan hasilnya dengan model.
2. **Larian kering** pada mesin dengan pengumpar dimatikan dan mata alat jauh di atas bahagian (contohnya dengan ofset Z dinaikkan), sambil memerhatikan seluruh laluan alat untuk mengesan apa-apa yang tidak dijangka.
3. **Blok tunggal** untuk pemotongan pertama: satu baris pada satu masa, dengan override kadar suapan dan pergerakan pantas direndahkan, sebelah tangan pada butang henti, sambil memerhatikan jarak yang masih perlu dilalui.
4. **Artikel pertama.** Lakukan pemotongan satu bahagian, ukurnya, dan hanya selepas itu jalankan kelompok.

Perisian menyemak fakta model, bahan kerja, mata alat dan mesin yang diberikan kepadanya. Ia tidak dapat melihat pengapit yang anda terlupa masukkan atau panjang mata alat yang salah.

## Apa yang dilakukan oleh CamCraft

- **Simulate** memainkan atur cara terhadap bahan kerja. **Deviate** mewarnakan tempat bahan masih tertinggal atau tempat atur cara membuat pemotongan ke dalam bahagian, dan **Frame rest** serta **Frame gouge** pergi ke tempat yang paling teruk bagi setiap satunya. **Paths** menunjukkan secara bersama laluan alat yang dicache.
- **Verify** berjalan semasa **Post**. Ia menulis atur cara hanya apabila setiap operasi telah dijana dan terkini, tiada satu pun membawa amaran yang menyekat, dan seluruh atur cara lulus: tiada pemotongan terlebih (gouge) ke dalam bahagian, tiada pergerakan melanggar lekapan, tiada pergerakan pantas melalui bahan kerja, dan tiada pergerakan melebihi had yang dinyatakan oleh mesin yang dipasang. Lihat [Pascapemprosesan](@/guide/check-and-post/posting.md).
- **Maksud penolakan.** Mesej itu menyatakan nama operasi dan masalahnya. Penolakan kerana pemotongan terlebih bermaksud pemotong yang disimulasikan telah membuang bahan model; penolakan kerana amaran menyenaraikan pergerakan yang dibenderakan, yang ditandakan dalam port pandang. Jadual mesej lazim terdapat dalam [Membaca penolakan](@/guide/reference/refusals.md) dan [Penyelesaian masalah](@/guide/reference/troubleshooting.md).
- **Mengapa menolak dan bukan sekadar memberi amaran.** Amaran pada dialog akan diklik begitu sahaja dan atur cara tetap dipascaproses. Jika output boleh memacu mata alat ke dalam bahagian atau lekapan, CamCraft tidak menulis apa-apa, dan membiarkan sebarang fail sedia ada tidak diubah. Nota nasihat dipaparkan pada operasi tanpa menahan pascapemprosesan. Contohnya termasuk kualiti rabung antara laluan alat (scallop), jarak carian kuar, jangkauan bahagian pemotong mata alat (flute), pilihan kemasukan dan sentuhan pemotong dengan bahan. Baca nota ini sebelum membuat pemotongan; nota tidak menggantikan semakan perlanggaran.
- **"Not judged" bukan "fine".** Imbasan bahan tersembunyi yang mencapai had bajetnya dilaporkan sebagai tidak dinilai dan menahan pascapemprosesan. Ia tidak sekali-kali dikira sebagai baki bahan sifar. Jika simulasi bahan kerja bagi atur cara tidak dapat diselesaikan, ia melaporkan sebabnya. Pascapemprosesan boleh diteruskan hanya apabila semakan operasi terkini meliputi atur cara itu dan semakan lain yang diperlukan lulus; jika tidak, ia ditolak. Dalam mod Envelope, pemotongan lurus dan tegak dengan pengisar hujung rata atau pengisar hujung bucu berjejari (bull-nose) disemak untuk pemotongan terlebih (gouge) terhadap pepejal model; sebarang pemotongan lengkok atau condong dengan mata alat tersebut dianggap gagal dan dikira sebagai pemotongan terlebih. Bagi kemasan 3D Finish Waterline dengan pemotong tersebut, Envelope kemudiannya mengukur baki bahan: kesan tangga antara aras dipaparkan sebagai nota scallop, dan bahan di bucu yang lebih sempit daripada pemotong dinyatakan (jenis MCP `rest_unformed`) dan menahan pascapemprosesan. Bagi sebarang pemotongan lain dengan pengisar hujung rata atau bull-nose, Envelope tidak mengukur baki bahan. Selepas semakan geometri tegak selesai, ia melaporkan `flat or bull-nose rest unmeasured from move <n>` (jenis MCP `rest_unjudged`) dan menahan pascapemprosesan dan bukannya menganggap baki bahan sebagai sifar. Pemotongan lengkok atau condong yang tidak dapat dinilai melaporkan pemotongan terlebih sebagai ganti, tanpa amaran baki bahan ini. (3D Finish menerima pengisar hujung rata atau bull-nose dalam corak Waterline sahaja; operasi pengisaran Envelope yang lain masih memerlukan mata alat muncung bebola (ball-nose).)
- **Bahan kerja yang tidak dapat dicapai oleh mata alat bebola.** Pada larikan bebola tegak, bahan yang tersembunyi di bawah bahan bahagian itu sendiri - lubang gerek melintang yang tertutup, potongan bawah - yang tidak dapat disentuh oleh bebola dalam mana-mana kedudukan dari atas ke bawah tanpa membuat pemotongan pada bahagian di atasnya, dinyatakan bersama kedalaman dan tempatnya (jenis MCP `beyond_reach`) dan tidak menahan pascapemprosesan: persediaan lain atau pemotong potongan bawah mesti memotongnya. Pada larikan condong, bahan itu kekal sebagai baki bahan larikan tersebut dan menahan pascapemprosesan; pada mata alat bebola berleher, jangkauan berakhir di leher, maka bahan di bawah bumbung yang boleh dilalui oleh leher di bawahnya turut menahan pascapemprosesan.
- **Helaian persediaan kerja** menyenaraikan mata alat bagi setiap persediaan mengikut urutan pertukaran, berserta anggaran masa, untuk operator.

Lulus semua semakan bukan jaminan. Jalankan langkah larian kering, blok tunggal dan artikel pertama di atas pada sebarang atur cara baharu.

## Simulasi bahan kerja dalam CamCraft

Perkara berikut menerangkan apa yang dilakukan oleh simulasi bahan kerja dalam keluaran ini:

- Apabila baris Stock bagi persediaan aktif disembunyikan dalam Browser, baris di bawah kawalan main balik simulasi menyatakan: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Bahan kerja disembunyikan, maka pembuangan bahan tidak ditunjukkan. Paparkan baris Stock dalam Browser untuk melihatnya.)
- Apabila atur cara mempunyai lebih daripada satu persediaan, simulasi menunjukkan bahan kerja yang belum dipotong. Ini hanya untuk paparan. Kad main balik menyatakan "Uncut stock shown (display only)", dan baris di atas paparan menyatakan bahan kerja yang digunakan oleh operasi, contohnya "the operations of Setup2 use what Setup1 leaves behind". Halaman tetapan bagi persediaan sedemikian turut menyatakannya.
- Enjin medan membuat pemotongan larikan panjang dan terjunan dalam bagi mata alat lebar secara berbahagian. Pergerakan pendek mata alat lebar juga menghasilkan pemotongan. Sebelum ini, enjin medan menolak pergerakan yang pemotongannya dilakukan oleh enjin lajur.
- Sisi bahan kerja yang lebih panjang beberapa langkah titik apungan daripada bilangan sel yang bulat tidak mendapat lajur, papak atau sel keputusan tambahan.
- Permukaan dasar hasil pemotongan yang terletak pada kekisi sampel dijejaringkan menjadi pepejal tertutup yang sah melalui kaedah marching tetrahedra, juga apabila sampelnya membaca nilai yang sangat kecil dengan kedua-dua tanda positif dan negatif.
- Semakan jejaring tertutup menolak tepi yang berada pada empat faset atau lebih, bukan hanya bilangan ganjil. Jejaring sedemikian beralih kepada kaedah marching tetrahedra.
- Eksport bahan kerja menulis jejaring bahan kerja yang telah dimesin sebagai pepejal tertutup, juga apabila bucunya lebih rapat daripada kepersisan titik apungan fail STL. Ia mencantumkan dan menyemak bucu yang bergabung dalam fail sebelum menulis.
- Pergerakan pantas pengisaran menegak yang merentasi bahagian yang telah siap akan disekat. Cache kemasan yang lama mesti dijana semula.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

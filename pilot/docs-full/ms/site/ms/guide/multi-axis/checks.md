+++
title = "Pemeriksaan bagi kerja berbilang paksi"
description = "Jangkauan dan jarak gerakan, toleransi condong, perlanggaran mata alat dan pemegang mata alat, ayunan pengindeksan, dan apa yang ditolak atau hanya diberi amaran."
weight = 5
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Apa-apa yang ditandakan tidak selamat oleh sesuatu pemeriksaan akan menyekat pascapemprosesan. Pemeriksaan di bawah dijalankan untuk kerja berbilang paksi. Setiap satu menyatakan apa yang diliputinya dan apa yang tidak.

## Pemeriksaan mesin: jangkauan dan jarak gerakan bagi setiap paksi

Sebelum atur cara dipascaproses, pemeriksaan mesin menilai gerakan setiap operasi yang tersimpan dalam cache berdasarkan fail mesin yang dipasang, satu ayat bagi setiap masalah. Bagi gerakan condong dan putar, ia menyatakan:

- gerakan itu mencondongkan mata alat tetapi mesin tidak menyatakan sebarang paksi putar pencondong;
- gerakan itu mengarahkan huruf paksi putar yang tidak dinyatakan sebarang paksinya oleh mesin;
- sudut yang diarahkan berada di luar jarak gerakan paksi putar itu (julatnya dipaparkan);
- satu paksi putar tunggal mengelilingi X tidak dapat mencapai kedudukan dan orientasi (pose) itu, dinilai melalui paksi mata alat;
- pusingan C pengumpar pada mesin tanpa paksi C, atau di luar jarak gerakannya.

Mesin yang tidak menyatakan jarak gerakan bagi sesuatu paksi tidak disemak untuk jarak gerakan itu ("the unstated-limit law", iaitu hukum had yang tidak dinyatakan). Semak nombor dalam fail mesin anda dengan manual mesin. Jika bilangan masalah melebihi had laporan, yang selebihnya hanya dikira.

Penolakan jarak gerakan pada mesin AC menamakan pergerakan asal dalam atur cara, supaya anda boleh mencarinya dalam laluan mata alat.

## Toleransi kecondongan

Hukum jangkauan menganggap mata alat tegak apabila kecondongannya daripada +Z berada dalam lingkungan 1e-9 radian (`UPRIGHT_TILT_RAD`), jadi pergerakan yang condong hanya disebabkan hingar titik apung (kira-kira 1e-10 darjah, seperti yang boleh dihasilkan oleh persediaan yang diputar) dinilai sebagai tegak dan tidak menimbulkan amaran perlanggaran pemegang mata alat yang palsu. Kecondongan sebenar yang lebih besar daripada itu dinilai dengan kaedah semakan untuk mata alat yang condong.

## Perlanggaran batang, pemegang mata alat dan lekapan

Di sepanjang pergerakan condong, pengesah menyemak batang dan pemegang mata alat terhadap baki bahan yang belum dipotong dan bahagian, serta jalur lekapan terhadap mata alat, pada pose setiap pergerakan. Sentuhan dilaporkan sebagai sentuhan batang (sekali bagi setiap pergerakan). Shank avoid pada operasi 5 paksi mengalihkan pose daripada sentuhan sedemikian di dalam kon Max tilt sebelum sentuhan itu dilaporkan.

Rotary Flow pada paksi A yang berputar tidak lagi menerima penolakan palsu "spindle housing strikes a fixture" (perumah pengumpar melanggar lekapan) apabila pose jejarian melintasi khatulistiwa garisan A.

## Main balik pada paksi putar yang memusingkan benda kerja

Pada mesin dengan paksi putar yang memusingkan benda kerja (contohnya meja A), main balik simulasi melukis kinematik yang sebenar. Bahagian, bahan kerja dan pemegang benda kerja berputar pada garisan paksi putar yang dinyatakan. Mata alat kekal tegak. Binaan terdahulu melukis mata alat diayunkan pada hujungnya sendiri. Ini hanya perubahan paparan: tiada semakan yang membacanya. Bahan kerja yang dijejaki, yang dipaparkan oleh main balik menggantikan kotak bahan kerja biasa, turut berputar bersama benda kerja, jadi kotak, bahagian dan bahan kerja terpotong yang dijejaki berada dalam satu kerangka, bukannya bahan kerja kekal di tempatnya semasa bahagian berputar.

## Main balik pada mesin kepala condong

Pada mesin kepala condong dengan satu paksi putar membawa paksi putar yang lain, pascapemproses menulis dan semakan jarak gerakan menilai sudut sendi yang diselesaikan oleh rantaian condong. Ulang tayang simulasi membaca penyelesaian yang sama: jalur putar dan masa setiap segmen menggunakan sudut sendi, dan bacaan pada kawalan main balik menyatakan sudut tersebut, bukan huruf A dan B dalam aliran atur cara. Mesin tanpa rantaian condong tidak berubah. Ini hanya anggaran paparan dan masa; perkataan yang dipos tidak berubah.

<a id="index-swing"></a>

## Ayunan pengindeksan

Sebelum paksi putar yang memusingkan benda kerja (meja A atau B) mengindeks, pascapemproses menarik balik mata alat ke Z selamat mesin. Get semakan pascapemproses kemudian menyemak bahawa hujung mata alat pada ketinggian itu melepasi, dengan jidar 5 mm, jejari yang disapu di sekeliling garisan paksi putar oleh bahan kerja, bahagian dan pemegang benda kerja yang berputar bersama paksi putar itu. Kelegaan yang terlalu kecil menyebabkan pascapemprosesan ditolak dengan mesej yang menamakan puncanya.

- Ia memerlukan `nose_to_axis` bagi paksi putar (jarak dari hidung pengumpar ke garis tengah pada Z selamat) dalam fail mesin. Nilai yang tidak dinyatakan atau tidak sah menyebabkan penolakan, kerana get semakan tidak dapat menunjukkan bahawa pusingan itu bebas daripada halangan.
- Ia mengukur sapuan dari pangsi persediaan: satu titik pada garisan paksi putar (bagi dua paksi putar yang memusingkan benda kerja, titik pertemuan garisan kedua-duanya). Persediaan menyatakan kedudukan titik asal WCS dari pangsi itu: titik asal WCS tolak pangsi, dalam mm di sepanjang paksi dokumen. `[0, 0, 0]` menyatakan bahawa titik asal berada pada pangsi.
  - **Pada halaman persediaan.** Klik baris **Machine** bagi persediaan. Di bawah baris garis tengah paksi putar, **WCS origin from the rotary pivot** memaparkan `not stated` sehingga persediaan menyatakan angka tersebut. Tandakan **This setup states its WCS origin from the rotary pivot**: angka itu bermula pada X 0, Y 0, Z 0 (titik asal pada pangsi), dan halaman itu menyatakannya. Taipkan X, Y atau Z yang lain dalam medan, dalam unit dokumen. Setiap perubahan ialah satu langkah buat asal, dan mengosongkan kotak itu akan memadamkan angka tersebut. Medan menolak teks yang bukan nombor terhingga, dan angka yang melebihi 100000 mm, serta menyatakan sebabnya; angka itu kekal seperti sebelumnya.
  - **Melalui MCP.** `set_setup_wcs_from_pivot` menerima `[x, y, z]`, dan `null` memadamkan angka tersebut. Koordinat yang tidak terhingga atau melebihi 100000 mm, dan panggilan yang tidak mengubah apa-apa, akan ditolak. `get_rotary_stack` membaca semula angka itu sebagai `stated_wcs_from_pivot`.

  Semakan benda kerja yang disapu terhadap muka pemasangan dan lekapan tetap (di bawah) menggunakan pangsi yang sama. Pascapemproses menolak persediaan yang tidak menyatakan apa-apa (`rotary pivot not stated`): bacaan berdasarkan titik asal WCS boleh menjadi terlalu tinggi atau terlalu rendah apabila sifar benda kerja berada di bahagian atas bahan kerja atau pada plat.
- Ia menilai garisan paksi putar yang mendatar (A pada X, B pada Y). Garisan yang menegak (C) mengekalkan setiap ketinggian. Garisan yang condong ditolak dengan mesej yang menamakannya.
- Ia tidak terpakai pada paksi putar yang membawa kepala (kepala condong).

Get semakan juga menyemak benda kerja yang disapu terhadap muka pemasangan paksi putar dan lekapan tetap. `axis_to_table` bagi mesin menyatakan jarak dari garis tengah paksi putar ke muka pemasangannya. Perlanggaran menyebabkan pascapemprosesan ditolak. Ketinggian muka pemasangan yang tidak dinyatakan, atau komponen keluli tetap yang tidak dapat dinilai oleh semakan jejari, memberikan hasil "not judged" (tidak dinilai) yang dinamakan. Semak sendiri kelegaan tersebut; "not judged" bukan bermakna lulus keselamatan.

## Ditolak atau hanya diberi amaran

| Keadaan | Hasil |
|---|---|
| Kecondongan pada mesin tanpa paksi putar pencondong | Ditolak oleh semakan mesin dan pascapemproses |
| Sudut paksi putar di luar jarak gerakan mesin | Ditolak |
| Kecondongan di luar mod berindeks atau serentak yang disokong oleh pascapemproses yang dipilih | Ditolak oleh pascapemproses; amaran yang dikira menyekat pascapemprosesan |
| Kelegaan ayunan pengindeksan terlalu kecil, atau `nose_to_axis` tidak dinyatakan | Ditolak dengan mesej yang menamakan puncanya |
| Batang atau pemegang mata alat berada dalam bahagian atau bahan kerja | Amaran yang menyekat pascapemprosesan |
| Simulasi bahan kerja bagi atur cara yang berpose | "Not judged" (tidak dinilai), dinyatakan dengan namanya: enjin lajur tidak dapat menilai mata alat yang condong, jadi tiada kelulusan didakwa |
| Benda kerja yang disapu terhadap muka pemasangan yang dinyatakan atau lekapan tetap yang boleh dinilai oleh get semakan | Perlanggaran menyebabkan pascapemprosesan ditolak; geometri yang tidak diketahui memberikan "not judged" (tidak dinilai) |
| Jasad pengumpar yang dinyatakan terhadap geometri lekapan | Perlanggaran yang dikesan menyekat pascapemprosesan |
| Jasad pengumpar atau jasad mesin lengkap terhadap bahagian dan bahan kerja | Tidak disemak oleh semakan pengumpar terhadap lekapan |

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

+++
title = "Mesin, kinematik dan TCP"
description = "Mesin meja-meja, kepala-kepala dan kepala condong, had paksi yang terpakai, dan apa yang dilakukan oleh setiap pascapemproses terhadap gerakan condong."
weight = 1
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Apa yang dimaklumkan oleh fail mesin kepada CamCraft

Pepohon `parts` dalam fail mesin menyatakan setiap paksi mengikut urutan pergerakannya. Bahagian putar membawa arah `axis` (garisan yang menjadi paksi putarannya), `travel` dalam darjah, dan bahagian-bahagian di bawahnya. Tiga perkara terhasil daripadanya:

- **Adakah mesin mencondongkan mata alat?** CamCraft menjawabnya secara geometri. Sesebuah mesin boleh condong jika mana-mana paksi putar menyatakan arah yang bukan lajur Z. Meja C (paksi di sepanjang Z) tidak mencondongkan apa-apa. Paksi putar tanpa arah yang dinyatakan dikira tidak mencondongkan apa-apa: keupayaan mesti dinyatakan, tidak sekali-kali diandaikan.
- **Adakah paksi putar memusingkan bahan kerja atau mata alat?** Paksi putar yang mempunyai kepala di bawahnya dalam pepohon memusingkan mata alat; yang tidak mempunyainya memusingkan bahan kerja. [Pemeriksaan ayunan indeks](@/guide/multi-axis/checks.md) hanya terpakai pada paksi putar yang memusingkan bahan kerja.
- **Had yang manakah terpakai?** Jarak gerakan setiap paksi putar dinilai bagi setiap gerakan, dan paksi linear dinilai berdasarkan lejang masing-masing.

## Mesin meja, kepala dan kepala condong

- **Meja-meja atau meja sahaja (trunnion atau meja paksi ke-4).** Paksi putar memusingkan bahan kerja. Fail `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` dan `haas-vf2-hrt210.mch` yang disertakan masing-masing mempunyai satu meja A yang berputar pada X. Contoh trunnion `ac-trunnion-mach4.mch` mempunyai A yang berputar pada X dan membawa piring C; nombor-nombornya adalah rekaan. Bahagian diletakkan di atas meja putar, jadi ofset kerja mesti berada pada garis tengah meja putar (lihat [Kerja berindeks](@/guide/multi-axis/indexed.md)).
- **Kepala-kepala atau kepala condong.** Paksi putar membawa pengumpar, jadi bahagian kekal pegun. `tilthead.mch` adalah seperti ini: A berputar pada X, kemudian B pada Y, kemudian kepala, setiap satu terhad kepada -120..120 darjah.
- **Kisar-larik (alat bermotor).** `millturn.mch` mempunyai paksi C yang berputar pada Z. Ia ialah paksi putar pengumpar untuk kerja alat bermotor dan kerja putar, bukan kecondongan.

Mengapa ia penting:

- **Jangkauan.** Pemeriksaan mesin menilai sudut putar yang telah diselesaikan berdasarkan jarak gerakannya dan gerakan linear berdasarkan lejangnya.
- **Had yang manakah terpakai.** Mesin yang satu-satunya paksi putarnya berputar pada X dinilai melalui paksi mata alat: pose yang dinyatakan seperti A0 B180 dibaca sebagai A180 mesin itu. Bagi rantaian A-pada-X dan B-pada-Y yang disokong, CamCraft menyelesaikan sudut sendi mengikut urutan yang dinyatakan dalam fail mesin. Pascapemproses, pemeriksaan jarak gerakan dan main balik menggunakan penyelesaian yang sama.
- **Kesingularan dan perubahan cabang.** Penyelesai A/B yang disokong mengekalkan keadaan sendi sebelumnya dan menolak gerakan pemotongan yang memerlukan pembalikan cabang. Ini bukan model dinamik putar bagi setiap pengawal. Buktikan atur cara dalam simulasi pengawal dan periksa had sebenar mesin.

## TCP, RTCP dan tanpa TCP

TCP (juga dipanggil RTCP atau TCPM) ialah mod pengawal di mana titik yang diprogramkan ialah hujung mata alat, dan pengawal menggerakkan paksi linear untuk mengekalkan hujung itu pada laluan semasa paksi putar berputar. Tanpanya, atur cara mesti mengandungi gerakan linear pampasan. `tormach.cps` dan `haas.cps` mengira gerakan tersebut bagi meja A yang berputar pada X. `mach4.cps` menyokong kerja trunnion AC berindeks; ia menolak gerakan putar serentak.

Pascapemproses membaca `machine.rtcp` daripada fail mesin (true apabila sesuatu paksi putar menyatakan arah yang tidak di sepanjang Z) dan melakukan perkara berikut:

| Pascaproses | Gerakan condong |
|---|---|
| `fanuc.cps` | Apabila `machine.rtcp` ialah true, mengaktifkan `G43.4 H<tool>` sekali bagi setiap mata alat dan menulis perkataan putar secara modal. Menolak (amaran dikira, pascapemprosesan disekat) kecondongan pada mesin tanpa paksi putar pencondong, huruf yang mesin tidak menyatakan sebarang paksi putar untuknya, kecondongan di dalam kumpulan kitaran tetap, dan paksi putar tunggal yang dinyatakan di sepanjang -X. |
| `doosan-dnm.cps` | Laluan `G43.4` yang sama apabila `machine.rtcp` ialah true. Apabila ia false, laluan tanpa TCP hanya mengindeks meja A: ia memerlukan kod pengapit dan pelepas pengapit paksi putar yang diisytiharkan oleh pilihan mesin atau pascapemproses, dan menolak perkataan B atau C. |
| `tormach.cps` | Tanpa TCP. Meja yang berputar pada X diindeks antara operasi; A yang berputar di dalam sesuatu operasi ditulis dalam `G93` dengan gerakan X Y Z yang dikira oleh pascapemproses. Lihat [Kerja berindeks](@/guide/multi-axis/indexed.md) dan [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Tanpa TCP. Meja A yang berputar pada X diindeks antara operasi; A yang berputar di dalam sesuatu operasi ditulis dalam `G93` dengan gerakan X Y Z yang dikira oleh pascapemproses; sebarang kecondongan lain ditolak. Lihat [Kerja berindeks](@/guide/multi-axis/indexed.md) dan [4 paksi berterusan](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Tanpa TCP. Mengindeks trunnion meja-meja AC dengan data pangsi yang diukur. Menolak gerakan putar serentak. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Menolak setiap gerakan condong: pascapemproses ini tidak mempunyai output RTCP. |
| `carvera.cps` | Menolak setiap gerakan condong: pascapemproses ini 3 paksi. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Pascapemproses mesin larik; `fanuc-lathe.cps` mengendalikan bahagian atur cara alat bermotor paksi C, dan menolak perkataan A/B. |

Kecondongan yang ditolak ialah amaran dikira yang menyekat pascapemprosesan, jadi ia tidak boleh terselit ke dalam fail secara senyap.

### Apabila pengawal anda tidak mempunyai TCP

Gunakan pascapemproses yang menyokong konfigurasi sebenar mesin. Tanpa TCP, `tormach.cps` dan `haas.cps` menyokong kerja A-pada-X berterusan, manakala `mach4.cps` hanya menyokong kerja AC berindeks. Jangan lanjutkan mod tersebut kepada susun atur paksi putar yang lain.

Pada laluan tanpa TCP bagi `doosan-dnm.cps`, indeks pertama dinyatakan secara jelas walaupun ia A0, termasuk selepas pertukaran mata alat. Pascapemproses memerlukan kod pengapit dan pelepas pengapit paksi putar yang diisytiharkan. Periksa keperluan pascapemproses yang dipilih sebelum menggunakan outputnya.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

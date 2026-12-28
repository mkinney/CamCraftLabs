+++
title = "Operasi"
description = "Jenis operasi, tab tetapannya, dan penjanaan laluan mata alat."
sort_by = "weight"
weight = 3
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Operasi ialah satu langkah pemesinan: mata alat, kawasan untuk dipotong, dan cara pemotongannya. Reben memaparkan kumpulan operasi yang boleh dijalankan oleh mesin yang dipasang, jadi dokumen mesin kisar tidak mempunyai operasi melarik dan dokumen mesin larik tidak mempunyai pengisaran 3D. Mesin gabungan larik dan kisar (mesin larik dengan alat bermotor) memaparkan kedua-duanya.

## Jenis operasi

| Kumpulan | Operasi |
|---|---|
| Pengisaran 2D | Muka, Kontur, Poket, Alur, Alur trokoid, Potongan bawah alur, Surih, Suai, Ofset, Ukir, V-Carve, Serong, Bulat, Bebenang |
| Pengisaran 3D | Poket 3D, Kemasan 3D, Nyahgerigis |
| Menggerudi | Gerudi, Menggerek, Kuar |
| Berbilang paksi | Kontur 5 Paksi, Selari 5 Paksi, Swarf, Swarf Lanj., Kontur Putar, Selari Putar, Ofset Putar, Aliran Putar, Berpandu Putar, Larikan Kasar Berbilang Paksi, Aliran 5 Paksi, Kontur Berbilang Paksi, Nyahgerigis Berbilang Paksi |
| Melarik | Larik Muka, Larikan Kasar Profil, Kemasan Profil, Larikan Kasar Alur, Kemasan Alur, Potong Putus, Membenang, Serong, Tirus, Berbilang Laluan, Bentuk, Menggerek |
| Plasma | Profil Plasma, Penebuk Pusat |
| EDM dawai | Kontur Dawai |
| EDM benam | Pembakaran Sinker, Pembakaran Sisi |
| Jet air | Profil Jet Air |
| Laser | Profil Laser |

Setiap jenis pengisaran 3D mempunyai bahagiannya sendiri, dengan tetapan, nilai lalai dan penolakan lazimnya, dalam [Operasi pengisaran 3D](@/guide/operations/operations-3d.md).

Sesetengah jenis mempunyai beberapa strategi. Jenis 3D merangkumi larikan kasar suai bagi setiap aras, waterline, selari, scallop, radial, lingkar, morf, aliran, pensel dan kemasan akhir curam/cetek. Gerudi merangkumi kitaran spot, menggerudi, peck, dalam, tap dan menggerek, dan **Detect holes** mencari lubang dalam model untuk anda. Operasi pengisaran juga boleh diindeks (3+2) kepada satah condong pada mesin yang boleh condong.

Setiap jenis pengisaran 2D dan lubang mempunyai bahagiannya sendiri, dengan tetapan, nilai lalai dan penolakan lazimnya, dalam [Operasi pengisaran 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Tab tetapan

Halaman sesuatu operasi mengumpulkan tetapannya pada tab. Sesuatu jenis hanya memaparkan tab yang mempunyai tetapan untuknya. Kontur 2D ialah pengecualian: halamannya terdiri daripada satu lajur kumpulan boleh lipat dengan jalur status di bahagian atas (lihat [Kontur 2D](@/guide/operations/operations-2d.md#2d-contour)).

Tab-tab tersebut ialah:

- **Geometry:** mata alat dan sasaran pemotongan. Pilih muka, tepi atau gelung dalam port pandang, kemudian tetapkan sempadan pengurungan, ofset, lanjutan dan sempadan tambahan atau terbuka apabila jenis itu mempunyai kawasan. Apabila **Source** ditetapkan kepada Selection, butang **Align WCS (3-2-1)** dipaparkan hanya untuk jenis yang menerima pilihan datum (muka rata, rantaian tepi lurus dan verteks atau lubang gerek). Aliran Putar, Berpandu Putar, Kontur Berbilang Paksi, Kontur Dawai, Pembakaran Sinker dan Pembakaran Sisi Sinker tidak menerima pilihan sedemikian, jadi ia tidak memaparkan butang itu.
- **Heights:** ketinggian kelegaan, tarik balik, atas dan bawah, serta dari mana setiap satu diukur.
- **Passes:** jarak sisi antara laluan, kedalaman pemotongan (stepdown), basi pemesinan dan tetapan strategi khusus jenis itu.
- **Lead in / Lead out:** cara mata alat masuk, bergerak antara aras dan meninggalkan pemotongan, serta gerakan penghubung antara pemotongan.
- **Feeds:** kelajuan pengumpar dan kadar suapan.
- **Machine:** hanya pada beberapa jenis yang memacu fungsi mesin tersendiri.

Suntingan pada halaman masih belum digunakan sehingga anda mengklik **Apply** atau {{ <icon name="act-generate" /> }} **Generate**. **Close** dan pertukaran ke halaman lain turut menggunakannya; **Discard edits** dalam menu lagi pada halaman itu membuangnya. Suntingan yang telah digunakan boleh dibuat asal dengan Ctrl+Z (Cmd+Z pada macOS).

Setiap jenis melarik mempunyai bahagiannya sendiri, dengan tetapan, nilai lalai dan penolakan lazimnya, dalam [Operasi melarik](@/guide/operations/operations-turning.md).

## Apa yang dipilih oleh klik

Butang **Pick** menggunakan warna pilihan yang samar apabila melahu. Butang yang diaktifkan menggunakan warna pilihan penuh dan garis bentuk. Ini menandakan sasaran pilihan yang aktif. Halakan kursor pada muka, tepi atau bucu yang dipilih dalam port pandang untuk menyerlahkan barisnya pada tab Geometry.

Setiap halaman yang menerima pilihan daripada port pandang (geometri operasi, sempadan, penjajaran persediaan, kekangan pasangan lekapan, titik asal kerja) mengikut peraturan yang sama:

- **Muka ialah keseluruhan muka.** Mengklik di mana-mana pada muka rata, atau pada dinding melengkung yang licin, akan memilih keseluruhannya, bukan salah satu segi tiga yang digunakan untuk melukis model.
- **Satu klik mengambil satu muka; klik dua kali mengambil muka tangen.** Klik biasa memilih satu muka di bawah kursor. Klik dua kali menambah muka yang bersambung daripadanya tanpa lipatan tajam (filet dan dinding yang diadunnya), dalam langkah buat asal yang sama dengan klik pertama. Petunjuk mod Face menyatakannya: "Click: one face · Double-click: tangent faces". Pilihan kotak mengambil satu item bagi setiap muka rata atau melengkung. **Do not touch** mengikut peraturan yang sama: satu klik melindungi satu muka, dan klik dua kali melindungi jalur tangen.
- **Tepi ialah tepi model yang sebenar:** tempat dua muka bertemu pada lipatan tajam, atau sempadan terbuka sesuatu kepingan. Garisan antara segi tiga di dalam muka, atau di sekeliling dinding licin, tidak boleh dipilih sama sekali.
- **Titik ialah bucu** tempat tepi model bertemu, atau hujung tepi yang terbuka. Verteks di dalam muka atau di sepanjang tepi bulat bukan titik.
- **Hanya apa yang anda boleh lihat.** Klik mengambil permukaan yang berada di hadapan, dan mengambil tepi atau bucu hanya apabila ia kelihatan di situ. Tiada apa-apa di belakang bahagian dipilih menembusinya; putar pandangan untuk mencapainya.
- **Hanya apa yang diminta oleh halaman.** Berhampiran sesuatu ciri, bucu diutamakan berbanding tepi dan tepi berbanding muka, tetapi hanya dalam kalangan jenis yang diterima oleh halaman: satah dipilih melalui muka, jadi ia tidak sekali-kali melekat pada tepi.

Mod tepi memilih muka di antara tepi apabila tiada tepi di bawah kursor; Alt+klik (Option+klik pada macOS) memilih satu segmen tepi sahaja, bukan seluruh rantaian. Peraturan yang sama terpakai pada pilihan yang dibuat oleh ejen AI melalui MCP mengikut id ciri: id yang tidak mungkin dipilih dengan klik akan ditolak, dan namanya disebut.

## Urutan

Operasi dipascaproses mengikut urutan yang disenaraikan oleh pelayar. Urutan yang perlu dipilih, dan sebabnya, diterangkan dalam [Urutan operasi](@/guide/check-and-post/order-of-operations.md).

## Resipi pemotongan

Resipi pemotongan menyimpan tetapan sesuatu operasi yang memotong dengan baik, supaya anda boleh menggunakannya semula pada geometri lain. Ia menyimpan jenis operasi, mata alatnya, setiap parameter (kedalaman, kedalaman pemotongan (stepdown), kadar suapan, tab, gerakan masuk dan keluar pemotongan, tanjakan) dan bahan bagi benda kerja yang sedang berkuat kuasa. Resipi disimpan dalam pustaka resipi anda sendiri, bukan dalam dokumen.

- **Simpan:** klik kanan sesuatu operasi dalam pelayar dan pilih **Save as Cut Recipe**. Taipkan **Recipe name** dan klik **Save**. Jika nama itu sudah ada dalam pustaka, anda akan ditanya sebelum resipi tersebut digantikan.
- **Guna:** klik kanan baris **Operations** dan pilih **Apply Cut Recipe…**. Pilih satu resipi, kemudian klik **Apply to Current Pick** untuk menambah operasi pada model atau geometri yang anda pilih sebelum membuka senarai itu, atau klik **Apply to Stock**. Operasi baharu itu ialah satu langkah buat asal dan tidak dijana sehingga anda menjananya.

Resipi ditolak, dengan namanya disebut, apabila mata alatnya tiada lagi dalam dokumen, atau apabila bahannya bukan bahan yang sedang berkuat kuasa; setiap semakan bagi operasi baharu juga terpakai. Melalui MCP, `save_cut_recipe`, `list_cut_recipes` dan `apply_cut_recipe` melakukan perkara yang sama. Dalam tetingkap yang terbuka, `save_cut_recipe`, `rename_cut_recipe` atau `delete_cut_recipe` daripada ejen menunggu sehingga anda membenarkan penulisan fail.

Resipi ini tidak sama dengan data pemotongan bagi mata alat jet air atau laser (mengikut bahan dan ketebalan) pada halaman [Mesin](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Penjanaan

{{ <icon name="act-generate" /> }} **Generate** mengira laluan mata alat dan menyemaknya. Sesuatu operasi boleh berada dalam salah satu daripada tiga keadaan (ditunjukkan oleh ikonnya dalam pelayar):

- {{ <icon name="badge-never" /> }} **Never generated:** ia belum pernah dijana.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** sesuatu yang menjadi kebergantungannya (model, bahan kerja, mata alat, ofset titik sifar bahan kerja atau tetapannya sendiri) telah berubah sejak ia dijana. Jana semula.
- {{ <icon name="badge-ok" /> }} **Up to date:** laluan mata alat dalam cache sepadan dengan inputnya.

Dalam aplikasi desktop, laluan mata alat dijana di latar belakang. Semasa penjanaan berjalan, kad di bahagian tengah atas port pandangan menunjukkan **Penjanaan** dengan nama operasi, "(2 of 5)" apabila lebih banyak operasi menunggu giliran, bilangan saat ia telah berjalan, bar kemajuan dan butang **Cancel generation**. Kad itu hilang apabila laluan mata alat siap, apabila penjanaan ditolak (sebabnya kekal dalam kad **Issues**), atau apabila anda membatalkannya. Cancel mengekalkan laluan mata alat lama dan menggugurkan operasi yang sedang menunggu.

Sementara itu, tetingkap kekal boleh digunakan: anda boleh memutar pandangan, memilih dan menyunting. Jika anda menyunting, membuat asal atau memadam operasi semasa ia dijana, hasilnya dibuang dan satu mesej meminta anda menjananya semula, supaya hasil lama tidak sekali-kali menulis ganti tetapan yang lebih baharu. **Regenerate all stale** menggunakan proses latar belakang dan kad kemajuan yang sama. Keseluruhan kelompok itu diterapkan sebagai satu langkah yang boleh dibuat asal. **Cancel generation** menghentikan kelompok itu tanpa menggantikan laluan mata alat lama. Generate tunggal yang anda mulakan sementara itu akan menunggu sehingga kelompok itu selesai.

Apabila CamCraft tidak dapat mengira laluan yang selamat untuk sebahagian daripada sesuatu operasi {{ <icon name="badge-warning" /> }}, ia tidak memberikan anda laluan separa atau laluan tekaan: penjanaan berhenti dengan mesej yang menamakan tetapan atau geometri yang menjadi punca. Pergerakan yang ditandai tidak selamat oleh semakan ditunjukkan dalam port pandangan, dan mesej yang menamakan sesuatu tempat boleh diklik untuk membingkaikan tempat itu.

### Keadaan Failed, kemajuan dan Cancel

Penjanaan yang ditolak menghasilkan keadaan keempat, **Failed**: operasi menyimpan sebab dan lokasinya, menunjukkan sebab itu di tempat ia menunjukkan keadaan operasi, dan tidak sekali-kali dipascaproses. Lihat [Membaca penolakan](@/guide/reference/refusals.md) untuk mengetahui cara menghapuskannya.

Semasa sesuatu kerja berjalan, halaman operasi dan kad kemajuan menunjukkan sejauh mana kemajuannya. Operasi 3D menunjukkan peratusan, atau "step 7" apabila hanya langkah dikira. Operasi 2D tidak menunjukkan peratusan: kad di bahagian atas pandangan menunjukkan operasi, bilangan saat ia telah berjalan dan bar kosong, dan baris status halaman operasi hanya memaparkan "Generating". Bar itu terisi, dan peratusan ditunjukkan, hanya apabila penjana mengetahui jumlah keseluruhannya. Peratusan itu tidak pernah berundur, dan ia memaparkan 100 % hanya apabila laluan mata alat siap.

**Cancel generation** pada tindanan menghentikan proses latar belakang pada semakannya yang berikutnya. Kerja yang dibatalkan tidak menulis sebarang laluan mata alat dan sebarang entri sejarah, jadi operasi yang belum pernah dijana kekal begitu, dan laluan mata alat lama mengekalkan statusnya sendiri, sama ada semasa atau lapuk. Cancel juga mengosongkan kerja yang menunggu dalam baris gilir serta pusingan Regenerate All. Penjana 2D hanya dihentikan pada dua titik semakannya: pembatalan selepas semakan kedua membuang hasilnya, tetapi pengiraan mungkin selesai di latar belakang. Isu terbuka bagi sesuatu operasi, termasuk operasi yang gagal, turut ditunjukkan pada [Kad Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Penyemakan

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} apabila disembunyikan) menunjukkan semua laluan mata alat dalam cache sekali gus.
- {{ <icon name="act-simulate" /> }} **Simulate** memainkan atur cara pada bahan kerja. Kad main balik di bahagian bawah pandangan mempunyai butang undur, main atau jeda dan maju, garis masa dengan satu segmen bernama bagi setiap operasi, masa, kelajuan, dan **Stop**, yang keluar daripada simulasi. Klik atau seret pada garis masa untuk menggerakkan kepala main; klik nama sesuatu operasi untuk pergi ke permulaannya. Tahan tetikus di atas bahagian sesuatu operasi pada garis masa untuk membaca namanya, masanya, serta permulaan dan penamatnya. Masa semua operasi berjumlah sama dengan masa keseluruhan. Garis masa tidak mengira pertukaran mata alat, jeda atau pertukaran persediaan. Ini ialah masa simulasi: ia menggunakan kadar mesin, dan pergerakan pantas ke sesuatu operasi dikira dalam operasi itu. Masa ini berbeza daripada anggaran pada senarai mata alat, halaman operasi, helaian persediaan kerja dan dalam MCP, yang mengira laluan setiap operasi itu sendiri dengan pergerakan pantas 100 mm/s dan menambah 20 s bagi setiap pertukaran mata alat. Dalam tetingkap yang terlalu pendek untuk kad itu, Pause dan Stop kekal dalam jalur kecil di bahagian bawah kanan pandangan. **Next op** (Page Down) dan **Previous op** (Page Up) menjeda main balik pada permulaan sesuatu operasi, dengan bahan kerja yang ditinggalkan oleh operasi-operasi sebelumnya. Paparan bacaan menamakan operasi dan mata alat yang memotong, dengan nombor T-nya. Tanda halus pada garis masa menunjukkan setiap pertukaran mata alat, dan petua bagi setiap segmen memberikan nombor T operasinya. Apabila tetingkap terlalu pendek untuk kawalan main balik, jalur kecil di bahagian bawah kanan pandangan mengekalkan **Pause** (atau **Play**) dan **Stop**, supaya anda sentiasa boleh menghentikan main balik.
- {{ <icon name="tree-stock" /> }} **Deviate** membandingkan bahan kerja yang telah dimesin dengan model dan mewarnakan tempat bahan masih tertinggal atau tempat atur cara telah memotong ke dalam bahagian. **Frame rest** dan **Frame gouge** membawa pandangan ke tempat yang paling teruk bagi setiap satu.

Jenis berbilang paksi, Probe, Plasma Profile, Waterjet Profile, Laser Profile dan jenis EDM (Wire Contour, Sinker Burn, Sinker Side Burn) masing-masing mempunyai rujukan sendiri, dengan tetapan, nilai lalai dan penolakan yang lazim: [Operasi berbilang paksi](@/guide/multi-axis/operations-multiaxis.md), [Pengukuran dengan kuar](@/guide/operations/operations-probing.md), [Pemotongan plasma](@/guide/operations/operations-plasma.md), [Pemotongan jet air](@/guide/operations/operations-waterjet.md), [Pemotongan laser](@/guide/operations/operations-laser.md) dan [EDM dawai dan sinker](@/guide/operations/operations-edm.md).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

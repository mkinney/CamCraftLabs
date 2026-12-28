+++
title = "Operasi berbilang paksi"
description = "Satu bahagian bagi setiap jenis berbilang paksi: kegunaannya, tetapan utama dan nilai lalainya, apa yang dipilihnya, pemeriksaan jangkauan dan perlanggaran, serta penolakan yang paling mungkin anda temui."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan bagi jenis-jenis dalam kumpulan **Multi-axis** pada reben [operasi](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough dan Multi-Axis Deburr. Untuk tab itu sendiri dan apa yang dipilih oleh satu klik, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min), sudut dalam darjah. Nilai lalai di bawah ialah nilai permulaan operasi yang baru dicipta: kadar suapan 1200, kadar suapan terjun 300, pengisaran potong daki dihidupkan, ketinggian kelegaan 25 di atas bahagian atas bahan kerja, bahagian atas pada bahagian atas model, bahagian bawah pada bahagian bawah model, kedalaman pemotongan (stepdown) 5, jarak sisi antara laluan 3 dan toleransi 0.05. Operasi yang ditukar jenisnya mengekalkan nombor yang sudah ada; penukaran jenis daripada operasi berindeks (3+2) menggugurkan kecondongannya.

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

## Perkara yang dikongsi oleh setiap jenis berbilang paksi

**Mata alat.** Jenis kemasan akhir dan larikan kasar di bawah menggunakan mata alat ball-nose (hujung bebola). Rotary Parallel, Rotary Flow dan Rotary Guided juga menerima pengisar hujung rata atau mata alat bull-nose, tetapi atur cara dengan salah satu daripadanya belum boleh dipascaproses (lihat [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) dan [Rotary Guided](#rotary-guided)). Multi-Axis Deburr pula menggunakan pemotong kisar serong (chamfer mill). Mata alat yang salah ditolak, dan mesej penolakan menyebut namanya.

**Pose: sudut mendulu, condong sisi dan condong maksimum.** Setiap jenis membawa tiga sudut yang sama pada tab Passes. Nilai lalainya ialah 0 / 0 / 90, kecuali Multi-Axis Deburr, yang condong maksimumnya bermula pada 30 darjah:

| Tetapan | Fungsinya |
|---|---|
| Sudut mendulu mata alat | bertanda, di sepanjang arah suapan: sudut mendulu positif mencondongkan mata alat ke hadapan mengikut arah suapan, daripada normal permukaan (daripada arah jejarian bagi jenis putar). Sudut mendulu negatif mencondongkannya ke belakang, mengekori pemotongan: inilah yang dipanggil lag (ketinggalan) oleh jurumesin |
| Sudut condong sisi | melintang arah suapan: nilai positif mencondongkan hujung pengumpar ke kanan arah suapan, dilihat dari pengumpar; nilai negatif mencondongkannya ke kiri |
| Condong maksimum | kon yang dibenarkan untuk pengumpar terbuka daripada normal; apabila permukaan memerlukan lebih daripada itu, kecondongan dihadkan pada tepi kon |

Fail projek dan MCP mengekalkan nama tersimpan `lag_deg` untuk condong sisi, supaya projek dan skrip lama mengekalkan nilainya. Multi-Axis Deburr berbeza: sudut mendulunya dan **Tool lag angle** kedua-duanya condong di sepanjang gerakan, dan kecondongan semasa mata alat bergerak ialah sudut mendulu tolak lag (ketinggalan) ([Multi-Axis Deburr](#multi-axis-deburr)).

Pusat bebola tidak bergerak apabila mata alat condong: pose menentukan arah yang dituju oleh pengumpar, bukan tempat pemotongan berlaku. Jenis mata alat bebola mengesahkan potongannya terhadap model sebagai bebola yang disapu, dalam toleransi jenis itu. Multi-Axis Deburr pula memeriksa kon, batang dan pemegang alatnya.

**Nota pelan asas.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf dan Multi-Axis Rough mula-mula merancang titik pemotongan, kemudian menetapkan orientasi mata alat pada titik tersebut. Laluan alat yang telah diberi orientasi mengekalkan nota pelan itu, di bahagian awal dan mengikut urutan, supaya nota seperti sampel yang ditolak atau permukaan sisi curam yang tidak dipotong dipaparkan pada baris status dan pada operasi, dan tidak hilang apabila orientasi mata alat ditetapkan.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour dan Multi-Axis Rough; dimatikan secara lalai). Di tempat batang mata alat yang telah diberi orientasi akan menyentuh bahagian, pengumpar condong ke sudut bebas yang terdekat di dalam kon condong maksimum; kedudukan tidak sekali-kali berubah. Jika tiada sudut di dalam kon yang bebas, penjanaan berhenti: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Apabila suis dimatikan, batang yang menyentuh masih dikesan oleh pengesahan di pintu pascapemproses.

**Ayunan orientasi berlaku di ruang kosong.** Perubahan orientasi melebihi 30 degrees antara pergerakan di bawah satah kelegaan akan ditolak ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); sebaliknya, gerakan penghubung akan menarik balik, mengayun dan terjun.

**Mesin mesti dapat mencapai orientasi itu.** Pergerakan condong memerlukan mesin dengan paksi putar pencondong. Semakan mesin menolak setiap pergerakan yang tidak dapat dilakukan oleh mesin yang dipasang, dengan menamakannya: "move ... tilts the tool; <machine> states no tilting rotary" (pergerakan itu mencondongkan mata alat, tetapi mesin tidak menyatakan paksi putar pencondong), "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Mesin yang satu-satunya paksi putarnya berputar mengelilingi X (meja putar paksi ke-4) dinilai melalui paksi yang satu itu: "<machine>'s only rotary, A about X, cannot reach that pose". Mesin terbina dalam **Tilt-head 5-axis** dapat melakukan orientasi tersebut; VMC biasa tidak dapat, jadi lakukan pascapemprosesan kerja berbilang paksi dengan mesin yang menyatakan paksi putarnya.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Pandangan larikan waterline dengan paksi mata alat yang condong.](../../../operation-paths.svg#Contour5D)

**Untuk:** larikan kemasan akhir dinding curam dengan gelang waterline (kontur pada aras Z tetap), dengan mata alat condong menjauhi dinding. Pilih operasi ini berbanding waterline 3D Finish apabila pemegang alat atau batang akan bergesel dengan dinding yang jauh ke bawah (dinding yang tinggi) pada orientasi menegak.

**Pemilihan:** tiada; ia membuat gelang pada seluruh model.

Ia hanya bergerak di bahagian luar model. Di tempat jalur Z-nya bertemu dinding dalam yang terbuka dari atas (tingkap tembus, lubang atau poket), ia akan meninggalkan dinding itu tidak dipotong, maka ia menolak aras itu dengan mesej yang menamakannya berserta Z dan X Y bukaan tersebut: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Alihkan jalur (Z atas dan Z bawah) keluar daripada bukaan itu, atau mesin dinding dalam dengan 2D Contour atau 2D Pocket. Bukaan yang tidak dapat dimasuki mata alat dari atas (poket yang terbuka dari bawah sahaja) tidak ditolak.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z kelegaan / Z atas / Z bawah | Atas ialah satah gelang pertama, Bawah ialah satah aras terakhir |
| Ketinggian | Lompatan di bawah ketinggian kelegaan (Z tarik balik) | mati |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90 |
| Laluan | Elakkan perlanggaran batang | mati |
| Laluan | Ketinggian rabung | 0.05: aras turun sebanyak 2 x sqrt(jejari mata alat x ketinggian rabung) |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Pandangan larikan permukaan selari dengan paksi mata alat yang condong.](../../../operation-paths.svg#Parallel5D)

**Untuk:** larikan kemasan akhir raster pada kawasan terbuka yang landai hingga sederhana curam dengan mata alat condong. Pilih operasi ini berbanding parallel 3D Finish apabila sudut mendulu menjauhkan bebola daripada pusat matinya pada kawasan yang agak rata.

**Pemilihan:** tiada; ia meliputi seluruh model.

| Tab | Tetapan | Lalai |
|---|---|---|
| Laluan | Jarak sisi antara larikan | Auto: daripada ketinggian rabung dan mata alat mengikut hukum rabung (scallop), didarab dengan kosinus cerun |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90 |
| Laluan | Elakkan perlanggaran batang | mati |
| Laluan | Ketinggian rabung | 0.05 |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

Jarak sisi antara larikan yang dinyatakan ialah jarak pada kawasan rata; pada cerun, ia mengikut kosinus rupa bumi.

5-Axis Parallel menerima titik permulaan dan titik keluar. Pemotongan bermula di sudut raster yang paling hampir dengan titik permulaan. Larikan terakhir berakhir di sudut yang paling hampir dengan titik keluar. Titik pilihan yang tidak berhampiran mana-mana sudut akan ditolak dengan mesej yang menamakannya.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Pandangan larikan permukaan melengkung yang mengikut arah permukaan.](../../../operation-paths.svg#Flow5D)

**Untuk:** garisan seperti 5-Axis Parallel, tetapi mengikut arah kelengkungan paling kecil pada permukaan itu sendiri, bukannya raster lurus. Pilih operasi ini pada kawasan bercantum licin yang melengkung luas, di mana garisan lurus memintas aliran; pada kawasan rata, pemotongan dibuat dengan larikan lurus. Tetapan dan nilai lalainya sama seperti 5-Axis Parallel; arahnya dibaca daripada model, bukan ditetapkan.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Pandangan mata alat condong yang mengikut rantaian ruang yang dipilih.](../../../operation-paths.svg#MultiAxisContour)

**Untuk:** menggerakkan bebola di sepanjang tepi model yang dipilih di mana sahaja tepi itu berada, dengan mata alat condong: serong atau surih di sepanjang tepi 3D. Pilih operasi ini berbanding 2D Trace apabila tepi itu tidak berada dalam satu satah.

**Pemilihan:** satu atau lebih rantaian tepi pada tab Geometri. Operasi baharu tidak membuat sebarang pemotongan sehingga rantaian dipilih: "multi-axis contour needs at least one picked edge chain of two distinct points" (kontur berbilang paksi memerlukan sekurang-kurangnya satu rantaian tepi dipilih yang mempunyai dua titik berbeza).

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z kelegaan / Z atas / Z bawah | tetingkap pemesinan; rantaian di luarnya ditolak, tidak sekali-kali dipangkas |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90 |
| Laluan | Elakkan perlanggaran batang | mati |
| Laluan | Toleransi | 0.05 (had pengesahan sahaja; ia tidak menghasilkan apa-apa) |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

**Penolakan biasa:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (kontur berbilang paksi memerlukan mata alat hidung bebola); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (luaskan Top/Bottom bagi Part Z atau pilih semula); "multi-axis contour found no model to ride" (kontur berbilang paksi tidak menemui model untuk diikuti).

## Swarf

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Pandangan larikan di sepanjang permukaan sisi berpembaris dengan mata alat condong.](../../../operation-paths.svg#Swarf)

**Untuk:** larikan kemasan akhir permukaan sisi berpembaris (permukaan yang lurus dalam satu arah, seperti dinding bertirus) dengan larikan di sepanjang garis pembaris (ruling). Pilih operasi ini pada dinding berpembaris; kawasan yang melengkung dalam dua arah ialah kerja 5-Axis Parallel.

**Pemilihan:** tiada; garis pembaris dibaca daripada model.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z kelegaan / Z atas / Z bawah | Atas ialah satah garisan pertama, Bawah ialah satah garisan terakhir |
| Laluan | Jarak sisi antara larikan | Auto: mengikut hukum rabung (scallop), merentasi garis pembaris |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90 |
| Laluan | Ketinggian rabung | 0.05 |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

![Contoh swarf lima paksi CamCraft yang tidak selamat dengan laluan alat perlanggaran berwarna merah di sepanjang bilah silinder](../../../images/guide/op-multiaxis-swarf.png)

**Contoh tidak selamat — jangan pascaproses atau mesin.** Dalam `examples/guide-multiaxis.camproj`, `Swarf1` mempunyai **1197 amaran hentaman batang** (batang atau pemegang alat bersilang dengan bahan), **19 amaran hentaman sapuan** (pemasangan mata alat bersilang dengan bahan semasa perubahan orientasi), **9 amaran pergerakan pantas dalam stok** (pergerakan pantas memasuki bahan yang masih tinggal), dan **6 amaran pergerakan pantas pada bahagian** (mata alat terkena bahagian semasa pergerakan pantas). Laluan alat merah menunjukkan keadaan tidak selamat ini; ini bukan resipi swarf yang telah disahkan. Pascapemproses menolak projek itu dan menamakan perlanggaran tersebut. Penolakan itu betul. Sebelum menggunakan persediaan ini, buang stok yang menghalang dengan larikan kasar dan pilih pemasangan mata alat yang mempunyai jangkauan yang cukup untuk mengelak bahagian. Betulkan sudut mendulu atau condong sisi, atau belah dan orientasikan semula larikan di tempat pemasangan itu tidak dapat mengelak permukaan sisi. Tetapkan ketinggian kelegaan dan tarik balik supaya pergerakan pantas dan perubahan orientasi berlaku di ruang yang bebas daripada stok yang tinggal, bahagian dan lekapan. Jana semula laluan alat dan sahkan operasi yang telah dibetulkan, tanpa amaran hentaman batang, pergerakan pantas dalam stok, hentaman sapuan atau pemotongan termasuk ke dalam bahagian, sebelum pascapemprosesan atau pemesinan. Atur cara berorientasi yang dilaporkan sebagai "not judged" oleh simulasi stok bukan tanda lulus keselamatan; lihat [Semakan](@/guide/multi-axis/checks.md).

**Penolakan biasa:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf tidak menemui garis pembaris untuk diikuti - permukaan ini melengkung hampir sama ke semua arah; kawasan yang melengkung dalam dua arah ialah kerja Parallel lima paksi atau Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (garis pembaris model ini berada di sepanjang Z (dinding menegak): permukaan sisinya sesuai untuk gelang waterline, iaitu kerja Contour lima paksi); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (garis pembaris berpusing merentasi kawasan - tiada satu arah larikan lurus yang mengikutinya; belah muka berpembaris atau buat kemasan dengan Parallel lima paksi); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (jejaring terlalu kasar untuk garis pembaris dilihat di mana-mana: perhaluskannya atau buat kemasan dengan Parallel lima paksi).

Setiap kenaikan keluar di bawah mata alat yang terbaring dibuktikan dengan jarak sapuan mata alat yang tepat. Pergerakan pantas tarik balik yang tidak dapat naik terus ke atas akan terlebih dahulu keluar mengikut normal sentuhan.

## Advanced Swarf

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Pandangan larikan kasar dan halus secara berturutan di sepanjang permukaan sisi berpembaris.](../../../operation-paths.svg#AdvancedSwarf)

**Untuk:** Swarf yang dijalankan daripada kasar hingga halus. Setiap larikan kasar melonggarkan ketinggian rabung empat kali ganda dan menggandakan jarak; larikan terakhir membuat pemotongan sehingga ketinggian rabung yang dinyatakan. Pilih operasi ini berbanding Swarf apabila satu larikan akan membuang terlalu banyak sekali gus.

Tetapan sama seperti Swarf, ditambah **Pass count** pada tab Larikan: 2 pada operasi baharu, 1 hingga 4 (panel mengehadkannya). Penolakan sama seperti Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Pandangan larikan gelang mengelilingi paksi putaran yang dipadankan.](../../../operation-paths.svg#RotaryContour)

**Untuk:** larikan kemasan akhir berbentuk gelang mengelilingi paksi benda kerja yang dilarik, dengan orientasi mata alat ditetapkan berpandukan arah jejari. Paksi itu mengikut **Rotation axis** operasi, jika tiada, mesin yang dipasang, jika tiada juga, padanan pada model. Pilih operasi ini untuk bahagian yang berdiri pada paksinya; bar yang terbaring rata ialah kerja Rotary Parallel. Ikon bar alat Rotary Contour dan Rotary Parallel menunjukkan perbezaan ini: paksi bahagian Z yang tegak dan paksi bahagian X yang mendatar.

**Pemilihan:** tiada.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z kelegaan / Z atas / Z bawah | dipetakan kepada stesen di sepanjang paksi yang dipadankan: Atas di tempat larian bermula, Bawah di tempat ia berakhir |
| Ketinggian | Jejari kelegaan | dimatikan; semasa ia dihidupkan, jejari itu menetapkan pergerakan pantas dan gerakan penghubung, dan Clearance Z menyimpan satu nota. Kekalkan Clearance Z di atas bahan kerja: nilai di bawahnya boleh mengubah atur cara. Top Z dan Bottom Z kekal: kedua-duanya ialah stesen di sepanjang paksi |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90, diukur dari arah jejarian |
| Laluan | Ketinggian rabung | 0.05: stesen diletakkan mengikut hukum rabung antara laluan |
| Lead in / Lead out | Lead in/out / Lead arc radius | None: terjunan jejarian untuk masuk dan angkatan jejarian untuk keluar (Tangential mengisi jejari awal 2 mm) |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

**Lead in / Lead out.** Apabila **Lead in/out** ditetapkan kepada **Tangential**, setiap laluan (setiap gelang pada Rotary Contour) yang dimasuki melalui terjunan jejarian akan bergerak masuk ke bahagian mengikut separuh bulatan **Lead arc radius**, tangen dengan laluan pada permulaannya. Setiap laluan yang ditinggalkan melalui angkatan jejarian akan bergerak keluar mengikut separuh bulatan cerminannya. Bulatan itu terletak pada satah laluan dan arah jejarian, maka terjunan berhenti pada jarak dua jejari dari bahagian. Mata alat mengekalkan satu orientasi sepanjang gerakan masuk atau keluar, maka paksi putar tidak berpusing. Setiap gerakan masuk dan keluar disemak terhadap bahagian dengan semakan kelegaan bebola yang sama seperti laluan, dan ia mesti kekal di bawah jejari tarik balik. Dengan **Stock to leave** pada Rotary Parallel, semakan itu mengambil kira bebola, batang dan pemegang alat yang dibesarkan sebanyak nilai tersebut, maka gerakan masuk atau keluar turut mengekalkan basi pemesinan itu. Dengan item **Do not touch** pada Rotary Parallel, setiap gerakan masuk atau keluar juga mesti mengekalkan kelegaan item tersebut. Dengan mata alat yang tidak memotong di pusat, gerakan masuk yang akan terjun ke dalam bahan kerja tidak ditulis. Gerakan masuk atau keluar yang gagal dalam semakan ditinggalkan: laluan itu mengekalkan terjunan atau angkatannya, dan satu nota menamakan laluan serta sebabnya. Nota itu juga mengira bilangan gerakan masuk dan keluar yang ditulis. Gerakan penghubung yang bukan jejarian tidak mendapat gerakan masuk atau keluar, contohnya gerakan penghubung paksian bagi bahagian yang berdiri tanpa ketinggian jejarian. Jejari yang bukan nombor melebihi 0 ditolak dengan menyebut namanya. Pada Rotary Parallel, gerakan masuk atau keluar Tangential turut ditolak dengan menyebut namanya apabila digunakan dengan pengisar hujung rata atau mata alat pengisar hujung berbucu jejari ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), dan apabila digunakan bersama **Stepdown** (kedalaman pemotongan) ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): matikan gerakan masuk dan keluar untuk aras larikan kasar atau biarkan kedalaman pemotongan kosong. **None** ialah atur cara tanpa gerakan masuk dan keluar, tidak berubah.

**Resolved rotation axis.** Pada tab **Passes**, operasi Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow dan Rotary Guided memaparkan **Resolved rotation axis** (paksi putaran yang ditentukan) bersama sumbernya (**Stated by operation**, **Stated by machine** atau **Fitted from model**), **Axis point (setup frame)** dan **Axis direction**. Baris-baris itu membaca draf semasa dan menggunakan penentu yang sama seperti penjanaan. Baris-baris itu memaparkan **Unavailable** apabila penentu tidak dapat memberikan satu garis.

**Penolakan lazim:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds"; "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work"; "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel".

**Bahagian yang bukan bentuk kisaran.** Pada garis putar yang dinyatakan (paksi operasi itu sendiri atau paksi mesin), Rotary Contour membuat kemasan pada bahagian yang bujur, berlobus atau berpermukaan rata dengan gelang. Di setiap stesen paksian, bebola bergerak sekali mengelilingi bahagian, dijatuhkan ke atasnya mengikut arah jejarian, dan semakan sapuan bebola membuktikan setiap gerakan. Gelang berhenti di tempat bebola jejarian tidak dapat membuat kemasan: muka pada khatulistiwa bebola, permukaan yang lebih nipis daripada bebola, atau apabila batang atau pemegang alat yang dinyatakan berada dalam jarak 0.5 mm dari bahagian. Satu nota menamakan setiap jenis hentian bersama stesen paksiannya dan bahan yang tertinggal di situ. Pengesahan tidak melaporkan laluan yang tiada, maka buat kemasan pada bahan yang tertinggal itu dengan operasi lain. Pada bahagian sebegini, sudut condong ke hadapan (lead), condong sisi, jalur jejarian, muka yang dipilih dan item Do not touch ditolak dengan menyebut namanya. Setiap gelang tertutup memutar A satu pusingan penuh ke arah yang sama, maka pusingan A terus terkumpul, gelang demi gelang, dan operasi seterusnya menyahlilitnya. Ini menambah masa kitaran: pada kadar A 360 darjah seminit, setiap gelang mengambil sekurang-kurangnya satu minit. Nota atur cara menyatakan bilangan pusingan.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Silinder ketinggian bagi jenis putar

Ketinggian yang merupakan jejari dari paksi putaran dipaparkan dalam pandangan 3D sebagai silinder lut sinar mengelilingi paksi itu. Silinder itu mempunyai warna ketinggiannya (Clearance, Retract, Top, Bottom), satu bulatan di setiap hujung, garisan di sepanjang panjangnya, isian nipis dan label nama. Ia bermula sedikit sebelum bahan kerja dan berakhir sedikit selepasnya. Tanpa bahan kerja, ia merentangi model.

- Pada Rotary Contour, Rotary Parallel dan Rotary Offset, silinder itu berada di tempat **hujung mata alat** bergerak. Ketinggian tanpa jejari ialah Z, dan ia dipaparkan sebagai satah rata. Semasa **Clearance radius** dihidupkan, pergerakan pantas menggunakan jejari itu dan bukan Clearance Z yang berada di atasnya pada halaman.
- Pada Rotary Parallel dengan **Stock to leave**, pergerakan pantas dan gerakan penghubung berada lebih jauh ke luar daripada silinder sebanyak basi pemesinan itu. Contohnya, dengan basi 0.5 mm, silinder Clearance pada 16.2 mm mempunyai pergerakan pantas pada 16.7 mm.
- Pada Rotary Flow dan Rotary Guided, silinder itu berada di tempat **pusat bebola** bergerak. Label nama dan petunjuk ketinggian memaparkan "(ball center)" (pusat bebola).
- Gerakan penghubung melompat pada jejari yang lebih rendah antara dua jejari itu pada Rotary Contour dan Rotary Parallel. Jika anda menetapkan Retract di atas Clearance di situ, silindernya dipaparkan pada jejari Clearance.
- Silinder itu mengikut nilai semasa anda menyuntingnya. Petunjuk ketinggian memberikan nilai itu dengan huruf "R".
- Klik menembusi silinder itu ke bahagian. Silinder itu tidak mengubah sebarang laluan mata alat.
- Jika pandangan tidak memaparkan silinder, paksi atau jejari tidak dapat dibaca. Contohnya, "Stock OD" memerlukan bahan kerja.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Pandangan laluan di sepanjang bar pada kedudukan putar berturutan.](../../../operation-paths.svg#RotaryParallel)

**Untuk:** kemasan bar yang dilarik dengan laluan di sepanjang paksi suaiannya, dijarakkan di sekeliling pusingan. Pilihnya untuk bar yang terbaring di atas meja.

Tetapan sama seperti Rotary Contour (termasuk nota **Clearance radius** pada tab Heights), serta **Stepover** (Auto: mengikut hukum rabung antara laluan, di sekeliling pusingan; nilai yang dinyatakan ialah jarak antara laluan di sekeliling pusingan). Ketinggiannya dibaca sebagai jejari dari paksi bar. Pandangan 3D memaparkan jejari yang ditetapkan sebagai silinder lut sinar (lihat [Silinder ketinggian](#height-cylinders-of-the-rotary-kinds)).

**Mata alat.** Mata alat muncung bebola, pengisar hujung rata atau mata alat pengisar hujung berbucu jejari. Dua yang terakhir mengikut laluan bebola, dengan setiap titik dialihkan ke luar sehingga pemotong sebenar bersandar pada bahagian.

> Atur cara dengan pengisar hujung rata atau mata alat pengisar hujung berbucu jejari **belum boleh dipascaproses**. Semakan dapat mengesan pemotong sebenar yang termasuk ke dalam bahagian, tetapi ia tidak mengukur bahan yang ditinggalkan oleh pemotong itu, maka pascapemprosesan ditolak. Gunakan mata alat muncung bebola untuk bahagian yang anda mahu potong.

Dengan dua mata alat ini, operasi tersebut menolak perkara berikut dengan menyebut namanya:

- bahagian yang tidak bulat;
- basi pemesinan yang ditinggalkan;
- item **Do not touch**;
- sudut condong ke hadapan (lead) atau ke belakang (lag);
- muka yang dipilih;
- ketinggian atas atau bawah jejarian;
- bahan kerja yang berterusan melepasi satu hujung model;
- mata alat yang tidak memotong di pusatnya, di tempat ia memerlukan kemasukan secara tanjakan.

**Stock to leave** pada tab Passes (mm, 0 secara lalai) meninggalkan basi pemesinan jejarian pada bahagian, seperti pada Rotary Flow (lihat [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds) di situ).

<a id="stepdown-on-rotary-parallel"></a>

### Kedalaman pemotongan pada Rotary Parallel

**Stepdown (radial)** pada tab Passes (mm, kosong secara lalai) melakukan larikan kasar pada bar secara beraras dengan laluan yang sama yang membuat kemasannya, seperti pada Rotary Flow (lihat [Kedalaman pemotongan pada Rotary Flow](#stepdown-on-rotary-flow) untuk aras, ruang kosong yang dilangkau, silinder gerakan penghubung dan **Max passes**). Perbezaannya:

- Laluan dirancang sekali sahaja, pada **Stock to leave** operasi itu. Setiap aras mengekalkan laluan tersebut di luar silindernya sendiri mengelilingi paksi putaran, maka setiap aras ialah raster kemasan, yang diangkat di tempat bahagian berada di dalam silinder.
- Pengiraan ruang kosong yang dilangkau membaca bahan kerja sebagai silinder yang melingkungi bahan kerja persediaan, bukan kedudukan demi kedudukan. Maka lebih banyak ruang kosong di atas bar bertingkat dilalui pada kadar suapan berbanding pada Rotary Flow, tidak sekali-kali kurang. Dengan sudut condong ke hadapan (lead) atau ke belakang (lag), gerakan yang sudah dipotong oleh aras di atasnya disuap semula.
- Setiap aras memasuki setiap rentang yang dipotongnya mengikut arah jejari. Oleh itu, kedalaman pemotongan (stepdown) memerlukan bebola yang memotong di pusat: mata alat yang mesti masuk secara tanjakan ditolak dengan menyebut namanya.
- Tangga aras membaca bahagian atasnya daripada bahan kerja persediaan dan bahagian bawahnya daripada bahagian. **Top** atau **Bottom** jejarian yang dinyatakan pada tab Heights ditolak dengan menyebut namanya; jalur Z (Top dan Bottom bagi Part Z) masih mengehadkan laluan di sepanjang bar. Muka yang dipilih mengekalkan pemotongan setiap aras di atas pilihan tersebut.
- Item **Do not touch** hanya dielakkan oleh laluan tunggal sahaja. Kedalaman pemotongan (stepdown) dengan sebarang item ditolak dengan mesej yang menamakannya: kosongkan item tersebut, atau biarkan kedalaman pemotongan kosong. Bahagian yang bukan bentuk kisaran (laluan balutan) juga tidak menerima kedalaman pemotongan.
- Setiap aras disemak terhadap bahagian dengan bebola yang dirancang. Di sebelah dinding yang menghadap merentasi jejari (sisi alur kunci), aras yang terpaksa berundur keluar ke dalam dinding akan ditolak dengan mesej yang menamakannya, dan tidak sekali-kali dipotong.
- Jika kosong, atur cara yang dihasilkan sama seperti sebelumnya, dan fail projek tidak menulis kunci tersebut. Melalui MCP, tetapkan `stepdown` dan `max_passes` dalam `params` bagi `add_operation` atau `edit_operation`. Kedalaman pemotongan (stepdown) yang tidak melebihi 0, Max passes di bawah 1, atau Max passes tanpa kedalaman pemotongan akan ditolak apabila anda menggunakannya atau membuka fail.

**Penolakan lazim:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (bahan kerja berdiri pada paksinya - laluan di sepanjang bar yang tegak ialah gelangnya: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel membaca ketinggiannya sebagai jejari sekitar paksi bar: nilai itu tidak melepasi jejari bahan kerja - naikkannya); "Rotary Parallel: a stepdown needs the setup's stock ..." (kedalaman pemotongan memerlukan bahan kerja bagi persediaan); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (kedalaman pemotongan membaca bahagian atasnya daripada jejari bahan kerja dan bahagian bawahnya daripada bahagian); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (kedalaman pemotongan memasuki setiap rentang di sepanjang jejari, maka ia memerlukan mata alat bebola yang memotong di pusat); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (memerlukan N aras, tetapi max passes ialah M - naikkan max passes atau kedalaman pemotongan); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (kedalaman pemotongan tidak dibaca terhadap item "Do not touch" - kosongkan item itu pada operasi ini, atau biarkan kedalaman pemotongan kosong); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (kedalaman pemotongan memotong aras jejarian pada bahagian yang berputar sekitar paksinya, dan bahagian ini bukan bentuk putaran); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes mengehadkan aras kedalaman pemotongan - tetapkan stepdown, atau kosongkan max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (Rotary Parallel dengan pengisar hujung rata: gerakan masuk/keluar laluan, yang ditambah selepas kedudukan mata alat ditetapkan dan dibuktikan untuk bebola, belum dibuktikan untuk mata alat rata atau pengisar hujung rata dengan bucu berjejari - tetapkan gerakan masuk/keluar laluan kepada tiada) (sama juga dengan "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (lengkok gerakan masuk/keluar tangen dibuktikan terhadap bahagian, bukan terhadap bahan kerja yang ditinggalkan oleh aras kedalaman pemotongan - matikan gerakan masuk/keluar tangen, atau biarkan kedalaman pemotongan kosong).

**Do not touch** pada **Geometry > Boundary** melindungi muka model atau rantaian tepi, seperti pada 3D Finish (lihat [Rotary Guided](#rotary-guided) untuk cara laluan berhenti padanya).

## Rotary Offset

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Pandangan laluan pemotongan kasar yang membalut sekeliling benda kerja yang dilarik.](../../../operation-paths.svg#RotaryOffset)

**Untuk:** pemotongan kasar bar yang dilarik secara membalut: setiap aras mengupas satu suapan masuk jejarian daripada kulit luar, dengan laluan dijarakkan mengelilingi bar. Pilihnya untuk membuat pemotongan kasar sebelum Rotary Contour atau Rotary Parallel.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Z kelegaan / Z atas / Z bawah | stesen di sepanjang paksi yang dipadankan; tangga aras membuat larikan kasar hanya di antaranya |
| Ketinggian | Jejari kelegaan | mati; semasa ia hidup, baris Clearance Z disembunyikan: Rotary Offset tidak membaca Clearance Z, dan nilainya kembali apabila jejari dimatikan. Top Z kekal: ia ialah stesen di sepanjang paksi |
| Ketinggian | Kedalaman pemotongan (stepdown; jejarian) | 5 |
| Laluan | Jarak sisi antara larikan | 3, dalam panjang lengkok terbentang mengelilingi bar |
| Laluan | Basi pemesinan | 0 |
| Laluan | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90 |
| Laluan | Toleransi | 0.05 (had ralat pengesahan) |
| Lead in / Lead out | Kemasukan | Plunge, menuruni jejari (juga Ramp, Helix, Arc) |
| Lead in / Lead out | Hujung aras | Angkat lurus (juga Arc) |

**Kemasukan dan hujung aras.** Dengan **Entry** ditetapkan kepada **Plunge**, setiap aras bermula dengan junaman menuruni jejari ke dalam bahan kerja. **Ramp** dan **Helix** turun ke dalam setiap aras di sepanjang potongan atau mengelilingi lubang gerek. Sudut tanjakan dan sudut heliks ialah sudut sebenar di hujung mata alat, pada jejari setiap aras, bukan pada helaian yang dibentangkan, maka tiada bahagian kemasukan yang lebih curam daripada sudut yang anda tetapkan (pusat bebola, yang lebih jauh ke luar, adalah lebih landai). Heliks yang ditetapkan melalui pic mengekalkan penurunan itu bagi setiap pusingan. Ramp tanpa sudutnya sendiri bergerak zig-zag pada sudut tanjakan dari aras ke aras. Dengan **Entry** ditetapkan kepada **Plunge**, tiada apa-apa yang dipetakan: pautan aras Keep down yang bergerak melandai di sepanjang gelang mengekalkan sudut tanjakan dari aras ke aras seperti yang diukur pada helaian yang dibentangkan. Dengan **Level end** ditetapkan kepada **Arc**, setiap aras berakhir dengan lengkok suku bulatan yang naik di sepanjang potongan terakhirnya, dan bukannya angkat lurus. Jejarinya ialah jejari lengkok, atau diameter mata alat apabila tiada jejari lengkok ditetapkan.

Setiap kemasukan dan setiap gerakan keluar mesti muat dalam kawasan yang telah dibersihkan oleh aras itu, di bawah jejari kelegaan, dan tidak mengenai bahagian dalam atur cara berpose. Jika salah satu tidak muat, aras itu mengekalkan terjunan atau angkat lurus. Baris status menamakan aras mengikut jejarinya dan memberikan sebabnya, contohnya "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (ruang gerakan keluar bagi lengkok terhalang - angkat lurus digunakan sebagai ganti). Jika kemasukan atau gerakan keluar terlalu hampir dengan bahagian dalam atur cara berpose (bebola, atau mata alat di atasnya mengikut posenya, yang condong dengan sebarang condong majuan atau condong sisi: galur pemotong (flutes), batang dan pemegang alatnya pada diameter masing-masing, atau leher mata alat yang dilukis dan jasad pemegang alat yang dimodelkan jika ada), setiap aras menggunakan terjunan dan angkat lurus, dan baris status menyatakan sebabnya. Atur cara itu disemak dengan cara yang sama; jika ia juga gagal, operasi ditolak dengan kedua-dua sebab. **Level end: Arc** tersedia pada Rotary Offset sahaja. Melalui MCP, ia ialah parameter operasi `links.approach.level_exit_arc` (`true` untuk lengkok). Fail projek menulis kunci ini hanya apabila lengkok dihidupkan.

Dengan **Strategy** ditetapkan kepada **Zigzag**, setiap aras membuat kemasan pada dindingnya dengan gelang penutup. Ini menghilangkan rabung antara hujung baris pada permukaan rata dan dinding lain yang berserenjang dengan baris. Gelang yang membalut satu pusingan penuh melangkau tepi pendua pada garis sambungan, maka ia tidak memotong garis sambungan yang sama dua kali. Sempadan yang tidak membalut melintasi garis sambungan ditutup seperti biasa. Periksa laluan alat yang dijana; ini tidak mengubah penolakan sambungan Adaptive di bawah.

Balutan membuka bahagian di sepanjang satu garis sambungan. Jika tiada sudut sambungan yang melepasi ciri-ciri bahagian, contohnya pada dram bertingkat daripada fail STEP dengan poket yang dibalut ke dalam kulit luarnya, balutan memotong garis sambungannya terus merentasi jalur kosong pada kulit luar atau penutup hujung, di tengah jalur sedemikian yang paling lebar, jauh daripada setiap ciri. Hanya apabila sesuatu ciri mengelilingi sepenuhnya, sehingga setiap sudut bertemu dengannya, barulah bahagian itu ditolak.

**Penolakan lazim:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (balutan putar memerlukan pepejal tertutup, tetapi jejaring terbuka: terdapat tepi yang menyempadani satu faset sahaja, iaitu lubang pada kulit luar); "at every angle the seam could take (a feature all the way round), ..." (pada setiap sudut yang boleh diambil oleh garis sambungan, iaitu ciri yang mengelilingi sepenuhnya); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (ciri yang tidak dilarik, seperti permukaan rata, alur kunci atau lubang melintang, merentasi garis sambungan balutan putar); "the wrapped work has no radial extent to rough" (bahan kerja yang dibalut tidak mempunyai julat jejarian untuk pemotongan kasar); "the height window leaves no station of the work to rough" (julat ketinggian tidak meninggalkan sebarang stesen bahan kerja untuk pemotongan kasar).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Pandangan laluan aliran yang beralih secara beransur antara dua tepi heliks yang dipilih pada rotor yang dilarik.](../../../operation-paths.svg#RotaryFlow)

**Untuk:** kemasan jalur heliks pada bahagian yang dilarik, seperti sisi rotor skru atau alur pilin, pada paksi putar 4 paksi berterusan. Laluan beralih secara beransur dari satu tepi pandu yang dipilih ke tepi yang berikutnya, maka setiap laluan mengikut heliks. Pilihnya apabila gelang (Rotary Contour) atau laluan lurus (Rotary Parallel) merentasi jalur pada sudut yang tidak sesuai.

**Pilihan:** satu atau lebih rantaian tepi pada tab Geometry: tepi-tepi jalur. Tiada Top Z atau Bottom Z: rantaian yang dipilih menyempadani jalur. Rantaian yang dipilih dibaca sebagai satu set tertib:

- Dua rantaian memesin satu jalur di antaranya.
- Tiga atau lebih rantaian memesin satu jalur bagi setiap pasangan bersebelahan. Rantaian sempadan yang dikongsi dipotong sekali, bukan dua kali.
- Satu rantaian heliks tunggal memesin kisaran penuh: tepi keduanya ialah pusingan seterusnya bagi rantaian yang sama.
- Rantaian yang arahnya bertentangan dengan pasangannya dilalui secara terbalik, dan nota menyatakannya. Anda tidak perlu menyongsangkan pilihan.

Rotary Flow menolak set pandu yang mana-mana dua rantaian pandunya bertemu atau bersilang, bukan hanya yang bersebelahan. Penolakan itu menamakan kedua-dua pandu dan titik persilangannya.

**Rotation axis.** Paksi itu dinyatakan, bukan hanya dipadankan: paksi operasi itu sendiri, jika tidak, paksi putar mesin melalui ofset titik sifar bahan kerja. Jika kedua-duanya tiada, paksi dipadankan pada model seperti bagi Rotary Contour.

Paksi yang dinyatakan tidak memerlukan bentuk kisaran. Silinder potongan serong (satu hujung bersudut tepat, satu lagi dipotong pada suatu sudut), rotor skru, bahagian bujur atau bercuping dan bahagian rata-D menerima garis yang dinyatakan, sama ada ia paksi operasi itu sendiri atau garis putar mesin. Penilai membaca garis yang dinyatakan itu sendiri dan tidak sekali-kali membaca penyuaian semula. Apabila penyuaian bahagian yang dipercayai terletak pada garis yang sama, garis yang dinyatakan diterima. Apabila penyuaian yang dipercayai terletak pada garis yang berbeza, operasi ditolak dengan mesej yang menamakan paksi suaian bahagian itu sendiri dan meminta anda menjajarkan bahagian, dan garis yang dinyatakan tidak sekali-kali diatasi secara senyap. Bahagian tanpa kisaran yang dipercayai (bentuk bebas) menerima garis pertama yang dinyatakan. Pada bahagian yang merupakan kisaran dengan beberapa ciri hujung, seperti satah hujung bersudut, get penilaian bertoleransi terhadap minoriti muka yang tidak sepadan. Bebola mencapai lembah pada bahagian bercuping, dan semakan sapuan bebola tetap membuktikan setiap gerakan yang dikeluarkan terhadap setiap faset. Jenis putar yang lain masih menolak bahagian yang bukan berbentuk kisaran.

**Keep the cut off the tool's tip.** Di hujungnya, hidung bebola berputar pada kelajuan pemotongan yang hampir sifar, jadi ia menggesel dan bukannya memotong. Baris pada tab Passes ini mengalihkan pemotongan daripada garis tengah mata alat, dengan salah satu daripada dua kaedah yang melakukan kerja yang sama. Pilih satu dalam senarai juntai bawahnya; hanya baris bagi kaedah itu dipaparkan di bawahnya, dengan satu baris teks yang menyatakan kesannya pada mesin:

- **Off** (lalai): mata alat berdiri di atas paksi dan memotong pada garis tengahnya.
- **Tilt the tool**: baris **Tool lead angle**, **Side tilt angle** dan **Max tilt**. Mata alat mencondong daripada arah jejarian mengikut sudut tersebut; **Max tilt** ialah kon yang boleh dibuka oleh kecondongan itu, dan ia tidak mengehadkan apa-apa yang lain. Pada mesin dengan dua paksi putar, kedua-duanya bergerak untuk mengekalkan kecondongan. Pada mesin dengan satu paksi putar (meja 4 paksi), sudut majuan memusingkan mata alat mengelilingi paksi putar itu, dengan mencondong ke sisi arah pusingan setiap laluan mengelilingi paksi; laluan yang bergerak di sepanjang paksi, atau yang berpusing ke dua-dua arah (pandu lengkung-S), ditolak semasa penjanaan dengan mesej yang menamakannya, dan begitu juga condong sisi, yang mencondongkan mata alat ke arah paksi putar. Pada mesin gabungan larik dan kisar yang satu-satunya paksi putarnya ialah C pengumpar, cap nilai C mengekalkan mata alat hidup pada stesen jejariannya, maka sebarang kecondongan ditolak semasa penjanaan dengan mesej yang menamakannya. Mata alat mengambil kedudukan condong laluan itu di udara, di atas bahagian, dan kemudian terjun dalam kedudukan condong tersebut.
- **Shift the tool**: baris **Lateral shift**. Mata alat kekal tegak, pada arah jejarian, dan bebola berada sejauh jarak itu di sisi paksi, supaya bahagian sisinya yang memotong dan bukan hujungnya: nilai positif ialah hadapan (-Y mesin, pada paksi A mengelilingi +X), nilai negatif ialah belakang. Ketinggian kekal sebagai komponen jejarian. Anjakan memerlukan paksi yang dinyatakan (paksi operasi itu sendiri, atau paksi putar mesin); dengan paksi suaian, ia ditolak, kerana paksi suaian tidak mempunyai hadapan atau belakang. Anjakan yang terlalu besar sehingga bebola tidak dapat mencapai bahagian ditolak dengan mesej yang menamakannya.

Menukar kaedah dalam senarai juntai bawah tidak mengubah sebarang nilai: kaedah lama kekal dalam atur cara sehingga anda menetapkan nilai bagi kaedah baharu, dan selepas itu ia diketepikan. **Off** menetapkan kedua-dua kaedah kepada 0; selagi halaman kekal pada operasi itu, memilih semula sesuatu kaedah akan mengembalikan nilainya. Projek yang menyatakan kedua-dua kecondongan dan anjakan (disimpan sebelum kedua-duanya saling mengecualikan, atau ditetapkan melalui MCP) menunjukkan pilihan itu sebagai perlu dibaiki, dengan baris kedua-dua kaedah terbuka, dan penjanaan menolaknya: "Rotary Flow: lead/side tilt and shift both set; pick one". Tetapkan salah satu daripadanya kepada 0, atau pilih kaedah yang hendak dikekalkan.

**Mata alat.** Mata alat ball-nose, pengisar hujung rata atau mata alat bull-nose. Dua yang terakhir mengikut laluan flow bagi mata alat bebola: setiap titik dialihkan keluar di sepanjang paksi mata alat sehingga pemotong sebenar terletak pada bahagian. Pada muka rata, mata alat berdiri tegak dengan bahagian rata itu, seperti pose mata alat bebola, dan merentasinya dalam satu gerakan.

> Atur cara dengan pengisar hujung rata atau mata alat pengisar hujung berbucu jejari **belum boleh dipascaproses**. Semakan dapat mengesan pemotong sebenar yang termasuk ke dalam bahagian, tetapi ia tidak mengukur bahan yang ditinggalkan oleh pemotong itu, maka pascapemprosesan ditolak. Gunakan mata alat muncung bebola untuk bahagian yang anda mahu potong.

Dengan dua mata alat ini, operasi tersebut menolak perkara berikut dengan menyebut namanya:

- basi pemesinan yang ditinggalkan;
- kedalaman pemotongan (stepdown);
- lead laluan: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (gerakan masuk atau keluar laluan belum dibuktikan bagi mata alat rata atau bull-nose; tetapkan pass lead kepada none);
- sudut condong ke hadapan (lead) atau ke belakang (lag);
- anjakan sisi;
- gaya pautan **Spiral** dan **Spiral lap** (gunakan **Lift**).

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Jejari kelegaan | 25 di atas bahagian atas bahan kerja, dibaca sebagai jejari pusat bebola mengelilingi paksi; ia dipaparkan sebagai [silinder](#height-cylinders-of-the-rotary-kinds) |
| Ketinggian | Jejari tarik balik | dimatikan: gerakan penghubung pada jejari kelegaan |
| Laluan | Paksi putaran | mengikut mesin |
| Laluan | Jauhkan pemotongan daripada hujung mata alat | Off: bebola berdiri di atas paksi |
| Laluan | Basi pemesinan | 0: bebola bergerak di atas bahagian |
| Laluan | Kedalaman pemotongan (stepdown; jejarian) | Satu laluan: keseluruhan kedalaman dalam satu aras (lihat [Kedalaman pemotongan pada Rotary Flow](#stepdown-on-rotary-flow)) |
| Laluan | Bilangan laluan maksimum | Tiada had atas; dipaparkan setelah kedalaman pemotongan (stepdown) ditetapkan |
| Laluan | Jarak sisi antara larikan | Auto: mengikut hukum rabung; nilai yang dinyatakan ialah jarak antara laluan pada jejari paling luar jalur |
| Laluan | Gaya penghubung | Lift |
| Laluan | Majuan / condong sisi / condong maksimum (Tilt) | 0 / 0 / 90 |
| Laluan | Anjakan sisi (Shift) | 0 |
| Laluan | Ketinggian rabung | 0.05: had ketinggian rabung antara laluan |
| Lead in / Lead out | Gerakan masuk/keluar tangen | dimatikan: terjun jejarian ke setiap laluan dan angkatan jejarian keluar daripadanya; dihidupkan, jejari dalam mm (2 apabila diaktifkan) |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Basi pemesinan pada jenis putar berhujung bebola

**Stock to leave** pada tab Passes (mm, 0 secara lalai) meninggalkan bahan pada bahagian untuk laluan kemudian. Ia sama pada Rotary Flow, Rotary Guided dan Rotary Parallel. Pusat bebola berada lebih jauh daripada bahagian sebanyak nilai itu, di sepanjang normal permukaan: operasi merancang bebola berjejari `r + stock to leave` pada bahagian. Henti hujung curam, henti hujung nipis dan pengawal sapuan bebola dikira untuk bebola yang lebih besar itu, maka setiap gerakan mengekalkan basi pemesinan. Atur cara NC masih menyatakan hujung bebola sebenar.

- Gunakannya untuk larikan kasar atau separa kemasan dengan bebola besar, kemudian lakukan larikan kemasan akhir dengan jenis yang sama dan bebola yang lebih kecil pada 0.
- Verify menilai atur cara terhadap bahagian yang diperbesar sebanyak basi pemesinan. Basi pemesinan tidak dilaporkan sebagai baki bahan. Bebola yang masuk ke dalam basi pemesinan ialah pemotongan yang termasuk ke dalam bahagian. Ketinggian rabung antara laluan diukur untuk bebola sebenar pada permukaan yang diperbesar, maka rabung itu ialah rabung yang ditinggalkan oleh bebola sebenar.
- Had jarak sisi antara laluan ialah had bebola sebenar. Jarak sisi yang terlalu besar untuk bebola sebenar pada 0 juga ditolak apabila terdapat basi pemesinan.
- 0 memberikan atur cara yang sama seperti sebelum ini, dan fail projek tidak menulis kunci tersebut.
- Nilai negatif ditolak apabila anda menerapkannya atau membuka fail. Nilai yang begitu besar sehingga bebola yang diperbesar tidak mempunyai saiz terhingga ditolak apabila anda menjana.
- Notes memberikan nilai basi pemesinan.
- Jejari kelegaan dan jejari tarik balik ialah jejari pusat bebola, maka ia tidak berubah. Pada Rotary Parallel, ia ialah jejari hujung: pergerakan pantas dan gerakan penghubung kemudiannya berada lebih jauh ke luar sebanyak basi pemesinan.
- Pada Rotary Parallel, jalur jejarian yang dinyatakan mengehadkan pemotongan: laluan kekal di antara Top R dan Bottom R yang dinyatakan bersama basi pemesinan. Jika sesuatu laluan tidak dapat kekal dalam jalur itu, operasi ditolak dan gerakan tersebut dinamakan. Pada Rotary Guided, jalur itu dinyatakan dalam jejari pusat bebola, maka basi pemesinan tidak mengubahnya.
- Operasi seterusnya dinilai terhadap bahan kerja yang diisytiharkan, bukan bahan kerja yang ditinggalkan oleh laluan berbasi pemesinan. Ini selamat, tetapi operasi seterusnya boleh melaporkan gerakan penghubung atau pemegang alat di dalam bahan kerja yang sebenarnya sudah dibuang.

<a id="stepdown-on-rotary-flow"></a>

### Kedalaman pemotongan pada Rotary Flow

**Stepdown (radial)** pada tab Passes (mm, kosong secara lalai) melakukan larikan kasar pada jalur secara beraras dengan corak aliran yang sama seperti larikan kemasan akhirnya. Setiap aras ialah corak kemasan akhir, yang dikekalkan di luar sebuah silinder mengelilingi paksi putaran:

- Silinder aras pertama berada satu kedalaman pemotongan (stepdown) ke dalam daripada jejari luar bahan kerja persediaan. Setiap aras selepasnya berada satu kedalaman pemotongan lebih ke dalam. Aras terakhir ialah corak kemasan akhir itu sendiri, pada **Stock to leave** operasi itu sendiri (atau pada bahagian apabila nilainya 0).
- Di tempat bahagian terletak di dalam silinder sesuatu aras, aras itu bergerak di atas silinder. Di tempat bahagian terkeluar daripadanya, aras itu bergerak di atas bahagian. Oleh itu, pada setiap stesen, tiada aras memotong lebih daripada satu kedalaman pemotongan (stepdown) di bawah aras di atasnya, diukur secara jejarian. Ini benar dalam alur yang terlalu sempit untuk aras atas dan juga pada diameter terbuka.
- Setiap aras disemak terhadap bahagian yang diperbesar sebanyak basi pemesinan, mengikut hukum yang sama seperti Stock to leave. Verify membuang bahan kerja gerakan demi gerakan, maka batang dan pemegang alat bagi setiap aras disemak terhadap bahan kerja yang ditinggalkan oleh aras sebelumnya.
- **Gerakan di udara dilangkau.** Gerakan yang keseluruhan mata alatnya kekal di luar bahan kerja tidak disuap. Gerakan yang pemotongannya sudah dilakukan oleh aras di atas juga tidak disuap semula. Dengan gaya penghubung **Lift**, laluan dipotong dalam rentang yang benar-benar memotong. Di antara dua rentang, mata alat ditarik balik ke silinder penghubung, mengindeks dan terjun, seperti di antara dua laluan. Aras yang tidak memotong apa-apa digugurkan.
  - Bahan kerja dibaca mengelilingi paksi, kedudukan demi kedudukan: bar bertingkat, atau bar yang mempunyai lurah atau permukaan rata yang ditinggalkan oleh larikan kasar terdahulu, dibaca mengikut bentuknya sendiri, bukan sebagai silinder yang mengelilinginya. Setiap faset jejaring bahan kerja dikira pada bucu paling luarnya, kerana jejaring bar bulat ialah poligon perentas dan bar sebenar berada pada bucu tersebut. Oleh itu, permukaan rata pada bahan kerja mentah berbentuk kotak atau heksagon dikira pada bucunya merentasi lebarnya sendiri.
  - Ujian ini membaca keseluruhan mata alat sepanjang gerakan: bebola, seruling, batang dan pemegang alat (seperti yang dinyatakan dalam pustaka data mata alat; tiada apa-apa di atas pemegang alat). Dengan sudut majuan (lead) atau kecondongan sisi, mata alat condong menjauhi arah jejarian, dan gerakan melepasi tingkat rendah masih boleh memasukkan seruling atau batang ke dalam tingkat tinggi di sebelahnya. Gerakan seperti itu dikenakan pemotongan.
  - Tanpa sudut majuan dan tanpa kecondongan sisi, sesuatu gerakan dikira sebagai gerakan aras di atas itu sendiri apabila kedua-dua pusat bebolanya berada di luar silinder aras tersebut. Dengan sudut majuan atau kecondongan sisi, pose bergantung pada arah pergerakan, jadi sesuatu gerakan dikira sebagai gerakan aras di atas itu sendiri hanya apabila aras di atas telah membuat gerakan yang sama benar: hujung mata alat yang sama dan pose mata alat yang sama.
  - Jejaring bahan kerja mestilah tertutup. Jika tidak, kedalaman pemotongan (stepdown) membaca silinder di sekelilingnya, dan Notes menyatakannya.
  - Apa yang telah dibuang oleh operasi pengisaran terdahulu dalam persediaan yang sama turut dikira ruang kosong: larikan kasar berindeks (3+2), larikan kasar putar atau larikan kasar 3 paksi, dengan pengisar hujung pejal, pengisar hujung rata dengan bucu berjejari atau pengisar hujung dengan muncung separuh sfera. Notes menyatakan bilangan operasi yang dibaca. Hanya kawasan yang pasti dipotong oleh mata alat tersebut dikira, dengan sempadan kawasan itu diambil beberapa perseratus milimeter ke sebelah dalam laluan alatnya. Jika ragu-ragu, gerakan itu dikenakan pemotongan.
  - Mata alat dibaca melalui nombornya (diameter, jejari selekoh, panjang bahagian pemotong), bukan melalui bentuk pemotong yang dilukis.
  - Kitaran lubang, kerja larik, pemotong boleh indeks, operasi yang dinyahaktifkan (suppressed), ahli folder corak dan laluan alat dengan pampasan pada pengawal tidak dibaca. Operasi yang belum dijana juga tidak dibaca. Kedalaman pemotongan (stepdown) dalam folder corak tidak membaca sebarang operasi terdahulu.
  - Tiada apa-apa dibaca apabila atur cara membenarkan pengawal melicinkan atau mengadun laluan: **Smoothing** dihidupkan dalam pilihan pascapemproses bagi persediaan aktif atau bagi persediaan kedalaman pemotongan (stepdown) itu sendiri (walau apa pun jenis operasi terdahulu); Fanuc dengan kawalan kontur AI; LinuxCNC dengan kawalan laluan G64 P (lalainya); Tormach PathPilot, Mach3, Mach4 dan TinyG, yang pengepalanya sentiasa menulis G64; fail skrip pascapemproses, atau pascapemproses yang tidak dinamakan di sini, atau salinan yang disunting daripada pascapemproses yang disertakan. Gunakan LinuxCNC dengan kawalan laluan G61, atau pascapemproses yang tidak menulis sebarang perkataan pengadunan, supaya kedalaman pemotongan membaca pemotongan terdahulu.
  - Pascapemproses atau pilihan pascapemproses yang dipilih hanya semasa anda menjalankan pascapemprosesan (`cam.post` dalam skrip, atau `--cps` dan `--post-option` pada baris perintah) diperiksa pada masa itu. Jika ia mengadun laluan dan kedalaman pemotongan (stepdown) telah membaca pemotongan terdahulu, pascapemprosesan ditolak dan kedalaman pemotongan itu dinamakan. Pilih pascapemproses tersebut dan pilihan tersebut untuk persediaan itu dan jana semula kedalaman pemotongan: ia kemudian memotong ruang kosong tersebut.
  - Tiada pemotongan yang dibuat sebelum kuar yang menetapkan ofset titik sifar bahan kerja dibaca: kuar itu mengalihkan rangka koordinat. Kuar yang dinyahaktifkan (suppressed) tidak dipascaproses dan tidak mengalihkan apa-apa.
  - Ofset panjang dan haus mata alat, serta pelicinan yang digunakan oleh pengawal mengikut tetapannya sendiri, dianggap sebagaimana yang ditetapkan oleh operator, sama seperti bagi setiap operasi lain. Pada pengawal yang melicinkan secara lalai (contohnya Haas dengan G187 dihidupkan secara lalai, atau Fanuc yang kawalan kontur AI-nya ditetapkan oleh parameter), matikan pelicinan itu, atau jangan gunakan kedalaman pemotongan (stepdown) selepas operasi terdahulu.
  - Ruang kosong yang lebih dalam daripada yang dapat dicapai oleh seruling bebola tidak dilangkau.
  - Apabila operasi terdahulu berubah, berpindah dalam atur cara atau dinyahaktifkan (suppressed), atau apabila pascapemproses, pilihannya atau **Smoothing** berubah, kedalaman pemotongan (stepdown) menjadi lapuk: jana semula.
  - Jika operasi terdahulu tidak meninggalkan apa-apa untuk pemotongan, kedalaman pemotongan (stepdown) dirancang seolah-olah operasi itu tidak memotong apa-apa, dan Notes menyatakannya.
- Silinder gerakan penghubung dan silinder kelegaan dinaikkan, jika perlu, supaya bebola tidak menyentuh bahan kerja. Notes menyatakan apabila ia dinaikkan.
- **Max passes** mengehadkan bilangan aras. Bahan kerja yang memerlukan lebih banyak aras ditolak, dan pemotongan tidak sekali-kali dibuat dengan aras yang lebih sedikit. Ia hanya boleh ditetapkan bersama kedalaman pemotongan (stepdown): menukar kedalaman pemotongan kembali kepada satu larikan akan mengosongkannya.
- Notes memberikan kedalaman pemotongan (stepdown), aras dan silindernya, gerakan yang dilangkau pada setiap aras, dan sebarang aras yang digugurkan.
- Jika dibiarkan kosong, atur cara yang sama seperti sebelumnya dihasilkan, dan fail projek tidak menulis kekunci tersebut. Melalui MCP, tetapkan `stepdown` dan `max_passes` dalam `params` bagi `add_operation` atau `edit_operation`.
- **Dengan gaya gerakan penghubung pilin**, setiap aras ialah keseluruhan pilin, ditahan di luar silinder aras tersebut, dan mata alat tidak diangkat di dalam sesuatu aras. Aras terakhir ialah pilin kemasan itu sendiri. Antara dua aras, mata alat keluar ke silinder kelegaan, mengindeks dan terjun pada kadar suapan terjun.
  - Ruang kosong dilangkau hanya sebelum pemotongan pertama sesuatu aras dan selepas pemotongan terakhirnya. Di antara kedua-duanya, mata alat kekal di bawah pada kadar suapan pemotongan, juga di tempat yang telah disiapkan oleh aras di atas. Notes memberikan bilangan gerakan setiap aras, dan jumlah milimeternya, yang bergerak pada kadar suapan tanpa sebarang bahan kerja yang tinggal.
  - **Lift** melangkau ruang kosong itu, tetapi ia menarik balik dan terjun pada setiap sela. Pada bar bulat dalam bahan mentah (blank) yang bulat, hanya sedikit atau tiada apa-apa untuk dilangkau, dan pilin ialah atur cara yang lebih pendek. Pada bentuk bujur atau permukaan rata dalam bahan mentah yang bulat, aras yang dalam memotong hanya sebahagian daripada setiap pusingan, dan pilin bergerak pada kadar suapan mengelilingi bahagian selebihnya.
  - Setiap aras memusingkan paksi putar dalam arah yang sama, jadi sudut paksi terus bertambah dari aras ke aras.
  - Apabila pilin menjunam secara jejarian menuruni dinding, seperti ke dalam lurah gelang, setiap aras menjunam lebih dalam daripada aras di atasnya pada tempat yang sama, dan bebola yang lebih dalam menyapu sudut yang lebih lebar. Di situ sisi bebola mungkin bertemu bahan kerja yang lebih daripada satu kedalaman pemotongan (stepdown), dalam jalur nipis di sepanjang dinding, dan terasnya pula mungkin bertemu bahan kerja yang melebihi satu kedalaman pemotongan sedikit sahaja. Pada potongan lurah 3 mm dengan bebola 2.5 mm pada kedalaman pemotongan 1 mm, kami mengukur sehingga 1.06 mm pada teras dan 2.56 mm pada sisi dengan **Spiral**, serta 1.13 mm dan 2.68 mm dengan **Spiral lap**. Setiap aras yang menjunam memberikan amaran: operasi memaparkan **Review**, halamannya dan senarai Issues menamakan aras tersebut, dan pascapemprosesan tidak ditahan. Amaran itu membaca laluan mata alat pemotong sahaja, bukan bahan kerja di sebelah junaman, jadi ia bersifat berhati-hati: ia boleh menamakan aras yang sisinya kekal dalam lingkungan satu kedalaman pemotongan. Gunakan **Lift** apabila beban itu penting: larikannya tidak menjunam.
- Kedalaman pemotongan (stepdown) memerlukan bahan kerja persediaan. Kedalaman pemotongan yang tidak melebihi 0, nilai Max passes di bawah 1, atau Max passes tanpa kedalaman pemotongan akan ditolak apabila anda menggunakannya atau membuka fail.

**Had kedalaman pemotongan (stepdown).**

- Aras membuat pemotongan pada jalur sahaja. Bahan kerja di sebelah jalur yang tidak melilit seluruh bahagian kekal pada ketinggian penuh. Batang atau pemegang alat pada aras yang dalam boleh bertemu dinding tersebut. Verify kemudian melaporkan hentaman batang atau pemegang alat dan menyekat pascapemprosesan. Gunakan jalur yang meliputi bahan kerja, seruling yang lebih panjang, atau buat larikan kasar pada selebihnya dahulu.
- Kedalaman pemotongan (stepdown) mengehadkan kedalaman jejarian setiap aras. Pada dinding yang mencerun merentasi larikan, bebola juga membuat pemotongan ke sisi, seperti pada mana-mana larikan kemasan akhir. Beban pemotongan tidak diperiksa.
- Sudut majuan atau kecondongan sisi yang tidak dapat dibuktikan oleh larikan kemasan akhir akan ditolak pada setiap aras, dengan namanya disebut.

**Gaya gerakan penghubung.** **Lift**, iaitu lalai, menarik balik setiap larikan ke silinder gerakan penghubung dan beralih ke sisi. **Spiral** mengekalkan mata alat dalam pemotongan. Pada jalur penuh, apabila kedua-dua tepi ialah gelung tertutup yang bertemu dalam lingkungan jarak sisi antara laluan (stepover), jalur itu menjadi satu pilin berterusan: ia masuk pada tepi pertama, berpusing satu arah sahaja, mara satu jarak sisi pada setiap pusingan, dan keluar pada tepi kedua. Tiada kelim, tiada gerakan penghubung dan tiada lilitan mengikut jalan yang jauh, jadi tiada jalur nipis yang tertinggal tanpa dipotong pada kelim. Pada pasangan tepi terbuka, **Spiral** menanjak merentasi permukaan jalur sebanyak satu jarak sisi pada setiap pusingan; di tempat permukaan tidak dapat membuktikan lintasan itu selamat, lompatan **Lift** digunakan di situ. **Spiral lap** mengekalkan corak pusingan dan tanjakan itu, juga pada jalur penuh. Apabila jalur berpusing pada paksi C yang jarak geraknya terhad, kedua-dua gaya pilin ditolak dengan disebut namanya: kedua-duanya tidak mempunyai gerakan penghubung tarik balik untuk membuka lilitan paksi C. Gunakan **Lift** dalam keadaan itu, atau mesin yang paksi C-nya berpusing tanpa had.

**Tangential lead.** Tab Lead in / Lead out mempunyai gerakan masuk dan keluar yang sama seperti Rotary Guided. Apabila gerakan ini dihidupkan, mata alat tidak lagi terjun terus ke bawah ke permulaan setiap laluan, atau terangkat terus dari hujungnya, di tempat kesan itu akan kekal pada jalur yang telah siap. Mata alat masuk mengikut separuh bulatan dengan jejari yang dinyatakan, yang bertemu laluan sambil bergerak searah dengannya, dan keluar mengikut separuh bulatan cerminannya. Bulatan itu terletak dalam satah laluan dan garis jejarian dari paksi, dan mata alat mengekalkan posturnya sepanjang gerakan itu: paksi putar tidak berputar semasa gerakan masuk atau keluar. Dengan sudut condong ke depan atau ke belakang, atau anjakan sisi, gerakan masuk dan keluar turut mengekalkan postur tersebut. Gerakan masuk atau keluar digunakan di mana-mana mata alat terangkat: ke atas laluan pertama, antara laluan dengan gerakan penghubung **Lift**, antara jalur, dan keluar dari laluan terakhir. Gerakan penghubung **Spiral** yang kekal dalam pemotongan tidak mempunyai gerakan masuk atau keluar: pilin itu mendapat satu gerakan masuk ke atasnya dan satu gerakan keluar daripadanya. Di tempat gerakan penghubung **Spiral** beralih kepada lompatan **Lift**, lompatan itu mendapat gerakan masuk dan keluar. Setiap gerakan masuk atau keluar diperiksa sebelum ditulis, seperti pada Rotary Guided: ia mesti kekal di bawah jejari tarik balik (atau jejari kelegaan), dan tiada bahagian mata alat - bebola, seruling, batang dan pemegang alat, masing-masing pada diameternya sendiri dan dengan hujung ratanya sendiri - boleh menyentuh bahagian di mana-mana sepanjang gerakan terjun atau angkat, separuh bulatan, atau putaran mata alat yang condong di ruang kosong. Gerakan masuk dan keluar diperiksa terhadap model, bukan terhadap bahan kerja. Gerakan masuk atau keluar yang gagal akan ditinggalkan: laluan itu mengekalkan gerakan terjun atau angkatnya, dan nota menamakan laluan itu (laluan 3 pada jalur 1) serta sebabnya. Nota terakhir mengira gerakan masuk dan keluar yang ditulis. Jejari yang tidak melebihi 0 ditolak dengan mesej yang menamakannya. Gerakan masuk dan keluar ini belum boleh digabungkan dengan **Stepdown** atau **Stock to leave** melebihi 0: setiap satu ditolak dengan mesej yang menamakannya ("the tangential lead is not proved on a stepdown level" (gerakan masuk tangen belum dibuktikan pada aras kedalaman pemotongan), "... with a stock to leave"), kerana gerakan masuk atau keluar bagi sesuatu aras belum diperiksa terhadap bahan kerja yang ditinggalkan oleh aras di atasnya, dan gerakan masuk atau keluar dengan basi pemesinan belum dibuktikan dari hujung ke hujung melalui operasi tersebut. Matikan gerakan masuk dan keluar bagi laluan tersebut.

**Penolakan yang lazim:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (perlu sekurang-kurangnya satu rantaian panduan yang dipilih); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (pilih rantaian panduan mengikut urutan jalur di sepanjang permukaan); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (naikkan ketinggian kelegaan, yang dibaca sebagai jejari pusat bebola mengelilingi paksi yang dinyatakan); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (memerlukan mata alat ball-nose, pengisar hujung rata atau bull-nose); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (belum dibuktikan bagi mata alat rata atau bull-nose); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (mata alat rata atau bull-nose pada bahagian yang berputar mengelilingi Y, apabila pusingan mata alat akan membuatkan `B` berbalik melalui 180 darjah); "Rotary Flow: a stepdown needs the setup's stock ..." (kedalaman pemotongan memerlukan bahan kerja persediaan); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Kes contoh**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Pandangan laluan yang merentasi panjang bar yang dilarik, setiap satu dibengkokkan seperti tepi panduan yang dipilih untuk mengemudinya.](../../../operation-paths.svg#RotaryGuided)

**Untuk:** kemasan akhir bahagian berpintal atau berlurah pada paksi putar 4 paksi yang berterusan, seperti bahan mentah untuk gerudi pintal (twist drill blank), bar berpintal atau skru yang majuannya berubah, dengan laluan yang merentasi panjang bahagian. Setiap laluan mengikut pintalan panduan yang dipilih, jadi mata alat membuat pemotongan di sepanjang lurah, bukan melintanginya. Pilihnya apabila laluan lurus Rotary Parallel melintasi pintalan pada sudut yang tidak sesuai, atau apabila arah pintalan bertukar di sepanjang bahagian.

**Pilihan:** satu atau lebih rantaian tepi pada tab Geometry: panduan. Panduan ialah tepi yang menjulur di sepanjang bahagian, sehala di sepanjang paksi, mengikut arah pergerakan laluan: tepi seruling, garis lipatan atau kelim di sepanjang bar. Jangan pilih gelung hujung atau bibir yang mengelilingi bahagian. Rotary Flow mengambil tepi sebegitu sebagai sisi jalurnya, tetapi panduan tidak boleh berupa tepi sebegitu: ia berpatah balik di sepanjang paksi, dan Rotary Guided menolaknya dengan mesej yang menamakannya. Baris pertama kumpulan Selection pada tab Geometry menyatakan hal ini, dan petua apungnya memberikan peraturan penuh.

Rantaian yang berkongsi hujung bergabung menjadi satu panduan, dan tab Geometry menamakannya **Guide 1**, **Guide 2**, dan seterusnya: Ctrl+klik (Cmd+klik pada macOS) menambah cebisan kelim yang berikutnya. Muka atau titik ditolak. Kelim tangen pada model STEP (tempat filet bertemu dinding) hanya boleh dipilih apabila model mempunyai jadual muka B-rep. Jika kelim tidak menyala, import model itu semula.

**Panduan mengemudi; ia tidak menyempadani.** Tidak seperti Rotary Flow, panduan tidak menandakan tepi kawasan. Laluan meliputi seluruh bahagian, mengelilinginya sepenuhnya dan dari hujung ke hujung di sepanjang paksi. Di antara dua panduan, pintalan setiap laluan beralih secara beransur dari satu panduan ke panduan berikutnya. Untuk memesin sebahagian panjang sahaja, nyatakan **Axial window**.

- Setiap laluan bergerak sehala di sepanjang paksi dan membuat pemotongan secara mengisar bawah (atau mengisar ke atas) dengan cara yang sama. Di antara laluan, mata alat terangkat ke jejari tarik balik (atau jejari kelegaan) dan kembali ke sisi permulaan.
- Di tempat arah pintalan bertukar, laluan mengikutinya dan paksi A berbalik arah di situ; nota menyatakan di stesen mana.
- Panduan yang berpatah balik di sepanjang paksi (contohnya gelung hujung) ditolak dengan mesej yang menamakannya: laluan tidak dapat mengikutinya dari hujung ke hujung. Panduan yang lebih pendek daripada satu diameter bebola di sepanjang paksi (bibir hujung yang berserenjang dengan paksi tidak merentasi sebarang jarak di sepanjangnya) juga ditolak. Kedua-dua penolakan menyatakan apa yang perlu dipilih sebagai ganti.

**Rotation axis.** Sama seperti Rotary Flow: paksi yang dinyatakan oleh operasi itu sendiri, jika tiada, paksi putar mesin melalui ofset titik sifar bahan kerja, jika tiada, paksi yang dipadankan dengan model. **Lateral shift** memerlukan paksi yang dinyatakan.

**Keep the cut off the tool's tip.** Baris yang sama seperti pada [Rotary Flow](#rotary-flow), dengan **Tilt the tool** dikekalkan mati: jenis ini belum mempunyai kecondongan mata alat, dan condong ke depan atau condong sisi yang dinyatakan oleh projek ditolak semasa penjanaan (pilihan itu kemudiannya terbaca Tilt, dengan barisnya terbuka supaya boleh ditetapkan kepada 0). **Shift the tool** membuka **Lateral shift**.

**Do not touch.** Pada tab Geometry, di bawah **Boundary**, pilih **Pick protected**, pilih muka atau rantaian tepi yang mesti dijauhi oleh mata alat (muka yang telah siap, muka datum, hujung yang dipegang), pilih **Done**, tetapkan **Clearance** dan tekan **Apply**. Laluan yang akan membawa bebola, seruling atau batang lebih dekat kepada item dilindungi berbanding kelegaan akan berhenti sebelum item itu, terangkat ke jejari tarik balik, dan bermula semula selepasnya. Nota menamakan setiap item dilindungi dan berapa banyak rentang laluan yang berhenti padanya. Gerakan penghubung melepasi item itu juga diperiksa: jika jejari tarik balik terlalu rendah sehingga gerakan angkat, gerakan melintang atau gerakan terjun menghampiri lebih dekat daripada kelegaan, operasi ditolak dengan "raise the retract"; naikkan **Retract** (dan **Clearance**) atau kurangkan kelegaan. Setiap gerakan kemudiannya diperiksa terhadap item dilindungi dengan seluruh mata alat, termasuk pemegang alat; gerakan yang masih terlalu dekat ditolak dengan mesej yang menamakannya dan tidak boleh dipascaproses. Paksi putaran dan panduan masih membaca seluruh model. Dengan **Stock to leave**, mata alat kekal sejauh kelegaan ditambah basi pemesinan daripada item dilindungi, seperti pada jenis yang lain. Rotary Parallel berfungsi dengan cara yang sama.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Jejari kelegaan | 25 di atas bahagian atas bahan kerja, dibaca sebagai jejari pusat bebola mengelilingi paksi; ia dipaparkan sebagai [silinder](#height-cylinders-of-the-rotary-kinds) |
| Ketinggian | Jejari tarik balik | dimatikan: gerakan penghubung pada jejari kelegaan |
| Laluan | Paksi putaran | mengikut mesin |
| Laluan | Jauhkan pemotongan daripada hujung mata alat | Mati; Shift the tool membuka **Lateral shift** (0). Tilt the tool tidak boleh dipilih: belum ada kecondongan mata alat pada jenis ini |
| Laluan | Basi pemesinan | 0: bebola bergerak di atas permukaan bahagian (seperti pada [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Laluan | Kedalaman pemotongan (stepdown; jejarian) | Satu laluan: seluruh kedalaman dalam satu aras (lihat [Kedalaman pemotongan pada Rotary Guided](#stepdown-on-rotary-guided)) |
| Laluan | Bilangan laluan maksimum | Tiada had atas; dipaparkan setelah kedalaman pemotongan (stepdown) ditetapkan |
| Laluan | Jarak sisi antara larikan | Auto: mengikut hukum rabung; nilai yang dinyatakan ialah jarak terbesar antara pusat bebola laluan bersebelahan, di setiap stesen (laluan dijarakkan secara tidak sekata) |
| Laluan | Ketinggian rabung | 0.05: had ketinggian rabung antara laluan |
| Laluan | Axial window | mati: seluruh bahagian di sepanjang paksi; dari dan hingga dalam mm di sepanjang paksi dari titik asal ofset titik sifar bahan kerja |
| Lead in / Lead out | Gerakan masuk/keluar tangen | dimatikan: terjun jejarian ke setiap laluan dan angkatan jejarian keluar daripadanya; dihidupkan, jejari dalam mm (2 apabila diaktifkan) |
| Kadar suapan | Kadar suapan / kadar suapan terjun / pengisaran potong daki | 1200 / 300 / hidup |

**Mata alat.** Mata alat ball-nose, pengisar hujung rata atau mata alat bull-nose. Pengisar hujung rata dan bull nose mengikut laluan bebola, dengan setiap titik dialihkan ke luar di sepanjang garis jejariannya sehingga pemotong sebenar (muka ratanya, bibirnya atau bucunya) terletak pada bahagian. Setiap gerakan antara dua titik sedemikian diperiksa dengan pemotong sebenar, dan gerakan itu dibahagikan kepada cebisan yang lebih pendek jika perlu. Di tempat laluan melintasi permukaan rata dengan paksi putar ditahan, cebisan pada satu garisan digabungkan semula, jadi laluan itu kekal sebagai satu gerakan panjang. Mata alat bull-nose yang panjang bahagian pemotongnya lebih pendek daripada jejari selekohnya ditolak dengan mesej yang menamakannya: pemeriksaan tidak dapat membaca bucu mata alat sedemikian pada laluan yang berputar.

> Atur cara dengan pengisar hujung rata atau mata alat pengisar hujung berbucu jejari **belum boleh dipascaproses**. Semakan dapat mengesan pemotong sebenar yang termasuk ke dalam bahagian, tetapi ia tidak mengukur bahan yang ditinggalkan oleh pemotong itu, maka pascapemprosesan ditolak. Gunakan mata alat muncung bebola untuk bahagian yang anda mahu potong.

Dengan pengisar hujung rata atau mata alat pengisar hujung rata berbucu jejari, operasi ini menolak perkara berikut dengan menyebut namanya:

- anjakan sisi;
- basi pemesinan yang ditinggalkan;
- kedalaman pemotongan (stepdown) atau bilangan larikan maksimum;
- gerakan masuk dan keluar tangen;
- item **Do not touch**;
- bahan kerja yang berterusan melepasi satu hujung model, kecuali jika tingkap paksi berhenti sekurang-kurangnya sejauh diameter mata alat campur toleransi sebelum hujung itu;
- sudut majuan atau sudut condong sisi (ditolak untuk setiap mata alat pada jenis ini).

Mata alat berdiri pada garis jejarian dari paksi. Condong majuan dan condong sisi belum tersedia pada jenis ini; projek yang menyatakannya ditolak dengan mesej yang menyebut namanya, dan tab Passes kemudian memaparkan kedua-dua sudut itu supaya anda boleh menetapkannya kepada 0.

**Tangential lead.** Apabila gerakan masuk dan keluar ini dihidupkan, mata alat tidak lagi terjun terus ke bawah pada permulaan setiap larikan, atau terangkat terus di hujungnya, di tempat kesan tersebut akan kekal pada permukaan siap. Mata alat masuk melalui separuh bulatan dengan jejari yang dinyatakan, yang bertemu larikan sambil bergerak mengikutnya, dan keluar melalui separuh bulatan cerminannya. Bulatan itu terletak dalam satah larikan dan garis jejarian dari paksi, jadi ia naik menjauhi bahagian seperti terjunan, dan mata alat mengekalkan posenya sepanjang bulatan itu: paksi putar tidak berpusing semasa gerakan masuk atau keluar. Gerakan masuk atau keluar digunakan di mana-mana mata alat terangkat: masuk ke larikan pertama, antara larikan, di tempat celah udara membelah larikan, dan keluar daripada larikan terakhir. Setiap gerakan masuk atau keluar diperiksa sebelum ditulis: ia mesti kekal di bawah jejari tarik balik (atau jejari kelegaan), dan tiada bahagian mata alat - bebola, bahagian pemotong (flute), batang dan pemegang alat, setiap satu pada diameternya sendiri dan dengan hujung ratanya sendiri, diperbesar pada setiap sisi sebanyak apa-apa basi pemesinan (termasuk hujung ratanya) - boleh menyentuh bahagian di mana-mana sepanjang terjunan atau angkatan, separuh bulatan, atau pusingan mata alat yang condong di ruang kosong. Gerakan masuk dan keluar diperiksa terhadap model, bukan bahan kerja: gerakan masuk ke dalam celah yang masih berisi bahan kerja akan bergerak menembusinya pada kadar suapan, seperti yang dilakukan oleh terjunan. Gerakan masuk atau keluar yang gagal ditinggalkan: larikan itu mengekalkan terjunan atau angkatannya, dan nota menamakan larikan serta sebabnya. Nota terakhir mengira gerakan masuk dan keluar yang ditulis. Jejari yang tidak melebihi 0 ditolak dengan mesej yang menyebut namanya.

<a id="stepdown-on-rotary-guided"></a>

### Kedalaman pemotongan pada Rotary Guided

**Stepdown (radial)** pada tab Passes (mm, kosong secara lalai) melakukan larikan kasar pada bahagian itu secara beraras-aras dengan larikan berpandu yang sama seperti yang membuat kemasannya. Aras-aras itu mengikut hukum [Kedalaman pemotongan pada Rotary Flow](#stepdown-on-rotary-flow):

- Aras pertama mengekalkan larikan di luar silinder yang berada satu kedalaman pemotongan (stepdown) di sebelah dalam jejari luar bahan kerja persediaan; setiap aras selepasnya mengekalkan larikan satu kedalaman pemotongan lebih ke dalam. Aras terakhir ialah larikan kemasan akhir itu sendiri, pada **Stock to leave** milik operasi itu (atau pada bahagian apabila nilainya 0). Jadi tiada aras membuat pemotongan lebih daripada satu kedalaman pemotongan di bawah aras di atasnya, diukur secara jejarian.
- **Ruang kosong dilangkau.** Bahagian larikan yang berada di luar bahan kerja, atau yang sudah dikenakan pemotongan oleh aras di atas, tidak disuap. Setiap larikan dibuat pemotongan dalam rentang yang memotong bahan kerja. Antara dua rentang, mata alat ditarik balik mengikut garis jejarian ke silinder penghubung, mengindeks dan terjun mengikut garis jejarian seterusnya, seperti antara dua larikan. Aras yang tidak memotong apa-apa digugurkan, dan nota menyatakannya. Versi ini membaca bahan kerja sebagai silinder di sekeliling bahan kerja persediaan, bukan bahan kerja yang telah dibuang oleh operasi terdahulu.
- Setiap aras diperiksa terhadap bahagian yang diperbesar sebanyak basi pemesinan, dan seluruh atur cara diperiksa sekali lagi dengan bebola sebenar terhadap bahagian. Verify membuang bahan kerja gerakan demi gerakan, jadi batang dan pemegang alat bagi setiap aras diperiksa terhadap bahan kerja yang ditinggalkan oleh aras-aras sebelumnya.
- **Do not touch** berfungsi pada setiap aras sama seperti pada larikan kemasan akhir: setiap aras berhenti sebelum sampai ke item yang dilindungi dan bersambung selepasnya, dan setiap gerakan penghubung serta setiap sambungan antara aras diperiksa terhadap item tersebut. Aras yang tidak mempunyai apa-apa untuk pemotongan disebabkan item yang dilindungi akan digugurkan, dan nota menyatakannya.
- Silinder gerakan penghubung dan silinder kelegaan dinaikkan, jika perlu, supaya bebola tidak menyentuh bahan kerja. Notes menyatakan apabila ia dinaikkan.
- **Max passes** mengehadkan bilangan aras. Bahan kerja yang memerlukan lebih banyak aras ditolak, dan pemotongan tidak sekali-kali dibuat dengan aras yang lebih sedikit. Ia hanya boleh ditetapkan bersama kedalaman pemotongan (stepdown): menukar kedalaman pemotongan kembali kepada satu larikan akan mengosongkannya.
- Notes memberikan kedalaman pemotongan (stepdown), aras-aras dan silindernya, serta mana-mana aras yang digugurkan.
- Jika dibiarkan kosong, atur cara yang sama seperti sebelumnya dihasilkan, dan fail projek tidak menulis kekunci tersebut. Melalui MCP, tetapkan `stepdown` dan `max_passes` dalam `params` bagi `add_operation` atau `edit_operation`.
- Kedalaman pemotongan (stepdown) memerlukan bahan kerja persediaan dan bebola yang memotong di tengah: setiap rentang dimasuki dengan terjunan mengikut jejari, ke dalam bahan kerja yang ditinggalkan oleh aras di atas. **Lateral shift** berfungsi dengan kedalaman pemotongan; condong majuan dan condong sisi tetap ditolak pada jenis ini, dengan atau tanpa kedalaman pemotongan.
- Kedalaman pemotongan (stepdown) dengan **Tangential lead** dihidupkan ditolak dengan mesej yang menyebut namanya. Gerakan masuk/keluar (lead) diperiksa terhadap bahagian, bukan terhadap bahan kerja yang ditinggalkan oleh aras-aras di atas, dan lengkoknya melepasi permulaan rentang: di luar hujung bahagian, itu ialah bahan kerja yang belum dikenakan pemotongan oleh mana-mana aras. Matikan gerakan masuk/keluar (lead) itu untuk aras larikan kasar; larikan kemasan akhir tanpa kedalaman pemotongan boleh mengekalkannya. Kedalaman pemotongan yang tidak melebihi 0, Max passes di bawah 1, atau Max passes tanpa kedalaman pemotongan akan ditolak apabila anda menerapkannya atau membuka fail.

**Penolakan lazim:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Pada mesin dengan jarak gerakan paksi putar yang terhad, larikan yang berpusing melepasi jarak gerakan itu ditolak, dan pascapemprosesan disekat dengan mesej yang menyebut namanya.

## Larikan Kasar Berbilang Paksi

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Pandangan aras larikan kasar dengan paksi mata alat yang condong berhampiran dinding.](../../../operation-paths.svg#MultiAxisRough)

**Untuk:** larikan kasar aras demi aras milik 3D Pocket, gerakan demi gerakan, dengan pengumpar dicondongkan di tempat dinding atau bucu memerlukannya dan tegak di tempat permukaan dasar tidak memerlukannya. Pilih operasi ini berbanding 3D Pocket apabila batang atau pemegang alat akan terkena dinding yang dalam pada kedudukan tegak.

**Pilihan:** tiada; operasi ini melakukan larikan kasar di sekeliling seluruh model. Seperti [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) seluruh model, ia mengosongkan sehingga garis bentuk bahan kerja, termasuk bahan kerja yang jauh daripada siluet, dan melanjut merentasi mulut takuk terbuka tanpa meninggalkan rabung selebar jejari mata alat. Bahagian lain kekal dilindungi oleh pemeriksaan yang sama.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Laluan | Jarak sisi antara laluan / Basi pemesinan | 3 / 0 |
| Laluan | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Laluan | Sudut mendulu / condong sisi / condong maksimum | 0 / 0 / 90 |
| Laluan | Elakkan perlanggaran batang | mati |
| Laluan | Toleransi | 0.05 (had ralat pengesahan) |
| Lead in / Lead out | Kemasukan | Terjun |

Penolakannya sama seperti penolakan 3D Pocket, ditambah pemeriksaan kedudukan condong di atas.

<a id="multi-axis-deburr"></a>

## Penyahgerigisan Berbilang Paksi

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Keratan mata alat serong yang dicondongkan pada serongan tepi kecil (edge break), dengan satu sisi pada satah serong.](../../../operation-paths.svg#MultiAxisDeburr)

**Untuk:** serongan tepi kecil (edge break) [Penyahgerigisan](@/guide/operations/operations-3d.md#deburr) dengan paksi mata alat dicondongkan pada setiap serongan tepi. Satu sisi kon terletak pada satah serong, jadi tepi yang tidak dapat dicapai oleh kon tegak memperoleh serongan tepi yang sama.

**Pilihan:** tiada; seperti operasi Penyahgerigisan, ia mencari tepi terdedah pada model, dengan penapis tepi dan saiz serongan tepi (edge break) yang sama. Bahan kerja mestilah model sumber itu sendiri. Persediaan boleh mengandungi bahagian lain. Setiap gerakan diperiksa terhadap bahagian tersebut pada condongnya sendiri, dan juga semasa condong itu berubah. Mata alat tidak mengelak daripada bahagian lain: laluan alat yang memasuki bahagian lain tetap dihasilkan, tetapi Verify menandakannya dan pascapemproses menolaknya. Pemeriksaan yang sama dijalankan sekali lagi pada pascapemproses, jadi bahagian yang anda tambah atau alihkan kemudian turut dikesan.

Gelung tepi tertutup yang membelok ke sebelah mata alat, seperti mulut tingkap atau bibir poket, dipotong mengelilinginya sepenuhnya dalam satu pemotongan tanpa putus. Di setiap bucu, mata alat membelok di tempat garis laluan hujung mata alat bagi kedua-dua tepi bertemu (miter), bukan di verteks, supaya bucu itu dan kedua-dua hujung setiap tepi lurus mendapat serongan tepi (edge break) tersebut.

**Mata alat:** pemotong kisar serong (chamfer mill). Jenis mata alat lain ditolak ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (Nyahgerigis Berbilang Paksi meletakkan rusuk kon pada serongan tepi - ia memerlukan pemotong kisar serong, ...).

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Lebar serongan tepi (edge break) | 0.5 |
| Geometri | Sudut tepi minimum | 40 |
| Geometri | Tepi tidak terjangkau | Langkau dengan nota (atau Tolak) |
| Laluan | Mod paksi | Condong 5 paksi (atau putar 4 paksi, A mengelilingi X) |
| Laluan | Majuan / susulan / condong maksimum | 0 / 0 / 30 |
| Laluan | Pelindung batang dan pemegang alat | Sentiasa hidup |

Had condong, majuan dan susulan masing-masing dihadkan kepada 0 hingga 85 darjah, dan 0 dibenarkan. Nilai di luar julat ditolak dengan menyatakan nama medan, julat dan nilai, contohnya "max_tilt_deg must be from 0 to 85 degrees (got 86)". Kecondongan bersih, iaitu beza antara majuan dan susulan, yang melebihi had condong ditolak dengan menyatakan ketiga-tiga nilai itu. `list_operation_types` MCP menyatakan julat bagi ketiga-tiga medan tersebut.

**Jangkauan.** Di sini, condong maksimum diukur daripada orientasi semula jadi tepi, dan majuan tolak susulan mesti kekal di dalam had itu. Tepi yang tiada orientasi bebas halangan dalam condong maksimum adalah di luar jangkauan: **Skip with note** membiarkannya dan membuat serongan kecil (edge break) pada tepi yang lain, **Refuse** menghentikan operasi. Kon, batang dan pemegang alat diperiksa terhadap bahagian pada setiap orientasi. Apabila ada tepi yang terdedah tetapi tiada orientasi yang dapat mencapai mana-mana satu pun, operasi ditolak dengan "no pose reaches the picked edges" (tiada orientasi yang mencapai tepi yang dipilih) (atau tepi terdedah di dalam tetingkap yang diprogramkan). Mesej itu memberikan condong maksimum, bilangan segmen di luar had itu dan bilangan yang dihalang oleh batang, pemegang alat atau kon, masing-masing dengan tempat pertamanya. Naikkan **Max tilt**, gunakan Axis5, gunakan mata alat yang menjangkau lebih jauh dari pemegang alatnya, atau buat serongan kecil pada tepi tersebut dalam persediaan lain.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

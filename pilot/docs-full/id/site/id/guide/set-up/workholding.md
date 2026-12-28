+++
title = "Pencekaman benda kerja dan fixture"
description = "Ragum, pelat, aksesori, cekam, dan fixture impor, serta apa yang dilakukan pemeriksaan terhadapnya."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Fixture adalah baja yang tidak boleh ditabrak mesin. CamCraft menyertakannya dalam pemeriksaan tabrakan: gerbang post membaca fixture secara langsung, sehingga pahat atau pemegang pahat yang akan menabrak rahang ragum atau klem ditolak dengan menyebutkan namanya sebelum ada yang di-post. Memodelkan pencekaman benda kerja adalah cara agar verifikasi layak dipercaya. Fixture tidak pernah dimesin; operasi yang sumbernya fixture ditolak.

Semua yang ada di bawah ini ditambahkan pada node {{ <icon name="tree-fixture" /> }} **Fixtures** milik setting benda kerja di browser (setiap setting benda kerja menyimpan miliknya sendiri), dan setiap penempatan atau penyuntingan merupakan satu langkah undo. Setiap tindakan juga memiliki alat MCP, yang disebutkan namanya di bawah tiap jenis.

## Ragum bawaan

**Add built-in vise…** membuka dialog dengan daftar ukuran (lebar rahang) dan daftar **5-axis self-centering**. Ragum standar memiliki satu rahang tetap dan satu rahang gerak; ragum self-centering menutup kedua rahang ke arah pusatnya, sehingga benda kerja berada di tengah. **Place** menempatkannya pada mesin, disesuaikan dengan benda kerja pada setting benda kerja: sebelum Anda menempatkannya, dialog menampilkan di mana ragum akan berada dan seberapa jauh rahang terbuka, atau memberi tahu bahwa setting benda kerja belum memiliki benda kerja (dialog menawarkan **Open the Stock page**). Jika **Fit to the stock** dicentang, **Turn about Z (yaw)** menerima putaran seperempat (`0`, `90`, `180`, atau `270` derajat) sehingga rahang menjepit pada arah Y atau X; jika benda kerja terlalu lebar pada putaran saat ini dan putaran 90 derajat akan membuatnya muat, pesan penolakan menyebutkan putaran tersebut.

Pada baris ragum, **Jaw opening** dengan **Set opening** menyunting bukaan rahang, dan **Open to stock** menutup rahang gerak sampai menempel pada benda kerja. MCP: `add_builtin_vise` (dengan `turn_deg` opsional jika `fit_to_stock` bernilai true), `set_vise`.

## Aksesori

**Add accessory…** menambahkan paralel, blok 1-2-3, step block, klem strap, atau rahang lunak, masing-masing dibuat dari beberapa Dimensi yang dapat Anda sunting nanti. MCP: `add_accessory`, `set_accessory`.

Rahang lunak dapat dibuat dari salah satu dari sembilan preset ukuran standar: rahang 4 in berukuran 4 x 2 x 1 dan 4 x 1.5 x 1, rahang 5 in berukuran 5.2 x 2 x 1, rahang 6 in berukuran 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5, dan 6 x 2.5 x 1, serta rahang 8 in berukuran 8 x 3 x 1 dan 8 x 3 x 1.5 (panjang x tinggi x tebal, dalam inci). Daftar ini hanya untuk kemudahan, bukan katalog vendor. Sebuah rahang juga mencatat jarak pusat bautnya, sekrupnya (teks biasa paling banyak 40 karakter), dan bahannya, `aluminum` atau `steel`. Jarak pusat baut harus positif dan lebih kecil daripada lebar rahang. Belum ada yang membaca data bahan tersebut. MCP `add_accessory` menerima `preset`; `add_accessory` dan `set_accessory` menerima `bolt_centres`, `screw`, dan `material`. Proyek lama dimuat tanpa perubahan.

![Ragum bawaan enam inci menahan benda kerja di atas paralel, dengan lintasan pahat muka dan kontur yang tidak mengenai rahang](../../../images/guide/workholding-vise-toolpath.png)

Dialog yang sama menambahkan cekam bubut: cekam 3 rahang, cekam 4 rahang, atau cekam kolet. Jika **Fit to the stock** dicentang, cekam menutup pada benda kerja bulat milik setting benda kerja, dengan muka cekam pada sisi bawah benda kerja; kotak tersebut sudah tercentang saat dibuka jika benda kerjanya bulat. Cekam rahang memiliki dua pilihan tambahan:

- **Grip**: **Outside** (rahang menutup pada benda kerja) atau **Inside (in a bore)** (rahang membuka ke dalam lubang benda kerja; diameter pencekaman adalah diameter lubang tersebut dan rahang membentang ke arah dalam darinya). Pencekaman dari dalam ditempatkan berdasarkan posisi, karena benda kerja tidak menyatakan lubangnya.
- **Step height** dan **Step depth**: rahang bertingkat. Benda kerja duduk di atas tingkatan, sehingga muka cekam yang dipaskan berada di bawah benda kerja sejauh tinggi tingkatan. Biarkan keduanya 0 untuk rahang polos.

## Pelat fixture dan ragum mod

**Add fixture plate…** menambahkan pelat grid (tooling): ukuran, pitch lubang, offset lubang pertama, dan ulir. Lokasi pada grid diberi nama seperti sel spreadsheet. Baris pelat menawarkan **Add mod vise pair…**: satu blok rahang tetap dan satu blok yang dapat disetel, dibaut ke lubang grid yang dipilih, dengan **Place pair**. **Edit jaw block…** memiliki **Set figures** dan **Re-fit to stock**. Grid pada pelat impor dapat dideteksi. Pelat bawaan digambar padat (lubang terisi), yang merupakan pilihan aman untuk pemeriksaan. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Fixture impor dan pustaka

**Import fixture…** membaca file mesh atau STEP sebagai fixture. Langkah-langkah untuk model dari vendor (pemeriksaan satuan, orientasi, penempatan) ada di [halaman fixture vendor](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** menyimpan sebuah fixture (program bertanya sebelum mengganti entri bernama sama) dan **Insert from library…** menempatkan fixture yang tersimpan ke setting benda kerja atau dokumen lain. MCP: `add_fixture`.

Jendela pustaka menampilkan berkas pustaka di bagian atas dan menempatkan tombol-tombolnya di bagian bawah yang tetap. **Save fixture to library** memiliki kotak centang untuk setiap fixture pada setting benda kerja, pilihan **Placed by** (**Model origin** atau **Bottom centre**), dan **Note** yang opsional. **Insert from library** mendaftar fixture yang tersimpan beserta jumlah facet dan catatannya, dan meminta titik acuan (X, Y, Z dan tiga putaran) tempat fixture diletakkan di setting benda kerja. Pertanyaan **Replace in the library** dan **Delete from the library** terbuka di atas jendela tersebut: penghapusan mengubah berkas pustaka dan tidak dapat dibatalkan. Tombol Enter tidak menjawab kedua pertanyaan itu; klik **Replace** atau **Delete**, sedangkan Cancel atau Escape membiarkan jendela tetap terbuka dan hanya menutup pertanyaannya.

Tempatkan fixture pada barisnya dengan **Place…** (X, Y, Z dan yaw) atau **Locate part…**, yang memasangkan muka atau verteks komponen dengan muka atau verteks fixture (satu sampai tiga kekangan pasangan, misalnya permukaan dasar, rahang, dan stopper). Penempatan yang membuat komponen, atau benda kerja, berada di dalam fixture menghasilkan peringatan yang menyebut keduanya dan sebuah titik di dekat tumpang tindihnya. Ini peringatan, bukan penolakan, karena ragum sering digambar dalam keadaan menutup pada komponen nominal.

## Pencekaman benda kerja pada pembubutan

Cekam adalah aksesori bawaan (di atas) atau fixture hasil impor atau dari pustaka. Biarkan **Fixed (does not turn with the part)** tidak dicentang untuk cekam, yang berputar bersama komponen. Centang opsi itu untuk tailstock atau meja, yang tetap diam saat sumbu putar memutar komponen dan diperiksa dalam kerangka acuan mesin.

Setting benda kerja mesin bubut atau mill-turn (live tooling) juga memiliki **Workholding max rpm** pada halaman Setups (**Apply rpm** / **Clear rpm**), yaitu rpm maksimum menurut rating cekam atau kolet. Batas itu diberlakukan sebagai berikut:

- Kecepatan potong konstan (G96) dibatasi pada nilai terendah di antara maksimum mesin, maksimum pahat, dan maksimum pencekam benda kerja.
- Operasi dengan rpm konstan (G97) yang melebihi batas itu ditolak di post, tidak pernah dibatasi secara diam-diam: pemotongan direncanakan pada rpm tersebut, jadi Anda yang harus memperbaikinya.
- Pemutaran benda kerja pada sumbu C (live tooling) dinilai berdasarkan laju sumbu C mesin terhadap batas tersebut.

MCP: `set_workholding_max_rpm`.

Bodi pemegang pahat bubut juga dinilai terhadap pencekam benda kerja pada setting benda kerja: rahang cekam, yang berputar bersama komponen, dan baja yang diam, misalnya tailstock atau steady rest. Ketika sumbu ke-4 yang memutar benda kerja mengelilingi X melakukan indeks, post memeriksa bahwa benda kerja yang berputar tidak mengenai muka tempat sumbu putar dibaut dan fixture tetap di sepanjang benda kerja tersebut. Jika terjadi benturan, post ditolak dengan pesan yang menyebut nama benda yang terbentur, dan baja diam yang tidak dapat dibaca oleh pemeriksaan ayunan disebutkan sebagai tidak dinilai.

## Router dan plasma

CamCraft tidak memiliki model meja vakum atau meja bilah. Untuk lembaran datar pada router, [Sheet job](@/guide/check-and-post/machines.md) menyatakan lembarannya, letak Z nol (muka atas lembaran atau spoilboard), batas yang diizinkan bagi potong tembus untuk masuk ke spoilboard, dan jarak aman terhadap klem. Fixture adalah baja yang harus dihindari, sehingga sekrup atau klem dapat dimodelkan sebagai fixture impor atau fixture aksesori, dan tidak ada yang menahan lembaran itu untuk Anda.

## Ketika benda kerja berubah

Sebuah fixture dipaskan ke benda kerja satu kali. Fixture tidak ikut bergerak ketika Anda kemudian mengubah ukuran atau tempat benda kerja. Jika ragum, paralel, pelat, blok, atau cekam kemudian berjarak dari benda kerja atau menembus ke dalamnya, kartu Issues menyebutkan yang mana dan seberapa jauh, dan post ditahan. Tekan **Seat on the stock**, atau **Part hangs here** jika tidak ada yang menopang komponen dan komponen itu ditahan oleh rahang. Jika benda kerja bergeser sampai keluar sama sekali dari satu-satunya ragum atau dari satu-satunya blok, barisnya memberikan jaraknya: paskan lagi fixture ke benda kerja, atau pindahkan ke sana. Cekam yang tidak dapat menutup pada benda kerja baru, misalnya pada blok persegi panjang, juga menahan post: gunakan cekam atau benda kerja yang cocok, atau tampilkan rahang yang sebenarnya dengan fixture yang diimpor. Dudukan fixture yang diimpor atau digambar tidak diperiksa di sini: periksalah sendiri.

## Fixture yang saling bertumpu

Di mesin, blok atau ragum bertumpu pada apa yang ada di bawahnya. Jika model menunjukkan celah antara fixture di bawah komponen dan fixture di bawahnya, fixture yang bawah berada lebih tinggi di mesin daripada di model, dan pemotongan bisa mencapainya. Post kemudian ditahan: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** menampilkan baris yang sama. Perbaiki ketinggiannya dengan **Place…**. Jika celah itu memang ada juga di mesin, tekan **Gap is right**. Jawaban itu hanya berlaku untuk jarak ini: celah lain akan ditanyakan lagi. Jika sebuah mesh memiliki terlalu banyak muka untuk dibaca, pesannya menyebutkan setiap fixture yang tidak dinilai: bandingkan ketinggian tersebut dengan mesin sebelum Anda mengonfirmasi. Fixture paling bawah berdiri di atas meja dan tidak memerlukan jawaban. Pin, baut, atau mur yang hanya menggantung di pelat tidak menopang apa pun: pesannya kemudian menyatakan bahwa fixture "rests only on" benda itu, "which is not shown to stand" (hanya bertumpu pada benda yang tidak terbukti berdiri). Hanya kontak yang rata dan datar yang dihitung. Batang bulat, V-block, atau baji "touches ... on a line or a slope only" (hanya menyentuh pada garis atau bidang miring) atau menunjukkan jarak, juga ketika tingginya benar: bandingkan dengan mesin dan tekan **Gap is right**. Klem dengan udara di bawahnya tidak dinilai. MCP: `confirm_fixture_gap`.

## Setting benda kerja kedua

**New setup** dengan **Carry stock and WCS over** dicentang menyalin benda kerja dan titik nol kerja; tempatkan ulang salinannya untuk menggambarkan pengekleman ulang. Setting benda kerja yang sumber benda kerjanya adalah sisa dari setting benda kerja sebelumnya membaca fixture-nya terhadap bodi yang dibawa tersebut. Rahang ragum atau klem yang berada di dalam bahan yang masih tersisa berdiri dari setting benda kerja sebelumnya akan ditolak: fixture pada setting benda kerja itu "stands inside the stock carried from" (berada di dalam benda kerja yang dibawa dari) setting benda kerja sebelumnya, jadi pindahkan fixture atau periksa ulang pencekamannya.

**Fit to the stock**, **Open to stock**, serta penyesuaian paralel, cekam, dan mod vise juga menggunakan bodi yang dibawa tersebut. Jika setting benda kerja pertama meratakan muka atas dan setting kedua membalik komponen, ragum berada di bawah sisi yang sudah diratakan mukanya dan rahang menutup pada bagian yang berada di antaranya. Jika suatu operasi pada setting benda kerja sebelumnya sudah usang, penyesuaian ditolak dengan pesan yang menyebut nama operasi itu: buat dulu lintasan operasi tersebut, atau tempatkan ragum berdasarkan posisi.

Ragum bawaan dalam setting benda kerja seperti itu harus berada pada posisi yang sesuai dengan benda kerja tersebut. Komponen harus bertumpu pada permukaan dasar ragum, atau pada paralel yang berdiri di permukaan dasar itu, dan kedua rahang harus menyentuhnya. Jika tidak, kartu Issues menyatakan apa yang salah dan seberapa besar selisihnya, pemeriksaan Fixture tidak lolos, dan post ditahan. Ada dua jawaban:

- **Seat on the stock** memindahkan ragum beserta paralelnya dan menutup rahang, dalam satu langkah urung (undo). Tidak ada yang bergerak sebelum Anda menekannya.
- **Part hangs here** menyatakan bahwa tidak ada yang menopang komponen dan rahang menahannya pada ketinggian ini, misalnya karena Anda mengeluarkan paralel. Pernyataan ini hanya mencakup ketinggian. Jika benda kerja, rahang, paralel, atau ragum berubah, CamCraft bertanya lagi.

Komponen yang bertumpu pada pelat, blok, atau paralel tanpa ragum harus menyentuh salah satunya. Klem atau stopper pada pelat tidak mengubah hal itu. Permukaan dasar nest pada rahang lunak (soft jaw) juga dihitung. CamCraft belum memeriksa apa yang menjadi tumpuan fixture: jika ragum atau blok berada di atas pelat dengan celah, post meminta Anda memeriksa ketinggian tersebut.

Jika setting benda kerja sebelumnya memotong komponen hingga lepas dari rangkanya, hanya potongan yang memuat komponen yang ditahan. Rangkanya masih ada dalam benda kerja pada setting ini: berikan setting benda kerja itu benda kerjanya sendiri untuk diklem di tempat rangka tadi berada. Dudukan ragum impor tidak diperiksa, dan post menyatakannya. Bandingkan model dengan mesin lalu tekan **I checked the seat**: baris tersebut hilang sampai benda kerja, komponen, atau fixture berubah. Batang bulat yang terbaring dan sudah dipotong pada setting benda kerja sebelumnya memiliki jawaban yang sama, karena sisi bulatnya hanya diketahui dengan ketelitian sekitar setengah milimeter. Penyimpangan yang lebih besar dari itu ditahan, disertai jaraknya. MCP: `seat_fixture`.

Rahang lunak (soft jaws) untuk operasi 2 adalah aksesori pada setting benda kerja kedua. Lihat [Setting benda kerja](@/guide/set-up/setups.md).

## Penolakan yang umum

| Yang Anda lakukan | Yang Anda lihat | Perbaikan |
|---|---|---|
| Pahat atau pemegang pahat mengenai fixture | baris masalah dari gate `<operation>: <hit>` yang menyebut gerakan dan baja yang terbentur | pindahkan fixture, atau ubah lintasan pahat atau pahatnya |
| Fixture tidak dapat dinilai (mesh terbuka) | fixture dinilai berdasarkan kotak pembatasnya, yang jika keliru cenderung menyatakan benturan | perbaiki mesh, atau terima kotak pembatas itu |
| Menempatkan fixture di dalam komponen atau benda kerja | peringatan: komponen "would sit inside the fixture" (akan berada di dalam fixture), atau benda kerja "would sink into the fixture" (akan terbenam ke dalam fixture) | tempatkan ulang atau pasangkan ulang (mate) |
| Di-post dengan fixture yang digambar di dalam komponen atau di dalam benda kerja yang belum dipotong | fixture "is drawn inside" komponen atau benda kerja, disertai sebuah titik | tempatkan fixture di posisinya yang sebenarnya di mesin, atau perbaiki ukurannya, modelnya, atau benda kerjanya |
| Fixture dari setting benda kerja yang lebih akhir digambar di dalam benda kerja yang mungkin sudah dipotong oleh setting benda kerja sebelumnya | "not checked for steel inside the work" (tidak diperiksa apakah ada baja di dalam benda kerja), disertai fixture dan benda kerja | pastikan fixture berada di tempat benda kerja sudah dipotong habis |
| Rahang cekam di dalam benda kerja pada setting benda kerja yang dibawa | fixture "stands inside the stock carried from" (berada di dalam benda kerja yang dibawa dari) setting benda kerja sebelumnya | pindahkan fixture |
| Sebuah fixture dimodelkan di atas celah | fixture "is modelled N mm over fixture ... and stands on nothing" | perbaiki ketinggiannya, atau tekan **Gap is right** di Issues |
| Ragum disesuaikan sebelum setting benda kerja sebelumnya meratakan muka sisi dudukannya | "the stock that 'NAME' leaves starts N mm over its floor" (benda kerja yang ditinggalkan mulai di atas permukaan dasarnya) | **Seat on the stock** pada barisnya di Issues |
| Mengubah benda kerja setelah Anda memaskan ragum | "the stock starts N mm over the parallels" (benda kerja mulai di atas paralel), atau "a jaw stands N mm off the stock" (rahang berjarak dari benda kerja) | **Seat on the stock** pada barisnya di Issues |
| Menyesuaikan (Fit) pada setting benda kerja yang operasi sebelumnya sudah usang | benda kerja yang ditinggalkan setting benda kerja sebelumnya "is not known" (tidak diketahui) | buat lintasan operasi itu, lalu sesuaikan lagi |
| G97 melebihi rating cekam | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (memutar benda kerja melebihi maksimum pencekam benda kerja pada setting benda kerja) | turunkan rpm pahat, atau nyatakan rating cekam yang sebenarnya |
| Pemutaran sumbu C melebihi rating, atau laju C tidak dinyatakan | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (memutar benda kerja pada sumbu C melebihi maksimum pencekam benda kerja pada setting benda kerja), atau "the machine states no C rate" (mesin tidak menyatakan laju C) | nyatakan rating cekam yang sebenarnya atau laju C mesin |
| Mengedit bukaan fixture impor | "is not a built-in vise (an imported fixture has a fixed shape)" (bukan ragum bawaan; fixture impor memiliki bentuk tetap) | modelkan bukaan yang akan Anda gunakan, atau gunakan ragum bawaan |
| Batas di bawah 1 rpm atau melewati batas tertinggi | "a workholding maximum must be at least 1 rpm" (maksimum pencekam benda kerja harus minimal sebesar nilai tersebut) | ketik rating yang sebenarnya |

## Tidak disertakan

Pemotongan soft jaw dan senter tailstock tidak memiliki model tersendiri di CamCraft. Stick-out yang lebih pendek daripada kedalaman ragum hanya terlihat sebagai pemegang pahat atau pahat yang membentur rahang, bukan sebagai pesan tersendiri.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

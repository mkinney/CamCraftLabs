+++
title = "Pemegangan benda kerja dan lekapan"
description = "Ragum, plat, aksesori, cuk dan lekapan yang diimport, serta apa yang dilakukan oleh pemeriksaan terhadapnya."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Lekapan ialah keluli yang tidak boleh dilanggar oleh mesin. CamCraft menyertakannya dalam pemeriksaan perlanggaran: sekatan pascapemproses membaca lekapan secara langsung, jadi mata alat atau pemegang mata alat yang akan melanggar rahang ragum atau pengapit ditolak, dengan namanya disebut, sebelum apa-apa dipos. Dengan memodelkan pemegangan benda kerja, barulah pengesahan boleh dipercayai. Lekapan tidak sekali-kali dimesin; operasi yang sumbernya ialah lekapan akan ditolak.

Semua yang di bawah ini ditambah pada nod {{ <icon name="tree-fixture" /> }} **Fixtures** persediaan dalam pelayar (setiap persediaan mempunyai nodnya sendiri), dan setiap peletakan atau suntingan ialah satu langkah buat asal. Setiap tindakan juga mempunyai alat MCP, yang dinamakan di bawah setiap jenis.

## Ragum terbina dalam

**Add built-in vise…** membuka dialog yang mengandungi senarai saiz (lebar rahang) dan senarai **5-axis self-centering**. Ragum standard mempunyai rahang tetap dan rahang bergerak; ragum pemusatan sendiri menutup kedua-dua rahang ke arah pusatnya, jadi bahan kerja berada di tengah. **Place** meletakkannya pada mesin, dipadankan dengan bahan kerja persediaan: sebelum anda meletakkannya, dialog menunjukkan tempat ragum akan berada dan sejauh mana rahang terbuka, atau menyatakan bahawa persediaan belum mempunyai bahan kerja (dialog menawarkan **Open the Stock page**). Apabila **Fit to the stock** ditanda, **Turn about Z (yaw)** menerima pusingan suku (`0`, `90`, `180` atau `270` darjah) supaya rahang mengapit merentasi Y atau X; jika bahan kerja terlalu lebar pada pusingan semasa dan pusingan 90 darjah akan muat, mesej penolakan menyebut pusingan itu.

Pada baris ragum, **Jaw opening** dengan **Set opening** menyunting bukaan, dan **Open to stock** menutup rahang bergerak sehingga rapat pada bahan kerja. MCP: `add_builtin_vise` (dengan `turn_deg` pilihan apabila `fit_to_stock` bernilai benar), `set_vise`.

## Aksesori

**Add accessory…** menambah bar selari, blok 1-2-3, blok bertangga, pengapit bar (strap clamp) atau rahang lembut, setiap satunya dijana daripada beberapa dimensi yang boleh anda sunting kemudian. MCP: `add_accessory`, `set_accessory`.

Rahang lembut boleh dimulakan daripada salah satu daripada sembilan pratetap standard: rahang 4 in bersaiz 4 x 2 x 1 dan 4 x 1.5 x 1, rahang 5 in bersaiz 5.2 x 2 x 1, rahang 6 in bersaiz 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 dan 6 x 2.5 x 1, serta rahang 8 in bersaiz 8 x 3 x 1 dan 8 x 3 x 1.5 (panjang x tinggi x tebal, dalam inci). Senarai ini adalah untuk kemudahan, bukan katalog vendor. Rahang juga merekodkan jarak pusat boltnya, skrunya (teks biasa tidak lebih daripada 40 aksara) dan bahannya, `aluminum` atau `steel`. Jarak pusat bolt mestilah positif dan lebih kecil daripada lebar rahang. Belum ada apa-apa yang membaca bahan itu. MCP `add_accessory` menerima `preset`; `add_accessory` dan `set_accessory` menerima `bolt_centres`, `screw` dan `material`. Projek lama dimuatkan tanpa perubahan.

![Ragum terbina dalam enam inci memegang bahan kerja di atas bar selari, dengan laluan mata alat pemotong muka dan kontur yang mengelak rahang](../../../images/guide/workholding-vise-toolpath.png)

Dialog yang sama menambah cuk pelarik: cuk 3 rahang, cuk 4 rahang atau cuk collet. Apabila **Fit to the stock** ditanda, cuk menutup pada bahan kerja bulat persediaan, dengan mukanya pada bahagian bawah bahan kerja; kotak itu sudah sedia ditanda semasa dibuka jika bahan kerja bulat. Cuk berahang mempunyai dua pilihan lagi:

- **Grip**: **Outside** (rahang menutup pada benda kerja) atau **Inside (in a bore)** (rahang membuka ke dalam lubang gerek benda kerja; diameter cengkaman ialah lubang gerek itu dan rahang menjulur ke arah dalam daripadanya). Cengkaman dalam diletakkan mengikut kedudukan, kerana bahan kerja tidak menyatakan lubang gereknya.
- **Step height** dan **Step depth**: rahang bertangga. Benda kerja duduk di atas tangga, jadi muka cuk yang dipadankan berada di bawah bahan kerja sejauh ketinggian tangga. Biarkan kedua-duanya pada 0 untuk rahang rata biasa.

## Plat lekapan dan ragum modular

**Add fixture plate…** menambah plat grid (plat perkakas): saiz, pic lubang, ofset lubang pertama dan bebenang. Lokasi pada grid dinamakan seperti sel hamparan. Baris plat menawarkan **Add mod vise pair…**: satu blok rahang tetap dan satu blok boleh laras yang dibolt pada lubang grid yang dipilih, dengan **Place pair**. **Edit jaw block…** mempunyai **Set figures** dan **Re-fit to stock**. Grid pada plat yang diimport boleh dikesan. Plat terbina dalam dilukis sebagai pejal (lubang diisi), iaitu pilihan yang selamat untuk pemeriksaan. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Lekapan yang diimport dan pustaka

**Import fixture…** membaca fail jejaring atau STEP sebagai lekapan. Langkah-langkah untuk model vendor (pemeriksaan unit, orientasi, peletakan) terdapat dalam [halaman lekapan vendor](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** menyimpan lekapan (ia bertanya sebelum menggantikan entri yang sama nama) dan **Insert from library…** mengambil lekapan yang telah disimpan dan meletakkannya ke dalam persediaan atau dokumen lain. MCP: `add_fixture`.

Tetingkap pustaka memaparkan fail pustaka di bahagian atas dan mengekalkan butangnya pada pengaki yang tetap. **Save fixture to library** mempunyai kotak semak bagi setiap lekapan dalam persediaan itu, pilihan **Placed by** (**Model origin** atau **Bottom centre**) dan **Note** pilihan. **Insert from library** menyenaraikan lekapan yang disimpan berserta bilangan faset dan notanya, serta menerima datum (X, Y, Z dan tiga putaran) tempat lekapan itu diletakkan dalam persediaan. Soalan **Replace in the library** dan **Delete from the library** dibuka di atas tetingkap: pemadaman mengubah fail pustaka dan tidak boleh dibuat asal. Enter tidak menjawab mana-mana soalan; klik **Replace** atau **Delete**, manakala Cancel atau Escape mengekalkan tetingkap dan hanya menggugurkan soalan itu.

Letakkan lekapan pada barisnya dengan **Place…** (X, Y, Z dan yaw) atau **Locate part…**, yang memasangkan muka atau bucu bahagian dengan muka atau bucu lekapan (satu hingga tiga kekangan pasangan, seperti lantai, rahang dan penahan). Penempatan yang meletakkan bahagian, atau bahan kerja, di dalam lekapan memberikan amaran yang menamakan kedua-duanya dan satu titik berhampiran pertindihan itu. Ini amaran, bukan penolakan, kerana ragum sering dilukis tertutup pada bahagian nominal.

## Kaedah memegang benda kerja untuk kerja larik

Cuk ialah aksesori terbina dalam (di atas) atau lekapan yang diimport atau daripada pustaka. Biarkan **Fixed (does not turn with the part)** tidak ditandai untuk cuk, yang berputar bersama bahagian. Tandakannya untuk tailstock atau meja, yang kekal pegun semasa paksi putar memutarkan bahagian dan disemak dalam rangka mesin.

Persediaan mesin larik atau mesin gabungan larik dan kisar (alat bermotor) juga mempunyai **Workholding max rpm** pada halaman Setups (**Apply rpm** / **Clear rpm**), iaitu rpm maksimum berkadar bagi cuk atau collet. Had ini dikuatkuasakan dengan cara berikut:

- Kelajuan pemotongan malar (G96) dihadkan kepada nilai terendah antara maksimum mesin, maksimum mata alat dan maksimum kaedah memegang benda kerja.
- Operasi rpm malar (G97) yang melebihinya ditolak pada pascapemproses, dan tidak sekali-kali dihadkan secara senyap: pemotongan itu dirancang pada rpm tersebut, jadi anda yang perlu membetulkannya.
- Pemutaran benda kerja pada paksi C (alat bermotor) dinilai dengan membandingkan kadar C mesin dengan had tersebut.

MCP: `set_workholding_max_rpm`.

Jasad pemegang mata alat larik juga dinilai terhadap kaedah memegang benda kerja dalam persediaan: rahang cuk, yang berputar bersama bahagian, dan keluli yang kekal pegun, seperti tailstock atau steady rest. Apabila paksi ke-4 yang memutarkan benda kerja mengelilingi X mengindeks, pascapemproses menyemak bahawa benda kerja yang berputar itu tidak terkena muka tempat meja putar diboltkan dan lekapan tetap di sepanjangnya. Pelanggaran menyebabkan pascapemproses menolak dengan menyebut nama item itu, dan keluli pegun yang tidak dapat dibaca oleh semakan ayunan dinamakan sebagai tidak dinilai.

## Router dan plasma

CamCraft tidak mempunyai model meja vakum atau bilah penyokong (slat). Untuk kepingan rata pada router, [Sheet job](@/guide/check-and-post/machines.md) menyatakan kepingan itu, kedudukan sifar Z (bahagian atas kepingan atau papan alas korban), jarak yang dibenarkan untuk pemotongan tembus masuk ke dalam papan alas korban dan kelegaan pengapit. Lekapan ialah keluli yang perlu dielakkan, jadi skru atau pengapit boleh dimodelkan sebagai lekapan yang diimport atau lekapan aksesori, dan tiada apa-apa yang memegang kepingan itu untuk anda.

## Apabila bahan kerja berubah

Lekapan dipadankan pada bahan kerja sekali sahaja. Ia tidak bergerak apabila anda mengubah saiz atau tempat bahan kerja kemudian. Jika ragum, bar selari, plat, blok atau cak kemudian berdiri terpisah daripada bahan kerja atau bertindih dengannya, kad Issues menyatakan yang mana satu dan sebanyak mana, dan pascapemprosesan ditahan. Tekan **Seat on the stock**, atau **Part hangs here** jika tiada apa-apa yang menyokong bahagian itu dan rahang memegangnya. Apabila bahan kerja beralih sepenuhnya keluar daripada satu-satunya ragum atau daripada satu-satunya blok, baris itu memberikan jaraknya: padankan lekapan pada bahan kerja semula, atau alihkannya ke situ. Cak yang tidak dapat ditutup pada bahan kerja baharu, seperti pada blok segi empat tepat, juga menahan pascapemprosesan: gunakan cak atau bahan kerja yang muat, atau tunjukkan rahang sebenar dengan lekapan yang diimport. Permukaan sentuh bagi lekapan yang diimport atau dilukis tidak disemak di sini: semaknya sendiri.

## Lekapan yang berdiri di atas satu sama lain

Pada mesin, blok atau ragum berdiri di atas apa yang berada di bawahnya. Apabila model menunjukkan celah antara lekapan di bawah bahagian dengan lekapan di bawahnya, lekapan yang di bawah itu lebih tinggi pada mesin berbanding dalam model, dan pemotongan boleh mencapainya. Pascapemprosesan kemudian ditahan: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** menunjukkan baris yang sama. Betulkan ketinggian dengan **Place…**. Jika celah itu memang ada pada mesin juga, tekan **Gap is right**. Jawapan itu hanya untuk jarak ini: celah lain akan bertanya semula. Apabila sesuatu jejaring mempunyai terlalu banyak faset untuk dibaca, mesej itu menamakan setiap lekapan yang tidak dinilai: bandingkan ketinggian tersebut dengan mesin sebelum anda mengesahkan. Lekapan yang paling bawah berdiri di atas meja dan tidak memerlukan jawapan. Pin, bolt atau nat yang hanya tergantung dalam plat tidak menyokong apa-apa: mesej kemudian menyatakan bahawa lekapan itu "rests only on" benda tersebut, "which is not shown to stand". Hanya sentuhan yang rata dan mendatar dikira. Bar bulat, blok V atau baji "touches ... on a line or a slope only" atau menunjukkan jarak, walaupun ketinggiannya betul: bandingkannya dengan mesin dan tekan **Gap is right**. Pengapit dengan udara di bawahnya tidak dinilai. MCP: `confirm_fixture_gap`.

## Persediaan kedua

**New setup** dengan **Carry stock and WCS over** ditandai akan menyalin bahan kerja dan ofset kerja; letakkan semula salinan itu untuk menerangkan pengapitan semula. Persediaan yang sumber bahan kerjanya ialah baki daripada persediaan terdahulu membaca lekapannya terhadap jasad yang dibawa itu. Rahang ragum atau pengapit yang berada di dalam bahan yang ditinggalkan oleh persediaan terdahulu akan ditolak: lekapan persediaan itu "stands inside the stock carried from" (berada di dalam bahan kerja yang dibawa daripada) persediaan terdahulu, jadi alihkan lekapan atau semak semula pegangan.

**Fit to the stock**, **Open to stock** serta pemadanan bar selari, cuk dan ragum mod juga menggunakan jasad yang dibawa itu. Apabila persediaan pertama memesin muka atas dan persediaan kedua menterbalikkan bahagian, ragum berada di bawah sisi yang telah dimesin mukanya dan rahang mengapit apa yang berada di antaranya. Jika suatu operasi dalam persediaan terdahulu sudah lapuk, pemadanan itu ditolak dengan menyebut nama operasi tersebut: jana operasi itu dahulu, atau letakkan ragum mengikut kedudukan.

Ragum terbina dalam dalam persediaan sedemikian mesti berada pada bahan kerja itu. Bahagian mesti terletak pada lantai ragum, atau pada bar selari yang berdiri pada lantai itu, dan kedua-dua rahang mesti menyentuhnya. Jika tidak, kad Issues menyatakan apa yang salah dan sebanyak mana, semakan Fixture tidak lulus, dan pascapemprosesan ditahan. Terdapat dua penyelesaian:

- **Seat on the stock** mengalihkan ragum bersama bar selarinya dan menutup rahang, dalam satu langkah buat asal. Tiada apa-apa yang bergerak sebelum anda menekannya.
- **Part hangs here** menyatakan bahawa tiada apa-apa yang menyokong bahagian itu dan rahang memegangnya pada ketinggian ini, contohnya kerana anda telah mengeluarkan bar selari. Ia meliputi ketinggian sahaja. Apabila bahan kerja, rahang, bar selari atau ragum berubah, CamCraft bertanya semula.

Bahagian yang terletak pada plat, blok atau bar selari tanpa ragum mesti menyentuh salah satu daripadanya. Pengapit atau penahan pada plat tidak mengubah keperluan itu. Lantai poket tempat duduk bahagian (nest) pada rahang lembut juga dikira. CamCraft belum menyemak apa yang menyokong lekapan: apabila ragum atau blok berada di atas plat dengan celah, pascapemproses memberitahu anda supaya menyemak ketinggian tersebut.

Apabila persediaan terdahulu memotong bahagian sehingga terpisah daripada rangkanya, hanya cebisan yang mengandungi bahagian itu dipegang. Rangka itu masih ada dalam bahan kerja persediaan: berikan persediaan itu bahan kerjanya sendiri untuk mengapit di tempat rangka tadi berada. Kedudukan duduk ragum yang diimport tidak disemak, dan pascapemproses menyatakannya. Bandingkan model dengan mesin dan tekan **I checked the seat**: baris mesej itu hilang sehingga bahan kerja, sesuatu bahagian atau sesuatu lekapan berubah. Bar bulat yang terbaring dan telah dipotong dalam persediaan terdahulu mempunyai penyelesaian yang sama, kerana sisi bulatnya diketahui hanya kepada ketepatan kira-kira setengah milimeter. Apa-apa yang tersasar lebih jauh ditahan berserta jaraknya. MCP: `seat_fixture`.

Rahang lembut untuk operasi 2 ialah aksesori dalam persediaan kedua. Lihat [Setups](@/guide/set-up/setups.md).

## Penolakan yang lazim

| Tindakan anda | Apa yang anda lihat | Penyelesaian |
|---|---|---|
| Mata alat atau pemegang mata alat sampai mengenai lekapan | baris masalah get `<operation>: <hit>` yang menamakan pergerakan dan keluli yang dilanggar | alihkan lekapan, atau ubah laluan mata alat pemotong atau mata alat |
| Lekapan tidak dapat dinilai (jejaring terbuka) | lekapan dinilai berdasarkan kotak sempadannya, yang jika tersilap akan cenderung melaporkan pelanggaran | baiki jejaring, atau terima kotak itu |
| Meletakkan lekapan di dalam bahagian atau bahan kerja | amaran: bahagian "would sit inside the fixture" (akan berada di dalam lekapan), atau bahan kerja "would sink into the fixture" (akan terbenam ke dalam lekapan) | letakkan semula atau pasangkan semula |
| Dipascaproses dengan lekapan yang dilukis di dalam bahagian atau di dalam bahan kerja yang belum dipotong | lekapan "is drawn inside" bahagian atau bahan kerja, dengan satu titik | letakkan lekapan di tempat ia berdiri pada mesin, atau betulkan saiznya, model atau bahan kerja |
| Lekapan bagi persediaan yang kemudian dilukis di dalam bahan kerja yang mungkin telah dipotong oleh persediaan terdahulu | "not checked for steel inside the work", dengan lekapan dan bahan kerja | pastikan lekapan berdiri di tempat bahan kerja telah dibuang melalui pemotongan |
| Rahang cuk di dalam bahan kerja persediaan yang dibawa | lekapan "stands inside the stock carried from" (berada di dalam bahan kerja yang dibawa daripada) persediaan terdahulu | alihkan lekapan |
| Lekapan dimodelkan di atas celah | lekapan "is modelled N mm over fixture ... and stands on nothing" | betulkan ketinggian, atau tekan **Gap is right** dalam Issues |
| Ragum dipadankan sebelum persediaan terdahulu memesin muka pada sisi dudukannya | "the stock that 'NAME' leaves starts N mm over its floor" (bahan kerja yang ditinggalkan oleh 'NAME' bermula di atas lantainya, pada jarak yang dinyatakan) | **Seat on the stock** pada barisnya dalam Issues |
| Bahan kerja diubah selepas anda memadankan ragum | "the stock starts N mm over the parallels", atau "a jaw stands N mm off the stock" | **Seat on the stock** pada barisnya dalam Issues |
| Pemadanan dalam persediaan yang operasi terdahulunya sudah lapuk | bahan kerja yang ditinggalkan oleh persediaan terdahulu "is not known" (tidak diketahui) | jana operasi itu, kemudian padankan semula |
| G97 melebihi kadaran cuk | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (memutarkan benda kerja melebihi had maksimum kaedah memegang benda kerja bagi persediaan itu) | kurangkan rpm mata alat, atau nyatakan kadaran sebenar cuk |
| Pemutaran paksi C melebihi kadaran, atau tiada kadar C dinyatakan | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (memutarkan benda kerja pada paksi C melebihi had maksimum persediaan), atau "the machine states no C rate" (mesin tidak menyatakan kadar C) | nyatakan kadaran sebenar cuk atau kadar C mesin |
| Menyunting bukaan lekapan yang diimport | "is not a built-in vise (an imported fixture has a fixed shape)" (bukan ragum terbina dalam; lekapan yang diimport mempunyai bentuk tetap) | modelkan bukaan yang akan anda gunakan, atau gunakan ragum terbina dalam |
| Had di bawah 1 rpm atau melebihi siling | "a workholding maximum must be at least 1 rpm" (had maksimum kaedah memegang benda kerja mestilah sekurang-kurangnya nilai minimum itu) | taipkan kadaran sebenar |

## Tidak disertakan

Pemotongan rahang lembut dan pusat tailstock tidak mempunyai model tersendiri dalam CamCraft. Juntaian yang lebih pendek daripada kedalaman ragum hanya kelihatan apabila pemegang mata alat atau mata alat melanggar rahang, bukan sebagai mesej tersendiri.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

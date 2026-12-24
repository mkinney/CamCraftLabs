+++
title = "Urutan operasi"
description = "Cara mengurutkan operasi dalam sebuah pekerjaan, dan bagaimana CamCraft membantu Anda memeriksa urutannya."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Urutan sebuah program adalah keputusan pemesinan, dan merupakan salah satu keterampilan utama dalam CAM. Operasi yang sama dalam urutan yang berbeda dapat memotong lebih cepat, menahan komponen lebih baik, menghasilkan permukaan akhir yang lebih halus, atau mematahkan pahat. CamCraft memposting operasi sesuai urutan yang ditampilkan browser, sehingga urutan yang Anda pilih adalah urutan yang dijalankan mesin.

## Prinsip dan alasannya

- **Ratakan muka lebih dulu.** Facing menghasilkan satu acuan datar dan nilai Z yang diketahui. Setiap kedalaman sesudahnya diukur dari permukaan yang Anda potong, bukan dari potongan gergaji yang kasar.
- **Roughing sebelum finishing.** Roughing membuang sebagian besar bahan dan menyisakan kelebihan bahan yang merata. Lintasan finishing kemudian memotong dengan beban ringan dan konstan, sehingga defleksi dan keausan pahat tetap stabil dan permukaan tetap konsisten.
- **Potongan berat selagi komponen masih kaku.** Buang bahan dalam jumlah besar selagi benda kerja masih berupa blok padat. Dinding tipis, rib tinggi, dan boss kecil dikerjakan terakhir, karena begitu berdiri sendiri, bagian-bagian tersebut melentur, bergetar (chatter), dan dapat bergeser saat dipotong.
- **Pahat besar dulu, lalu pahat kecil untuk sisa yang ditinggalkannya.** Pahat besar membersihkan dengan cepat tetapi tidak dapat masuk ke pojok yang sempit. Pahat yang lebih kecil kemudian hanya membersihkan sisanya, sehingga waktu potongnya singkat dan keausannya lebih sedikit.
- **Lubang secara bertahap.** Lakukan spotting atau centring lebih dulu agar mata bor mulai tepat pada sumbunya, lalu mengebor, kemudian reaming, boring, tap, atau thread mill. Apakah mengebor dilakukan sebelum atau sesudah pocket pada tempat yang sama bergantung pada pembuangan geram dan pada tembusnya mata bor: mengebor lebih dulu memberi pahat pocket sebuah lubang awal, sedangkan mengebor sesudahnya berarti mata bor bertemu dasar yang rata, bukan dasar yang terputus-putus.
- **Chamfer dan deburring terakhir.** Tumpulkan sebuah tepi hanya setelah muka-muka yang membentuknya selesai dikerjakan, atau lintasan berikutnya akan meninggalkan burr baru atau menghilangkan chamfer tersebut.
- **Pergantian pahat dibandingkan pengelompokan fitur.** Mengerjakan semua operasi untuk satu pahat sekaligus menghemat pergantian pahat. Mengerjakan semua operasi untuk satu fitur sekaligus dapat menghemat pemosisian ulang dan membuat roughing dan finishing fitur tersebut berdekatan waktunya. Tidak ada yang selalu lebih unggul: utamakan pergantian yang lebih sedikit, kecuali jika komponen bergeser atau mendingin di antara lintasan yang harus saling cocok.
- **Kelompokkan menurut setting benda kerja.** Kerjakan pada setting benda kerja pertama apa pun yang dibutuhkan setting kedua untuk memegang dan memosisikan komponen: muka acuan yang bersih, tepi yang disikukan, lubang pemosisi. Lihat [Setting benda kerja](@/guide/set-up/setups.md).
- **Pembubutan.** Ratakan muka ujung, lakukan roughing pada bagian luar, lakukan finishing pada bagian luar, buat alur, buat ulir, lalu potong lepas (parting off). Kerjakan bagian dalam (mengebor dan boring) sebelum komponen menjadi lemah akibat alur yang dalam atau bagian menonjol yang panjang.
- **Multi-sumbu.** Kelompokkan lintasan yang memiliki sudut kemiringan atau sudut indeks yang sama, dan urutkan posisi indeks agar sumbu putar bergerak sesedikit mungkin.

Ini adalah kebiasaan, bukan hukum. Komponen yang tipis dan panjang mungkin lebih baik di-finishing di tengah program agar tetap kaku, dan bahan yang lunak mungkin sama sekali tidak memerlukan finishing terpisah. Pilihlah sesuai komponen yang ada di hadapan Anda.

## Bagaimana CamCraft mendukung urutan

### Mengubah urutan

Seret sebuah operasi di browser untuk memindahkannya, atau panggil alat MCP `reorder_operation` untuk memindahkan satu operasi ke sebelum atau sesudah operasi lain dalam setting benda kerja yang sama. Keduanya menjalankan perintah yang sama dan dapat dibatalkan, sehingga satu kali undo membatalkan pemindahan tersebut. Memindahkan operasi ke setting benda kerja yang berbeda ditolak: operasi tersebut milik satu setting benda kerja, jadi buatlah operasinya di setting yang dituju.

Urutan disimpan bersama proyek dan merupakan satu-satunya urutan program. Posting membacanya, begitu pula simulasi dan perhitungan bahan sisa, sehingga apa yang Anda lihat di browser adalah apa yang diposting dan disimulasikan. Lihat [Posting](@/guide/check-and-post/posting.md).

### Operasi berikutnya memperhitungkan operasi sebelumnya

Untuk jenis-jenis operasi itu sendiri, lihat [Operasi](@/guide/operations/_index.md).

CamCraft memotong benda kerja secara bertahap ke depan mengikuti urutan program, sehingga sebuah operasi memperhitungkan bahan yang ditinggalkan operasi-operasi sebelumnya:

- **3D Pocket** memiliki opsi **Rest roughing**: rangkaian lintasan penutup bertingkat yang memotong bahan yang masih tersisa dari lintasan per level, dengan setengah langkah.
- Pemeriksaan jangkauan dan pemegang pahat pada **Drill** membaca permukaan yang ditinggalkan operasi-operasi sebelumnya dalam setting benda kerja tersebut. Mengebor setelah pocket dinilai terhadap dasar pocket, bukan permukaan atas asli benda kerja.
- Setting benda kerja yang baru dapat mengambil benda kerjanya dari apa yang ditinggalkan setting sebelumnya, sehingga verifikasi, pemesinan material sisa, dan pemeriksaan fixture pada setting tersebut memperhitungkan komponen yang sudah dikerjakan mesin. Lihat [Membawa benda kerja ke setting benda kerja berikutnya](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Karena itu, memindahkan sebuah operasi dapat mengubah apa yang dilakukan operasi lain. Setelah mengubah urutan, buat ulang (regenerate) operasi-operasi sesudahnya dan periksa hasilnya.

### Penolakan yang bergantung pada urutan

CamCraft memilih menolak daripada memotong dengan program yang buruk (lihat [Membaca penolakan](@/guide/reference/refusals.md)). Sebagian penolakan timbul dari urutan, karena penolakan tersebut menilai pahat terhadap bahan yang masih ada pada titik itu:

- Mata bor yang galurnya tidak mencapai dasar lubang ditolak dengan pesan seperti "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (pahat ... galur menjangkau ... mm - melewati titik itu, tangkai maju dengan asutan ke dalam benda kerja yang belum terpotong (tabrakan)). Karena pemeriksaan ini membaca benda kerja hasil operasi sebelumnya, memindahkan mata bor ke setelah pocket yang menurunkan permukaan dapat menghilangkan penolakan itu, dan memindahkannya ke sebelum pocket dapat memunculkannya kembali.
- Tangkai atau pemegang pahat yang berada di ruang kosong, karena operasi sebelumnya pada setting benda kerja tersebut sudah membuang bahan di sana, tidak dinyatakan melanggar. CamCraft memeriksa ulang setiap vonis pelanggaran tangkai atau pemegang pahat terhadap bahan yang masih disisakan oleh operasi sebelumnya, seperti yang dilakukannya untuk gerakan cepat dan plunge. Vonis tetap berlaku untuk gerakan cepat, gerakan dengan pahat miring, dan gerakan pertama suatu siklus, serta di mana pun bahan hasil operasi sebelumnya tidak dapat dibaca. Pemegang pahat di atas bahan yang masih tersisa tetap ditolak.
- Tap dinilai pada inti ulirnya. Tap yang pitch-nya terlalu kasar untuk menyisakan inti ditolak dengan pesan yang menyebut tap tersebut ("tap leaves no thread core" (tap tidak menyisakan inti ulir)).

Urutan juga dinilai. Tap atau pisau frais ulir (thread mill) dibaca terhadap benda kerja yang disisakan oleh operasi-operasi sebelumnya dalam program: lubang yang belum dibuka cukup dalam oleh operasi sebelumnya pada setting benda kerja tersebut ditolak dengan pesan yang menyebut lubang itu ("the hole at (x, y) is not drilled yet" (lubang di (x, y) belum dibor)). Urutkan spot, mengebor, lalu ulir atau tap, dan gunakan simulasi untuk memastikannya.

Lubang tembus dapat keluar ke ruang kosong di bawah komponen. Jika mata bor menembus sebuah telinga (lug) ke dalam celah, misalnya celah di antara dua telinga clevis atau ruang kosong di bawah bagian yang menggantung, tap atau pisau frais ulir boleh turun ke dalam celah tersebut. Pemeriksaan ini membaca bahan yang benar-benar disisakan oleh operasi sebelumnya di atas lubang, bukan hanya permukaan atas. Benda kerja yang tidak dibuka oleh mata bor mana pun tetap ditolak.

### Simulasi sebagai pemeriksaan

Telusuri **Simulate** langkah demi langkah menurut urutan program sebelum posting, dan gunakan **Deviate** untuk melihat di mana bahan masih tersisa atau di mana program memotong terlalu dalam hingga masuk ke komponen. Urutan yang salah sering kali terlihat di sana lebih dulu: pahat yang memotong udara, lintasan finishing yang bertemu bahu tebal, mata bor yang masuk ke benda kerja yang belum terpotong.

## Contoh pengerjaan

Sebuah pelat kecil, 80 x 50 x 20 mm, dengan sebuah pocket, empat lubang tembus, dan tepi luar ber-chamfer. Draf pertama, sesuai urutan pembuatan operasinya:

| # | Operasi | Alat |
|---|---|---|
| 1 | Chamfer tepi luar | Pisau frais chamfer 90 derajat |
| 2 | Pocket (finishing, kedalaman penuh) | End mill 6 mm |
| 3 | Mengebor empat lubang | Mata bor 8 mm |
| 4 | Ratakan muka atas | Pisau frais muka 50 mm |
| 5 | Pocket (pengkasaran) | End mill 12 mm |

Setelah diurutkan ulang dengan browser (atau `reorder_operation`):

| # | Operasi | Alat |
|---|---|---|
| 1 | Ratakan muka atas | Pisau frais muka 50 mm |
| 2 | Pocket (pengkasaran) | End mill 12 mm |
| 3 | Pocket (finishing) | End mill 6 mm |
| 4 | Mengebor empat lubang | Mata bor 8 mm |
| 5 | Chamfer tepi luar | Pisau frais chamfer 90 derajat |

Mengapa urutan kedua lebih baik:

- Facing dipindahkan ke awal, sehingga setiap kedalaman berikutnya diukur dari bagian atas yang sudah dipotong.
- Pocket dibagi menjadi pengkasaran lalu finishing. Pahat potong yang besar membuang sebagian besar bahan dan yang kecil hanya membersihkan serta melakukan finishing, alih-alih pahat kecil mengerjakan semuanya.
- Lubang dikerjakan setelah pocket, sehingga mata bor tidak terganggu oleh dinding pocket yang masih kasar dan panjang jangkauannya diperiksa terhadap permukaan yang sekarang ada.
- Chamfer dikerjakan paling akhir, setelah muka atas dan tepi pocket yang di-chamfer selesai dikerjakan, sehingga tidak ada lintasan berikutnya yang meninggalkan burr padanya.
- Pahat besar dijalankan lebih dulu, dan finishing yang halus dijalankan terakhir.

Untuk beralih dari daftar pertama ke daftar kedua, pindahkan "Ratakan muka atas" dan pocket pengkasaran ke paling atas, kemudian pocket finishing dan operasi mengebor, lalu "Chamfer tepi luar" ke paling akhir. Setelah itu, lakukan simulasi dan periksa hasilnya sebelum posting.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

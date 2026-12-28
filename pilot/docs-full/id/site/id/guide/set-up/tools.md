+++
title = "Pahat dan pustaka pahat"
description = "Buat pahat, atur pemegang pahat dan nomor pahat, serta pertukarkan pustaka pahat CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

<a id="create-and-edit-a-tool"></a>

## Membuat dan mengedit pahat

Buka {{ <icon name="tools" /> }} **Tools** di sisi kiri ribbon. Pilih **New...**, lalu **New tool…**, beri pahat nama yang unik, dan pilih jenisnya. Masukkan nilai pemotong, galur, shank, pemegang pahat, putaran, dan kecepatan pemakanannya. Pilih **Add tool** untuk menyimpannya.

**Tools** membuka jendela **Tool library** yang terpisah, bukan panel dok. Anda dapat membiarkannya terbuka di samping viewport sementara Properties menampilkan subjek lain. Tab dok Tool library yang lama sudah tidak ada. **View > Tool library…** juga membuka jendela ini. Pada **Cutting tools**, pilih **Document** untuk pahat milik pekerjaan atau **Catalog** untuk pahat bawaan. Filter jenis dan nama pahat berlaku untuk kedua sumber. **My library** menampilkan komponen pahat milik Anda sendiri (lihat [Komponen dan susunan pahat](#tool-components-and-stacks)).

Jendela ini memiliki satu header dan satu footer pada setiap halaman. Header berisi tombol untuk kembali, nama halaman, serta tab **Cutting tools** dan **Holders**. Footer menampilkan petunjuk dan tombol-tombol halaman: **Close** pada daftar, atau **Duplicate**, **More**, **Revert**, dan **Apply** pada pahat yang terbuka. Pahat baru memiliki **Cancel** dan **Add tool** di sana.

**Duplicate** dinonaktifkan selama editor menyimpan draf yang belum Anda terapkan: kolom isian pahat, pilihan pemegang pahat atau garis kontur Custom holder, bodi yang diimpor atau ditempatkan ulang, atau susunan komponen yang berbeda dari yang tersimpan. Teks yang muncul saat penunjuk diarahkan menyebutkan setiap draf dengan perubahan yang belum diterapkan. **Apply** menyimpan semuanya. Klik pada tombol yang nonaktif tidak melakukan apa pun dan draf tetap ada. Setelah Anda menerapkan draf, Duplicate berfungsi kembali. **Export…** dan **Save to My tools** di bawah **More** menunggu dengan alasan yang sama: keduanya menulis pahat yang tersimpan, bukan nilai yang Anda ketik.

Daftar pahat memiliki satu baris header dengan satu kotak pencarian, **Search tools**. Pencarian membaca nama, jenis, diameter, pemegang pahat, nomor pahat, nomor komponen, dan vendor. Header menampilkan "N of M tools". Bilah di sisi kiri menampilkan setiap kategori pahat. Daftar ini memiliki kolom **Recipes** dan kolom **in document**.

Klik judul kolom untuk mengurutkan daftar: klik pertama mengurutkan A ke Z, klik berikutnya Z ke A, dan klik ketiga kembali ke urutan daftar semula. Judul kolom dari **T** hingga **Recipes** dapat mengurutkan; kolom gambar dan kolom tanda tidak. Pengurutan hanya mengubah tampilan: tidak mengubah pahat apa pun dan tidak menambahkan apa pun ke Undo.

Dalam daftar Document, kolom **Holder** menunjukkan pemegang pahat mana yang dimiliki suatu pahat:

| Pemegang pahat | Pahat memiliki | Panjang ukur |
|---|---|---|
| Sebuah nama, misalnya "BT40 ER32 x 115" | pemegang pahat dari pustaka | panjang ukur ditambah panjang tonjolan pahat |
| **Drawn** | profil pemegang pahat yang digambar | **Unknown** |
| **Body** dan nama file | bodi yang diimpor | **Unknown**, atau tanda strip untuk bodi bubut |
| **Assembly** | susunan komponen | tanda strip: buka pahat untuk melihat susunannya |
| **No holder** | tanpa pemegang pahat | tanda strip |

Profil yang digambar dan bodi yang diimpor tidak menyatakan panjang ukur, dan CamCraft tidak menebaknya dari garis kontur. Arahkan penunjuk ke sel Holder untuk melihat apa yang digunakan oleh pemeriksaan tabrakan. Untuk pahat frais dengan **No holder**, pemeriksaan itu menggunakan silinder pemegang pahat dari dimensi pahat, dan teksnya memberikan ukurannya.

Untuk mengubah pahat dokumen di jendela ini, pilih pahat itu di daftar Document lalu pilih **Edit...**. Pahat mengisi seluruh jendela, dengan gambarnya di samping kolom-kolom isian; **‹ List** kembali ke daftar. Kolom-kolom isian berada dalam bagian **Tool**, **Geometry**, **Holder**, **Cutting data**, dan **Details** (grup bahan dan data katalog). Ubah kolom-kolomnya dan pilih **Apply**: angka, pemegang pahat, dan nama merupakan satu langkah undo. Jika salah satunya ditolak, tidak ada yang disimpan dan setiap nilai yang diketik tetap ada. Ketika Anda meninggalkan pahat melalui **‹ List**, halaman lain, atau **Close**, perubahan Anda juga diterapkan. **Revert** membuangnya. Jendela menyimpan drafnya sendiri; mengetik di sana tidak menimpa draf Properties yang terpisah. Memilih pahat di jendela tidak mengalihkan sasaran Properties.

Pahat yang terbuka menampilkan nama, nomor pahat, jumlah mata potong, sudut heliks, bahan pahat, dan pemotongan tengah. Halaman ini juga menampilkan tonjolan pahat (stick-out) dan panjang ukur yang diperoleh darinya. Pemeriksaan rentang pencekaman memberi tahu Anda jika shank berada di luar rentang pencekaman pemegang pahat. Tonjolan pahat mengikuti panjang pahat di luar pemegang pahat (galur dan shank digabung) sampai Anda mengetik ukuran Anda sendiri. Tonjolan tidak pernah boleh lebih panjang daripada panjang tersebut: halaman memberitahukannya ketika pahat yang lebih pendek memperkecil tonjolan itu. Tampilan bawaannya adalah gambar samping pahat sesuai skala.

Saat Anda menambahkan pahat pada mesin yang memiliki kantong pahat yang dicadangkan, jendela ini menampilkan nomor pahat berikutnya yang sama dengan yang diberikan oleh **Add tool**. Mesin yang semua kantong probe-nya sudah terpakai mendapat penolakan yang menyatakan apa yang harus dilakukan. Jika putaran pahat berada di luar rentang spindel mesin yang terpasang, jendela ini dan alat MCP `add_tool` langsung memberi peringatan. Pemeriksaan mesin menyebutkan cara memperbaikinya: edit putaran pahat, atau terapkan data pemotongan.

Anda tetap dapat memilih pahat dokumen di browser untuk mengedit pengaturannya di Properties. **Edit tool shape** membuka jendela bentuk yang sudah ada; jika Properties menampilkan pahat lain, Properties lebih dulu berpindah ke pahat ini untuk pengeditan bentuk. Pengeditan dan impor masuk ke riwayat undo. Perubahan geometri dapat membuat operasi yang menggunakan pahat tersebut menjadi usang. Jalankan Generate lagi untuk operasi tersebut sebelum melakukan posting.

Sumber **Catalog** di jendela pustaka pahat menyediakan pahat bawaan. Pilih **Add** di samping entri yang tersedia untuk menyalinnya ke dalam dokumen. Salinan tersebut kemudian dapat diedit. Bagian **Details** pada editor menyimpan grup bahan, nomor komponen, vendor, lapisan (coating), dan catatan; sudut heliks ada di bagian **Geometry**. Data ini ikut terbawa bersama pahat di dalam proyek dan di dalam pustaka. Impor mencocokkan pahat berdasarkan nama, bukan berdasarkan nomor komponen.

Sebuah tap menyimpan arah putarnya. Editor tap memiliki kotak centang **Left-hand tap**. Petunjuk pada baris tersebut menyatakan bahwa post yang tidak mendeklarasikan `leftHandTapping` menolak tap ini saat posting. Pahat yang lebih lama adalah pahat kanan. Post Haas menulis rigid tap kiri sebagai G74 dengan M04. Setiap post bawaan lainnya tidak menulis siklus tapping kiri, sehingga CamCraft menolak tap kiri pada post tersebut saat posting, sebelum file NC apa pun ditulis. Pesannya menyebutkan nama operasi: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Keluaran untuk pahat kanan tidak berubah. Arah putar ikut terbawa bersama pahat di dalam proyek, pustaka pahat, dan undo.

Sebuah pemotong juga menyimpan arah putarnya. Setiap jenis pahat yang memutar spindel memiliki baris **Left-hand cutter (M4)**. Pemotong kiri menghasilkan `M4` saat posting. Post yang tidak dapat membalik putaran spindel menolak pemotong kiri dengan menyebutkan namanya, saat pembuatan dan saat posting. Perubahan arah putar membuat operasi yang menggunakan pahat tersebut menjadi usang. Proyek dengan pemotong kiri memerlukan file proyek versi 83 atau yang lebih baru.

Pilih **Edit tool shape** untuk membuka `Tool shape: <name>`. Pustaka pemegang pahat berada paling awal, diikuti tab **Body** dan **Profile**. Impor bodi dan profil yang digambar diedit di sana; Properties tetap memuat pengaturan pahat. **Close** menutup jendela bentuk dan tetap mempertahankan pahat.

Pratinjau samping menggambar pita-pita pemegang pahat yang digunakan oleh pemeriksaan tabrakan. Untuk pemegang pahat bawaan mesin yang belum Anda ubah, pratinjau ini menyertakan batas minimum konservatif berupa silinder parameter yang digunakan oleh pemeriksaan. Tampilan bodi 3D muncul selama tombol Pick aktif untuk memilih ujung atau sumbu.

Pratinjau 3D pada jendela pustaka pahat menggambar galur heliks pada setiap pahat yang memiliki bagian pemotong: frais end, ball, dan bull nose, frais tirus (chamfer), pemotong keyseat, T-slot, dovetail, dan lollipop, frais bentuk, frais ulir, mata bor spiral, dan tap. Jumlah galur dan sudut heliks diambil dari pahat. Pahat bubut, probe, elektroda, serta pahat sinar (beam) dan kawat tetap menggunakan model putar polos. Galur hanya berupa gambar: pemeriksaan tabrakan, gouge, dan verifikasi, simulasi, serta lintasan pahat tetap menggunakan selubung putar penuh dari pahat. Tema mewarnai pemegang pahat, shank, dan galur dengan kunci `tool_model_holder`, `tool_model_shank`, dan `tool_model_flute`.

**Waterjet nozzle** adalah jenis alat potong untuk mesin waterjet (lihat [Jenis mesin](@/guide/check-and-post/machines.md)).

**Pemotong T-slot, keyseat, dan dovetail** memotong undercut, dengan operasi [Undercut Alur](@/guide/operations/operations-2d.md#slot-undercut). Diameternya adalah diameter kepala, panjang bagian pemotongnya adalah tinggi kepala, sedangkan diameter dan panjang shank adalah diameter dan panjang leher. Dovetail juga memiliki **Flank angle**, yaitu sudut antara muka bawahnya dan sisi sampingnya, serta **Corner radius**, yaitu radius sudut ujungnya. Kepala paling lebar berada di ekuator sudut tersebut, satu radius sudut di atas ujung; radius sudut 0 berarti sudut tajam. Geometri undercut, pemeriksaan gouge, dan simulasi benda kerja membaca radius sudut tersebut, dan editor pahat menampilkannya.

**Lollipop cutter** memiliki kepala bola pada leher yang lebih kecil. Diameternya adalah diameter bola. Panjang bagian pemotong menyatakan tempat leher meninggalkan bola, bukan tinggi bola: bola berlanjut sampai setinggi satu diameter di atas ujung. Bola 10 mm dengan leher 4 mm menerima panjang bagian pemotong dari 5 mm sampai sekitar 9.583 mm; panjang bagian pemotong 10 mm ditolak. Diameter dan panjang shank adalah diameter dan panjang leher, dan pemotong yang dinyatakan harus mencakup seluruh bola. Pemeriksaan gouge dan simulasi benda kerja menilai seluruh bola.

**Centre cutting** menyatakan apakah pemotong dapat melakukan plunge ke dalam bahan. Atur sesuai spesifikasi pahat yang sebenarnya. Pahat pembubutan juga memiliki pengaturan orientasi atau sudut yang di-touch off. Pengaturan ini menjelaskan titik yang di-touch off pada mesin; lihat [Pembubutan](@/guide/operations/operations-turning.md).

### Pahat bubut di katalog

Lima pahat bubut pada katalog bawaan (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60`, dan `TD-1732-60`) menyatakan karbida sebagai bahan pahatnya, sehingga saran parameter pemotongan tersedia untuk pahat-pahat tersebut. `TN-1600-0R8` mulai pada 2500 rpm, yang berada di dalam batas spindel Tormach 15L Slant-PRO, sehingga operasi facing pertama pada mesin tersebut dapat di-posting.

## Parameter pemotongan untuk kayu dan plastik

Pada tab **Feeds** sebuah operasi, buka **Cutting data** dan pilih **Workpiece material**. Pilihannya mencakup **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)**, dan **HDPE**. Daftar ini juga memuat logam **Copper (C11000)**, dengan baris parameter pemotongannya sendiri. Nyatakan juga **Tool material** dan **Flutes** pahat. Saran tersebut menampilkan kecepatan potong, pemakanan per gigi, rpm spindel, dan kecepatan pemakanan. **Apply suggestion** menulis nilai spindel dan kecepatan pemakanan sebagai satu perubahan yang dapat di-undo; terapkan atau kembalikan dulu pengeditan lain di halaman operasi.

Misalnya, untuk pocket pada plywood dengan end mill karbida, pilih Plywood, Carbide, dan jumlah mata sayat pemotong yang sebenarnya. Baca rpm dan kecepatan pemakanan yang disarankan serta catatan batas mesin, jika ada, sebelum menerapkannya. Tabel bahan router menggunakan diameter pemotong untuk memilih pemakanan per gigi. Batas spindel mengubah rpm yang disarankan dan menghitung ulang kecepatan pemakanan pada rpm tersebut untuk mempertahankan pemakanan per gigi; tampilan hasil memberi tahu jika hal itu dilakukan. Ini adalah saran awal: periksa terhadap spesifikasi pemotong dan mesin.

Bahan, bahan pahat, atau jumlah mata sayat yang belum diisi menghasilkan **No suggestion** beserta alasannya. Isikan masukan yang disebutkan; CamCraft tidak menebaknya. Grup **Cutting data** pada editor pahat juga memiliki **Add material row** untuk menyimpan rpm dan kecepatan pemakanan Anda sendiri untuk setiap bahan. **Apply** menyimpan baris-baris tersebut. Bahan yang berulang, atau rpm atau kecepatan pemakanan yang tidak positif, ditolak dengan menyebutkan nama pahat. Baris-baris dan pilihan bahan ikut terbawa bersama proyek.

## Resep

Di jendela pustaka pahat, bagian **Cutting data** pada pahat yang terbuka memuat satu resep untuk setiap bahan yang dikerjakan. Resep adalah putaran spindel dan kecepatan pemakanan pahat untuk bahan tersebut. Bagian ini menjelaskannya di bagian atas. Baris bahan benda kerja diberi tanda bintang. Setiap baris juga menampilkan kecepatan potong dan pemakanan per gigi yang diperoleh dari putaran dan kecepatan pemakanannya.

- **Add material…** menambahkan baris untuk bahan yang belum memiliki baris pada pahat tersebut.
- **Suggest feeds and speeds** mengisi sebuah baris dari tabel parameter pemotongan.
- **Copy recipes from tool…** menyalin baris-baris dari pahat lain.

Pilih **Apply** untuk menyimpan baris-baris tersebut. Periksa setiap nilai yang disarankan terhadap spesifikasi pemotong dan mesin.

<a id="holders-and-profiles"></a>

## Pemegang pahat dan profil

Pahat frais tanpa bodi khusus menggunakan silinder pemegang pahat yang ditentukan oleh diameter dan panjangnya. Tab **Profile** pada editor menyediakan **Draw holder** dan **Draw cutter**. Profil pemegang pahat khusus berupa tabel posisi aksial, radius, dan radius busur opsional. Pilih **Apply profile** untuk menyimpannya. **Draw cutter** mengedit garis kontur pemotong, leher, dan shank; pilih **Apply cutter** untuk menyimpan garis kontur tersebut.

**Holder library** di bawah profil pemegang pahat menyediakan pemegang pahat bawaan BT30, BT40, CAT40, Tormach TTS, dan shank lurus. Pilih **Library holder**, atur panjang gauge dan proyeksi, lalu pilih **Apply holder**. Panjang gauge diukur dari garis ukur spindel sampai hidung pemegang pahat. Proyeksi diukur dari ujung pahat sampai hidung pemegang pahat. Pemilih memeriksa bahwa shank pahat pas dengan penjepit yang dipilih. Pahat menyimpan pemegang pahat yang diterapkan berdasarkan nama pustakanya, dan Properties menampilkan diameter dan panjang pemegang pahat dari entri tersebut. Tabel profil menampilkan garis konturnya. Jika Anda mengedit sebuah titik dan memilih **Apply profile**, pemegang pahat tersebut menjadi profil khusus.

Pemegang pahat pustaka adalah sebuah referensi: nama entri, panjang gauge, dan proyeksinya ikut terbawa bersama pahat. Karena itu, entri pustaka yang telah diperbaiki juga berlaku bagi pahat yang merujuk namanya. Entri yang tidak dikenal atau kesesuaian yang tidak valid ditolak dengan menyebutkan namanya; CamCraft tidak menggantinya dengan pemegang pahat lain. Menerapkan garis kontur yang tidak diubah mempertahankan referensi. Mengedit sebuah titik menjadikannya khusus.

**Perubahan file yang tidak kompatibel:** referensi pemegang pahat memerlukan format proyek versi 70 atau yang lebih baru, dan `.camtools` versi 4 atau yang lebih baru. Build lama yang hanya mendukung proyek versi 69 atau pustaka pahat versi 3 menolak file yang lebih baru ini. Salinan pemegang pahat lama yang tersimpan sebagai profil yang digambar dimuat sebagai profil khusus dengan garis kontur yang sama. Silinder pemegang pahat yang lama mempertahankan dimensinya sendiri; keduanya tidak diubah secara diam-diam menjadi referensi pustaka.

Pustaka pemegang pahat kini memiliki lebih banyak tirus dan pemegang pahat:

- Pemegang pahat HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40, dan router ISO30, masing-masing dengan cekam kolet ER dan pemegang Weldon berpengunci samping. Setiap tirus HSK juga merupakan dudukan spindel yang dapat disebutkan oleh file mesin.
- Pemegang pahat BT50 dan CAT50 dengan hidung ER dan Weldon.
- Pemegang pahat SK50 (ER16 sampai ER50, Weldon), dan cekam kolet ER50 pada tirus BT40, CAT40, SK40, BT50, CAT50 dan SK50.
- Cekam shrink-fit DIN 69882-8 pada setiap tirus kecuali TTS, HSK-A125 dan HSK-E25. Pemilih mengelompokkannya sebagai satu entri "<taper> Shrink", misalnya "HSK-A100 Shrink".
- Cekam ekspansi hidraulik pada HSK-A63, untuk lubang 6 sampai 32 mm. Pemilih menampilkan satu baris, "HSK-A63 Hydraulic". Bodinya digambar sebagai satu silinder lurus yang lebih lebar daripada cekam sebenarnya, sehingga pemeriksaan cenderung ke arah yang aman.
- Kolet ER bawaan dari ER11 sampai ER40. Sebuah cekam ER bawaan, sebuah kolet dan sebuah pahat solid bawaan membentuk satu susunan pahat.

Tab **Holders** pada jendela Tool library membuka halaman **Holders**. Kotak pencariannya, **Search taper, clamp, size or name**, membaca tirus, klem, ukuran dan nama. Pemegang pahat pustaka berada dalam satu bagian yang dapat dilipat untuk setiap tirus; pemegang pahat buatan Anda sendiri berada dalam daftar tersendiri. Klik sebuah pemegang pahat, atau tekan Enter atau Space pada baris yang terfokus, untuk melihat datanya dan pahat yang menggunakannya. Pemegang pahat bawaan tidak dapat diedit. Pilih **Copy as user holder** untuk membuat pemegang pahat yang dapat Anda edit. Pemegang pahat buatan pengguna terbuka dalam formulir: tirus, klem, rentang penjepitan, panjang gauge dan diameter. Sebuah gambar kerja menampilkan hidung spindel dan rentang shank. **Apply** memperbarui setiap pahat yang menggunakan pemegang pahat tersebut dalam satu langkah urungkan. CamCraft menolak pengeditan yang merusak kesesuaian suatu pahat, dan menyebutkan nama pahat itu.

Di formulir, **Body diameter** adalah bagian baja terlebar dari bodi di bawah flens. Hanya pemegang pahat shrink-fit yang dapat mengedit nilai ini: bodi ER atau Weldon selebar hidungnya, jadi edit **Nose diameter** pada jenis tersebut. **Largest diameter** hanya dapat dibaca dan menampilkan nilai dari gambar kerja: flens atau bodi, mana yang lebih lebar. Pemegang pahat shrink-fit yang bodinya tertutup oleh flens tidak dapat dibaca kembali dengan bodi yang lebih kecil daripada bajanya: formulir dan alat MCP `edit_user_holder` menolaknya dengan menyebutkan namanya, atau pemegang pahat tersebut terbuka di editor komponen.

**Export…** menulis pemegang pahat buatan pengguna dari dokumen ke file pemegang pahat (`.camcomponents`). **Import…** membaca file seperti itu dan menambahkan pemegang pahatnya sebagai pemegang pahat buatan pengguna di dokumen, dalam satu langkah urungkan. Alat MCP `export_holders` dan `import_holders` melakukan hal yang sama.

Formulir pemegang pahat buatan pengguna juga dapat mengedit garis kontur titik demi titik. **Edit outline…** membuka kisi **Outline points**: satu baris untuk setiap titik, dengan **Height** dan **Radius** dalam mm, serta ikon tempat sampah untuk menghapusnya. **Add point** menambahkan satu baris, dan **Cancel outline** membatalkan pengeditan. Setiap sel menerima panjang dari 0 sampai 1000 mm; nilai yang bukan panjang, atau berada di luar rentang tersebut, ditolak dengan menyebutkan nama sel (misalnya "Point 3 radius must be from 0 to 1000 mm") dan tidak mengubah apa pun. Kedua titik pada sumbu, dan titik mana pun yang jika dihapus akan menyisakan kurang dari tiga titik, tidak memiliki ikon tempat sampah. **Apply outline** juga mengambil nilai yang masih Anda ketik; tindakan ini merupakan satu langkah urungkan dan memperbarui setiap pahat yang menggunakan pemegang pahat tersebut. **Import model (STEP)…** mengambil garis kontur dari file `.step` atau `.stp`. Untuk pemegang pahat yang menjepit (kolet ER, lubang Weldon atau lubang shrink-fit), garis kontur harus mencakup pemegang pahat dari muka hidung sampai garis ukur, dan sepanjang rentang itu radiusnya harus lebih besar daripada radius shank terbesar yang dijepit pemegang pahat tersebut. Garis kontur atau bodi STEP yang berada di dalam lubang yang dijepitnya ditolak dengan menyebutkan namanya, beserta tinggi dan radiusnya, dan tidak ada yang diterapkan. Kedua tombol dinonaktifkan selama ada perubahan pada kolom isian yang belum diterapkan.

Periksa dimensi terhadap rakitan yang sebenarnya. Entri pustaka tidak mengukur pemegang pahat yang terpasang di mesin Anda.

<a id="imported-and-modular-tool-bodies"></a>

## Bodi pahat impor dan modular

Tambahkan pahat sebelum mengimpor bodi. Pada **Body**, pilih **Import body…** lalu pilih model pemegang pahat atau model rakitan berformat STEP, STL atau OBJ. Untuk pahat spindel, atur **Tool axis (model direction, tip to spindle)** dan **Tip offset (model origin above the tip)**. **Pick tip** dan **Pick axis** dapat menentukan keduanya dari pratinjau. Pilih **Apply body** untuk menyimpan penempatan. Memutar pandangan, zoom dan pemilihan titik mengubah pratinjau sampai diterapkan.

Pemegang pahat pembubutan menggunakan arah radial dan arah spindel serta sebuah titik ujung dalam kerangka pembubutan. Pahat bubut dalam dapat memilih kerangka bodinya. Periksa pratinjau dan pengaturan zona sisipan, jika ada, sebelum menerapkan bodi.

Bodi impor dapat berisi beberapa bagian modular. Bagian **Assembly** mencantumkan setiap bagian modular beserta sistem koordinat bernamanya. Pilih **Attach piece…** untuk menambahkan adaptor atau unit penjepit berformat STEP, STL atau OBJ. Kolom **Target CSYS** dan **Piece CSYS** yang kosong meminta mate otomatis antara pasangan ISO 13399 `MCS` dan `CSW` yang unik. Untuk menyelesaikan mate yang ambigu, pilih **Target piece** dan masukkan nama kedua sistem koordinat. Daftar bagian modular menggunakan indeks yang dimulai dari nol. **Remove** menghapus satu bagian modular sebagai perubahan yang dapat diurungkan; perintah ini tidak dapat menghapus bagian modular terakhir.

STL dan OBJ tidak membawa sistem koordinat STEP bernama. Jika perakitan otomatis tidak memiliki kerangka yang sesuai, gunakan model STEP bernama yang sesuai atau opsi penempatan eksplisit yang tersedia melalui [MCP](@/guide/automate/mcp.md). CamCraft menolak mate yang hilang atau ambigu, bukan menebaknya. Bodi gabungan disimpan bersama proyek dan pustaka pahat.

**Clear body** menghapus bodi yang telah diterapkan. Pahat frais kemudian kembali ke silinder pemegang pahatnya. Pahat pembubutan tanpa bodi tidak memiliki pemegang pahat yang dinilai. Baca peringatan operasi dan [penolakan](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Komponen dan susunan pahat

Sebuah pahat dapat dibangun dari komponen: misalnya pemegang pahat, kolet dan bodi pemotong, atau pemegang pahat bubut dan sisipan. Daftar komponen yang membangun sebuah pahat adalah susunan komponennya. Dokumen menyimpan tabel komponen bersama. Pengeditan satu komponen memperbarui setiap pahat yang menggunakannya dalam satu langkah urungkan, dan operasi yang memakai pahat tersebut menjadi Stale. CamCraft menolak, dengan menyebutkan namanya, penghapusan komponen yang digunakan suatu pahat, dan susunan yang komponennya tidak cocok.

CamCraft membaca kode sisipan ISO 1832 dan kode pemegang pahat ISO 5608. CamCraft memeriksa bahwa sisipan cocok dengan dudukan pemegang pahat dan bahwa shank cocok dengan kopling. Setiap ketidakcocokan memiliki alasan yang disebutkan.

Di jendela Tool library:

- Tab **Tool** menampilkan **Component stack** dari pahat. **Apply stack** menerapkannya sebagai satu langkah urungkan. **Detach to standalone tool** mempertahankan pahat tanpa tautannya ke komponen.
- Susunan menampilkan panjang gauge, diameter potong dan radius sudut dari seluruh susunan. **Swap** memasang komponen yang cocok sebagai pengganti satu komponen, dalam satu langkah urungkan.
- Sumber **My library** menampilkan pustaka komponen Anda dan tabel komponen dokumen. **Show compatible parts** hanya menampilkan komponen yang cocok dengan komponen yang dipilih.
- Editor komponen mengedit nama, kode sisipan dan panjang gauge pemegang pahat. **Apply** di editor ini memperbarui setiap pahat yang dibangun dari komponen tersebut, dalam satu langkah urungkan.

Pisau frais muka dan end mill dengan sisipan yang dapat diganti dan banyak dudukan mengambil seluruh data pahatnya dari komponen dokumen: jumlah mata sayat, panjang bagian pemotong, pemotongan tengah, bahan pahat dan baris data pemotongan. Satu pengeditan pada sisipan bersama memperbarui setiap pahat tersebut.

Pahat bubut dalam di dalam selongsong VDI dengan lubang bulat atau lubang Weldon juga membangun pahat pembubutan. Susunan dipasang pada stasiun aksial, orientasinya diturunkan dari arah kanan/kiri dudukan dan sisipan, dan pahat bubut dalam bertumpu pada penahan lubang yang ditetapkan selongsong, atau berada pada overhang yang ditetapkan untuknya. Overhang tersebut adalah nilai **Stick-out** pada baris pahat bubut dalam itu: jarak dari muka hidung lubang ke titik potong. Ini juga berlaku pada lubang tembus tanpa penahan; penahan yang ditetapkan dalam hal ini hanya membatasi seberapa dalam pahat bubut dalam dapat masuk. Overhang yang ditetapkan lebih diutamakan daripada penahan lubang, dan adaptor di dalam lubang juga dapat menetapkannya. Nilai susunan menampilkan overhang dan rasionya terhadap diameter pahat bubut dalam. Pita jarak bebas dibaca pada bodi seluruh susunan, selongsong dan pahat bubut dalam bersama-sama, dengan pahat bubut dalam pada overhang yang ditetapkan. Overhang yang bernilai 0 atau kurang, yang tidak menyisakan shank di dalam lubang, atau yang mendorong shank melewati penahan lubang ditolak dengan menyebutkan namanya. Lubang yang tidak searah dengan sumbu selongsong, blok VDI, dan susunan yang salah satu komponennya memiliki bodi bubut sedangkan komponen lain tidak memilikinya ditolak dengan menyebutkan namanya; lihat [Membaca penolakan](@/guide/reference/refusals.md).

CamCraft juga memberi peringatan, tanpa memblokir apa pun, bila batang atau adaptor di dalam lubang bulat atau Weldon menonjol lebih dari 4 x diameter tangkainya (D), atau bila kurang dari 3 x D tangkainya yang terjepit di dalam lubang. Ini adalah limit anjuran yang dinyatakan CamCraft untuk pahat bubut dalam dari baja. Susunan menampilkan peringatan tersebut (misalnya "overhang 4.6 x D exceeds 4 x D"), dan balasan MCP `get_tool_assembly` memberikan daftar `warnings` pada dudukan itu. Tangkai yang diameternya tidak diketahui tidak mendapat peringatan. Periksa limit dari pembuat batang yang sebenarnya untuk batang Anda.

Pahat pembubutan dapat dibuat dari pemegang pahat lathe atau pahat bubut dalam dan sebuah sisipan. **Component stack** menawarkan pemegang pahat lathe dan sisipan yang cocok dengannya. Bagian ini menampilkan radius pojok, orientasi, dan lingkaran dalam. Susunan komponen memberikan ujung pusat-nose, orientasi (1 sampai 8), radius pojok, dan satu bodi jarak aman untuk seluruh susunan. Pengeditan sisipan memperbarui setiap pahat yang memakainya.

Proyek menyimpan tabel komponennya dan susunan komponen setiap pahat (versi file proyek 84). Komponen Anda sendiri berada di pustaka komponen pengguna, `components.camcomponents`, di samping pemegang pahat dan pahat awal bawaan. **Save to My library** menambahkan komponen ke pustaka itu. Perubahan di pustaka baru masuk ke proyek hanya bila Anda memilih **Sync from library**, yang merupakan satu langkah undo. Membuka proyek tidak pernah menerapkan perubahan pustaka dengan sendirinya.

Pustaka komponen juga menyimpan data pahat frais dari sebuah komponen dan data kerja dari sebuah sisipan, sebagai entri opsional. **Sync from library** menyalin nilai yang dinyatakan entri pustaka ke dalam dokumen, melalui pengeditan komponen yang sama dan dalam satu langkah undo bersama pahat yang bergantung padanya. Entri pustaka lama yang tidak memuat suatu bidang mempertahankan nilai dari dokumen. Pustaka tetap menolak bodi lathe dan rekaman mesh.

**My library** menampilkan "My library is empty" (pustaka saya kosong) dan menyebutkan path tempat penyimpanan pertama akan membuat file tersebut, sampai file itu ada. **Change location…** pada baris itu membuka pemilih folder dan memindahkan **My library** ke folder yang Anda pilih; **Default location** mengembalikannya. Pilihan ini tetap tersimpan setelah dimulai ulang. CamCraft memeriksa folder baru lebih dahulu: path relatif, folder yang tidak ada, atau file pustaka di sana yang tidak dapat dibaca ditolak dengan "My library location not changed: ..." (lokasi pustaka saya tidak diubah) dan tempat lama tetap dipakai. Folder baru tanpa file pustaka mendapat salinan entri Anda sendiri; file lama tidak disentuh.

**Body from file…** di editor komponen menetapkan bodi komponen dari file STEP, STL, atau OBJ, sebagai satu langkah undo yang di dalamnya setiap pahat yang dibuat dari komponen itu diturunkan ulang. Pilih penilai bodi, Spindle (spindel) atau Lathe. File STEP membawa frame ISO 13399-nya sendiri; untuk file STL atau OBJ, grup **Mesh body** meminta nama, titik nol, sumbu Z, dan sumbu X untuk setiap frame (**Add frame**, **Remove frame**). Grup ini menampilkan nama file dan frame yang tersimpan sebagai teks hanya-baca. Penolakan ditampilkan di baris kesalahan editor dengan awalan "mesh body not set:" (bodi mesh tidak ditetapkan). Pengeditan bodi secara manual menghapus rekaman file tersebut. Pada versi peramban, tombol ini dinonaktifkan, sebagaimana **Attach piece…**.

Agen memakai perintah yang sama melalui `list_tool_components` dan alat lain dari [MCP](@/guide/automate/mcp.md).

## Resep obor plasma

Obor plasma dapat membawa resep parameter pemesinan untuk suatu bahan dan satu nilai ketebalan pelat yang persis. Resep menyimpan kecepatan pemakanan potong, lebar kerf, serta data pelubangan dan ketinggian yang opsional. Proyek, pustaka pahat, dan definisi pahat MCP mempertahankan baris-baris ini. Halaman pahat mempertahankannya, tetapi belum menampilkannya sebagai baris bahan biasa atau menyediakan editor resep.

Resep yang tersimpan belum mengubah operasi atau program hasil post. Lihat [Resep obor yang tersimpan](@/guide/operations/operations-plasma.md#stored-torch-recipes) untuk bidang, validasi, dan batasan saat ini.

## Impor dan ekspor

**Export library…** menulis semua pahat dokumen ke file `.camtools`, tabel pahat `.csv` Tormach PathPilot, atau pustaka `.TCM` Hurco WinMax (dipilih melalui filter penyimpanan atau ekstensi). Jika nama file yang dipilih tidak memiliki ekstensi, CamCraft menambahkan `.camtools`. Format aslinya adalah JSON dengan `format: "camcraft-tools"`, sebuah `version`, `units: "mm"`, dan array `tools` berisi rekaman `{name, definition}`. Penulis file memilih versi yang diperlukan oleh data pahat yang tersimpan; pustaka dengan referensi pemegang pahat memerlukan sekurang-kurangnya versi 4. Pustaka dengan pahat potong kiri memerlukan versi 7. Versi 8 memuat komponen pahat dan susunan pahat. Impor menambahkan komponen pahat dalam langkah undo yang sama dan memakai ulang komponen yang isinya sama. Impor menolak komponen berbeda yang memiliki id yang sama. Panjang dalam `.camtools` tetap dalam milimeter, sekalipun tampilan memakai inci. Nomor pahat kontroler merupakan milik dokumen dan tidak disimpan dalam definisi `.camtools`.

**Import library…** menerima file `.camtools` atau `.json` dalam format asli ini, tabel pahat frais `.csv` Tormach PathPilot, dan pustaka pahat `.TCM` Hurco WinMax. Fitur ini juga menerima array JSON polos berisi rekaman `{name, definition}`, seperti pahat yang didaftar oleh MCP `get_job`. Ekstensi `.json` saja tidak membuat pustaka dari vendor menjadi kompatibel. Format pustaka Fusion dan HSMWorks tidak didukung.

Pilih mode impor sebelum membuka file:

| Mode | Efek |
| --- | --- |
| **Add (rename duplicates)** | Pertahankan pahat yang sudah ada. Lewati pahat yang identik. Ganti nama pahat berbeda yang namanya sudah terpakai menjadi `Name (2)`, lalu akhiran bebas berikutnya. |
| **Update same-named** | Perbarui di tempat pahat yang namanya cocok. Pertahankan nomor kontroler dan referensi operasinya. Tambahkan nama baru. |
| **Replace library** | Perbarui nama yang cocok dan tambahkan nama baru. Hapus pahat dokumen yang tidak ada dalam file, kecuali bila suatu operasi memakainya. |

**Import tool holders** (di **Settings > Tools and import**; menu **Import…** memiliki tautan ke sana) menentukan apakah bodi yang diimpor menyertai pahat. Opsi ini dicentang secara bawaan dan diingat sebagai preferensi pengguna. Dalam mode Add, menghapus centangnya akan menambahkan rekaman pahat saja tanpa bodi. Dalam mode Update atau Replace, menghapus centangnya akan mempertahankan pemegang pahat yang sudah ada di dokumen; file tanpa bodi juga mempertahankan pemegang pahat itu. Pemegang pahat yang dipertahankan harus cocok dengan pahat yang masuk. Perubahan bodi akibat impor dapat membuat operasi menjadi Stale.

Bagian yang sama pada aplikasi desktop memiliki baris **cadmpeg program**: path lengkap konverter cadmpeg untuk file CAD asli. Biarkan kosong untuk mencari di PATH. Path harus absolut; path yang ditolak disebutkan di baris status dan tidak mengubah apa pun. Belum ada format asli yang dikonversi melaluinya.

Seluruh file dan impor yang direncanakan diperiksa sebelum ada perubahan apa pun. Satu impor adalah satu langkah undo. Hasilnya menyatakan pahat mana yang ditambahkan, diganti namanya, dilewati, diperbarui, diganti, atau dihapus, dan pemegang pahat mana yang masuk. Lihat [CLI](@/guide/automate/cli.md) dan [MCP](@/guide/automate/mcp.md) untuk pertukaran data tanpa antarmuka grafis.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tabel pahat mesin (Tormach PathPilot dan Hurco WinMax)

CamCraft mengimpor dan mengekspor tabel pahat kontroler sehingga nomor pahat dan diameter dalam pekerjaan Anda cocok dengan mesin atau simulator Anda tanpa mengetik ulang setiap baris.

### Tormach PathPilot (.csv)

**Membawa pahat dari PathPilot ke CamCraft:**

1. Pada kontroler PathPilot (atau PathPilot Hub), buka tab **Offsets** dan pilih **Export**.
2. Ketik nama file dan simpan file `.csv`. Pada mesin, salin file tersebut ke drive USB dari tab **File**.
3. Di CamCraft, samakan satuan dokumen (**mm** atau **Inches**) dengan satuan mesin PathPilot Anda (atau berikan `"units"` dalam panggilan MCP/skrip).
4. Buka **Tool library**, pilih mode impor (gunakan **Replace library** jika mengganti set pahat yang sudah ada yang memakai nomor `T` yang sama), lalu pilih **Import library…** untuk memilih file `.csv`.

CamCraft membaca nomor pahat (1–1000), diameter, deskripsi, dan token opsional (radius pojok `R:`, panjang bagian pemotong `loc:`, jumlah mata sayat `<n>FL`, bahan, dan nomor `[part]` Tormach) dari setiap baris yang terisi. CamCraft mempertahankan `Description` PathPilot sebagai nama pahat dan melewati slot pahat yang kosong. Nilai `Z offset` PathPilot adalah nilai pengisi dari mesin dan tidak diperlakukan sebagai panjang pahat yang menonjol dari pemegang pahat; nilai `Max RPM` negatif (seperti `-2.0` pada probe) adalah penanda, bukan putaran spindel. Lengkapi bidang yang kosong seperti mata sayat, panjang bagian pemotong, putaran/kecepatan pemakanan, dan geometri pemegang pahat di CamCraft sebelum membuat lintasan pahat.

**Mengirim pahat CamCraft ke PathPilot Hub atau mesin:**

1. Berikan pada setiap pahat nomor kontroler yang ingin Anda post (`1`–`1000`). Saat melakukan post, CamCraft menulis nomor pahat kontroler tersebut sebagai `T<n>` (dan kompensasi panjang `H<n>`).
2. Di **Tool library**, pilih **Export library…** dan simpan dengan ekstensi `.csv` (memakai satuan dokumen yang cocok dengan mesin PathPilot atau profil Hub Anda). CamCraft menulis baris judul `Mill Tool Table` yang wajib ada dan kolom `Tool number,Description,Z offset,Diameter,...` dengan nilai offset nol.
3. Di PathPilot atau PathPilot Hub, buka tab **Offsets**, pilih **Import**, lalu pilih file `.csv` yang diekspor agar simulator atau mesin memuat nomor pahat dan diameter yang sama dengan program `.nc` hasil post Anda. Lakukan touch off atau masukkan kompensasi panjang Z pahat di kontroler sebelum memotong.

### Hurco WinMax (.TCM)

**Import library…** juga membaca pustaka pahat XML `.TCM` Hurco WinMax, dengan mempertahankan nomor pahat, nama, diameter, jumlah galur, panjang galur/pahat, sudut, radius ujung, pitch ulir, nama pabrikan, dan `AbsoluteGaugeLength` (sebagai panjang gauge pemegang pahat). Kode `ToolType` Hurco dipetakan secara ketat ke jenis pahat CamCraft; setiap jenis pahat WinMax yang tidak memiliki jenis padanan di CamCraft (seperti pahat keyseat, dovetail, corner round, atau back spotface) ditolak dengan menyebutkan namanya, bukan ditebak.

**Export library…** dengan ekstensi `.TCM` menulis XML UTF-8 dengan BOM dan akhir baris CRLF yang hanya berisi bidang geometri pahat yang dimiliki CamCraft. Status milik kontrol (`UsedTime`, `Flags`, `GeometryFlags`, dan indeks offset probe) tidak disertakan, sehingga pengimporan ke WinMax tidak mengatur ulang umur pahat atau data probe. Penerimaan file `.TCM` parsial hasil ekspor pada kontrol WinMax 9.01 masih harus diverifikasi di mesin.

Nilai yang dinyatakan file sebagai `AbsoluteGaugeLength` bergantung pada pemegang pahat dari pahat tersebut:

| Pemegang pahat | `AbsoluteGaugeLength` |
| --- | --- |
| Tanpa bodi pemegang pahat | Panjang pemegang pahat milik pahat, sebagaimana dimasukkan pada pahat |
| Pemegang pahat dari pustaka (dipilih, atau bawaan mesin) | Panjang gauge dari pustaka |
| Bodi pemegang pahat bubut (pahat bubut dalam) | Panjang pemegang pahat milik pahat, sebagaimana dimasukkan pada pahat |
| Profil pemegang pahat yang digambar, bodi pemegang pahat impor, susunan komponen | Tidak ada file: ekspor menolak pahat tersebut |

Pemegang pahat yang digambar atau diimpor, atau susunan komponen, tidak menyatakan panjang ukur (gauge length), dan tidak diketahui apa yang dilakukan kontrol WinMax terhadap pahat yang tidak memiliki elemen tersebut. Ekspor menolak pahat seperti itu dengan menyebut namanya dan tidak menulis file. Ekspor pahat itu ke `.camtools`, yang mempertahankan pemegang pahat secara utuh.

Ekspor juga menolak pahat yang diameter pemegang pahatnya tidak dapat dibawa oleh file: impor memberi pahat yang memiliki panjang gauge sebuah pemegang pahat berdiameter dua kali diameter shank, minimal 20 mm. Pemegang pahat yang lebih lebar, misalnya pemegang pahat dari pustaka, ditolak dengan menyebutkan namanya; gunakan `.camtools` untuk mempertahankannya.

## Penomoran pahat

**Tool number** menetapkan nomor pahat pada kontroler mesin. Nol berarti posisi pahat dalam daftar pahat dokumen, dihitung mulai dari satu. Nomor eksplisit harus antara 1 dan 99999. Mesin dapat menyatakan batas kontroler yang lebih kecil (`tooling.max_tool_number`, lihat [Mesin](@/guide/check-and-post/machines.md)); setiap post menolak nomor pahat di atas batas itu. Nomor pahat menjadi sumber word `T` yang di-post dan nomor kompensasi panjang jika post tersebut memakainya. Pahat yang diimpor dari tabel PathPilot `.csv` atau Hurco `.TCM` mempertahankan nomor kontroler dari filenya (`T<n>`), dan pengimporan merupakan satu langkah yang dapat di-undo.

Dua pahat yang berbeda tidak dapat memakai nomor eksplisit yang sama. Pemeriksaan post selanjutnya juga mendeteksi bentrokan antara nomor eksplisit dan nomor otomatis dari posisi dalam daftar. Pemeriksaan ini berlaku untuk pahat yang dipakai pada tiap mesin, termasuk pahat yang dipakai oleh setting benda kerja yang berbeda pada mesin itu. Sebelum melakukan post, berikan nomor yang berbeda-beda dan sesuai dengan tabel pahat pada mesin yang sebenarnya.

## Penolakan yang umum

| Pesan atau kondisi | Tindakan |
| --- | --- |
| `the document has no tools to export` | Tambahkan pahat sebelum mengekspor. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versi yang tidak didukung, atau satuan yang tidak didukung | Gunakan file `.camtools`, PathPilot `.csv`, atau Hurco `.TCM` yang valid. Biarkan baris 1 PathPilot tetap utuh. |
| Sebuah pahat muncul dua kali, tidak bernama, atau memiliki ukuran yang tidak valid | Perbaiki data yang disebutkan namanya. Ukuran harus berhingga dan valid untuk jenis pahatnya. |
| Jenis pahat Hurco tidak memiliki jenis pahat CamCraft | Hapus atau konversikan jenis pahat Hurco tidak didukung yang disebutkan namanya (misalnya keyseat, dovetail, atau back spotface). |
| `tool number T<n> is already '<other>'s` | Gunakan mode **Replace library** atau nomori ulang dahulu pahat dokumen yang bentrok. |
| `nothing to import` | Setiap pahat yang diimpor sudah cocok dengan dokumen. Tidak perlu ada perubahan. |
| `replace would remove tool` | Pertahankan pahat itu di pustaka atau tetapkan pahat lain ke operasi yang disebutkan namanya. |
| Bodi yang dipertahankan atau diimpor tidak pas | Perbaiki Dimensi atau penempatan pahat dan bodi. Impor tidak menerapkan apa pun. |
| Sebuah mate tidak ada atau ambigu | Sediakan frame yang diperlukan, lalu pilih sistem koordinat target dan sistem koordinat piece yang disebutkan namanya. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Gunakan post Haas, yang menulis tap ulir kiri sebagai G74. Pada setiap post lainnya, gunakan tap ulir kanan atau buat ulir dengan cara lain. |
| `would both post as T` | Berikan nomor kontroler yang berbeda kepada kedua pahat yang disebutkan namanya. |

Pemeriksaan ini tidak menggantikan pengukuran, tabel pahat mesin yang benar, atau [uji coba program (proving out)](@/guide/fundamentals/proving-out.md).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=id&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

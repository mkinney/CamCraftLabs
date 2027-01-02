> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Post pekerjaan Agie Classic Cut 2S

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

CamCraft langsung menulis kontur nominal, manifes sumber daya, dan skrip piece. Pekerjaan dibuka dengan nol langkah erosi. Pekerjaan ini meminta baja cold die (bahan 0001), kawat Berco Cut 0.25 mm, dan target hasil permukaan Ra 0.30 µm. Periksa teknologi work yang berlaku pada kontrol yang terpasang sebelum menetapkan langkah pemotongan apa pun. Kontrol menghitung offset dan trim. Pratinjau pusat kawat CamCraft menggunakan celah finishing representatif 0.005 mm.

## Post dari ruang kerja Wire EDM

1. Pasang **AGIECUT Classic 2S (template)** sebagai mesin untuk setting benda kerja. Di editor mesin, buka **EDM** dan tambahkan kondisi dengan ID **AGIE_QN2**, peran **rough**, diameter kawat **0.25 mm**, dan celah pratinjau **0.005 mm**. Terapkan perubahan ini pada mesin yang terpasang. Pilih **Agie Wire EDM (AgieVision)** di pemilih post.
2. Tentukan benda kerja mentah persegi panjang yang sejajar sumbu, berukuran paling besar 350 × 250 mm pada tampak atas. Pilih tebal benda kerja 15, 20, 40, atau 80 mm. Benda kerja dan titik nol kerja secara bersama-sama harus muat dalam rentang tersebut. Verifikasi titik nol kerja yang terpasang dan jarak gerak sumbu yang tersedia pada Agie Control. CamCraft menolak profil yang memiliki batas jarak gerak X atau Y yang dinyatakan, karena pratinjaunya tidak dapat memeriksa seluruh lintasan resident terhadap batas tersebut. Letakkan titik nol kerja pertama, yang tidak diputar, di permukaan atas benda kerja. Posisi XY titik nol ini menentukan koordinat pekerjaan.
3. Gunakan satu benda kerja yang dimodelkan dan buat satu **Wire Contour**. Untuk dua hingga sembilan punch pada benda kerja mentah yang sama, ikuti **Mengelompokkan punch yang di-capture** di bawah. Untuk bukaan die, ikuti **Memilih bukaan die** di bawah. Untuk dua bukaan pada satu pelat, ikuti **Mengelompokkan dua bukaan die pada satu pelat** di bawah. Untuk punch, pilih model punch secara lengkap. Gunakan punch dengan sisi lurus, dinding vertikal, dan ujung datar pada bidang benda kerja. Muka bersudut didukung. Sisakan sedikitnya 0.4 mm benda kerja di sekeliling poligon nominal. Sudut lancip dapat memerlukan sisa benda kerja yang lebih banyak: post juga memeriksa perpotongan kedua garis muka hasil offset dan area yang disapu kawat di sudut tersebut. CamCraft memeriksa setiap sudut dengan offset pengkasaran terukur untuk tebal benda kerja yang dipilih. Margin benda kerja sudah mencakup radius kawat 0.125 mm. Sebagian kontur yang melekuk ke dalam didukung. Sudut dalam yang sempit gagal jika offset pengkasaran untuk tebal benda kerja yang dipilih menyisakan lebih dari 0.002 mm pada verteks nominal. Segmen pendek dan muka yang berjarak rapat gagal jika lintasan pengkasaran yang bersebelahan dapat bertemu. Punch harus memiliki muka luar lurus yang memungkinkan lead-in tetap seluruhnya berada di sisi buangan. Bodi tambahan, subprofil terpilih, lubang, dan undakan ditolak. Pilih kawat 0.25 mm dan kondisi **AGIE_QN2**. Atur bidang kerja ke permukaan atas dan bawah benda kerja, lalu tentukan cara punch ditangkap. Pengaturan penangkapan mengonfirmasi adanya penopang untuk punch saat terlepas. Jaga kawat tetap vertikal. Tirus, empat sumbu, burnout, skim eksplisit, jembatan kecil penahan benda kerja, dan model fixture tidak didukung.
4. Letakkan pusat lubang pemasukan kawat 2 mm yang sudah dibor sebelumnya di area buangan. Seluruh lubang harus berada di dalam benda kerja. Sediakan pendekatan tegak lurus ke bagian dalam muka lurus dengan lead-in sedikitnya 3 mm dan muka lurus sedikitnya 3 mm di setiap sisi titik masuk. Buat operasinya (generate).
5. Buka **Post**, pilih **One program**, dan biarkan pengaturan umum post pada nilai bawaannya. Di bawah **Wire EDM technology**, atur **Separation cut length (mm)** ke **1.0**. Untuk kontur tertutup, nilai nol membuat pemisahan tidak ditentukan dan memblokir post. Untuk potong lepas terbuka, lihat **Melakukan post untuk cutoff terbuka lurus**. Panjang ini berlaku untuk segmen pemisahan yang dibuat oleh Agie Control. Periksa posisi, trim, dan urutan pelepasannya di pratinjau pekerjaan pada kontrol. Masukkan folder induk dan **Job folder name** baru, misalnya `PUNCH40`. Gunakan paling banyak delapan huruf kapital atau angka, diawali dengan huruf. Post menerbitkan seluruh direktori setelah validasi. Untuk mempertahankan pekerjaan sebelumnya, beri pekerjaan baru nama yang berbeda.

### Memilih bukaan die

Gunakan pelat setebal 20 mm yang dipertahankan, dengan satu bukaan tembus, muka ujung datar, dan dinding vertikal. Tebal pelat lain ditolak: kontrol hanya memeriksa siklus die pada 20 mm. Di tab **Geometry** pada Wire Contour, pilih **Edges** dan klik dua kali satu tepi pada bibir atas bukaan untuk mengambil seluruh bibir, atau Ctrl+klik atau Shift+klik tepi-tepinya yang tersambung satu per satu. Atur sisi kawat ke **Die** dan atur **Freed piece captured** jika setting benda kerja menahan slug yang terlepas. CamCraft membandingkan bibir yang dipilih dengan bukaan setinggi penuh pada pelat. Kantong tidak tembus, tepi luar, atau bibir yang tidak lengkap ditolak.

Sudut-sudut membulat dari suatu solid (model STEP) ditulis sebagai busur. CamCraft membaca kembali setiap busur dari jaring model, seperti yang dilakukan Wire Contour, dan objek ISO memiliki blok `G03` yang sama seperti untuk gambar kerja bukaan itu. Maka berlaku ketentuan dari **Bukaan die dari rantai DXF yang terdiri atas garis dan busur**. Jika busur tidak dapat ditulis, CamCraft memakai faset sebagai dinding lurus, dan penolakan juga menyatakan mengapa busur tidak ditulis.

Bukaan dari dinding-dinding lurus harus cembung. Kontrol menggeser offset die ke arah dalam bukaan, sehingga setiap sudut bukaan merupakan sudut dalam pada pelat. Setiap sudut gagal jika offset pengkasaran pada baris 20 mm (0.245 mm) menyisakan lebih dari 0.002 mm pada verteks nominal. Sudut tegak lurus gagal. Faset dari suatu jaring, seperti pada ujung berfaset di contoh, lolos jika cukup panjang untuk menjaga sudut-sudut pengkasarannya tetap terpisah. Sisakan sedikitnya 0.4 mm pelat dan benda kerja di antara setiap dinding dan tepi benda kerja.

Letakkan seluruh lubang pemasukan kawat 2 mm di dalam bukaan. CamCraft masuk ke dinding lurus terdekat yang berjarak lead-in sedikitnya 3 mm dari lubang dan memiliki dinding lurus sedikitnya 3 mm di setiap sisi gerakan masuk tegak lurus. Titik masuk tetap berjarak sedikitnya 0.4 mm dari setiap dinding lainnya. Objek ISO mencantumkan bukaan nominal berlawanan arah jarum jam mulai dari titik masuk, dan skrip setting benda kerja menyatakan sisi die (`c_die`).

### Mengelompokkan dua bukaan die pada satu pelat

Gunakan satu pelat yang dipertahankan dengan tepat dua bukaan tembus, satu setting benda kerja, benda kerja mentah 20 mm, dan kondisi kawat **AGIE_QN2** yang sama untuk kedua operasi. Pelat tersebut harus menjadi satu-satunya model, tanpa gambar kerja yang ditempatkan. Buat satu **Wire Contour** untuk setiap bukaan. Pilih bibir atas setiap bukaan, masukkan lubang pemasukan kawatnya sendiri di dalam bukaan tersebut, dan konfirmasikan penangkapan slug-nya. Setiap bukaan harus memenuhi aturan **Memilih bukaan die** di atas. Sisakan jalur pelat yang bebas sepanjang X atau Y di antara kedua area pemotongan. Area pemotongan setiap work mencakup bukaan, lubang pemasukan kawatnya, lead-in 3 mm, sudut pengkasaran terjauh, dan radius kawat 0.125 mm. Buat (generate) kedua operasi dan post ke folder pekerjaan baru dengan nama paling panjang tujuh karakter. CamCraft menolak punch dan die dalam satu grup, bukaan yang sama yang dipilih dua kali, pelat dengan jumlah bukaan lain, dan AGIE_BERCO_RA035.

Jalankan contoh asli dengan dua bukaan dari direktori akar proyek.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Folder `DUODI20` berisi dua berkas ISO, satu SBR, dan satu SBL. Work kiri `CUT1` memasukkan kawat di X−35.5 Y0. Work kanan `CUT2` memasukkan kawat di X24.5 Y0. Kedua work menyatakan sisi die (`c_die`) dan merujuk ke satu kualitas CCB030. Tetapkan baris TECCUT ke setiap work.

Dalam pemeriksaan pada kontrol secara offline, setiap work menampilkan **Matrijs** dan `CCB030[4]` setelah TECCUT, dengan offset 0.245, 0.155, 0.140, dan 0.134 mm di dalam bukaannya. Pemeriksaan formal tidak melaporkan kesalahan. Plot memotong lintasan utama kedua bukaan lebih dulu, kemudian dua pemisahan 1 mm, lalu tiga trim `CUT1` dan tiga trim `CUT2`. Tidak ada gerakan pemotongan yang melintasi pelat di antara kedua bukaan. Topang kedua slug sebelum kontrol melepaskan setiap segmen pemisahan. Periksa setiap offset ke arah dalam dan pelepasan kedua slug di pratinjau kontrol sebelum menjalankan pekerjaan.

<a id="qn2-offsets-by-stock-thickness"></a>

### Offset QN2 menurut tebal benda kerja

Agie Control menghitung offset pusat kawat ini pada muka luar lurus dari sebuah punch persegi panjang sintetis. Semua dimensi dalam milimeter. Pekerjaan AgieVision mengirim geometri nominal. Teknologi resident menerapkan setiap offset. Tinjauan post menyebutkan offset untuk tebal yang dipilih. Periksa offset tersebut di kontrol sebelum GRAFICHECK dan FORMALCHECK.

| Tebal benda kerja | Pengkasaran | Trim 1 | Trim 2 | Trim 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Pemeriksaan jarak bebas membulatkan ke atas jumlah offset pengkasaran dan radius kawat ke sepersepuluh milimeter berikutnya. Untuk keempat tebal ini, hasilnya 0.4 mm pada muka lurus. Pada sudut runcing, post memeriksa miter untuk tebal tersebut secara terpisah. Tebal lain ditolak. Tebal lain memerlukan pengukuran kontrol tersendiri.

### Meminta Ra 0.35 µm untuk satu punch 20 mm

Untuk satu punch poligon tertutup pada baja die cold-work 20 mm, Anda dapat meminta kualitas **CCB035** sebagai pengganti CCB030. Tambahkan kondisi mesin terpasang dengan ID **AGIE_BERCO_RA035**, peran **rough**, diameter kawat **0.25 mm**, dan celah pratinjau **0.005 mm**. Pilih **AGIE_BERCO_RA035** pada bidang kondisi Wire Contour. File proyek menyimpan pilihan tersebut. Pekerjaan ini meminta **Ra 0.35**, **Te 1.50**, dan **Tkm 1.00**, dengan opsi kecepatan (**Snelheid** pada kontrol) diaktifkan dan dua opsi lainnya dinonaktifkan. Pekerjaan ini tidak memasang teknologi apa pun: setelah impor, work menampilkan **CCB035[0]**. Semua file lain dari pekerjaan ini sama seperti untuk CCB030.

Pada kontrol offline, header TECCUT untuk permintaan ini menampilkan **TYPE:VS**, dan TECCUT memilih lebih dulu teknologi Ra 0.35 **`estbca25nsn060b035020`**. Kenali teknologi tersebut dari nama ini. Angka pada kolom pertama TECCUT adalah jarak kecocokan yang berubah sesuai permintaan; angka itu bukan nomor baris. Dengan teknologi ini ditetapkan, work memiliki **5 lintasan** (potongan utama dan empat trim) pada offset berikut: **0.234, 0.189, 0.154, 0.139, dan 0.129 mm**. Trim terakhir berjalan searah potongan utama dan berakhir pada muka kontur. Jika header, teknologi yang terpilih lebih dulu, jumlah lintasan, atau offsetnya berbeda, berhenti dan jangan memotong. Ra adalah nilai yang diminta; hanya pemotongan fisik yang dapat mengukur permukaan.

CamCraft menolak AGIE_BERCO_RA035 untuk ketebalan benda kerja lain, bukaan die, cutoff terbuka, kelompok punch, serta lingkaran atau racetrack DXF. Tidak ada file yang ditulis. Gunakan AGIE_QN2 untuk pekerjaan tersebut.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` ke direktori `FINE20` yang baru.

### Meminta Cobra Cut D 0.25 mm untuk satu punch 40 mm

Untuk satu punch poligon tertutup pada baja die cold-work 40 mm, Anda dapat menggunakan kawat Cobra Cut D 0.25 mm. Tambahkan kondisi mesin terpasang dengan peran **rough**, diameter kawat **0.25 mm**, dan celah pratinjau **0.005 mm**, lalu pilih kondisi tersebut pada bidang kondisi Wire Contour. Setiap kondisi meminta nama kualitasnya sendiri:

| Kondisi | Kualitas | Permintaan | Lintasan | Offset dalam mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tiga opsi dinonaktifkan | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tiga opsi dinonaktifkan | 3 | 0.245, 0.165, 0.140 |

Piece dan work sama-sama menetapkan kawat **Cobra Cut D 0.25**. Pekerjaan ini mempertahankan pemisahan 1 mm. CamCraft menggunakan offset pertama dari kualitas tersebut untuk pemeriksaan jarak bebas pengkasarannya. Offset tersebut berasal dari dua pekerjaan offline sintetis. Nilai-nilai itu adalah nilai gerakan; hanya komponen fisik yang dapat mengukur permukaan. Sebelum menetapkan TECCUT, periksa bahwa kontrol menampilkan Cobra Cut D 0.25, kualitas yang diminta, dan jumlah lintasan. Jika salah satunya berbeda, berhenti dan jangan memotong.

CamCraft menolak AGIE_COBRA_RA030 dan AGIE_COBRA_RA070 untuk ketebalan benda kerja lain, bukaan die, cutoff terbuka, kelompok punch, serta lingkaran atau racetrack DXF. Tidak ada file yang ditulis.

## Mencoba punch sintetis

Dari root proyek, jalankan skrip yang disediakan dengan build CLI desktop CamCraft lokal.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skrip ini mengimpor punch persegi panjang asli 40 × 20 × 20 mm, menempatkannya dalam benda kerja 80 × 60 × 20 mm, dan menetapkan titik pemasukan kawat di X−30 Y0. Pemanggilan post di dalamnya memilih potongan pemisah dengan `options: {separationLengthMm: 1.0}`. Bagian atas benda kerja adalah Z0 dalam pekerjaan ini. Direktori `PUNCH40` berisi kontur nominal dalam `PUNCH40.ISO`, referensi impornya dalam `PUNCH40.SBR`, serta piece, titik awal, dan kualitas yang diminta dalam `PUNCH40.SBL`. Tujuan yang sudah ada ditolak. Ubah nama keluaran pada skrip untuk membuat pekerjaan lain.

Untuk gerakan masuk miring, jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` dengan tujuan `POLY20` yang baru. Punch segi lima ini memiliki muka masuk miring 3:4. Lubang pemasukan kawatnya di X−20.5 Y6 mendekati X−12.5 Y0 secara tegak lurus terhadap bagian tengah muka tersebut.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` untuk muka masuk 7:10. Pekerjaan `SLOPE20` mempertahankan lubang bor di X−20.5 Y6. Gerakan masuk tegak lurusnya jatuh di antara koordinat ISO lima desimal. CamCraft dapat menggeser gerakan masuk tersebut hingga 0.00001 mm ke arah sisi buangan sambil tetap mempertahankan lead-in, ruang pemisahan, dan jarak bebas lintasan pengkasaran. Saat dibuka, kedua pekerjaan berisi nol langkah erosi, seperti halnya pekerjaan persegi panjang.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` untuk takik yang menjorok ke dalam dengan lebar 20 mm dan kedalaman 1 mm. Pekerjaan `NOTCH20` masuk di X−20 Y0 dari lubang di X−30 Y0. Ujung takik nominal berada di X0 Y9. Saat dibuka, pekerjaan ini berisi nol langkah erosi, seperti halnya pekerjaan lainnya.

Jalankan `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` untuk bukaan die. Skrip ini memilih seluruh bibir atas pelat 60 × 60 × 20 mm dalam benda kerja 70 × 70 × 20 mm. Bukaan bersisi 38 tersebut memiliki dinding lurus di X±12.5 dan ujung setengah lingkaran yang tersusun dari segmen-segmen datar. Pekerjaan `DIE20` masuk ke dinding di X−12.5 Y0 dari lubang di X−5.5 Y0. Saat dibuka, pekerjaan ini berisi nol langkah erosi. Skrip setting benda kerjanya adalah setting benda kerja punch dengan sisi die.

## Mengelompokkan punch yang di-capture

Gunakan satu setting benda kerja dengan benda kerja 20 mm dan dua hingga sembilan punch lengkap yang sudah dimodelkan. Buat **Wire Contour** untuk setiap punch. Untuk semuanya, pilih model punch, sisi kawat **Punch**, serta alat potong kawat yang sama dan kondisi **AGIE_QN2** yang sama. Berikan lubang pemasukan kawat tersendiri pada setiap operasi, dan konfirmasikan capture secara terpisah untuk setiap punch. Setiap model harus merupakan punch dari satu operasi. Model lain, gambar kerja yang ditempatkan, bukaan die, cutoff terbuka, atau operasi kesepuluh akan ditolak.

Sisakan jalur bebas sepanjang X atau Y di antara area pemotongan lengkap dari setiap pasangan punch, juga pada dua punch yang tidak berurutan dalam program. Area setiap punch mencakup solid, lubang pemasukan kawat, lead-in 3 mm, sudut pengkasaran terjauh dari baris 20 mm, dan radius kawat 0.125 mm. CamCraft menolak pekerjaan jika dua area tidak terpisah, dan pesannya menyebutkan nama kedua work tersebut. Pemeriksaan ini dapat menolak beberapa tata letak bersarang atau diagonal yang sebenarnya aman.

Pilih nama pekerjaan baru yang terdiri dari paling banyak tujuh huruf dan angka. Post menambahkan satu angka pada nama tersebut untuk setiap objek ISO, misalnya `PAIR201.ISO` dan `PAIR202.ISO`. Satu SBR mencantumkan semua objek ISO, dan satu SBL memiliki satu grup berisi work `CUT1`, `CUT2`, dan seterusnya sesuai urutan program. Semua work menggunakan titik asal benda kerja (stock origin) dan satu kualitas yang diminta. Saat dibuka, setiap work berisi nol langkah erosi. Tetapkan TECCUT pada setiap work. Pada pratinjau kontrol, periksa urutan profil dan pemisahan serta lubang pemasukan kawat setiap work. Kontrol dapat menyelesaikan lintasan profil semua punch sebelum memulai potongan pemisahnya.

Jalankan contoh asli dari root repositori:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Punch persegi panjang kiri mulai di X-30 Y0. Punch bersisi lima kanan mulai di X1 Y0. Salin keempat file dalam direktori `PAIR20` bersama-sama.

Contoh tiga punch menulis pekerjaan `TRIO20` yang terdiri dari lima file. Contoh grid menempatkan sembilan punch persegi panjang dengan pitch 32 mm pada benda kerja 120 × 100 × 20 mm dan menulis sebelas file dalam direktori `NINE20`. Setiap punch mulai 13 mm di sebelah kiri pusatnya.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Melakukan post untuk cutoff terbuka lurus

Gunakan baja die cold-work 20 mm, Berco Cut 0.25 mm, dan AGIE_QN2. Modelkan solid yang dipertahankan sebagai satu prisma setinggi penuh. Pilih tepi dinding lurus sejajar X atau Y yang mencapai muka-muka berlawanan dari benda kerja persegi panjang. Pada **Geometry**, pilih **Left** atau **Right** sehingga lebar kerf berada di sisi buangan saat rantai yang dipilih dilalui. Hapus centang **Start hole stated**. Post AgieVision memperpanjang setiap ujung potongan nominal sejauh 4 mm ke ruang kosong di luar material. Post tersebut menggunakan pendekatan tegak lurus terpisah di setiap ujung.

Jepit kedua potongan yang dihasilkan secara terpisah. Jauhkan klem dari seluruh lintasan kawat, ekor 4 mm, dan kedua pendekatan 3 mm. Lintasan pengkasaran memutus potongan sisa sebelum tiga trim berikutnya. Jika hanya memakai penangkap (catcher), potongan sisa masih dapat bergerak. Pusatkan benda kerja pada titik tengah langkah X dan Y yang terpasang. Pada **Passes**, konfirmasikan **Both pieces clamped through all passes** dan **Stock centered in installed XY travel**. Post memeriksa ekor di luar material, titik pendekatan, titik nol kerja, dan ruang jangkau kawat terhadap jarak gerak 350 × 250 mm yang terpusat. Post menggunakan offset pengkasaran dari baris 20 mm (0.245 mm) ditambah radius kawat 0.125 mm. Gunakan jarak bebas run-out sebesar 3.6 mm atau kurang.

Pilih **Agie Wire EDM (AgieVision)**, atur **Separation cut length (mm)** ke nol, dan pilih direktori keluaran baru. Kontroler membalik arah gerak melintasi komponen secara bergantian pada lintasan yang berurutan. Setelah TECCUT, keempat lintasan dari baris 20 mm diberi offset 0.245, 0.155, 0.140, dan 0.134 mm ke arah sisi buangan. Periksa formal check dan plot keempat lintasan pemotongan sebelum pemesinan.

Jalankan salah satu contoh asli dari root repositori:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Contoh-contoh ini memilih sisi yang berlawanan pada benda kerja sintetis 80 × 60 × 20 mm. Masing-masing menulis satu pekerjaan AgieVision, bernama `LOWER20` atau `UPPER20`. Saat dibuka, setiap pekerjaan berisi nol langkah erosi dan tanpa potongan pemisah. Pekerjaan kiri memiliki sisi `c_left` dan pekerjaan kanan memiliki `c_right`. Titik masuk `stp1` dan titik keluar `stp2` berada 4 mm di luar muka benda kerja yang berlawanan dan 3 mm ke arah sisi buangan dari garis. Tetapkan baris TECCUT yang sesuai pada kontrol sebelum formal check.

## Punch dari lingkaran atau racetrack DXF

Buat benda kerja berbentuk balok dengan tebal 20 mm, impor satu profil DXF dan tempatkan di bidang atas benda kerja. Buat punch **Wire Contour** vertikal yang tertahan (captured). Di **Geometry**, pilih rantai tertutup dari garis kontur punch. Rantai tersebut harus berupa satu `CIRCLE` DXF, atau sebuah racetrack yang terdiri atas dua garis lurus dan dua entitas `ARC` setengah lingkaran yang tangen dengan radius yang sama. Panjang sisi lurus harus minimal 6 mm. Geometri lain pada gambar kerja harus tetap tidak terkena potongan.

Generator dan aturan kawat menggunakan poligon yang melingkupi setiap busur sebenarnya dalam batas 0.000025 mm. Objek ISO AgieVision berisi busur nominal: blok `G03` dengan pusat busur eksak sebagai nilai inkremental `I` dan `J`. Kontrol menerapkan offset kawatnya sendiri. Skrip setting benda kerja sama dengan skrip untuk punch yang dimodelkan.

Pekerjaan AgieVision memiliki batasan berikut:

- Racetrack memiliki sisi lurus yang sejajar dengan X atau Y. Tempatkan lubang pemasukan kawat minimal 3 mm di luar sebuah sisi lurus, dan panjang bagian sisi lurus tersebut harus minimal 3 mm di sebelah kiri maupun kanan gerakan masuk yang tegak lurus.
- Lingkaran memiliki radius dari 6 sampai 15 mm. Tempatkan lubang pemasukan kawat pada radius horizontal atau vertikal, minimal 3 mm di luar lingkaran. Objek ISO dimulai di titik lingkaran tersebut dan memiliki dua setengah lingkaran. Kontrol menerapkan pemisahan 1 mm di sepanjang lingkaran.
- Pusat, radius, dan ujung busur harus berada pada grid ISO lima desimal.
- Benda kerja harus memiliki minimal 0.4 mm di luar setiap titik ekstrem busur, dan seluruh lubang harus berada di dalam benda kerja. Bagian lain dari gambar kerja harus tetap berada di luar area yang sama.

Bukaan die dengan busur, tinggi benda kerja lain, dan grup ditolak. Jalankan contoh asli dari direktori akar repositori, masing-masing dengan tujuan baru:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Pekerjaan `RACE20` memiliki racetrack R10, yang digeser dan diputar 90 derajat, dengan pusat busur ujungnya di X−6 Y1 dan X10 Y1. Pekerjaan `CIRCLE20` memiliki lingkaran R10 dengan lubang di X−17 Y0. Pekerjaan `NORTH15` memiliki lingkaran R15 dengan lubang di X0 Y22.

## Punch dari loop DXF cembung yang terdiri atas garis dan busur tangen

Rantai DXF tertutup dari entitas `LINE` dan `ARC` yang bukan lingkaran atau racetrack juga dapat menjadi punch. Pilih rantai seperti pada racetrack. Syarat berikut berlaku:

- Setiap sambungan harus tangen, dan loop harus cembung: setiap busur berbelok berlawanan arah jarum jam mengelilingi punch, paling banyak 180 derajat. Busur-busur tersebut dapat memiliki radius yang berbeda dari 0.5 sampai 20 mm.
- Loop memiliki minimal satu sisi lurus dan paling banyak 128 segmen.
- Minimal satu sisi lurus sejajar dengan X atau Y. Tempatkan lubang pemasukan kawat minimal 3 mm di luar sisi tersebut, dan panjang bagian sisi lurus tersebut harus minimal 3 mm di sebelah kiri maupun kanan gerakan masuk yang tegak lurus. Sisi lainnya boleh miring.
- Semua sambungan dan pusat busur harus berada pada grid ISO lima desimal. Post memeriksa kuadrat radius eksak di kedua ujung setiap busur dan arah garis singgung di setiap sambungan dalam satuan grid.
- Benda kerja harus memiliki minimal 0.4 mm di luar setiap titik ekstrem loop, dan seluruh lubang harus berada di dalam benda kerja. Bagian lain dari gambar kerja harus tetap berada di luar area yang sama.

Generator dan aturan kawat menggunakan poligon dengan hingga 2,048 (dua ribu empat puluh delapan) titik sudut yang melingkupi setiap busur sebenarnya dalam batas 0.000025 mm. Objek ISO AgieVision mempertahankan setiap titik ujung nominal dan pusat busur. Kontrol menerapkan offset kawatnya sendiri pada setiap busur dan setiap garis lurus.

Jalankan contoh asli dari direktori akar repositori, masing-masing dengan tujuan baru:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Pekerjaan `ROUND20` memiliki empat busur sudut dengan radius berselang-seling 6 dan 4 mm, serta lubang di X0 Y−21. Pekerjaan `THREEARC` memiliki tiga busur R5 dengan sudut sapuan sekitar 143.13, 126.87, dan 90 derajat, sebuah sisi lurus miring, serta lubang di X12 Y−12.

## Bukaan die dari rantai DXF yang terdiri atas garis dan busur

Rantai DXF tertutup dari entitas `LINE` dan `ARC` dapat menjadi satu bukaan die pada pelat 20 mm. Bukaan tersebut boleh reentrant: bagian-bagian pelat dapat menjorok ke dalamnya. Atur sisi kawat ke **Die**, pilih rantai seperti pada punch, tempatkan lubang pemasukan kawat di dalam bukaan, dan atur **Freed piece captured**. Syarat berikut berlaku:

- Setiap busur tersambung secara tangen dengan elemen di sebelahnya. Hanya dua dinding lurus yang dapat bertemu pada sudut tajam.
- Sudut tajam di tempat pelat menjorok ke dalam bukaan diterima: kontrol membelokkan kawat mengelilinginya. Sudut dalam yang tajam pada pelat gagal jika offset pengkasaran (0.245 mm) menyisakan lebih dari 0.002 mm di titik sudut. Gunakan fillet di sana.
- Busur yang berbelok berlawanan arah jarum jam pada bukaan yang berarah berlawanan jarum jam (fillet dalam pada pelat) harus memiliki radius yang lebih besar daripada offset pengkasaran, 0.245 mm. Kontrol tidak menolak busur yang lebih kecil: kontrol menghilangkan busur tersebut dari setiap lintasan yang offsetnya lebih besar, dan memotong sudut tajam. CamCraft menolak busur seperti itu. Semua busur memiliki radius dari 0.5 sampai 20 mm.
- Dinding yang tidak saling bersebelahan tetap terpisah lebih dari dua kali offset pengkasaran ditambah sudut pengkasaran terpanjang, sekitar 1 sampai 1.2 mm.
- Minimal satu dinding lurus sejajar dengan X atau Y. Tempatkan lubang di sisi dalam bukaan, minimal 3 mm dari dinding tersebut, dan panjang bagian dinding tersebut harus minimal 3 mm di sebelah kiri maupun kanan gerakan masuk yang tegak lurus. Seluruh lubang 2 mm berjarak lebih dari 1 mm dari setiap dinding, dan lead lurus tetap berjarak lebih dari 0.4 mm dari setiap dinding lainnya. CamCraft masuk ke dinding terdekat yang seperti itu.
- Semua sambungan dan pusat busur harus berada pada grid ISO lima desimal, dengan kuadrat radius yang sama di kedua ujung setiap busur. Kontrol memindahkan pusat busur yang radiusnya sedikit berbeda dan tidak memplot jalur jika perbedaannya lebih besar.
- Sisakan minimal 0.4 mm pelat antara setiap dinding serta titik ekstrem busur pada bukaan dan tepi benda kerja. Geometri lain pada gambar kerja tidak boleh menyentuh atau memasuki bukaan.

Objek ISO mencantumkan bukaan nominal berlawanan arah jarum jam mulai dari gerakan masuk dengan blok `G01`, `G02`, dan `G03` serta pusat inkremental `I`/`J`. Skrip setting benda kerja adalah setting benda kerja untuk die (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Pekerjaan `REENT20` memiliki sudut R2, sebuah gigi dengan dua ujung tajam pada dinding kanan, sebuah lidah dengan ujung bulat R4 pada dinding atas, serta lubang di X0 Y−7. Pada salinan offline perangkat lunak kontrol, pekerjaan tersebut diimpor dengan nol langkah, menerima baris TECCUT untuk 20 mm, dan lulus FORMALCHECK. Plot menunjukkan lintasan pengkasaran di dalam bukaan, sebuah busur konsentris untuk setiap fillet, belokan membulat di setiap ujung gigi, dan pemisahan 1 mm sebelum gerakan masuk.

## Membuka pekerjaan di Agie Control

Simpan semua file direktori pekerjaan bersama-sama. Grup punch memiliki satu objek ISO untuk setiap work: impor masing-masing objek tersebut. Di pengelola file pada kontrol, buka **Imp/exp** dan impor objek ISO ke **ISO Sys**. Kemudian impor SBL ke **SBL Sys**, dengan SBR yang sesuai tetap berada di samping SBL. Dalam daftar benda kerja, pilih **New workpiece → Script Files**, pilih SBL yang diimpor, dan konfirmasikan dengan **OK**.

Pilih piece yang baru dibuat. Setelah impor ulang, piece sebelumnya dapat tetap menyimpan langkah pemesinannya. Cocokkan geometri ISO dan lubang pemasukan kawat pada work baru dengan setting benda kerja. Periksa bahwa work baru menampilkan **[0]**. Pada tahap ini **FORMALCHECK** seharusnya melaporkan teknologi yang belum ditentukan.

1. Buka **Work Details** pada work baru. Verifikasi baja **0001**, kawat **Berco Cut 0.25**, tinggi benda kerja yang Anda pilih (**15**, **20**, **40** atau **80 mm** untuk punch, **20 mm** untuk die), dan kualitas work yang berlaku. Nilai **CCB030** yang diminta adalah **Ra 0.30**, **Te 1.50** dan **Tkm 1.00**, dengan tiga opsi dinonaktifkan. Untuk **CCB035**, Ra yang diminta adalah **0.35** dan opsi kecepatan diaktifkan. Periksa kedua opsi yang ditampilkan kontrol. Quality yang sudah tersimpan di kontrol dengan nama yang sama dapat berisi nilai yang berbeda.
2. Jika ada nilai yang terlihat berbeda, gunakan **Quality → Define** pada work ini untuk memilih nilai yang diminta. Konfirmasikan pengaturan yang berlaku sebelum melanjutkan.
3. Buka **Technology**, pilih **TECCUT**, lalu pilih **Assign** pada baris yang sesuai. Periksa langkah-langkah yang dihasilkan. Offset pengkasaran dan offset trim harus sesuai dengan baris untuk tebal benda kerja yang dipilih di [Offset QN2 menurut tebal benda kerja](#qn2-offsets-by-stock-thickness), dalam urutan tersebut. Tinjauan post menyebutkan empat offset yang sama. Untuk **CCB035**, sebagai gantinya periksa nama teknologi dan lima offset di bawah **Meminta Ra 0.35 µm untuk satu punch 20 mm**. Pelat die dan cutoff terbuka selalu setebal 20 mm, sehingga menggunakan baris 20 mm. Untuk benda kerja 20 mm, offsetnya adalah **0.245, 0.155, 0.140 dan 0.134 mm**.
4. Jalankan **FORMALCHECK**. Periksa kesalahan dan peringatan. Simpan piece dan jalankan **GRAFICHECK**. Periksa datum XY yang terpasang dan jarak gerak sumbu, pendekatan dari lubang, serta kompensasinya: di luar punch, di dalam bukaan die. Verifikasi potongan pemisah 1 mm, urutan trimming, dan penyangga untuk pelepasan punch atau slug. CamCraft tidak memerintahkan jeda manual sebelum potongan pemisah.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=id&commit=485ba2026fa8702e87091060be95f53cab10e857) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=id&commit=485ba2026fa8702e87091060be95f53cab10e857).

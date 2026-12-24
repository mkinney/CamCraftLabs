> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Pengujian di Milling Machine Simulator 2

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Game Milling Machine Simulator 2 memiliki "Five-axis CNC mill": mesin frais horizontal dengan tata letak Grob G550. CamCraft memiliki file mesin untuknya dan membuat programnya dengan post-processor Fanuc. Panduan ini menjelaskan cara membuat program dengan post-processor, cara menjalankannya di dalam game untuk pertama kali, dan apa yang harus diperiksa. Pekerjaan ini adalah issue #7522. Sampaikan kepada kami di sana apa yang Anda lihat.

CamCraft belum pernah diuji dengan game ini. Anggap setiap program belum teruji sampai Anda menjalankan kit air-cut (gerak makan tanpa memotong bahan) di bawah ini.

## Mesin

- **File mesin:** `Horizontal 5-axis A/B (G550-style, MMS2)` di pustaka mesin (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Sumbu:** spindel horizontal, searah Z. X horizontal, Y mengarah ke atas. Meja terpasang pada lengan ayun (A, mengelilingi X, -45 hingga +225 deg). Meja putar (B) berada di atas lengan tersebut dan dapat berputar tanpa batas.
- **Pada A0 B0 muka meja menghadap ke atas.** B kemudian berputar mengelilingi garis vertikal (Y). Pada A90 muka meja menghadap ke spindel.
- **Jarak gerak maksimum sumbu:** X 510, Y 825, Z 1350 mm (angka yang ditampilkan game).
- **Kontrol:** G-code bergaya Fanuc dengan kontrol titik pusat pahat (tool centre point control) 5 sumbu (`G43.4`). Program menyatakan ujung pahat dalam titik nol benda kerja (work offset), dan kontrol memutar A dan B serta menggerakkan X, Y, dan Z sehingga ujung pahat tetap berada pada lintasan. Game menetapkan titik nol benda kerja tersebut pada A0 B0.

Nilai yang tidak diketahui ditandai EXAMPLE di file mesin, atau tidak dicantumkan (lihat "Pertanyaan terbuka").

## Menyiapkan pekerjaan di CamCraft

1. **Mesin:** pilih `Horizontal 5-axis A/B (G550-style, MMS2)` untuk setting benda kerja. Post-nya adalah `Fanuc`.
2. **Opsi post:** di opsi post Fanuc (grup "Behavior"), atur **Tool offset words** ke **Mounted tool**. Game mengambil panjang dan radius pahat yang ada di spindel, sehingga post kemudian menulis `G43`, `G43.4`, dan `G41`/`G42` tanpa word `H` dan tanpa word `D`. Dengan opsi ini post menolak kompensasi keausan: game menerapkan radius pahat secara penuh. Dari baris perintah: `--option toolOffsetWords=mounted`.
3. **Titik nol benda kerja (WCS):** X, Y, dan Z program harus sama dengan X, Y, dan Z game pada A0 B0. Putar WCS pada setting benda kerja sehingga:
   - WCS X searah dengan X mesin (dari kiri ke kanan saat Anda menghadap meja);
   - WCS Y mengarah ke atas, keluar dari muka meja (untuk komponen yang dimodelkan dengan Z ke atas, WCS Y adalah +Z model);
   - WCS Z mengarah dari komponen ke spindel (horizontal).

   Periksa triad WCS di viewport sebelum Anda melakukan post. Muka atas komponen kemudian dicapai pada A90. Operasi 3 sumbu pada A0 B0 memotong muka komponen yang menghadap ke spindel.
4. **Titik nol:** letakkan titik nol WCS pada sumbu B (pusat meja putar) jika memungkinkan, misalnya di pusat muka atas benda kerja. Pemeriksaan indeks milik CamCraft sendiri mengasumsikan bahwa garis A dan B melewati titik nol tersebut. Output `G43.4` tidak bergantung padanya: game menahan ujung pahat relatif terhadap titik nol benda kerja (work offset) yang Anda tetapkan.

## Post

Lakukan post seperti biasa dan simpan program sebagai file `.nc`. Program tersebut:

- diawali dengan `%` dan nomor `O`, serta menulis `G21` (mm);
- mengaktifkan `G43.4` sebelum gerakan miring pertama, dan menulis A dan B pada blok `G00`/`G01`; kecepatan pemakanan dalam mm/min (`G94`);
- menulis sudut A dan B milik mesin (A positif memutar muka meja ke arah spindel, lihat "Pertanyaan terbuka");
- membiarkan B melewati 360 deg: B mengambil jalan terpendek dari sudut terakhir, sehingga satu lintasan pahat yang melintasi B 180 berlanjut ke 190, bukan kembali ke -170;
- di antara operasi, menaikkan Z dengan `G91 G28 Z0` dan memutar A dan B kembali ke nol. Jika pada saat itu B berada di 270 atau 360, B berputar balik sebesar itu pada posisi Z yang sudah dinaikkan.

CamCraft menolak melakukan post, dengan menyebutkan nama hal yang ditolak, untuk:

- A di luar -45..225 deg;
- pemotongan yang akan memutar A atau B jauh lebih besar daripada perubahan arah sumbu pahatnya. Ini terjadi di dekat A90, saat B tidak bermakna: jika suatu lintasan melewati garis tengah meja dengan pahat searah garis tersebut, B harus berputar setengah putaran di sana. Bagi lintasan itu menjadi dua atau miringkan pahat menjauhi arah vertikal;
- siklus tetap (canned cycle) dalam posisi miring (`G81`-`G89` di bawah `G43.4`).

## Memuatnya di game

Salin file `.nc` ke folder tempat game membaca programnya, lalu buka di mesin frais lima sumbu. Game menampilkan blok-blok program di layarnya.

## Uji aman pertama: kit air-cut

Gunakan dahulu program di `docs/tester-kits/horizontal-ab-5axis-mms2/`. Program-program itu menjaga ujung pahat sejauh minimal 10 mm dari kubus 100 mm dan tidak pernah memotong. Baca README di folder tersebut untuk mengetahui fungsi setiap program.

1. Letakkan kubus 100 mm di atas meja, berpusat pada sumbu B. Gunakan pahat dengan diameter paling besar 10 mm dan panjang paling besar 80 mm.
2. Pada A0 B0, atur G54 ke pusat muka atas kubus. **Untuk run pertama, atur G54 Y 100 mm lebih tinggi daripada muka tersebut.** Dengan demikian semuanya berjalan 100 mm di atas kubus.
3. Jalankan `indexed_faces.nc` dalam **single block** dengan **override kecepatan pemakanan dan gerakan cepat yang rendah**, jika game menyediakannya. Amati setiap blok sebelum Anda memulai blok berikutnya.
4. Jika run pertama berjalan baik, atur kembali G54 Y ke muka tersebut dan jalankan lagi. Kemudian jalankan `tcp_cone.nc` dengan cara yang sama.

## Yang perlu diperiksa

- **Program dapat dimuat.** Beri tahu kami jika game menolak `%`, baris `O0001`, `G43 Z200.` tanpa `H`, atau blok lain apa pun. Sertakan barisnya.
- **Arah +A.** Pada blok `A90.` pertama, muka meja harus berputar ke arah spindel. Jika berputar menjauh, hentikan: tanda A di file mesin salah untuk game ini.
- **Arah +B.** Di `indexed_faces.nc`, blok `B90.` membawa muka kubus yang tadinya berada di +X (pada A0 B0) ke spindel. Jika yang datang adalah muka -X, tanda B salah.
- **Kontrol titik pusat pahat.** Di `tcp_cone.nc`, ujung pahat harus tetap di satu titik selagi A dan B berputar. Di `indexed_faces.nc`, keempat persegi di ruang di atas muka atas (B0, B90, B180, B-90) harus berada di tempat yang sama pada kubus.
- **B terus berlanjut.** B naik hingga 270 pada bagian sisi dan hingga 360 pada bagian kerucut. B tidak boleh berputar balik di 180.
- **Tidak ada tabrakan.** CamCraft hanya memeriksa bodi pahat terhadap kubus. CamCraft tidak mengetahui bentuk lengan ayun, meja, atau rumah spindel. Amati bagian-bagian tersebut saat A miring ke arah -45 dan ke arah 90.

## Yang tidak diperiksa CamCraft di sini

- `camcraft-sim` tidak dapat membaca program dengan word A dan B, sehingga simulasi benda kerja tidak berjalan pada program tersebut. Pengujian pada kit penguji memeriksa bodi pahat terhadap kubus dengan modelnya sendiri.
- Pemeriksaan mesin CamCraft menilai jarak gerak sumbu A, cabang solusi sumbu putar mesin (joint branch) dari setiap gerakan, serta X, Y, dan Z sebagaimana dinyatakan oleh program (ujung pahat dalam titik nol benda kerja). Pemeriksaan ini tidak menilai posisi eretan di bawah `G43.4`: game mengubah posisi ujung pahat menjadi posisi eretan, dan CamCraft tidak mengetahui letak pusat-pusat putaran. Program yang lolos masih dapat mencapai batas eretan di game.

## Pertanyaan terbuka

Jawab pertanyaan-pertanyaan ini di #7522. Setiap jawaban mengubah file mesin, dan sebagian mengubah program.

1. Di mana letak garis sumbu A dari titik nol mesin, dan di mana pusat meja B? Seberapa tinggi permukaan atas meja di atas pusat B?
2. Ke arah mana meja berputar untuk +A dan untuk +B?
3. Berapa laju gerakan cepat dan kecepatan pemakanan tertinggi untuk X, Y, Z (mm/min) serta untuk A dan B (deg/min)?
4. Di mana penggantian pahat dilakukan? Di mana Z0 mesin: apakah di posisi penarikan, menjauh dari meja?
5. Apakah game menolak atau mengabaikan word `H` pada `G43`/`G43.4` dan word `D` pada `G41`/`G42`?
6. Apakah tampilan B kembali berulang pada 360 deg, atau menyimpan nilai multiputaran (misalnya 720)?
7. Berapa putaran spindel tertinggi, dan ada berapa kantong pahat?
8. Apakah game menerima `%` dan baris nomor `O` di awal program?

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

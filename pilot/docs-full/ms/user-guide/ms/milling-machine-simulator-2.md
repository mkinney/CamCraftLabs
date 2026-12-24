> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Pengujian dalam Milling Machine Simulator 2

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Permainan Milling Machine Simulator 2 mempunyai "Five-axis CNC mill" (mesin kisar CNC lima paksi): sebuah mesin kisar mengufuk dengan susun atur seperti Grob G550. CamCraft mempunyai fail mesin untuknya dan menjana atur caranya dengan pascapemproses Fanuc. Panduan ini memberitahu anda cara menjana atur cara dengan pascapemproses, cara menjalankannya dalam permainan buat kali pertama, dan perkara yang perlu diperiksa. Kerja ini ialah isu #7522. Beritahu kami di sana apa yang anda lihat.

CamCraft belum lagi diuji dengan permainan tersebut. Anggap setiap atur cara sebagai belum diuji sehingga anda telah menjalankan kit gerakan tanpa memotong di bawah.

## Mesin

- **Fail mesin:** `Horizontal 5-axis A/B (G550-style, MMS2)` dalam pustaka mesin (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Paksi:** pengumpar adalah mengufuk, di sepanjang Z. X mengufuk, Y menghala ke atas. Meja terletak pada lengan pusing (A, mengelilingi X, -45 hingga +225 deg). Meja putar (B) dipasang pada lengan itu dan berputar tanpa had.
- **Pada A0 B0, meja menghadap ke atas.** B kemudiannya berputar mengelilingi garisan menegak (Y). Pada A90, muka meja menghadap pengumpar.
- **Jarak gerakan:** X 510, Y 825, Z 1350 mm (nombor yang ditunjukkan oleh permainan).
- **Pengawal:** kod G gaya Fanuc dengan kawalan titik tengah mata alat 5 paksi (`G43.4`). Atur cara menyatakan hujung mata alat dalam ofset titik sifar bahan kerja, dan pengawal memutarkan A dan B serta menggerakkan X, Y dan Z supaya hujung itu kekal pada laluan alat. Permainan menetapkan ofset titik sifar bahan kerja pada A0 B0.

Nilai yang tidak diketahui ditanda EXAMPLE dalam fail mesin, atau tidak dinyatakan (lihat "Open questions" (Soalan terbuka)).

## Sediakan kerja dalam CamCraft

1. **Mesin:** pilih `Horizontal 5-axis A/B (G550-style, MMS2)` untuk persediaan. Pascapemprosesnya ialah `Fanuc`.
2. **Pilihan pascapemproses:** dalam pilihan pascapemproses Fanuc (kumpulan "Behavior" (Tingkah laku)), tetapkan **Tool offset words** kepada **Mounted tool**. Permainan mengambil panjang dan jejari mata alat yang berada dalam pengumpar, maka pascapemproses kemudian menulis `G43`, `G43.4` dan `G41`/`G42` tanpa perkataan `H` dan tanpa perkataan `D`. Dengan pilihan ini, pascapemproses menolak pampasan haus: permainan menggunakan jejari penuh mata alat. Daripada baris arahan: `--option toolOffsetWords=mounted`.
3. **Ofset titik sifar bahan kerja (WCS):** X, Y dan Z atur cara mestilah sama dengan X, Y dan Z permainan pada A0 B0. Pusingkan WCS persediaan supaya:
   - WCS X berarah di sepanjang X mesin (kiri ke kanan semasa anda menghadap meja);
   - WCS Y menghala ke atas, keluar dari muka meja (bagi bahagian yang dimodelkan dengan Z ke atas, WCS Y ialah +Z model);
   - WCS Z menghala dari bahagian ke arah pengumpar (mengufuk).

   Periksa triad WCS dalam port pandangan sebelum anda melakukan pascaproses. Muka atas sesuatu bahagian kemudiannya dicapai pada A90. Operasi 3 paksi pada A0 B0 melakukan pemotongan pada muka bahagian yang menghadap pengumpar.
4. **Titik asal:** letakkan titik asal WCS pada paksi B (pusat meja putar) jika boleh, contohnya di pusat muka atas bahan kerja. Pemeriksaan pengindeksan CamCraft sendiri menganggap bahawa garisan A dan B melalui titik asal. Output `G43.4` tidak bergantung padanya: permainan mengekalkan hujung mata alat secara relatif kepada ofset titik sifar bahan kerja yang anda tetapkan.

## Pascaproses

Lakukan pascaproses seperti biasa dan simpan atur cara sebagai fail `.nc`. Atur cara itu:

- bermula dengan `%` dan nombor `O`, serta menulis `G21` (mm);
- menghidupkan `G43.4` sebelum gerakan condong yang pertama, dan menulis A dan B pada blok `G00`/`G01`; kadar suapan adalah dalam mm/min (`G94`);
- menulis sudut A dan B mesin (A positif memusingkan muka meja ke arah pengumpar, lihat "Open questions" (Soalan terbuka));
- membenarkan B melepasi 360 deg: B mengambil jalan terpendek dari sudut terakhir, maka larikan yang merentasi B 180 terus ke 190, bukan berpatah balik ke -170;
- antara operasi, mengangkat Z dengan `G91 G28 Z0` dan memusingkan A dan B kembali ke sifar. Apabila B berada pada 270 atau 360 pada ketika itu, ia berpusing balik sebanyak nilai tersebut semasa Z terangkat.

CamCraft enggan melakukan pascaproses bagi perkara berikut, dan menyebut nama perkara itu:

- A di luar julat -45..225 deg;
- pemotongan yang akan memusingkan A atau B jauh lebih banyak daripada perubahan paksi mata alatnya. Ini berlaku berhampiran A90, apabila B tidak mempunyai makna: jika laluan alat melintasi garisan tengah meja dengan mata alat berada di sepanjang garisan itu, B mesti berpusing separuh pusingan di situ. Belah laluan alat itu atau condongkan mata alat menjauhi arah menegak;
- kitaran tetap condong (`G81`-`G89` di bawah `G43.4`).

## Muatkannya dalam permainan

Salin fail `.nc` ke folder tempat permainan membaca atur caranya, dan bukanya pada mesin kisar lima paksi. Permainan menunjukkan blok-blok pada skrinnya.

## Ujian selamat pertama: kit gerakan tanpa memotong

Gunakan atur cara dalam `docs/tester-kits/horizontal-ab-5axis-mms2/` terlebih dahulu. Atur cara ini mengekalkan hujung mata alat sekurang-kurangnya 10 mm dari kubus 100 mm dan tidak pernah membuat sebarang pemotongan. Baca README folder itu untuk mengetahui fungsi setiap atur cara.

1. Letakkan kubus 100 mm di atas meja, berpusat pada paksi B. Gunakan mata alat dengan diameter tidak lebih daripada 10 mm dan panjang tidak lebih daripada 80 mm.
2. Pada A0 B0, tetapkan G54 ke pusat muka atas kubus. **Untuk larian pertama, tetapkan G54 Y 100 mm lebih tinggi daripada muka itu.** Segala-galanya kemudian berjalan 100 mm di atas kubus.
3. Jalankan `indexed_faces.nc` dalam **single block** dengan **override kadar suapan dan pergerakan pantas yang rendah**, jika permainan mempunyainya. Perhatikan setiap blok sebelum anda memulakan blok seterusnya.
4. Apabila larian pertama berjalan baik, tetapkan G54 Y kembali pada muka itu dan jalankannya sekali lagi. Kemudian jalankan `tcp_cone.nc` dengan cara yang sama.

## Perkara yang perlu diperiksa

- **Atur cara dimuatkan.** Beritahu kami jika permainan menolak `%`, baris `O0001`, `G43 Z200.` tanpa `H`, atau mana-mana blok lain. Berikan baris tersebut.
- **Arah +A.** Pada blok `A90.` yang pertama, muka meja mesti berpusing ke arah pengumpar. Jika ia berpusing menjauhinya, berhenti: tanda A dalam fail mesin adalah salah bagi permainan ini.
- **Arah +B.** Dalam `indexed_faces.nc`, blok `B90.` membawa muka kubus yang berada di +X (pada A0 B0) ke pengumpar. Jika muka -X yang datang, tanda B adalah salah.
- **Kawalan titik tengah mata alat.** Dalam `tcp_cone.nc`, hujung mata alat mesti kekal pada satu titik semasa A dan B berpusing. Dalam `indexed_faces.nc`, empat segi empat sama di ruang atas muka atas (B0, B90, B180, B-90) mesti berada di tempat yang sama pada kubus.
- **B diteruskan.** B meningkat hingga 270 pada bahagian sisi dan hingga 360 pada kon. Ia tidak boleh berpatah balik pada 180.
- **Tiada perlanggaran.** CamCraft hanya memeriksa badan mata alat terhadap kubus. Ia tidak mengetahui bentuk lengan pusing, meja atau perumah pengumpar. Perhatikan komponen tersebut apabila A condong ke arah -45 dan ke arah 90.

## Perkara yang CamCraft tidak periksa di sini

- `camcraft-sim` tidak boleh membaca atur cara yang mengandungi perkataan A dan B, maka simulasi bahan kerja tidak dijalankan pada atur cara tersebut. Ujian dalam kit penguji memeriksa badan mata alat terhadap kubus dengan modelnya sendiri.
- Pemeriksaan mesin CamCraft menilai jarak gerakan A, cabang sendi bagi setiap gerakan, serta X, Y dan Z seperti yang dinyatakan oleh atur cara (hujung mata alat dalam ofset titik sifar bahan kerja). Ia tidak menilai kedudukan gelangsar di bawah `G43.4`: permainan menukarkan hujung mata alat kepada kedudukan gelangsar, dan CamCraft tidak mengetahui di mana pusat paksi putar berada. Atur cara yang lulus masih boleh mencapai had gelangsar dalam permainan.

## Soalan terbuka

Jawab soalan-soalan ini di #7522. Setiap jawapan mengubah fail mesin, dan sebahagiannya mengubah atur cara.

1. Di manakah garisan paksi A dari sifar mesin, dan di manakah pusat meja B? Berapakah ketinggian permukaan atas meja di atas pusat B?
2. Ke arah manakah meja berpusing untuk +A dan untuk +B?
3. Berapakah kadar pergerakan pantas dan kadar suapan tertinggi bagi X, Y, Z (mm/min) serta bagi A dan B (deg/min)?
4. Di manakah pertukaran mata alat berlaku? Di manakah Z0 mesin: adakah ia kedudukan tarik balik, jauh daripada meja?
5. Adakah permainan menolak atau mengabaikan perkataan `H` pada `G43`/`G43.4` dan perkataan `D` pada `G41`/`G42`?
6. Adakah paparan B kembali semula pada 360 deg, atau adakah ia mengekalkan nilai berbilang pusingan (contohnya 720)?
7. Berapakah kelajuan pengumpar tertinggi, dan berapakah bilangan poket mata alat yang ada?
8. Adakah permainan menerima `%` dan baris nombor `O` pada permulaan atur cara?

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

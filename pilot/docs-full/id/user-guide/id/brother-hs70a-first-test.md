> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Menguji post-processor Brother HS-70A

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Post-processor `brother-hs-wire.cps` ("Brother HS Wire EDM") dan file mesin `brother-hs70a.mch` ("Brother HS-70A") ditulis berdasarkan manual Brother, bukan berdasarkan kontrol yang sedang berjalan (#7518). Belum ada yang menjalankan keluarannya pada HS-70A. Halaman ini memberi tahu penguji pertama cara memeriksa program dengan aman, langkah demi langkah, dan apa yang harus dilaporkan.

Sumber-sumber dan halaman untuk setiap fakta ada di `docs/decisions/7518-brother-hs-wire-post.md`.

## Apa yang ditulis post-processor

Punch persegi 20 x 20 mm, yang diproses post-processor dengan opsi bawaan, menghasilkan program ini (file acuan golden `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

Ofset 0.165 mm adalah kondisi contoh (kawat 0.25 mm, celah percikan 0.04 mm).

- `G92 X Y` berarti "kawat sekarang berada di titik ini". Anda menempatkan kawat di sana sebelum memulai siklus (jog, pencarian tepi atau pemusatan lubang, kawat vertikal), seperti yang dijelaskan manual operasi HS-70A untuk titik awal pemesinan.
- Program berhenti (`M00`) agar Anda dapat memasukkan kawat dan memuat kondisi, dan berhenti lagi agar Anda dapat memotong kawat dan mengeluarkan slug.
- Tidak ada word `F`: kondisi menentukan laju pemotongan.
- Tidak ada `G41` / `G42`: ofset kawat (radius kawat ditambah celah percikan) sudah ada di dalam jalur. Atur ofset kontrol ke nol, atau jangan panggil register ofset.
- Busur ditulis sebagai `G2` / `G3` dengan `I J` yang diukur dari awal busur.

## Sebelum uji pertama

1. Buka editor Machine pada "Brother HS-70A". Masukkan jarak gerak sumbu X, Y, U, dan V mesin Anda. Manual tidak mencantumkannya, sehingga file tersebut tidak memuatnya.
2. Ganti kondisi contoh `1` dan `2`: atur diameter kawat dan celah percikan sesuai kondisi yang akan Anda muat di kontrol. Ofset jalur adalah setengah diameter kawat ditambah celah. Dengan angka contoh, ukuran komponen akan salah.
3. Proses dengan post-processor sebuah punch persegi 20 x 20 mm (Wire Contour, sisi Punch, titik awal 10 mm di luar persegi) pada pelat sisa yang rata setebal sekitar 10 mm.

## Langkah 1 - periksa program di layar kontrol (tanpa gerakan)

1. Muat file ke kontrol (lihat pertanyaan di bawah untuk caranya). Kunci proteksi data harus berada pada OFF untuk memuat atau mengedit program.
2. Baca program di layar PROGRAM. Perhatikan alarm saat kontrol membacanya. Catat nomor dan teks setiap alarm.
3. Aktifkan machine lock ([M.LCK]) dan jalankan program dalam mode MEM. Sumbu tidak bergerak. Periksa pada layar grafik atau layar posisi bahwa:
   - jalurnya berupa persegi 20 x 20, bukan 20 x 20 µm dan tidak 1000 kali terlalu besar (masalah titik desimal);
   - titik awal berada di tempat yang disebutkan komentar program;
   - program berhenti pada setiap `M00`;
   - eksekusi berakhir pada `M02` tanpa alarm.
4. Matikan machine lock.

## Langkah 2 - dry run tanpa kawat terpasang

1. Naikkan Z sehingga nosel atas berada cukup jauh dari pelat.
2. Jangan masukkan kawat. Biarkan daya pemesinan ([ELEC]) dan air tetap mati.
3. Tempatkan pemandu kawat pada titik awal.
4. Jalankan program dalam mode MEM dengan kecepatan pemakanan yang lambat (mode dry run atau kecepatan meja paling rendah). Pada setiap `M00`, tekan [START] lagi.
5. Perhatikan pemandu kawat mengikuti persegi. Hentikan dengan [HOLD] jika nosel mendekati klem.

## Langkah 3 - potong persegi pada bahan sisa

1. Gunakan kondisi yang lembut dari tabel kondisi Anda sendiri (daya rendah).
2. Masukkan kawat di titik awal, dengan kawat vertikal.
3. Jalankan program. Pada `M00` pertama, muat kondisi, lalu tekan [START].
4. Setelah pemotongan, pada `M00` kedua, potong kawat dan keluarkan slug.
5. Ukur persegi tersebut. Laporkan ukuran yang Anda ukur serta kawat, celah, dan ofset yang Anda gunakan.

## Opsi post-processor yang dapat dicoba jika kontrol menolak suatu word

| Opsi | Bawaan | Coba ini jika |
|---|---|---|
| Format angka | Titik desimal (`X12.5`) | Persegi 1000 kali terlalu kecil atau kontrol menolak titik desimal: pilih Integer um (`X12500`) |
| Titik awal | `G92 X Y` | Kontrol menolak `G92`: pilih Work offset, atur titik nol benda kerja di kontrol |
| Tulis G21 / G20 | aktif | Kontrol menolak `G21` |
| Tulis baris O | aktif | Kontrol menolak baris `O` di dalam file |
| Pemanggilan kondisi | Berhenti `M00` dan sebuah catatan | Anda memastikan bahwa `G210 U<n>` memanggil kondisi yang tersimpan |
| Akhiran baris | LF | Transfer memerlukan CR LF |

## Pertanyaan terbuka

Harap jawab setiap pertanyaan di issue atau PR, beserta teks alarm jika ada.

1. Apakah HS-70A membaca titik desimal (`X12.5`), atau µm bilangan bulat (`X12500`)?
2. Apakah mesin ini menerima `G21` dan `G20`?
3. Apakah mesin ini menerima `G92 X Y`? Jika tidak, kode mana yang menetapkan titik awal?
4. Apakah mesin ini menerima `%` dan baris `O` di dalam file?
5. Kode mana yang memanggil kondisi tersimpan (`G210 U<n>`)? Atau apakah Anda mengatur kondisi hanya di layar?
6. Dengan AWT: kode M mana yang memasukkan kawat (M522?) dan kode M mana yang memotongnya (potong kawat)?
7. Kode mana yang mengaktifkan tirus, dan word mana yang memberikan sudutnya? (Post-processor menolak tirus sampai hal ini diketahui.)
8. Apakah bengkel Anda menggunakan `G41` / `G42 H<n>` (ofset kawat pada kontrol)?
9. Apakah kontrol menerima `M01`? (Post-processor menulis `M00` untuk setiap pemberhentian.)
10. Bagaimana program dikirim ke kontrol (Ethernet, RS-232C, floppy, USB)? Akhir baris, baud rate, dan parity apa yang digunakan?
11. Berapa langkah (stroke) sumbu X, Y, U, V, dan Z, serta sudut tirus maksimumnya?
12. Apakah fungsi chamfer/pembulatan sudut aktif secara bawaan?

Setelah pengujian selesai, laporkan dengan formulir issue "Machine support report".

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

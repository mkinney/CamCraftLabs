> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Menguji pascapemproses Brother HS-70A

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Pascapemproses `brother-hs-wire.cps` ("Brother HS Wire EDM") dan fail mesin `brother-hs70a.mch` ("Brother HS-70A") ditulis berdasarkan manual Brother, bukan berdasarkan pengawal yang sedang beroperasi (#7518). Belum ada sesiapa yang menjalankan outputnya pada HS-70A. Halaman ini memberitahu penguji pertama cara memeriksa atur cara dengan selamat, langkah demi langkah, dan perkara yang perlu dilaporkan.

Sumber dan halaman bagi setiap fakta terdapat dalam `docs/decisions/7518-brother-hs-wire-post.md`.

## Apa yang ditulis oleh pascapemproses

Penebuk segi empat sama 20 x 20 mm, yang dijana oleh pascapemproses dengan pilihan lalai, ialah atur cara ini (fail rujukan golden `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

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

Ofset 0.165 mm ialah set tetapan contoh (wayar 0.25 mm, sela 0.04 mm).

- `G92 X Y` bermaksud "wayar berada pada titik ini sekarang". Anda meletakkan wayar di situ sebelum mula kitaran (jog, pencarian tepi atau pemusatan lubang, wayar menegak), seperti yang diterangkan dalam manual operasi HS-70A untuk titik permulaan pemesinan.
- Atur cara berhenti (`M00`) supaya anda boleh memasukkan wayar dan memuatkan set tetapan, dan sekali lagi supaya anda boleh memutuskan wayar dan mengeluarkan slug.
- Tiada perkataan `F`: set tetapan menentukan kadar pemotongan.
- Tiada `G41` / `G42`: ofset wayar (jejari wayar campur sela bunga api) sudah termasuk dalam laluan. Tetapkan ofset pada pengawal kepada sifar, atau jangan panggil daftar ofset.
- Lengkok ialah `G2` / `G3` dengan `I J` diukur dari permulaan lengkok.

## Sebelum ujian pertama

1. Buka Machine editor pada "Brother HS-70A". Masukkan jarak gerakan paksi X, Y, U dan V mesin anda. Manual tidak memberikannya, jadi fail itu tidak mengandungi sebarang nilai tersebut.
2. Gantikan set tetapan contoh `1` dan `2`: tetapkan diameter wayar dan sela bunga api bagi set tetapan yang akan anda muatkan pada pengawal. Ofset laluan ialah separuh diameter wayar campur sela. Dengan nombor contoh, saiz bahagian adalah salah.
3. Jana dengan pascapemproses satu penebuk segi empat sama 20 x 20 mm (Wire Contour, side Punch, titik permulaan 10 mm di luar segi empat sama) pada plat skrap rata setebal kira-kira 10 mm.

## Langkah 1 - periksa atur cara pada skrin pengawal (tiada gerakan)

1. Muatkan fail ke dalam pengawal (lihat soalan di bawah untuk caranya). Kunci perlindungan data mesti berada pada OFF untuk memuatkan atau menyunting atur cara.
2. Baca atur cara pada skrin PROGRAM. Perhatikan penggera semasa pengawal membacanya. Catat nombor dan teks setiap penggera.
3. Hidupkan kunci mesin ([M.LCK]) dan jalankan atur cara dalam mod MEM. Paksi tidak bergerak. Periksa pada skrin grafik atau kedudukan bahawa:
   - laluan ialah segi empat sama 20 x 20, bukan 20 x 20 µm dan tidak 1000 kali terlalu besar (soalan titik perpuluhan);
   - titik permulaan berada di tempat yang dinyatakan oleh komen atur cara;
   - atur cara berhenti pada setiap `M00`;
   - larian berakhir pada `M02` tanpa penggera.
4. Matikan kunci mesin.

## Langkah 2 - larian kering tanpa memasukkan wayar

1. Naikkan Z supaya muncung atas berada cukup jauh dari plat.
2. Jangan masukkan wayar. Pastikan kuasa pemesinan ([ELEC]) dan air kekal dimatikan.
3. Letakkan pemandu wayar pada titik permulaan.
4. Jalankan atur cara dalam mod MEM dengan kadar suapan yang perlahan (mod larian kering atau kelajuan meja mesin paling rendah). Pada setiap `M00`, tekan [START] sekali lagi.
5. Perhatikan pemandu wayar mengikut segi empat sama itu. Hentikan dengan [HOLD] jika muncung menghampiri pengapit.

## Langkah 3 - pemotongan segi empat sama pada bahan skrap

1. Gunakan set tetapan yang lembut daripada jadual set tetapan anda sendiri (kuasa rendah).
2. Masukkan wayar pada titik permulaan, wayar menegak.
3. Jalankan atur cara. Pada `M00` pertama, muatkan set tetapan, kemudian tekan [START].
4. Selepas pemotongan, pada `M00` kedua, putuskan wayar dan keluarkan slug.
5. Ukur segi empat sama itu. Laporkan saiz yang anda ukur serta wayar, sela dan ofset yang anda gunakan.

## Pilihan pascapemproses untuk dicuba jika pengawal menolak sesuatu perkataan

| Pilihan | Lalai | Cuba ini apabila |
|---|---|---|
| Format nombor | Titik perpuluhan (`X12.5`) | Segi empat sama itu 1000 kali terlalu kecil atau pengawal menolak titik perpuluhan: pilih Integer um (`X12500`) |
| Titik permulaan | `G92 X Y` | Pengawal menolak `G92`: pilih Work offset, tetapkan sifar bahan kerja pada pengawal |
| Tulis G21 / G20 | hidup | Pengawal menolak `G21` |
| Tulis baris O | hidup | Pengawal menolak baris `O` dalam fail |
| Panggilan set tetapan | Hentian `M00` dan satu nota | Anda mengesahkan bahawa `G210 U<n>` memanggil set tetapan yang disimpan |
| Penamat baris | LF | Pemindahan memerlukan CR LF |

## Soalan terbuka

Sila jawab setiap soalan dalam isu atau PR, berserta teks penggera jika ada.

1. Adakah HS-70A membaca titik perpuluhan (`X12.5`), atau µm integer (`X12500`)?
2. Adakah ia menerima `G21` dan `G20`?
3. Adakah ia menerima `G92 X Y`? Jika tidak, kod manakah yang menetapkan titik permulaan?
4. Adakah ia menerima `%` dan baris `O` dalam fail?
5. Kod manakah yang memanggil set tetapan yang disimpan (`G210 U<n>`)? Atau adakah anda menetapkan set tetapan pada skrin sahaja?
6. Dengan AWT: kod M manakah yang memasukkan wayar (M522?) dan kod M manakah yang memutuskan wayar itu?
7. Kod manakah yang menghidupkan tirus, dan perkataan manakah yang memberikan sudutnya? (Pascapemproses menolak tirus sehingga perkara ini diketahui.)
8. Adakah bengkel anda menggunakan `G41` / `G42 H<n>` (ofset wayar pada pengawal)?
9. Adakah pengawal menerima `M01`? (Pascapemproses menulis `M00` untuk setiap hentian.)
10. Bagaimanakah atur cara dihantar ke pengawal (Ethernet, RS-232C, cakera liut, USB)? Penamat baris, kadar baud dan pariti yang manakah?
11. Apakah lejang X, Y, U, V dan Z, serta sudut tirus maksimum?
12. Adakah fungsi serong/bulat pada bucu dihidupkan secara lalai?

Apabila ujian selesai, laporkannya dengan borang isu "Machine support report".

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

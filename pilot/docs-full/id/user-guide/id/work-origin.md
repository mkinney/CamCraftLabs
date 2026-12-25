> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Letak titik nol benda kerja, dan cara mengubahnya

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Setiap setting benda kerja memiliki satu titik nol benda kerja (WCS). Itulah titik yang disebut program sebagai X0 Y0 Z0, dan titik yang Anda sentuh (touch off) di mesin. Jika titik nol di mesin dan titik nol di CamCraft bukan titik yang sama, program akan memotong di tempat yang salah, misalnya di ruang kosong di atas komponen. Periksa hal ini sebelum potongan pertama.

## Tempat CamCraft menyebutkan letak titik nol

- **Halaman WCS** (klik baris **WCS** milik setting benda kerja di browser). Baris di bawah judul menyebutkan posisi titik nol dengan kata-kata, misalnya `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Lembar petunjuk penyetelan mesin untuk operator** memuat kata-kata yang sama pada baris `origin:`, di bawah angka-angka (nilai) WCS.
- **Viewport** menggambar titik nol sebagai tiga sumbu (triad) WCS.

Kata-kata tersebut menyatakan posisi titik nol terhadap kotak benda kerja, atau terhadap batas model jika tidak ada benda kerja. Kiri dan kanan mengikuti X, depan dan belakang mengikuti Y (Anda berdiri di depan, di -Y), serta bawah dan atas mengikuti Z. Titik nol yang tidak berada di sudut, di tengah tepi, atau di pusat kotak dinyatakan sebagai jarak dari sisi kiri, depan, dan atas kotak.

Kata-kata tersebut selalu menyebut benda kerja sesuai posisinya di meja mesin, dilihat dari depan mesin. Hal ini berlaku pada setting benda kerja yang komponennya diluruskan atau dicekam ulang (dibalik atau diputar), dan juga dengan titik nol benda kerja yang diputar: kotak benda kerja diletakkan di atas meja, dan memutar titik nol mengubah sumbu program, bukan sudut tempat titik nol berada.

Titik nol pada setting benda kerja yang baru berada di titik nol global (world) sampai Anda menempatkannya.

## Cara mengubahnya

Pada halaman WCS, lakukan salah satu:

- klik salah satu dari sembilan titik **Anchor on** (setelah memilih level Z-nya), yang langsung menempatkan titik nol; atau
- ketik **X / Y / Z origin** dan sudut-sudutnya, lalu klik **Set origin** di bagian bawah halaman, di samping **Close**. Tombol tersebut berwarna abu-abu selama tidak ada isian ketikan yang menunggu untuk diterapkan.

Selama nilai yang diketik belum diterapkan, bagian bawah halaman menampilkan **Origin not applied**. Menutup halaman tidak menerapkan nilai tersebut. Putaran seperempat dan **Level** langsung diterapkan.

Daftar tarik-turun titik nol (G54-G59) di bawah halaman hanya memilih kata yang ditulis oleh post-processor. Daftar tersebut tidak memindahkan titik nol.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

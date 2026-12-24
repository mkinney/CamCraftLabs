+++
title = "Menguji coba program"
description = "Simulasi, verifikasi dan arti penolakannya, dry run, single block, serta pemeriksaan komponen pertama."
weight = 7
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

## Prinsip-prinsipnya

Sebuah program adalah klaim bahwa suatu lintasan aman dan membuang bahan yang benar. Buktikan secara bertahap, setiap tahap lebih murah daripada tabrakan:

1. **Simulate** benda kerja yang sedang dipotong, dan bandingkan hasilnya dengan model.
2. **Dry run** di mesin dengan spindel mati dan pahat jauh di atas komponen (misalnya dengan offset Z dinaikkan), sambil mengamati seluruh lintasan untuk mencari hal yang tidak terduga.
3. Jalankan potongan pertama dengan **Single block**: satu baris setiap kali, dengan override kecepatan pemakanan dan gerakan cepat diturunkan, satu tangan siap di tombol stop, sambil mengamati sisa jarak tempuh (distance to go).
4. **Komponen pertama.** Potong satu komponen, ukur, dan baru setelah itu jalankan seluruh batch.

Perangkat lunak memeriksa fakta model, benda kerja, pahat, dan mesin yang diberikan kepadanya. Perangkat lunak tidak dapat melihat klem yang lupa Anda masukkan atau panjang pahat yang salah.

## Yang dilakukan CamCraft

- **Simulate** memutar program terhadap benda kerja. **Deviate** mewarnai tempat bahan masih tersisa atau tempat program membuat potongan ke dalam komponen, sedangkan **Frame rest** dan **Frame gouge** menuju titik terburuk dari masing-masing. **Paths** menampilkan lintasan pahat yang tersimpan di cache secara bersamaan.
- **Verify** berjalan saat **Post**. Program hanya ditulis jika setiap operasi sudah dibuat dan mutakhir, tidak ada yang membawa peringatan yang memblokir, dan seluruh program lolos: tidak ada pemotongan berlebih pada komponen, tidak ada gerakan yang menabrak fixture, tidak ada gerakan cepat yang menembus benda kerja, dan tidak ada gerakan yang melampaui batas yang dinyatakan oleh mesin yang terpasang. Lihat [Posting](@/guide/check-and-post/posting.md).
- **Arti sebuah penolakan.** Pesannya menyebutkan operasi dan masalahnya. Penolakan karena pemotongan berlebih (gouge) berarti pahat yang disimulasikan membuang bahan model; penolakan karena peringatan menyebutkan gerakan yang ditandai, yang juga ditandai di viewport. Tabel pesan umum ada di [Membaca penolakan](@/guide/reference/refusals.md) dan [Pemecahan masalah](@/guide/reference/troubleshooting.md).
- **Mengapa menolak, bukan sekadar memperingatkan.** Peringatan pada dialog biasanya diklik begitu saja dan program tetap di-posting. Jika keluaran dapat menggerakkan pahat ke dalam komponen atau fixture, CamCraft tidak menulis apa pun, dan membiarkan file yang sudah ada tidak berubah. Catatan saran ditampilkan pada operasi tanpa menahan post. Contohnya mutu scallop, jarak pencarian probe, jangkauan galur, pilihan gerakan masuk, dan besar kontak pahat. Baca catatan ini sebelum memotong; catatan tidak menggantikan pemeriksaan tabrakan.
- **"Not judged" (tidak dinilai) bukan berarti "fine" (aman).** Pemindaian bahan tersembunyi yang mencapai batas anggarannya dilaporkan sebagai tidak dinilai dan menahan post. Hasil itu tidak pernah dianggap sebagai sisa bahan nol. Jika simulasi benda kerja untuk program tidak dapat diselesaikan, alasannya dilaporkan. Posting hanya dapat dilanjutkan jika pemeriksaan operasi yang mutakhir mencakup program dan pemeriksaan wajib lainnya lolos; jika tidak, posting ditolak. Dalam mode Envelope, potongan lurus dengan end mill datar atau bull-nose dalam posisi tegak diperiksa terhadap solid model untuk mencari pemotongan berlebih; setiap potongan busur atau miring dengan pahat tersebut ditolak demi keamanan sebagai pemotongan berlebih. Untuk 3D Finish Waterline dengan pahat tersebut, Envelope kemudian mengukur sisa benda kerja: bekas undakan antarlevel ditampilkan sebagai catatan scallop, dan benda kerja di sudut yang lebih sempit daripada pahat disebutkan (jenis MCP `rest_unformed`) serta menahan post. Untuk potongan lain apa pun dengan end mill datar atau bull-nose, Envelope tidak mengukur sisa benda kerja. Setelah pemeriksaan geometri tegak selesai, Envelope melaporkan `flat or bull-nose rest unmeasured from move <n>` (jenis MCP `rest_unjudged`) dan menahan post, bukan menganggap sisa benda kerja nol. Sebaliknya, potongan busur atau miring yang tidak dapat dinilai melaporkan pemotongan berlebih, tanpa peringatan material sisa ini. (3D Finish menerima end mill datar atau bull-nose hanya dalam pola Waterline; operasi frais Envelope lainnya tetap memerlukan pahat ball-nose.)
- **Benda kerja yang tidak dapat dijangkau pahat ball-nose.** Pada lintasan ball-nose tegak, benda kerja yang tersembunyi di bawah bahan komponen itu sendiri - lubang melintang tertutup, sebuah undercut - yang tidak dapat disentuh oleh posisi pahat ball-nose dari atas mana pun tanpa membuat potongan pada komponen di atasnya, disebutkan beserta kedalaman dan tempatnya (jenis MCP `beyond_reach`) dan tidak menahan post: setting benda kerja lain atau pahat undercut harus memotongnya. Pada lintasan miring, benda kerja tersebut tetap menjadi sisa benda kerja lintasan itu dan menahan post; pada pahat ball-nose berleher, jangkauan berakhir di leher, sehingga benda kerja di bawah atap yang bagian bawahnya dapat dilewati leher juga menahan post.
- **Lembar setting benda kerja** mencantumkan pahat setiap setting benda kerja menurut urutan penggantian, beserta perkiraan waktu, untuk operator.

Lolos pemeriksaan (gerbang hijau) bukanlah jaminan. Lakukan langkah dry run, single block, dan komponen pertama di atas pada setiap program baru.

## Simulasi benda kerja di CamCraft

Poin-poin berikut menjelaskan apa yang dilakukan simulasi benda kerja dalam rilis ini:

- Ketika baris Stock (benda kerja) dari setting benda kerja yang aktif disembunyikan di Browser, baris di bawah kontrol pemutaran simulasi menampilkan: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Benda kerja disembunyikan, sehingga pembuangan bahan tidak ditampilkan. Tampilkan baris Stock di Browser untuk melihatnya.)
- Ketika program memiliki lebih dari satu setting benda kerja, simulasi menampilkan benda kerja yang belum dipotong. Ini hanya untuk tampilan. Kartu pemutaran menampilkan "Uncut stock shown (display only)" (benda kerja yang belum dipotong ditampilkan, hanya untuk tampilan), dan baris di atas tampilan menyebutkan benda kerja yang digunakan operasi, misalnya "the operations of Setup2 use what Setup1 leaves behind" (operasi pada setting kedua menggunakan apa yang ditinggalkan setting pertama). Halaman pengaturan dari setting benda kerja semacam itu juga menyatakannya.
- Field engine memproses potongan lintasan panjang dan plunge dalam dari pahat lebar secara bagian demi bagian. Gerakan pendek pahat lebar juga menghasilkan potongan. Sebelumnya, field engine menolak gerakan yang dapat dipotong oleh column engine.
- Sisi benda kerja yang beberapa langkah float lebih panjang daripada jumlah bulat sel tidak mendapat kolom, slab, atau sel vonis tambahan.
- Dasar potongan yang terletak pada kisi sampel dijadikan mesh berupa solid tertutup yang valid dengan marching tetrahedra, juga ketika sampelnya membaca nilai sangat kecil dengan kedua tanda (positif dan negatif).
- Pemeriksaan mesh tertutup menolak tepi yang berada pada empat facet atau lebih, bukan hanya jumlah yang ganjil. Mesh seperti itu dialihkan ke marching tetrahedra.
- Ekspor benda kerja menulis mesh benda kerja hasil pemesinan sebagai solid tertutup, juga ketika sudut-sudutnya lebih berdekatan daripada presisi float file STL. Sebelum menulis, sudut-sudut yang menyatu di dalam file digabungkan dan diperiksa.
- Gerakan cepat frais vertikal yang melintasi komponen jadi akan diblokir. Cache finishing yang lama harus dibuat ulang.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

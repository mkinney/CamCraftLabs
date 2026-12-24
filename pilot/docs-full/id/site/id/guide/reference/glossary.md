+++
title = "Daftar istilah"
description = "Arti istilah-istilah CamCraft, dengan kata-kata yang dipakai aplikasi, beserta halaman panduan yang membahas masing-masing."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Setiap entri menjelaskan cara CamCraft menggunakan istilah tersebut dan menautkan ke halaman panduan yang membahasnya secara mendalam. Istilah disusun menurut abjad.

**Adaptive.** Jenis operasi frais Milling 2D yang melakukan pengkasaran suatu area dengan lintasan adaptif, dan juga salah satu strategi 3D Pocket. Lihat [Operasi](@/guide/operations/_index.md).

**Kemampuan.** Mask yang dinyatakan sebuah post `.cps` dalam manifesnya: 1 untuk frais dan 2 untuk pembubutan. Post yang tidak menyatakan mask dianggap tidak mendukung pembubutan, sehingga CamCraft tidak pernah menebak apa yang dipahami suatu dialek. Lihat [Posting](@/guide/check-and-post/posting.md#post-processors).

**Benda kerja terbawa.** Bahan yang ditinggalkan oleh suatu setting benda kerja. Setting benda kerja berikutnya dapat mengambilnya sebagai sumber benda kerja, menggantikan benda kerja mentah, sehingga verifikasi dan pemesinan sisa memperhitungkan bahan yang sudah dibuang. Setting benda kerja baru juga dapat membawa serta benda kerja dan titik nol dari setting benda kerja yang aktif. Lihat [Setting benda kerja](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Tabrakan.** Gerakan yang menghantam fixture. Post memeriksa seluruh program untuk mencari tabrakan dan menolak menulisnya jika ada gerakan yang menghantam fixture. Lihat [Posting](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Data CL.** Data lokasi pahat (cutter location data): daftar netral posisi pahat yang dihasilkan CAM sebelum post mana pun mengubahnya menjadi G-code. Lihat [Dari Model ke Mesin](@/guide/model-to-machine.md#the-five-steps).

**Dialek.** Ragam G-code khas suatu kontroler, yang ditulis oleh skrip post. Halaman Post menawarkan dialek berdasarkan namanya. Lihat [Posting](@/guide/check-and-post/posting.md#post-processors).

**Dry run.** Menjalankan program tanpa memotong (air cut, gerakan di udara), untuk menemukan alarm dan gerakan yang salah dengan aman. Lihat [Dari Model ke Mesin](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Konverter terpisah dari berkas CAD asli (native) ke desain SolidCraft (`.sc`). Konverter ini bukan bagian dari CamCraft. Lihat [Dari Model ke Mesin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Menghitung lintasan pahat suatu operasi dan memeriksanya. Proses generate yang tidak dapat membuat lintasan yang aman akan berhenti dengan pesan yang menyebut pengaturan atau geometri penyebabnya, dan tidak pernah meninggalkan lintasan yang hanya sebagian. Lihat [Operasi](@/guide/operations/_index.md#generating).

**Gouge (pemotongan berlebih).** Bahan yang terbuang dari komponen di tempat program memotong ke dalam model. Post menolak program yang mengandung gouge, dan Deviate menunjukkan letaknya. Lihat [Membaca penolakan](@/guide/reference/refusals.md#common-post-refusals).

**Pemegang pahat.** Tool holder yang menjadi penjepit pahat. Profil pemegang pahat digambar di editor pahat atau diambil dari pustaka pemegang pahat, dan pemegang pahat yang mengenai komponen ditandai sebagai peringatan pada operasi. Panduan ini memuat rinciannya di [Pahat dan pustaka pahat](@/guide/set-up/tools.md#holders-and-profiles).

**Bodi pemegang pahat.** Bodi pemegang pahat, yaitu bagian di atas ujung depannya (nose) yang digambar pada tab Body di editor pahat. Bodi ini diperiksa terhadap komponen sama seperti bagian lain pemegang pahat. Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Live tooling.** Pahat bertenaga di turret mesin bubut atau mesin mill-turn. Jika suatu lintasan menyatakan sudut C spindel, itu adalah pekerjaan live tool: kata S menggerakkan live tool, dan benda kerja hanya berputar pada C. Lihat [Setting benda kerja](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` menyajikan CamCraft sebagai server MCP, sehingga agen AI dapat menjalankannya secara headless melalui perintah yang sama, yang dapat di-undo, seperti yang dipakai jendela aplikasi. Lihat [Posting](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** Dalam CamCraft, mesin bubut (pusat bubut multitugas) yang juga melakukan pengefraisan dengan live tooling, biasanya pada sumbu C, sehingga mesin ini mengefrais dan membubut dalam satu setting benda kerja. Mill-turning pada grup Setup menampilkan grup operasi frais dan grup operasi pembubutan. Mesin bawaannya adalah `millturn.mch` (Multitasking 5-axis). Kata yang sama terkadang dipakai untuk pembubutan pada mesin frais, yang merupakan setting benda kerja yang berbeda: lihat entri tersebut. Lihat [Setting benda kerja](@/guide/set-up/setups.md#machines).

**Model.** Mesh 3D, berkas STEP, atau desain SolidCraft yang diimpor (STL, OBJ, STEP, `.sc` atau `.solidcraft`) yang menggambarkan komponen. Impor dengan **Model** pada grup File. Lihat [Penggunaan pertama](@/guide/getting-started/first-run.md#a-first-toolpath).

**Berkas asli (native).** Berkas milik program CAD itu sendiri (`.f3d`, `.sldprt`), dengan riwayat fitur yang dapat diedit. CamCraft tidak membukanya: ekspor ke STEP, atau konversi dengan Dutchman. Lihat [Dari Model ke Mesin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operasi.** Satu langkah pemesinan: sebuah pahat, area yang akan dipotong, dan cara memotongnya, yang diatur pada tab Geometry, Heights, Passes, Lead in / Lead out, Feeds, dan (pada beberapa jenis) Machine. Lihat [Operasi](@/guide/operations/_index.md).

**Komponen.** Benda fisik yang sedang dikerjakan di mesin. Model menggambarkannya, benda kerja dipotong hingga menjadi komponen itu, dan Deviate membandingkan benda kerja hasil pemesinan dengannya. Lihat [Penggunaan pertama](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Post processor: skrip `.cps` yang mengubah operasi-operasi menjadi program NC untuk satu kontroler. Setiap setting benda kerja memilih post-nya di halaman Post, atau memuat post sendiri dengan **Load post (.cps)**. Lihat [Posting](@/guide/check-and-post/posting.md#post-processors).

**Fidelitas berkurang.** Model STEP yang diimpor dengan mesh yang lebih kasar daripada yang dijanjikan pengimpor. Halaman model menandainya, dan gerbang program menolak melakukan posting berdasarkan hasil pemeriksaan yang tidak dapat dijaminnya sampai model diimpor lagi dengan anggaran langkah (step budget) yang lebih tinggi. Lihat [Penggunaan pertama](@/guide/getting-started/first-run.md#a-first-toolpath).

**Penolakan.** CamCraft tidak mau melakukan tindakan yang tidak dapat dibuatnya aman. Posting, perubahan, atau proses generate yang ditolak tidak menulis apa pun dan menyebutkan alasannya; ini bukan crash. Lihat [Membaca penolakan](@/guide/reference/refusals.md).

**Bahan sisa.** Bahan yang masih belum terpotong setelah operasi-operasi sebelumnya, yang menjadi dasar kerja operasi berikutnya dan pemesinan sisa. **Frame rest** mengarahkan tampilan ke titik belum terpotong yang paling parah. Lihat [Operasi](@/guide/operations/_index.md#checking).

**Setting benda kerja.** Satu cara komponen dipegang pada satu mesin: benda kerja, titik nol, mesin, post, fixture, pahat, dan operasinya. Lihat [Setting benda kerja](@/guide/set-up/setups.md).

**Lembar setting benda kerja.** Halaman teks untuk satu setting benda kerja yang mencantumkan pahatnya menurut urutan penggantian, beserta panjang pemotongan, panjang gerakan cepat, dan perkiraan waktu. **Export setup sheets…** menulis lembar ini; posting tidak menulisnya. Lihat [Setting benda kerja](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Mode kontrol yang menjalankan satu baris, lalu menunggu. Ini cara yang aman untuk menjalankan program baru selangkah demi selangkah. Lihat [Uji coba program](@/guide/fundamentals/proving-out.md).

**Usang (stale).** Operasi yang lintasan pahatnya tidak lagi sesuai dengan masukannya: model, benda kerja, pahat, titik nol, atau pengaturannya sendiri berubah setelah lintasan itu dibuat. Operasi yang usang memblokir posting sampai di-generate lagi. Lihat [Operasi](@/guide/operations/_index.md#generating).

**Kedalaman pemakanan.** Kedalaman potong per lintasan di sepanjang sumbu pahat, sebuah pengaturan pada tab Passes. Lihat [Operasi](@/guide/operations/_index.md#the-settings-tabs).

**Step over.** Jarak ke samping antara lintasan yang bersebelahan, sebuah pengaturan pada tab Passes. Auto menerapkan hukum scallop pada jenis operasi yang menyediakannya. Lihat [Operasi](@/guide/operations/_index.md#the-settings-tabs).

**Stick-out.** Panjang dari ujung pahat ke muka ujung depan (nose) pemegang pahat: bagian mata potong (flute) ditambah shank, ditampilkan pada profil pemegang pahat dari pahat tersebut. Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md#holders-and-profiles).

**Benda kerja.** Blok mentah yang dipotong menjadi komponen: balok, silinder, atau salinan sebuah model, yang diatur dengan **Stock** pada grup Setup. Verify dan simulasi memotong ke dalamnya. Lihat [Setting benda kerja](@/guide/set-up/setups.md).

**Allowance.** Bahan yang ditinggalkan pada komponen untuk dibuang oleh operasi berikutnya, diatur sebagai **Stock to leave** pada tab Passes. Lihat [Operasi](@/guide/operations/_index.md#the-settings-tabs).

**Nomor pahat.** Nomor `T` yang dipanggil program (disebut juga nomor pocket). Nomor ini harus cocok dengan pahat yang terpasang di tempat tersebut pada mesin, dan dengan baris pahat itu di tabel pahat pada kontrol. Lihat [Pahat dan pustaka pahat](@/guide/set-up/tools.md).

**Kompensasi panjang dan radius pahat.** Panjang terukur (`H`) dan radius (`D`) sebuah pahat, yang disimpan di kontrol di bawah nomor pahatnya. Lihat [Dari Model ke Mesin](@/guide/model-to-machine.md#at-the-machine).

**Spindel pahat.** Spindel yang memutar pahat, berbeda dengan spindel benda kerja yang memegang cekam. Perintah S dari post-processor frais menggerakkan spindel ini. Lihat [Setting benda kerja](@/guide/set-up/setups.md#machines).

**Lintasan pahat.** Gerakan pahat yang dihasilkan oleh sebuah operasi dan disimpan dalam cache pada operasi tersebut. **Paths** menampilkan semua lintasan pahat yang tersimpan dalam cache sekaligus. Lihat [Operasi](@/guide/operations/_index.md#generating).

**Pembubutan pada mesin frais.** Mesin frais yang digunakan sebagai mesin bubut: komponen berputar di spindel mesin frais, pahat bubut berdiri di atas meja mesin, dan setiap pahat memiliki titik nol sendiri. Sebagian bengkel juga menyebutnya "mill-turn", tetapi ini bukan jenis Mill-turn pada CamCraft (pahat berputar bertenaga pada mesin bubut). CamCraft memiliki mode komponen-di-spindel untuk cara ini pada setting benda kerja mesin frais, yang hanya dapat diatur melalui MCP. Hidung kolet dan pahat di meja yang bersebelahan belum diperiksa terhadap tabrakan: periksa sendiri jarak bebas tersebut.

**Verify.** Pemeriksaan seluruh program sebelum program ditulis: benda kerja hasil simulasi tidak mengalami pemotongan berlebih (gouge), tidak ada gerakan yang menabrak fixture, dan tidak ada gerakan yang melampaui batas yang dinyatakan oleh mesin yang terpasang. Lihat [Posting](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Sistem koordinat kerja yang dipakai untuk menulis program. Setiap setting benda kerja memiliki satu WCS, dan post-processor memberinya label G54 sampai G59. Lihat [Setting benda kerja](@/guide/set-up/setups.md#work-offset).

**Titik nol (work offset).** Penempatan WCS pada benda kerja, diatur dengan **Origin** pada grup Setup. Ketinggian yang diukur dari titik nol membaca titik nol milik setting benda kerja tersebut. Lihat [Setting benda kerja](@/guide/set-up/setups.md#work-offset).

**Spindel benda kerja.** Spindel yang memegang cekam pada mesin bubut atau mill-turn. Bagian program pembubutan dibuka pada spindel ini, dan kecepatan rpm konstan (G97) yang melebihi rating cekam pada setting benda kerja akan ditolak, bukan dibatasi ke nilai rating tersebut. Lihat [Setting benda kerja](@/guide/set-up/setups.md#machines).

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

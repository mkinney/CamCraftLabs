+++
title = "Pemecahan masalah"
description = "Temukan pesan yang Anda lihat, pelajari artinya dan cara memperbaikinya."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Halaman ini disusun menurut apa yang Anda lihat. Temukan pesannya (atau bagian awalnya; bagian dalam kurung sudut diisi dengan operasi, pahat, atau angka Anda), baca artinya, lalu ikuti cara perbaikannya. Untuk aturan di balik penolakan, lihat [Membaca penolakan](@/guide/reference/refusals.md).

## Aplikasi tidak mau membuka jendela

### `no GPU adapter could render to this window`

**Arti.** CamCraft menggambar dengan kartu grafis, dan tidak satu pun adapter yang dicobanya dapat menampilkan gambar ke jendela. Pesan tersebut kemudian mencantumkan apa yang sudah dicoba dan apa yang dilewati.

**Penyebab.** Driver grafis lama atau tidak ada; desktop jarak jauh atau mesin virtual tanpa GPU; driver yang hanya berfungsi pada satu backend grafis.

**Perbaikan.**
1. Perbarui driver grafis dan jalankan aplikasi lagi.
2. Pilih backend: jalankan CamCraft dengan `--gpu-backend dx12`, `metal`, `vulkan` atau `gl`, atau atur variabel lingkungan `CAMCRAFT_GPU_BACKEND` ke salah satunya. Flag diutamakan daripada variabel.
3. Jika kartu yang dipakai salah, sebutkan kartu yang Anda inginkan dengan `--gpu <part of its name>` (atau `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Arti.** Backend yang Anda minta bukan salah satu dari keempatnya. CamCraft menolaknya dengan menyebut namanya, bukan diam-diam memilih yang lain.

**Perbaikan.** Perbaiki ejaan pada `--gpu-backend` atau `CAMCRAFT_GPU_BACKEND`. Flag tanpa nilai (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) ditolak dengan cara yang sama: berikan nilainya.

## Desktop membeku atau memulai ulang saat CamCraft dibuka (Linux, dua GPU)

**Arti.** Anda memiliki lebih dari satu kartu grafis, dan CamCraft menggambar jendelanya pada kartu diskret yang tidak tersambung ke monitor, sedangkan monitor Anda tersambung ke kartu lain (sering kali kartu yang terpasang di dalam prosesor). Beberapa desktop Wayland gagal mengambil gambar dari kartu yang tidak menggerakkan monitor. Hal ini terlihat pada KDE Plasma 6.8 dengan kartu Intel Arc di komputer desktop: desktop mencatat `Vulkan device lost` di log dan dapat macet total (crash), yang menutup semua jendela yang terbuka. Program lain pada kartu yang sama juga mengalami hal serupa, misalnya `vkcube`, jadi penyebabnya adalah desktop dan driver grafis, bukan CamCraft.

Log (`camcraft.log`) menyebutkan kartu mana yang digunakan. Jika kartu kedua tersedia, log juga berisi baris yang diawali `gpu: drawing on the discrete`.

**Perbaikan.** Pilih kartu tempat monitor Anda tersambung:
1. Jalankan CamCraft dengan `--gpu <part of its name>`, misalnya `--gpu "UHD Graphics 630"`, atau atur `CAMCRAFT_GPU` ke teks yang sama. Nama-namanya ada pada baris `gpu: seen` di log.
2. Atau jalankan melalui X11 sebagai ganti Wayland, yang tetap memakai kartu diskret: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Komputasi GPU beralih ke CPU

Log dapat melaporkan `uncaptured GPU error` atau `GPU compute device lost`. Perangkat komputasi bersama kemudian tetap dinonaktifkan selama sisa proses berjalan. CamCraft menyimpan alasan kegagalan pertama, mencatatnya di log satu kali, dan memakai jalur CPU untuk perhitungan potongan benda kerja berikutnya. CamCraft tidak berulang kali membuat ulang perangkat komputasi yang gagal.

Untuk memulai dengan komputasi dinonaktifkan, atur `CAMCRAFT_GPU_COMPUTE=off` sebelum menjalankan CamCraft. Ini tidak memilih adapter yang menggambar jendela. Peralihan komputasi bukanlah pemulihan dari setiap kegagalan driver grafis: jika jendela tidak dapat dirender, gunakan langkah pemecahan masalah jendela di atas. Peralihan ke CPU tidak meniadakan verifikasi dan tidak memastikan keselamatan mesin.

## Posting

Semua pesan ini muncul di jendela **Post refused**; tidak ada apa pun yang ditulis ke berkas.

### `no operations to post`

**Arti.** Dokumen tidak memiliki operasi untuk ditulis.

**Perbaikan.** Tambahkan operasi, lalu buat lintasan pahatnya dan lakukan post lagi.

### `no operations to post: every operation is suppressed`

**Arti.** Ada operasi, tetapi semuanya dimatikan, sehingga program akan kosong.

**Perbaikan.** Aktifkan kembali operasi yang seharusnya ada dalam program.

### `<operation>: no toolpath yet - generate it first`

**Arti.** Lintasan pahat operasi belum pernah dibuat, sehingga tidak ada yang dapat di-post.

**Perbaikan.** Pilih operasi dan klik **Generate**, lalu lakukan post lagi.

### `<operation>: inputs moved since generation - regenerate before posting`

**Arti.** Lintasan pahat operasi sudah usang. Model, benda kerja, pahat, titik nol benda kerja, atau pengaturan operasi itu sendiri berubah setelah lintasan dibuat. Halaman operasi menampilkan status yang sama sebagai `Stale`, beserta alasannya.

**Perbaikan.** Pilih operasi dan klik **Generate**. Untuk menemukan setiap operasi yang usang, cari `Stale` pada halaman operasi. Pahat bernama sama yang dimuat dari berkas pustaka pahat juga membuat operasi yang memakainya menjadi usang: buat ulang lintasan pahat operasi tersebut.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Arti.** Pahat yang dipakai untuk membuat operasi telah dihapus, bukan lagi sebuah pahat, atau tidak dapat memotong jenis operasi ini (pesan menyebutkan apa yang dibutuhkan operasi). Membuat ulang tidak akan membantu, sehingga post diblokir dengan menyebutkan namanya.

**Perbaikan.** Buka operasi, pilih pahat yang sesuai pada tab Geometry-nya (atau tambahkan kembali pahat tersebut), lalu klik **Generate** lagi.

### `<operation>: tool <n> is not in the library`

**Arti.** Nomor pahat operasi tidak ada dalam pustaka pahat dokumen.

**Perbaikan.** Tambahkan pahat tersebut, atau pilih pahat lain untuk operasi itu, lalu buat ulang.

### `post blocked - <operation>: <n> warning(s): ...`

**Arti.** Pemeriksaan milik operasi itu sendiri menemukan sesuatu yang tidak aman pada lintasan pahatnya. Gerakan yang ditandai diperlihatkan di viewport. Baris-baris di bawah menjelaskan peringatan yang umum.

**Perbaikan.** Baca peringatan, perbaiki pengaturan atau geometri yang disebutkan masing-masing, lalu buat ulang.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Arti.** Simulasi seluruh program menemukan bahan yang terbuang dari komponen, pada sejumlah sel grid, beserta kedalaman terburuk dan lokasinya.

**Penyebab.** Allowance yang terlalu kecil atau negatif; pahat yang terlalu besar untuk sebuah pojok; benda kerja atau model yang ditempatkan secara keliru relatif terhadap satu sama lain; lintasan pahat operasi sebelumnya yang memotong ke dalam permukaan finishing.

**Perbaikan.**
1. Jalankan **Simulate** dan **Deviate** untuk melihat lokasinya.
2. Perbaiki operasi yang memotong di sana (periksa allowance, pahat, dan kedalamannya) lalu buat ulang lintasan pahatnya.
3. Lakukan post lagi.

### `stock sim did not judge this program: ...`

**Arti.** Simulasi benda kerja tidak dapat memeriksa program, sehingga CamCraft tidak dapat menyatakan bahwa program itu aman. Jika tidak ada pula pemeriksaan lain yang mencakup operasi tersebut, post ditolak, bukan diloloskan tanpa dinilai.

**Perbaikan.** Baca alasan setelah titik dua. Alasan yang umum adalah benda kerja belum ada (lihat entri `no stock yet` di bawah) atau ada operasi tanpa hasil yang baru: atur benda kerja, buat ulang lintasan pahat operasi yang disebutkan, lalu lakukan post lagi.

### `<operation> carries no generator-time verify verdict`

**Arti.** Lintasan pahat operasi dibuat tanpa pemeriksaan keselamatan yang berjalan saat pembuatan, sehingga tidak ada yang menilainya.

**Perbaikan.** Buat ulang lintasan pahat operasi tersebut.

## Operasi menjadi usang (stale) setelah pembaruan

Build baru dapat memperbaiki cacat pada generator lintasan pahat. Jika perbaikan itu mengubah lintasan pahat, setiap lintasan pahat tersimpan (cache) yang disimpan proyek sebelum perbaikan akan terbaca usang (stale) satu kali. Buat ulang lintasan pahat operasi-operasi tersebut sebelum Anda melakukan post. Dengan begitu, gerakan lama yang salah tidak akan pernah bisa di-post tanpa pemberitahuan.

## Peringatan verifikasi (tabrakan)

Peringatan ini muncul di halaman operasi dan di viewport, serta memblokir post.

### `shank/holder at move <n> collides with the uncut stock` (atau `... the part or an island`)

**Arti.** Tangkai (shank) atau pemegang pahat masuk ke dalam bahan pada gerakan tersebut: pahat terlalu pendek untuk kedalaman itu, atau pemegang pahat terlalu lebar untuk ruang yang tersedia.

**Perbaikan.** Gunakan pahat yang lebih panjang atau tonjolan pahat (stickout) yang lebih besar (**Tools**, pemegang dan panjang pahat), pemegang pahat yang lebih ramping, atau kedalaman potong yang lebih dangkal, lalu buat ulang.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Arti.** Jarak pemegang pahat ke komponen atau benda kerja yang belum terpotong lebih kecil daripada jarak amannya.

**Perbaikan.** Sama seperti di atas: tonjolan pahat (stickout) yang lebih besar atau pemegang pahat yang lebih kecil.

Simulasi NC untuk program eksternal (program yang tidak dibuat oleh CamCraft) juga membaca pahat sebagaimana terpasang: tonjolan pahatnya (stick-out), leher yang digambar, dan bodi pemegang pahatnya, yang dinilai terhadap komponen, bukan sebagai silinder polos. Jadi, kerah pemegang pahat yang menghantam komponen dalam program seperti itu dilaporkan sebagai temuan bodi oleh simulasi, dan tidak lolos tanpa pemberitahuan.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Arti.** Sebuah gerakan cepat akan melintas menembus benda kerja, bukan di atasnya. Gerakan itu berada di bawah bidang aman (clearance), atau berada pada bidang aman dan bidang itu sendiri berada di dalam benda kerja. Dalam kasus kedua, operasi juga memuat catatan `Clearance in stock: ...` beserta ketinggiannya.

**Perbaikan.** Naikkan ketinggian aman (clearance) pada tab Heights milik operasi hingga sama dengan bagian atas benda kerja atau lebih tinggi, lalu buat ulang. Menurunkan permukaan benda kerja dengan facing pada operasi sebelumnya tidak memperbaiki bidang aman yang berada di dalam benda kerja: gerakan pertama operasi tetap harus bebas dari benda kerja sebagaimana keadaannya pada awal (lihat entri tentang gerakan cepat pertama di bawah).

Simulasi NC untuk program yang di-post atau program eksternal memotong benda kerja sesuai urutan program dan menilai setiap gerakan cepat terhadap benda kerja yang disisakan oleh gerakan-gerakan sebelumnya, sehingga gerakan cepat ke dalam benda kerja yang belum dipotong juga ditemukan di sana. Gerakan cepat yang tidak dapat dijangkau pemeriksaan dalam batas anggarannya terbaca "rapid move <n> was not judged (station budget spent)". Itu bukan berarti lolos.

### `tool meets the part on rapid move <n>`

**Arti.** Pahat, tangkainya (shank), atau pemegang pahatnya menyentuh komponen jadi pada gerakan cepat. Gerakan itu dapat berupa gerakan naik atau turun, tidak hanya gerakan melintang. Ini bukan pesan tentang benda kerja di atas: bidang aman (clearance) bisa saja sudah benar. Diagnostik menampilkan gerakan cepat yang mengenai komponen dalam kelompok tersendiri, terpisah dari gerakan cepat yang mengenai benda kerja, masing-masing dengan nomor gerakannya. `verify` pada MCP melaporkan jenis `rapid_in_part`. Temuan ini memblokir post.

**Perbaikan.** Pilih gerakan yang disebutkan di viewport. Jauhkan gerakan masuk atau gerakan penghubung dari komponen, naikkan ketinggian penarikan (retract) atau ketinggian aman (clearance), atau gunakan rakitan pahat yang lebih pendek atau lebih ramping. Kemudian buat ulang.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Arti.** Setelah penggantian pahat, mesin tidak mengetahui posisi pahat di atas meja. Mesin terlebih dahulu bergerak naik atau turun ke ketinggian aman (clearance), lalu bergerak melintang ke titik awal operasi pada ketinggian tersebut. Gerakan itu dapat melintas di atas bagian mana pun dari benda kerja atau fixture mana pun. (Post Haas sebagai gantinya naik ke ketinggian aman mesin jika file mesin menyatakannya, lalu turun di titik awal operasi. Pemeriksaannya sama.) Di sini ketinggian aman `Z<h>` lebih rendah daripada bagian atas benda kerja atau fixture (`Z<t>`), sehingga gerakan tersebut bisa menabraknya. Pemeriksaan membaca seluruh benda kerja sebagaimana keadaannya pada awal dan setiap fixture dalam setting benda kerja, di mana pun letaknya, karena tempat asal datangnya pahat tidak diketahui. Pada operasi miring (3+2), ketinggian diukur sepanjang pahat yang dimiringkan, dari titik nol bidang miring.

**Perbaikan.** Naikkan ketinggian aman (clearance) pada tab Heights milik operasi hingga di atas `Z<t>`, lalu buat ulang. Hal ini juga berlaku untuk operasi di dalam pocket yang sudah dipotong oleh operasi sebelumnya: ketinggian amannya tetap harus melewati bagian atas benda kerja sebagaimana keadaannya pada awal, serta bagian atas setiap fixture.

Saat melakukan post dan **Verify**, pemeriksaan ini dibaca lagi terhadap fixture dan benda kerja sebagaimana keadaannya sekarang, tanpa membuat ulang. Fixture yang Anda tambahkan atau tinggikan setelah Generate akan tertangkap saat post, dan fixture yang Anda pindahkan menjauh dari gerakan pertama tidak lagi menahannya. Jika pembacaan baru itu tidak dapat selesai, atau tidak dapat menilai meja mesin, hasil penilaian dari Generate terakhir tetap berlaku, dan baris post menyatakannya. Halaman operasi menampilkan hasil penilaian dari Generate terakhir sampai lintasan pahat operasi tersebut dibuat ulang.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Arti.** Pemeriksaan yang sama dengan entri di atas, pada operasi miring (3+2). Ketinggian diukur sepanjang pahat yang dimiringkan. `<h>` adalah ketinggian aman (clearance) sebagaimana ditetapkan oleh operasi, dan `<t>` adalah sudut tertinggi benda kerja atau fixture, yang diukur dengan cara yang sama. Sudut tertinggi berada di sisi yang terangkat oleh kemiringan, sehingga bisa lebih tinggi daripada bagian atas benda kerja saat benda kerja dalam posisi tegak.

**Perbaikan.** Naikkan ketinggian aman (clearance) pada tab Heights milik operasi sedikitnya `<d>` mm, lalu buat ulang.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Arti.** Pahat, pemegang pahat, atau suatu gerakan cepat menghantam ragum, klem, atau fixture lain dalam setting benda kerja. Pemeriksaan menggunakan pahat sebagaimana terpasang: tonjolan pahat (stick-out), leher yang digambar, dan bodi pemegang pahat. Simulasi NC untuk program yang di-post menilai bentuk terpasang yang sama terhadap fixture.

**Perbaikan.** Pindahkan atau ubah ukuran fixture pada halaman Fixtures milik setting benda kerja, atau ubah operasi agar tetap menghindarinya (pahat yang lebih panjang, pendekatan yang berbeda), lalu buat ulang.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Arti.** Setting benda kerja memiliki pencekam benda kerja, dan pemeriksaan fixture dijalankan tanpa rumah spindel, karena file mesin tidak menyatakan ukurannya (atau tidak ada mesin yang dipasang: baris tersebut kemudian berbunyi "no machine is mounted"). Pahat, tangkai (shank), dan pemegang pahat sudah diperiksa. CamCraft tidak pernah mengasumsikan ukuran rumah spindel. Laporan verifikasi dan simulasi NC sama-sama memberikan baris ini. Ini adalah baris "not judged" (tidak dinilai), bukan berarti lolos.

**Perbaikan.** Nyatakan diameter dan panjang bodi spindel pada head mesin (`body_diameter` dan `body_length` dalam file `.mch`), atau pasang mesin yang menyatakannya, lalu verifikasi lagi. Sebelum itu, periksa di mesin jarak aman antara rumah spindel dan pencekam benda kerja.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Arti.** Setting benda kerja memiliki pencekam benda kerja, dan file mesin hanya menyatakan hidung spindel (`body_nose_only: true`). Pemeriksaan fixture menilai pahat, tangkai (shank), pemegang pahat, dan hidung spindel, tetapi tidak menilai head spindel yang lebih lebar di atas hidung. File Tormach PCNC 770 dan PCNC 1100 memberikan baris ini: Tormach menerbitkan ukuran hidungnya, tetapi tidak bentuk lengkap head-nya. Ini adalah baris "not judged" (tidak dinilai), bukan berarti lolos.

**Perbaikan.** Periksa di mesin jarak aman antara head spindel dan pencekam benda kerja yang tinggi. Jika Anda mengetahui bentuk head mesin Anda, nyatakan bodi yang melingkupinya dalam salinan file mesin milik Anda sendiri dan hapus `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Arti.** Verifikator Envelope telah memeriksa gerakan potong end mill rata atau bull-nose yang lurus dan tegak terhadap solid model untuk mendeteksi gouge (gerakan busur atau miring otomatis dianggap gagal sebagai gouge), tetapi tidak mengukur sisa benda kerja untuk pahat-pahat tersebut. Verifikator mengukurnya untuk 3D Finish Waterline pada kedalaman potong (Stepdown) yang dinyatakannya; Anda tetap melihat peringatan ini di sana jika model memiliki muka lebih banyak daripada yang disampel oleh pemeriksaan, atau ada muka yang menghadap ke bawah di dalam level-level tersebut. `verify` pada MCP melaporkan ini sebagai jenis `rest_unjudged`.

**Perbaikan.** Karena sisa benda kerja yang tidak diukur tidak pernah dianggap nol, peringatan ini menahan post. Gunakan pahat ball nose untuk operasi finishing Envelope, atau periksa mode operasi dan jenis pahat sebelum melakukan post.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Arti.** 3D Finish Waterline dengan end mill rata atau bull-nose menyisakan benda kerja yang tidak dapat dijangkau pahat: jika diposisikan untuk menyentuh model di sana, pahat akan memotong muka di sebelahnya. Penyebab yang umum adalah sudut dalam dengan radius lebih kecil daripada radius pahat. Angka tersebut adalah sisa benda kerja terburuk, yang diukur dari pemotongan operasi ini. `verify` pada MCP melaporkan ini sebagai jenis `rest_unformed`.

**Perbaikan.** Peringatan ini menahan post, meskipun operasi berikutnya akan memotong sudut tersebut. Gunakan pahat yang radiusnya tidak lebih besar daripada radius sudut tersebut.

## Limit mesin

### `machine <name>: <n> limit problem(s): ...`

**Arti.** Program meminta lebih daripada yang dinyatakan dapat dilakukan oleh mesin yang dipasang. Setiap masalah disebutkan. Dua yang akan sering Anda lihat:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (atau `below`): putaran spindel berada di luar rentang mesin.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: sebuah gerakan melewati ujung suatu sumbu.

**Penyebab.** Program memang berada di luar rentang mesin, atau angka dalam file mesin salah.

**Perbaikan.**
1. Untuk rpm, ubah putaran spindel pada operasi (atau pada pahat).
2. Untuk langkah sumbu (stroke), pindahkan titik nol benda kerja atau komponen agar gerakan tetap berada di dalam langkah sumbu, atau pilih mesin lain.
3. Jika angka di file mesin salah, perbaiki di editor mesin dengan mengacu pada manual mesin.

## Benda kerja, setting benda kerja, dan fixture

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Artinya.** Operasi memerlukan benda kerja sebagai dasar perhitungan, tetapi setting benda kerja tidak memilikinya.

**Perbaikan.** Buka Setup > Stock dan tentukan benda kerja (lihat [Setting benda kerja](@/guide/set-up/setups.md)), lalu buat ulang. Dialog ragum menyatakan hal yang sama dengan kata lain: ragum mencekam benda kerja, bukan model yang diimpor.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Artinya.** Ragum dan benda kerja saling tumpang tindih, sehingga ragum tidak dapat dipasang.

**Perbaikan.** Geser ragum hingga bebas dari benda kerja (atau perbaiki ukuran atau posisi benda kerja di halaman Stock), lalu pasang lagi.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Artinya.** 2D Pocket, 2D Adaptive, atau 2D Offset bersumber benda kerja di sekeliling bahan komponen yang dipertahankan tidak dapat menempatkan pahat di mana pun pada jalur benda kerja setelah kontrol area dan allowance diterapkan. Pada jalur benda kerja dan komponen yang berbentuk persegi panjang, pesan menyertakan `(minimum side width <w>)`; jalur yang melengkung, cekung, atau memiliki beberapa pulau tidak menyertakan lebar tersebut. Semua panjang dinyatakan dalam satuan dokumen.

**Perbaikan.** Gunakan pahat yang lebih kecil, perbesar margin benda kerja di Setup > Stock, kurangi allowance, atau sebagai gantinya potong bagian luar komponen dengan operasi kontur **2D Contour**.

## Alat

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Artinya.** Sebuah pahat bubut tidak memiliki orientasi sisipan, sehingga CamCraft tidak dapat mengetahui sudut mana yang disentuhkan saat pengaturan titik nol pahat (touch off).

**Perbaikan.** Buka pahat di editor pahat dan atur orientasi bubutnya ke angka 1 sampai 9 yang sesuai dengan sisipannya.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Artinya.** Pemegang pahat yang Anda gambar, impor, atau pilih dari pustaka tidak diterima. Alasannya dicantumkan setelahnya. Untuk pemegang pahat dari pustaka, alasannya dapat berupa `a Ø<d> mm shank does not fit - the holder takes <sizes>` atau `there is no holder '<name>' in the holder library`; untuk bodi pahat, `the tool body reaches into the flutes`.

**Perbaikan.** Pilih pemegang pahat yang dapat menerima tangkai (shank) pahat, atau perbaiki profilnya agar dimulai dari ujung tangkai, lalu terapkan lagi. Pahat tetap memakai silinder pemegang pahatnya sampai sebuah profil diterima.

## Program tidak ditulis

### `cannot write <path>: <reason>`

**Artinya.** Program NC tidak dapat disimpan ke tempat yang Anda pilih. Tidak ada yang di-post.

**Penyebab.** Folder tidak ada atau hanya-baca, file sedang dibuka di program lain, atau disk penuh.

**Perbaikan.** Tutup file di tempat lain, pilih folder yang dapat Anda tulisi, lalu lakukan post lagi.

### `<operation>: no post resolved for its setup`

**Artinya.** Setting benda kerja milik operasi tersebut tidak memiliki post-processor.

**Perbaikan.** Buka halaman Post pada setting benda kerja tersebut dan pilih post bawaan, atau muat skrip post `.cps` dengan **Load post (.cps)**.

## Mengimpor model

### `file is empty`

**Artinya.** File yang Anda pilih tidak memiliki isi.

**Perbaikan.** Ekspor ulang model dari program CAD Anda dan impor file yang baru.

### `corrupt STL: <reason>` (juga `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Artinya.** File tidak dapat dibaca sebagai format yang dinyatakan oleh ekstensinya. Alasan setelah tanda titik dua menunjukkan di mana kesalahannya. Tidak ada yang diimpor.

**Penyebab.** File yang terpotong karena penyalinan atau pengunduhan yang gagal; file yang diganti namanya ke ekstensi lain; ekspor yang menulis sesuatu selain model.

**Perbaikan.** Ekspor ulang dari program CAD, dan periksa bahwa file tersebut dapat dibuka di sana.

### `STEP model not meshed: <reason>`

**Artinya.** File STEP sudah dibaca, tetapi CamCraft tidak dapat membuat jala untuk satu bodi yang tetap berada dalam toleransi impor. Alasannya menyebut bodi tersebut dan apa yang menghentikan pembuatan jala. Tidak ada yang diimpor: jala yang berada di luar toleransinya tidak pernah digunakan untuk lintasan pahat.

**Penyebab.** Paling sering berupa keterbatasan pembuat jala (mesher), bukan kerusakan pada file. Misalnya, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` menyatakan bahwa pembuat jala berhenti menghaluskan muka 0 ketika segitiganya masih berjarak 0.27 mm dari permukaan, sedangkan impor memerlukan 0.005 mm. Alasan lain menyebut bodi yang terlalu besar untuk toleransi tersebut, atau jala yang tidak tertutup.

**Perbaikan.** Untuk muka atau tepi yang berstatus `capped`, ekspor lagi permukaan atau kurva tersebut dalam bentuk yang lebih sederhana (misalnya sebagai B-spline derajat 3), atau impor STL komponen tersebut. Untuk alasan lainnya, ekspor ulang model, atau impor STL.

### Subdivisi kurva STEP ditolak

**Artinya.** Sebuah tepi atau kurva sapuan (swept) tidak kontinu, menghasilkan titik dengan koordinat yang bukan bilangan berhingga (non-finite), atau melampaui anggaran evaluasi yang dibatasi. Pesan menyebut tepi dan shell, atau muka sapuan tersebut. CamCraft menghentikan impor itu alih-alih menghabiskan waktu tanpa batas untuk membaginya.

**Perbaikan.** Perbaiki atau ekspor ulang geometri sumbernya. Knot B-spline yang tersambung bisa saja valid; lompatan yang nyata tidak dapat dibuat aman dengan toleransi yang kasar.

Shell yang mencantumkan muka yang sama lebih dari sekali ditolak saat shell dibaca, sebelum jala dibuat pada muka mana pun. Pesan menyebut muka tersebut, misalnya "face #53 is used twice". Perbaiki model sumbernya; jangan melonggarkan toleransi untuk melewatinya.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Artinya.** Ini catatan, bukan penolakan. Sebuah model permukaan (lembaran, bukan solid tertutup) memiliki dua muka yang tepi terbukanya berjalan berdampingan tetapi tidak tersambung: ada retakan di dalam lembaran. Catatan tersebut menyebut setiap pasangan muka satu kali (delapan yang pertama, lalu "and N more") beserta celah terlebar. Lembaran diimpor seperti sebelumnya. Lembaran yang sangat besar mendapat "the free edges of the sheet were not checked for gaps between its faces" sebagai gantinya.

**Perbaikan.** Jika retakan tersebut berpengaruh pada lintasan pahat, sambung atau jahit (stitch/sew) muka-muka itu di program CAD, lalu impor file lagi.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Artinya.** Sebuah solid tidak dapat dibuat menjadi jala tertutup, dan CamCraft tidak dapat menyebut muka mana yang tetap terbuka. CamCraft menolak impor tersebut daripada memberikan model dengan lubang yang tidak ditunjuk oleh pesan apa pun.

**Perbaikan.** Perbaiki atau ekspor ulang solid tersebut di program CAD.

### Impor STEP ditolak karena verteks yang menyimpang dari tepinya

**Artinya.** Setelah perbaikan otomatis (healing), solid masih memiliki celah titik ujung yang lebih besar daripada batas impor. Batasnya 0.001 mm jika file tidak menyatakan toleransi; file yang menyatakan toleransi mendapat toleransi tersebut, dalam rentang 0.001 sampai 0.01 mm. Pesan penolakan menyatakan batas yang digunakan, serta memberikan celah dan koordinat verteks dengan celah terburuk dalam milimeter, misalnya `vertex (40.000000, 40.000000, 60.500000) mm`, sehingga Anda dapat menemukannya di program CAD.

**Perbaikan.** Perbaiki atau ekspor ulang model pada verteks tersebut.

Sebagian file kini dibaca dengan lebih sedikit masalah daripada sebelumnya. Solid tidak lagi ditolak ketika kernel mengakhiri kurva buatan pada suatu muka sedikit sebelum tepinya, hanya sebesar selisih pembulatan (tepi elips Fusion pada radius sudut). File yang tepi lengkungnya tidak berada pada permukaannya dan yang menyatakan toleransi dapat dibuat jalanya sekali lagi dengan toleransi yang lebih kasar daripada yang diminta, sejauh yang dimungkinkan oleh celah tepinya. Model tersebut memiliki ketelitian yang berkurang, dan pemeriksaan memperlakukannya demikian; file yang tetap tidak dapat dibuat jalanya meskipun dengan cara itu akan ditolak, dan pesan menyebut toleransi yang diminta. Pembatalan pembacaan STEP kini juga menghentikan proses di dalam pembuatan kurva pada muka yang memiliki banyak tepi.

### model '<model>' telah `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Artinya.** Model dimuat untuk diperiksa, tetapi sebuah shell STEP tertutup kehilangan dinding setelah pembuatan jala. Halaman model dan status impor menyebut lubang tersebut. Setiap operasi pada model ini ditolak pada tahap post karena tidak ada pemeriksaan pemotongan berlebih (gouge) terhadap model ini yang dapat dipercaya.

**Perbaikan.** Ekspor ulang model atau impor STL yang utuh. Anggaran facet yang lebih tinggi mengatasi permukaan yang kasar, bukan dinding yang hilang ini. Impor bodi pahat dan fixture tetap menolak shell seperti itu, tidak memuatnya dalam keadaan tidak lengkap.

### `unsupported file type: <ext>`

**Artinya.** CamCraft membaca file STEP, STL, dan OBJ; ekstensi ini bukan salah satunya.

**Perbaikan.** Ekspor model sebagai STEP (paling baik, karena mempertahankan permukaan secara eksak), STL, atau OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Artinya.** File IGES (`.iges`, `.igs`) dan file CAD asli (native) (misalnya `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) ditolak dengan pesan yang menyebut namanya: CamCraft tidak memiliki pembaca untuk file tersebut. Aplikasi desktop memiliki baris **cadmpeg program** di **Settings > Tools and import** untuk konverter dari file asli ke STEP, tetapi belum ada format asli yang dikonversi melaluinya. Pada versi browser, file yang sama ditolak sebelum impor dimulai.

**Perbaikan.** Ekspor ulang model dari program CAD Anda sebagai STEP.

### `model exceeds the import limit`

**Artinya.** Model memiliki lebih banyak facet daripada yang dapat ditampung oleh satu impor.

**Perbaikan.** Ekspor jala yang lebih kasar, atau file STEP (file ini ditesselasi sesuai anggaran saat diimpor).

### `imported mesh contains non-finite coordinates`

**Artinya.** File berisi koordinat yang bukan angka, sehingga model tidak dapat dipercaya.

**Perbaikan.** Perbaiki atau ekspor ulang model di program CAD.

### `the STEP file states no length unit`

**Artinya.** File STEP tidak memiliki satuan panjang dalam konteks satuannya. CamCraft tidak membaca model dengan satuan tebakan, karena tebakan yang salah membuat komponen 25.4 kali terlalu besar atau terlalu kecil.

**Perbaikan.** Di aplikasi desktop, pilih satuan pada pertanyaan **Length unit** yang ditampilkan saat impor. Skrip atau klien MCP mengimpor file lagi dengan `units` diatur ke `"mm"` atau `"in"`. Untuk pemegang pahat atau fixture, ekspor lagi file tersebut dengan satuannya dinyatakan. CamCraft tidak menyimpan jawaban tersebut: impor file berikutnya, termasuk impor yang menyusul perubahan pada file tertaut, akan menanyakannya lagi.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Artinya.** Sebuah file STEP mendeklarasikan lebih dari satu satuan panjang dan satuan-satuan itu tidak sama. CamCraft memilih menolaknya daripada menebak skala komponen Anda.

**Solusi.** Ekspor ulang file STEP dengan satu satuan panjang saja. File dalam inci yang masuk 25.4 kali terlalu kecil atau terlalu besar berarti diekspor tanpa satuan yang dinyatakan: periksa ukurannya pada halaman model, lalu ekspor ulang dalam milimeter.

### Jala pemesinan ditolak atau dicoba ulang

Jala pemesinan adalah permukaan yang dibaca oleh pemeriksaan gouge (pahat memotong komponen di tempat yang tidak seharusnya). Jika penyimpangan terukurnya dari model melebihi toleransi yang diminta, CamCraft mencobanya ulang satu kali dengan tali busur setengahnya, dengan tetap menjalankan setiap pemeriksaan penerimaan, dan mencatat tali busur yang lebih halus itu dalam laporan jala. Penyimpangan pada muka spline dan muka putar (revolved) diukur dengan proyeksi ortogonal, dan batas penyimpangannya mencakup permukaan di antara titik-titik sampel, bukan hanya titik-titik sampel itu. Jala yang batas penyimpangannya masih melebihi toleransi akan ditolak dengan pesan yang menyebut namanya. Ekspor ulang model dengan muka yang lebih sederhana, atau terima toleransi yang lebih longgar hanya jika komponennya memungkinkan.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Artinya.** Model STEP ditesselasi lebih kasar daripada batas biasanya agar tetap dalam anggaran facet, dan halaman model menyatakannya.

**Solusi.** Jika Anda memerlukan pemeriksaan yang lebih ketat, naikkan **STEP facet budget** pada halaman model, lalu impor lagi. Jika suatu muka mencapai batas evaluasi penghalusan, atau suatu muka lengkung tidak dapat diukur, anggaran yang lebih besar tidak membantu: ekspor model lagi, atau impor STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Artinya.** Pemeriksaan keselamatan operasi ini memerlukan model yang lebih halus daripada model yang diimpor, sehingga proses post diblokir, bukan diloloskan tanpa dinilai. Satu bentuk pesan yang terkait diakhiri dengan `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dua bentuk lainnya menyebutkan penyebabnya: `imported too coarsely to verify because a face hit the refinement evaluation cap` dan `imported too coarsely to verify because a curved face could not be measured`. Penyebab itu tetap tersimpan bersama model setelah penyuntingan dan undo, serta di dalam file proyek.

**Solusi.** Lakukan apa yang dikatakan pesan tersebut. Untuk bentuk umum, impor ulang model dengan **STEP facet budget** yang lebih besar, lalu buat ulang (regenerate). Untuk batas evaluasi atau muka lengkung yang tidak terukur, anggaran yang lebih besar tidak membantu: ekspor model lagi dari program CAD Anda, atau impor STL, lalu buat ulang.

## Pembubutan

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Artinya.** Sebuah operasi pembubutan diberi pahat yang bukan pahat sisipan bubut. Pesan dengan kata-kata yang sama juga muncul dengan awalan Profile Rough, Profile Finish, Chamfering, Taper Turning, dan Multi-Pass Turning.

**Solusi.** Pilih pahat sisipan untuk pembubutan pada tab Geometry operasi tersebut.

### `the part's axis of revolution is not the lathe spindle: ...`

**Artinya.** Komponen miring, atau berada di luar garis sumbu spindel, sehingga jika dibubut sesuai hasil post, komponen akan terpotong menjadi tirus atau eksentrik. Pesan tersebut memberikan besar kemiringan dan jarak gesernya.

**Solusi.** Sejajarkan sumbu komponen dengan Z dunia dan pindahkan titik nol kerja (work offset) ke spindel, seperti yang dikatakan pesan tersebut, lalu buat ulang (regenerate).

### `a Plasma Profile operation cannot be posted through a lathe post` (juga Probe)

**Artinya.** Post mesin bubut memutar benda kerja pada kecepatan pahat; operasi yang bukan operasi bubut akan ditulis secara salah. Pesan yang diawali `a <kind> operation would be posted on the work spindle` adalah penolakan yang sama untuk operasi frais.

**Solusi.** Keluarkan operasi itu lewat post untuk mesinnya sendiri, potong sebagai live tooling sumbu C (pahat berputar bertenaga) jika mesinnya memilikinya, atau nonaktifkan (suppress) operasi tersebut.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Artinya.** Pahat pada operasi ini bukan obor.

**Solusi.** Pilih pahat berupa obor; diameternya adalah lebar kerf.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Artinya.** Sebuah operasi plasma tidak memiliki lintasan pahat, sehingga pemeriksaan urutan potong dan pemeriksaan kerf (celah potong) tidak memiliki apa pun untuk dinilai.

**Solusi.** Pilih operasi tersebut, klik **Generate**, lalu jalankan post lagi.

### `the 3D stock sim does not run for plasma`

**Artinya.** Ini bukan kegagalan: laporan menyatakan bahwa obor dinilai oleh aturan plasma (urutan potong, persilangan kerf (celah potong), dan sejenisnya), bukan oleh simulasi benda kerja 3D.

**Solusi.** Tidak ada; jika aturan plasma menolak program, post menyebutkan masalahnya.

## Melaporkan masalah atau meminta fitur

Buka **Report an issue** pada bilah status, di sebelah **Debug info**. Masukkan judul singkat, lalu pilih **Report a bug** atau **Request a feature**. CamCraft membuka sebuah issue GitHub yang sudah terisi sebagian di peramban Anda. Judul, informasi diagnostik, dan label bug atau enhancement sudah diisikan. Tambahkan apa yang terjadi dan langkah-langkah untuk mereproduksinya, lalu kirim issue tersebut di GitHub. Membuka peramban tidak mengirimkannya untuk Anda.

Tombol yang sama juga meminta tangkapan layar seluruh jendela aplikasi dan menyalinnya ke papan klip. Tempelkan gambar itu ke deskripsi issue GitHub. Baris status mengonfirmasi penyalinan atau melaporkan bahwa tidak ada tangkapan layar yang diterima. Periksa dahulu issue yang masih terbuka agar tidak terjadi duplikat. Jika CamCraft tidak dapat membaca kembali gambar jendela tersebut, baris status menyatakannya dan tidak tetap berstatus menyalin. Laporan teks lengkap tetap disimpan.

## Pengaturan koneksi AI Chat

Buka **AI Chat** dari **View > Panels**. Pilih **Provider** dan **Model**. Versi desktop mendukung Anthropic, OpenAI (model ChatGPT), Gemini, dan Ollama. Semua preset lokal pada panel menggunakan Ollama. Panel ini tidak memiliki kolom endpoint. Untuk runtime lain dan agen eksternal, lihat [panduan AI](../../automate/ai/). Kunci cloud diambil lebih dahulu dari `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, atau `GEMINI_API_KEY`, kemudian dari keychain OS. Gunakan **Set API key...** di panel untuk menyimpan kunci di keychain OS; kunci tidak disimpan dalam proyek atau preferensi.

**Offline only** (di **Settings > AI**) diingat di antara sesi dan hanya mengizinkan endpoint loopback pada komputer ini. Matikan untuk menggunakan penyedia cloud. Endpoint HTTP biasa yang tidak lokal ditolak. Ini hanya petunjuk singkat tentang koneksi; lihat [panduan AI](../../automate/ai/) untuk langkah penyiapan lengkap.

## Belum dibahas

Penolakan untuk wire EDM dan sinker EDM belum ada di halaman ini. Jika Anda menemui pesan yang tidak ada di sini, [laporkan](https://github.com/NeoTech/Camcraft/issues) beserta teksnya dan, jika bisa, file proyeknya.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

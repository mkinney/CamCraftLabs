+++
title = "API post processor"
description = "Manifes, hook, record, helper, dan alur kerja debugging .cps."
weight = 8
+++

> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

Post CamCraft adalah file JavaScript biasa berekstensi `.cps`. Engine mengevaluasinya satu kali, lalu memanggil hook-nya untuk setiap record masukan. Tidak ada import, panggilan sistem file, atau koneksi ke kontroler. Gunakan referensi ini untuk memeriksa post yang dimuat melalui **Load post (.cps)**.

Halaman ini menjelaskan format milik CamCraft sendiri. Sumbernya adalah `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md`, dan `crates/post/src/post/`. Kodelah yang menentukan perilaku saat ini.

## Manifes

Tetapkan nilai manifes di tingkat teratas, sebelum hook. Flag kemampuan boolean harus bernilai `true`. Tetapkan flag hanya setelah post mengimplementasikan dan menguji perilaku tersebut. Sebuah deklarasi tidak mengimplementasikan dukungan kontroler.

| Properti | Nilai dan tujuan |
|---|---|
| `description` | Nama post yang dapat dibaca manusia, juga digunakan dalam penolakan. |
| `vendor` | Teks pembuat atau pemasok. Post proyek baru menggunakan `"Camcraft"`. |
| `legal` | Teks hukum atau asal-usul. |
| `certificationLevel` | Metadata kompatibilitas yang bersifat deskriptif; tidak menyertifikasi keamanan mesin. |
| `minimumRevision` | Metadata revisi yang bersifat deskriptif; tidak memilih semantik engine. |
| `extension` | Akhiran keluaran, seperti `"nc"`, untuk nama file yang dibuat oleh aplikasi. CLI mandiri menggunakan path keluaran yang diberikan secara eksplisit. |
| `setCodePage` | Penetapan metadata kompatibilitas yang digunakan oleh post yang sudah ada; tidak mengonfigurasi encoder keluaran. |
| `capabilities` | Mask numerik: 1 untuk pengefraisan, 2 untuk pembubutan. Aplikasi menggunakannya untuk menilai spindel mana yang digerakkan post. |
| `serves` | String atau array jenis mesin: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Yang bawaan juga memiliki identitas registri. |
| `programUnits` | Satuan program yang didukung, biasanya `"mm inch"` atau `"mm"`. Permintaan inci memerlukan `inch`. |
| `endUnits` | Kata satuan, seperti `"G20 G21"` atau `"G700 G710"`; `"note"` sebagai gantinya mendukung sebuah catatan. Diperlukan untuk opsi EndUnits. |
| `coolantModes` | Membaca `Coolant` dan menulis kode cairan pendingin mesin yang dipilih. Tanpanya, permintaan selain flood ditolak. |
| `afterModes` | Mengimplementasikan `AfterOperation`, termasuk penghentian atau gerakan ke titik referensi mesin yang diminta, serta penghentian saat pergantian setting benda kerja. |
| `liveTooling` | Mengimplementasikan pengerjaan radial dengan pahat berputar bertenaga memakai sudut C spindel. |
| `partInSpindle` | Menulis bagian program komponen-di-spindel pada mesin frais: `G43 H` milik benda kerja, titik nol kerja stasiun meja, dan `M3` atau `M4`, tanpa penggantian pahat, serta X sebagai radius. |
| `axisInversion` | Mengimplementasikan aliran X/Y tercermin milik engine, termasuk perubahan busur dan kompensasi. Juga diperlukan untuk pembalikan WCS. |
| `probeAxisInversion` | Mengimplementasikan probing terverifikasi pada sumbu mesin yang tercermin. |
| `threadHands` | Membaca `SpindleDirection` dan menulis arah spindel yang diperlukan untuk arah ulir. |
| `workOffsetIndex` | Menerima `WorkOffset` sebagai nomor berbasis 1. Tanpanya, offset 1–6 diterima sebagai `G54`–`G59`. |
| `workOffsetMax` | Nomor offset tertinggi yang didukung; bawaannya 6. Deklarasi yang sah adalah bilangan bulat dari 1 hingga 1000. |
| `failOnWarning` | `true` menolak seluruh program jika engine atau skrip melaporkan peringatan. |
| `continuousThreading` | Mengimplementasikan penurunan pemutus geram (chip-break) sebagai satu rantai tersinkron. Manual kontroler harus menyatakan dukungan sinkronisasi antarblok yang berurutan. |
| `taperThreading` | Membaca `TaperThread` dan `Taper` milik ulir (perubahan diameter per panjang sepanjang ulir) lalu menulis ulir tirus dengan kata tirus milik kontrol (lintasan `G32 X Z F`, atau kata `R` dari `G76`, pada post Fanuc lathe). Tanpanya, ulir tirus ditolak, tidak pernah di-post sebagai ulir lurus. |
| `rotariesBeforeTraverse` | `true` menyatakan bahwa skrip memutar sumbu putar ke pose tiap bagian program pada Z aman sebelum gerakan melintang X/Y yang pertama. Pemeriksaan gerakan melintang pertama kemudian membaca benda kerja pada pose milik operasi itu sendiri. Tanpanya, pemeriksaan membaca setiap pose yang dapat ditinggalkan oleh program sebelumnya. Skrip buatan pengguna sendiri yang mendeklarasikannya mendapat catatan pada lintasan. |
| `uprightReturn` | `true` menyatakan bahwa skrip menarik pahat ke ketinggian aman dan memutar sumbu putar ke nol di awal setiap bagian program yang mengikuti bagian program miring, sebelum gerakan melintang X/Y pertamanya. Tanpanya, engine menolak, dengan menyebut namanya, bagian program yang dimulai tanpa sudut yang dinyatakan setelah bagian program yang meninggalkan sebuah sumbu putar tidak pada nol. |
| `uprightReturnModel` | Nama model mesin tempat `uprightReturn` berlaku, untuk skrip yang menulis sumbu putar hanya pada satu model mesin, misalnya `"FluidNC 4-axis"`. Pada mesin lain mana pun, engine membaca skrip itu sebagai skrip yang tidak mendeklarasikan `uprightReturn`. Tanpanya, deklarasi tersebut berlaku pada setiap mesin. |
| `traverseAtAxisTop` | `true` menyatakan bahwa skrip, pada setiap bagian program, menarik sumbu pahat ke puncak jarak geraknya, berhenti agar operator memeriksa ketinggian ujung pahat dan lintasan X/Y, melakukan gerakan melintang X/Y pertama pada puncak tersebut, lalu turun ke titik mulai terprogram pada kolom titik awal. Saat post, pemeriksaan gerakan melintang pertama kemudian membaca ketinggian aman (clearance) terhadap bagian atas benda kerja dan terhadap fixture pada kolom itu saja. Tanpanya, pemeriksaan membaca ketinggian aman (clearance) terhadap setiap fixture pada setting benda kerja. Deklarasi ini hanya diterima dari post yang disertakan bersama CamCraft: skrip buatan pengguna sendiri dibaca tanpa deklarasi ini. Post Heidenhain Klartext menetapkannya. |
| `manualToolChange` | Daftar mode penggantian pahat manual yang untuknya skrip menulis penghentian, sehingga operator dapat memeriksa setiap penggantian pahat, misalnya `["manual-retract-top"]`. Modenya adalah mode dari `tooling.tool_change` milik mesin: `manual` dan `manual-retract-top`. Jika mesin menyatakan mode manual yang tidak tercantum dalam daftar skrip, engine menolak, dengan menyebut namanya beserta post dan mesinnya, sebelum hook apa pun dijalankan. Skrip yang mencantumkan suatu mode juga dapat menolak setiap mesin yang urutan penghentiannya belum diperiksa pada mesin tersebut, karena penarikan dan penghentian bergantung pada parameter mesin. |
| `trunnionInverseKinematics` | `true` menyatakan bahwa skrip mem-post bagian program 5 sumbu simultan pada mesin AC meja-meja tanpa RTCP (`controller.rtcp: false`). Engine menghitung setiap blok menjadi `X Y Z A C` mesin (B bernilai 0) dan memberi setiap blok pemakanan kecepatan pemakanan waktu-terbalik sebagai `InverseTimeFeed` (min^-1, untuk G93; null pada gerakan cepat dan pada blok pemosisian pertama). `FeedRate` tetap dalam mm/min. Engine menolak, dengan menyebut namanya, busur, siklus tetap, kompensasi pahat, record probing, penguliran, obor, atau jet, geometri trunnion yang tidak lengkap, dan pose hasil perhitungan yang berada di luar jarak gerak linear yang dinyatakan. Tanpanya, skrip menerima aliran tanpa perubahan. |
| `trunnionDatum` | `true` menyatakan bahwa skrip membaca dudukan trunnion pada setting benda kerja (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, masing-masing `X Y Z` dalam mm) dan menulis setiap blok pada bagian itu dari titik nol kerja (work datum) tersebut. PARAM yang tidak ada tetap memakai nilai bawaannya: `A.pivot` dari file mesin, offset komponen nol, dan datum di pusat piringan C. Tanpa deklarasi ini, engine menolak bagian yang menyatakan salah satu dari ketiganya dan menyebut namanya. Pengecualiannya adalah bagian simultan yang di-post oleh tahap `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (bawaan) atau `"crlf"`: akhir setiap baris program. Engine membacanya setelah `onClose`, sehingga `onOpen` dapat mengaturnya dari opsi yang dideklarasikan. Nilai lain ditolak dengan menyebut namanya. |
| `linearizeArcs` | `true` menulis setiap rekaman busur sebagai tali busur lurus melalui `onLinear`, untuk kontrol tanpa G2/G3. Sagita tali busurnya adalah `chordTolerance` (mm, 0.01 jika tidak dinyatakan). Engine membaca keduanya setelah `onOpen`; `chordTolerance` yang bukan bilangan positif ditolak dengan menyebut namanya. |
| `explains` | `"paren"` atau `"semi"`. Post harus menambahkan `explain(...)` ke blok-bloknya. |
| `commentMax` | Panjang maksimum komentar penjelasan, termasuk pembatasnya; bawaan 60. Nilainya harus bilangan bulat dari 8 sampai 255 jika Explain aktif. |
| `explainWords` | Arti dialek opsional: teks, `""` untuk menghilangkan suatu arti, atau `{said: "...", takes: "S"}` untuk menyertakan kata nilai. |
| `explainTool` | `"station-offset"` untuk kata pahat bubut seperti T0101; selain itu, gunakan penafsiran pahat yang umum. |
| `declaredOptions` | Opsi bertipe yang ditampilkan oleh host dan diterima melalui CLI, MCP, dan skrip. Lihat di bawah. |
| `wireEdm` | Menerapkan bagian wire, termasuk kondisi EDM-nya. |
| `floatingTapping` | Menerapkan tapping dengan pemegang tap mengambang (floating holder) yang diminta secara eksplisit. Ini tidak mengubah tapping kaku menjadi tapping mengambang. |
| `tapChipBreak` | Menulis langkah bertahap (peck) dari siklus tapping dengan pemutusan geram (siklus tap dengan `Q` di atas nol) dalam siklus yang menjaga spindel dan kecepatan pemakanan tetap sinkron, atau menolaknya dengan menyebut namanya. Tanpa ini, siklus tapping dengan pemutusan geram ditolak. Hanya post Fanuc yang mengaturnya: `Q` pada `G84` setelah `M29 S`, dengan opsi **Rigid tap M29 before G84** miliknya aktif. |
| `fineBoring` | Menerapkan siklus fine boring dengan pergeseran lateralnya yang terukur. |
| `millSpindleReverse` | Menerapkan M04 untuk pahat frais dengan arah potong kiri. |
| `leftHandTapping` | Membaca `TapHand left` dan menulis siklus tapping ulir kiri (G74 di bawah M04 pada post Haas). Tanpa ini, tap ulir kiri ditolak. |
| `wcsRotation` | Menerapkan rotasi WCS di sisi kontrol. Mesin juga harus menyatakan dukungan rotasi koordinat. |
| `toolChangeMacros` | String NC `{before: "...", after: "..."}` opsional di sekitar penggantian pahat pertama dan setiap nomor pahat yang berbeda. Nomor pahat yang berulang tetap memanggil hook. |

Definisikan `workOffsetName(n)` untuk menampilkan nama yang dipakai kontroler bagi offset berindeks `n` di UI. Ini adalah pembantu tampilan, bukan hook gerakan. Setting benda kerja dengan komponen di spindel mem-post setiap bagian pada titik nol kerja dari stasiun meja mesin milik pahatnya, bukan pada slot titik nol kerja milik setting benda kerja. Penolakan titik nol kerja yang diputar menyebut kata stasiun tersebut. Simulasi NC melakukan hal yang sama untuk setting benda kerja aktif dengan komponen di spindel: program yang menyatakan kata stasiun ditolak dengan menyebut namanya (kata itu, pahat di meja mesin, dan setting benda kerjanya, dan titik nol yang diberikan pemanggil tidak membatalkan penolakan itu), dan kata yang tidak dinyatakan oleh stasiun mana pun yang dipakai ditolak sebagai ketidakcocokan dengan menyebut kata-kata stasiun. Post meletakkan bagian seperti itu pada meridian XZ dan mencerminkan stasiun `+X`, yang tidak dapat dibalik oleh kerangka simulasi. G-code yang di-post tidak berubah. Titik nol kerja yang diputar pada setting benda kerja dengan komponen di spindel ditolak beserta alasannya: bagian stasiun meja mesin adalah posisi komponen dilihat dari pahat di meja mesin, dan bagian itu tidak membawa rotasi WCS. Simulasi NC juga menolak WCS yang diputar, karena hanya memetakan WCS yang tegak lurus (titik nol dan tanda sumbu, tanpa rotasi).

`serves` yang tidak dideklarasikan tidak mengizinkan pekerjaan plasma atau EDM. Pada mesin lain, aplikasi juga memeriksa apakah post menggunakan dialek frais atau pembubutan.

Setiap entri `declaredOptions` memiliki `type` dan `default` yang sesuai. Tipenya adalah `boolean`, `integer`, `number`, `string`, dan `enum`. Bidang opsionalnya adalah `title`, `description`, `group`, `min`, dan `max`. Sebuah enum memerlukan `choices` yang tidak kosong: string atau objek `{id, title}`. Contohnya: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Post membaca nilai yang sudah ditetapkan sebagai `postOptions.pauses`. Nama opsi host, termasuk `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain`, dan `BetweenSetups`, sudah dicadangkan.

## Urutan dan argumen hook

Inisialisasi memuat skrip, memvalidasi opsi dan transformasi koordinat yang didukung, lalu menerbitkan `machine`, `program`, `programTools`, dan `postOptions`. Inisialisasi memanggil `onOpen()` satu kali. Rekaman kemudian dijalankan sesuai urutan aliran. Tabel ini menjelaskan peristiwa, bukan mewajibkan setiap barisnya dipanggil. `onClose()` dijalankan satu kali setelah rekaman terakhir.

| Peristiwa | Hook dan argumen |
|---|---|
| Awal program | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Parameter `SpindleSpeed` kemudian memanggil `onSpindleSpeed()` tanpa argumen. |
| `TOOL` | `onToolChange(number, name)`, di dalam makro penggantian pahat apa pun. |
| Batas bagian | `onSection()` dan `onSectionEnd()`. Label bukan argumen. |
| Gerakan | `onCommand(name)` lebih dahulu: `Rapid`, `Linear`, atau `Circular`; lalu `onRapid()`, `onLinear()`, atau `onCircular()`. Plunge menggunakan `onPlunge()` jika didefinisikan, jika tidak `onLinear()`. |
| Siklus | `onCommand("Drilling")`, lalu `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` untuk waktu tunda positif, dan `onCycleEnd()`. |
| Peringatan | `onComment(text)`. Ini tetap dihitung sebagai peringatan meskipun hook tidak mengeluarkan apa pun. |
| Kompensasi | `onRadiusCompensation(side)` dengan side berupa `left`, `right`, atau `off`. |
| Batas siklus ulir | `onThreadCycle()` dan `onThreadCycleEnd()`. Lintasan gerak eksplisit tetap menyusul; post yang memakai siklus bawaan harus menyaring sendiri lintasan tersebut. |
| Penanganan komponen | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Permintaan pengukuran | `onProbe()`. Ini terpisah dari gerakan probing. |
| Gerakan dan hasil probing | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Header plasma dan obor | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Penandaan | `onMark()`: satu tanda di titik tempat rekaman gerakan terakhir berakhir, di bawah header `PLASMA` yang menyatakan `MARK<ms>`. `properties.MarkDwell` adalah waktu dalam detik. `properties.MarkHead` adalah `torch` atau `marker`; untuk `marker`, `machine.markingHead` memberikan `dx`, `dy` (mm), `on` dan `off`, atau bernilai `null` jika file mesin tidak menyatakan kepala penanda. Engine menolak `MARK` jika skrip tidak memiliki `onMark`, jika tidak ada header yang menyatakan waktu tunda, atau jika obor menyala. |
| Penguncian THC plasma | `onThcOff()` memulai penguncian kontrol ketinggian sebelum gerakan pertamanya. `onThcOn()` mengakhiri penguncian setelah gerakan terakhirnya. Kedua hook tidak menerima argumen. |
| Waktu tunda obor plasma | `onTorchDwell(seconds)`: obor yang menyala diam selama `seconds` (0.001 sampai 60) di titik tempat rekaman gerakan terakhir berakhir - waktu tunda dari aturan sudut pada sudut tajam. Engine menolak `DWELL` jika skrip tidak memiliki `onTorchDwell` atau jika tidak ada obor yang menyala. |
| Sinyal bernama plasma | `onSignalOn()` memulai sinyal sebelum gerakan pertamanya. `onSignalOff()` mengakhirinya setelah gerakan terakhirnya. Kedua hook tidak menerima argumen; namanya ada di `properties.Signal`. |
| Jet waterjet | `onJetOn()` dan `onJetOff()`: jet membuka sebelum rekaman gerakan berikutnya dan menutup setelah rekaman gerakan sebelumnya, di bawah header `WATERJET` milik bagian tersebut. |
| Akhir program | `onClose()` |

Hanya nilai literal `false` dari `onCommand` yang menyaring gerakan atau siklus tersebut. Engine menghitung rekaman yang disaring dan menampilkannya di jejak. Gerakan yang disaring tidak memindahkan posisi engine: rekaman berikutnya dimulai di titik terakhir yang ditulis program. Siklus yang disaring tetap memulai rantai berikutnya di lubang itu (X, Y, R). Program dengan rekaman yang disaring tidak lengkap. Aplikasi menolaknya dan tidak menulis file; penolakan itu memberikan jumlahnya dan setiap `message()` dari post. Alat `post` juga menolaknya, kecuali Anda memberikan `--allow-swallowed`. Hook siklus hidup, termasuk peristiwa probing dan obor, dipanggil langsung tanpa melalui `onCommand`. Sebagian besar hook boleh tidak ada, tetapi engine menolak hook yang tidak ada untuk kompensasi, probing terlindung, atau kontrol obor ketika rekaman tersebut muncul. Penguncian THC dan sinyal bernama memerlukan kedua hook dari pasangannya dan obor yang menyala. Perilaku lain yang tidak didukung harus memanggil `message()` dengan penyebab yang jelas.

## Rekaman masukan

Aliran `.cnc` diawali dengan `; HSMW-CNC v1`. Tanpa header ini, parser menerima format lama `.cl`. Geometri menggunakan mikrometer bilangan bulat; kecepatan pemakanan menggunakan mm/min dikalikan 1000; kata sumbu putar menggunakan miliderajat. Hook menerima milimeter, mm/min, derajat, dan detik. Parser menormalkan penanda siklus lama ke urutan program sebelum menetapkan indeks rekaman untuk jejak.

| Rekaman | Isi |
|---|---|
| `PARAM name value` | Nilai bernama; string boleh berisi spasi. Nilai riil memakai enam angka desimal pada penulis file. |
| `WARN text` | Peringatan verifikasi, dihitung dan diteruskan ke `onComment`. |
| `TOOL number name` | Nomor pahat pustaka (dimulai dari 1) dan namanya. |
| `SECTION label` / `ENDSECTION` | Batas operasi. |
| `Rapid X i Y i Z i` | Titik akhir gerakan cepat absolut. |
| `Feed X i Y i Z i F i` | Titik akhir gerak makan absolut dan kecepatan pemakanan. |
| `Plunge X i Y i Z i F i` | Titik akhir plunge absolut dan kecepatan pemakanan. |
| `Arc CW` atau `Arc CCW`, diikuti XYZ/F dan dua kata pusat | `I J` memilih XY, `I K` memilih XZ, `J K` memilih YZ. Pusatnya absolut, meskipun nama propertinya `IJKIncrement`. |
| Akhiran gerakan `A i B i C i` | Sudut pahat yang diperintahkan. Sudut ini menentukan posisi ujung pahat; tidak berarti ada kompensasi pivot. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Siklus tetap. R adalah ketinggian retract, ENTRY ketinggian gerakan masuk, Q kedalaman tiap langkah peck drilling, P waktu tunda dalam milidetik, AT jangkar rantai. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Aktifkan atau batalkan kompensasi pada gerakan berikutnya. Tanpa WEAR, jalur berikutnya adalah kontur komponen; dengan WEAR, jalur itu adalah jalur pusat pahat. |
| `THREAD …` / `THREAD END` | Deskripsi siklus penguliran bawaan di sekitar lintasan eksplisit. Kata yang wajib ada tercantum di bawah. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Penanganan komponen; stasiun transfer dinomori mulai dari 1. |
| `PROBE i` | Permintaan toleransi pengukuran. |
| `GUARD x y z F feed` | Pemosisian probe terlindung yang berhenti saat terjadi kontak. |
| `TOUCH x y z EXPECT x y z F feed M index` | Target probe, titik pemicuan yang diharapkan, kecepatan pemakanan, dan indeks pengukuran. Gunakan `-` jika tidak ada pengukuran. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Mundur secara inkremental dari pemicuan probe, titik akhir yang diharapkan, dan kecepatan pemakanan. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Hasil probe: atur offset n (0–5) atau hanya konfirmasi. Ulangi grup AXIS untuk sumbu yang diukur. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Lebar kerf, ketinggian, waktu tunggu, kompensasi, dan mode kecepatan pemakanan untuk bagian tersebut. Ketinggian dan waktu tunggu yang tidak dinyatakan menjadi urusan otomatisasi kontroler. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, secara opsional `PARENTid SMALLfactor` | Mulai sebuah kontur; SMALL adalah faktor kecepatan pemakanan yang dikalikan 1000. |
| `TORCH OFF Cid` | Akhiri kontur yang sama. Gerakan cepat tidak diizinkan selama obor menyala. |
| `MARK` | Satu tanda (titik pusat dengan center punch) di akhir rekaman gerakan sebelumnya. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Penguncian ketinggian obor plasma dan sinyal bernama. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Header sebuah bagian waterjet, sebelum `SECTION` bagian tersebut. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Membuka atau menutup jet untuk satu kontur. |
| `START X i Y i Z i` / `END` | Penanda posisi lama, diproses tanpa hook. |

Jenis siklus adalah `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM`, dan `FINEBORE`. Parser juga menerima kata berkunci yang digabung atau dipisah, seperti `X1000`, `X 1000`, `X:1000`, atau `X=1000`. Rekaman ulir memerlukan `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; penanda opsionalnya adalah `ALT 1`, `REP 1`, `DIP 1` dan `AIR 1` (gerakan cepat masuk pahat (infeed) pada siklus berlangsung di udara bebas). LEAD adalah nilai desimal dalam milimeter; ANGLE dalam derajat. Kata geometri lainnya dalam mikrometer. HAND adalah `right` atau `left`.

## Properti yang tersedia untuk hook

`properties` (juga `W`) berisi parameter yang terkumpul dan nilai-nilai rekaman saat ini. Periksa nilai opsional sebelum digunakan. Kata sumbu putar yang tidak ada memang tidak tersedia, bukan bernilai nol. Kurangkan `OriginX/Y/Z` dari posisi absolut untuk keluaran titik nol kerja. Jangan kurangkan titik nol dari nilai inkremental. Engine menerapkan transformasi WCS dan sumbu mesin yang dideklarasikan sebelum hook.

| Properti | Arti |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Titik sebelum rekaman dan titik akhirnya, dalam mm. XYZ pada siklus adalah pusat XY dan Z dasar. |
| `A`, `B`, `C` | Sudut perintah opsional dalam derajat. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objek pusat absolut `{I,J}`, `{I,K}`, atau `{J,K}`; bidang `XY`, `XZ`, `YZ`; arah `CW` atau `CCW`. |
| `FeedRate` | Kecepatan pemakanan dalam mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identitas dan geometri pahat. Radius sudut hanya disertakan jika bernilai positif. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; permintaan spindel `reverse` opsional; pekerjaan live tool `radial` opsional. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks titik nol kerja atau kata G lama, dan titik nol setting benda kerja dalam mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Batas benda kerja dan radius sapuan pembubutan dalam mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Huruf X/Y yang dibalik; sudut yaw WCS dalam derajat; mode rotasi `bake` atau `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Permintaan cairan pendingin, tindakan di akhir bagian, dan nama setting benda kerja berikutnya untuk pergantian setting benda kerja. Cairan pendingin yang tidak dinyatakan berarti flood; tindakan yang tidak dinyatakan berarti lanjutkan. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Ketinggian untuk bagian dalam mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitas dan keterangan; orientasi bubut 1–9 juga menentukan titik kontrol ujung mata potong untuk bagian pembubutan yang berlaku. |
| `command` | Nama peristiwa gerakan atau siklus hidup. |
| `Advance`; `From`, `To`; `Tolerance` | Jarak maju pemuatan dalam mm, stasiun transfer, toleransi pengukuran dalam mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Sisi, radius dalam mm, dan `control` atau `wear`. |
| `CycleType`, `TappingMode` | Maksud siklus; FLOATINGTAP menjadi `TAP` dengan `floating`, sedangkan TAP menggunakan `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Ketinggian retract/entry siklus, kedalaman per peck dalam mm, waktu tunda dalam detik, kecepatan pemakanan; kecepatan pemakanan siklus lama dapat bernilai null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Kecepatan pemakanan rantai yang diuraikan dan Z terendah; pergeseran lateral fine-bore. Nilai-nilai ini dapat bernilai null jika tidak tersedia. |
| `LinearMovementIncludeOpts` | `{L:[1]}` untuk plunge. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Titik akhir dan dimensi siklus ulir. Sudut dalam derajat, panjang dalam mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Nilai boolean siklus ulir. PARAM yang mendahuluinya juga dapat menyebut ChipBreakDips. |
| `SetWorkOffset` | Tujuan hasil probe: **berbasis 0**, 0–5 untuk G54–G59; -1 tidak menetapkan apa pun. Ini berbeda dari WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Titik picu nominal sentuhan probe dalam mm, kecepatan pemakanan probing dalam mm/min, dan indeks pengukuran (-1 jika tidak ada). Guard probe juga menggunakan Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Jarak mundur inkremental pada retreat probe dalam mm. Titik EXPECT miliknya memperbarui posisi engine. |
| `Axes` | Array hasil probe berisi `{Axis, Expected, Measures}`: huruf sumbu, koordinat yang diharapkan dalam mm, dan indeks pengukuran. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Lebar kerf dalam mm; `control`/`computer`; ketinggian opsional dalam mm dan tunda dalam detik; `auto`/`stated`; arah terbalik. Dikosongkan pada ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | ID kontur obor, `outer`/`inner`/`open`, induk opsional dan faktor kecepatan pemakanan. |
| `EdmCondition`, `WireSide` | ID kondisi kawat dan keterangan `die`/`punch`. Gerakan kawat menggambarkan lintasan pusat kawat. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Kondisi sinker, pickup dalam mm, jenis dan radius orbit. Post sinker saat ini menolak orbit. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Sudut tirus dalam derajat, pergeseran pemandu atas dalam mm, atau deskripsi pemadanan (pairing) 4 sumbu. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Tirus dengan kata sudut: `angle`, `mitre`/`cone`, Z bidang yang diprogram, sudut bertanda. Nilai ini menggantikan U/V jika berlaku. |

## Variabel global dan fungsi bantu prelude

`currentPosition` adalah posisi `{X,Y,Z}` sebelum rekaman gerakan saat ini. `program` berisi `{number, numbered, comment}`; `programNumber` adalah nomor yang sama. Nomor bawaan adalah 1; komentar bawaan kosong. `programTools` adalah array berisi `{number, name, diameter, kind}` untuk header. `postOptions` berisi pilihan host dan opsi terdeklarasi yang sudah ditetapkan nilainya. Gunakan `postOptions.Units` (bawaannya `mm`) untuk satuan program. Untuk keluaran inci, bagi panjang dan kecepatan pemakanan dengan 25.4 dan tulis mode satuan sebelum gerakan. `machine.units` menjelaskan satuan yang dipakai file mesin itu sendiri.

`machine` menyediakan nama/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated`, dan `safeRetractZ`. Jenis mesin dan data EDM disertakan jika berlaku. Ketinggian retract yang tidak diketahui bernilai null. Jangan pernah menganggap Z0 mesin aman. Keluaran RTCP memerlukan dukungan geometris dari mesin.

| Fungsi bantu | Perilaku |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Menambahkan ke baris yang tertunda. writeWord mengabaikan null, undefined, dan string kosong. |
| `writeln(s)` | Menambahkan, lalu mengeluarkan baris tertunda yang tidak kosong. |
| `writeBlock(...parts)` | Mengeluarkan baris yang tertunda, menggabungkan bagian yang tidak kosong dengan spasi, dan menulis sebuah blok. |
| `writeAddress(letter, value, dp)` | Menambahkan sebuah huruf dan angka berformat; mengabaikan nilai null/undefined. Fungsi ini tidak menambahkan spasi. |
| `writeComment(s)` | Menulis tanda kurung; mengganti tanda kurung di dalamnya dan karakter kontrol dengan spasi. |
| `writeBlankLine()`; `linesWritten()` | Menulis baris kosong; mengeluarkan baris tertunda dan mengembalikan jumlah baris keluaran. |
| `getProperty(k)`; `setProperty(k,v)` | Membaca atau mengubah objek properties saat ini. |
| `message(s)` | Menambahkan peringatan. Fungsi ini tidak menulis teks NC dan memblokir penulisan oleh aplikasi. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Desimal tetap dengan nol di belakang dihapus; bawaannya 3 desimal. Angka tidak valid menjadi `"0"`; validasi terlebih dahulu. Fungsi ini tidak mengonversi satuan. |
| `formatFeed(v)` | Membulatkan kecepatan pemakanan yang positif dan terhingga menjadi bilangan bulat; nilai tidak valid atau tidak positif menjadi `"0"`. |
| `setLanguageVersion(v)` | Diterima dan diabaikan. |
| `explain(...words)` | Komentar penjelasan, atau teks kosong jika Explain nonaktif. Juga menerima satu array. Post harus menambahkannya sendiri. |
| `rotaryRate(letter)` | Batas kecepatan pemakanan sumbu putar mesin, atau jika tidak ada, batas gerakan cepat, dalam derajat/min; 0 jika tidak dinyatakan. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Membatasi kecepatan pemakanan berdasarkan panjang linear dalam mm dan pasangan `[degrees, degrees/min]`. Modenya `composite` atau `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Mengembalikan `{feed,capped}` atau `{refuse:text}` untuk geometri yang di-post. prev menyimpan sudut sebelumnya; step dan origin menjelaskan pembulatan keluaran. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Membaca kembali kecepatan pemakanan yang dibulatkan dalam mm/min; menghasilkan kata F terbatas yang dibulatkan secara konservatif, atau teks kosong jika di bawah nilai minimum yang dapat digunakan. |

Engine memiliki buffer keluaran `OUT`, `LINE` yang tertunda, dan array peringatan `MESSAGES`. Gunakan fungsi bantu, jangan mengubah buffer tersebut secara langsung. `onComment` bawaan menggemakan teks. Hook komponen bawaan menulis komentar; `onProbe` bawaan menulis toleransi sebagai komentar. Perilaku bawaan ini tidak mengimplementasikan pengumpan, transfer stasiun, atau protokol pengukuran.

Jangan bergantung pada waktu atau keacakan. Masukan yang sama harus menghasilkan keluaran yang sama. Hook memiliki batas untuk perulangan, rekursi, stack, dan keluaran. Kegagalan akibat batas adalah galat, bukan izin untuk menerbitkan program yang tidak lengkap.

## Penolakan: penyebab dan perbaikan

Aplikasi memeriksa dokumen sebelum menjalankan post. Aplikasi juga menolak setiap peringatan engine. Jika menolak, aplikasi membiarkan file keluaran yang sudah ada tanpa perubahan. Alat mandiri memiliki perilaku peringatan yang berbeda, dijelaskan di bawah. Pesan dapat menyertakan nama operasi, setting benda kerja, mesin, atau post sebelum teks dalam tabel ini. Baca nama-nama tersebut untuk menemukan pengaturan yang terkait.

| Teks pesan atau kata pembeda | Penyebab dan perbaikan |
|---|---|
| `no operations to post` / `every operation is suppressed` | Buat sebuah operasi atau sertakan satu operasi dalam program. |
| `fix the tool before posting` | Pahat tidak ada atau tidak sesuai. Pilih pahat yang valid sebelum pembuatan lintasan. |
| `no toolpath yet - generate it first` | Buat lintasan untuk operasi yang disebutkan. |
| `inputs moved since generation - regenerate before posting` | Sebuah masukan berubah. Buat ulang lintasan pahat operasi tersebut dan verifikasi. |
| `post blocked -` diikuti masalah verifikasi | Perbaiki masalah yang disebutkan: pemotongan pahat yang terlalu dalam (gouge), tabrakan, limit, pencekaman benda kerja, tinjauan, atau setting benda kerja. Lihat [Membaca penolakan](@/guide/reference/refusals.md). |
| Jenis mesin / post tidak cocok; `serves` | Pilih post untuk jenis mesin yang sebenarnya. Post kustom harus menyatakan jenis mesin yang diimplementasikannya. |
| Satuan program / `programUnits` | Pilih satuan program yang didukung atau post yang sudah diuji untuk satuan tersebut. |
| `EndUnits` / `endUnits` | Hapus perubahan satuan di akhir yang diminta, atau gunakan post yang mengimplementasikannya. |
| `Explain G-code is on` | Nonaktifkan Explain atau implementasikan bentuk komentar yang didukung. Perbaiki commentMax atau tabel penjelasan yang tidak valid. |
| `does not declare coolantModes` | Gunakan Flood atau post yang membaca cairan pendingin yang diminta. Kode cairan pendingin mesin yang tidak ada juga perlu diperbaiki. |
| `does not declare afterModes` | Gunakan Continue, pilih mode Between setups (antar setting benda kerja) yang sesuai, atau gunakan post yang menulis stop/home yang diperlukan. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading`, atau `millSpindleReverse` | Post tidak dapat menyatakan perilaku spindel/ulir yang diminta. Pilih post yang mendukung perilaku tersebut dan sudah diuji; jangan hanya menambahkan penandanya. |
| `floatingTapping is not declared` / pergeseran atau kemampuan fine boring | Gunakan post yang mengimplementasikan siklus tersebut. Untuk fine boring, verifikasi pergeseran lateral yang dihasilkan. Post Fanuc menulis `G76` dengan `Q` hanya jika file mesin menyatakan `spindle.orientation: true` dan `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` atau `-Y`, sebagaimana ditetapkan oleh parameter No. 5101 pada kontrol) dan pergeseran pada operasi berada di sepanjang arah tersebut. |
| `does not declare tapChipBreak` | Gunakan post Fanuc dengan opsi **Rigid tap M29 before G84** diaktifkan, atau pilih siklus tap biasa. Jangan hanya menambahkan penandanya: kontrol harus menjaga spindel dan kecepatan pemakanan tetap sinkron selama tap mundur keluar. |
| `work offset … is not a work offset number` | Tetapkan nomor titik nol kerja berupa bilangan bulat dari 1 hingga 1000, sesuai batas post. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Pilih titik nol kerja yang didukung kontrol/post, atau gunakan post yang mendukungnya. |
| `axisInversion` / `probeAxisInversion` / penolakan sumbu terbalik | Gunakan post yang sudah diuji untuk konfigurasi sumbu yang sebenarnya. Perbaiki definisi sumbu mesin yang tidak didukung. |
| `WcsRotation Control` / `wcsRotation` | Gunakan Bake into XY atau kontroler dan post yang mendukung. Rotasi oleh kontrol tidak dapat digabungkan dengan sumbu terbalik. |
| `on a rotated work offset is not supported` | Gunakan setting benda kerja tanpa rotasi untuk perilaku yang disebutkan: probing, EDM, penguliran, live tool, sumbu putar, atau busur non-XY. |
| `does not define onRadiusCompensation` | Gunakan kompensasi komputer, atau implementasikan hook kompensasi kontrol beserta gerakan lead-in/lead-out yang aman. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard`, atau `onProbeResult` | Gunakan post dengan protokol probing terlindung yang diwajibkan. Gerakan dengan kecepatan pemakanan biasa bukan pengganti yang aman. |
| `wireEdm` / `does not serve a sinker EDM` | Pilih post EDM yang benar dan sediakan data kondisi/kode mesinnya. |
| Peringatan obor/header/kontur | Perbaiki aliran rekaman: satu header, ID ON/OFF yang berpasangan, tidak ada gerakan cepat saat obor menyala, dan tidak ada obor yang masih menyala di akhir bagian atau program. Implementasikan kedua hook obor. |
| `post blocked - … warning(s)` | Periksa setiap peringatan, termasuk WARN dari aliran rekaman dan pemanggilan message dari skrip. Perbaiki penyebabnya, lalu jalankan post lagi. |
| `post engine:` / galat skrip / galat parse | Perbaiki baris sumber, rekaman masukan, opsi, atau data mesin yang disebutkan. |
| `post output line limit exceeded` / batas perulangan atau rekursi | Hilangkan ekspansi atau rekursi yang tak terkendali. Jangan gunakan keluaran yang tidak lengkap. |

Post juga dapat menolak berdasarkan batas khusus kontroler: putaran spindel, penarikan (retract) aman, jarak aman, kecepatan pemakanan siklus tetap, dukungan tapping, atau kondisi EDM. Gunakan fakta yang disebutkan untuk memperbaiki mesin atau operasi. Pertahankan penolakan selama perilaku kontroler belum terkonfirmasi.

## Menjalankan post secara terpisah

Dari checkout kode sumber, build hanya alat mandirinya:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Pada build yang terinstal, `post` dapat dipanggil langsung (`post.exe` di Windows). Tambahkan `--machine path/to/machine.mch` untuk memberikan data mesin. Tambahkan `--option key=value`, yang boleh diulang, untuk opsi yang dideklarasikan; alat ini memvalidasi kunci, tipe, dan rentangnya. `--units` hanya menerima `mm` atau `inch`. `--program <n>` menetapkan nomor program pada O-word (1 sampai 99999), dan `--comment <text>` menetapkan komentar program pada baris O-word. Misalnya, `--option airTest=true` menghasilkan program uji udara (air test) Haas. Tiga path posisional selalu berupa skrip, aliran masukan, dan program keluaran.

Baca `example.nc`, daftar peringatan, dan `trace.txt`. Sebuah blok trace menyebutkan rekaman masukan dan baris yang dihasilkannya. Rekaman yang disaring ditandai `(no output)`; blok header dan blok akhir tidak memiliki indeks rekaman. Diagnostik JavaScript menunjuk `user.cps` dengan posisi sumber berbasis 1.

**Alat ini tidak menjalankan gerbang verifikasi dokumen.** Alat ini menulis keluaran dan mengembalikan status berhasil meskipun engine melaporkan peringatan. Ada satu pengecualian: jika `onCommand` menyaring sebuah rekaman, alat ini tidak menulis program dan mengembalikan status gagal. `--allow-swallowed` menulis program yang tidak lengkap itu; gerakan yang tertelan tetap tinggal di titik terakhir yang ditulis, dan siklus yang tertelan tetap dimulai di lubang. Peringatan dikirim ke stderr, atau ke `--log` jika diberikan, juga pada kegagalan tersebut, dan trace juga ditulis. Log hanya ditulis jika ada peringatan, sehingga log lama bisa jadi sudah usang; gunakan path baru untuk setiap kali menjalankan. Kesalahan parse, skrip, opsi, dan file mengembalikan status gagal. Alat ini menulis program, log, dan trace ke file sementara di samping target, lalu mengganti namanya menimpa target. Jika penulisan gagal, pesan kesalahan menyebutkan file tersebut, dan program yang sudah ada di path itu tetap seperti semula: tidak ada program setengah jadi yang tertinggal dengan namanya. Jangan mengirim keluaran debugging ini ke mesin sebagai program yang sudah diverifikasi.

## Contoh kecil yang lengkap

Post ini menghasilkan trace berupa teks, bukan G-code yang dapat dijalankan. Post ini sengaja menolak jenis gerakan lain agar rekaman yang tidak didukung tetap terlihat. Simpan sebagai `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Simpan ini sebagai `example.cnc` dan jalankan perintah di atas:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Keluarannya persis empat baris berikut, masing-masing diakhiri dengan baris baru:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28id%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28id%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

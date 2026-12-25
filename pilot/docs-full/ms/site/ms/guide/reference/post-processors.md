+++
title = "API pascapemproses"
description = "Manifes .cps, hook, rekod, fungsi pembantu dan aliran kerja penyahpepijatan."
weight = 8
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Pascapemproses CamCraft ialah fail JavaScript biasa dengan sambungan `.cps`. Enjin menilainya sekali, kemudian memanggil hooknya bagi setiap rekod input. Tiada import, panggilan sistem fail atau sambungan pengawal. Gunakan rujukan ini untuk memeriksa pascapemproses yang dimuatkan melalui **Load post (.cps)**.

Halaman ini menerangkan format CamCraft sendiri. Sumbernya ialah `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` dan `crates/post/src/post/`. Kod menentukan tingkah laku semasa.

## Manifes

Tetapkan nilai manifes pada peringkat teratas, sebelum hook. Bendera keupayaan Boolean mestilah `true`. Tetapkannya hanya selepas pascapemproses melaksanakan dan menguji tingkah laku tersebut. Sesuatu perisytiharan tidak melaksanakan sokongan pengawal.

| Sifat | Nilai dan tujuan |
|---|---|
| `description` | Nama pascapemproses yang boleh dibaca manusia, turut digunakan dalam mesej penolakan. |
| `vendor` | Teks pengarang atau pembekal. Pascapemproses projek baharu menggunakan `"Camcraft"`. |
| `legal` | Teks undang-undang atau asal usul. |
| `certificationLevel` | Metadata keserasian yang bersifat deskriptif; ia tidak memperakui keselamatan mesin. |
| `minimumRevision` | Metadata semakan versi yang bersifat deskriptif; ia tidak memilih semantik enjin. |
| `extension` | Akhiran output, seperti `"nc"`, untuk nama fail yang dijana oleh aplikasi. CLI kendiri menggunakan laluan output yang diberikan secara jelas kepadanya. |
| `setCodePage` | Penetapan metadata keserasian yang digunakan oleh pascapemproses sedia ada; ia tidak mengkonfigurasi pengekod output. |
| `capabilities` | Topeng berangka: 1 untuk pengisaran, 2 untuk kerja larik. Aplikasi menggunakannya untuk menentukan pengumpar mana yang dipacu oleh pascapemproses. |
| `serves` | Rentetan atau tatasusunan jenis mesin: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Pascapemproses terbina dalam juga mempunyai identiti daftar. |
| `programUnits` | Unit atur cara yang disokong, biasanya `"mm inch"` atau `"mm"`. Permintaan inci memerlukan `inch`. |
| `endUnits` | Perkataan unit, seperti `"G20 G21"` atau `"G700 G710"`; `"note"` menyokong nota sebagai ganti. Diperlukan untuk pilihan EndUnits. |
| `coolantModes` | Membaca `Coolant` dan menulis kod bahan pendingin mesin yang dipilih. Tanpanya, permintaan bukan limpahan ditolak. |
| `afterModes` | Melaksanakan `AfterOperation`, termasuk hentian atau gerakan ke kedudukan asal yang diminta dan hentian pertukaran persediaan. |
| `liveTooling` | Melaksanakan kerja jejarian dengan alat bermotor menggunakan sudut C pengumpar. |
| `partInSpindle` | Menulis seksyen bahagian-dalam-pengumpar pada mesin kisar: `G43 H` bahan kerja, ofset titik sifar bahan kerja bagi stesen meja serta `M3` atau `M4`, tiada pertukaran mata alat, dan X sebagai jejari. |
| `axisInversion` | Melaksanakan aliran X/Y tercermin daripada enjin, termasuk perubahan arka dan pampasan. Juga diperlukan untuk pembalikan WCS. |
| `probeAxisInversion` | Melaksanakan pemprobaan yang disahkan pada paksi mesin yang tercermin. |
| `threadHands` | Membaca `SpindleDirection` dan menulis arah pengumpar yang diperlukan untuk arah bebenang (kiri atau kanan). |
| `workOffsetIndex` | Menerima `WorkOffset` sebagai nombor berasaskan 1. Tanpanya, ofset 1–6 tiba sebagai `G54`–`G59`. |
| `workOffsetMax` | Nombor ofset tertinggi yang disokong; lalainya 6. Perisytiharan yang sah ialah nombor bulat dari 1 hingga 1000. |
| `failOnWarning` | `true` menolak keseluruhan atur cara jika enjin atau skrip melaporkan amaran. |
| `continuousThreading` | Melaksanakan celupan pemecah serpihan sebagai satu rantaian tersegerak. Manual pengawal mesti menyokong penyegerakan merentas blok yang berturutan. |
| `taperThreading` | Membaca `TaperThread` dan `Taper` bebenang (perubahan diameter per panjang di sepanjang bebenang) lalu menulis bebenang tirus dengan perkataan tirus pengawal (laluan `G32 X Z F`, atau perkataan `R` bagi `G76`, pada pascapemproses mesin larik Fanuc). Tanpanya, bebenang tirus ditolak, tidak sekali-kali dipascaproses sebagai lurus. |
| `rotariesBeforeTraverse` | `true` menyatakan bahawa skrip memusingkan paksi putar ke pose setiap seksyen pada Z selamat sebelum gerakan melintang X/Y yang pertama. Semakan gerakan melintang pertama kemudian membaca bahan kerja pada pose operasi itu sendiri. Tanpanya, semakan membaca setiap pose yang boleh ditinggalkan oleh atur cara sebelumnya. Skrip milik pengguna sendiri yang mengisytiharkannya mendapat nota pada laluan alat. |
| `uprightReturn` | `true` menyatakan bahawa skrip menarik balik ke ketinggian selamat dan memusingkan paksi putar ke sifar pada permulaan setiap seksyen yang mengikuti seksyen condong, sebelum gerakan melintang X/Y pertamanya. Tanpanya, enjin menolak seksyen yang bermula tanpa sudut yang dinyatakan selepas seksyen yang meninggalkan paksi putar bukan pada sifar, dan mesej penolakan menamakan seksyen itu. |
| `uprightReturnModel` | Nama model mesin yang baginya `uprightReturn` terpakai, untuk skrip yang menulis paksi putar pada satu model mesin sahaja, contohnya `"FluidNC 4-axis"`. Pada mana-mana mesin lain, enjin membaca skrip itu sebagai skrip yang tidak mengisytiharkan `uprightReturn`. Tanpanya, perisytiharan itu terpakai pada setiap mesin. |
| `traverseAtAxisTop` | `true` menyatakan bahawa skrip, dalam setiap seksyen, menarik balik paksi mata alat ke bahagian teratas jarak gerakannya, berhenti untuk semakan operator terhadap ketinggian hujung mata alat dan laluan X/Y, membuat gerakan melintang X/Y yang pertama pada kedudukan teratas itu, dan kemudian turun ke permulaan yang diprogramkan dalam lajur titik permulaan. Pada masa pascapemprosesan, semakan gerakan melintang pertama kemudian membaca ketinggian kelegaan terhadap permukaan atas bahan kerja dan terhadap lekapan dalam lajur itu sahaja. Tanpanya, semakan membaca ketinggian kelegaan terhadap setiap lekapan dalam persediaan. Hanya pascapemproses yang dibekalkan bersama CamCraft diterima berdasarkan perisytiharan ini: skrip milik pengguna sendiri dibaca tanpanya. Pascapemproses Heidenhain Klartext menetapkannya. |
| `manualToolChange` | Senarai mod pertukaran mata alat manual yang baginya skrip menulis hentian, supaya operator boleh menyemak setiap pertukaran mata alat, contohnya `["manual-retract-top"]`. Mod-mod itu ialah mod bagi `tooling.tool_change` mesin: `manual` dan `manual-retract-top`. Jika mesin menyatakan mod manual yang tidak disenaraikan oleh skrip, enjin menolak sebelum mana-mana hook dijalankan, dan mesej penolakan menamakan mod itu, bersama pascapemproses dan mesin. Skrip yang menyenaraikan sesuatu mod juga boleh menolak setiap mesin yang urutan hentiannya tidak disemak padanya, kerana tarik balik dan hentian itu bergantung pada parameter mesin. |
| `trunnionInverseKinematics` | `true` menyatakan bahawa skrip memascaproses seksyen 5 paksi serentak pada mesin meja-meja AC tanpa RTCP (`controller.rtcp: false`). Enjin menyelesaikan setiap blok kepada `X Y Z A C` mesin (B ialah 0) dan memberikan setiap blok suapan kadar suapan masa songsangnya sebagai `InverseTimeFeed` (min^-1, untuk G93; null pada pergerakan pantas dan pada blok penentududukan pertama). `FeedRate` mengekalkan mm/min. Enjin menolak, dengan menamakan perkara yang ditolak, arka, kitaran tetap, pampasan mata alat pemotong, rekod pemprobaan, membenang, obor atau jet, geometri trunnion yang tidak lengkap, dan pose terselesai yang berada di luar jarak gerakan linear yang dinyatakan. Tanpanya, skrip mendapat aliran itu tanpa perubahan. |
| `trunnionDatum` | `true` menyatakan bahawa skrip membaca pelekap trunnion bagi persediaan itu (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, setiap satu `X Y Z` dalam mm) dan menulis setiap blok seksyen dari datum sifar bahan kerja itu. PARAM yang tiada mengekalkan nilai lalainya: `A.pivot` daripada fail mesin, ofset bahagian sifar, datum pada pusat piring C. Tanpanya, enjin menolak, dengan menyebut namanya, seksyen yang menyatakan salah satu daripada tiga itu. Pengecualiannya ialah seksyen serentak yang dipascaproses oleh laluan pemprosesan `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (lalai) atau `"crlf"`: pengakhiran setiap baris atur cara. Enjin membacanya selepas `onClose`, jadi `onOpen` boleh menetapkannya daripada pilihan yang diisytiharkan. Nilai lain ditolak dengan menyebut namanya. |
| `linearizeArcs` | `true` menulis setiap rekod lengkok sebagai perentas lurus melalui `onLinear`, untuk pengawal tanpa G2/G3. Sagita perentas ialah `chordTolerance` (mm, 0.01 jika tidak dinyatakan). Enjin membaca kedua-duanya selepas `onOpen`; `chordTolerance` yang bukan nombor positif ditolak dengan menyebut namanya. |
| `explains` | `"paren"` atau `"semi"`. Pascapemproses mesti menambahkan `explain(...)` pada bloknya. |
| `commentMax` | Panjang maksimum komen penerangan, termasuk pembatas; lalainya 60. Ia mesti nombor bulat dari 8 hingga 255 apabila Explain dihidupkan. |
| `explainWords` | Makna dialek pilihan: teks, `""` untuk meninggalkan sesuatu makna, atau `{said: "...", takes: "S"}` untuk menyertakan kata nilai. |
| `explainTool` | `"station-offset"` untuk kata mata alat mesin larik seperti T0101; jika tidak, gunakan tafsiran mata alat yang dikongsi. |
| `declaredOptions` | Pilihan berjenis yang dipaparkan oleh hos dan diterima melalui CLI, MCP dan skrip. Lihat di bawah. |
| `wireEdm` | Melaksanakan seksyen dawai, termasuk keadaan EDMnya. |
| `floatingTapping` | Melaksanakan pengetapan dengan pemegang terapung yang diminta secara eksplisit. Ia tidak mengubah pengetapan tegar menjadi pengetapan terapung. |
| `tapChipBreak` | Menulis gerakan berperingkat (peck) bagi pengetapan dengan pemecahan serpihan (kitaran pengetapan dengan `Q` melebihi sifar) dalam kitaran yang mengekalkan pengumpar dan kadar suapan disegerakkan, atau menolaknya dengan menyebut namanya. Tanpanya, pengetapan dengan pemecahan serpihan ditolak. Hanya pascapemproses Fanuc menetapkannya: `Q` pada `G84` selepas `M29 S`, dengan pilihan **Rigid tap M29 before G84** dihidupkan. |
| `fineBoring` | Melaksanakan kitaran pengorekan halus dengan anjakan sisinya yang telah diukur. |
| `millSpindleReverse` | Melaksanakan M04 untuk mata alat pengisaran potongan kiri. |
| `leftHandTapping` | Membaca `TapHand left` dan menulis kitaran pengetapan ulir kiri (G74 di bawah M04 pada pascapemproses Haas). Tanpanya, pengetapan ulir kiri ditolak. |
| `wcsRotation` | Melaksanakan putaran WCS di pihak pengawal. Mesin juga mesti menyatakan sokongan putaran koordinat. |
| `toolChangeMacros` | Rentetan NC `{before: "...", after: "..."}` pilihan di sekeliling pertukaran mata alat yang pertama dan setiap nombor mata alat yang berbeza. Nombor mata alat yang berulang masih memanggil hook itu. |

Takrifkan `workOffsetName(n)` untuk memaparkan dalam UI nama yang digunakan pengawal bagi ofset berindeks `n`. Ia ialah pembantu paparan, bukan hook pergerakan. Persediaan bahagian-dalam-pengumpar memascaproses setiap seksyen pada ofset titik sifar bahan kerja bagi stesen meja mata alatnya, bukan pada slot ofset titik sifar bahan kerja bagi persediaan itu. Penolakan ofset titik sifar bahan kerja yang diputar menyebut kata stesen tersebut. Simulasi NC melakukan perkara yang sama bagi persediaan bahagian-dalam-pengumpar yang aktif: atur cara yang menyatakan kata stesen ditolak dengan menyebut namanya (kata itu, mata alat meja dan persediaan, dan titik asal yang dibekalkan oleh pemanggil tidak membatalkan penolakan itu), dan kata yang tidak dinyatakan oleh mana-mana stesen yang digunakan ditolak sebagai ketidakpadanan yang menyebut kata-kata stesen. Pascapemproses meletakkan seksyen sedemikian pada meridian XZ dan mencerminkan stesen `+X`, dan pencerminan itu tidak dapat disongsangkan oleh rangka simulasi. G-code yang dipascaproses tidak berubah. Ofset titik sifar bahan kerja yang diputar pada persediaan bahagian-dalam-pengumpar ditolak beserta sebabnya: seksyen stesen meja ialah kedudukan bahagian seperti yang dilihat dari mata alat di atas meja, dan ia tidak membawa sebarang putaran WCS. Simulasi NC juga menolak WCS yang diputar, kerana ia hanya memetakan WCS bersudut tepat (titik asal dan tanda paksi, tanpa putaran).

`serves` yang tidak diisytiharkan tidak membenarkan kerja plasma atau EDM. Pada mesin lain, aplikasi juga memeriksa sama ada pascapemproses menggunakan dialek pengisaran atau kerja larik.

Setiap entri `declaredOptions` mempunyai `type` dan `default` yang sepadan. Jenisnya ialah `boolean`, `integer`, `number`, `string` dan `enum`. Medan pilihan ialah `title`, `description`, `group`, `min` dan `max`. Enum memerlukan `choices` yang tidak kosong: rentetan atau objek `{id, title}`. Contohnya: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Pascapemproses membaca nilai yang telah diselesaikan sebagai `postOptions.pauses`. Nama pilihan hos, termasuk `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` dan `BetweenSetups`, adalah terpelihara.

## Urutan dan argumen hook

Pemulaan memuatkan skrip, mengesahkan pilihan dan penjelmaan koordinat yang disokong, kemudian menerbitkan `machine`, `program`, `programTools` dan `postOptions`. Ia memanggil `onOpen()` sekali. Selepas itu rekod dijalankan mengikut urutan strim. Jadual ini menerangkan peristiwa, bukan keperluan untuk memanggil setiap baris. `onClose()` dijalankan sekali selepas rekod terakhir.

| Peristiwa | Hook dan argumen |
|---|---|
| Permulaan atur cara | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Parameter `SpindleSpeed` kemudian memanggil `onSpindleSpeed()` tanpa argumen. |
| `TOOL` | `onToolChange(number, name)`, di dalam sebarang makro pertukaran mata alat. |
| Sempadan seksyen | `onSection()` dan `onSectionEnd()`. Label bukan argumen. |
| Pergerakan | `onCommand(name)` dahulu: `Rapid`, `Linear` atau `Circular`; kemudian `onRapid()`, `onLinear()` atau `onCircular()`. Gerakan terjun menggunakan `onPlunge()` jika ditakrifkan, jika tidak `onLinear()`. |
| Kitaran | `onCommand("Drilling")`, kemudian `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` untuk masa inap positif, dan `onCycleEnd()`. |
| Amaran | `onComment(text)`. Ia tetap menjadi amaran yang dikira walaupun hook itu tidak mengeluarkan apa-apa. |
| Pampasan | `onRadiusCompensation(side)` dengan side ialah `left`, `right` atau `off`. |
| Sempadan kitaran bebenang | `onThreadCycle()` dan `onThreadCycleEnd()`. Larikan pergerakan eksplisit masih menyusul; pascapemproses kitaran asli mesti menapis sendiri larikan tersebut. |
| Pengendalian bahagian | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Permintaan pengukuran | `onProbe()`. Ini berasingan daripada pergerakan pengukuran dengan kuar. |
| Pergerakan dan hasil pengukuran kuar | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Pengepala plasma dan obor | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Tanda | `onMark()`: satu tanda pada titik tempat rekod pergerakan terakhir berakhir, di bawah pengepala `PLASMA` yang menyatakan `MARK<ms>`. `properties.MarkDwell` ialah masa dalam saat. `properties.MarkHead` ialah `torch` atau `marker`; untuk `marker`, `machine.markingHead` memberikan `dx`, `dy` (mm), `on` dan `off`, atau bernilai `null` apabila fail mesin tidak menyatakan kepala penanda. Enjin menolak `MARK` apabila skrip tidak mempunyai `onMark`, apabila tiada pengepala yang menyatakan masa inap, atau apabila obor menyala. |
| Kunci THC plasma | `onThcOff()` memulakan kunci kawalan ketinggian sebelum pergerakan pertamanya. `onThcOn()` menamatkan kunci itu selepas pergerakan terakhirnya. Kedua-dua hook tidak mengambil argumen. |
| Masa inap obor plasma | `onTorchDwell(seconds)`: obor yang menyala kekal pegun selama `seconds` (0.001 hingga 60) pada titik tempat rekod pergerakan terakhir berakhir - masa inap peraturan bucu pada bucu tajam. Enjin menolak `DWELL` apabila skrip tidak mempunyai `onTorchDwell` atau apabila tiada obor menyala. |
| Isyarat bernama plasma | `onSignalOn()` memulakan isyarat sebelum pergerakan pertamanya. `onSignalOff()` menamatkannya selepas pergerakan terakhirnya. Kedua-dua hook tidak mengambil argumen; namanya terdapat dalam `properties.Signal`. |
| Jet pancutan air | `onJetOn()` dan `onJetOff()`: jet dibuka sebelum rekod pergerakan seterusnya dan ditutup selepas rekod sebelumnya, di bawah pengepala `WATERJET` bagi seksyen itu. |
| Tamat atur cara | `onClose()` |

Hanya `false` literal daripada `onCommand` menapis pergerakan atau kitaran itu. Enjin mengira rekod yang ditapis dan memaparkannya dalam jejak. Pergerakan yang ditapis tidak menggerakkan kedudukan enjin: rekod seterusnya bermula pada titik terakhir yang ditulis oleh atur cara. Kitaran yang ditapis masih memulakan rantaian seterusnya pada lubang (X, Y, R). Atur cara yang mempunyai rekod yang ditapis adalah tidak lengkap. Aplikasi menolaknya dan tidak menulis fail; penolakan itu memberikan bilangan dan setiap `message()` daripada pascapemproses. Alat perisian `post` juga menolaknya, melainkan anda memberikan `--allow-swallowed`. Hook kitaran hayat, termasuk peristiwa kuar dan obor, memintas `onCommand`. Kebanyakan hook boleh tiada, tetapi enjin menolak ketiadaan hook untuk pampasan, pengukuran kuar terlindung atau kawalan obor apabila rekod tersebut berlaku. Kunci THC dan isyarat bernama memerlukan kedua-dua hook daripada pasangannya serta obor yang menyala. Tingkah laku lain yang tidak disokong mesti memanggil `message()` dengan punca yang jelas.

## Rekod input

Strim `.cnc` bermula dengan `; HSMW-CNC v1`. Tanpa pengepala ini, penghurai menerima format lama `.cl`. Geometri menggunakan mikrometer integer; kadar suapan menggunakan mm/min didarab dengan 1000; kata paksi putar menggunakan milidarjah. Hook menerima milimeter, mm/min, darjah dan saat. Penghurai menormalkan penanda kitaran lama kepada urutan atur cara sebelum memberikan indeks rekod untuk jejak.

| Rekod | Kandungan |
|---|---|
| `PARAM name value` | Nilai bernama; rentetan boleh mengandungi ruang. Nilai nyata menggunakan enam tempat perpuluhan dalam penulis. |
| `WARN text` | Amaran pengesahan, dikira dan dihantar kepada `onComment`. |
| `TOOL number name` | Nombor mata alat pustaka yang bermula dari 1 dan namanya. |
| `SECTION label` / `ENDSECTION` | Sempadan operasi. |
| `Rapid X i Y i Z i` | Titik akhir mutlak pergerakan pantas. |
| `Feed X i Y i Z i F i` | Titik akhir mutlak gerakan suapan dan kadar suapan. |
| `Plunge X i Y i Z i F i` | Titik akhir mutlak gerakan terjun dan kadar suapan. |
| `Arc CW` atau `Arc CCW`, diikuti oleh XYZ/F dan dua kata pusat | `I J` memilih XY, `I K` memilih XZ, `J K` memilih YZ. Pusat adalah mutlak, walaupun nama sifatnya `IJKIncrement`. |
| Akhiran pergerakan `A i B i C i` | Sudut mata alat yang diarahkan. Sudut ini menentukan kedudukan hujung mata alat; ia tidak bermaksud terdapat pampasan pangsi. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Kitaran tetap. R ialah ketinggian tarik balik, ENTRY ketinggian kemasukan, Q langkah berperingkat (peck), P masa inap dalam milisaat, AT sauh rantaian. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Hidupkan atau batalkan pampasan pada pergerakan seterusnya. Tanpa WEAR, laluan alat yang berikutnya ialah kontur bahagian; dengan WEAR, ia ialah laluan alat bagi pusat mata alat. |
| `THREAD …` / `THREAD END` | Perihalan kitaran membenang asli di sekeliling larikan eksplisit. Kata yang diperlukan disenaraikan di bawah. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Pengendalian bahagian; stesen pemindahan bermula dari 1. |
| `PROBE i` | Permintaan toleransi pengukuran. |
| `GUARD x y z F feed` | Penempatan kuar terlindung yang berhenti apabila tersentuh. |
| `TOUCH x y z EXPECT x y z F feed M index` | Sasaran kuar, titik picuan yang dijangka, kadar suapan dan indeks pengukuran. Gunakan `-` jika tiada pengukuran. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Undur secara inkremental daripada picuan kuar, titik akhir yang dijangka dan kadar suapan. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Hasil kuar: tetapkan ofset n (0–5) atau sahkan sahaja. Ulang kumpulan AXIS untuk paksi yang diukur. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Lebar potongan (kerf), ketinggian, lengah, pampasan dan mod kadar suapan bagi seksyen. Ketinggian dan lengah yang tidak dinyatakan diserahkan kepada automasi pengawal. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, secara pilihan `PARENTid SMALLfactor` | Mulakan kontur; SMALL ialah faktor kadar suapan yang didarab dengan 1000. |
| `TORCH OFF Cid` | Tamatkan kontur yang sama. Pergerakan pantas tidak dibenarkan semasa obor menyala. |
| `MARK` | Satu tanda (tanda penebuk pusat, center punch) di hujung rekod pergerakan sebelumnya. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Kunci ketinggian obor pemotong plasma dan isyarat bernama. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Pengepala bagi seksyen jet air, sebelum `SECTION` seksyen itu. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Buka atau tutup jet untuk satu kontur. |
| `START X i Y i Z i` / `END` | Penanda kedudukan legasi, diterima tanpa cangkuk. |

Jenis kitaran ialah `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` dan `FINEBORE`. Penghurai juga menerima perkataan berkunci yang dicantumkan atau dipisahkan, seperti `X1000`, `X 1000`, `X:1000` atau `X=1000`. Rekod bebenang memerlukan `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; bendera pilihan ialah `ALT 1`, `REP 1`, `DIP 1` dan `AIR 1` (gerakan masuk pantas kitaran berada di ruang kosong, bebas daripada bahan). LEAD ialah nilai milimeter perpuluhan; ANGLE ialah darjah. Perkataan geometri yang lain dalam mikrometer. HAND ialah `right` atau `left`.

## Sifat yang tersedia kepada cangkuk

`properties` (juga `W`) mengandungi parameter terkumpul dan nilai rekod semasa. Uji nilai pilihan sebelum digunakan. Perkataan paksi putar yang tiada adalah tidak wujud, bukannya sifar. Tolakkan `OriginX/Y/Z` daripada kedudukan mutlak untuk output ofset titik sifar bahan kerja. Jangan tolakkan titik asal daripada nilai tokokan. Sebelum cangkuk dijalankan, enjin sudah menggunakan transformasi WCS dan paksi mesin yang diisytiharkan.

| Sifat | Maksud |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Titik sebelum rekod dan titik akhirnya, dalam mm. XYZ kitaran ialah XY pusat dan Z bawah. |
| `A`, `B`, `C` | Sudut pilihan yang diarahkan, dalam darjah. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objek pusat mutlak `{I,J}`, `{I,K}` atau `{J,K}`; satah `XY`, `XZ`, `YZ`; arah `CW` atau `CCW`. |
| `FeedRate` | Kadar suapan dalam mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identiti dan geometri mata alat. Jejari selekoh disertakan hanya apabila positif. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; permintaan pengumpar `reverse` pilihan; kerja mata alat hidup (live tool) `radial` pilihan. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks ofset atau perkataan G legasi, dan titik asal persediaan dalam mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Sempadan bahan kerja dan jejari sapuan kerja larik dalam mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Huruf X/Y yang diterbalikkan; sudut rewang (yaw) WCS dalam darjah; mod putaran `bake` atau `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Permintaan bahan pendingin, tindakan di hujung seksyen, dan nama persediaan seterusnya untuk pertukaran persediaan. Bahan pendingin yang tidak dinyatakan bermaksud banjiran (flood); tindakan yang tidak dinyatakan bermaksud teruskan. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Ketinggian seksyen dalam mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identiti dan ulasan; orientasi mata alat larik 1–9 juga menentukan titik kawalan muncung mata alat untuk seksyen kerja larik yang berkenaan. |
| `command` | Nama peristiwa gerakan atau kitar hayat. |
| `Advance`; `From`, `To`; `Tolerance` | Jarak kemaraan pemuatan dalam mm, stesen pemindahan, toleransi pengukuran dalam mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Sisi, jejari dalam mm, dan `control` atau `wear`. |
| `CycleType`, `TappingMode` | Niat kitaran; FLOATINGTAP menjadi `TAP` dengan `floating`, manakala TAP menggunakan `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Ketinggian tarik balik/kemasukan kitaran, peck dalam mm, inap dalam saat, kadar suapan; kadar suapan kitaran legasi boleh jadi null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Kadar suapan rantaian yang dikembangkan dan Z terendah; anjakan sisi penggerekan halus. Nilai ini boleh jadi null apabila tidak tersedia. |
| `LinearMovementIncludeOpts` | `{L:[1]}` untuk terjunan. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Titik akhir dan dimensi kitaran bebenang. Sudut dalam darjah, panjang dalam mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Nilai boolean kitaran bebenang. PARAM yang mendahului juga boleh menamakan ChipBreakDips. |
| `SetWorkOffset` | Destinasi hasil kuar: **berasaskan 0**, 0–5 untuk G54–G59; -1 tidak menetapkan apa-apa. Ini berbeza daripada WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Titik picu nominal sentuhan kuar dalam mm, kadar suapan pengukuran kuar dalam mm/min, dan indeks pengukuran (-1 untuk tiada). Gerakan kuar terlindung (probe guard) juga menggunakan Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Jarak undur tokokan bagi pengunduran kuar dalam mm. Titik EXPECT-nya mengemas kini kedudukan enjin. |
| `Axes` | Tatasusunan hasil kuar bagi `{Axis, Expected, Measures}`: huruf paksi, koordinat jangkaan dalam mm, dan indeks pengukuran. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Lebar potongan (kerf) dalam mm; `control`/`computer`; ketinggian pilihan dalam mm dan lengah dalam saat; `auto`/`stated`; arah terbalik. Dikosongkan pada ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | ID kontur obor pemotong, `outer`/`inner`/`open`, induk pilihan dan faktor kadar suapan. |
| `EdmCondition`, `WireSide` | ID set tetapan penjana dawai dan ulasan `die`/`punch`. Gerakan dawai menerangkan laluan pusat dawai. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Set tetapan penjana EDM benam (sinker), pickup dalam mm, jenis dan jejari orbit elektrod. Pascapemproses EDM benam semasa menolak orbit. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Darjah tirus, ofset pemandu atas dalam mm, atau perihalan pemadanan (pairing) 4 paksi. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Tirus dengan perkataan sudut: `angle`, `mitre`/`cone`, Z satah yang diprogramkan, sudut bertanda. Ini menggantikan U/V jika berkenaan. |

## Pemboleh ubah global dan fungsi pembantu prelude

`currentPosition` ialah kedudukan `{X,Y,Z}` sebelum rekod gerakan semasa. `program` mengandungi `{number, numbered, comment}`; `programNumber` ialah nombor yang sama. Nombor lalai ialah 1; ulasan lalai adalah kosong. `programTools` ialah tatasusunan `{number, name, diameter, kind}` untuk pengepala. `postOptions` mengandungi pilihan hos dan pilihan diisytiharkan yang telah diselesaikan. Gunakan `postOptions.Units` (`mm` secara lalai) untuk unit atur cara. Untuk output inci, bahagikan panjang dan kadar suapan dengan 25.4 dan tulis mod unit sebelum gerakan. `machine.units` menerangkan unit fail mesin itu sendiri.

`machine` membekalkan nama/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` dan `safeRetractZ`. Jenis mesin dan fakta EDM disertakan apabila berkenaan. Ketinggian tarik balik yang tidak diketahui ialah null. Jangan sekali-kali menganggap Z0 mesin adalah selamat. Output RTCP memerlukan sokongan geometri mesin.

| Fungsi pembantu | Kelakuan |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Tambahkan pada baris yang belum dikeluarkan. writeWord mengabaikan null, undefined dan rentetan kosong. |
| `writeln(s)` | Tambahkan dan keluarkan (flush) baris tidak kosong yang tertangguh. |
| `writeBlock(...parts)` | Keluarkan (flush) baris yang tertangguh, cantumkan bahagian yang tidak kosong dengan ruang, dan hasilkan satu blok. |
| `writeAddress(letter, value, dp)` | Tambahkan satu huruf dan nombor berformat; nilai null/undefined diabaikan. Ia tidak menambah ruang. |
| `writeComment(s)` | Hasilkan tanda kurung; gantikan tanda kurung terbenam dan aksara kawalan dengan ruang. |
| `writeBlankLine()`; `linesWritten()` | Hasilkan baris kosong; keluarkan (flush) dan pulangkan kiraan baris output. |
| `getProperty(k)`; `setProperty(k,v)` | Baca atau ubah objek sifat semasa. |
| `message(s)` | Tambah amaran. Ia tidak menghasilkan teks NC dan menghalang aplikasi daripada menulis fail. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Perpuluhan tetap dengan sifar di hujung dibuang; lalai 3 tempat perpuluhan. Nombor tidak sah menjadi `"0"`; sahkan dahulu. Fungsi ini tidak menukar unit. |
| `formatFeed(v)` | Bundarkan kadar suapan positif yang terhingga kepada integer; nilai tidak sah atau bukan positif menjadi `"0"`. |
| `setLanguageVersion(v)` | Diterima dan diabaikan. |
| `explain(...words)` | Ulasan penerangan, atau teks kosong apabila Explain dimatikan. Juga menerima satu tatasusunan. Pascapemproses mesti menambahkannya. |
| `rotaryRate(letter)` | Had kadar suapan putar mesin, jika tiada maka had pergerakan pantas digunakan, dalam darjah/min; 0 apabila tidak dinyatakan. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Hadkan kadar suapan berdasarkan panjang linear dalam mm dan pasangan `[degrees, degrees/min]`. Mod ialah `composite` atau `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Pulangkan `{feed,capped}` atau `{refuse:text}` untuk geometri yang dipascaproses. prev menyimpan sudut terdahulu; step dan origin menerangkan pembundaran output. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Baca semula kadar suapan yang dibundarkan dalam mm/min; hasilkan perkataan F terhad yang dibundarkan secara konservatif, atau teks kosong jika di bawah minimum yang boleh digunakan. |

Enjin memiliki penimbal output `OUT`, `LINE` yang tertangguh, dan tatasusunan amaran `MESSAGES`. Gunakan fungsi pembantu dan bukannya mengubah penimbal tersebut secara terus. `onComment` lalai menggemakan teks. Cangkuk bahagian lalai menulis ulasan; `onProbe` lalai menulis toleransi sebagai ulasan. Lalai ini tidak melaksanakan penyuap, pemindahan stesen atau protokol pengukuran.

Jangan bergantung pada masa atau kerawakan. Input yang sama mesti menghasilkan output yang sama. Cangkuk mempunyai peruntukan terhad untuk gelung, rekursi, tindanan dan output. Kegagalan akibat had ialah ralat, bukan kebenaran untuk menerbitkan atur cara separa.

## Penolakan: punca dan pembetulan

Aplikasi memeriksa dokumen sebelum menjalankan pascapemproses. Ia juga menolak sebarang amaran enjin. Apabila menolak, ia membiarkan fail output sedia ada tidak berubah. Alat kendiri mempunyai kelakuan amaran yang berbeza, diterangkan di bawah. Mesej boleh menyertakan nama operasi, persediaan, mesin atau pascapemproses sebelum teks dalam jadual ini. Baca nama tersebut untuk mencari tetapan yang terjejas.

| Teks mesej atau perkataan pembeza | Punca dan pembetulan |
|---|---|
| `no operations to post` / `every operation is suppressed` | Cipta satu operasi atau sertakan satu operasi dalam atur cara. |
| `fix the tool before posting` | Mata alat tiada atau tidak sesuai. Pilih mata alat yang sah sebelum penjanaan. |
| `no toolpath yet - generate it first` | Jana operasi yang dinamakan. |
| `inputs moved since generation - regenerate before posting` | Satu input telah berubah. Jana semula dan sahkan operasi tersebut. |
| `post blocked -` diikuti dengan masalah pengesahan | Betulkan masalah yang dinamakan: pemotongan yang termakan ke dalam bahagian (gouge), perlanggaran, had, pemegangan benda kerja, semakan atau persediaan. Lihat [Membaca penolakan](@/guide/reference/refusals.md). |
| Jenis mesin / pascapemproses tidak sepadan; `serves` | Pilih pascapemproses untuk jenis mesin yang sebenar. Pascapemproses tersuai mesti menyatakan jenis yang dilaksanakannya. |
| Unit atur cara / `programUnits` | Pilih unit atur cara yang disokong atau pascapemproses yang telah diuji untuk unit tersebut. |
| `EndUnits` / `endUnits` | Buang perubahan unit akhir yang diminta atau gunakan pascapemproses yang melaksanakannya. |
| `Explain G-code is on` | Lumpuhkan Explain atau laksanakan bentuk ulasan yang disokong. Betulkan commentMax atau jadual penerangan yang tidak sah. |
| `does not declare coolantModes` | Gunakan Flood atau pascapemproses yang membaca bahan pendingin yang diminta. Kod bahan pendingin mesin yang tiada juga perlu dibetulkan. |
| `does not declare afterModes` | Gunakan Continue, pilih mod Between setups yang sesuai, atau gunakan pascapemproses yang menulis henti/kedudukan asal yang diperlukan. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` atau `millSpindleReverse` | Pascapemproses tidak dapat menyatakan kelakuan pengumpar/bebenang yang diminta. Pilih pascapemproses yang menyokongnya dan telah diuji; jangan hanya menambah bendera sahaja. |
| `floatingTapping is not declared` / anjakan atau keupayaan penggerekan halus | Gunakan pascapemproses yang melaksanakan kitaran tersebut. Untuk penggerekan halus, sahkan anjakan sisi yang dijana. Pascapemproses Fanuc menulis `G76` dengan `Q` hanya apabila fail mesin menyatakan `spindle.orientation: true` dan `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` atau `-Y`, mengikut tetapan parameter No. 5101 pengawal) dan anjakan operasi itu terletak di sepanjang arah tersebut. |
| `does not declare tapChipBreak` | Gunakan pascapemproses Fanuc dengan pilihan **Rigid tap M29 before G84** dihidupkan, atau pilih kitaran tap biasa. Jangan hanya menambah bendera sahaja: pengawal mesti mengekalkan pengumpar dan kadar suapan disegerakkan semasa tap berundur keluar. |
| `work offset … is not a work offset number` | Tetapkan ofset integer dari 1 hingga 1000, tertakluk pada had pascapemproses. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Pilih ofset yang disokong oleh pengawal/pascapemproses atau gunakan pascapemproses yang menyokongnya. |
| `axisInversion` / `probeAxisInversion` / penolakan paksi songsang | Gunakan pascapemproses yang telah diuji untuk konfigurasi paksi yang sebenar. Betulkan takrifan paksi mesin yang tidak disokong. |
| `WcsRotation Control` / `wcsRotation` | Gunakan Bake into XY atau pengawal dan pascapemproses yang disokong. Putaran oleh pengawal tidak boleh digabungkan dengan paksi songsang. |
| `on a rotated work offset is not supported` | Gunakan persediaan yang tidak diputar untuk kelakuan yang dinamakan: pengukuran kuar, EDM, membenang, mata alat hidup, paksi putar atau lengkok bukan XY. |
| `does not define onRadiusCompensation` | Gunakan pampasan komputer atau laksanakan cangkuk pampasan pengawal serta gerakan masuk dan keluar (lead) yang selamat. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` atau `onProbeResult` | Gunakan pascapemproses dengan protokol pengukuran kuar terlindung yang diperlukan. Hantaran biasa bukan pengganti yang selamat. |
| `wireEdm` / `does not serve a sinker EDM` | Pilih pascapemproses EDM yang betul dan bekalkan data set tetapan penjana/kod mesinnya. |
| Amaran obor pemotong/pengepala/kontur | Betulkan strim: satu pengepala, ID ON/OFF yang sepadan, tiada pergerakan pantas semasa obor menyala, dan tiada obor yang menyala di hujung seksyen atau atur cara. Laksanakan kedua-dua cangkuk obor pemotong. |
| `post blocked - … warning(s)` | Periksa setiap amaran, termasuk WARN strim dan panggilan message dalam skrip. Betulkan puncanya dan jalankan pascapemproses sekali lagi. |
| `post engine:` / ralat skrip / ralat penghuraian | Betulkan baris sumber, rekod input, pilihan atau data mesin yang dinamakan. |
| `post output line limit exceeded` / had gelung atau rekursi | Buang pengembangan atau rekursi yang tidak terkawal. Jangan gunakan output separa. |

Pascapemproses juga boleh menolak had khusus pengawal: kelajuan pengumpar, tarik balik yang selamat, kelegaan, kadar suapan kitaran tetap, sokongan pengetapan atau set tetapan penjana EDM. Gunakan fakta yang dinamakan untuk membetulkan mesin atau operasi. Kekalkan penolakan apabila kelakuan pengawal masih belum disahkan.

## Menjalankan pascapemproses secara berasingan

Daripada salinan kod sumber (checkout), bina alat kendiri itu sahaja:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Binaan yang dipasang boleh memanggil `post` secara terus (`post.exe` pada Windows). Tambahkan `--machine path/to/machine.mch` untuk membekalkan maklumat mesin. Tambahkan `--option key=value`, yang boleh diulang, untuk pilihan yang diisytiharkan; alat ini mengesahkan kunci, jenis dan julat. `--units` hanya menerima `mm` atau `inch`. `--program <n>` menetapkan nombor atur cara bagi O-word (1 hingga 99999), dan `--comment <text>` menetapkan ulasan atur cara pada baris O-word itu. Contohnya, `--option airTest=true` menghasilkan atur cara ujian tanpa memotong (air test) Haas. Tiga laluan fail mengikut kedudukan sentiasa ialah skrip, strim input, atur cara output.

Baca `example.nc`, senarai amaran dan `trace.txt`. Satu blok surihan menamakan rekod input dan baris yang dihasilkannya. Rekod yang ditapis menyatakan `(no output)`; blok pengepala dan blok penamat tidak mempunyai indeks rekod. Diagnostik JavaScript mengenal pasti `user.cps` dengan kedudukan sumber yang dikira bermula daripada 1.

**Alat ini tidak menjalankan semakan pengesahan dokumen.** Ia menulis output dan mengembalikan kejayaan walaupun enjin melaporkan amaran. Terdapat satu pengecualian: apabila `onCommand` menapis sesuatu rekod, alat ini tidak menulis atur cara dan mengembalikan kegagalan. `--allow-swallowed` menulis atur cara yang tidak lengkap itu; gerakan yang ditelan masih kekal pada titik terakhir yang ditulis, dan kitaran yang ditelan masih bermula pada lubang. Amaran dihantar ke stderr, atau ke `--log` jika dibekalkan, juga semasa kegagalan tersebut, dan surihan turut ditulis. Log hanya ditulis apabila terdapat amaran, jadi log lama mungkin sudah lapuk; gunakan laluan fail baharu untuk setiap larian. Ralat penghuraian, skrip, pilihan dan fail mengembalikan kegagalan. Alat ini menulis atur cara, log dan surihan ke fail sementara di sebelah fail sasaran, kemudian menamakannya semula untuk menggantikan sasaran. Jika sesuatu penulisan gagal, ralat menamakan fail itu, dan atur cara yang sudah ada pada laluan fail tersebut kekal seperti sedia ada: tiada atur cara yang separuh ditulis ditinggalkan di bawah namanya. Jangan hantar output penyahpepijatan ini ke mesin sebagai atur cara yang telah disahkan.

## Contoh kecil yang lengkap

Pascapemproses ini menghasilkan surihan teks, bukan G-code yang boleh dijalankan. Ia sengaja menolak jenis gerakan lain supaya rekod yang tidak disokong kekal kelihatan. Simpannya sebagai `example.cps`:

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

Simpan ini sebagai `example.cnc` dan jalankan arahan di atas:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Output ialah tepat empat baris ini, setiap satunya berakhir dengan aksara baris baharu:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

+++
title = "Penyelesaian masalah"
description = "Cari mesej yang anda lihat, ketahui maksudnya dan cara membetulkannya."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Halaman ini disusun mengikut apa yang anda lihat. Cari mesej itu (atau permulaannya; bahagian dalam kurungan sudut diisi dengan operasi, mata alat atau nombor anda), baca maksudnya, kemudian ikut cara pembetulannya. Untuk peraturan di sebalik penolakan, lihat [Membaca penolakan](@/guide/reference/refusals.md).

## Aplikasi tidak mahu membuka tetingkap

### `no GPU adapter could render to this window`

**Maksud.** CamCraft melukis dengan kad grafik, dan tiada satu pun penyesuai yang dicubanya dapat memaparkan pada tetingkap. Mesej itu seterusnya menyenaraikan apa yang telah dicuba dan apa yang telah dilangkau.

**Punca.** Pemacu grafik yang lama atau tiada; desktop jauh atau mesin maya tanpa GPU; pemacu yang hanya berfungsi pada satu backend grafik.

**Pembetulan.**
1. Kemas kini pemacu grafik dan mulakan aplikasi semula.
2. Pilih backend: mulakan CamCraft dengan `--gpu-backend dx12`, `metal`, `vulkan` atau `gl`, atau tetapkan pemboleh ubah persekitaran `CAMCRAFT_GPU_BACKEND` kepada salah satu daripadanya. Flag mengatasi pemboleh ubah tersebut.
3. Jika kad yang salah digunakan, namakan kad yang anda mahu dengan `--gpu <part of its name>` (atau `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Maksud.** Backend yang anda minta bukan salah satu daripada empat itu. CamCraft menolaknya dengan menyebut namanya, dan tidak memilih backend lain secara senyap.

**Pembetulan.** Betulkan ejaan dalam `--gpu-backend` atau `CAMCRAFT_GPU_BACKEND`. Flag tanpa nilai (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) ditolak dengan cara yang sama: berikan nilai kepadanya.

## Desktop membeku atau dimulakan semula apabila CamCraft dibuka (Linux, dua GPU)

**Maksud.** Anda mempunyai lebih daripada satu kad grafik, dan CamCraft melukis tetingkapnya pada kad diskret yang tidak disambungkan kepada mana-mana monitor, sedangkan monitor anda disambungkan pada kad yang satu lagi (selalunya kad yang terbina dalam pemproses). Sesetengah desktop Wayland gagal mengambil gambar daripada kad yang tidak memacu sebarang monitor. Perkara ini diperhatikan dengan KDE Plasma 6.8 dan kad Intel Arc pada sebuah komputer meja: desktop merekodkan `Vulkan device lost` dan boleh ranap, lalu menutup setiap tetingkap yang terbuka. Program lain pada kad yang sama berkelakuan serupa, contohnya `vkcube`, jadi puncanya ialah desktop dan pemacu grafik, bukan CamCraft.

Log (`camcraft.log`) menyatakan kad yang telah digunakan. Apabila kad kedua tersedia, log itu juga mengandungi baris yang bermula dengan `gpu: drawing on the discrete`.

**Pembetulan.** Pilih kad yang disambungkan kepada monitor anda:
1. Mulakan CamCraft dengan `--gpu <part of its name>`, contohnya `--gpu "UHD Graphics 630"`, atau tetapkan `CAMCRAFT_GPU` kepada teks yang sama. Nama-nama kad terdapat dalam baris `gpu: seen` pada log.
2. Atau jalankannya melalui X11 dan bukannya Wayland; cara ini mengekalkan penggunaan kad diskret: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Pengiraan GPU beralih kepada CPU

Log boleh melaporkan `uncaptured GPU error` atau `GPU compute device lost`. Peranti pengiraan yang dikongsi itu kemudiannya kekal dinyahdayakan sepanjang baki proses. CamCraft menyimpan sebab kegagalan pertama, merekodkannya sekali dalam log, dan menggunakan laluan CPU untuk pengiraan pemotongan bahan kerja yang seterusnya. Ia tidak mencipta semula peranti pengiraan yang gagal itu berulang kali.

Untuk bermula dengan pengiraan GPU dinyahdayakan, tetapkan `CAMCRAFT_GPU_COMPUTE=off` sebelum memulakan CamCraft. Ini tidak memilih penyesuai yang melukis tetingkap. Peralihan pengiraan kepada CPU bukan pemulihan daripada setiap kegagalan pemacu grafik: jika tetingkap tidak dapat dipaparkan, gunakan langkah penyelesaian masalah tetingkap di atas. Peralihan kepada CPU tidak memintas pengesahan dan tidak membuktikan keselamatan mesin.

## Pascapemprosesan

Semua ini muncul dalam tetingkap **Post refused**; tiada apa-apa ditulis ke dalam fail.

### `no operations to post`

**Maksud.** Dokumen tidak mempunyai operasi untuk ditulis.

**Pembetulan.** Tambah operasi, kemudian jana operasi itu dan lakukan pascaproses semula.

### `no operations to post: every operation is suppressed`

**Maksud.** Terdapat operasi, tetapi setiap satunya dimatikan, jadi program itu akan kosong.

**Pembetulan.** Aktifkan semula (un-suppress) operasi yang sepatutnya ada dalam program.

### `<operation>: no toolpath yet - generate it first`

**Maksud.** Operasi itu tidak pernah dijana, jadi tiada apa-apa untuk dipascaproses.

**Pembetulan.** Pilih operasi itu dan klik **Generate**, kemudian lakukan pascaproses semula.

### `<operation>: inputs moved since generation - regenerate before posting`

**Maksud.** Laluan mata alat operasi itu sudah lapuk. Model, bahan kerja, mata alat, ofset titik sifar bahan kerja atau tetapan operasi itu sendiri telah berubah selepas ia dijana. Halaman operasi menunjukkan keadaan yang sama sebagai `Stale`, beserta sebabnya.

**Pembetulan.** Pilih operasi itu dan klik **Generate**. Untuk mencari setiap operasi yang lapuk, cari `Stale` pada halaman operasi. Mata alat bernama sama yang dimuatkan daripada fail pustaka mata alat juga menjadikan operasi yang menggunakannya lapuk: jana semula operasi tersebut.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Maksud.** Mata alat yang digunakan untuk membina operasi itu telah dipadamkan, bukan lagi mata alat, atau tidak dapat melakukan pemotongan bagi operasi jenis ini (mesej itu menamakan apa yang diperlukan oleh operasi). Menjana semula tidak akan membantu, jadi pascaproses disekat dengan menyebut namanya.

**Pembetulan.** Buka operasi itu, pilih mata alat yang sesuai pada tab Geometry (atau tambah semula mata alat itu), dan klik **Generate** semula.

### `<operation>: tool <n> is not in the library`

**Maksud.** Nombor mata alat operasi itu tiada dalam pustaka mata alat dokumen.

**Pembetulan.** Tambah mata alat itu, atau pilih mata alat lain untuk operasi itu, kemudian jana semula.

### `post blocked - <operation>: <n> warning(s): ...`

**Maksud.** Semakan operasi itu sendiri menemui sesuatu yang tidak selamat dalam laluan mata alatnya. Pergerakan yang dibenderakan ditandai dalam ruang pandang. Baris di bawah menerangkan amaran yang biasa.

**Pembetulan.** Baca amaran itu, betulkan tetapan atau geometri yang dinamakan oleh setiap satunya, dan jana semula.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Maksud.** Simulasi keseluruhan program mendapati bahan dibuang daripada bahagian, dalam beberapa sel grid, dengan kedalaman paling teruk dan lokasinya.

**Punca.** Nilai stock-to-leave yang terlalu kecil atau negatif; mata alat yang terlalu besar untuk sesuatu bucu; bahan kerja atau model diletakkan secara salah berbanding satu sama lain; laluan mata alat operasi terdahulu yang melakukan pemotongan ke dalam permukaan kemasan.

**Pembetulan.**
1. Jalankan **Simulate** dan **Deviate** untuk melihat lokasinya.
2. Betulkan operasi yang melakukan pemotongan di situ (semak basi pemesinan, mata alat dan kedalamannya) dan jana semula operasi itu.
3. Lakukan pascaproses semula.

### `stock sim did not judge this program: ...`

**Maksud.** Simulasi bahan kerja tidak dapat menyemak program, jadi CamCraft tidak dapat mengatakan bahawa ia selamat. Apabila tiada semakan lain yang meliputi operasi itu juga, pascaproses ditolak dan tidak diluluskan tanpa dinilai.

**Pembetulan.** Baca sebab selepas tanda titik bertindih. Sebab yang lazim ialah bahan kerja tiada (lihat entri `no stock yet` di bawah) atau operasi tanpa hasil yang baharu: tetapkan bahan kerja, jana semula operasi yang dinamakan dan lakukan pascaproses semula.

### `<operation> carries no generator-time verify verdict`

**Maksud.** Laluan mata alat operasi itu telah dijana tanpa semakan keselamatan yang berjalan semasa penjanaan, jadi tiada apa-apa yang menilainya.

**Penyelesaian.** Jana semula operasi tersebut.

## Operasi menjadi lapuk selepas kemas kini

Binaan baharu boleh membaiki kecacatan dalam penjana laluan mata alat pemotong. Apabila pembaikan itu mengubah laluan mata alat pemotong, setiap laluan dalam cache yang disimpan oleh sesuatu projek sebelum pembaikan itu akan dibaca sebagai lapuk sebanyak satu kali. Jana semula operasi tersebut sebelum anda melakukan pascapemprosesan. Dengan itu, pergerakan lama yang salah tidak mungkin dipascaproses secara senyap.

## Amaran pengesahan (perlanggaran)

Amaran ini dipaparkan pada halaman operasi dan dalam port pandangan, serta menyekat pascapemprosesan.

### `shank/holder at move <n> collides with the uncut stock` (atau `... the part or an island`)

**Maksudnya.** Batang mata alat atau pemegang alat masuk ke dalam bahan pada pergerakan itu: mata alat terlalu pendek untuk kedalaman tersebut, atau pemegang alat terlalu lebar untuk ruang tersebut.

**Penyelesaian.** Gunakan mata alat yang lebih panjang atau juntaian yang lebih panjang (**Tools**, pemegang alat dan panjang mata alat tersebut), pemegang alat yang lebih langsing, atau kedalaman pemotongan (stepdown) yang lebih cetek, kemudian jana semula.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Maksudnya.** Jarak pemegang alat dengan bahagian atau bahan kerja yang belum dipotong adalah kurang daripada kelegaan yang ditetapkan untuk pemegang itu.

**Penyelesaian.** Sama seperti di atas: juntaian yang lebih panjang atau pemegang alat yang lebih kecil.

Simulasi NC bagi atur cara luaran (atur cara yang tidak dijana oleh CamCraft) turut membaca mata alat sebagaimana ia dipasang: juntaiannya, lehernya yang dilukis dan jasad pemegang alatnya, yang dinilai terhadap bahagian, bukan sebagai silinder biasa. Oleh itu, kolar pemegang alat yang melanggar bahagian dalam atur cara sedemikian dilaporkan sebagai penemuan jasad dalam simulasi, dan tidak diluluskan secara senyap.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Maksudnya.** Pergerakan pantas akan melalui bahan kerja dan bukan di atasnya. Pergerakan itu berada di bawah satah kelegaan, atau berada pada satah kelegaan dan satah itu sendiri berada di dalam bahan kerja. Dalam kes kedua, operasi itu juga membawa nota `Clearance in stock: ...` beserta ketinggian-ketinggiannya.

**Penyelesaian.** Naikkan ketinggian kelegaan pada tab Heights operasi itu ke bahagian atas bahan kerja atau lebih tinggi, kemudian jana semula. Pengilangan muka yang merendahkan bahan kerja dalam operasi terdahulu tidak membaiki satah kelegaan yang berada di dalam bahan kerja: pergerakan pertama operasi itu masih tidak boleh menyentuh bahan kerja sebagaimana keadaannya pada permulaan (lihat entri pergerakan pantas pertama di bawah).

Simulasi NC bagi atur cara yang telah dipascaproses atau atur cara luaran membuat potongan pada bahan kerja mengikut turutan atur cara dan menilai setiap pergerakan pantas terhadap bahan kerja yang ditinggalkan oleh pergerakan sebelumnya, maka pergerakan pantas ke dalam bahan kerja yang belum dipotong turut dikesan di situ. Pergerakan pantas yang tidak dapat dicapai oleh pemeriksaan dalam had peruntukannya dibaca sebagai "rapid move <n> was not judged (station budget spent)" (pergerakan pantas itu tidak dinilai kerana peruntukan stesen telah habis). Itu bukan lulus.

### `tool meets the part on rapid move <n>`

**Maksudnya.** Mata alat, batangnya atau pemegang alatnya menyentuh bahagian yang telah siap semasa pergerakan pantas. Pergerakan itu boleh berupa angkatan atau penurunan, bukan sahaja lintasan. Ini bukan mesej bahan kerja di atas: satah kelegaan mungkin betul. Diagnostik menunjukkan pergerakan pantas yang mengenai bahagian dalam kumpulannya sendiri, berasingan daripada pergerakan pantas yang mengenai bahan kerja, masing-masing dengan nombor pergerakannya. MCP `verify` melaporkan jenis `rapid_in_part`. Penemuan ini menyekat pascapemprosesan.

**Penyelesaian.** Pilih pergerakan yang dinamakan itu dalam port pandangan. Alihkan kemasukan atau gerakan penghubung menjauhi bahagian, naikkan ketinggian tarik balik atau ketinggian kelegaan, atau gunakan pemasangan mata alat yang lebih pendek atau lebih langsing. Kemudian jana semula.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Maksudnya.** Selepas pertukaran mata alat, mesin tidak mengetahui kedudukan mata alat di atas meja mesin. Mesin mula-mula naik atau turun ke ketinggian kelegaan, kemudian bergerak merentasi ke titik mula operasi pada ketinggian itu. Pergerakan itu boleh melintasi mana-mana bahagian bahan kerja atau mana-mana lekapan. (Pascapemproses Haas sebaliknya naik ke ketinggian selamat mesin apabila fail mesin menyatakannya, dan turun di titik mula operasi. Pemeriksaannya adalah sama.) Di sini ketinggian kelegaan `Z<h>` lebih rendah daripada bahagian atas bahan kerja atau lekapan (`Z<t>`), maka pergerakan itu boleh melanggarnya. Pemeriksaan ini membaca keseluruhan bahan kerja sebagaimana keadaannya pada permulaan dan setiap lekapan dalam persediaan, di mana sahaja ia berada, kerana tempat asal pergerakan mata alat itu tidak diketahui. Pada operasi yang dicondongkan (3+2), ketinggian diukur di sepanjang mata alat yang condong, dari titik asal satah condong.

**Penyelesaian.** Naikkan ketinggian kelegaan pada tab Heights operasi itu melebihi `Z<t>`, kemudian jana semula. Ini juga terpakai bagi operasi di dalam poket yang potongannya telah pun dibuat oleh operasi terdahulu: ketinggian kelegaannya masih mesti melepasi bahagian atas bahan kerja sebagaimana keadaannya pada permulaan, dan bahagian atas setiap lekapan.

Pascapemprosesan dan **Verify** membaca semula pemeriksaan ini terhadap lekapan dan bahan kerja sebagaimana keadaannya sekarang, tanpa penjanaan semula. Lekapan yang anda tambah atau naikkan selepas Generate akan dikesan semasa pascapemprosesan, dan lekapan yang anda alihkan supaya tidak menghalang pergerakan pertama tidak lagi menahannya. Jika bacaan baharu itu tidak dapat diselesaikan, atau tidak dapat menilai meja mesin, keputusan Generate terakhir dikekalkan, dan baris pascapemprosesan menyatakannya. Halaman operasi menunjukkan keputusan Generate terakhir sehingga operasi itu dijana semula.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Maksudnya.** Pemeriksaan yang sama seperti entri di atas, pada operasi yang dicondongkan (3+2). Ketinggian diukur di sepanjang mata alat yang condong. `<h>` ialah ketinggian kelegaan sebagaimana yang ditetapkan oleh operasi, dan `<t>` ialah bucu tertinggi bahan kerja atau lekapan, yang diukur dengan cara yang sama. Bucu tertinggi itu berada di sebelah yang diangkat oleh kecondongan, maka ia boleh lebih tinggi daripada bahagian atas bahan kerja ketika bahan kerja itu tegak.

**Penyelesaian.** Naikkan ketinggian kelegaan pada tab Heights operasi itu sekurang-kurangnya `<d>` mm, kemudian jana semula.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Maksudnya.** Mata alat, pemegang alat atau pergerakan pantas melanggar ragum, pengapit atau lekapan lain dalam persediaan. Pemeriksaan ini menggunakan mata alat sebagaimana ia dipasang: juntaian, leher yang dilukis dan jasad pemegang alat. Simulasi NC bagi atur cara yang telah dipascaproses menilai bentuk terpasang yang sama terhadap lekapan.

**Penyelesaian.** Alihkan atau ubah saiz lekapan pada halaman Fixtures bagi persediaan itu, atau ubah operasi supaya ia mengelak lekapan (mata alat yang lebih panjang, pendekatan yang berbeza), kemudian jana semula.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Maksudnya.** Persediaan ini mempunyai peranti memegang benda kerja, dan pemeriksaan lekapan dijalankan tanpa perumah pengumpar, kerana fail mesin tidak menyatakan saiz baginya (atau tiada mesin dipasang: baris itu kemudian menyatakan "no machine is mounted" (tiada mesin dipasang)). Mata alat, batang dan pemegang alat telah diperiksa. CamCraft tidak sekali-kali mengandaikan saiz perumah. Laporan pengesahan dan simulasi NC kedua-duanya memberikan baris ini. Ia ialah baris "not judged" (tidak dinilai), bukan lulus.

**Penyelesaian.** Nyatakan diameter dan panjang jasad pengumpar pada kepala mesin (`body_diameter` dan `body_length` dalam fail `.mch`), atau pasang mesin yang menyatakannya, kemudian sahkan semula. Sehingga itu, periksa kelegaan antara perumah pengumpar dengan peranti memegang benda kerja pada mesin.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Maksudnya.** Persediaan ini mempunyai peranti memegang benda kerja, dan fail mesin hanya menyatakan hidung pengumpar (`body_nose_only: true`). Pemeriksaan lekapan telah menilai mata alat, batang, pemegang alat dan hidung pengumpar, tetapi bukan kepala pengumpar yang lebih lebar di atas hidung itu. Fail Tormach PCNC 770 dan PCNC 1100 memberikan baris ini: Tormach menerbitkan saiz hidungnya, tetapi bukan bentuk penuh kepala itu. Ia ialah baris "not judged" (tidak dinilai), bukan lulus.

**Penyelesaian.** Periksa kelegaan antara kepala pengumpar dengan peranti memegang benda kerja yang tinggi pada mesin. Jika anda mengetahui bentuk kepala mesin anda, nyatakan satu jasad yang merangkuminya dalam salinan fail mesin anda sendiri dan buang `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Maksudnya.** Pengesah Envelope memeriksa pergerakan pemotongan lurus dengan mata alat dalam keadaan tegak bagi pengisar hujung rata atau pengisar hujung bull-nose terhadap pepejal model untuk mengesan pemotongan yang termasuk ke dalam bahagian (pergerakan lengkok atau pergerakan dengan mata alat condong ditolak secara selamat sebagai pemotongan sedemikian), tetapi ia tidak mengukur baki bahan kerja bagi pemotong tersebut. Ia mengukurnya bagi 3D Finish Waterline pada kedalaman pemotongan (Stepdown) yang dinyatakan; anda masih melihat amaran ini di situ apabila model mempunyai lebih banyak muka daripada yang disampel oleh pemeriksaan, atau muka yang menghadap ke bawah di dalam aras-aras tersebut. MCP `verify` melaporkan perkara ini sebagai jenis `rest_unjudged`.

**Penyelesaian.** Oleh sebab baki bahan kerja yang tidak diukur tidak sekali-kali dianggap sifar, amaran ini menahan pascapemprosesan. Gunakan mata alat ball-nose untuk operasi kemasan akhir Envelope, atau periksa mod operasi dan jenis mata alat sebelum pascapemprosesan.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Maksudnya.** 3D Finish Waterline dengan pengisar hujung rata atau pengisar hujung bull-nose meninggalkan bahan kerja yang tidak dapat dicapai oleh pemotong: jika diletakkan untuk menyentuh model di situ, ia akan membuat potongan ke dalam muka bersebelahan. Punca yang biasa ialah bucu dalam yang jejarinya lebih kecil daripada jejari mata alat. Nombor itu ialah baki bahan kerja yang paling teruk, yang diukur daripada potongan operasi ini. MCP `verify` melaporkan perkara ini sebagai jenis `rest_unformed`.

**Penyelesaian.** Amaran ini menahan pascapemprosesan, walaupun operasi kemudian akan memotong bucu tersebut. Gunakan mata alat yang jejarinya tidak lebih besar daripada jejari bucu itu.

## Had mesin

### `machine <name>: <n> limit problem(s): ...`

**Maksudnya.** Atur cara meminta lebih daripada kemampuan yang dinyatakan oleh mesin yang dipasang. Setiap masalah dinamakan. Dua yang akan kerap anda lihat:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (atau `below`): kelajuan pengumpar berada di luar julat mesin.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: satu pergerakan melepasi hujung sesuatu paksi.

**Punca.** Atur cara itu benar-benar berada di luar julat mesin, atau nombor dalam fail mesin itu salah.

**Pembetulan.**
1. Untuk rpm, ubah kelajuan pengumpar operasi itu (atau kelajuan pengumpar mata alat).
2. Untuk lejang, alihkan ofset titik sifar bahan kerja atau bahagian supaya pergerakan itu kekal di dalam lejang, atau pilih mesin lain.
3. Jika nombor dalam fail mesin itu salah, betulkannya dalam editor mesin dengan merujuk manual mesin.

## Bahan kerja, persediaan dan lekapan

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Maksud.** Operasi memerlukan bahan kerja (stock) sebagai asas pengiraan, tetapi persediaan tidak mempunyainya.

**Penyelesaian.** Pergi ke Setup > Stock dan takrifkan bahan kerja (lihat [Persediaan](@/guide/set-up/setups.md)), kemudian jana semula. Dialog ragum menyatakan perkara yang sama dengan perkataan lain: ragum mencengkam bahan kerja, bukan model yang diimport.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Maksud.** Ragum dan bahan kerja bertindih, jadi ragum tidak dapat diletakkan.

**Penyelesaian.** Alihkan ragum supaya tidak terkena bahan kerja (atau betulkan saiz atau kedudukan bahan kerja pada halaman Stock) dan letakkan ragum itu semula.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Maksud.** Operasi 2D Pocket, 2D Adaptive atau 2D Offset bersumberkan bahan kerja di sekeliling bahan bahagian yang dikekalkan tidak dapat meletakkan pemotong di mana-mana dalam jalur bahan kerja setelah kawalan kawasan dan basi pemesinan (stock to leave) diambil kira. Pada jalur bahan kerja dan bahagian yang berbentuk segi empat tepat, mesej itu menyertakan `(minimum side width <w>)`; jalur yang melengkung, cekung atau berbilang pulau tidak menyertakan lebar tersebut. Semua panjang adalah dalam unit dokumen.

**Penyelesaian.** Gunakan mata alat yang lebih kecil, tambahkan margin bahan kerja pada Setup > Stock, kurangkan basi pemesinan, atau sebaliknya lakukan pemotongan di bahagian luar bahagian itu dengan **2D Contour**.

## Alat

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Maksud.** Mata alat mesin larik tidak mempunyai orientasi sisipan, jadi CamCraft tidak dapat menentukan bucu yang manakah disentuhkan semasa penetapan ofset (touch-off).

**Penyelesaian.** Buka mata alat itu dalam editor mata alat dan tetapkan orientasi mesin lariknya kepada nombor 1 hingga 9 yang sepadan dengan sisipan.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Maksud.** Pemegang alat yang anda lukis, import atau pilih daripada pustaka tidak diterima. Sebabnya dinyatakan selepas itu. Bagi pemegang alat daripada pustaka, sebabnya boleh jadi `a Ø<d> mm shank does not fit - the holder takes <sizes>` atau `there is no holder '<name>' in the holder library`; bagi jasad mata alat, `the tool body reaches into the flutes`.

**Penyelesaian.** Pilih pemegang alat yang boleh menerima batang mata alat itu, atau betulkan profil supaya ia bermula di hujung batang, dan gunakannya semula. Mata alat itu mengekalkan silinder pemegang alatnya sehingga sesuatu profil diterima.

## Atur cara tidak ditulis

### `cannot write <path>: <reason>`

**Maksud.** Atur cara NC tidak dapat disimpan di tempat yang anda pilih. Tiada apa-apa yang dipascaproses.

**Punca.** Folder itu tidak wujud atau hanya boleh dibaca, fail itu sedang dibuka dalam program lain, atau cakera sudah penuh.

**Penyelesaian.** Tutup fail itu di tempat ia sedang dibuka, pilih folder yang anda boleh tulis ke dalamnya, dan lakukan pascapemprosesan semula.

### `<operation>: no post resolved for its setup`

**Maksud.** Persediaan bagi operasi itu tidak mempunyai pascapemproses.

**Penyelesaian.** Buka halaman Post bagi persediaan itu dan pilih pascapemproses terbina dalam, atau muatkan skrip pascapemproses `.cps` dengan **Load post (.cps)**.

## Mengimport model

### `file is empty`

**Maksud.** Fail yang anda pilih tidak mempunyai kandungan.

**Penyelesaian.** Eksport semula model daripada program CAD anda dan import fail baharu itu.

### `corrupt STL: <reason>` (juga `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Maksud.** Fail itu tidak dapat dibaca dalam format yang ditunjukkan oleh sambungan failnya. Sebab selepas tanda titik bertindih menyatakan di mana berlakunya masalah. Tiada apa-apa yang diimport.

**Punca.** Fail yang tidak lengkap kerana penyalinan atau muat turun yang gagal; fail yang dinamakan semula dengan sambungan lain; eksport yang menulis sesuatu selain model.

**Penyelesaian.** Eksport semula daripada program CAD, dan pastikan fail itu boleh dibuka di situ.

### `STEP model not meshed: <reason>`

**Maksud.** Fail STEP telah dibaca, tetapi CamCraft tidak dapat menghasilkan jejaring bagi satu jasad yang kekal dalam toleransi import. Sebab itu menamakan jasad tersebut dan perkara yang menghentikan penjejaringan. Tiada apa-apa yang diimport: jejaring yang terkeluar daripada toleransinya tidak sekali-kali digunakan untuk laluan mata alat.

**Punca.** Lazimnya ia had penjana jejaring, bukan kerosakan pada fail. Contohnya, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` menyatakan bahawa penjana jejaring berhenti memperhalus muka 0 semasa segi tiganya masih tersasar 0.27 mm daripada permukaan, sedangkan import memerlukan 0.005 mm. Sebab-sebab lain menamakan jasad yang terlalu besar bagi toleransi, atau jejaring yang tidak tertutup.

**Penyelesaian.** Bagi muka atau tepi yang telah `capped`, eksport semula permukaan atau lengkung itu dalam bentuk yang lebih ringkas (contohnya sebagai B-spline darjah 3), atau import STL bagi bahagian itu. Bagi sebab-sebab lain, eksport semula model, atau import STL.

### Pembahagian lengkung STEP ditolak

**Maksud.** Sesuatu tepi atau lengkung sapuan tidak selanjar, menghasilkan titik yang koordinatnya bukan nombor terhingga (non-finite), atau melebihi bajet penilaian yang terhad. Mesej itu menamakan tepi dan cengkerang (shell), atau muka sapuan. CamCraft menghentikan import tersebut dan tidak menghabiskan masa tanpa had untuk membahagikannya.

**Penyelesaian.** Baiki atau eksport semula geometri sumber. Simpulan B-spline yang bercantum boleh jadi sah; lompatan yang sebenar tidak boleh dijadikan selamat dengan toleransi yang kasar.

Cengkerang (shell) yang menyenaraikan muka yang sama lebih daripada sekali akan ditolak semasa cengkerang itu dibaca, sebelum mana-mana muka dijejaringkan. Mesej itu menamakan muka tersebut, contohnya "face #53 is used twice" (muka itu digunakan dua kali). Betulkan model sumber; jangan longgarkan toleransi untuk melepasinya.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Maksud.** Ini satu nota, bukan penolakan. Sebuah model permukaan (helaian, bukan pepejal tertutup) mempunyai dua muka yang tepi terbukanya berjalan sebelah-menyebelah tetapi tidak bercantum: satu retakan di dalam helaian. Nota itu menamakan setiap pasangan muka sekali sahaja (lapan yang pertama, kemudian "and N more" (dan N lagi)) serta jurang yang paling lebar. Helaian itu diimport seperti biasa. Helaian yang sangat besar pula mendapat "the free edges of the sheet were not checked for gaps between its faces" (tepi bebas helaian tidak diperiksa untuk jurang antara muka-mukanya).

**Penyelesaian.** Jika retakan itu penting bagi laluan mata alat, jahit atau cantumkan muka-muka tersebut dalam program CAD dan import fail itu semula.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Maksud.** Sebuah pepejal tidak dapat dijejaringkan secara tertutup, dan CamCraft tidak dapat menamakan muka-muka yang kekal terbuka. Ia menolak import tersebut dan tidak memberikan model dengan lubang yang tidak ditunjukkan oleh mana-mana mesej.

**Penyelesaian.** Baiki atau eksport semula pepejal itu dalam program CAD.

### Import STEP ditolak kerana bucu (vertex) yang terkeluar daripada tepinya

**Maksud.** Selepas pemulihan, pepejal itu masih mempunyai jurang titik hujung yang lebih besar daripada had import. Had itu ialah 0.001 mm apabila fail tidak menyatakan toleransi; fail yang menyatakannya akan mendapat toleransi tersebut, dalam julat 0.001 hingga 0.01 mm. Penolakan itu menyatakan had yang digunakannya, memberikan jurang serta koordinat bucu (vertex) dengan jurang terburuk dalam milimeter, contohnya `vertex (40.000000, 40.000000, 60.500000) mm`, supaya anda dapat mencarinya dalam program CAD.

**Penyelesaian.** Baiki atau eksport semula model pada bucu (vertex) tersebut.

Sesetengah fail kini dibaca dengan kurang masalah berbanding sebelum ini. Sebuah pepejal tidak lagi ditolak apabila kernel menamatkan lengkung yang dibina pada sesuatu muka sedikit sebelum tepinya akibat pembundaran (tepi elips Fusion pada jejari selekoh). Fail yang tepi melengkungnya terletak di luar permukaannya dan yang menyatakan toleransi boleh dijejaringkan sekali lagi pada toleransi yang lebih kasar daripada yang diminta, setakat yang dibenarkan oleh jurang tepinya. Model tersebut mempunyai ketepatan yang berkurang, dan semakan memperlakukannya sedemikian; fail yang tidak dapat dijejaringkan walaupun dengan cara itu akan ditolak, dan mesejnya menamakan toleransi yang diminta. Membatalkan pembacaan STEP kini juga berhenti di tengah-tengah pembinaan lengkung bagi muka yang mempunyai banyak tepi.

### model '<model>' telah `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Maksud.** Model telah dimuatkan untuk pemeriksaan, tetapi sebuah cengkerang (shell) STEP tertutup mempunyai dinding yang hilang selepas penjejaringan. Halaman model dan status import menamakan lubang tersebut. Setiap operasi pada model itu ditolak semasa pascapemprosesan kerana tiada semakan pemotongan yang termasuk ke dalam bahagian (gouge) terhadapnya boleh dipercayai.

**Penyelesaian.** Eksport semula model atau import STL yang elok. Bajet faset yang lebih tinggi menangani permukaan yang kasar, bukan dinding yang hilang ini. Pengimportan jasad mata alat dan lekapan masih menolak cengkerang sedemikian dan tidak memuatkannya dalam keadaan tidak lengkap.

### `unsupported file type: <ext>`

**Maksud.** CamCraft membaca fail STEP, STL dan OBJ; sambungan fail ini bukan salah satu daripadanya.

**Penyelesaian.** Eksport model sebagai STEP (paling baik, ia mengekalkan permukaan yang tepat), STL atau OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Maksud.** Fail IGES (`.iges`, `.igs`) dan fail CAD asli (contohnya `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) ditolak dengan disebut namanya: CamCraft tidak mempunyai pembaca untuk fail-fail itu. Aplikasi desktop mempunyai baris **cadmpeg program** dalam **Settings > Tools and import** untuk penukar daripada fail asli kepada STEP, tetapi belum ada format asli yang ditukar melaluinya. Dalam binaan pelayar web, fail yang sama ditolak sebelum import bermula.

**Penyelesaian.** Eksport semula model daripada program CAD anda sebagai STEP.

### `model exceeds the import limit`

**Maksud.** Model itu mempunyai lebih banyak faset daripada yang boleh ditampung oleh sesuatu import.

**Penyelesaian.** Eksport jejaring yang lebih kasar, atau fail STEP (ia ditesselasikan mengikut bajet semasa import).

### `imported mesh contains non-finite coordinates`

**Maksud.** Fail itu mengandungi koordinat yang bukan nombor, jadi model itu tidak boleh dipercayai.

**Penyelesaian.** Baiki atau eksport semula model itu dalam program CAD.

### `the STEP file states no length unit`

**Maksud.** Fail STEP itu tidak mempunyai unit panjang dalam konteks unitnya. CamCraft tidak membaca model dalam unit yang diteka, kerana tekaan yang salah menjadikan bahagian itu 25.4 kali terlalu besar atau terlalu kecil.

**Penyelesaian.** Dalam aplikasi desktop, pilih unit dalam soalan **Length unit** yang dipaparkan oleh import. Skrip atau klien MCP mengimport fail itu semula dengan `units` ditetapkan kepada `"mm"` atau `"in"`. Bagi pemegang mata alat atau lekapan, eksport semula fail itu dengan unitnya dinyatakan. CamCraft tidak menyimpan jawapan tersebut: import fail itu yang seterusnya, termasuk import yang menyusuli perubahan pada fail terpaut, akan bertanya semula.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Maksud.** Sebuah fail STEP mengisytiharkan lebih daripada satu unit panjang dan unit-unit itu tidak sepadan. CamCraft menolaknya dan tidak meneka skala bahagian anda.

**Penyelesaian.** Eksport semula fail STEP dengan satu unit panjang sahaja. Fail dalam inci yang tiba 25.4 kali terlalu kecil atau terlalu besar telah dieksport tanpa unit yang dinyatakan: semak saiz pada halaman model dan eksport semula dalam milimeter.

### Jejaring pemesinan ditolak atau dicuba semula

Jejaring pemesinan ialah permukaan yang dibaca oleh pemeriksaan pemotongan yang termasuk ke dalam bahagian. Jika sisihannya yang diukur daripada model melebihi toleransi yang diminta, CamCraft mencubanya semula sekali pada separuh perentas, dengan mengekalkan setiap pemeriksaan penerimaan, dan merekodkan perentas yang lebih halus itu dalam laporan jejaring. Sisihan pada muka splin dan muka kisaran (revolved) diukur dengan unjuran ortogon, dan batasnya meliputi permukaan di antara titik sampel, bukan hanya titik sampel. Jejaring yang batasnya masih melebihi toleransi ditolak, dan mesej menyebut namanya. Eksport semula model dengan muka yang lebih ringkas, atau terima toleransi yang lebih longgar hanya jika bahagian itu membenarkannya.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Maksudnya.** Model STEP telah ditesel dengan lebih kasar daripada had biasa supaya kekal dalam belanjawan faset, dan halaman model menyatakannya.

**Penyelesaian.** Jika anda memerlukan pemeriksaan yang lebih ketat, naikkan **STEP facet budget** pada halaman model dan import semula. Jika sesuatu muka mencapai had penilaian penghalusan, atau muka melengkung tidak dapat diukur, belanjawan yang lebih besar tidak membantu: eksport model sekali lagi, atau import fail STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Maksudnya.** Pemeriksaan keselamatan operasi itu memerlukan model yang lebih halus daripada model yang diimport, jadi pascapemprosesan disekat dan bukannya diluluskan tanpa dinilai. Satu bentuk yang berkaitan berakhir dengan `imported too coarsely to verify; re-import with a larger STEP facet budget`. Dua bentuk lain menamakan puncanya: `imported too coarsely to verify because a face hit the refinement evaluation cap` dan `imported too coarsely to verify because a curved face could not be measured`. Punca itu disimpan bersama model melalui suntingan, buat asal dan fail projek.

**Penyelesaian.** Lakukan apa yang dinyatakan oleh mesej. Bagi bentuk umum, import semula model dengan **STEP facet budget** yang lebih besar, kemudian jana semula. Bagi had penilaian atau muka melengkung yang tidak diukur, belanjawan yang lebih besar tidak membantu: eksport model sekali lagi daripada program CAD anda, atau import fail STL, kemudian jana semula.

## Melarik

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Maksudnya.** Operasi melarik telah diberi mata alat yang bukan sisipan untuk melarik. Susunan kata yang sama bermula bagi Profile Rough (larikan kasar profil), Profile Finish (kemasan profil), Chamfering, Taper Turning (melarik tirus) dan Multi-Pass Turning.

**Penyelesaian.** Pilih sisipan untuk melarik pada tab Geometry bagi operasi itu.

### `the part's axis of revolution is not the lathe spindle: ...`

**Maksudnya.** Bahagian itu condong, atau terletak tersasar daripada garis tengah pengumpar, jadi jika dilarik seperti yang dipascaproses, ia akan menghasilkan potongan tirus atau eksentrik. Mesej itu memberikan kecondongan dan ofsetnya.

**Penyelesaian.** Jajarkan paksi bahagian dengan Z dunia dan alihkan ofset titik sifar bahan kerja ke pengumpar, seperti yang dinyatakan oleh mesej, kemudian jana semula.

### `a Plasma Profile operation cannot be posted through a lathe post` (juga Probe)

**Maksudnya.** Pascapemproses mesin larik memutarkan bahan kerja pada kelajuan mata alat; operasi yang bukan kerja larik akan ditulis dengan salah. Mesej yang bermula dengan `a <kind> operation would be posted on the work spindle` ialah penolakan yang sama bagi operasi pengisaran.

**Penyelesaian.** Pascaproses operasi itu melalui pascapemproses untuk mesinnya sendiri, lakukan pemotongan sebagai kerja alat bermotor paksi C jika mesin mempunyainya, atau nyahaktifkan operasi itu.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Maksudnya.** Mata alat bagi operasi itu bukan obor pemotong.

**Penyelesaian.** Pilih mata alat jenis obor; diameternya ialah lebar potongan (kerf).

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Maksudnya.** Operasi plasma itu tidak mempunyai laluan mata alat pemotong, jadi pemeriksaan urutan pemotongan dan kerf tidak mempunyai apa-apa untuk dinilai.

**Penyelesaian.** Pilih operasi itu, klik **Generate**, kemudian pascaproses semula.

### `the 3D stock sim does not run for plasma`

**Maksudnya.** Ini bukan kegagalan: laporan itu menyatakan bahawa obor dinilai oleh peraturan plasma (urutan pemotongan, persilangan kerf dan seumpamanya) dan bukan oleh simulasi bahan kerja 3D.

**Penyelesaian.** Tiada; jika peraturan plasma menolak atur cara itu, pascapemproses akan menamakan masalahnya.

## Laporkan masalah atau minta ciri

Buka **Report an issue** pada jalur status, di sebelah **Debug info**. Masukkan tajuk yang pendek, kemudian pilih **Report a bug** atau **Request a feature**. CamCraft membuka isu GitHub yang telah diisi awal dalam pelayar anda. Tajuk, maklumat diagnostik dan label pepijat atau penambahbaikan sudah diisi. Tambahkan apa yang berlaku dan langkah-langkah untuk menghasilkannya semula, kemudian hantar isu itu di GitHub. Membuka pelayar tidak menghantarnya untuk anda.

Butang yang sama meminta tangkapan skrin seluruh tetingkap aplikasi dan menyalinnya ke papan klip. Tampal imej itu ke dalam huraian isu GitHub. Baris status mengesahkan salinan itu atau melaporkan bahawa tiada tangkapan skrin diterima. Semak isu yang masih terbuka terlebih dahulu untuk mengelakkan pendua. Jika CamCraft tidak dapat membaca kembali gambar tetingkap, baris status menyatakannya dan tidak kekal pada keadaan menyalin. Laporan teks yang lengkap disimpan.

## Tetapan sambungan AI Chat

Buka **AI Chat** daripada **View > Panels**. Pilih **Provider** dan **Model**. Binaan desktop menyokong Anthropic, OpenAI (model ChatGPT), Gemini dan Ollama. Semua pratetap panel setempat menggunakan Ollama. Panel itu tidak mempunyai medan titik akhir. Untuk persekitaran masa jalan lain dan ejen luaran, lihat [panduan AI](../../automate/ai/). Kunci awan diambil daripada `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` atau `GEMINI_API_KEY` terlebih dahulu, kemudian daripada rantai kunci OS. Gunakan **Set API key...** dalam panel untuk menyimpan kunci dalam rantai kunci OS; kunci tidak disimpan dalam projek atau keutamaan.

**Offline only** (dalam **Settings > AI**) diingati antara satu larian dengan larian yang lain dan hanya membenarkan titik akhir gelung balik (loopback) pada komputer ini. Matikannya untuk menggunakan penyedia awan. Titik akhir HTTP biasa yang bukan setempat ditolak. Ini petunjuk ringkas tentang sambungan; lihat [panduan AI](../../automate/ai/) untuk langkah persediaan penuh.

## Belum diliputi

Penolakan EDM dawai dan sinker EDM belum ada di halaman ini. Jika anda menemui mesej yang tidak ada di sini, [laporkannya](https://github.com/NeoTech/Camcraft/issues) bersama teksnya dan, jika boleh, fail projek.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

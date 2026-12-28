+++
title = "Operasi pengisaran 2D"
description = "Satu seksyen bagi setiap jenis pengisaran 2D dan jenis lubang: kegunaannya, tetapan utama dan nilai lalainya, apa yang dipilihnya, dan penolakan yang paling mungkin anda temui."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan bagi jenis dalam kumpulan **Milling 2D** dan **Drilling** pada reben [operasi](@/guide/operations/_index.md) (lihat [Pengukuran dengan kuar](@/guide/operations/operations-probing.md) untuk Probe). Untuk tab itu sendiri dan apa yang dipilih oleh klik, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min). Nilai lalai di bawah ialah nilai permulaan bagi operasi yang baru dicipta: kadar suapan 1200, kadar suapan terjun 300, pengisaran potong daki dihidupkan, ketinggian kelegaan 25 di atas permukaan atas bahan kerja, atas pada bahagian atas model, bawah pada bahagian bawah model, kedalaman pemotongan (stepdown) 5, jarak sisi antara laluan bersebelahan (stepover) 3 dan, bagi jenis yang mempunyainya, satah tarik balik 10 di atas permukaan atas bahan kerja. Operasi yang jenisnya ditukar mengekalkan nombor yang sudah dimilikinya. Pocket, 2D Adaptive dan 2D Offset menetapkan saiz heliks kemasukannya kepada 0.4 x jejari mata alat apabila dicipta dengan mata alat.

Setiap jenis memeriksa mata alatnya. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular dan Bore memotong dengan pengisar hujung rata atau pengisar hujung bull-nose (bucu berjejari); Slot dengan **Floor radius** (alur berdasar bulat) memotong dengan pengisar hujung bebola; Trace dan Engrave menerima sebarang mata alat mengisar atau mata alat tirus; V-Carve hanya menerima pemotong kisar serong (V-bit); Slot Undercut hanya menerima pemotong T-slot, keyseat, ekor merpati atau lollipop. Mata alat yang salah ditolak dengan mesej yang menyebut namanya ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), dan dokumen yang tiada mata alat yang sesuai diberitahu supaya menambah satu ke pustaka data mata alat.

Gunakan Ctrl+klik untuk membina pemilihan ciri daripada beberapa tepi. CamCraft menerima tepi pertama walaupun tepi itu sahaja tidak dapat menentukan suatu kawasan; **Generate** memeriksa pemilihan yang lengkap. Baris Boundary yang sedia memilih menerima muka dan tepi tanpa mengira mod pilih pada bar alat. Sempadan terbukanya boleh memegang rantaian berasingan yang mengekalkan kawasan di antaranya. Rantaian yang bersilang, bersentuhan atau kabur ditolak; Contour masih mengikut satu rantaian sempadan terbuka. Sempadan Include dan Exclude mesti kekal tertutup. Sempadan Include atau Exclude juga boleh berupa rantaian tertutup atau keseluruhan lapisan lakaran DXF yang telah diletakkan. Rantaian terbuka di situ ditolak dengan mesej yang menyebut namanya ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Sempadan mengehadkan laluan alat atau ditolak. Pada operasi pembersihan seperti 2D Pocket, Include yang terletak sepenuhnya di dalam kawasan yang sudah dimesin "adds no area, so it limits nothing" (tidak menambah kawasan, jadi tidak mengehadkan apa-apa) dan ditolak dengan mesej yang menyebut namanya apabila anda menjana: untuk mengekalkan pemotongan di dalam gelung itu, tetapkannya sebagai **Boundary**. Sempadan yang dilihat tepat dari sisi di sepanjang paksi mata alat operasi tidak mengurung sebarang kawasan di situ, dan ia ditolak apabila anda menetapkannya. Laluan mata alat pemotong yang disimpan sebelum peraturan ini memaparkan **Stale** sekali dan dijana semula.

Pada **Geometry > Boundary > Tool**, **Inside boundary offset** menggerakkan tepi atau gelung muka yang dipilih sebelum pengurungan mata alat: nilai positif membesarkan kawasan ke luar dan nilai negatif mengecilkannya. **Outside boundary offset** hanya menggerakkan had di sisi bahan kerja bagi sempadan terbuka; tepi yang dipilih kekal di tempatnya. Contohnya, Outside boundary offset -2 mm menarik laluan tanpa memotong (di ruang kosong) sebanyak 2 mm ke dalam tanpa menggerakkan tepi di sisi bahagian. Kawasan tertutup tidak mempunyai sisi luar, jadi tetapan itu tidak memberi kesan di situ. Sempadan yang bersilang atau kabur masih ditolak; betulkan pilihan dan bukannya menambah ofset.

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

<a id="dxf-profiles"></a>

## Profil DXF

Profil DXF tergolong pada bahan kerja sesuatu persediaan; ia bukan model pepejal. Lihat [Meletakkan profil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Operasi 2D boleh menamakan profil itu sebagai sumbernya. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive dan 2D Offset menjana daripada rantaian atau lapisan yang dipilih.** Jenis 2D lain, termasuk Face, menolak dengan mesej yang menyebut namanya dan tidak meninggalkan laluan mata alat pemotong. 2D Contour, 2D Chamfer, Trace dan Engrave juga menjana daripada keseluruhan profil. Chamfer memerlukan rantaian lukisan yang tertutup: lukisan terbuka tidak memberikan sisi bahan. Untuk membuat serong pada tepi terbuka bahagian, pilih tepi itu pada model; tepi model yang terbuka mengambil sisinya daripada dinding di bawahnya. Contour, Trace dan Engrave juga menyokong rantaian terbuka dengan sekatan masing-masing. Keseluruhan profil ditolak sebagai sumber bagi 2D Pocket, Adaptive dan Offset. Sebaliknya, pilih rantaian tertutup yang dikehendaki atau satu lapisan. Slot dan Trochoidal slot memerlukan satu garis bentuk alur atau garis tengah yang dipilih, bukan keseluruhan profil. Satu operasi memotong satu rantaian: buat satu operasi bagi setiap alur dalam sesuatu lapisan. Garis tengah boleh lurus atau melengkung (garisan dan lengkok tangen, lihat Slot di bawah). Rantaian tertutup sentiasa dibaca sebagai garis bentuk alur, bukan sebagai garis tengah. Wire Contour, di luar kumpulan pengisaran, menyokong satu rantaian tertutup yang dipilih, tertakluk kepada pemeriksaan dawai dan bahan kerjanya. Profil tidak mempunyai bahagian atas atau bawah model: gunakan rujukan ketinggian bahan kerja atau ketinggian tetap. Operasi 3+2 condong pada profil ditolak.

Bagi [2D Chamfer](#2d-chamfer), rantaian yang dilukis tidak memberikan kebenaran untuk menyerongkan bahagian yang perlu dikekalkan. Pemeriksaan pertindihan bagi seluruh pemilihan menggunakan kawasan yang disampel, dengan elaun lengkung dan grid yang diterangkan di bawah. Ia bukan ujian persilangan yang tepat bagi lengkung asal. Rantaian yang sama tepat dan rantaian bersarang yang berkongsi sempadan juga ditolak. Pemeriksaan ini dikenakan sebelum penjanaan pada setiap ofset hujung mata alat dan sisi bahan, termasuk Auto. Kawasan sampel yang berasingan, bersarang sepenuhnya, bersentuhan tepi dan bersentuhan titik masih layak, tertakluk kepada pemeriksaan sisi, mata alat dan kelegaan ofset di bawah. Lengkung yang bersarang secara analitik tetapi lebih rapat daripada ralat pensampelannya boleh mempunyai sempadan sampel yang bersilang lalu ditolak. Alias grid yang sangat kecil juga boleh mengubah sentuhan sebenar menjadi penolakan kerana sempadan bertindih tepat; ini bukan jaminan bahawa setiap sentuhan sebenar atau lengkung bersarang akan dijana.

## Floor stock

Pada **Heights** dalam **Face**, **2D Contour** atau **2D Pocket**, tetapkan **Floor stock** untuk melaraskan aras pemotongan terakhir. Nilai positif meninggalkan bahan di atas **Bottom Z** atau **Cut Z**. Nilai negatif memotong di bawah ketinggian itu jika pemeriksaan bahagian, bahan kerja dan lekapan membenarkannya. Sifar mengekalkan aras pemotongan yang biasa. **Stock to leave** masih menetapkan basi pemesinan jejarian pada dinding. CamCraft menolak aras terakhir yang berada pada atau di atas **Top Z** operasi itu. Bagi basi pemesinan **Face** yang bukan sifar, hidupkan **Stage down to Cut Z** dan tetapkan **Top Z** serta **Stepdown**. **Top Z** memberikan CamCraft had yang jelas untuk pemotongan terakhir. Bagi **Face** satu satah tanpa **Top Z**, biarkan **Floor stock** pada sifar.

Projek lama dan resipi pemotongan yang tidak menyimpan **Floor stock** dimuatkan dengan nilai sifar. Pustaka yang mengandungi sebarang basi pemesinan bukan sifar menggunakan resipi pemotongan versi 2. CamCraft yang lebih lama menolak keseluruhan pustaka selagi mana-mana resipi di dalamnya mempunyai basi pemesinan bukan sifar. Pustaka yang hanya mempunyai basi pemesinan sifar menggunakan versi 1.

## Face (mengisar muka)

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Pandangan atas laluan mengisar muka yang selari merentasi bahagian atas bahan kerja.](../../../operation-paths.svg#Face)

**Untuk:** membuang bahan kerja di atas bahagian, biasanya operasi pertama. Face yang baharu memotong dari permukaan atas bahan kerja turun hingga ke permukaan atas bahagian, secara berperingkat. Titik mula dan titik keluar ialah **Automatic**. Dalam kumpulan **Geometry** yang terbuka, **Pick start** atau **Pick exit** dan satu klik pada bahagian atau bahan kerja menulis titik tersebut; penjana mengancingkannya pada bucu muka itu. **Type X Y** bermula dari bucu automatik. Pilih operasi ini berbanding poket apabila kawasan yang hendak dibersihkan ialah seluruh bahagian atas bahan kerja, bukan suatu kawasan di dalam bahagian.

**Pilihan:** tidak diperlukan. Secara lalai, operasi ini mengisar muka seluruh garis bentuk bahan kerja; pilihan mengehadkannya kepada kawasan yang lebih kecil.

Apabila anda memilih muka, petunjuk ketinggian dalam port pandangan menunjukkan baris **Picked face** di bawah **Cut**: ketinggian muka itu dan bahan kerja di atasnya. Baris itu tidak mengubah sebarang ketinggian. Jika pilihan itu tidak memberikan satah, baris itu menyatakan sebabnya dan apa yang perlu dipilih sebagai ganti. Contohnya, "open body" (jasad terbuka) mempunyai lubang pada jejaringnya: baiki jejaring itu, atau pilih muka pada jasad tertutup. Dalam pandangan yang sempit, maklumat itu dipaparkan dalam dua baris teks, atau hanya ketinggian atau puncanya ditunjukkan.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Cut Z | bahagian atas model + 0 (bahagian atas bahan kerja + 0 apabila tiada bahagian dimuatkan) |
| Ketinggian | Stage down to Cut Z (Top Z, Stepdown) | hidup: Top Z kosong (dari bahagian atas bahan kerja), kedalaman pemotongan (Stepdown) 0.5 mm |
| Ketinggian | Floor stock | 0 |
| Laluan | Stepover (jarak Y) | 3 |
| Laluan | Lubang | Lift over (atau Cut across air, lift over islands; Cut straight through) |
| Laluan | Laluan bermula di | Auto, tidak digunakan: baris bergerak dari tepi ke tepi, jadi tiada urutan dalam atau luar |

Pada **Passes**, hidupkan **Arc turns at row ends** untuk membulatkan pusingan antara baris mengisar muka. Dengan **Arc radius = half the row spacing**, pusingan itu ialah separuh bulatan jika muat. Untuk menetapkan **Arc radius** yang lebih kecil, kosongkan kotak semak itu. Jika ada ruang, CamCraft menyambungkan dua lengkok suku bulatan dengan gerakan lurus di luar kawasan mengisar muka.

**Do not touch** terdapat pada **Geometry > Boundary > Boundaries**. Pilih **Pick protected**, pilih muka model atau rantaian tepi, kemudian pilih **Done** dan **Apply**. **Clearance** menambah ruang di sekeliling keseluruhan pemasangan mata alat (bahagian pemotong beralur (flutes), batang dan pemegang alat). Baris mengisar muka berhenti sebelum sampai ke item yang dilindungi apabila setiap aras mengekalkan ruang yang selamat; bahan di situ kekal tidak dikisar. Apabila item yang dilindungi menghalang satu atau lebih aras mengisar muka yang lebih rendah sehingga muka itu akan berhenti di atas **Cut Z**, CamCraft menolak operasi itu dengan mesej yang menyebut namanya (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) dan bukannya berhenti awal dengan nota sahaja. Apabila tiada aras yang mempunyai ruang selamat untuk mengisar muka, CamCraft menolak dengan `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Item yang dilindungi kekal diserlahkan semasa operasi itu dipilih.

**Jarak sisi antara laluan (stepover) yang paling lebar.** Operasi muka (Face) menolak jarak sisi antara laluan yang lebih lebar daripada lebar yang dibersihkan oleh mata alatnya dalam satu baris: jika tidak, satu rusuk akan tertinggal berdiri di antara dua baris. Pengisar hujung membersihkan selebar diameternya. Pengisar hujung bucu berjejari (bull-nose) membersihkan selebar bahagian ratanya, iaitu diameter tolak dua jejari selekoh: bull-nose 10 mm dengan jejari selekoh 1 mm mengambil paling banyak 8 mm. Mata alat mengisar muka boleh indeks membersihkan selebar diameter pemotongannya di hujung (DC) tolak dua jejari muncung mata alat, bukan diameter yang lebih lebar di bahagian atas potongannya: mata alat mengisar 45 darjah dengan DC 50 dan jejari muncung 0.8 mm mengambil paling banyak 48.4 mm. Operasi Face baharu bermula pada 3 mm untuk setiap mata alat, jadi tetapkan jarak sisi antara laluan yang lebih kecil untuk pengisar hujung 2 mm. Operasi muka yang hanya mengambil satu baris tidak membaca jarak sisi antara laluan.

**Apa yang tidak dicapai oleh bahagian rata.** Bull-nose atau mata pengisar dengan sudut lead meninggalkan bahan di atas Cut Z di tempat yang tidak dicapai oleh bahagian ratanya: di sepanjang dinding, di sepanjang tepi muka yang lebih lebar daripada bahagian rata dan hanya mengambil satu baris, dan di sebelah lubang yang direntasi tanpa mengangkat mata alat. Operasi itu kemudian dibaca sebagai tidak lengkap, dan notanya memberikan saiznya: lebar jalur, tinggi dan lebar rabung bucu, atau luas kawasan di sebelah lubang. Pengisar hujung rata tidak meninggalkan rabung sedemikian.

**Penolakan biasa:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (jarak sisi antara laluan meninggalkan jalur yang tidak dapat dicapai oleh mata alat); "staged facing needs a positive stepdown" (mengisar muka secara berperingkat memerlukan kedalaman pemotongan yang positif); "Top Z (first cut level) is below Cut Z" (Top Z, iaitu aras pemotongan pertama, berada di bawah Cut Z); "clearance plane not above the first cut level" (satah kelegaan tidak berada di atas aras pemotongan pertama); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (tidak dapat mengisar muka hingga ke Cut Z sambil mengelakkan item 'Do not touch' yang dilindungi).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Pandangan atas satu profil ofset yang diikuti mengelilingi dinding.](../../../operation-paths.svg#Contour)

**Kegunaan:** satu dinding, di dalam atau di luar, yang diikuti pada satu set aras: profil, bonggol dan lubang gerek. Pilih operasi ini berbanding poket apabila hanya dinding yang perlu dipotong.

**Pilihan:** muka atau rantaian tepi tertutup untuk dinding; rantaian terbuka boleh ditambah sebagai sempadan terbuka.

**Halaman Contour.** 2D Contour mempunyai halaman satu lajur, bukan tab. Jalur status di bahagian atas memberikan satu perkataan keadaan: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** atau **Blocked**. Di bawahnya, enam kumpulan boleh lipat mengandungi tetapan: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** dan **Accuracy and output**. Kumpulan yang dilipat menunjukkan ringkasan sebaris nilainya, dan kumpulan yang mempunyai masalah menunjukkan tanda amaran. Setiap baris ketinggian (**Clearance**, **Retract**, **Top**, **Bottom**) menunjukkan hasilnya di bawahnya sebagai nilai Z dalam ofset titik sifar bahan kerja bagi persediaan itu; jika tiada nilai Z ofset titik sifar bahan kerja yang boleh dinyatakan (WCS yang diputar, diterbalikkan atau dengan bahagian di dalam pengumpar), ia menunjukkan Z dunia dan menyatakan sebabnya. **Generate**, **Apply** dan **Close** berada di bahagian bawah halaman; **Rename**, **Clear toolpath**, **Discard edits** dan **Delete operation** berada dalam menu lagi.

**Finish in this operation** (kumpulan Passes) memotong satu jujukan kemasan selepas larikan kasar. Apabila dimatikan, operasi tidak mempunyai rekod kemasan. Apabila dihidupkan, ia bermula dengan **Finish allowance** (`A`) sebanyak 0.25 mm (bahan radial yang dibuang oleh larikan kemasan akhir di atas **Stock to leave** `S`), **Finishing passes** (`N`) 1 (1 hingga 64), dan **Spring passes** 0 (0 hingga 4).

- **Jalur radial:** jalur larikan kasar memotong pada `S + A`, setiap larikan kemasan akhir `i` (`1..=N`) memotong pada `S + A * ((N - i) / N)` supaya larikan kemasan akhir terakhir berakhir pada `S`, dan setiap larikan ulangan mengulangi laluan dinding akhir itu pada `S`. **Stock to leave** (`S`) akhir kekal pada dinding dan permukaan dasar. Contohnya, `S = 0` mm, `A = 0.30` mm, `N = 2` dan `1` larikan ulangan memberikan basi jalur `0.30, 0.15, 0, 0` mm: jalur larikan kasar meninggalkan `0.30` mm, larikan kemasan akhir 1 meninggalkan `0.15` mm, larikan kemasan akhir 2 memotong hingga `0` mm (`S`), dan larikan ulangan mengulangi laluan dinding `0` mm itu. Dengan `S = 0.10` mm serta `A`, `N` dan larikan ulangan yang sama, setiap jalur adalah `0.10` mm lebih besar (`0.40, 0.25, 0.10, 0.10`) dan `0.10` mm basi pemesinan untuk ditinggalkan masih kekal; basi kemasan `A` ialah bahan di antara jalur larikan kasar dengan `S`, bukan basi akhir.
- **Kadar suapan kemasan akhir:** **Override finish feed** (kumpulan Tool) menyalin **Feed** semasa ke dalam **Finish feed** apabila diaktifkan, dan kemudian mengekalkannya tanpa bergantung pada suntingan **Feed** yang dibuat kemudian; menyahtandakan pilihan itu menjadikan larikan kemasan akhir dan larikan ulangan mewarisi **Feed** semula. Nilai gantian itu kekal dalam operasi semasa jujukan dimatikan.
- **Gerakan masuk/keluar (lead), tarik balik dan penolakan:** setiap jalur menggunakan semula tetapan lead operasi itu dan ditarik balik ke satah kelegaan di antara jalur radial. Sekatan pampasan pemotong (G41/G42) yang sedia ada terpakai, dan jika jalur yang kemudian tidak dapat dipotong dengan bersih, operasi itu ditolak dengan mesej yang menamakannya.
- **Bila perlu menggunakan operasi berasingan:** gunakan operasi larikan kasar dan operasi kemasan akhir yang berasingan apabila kemasan akhir memerlukan mata alat atau strategi kemasukan yang berbeza, dan gunakan larikan kemasan akhir **2D Pocket** yang berasingan untuk membersihkan kawasan poket, bukannya mengulangi laluan alat pembersihan kawasan. Apply menghantar nilai melalui suntingan boleh buat asal yang sama seperti MCP, dan nilai yang tidak sah ditolak dengan mesej yang menamakannya.

Bagi profil DXF yang diletakkan, setiap rantaian lakaran terbuka mempunyai pilihan **Centerline**, **Left** atau **Right** di bawah **Per-chain overrides**. Left dan Right meletakkan pusat mata alat pada jarak satu jejari pemotong campur **Stock to leave** daripada rantaian. Primitif pertama mengikut urutan import yang tergolong dalam rantaian itu menentukan arahnya. Entiti langsung mendahului INSERT yang dikembangkan; item milik sesuatu blok mendahului INSERT bersarang. Pencerminan digunakan sebelum pilihan ini. Arah primitif yang bercampur tidak mempunyai satu arah lukisan, jadi periksa titik hujung yang dilaporkan dan pratonton. Left dan Right menggunakan arah itu selepas **Reverse**; menukar tetapan mengisar bawah operasi mengubah arah pemotongan, bukan sisi fizikal yang dipilih. Centerline mengekalkan gerakan sedia ada di atas rantaian. Pilihan Left/Right yang dinyatakan secara jelas mengatasi tetapan Side operasi bagi rantaian itu. Rantaian lakaran tertutup mengekalkan pilihan Auto, Inside dan Outside.

Memilih semula geometri atau menukar sumber membuang pilihan Left/Right yang diwarisi bagi rantaian yang tidak lagi dipilih; Undo memulihkan sumber dan pilihannya bersama-sama. Baris Inside/Outside atau Reverse lama yang tidak aktif tidak memberi kesan. Baris Left/Right yang diberikan secara jelas mesti menamakan rantaian terbuka yang dipilih; jika tidak, ia ditolak dengan mesej yang menamakannya, termasuk selepas membuka projek. Jika profil yang dipilih tidak dapat dibaca, CamCraft mengekalkan pilihannya dan melaporkan ralat bacaan, bukannya mengosongkannya secara senyap.

MCP menggunakan tetapan yang sama dalam `set_operation_geometry`: pilihan `sketch_chain` boleh membawa `"side":"left"` atau `"side":"right"`, dengan `"reverse":true` sebagai pilihan tambahan. Tinggalkan `side`, atau berikan `null`, untuk garis tengah terbuka. Bagi rantaian lakaran terbuka, `list_features` memulangkan `drawn_start` dan `drawn_end` dalam koordinat dunia. Pilih Left/Right dengan memandang dari `drawn_start` ke arah `drawn_end`, kemudian gunakan Reverse. Kedua-dua medan adalah null bagi rantaian tertutup. Medan `start` dan `end` yang lama mengekalkan urutan kanonik untuk klien sedia ada dan gerakan garis tengah yang tidak ditetapkan dan tidak berubah; medan itu tidak mengenal pasti arah lukisan. Inside/Outside pada rantaian terbuka dan Left/Right pada rantaian tertutup ditolak dengan menyebut nama rantaian. Pilihan bagi setiap rantaian ini tidak mengubah kawalan sisi bahan **Boundaries** dan tidak terpakai pada 2D Chamfer (serongan).

Rantaian lakaran bersisi yang menyentuh dirinya sendiri, berpatah balik atau mempunyai ofset yang terlipat ditolak dengan menyebut nama rantaian. Gerakan utamanya, gerakan terjun, gerakan lead dan sambungan lead mesti mengelakkan dinding tertutup yang dipilih dan dinding terbuka bersisi pada kedalaman pemotongan sejauh jejari pemotong campur **Stock to leave**. Kelonggaran sentuhan ringan yang dibenarkan ialah nilai yang lebih kecil antara 0.01 mm dengan separuh ofset itu; sentuhan sebenar masih ditolak. Lead yang merentasi bahagian lain dinding itu ditolak walaupun pada kerja yang hanya mempunyai bahan kerja. Laluan rantaian tertutup juga diperiksa terhadap dinding terbuka bersisi, termasuk ketinggian atas sumbernya apabila dibawa ke dalam potongan. Penolakan menamakan dinding dan rantaian yang sedang dipotong, atau menyatakan bahawa ia satu kumpulan apabila beberapa gelung tertutup dipotong dalam satu larikan. Garis tengah terbuka yang tidak ditetapkan bukan dinding dan mengekalkan gerakan yang diminta, tetapi potongan akhirnya juga mesti mengelakkan dinding bersisi dalam operasi yang sama. Gunakan operasi garis tengah yang berasingan untuk persilangan yang disengajakan. Jika tiada rantaian terbuka bersisi, kelakuan sedia ada tidak berubah. Garis tengah yang tidak ditetapkan juga mengekalkan mesej penolakan sedia ada. Jambatan penahan (tabs) dan pilihan titik mula/keluar pada sumber juga ditolak untuk gerakan itu. Pemeriksaan pampasan pengawal/haus sedia ada bagi rantaian terbuka masih terpakai; lead, aras kedalaman, kemasukan dan gerakan penghubung mengekalkan kelakuan sedia ada. Periksa pratonton dan laluan alat yang dijana sebelum pascaproses.

Pemeriksaan dinding tambahan ini menggunakan penghampiran perentas, bukan jarak lengkung yang tepat. Arka CL meminta sagita perentas 0.001 mm; sampel rantaian DXF meminta 0.0001-0.0005 mm, bergantung pada toleransi operasi. Setiap pensampel mengehadkan satu arka kepada 1024 segmen. Apabila ralat yang diminta itu dicapai, kelegaan sebenar boleh menjadi kira-kira 0.0015 mm kurang daripada hasil sampel, sebagai tambahan kepada kelonggaran sentuhan ringan yang dibenarkan. Pada arka yang sangat besar, had pensampel boleh menjadikan perentasnya kurang tepat. Pemeriksaan itu kemudian memerlukan lebih banyak kelegaan, jadi had ini masih sah. Arka kemasukan menegak (XZ atau YZ) boleh ditolak sedikit di atas bahan, dalam lingkungan dua kali ralat perentasnya sendiri. Jika perentas rantaian terbuka bersisi terlalu jauh tersasar untuk memeriksa gerakannya sendiri, rantaian itu ditolak dengan mesej yang menamakannya. Belah lengkung itu kepada arka yang lebih pendek. Rantaian tertutup tidak ditolak hanya kerana sebab ini, cuma apabila potongan bersisi menghampirinya.

Perubahan pada geometri, lapisan atau urutan lukisan yang diimport dalam lukisan sumber menyebabkan operasi yang mempunyai rantaian Left/Right menjadi lapuk. Ini termasuk rantaian yang tidak anda pilih, dan perubahan yang mengekalkan setiap ID rantaian. Jana operasi itu semula.

Dengan **Do not touch**, pratonton masih menunjukkan gerakan nominal. Ia membaca item yang dilindungi supaya sepadan dengan keputusan penjanaan; Generate memeriksa laluan pemotongan yang tinggal selepas kawasan yang dilindungi memangkasnya. Dalam persediaan dengan ofset titik sifar bahan kerja yang condong, pratonton boleh menunjukkan gerakan yang ditolak oleh Generate.

| Kumpulan | Tetapan | Lalai |
|---|---|---|
| Geometri | Sisi | Auto (Inside, Outside); Auto boleh memilih Inside berdasarkan gelang yang dipilih, dan ia memaklumkannya |
| Ketinggian | Tarik balik (antara larikan) | bahagian atas bahan kerja + 10 |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Ketinggian | Floor stock | 0 |
| Laluan | Basi pemesinan | 0 |
| Laluan | Bilangan / lebar / tinggi jambatan penahan | 0 / 5 / 1 |
| Lead in / Lead out | Gerakan masuk/keluar | Linear, panjang 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out | Kemasukan | Plunge, jejari heliks 1 |
| Ketepatan dan output | Toleransi | 0.01 |

Jambatan penahan tidak boleh lebih tinggi daripada potongan. Apabila jambatan penahan dihidupkan, tinggi jambatan penahan yang melebihi kedalaman potongan (Top Z tolak Bottom Z) ditolak dengan mesej yang menyebut namanya, contohnya "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", supaya lompatan melepasi jambatan penahan tidak sekali-kali naik melepasi satah kelegaan.

**Kedudukan jambatan penahan.** Secara lalai, jambatan penahan diagihkan sama rata mengelilingi setiap gelang tertutup. Untuk meletakkan setiap jambatan penahan di tempat yang diperlukan oleh kerja itu, nyatakan kedudukannya sebagai titik X/Y model: pada MCP, `edit_operation` dengan `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (bilangannya mesti sama dengan jumlah kedudukan); fail projek menyimpannya di bawah `picks.tabs`, dan fail sebegitu disimpan sebagai versi 104 supaya CamCraft yang lebih lama menolaknya dan bukannya mengagihkan jambatan penahan secara sama rata. Buat masa ini, halaman Contour hanya menunjukkan bilangan jambatan penahan. Setiap kedudukan menjadi milik gelang tertutup yang paling hampir dengannya - pilih pada dinding atau di sebelahnya, dalam lingkungan satu setengah diameter mata alat campur basi pemesinan dari laluan mata alat - dan satu jambatan penahan dipusatkan di situ. Setiap gelang yang akan diberi jambatan penahan oleh bilangan jambatan penahan - setiap gelang yang dipotong di bawah bahagian atas jambatan penahan, dan pada kontur seluruh model, gelang bagi setiap jalur kedalaman - memerlukan sekurang-kurangnya satu kedudukan: gelang tanpa kedudukan boleh menyebabkan bahagiannya terpotong lepas, jadi kontur itu ditolak dan lokasi penolakan menandakan gelang tersebut. Hanya gelang yang tidak muat sebarang jambatan penahan kekal utuh di bawah bahagian atas jambatan penahan, sama seperti dengan bilangan jambatan penahan. Penolakan menyebut jambatan penahan mengikut nombornya dalam senarai. Jambatan penahan itu mematuhi peraturan yang sama seperti jambatan penahan yang dikira: lebarnya campur diameter mata alat dibiarkan tidak dipotong di bawah bahagian atas jambatan penahan, lebih lebar di tempat bucu atau gerakan masuk/keluar memerlukannya untuk mengekalkan lebar, dan tidak sekali-kali dialihkan. Kedudukan yang tidak dapat memenuhi peraturan itu ditolak dengan mesej yang menyebut namanya dan tiada apa-apa dipotong: kedudukan di luar semua gelang, dua jambatan penahan yang bertindih atau membesar menjadi satu, jambatan penahan yang lebih panjang daripada gelangnya, gelang yang tidak dipotong di bawah bahagian atas jambatan penahan, atau jambatan penahan yang dipotong oleh potongan lain. Titik permulaan bersama kedudukan yang dinyatakan, kontur condong (3+2), sumber lakaran DXF, larian terbuka dan item **Do not touch** buat masa ini menolak kedudukan yang dinyatakan; pemilihannya dalam viewport dan senarai pada halaman Contour akan datang dalam peringkat seterusnya.

**Side Auto pada gelang yang dipilih** membaca bahagian pada aras gelang itu sendiri. Ia melihat sedikit di bawah bahagian atas dan sedikit di atas bahagian bawah julat ketinggian pilihan, lalu menentukan sisi yang mengandungi bahan. Oleh itu, bibir lubang gerek buta dipotong dari dalam, walaupun dasar lubang gerek itu memenuhi garis bentuk bahagian apabila dilihat dari atas. Jika kedua-dua aras tidak sepadan, atau bahan terdapat pada kedua-dua sisi, Auto menolak dengan mesej yang menyebut puncanya: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Dalam hal itu, tetapkan Side sendiri. Jika tiada aras menunjukkan bahan pada mana-mana sisi (bahagian yang dimodelkan sebagai permukaan tanpa isi pejal (sheet part)), garis bentuk bahagian itu yang menentukannya.

Gelang yang dipilih yang sisi pilihannya berada di dalam bahagian pada setiap aras juga ditolak, dan bukannya memotong satah atas sahaja di udara kosong. Contohnya, Outside pada dinding lubang: mesej itu menyebut gelang, bahagian atas bahagian dan cara membetulkannya: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Contour seluruh model tidak berubah. Apabila Contour seluruh model meninggalkan bahan kerja berdiri di antara sapuan dua garis bentuk, satu nota menyebut tempat dan ketinggiannya ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Laluan mata alat tetap sama; buang bahan kerja itu dengan operasi poket, atau pastikan dinding itu boleh kekal berdiri.

Larian terbuka yang dipilih pada bahagian memotong di sisi udaranya, dengan ofset sebanyak jejari mata alat campur basi pemesinan. Bagi larian yang dipilih pada bahan kerja pula, **Side** memilih arah ofset: Inside menuju ke arah bahan kerja dan Outside menjauhinya. Auto menjauhi bahagian; ia memerlukan bahagian yang kedudukan sisinya jelas pada setiap aras. Sisi yang kabur ditolak. Periksa laluan yang dijana sebelum pascapemprosesan. CamCraft menolak larian terbuka yang sisi udaranya berubah atau yang ofsetnya memotong bahagian yang dikekalkan. Larian bersumberkan bahagian yang tiada bahan bahagian di sisinya kekal bergerak pada garis tengah, dan nota laluan menyatakannya.

Pada **Passes**, hidupkan **Arc turns at corners** untuk membulatkan bucu yang membelok ke arah udara. Bucu yang membelok ke arah bahagian kekal tajam, dan nota laluan mengenal pasti bucu tersebut. **Arc radius = tool radius** ialah tetapan automatik. Nyahtandakannya untuk memasukkan **Arc radius**.

Kemasukan **Ramp** di sebelah dalam turun di sepanjang gerakan masuk dan gelang pada sudut kemasukan. Sudut kemasukan yang tidak ditetapkan bermaksud 3 darjah, tanpa bergantung pada sudut gerakan penghubung. Jika ruang terlalu sempit untuk tanjakan itu, laluan melaporkan penggantiannya dan menggunakan kadar suapan terjunan. Baca nota kemasukan yang dijana.

Pada kontur luar, **Ramp** juga turun di sepanjang gerakan masuk ke laluan potongan dan gelang ke setiap aras. **Helix** menggunakan tanjakan yang sama, bukan orbit heliks; satu nota laluan menerangkan penggantian itu sekali. Lalai **Plunge** tidak berubah. Apabila jambatan penahan berada pada aras itu, atau gerakan masuk ke laluan potongan dan gelang terlalu pendek untuk sudut tanjakan, laluan sebaliknya menggunakan terjunan menyipi pada gerakan masuk ke laluan potongan dan menyatakan sebabnya. Periksa nota ini dan penurunan yang dijana. Ini tidak menjanjikan tanjakan antara setiap gelang pada kedalaman yang sama.

Kemasukan **Arc** pada kontur luar turun di sebelah dinding, pada lengkok yang berakhir mengikut arah potongan pertama. Pergerakan pantas berhenti pada **Plunge height** di atas bahagian atas bahan kerja (2 mm secara lalai), seperti bagi kemasukan lain. Kemudian mata alat bergerak turun ke permulaan lengkok pada kadar suapan terjunan. Seluruh lengkok dijalankan pada kadar suapan pemotongan, termasuk bahagian pertamanya yang curam. Untuk memperlahankan lengkok itu, tetapkan **Entry feeds > Ramp / helix / arc feed**.

Tanjakan di atas gerakan masuk ke laluan potongan yang melengkung atau berbentuk lengkok kekal di ruang udara gerakan masuk itu apabila penurunannya muat di situ, dan berjalan pada gelang hanya apabila gerakan masuk itu kosong atau terlalu pendek. Segmen lengkok tanjakan ditulis sebagai lengkok heliks pada toleransi operasi, bukan sebagai banyak perentas lurus yang pendek; sudut tanjakan dikekalkan pada kedua-duanya. Ini menggantikan tanjakan terdahulu yang berjalan terus ke dinding.

Dengan pampasan pengawal atau haus (**In control (G41/G42)** atau **Wear (G41/G42)** di bawah **Accuracy and output > Cutter compensation > Compensation**), kemasukan Ramp dan Helix (**Entry > Type**) atau peralihan aras (**Linking > Level to level**) ditolak dengan mesej yang menyebut namanya (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Oleh sebab tanjakan itu turun di sepanjang gerakan masuk ke laluan potongan dan gelang sebelum G41/G42 diaktifkan, daftar jejari mata alat atau haus pada pengawal tidak digunakan pada penurunan itu dan penurunan tersebut boleh memotong ke dalam dinding siap. Gunakan kemasukan dan peralihan **Plunge** atau **Arc**, atau tukar kepada pampasan **In computer**; jangan buang semakan pampasan untuk mendapatkan laluan.

**Pampasan pengawal dan haus pada kontur terbuka.** **In control** dan **Wear** juga berfungsi pada kontur terbuka yang sisi bahannya diketahui: rantaian lakaran yang ditetapkan kepada Left atau Right, sempadan terbuka dengan pengurungan Inside atau Outside, dan larian tepi terbuka yang dipilih pada bahagian dengan bahan di sisinya. Garis tengah terbuka tidak mempunyai dinding untuk dijadikan rujukan ofset dan kekal ditolak dengan mesej yang menyebut namanya: rantaian lakaran yang tidak ditetapkan, sempadan terbuka pada garis tengahnya (pengurungan On), atau larian tanpa bahan bahagian di sisinya. Pilih **In computer** untuk kes tersebut. G41/G42 diaktifkan semasa gerakan masuk dan G40 membatalkannya semasa gerakan keluar, jadi gerakan masuk dan keluar memerlukan ruang: gerakan Perpendicular atau Linear sepanjang sekurang-kurangnya jejari mata alat, atau, dengan gerakan Arc atau Tangential, sambungan **Before lead-in** dan **After lead-out** (**Lead in / Lead out > Extensions**) sekurang-kurangnya sepanjang jejari mata alat setiap satu. Gerakan Linear memanjang melepasi hujung terbuka di udara, jadi alur terbuka yang sempit masih boleh dimasuki dan ditinggalkan pada lorong selari. Jambatan penahan, pengadunan bucu, **Overlap past the start**, gerakan penghubung keep-down, kemasukan Ramp dan Helix serta persediaan condong (3+2) kekal ditolak di bawah pampasan pengawal atau haus, begitu juga pemangkasan oleh **Do not touch** dan bucu dalam atau lengkok yang terlalu ketat untuk mata alat dalam mod pengawal.

<div class="guide-pair">

![Laluan mata alat kontur 2D tanpa gerakan masuk yang terjun terus pada bucu benda kerja](../../../images/guide/op-2d-lead-before.png) *Sebelum: Lead yang ditetapkan kepada None terjun terus pada kontur.*

![Laluan mata alat kontur 2D dengan gerakan masuk lengkok enam milimeter yang melengkung secara tangen ke dalam dinding](../../../images/guide/op-2d-lead-after.png) *Selepas: gerakan masuk lengkok masuk secara tangen dari bahan kerja yang lapang.*

</div>

**Penolakan lazim:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (lubang gerek lebih sempit daripada mata alat - tukar Side kepada Outside atau pilih mata alat yang lebih kecil); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (tidak dapat membuat pemotongan pada celah di (x, y): celah itu lebih sempit daripada diameter mata alat); "a Contour's open boundary must be an open chain" (sempadan terbuka bagi Contour mestilah rantaian terbuka); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>".

2D Contour menerima muka dan tepi **Do not touch** (kumpulan Geometry, **Boundaries**). Keseluruhan mata alat kekal jauh daripadanya semasa pemotongan, gerakan masuk dan keluar, gerakan penghubung dan terjunan. Potongan yang tidak dapat kekal jauh daripadanya ditolak dengan mesej yang menyebut namanya.

**Urutan kemasan.** Apabila **Finish in this operation** dihidupkan (kumpulan Passes), Contour memotong urutan kemasan pada gelang tertutup yang dipilih, pada larian terbuka yang dipilih serta pada sumber seluruh model dan bahan kerja. Jalur larikan kasar memotong pada basi pemesinan ditambah **Finish allowance**. Larikan kemasan akhir kemudian menghampiri dinding secara berperingkat dalam bahagian yang sama besar sehingga mencapai basi pemesinan, dan setiap larikan ulangan memotong pada basi pemesinan. Lantai kekal pada basi pemesinan dalam setiap jalur. Jalur larikan kasar memotong pada **Feed**; jalur kemasan akhir dan jalur ulangan memotong pada **Finish feed**, atau pada kadar suapan Feed apabila tiada nilai gantian ditetapkan, dan kadar suapan gerakan masuk dan keluar mengikut kadar suapan jalurnya. Setiap jalur dirancang semula dengan gerakan masuk dan keluar serta aras kedalamannya sendiri, dan mata alat naik ke satah kelegaan antara jalur. Satu jalur jejarian dipotong sepenuhnya, dengan setiap gelang, larian dan aras kedalamannya, sebelum jalur seterusnya bermula. Jalur yang tidak dapat dipotong menyebabkan operasi ditolak dengan mesej yang menyebut namanya, berserta jalur itu dan jaraknya dari dinding, contohnya `rough band 1 of 2 at 6.0000 mm from the wall`.

Satu senarai pilihan boleh mengandungi gelang tertutup bersama larian terbuka. Setiap jalur jejarian kemudian memotong gelangnya dahulu dan lariannya selepas itu, dan mata alat naik ke satah kelegaan antara kedua-duanya. Tab penahan, item **Do not touch**, pampasan Control atau Wear, kecondongan 3+2 dan sumber lakaran DXF ditolak bersama urutan itu, dengan mesej yang menyebut namanya, dan tidak dipotong sebagai larikan tunggal.

**Titik permulaan pada larian terbuka.** Titik permulaan yang anda pilih pada larian terbuka bahagian atau bahan kerja diambil pada hujung larian tempat pemotongan bermula. Titik itu ialah titik pada larian, bukan pada laluan mata alat. Pilihan pada hujung yang satu lagi, di sepanjang larian, atau pada permulaan yang boleh dimiliki oleh dua hujung ditolak dengan mesej yang menyebut namanya, dan penolakan itu menamakan hujung yang perlu dipilih.

**Bahagian yang tidak boleh dibaca ditolak.** Contour tidak lagi melaporkan potongan, atau "the part is solid below it" (bahagian itu pejal di bawahnya), apabila keratan kedalaman bahagian itu tidak boleh dibaca. Laluan seluruh model, bahagian, elakan dan pilihan menolak dengan mesej yang menyebut bahawa keratan itu tidak boleh dibaca (contohnya kelompang yang terbuka atau bukan manifold). Garis bentuk luar yang menjadi kosong apabila dinormalkan tidak lagi dibaca sebagai kawasan bebas. Baiki atau import semula model, kemudian jana semula.

**Mata alat yang tidak memotong di tengah.** Mata alat yang tidak memotong di tengah terjun pada gerakan masuk, atau dari satu aras ke aras lain, hanya di tempat keseluruhan cakeranya bebas daripada bahan kerja persediaan yang diisytiharkan. CamCraft membuktikannya terhadap litupan konservatif bahan kerja, yang dibesarkan sebanyak ralat jejaring bahan kerja (bar bulat merangkumi bulatan sebenar antara perentas jejaring). Tanpa bahan kerja yang diisytiharkan, atau apabila cakera bertindih dengan litupan itu, terjunan ditolak dengan mesej yang menyebut namanya, dan begitu juga bahan kerja yang ketepatan jejaringnya tidak diketahui.

**Ketinggian mula suapan.** Kumpulan **Feed start** pada tab Lead in / Lead out, iaitu tempat terjunan bertukar daripada pergerakan pantas kepada kadar suapan, dibaca oleh 2D Contour dan 2D Pocket sahaja. Mana-mana jenis operasi lain menolak ketinggian yang dinyatakan dengan mesej yang menyebut namanya (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** kekal diterima pada setiap jenis. Projek yang disimpan oleh keluaran terdahulu dengan ketinggian yang dinyatakan pada jenis lain dibuka dengan ketinggian itu dibaca sebagai Auto berserta nota pemuatan yang menamakan operasi tersebut.

## 2D Pocket

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Pandangan atas larikan yang mengosongkan bahagian dalam poket.](../../../operation-paths.svg#Pocket)

**Kegunaan:** mengosongkan bahagian dalam kawasan tertutup hingga ke lantai, dengan pulau dibiarkan berdiri. **Detect pockets / slots** pada halaman Model mencari poket dan mencipta satu bagi setiap baris.

**Pilihan:** muka lantai atau rantaian tepi tertutup; rantaian terbuka ditolak bagi sempadan jenis include atau exclude.

Pada profil DXF, pilih rantaian tertutup atau satu lapisan profil. Rantaian di dalam rantaian lain yang dipilih daripada profil yang sama ialah pulau. Rantaian daripada profil yang berlainan tidak sekali-kali membentuk pulau antara satu sama lain. Gelung yang dipilih daripada satu profil yang mengelilingi pulau profil lain turut mengosongkan pulau itu. Rantaian terbuka dan rantaian yang bertindih sebahagian ditolak dengan mesej yang menyebut namanya apabila anda memilihnya. Poket pada rantaian DXF tidak menerima kecondongan. Kosongkan kecondongan itu. Tetapkan ketinggian daripada bahan kerja, kerana profil DXF tidak mempunyai ketinggian model. 2D Adaptive dan 2D Offset menerima pilihan yang sama.

| Tab | Tetapan | Lalai |
|---|---|---|
| Laluan | Strategi | Auto (Zigzag, Waterline, Offset rings); Auto mengambil Waterline bagi garis bentuk bulat, jika tidak Zigzag |
| Laluan | Jarak sisi antara larikan | 3 |
| Laluan | Basi pemesinan | 0 |
| Laluan | Optimal load (% daripada D) | lebih kurang 14.6 (digunakan oleh Offset rings) |
| Laluan | Laluan bermula di | Auto (Inside, Outside); digunakan oleh Waterline dan Offset rings |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Ketinggian | Floor stock | 0 |
| Lead in / Lead out | Kemasukan | Helix, jejari 1 (Plunge, Ramp, Arc) |

**Langkah yang terlalu kecil untuk di-post.** Jarak antara larikan (jarak sisi, atau langkah yang diberikan oleh **Optimal load**) mestilah sekurang-kurangnya 0.001 mm, iaitu langkah terkecil yang dapat ditunjukkan oleh koordinat yang di-post. Langkah yang lebih kecil akan menghasilkan gerakan yang dibundarkan kepada perkataan yang sama, maka ia ditolak dengan mesej yang menyebut namanya sebelum sebarang geometri dibina ("stepover ... mm is below the 0.001 mm posting lattice", atau "optimal-load step ...").

**Tanjakan tanpa sudut tanjakan.** Kemasukan **Ramp** tanpa sudut tanjakan yang ditetapkan menurun pada 3 darjah di sepanjang potongan pertama, tidak sekali-kali lebih curam. Jika tanjakan itu tidak muat, heliks menggantikannya dan nota laluan alat menamakannya. Jika heliks juga tidak muat, operasi ditolak dengan mesej yang menyebut namanya ("entry refused: no ramp at the default ramp angle and no helix fits"); cuba jejari heliks yang lebih kecil atau kemasukan lain. Kemasukan itu tidak sekali-kali terjun ke dalam bahan kerja pejal sebagai ganti tanjakan.

![Operasi 2D pocket dipilih dengan panel parameter Passes dan laluan alat poket berbilang aras dalam port pandangan](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Laluan alat poket 2D zigzag dengan jarak sisi lebar empat perpuluhan lima milimeter yang meninggalkan jarak larikan yang kasar](../../../images/guide/op-2d-stepover-before.png) *Sebelum: jarak sisi yang lebih lebar (4.5 mm) menjarakkan larikan dengan lebih jauh.*

![Laluan alat poket 2D zigzag dengan jarak sisi halus satu perpuluhan lapan milimeter yang mengisi lantai dengan larikan yang rapat](../../../images/guide/op-2d-stepover-after.png) *Selepas: jarak sisi yang lebih kecil (1.8 mm) menyusun larikan dengan rapat merentasi lantai.*

</div>

<div class="guide-pair">

![Laluan alat waterline poket 2D menggunakan kemasukan terjunan menegak terus ke dalam lantai poket](../../../images/guide/op-2d-entry-before.png) *Sebelum: kemasukan Plunge terjun terus di sepanjang Z.*

![Laluan alat waterline poket 2D menggunakan kemasukan pilin heliks yang menurun secara beransur-ansur ke setiap kedalaman poket](../../../images/guide/op-2d-entry-after.png) *Selepas: kemasukan Helix berpilin turun di sepanjang jejari yang diprogramkan.*

</div>

**Pass starts at** (tab Passes) menetapkan tempat setiap aras gelang bermula. Pilihan ini sama seperti pada 2D Offset:

- **Auto** memotong gelang dari tengah kawasan ke arah luar. Apabila kawasan itu mempunyai pulau dan tepi luarnya terletak di luar bahan kerja di sekeliling sepenuhnya, Auto bermula di tepi luar, sama seperti **Outside**. Dengan itu, potongan tembus tidak melepaskan jalur bahan kerja antara pulau dengan tepi bahan kerja.
- **Outside** bermula di tepi luar kawasan dan bergerak ke dalam. Dengan sempadan pengurung Outside, tepi luar ialah tepi bahan kerja.
- **Inside** bermula di dinding pulau atau dinding bahagian dan bergerak ke luar.

Hanya strategi gelang (Waterline, Offset rings) mempunyai urutan gelang. Bagi larikan gelang di sekeliling bahagian, gerakan penghubung gelang yang tidak dapat kekal pada kedalaman akan naik ke satah **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** naik ke ketinggian kelegaan, dan **Retract plane** atau **Keep down** naik ke satah tarik balik, dengan satah itu dinamakan dalam nota kenaikan berkumpulan. Memilih **Helix**, **Ramp** atau **Plunge** dengan **Inside** atau **Outside** pada Waterline atau Offset rings mengekalkan kemasukan itu dan menimbulkan satu amaran nasihat (`entry_not_recommended`) yang mengesyorkan **Arc**. Baris Zigzag dan pemesinan baki mengekalkan urutannya sendiri serta gerakan penghubungnya yang terdahulu. Apabila anda menetapkan Inside atau Outside padanya, nota laluan alat menyatakan bahawa pilihan itu tidak digunakan.

**Do not touch** juga terpakai pada 2D Pocket, termasuk pemesinan baki. Pada **Geometry > Boundary > Boundaries**, pilih **Pick protected** dan pilih muka model atau rantaian tepi. Pilih **Done**, tetapkan **Clearance**, kemudian pilih **Apply**. Zon larangan itu melindungi flut (alur pemotong mata alat), batang dan pemegang alat semasa pemotongan, kemasukan, gerakan penghubung keep-down, gerakan penghubung pantas dan gerakan naik terakhir ke ketinggian kelegaan. Clearance menambah jarak selamat kepada **Stock to leave**. Potongan yang tiada ruang selamat ditolak dengan mesej yang menyebut namanya; periksa baki bahan kerja di sekeliling item yang dilindungi. Alat MCP `set_operation_do_not_touch` menetapkan perlindungan yang sama.

Kelegaan sudut yang dirancang tetapi tidak dapat dicapai oleh mana-mana larikan bukanlah potongan yang siap. Nota operasi mengenal pasti sudut sempadan itu: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Setiap sudut yang terlepas dinamakan sekali, walaupun merentasi beberapa aras. Bahan kekal di sudut itu. Periksa laluan alat dan tukar mata alat, sempadan atau pilihan kelegaan mengikut keperluan; jana semula dan sahkan sebelum melakukan post.

**Entry positions (pre-drilled)** (tab Lead in / Lead out): teks tuding pada suis itu menyatakan bahawa mata alat terjun terus ke dalam lubang pragerudi daripada operasi penggerudian terdahulu dalam persediaan ini apabila lubang itu memberikan laluan bebas kepada mata alat hingga ke aras tersebut; aras lain mengekalkan kaedah Entry yang berada di atasnya.

**Amaran muat mata alat semasa menyunting:** apabila mata alat bagi 2D Pocket tidak mempunyai sebarang kedudukan di dalam kawasan tepat yang akan menerima pemotongan oleh Generate (selepas menolak jejari mata alat dan **Stock to leave**), CamCraft memberi amaran semasa menyunting dan tidak menunggu sehingga penjanaan ditolak. Nasihat yang sama dipaparkan pada tab **Geometry** operasi itu dalam aplikasi dan sebagai medan `warning` peringkat teratas dalam balasan MCP `add_operation`, `edit_operation`, `set_tool` dan `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Suntingan itu tetap berjaya dan masih boleh dibuat asal. Tiada amaran dikeluarkan apabila mata alat itu muat (contohnya dengan pembendungan **Outside** yang membuat pemotongan bermula dari ruang kosong), apabila pemesinan baki dihidupkan, atau apabila kawasan penjana tidak boleh dibina semasa menyunting (seperti rangka 3+2 yang condong, WCS yang diputar atau kontur lakaran), supaya poket yang sah tidak sekali-kali diberi amaran berdasarkan anggaran kasar.

**Penolakan yang biasa:** "pocket is narrower than the tool" (poket lebih sempit daripada mata alat) (bagi jalur bersumberkan bahan kerja di sekeliling bahagian, mesej penolakan menyebut jalur bahan kerja, diameter mata alat, lebihan bahan yang ditinggalkan pada setiap dinding dan, pada jalur segi empat tepat, lebar sisi minimum, serta mencadangkan mata alat yang lebih kecil, jidar bahan kerja yang lebih lebar atau 2D Contour); "stepover leaves bands the tool cannot reach" (langkah sisi meninggalkan jalur yang tidak dapat dicapai oleh mata alat); pilihan yang "projects to a line from above and bounds no area" (terunjur sebagai satu garisan dari atas dan tidak melingkungi sebarang kawasan).

Pocket, 2D Adaptive dan 2D Offset juga boleh menggunakan dua tepi terbuka bahagian sebagai dinding suatu jalur. Garis bentuk bahan kerja menutup hujung-hujungnya. Kedua-dua dinding mesti rata pada ketinggian yang sama dan berjalan bersebelahan antara satu sama lain tanpa bersilang. **Extend past** melanjutkan hujung terbuka jalur di sepanjang dinding, tanpa melebarkannya. Dengan lanjutan sifar, pusat mata alat berhenti sejauh satu jejari di sebelah dalam tepi bahan kerja; lanjutan sekurang-kurangnya satu jejari akan melepasi tepi itu. Pilihan campuran terbuka dan tertutup, jalur yang taksa dan pembendungan mata alat On atau Outside ditolak.

Alur buta berbentuk U boleh menggunakan muka dasarnya atau ketiga-tiga tepi bibirnya. Dua dinding sisi dan hujung tertutup mentakrifkan alur itu; garis bentuk bahan kerja menutup mulutnya yang terbuka. **Extend past** membuka mulut itu melepasi tepi bahan kerja. Dinding yang tiada, ketinggian dinding yang tidak sama atau mulut yang taksa akan ditolak.

**Arc turns at corners and links** membulatkan bucu bagi keluarga poket. **Arc radius** pilihannya menggunakan jejari mata alat secara lalai apabila tidak dinyatakan. Jejari yang dinyatakan mestilah sekurang-kurangnya 0.01 mm dan tidak lebih besar daripada jejari mata alat. Nota laluan alat melaporkan bahan di bucu yang ditinggalkan akibat pembulatan itu. Kaedah Trochoidal bagi Adaptive menolak pilihan ini kerana gelungnya sudah membekalkan gerakan lengkok.

**Rest machining** pada **Passes** membolehkan mata alat yang lebih kecil membuat pemotongan pada bahan yang ditinggalkan oleh larikan kasar terdahulu. Hidupkannya, pilih **Rest stock from > Previous operations**, kemudian **Apply**. CamCraft membaca bahan kerja yang ditinggalkan oleh operasi terdahulu dalam persediaan ini pada setiap kedalaman pemotongan; ia menyembunyikan dimensi mata alat terdahulu yang dimasukkan. **Rest allowance** membesarkan kawasan baki supaya bertindih dengan potongan terdahulu. Sebagai contoh, lakukan larikan kasar pada poket dengan pemotong 12 mm, kemudian letakkan Pocket 6 mm selepasnya untuk membersihkan bucu yang tinggal. Jana atur cara mengikut urutan. Jika operasi terdahulu tidak membersihkan apa-apa pada kedalaman tersebut, seluruh poket dipotong; jika tiada apa-apa yang tinggal, penjanaan melaporkan "no rest material" (tiada bahan baki).

Pemesinan baki menyokong Waterline, Offset rings dan Zigzag; Auto menggunakan Waterline. Strategi Pocket Adaptive yang lama ditolak. Laluan alat terdahulu yang tiada atau lapuk ditolak dengan mesej yang menyebut namanya: "generate the program in order" (jana atur cara mengikut urutan) atau "regenerate the program in order" (jana semula atur cara mengikut urutan). Operasi terdahulu yang dinyahaktifkan (suppressed) tetapi mempunyai potongan yang direkodkan juga menyebabkan penolakan; aktifkannya semula atau pilih **Entered tool**, yang mempercayai dimensi yang anda taip dan tidak membaca potongan terdahulu. Pemesinan baki daripada operasi terdahulu ditolak pada Pocket yang condong; kosongkan kecondongan itu atau gunakan Entered tool. Kemasukan pra-gerudi dan pemesinan baki tidak boleh digabungkan; matikan salah satu daripadanya.

**Lubang yang menembusi dasar bukan pulau.** Lubang yang terbuka menembusi dasar poket yang dipilih akan dilintasi oleh pemotongan, bukan dibiarkan berdiri sebagai pulau: lubang benam rata di atas lubang tembus dimesin poket dengan mata alat yang muat dalam lubang benam rata itu, dan alur dengan lubang menembusi dasarnya tidak mempunyai rusuk yang tertinggal merentanginya. **Detect pockets / slots** (dan alat MCP `detect_pockets`) hanya mengira gelang dalam yang mempunyai bahan menonjol di atas dasar sebagai pulau, dan menyenaraikan yang lain sebagai `holes`.

**Poket terbuka dipotong melepasi tepi terbukanya.** Pemotongan 2D Pocket pada dasar yang dipilih melepasi setiap tepi terbuka, iaitu tempat tiada bahan bahagian di seberangnya: pusat mata alat bergerak melepasi tepi sejauh setengah jejari mata alat, jadi pemotong melepasinya sejauh satu setengah jejari dan tidak meninggalkan lapisan nipis di sepanjang tepi atau bahan di bucu tempat dinding bertemu dengannya. **Stock to leave** terpakai pada dinding sahaja, bukan pada tepi terbuka. Poket tertutup tidak berubah, begitu juga kawasan yang anda lukis sendiri dengan **Boundaries**. Takuk terbuka yang sedikit lebih lebar daripada mata alat akan dipotong; takuk yang lebih sempit daripada mata alat ditolak dengan mesej yang menyebut namanya (begitu juga dasar terbuka yang dipilih dengan bucu dalam yang tajam kurang daripada kira-kira 84 darjah). 3D Pocket menggunakan peraturan yang sama pada muka yang dipilihnya.

<a id="pre-drilled-entry"></a>

### Kemasukan pra-gerudi

Apabila **Entry positions (pre-drilled)** dihidupkan, 2D Pocket, 2D Adaptive, 3D Pocket dan Slot membuat terjunan lurus ke dalam lubang yang dibuat oleh operasi gerudi yang mendahuluinya dalam persediaan yang sama. Mana-mana jenis lain menolak suis itu dengan mesej yang menyebut namanya. Lubang itu hanya digunakan apabila ia terbukti:

- lubang yang digerudi sekurang-kurangnya sebesar diameter mata alat campur 0.1 mm pada setiap sisi;
- bahan kerja yang ditinggalkan oleh atur cara yang mendahuluinya adalah terbuka di bawah cakera mata alat, sehingga ke aras yang dimasuki;
- kon pada hujung gerudi hanya diambil kira di tempat ia lebih lebar daripada cakera itu.

Lubang yang tidak terbukti tidak sekali-kali dianggap sebagai ruang kosong. Apabila tiada lubang terbukti (tiada Drill yang mendahului, gerudi terlalu sempit, lubang yang berhenti di atas aras itu, mata alat yang tidak boleh memotong di tengah, kedudukan 3+2), kaedah Entry yang anda pilih kekal digunakan, dan nota pada laluan alat menyatakan sebabnya.

- **2D Pocket:** lubang terbukti yang membolehkan pemotongan bergerak keluar daripadanya akan digunakan; setiap aras membuat terjunan ke dalamnya.
- **Slot:** lintasan itu dibelah pada titiknya yang paling hampir dengan lubang: pemotongan bahagian ekor dibuat ke hadapan, kemudian pemotongan bahagian kepala dibuat secara songsang selepas kemasukan baharu melalui lubang itu. Alur berdasar bulat (**Floor radius** melebihi 0) belum membaca lubang dan menyatakannya dengan menyebut namanya.
- **2D Adaptive:** pelan Spiral berkembang dari lubang itu, dengan cakera mata alat sebagai lubang gereknya, dan setiap aras membuat terjunan ke dalamnya tanpa heliks dan tanpa tanjakan. Ini memerlukan lubang yang terbukti terbuka sehingga ke aras pemotongan terakhir, pusat yang berada sekurang-kurangnya 0.05 mm di dalam kawasan pusat pemotong, mata alat yang boleh memotong di tengah dan **Pass starts at** Auto. Pemesinan baki, kaedah Trochoidal dan item **Do not touch** belum membaca lubang, dan setiap satunya menyatakan demikian dalam nota.
- **3D Pocket:** pada susunan aras biasa, setiap aras membuat terjunan ke dalam lubang yang terbuka sehingga ke satah aras itu, yang pusatnya terletak di dalam kawasan pusat pemotong bagi aras itu, dan yang daripadanya satu perentas di dalam kawasan tersebut sampai ke pelan tanpa melintasi laluan yang dirancang. **Pass starts at** Inside atau Outside, serta aras yang dilayani oleh pelan HSM, mengekalkan kemasukan masing-masing.

**Titik kemasukan yang ditaip (2D Pocket).** Lubang yang tidak dibuat oleh mana-mana Drill boleh dinyatakan secara manual, melalui MCP `edit_operation` dengan `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` dan `hole_exists`). Titik itu diterima hanya dengan pilihan jelas `hole_exists: true`, yang menyatakan bahawa lubang itu benar-benar ada, dan hanya pada 2D Pocket yang kemasukan pra-gerudinya dihidupkan. Tanpa pilihan itu, pada jenis lain, atau dengan nombor yang tidak boleh digunakan, ia ditolak dengan mesej yang menyebut namanya. Semasa penjanaan, titik itu ditolak dengan menyebut nombor-nombornya apabila diameternya kurang daripada diameter mata alat campur 0.1 mm pada setiap sisi, apabila pusatnya berada di luar kawasan yang menerima pemotongan oleh poket itu, apabila `bottom_z` berada di atas potongan paling dalam, apabila poket itu berkedudukan 3+2, atau apabila turus terjunannya memasuki zon larangan **Do not touch**. Titik yang lulus menyertai lubang daripada operasi Drill yang mendahului; laluan alat mempunyai satu nota yang menamakan titik itu dan menyatakan bahawa ia bergantung pada pilihan anda, kerana tiada operasi yang membuktikannya. Menyunting titik itu menjadikan laluan alat lapuk.

## 2D Adaptive

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Pandangan atas laluan poket bergelung dengan penglibatan jejarian yang kecil.](../../../operation-paths.svg#Adaptive2D)

**Untuk:** larikan kasar pada poket dengan beban sisi yang tetap pada mata alat, supaya ia boleh memotong dengan lebih dalam dan lebih laju daripada yang dibenarkan oleh langkah sisi tetap. Pilihnya berbanding Pocket untuk bahan keras atau larikan kasar yang dalam; ia menggunakan mekanisme Pocket dengan jarak antara laluan ditetapkan oleh beban.

**Pilihan geometri:** sama seperti Pocket. Pada profil DXF, pilihan dan penolakan 2D Pocket terpakai.

| Tab | Tetapan | Lalai |
|---|---|---|
| Laluan | Optimal load (% daripada D) | kira-kira 14.6 |
| Laluan | Basi pemesinan | 0 |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Lead in / Lead out | Kemasukan | Heliks, jejari 1 |

Adaptive dan Offset rings menjarakkan laluannya mengikut **Optimal load** x diameter mata alat, bukan mengikut langkah sisi. Panggilan MCP atau skrip yang menyatakan `stepover` untuk 2D Adaptive, atau untuk 2D atau 3D Pocket pada Adaptive atau Offset rings, ditolak dengan mesej yang menyebut namanya: tetapkan `optimal_load` (langkah sisi / diameter mata alat, paling banyak 0.5) dan jangan sertakan `stepover`. Langkah sisi yang disimpan oleh panggilan terdahulu tidak ditolak.

Kemasukan heliks dikekalkan cukup landai supaya pusingan pertama selepasnya kekal dalam had beban perancang. Pic yang lebih curam ditahan pada had itu, dan laluan alat menyatakannya ("adaptive: helix pitch held at ... mm"). Apabila had itu memerlukan lebih banyak pusingan daripada yang boleh dihantar oleh pascapemproses untuk satu heliks, poket ditolak dengan mesej yang menamakannya; gunakan kemasukan tanjakan atau terjun, atau aras yang lebih dalam.

Larikan pembersihan Trochoidal bagi 2D dan 3D Adaptive disemak terhadap had penglibatan pemotong. Jika larikan pembersihan mengambil lebih daripada had itu, larikan itu dengan sendirinya memotong secara berperingkat mengikut kedalaman, dan laluan alat memaparkan amaran nasihat yang bernama.

Apabila **Entry positions (pre-drilled)** dihidupkan, pelan Spiral boleh bermula di lubang gerudi yang telah dibuktikan daripada operasi Drill (gerudi) yang terdahulu dalam persediaan itu; lihat [Kemasukan pragerudi](#pre-drilled-entry).

**Method** memilih Spiral atau Trochoidal. Trochoidal mengikut lorong tengah poket, termasuk cabang selari di sekeliling pulau, kemudian membersihkan sudut. Dengan **Method = Trochoidal**, kawalan tambahan berikut dipaparkan:

| Tab | Tetapan | Lalai |
|---|---|---|
| Laluan | Penglibatan maksimum | 90 darjah; langkah ke hadapan diketatkan untuk mengekalkan had ini |
| Laluan | Lebar gelung | Semua ruang yang ada; sebagai pilihan, hadkan jalur yang disapu oleh pusat gelung |
| Laluan | Gerakan balik | Auto: microlift 0.3 mm jika ketinggian kelegaan mengizinkan, jika tidak Retract |
| Laluan | Ketinggian microlift | 0.3 mm apabila Microlift dipilih |
| Kadar suapan | Kadar suapan balik | Kadar suapan pemotongan; sebagai pilihan, nyatakan kadar suapan lain |

Penglibatan maksimum mesti lebih daripada 0 dan tidak melebihi 180 darjah. Lebar gelung yang dinyatakan mesti positif; saluran yang tersedia mengehadkan lebar sebenarnya. Microlift yang melebihi ketinggian kelegaan ditolak. Pilih Retract apabila gerakan balik mesti naik lebih tinggi. Kawalan ini tidak terpakai pada Spiral.

**Pass starts at** (tab Passes) menetapkan tempat setiap aras bermula. Ia pilihan yang sama seperti pada 2D Offset:

- **Auto** ialah pelan pemotongan yang selama ini digunakan oleh 2D Adaptive.
- **Outside** bermula di tepi luar kawasan dan bergerak ke dalam. Jika kawasan itu melepasi tepi bahan kerja dengan ruang yang cukup untuk kemasukan di ruang kosong, pelan suai membuat pemotongan pada jalur itu dari ruang kosong ke arah dalam dan berakhir pada dinding bahagian. Jika tidak (contohnya sempadan pengurung Outside yang berhenti di tempat mata alat menyentuh bahan kerja, atau poket tertutup), gelang Offset membuat pemotongan pada kawasan itu dari tepi luarnya ke dalam, dan nota operasi menyatakannya.
- **Inside** bermula di tengah poket tanpa pulau dan mengembang keluar ke dindingnya (pelan suai). Kawasan yang mempunyai pulau atau bahagian di dalamnya dibuat pemotongan dengan gelang Offset dari dinding pulau atau bahagian ke arah luar, dan nota menyatakannya.

Kaedah Trochoidal tidak mempunyai urutan gelang: ia menolak Inside dan Outside.

**Do not touch** (tab Geometry, **Boundaries**): sama seperti 2D Offset, dengan kedua-dua kaedah. 2D Adaptive merancang satu kawasan untuk semua aras, jadi kawasan larangannya meliputi setiap aras dari permukaan dasar hingga ketinggian kelegaan. Di sebelah item dilindungi yang lebih rendah daripada bahagian atas pemotongan, ia meninggalkan lebih banyak bahan kerja daripada 2D Offset, yang mengelakkan kawasan larangan aras demi aras.

**Penolakan lazim:** sama seperti Pocket. Dengan **Method = Trochoidal**, **Pass starts at** selain Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Pandangan atas larikan ofset sepusat di dalam poket.](../../../operation-paths.svg#Offset2D)

**Untuk:** larikan kasar pada poket dalam gelang sepusat dari sempadan ke arah dalam dengan langkah sisi yang tetap. Pilihnya berbanding Adaptive apabila corak ofset yang sekata dikehendaki dan bukannya beban yang malar.

**Pilihan geometri:** sama seperti Pocket. **Tetapan:** Langkah sisi 3, Kedalaman pemotongan (Stepdown) 5, Bahan kerja untuk ditinggalkan 0, Kemasukan heliks berjejari 1.

Pada profil DXF, 2D Offset menerima pilihan geometri yang sama seperti 2D Pocket.

**Isu yang diketahui dalam 0.26.0:** **Inside** dan **Outside** pada 2D Offset boleh menghasilkan pemotongan linear bertanjakan dan angkatan mata alat, bukannya gelang aras yang dimaksudkan. Periksa laluan alat ini sebelum menjalankan pascapemproses; gunakan **Auto** jika perkara ini menjejaskan kerja. Nota keluaran ini terpakai sehingga binaan yang mengandungi pembaikan dikeluarkan.

**Pass starts at** (tab Passes) menetapkan tempat setiap aras bermula:

- **Auto** membuat pemotongan pada gelang poket tertutup dari tengah kawasan ke arah luar. Inilah urutan pemotongan yang selama ini digunakan oleh 2D Offset. Di sekeliling bahagian, **Auto** memilih Inside atau Outside (lihat di bawah).
- **Outside** bermula di tepi luar kawasan dan bergerak ke dalam. Setiap gelang berada satu langkah sisi ke dalam daripada gelang sebelumnya. Dinding bahagian dipotong paling akhir. Dengan sempadan pengurung Outside, tepi luar ialah tepi bahan kerja: setiap aras bermula di luar bahan kerja dan berakhir pada dinding bahagian. Gunakannya untuk mengelakkan alur selebar penuh mata alat dalam bahan kerja.
- **Inside** bermula di dinding bahagian atau pulau dan bergerak ke luar. Setiap gelang mengikut dinding, dan tepi luar dipotong paling akhir.
- Apabila gelang ofset daripada dua cuping bercantum, gelang itu tidak lagi membuat pemotongan selebar penuh pada cantuman tersebut.
- Sesetengah pemotongan masih mengambil selebar penuh mata alat. Laluan alat kemudian memaparkan amaran **Pass start** yang menamakan kes itu:
  - **Outside** pada poket tertutup: gelang pertama bergerak di sepanjang dinding poket.
  - **Inside** pada sempadan pengurung Outside: gelang pertama bergerak di sepanjang dinding bahagian.
  - **Inside** di sekeliling pulau: gelang pertama bergerak di sepanjang dinding pulau.
  - Tempat yang lebih sempit daripada mata alat campur satu langkah sisi, atau bahan kerja yang tidak dicapai oleh tepi permulaan.
- Bahan di dalam lubang (lubang gerek pada bos berongga, bahan kerja di dalam bahagian berbentuk gelang) bermula dari tepinya sendiri. Dengan **Inside**, ia tidak mempunyai lubang untuk dijadikan tempat bermula, jadi pemotongan dibuat dari tengah ke arah luar, seperti cara **Auto** memotongnya, dan nota menyatakannya.
- Jika gelang dari sisi permulaan akan meninggalkan bahan yang tidak dipotong, pemotongan kawasan itu dibuat mengikut urutan **Auto** sebagai ganti, dan amaran **Pass start** menyatakan berapa luas kawasan yang akan ditinggalkan oleh gelang itu.

Apabila kawasan itu mengelilingi bahagian (sempadan pengurung Outside), Auto, Inside dan Outside membuat pemotongan pada gelang yang sama. Gelang itu ialah ofset bahagian, yang dipangkas kepada kawasan yang boleh dicapai oleh pusat mata alat. Apabila gelang dari dua sisi bahagian bercantum, gelang pengisi dengan langkah yang lebih kecil memotong jalur di antaranya. Pilihan itu hanya mengubah sisi permulaan dan urutan gelang:

- **Inside** membuat pemotongan pada dinding bahagian dahulu dan bergerak ke luar.
- **Outside** membuat pemotongan pada gelang yang sama dalam urutan yang bertentangan. Tepi luar didahulukan dan dinding bahagian paling akhir. Tiada gelang yang berhenti pada dinding bahagian.
- **Auto** memilih Outside apabila bahan kerja diketahui dan seluruh keliling tepi luar kawasan berada di ruang kosong. Dalam setiap kes lain, ia memilih Inside.

Setiap pemotongan selebar penuh mata alat dinamakan pada laluan alat. Baca nota ini sebelum anda menjalankan pascapemproses.

**Start** dan **Exit** (kumpulan Entry and exit) menetapkan tempat setiap aras masuk dan keluar. Klik **Type X Y** dan taip X dan Y model, atau klik **Pick start** atau **Pick exit** dan kemudian klik port pandangan.

- Gelang pertama setiap aras bermula pada titiknya yang paling hampir dengan titik permulaan. Terjun, heliks atau tanjakan turun di situ. Kemasukan Arc turun di ruang kosong di luar bahan kerja, dan lengkoknya bertemu gelang di situ. **Pass starts at** memilih gelang yang pertama.
- Gelang terakhir setiap aras diteruskan hingga ke titiknya yang paling hampir dengan titik keluar, dan mata alat diangkat di situ.
- Sesuatu titik boleh berada sehingga 1.5 kali diameter mata alat dari gelangnya. Titik yang lebih jauh, atau kemasukan yang tidak muat di situ, ditolak dengan mesej yang menamakannya. Titik itu tidak dialihkan.
- 2D Offset yang dicondongkan (3+2) tidak menerima titik ini.

**Approach distance** (tab **Lead in / Lead out**, kumpulan **Approach**) terpakai apabila **Pass starts at** ialah **Inside** atau **Outside**. Ia ialah jarak di luar tepi bahan kerja, iaitu tempat mata alat turun ke kedalaman pemotongan, di ruang kosong, sebelum ia bergerak masuk ke pemotongan pertama. Nilai lalainya 2 mm, dan sifar dibenarkan. Baris ini disembunyikan untuk Auto. 2D Pocket dan 2D Adaptive mempunyai baris yang sama. Satu suntingan ialah satu langkah buat asal, dan fail projek menyimpan nilai itu. Ejen menetapkannya sebagai `links.approach.approach_distance` dengan `edit_operation` atau `add_operation`. Nilai negatif ditolak dengan mesej yang menamakannya: "the approach distance outside the stock must be zero or a positive length in mm" (jarak hampiran di luar bahan kerja mestilah sifar atau panjang positif dalam mm).

**Pautan gelang dalam satah dan angkatan yang dinamakan:** bagi larikan gelang Waterline dan Offset di sekeliling bahagian (pada 2D Offset, 2D Pocket dan sandaran gelang 2D Adaptive) dengan **Pass starts at** ditetapkan kepada **Inside**, **Outside** atau **Auto**, gelang kekal pada kedalaman dan dipautkan dalam satah pemotongan. Pada **Inside** dan **Outside**, apabila tepi bahan kerja berada berhampiran dinding bahagian yang melengkung, CamCraft membaca dinding bahagian itu sebagai satu dinding (menggunakan toleransi sempadan 10 um yang meliputi perbezaan akibat perataan lengkok pada kedua-dua belah) dan bukannya memecahkannya kepada rentangan dinding yang sangat kecil; ini mengelakkan mata alat daripada diangkat merentasi bahagian ke rentangan yang sangat kecil dan terjun ke dalam bahan di situ. CamCraft membuktikan sama ada suatu perentas lurus pada kadar suapan melalui ruang kosong atau bahan yang sudah dipotong, atau suatu pergerakan di sepanjang tepi kawasan dalam lingkungan **Max stay-down distance** yang tidak memotong pada lebar penuh mata alat. Mata alat diangkat hanya apabila tiada pautan dalam satah dapat dibuktikan, mengikut **Lead in / Lead out > Linking > Between passes**: ia diangkat ke ketinggian kelegaan apabila **Between passes** ialah **Clearance plane**, atau ke satah tarik balik apabila **Between passes** ialah **Retract plane** atau **Keep down**. Angkatan dikumpulkan mengikut sebab dan satah. Setiap kumpulan menambah satu nota yang menamakan satah (`the tool lifted to the clearance height` atau `the tool lifted to the retract plane`), bilangan angkatan, kedudukan angkatan pertama dan sebabnya (keluar dari kawasan yang lapang, terkena lekapan Do not touch, merentasi pemotongan yang dirancang, memotong bahan kerja yang belum dipotong pada lebar penuh mata alat, melebihi jarak maksimum kekal di bawah, atau tiada kawasan yang disahkan). Poket tertutup, baris Zigzag dan pilin Adaptive mengekalkan pautannya yang terdahulu.

**Kemasukan Arc dalam ruang kosong:** pada larikan gelang di sekeliling bahagian dengan **Pass starts at** ditetapkan kepada **Inside** atau **Outside** (atau **Auto** setelah diselesaikan), memilih **Entry > Type = Arc** memberikan kemasukan **Arc** yang terjun di ruang kosong di luar kotak bahan kerja sejauh jejari mata alat tambah **Approach distance**, turun pada kadar suapan ke kedalaman pemotongan, dan bergerak dalam satah pemotongan ke gelang pertama dengan lengkok G17 yang tangen. Lalai **Arc radius** ialah diameter mata alat (`Auto`) dan lalai **Arc sweep** ialah 90 darjah (`Auto`, sehingga 90 darjah); jika jejari nominal tidak muat, CamCraft mencuba sehingga empat pembahagian dua berturut-turut dan menambah nota apabila ia menggunakan jejari yang lebih kecil. Jejari nominal dan empat jejari yang lebih kecil ini memberikan paling banyak lima percubaan. Apabila tiada kemasukan dari ruang kosong yang muat pada **Outside** dengan **Arc**, penjanaan menolak dengan mesej yang menamakan sebabnya (`entry refused: no air room for an Outside entry...`) dan bukannya beralih kepada heliks atau tanjakan; pada kemasukan semula selepas angkatan ke atas bahan, ia mencuba majuan dari ruang kosong dahulu, kemudian terjun ke dasar yang sudah dipotong pada kedalaman itu, dan menolak dengan mesej yang menamakan sebabnya jika kedua-duanya tidak muat. Ruang kosong itu ditentukan oleh seluruh siluet bahan kerja yang dilihat di sepanjang mata alat, jadi bebibir nipis pada bahan kerja daripada model turut diambil kira: 2D Offset, dan 2D Adaptive yang beralih kepada gelangnya, tidak sekali-kali turun menembusinya. Apabila tiada majuan dari ruang kosong yang sampai ke bahagian melepasi bebibir itu, aras tersebut ditolak dengan mesej yang menamakan sebabnya ("no air room for an Outside entry"). Bebibir sebelah yang lebih lebar daripada jasad ditolak untuk **Outside**, dan 2D Offset pada **Auto** berhampiran bebibir sedemikian turut menolak, tanpa beralih kepada Inside. Pada **Inside** dengan **Arc**, apabila tiada kemasukan dari ruang kosong yang muat, CamCraft menggunakan pengganti Helix atau Ramp yang dinamakan (amaran nasihat `entry_stand_in`) atau menolak dengan mesej yang menamakan sebabnya jika kedua-duanya tidak muat.

**Amaran terjun pengganti:** pada 2D Pocket dan tangga aras satah yang lain, apabila kemasukan yang dipilih (heliks, tanjakan atau lengkok) tidak muat pada sesuatu aras, terjun paksi pada kadar suapan terjun menggantikannya. Operasi itu kemudian membawa satu amaran nasihat (`stand_in_dive` melalui MCP) yang mengira bilangan aras dan menamakan gerakan pertama; nota laluan alat menamakan tempat setiap terjun berlaku. Sebelum ini, hanya nota yang menyatakannya. Pascapemprosesan tidak ditahan, kerana pemotongan masih disahkan. Gunakan jejari heliks, sudut tanjakan atau jejari lengkok yang lebih kecil, atau kawasan yang lebih luas, supaya kemasukan yang dipilih muat, dan gunakan mata alat yang boleh memotong secara terjun jika anda mengekalkan pengganti itu.

**Pertukaran automatik kepada Arc pada 2D Offset:** menukar **Pass starts at** daripada **Auto** kepada **Inside** atau **Outside** semasa **Entry > Type** masih lalai **Helix** akan menukar **Entry** kepada **Arc** secara automatik apabila anda memilih **Apply** atau **Generate** (satu langkah Undo memulihkan kedua-dua **Auto** dan **Helix**). Pertukaran yang sama terpakai pada `add_operation` dan `edit_operation` MCP apabila `"entry"` ditinggalkan. CamCraft mengekalkan kemasukan pilihan anda apabila `"entry"` ditetapkan secara jelas dalam panggilan MCP yang sama, apabila resipi pemotongan digunakan, apabila **Plunge** atau **Ramp** sudah dipilih, apabila anda bertukar kembali kepada **Auto**, atau apabila anda memilih **Helix** semula selepas beralih kepada **Inside** atau **Outside**.

**Kemasukan Helix, Ramp atau Plunge yang dipilih secara jelas:** keempat-empat jenis kemasukan (**Plunge**, **Ramp**, **Helix** dan **Arc**) kekal boleh dipilih pada **Lead in / Lead out > Entry > Type**. Apabila **Pass starts at** ialah **Inside** atau **Outside** dan anda mengekalkan **Helix**, **Ramp** atau **Plunge**, CamCraft menjalankan kemasukan terpilih itu seperti yang dipilih (tiada sandaran tanjakan jalan mati automatik), memaparkan syor Arc betul-betul di bawah **Type** pada halaman **Lead in / Lead out** bagi **2D Offset**, dan mengeluarkan satu amaran nasihat yang tidak menyekat semasa penjanaan (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Pascapemprosesan tidak ditahan kerana amaran nasihat ini setelah pemotongan disahkan.

**Do not touch** (tab Geometry, **Boundaries**): pilih muka atau rantaian tepi untuk dilindungi daripada setiap pemotongan, terjun, tanjakan, heliks, pautan kekal di bawah dan pautan pergerakan pantas merentasi seluruh pemasangan mata alat (bahagian pemotong beralur (flutes), batang dan pemegang alat). **Clearance** menetapkan jarak selamat 3D tambahan selain **Stock to leave**. Muka dan tepi yang dilindungi kekal diserlahkan dalam port pandang semasa operasi itu dipilih.

**Perubahan fail yang tidak serasi:** operasi yang dilindungi memerlukan format projek versi 73. Binaan lama yang hanya menyokong versi 72 atau lebih awal menolak fail yang lebih baharu itu. Ia tidak boleh membukanya dengan mengabaikan perlindungan. Projek lama dimuatkan tanpa sebarang pilihan yang dilindungi. Simpan salinan lama jika anda perlu kembali kepada binaan lama.

**Penolakan lazim:** sama seperti Pocket; memilih item yang sudah ada dalam pilihan pemesinan operasi itu atau sempadan Include; atau tidak meninggalkan ruang pemotongan yang selamat di sekeliling item yang dilindungi.

## Slot

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Pandangan atas larikan lurus antara titik hujung alur.](../../../operation-paths.svg#Slot)

**Untuk:** alur lurus dengan lebar tertentu antara dua titik. Alur itu ditaip masuk atau diisi daripada geometri alur sesuai yang dipilih; **Detect pockets / slots** boleh mewujudkannya di sepanjang garis tengah alur yang dikenal pasti.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometri | Lebar alur | 4 |
| Geometri | Lanjutan melepasi A / Lanjutan melepasi B | 0 / 0 |
| Geometri | Jejari dasar | 0 (dasar rata) |
| Laluan | Jarak sisi antara laluan / Basi pemesinan | 3 / 0 |
| Laluan | Laluan bermula di | Auto (tetap) |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Lead in / Lead out | Kemasukan | Plunge, jejari heliks 1 |

Slot memotong satu larikan berterusan pada setiap kedalaman. Ia mengikut garis tengah apabila lebar pemotongan sama dengan diameter mata alat. Pemotongan yang lebih lebar menyambungkan baris-baris dan diakhiri dengan satu pusingan di sepanjang dinding.

**Garis tengah melengkung daripada profil DXF.** Pilih satu rantaian terbuka yang terdiri daripada garisan dan lengkok tangen. Hujung alur diisi daripada hujung rantaian, dan lebar yang ditaip kekal digunakan. Slot dan Trochoidal slot mengikut rantaian itu, dan kawasan pemesinan ialah saluran yang disapu oleh lebar tersebut di sepanjangnya. Yang berikut ditolak dengan mesej yang menamakan masalahnya: bucu tajam dalam rantaian ("the picked centerline has a sharp corner"), lengkok yang lebih ketat daripada separuh lebar alur ("the picked centerline bends at a radius of ..."), dan alur yang lebih sempit daripada mata alat. Pada garis tengah melengkung, lanjutan hujung, dasar bulat, pilihan titik mula atau keluar, kemasukan pragerudi dan pusingan lengkok di hujung baris belum tersedia lagi. Pada lenturan, Trochoidal slot boleh menolak gelung yang memenuhi seluruh saluran ("the centre line turns too tightly for loops this wide"): tetapkan lebar gelung yang sedikit kurang daripada saluran.

Pada **Passes**, hidupkan **Arc turns at row ends** untuk membulatkan bucu tempat baris-baris alur bercantum. **Arc radius = tool radius** ialah tetapan automatik. Nyahtandakannya untuk memasukkan **Arc radius**. Alur satu baris tidak mempunyai pusingan untuk dibulatkan. Pada alur yang lebih lebar, baca nota laluan tentang bahan yang tertinggal akibat pembulatan.

Pada Face, 2D Contour dan Slot, pusingan lengkok dimatikan secara lalai. Jejari yang ditetapkan secara jelas mestilah sekurang-kurangnya 0.01 mm dan paling banyak sama dengan jejari mata alat.

Medan A dan B berada dalam seksyen **Manual** tersendiri pada tab Geometry; Lebar alur dan baris lanjutan kekal di luar seksyen itu. Semasa tab Geometry dibuka pada operasi tersebut, tanpa apa-apa yang dipilih dan Properties kelihatan, port pandang menandakan A dan B dengan pangkah dan melukis garisan di antara keduanya. Tanda itu mengikut setiap suntingan sebelum anda memilih Apply. Ia untuk paparan sahaja; suntingan yang disahkan ialah perubahan parameter yang boleh dibuat asal.

**Semakan lebar dan basi semasa menyunting:** menukar **Slot width**, **Stock to leave** atau **Floor radius** akan menyemak kemuatan mata alat apabila anda mengesahkan suntingan (dalam aplikasi pada **Apply** dan melalui `edit_operation` MCP), dan dokumen dibiarkan tidak berubah jika mata alat tidak dapat muat. Ruang yang tersedia ialah `width - 2 * stock_to_leave`; pemotongan garis tengah lebar penuh dengan diameter mata alat sama dengan ruang itu dibenarkan, dan sebarang mata alat yang lebih lebar ditolak dengan mesej yang menamakannya (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, atau `no tool fits - make the stock to leave smaller` apabila `width - 2 * stock_to_leave <= 0`). Menyunting medan yang tidak berkaitan seperti kadar suapan atau ketinggian pada alur sempit sedia ada masih berjaya, supaya operasi lama kekal boleh disunting.

**Penolakan lazim:** "slot is narrower than the tool" (alur lebih sempit daripada mata alat); "slot width must be positive" (lebar alur mestilah positif); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (lebar mata alat '...' ialah ... dan lebar alur ialah ...: pilih mata alat dengan lebar ... atau kurang).

**Floor radius** menghasilkan alur berdasar bulat (lurah berjejari), yang dipotong dengan pengisar hujung bebola. Sifar bermaksud dasar rata. Bottom Z ialah titik paling rendah pada dasar bulat: hujung bebola mencapainya pada garis tengah, dan pusat bebola berada satu jejari bebola di atasnya. Jejari dasar yang sama dengan jejari bebola memberikan satu laluan di sepanjang garis tengah pada setiap kedalaman. Jejari dasar yang lebih besar memberikan baris yang jaraknya antara satu sama lain tidak melebihi **Stepover**. Satu baris sentiasa berada pada garis tengah, dan baris-baris pada kedua-dua belah adalah cerminan antara satu sama lain. Setiap baris dipotong hingga kedalaman di mana bebola menyentuh dasar, dan mata alat naik ke ketinggian kelegaan di antara baris. Jarak sisi antara laluan yang lebih kecil meninggalkan rabung yang lebih rendah pada dasar. **Stock to leave** kekal pada dinding dan pada dasar bulat, diukur secara normal terhadap dasar.

Pada kedua-dua hujung, setiap baris bergerak pada kedalaman penuhnya hingga ke dinding hujung yang bulat. Oleh itu, keratan rentas bulat itu berterusan hingga ke dinding hujung: hujung dasar bukan bentuk kisaran (sfera). Gunakan operasi 3D jika bahagian itu memerlukan hujung sfera.

Ditolak dengan mesej yang menamakan puncanya: pengisar hujung bebola pada dasar rata (bucu dasar kekal tidak dipotong), pengisar hujung rata atau pengisar hujung rata dengan bucu berjejari pada dasar bulat, jejari dasar yang lebih kecil daripada jejari bebola, jejari dasar yang lebih kecil daripada separuh lebar alur, dan alur yang terlalu cetek untuk dasar bulatnya.

Apabila **Entry positions (pre-drilled)** dihidupkan, operasi Slot terjun ke dalam lubang yang dibuktikan terbuka oleh operasi gerudi (Drill) yang mendahuluinya dalam persediaan yang sama; jika tidak, kaedah Entry yang anda minta dikekalkan, dan satu nota menyatakan sebabnya. Lihat [Kemasukan pragerudi](#pre-drilled-entry).

**Extend past A** dan **Extend past B** meneruskan laluan melepasi setiap hujung, di sepanjang panjang alur. Nilai mestilah terhingga dan bukan negatif. Lanjutan masih melalui semakan bahagian. Lanjutan ke dalam bahan yang dikekalkan menghalang pascapemprosesan.

## Alur trokoid (Trochoidal slot)

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Pandangan atas gelung bertindih yang mara di sepanjang alur.](../../../operation-paths.svg#TrochoidalSlot)

**Untuk:** alur yang lebih lebar daripada mata alat, dibersihkan dengan laluan gelung kecil yang mengekalkan bahagian mata alat yang bersentuhan dengan bahan pada tahap rendah. Pilihnya berbanding Slot dalam bahan keras atau apabila pemotongan alur selebar penuh akan mengenakan beban berlebihan pada mata alat.

**Geometri:** ditaip masuk seperti Slot.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | A / B | (-20, 0) / (20, 0) |
| Geometri | Lebar alur | 16 |
| Geometri | Lebar gelung | Semua ruang yang ada (lebar tolak mata alat) |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Laluan | Langkah ke hadapan | 1 |
| Laluan | Penglibatan maksimum | 90 deg |
| Laluan | Gerakan balik | Microlift, ketinggian 0.3 (atau Retract) |
| Laluan | Jejari pelicinan | 1 |
| Laluan | Laluan bermula di | Auto (tetap) |
| Kadar suapan | Kadar suapan balik | 2 x kadar suapan pemotongan |

Pada setiap kedalaman, mata alat membuka lubang gerek kemasukan dan memotong gelung bertindih di sepanjang alur. Gerakan balik Microlift menyusuri semula lengkok yang baru dipotong pada Z yang sedikit lebih tinggi. Pemotongan mara mengikut urutan ini supaya setiap gelung bermula daripada bahan yang telah dibersihkan oleh pemotongan sebelumnya.

**Langkah ke hadapan yang paling panjang.** Di antara dua gelung, rabung kecil kekal pada dinding, dan celah dari lubang gerek kemasukan ke gelung pertama lebih lebar lagi: pada saluran yang lebar, celah itu lebih lebar daripada satu jejari mata alat. Operasi ini menolak langkah ke hadapan yang rabungnya lebih tinggi daripada 6.7 % diameter mata alat (0.67 mm untuk mata alat 10 mm) dan menamakan langkah paling panjang yang muat. Langkah sebanyak satu jejari mata alat muat dalam saluran sempit; saluran lebar memerlukan langkah yang lebih pendek, dan dalam saluran yang sangat lebar tiada langkah ke hadapan yang muat - mesej penolakan menamakan mata alat yang lebih besar, atau Pocket atau Adaptive. Had lalai 90 darjah bagi bahagian pemotong yang bersentuhan dengan bahan memendekkan langkah yang lebih panjang daripada yang dibenarkan oleh had itu. Satu nota menyatakan rabung itu apabila kontur kemasan akhir berbaloi dilakukan.

**Penolakan lazim:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (saluran terlalu sempit untuk mata alat membuat gelung; potong sebagai Slot biasa); "a loop width of ... leaves the channel" (lebar gelung itu terkeluar dari saluran); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (langkah ke hadapan meninggalkan jalur yang tidak dapat dicapai oleh mata alat; hukum rabung hanya dipenuhi pada langkah tidak melebihi had yang dinyatakan; dalam saluran yang sangat lebar, gunakan mata alat lebih besar, atau Pocket atau Adaptive untuk pemotongan); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (microlift itu akan membuat gerakan balik pada kadar suapan di atas satah kelegaan; gunakan gerakan balik Retract untuk melompat lebih tinggi).

<a id="slot-undercut"></a>

## Potongan bawah alur (Slot Undercut)

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Pandangan keratan pemotong yang turun di luar dinding, bergerak pada kadar suapan ke sisi di bawah bumbung dan keluar semula.](../../../operation-paths.svg#SlotUndercut)

**Untuk:** bahagian alur yang lebih lebar di bawah berbanding di mulutnya: alur-T, alur kunci (keyseat), ekor merpati, lurah potongan bawah bulat. Kepala pemotong lebih lebar daripada lehernya, jadi ia tidak boleh turun ke dalam alur dari atas. Ia turun di luar dinding, bergerak pada kadar suapan ke sisi masuk ke dalam alur pada kedalaman, membuat setiap pemotongan laluan di situ, bergerak keluar semula pada kadar suapan melalui jalan yang sama, dan barulah naik.

**Mata alat:** pemotong alur-T, alur kunci (keyseat), ekor merpati atau lollipop. Dalam pustaka data mata alat, diameter ialah diameter kepala, panjang bahagian pemotong ialah tinggi kepala, dan diameter serta panjang batang ialah diameter serta panjang leher. Sudut hujung pemotong ekor merpati ialah sudut antara muka bawahnya dengan rusuknya (60 untuk ekor merpati 60 darjah). Panjang bahagian pemotong lollipop berakhir di tempat leher bertemu bebola.

**Geometri:** ditaip masuk. A dan B ialah hujung garis tengah alur. Bulge 0 ialah alur lurus; sebarang nilai lain menjadikan garis tengah satu lengkok dari A ke B (tangen bagi suku sudutnya, positif lawan arah jam).

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | A / B | (-20, 0) / (20, 0) |
| Geometri | Bulge | 0 (lurus) |
| Geometri | Lebar potongan bawah | 20 |
| Geometri | Jarak masuk awal | 15 |
| Geometri | Lebar alur leher | 0 (tiada apa-apa di atas leher) |
| Ketinggian | Bottom Z | dasar potongan bawah (hujung pemotong) |
| Laluan | Jarak sisi antara larikan | 3 |

Lebar potongan bawah diukur pada titik paling lebar pemotong: bibir pemotong alur-T atau alur kunci (keyseat), bucu hujung pemotong ekor merpati, khatulistiwa lollipop. Laluan pertama bergerak pada garis tengah. Setiap pasangan laluan selepasnya melebarkan potongan bawah sebanyak jarak sisi antara laluan.

**Jarak sisi antara laluan yang paling lebar.** Slot Undercut (potongan bawah alur) menolak jarak sisi antara laluan yang meninggalkan jalur di antara dua laluan. Pemotong alur-T atau alur kunci (keyseat) membersihkan bahagian rata pada dasarnya: diameter kepalanya tolak dua jejari selekoh, jadi pemotong 10 mm dengan jejari selekoh 1 mm menerima paling banyak 8 mm. Pemotong ekor merpati membersihkan hujung sempit kepalanya: pemotong ekor merpati 20 mm, 60 darjah dengan kepala setinggi 5 mm menerima paling banyak 14.226 mm. Lollipop menerima paling banyak sebesar diameter bebolanya; bebola meninggalkan rabung pada dasar, dan satu nota menyatakannya apabila rabung itu tinggi. Alur yang terlalu sempit untuk menghasilkan jalur menerima sebarang jarak sisi antara laluan.

Jarak masuk awal ialah jarak dari A, ke belakang di sepanjang garisan alur, hingga ke titik tempat pemotong turun dan naik. Letakkan titik itu di luar bahan kerja, atau di dalam poket yang telah dipotong oleh operasi terdahulu.

Potong dahulu alur untuk leher dengan operasi Slot, dan berikan lebarnya sebagai lebar alur leher. Alur ekor merpati atau alur kunci (keyseat) yang terbuka di atas tidak memerlukan alur leher.

**Semakan yang menahan pascapemprosesan:** pergerakan Z semasa bahan berada di dalam atau di atas kepala pemotong ("moves the undercut cutter in Z with material in or over its head", iaitu menggerakkan pemotong potongan bawah dalam Z dengan bahan di dalam atau di atas kepalanya); leher atau pemegang alat berada dalam bahan di atas kepala ("shank/ holder ... collides with the uncut stock", iaitu batang atau pemegang alat berlanggar dengan baki bahan yang belum dipotong), iaitu akibat daripada alur leher yang tiada atau terlalu sempit; kepala atau leher berada di dalam bahagian.

**Penolakan lazim:** "entry slot ... mm is too narrow for the ... mm cutter neck" (alur kemasukan terlalu sempit untuk leher pemotong); "undercut width ... mm is narrower than the ... mm cutter head" (lebar potongan bawah lebih sempit daripada kepala pemotong); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (jarak sisi antara laluan meninggalkan jalur yang tidak dapat dicapai oleh mata alat); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut membuat pemotongan dengan pemotong alur-T, keyseat, ekor merpati atau lollipop).

**Simulasi:** paparan bahan kerja membuang bentuk sebenar kepala dan leher, jadi potongan bawah kelihatan di bawah bumbungnya. Semakan atur cara yang dijalankan sebelum pascapemprosesan membaca bahan kerja dari atas dan membiarkan bahan kerja pada potongan bawah seperti asalnya; semakan di atas yang menilai potongan bawah itu sebagai gantinya.

## Trace

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Pandangan atas laluan alat garis tengah yang mengikuti rantaian yang dipilih.](../../../operation-paths.svg#Trace)

**Untuk:** menggerakkan pusat mata alat tepat di sepanjang tepi yang dipilih pada satu kedalaman: lurah, garisan gores, pemotongan di sepanjang rantaian. Tiada ofset mata alat dikenakan, jadi sebarang mata alat mengisar atau mata alat tirus boleh digunakan.

**Pilihan:** rantaian tepi, terbuka atau tertutup. **Tetapan:** Top Z, Bottom Z dan kedalaman pemotongan (Stepdown) 5 pada Heights, kadar suapan pada Feeds. Ia tidak mempunyai tab Passes. **Penolakan lazim:** "empty trace region" (kawasan surih kosong) apabila tiada apa-apa yang boleh digunakan dipilih.

Untuk menanda bahan kerja tanpa bahagian 3D, letakkan lakaran pada bahan kerja dan pilih profil, rantaian satu demi satu atau satu lapisan. Trace dan Engrave mengikuti rantaian terbuka dan tertutup serta mengekalkan lengkok bulat. Mata alat naik di antara lejang yang berasingan. Pengesahan menyemak tanda itu terhadap bahan kerja dan boleh menghalang pascapemprosesan jika pemotongan tidak selamat.

**Do not touch** pada **Geometry > Boundary > Boundaries** melindungi muka model atau rantaian tepi. Pilih **Pick protected**, selesaikan pemilihan, dan tekan **Apply**. Trace membelah larian pemotongan di sekeliling item yang dilindungi dan memeriksa kemasukan, angkatan serta gerakan penghubung pantas terhadap keseluruhan pemasangan mata alat. **Clearance** menambah jarak renggang; pemotongan yang terhalang sepenuhnya ditolak dengan menyebut namanya. Mesej penolakan menyebut setiap item dilindungi yang ditemui oleh mata alat, bukan hanya yang pertama, supaya anda boleh membetulkan semuanya sekali gus. Jangan letakkan item yang sama dalam pilihan pemesinan dan pilihan yang dilindungi.

Trace menerima **Start point** dan **Exit point**, yang ditaip dalam X dan Y model (baris yang sama seperti 2D Contour) atau ditetapkan melalui MCP `edit_operation`. Gelung yang paling hampir dengan titik permulaan disurih dahulu, bermula dari tempat titik itu bertemu dengannya; gelung yang paling hampir dengan titik keluar disurih terakhir, dan berhenti di tempat titik keluar bertemu dengannya. Pilihan titik hanya mengalihkan titik mula gelung tertutup dan urutan gelung, jadi pemotongannya sama seperti tanpa pilihan titik. Pilihan titik ditolak dengan menyebut namanya apabila ia di luar jangkauan (lebih daripada 1.5 diameter mata alat dari sesuatu gelung), apabila jaraknya sama dari dua tempat, apabila satu gelung tertutup tidak dapat memuatkan kedua-dua permulaan dan keluar, dan pada Trace yang condong atau Trace yang dipilih daripada lakaran.

## Engrave

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Pandangan atas laluan alat ukiran yang mengikut garis tengah penandaan.](../../../operation-paths.svg#Engrave)

**Untuk:** pergerakan di garis tengah yang sama seperti Trace, yang dinamakan untuk mengukir teks dan tanda dengan mata alat V. Pilih Engrave apabila kerja itu ialah penandaan, Trace apabila ia ialah lurah berfungsi; laluan alatnya sama.

**Pilihan dan tetapan:** seperti Trace.

**Do not touch** pada **Geometry > Boundary > Boundaries** juga terpakai pada Engrave. Pilih muka model atau rantaian tepi yang dilindungi dan tetapkan **Clearance** seperti pada Trace. Laluan alat meninggalkan sela di sekelilingnya dan memastikan seruling, batang dan pemegang alat tidak mengenainya, termasuk semasa kemasukan, angkatan dan gerakan penghubung pantas. Pemotongan yang tiada ruang selamat ditolak. Pilih **Apply** untuk mengesahkan pilihan.

Engrave menerima **Start point** dan **Exit point** seperti Trace, dengan jangkauan yang sama iaitu 1.5 diameter mata alat dan penolakan yang sama: pemotongan gelung yang paling hampir dengan titik permulaan dibuat dahulu, dari tempat titik itu bertemu dengannya, dan pemotongan gelung yang paling hampir dengan titik keluar dibuat terakhir. Pilihan titik yang digunakan bersama item **Do not touch**, pada Engrave daripada coretan lakaran atau pada Engrave condong (3+2) ditolak dengan menyebut namanya, bukan digugurkan. Tanpa pilihan titik, laluan alat tidak berubah.

<a id="typed-text"></a>

### Teks yang ditaip

Untuk mengukir nombor bahagian atau label, taipkannya pada halaman Engrave. Dalam senarai **Source**, pilih **New text…**. Satu borang dibuka di bawah baris Source: teks, tinggi huruf besar, jarak antara huruf, X dan Y bahan kerja serta sudut. **Pick on stock** mengisi X dan Y daripada satu titik pada bahagian atas bahan kerja. **Engrave this text** meletakkan teks itu sebagai profil pada bahagian atas bahan kerja dan menjadikannya Source bagi operasi ini, dalam satu langkah buat asal.

Borang itu menolak input yang sama seperti halaman Stock, dan menyebut setiap satunya: teks kosong, aksara tanpa glif (huruf kecil juga), tinggi atau jarak di luar had, atau tiada bahan kerja. Teks yang ditolak kekal dalam borang untuk anda betulkan.

Dengan teks yang ditaip sebagai Source, **Update text** mengubah profil itu dalam satu langkah buat asal. Tempat baharu bermaksud profil itu dialihkan; teks, tinggi atau jarak yang baharu membuat semula profil itu dengan nama yang sama. Profil itu ialah profil bahan kerja biasa: ia disenaraikan di bawah **Stock → Profiles**, dan operasi lain juga boleh menggunakannya. Kemas kini mengubahnya bagi setiap operasi yang menggunakannya, dan operasi tersebut perlu dijana semula. **Close text** menutup borang; **Edit text** membukanya semula. Borang itu mengetahui nilai teks yang dibuat dalam sesi ini; selepas projek dibuka semula, pilih **New text…** untuk membuat teks baharu.

## V-Carve

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Pandangan atas hujung mata alat V yang mengikut garis tengah garis bentuk yang dipilih.](../../../operation-paths.svg#VCarve)

**Untuk:** mengukir huruf, logo dan bentuk tertutup lain dengan kon mata alat V. Hujungnya mengikut garis tengah setiap garis bentuk yang dipilih dan turun sedalam yang sepadan dengan lebar bentuk di tempat itu, supaya kon menyentuh kedua-dua dinding serentak. Pilihnya berbanding Engrave apabila bentuk itu mempunyai lebar, bukan hanya satu coretan.

Garis tengah itu ialah **paksi medial**: pusat bulatan yang muat di dalam garis bentuk dan menyentuh dindingnya. Jejari setempat bulatan itu dan sudut terangkum mata alat V menentukan kedalaman hujung di bawah Top Z. Contohnya, mata alat V 90 darjah dalam coretan lurus selebar 2 mm memerlukan kedalaman kira-kira 1 mm (laluan alat mengekalkan sedikit kelonggaran dinding); coretan yang lebih sempit naik ke arah permukaan. **Bottom Z** pada **Heights** mengehadkan kedalaman itu. Jika Bottom Z hanya 0.5 mm di bawah Top Z, coretan ini mengekalkan lantai yang tidak dibersihkan melainkan **Flat clearing** pada **Passes** dihidupkan. Pilih garis bentuk tertutup dan mata alat V; mesej penolakan yang disenaraikan di bawah, tentang mata alat dan tentang ketinggian yang belum ditetapkan, menyebut perkara yang mesti dibetulkan.

**Mata alat:** pemotong kisar serong (mata alat V). Sudut hujungnya menentukan kon, dan serulingnya mesti meliputi pemotongan yang paling dalam.

**Pilihan:** garis bentuk tertutup. Mata alat V membuat pemotongan di dalamnya.

Dengan seluruh model sebagai sumber, mata alat V memotong di dalam perimeter luar yang dimiliki model pada Top Z. Gunakan model huruf sahaja untuk ini, dengan setiap lubang pada huruf (seperti pada O) terbuka hingga ke bahagian bawah model. Bahagian yang mempunyai huruf yang diukir padanya, atau yang mempunyai muka rata yang lebih rendah di sebelah perimeter luar, ditolak: ukiran itu akan memotong muka atasnya yang sudah siap. Pilih tepi ukiran itu sebagai ganti.

Dengan bahan kerja sebagai sumber, mata alat V memotong di dalam perimeter luar bahan kerja. Bahan kerja yang mengandungi bahagian sedemikian turut ditolak, apabila ukiran cukup dalam untuk mencapai bahagian itu. Perkara yang sama berlaku bagi bahagian dengan muka condong atau muka bulat di atas Bottom. Mesej itu menamakan bahagian tersebut. Untuk mengukir bahan kerja di atas bahagian sahaja, tetapkan Bottom di atas bahagian.

Pilihan pada bahan kerja, contohnya muka atasnya, mengikut peraturan yang sama apabila kawasan yang dipilih meliputi muka atas bahagian sedemikian, juga bagi bahagian yang dipilih di sebelah bahan kerja. Tepi ukiran, dan latar di sekeliling huruf timbul, diukir. Tetapkan Bottom kepada lantai ukiran, atau kepada latar itu: Bottom yang lebih dalam ditolak. Mata alat V juga mesti mengikut dinding ukiran. Apabila dinding lebih landai daripada sisi mata pemotong (flank) mata alat V, atau apabila muka yang curam berdiri dalam lekuk yang dipilih, V-Carve ditolak dan mesej memberikan kedalaman pemotongan. Mata alat V dengan sudut yang lebih lebar boleh mengikut dinding yang lebih landai. Apabila dua dinding bertemu pada bucu bahagian yang menghala ke dalam ukiran, kedua-duanya mesti lebih curam daripada flank. Tetapkan Top kepada ketinggian bahagian di sebelah perimeter luar yang dipilih: apabila bahagian lebih tinggi daripada Top di situ, flank mata alat V memotongnya, dan V-Carve ditolak.

Jejaring model, atau jejaring bahagian dalam bahan kerja, mesti menunjukkan sisi mana yang berada di luar. Jasad dengan faset yang dililit dalam kedua-dua arah, atau dengan cangkerang terbuka, ditolak, kerana ukiran di dalamnya boleh terlepas. Celah dalam jejaring yang lebih lebar daripada 0.005 mm menghasilkan cangkerang terbuka. Model dengan ruang kosong tertutup di atas Bottom turut ditolak. Baiki jejaring atau eksport semula model, atau pilih tepi ukiran. Perkara yang sama berlaku bagi pilihan pada bahan kerja yang meliputi muka atas bahagian sedemikian.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Top Z | bahagian atas model (kedalaman mula) |
| Ketinggian | Bottom Z | 2 di bawah Top Z (kedalaman maksimum hujung) |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Laluan | Flat clearing | mati |
| Laluan | Floor stepover | 0.25 (dipaparkan hanya apabila Flat clearing dihidupkan) |

Di tempat bentuk itu lebih lebar daripada kon pada kedalaman maksimum, hujung berhenti pada Bottom Z. Flat clearing kemudian membuat potongan rata pada lantai itu mengikut jarak sisi lantai; apabila ia dimatikan, tempat yang lebar mengekalkan bahan yang tidak dicapai oleh kon.

**Jarak sisi lantai yang paling lebar.** Flat clearing menolak jarak sisi lantai yang boleh meninggalkan rusuk setinggi kedalaman penuh. Hadnya ialah separuh daripada lebar potongan kon pada kedalaman maksimum: mata alat V 90 darjah sedalam 2 mm menerima paling banyak 1.990 mm. Hujung yang tajam meninggalkan rabung kecil pada setiap jarak sisi; satu nota menyebutnya apabila rabung itu tinggi.

**Penolakan biasa:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve membuat pemotongan dengan kon mata alat V - ia memerlukan pemotong kisar serong (mata alat V)); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (alur pemotong pada kon tidak cukup panjang untuk kedalaman maksimum V-Carve ini); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (jarak sisi lantai meninggalkan jalur yang tidak dapat dicapai oleh mata alat); "V-Carve needs Top of Part Z: set the height" (V-Carve memerlukan Z bahagian atas bahagian: tetapkan ketinggian); "this model has a flat floor ... mm under Top beside that outline" (model ini mempunyai lantai rata di bawah Top di sebelah perimeter luar itu); "this model closes a hole of that outline under Top" (model ini menutup lubang pada perimeter luar itu di bawah Top); "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" atau "that is wound inside-out" (model mempunyai jasad dengan lilitan faset dua arah, cangkerang terbuka, tepi yang dikongsi lebih daripada dua faset, tiada isi padu atau lilitan terbalik; juga ruang kosong tertutup di atas Bottom of Part Z: tetapkan Bottom di atasnya); "the picked recess has a steep finished face that the V-bit cannot follow" (lekuk yang dipilih mempunyai muka siap yang curam yang tidak dapat diikuti oleh mata alat V); "this part stands over Top of Part Z beside the picked area" (bahagian ini berdiri melebihi Top of Part Z di sebelah kawasan yang dipilih).

<a id="2d-chamfer"></a>

## Serong 2D

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Pandangan keratan kon mata alat serong yang terletak di sepanjang muka serong.](../../../operation-paths.svg#Chamfer2D)

**Untuk:** menyerong tepi atas dengan pemotong kisar serong dalam satu larikan: kon mata alat terletak pada muka serong. Pilihnya berbanding Deburr untuk serong dengan lebar yang ditetapkan pada tepi 2D.

**Pilihan:** tepi atau muka yang tepi atasnya diberi serong. Memerlukan mata alat tirus (serong) yang konnya sepadan dengan sudut itu.

Operasi Serong 2D yang tegak pada gelung tertutup dengan ofset hujung sifar menerima **Start point** dan **Exit point**, pada halaman operasi dan melalui MCP. Setiap gelung masih menerima pemotongan satu pusingan penuh mengikut arahnya sendiri, dengan kemasukan dan keluar pada titik sambungan yang dipilih. Apabila kedua-dua pilihan titik berada pada gelung yang berlainan, gelung permulaan dipotong dahulu dan gelung keluar terakhir. Dua tempat sambungan berasingan pada satu gelung, larian terbuka atau campuran, input lakaran, mata alat condong dan ofset hujung ditolak dengan menyebut namanya.

Pada persediaan tegak dengan bahan kerja, profil DXF yang diletakkan atau rantaian lakaran tertutup yang dipilih boleh memacu operasi tanpa model bahagian. **Auto** membaca susunan bersarang dalam setiap profil: gelung luar ialah tepi bonggol dan lubang ialah tepi lubang gerek. **Inside** dan **Outside** menggunakan sisi bahan yang ditentukan. Setiap rantaian yang dipilih mesti tertutup dan mengekalkan kawasan yang tidak kosong pada grid 0.000001 mm. Rantaian yang terbuka atau yang runtuh pada grid menyebabkan seluruh pemilihan ditolak dengan menyebut namanya, dan bukannya hilang secara senyap di sebelah rantaian lain.

Lakaran tidak memberikan kebenaran untuk membuat pemotongan pada bahagian yang dikekalkan. Pemeriksaan kon, jangkauan, ofset hujung, kelegaan dan pascapemproses yang sedia ada terpakai. Rantaian lakaran membulat menggunakan pemadanan lengkok XY yang dihadkan oleh toleransi dan boleh dipascaproses sebagai G2/G3; sisi lurus kekal linear. Sebelum menjana sebarang laluan alat, setiap pasangan yang dipilih diperiksa pada semua ofset hujung dan sisi bahan. Rantaian yang berhimpit, sempadan tersampel yang bercanggah dan rantaian terkandung yang berkongsi tepi ditolak dengan menyebut kedua-dua nama. Memilih sisi lain tidak memintas pemeriksaan ini.

Pemeriksaan ini menggunakan garis bentuk tersampel yang dibundarkan kepada grid, bukan hubungan tepat antara lengkung asal. Sempadan bersambung yang di satu tempat benar-benar berada di luar kawasan lain dan di tempat lain berada di dalamnya lebih jauh daripada kelonggaran pasangan akan ditolak, walaupun pembersihan Boolean menghilangkan kawasan nipisnya yang terpotong. Pemeriksaan kedalaman persilangan dan penembusan ke dalam yang sedia ada juga terpakai. Aritmetik grid diperiksa yang tidak sah atau melimpah ditolak dengan menyebut namanya.

Kelonggaran pasangan menjumlahkan ralat perentas sebenar kedua-dua rantaian, pelapik aritmetik penempatan dan 0.000016 mm untuk kesan grid. Ralat perentas yang diminta ialah 0.0001 hingga 0.0005 mm, tetapi had 1,024 langkah boleh menyebabkan ralat sebenar lengkok besar menjadi lebih besar. Pada toleransi 0.01, bulatan R4 yang sama mempunyai kelonggaran kira-kira 0.001012884 mm; bulatan R200 yang sama kira-kira 0.001898476 mm. Sesetengah persilangan di bawah kelonggaran masih diterima; bukan semua pertindihan ditemui.

Sentuhan dan sarangan ketat (satu bentuk sepenuhnya di dalam bentuk lain) tidak diterima dalam semua keadaan. Khususnya:

- Bulatan R4 yang bertindih sebanyak 0.0001 mm boleh mempunyai sampel yang berasingan dan boleh dipascaproses.
- Bentuk yang dilukis di dalam bentuk lain, sama ada menyentuhnya atau dengan celah yang sangat kecil, boleh ditolak apabila pensampelan mana-mana jenis lengkung yang disokong kepada segmen lurus menyebabkan garis bentuk bersilang sebelum pembundaran grid. Pada toleransi 0.01 mm, R4 di `(0,0)` dan R2 di `(1.19994,1.59992)` mempunyai celah 0.0001 mm seperti yang dilukis, namun garis bentuk yang disampel bersilang lalu ditolak. Tiada celah terbesar yang dijanjikan dan tiada jaminan bahawa setiap celah yang lebih besar akan berfungsi; lengkung besar pada had 1,024 langkah boleh mempunyai ralat pensampelan yang lebih besar.
- Sentuhan sebenar yang sangat kecil antara tepi lurus boleh dibundarkan menjadi sempadan grid yang berhimpit lalu ditolak.
- Bentuk bersisi lurus **seperti yang dilukis** boleh menyentuh bentuk lain dari dalam, atau mempunyai celah positif yang lebih kecil daripada grid, kemudian dibundarkan sehingga sebahagiannya berada di luar. Jika garis bentuk bersambung yang sama itu menjangkau lebih jauh ke dalam daripada elaun tersebut, ia ditolak. Celah kecil yang dilukis boleh hilang; tiada nilai tepat bagi celah terbesar yang boleh hilang dan tiada jaminan untuk setiap sentuhan atau bentuk bersarang diberikan. Ini berkaitan dengan pembundaran grid, berasingan daripada pensampelan lengkung. Sentuhan di luar sahaja dan bentuk tersampel yang kekal di dalam selepas pembundaran tidak ditolak secara baharu oleh had pembundaran ini.

Kes ujian kawalan pada grid untuk dinding lurus, tepi condong yang kekal di dalam, bentuk berasingan dan bentuk bersarang boleh dijana dan dipascaproses. Kes kawalan lengkok/dinding condong juga dipascaproses pada toleransi cantuman lalai dan 0.00001 mm. Satu kes kawalan bulatan dalaman yang menyentuh paksi boleh dijana, tetapi penemuan sedia ada "cross in XY at shared depth" menghalang pascapemprosesannya. Satu garis condong dalaman di luar grid dan satu sentuhan bulatan dalaman pada arah yang tidak disampel ditolak. Ini ialah kes kawalan tertentu, bukan janji untuk setiap lukisan yang mempunyai huraian umum yang sama. Semak penolakan yang menyebut nama itu dan pergerakan yang dijana; penjanaan sahaja tidak menjamin kebenaran untuk pascaproses.

Pada ofset hujung bukan sifar, lintasan ofset yang bertindih dengan lintasan terpilih yang bersebelahan juga ditolak, dengan mesej yang menyebut nama rantaian; pemeriksaan kelegaan sedia ada tidak dilonggarkan oleh elaun pensampelan. Ujian jalur ofset sedia ada juga mempunyai had grid: pertindihan atau celah jalur yang lebih kecil daripada grid boleh hilang akibat pembundaran. Bagi dinding pada X=0 dan X=2 dengan jejari kon minimum 1.0000002 mm, pertindihan jalur ideal sebanyak 0.0000004 mm adalah di bawah grid tersebut. Pemeriksaan pemilihan yang baharu tidak mengubah had sedia ada ini. Kekalkan tetapan **Boundary** pada nilai lalainya: kon bagi serong terletak pada dinding yang dipilih, jadi lintasannya tidak boleh diofset atau dipangkas. Penolakan sedia ada ini terpakai sama untuk sumber model dan sumber lakaran; sebaliknya, pilih rantaian lain.

Melalui MCP, namakan profil itu sebagai sumber `add_operation`, atau gunakan `list_features` dan `set_operation_geometry` untuk memilih ID rantaian atau lapisannya. Sisi dan arah kekal sebagai parameter operasi. Jana dan sahkan sebelum pascaproses. Simpan dan buka semula mengekalkan rantaian terpilih dan laluan alat. Istilah cap baharu yang khusus untuk Chamfer lakaran menjadikan laluan yang disimpan oleh binaan PR terdahulu lapuk, maka laluan lama yang bertindih tidak boleh dipascaproses semata-mata kerana inputnya tidak berubah. Jana semula laluan itu di bawah pemeriksaan pemilihan yang baharu. Chamfer lakaran (operasi serong) juga merekodkan cap jari geometri primitif yang tepat bagi setiap lukisan yang digunakan, sekali sahaja. Menggantikan lukisan dengan nama yang sama tidak lagi boleh membiarkan laluan lama dianggap terkini hanya kerana ID rantaiannya tidak berubah. Menyunting mana-mana bahagian lain dalam lukisan yang sama juga boleh menjadikan operasi itu lapuk; jana semula operasi itu. ID rantaian yang digunakan untuk pemilihan kekal stabil. Cap operasi Chamfer model, Deburr dan operasi lain tidak berubah.

Untuk membuat serong pada sebahagian sahaja daripada gelung tepi model pepejal, pilih satu atau lebih rantaian terbuka. Pilihan yang bersambung membentuk satu lintasan. Rantaian berasingan mendapat lintasan berasingan. Pemotong masuk dan keluar bagi setiap lintasan di sisi udara. Setiap lintasan memerlukan dinding model pada kedalaman serong. Apabila **Top of Part Z** berada di atas tepi yang dipilih dan tiada dinding ditemui pada kedalaman serong di bawahnya, lintasan itu membaca dinding tepat di bawah tepi yang dipilih, dan kon berfungsi daripada ketinggian tepi itu sendiri. Lintasan yang tiada dinding di kedua-dua tempat ditolak: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (tepi serong terbuka yang dipilih tiada dinding model pada kedalaman serong yang diprogramkan). Biarkan tetapan **Boundary** yang membentuk kawasan dimatikan untuk rantaian terbuka.

**Do not touch** pada tab Geometry melindungi muka model atau rantaian tepi daripada 2D Chamfer (operasi serong). Pilih **Pick protected**, pilih item, kemudian tekan **Apply**. **Clearance** menambah jarak renggang. Tetapan Boundary yang lain masih tidak terpakai. Lintasan kon ialah tepi yang dipilih, jadi ia tidak dialihkan atau dipangkas di sekeliling sesuatu item. Setiap pemotongan, terjunan dan gerakan penghubung diperiksa terhadap keseluruhan mata alat: kon, lurah pemotong di atasnya, batang dan pemegang mata alat. Kon dibaca sebagai kon, bukan sebagai silinder yang mengelilinginya. Gerakan penghubung pantas naik melepasi item yang dilindungi pada persediaan tegak. Lintasan yang masih menghampiri lebih dekat daripada kelegaan ditolak dengan mesej yang menyebut nama item (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) dan tiada apa-apa dipascaproses. Pilih rantaian terbuka untuk membuat serong hanya pada tepi yang tidak menghampirinya. Muka bagi tepi yang diserongkan itu sendiri tidak boleh dilindungi: kon memotongnya, dan mesej penolakan menyebut nama muka itu.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Lebar serong | 0.8 |
| Geometri | Sudut serong | 45° |
| Geometri | Sisi | Auto |
| Geometri | Toleransi | 0.01 |

Lantai tidak ditetapkan: ia ditentukan oleh lebar dan sudut. Ia tiada tab Passes.

**Penolakan lazim:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (operasi serong menunggang mukanya pada kon - ia memerlukan pemotong kisar serong); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (serong memerlukan kon dengan sudut yang sepadan); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (lurah pada kon tidak cukup panjang untuk kedalaman muka ini).

Pada larikan tertutup daripada sumber model, 2D Chamfer (operasi serong) menulis lengkok dengan interpolasi membulat (G2/G3) apabila padanan lengkung kekal dalam toleransi.

## Circular

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Pandangan atas larikan sepusat yang mengosongkan poket bulat.](../../../operation-paths.svg#Circular)

**Untuk:** poket bulat dengan pusat dan jejari yang ditetapkan, dengan potongan berbentuk gelang, dan lantai rata atau berkubah (**Vault - dome floor**). Pilih operasi ini berbanding Pocket apabila bulatan itu ialah satu dimensi, bukan muka model.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Pusat X / Pusat Y | 0 / 0 |
| Geometri | Jejari | 25 |
| Geometri | Vault - lantai kubah | mati |
| Laluan | Jarak sisi antara laluan / Basi pemesinan | 3 / 0 |
| Ketinggian | Kedalaman pemotongan (stepdown) | 5 |
| Lead in / Lead out | Kemasukan | Plunge, jejari heliks 1 |

Circular rata memotong semua gelang pada satu aras dalam satu perjalanan pada kedalaman, dengan satu kemasukan bagi setiap aras, pada gelang pertama mengikut urutan **Pass starts at**. Gerakan penghubung dari satu gelang ke gelang seterusnya ialah hantaran jejarian dalam satah pemotongan, yang dibuktikan bebas halangan oleh hukum gelang, jadi mata alat tidak naik dan masuk semula pada setiap gelang. Gerakan penghubung yang tidak dapat dibuktikan akan diangkat, dan satu nota pada laluan alat menyatakan sebabnya. Jejari gelang dan lengkok setiap gelang tidak berubah.

Circular rata menerima titik permulaan dan titik keluar (tab Geometry, atau klik dalam port pandangan). Setiap titik dibaca sebagai sinar dari tengah bulatan; hanya X dan Y sahaja diambil kira. Gelang pertama mengikut urutan **Pass starts at** bermula pada sinar permulaan, dan setiap gelang seterusnya bermula pada sinar bertentangan. Pada aras terakhir, gelang terakhir memotong satu pusingan penuh dan kemudian diteruskan, mengikut arah pemotongan, hingga ke sinar keluar. Titik yang berada di tengah, di luar bulatan, atau pada Circular vault, atau pada Circular condong, ditolak dengan mesej yang menyebut nama titik itu. Jika tiada titik ditetapkan, laluan alat tidak berubah.

Dengan gerakan keluar **Perpendicular**, gelang terakhir pada setiap aras meninggalkan dinding pada kadar suapan pemotongan, terus ke arah tengah bulatan, sebelum mata alat diangkat. Gelang yang terlalu kecil untuk gerakan keluar itu tidak mempunyai ruang untuk keluar ke sisi: di situ mata alat disuap terus ke atas keluar daripada potongannya sendiri, dan laluan alat menyatakannya. Jika tiada gerakan keluar ditetapkan, laluan alat tidak berubah.

Gerakan penghubung yang diangkat turun semula mengikut Ramp atau Helix yang anda pilih. Jika itu tidak boleh dilakukan, mata alat terjun sebagai ganti. Jika terjunan itu memasuki turus yang belum dikosongkan oleh mana-mana potongan terdahulu, laluan alat memberi amaran `EntryStandIn` (dengan mengira setiap terjunan sebegitu), dan nota menyatakan "plunged into material at the plunge feed" (terjun ke dalam bahan pada kadar suapan terjunan). Amaran itu hanyalah nasihat: pascapemprosesan tidak ditahan. Mata alat yang bukan jenis pemotongan pusat tidak sekali-kali melakukan terjunan itu; gerakan penghubungnya yang diangkat turun semula secara heliks. Pusat yang tersasar daripada grid mikron sebanyak pecahan mikron menghubungkan gelangnya dalam satah seperti pusat yang lain.

Lantai **Vault** mengekalkan urutan gelang demi gelang: setiap gelang mempunyai tangga kedalamannya sendiri, dan Circular naik secara menegak ke satah **Clearance** yang ditetapkan pada **Heights**, melintas di situ, lalu memasuki gelang seterusnya. Contohnya, dengan Top Z 0 dan Clearance Z 10 mm, pemindahan antara gelang vault melintas pada Z 10 walaupun gelang memotong di bawah Z 0. Ralat "clearance plane below the first cut level" (satah kelegaan di bawah aras potongan pertama) menyebabkan penolakan; naikkan Clearance sebelum menjana.

**Penolakan lazim:** "circle radius must be positive" (jejari bulatan mestilah positif); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (jarak sisi antara larikan mestilah dalam lingkungan jejari pemotong - gelang terakhir boleh meninggalkan teras yang tidak dipotong).

## Bebenang

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Pandangan pergerakan heliks mata alat mengelilingi bebenang dalam.](../../../operation-paths.svg#Thread)

**Untuk:** pengisaran bebenang dalam dengan pemotong kisar bebenang heliks. Pilih operasi ini berbanding kitaran tap untuk bebenang besar, bahan keras, atau mesin tanpa pengumpar tap tegar. Pic ditentukan oleh mata alat.

**Pilihan:** lubang, yang dicari dengan **Detect holes**. Mata alat: pemotong kisar bebenang (mata alat tap yang membawa nilai pic).

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Bottom Z | lantai setiap lubang itu sendiri (penggantian adalah pilihan) |
| Laluan | Suapan masuk jejarian bagi setiap larikan | 0.1 |
| Kadar suapan | Pengisaran potong bawah | hidup (bebenang tangan kanan) |

**Bebenang di bawah gerek balas** dipotong dari dasar gerek balas ke bawah, di dalam lubang gerek yang lebih sempit di bawahnya. Tiga kes ditolak dengan mesej yang menamakan kes itu, berserta X Y lubang: lubang gerek yang tidak berterusan tanpa putus hingga ke dasar bebenang ("thread milling cuts only a bore it can see" (pengisaran bebenang hanya membuat pemotongan pada lubang gerek yang dapat dilihatnya)); bebenang yang menjangkau ke dalam tetingkat, iaitu apabila kedalaman lubang gerek yang sempit di atas dasar bebenang kurang daripada satu pic; dan tetingkat yang berada di dalam garis pusat besar bebenang, tempat gigi mata alat mengisar akan memotongnya.

**Lubang tembus** diulir hingga ke hujung keluarnya. Mata pengisar bergerak melepasi hujung keluar sebanyak **Break-through** (tab Heights). Lalainya ialah satu pic, atau satu perempat daripada lead bagi ulir dengan lebih daripada 4 mula, kerana lengkok lead-in mendaki satu perempat daripada lead sebelum ulir bermula. Jika anda menyatakan break-through yang lebih pendek daripada pendakian itu, operasi mempunyai nota yang menyatakan berapa banyak daripada lubang pada hujung keluarnya yang tiada ulir. Mata pengisar memerlukan ruang bebas sebanyak itu di bawah bahagian.

**Penolakan lazim:** "thread milling needs at least one hole" (pengisaran bebenang memerlukan sekurang-kurangnya satu lubang); "a thread mill needs a positive pitch to time its helix against" (pemotong kisar bebenang memerlukan pic positif untuk memasakan heliksnya); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (suapan masuk mesti berada antara sifar dan kedalaman bebenang bagi pic ini); "the thread at (...) reaches into the step ..." (bebenang itu menjangkau ke dalam tetingkat); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (tetingkat di atas bebenang berada di dalam garis pusat besar bebenang).

## Menggerudi

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Pandangan sisi lejang menggerudi paksi dan tarik balik.](../../../operation-paths.svg#Drill)

**Untuk:** menggerudi, menggerudi titik, mengetap dan menggerek berkitar dengan kitaran tetap. **Detect holes** mengisi senarai lubang daripada model; operasi Drill (gerudi) yang baharu bermula kosong dan enggan menjana sehingga ia mempunyai lubang.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Satah R (hantaran bermula di sini) (`top_z` dalam MCP) | bahagian atas model + 2 mm |
| Ketinggian | Bottom Z | dasar setiap lubang itu sendiri; **Override the hole floors** untuk menetapkan satu nilai |
| Laluan | Kitaran | Auto: mata alat yang menentukan (tap mengetap, bar gerek menggerek, gerudi memilih mengikut kedalaman dalam bahan berbanding garis pusatnya); atau Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder, iaitu pemegang alat terapung), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) |
| Laluan | Kedalaman peck | Auto (mengikut kitaran) |
| Laluan | Masa inap di dasar | 0 s |

Mata alat: gerudi, tap atau bar gerek.

Dalam MCP (`add_operation`, `edit_operation` dan `list_operation_types`), `top_z` ialah satah R bagi kitaran menggerudi: ketinggian tempat pergerakan pantas berhenti dan gerakan hantaran bermula, bukan mulut lubang. Operasi Drill (gerudi) yang baharu menetapkan `top_z` secara lalai pada 2 mm di atas bahagian atas model supaya mata alat menghampiri tanpa menyentuh muka dan tap mendapat jarak masuk. Jika anda menetapkan satah R pada bahagian atas lubang, CamCraft masih menjana dan memascaproses operasi itu, dan menambah nota (`R plane on hole top:`) untuk memberi amaran bahawa tiada jarak hampiran atau jarak masuk tap.

Auto mengukur kedalaman setiap lubang dari mulutnya, bukan dari satah R. Ruang udara antara satah R dan lubang tidak dikira. Gerudi menggunakan kitaran Drill (`G81`) sehingga kedalaman bahan satu garis pusat, Peck pemecah serpihan (`G73`) sehingga empat garis pusat, dan peck tarik balik penuh (`G83`) bagi kedalaman yang melebihinya. Pilih **Deep peck (full retract)** untuk mendapatkan `G83` pada mana-mana lubang, contohnya dalam bahan bergetah yang memadatkan serpihan.

Pilih **Tap (rigid, chip break)** (`chip_break_tap` dalam MCP) bagi tap yang mesti memecahkan serpihannya dalam lubang yang dalam atau bahan yang berserabut. Tap membuat pemotongan sedalam satu **Peck depth**, berundur keluar dari bebenang dan meneruskan pemotongan. Ini selamat hanya pada pengawal yang mengekalkan pengumpar dan kadar suapan tersegerak semasa tap berundur keluar. Oleh itu, ia tidak sekali-kali automatik, dan ia memerlukan kedalaman peck yang dimasukkan: Auto ditolak dengan mesej yang menamakannya. Hanya pascapemproses Fanuc yang menulisnya, sebagai `Q` pada `G84` selepas `M29 S`, dan hanya apabila pilihan **Rigid tap M29 before G84** dihidupkan. Setiap pascapemproses lain menolak operasi itu dengan mesej yang menamakannya dan tidak menulis sebarang fail. Pengawal menentukan sejauh mana setiap undur keluar bergerak (jarak yang pendek atau ke satah R; parameter Fanuc 5200 bit 5). Laluan mata alat dan simulasi menunjukkan setiap undur keluar hingga ke satah R, iaitu yang lebih panjang antara kedua-duanya.

Operasi menggerudi menolak ketinggian lompatan, dasar, peck atau dasar terselesai yang tidak terhingga dengan mesej yang menamakannya, sebelum ia merancang peck. Cross Drill (gerudi melintang) juga menyemak setiap pergerakan pantas yang memasuki hantaran terhadap jejari bahan kerja, dan menolak pergerakan pantas yang melintasi pengumpar atau meletakkan tepi gerudi di dalam jejari bahan kerja.

Lubang melintang ialah kerja alat bermotor: ia memerlukan mesin larik atau mesin gabungan larik dan kisar yang mempunyai turet. Pada mesin kisar, plasma, jet air, laser, EDM dawai atau EDM pembenam, **Generate** menolak Cross Drill (gerudi melintang) dengan mesej yang menamakannya ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (lubang melintang ialah kerja alat bermotor - mesin yang dipasang tiada turet)). **Detect holes** pada mesin kisar melangkau lubang jejarian dan menyatakan kedudukannya serta perkara yang perlu dilakukan: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (lubang jejarian itu dilangkau: mesin ini ialah mesin kisar tanpa turet - gerudi lubang itu dalam persediaan yang menghadapnya).

Gerudi melintang boleh menggunakan model berketepatan rendah apabila ralat jejaringnya masih meninggalkan toleransi pengesahan yang positif. CamCraft menambah jarak lepas, kemasukan, jangkauan dan kelegaan pemegang alat yang diperlukan untuk mengambil kira ralat itu. Ia juga mengetatkan semakan bahagian dan semakan pergerakan pantas jejarian. Jika ralat itu menggunakan keseluruhan toleransi, import semula model dengan belanjawan langkah yang lebih tinggi.

Kitaran **Bore** (menggerek yang dikembangkan: hantaran masuk, kemudian keluar dengan pergerakan pantas) memerlukan pengumpar berhenti sebelum tarik balik. Heidenhain, TinyG dan Carvera tidak boleh berbuat demikian, jadi ia menolaknya, dengan atau tanpa masa inap: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (menggerek memerlukan pengumpar berhenti sebelum tarik balik pantas - menggerek yang dikembangkan tidak disokong oleh pascapemproses ini; ditolak, tidak dipascaproses). Menggerudi biasa tetap tersedia pada pascapemproses tersebut. Pilih pascapemproses lain, atau kitaran lain.

Pengesanan lubang memisahkan lubang sepaksi dalam plat yang berasingan. Dua lubang gerek yang sebaris di seberang rongga tertutup (rongga yang lebih lebar daripada dinding di setiap sisinya, jadi tiada mata alat lurus dapat mencapainya dari mana-mana hujung) ialah dua lubang, setiap satunya buta di rongga itu, dan bukan satu lubang tembus bertingkat merentasi ruang kosong.

Pada operasi Menggerudi, Menggerek dan Bebenang, setiap kumpulan Start point dan Exit point mempunyai butang **Pick**: klik pada lubang akan memasukkan pusat lubang itu. Klik yang tidak mengenai lubang tidak memasukkan apa-apa, dan baris status menyatakannya. Operasi Drill (gerudi) yang mengetap (**Tap (rigid)**, **Tap (floating holder)** (pemegang alat terapung), atau Auto dengan tap) menolak lubang yang belum digerudi oleh apa-apa. CamCraft membaca bahan kerja mentah di dalam bulatan garis pusat kecil bebenang dari bahagian atas ke bawah hingga titik terendah tap, serta bahan kerja yang ditinggalkan oleh operasi terdahulu dalam persediaan di tempat bahan kerja mentah menghalang. Lubang yang masih tertutup ditolak dengan mesej yang menamakannya, berserta kedudukannya, ketinggian yang menghalang dan garis pusat kecil yang perlu digerudi: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (tambah operasi menggerudi dengan sekurang-kurangnya garis pusat kecil itu, lebih dalam daripada tap, sebelum tap). Jika tiada apa-apa pemotongan dibuat sebelumnya, atau atur cara sebelumnya tidak dapat dibaca, lubang itu dikira tidak terbuka. Persediaan tanpa bahan kerja tidak sekali-kali dianggap ruang kosong, jadi hanya atur cara sebelumnya yang boleh membuka lubang di situ. Mengalihkan operasi Drill ke selepas tap akan menandakan tap itu sebagai lapuk.

Operasi Menggerudi, Menggerek dan Bebenang tidak lagi melaporkan pemotongan yang termasuk ke dalam bahagian pada setiap pergerakan apabila lubang buta mempunyai dasar nipis yang berada di atas bukaan yang lebih rendah dan mata alat muat di dalam lubang itu. Dasar nipis itu tidak lagi menunjukkan bukaan di bawahnya sebagai dinding lubang. Dinding yang berada di dalam lubang, seperti bahagian rata pada lubang gerek berbentuk D, atau lubang pada model yang lebih sempit daripada lubang yang diisytiharkan, masih menahan pascapemprosesan.

**Penolakan lazim:** "no holes to drill" (tiada lubang untuk digerudi); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (hujung mata alat terkena keluli selepas mulut lubang, sebelum mencapai kedalaman yang diminta - padankan kedalaman dan saiz dengan model); "tap leaves no thread core" (tap tidak meninggalkan teras bebenang); tap ke dalam lubang yang belum digerudi.

## Menggerek

<!-- catalog:examples:start -->
**Kes contoh**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Pandangan interpolasi bulat di dalam lubang.](../../../operation-paths.svg#Bore)

**Untuk:** membersihkan lubang dan membuat kemasannya dengan pengisar hujung yang lebih kecil daripada lubang itu. Strategi **Rings** membuat pemotongan pada lubang lebar dalam gelang sepusat, aras demi aras: pada setiap aras mata alat menjunam di pusat, sapuan jejarian membuka setiap jalur gelang, dan gelang terakhir memberikan kemasan pada dinding. Strategi **Helical** memotong gerek balas atau lubang sehingga dua kali garis pusat mata alat tanpa terjun (lihat di bawah). Pilih operasi menggerek berbanding kitaran menggerek dalam operasi Drill (gerudi) apabila tiada bar gerek dengan saiz yang betul.

**Pilihan:** lubang, ditemui dengan **Detect holes**.

| Tab | Tetapan | Lalai |
|---|---|---|
| Ketinggian | Kedalaman pemotongan (stepdown; pic heliks bagi Helical) | 5 |
| Ketinggian | Bottom Z | dasar setiap lubang itu sendiri |
| Laluan | Strategi | Rings (aras demi aras) |
| Laluan | Laluan ulangan (Helical sahaja) | mati |
| Laluan | Laluan bermula di (Rings sahaja) | Auto |
| Laluan | Basi pemesinan | 0 |
| Laluan | Toleransi | 0.01 |

**Pass starts at** menetapkan urutan gelang pada setiap aras. **Auto** membuat pemotongan dari pusat ke luar dan berakhir pada dinding. Lubang tidak mempunyai dinding dalam, jadi **Inside** memberikan urutan yang sama. **Outside** membuat pemotongan gelang dinding dahulu, kemudian bergerak ke dalam menuju pusat. Setiap aras masih bermula dengan junaman di pusat.

**Penolakan lazim:** "boring needs at least one hole" (menggerek memerlukan sekurang-kurangnya satu lubang); "clearance plane below a hole entry" (satah kelegaan berada di bawah kemasukan lubang).

Bagi lubang buta, jarak antara gelang menggunakan jangkauan pemotong di dasar, supaya pengisar hujung rata dengan bucu berjejari tidak meninggalkan rabung di bahagian dalam dasar. Lubang kecil mengekalkan satu gelang sahaja apabila jalur dasarnya bertemu. Pelan yang memerlukan lebih daripada 4,096 gelang ditolak sebelum penjanaan; semak saiz lubang dan mata alat.

Halaman Bore mempunyai kumpulan **Entry**: terjun (lalai), **Ramp** atau **Helix**. Sudut tanjakan hampiran dan sudut heliks mengehadkan setiap penurunan. Kemasukan tanjakan atau heliks boleh digunakan pada lubang sekecil 0.025 mm lebih lebar daripada mata alat. Kemasukan Arc ditolak dengan mesej yang menyebut namanya.

Kemasukan **Ramp** bagi Bore bergerak zig-zag di sepanjang sapuan jejarian pertama. Sudut kemasukan yang tidak ditetapkan bermakna 3 darjah. Sudut gerakan penghubung yang berasingan tidak menjadikannya lebih curam. Jika sapuan terlalu pendek, laluan menyatakan bahawa ia menggantikannya dengan terjunan pada kadar suapan terjun; penurunan kembali ke gelang juga dinamakan dalam nota kemasukan.

### Strategi Helical

Tetapkan **Strategy** kepada **Helical** pada tab Passes. Bagi setiap lubang, mata alat bergerak ke atas lubang pada ketinggian kelegaan dan turun ke ketinggian terjun di atas bahan. Kemudian ia membuat satu pemotongan heliks yang berterusan dengan mata pemotong pada dinding siap, dari situ hingga ke dasar lubang. Di dasar, ia membuat satu bulatan rata penuh untuk membuang anak tangga tanjakan. Kemudian ia bergerak menjauhi dinding ke pusat dan ditarik balik. **Spring pass** menambah bulatan dasar kedua tanpa kedalaman tambahan. Heliks bagi lubang tembus diteruskan melepasi dasar sejauh jarak tembus.

Tab Heights menamakan kedalaman pemotongan (stepdown) sebagai **Helix pitch**: penurunan bagi setiap pusingan heliks. **Climb milling** pada tab Feeds menetapkan arah (pengisaran potong bawah adalah lawan arah jam, G3). Heliks menggunakan kadar suapan tanjakan pada tab Lead-in apabila anda menetapkannya, atau jika tidak, kadar suapan pemotongan. Apabila had **Engagement** pada tab Lead-in dihidupkan, kadar suapan heliks dan kadar suapan bulatan dasar pertama diskalakan mengikut had tersebut, dan nota laluan menyatakannya. Laluan ulangan mengekalkan kadar suapan pemotongan. Gerakan penghubung aras pada tab Lead-in tidak digunakan, kerana heliks tidak mempunyai aras.

Satu heliks membersihkan dasar hanya apabila tepi dalam pemotong sampai ke pusat. Dengan pengisar hujung rata, lubang terbesar ialah dua kali diameter mata alat (ditambah dua kali basi pemesinan): pengisar hujung Ø6 membuat pemotongan lubang sehingga Ø12. **Detect holes** melangkau lubang yang lebih lebar dan menamakannya. Gunakan strategi Rings atau mata alat yang lebih besar untuk lubang tersebut.

Pemotong yang tidak memotong di tengah mempunyai teras yang tidak dipotong pada paksinya (satu perempat daripada diameternya, peraturan yang sama seperti untuk terjunan). Heliks membuat pemotongan pada paksi lubang hanya apabila bulatan dinding kekal sekurang-kurangnya sejauh itu daripada paksi tersebut, maka lubang terkecil untuk pemotong sebegitu ialah diameternya ditambah separuh diameternya (ditambah dua kali basi pemesinan): Ø9 dengan pengisar hujung Ø6. Mata alat yang memotong di tengah tidak mempunyai had sedemikian.

**Pass starts at** tidak digunakan untuk strategi Helical, kerana satu heliks bagi setiap lubang tidak mempunyai urutan gelang. Kekalkannya pada **Auto**.

Contoh: lubang gerek balas M6, Ø11 x 7 dalam, dengan pengisar hujung rata Ø6 dan pic heliks 1 mm. Mata alat memulakan heliks 2 mm di atas bahan (ketinggian terjun lalai) dan membuat sembilan pusingan hingga ke dasar. Kemudian ia membuat satu pemotongan bulatan dasar.

**Helical refusals:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor"; "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (nilai itu dibundarkan ke bawah, jadi anda boleh menaipnya seperti yang ditunjukkan). Heliks yang lebih curam daripada 15 darjah hampir sama dengan terjunan. Ia berlaku dalam lubang yang hanya sedikit lebih lebar daripada mata alat. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

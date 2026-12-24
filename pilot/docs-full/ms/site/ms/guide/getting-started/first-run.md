+++
title = "Larian pertama"
description = "Tetingkap, reben, dan laluan mata alat pemotong yang pertama."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

## Mencubanya dalam pelayar dahulu

Apabila keluaran tapak ini mempunyai versi pelayar, [CamCraft dalam pelayar](@/app.md) membukanya tanpa apa-apa untuk dipasang (ia memerlukan pelayar dengan WebGL2: Chrome, Firefox, Edge atau Safari yang terkini), supaya anda boleh melihat-lihat tetingkap yang diterangkan di bawah; jika tiada, halaman itu menyatakannya, dan halaman hadapan menyatakan yang mana satu. Versi pelayar membuka model atau projek dengan pemilih fail pelayar. Save dan Save As memuat turun projek. Post memuat turun atur cara apabila Output ditetapkan kepada satu atur cara gabungan; satu fail bagi setiap operasi ditolak. Helaian persediaan kerja, senarai mata alat, STL bahan kerja yang telah dimesin dan eksport pustaka mata alat juga dimuat turun sebagai fail. Perintah fail yang memerlukan folder atau pemilih yang belum dimiliki pelayar (fail terkini, fail tema, fail lekapan dan pustaka lekapan, serta beberapa eksport seperti fail pemeriksaan Agie, DXF profil dan fail pemegang alat) dikelabukan, atau ditolak dengan sebabnya pada baris status. Untuk kerja sebenar, pasang [binaan desktop](@/guide/getting-started/install.md).

## Tetingkap

Pintasan pada halaman ini ditulis dengan Ctrl. Pada macOS, tekan Cmd sebagai gantinya (Cmd+N, Cmd+O dan seterusnya): CamCraft mengikatnya pada kekunci command di sana.

- **Bar aplikasi** ialah jalur gelap di bahagian paling atas. Di sebelah kirinya terdapat nama CamCraft dan menu **File**, **Edit**, **View**, **Operations**, **Window** dan **Help**; kemudian tindakan pantas **Save**, **Undo** dan **Redo**, butang **Home** (halaman mula, di bawah) dan satu tab untuk dokumen yang terbuka dengan butang tutup. Di sebelah kanannya terdapat **Donate**, **Feedback**, **Help** dan **Settings**. Setiap menu dibina daripada jadual perintah yang sama seperti reben, maka sesuatu perintah berada pada satu menu sahaja, dan baris yang membuka dialog berakhir dengan "…". **Operations** menyenaraikan Setups, Stock dan Origin, satu submenu bagi setiap bahagian operasi, Generate, serta Simulate, Paths dan Deviate. **View** mempunyai submenu **Panels** (tunjukkan atau sembunyikan anak tetingkap pelayar, sifat, mesin dan AI Chat, persediaan panel, tetapkan semula susun atur) dan submenu **Theme** (tema, **Browse…** dan mod penglihatan warna). Apabila tetingkap terlalu sempit, menu yang tidak muat dipindahkan ke sebalik menu **More**.
- **Reben** ialah kad di bawah bar aplikasi. Tabnya mengikut urutan kerja: **Setup**, satu tab bagi setiap bahagian operasi yang boleh dijalankan oleh mesin, **Simulate** dan **Post**. Mesin kisar mempunyai Setup, 2D, 3D, Drill, Multi-axis, Simulate dan Post; mesin larik mempunyai Setup, Drill, Turn, Simulate dan Post. Membuka sesuatu operasi akan memilih tab bahagiannya. Setiap kumpulan mempunyai namanya di bawah butangnya (pada tab Setup: File, Setup, Edit dan View; pada tab bahagian: Create, Toolpath, Inspect dan Output; pada Simulate: Playback, Stock dan View; pada Post: Output dan File). Klik nama sesuatu kumpulan untuk membuka menu semua perintah kumpulan itu. Dalam tetingkap yang tingginya sekurang-kurangnya 800 titik, butang mempunyai label; dalam tetingkap yang lebih rendah, baris itu menunjukkan ikon sahaja, dan petua setiap butang memberikan perintahnya. Dalam tetingkap yang sempit, butang menjadi lebih sempit, kemudian sesuatu kumpulan dilipat menjadi satu butang, dan kemudian ke dalam menu **»** di hujung baris; tiada perintah yang digugurkan. Kekunci Left dan Right bergerak antara tab.
  - **Setup:** kumpulan File mempunyai {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (import model, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projek, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) dan **Save As** (Ctrl+Shift+S). Kumpulan Setup mempunyai {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (ofset titik sifar bahan kerja) dan {{ <icon name="tools" /> }} **Tools**. Kumpulan Edit mempunyai **Undo** (Ctrl+Z) dan **Redo** (Ctrl+Y). Kumpulan View mempunyai **Panels** dan **Theme**. **Panels** menunjukkan atau menyembunyikan Browser, Properties, Machines dan AI Chat. **Panel setups...** menyimpan susunan panel; **Reset layout** memulihkan susun atur lalai.
  - **Mod mesin** (Milling, Turning, Mill-turning, iaitu pengisaran, melarik, mengisar-melarik) ialah satu butang di sebelah kiri baris tab. Klik butang itu, kemudian satu baris, untuk menukar ruang kerja.
  - **Tab operasi** bergantung pada mod mesin. Mod Milling (pengisaran) mempunyai **2D**, **3D**, **Drill** dan **Multi-axis**; mesin larik mempunyai **Turn**. Kumpulan Create menyenaraikan operasi. Klik kanan sesuatu operasi untuk menyematkannya (sehingga empat semat). Kumpulan Toolpath mempunyai {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) dan **Delete**. Inspect mempunyai {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) dan {{ <icon name="act-frame-all" /> }} **Frame** (F). Output mempunyai **Post** (Ctrl+P).
  - Tab bahagian menunjukkan operasinya dalam satu baris. Jika tab terlalu sempit, operasi yang terakhir dilipat ke sebalik pintu **More** yang menyenaraikan kesemuanya. Operasi yang dikelabukan menyatakan sebabnya dalam petua alatnya.
  - **Simulate:** mainkan laluan mata alat pemotong dengan **Simulate**, bandingkan bahan kerja yang telah dimesin dengan **Deviate**, tunjukkan **Paths**, atau **Frame** babak tersebut.
  - **Post:** {{ <icon name="act-post" /> }} **Post** menulis atur cara; **Save** dan **Save As** menyimpan projek.
  - **Search commands** ialah medan di hujung kanan baris tab. Tekan **S** (apabila tiada medan teks yang menerima input papan kekunci) atau klik medan itu, taip sebahagian daripada nama, tab, kumpulan atau laluan menu, dan tekan Enter atau klik satu baris untuk menjalankan perintah, tidak kira pada tab mana ia berada. Perintah yang tidak boleh dijalankan sekarang disenaraikan dalam keadaan dikelabukan.
  - **Fold** melipat reben kepada baris tabnya supaya paparan memperoleh ruang baris perintah; **Open** mengembalikannya. CamCraft menyimpan pilihan itu untuk permulaan seterusnya.
- **Pelayar** menyenaraikan dokumen: model {{ <icon name="tree-part" /> }}, persediaan {{ <icon name="tree-setup" /> }} berserta bahan kerja {{ <icon name="tree-stock" /> }}, mesin {{ <icon name="tree-machine" /> }}, pascapemproses {{ <icon name="act-post" /> }}, lekapan {{ <icon name="tree-fixture" /> }} dan mata alat {{ <icon name="tools" /> }}, serta operasi {{ <icon name="tree-op-group" /> }}.
  - Setiap baris operasi mempunyai perkataan keadaan: **current**, **never** (belum dijana), **stale**, **review**, **refused** (pascapemproses menolaknya) atau **blocked**. Baris yang tenang atau diberi amaran menunjukkan perkataannya di hujung baris; baris stale atau review, atau baris yang mempunyai amaran, juga memaparkan tanda amaran. Baris yang ditolak atau disekat, atau baris yang penjanaannya gagal, memaparkan tanda ralat dan butang "Show ... in Issues" (dengan nama operasi itu) sebagai ganti perkataan tersebut. Butang itu membuka kad Issues pada barisnya, di mana sebabnya diberitahu. Teks apabila kursor dilalukan bermula dengan perkataan keadaan dan jenis operasi, serta mengandungi amaran baris itu.
  - Baris dilipat dengan anak panahnya, dan ikon mata pada baris menyembunyikan atau memaparkannya. Butang radio pada baris persediaan menjadikannya persediaan aktif. Seret operasi untuk menukar urutan atur cara: melepaskannya pada 30 peratus bahagian atas sesuatu baris meletakkannya sebelum baris itu, dan melepaskannya pada bahagian selebihnya meletakkannya selepas baris itu.
  - Papan kekunci berfungsi dalam pepohon: kekunci anak panah bergerak dari baris ke baris, Left dan Right melipat dan membuka lipatan, Enter membuka baris seperti satu klik, dan F2 menamakan semula kumpulan model.
  - Mata alat dokumen diurus oleh tetingkap **Tool library** - sel Tools pada reben, atau menu View dalam Pelayar ini: tetingkap itu menyenaraikan setiap mata alat serta membuka, mengedit dan memadamkannya. Di bawah sesuatu persediaan, **Tools in this setup** menyenaraikan mata alat yang digunakan oleh operasi persediaan itu, bersama nombor mata alatnya.
  - Baris Machine memaparkan **not set** dengan tanda amaran apabila persediaan tidak mempunyai mesin; satu klik membuka halaman mesin.
  - Selagi atur cara tidak mempunyai operasi, petunjuk di bahagian bawah pelayar memaparkan "Setup first: machine, stock and work zero, then the operations in program order." (Persediaan dahulu: mesin, bahan kerja dan titik sifar bahan kerja, kemudian operasi mengikut urutan atur cara.)
  - Keadaan, bilangan amaran dan bilangan penolakan pascapemproses yang sama dipaparkan dalam jalur Properties, pil, baris pelayar dan baris status. Operasi yang ditolak oleh pascapemproses tidak sekali-kali memaparkan "OK" atau "up to date" (terkini).
- **Anak tetingkap sifat** memaparkan halaman bagi apa sahaja yang anda pilih. Bagi mata alat, ia memaparkan tetapan mata alat itu; penyemakan imbas pustaka data mata alat dilakukan dalam tetingkap **Tool library** yang berasingan (lihat [Mata alat](@/guide/set-up/tools.md)).
- **Port pandangan** memaparkan model, bahan kerja, laluan alat dan simulasi. Ia ialah ruang yang dibiarkan kosong oleh kad pelayar dan kad sifat, dan ia dilukis di bawah kad-kad itu. Ia tidak mempunyai bar tab.
- **Mesej** dipaparkan sebagai notis kecil di sebelah kanan bawah port pandangan. Mesej biasa hilang selepas beberapa saat; penolakan atau amaran kekal sehingga anda menutupnya. Pascapemprosesan yang ditolak dan import yang gagal juga kekal dalam kad **Issues**.
- **Jalur status** di bahagian bawah memaparkan tiga lencana di sebelah kanan: **unit**, **ofset titik sifar bahan kerja** yang digunakan oleh pascapemproses persediaan itu (contohnya G54, atau `preset 1` pada pascapemproses Heidenhain) dan **pascapemproses**. Halakan penuding pada lencana untuk membaca maksudnya. Jalur ini tidak memaparkan bilangan operasi. **Regenerate all stale** berjalan di latar belakang dengan kad kemajuan dan **Cancel**, dan tetingkap kekal boleh digunakan.

### Kad, lipatan dan pil

Pelayar, anak tetingkap sifat dan anak tetingkap lain ialah kad dengan penjuru bulat, jurang kecil di antaranya dan bayang lembut. Ruang kerja berjalan pada hos panel SolidCraft: anda boleh membuka, menutup, melipat, mengubah saiz, menyusun bertindan dan mengapungkan kad, serta menyimpan susun atur sebagai persediaan panel (**View > Panels**). Persediaan panel yang disimpan oleh binaan lama ditukar semasa dimuatkan. Persediaan yang tidak dapat ditukar akan ditolak, dengan namanya disebut, dan susun atur lalai dikekalkan; pemuatan tidak sekali-kali menulis semula fail yang disimpan, jadi binaan lama masih boleh membacanya.

Lipat kad sisi dan ia kekal di tempatnya sebagai jalur pengepalanya: pemegang seret, tajuk dengan keadaannya dalam bentuk teks, dan anak panah kembangkan, di bahagian atas lajurnya dan selebar kad yang terbuka. Bahagian lajur yang selebihnya diberikan kepada paparan. Satu klik pada anak panah membuka kad itu semula di tempat dan saiz yang sama. Klik atau seretan pada jalur terlipat tidak memilih atau memutar dalam paparan. Lipatan ialah keadaan paparan: ia bukan arahan dan tidak menambah apa-apa pada Undo.

### Dalam port pandangan

- **Pil Display** di bahagian tengah bawah ialah bar alat port pandangan. Ia mengandungi **Display** dan, secara lalai, kawalan paparan: pandangan hadapan, atas, kanan dan isometrik, putaran pandangan mengelilingi model, anjak, zum dan muatkan semua. Laluan alat dan suis rangka dawai tiada pada bar lalai. Paparkan laluan alat dengan **Paths** dalam kumpulan Inspect pada reben, dan pilih rupa rangka dawai dalam menu Display, di bawah **Display mode**. Anda boleh meletakkan semula kedua-dua butang itu pada bar. Klik kanan bar alat, atau buka **Settings > Viewport toolbar**, untuk menambah butang (pandangan lain, unjuran, laluan alat, rangka dawai, Generate, Simulate, Post), membuang butang, mengalihkan butang ke kiri atau kanan, atau memulihkan butang lalai. Bar ini memuatkan sehingga 12 butang. Pilihan ini disimpan untuk anda, bukan dalam projek. Alat lain (Move, Rotate, pilih tembus, Orbit, Pan, Zoom, paksi dunia, unjuran) berada dalam menu Display, dalam kumpulan **Tools** di bahagian atasnya. Dalam paparan yang sempit, pil itu mengecil menjadi butang Display sahaja, dan menunya menyenaraikan butang bar alat sebagai baris. Ia kekal kelihatan sehingga paparan selebar 128 mata dan setinggi 260 mata; di bawah saiz itu, paparan tidak menunjukkan pil dan tidak menunjukkan kompas pandangan.
- **Measure features** (satu baris dalam kumpulan **Look at** pada menu Display, kekunci **I**, atau **Measure** dalam Search commands) membuka panel **Measure**. Baris itu bertanda semasa alat itu aktif; pilih baris itu atau tekan **I** sekali lagi untuk menutup alat itu. Klik muka, tepi atau titik pada bahagian, lekapan atau bahan kerja: satu pilihan membaca cirinya (ketinggian, luas dan normal sesuatu muka, diameter dan kedalaman lubang, panjang tepi, X Y Z sesuatu titik), dan pilihan kedua menambah dX, dY, dZ, jarak lurus dan, bagi dua muka rata yang selari, jurang di antaranya. Bacaan adalah dalam WCS persediaan aktif (lalai) atau dalam World, dan menyatakan sejauh mana tepatnya jejaring model itu. Pengukuran tidak mengubah apa-apa dan tidak menambah langkah buat asal. Melalui MCP, `measure` memberikan bacaan yang sama.
- **Baris petunjuk** di bawah pil menamakan input yang aktif. Semasa rehat, ia menyenaraikan tindakan tetikus. Gerak isyarat skrin sentuh menunjukkan ketik, putaran pandangan dengan satu jari, anjakan dengan dua jari dan zum cubit. Gerak isyarat pad sentuh jitu menunjukkan anjakan dan zum cubit. Baris itu juga menamakan mod kamera semasa seretan berlangsung.
- **Petunjuk ketinggian** di sebelah kiri atas menyenaraikan ketinggian operasi yang terbuka, setiap satu dengan warna dan nilainya. Ketinggian Z dipaparkan dalam paparan sebagai satah rata. Pada operasi putar, ketinggian yang merupakan jejari dipaparkan sebagai silinder tembus pandang di sekeliling paksi putaran, dan nilainya bermula dengan "R".
- **Petunjuk jenis gerakan** di sebelah kiri atas menyenaraikan jenis gerakan bagi laluan alat yang ditunjukkan oleh paparan (Feed, Plunge, Rapid), setiap satu dengan warna laluannya. Ia muncul apabila laluan dipaparkan, dan pada tab Simulate. Ia memberi tempat kepada petunjuk ketinggian semasa kumpulan Heights bagi sesuatu operasi terbuka, jadi kedua-dua kad itu tidak pernah berada bersama.
- **Anak panah arah** pada laluan ialah anak panah kecil berisi dalam warna kedua (hijau kebiruan pada port pandangan gelap). Saiznya kekal lebih kurang sama pada setiap tahap zum, dan laluan yang panjang mempunyai satu anak panah bagi satu bentangan hantaran yang panjang.
- **Kompas pandangan** di sebelah kanan atas paparan mempunyai enam hujung paksi. Klik satu hujung untuk melihat di sepanjang paksi itu; klik sekali lagi untuk melihat dari sisi yang bertentangan. **Home** memuatkan seluruh babak dalam paparan, dan seretan pada kompas memutar pandangan mengelilingi model. Pandangan isometrik ialah butang **Iso** pada bar alat. Kapsyen di bawah kompas menamakan ofset titik sifar bahan kerja yang aktif dan pandangan.
- **Pandangan lalai** melihat dari sisi operator, dari hadapan dan atas (+X, -Y, +Z).
- **WCS page** menyatakan, dalam teks tuding bagi butang suku pusingan yang dikelabukan, sebab butang itu dikelabukan. Baris Flip X, Flip Y dan Flip Z kelihatan seperti butang.

### Rupa dan kontras

Antara muka ini menggunakan palet SolidCraft, muka taip IBM Plex dan peraturan kontrasnya: teks isi mempunyai kontras sekurang-kurangnya 4.5:1 dan label sekunder sekurang-kurangnya 3:1 pada tema terbina dalam. Tab operasi yang terbuka dan butang utama yang didayakan menggunakan isian warna aksen yang lebih gelap supaya labelnya memenuhi peraturan itu. Pil **Donate** ialah kawalan bar aplikasi biasa, dalam rona bar itu sendiri, supaya **Generate** kekal sebagai satu-satunya tindakan utama. Amaran, ralat dan kejayaan mengekalkan warnanya sendiri. Tetingkap, dialog dan menu mempunyai sempadan halus, penjuru yang lebih bulat dan bayang, dan kawalan borang (kotak semak, butang, senarai juntai bawah, medan nombor) adalah daripada kit; medan nombor yang anda tinggalkan tanpa menaip mengekalkan nilai tepatnya.

Halakan penuding pada mana-mana butang reben untuk membaca fungsinya. Operasi yang dikelabukan menyatakan sebabnya dalam petua alatnya, contohnya "No tool yet - add one (Setup > Tools)" (Belum ada mata alat - tambah satu) atau "No stock yet - set up stock first (Setup > Stock)" (Belum ada bahan kerja - sediakan bahan kerja dahulu).

Setiap pintasan papan kekunci dan gerak isyarat tetikus, bagi Windows, Linux dan macOS, terdapat pada halaman [Papan kekunci dan tetikus](@/guide/getting-started/keyboard-and-mouse.md).

### Halaman mula

Apabila anda memulakan CamCraft tanpa menamakan sebarang fail, ia membuka semula projek yang terbuka semasa kali terakhir aplikasi ditutup dengan betul, jika **Reopen the last project at start** dihidupkan (Settings > Appearance). Jika tidak, ia menunjukkan halaman mula sebagai ganti anak tetingkap. Halaman itu menyenaraikan projek terkini anda, yang paling baharu dahulu. Klik sesuatu projek untuk membukanya. Fail projek yang tidak lagi berada di tempatnya dikelabukan dan ditandai **(missing)**; tuding padanya untuk melihat lokasi asalnya. Halaman itu juga mempunyai **Open project…**, **New project** dan **Back to the project**.

Butang **Home** pada bar aplikasi menunjukkan halaman itu semula pada bila-bila masa. Tekan butang itu sekali lagi, atau pilih **Back to the project**, untuk kembali ke dokumen anda. Halaman itu tertutup sendiri apabila dokumen berubah, contohnya apabila sesuatu projek dibuka. Membuka projek dari halaman itu akan bertanya dahulu jika anda mempunyai perubahan yang belum disimpan, sama seperti mana-mana pembukaan projek. Reben menunjukkan nombor versi apabila ada ruang.

### Membuka projek contoh

Pakej keluaran menyertakan projek contoh dalam folder `examples` di sebelah aplikasi. Pilih {{ <icon name="file-import" /> }} **Open** dalam kumpulan File pada tab **Setup**, kemudian **Open example**, dan pilih satu projek. Senarai itu menunjukkan fail projek (`.cc` dan `.camproj`) dalam folder itu mengikut susunan nama. Jika folder itu tidak mengandungi satu pun, entri tersebut tertulis **No example projects**. Entri itu tiada apabila folder tersebut tidak ditemui dan dalam binaan pelayar. Membuka contoh akan bertanya dahulu jika anda mempunyai perubahan yang belum disimpan, sama seperti mana-mana pembukaan projek.

### Membuka fail dari baris perintah

Fail boleh laku desktop menerima satu fail pada baris perintah:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Fail model diimport; fail projek dibuka. Pilihan boleh disertakan bersama laluan. Fail yang tidak boleh dibaca, sambungan fail yang tidak dikenali atau berbilang laluan fail menghasilkan mesej status `open refused` dan meninggalkan projek kosong. Lihat [Baris perintah](@/guide/automate/cli.md#open-a-file-in-the-window) untuk sambungan fail yang disokong dan perbezaannya daripada alat tanpa antara muka grafik (headless). Pembukaan secara headless bagi projek yang fail model terpautnya telah berubah sejak simpanan terakhir masih membuka projek itu: fail yang berubah itu diimport semula, dan pembukaan itu tidak dikira sebagai gagal.

### Apa yang anda lihat selepas membuka dokumen

Membuka dokumen membingkaikan kamera pada bahagian dan bahan kerja yang dibuka, jadi putaran orbit berpusing mengelilingi bahagian itu dan bukan mengelilingi sasaran pandangan lama. Tekan F untuk membingkaikan semula pada bila-bila masa. Pada mesin larik, port pandangan meletakkan paksi pengumpar dari kiri ke kanan dengan gelongsor lintang di atas (mesin gabungan larik dan kisar, iaitu mesin larik dengan alat bermotor, mengekalkan pandangan pengisaran). Ini hanya mengubah pandangan, bukan ofset titik sifar bahan kerja atau atur cara yang telah dipascaproses.

### Notis kemas kini

Aplikasi desktop menyemak GitHub Releases semasa dimulakan, paling banyak sekali dalam 24 jam. Apabila ia menemui versi yang lebih baharu, **Update available: vX.Y.Z** muncul pada reben. Pilihnya untuk membuka nota keluaran dalam pelayar anda. Untuk mematikan semakan semasa permulaan, nyahtanda **Check for updates** dalam **Settings**.

### Perihal

**Settings** mempunyai bahagian **Perihal**: apa itu CamCraft, pautan penyelenggara dan repositori, **Version**, **Build time** dan **Source commit** bagi binaan tersebut, pautan ke notis pihak ketiga dan lesen CamCraft, serta senarai **Contributors** yang mengandungi nama log masuk GitHub awam. Senarai itu disimpan dalam binaan dan dipaparkan di luar talian; binaan tanpa senarai itu menyatakannya. Bot, penyelenggara dan nama log masuk dalam senarai pengecualian diri tidak disenaraikan. CamCraft bebas daripada Autodesk, yang memiliki tanda dagangan HSMWorks.

### Tema dan pembaca skrin

Reben, kapsyen kumpulannya, tab operasi dan pepohon pelayar mengambil saiz dan warnanya daripada tema, jadi teks dan glif mudah dibaca dengan jelas dalam kedua-dua Horizon Day dan Teal Night. Baris pelayar, togol matanya dan baris menu konteks membawa label kebolehcapaian, jadi pembaca skrin atau ujian automatik boleh menamakannya.

Senarai tema pada halaman **Appearance** dalam **Settings** mempunyai **Dark** dan **Light** di bahagian awal, kemudian tema terbina dalam bagi gaya SolidCraft, seperti Nord, Gruvbox, Tokyo Night dan SolidCraft 95. Senarai tema pendek (**View > Theme** dan butang tema pada reben) berakhir dengan **More themes…**, yang membuka halaman tersebut. Tema mengubah tetingkap, menu dan panel; paparan 3D mengekalkan latar Dark atau Light, jadi laluan alat, gerakan dan amaran dibaca sama dalam setiap tema. **Browse…** memuatkan fail tema dalam format CamCraft sendiri atau dalam format tema SolidCraft. Tema yang tidak dapat dibaca oleh mod penglihatan warna yang aktif akan ditolak semasa dipilih, dengan mesej yang menyebut nama tema itu ("theme not selected: ..."), dan tiada apa-apa yang berubah.

### Lebar garisan dan antialias

Buka **Settings** pada bar aplikasi, kemudian pilih **Graphics** untuk menetapkan cara port pandangan melukis:

- **Line width** (1, 1.5, 2 atau 3 pt; 1.5 ialah lalai) menetapkan lebar laluan alat, satah ketinggian, garis bentuk dan paksi. Garisan ini sentiasa mempunyai tepi yang licin.
- **Anti-aliasing** (Off, 2x atau 4x; 4x ialah lalai) melicinkan tepi model dan bahan kerja. 4x menggunakan memori grafik paling banyak; kurangkannya pada cip grafik bersepadu yang perlahan. Bilangan yang tidak ditawarkan oleh peranti grafik tetap dipaparkan, tetapi tidak boleh dipilih.

Kedua-dua pilihan itu disimpan untuk permulaan yang seterusnya.

Tetingkap **Settings** mempunyai senarai halaman di sebelah kiri dan medan carian yang mencari tetapan pada setiap halaman. Sesuatu pilihan kelihatan serta-merta, tetapi ia hanya ditulis apabila anda mengklik **Apply** atau **OK**. **Cancel**, atau Esc, membatalkan setiap perubahan dan mengembalikan tetapan kepada keadaan sebelumnya. **Restore page defaults** menetapkan semula halaman yang terbuka kepada nilai lalainya. Tetapan tidak termasuk dalam sejarah buat asal.

## Kad Issues

**Issues card** ialah tetingkap maklumat dan ralat di bawah paparan. Ia ialah kad dalam hos panel seperti kad yang lain, jadi anda boleh melabuhkan, melipat dan mengapungkannya. Susun atur baharu bermula dengan kad itu tertutup, dan kad yang tertutup dipaparkan sebagai pil. Baris tabnya mempunyai tiga tab: **Issues**, dengan bilangan isu terbuka; **Jobs**, dengan bilangan penjanaan yang sedang berjalan dan menunggu; dan **Checks**. Kad itu terbuka pada Issues.

### Issues

Tab Issues mempunyai satu baris untuk setiap isu terbuka. Setiap baris ialah kad laporan: tajuknya ialah punca dalam satu ayat, subtajuknya ialah perkataan bagi tahapnya (failed, stale, review atau note), dan ia mempunyai satu butang pembaikan. Buka lipatan sesuatu baris untuk melihat butirannya; **Copy details** menyalin keseluruhan punca, dan punca itu juga terdapat dalam teks tuding baris tersebut. Butang **Report** pada kad membuka tetingkap untuk melaporkan masalah. Butang **Delete** pada kad tidak memadamkan apa-apa: sesuatu isu hilang apabila puncanya dibaiki, dan baris status menyatakannya. Baris yang gagal dipaparkan dahulu, dan nombor pada tab mengira semua baris.

| Punca | Butang | Fungsinya |
|---|---|---|
| Mata alat tidak sesuai untuk operasi | **Choose tool** | Membuka halaman operasi pada baris Tool (mata alat) |
| Pascapemproses menolak operasi | **Show warnings** | Membuka halaman operasi |
| Penjanaan terakhir operasi itu gagal (keadaan Failed yang disimpan, lihat [Membaca penolakan](@/guide/reference/refusals.md)) | **Regenerate** | Menjana operasi itu semula, sama seperti butang Generate operasi tersebut |
| Tetingkap **Post refused** sedang terbuka | **Show refusal** | Membawa tetingkap itu ke hadapan |
| Laluan alat sudah lapuk | **Regenerate** | Menjana operasi itu semula, sama seperti butang Generate operasi tersebut |
| Operasi itu mempunyai amaran untuk dibaca | **Show warnings** | Membuka halaman operasi |
| Operasi itu hanya mempunyai nota kemasukan | **Show warnings** | Membuka halaman operasi |
| Sesuatu persediaan tiada mesin | **Choose machine** | Membuka halaman Machine bagi persediaan itu |

Operasi yang tidak pernah dijana tiada baris; pelayar menunjukkannya sebagai **never**. Baris-baris itu membaca keadaan operasi yang sama seperti pelayar, jalur Properties dan baris status, jadi keempat-empatnya tidak pernah bercanggah. Kad itu ialah satu-satunya tempat yang memberitahu sebab sesuatu kegagalan: penjanaan yang gagal membuka kad pada barisnya, dan jalur serta baris pelayar merujuk kepadanya. Baris penolakan kekal selepas anda menyunting dokumen, dan ia menambah "The document has changed since." Baris itu hilang apabila pascapemprosesan berjaya, apabila anda menutup tetingkap **Post refused**, atau apabila anda membuka atau memulakan dokumen lain.

### Jobs

Tab Jobs mempunyai satu baris untuk penjanaan yang sedang berjalan: operasi, masa ia telah berjalan, sejauh mana kemajuannya (peratus, atau langkah apabila penjana tidak memberikan jumlah keseluruhan), satu bar dan **Cancel**. Setiap kerja yang menunggu juga mempunyai baris dengan **Cancel**. Cancel pada sesuatu baris menghentikan kerja itu sahaja, dan giliran diteruskan; **Cancel generation** dalam tindihan paparan masih menghentikan kerja yang sedang berjalan dan menggugurkan giliran. Di bawahnya, tab itu menyenaraikan operasi yang gagal dan yang ditolak (setiap satu tertulis "see Issues"), kegagalan yang tidak direkodkan oleh mana-mana keadaan operasi, bersama keseluruhan puncanya, dan kerja yang baru-baru ini berakhir, sama ada selesai dijana atau dibatalkan. Label tab mengira yang gagal dan yang ditolak secara berasingan, contohnya "Jobs 0 · 1 failed". Pascapemprosesan yang sedang berjalan mendapat baris pertama.

### Checks

Tab Checks mempunyai tiga baris: **Collision**, **Machine travel** dan **Fixture**. Setiap satu memaparkan lulus, gagal atau tidak dijalankan. Sesuatu semakan lulus hanya apabila setiap operasi mempunyai laluan mata alat yang terkini dan tiada apa-apa ditemui; jika tidak, semakan itu tidak dijalankan, dan menyatakan berapa banyak. Tanpa mesin, semakan jarak gerakan paksi dan lekapan tidak dijalankan. Baris Fixture mengira jasadnya. Jika tiada perlanggaran ditemui dan satu jasad dilangkau, baris itu memaparkan **partly checked** dan "Not checked: ghost (no geometry to read)." (tidak disemak: tiada geometri untuk dibaca). Semakan yang gagal dipaparkan pada label tab ("Checks · 1 failed"). Sekatan pascapemproses masih terpakai.

### Pil Issues

Lipat atau tutup kad itu dan ia menjadi **Issues pill** di bahagian kiri bawah pandangan. Pil itu memaparkan "Issues", kemudian satu glif dan kiraan dalam bentuk teks, contohnya "1 failed · 1 note". Tetingkap **Post refused** yang masih terbuka dikira berasingan sebagai "refused", jadi kiraan "failed" sama dengan bilangan operasi yang gagal dan ditolak dalam pil pelayar. Satu klik pada pil itu membuka kad semula. Butang tutup pada pil tidak mengosongkannya ("Issues cannot be cleared", iaitu isu tidak boleh dikosongkan): isu-isu hilang apabila puncanya dibetulkan.

<a id="a-first-toolpath"></a>

## Laluan mata alat yang pertama

1. **Import satu model.** Klik {{ <icon name="folder-open" /> }} **Model** dan pilih fail STL, OBJ atau STEP. Jika jejaring yang diimport mempunyai lubang, halaman model itu mempunyai **Repair mesh**, yang mengimpal bucu dan mengisi lubang serta melaporkan apa yang diubahnya. Cangkerang tertutup STL dan OBJ yang mempunyai arah lilitan ke dalam dipusingkan ke luar semasa import, supaya semakan pepejalnya menggunakan bahagian luar bahagian itu. Cangkerang tertutup STEP yang menghasilkan jejaring dengan dinding yang hilang boleh dimuatkan sebagai **Incomplete** untuk paparan dan persediaan. Halamannya menamakan lubang itu; setiap operasi padanya ditolak di pascapemproses. Eksport semula model yang sempurna atau import fail STL; menaikkan had bilangan faset tidak membaiki dinding yang hilang.
2. **Tetapkan bahan kerja.** Klik {{ <icon name="tree-stock" /> }} **Stock**. Bahan kerja ialah kotak, silinder atau salinan sesuatu model.
3. **Letakkan ofset titik sifar bahan kerja.** Klik {{ <icon name="tree-wcs" /> }} **Origin** untuk menetapkan sistem koordinat bahan kerja (WCS) yang digunakan untuk menulis atur cara itu.
4. **Tambah mata alat.** Klik {{ <icon name="tools" /> }} **Tools**, kemudian **New tool…**. Isikan jenis dan saiz pemotong, kemudian pilih **Add tool**. Lihat [Mata alat dan pustaka data mata alat](@/guide/set-up/tools.md) untuk pemegang mata alat, nombor mata alat, serta import dan eksport pustaka `.camtools`.
5. **Tambah operasi.** Pilih satu daripada kumpulan operasi, contohnya {{ <icon name="op-face" /> }} **Face** pada tab **2D**. Halamannya dibuka dengan tab: Geometry, Heights, Passes, Lead in / Lead out, Feeds (dan Machine untuk beberapa jenis). Sesuatu jenis hanya memaparkan tab yang ada tetapan untuknya.
6. **Jana.** Klik {{ <icon name="act-generate" /> }} **Generate** di bahagian bawah halaman. **Apply** menerapkan tetapan yang disunting tanpa menjana; **Clear toolpath** membuang laluan alat tetapi mengekalkan operasi.
7. **Semaknya.** Gunakan {{ <icon name="act-simulate" /> }} **Simulate** untuk memainkan atur cara terhadap bahan kerja, dan {{ <icon name="tree-stock" /> }} **Deviate** untuk membandingkan bahan kerja yang telah dimesin dengan model.
8. {{ <icon name="device-floppy" /> }} **Save** projek (`.cc`) dan {{ <icon name="act-post" /> }} [pascaproses](@/guide/check-and-post/posting.md) projek itu.

Lagi tugasan: [Aliran kerja biasa](@/guide/getting-started/workflows.md).

Bahagian pertama yang lengkap, setiap satu pada satu mesin: [Bahagian penghala pertama anda](@/guide/getting-started/first-router-part.md) (kerja penghala untuk bahan kepingan) dan [Bahagian 4 paksi pertama anda](@/guide/getting-started/first-4axis-part.md) (kerja 3+1 berindeks pada Tormach 770MX dengan microARC 4). Pada mesin yang sama, [Atur cara 4 paksi berterusan pertama anda](@/guide/getting-started/first-continuous-4axis-part.md) melakukan pascapemprosesan dan menjalankan di udara, tanpa memotong bahan, satu atur cara yang memutarkan paksi A semasa gerakan hantaran.

## Buat asal

Setiap perubahan pada dokumen ialah satu arahan, jadi Ctrl+Z dan Ctrl+Y (Cmd+Z dan Cmd+Y pada macOS) melangkah melalui import, bahan kerja, mata alat, tetapan operasi dan persediaan. Perubahan tema, menggerakkan pandangan, menuding dengan penuding dan kedudukan main balik simulasi tidak termasuk dalam sejarah.

Sebelum anda mengimport model, baca [Unit dan koordinat](@/guide/reference/units-and-coordinates.md): fail STL atau OBJ tidak mempunyai unit, dan ralat sebanyak 25.4 kali ganda mudah terlepas pandang.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

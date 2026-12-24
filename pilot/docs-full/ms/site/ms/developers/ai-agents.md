+++
title = "Menyumbang dengan ejen AI"
description = "Bermula dengan Claude Code pada CamCraft, aliran dari isu hingga gabungan, dan apa yang kami pelajari semasa menjalankan ejen pada beberapa mesin."
weight = 5
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Kebanyakan perubahan CamCraft ditulis oleh ejen pengekodan AI (Claude Code, Codex dan lain-lain) yang dijalankan oleh penyumbang pada mesin mereka sendiri. Halaman ini ialah bahagian praktikalnya: cara bermula, cara kerja mengalir daripada isu ke `main`, dan perangkap yang kami temui. Peraturan itu sendiri terdapat dalam [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); jika halaman ini dan `AGENTS.md` berbeza, `AGENTS.md` yang betul.

Soalan dan penyelarasan dibuat di [Discord CamCraft](https://discord.gg/bBWjkAgX5).

## Jam pertama anda

1. **Ucapkan helo** di [Discord CamCraft](https://discord.gg/bBWjkAgX5): mesin CNC apa yang anda ada, dan apa yang anda ingin kerjakan.
2. **Apa yang anda perlukan:**
   - akaun GitHub, dan [GitHub CLI](https://cli.github.com/) yang telah dilog masuk (`gh auth login`) - ejen menggunakannya untuk membaca isu dan membuka PR;
   - [Rust](https://rustup.rs/) stabil, dan `git`; pada Linux, binaan GUI juga memerlukan `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` dan `libx11-dev` (nama Debian/Ubuntu);
   - ejen pengekodan AI. Claude Code memerlukan pelan Claude berbayar atau kredit API; pelan Pro sudah memadai untuk bermula, penggunaan yang lebih berat memerlukan pelan Max. Ejen lain (Codex dan seumpamanya) juga boleh digunakan - mereka membaca `AGENTS.md` yang sama;
   - ruang cakera kosong: kira-kira 30 GB untuk bermula, lebih banyak bagi setiap worktree tambahan (lihat di bawah).
3. **Fork, klon, bina:** fork `NeoTech/Camcraft` di GitHub, klon fork anda, tambahkan repositori asal sebagai `upstream`, kemudian lihat ia berjalan:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Binaan pertama mengambil masa yang agak lama; binaan seterusnya pantas. Kemahiran `/fork-sync` memastikan `main` dan fail proses dalam fork anda selaras dengan projek.
4. **Cari isu pertama:** pepijat yang terbuka, belum dituntut dan berlabel usaha kecil - [pepijat P3/P7, usaha rendah atau sederhana](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Baca isu itu dan komennya, kemudian tuntutnya dengan satu komen.
5. **Minta ejen anda melakukannya:** dalam Claude Code, `/work-issue <number>` menjalankan seluruh aliran di bawah. Baca PR drafnya sebelum anda menandakannya sebagai sedia.

## Bermula dengan Claude Code

1. Pasang [Claude Code](https://claude.com/claude-code) dan rantaian alat Rust yang stabil, kemudian fork dan klon repositori itu.
2. Mulakan Claude Code dalam klon itu. Ia membaca `AGENTS.md` secara automatik, dan kemahiran projek dalam `.claude/skills/` tersedia sebagai arahan garis miring:
   - `/work-issue` - tuntut satu isu, buat cawangan daripada `main` yang terkini, baiki isu itu dengan ujian penetap, jalankan gate pantas, buka PR draf.
   - `/gh-issues` - baca, failkan dan kemas kini isu mengikut cara yang dikehendaki oleh projek.
   - `/gate` - jalankan satu peringkat gate ujian.
3. Pilihan: CamCraft mempunyai pelayan MCP (`camcraft-cli mcp`), supaya ejen boleh mengendalikan dokumen CAM tanpa antara muka untuk menghasilkan semula pepijat atau menyemak hasil ([AI dan automasi](@/guide/automate/ai.md)).

Tugas pertama yang baik ialah isu `P3` atau `P7` dengan `effort:low` atau `effort:medium`. Pepijat (`P1`-`P3`) sentiasa paling dialu-alukan.

## Daripada isu ke `main`

1. **Lihat dahulu apa yang terbuka.** Sebelum anda bermula, cari dalam PR dan isu yang terbuka untuk perubahan yang sama: nombor lain bagi pepijat yang sama, atau PR yang mengubah fail yang sama (`gh pr list --state open --json number,title,files`). Jika seseorang sudah mengerjakannya, berikan komen di situ dan bukannya memulakan salinan kedua - dua PR untuk satu perubahan tidak boleh kedua-duanya digabungkan.
2. **Pilih dan tuntut.** Isu terbuka ialah senarai kerja, disusun mengikut keutamaan (`P1` dahulu; `P?` digantung, jangan usik). Tuntut isu dengan memberikan komen `claimed: <who> · <plan>` - komen ialah tuntutan. Baca komen dahulu: tuntutan orang lain yang masih aktif bermakna isu itu sudah diambil.
3. **Buat cawangan daripada `main` yang terkini**, satu isu bagi setiap cawangan, sebaik-baiknya satu git worktree bagi setiap isu.
4. **Baiki dengan ujian penetap** - ujian yang gagal sebelum pembaikan dan lulus selepasnya. Jalankan gate pantas: `cargo xtask gate quick --base main`.
5. **Buka PR draf.** Isi PR disemak oleh penyemak, jadi masukkan semuanya pada kali pertama:
   - apa yang berubah, bacaan (nombor, sebelum dan selepas), nama ujian penetap, dan apa yang *tidak* diuji;
   - `Changelog:` dengan satu baris (atau `none` untuk dokumentasi/ujian);
   - `Fixes #N` (atau `Refs #N` untuk kerja separa);
   - `Process change: yes` jika anda telah mengubah fail proses (`AGENTS.md`, `.claude/`, `xtask/`, skrip gate);
   - **tangkapan skrin sebelum/selepas** bagi sebarang perubahan UI yang kelihatan, sebagai imej pada cawangan khas untuk imej sahaja dalam fork anda (jangan sekali-kali dalam cawangan PR itu sendiri);
   - sebab bagi sebarang binari ujian peringkat atas yang baharu (atau tambahkan ujian itu pada set ujian sedia ada).
6. **Tandakannya sebagai sedia** apabila gate berwarna hijau dan isi PR lengkap.
7. **Semakan.** Penyemak projek memeriksanya: mereka membinanya setelah digabungkan dengan `main`, menjalankan ujian yang disentuhnya dan membacanya berdasarkan peraturan projek. Perubahan yang boleh menjejaskan G-code yang dipascaproses, perlanggaran, simulasi atau geometri mendapat semakan keselamatan yang lebih mendalam. Penemuan dikembalikan sebagai komen PR; baiki pada cawangan yang sama dengan push biasa (jangan sekali-kali force-push).
8. **Gabung.** Sebaik sahaja semakan bersih, penyelenggara menggabungkannya. Jika `main` telah berubah dan PR anda berkonflik, gabungkan `main` ke dalam cawangan anda apabila diminta - anda tidak perlu mengejar setiap gabungan.

**Sesebuah siri bermula dengan bentuknya.** Jika sesuatu ciri memerlukan beberapa PR bertindan, buka PR pertama dahulu dan nyatakan bahawa ia memulakan satu siri. Apabila ia menetapkan bentuk yang menjadi asas kepada yang lain (jenis, format fail, API, medan fail projek), ia mendapat semakan reka bentuk sebelum bahagian seterusnya dimasukkan - lebih murah daripada mengerjakan semula lima PR.

Dokumen yang tertinggal (tangkapan skrin, `Process change:`, `Changelog:`) ialah sebab paling biasa bagi pusingan semakan kedua. Sepuluh saat pada isi PR menjimatkan sejam semakan semula.

## Petua dan perangkap

- **Cakera.** Setiap worktree mempunyai `target/` sendiri: 10-25 GB untuk binaan biasa, dan 150-200 GB setelah lorong berat mod keluaran dijalankan di dalamnya. Buang worktree sebaik sahaja PRnya digabungkan (`git worktree remove`), dan pantau ruang kosong jika anda menjalankan beberapa ejen.
- **Cache kompilasi.** [sccache](https://github.com/mozilla/sccache) menjadikan worktree baharu murah: `cargo xtask gate` menggunakannya secara automatik apabila ia berada pada `PATH`. Jangan sekali-kali tetapkan `CARGO_TARGET_DIR` (ia merosakkan cache merentas worktree dan mencampurkan crate antara binaan serentak). Jika binaan tergantung, pelayan sccache mungkin tersangkut: `sccache --stop-server` dan bina semula.
- **Satu gate bagi setiap checkout.** Jangan pull atau tukar cawangan dalam sesuatu checkout semasa gate sedang berjalan di situ; berikan setiap kerja serentak worktree sendiri.
- **Arahan yang lama.** Binaan dan gate mengambil masa beberapa minit. Jalankannya di latar belakang (atau dalam subejen) dan bukannya menyekat sesi.
- **Kegagalan yang bukan berpunca daripada anda.** Jika ujian berat gagal, semak dahulu pada `main` tanpa perubahan anda: kegagalan yang turut berlaku pada `main` tidak menyekat PR anda.
- **Windows.** Repositori menetapkan penamat baris LF (`.gitattributes`). Ujian UI GPU boleh menjadi tidak stabil pada komputer riba GPU hibrid (dua penyesuai grafik).
- **macOS.** Volum APFS lalai tidak peka huruf besar kecil: ujian yang mencipta fail dengan nama yang berbeza hanya pada huruf besar atau kecil akan berkelakuan berbeza di situ.

## Lebih daripada satu komputer

Ejen dapat diperluas dengan baik merentas mesin jika setiap mesin menjalankan kumpulan kerja kecilnya sendiri:

- **Satu baris gilir bagi setiap mesin.** Fail teks berisi kerja (`work N`, `review N`, `fixup N`) dan bilangan maksimum kerja serentak; satu gelung memulakan kerja seterusnya apabila satu slot kosong. Sesi penyelaras membekalkan baris gilir itu melalui SSH.
- **Satu worktree dan satu `target/` bagi setiap kerja.** Direktori binaan yang dikongsi merosakkan satu sama lain.
- **Elakkan kerja berganda.** Sebelum memasukkan semakan atau pembaikan ke dalam baris gilir, pastikan tiada mesin lain yang sudah menjalankannya untuk PR dan commit yang sama. Dua penyemak dalam satu worktree akan saling menimpa.
- **Padankan kerja dengan mesin.** PR besar (get dengan 1,000+ langkah ujian) patut dijalankan pada mesin paling laju; semakan kecil boleh dijalankan di mana-mana.
- **Kawal rentak penggunaan langganan.** Berikan setiap pelan AI belanjawan mingguan dan agihkannya sepanjang minggu, supaya satu hari yang sibuk tidak menghabiskannya; hantar kerja murah (triaj, saringan isu, penyelidikan) kepada model yang lebih murah.

## Menggunakan subejen

- Biarkan **subejen** menjalankan get, semakan dan penyelidikan sementara sesi utama terus merancang; hasilnya dikembalikan sebagai ringkasan pendek.
- **Jangan sekali-kali menyemak perubahan anda sendiri** dengan ejen yang menulisnya - penyemak bebas menemui perkara yang terlindung oleh konteks penulis.
- Gunakan **model yang lebih kuat untuk kerja peringkat keselamatan** (laluan mata alat pemotong (toolpath), pascapemproses (post), simulasi, geometri) dan model yang lebih murah untuk pemeriksaan dokumentasi dan triaj.
- Pastikan arahan ringkas kepada subejen itu khusus: nombor isu atau PR, perkara yang perlu diperiksa, dan perkara yang tidak boleh disentuh.

## Bukan pengekod? Cara membantu tanpa ejen

### Isu ialah senarai kerja tertunggak

Setiap kerja pada CamCraft ialah satu [isu GitHub](https://github.com/NeoTech/Camcraft/issues) yang terbuka: pepijat, ciri, penyelidikan, dokumentasi. Tiada pelan hala tuju yang berasingan. Ini bermakna senarai isu ialah tempat bantuan diperlukan, walaupun tanpa menulis kod:

- **Baca dan beri komen.** "Saya juga melihat perkara ini, pada <machine>, dalam versi X" atau sebuah model yang menunjukkan masalah itu menjadikan isu lebih mudah dibaiki dan menaikkan keutamaannya.
- **Failkan isu yang baik.** Gunakan templat (pepijat, laluan mata alat pemotong, UI/UX, ciri). Laporan pepijat yang baik mengandungi: apa yang anda lakukan, apa yang berlaku, apa yang anda jangkakan, versi CamCraft, mesin dan pengawal anda, serta fail projek (`.cc`) atau model jika anda boleh berkongsinya. Satu masalah bagi setiap isu.
- **Periksa pembaikan.** Apabila sebuah isu menyatakan "fixed in PR #N" (dibaiki dalam PR itu), mencubanya pada mesin anda dan mengulas hasilnya merupakan bantuan yang sebenar.

### Menyumbang dengan reka bentuk

Bahagian ujian amat berharga: bentuk sebenar menemui pepijat sebenar. Jika anda mereka bentuk bahagian (dalam SolidCraft atau mana-mana CAD):

- Kongsi model **anda sendiri**, atau model yang lesennya membenarkannya, bersama isu yang masalahnya ditunjukkan oleh model itu (lampirkan fail STEP, atau projek `.cc` yang mengandunginya).
- Bahagian yang "sepatutnya mudah tetapi CamCraft menolaknya atau melakukan pemotongan yang salah" ialah jenis yang terbaik. Nyatakan apa yang anda jangkakan akan berlaku.
- Jangan muat naik CAD vendor atau model yang dimuat turun yang lesennya melarang perkongsian; sebaliknya, huraikan bentuknya.

## Saya ada mesin CNC - bagaimana saya boleh menggunakannya dengan CamCraft?

1. **Periksa apa yang sudah ada.** CamCraft dibekalkan dengan fail data kinematik dan had mesin (machine file) dalam [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) dan pascapemproses (dialek G-code) dalam [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak dan lain-lain. Jika dialek pengawal anda ada di situ, pilih fail mesin yang serupa dan tetapkan jarak gerakan paksi (travel) mesin anda - anda boleh bermula hari ini.
2. **Jika mesin CNC anda tiada**, buka satu isu (atau tanya di Discord) bertajuk `Machine: <make model>` dengan:
   - pengawal dan versinya (contohnya "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - jarak gerakan paksi dalam X, Y dan Z, serta inci atau mm;
   - julat kelajuan spindel, penukar mata alat atau pertukaran secara manual, bahan pendingin, kuar (probe);
   - ofset titik sifar bahan kerja (work offset) yang anda gunakan (G54...);
   - satu atur cara pendek yang diketahui diterima oleh pengawal itu, yang anda tulis dengan tangan atau ambil daripada manual pengawal.
3. **Pemotongan pertama ialah gerakan suapan tanpa memotong (air cut).** Jalankan setiap atur cara baharu di udara pada ketinggian yang melepasi bahagian, tanpa menyentuhnya (atau dalam simulator pengawal), sebelum anda membuat pemotongan pada logam atau kayu, dan laporkan apa yang dilakukan oleh pengawal - penggera, baris tempat ia berhenti, apa-apa yang tidak dijangka.

## Bilik bersih: apa yang boleh dan tidak boleh kami gunakan

CamCraft ialah projek bilik bersih (clean-room): ia dibina hanya daripada piawaian awam, manual pengawal dan mesin, pengetahuan pemesinan am dan ujian kami sendiri - tidak sekali-kali daripada kod atau output produk CAM lain. Ini memastikan projek ini kekal bebas untuk digunakan dan dikongsi. Dalam amalan:

- **Dialu-alukan:** model dan fail projek anda sendiri; atur cara yang anda tulis dengan tangan; manual pengawal dan mesin; rujukan G-code awam (RS-274, ISO 6983); ukuran dan foto daripada mesin anda sendiri.
- **Tolong jangan hantar:** G-code atau pascapemproses yang dihasilkan oleh program CAM lain (contohnya Fusion 360 atau HSMWorks), pustaka data mata alat (tool library) program tersebut, tangkapan skrin dialognya atau teks yang disalin daripada bantuannya. Walaupun sebagai contoh "beginilah rupa yang sepatutnya", kami tidak boleh membacanya. Sebaliknya, huraikan kelakuan yang anda mahu dengan perkataan anda sendiri.

## Ejen anda membantu dengan lebih daripada kod

Tanyalah ejen, dengan bahasa yang mudah, setiap kali ada sesuatu yang menghalang anda:

- **Terangkan satu langkah.** "Apakah yang diminta oleh komen semakan ini daripada saya?", "Apakah maksud ralat ini?", "Bimbing saya melalui isu ini."
- **Tangkapan skrin.** Ejen boleh memangkas tangkapan skrin kepada bahagian yang penting, atau memaparkan panel CamCraft tanpa antara muka paparan (headless) melalui rangka ujian UI - berguna untuk imej sebelum/selepas yang diperlukan bagi perubahan UI.
- **Tuliskannya.** Ubah apa yang anda lihat menjadi laporan pepijat yang jelas, huraian PR atau komen, dengan butiran yang dicari oleh penyemak.
- **Membaca manual untuk anda.** Cari bahagian manual pengawal anda yang penting, atau periksa atur cara G-code yang pendek baris demi baris.
- **Periksa sebelum anda menghantar.** "Adakah isi PR saya mengandungi semua yang dikehendaki oleh penyemak?"

## Jika ada sesuatu yang tidak jelas

1. Tanya ejen anda dahulu - ia telah membaca peraturan projek.
2. Tanya di [Discord CamCraft](https://discord.gg/bBWjkAgX5). Tiada soalan yang terlalu kecil.
3. Jika halaman ini atau panduan tidak jelas, itu satu pepijat: maklumkan di Discord atau buka satu isu. Kami lebih rela membaiki dokumentasi daripada kehilangan seorang pembantu.

## Kami semua sukarelawan

Semua orang di sini memberikan masa mereka sendiri, dan setiap sumbangan membantu: satu komen, satu ujian pada mesin anda, satu pembetulan salah taip, satu model yang menunjukkan pepijat, satu PR. Bersabarlah - semakan boleh mengambil masa beberapa jam atau sehari. Berbaik hatilah - anggaplah niat orang itu baik, ucapkan terima kasih, dan tumpukan maklum balas pada kerja, bukan pada orangnya. Pembantu baharu sentiasa dialu-alukan.

## Soalan lazim

**Saya tidak tahu Rust. Bolehkah saya masih membantu?** Boleh. Ejen menulis kod Rust; anda memandunya, membaca apa yang dikatakannya telah dibuat, dan memeriksa bahawa hasilnya melakukan apa yang diminta oleh isu itu. Banyak bantuan langsung tidak memerlukan kod: menguji binaan pada mesin dan pengawal sebenar anda, menghantar model dan G-code yang bermasalah, memeriksa pascapemproses berdasarkan manual pengawal anda, mencuba satu keluaran dan memberitahu apa yang mengelirukan anda, atau menambah baik panduan.

**AGENTS.md panjang. Perlukah saya membacanya?** Tidak - ejen anda yang membacanya. Mulakan dengan "Jam pertama anda" di atas. Apabila semakan meminta sesuatu, komen itu menyatakan apa yang diminta dan sebabnya.

**Saya bimbang akan merosakkan sesuatu.** Anda tidak mungkin dapat merosakkan `main`: setiap perubahan melalui PR, semakan dan ujian, dan tiada apa-apa yang sampai ke mesin tanpa proses itu. PR draf yang tidak ke mana-mana tidak merugikan apa-apa; tutup sahaja dan cuba isu lain.

**Ejen saya tersasar ke arah yang salah.** Hentikannya, lihat apa yang diubahnya (`git diff`), dan sama ada pandu ia kembali atau mulakan semula pada cabang baharu. Pastikan isu kekal kecil: satu pepijat, satu PR.

**Berapakah kosnya, dan berapa lama masanya?** Pembaikan kecil biasanya memerlukan satu sesi ejen dan satu atau dua jam perhatian anda yang tersebar sepanjang sehari (semakan berlangsung sementara anda melakukan perkara lain). Pada mulanya, pilih isu `effort:low` atau `effort:medium`; isu ini paling sedikit menggunakan pelan AI anda.

**Komputer saya kecil atau perlahan.** Kerjakan satu isu pada satu masa dalam satu worktree, pasang sccache, dan buang worktree selepas PR masing-masing digabungkan. Menguji dan melaporkan membantu sama banyak seperti menulis kod.

**Saya ada mesin CNC tetapi tiada persekitaran pembangunan.** Pemilik mesin CNC ialah antara pembantu yang paling berguna: pengawal sebenar mengesan perkara yang tidak dapat dikesan oleh ujian. Lihat "Saya ada mesin CNC" di atas, dan beritahu di Discord apa yang anda ada; kami menghantar atur cara kecil untuk diperiksa (sentiasa jalankan dahulu di udara, tanpa menyentuh bahan (air-cut), atau sebagai larian kering (dry-run)).

**Saya rasa terbeban. Dari mana saya patut bermula?** Ucapkan helo di Discord dan beritahu kami apa yang anda ada dan apa yang anda gemari. Seseorang akan menunjukkan kepada anda satu perkara kecil. Setiap penyumbang di sini bermula dengan satu isu kecil.

## Tempat untuk berbincang

- [Discord CamCraft](https://discord.gg/bBWjkAgX5) - soalan, mesin ujian, penyelarasan.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft dan SolidCraft, pasangan CAM dan CAD sumber terbuka, dengan pautan ke tapak web, GitHub dan papan pemuka status bagi setiap projek.

Terima kasih kepada panduan penyumbang SolidCraft, yang idea "lihat dahulu apa yang sedang terbuka", "berjalan dalam beberapa minit" dan "PR pertama dalam satu siri" daripadanya telah kami sesuaikan di sini (Apache-2.0).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

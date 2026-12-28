+++
title = "Papan kekunci dan tetikus"
description = "Setiap pintasan papan kekunci dan gerak isyarat penuding, untuk Windows, Linux dan macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini menyenaraikan kekunci dan gerak isyarat penuding yang diikat oleh CamCraft pada masa ini. Setiap baris telah disemak terhadap kod. Kekunci menggunakan kekunci perintah platform: Ctrl pada Windows dan Linux, Cmd pada macOS. Apabila sesuatu baris menyatakan **Control**, kekuncinya ialah kekunci Control fizikal pada setiap platform, bukan Cmd. Apa-apa yang tiada dalam jadual terdapat dalam [Belum diikat](#not-bound-yet).

## Fail dan Edit

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Dokumen baharu | Ctrl+N | Cmd+N |
| Buka model | Ctrl+I | Cmd+I |
| Buka projek | Ctrl+O | Cmd+O |
| Simpan | Ctrl+S | Cmd+S |
| Simpan Sebagai | Ctrl+Shift+S | Cmd+Shift+S |
| Jalankan pascapemproses untuk atur cara | Ctrl+P | Cmd+P |
| Keluar | Ctrl+Q | Cmd+Q (Quit dalam menu aplikasi melakukan perkara yang sama) |
| Buat asal | Ctrl+Z | Cmd+Z |
| Buat semula | Ctrl+Y atau Ctrl+Shift+Y | Cmd+Y atau Cmd+Shift+Y |
| Salin operasi yang dipilih | Ctrl+C | Cmd+C |
| Tampal operasi yang disalin | Ctrl+V | Cmd+V |
| Padam item yang dipilih | Delete | Fn+Delete (kekunci padam ke hadapan; tidak disemak pada perkakasan) |
| Sahkan nilai yang ditaip (medan parameter dan belanjawan langkah) | Enter | Enter (Return) |

Baharu, buka, simpan, pascaproses, keluar, salin, tampal dan padam tidak melakukan apa-apa semasa medan teks menerima input papan kekunci, jadi huruf yang ditaip tidak sekali-kali membuka dialog. Buat asal dan buat semula berfungsi di mana-mana.

Kekunci yang mengubah dokumen di sebalik tetingkap (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P dan I) juga tidak melakukan apa-apa semasa tetingkap pustaka, editor, tetapan atau gesaan terbuka, seperti tetingkap Tool library, dan baris status menyatakan tetingkap mana yang memegang kekunci itu; kekunci File (New, Open, Save, Post, Quit) masih berfungsi.

## Tetingkap dan gesaan

Escape menutup tetingkap teratas dalam satu tindanan: **Tips**, **Keyboard shortcuts**, **Panel setups**, entri **Set API key** dan tetingkap yang serupa. Satu tekanan menutup satu tetingkap, tidak sekali-kali tetingkap di bawahnya, dan Escape menunggu selagi ada gesaan yang terbuka. Menutup entri **Set API key** tidak menyimpan apa-apa.

Enter tidak sekali-kali menjawab gesaan yang meminta keputusan. Dalam **Unsaved changes**, klik **Save**, **Don't Save** atau **Cancel**; dalam gesaan tulis ganti, klik **Save As**, **Overwrite** atau **Cancel**. Escape dan butang tutup ialah **Cancel**.

## Operasi

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Jana operasi yang dipilih | Ctrl+G | Cmd+G |
| Simulasikan | Ctrl+M | Cmd+M |
| Cari arahan (di luar medan teks) | S | S |

## Pandangan

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Bingkaikan seluruh adegan | F | F |
| Tukar antara perspektif dan ortografik | P | P |
| Pusing pandangan sebanyak 15 darjah | Kekunci anak panah: Left, Right, Up atau Down | Sama |
| Pusing pandangan sebanyak 90 darjah | Shift dengan kekunci anak panah | Sama |
| Zum masuk atau zum keluar dengan faktor 1.25, pada pusat pandangan | PageUp atau PageDown | Sama |
| Ukur ciri: aktifkan atau tutup (di luar medan teks) | I | I |
| Besarkan skala antara muka | Ctrl+Plus atau Ctrl+Equals | Cmd+Plus atau Cmd+Equals |
| Kecilkan skala antara muka | Ctrl+Minus | Cmd+Minus |
| Tetapkan semula skala antara muka | Ctrl+0 | Cmd+0 |

## Tetikus dalam port pandangan

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Orbit | Seret dengan butang kiri (melepasi gerakan 4 px), atau seret dengan butang tengah | Sama. Seretan tengah memerlukan butang tengah |
| Anjak | Seret dengan butang kanan | Sama |
| Zum | Roda tetikus jenis baris atau halaman, ke arah kursor (lihat tetapan roda di bawah) | Sama |
| Pilih (pilih model, atau muka, tepi atau bucu dalam mod tersebut) | Klik kiri tanpa menyeret | Klik kiri tanpa menyeret |
| Lompat ke pandangan piawai daripada kompas pandangan | Klik kiri pada hujung paksi (klik sekali lagi untuk sisi bertentangan) | Sama |
| Muatkan semua dalam pandangan daripada kompas pandangan | Klik kiri **Home** | Sama |
| Orbit daripada kompas pandangan | Seret pada kompas | Sama |

Tetapan roda berada dalam **Settings > Navigation**, di bawah pemetaan tetikus:

- **Reverse zoom direction**: dimatikan secara lalai. Ia menterbalikkan arah zum roda, cubitan dan seretan. **SolidWorks** menghidupkannya apabila anda memilih pemetaan tersebut.
- **Zoom to the cursor**: dihidupkan secara lalai. Jika dimatikan, zum dilakukan pada pusat pandangan.
- **Mouse wheel zoom speed**: 1.00x secara lalai, daripada 0.25x hingga 4.00x. Ia menetapkan skala bagi setiap takuk roda.
- **Smooth wheel zoom**: dihidupkan secara lalai. Jika dimatikan, setiap takuk digunakan dalam satu bingkai.

Kekunci anak panah serta kekunci PageUp dan PageDown hanya bertindak apabila penuding berada di atas pandangan, tiada medan atau kawalan mempunyai fokus papan kekunci, dan tiada menu atau tetingkap timbul dibuka. Simulasi yang sedang dimainkan mengekalkan kekunci anak panah untuk dirinya. Simulasi yang dibuka mengekalkan PageUp dan PageDown untuk dirinya.

Baris Orbit dan Anjak ialah pemetaan tetikus CamCraft sendiri, iaitu pemetaan lalai. Untuk menukar fungsi butang tengah dan butang kanan, buka **Settings > Navigation** dan pilih **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD atau HFSS. Senarai ini sama dengan senarai SolidCraft, jadi kedua-dua program boleh menggunakan satu pemetaan. Baris di bawah senarai menerangkan fungsi tetikus, dan baris petunjuk dalam pandangan mengikut pemetaan tersebut. Seretan kiri melakukan orbit dalam setiap pemetaan, kecuali jika pemetaan itu memberikan tindakan lain kepada seretan tersebut apabila Shift atau Alt ditahan. Pilihan ini disimpan untuk anda, bukan dalam projek.

Butang Orbit, Pan dan Zoom mengunci satu alat untuk **tetikus fizikal**. Alat itu menguasai seretan tetikus dengan mana-mana butang tetikus. Gerak isyarat sentuhan terus dan pad jejak jitu tidak menggunakan alat tetikus yang dikunci ini.

Klik biasa pada ruang kosong dalam mod model mengosongkan pemilihan. Klik kanan dalam port pandangan tidak membuka menu; ia memulakan seretan kanan bagi pemetaan tetikus (anjakan secara lalai), jadi klik kanan tanpa gerakan tidak melakukan apa-apa.

## Skrin sentuh dan pad sentuh

Pada skrin sentuh, ketikan membuat pilihan dan seretan satu jari melakukan orbit, sama seperti butang kiri. Dua jari menganjak pandangan, dan cubitan mengezum pada pusat gerak isyarat. Gerak isyarat sentuhan mengekalkan pandangan sehingga jari terakhir diangkat, jadi mengangkat satu jari tidak akan memulakan orbit atau pilihan secara tidak sengaja.

Pada pad sentuh jitu Windows, gerakan dua jari menganjak pandangan, dan cubitan mengezum ke arah penuding. Roda tetikus masih mengezum, seperti sebelumnya.

Semasa gerak isyarat sedang berlangsung, baris petunjuk dalam pandangan menunjukkan kawalan sentuhan atau pad sentuh sebagai ganti kawalan tetikus ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Gerakan ini hanya mengubah pandangan: ia bukan langkah buat asal.

Alat tetikus yang dikunci tidak mengubah tindakan sentuhan dan pad sentuh ini. Roda tetikus yang dihantar sebagai tatalan baris atau halaman mengekalkan tindakan Zoom tetikus. Sentuhan terus menguasai input semasa jari berada pada skrin, jadi tatalan yang disintesis tidak dapat menambah anjakan atau zum kedua.

## Alih dan putar dalam bar port pandangan

Apabila pemegang Move atau Rotate aktif, tahan **Shift** semasa menyeret pemegang untuk melompat mengikut langkah **Snap** pada bar. Langkah alih awal ialah 1 mm; langkah putaran awal ialah 90 darjah. Ubah Snap mengikut kesesuaian kerja. Jarak alih mengikut unit yang dipaparkan oleh dokumen; sudut menggunakan darjah.

Untuk nilai yang ditaip, pilih X, Y atau Z dalam bar port pandangan, masukkan jarak atau sudut bertanda, kemudian tekan **Enter** atau pilih **Set**. Apabila kedua-dua set pemegang kelihatan, pilih **Move value** atau **Rotate value** terlebih dahulu. Nilai itu ialah alihan atau putaran relatif, bukan koordinat mutlak. Kemasukan yang sah menggunakan perintah boleh buat asal yang sama seperti seretan pemegang. Input yang tidak sah atau tidak terhingga ditolak tanpa mengalihkan bahagian.

## Kekunci pengubah suai untuk pemilihan

Pilihan dalam port pandangan ditambahkan pada geometri operasi yang dibuka dalam mod Face, Edge dan Vertex. Klik biasa menggantikan pilihan tersebut.

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Gantikan pilihan dengan yang ini | Klik | Klik |
| Tambahkan muka, bucu atau tepi pada pilihan | Ctrl+klik atau Shift+klik | Cmd+klik atau Shift+klik |
| Tambahkan satu tepi, atau buang tepi itu jika ia sudah dipilih (mod Edge) | Ctrl+klik atau Shift+klik | Cmd+klik atau Shift+klik |
| Pilih seluruh gelung muka tempat tepi itu terletak (mod Edge) | Klik dua kali pada tepi | Klik dua kali pada tepi |
| Pilih satu segmen jejaring sahaja dan bukan seluruh rantaian (mod Edge, sempadan) | Alt+klik | Option+klik |
| Buang satu tepi daripada pilihan | Ctrl+klik atau Shift+klik pada tepi yang dipilih | Cmd+klik atau Shift+klik pada tepi yang dipilih |

Ini ialah gerak isyarat pemilihan SolidCraft.

Dalam sempadan, Ctrl atau Shift (Cmd atau Shift pada macOS) menogol pilihan, klik dua kali pada tepi menutup pilihan di sekeliling gelung mukanya, dan Alt mengambil satu segmen, iaitu kekunci yang sama seperti di atas. Klik dua kali pada muka mengambil muka-muka yang tangen. Ctrl+klik, Cmd+klik atau Shift+klik pada muka atau bucu yang sudah dipilih akan mengeluarkannya semula daripada pilihan, sama seperti tepi.

Pada macOS, kekunci pengubah suai untuk pemilihan ialah Cmd (kekunci perintah platform), jadi Control kekal bebas untuk maksud klik sekundernya.

## Pilih muka atau tepi dengan kotak

Buka operasi dan pilih mod pemilihan Face atau Edge. Tahan Ctrl atau Shift (Cmd atau Shift pada macOS) dan seret dengan butang kiri untuk menambahkan ciri pada geometrinya. Dalam pemetaan tetikus yang dikongsi dengan SolidCraft (setiap pemetaan kecuali pemetaan CamCraft sendiri dan OpenSCAD), seretan kiri biasa pada ruang kosong juga melukis kotak, dan butang kiri tidak menggerakkan kamera, sama seperti dalam SolidCraft. Dalam pemetaan CamCraft sendiri, seretan kiri biasa melakukan orbit. Gerak isyarat ini tidak tersedia semasa pemilih geometri lain aktif: semasa pemilihan titik Start/Exit atau mana-mana pemilih lain sedang mengumpul pilihan, seretan tidak melukis kotak dan tidak sekali-kali menggantikan geometri pemesinan operasi.

Seret ke kanan untuk memilih ciri yang berada sepenuhnya di dalam kotak. Seret ke kiri untuk memilih ciri yang berada di dalam kotak atau menyentuhnya. Ciri tersembunyi dikecualikan kecuali **Pick through** dihidupkan. Pemilihan ini menambah satu langkah buat asal.

## Menu klik kanan

| Tindakan | Windows/Linux | macOS |
|---|---|---|
| Operasi dalam pelayar: menunya (perintah tindakan dan senarai tukar jenis) | Klik kanan pada baris | Control+klik atau klik dua jari |
| Model dalam pelayar: guna atau berhenti guna sebagai lekapan | Klik kanan pada baris | Sama |
| Baris Operations bagi sesuatu persediaan: Paste | Klik kanan pada baris | Sama |
| Butang operasi pada reben: semat atau nyahsemat butang itu | Klik kanan pada butang | Sama |
| Baris mesej ralat dalam halaman atau dialog: Copy message | Klik kanan pada baris teks | Sama |

## Pembaca skrin dan tertib medan

Setiap input pada halaman operasi mempunyai nama boleh akses untuk pembaca skrin: label barisnya. Medan pada halaman operasi mengikut tertib medan Tab dan Enter. Ini termasuk bilangan tab dawai dan sudut tirus, vektor orbit dan bilangan pusingan EDM benam, set tetapan EDM, bilangan laluan menyahgerigis dan beban optimum.

Dalam anak tetingkap Properties yang sempit, contohnya pada 1280 x 720, butang **Set** bagi had faset STEP dan butang **Edit** bagi senarai mata alat persediaan kekal boleh dicapai.

<a id="not-bound-yet"></a>

## Belum diikat pada kekunci atau tetikus

Perkara berikut belum mempunyai ikatan papan kekunci atau tetikus dalam aplikasi pada masa ini:

- Ctrl dengan kekunci anak panah untuk menganjak.
- Pintasan untuk Paths dan Deviate, atau untuk perintah kumpulan Setup (Setup, Stock, Origin, Tools).
- Pilih semua (Cmd+A atau Ctrl+A) di luar medan teks.
- Dalam pemetaan tetikus lalai: menganjak dengan seretan Ctrl, Shift atau Alt, atau dengan butang tengah sahaja. Pemetaan lain mempunyai fungsi ini.
- Escape atau Enter dalam editor mesin dan editor bentuk mata alat. Kedua-duanya memegang draf yang anda taip, jadi tiada kekunci yang menerapkan atau membuang draf itu: gunakan **Apply**, **Revert to mounted** atau butang tutup.
- Klik tengah tanpa seretan (ia tidak melakukan apa-apa).

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ms&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

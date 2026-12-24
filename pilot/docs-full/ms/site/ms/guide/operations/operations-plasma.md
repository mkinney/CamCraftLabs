+++
title = "Pemotongan plasma"
description = "Operasi Plasma Profile: alur potongan, arah pemotongan, gerakan masuk dan keluar, lubang kecil, meja plasma dan pascapemproses yang diperlukannya, serta penolakan yang paling mungkin anda temui."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Halaman ini ialah rujukan untuk **Plasma Profile** dan **Center Punch** dalam kumpulan **Plasma** pada reben [operasi](@/guide/operations/_index.md). Untuk tab itu sendiri dan apa yang dipilih oleh satu klik, lihat halaman tersebut; untuk maksud penolakan secara umum, lihat [Membaca penolakan](@/guide/reference/refusals.md).

Panjang dinyatakan dalam mm (inci dalam dokumen inci), kadar suapan dalam mm/min (in/min).

Biru menunjukkan gerakan operasi; jingga bergaris putus menunjukkan penghampiran dan tarik balik; kelabu menunjukkan benda kerja. Skematik ini bukan laluan NC yang dijana dan tidak mempunyai skala.

## Mesin, mata alat dan pascapemproses

**Meja plasma.** Plasma Profile memerlukan persediaan yang mesinnya ialah meja plasma, seperti **Tormach 1300PL** terbina dalam; mesin kisar, mesin larik atau mesin gabungan larik dan kisar (alat bermotor) ditolak ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first" (operasi Plasma Profile ialah kerja pemotongan plasma; pasang meja plasma dahulu)). Meja plasma pula tidak menerima jenis operasi lain ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)" (mesin persediaan ialah meja plasma, yang hanya memotong operasi plasma)).

**Obor.** Mata alat ialah obor plasma, dan diameternya ialah lebar alur potongan. Apa-apa yang lain ditolak ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width" (profil plasma menggunakan obor plasma, dan diameternya ialah lebar alur potongan)); obor tidak menyatakan rpm ("a plasma torch turns no spindle - its rpm must be 0 ..." (obor plasma tidak memutarkan pengumpar, maka rpm-nya mesti sifar)).

**Pascapemproses plasma.** Pascapemproses **Tormach PathPilot Plasma** berkhidmat untuk meja plasma, dan hanya untuk meja plasma. Pemeriksaan mesin menilai jarak gerakan paksi X/Y dan kadar suapan terhadap meja, dan menolak perkataan pengumpar, gerakan yang condong atau berputar, atau mata alat yang lebih banyak daripada yang dibawa oleh meja. Z ialah pengangkat obor: pengawal menetapkan ketinggian penembusan dan pemotongan, jadi kedalaman pemotongan dan jarak gerakan paksi Z tidak dinilai, dan simulasi bahan kerja 3D tidak dijalankan untuk obor. Sebaliknya, potongan tembus dinilai oleh peraturan plasma di pintu pemeriksaan pascapemproses (di bawah).

## Plasma Profile

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Pandangan atas gerakan obor dari titik penembusan di sepanjang gerakan masuk dan profil luar plat.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile menerima titik permulaan dan titik keluar. Penembusan berada pada gerakan masuk yang tiba di titik permulaan. Gerakan keluar dan pemadaman obor berada di titik keluar. Pilihan yang tidak dapat memenuhi peraturan plasma ditolak dengan menyebut namanya.

<a id="stored-torch-recipes"></a>

### Resipi obor yang disimpan

Obor plasma boleh menyimpan resipi data pemotongan mengikut bahan dan ketebalan plat yang tepat. Setiap resipi menyatakan kadar suapan pemotongan dan alur potongannya. Resipi juga boleh menyimpan ketinggian pemotongan, penembusan dan pemindahan, lengah penembusan, peratusan dan masa inap lompatan lopak (puddle jump), ampere, voltan arka, kapasiti penembusan dan bendera mula dari tepi. Nilai pilihan yang kosong bermaksud jadual pengawal itu sendiri digunakan; tiada nilai carta pemotongan dibekalkan atau disimpulkan.

Resipi dimasukkan melalui projek, pustaka data mata alat atau takrifan mata alat MCP. Editor mata alat mengekalkannya tetapi belum mempunyai editor resipi. **Resipi yang disimpan belum menetapkan parameter operasi, laluan mata alat pemotong atau output yang dipascaproses.** Teruskan menetapkan operasi atau jadual pengawal secara nyata.

Resipi yang tidak sah ditolak dengan menyebut nama mata alat. Ketebalan, alur potongan dan kadar suapan mesti positif. Entri bahan-dan-ketebalan yang berulang ditolak. Plat yang lebih tebal daripada kapasiti penembusan yang dinyatakan memerlukan mula dari tepi. Bahan sahaja tidak sekali-kali memilih resipi ketebalan, dan tiada ketebalan terdekat digunakan.

### Tetapan operasi

**Kegunaan:** memotong bahagian daripada plat rata: satu potongan tembus bagi setiap kontur, dengan alur potongan diofsetkan ke sebelah sisa, gerakan masuk dan keluar berbentuk lengkok, lubang dipotong sebelum garis bentuk yang membebaskan bahagian, dan pemotongan yang lebih perlahan dengan penembusan di pusat untuk lubang kecil.

**Pilihan:** kontur tertutup dan laluan terbuka yang hendak dipotong, pada tab Geometry. Tanpa pilihan, operasi ini memotong siluet tembus model. Kontur tertutup dipotong dengan alur potongan di sebelah sekerap; laluan terbuka dipotong pada garis tengahnya, tanpa sebelah alur potongan dan tanpa gerakan masuk atau keluar.

| Tab | Tetapan | Lalai |
|---|---|---|
| Geometri | Lebar kerf | Obor: diameter obor |
| Geometri | Pampasan | In computer (laluan alat diofset); atau In control (G41/G42) |
| Geometri | Arah | Luar CW, lubang CCW; atau Reversed: luar CCW, lubang CW |
| Ketinggian | Kelegaan (obor padam) | 25 di atas permukaan atas bahan kerja |
| Ketinggian | Bahagian atas plat / Bahagian bawah plat | bahagian atas model / bahagian bawah model |
| Ketinggian | Ketinggian penembusan / Ketinggian pemotongan | Pengawal (kosong) |
| Laluan | Lubang kecil jika kurang daripada | 32 |
| Laluan | Kadar suapan lubang kecil | 65 % |
| Laluan | Bakaran lebih | 0 |
| Laluan | Tahan dengan tab | mati |
| Lead in / Lead out | Panjang gerakan masuk / Panjang gerakan keluar | 5 / 3 |
| Kadar suapan | Kadar suapan pemotongan / Lengah penembusan | AutoFS (kosong: jadual bahan pengawal) |

**Alur potongan.** Laluan alat ialah pusat obor: setiap gerakan dengan obor menyala berada sejauh separuh alur potongan dari bahagian itu di sebelah sisa. **In control** menulis garis bentuk bahagian ke dalam atur cara NC dengan G41/G42 dan membiarkan pengawal mengofsetkannya; ia memerlukan gerakan masuk dan keluar yang lurus dengan panjang sekurang-kurangnya jejari alur potongan.

**Arah.** Secara lalai, kontur luar dipotong mengikut arah jam dan lubang melawan arah jam, supaya tepi bersudut tepat hasil arka jatuh pada bahagian itu dan tepi serong pada sekerap. **Reversed** menukar kedua-duanya, dan laluan alat menyatakannya.

**Gerakan masuk dan keluar.** Lengkok di sebelah sekerap. Gerakan masuk atau keluar yang tidak mempunyai ruang di sisi bahagian akan dipendekkan, dan laluan alat menyebutnya ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (gerakan masuk dipendekkan kerana panjang yang dinyatakan tidak mendapat ruang di sisi bahagian)). Ruang itu diuji di sepanjang keseluruhan gerakan, perentas demi perentas, supaya bahagian jiran yang nipis di antara dua titik gerakan itu tidak sekali-kali dilintasi: gerakan itu dipendekkan, atau ditolak dengan menyebut namanya apabila tiada panjang yang muat. Ujian yang sama terpakai untuk gerakan masuk dan keluar jet air dan laser, gerakan masuk lubang kecil dan garis penembusan.

**Lubang kecil.** Lubang yang ukuran melintangnya di bawah **Small hole below**, atau di bawah 1.5x ketebalan plat, mempunyai gerakan masuk dari berhampiran pusatnya, tidak mempunyai gerakan keluar (sebaliknya **Overburn** bergerak melepasi titik mula) dan dipotong pada **Small hole feed** daripada kadar suapan pemotongan.

**Jambatan penahan.** **Hold with tabs** meninggalkan celah tidak dipotong selebar **Tab width** yang menahan bahagian di dalam plat, supaya bahagian itu tidak boleh terjongket ke arah obor. **Automatic tabs** meletakkan sebilangan jambatan penahan, atau satu jambatan pada setiap jarak selang, secara sekata di sekeliling setiap kontur luar, jauh daripada bucu tajam. Dengan jarak selang, tiada potongan antara dua jambatan yang lebih panjang daripada jarak selang itu: jika sesuatu jambatan mesti dialihkan dari bucu, CamCraft menambah satu jambatan lagi. Kedudukan jambatan menahan kontur yang paling hampir dengan X, Y kedudukan itu. Tindihan tetapan kontur memberikan jambatan automatik tersendiri kepada kontur yang paling hampir dengan titiknya, atau tiada langsung. Kontur berjambatan dipotong dalam beberapa bahagian potongan di sepanjang kontur: obor dipadamkan pada setiap jambatan dan dinyalakan semula selepasnya, dengan gerakan masuk dan keluar yang lurus. Jambatan pada lubang kecil, atau pada kontur yang mempunyai titik permulaan atau titik keluar, ditolak dengan menyebut namanya. Setiap bahagian potongan mengambil panjang gerakan masuk dan keluar konturnya, termasuk tindihan gerakan masuk dan keluar; gaya gerakan yang akan melintasi jambatan diletakkan bersudut tepat dengan potongan. Dengan mula dari tepi, setiap bahagian potongan bermula secara berasingan dari luar tepi plat, dan bahagian potongan yang tidak dapat dicapai oleh mana-mana laluan lurus dari tepi plat ditolak dengan menyebut namanya.

**Menyekat satu jambatan penahan automatik.** Baris jambatan penahan pada tab Passes memaparkan **Suppress an automatic tab** selagi sesuatu kontur mempunyai jambatan penahan automatik. Berikan satu titik kepadanya: jambatan penahan automatik yang bahagian tengah celahnya paling hampir dengan titik itu, dalam jarak lebar jambatan penahan campur jejari kerf, akan ditinggalkan, dan jambatan penahan yang lain kekal di tempatnya. **Remove suppressed tab** membuang semula titik itu. Titik yang tidak menamakan sebarang jambatan penahan automatik, dua titik yang menamakan jambatan penahan yang sama, titik yang tidak terhingga, dan sekatan pada operasi yang tiada jambatan penahan automatik akan ditolak, dengan mesej yang menyebut namanya. MCP `edit_operation` menetapkan senarai itu dengan `{"tabs": {"suppress": [[x, y]]}}` dan mengosongkannya dengan senarai kosong.

**Mengalihkan jambatan penahan automatik.** **Automatic tabs start offset** (tab Passes, dipaparkan selagi sesuatu kontur mempunyai jambatan penahan automatik) mengalihkan jambatan penahan automatik pertama bagi setiap kontur sejauh ini di sepanjang potongannya, melawan arah jam, dari bahagian tengah tepi terpanjang kontur itu. Jambatan penahan yang lain menyusul pada pic yang sama, dan bilangannya tidak berubah. Ofset itu berpusing mengelilingi kontur, dan setiap jambatan penahan tetap beralih menjauhi sudut tajam atau jambatan penahan manual seperti sebelumnya. 0 (lalai) meletakkan jambatan penahan di tempat asalnya seperti biasa. Nilai yang bukan nombor, nilai negatif, nilai yang melebihi 100000 mm, dan ofset tanpa jambatan penahan automatik akan ditolak, dengan mesej yang menyebut namanya. MCP `edit_operation` menetapkannya dengan `{"tabs": {"start_offset": 10}}`.

**Gelung sudut dan lebihan potong.** Setiap sudut luar yang membelokkan potongan sebanyak sudut yang dinyatakan atau lebih boleh mendapat satu gelung dalam bahan sekerap, sama ada berbentuk segi tiga atau lengkok: potongan terus lurus melepasi sudut itu, membelok dalam bahan sekerap dan kembali ke tepi seterusnya, supaya obor tidak menjadi perlahan dan berhenti seketika pada bahagian di sudut itu. **Overcut** meneruskan pemotongan setiap kontur tertutup melepasi titik mulanya; gerakan keluar bermula dari hujung lebihan potong itu. Kedua-duanya ditetapkan melalui MCP (`corner_loops` dengan `min_angle`, `size` dan `shape`, serta `overcut` dalam mm); tab Passes tidak memaparkannya. Setiap gelung diuji terhadap bahagian itu dan bahagian jirannya yang dibesarkan sebanyak jejari kerf. Gelung yang tiada ruang akan dipendekkan (empat percubaan kesemuanya, saiz yang dinyatakan dahulu), dan nota laluan alat menyatakannya; jika tiada percubaan yang muat, operasi itu ditolak, dengan mesej yang menyebut namanya. Nota laluan alat memberikan jangkauan terbesar gelung yang dibuat: semak jangkauan itu terhadap tepi plat dan pengapit. Kedua-duanya ditolak dengan pampasan **In control**. Kontur berjambatan penahan tidak mendapat gelung dan tiada lebihan potong, dan lubang kecil tidak mendapat gelung (lubang kecil mengekalkan **Overburn**). Titik keluar plasma mestilah berada pada atau selepas lebihan potong.

**Peraturan laluan alat dan titik tindakan.** Baris pada tab Passes dan tab Lead in / Lead out memaparkan dan menyunting peraturan yang mengubah kadar suapan di sepanjang potongan. Setiap peraturan ialah satu baris suis; barisnya dipaparkan hanya semasa ia dihidupkan, dan faktor kadar suapan dipaparkan sebagai peratus daripada kadar suapan potongan.

- **Lock THC on small holes** mengunci kawalan ketinggian obor pada lubang kecil.
- **Corner rule:** sudut yang berada di bawah **Corner under angle** dipotong pada **Corner feed**, bermula dari **Corner before** sebelum sudut hingga **Corner after** selepasnya, dengan **Corner THC lock** pilihan. **Corner dwell** (dimatikan secara lalai) menghentikan obor yang menyala di setiap sudut sedemikian selama **Corner dwell time**, 0.001 hingga 60 s. Pascapemproses plasma Tormach PathPilot menulis `G4 P<seconds>` di situ; pascapemproses yang tidak dapat menulis henti seketika akan menolaknya, dengan mesej yang menyebut namanya. Henti seketika sudut tidak boleh digabungkan dengan gelung sudut.
- **Cut end rule:** **Cut end distance** yang terakhir bagi sesuatu potongan berjalan pada kadar suapan **Cut end feed**, dengan kunci pilihan.
- **Lead-in rule** (tab Lead in / Lead out): gerakan masuk berjalan pada **Lead-in feed**, dengan kunci pilihan.
- **Action points:** **Add action point** memberikan satu titik (X, Y), satu panjang, satu faktor kadar suapan, satu kunci THC dan satu nama isyarat pilihan (A-Z, 0-9, `_`). Titik itu bertindak pada rentang potongan yang paling hampir dengan kedudukannya, sepanjang panjang titik tersebut. Paling banyak 256 titik disimpan; **Remove action point** memadamkan satu titik.

Peraturan ini memerlukan ofset kerf oleh komputer, bukan G41/G42. Apply menyimpan kesemuanya sebagai satu suntingan yang boleh dibuat asal.

**Ketinggian dan kadar suapan.** Satu potongan tembus di bahagian atas plat; tiada langkah kedalaman. Ketinggian, kadar suapan dan lengah penembusan yang dibiarkan kosong diserahkan kepada pengawal (AutoFS); nilai yang dinyatakan mestilah positif ("a stated feed must be positive - leave it blank for the controller's").

**Hukum plasma.** Penjanaan menolak sebarang gerakan dengan obor menyala yang kerfnya akan mencecah bahagian, dan sebarang tepi yang tidak akan dapat dicapai oleh kerf. Di get pascapemproses, urutan potongan dan persilangan potongan menyebabkan penolakan; persilangan kerf dan bahagian terjongket memberi amaran, yang dinamakan pada baris tersebut:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused";
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf";
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed";
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut";
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf".

Kedua-dua amaran itu tidak menahan pascapemproses. Verify menyenaraikan setiap satu sebagai penemuan daripada jenis `plasma_kerf_crossing` atau `plasma_tip_up`, dengan `blocks_post: false`. Teks yang sama terdapat dalam amaran operasi itu. Bacalah amaran tersebut sebelum anda menjalankan pascapemproses: keputusan verify yang bersih tidak bermakna tiada amaran plasma.

**Penolakan yang biasa:** "plasma profile: no contour to cut"; "picked contour ... crosses itself - a cut path cannot cross its own kerf"; "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around"; "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm"; "the clearance plane (...) must stand above the cut plane (...)"; "plasma profile: the plate's bottom (...) stands above its top (...)".

## Center Punch

<!-- catalog:examples:start -->
**Kes contoh**

Belum ada kes katalog.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Pandangan atas kepala di pusat setiap bulatan kecil, dengan satu tanda di setiap pusat dan tiada tanda dalam bulatan besar.](../../../operation-paths.svg#CenterPunch)

Center Punch menandakan pusat setiap lubang yang terlalu kecil untuk penembusan yang bersih. Gerudi mengikut tanda itu kemudian. Operasi ini tidak membuat sebarang pemotongan.

- **Geometry.** Pilih bulatan, atau gunakan model: setiap bulatan tertutup pada garis bentuk model ialah satu calon. **Minimum diameter** dan **Maximum diameter** membentuk satu julat. Bulatan yang diameternya berada dalam julat itu mendapat satu tanda di pusatnya. Bulatan lain dan kontur lain tidak mendapat tanda. Jika tiada bulatan dalam julat itu, operasi ditolak, dengan mesej yang menyebut namanya.
- **Dwell.** Tempoh bagi setiap tanda, dari 0.001 s hingga 60 s.
- **Mark with.** **Torch** menyalakan obor selama tempoh henti seketika: pascapemproses menulis `M200`, `M209 P<dwell>`, `G15`, `G16` dan `M205`, tanpa gerakan pemotongan. **Marking head** menggunakan kepala kedua mesin. Fail data kinematik dan had mesin menyatakan kepala itu (lihat [Mesin](../../check-and-post/machines/)). Pascapemproses menghantar obor ke kedudukan tanda tolak ofset kepala itu, dan menulis kod hidup kepala itu, `G4 P<dwell>` serta kod matinya. Obor tidak menyala.

Letakkan Center Punch sebelum potongan dalam persediaannya. Atur cara dipascaproses mengikut urutan pepohon. Center Punch yang berada selepas Plasma Profile ditolak di get pascapemproses, dengan mesej yang menyebut namanya: potongan itu telah membebaskan bahagian, jadi penandaan selepasnya tidak selamat.

Semakan mesin menilai ke mana obor pergi bagi setiap tanda, dengan ofset kepala itu diambil kira. Tanda yang meletakkan obor di luar jarak gerakan paksi X atau Y ditolak, dengan mesej yang menyebut namanya. Kepala penanda yang tidak dinyatakan oleh fail data kinematik dan had mesin juga ditolak, dengan mesej yang menyebut namanya.

Persediaan jet air dan laser belum mempunyai operasi ini.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

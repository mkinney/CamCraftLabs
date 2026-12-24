+++
title = "Aliran kerja lazim"
description = "Resipi tugasan daripada pengilangan muka sebuah blok hingga pemprosesan pasca semula untuk mesin lain."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Resipi ringkas cara melakukan sesuatu, satu bagi setiap tugasan. Ia bukan rujukan: setiap resipi memautkan halaman yang menerangkan skrin itu dengan mendalam. Setiap resipi berakhir dengan cara yang sama: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, kemudian {{ <icon name="act-post" /> }} **Post**, yang menolak dengan menyebut nama perkara berkenaan jika ada sesuatu yang tidak selamat (lihat [Membaca penolakan](@/guide/reference/refusals.md)). Pemprosesan pasca yang lulus bukan satu jaminan; baca atur cara itu dan buat larian kering ([Pemprosesan pasca](@/guide/check-and-post/posting.md)).

Resipi ini menggunakan satu bahagian contoh: `testdata/models/Milling-test.step` dalam repositori, sebuah model STEP yang kecil. Mana-mana bahagian STEP milik anda sendiri berfungsi dengan cara yang sama.

Semua resipi bermula dengan cara yang sama: {{ <icon name="folder-open" /> }} **Model** untuk mengimport bahagian, {{ <icon name="tree-stock" /> }} **Stock** untuk menerangkan blok, {{ <icon name="tree-wcs" /> }} **Origin** untuk meletakkan ofset titik sifar bahan kerja, {{ <icon name="tools" /> }} **Tools** > **New tool…** untuk membuat pemotong ([Larian pertama](@/guide/getting-started/first-run.md)).

## Ratakan muka atas bahan kerja

1. Pada halaman **Stock** pilih Box, dan gunakan **Fit to Models** supaya blok meliputi bahagian itu. Fit to Models terlebih dahulu menerapkan paksi, bentuk, kedudukan dan pusingan bahan kerja yang anda rangka pada halaman itu, jadi anda tidak perlu mengklik Apply sebelumnya. Setiap muka kotak mempunyai basi pemesinannya sendiri: berikan bahagian atas bahan tambahan yang anda mahu dibuang dengan meratakan muka.
2. Buat mata pengisar rata atau mata pengisar muka di bawah **Tools** > **New tool…**, yang lebih besar daripada lebar laluan yang anda mahu.
3. Tambahkan **Face** pada tab **2D**. Operasi ini membuat pemotongan dari bahagian atas bahan kerja ke bawah hingga ke bahagian atas bahagian itu, dalam langkah 0.5 mm. Untuk mengubahnya, gunakan **Cut Z** dan, di bawah **Levels**, **Stepdown** pada **Heights**. Pada **Passes**, tetapkan **Stepover (Y spacing)**.
4. Klik **Generate**, kemudian **Simulate**: mata alat mesti meliputi dan membersihkan seluruh muka atas bahan kerja. **Deviate** menunjukkan sebarang bahan yang tertinggal.

Lagi: [Operasi](@/guide/operations/_index.md).

## Jadikan blok bersudut tepat dalam dua persediaan

1. Sediakan sisi pertama seperti di atas: **Face**, kemudian **Contour** di sekeliling bahagian luar, dengan meninggalkan basi bahan yang anda mahu simpan untuk laluan akhir.
2. Setup > **Setups** > **New setup**, dengan **Carry stock and WCS over** ditandakan. Persediaan baharu bermula daripada salinan bahan kerja dan ofset titik sifar bahan kerja persediaan pertama.
3. Letakkan semula bahan kerja dan ofset titik sifar bahan kerja untuk menerangkan blok yang telah diterbalikkan (halaman Settings persediaan itu mempunyai penjajaran, termasuk terbalikan seperti **Flip over X**).
4. Pada halaman Settings persediaan baharu, tetapkan sumber bahan kerja kepada apa yang ditinggalkan oleh persediaan pertama, supaya pengesahan melihat blok yang mukanya telah diratakan dan profilnya telah dipotong.
5. Tambahkan **Face** hingga ketebalan akhir. **Generate**, **Simulate**.
6. **Post** menulis atur cara bagi setiap persediaan. CamCraft menolak bahan kerja yang dibawa daripada persediaan lain jika ia tidak dapat mengesahkannya, contohnya antara persediaan pada mesin yang berlainan.

Lagi: [Persediaan](@/guide/set-up/setups.md).

## Poket dan kontur bagi bahagian 2D

1. Import model STEP dan tetapkan bahan kerja seperti di atas.
2. Tambahkan **Pocket** pada tab **2D**. Pada **Geometry**, pilih muka dasar poket atau gelungnya dalam port pandangan (satu klik memilih keseluruhan muka).
3. Pada **Heights** tetapkan **Bottom Z** pada dasar poket, dan tetapkan **Stepdown** di bawah **Levels**. Pada **Passes** tetapkan **Stepover** dan **Stock to leave** supaya larikan kasar meninggalkan bahan untuk laluan kemasan akhir.
4. Klik **Generate**. Tambahkan **Pocket** kedua atau **Contour** pada geometri yang sama dengan **Stock to leave** pada sifar untuk laluan kemasan akhir, dan **Contour** di sekeliling bahagian luar dengan cara yang sama. Untuk kemasan dinding dengan satu mata alat, anda juga boleh menghidupkan **Finish in this operation** dalam **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes**, dan **Spring passes**) dan bukannya menambah operasi kedua; kekalkan operasi larikan kasar dan operasi kemasan yang berasingan apabila anda memerlukan mata alat yang berbeza, strategi kemasukan yang berbeza, atau laluan kemasan akhir **Pocket** yang berasingan.
5. **Simulate** dan **Deviate**; butang **Frame gouge** dan **Frame rest** membawa pandangan ke tempat yang paling teruk.

## Gerudi dan tap corak lubang

1. Tambahkan **Drill** pada tab **Drill**. Klik **Detect holes** untuk mencari lubang dalam model, atau anda sendiri boleh memilih lubang secara manual: klik **Pick holes** pada tab Geometry, kemudian klik dinding atau tepi bulat lubang dalam pandangan untuk menambahkannya, dan klik lubang yang tersenarai untuk mengeluarkannya. Setiap pilihan ialah satu langkah buat asal. Klik ini berfungsi dalam mod pemilihan lalai Models, dan klik kedua bagi klik dua kali tidak mengeluarkan lubang itu semula. Klik **Stop picking holes** apabila anda selesai. Operasi Bore (menggerek) dan Thread (ulir) mempunyai butang yang sama; melalui MCP, `add_picked_hole` dan `remove_picked_hole` melakukan perkara yang sama.
2. Pilih kitaran (**Cycle**): gerudi bintik, gerudi, menggerudi berperingkat, menggerudi dalam atau tap. Untuk menggerudi berperingkat, tetapkan **Peck depth**.
3. Tambahkan satu operasi bagi setiap mata alat: gerudi bintik dahulu, kemudian gerudi, kemudian tap (atau operasi **Thread** pada tab **2D** untuk mengisar ulir).
4. **Generate** setiap satu, **Simulate**, dan **Post**. Pengetapan tegar memerlukan mesin yang menyatakan bahawa ia menyokongnya; mesin tanpa sokongan itu ditolak, dan mesej penolakan menyebut nama mesin tersebut.

## Serong dan nyahgerigis tepi

1. Tambahkan **Chamfer** pada tab **2D** untuk tepi yang anda pilih, atau **Deburr** pada tab **3D** untuk menghilangkan ketajaman setiap tepi.
2. Gunakan mata alat serong atau mata pengisar hujung bebola yang kecil untuk mengisar; tetapkan saiznya di bawah **Tools**.
3. **Generate**, kemudian **Deviate** untuk menyemak serongan tepi kecil (edge break) berbanding model.

## Larikan kasar dan kemasan permukaan 3D

1. Tambahkan **Adaptive** pada tab **2D** atau strategi larikan kasar 3D di bawah **3D Pocket**, dengan **Stock to leave** pada **Passes** untuk kemasan.
2. Tambahkan **3D Finish** dan pilih strategi (selari, laluan dengan ketinggian rabung yang malar (scallop), laluan kontur pada aras Z tetap, laluan kemasan akhir di sepanjang bucu dalam dan lain-lain). Gunakan mata pengisar hujung bebola untuk mengisar.
3. Untuk pemesinan baki bahan, gunakan tetapan **Rest roughing** pada operasi larikan kasar supaya ia mengerjakan apa yang ditinggalkan oleh operasi terdahulu.
4. **Generate** setiap satu, **Simulate**, **Deviate**: cari pemotongan yang termasuk ke dalam bahagian (gouge) dahulu, baki bahan kemudian.

## Larik bahagian ringkas pada mesin larik

1. Klik butang mod mesin di sebelah tab reben dan pilih **Turning**. Reben kini mengandungi tab **Turn**.
2. Tetapkan bahan kerja sebagai silinder dan ofset titik sifar bahan kerja pada cuk atau pada muka hujung.
3. Tambahkan **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** dan **Part**, mengikut urutan itu, setiap satu dengan mata alatnya sendiri.
4. **Generate** setiap satu mengikut urutan, **Simulate**, kemudian **Post** dengan pascapemproses Fanuc Lathe.

## Pemotongan bahagian daripada bahan kepingan

Pada mesin router: ikuti panduan penuh dalam [Bahagian router pertama anda](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, bucu `G54`, `Drill`, `2D Pocket`, dan `2D Contour` dengan jambatan kecil bahan penahan bahagian — **Tab count**, **Tab width** dan **Tab height** di bawah **Passes** — serta nota router bengkel RichAuto DSP A11).

Pada meja plasma: klik butang mod mesin dan pilih **Plasma cutting**, tambahkan **Plasma Profile**, dan tetapkan **Compensation** dan **Direction** pada halamannya. Buat mata alat obor dengan **Kerf width**; **Pierce height** berada pada halaman operasi.

**Simulate** dan **Post** seperti biasa.

## Jalankan semula pascapemproses bagi sesuatu kerja untuk mesin lain

1. Buka halaman **Machine** persediaan itu dan **Load machine (.mch)**, atau pilih mesin lain, kemudian pilih pascapemprosesnya pada halaman **Post**.
2. Jana semula operasi yang sudah lapuk (**Regenerate all stale**, atau **Generate** pada setiap satu).
3. **Post**. Baca apa yang ditolak: penolakan kerana had mesin menyebut nama paksi atau tetapan itu serta hadnya. Betulkan persediaan, bukan had.

## Gunakan pustaka data mata alat

**Tools** boleh mengeksport pustaka (**Export library…**) dan **Import library…** membacanya semula, jadi mata alat boleh digunakan semula dalam kerja yang lain.

## Simpan susunan panel

Buka **View > Panels > Panel setups...** selepas menyusun panel. Masukkan nama dan pilih **Save current setup**. Pilih **Load** di sebelah susunan yang disimpan untuk memulihkannya, atau **Delete** untuk membuangnya. **Reset layout** kembali kepada susunan lalai.

Susunan yang disimpan mengekalkan panel yang terbuka, saiz pembahagian, urutan tab, tab aktif, panel yang dikuncupkan dan kedudukan tetingkap terapung.

Anda tidak memerlukan persediaan yang disimpan untuk mengekalkan panel di tempat anda meletakkannya. Apabila CamCraft ditutup, ia menyimpan susunan pada saat itu, dan permulaan seterusnya dibuka dengannya: anak tetingkap Properties yang anda alihkan ke kiri, di bawah Browser, masih berada di situ. **Open with the panels as they were at the last close** dihidupkan secara lalai. Matikannya untuk bermula dengan reka letak lalai. Set semula (**Reset layout**, atau **Reset to default** dalam tetingkap ini) sebelum anda menutup memberikan reka letak lalai pada permulaan seterusnya. Jika susunan semasa penutupan terakhir tidak dapat dibaca, persediaan terakhir yang anda simpan atau muatkan digunakan, jika tidak, reka letak lalai, dan baris status menyatakan sebabnya.

Persediaan panel ialah tetapan aplikasi dalam `panel-setups.json`, berasingan daripada projek. Memuatkan sesuatu susunan mengubah keadaan paparan dan tidak dimasukkan ke dalam sejarah buat asal.

## Belum tersedia

Mengimport pustaka data mata alat daripada sistem lain, dan mod mesin router (jambatan kecil bahan penahan bahagian kini berfungsi pada Contour mesin kisar), tidak diterangkan di sini kerana ia belum ada pada `main`.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ms%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ms%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

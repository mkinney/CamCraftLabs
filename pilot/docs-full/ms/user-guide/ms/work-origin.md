> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Di mana titik asal kerja berada, dan cara mengubahnya

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

Setiap persediaan mempunyai satu titik asal kerja (WCS). Ia ialah titik yang dipanggil X0 Y0 Z0 oleh atur cara, dan titik yang anda sentuh dengan mata alat (touch off) pada mesin. Jika sifar mesin dan titik asal CamCraft bukan titik yang sama, atur cara akan memotong di tempat yang salah, contohnya di ruang kosong di atas bahagian. Periksanya sebelum pemotongan pertama.

## Di mana CamCraft menyatakan kedudukan titik asal

- **Halaman WCS** (klik baris **WCS** bagi persediaan itu dalam pelayar). Baris di bawah tajuk menyatakan kedudukan titik asal dengan perkataan, contohnya `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Helaian persediaan kerja** mempunyai perkataan yang sama pada baris `origin:`, di bawah nombor WCS.
- **Port pandangan** melukis titik asal sebagai triad paksi WCS.

Perkataan tersebut menerangkan titik asal berbanding kotak bahan kerja, atau berbanding sempadan model apabila tiada bahan kerja. Kiri dan kanan adalah sepanjang X, depan dan belakang sepanjang Y (anda berdiri di depan, di -Y), dan bawah dan atas sepanjang Z. Titik asal yang tidak berada pada bucu, pusat tepi atau pusat kotak itu diberikan sebagai jarak dari sisi kiri, depan dan atas kotak itu.

Perkataan tersebut sentiasa menamakan bahan kerja mengikut kedudukannya di atas meja mesin, dilihat dari depan mesin. Ini terpakai pada persediaan yang bahagiannya dijajarkan atau diapit semula (diterbalikkan atau diputar), dan dengan titik asal bahan kerja yang diputar: kotak bahan kerja diletakkan di atas meja, dan memutar titik asal mengubah paksi atur cara, bukan bucu tempat titik sifar berada.

Titik asal bagi persediaan baharu berada di titik asal dunia sehingga anda meletakkannya.

## Cara mengubahnya

Pada halaman WCS, sama ada:

- klik salah satu daripada sembilan titik **Anchor on** (selepas memilih aras Z titik itu), yang meletakkan titik asal dengan serta-merta; atau
- taip **X / Y / Z origin** dan sudut-sudutnya, kemudian klik **Set origin** di bahagian kaki halaman, di sebelah **Close**. Butang itu dikelabukan selagi tiada nilai yang ditaip sedang menunggu untuk digunakan.

Selagi nilai yang ditaip belum digunakan, pengaki menunjukkan **Origin not applied**. Menutup halaman tidak menggunakan nilai tersebut. Putaran suku dan **Level** digunakan dengan serta-merta.

Senarai juntai bawah ofset titik sifar bahan kerja (G54-G59) di bawah halaman itu hanya memilih perkataan yang ditulis oleh pascapemproses. Ia tidak mengalihkan titik asal.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

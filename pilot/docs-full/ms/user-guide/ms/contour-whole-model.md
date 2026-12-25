> **Kerja sedang berjalan.** Ini ialah pratonton terjemahan, bukan dokumentasi rasmi. Untuk dokumentasi sebenar, pergi ke <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour pada keseluruhan model

> Halaman ini ialah terjemahan mesin. Belum ada penutur asli yang menyemaknya. Jika ia berbeza daripada halaman bahasa Inggeris, halaman bahasa Inggeris yang betul. Istilah bengkel dalam bahasa ini kurang pasti berbanding dalam bahasa lain.

**2D Contour** tanpa muka atau tepi yang dipilih membuat pemotongan di sekeliling keseluruhan bahagian. Apabila bahagian itu melebar ke luar di bawah Top Z (bahu, tangga, serong), kontur mengikut setiap garis bentuk yang lebih rendah dan lebih lebar hingga ke Bottom Z.

## Garis bentuk baharu diturunkan secara berperingkat dari Top Z

Kontur tidak mengetahui garis bentuk bahan kerja. Ia menganggap bahan di luar bahagian berdiri setinggi Top Z, atau setinggi bahagian atas bahan kerja apabila bahan kerja melebihi Top Z. Garis bentuk yang menjangkau ke luar semua larikan yang dibuat sebelumnya mengalami pemotongan dari Top Z ke bawah, satu kedalaman pemotongan (stepdown) pada satu masa. Larikan pertama bagi garis bentuk baharu tidak pernah terbenam pada aras tempat garis bentuk itu muncul.

## Jalur nipis pada serong yang melebar dengan perlahan

Garis bentuk yang menjangkau kurang daripada 0.05 mm di luar larikan yang dibuat sebelumnya tidak diturunkan secara berperingkat dari Top Z. Ia mengalami pemotongan pada arasnya sendiri sahaja. Larikan itu juga melakukan pemotongan pada jalur nipis di luar larikan terdahulu, iaitu ketinggian penuh dari Top Z hingga ke larikan itu, dalam satu potongan.

Ini berlaku pada serong yang melebar dengan perlahan atau sudut draf yang kecil: setiap jalur kedalaman kemudiannya melebar kurang daripada 0.05 mm. Satu kes yang diukur: serong bulat yang melebar 0.02 mm bagi setiap mm kedalaman, dengan kedalaman pemotongan (stepdown) 2 mm, meninggalkan jalur selebar 0.04 mm. Jalur kedalaman terakhir melakukan pemotongan pada jalur nipisnya setinggi 20 mm, dari Top Z hingga ke Bottom Z.

Sentuhan jejarian bagi potongan sedemikian adalah di bawah 0.05 mm, seperti pada larikan kemasan akhir yang ringan, tetapi di sepanjang keseluruhan panjang alur pemotong yang berada dalam potongan. Jika mata alat atau bahan anda tidak dapat menahannya, gunakan kedalaman pemotongan (stepdown) yang lebih kecil, atau lakukan pemotongan serong itu dengan operasinya sendiri.

## Nota yang diberikan oleh kontur

- "the outline changes between Z a and Z b but has no floor level there" (garis bentuk berubah antara Z a dan Z b tetapi tiada aras dasar rata di situ): dinding antara dua jalur kedalaman tidak mempunyai aras tempat mata alat boleh berada tanpa menyentuh bahagian. Dinding itu tidak mengalami pemotongan. Gunakan kedalaman pemotongan (stepdown) yang lebih kecil.
- "the ring at (x, y) has no floor level between Z a and Z b" (gelang pada (x, y) tiada aras dasar rata antara Z a dan Z b): perkara yang sama bagi satu garis bentuk dalam jalur kedalaman yang melakukan pemotongan pada garis bentuk yang lain.
- "stock stays near (x, y) between the sweeps of two outlines" (bahan kerja tertinggal berhampiran (x, y) antara sapuan dua garis bentuk): kontur tidak membuang bahan kerja di antara larikan di sekeliling dua garis bentuk.
- "levels below skipped" (aras di bawah dilangkau): garis bentuk berakhir pada bahan pejal bahagian, dan tiada jalur kedalaman kemudian yang melakukan pemotongan pada aras di bawahnya. Jika keratan bahagian itu tidak dapat diperoleh, kontur sebaliknya berhenti di situ dan menamakannya dalam mesej. Lubang gerek yang menyempit di sebelah bawah tidak memberikan nota sedemikian: lubang gerek yang lebih sempit itu mengalami pemotongan dalam jalur kedalaman seterusnya.

---

**Cadangkan perubahan:** [betulkan terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ms%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6) atau [betulkan teks bahasa Inggeris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ms%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ms&commit=44e08de6b5a8fde1826b2323b462d469fece30b6).

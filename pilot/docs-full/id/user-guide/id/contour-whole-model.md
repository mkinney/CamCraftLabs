> **Sedang dikerjakan.** Ini adalah pratinjau terjemahan, bukan dokumentasi resmi. Untuk dokumentasi yang sebenarnya, buka <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# Kontur 2D pada seluruh model

> Halaman ini adalah terjemahan mesin. Belum ada penutur asli yang memeriksanya. Jika isinya berbeda dengan halaman bahasa Inggris, halaman bahasa Inggris yang benar. Istilah bengkel dalam bahasa ini kurang pasti dibandingkan istilah dalam bahasa lainnya.

**2D Contour** tanpa muka atau tepi yang dipilih membuat potongan mengelilingi seluruh komponen. Jika komponen melebar ke luar di bawah Top Z (bahu, tingkat, chamfer), kontur mengikuti setiap garis kontur yang lebih rendah dan lebih lebar sampai ke Bottom Z.

## Garis kontur baru dipotong bertahap turun dari Top Z

Kontur tidak mengetahui garis kontur benda kerja. Operasi ini menganggap bahan di luar komponen menjulang sampai Top Z, atau sampai bagian atas benda kerja jika benda kerja lebih tinggi daripada Top Z. Garis kontur yang menjangkau ke luar setiap lintasan yang dipotong sebelumnya akan dipotong dari Top Z ke bawah, satu kedalaman potong setiap kali. Lintasan pertama dari garis kontur baru tidak pernah terbenam di level tempat garis kontur itu muncul.

## Strip tipis pada chamfer yang melebar sangat sedikit

Garis kontur yang menjangkau kurang dari 0.05 mm di luar lintasan yang dipotong sebelumnya tidak dipotong bertahap dari Top Z. Garis kontur itu hanya dipotong di levelnya sendiri. Lintasan tersebut juga memotong strip tipis di luar lintasan-lintasan sebelumnya, setinggi penuh dari Top Z turun sampai ke lintasan itu, dalam satu potongan.

Hal ini terjadi pada chamfer yang melebar sangat sedikit atau draft yang kecil: setiap rentang kedalaman kemudian melebar kurang dari 0.05 mm. Satu kasus yang diukur: chamfer bulat yang melebar 0.02 mm untuk setiap mm kedalaman, dengan kedalaman potong 2 mm, menyisakan strip selebar 0.04 mm. Rentang terakhir memotong stripnya setinggi 20 mm, dari Top Z turun sampai Bottom Z.

Kontak radial pada potongan seperti itu kurang dari 0.05 mm, seperti pada lintasan finishing ringan, tetapi terjadi di sepanjang seluruh bagian pemotong pahat yang berada dalam potongan. Jika pahat atau bahan Anda tidak mampu menahannya, gunakan kedalaman potong yang lebih kecil, atau potong chamfer dengan operasi tersendiri.

## Catatan yang diberikan kontur

- "the outline changes between Z a and Z b but has no floor level there" (garis kontur berubah di antara Z a dan Z b tetapi tidak memiliki level dasar di sana): dinding di antara dua rentang kedalaman tidak memiliki level tempat pahat dapat berdiri bebas dari komponen. Dinding itu tidak dipotong. Gunakan kedalaman potong yang lebih kecil.
- "the ring at (x, y) has no floor level between Z a and Z b" (cincin di (x, y) tidak memiliki level dasar di antara Z a dan Z b): hal yang sama untuk satu garis kontur dari suatu rentang yang memotong garis kontur lainnya.
- "stock stays near (x, y) between the sweeps of two outlines" (sisa bahan tertinggal di dekat (x, y) di antara sapuan dua garis kontur): kontur tidak menghabiskan sisa bahan di antara lintasan yang mengelilingi dua garis kontur.
- "levels below skipped" (level di bawahnya dilewati): sebuah garis kontur berakhir pada bahan komponen yang pejal, dan tidak ada rentang berikutnya yang memotong level di bawahnya. Jika penampang komponen tidak dapat dibuat, kontur sebagai gantinya berhenti di sana dengan pesan yang menyebutkannya. Lubang yang menyempit di bawah tidak memberikan catatan seperti itu: lubang yang lebih sempit dipotong pada rentang berikutnya.

---

**Usulkan perubahan:** [perbaiki terjemahan](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28id%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) atau [perbaiki teks bahasa Inggris](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28id%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=id&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

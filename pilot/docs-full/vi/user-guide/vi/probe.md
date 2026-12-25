> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Nguyên công Probe: nơi mỗi bộ hậu xử lý lưu kết quả

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Nguyên công Probe chạm vào chi tiết bằng đầu dò tiếp xúc và đo chi tiết. Ở chế độ **Bore** và **Boss**, nguyên công này đo tâm của feature theo X và Y, đồng thời đo sai lệch đường kính theo X và Y: bề rộng đo được trừ đi đường kính danh nghĩa, theo đơn vị của chương trình (mm hoặc inch). Sai lệch dương nghĩa là feature lớn hơn kích thước danh nghĩa, sai lệch âm nghĩa là nó nhỏ hơn.

Chương trình lưu mỗi giá trị vào một tham số của bộ điều khiển. Bảng nêu tên các tham số cho từng bộ hậu xử lý. Với một lỗ tròn hoặc một vấu lồi, các độ lệch tâm là hai tham số đầu tiên (X, rồi Y), và các sai lệch đường kính là hai tham số tiếp theo.

| Hậu xử lý | Độ lệch tâm X, Y | Sai lệch đường kính X, Y | Nơi bạn đọc các giá trị |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Một dòng `DEBUG` cho mỗi giá trị, không dừng máy |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Một dòng `DEBUG` cho mỗi giá trị, không dừng máy |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Chỉ đo: lệnh dừng `#3006` nêu tên các tham số |
| Haas | `#190`, `#191` | `#192`, `#193` | Chỉ đo: lệnh dừng `#3006` nêu tên các tham số |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Chỉ đo: lệnh dừng `#3006` nêu tên các tham số |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Chỉ đo: lệnh dừng `#3006` nêu tên các tham số |
| Mazak | `#190`, `#191` | `#192`, `#193` | Chỉ đo: chú thích dừng đứng trước `M00` nêu tên các tham số |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Chỉ đo: `MSG` đứng trước `M0` nêu tên các tham số |

- Trên bộ hậu xử lý Haas, tham số đầu tiên là tùy chọn hậu xử lý `probeResultVar` (190 khi tùy chọn này không được đặt). Các sai số đường kính nằm tiếp sau các độ lệch: khi `probeResultVar` là 500, chúng là `#502` và `#503`. Giá trị nào sẽ rơi ra ngoài các biến chung (`#100`-`#199`, `#500`-`#999`) hoặc rơi vào một biến trip thì bị từ chối khi bạn chạy hậu xử lý.
- Các bộ điều khiển kiểu Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) và Siemens 840D chỉ hiển thị thông báo khi có lệnh dừng. Khi nguyên công đặt gốc tọa độ phôi, chương trình không dừng lại để hiện các giá trị: hãy đọc các tham số trên trang biến của bộ điều khiển.
- Sai số đường kính chỉ được báo cáo. Nó không được kiểm tra theo dung sai, và nó không thay đổi gốc tọa độ phôi hay giá trị bù dao.
- Rãnh hoặc hình chữ nhật chỉ được đo theo một trục toạ độ thì chỉ có một độ lệch và một sai số đường kính: với rãnh theo Y, đó là `#190` và `#191`.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

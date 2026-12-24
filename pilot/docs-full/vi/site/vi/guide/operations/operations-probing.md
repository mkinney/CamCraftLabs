+++
title = "Dò đo"
description = "Nguyên công Probe: nó tìm gì, các thiết lập và giá trị mặc định, nó ghi gì vào chương trình, và các biện pháp bảo vệ quanh kim dò."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham chiếu cho **Probe**, trong nhóm **Drilling** của dải lệnh [nguyên công](@/guide/operations/_index.md). Về bản thân các thẻ và việc một cú nhấp chọn được gì, xem trang đó; về ý nghĩa chung của một lần từ chối, xem [Cách đọc thông báo từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), tốc độ tiến dao tính bằng mm/min (in/min).

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

## Probe

<!-- catalog:examples:start -->
**Các ví dụ**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Hình chiếu của đầu dò đang tiến đến một bề mặt, đo rồi lùi ra.](../../../operation-paths.svg#Probe)

**Dùng để:** đo chi tiết ngay trên máy bằng đầu dò chạm gắn trên trục chính, rồi đặt gốc tọa độ phôi từ kết quả đo được hoặc kiểm tra chi tiết so với mô hình. Nó không cắt gì và không lấy đi phôi.

**Dao.** Một đầu dò chạm; mọi loại khác đều bị từ chối: "a probe operation mounts a touch probe, not a ...". Đường kính bi của kim dò là đường kính dao.

**Chọn đối tượng.** Một đối tượng được chọn trên tab Geometry sẽ khởi tạo nguyên công; thao tác chọn ghi chế độ, các hướng và điểm chạm dự kiến, và một lần hoàn tác sẽ hủy tất cả:

- một bề mặt phẳng: một lần chạm **Face** ngược với pháp tuyến hướng ra ngoài của nó;
- một cạnh thẳng: một lần chạm **Edge** trên bề mặt bên nằm dưới cạnh đó;
- một góc: một **Outside corner**, gồm một lần chạm theo X và một lần chạm theo Y;
- một thành hoặc vành tròn thẳng đứng: một **Bore centre** hoặc **Boss centre**.

Những gì đầu dò không thể chạm một cách trung thực sẽ bị từ chối: "the picked face is not planar - a face touch needs a flat face" (bề mặt đã chọn không phẳng - chạm bề mặt cần một bề mặt phẳng); "the picked face looks down - the stylus only descends in Z; probe it from a side" (bề mặt đã chọn hướng xuống - kim dò chỉ đi xuống theo Z; hãy dò từ một phía bên); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (bề mặt đã chọn lệch khỏi X, Y và Z - đầu dò chạm dọc theo một trục toạ độ); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (thành đã chọn không thẳng đứng (mặt côn, góc lượn hoặc thành nghiêng) - tâm lỗ hoặc tâm vấu lồi được tìm trên một thành tròn thẳng đứng).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Tìm | Bề mặt (Cạnh, Góc ngoài, Tâm lỗ, Tâm vấu lồi, Vấu lồi chữ nhật / gân, Hốc chữ nhật / rãnh) |
| Hình học | Chạm về hướng | -Z (góc: các hướng chạm X và Y, +Y cho Y) |
| Hình học | Bán kính (lỗ / vấu lồi) | 10 |
| Hình học | Chiều dài theo X / Chiều rộng theo Y (hình chữ nhật) | 0 / 0 (0 là bỏ qua trục toạ độ đó) |
| Hình học | Điểm chạm dự kiến X / Y / Z | 0, 0, 0 (thao tác chọn sẽ đặt giá trị) |
| Chiều cao | Chiều cao an toàn (mặt phẳng an toàn) | 25 phía trên mặt trên của phôi |
| Số lượt chạy dao | Khoảng hở tiếp cận | 5 |
| Số lượt chạy dao | Khoảng cách dò | 1 |
| Số lượt chạy dao | Khoảng lùi | 1 |
| Số lượt chạy dao | Độ sâu dưới cạnh / Khoảng lùi vào từ góc | 3 / 5 |
| Lượng chạy dao | Tốc độ tiến dao tìm / Tốc độ tiến dao đo | 300 / 30 |
| Máy | Kết quả | Đặt G54 (Báo cáo và dừng, Đặt G54 đến G59) |
| Máy | Dung sai | 0.5 |

Mỗi lần chạm gồm một lượt tìm nhanh, một lượt lùi và một lượt dò đo lại chậm; tâm là trung bình của các lần chạm trên hai thành đối diện. **Vấu lồi chữ nhật** (hoặc gân) được chạm từ ngoài vào trong, hai lần chạm theo X và hai lần theo Y; **hốc chữ nhật** (hoặc rãnh) được đi vào tại tâm và chạm ra phía ngoài. Kích thước bằng 0 sẽ bỏ qua trục toạ độ tương ứng, vì vậy gân hoặc rãnh chỉ được dò theo một trục toạ độ. Hình chữ nhật cũng cho sai số kích thước trên mỗi trục toạ độ được dò: khoảng cách giữa hai lần kích hoạt trừ đi khoảng cách danh nghĩa (ảnh hưởng của bi kim dò tự triệt tiêu). Giá trị dương nghĩa là đối tượng lớn hơn. Sai số kích thước chỉ được báo cáo; **Tolerance** áp dụng cho tâm. **Probe distance** là giới hạn tìm kiếm vượt quá điểm chạm dự kiến, không phải điểm đích: đầu dò dừng tại nơi nó chạm, và báo động nếu đến giới hạn đó mà không có gì kích hoạt nó.

**Nội dung được ghi ra.** Bộ hậu xử lý ghi mỗi lần chạm thành một chuyển động dò (skip), lượt lùi thành một chuyển động gia số từ đúng vị trí kim dò bị kích hoạt, và các chuyển động giữa các lần chạm thành chuyển động có bảo vệ, sẽ dừng khi có tiếp xúc ngoài dự kiến. Sau đó là kết quả: với **Set G54..G59**, vị trí tìm được được ghi vào gốc tọa độ phôi đó; với **Report and stop** thì không đặt gì cả. Trong cả hai trường hợp, vị trí tìm được lệch khỏi mô hình quá **Tolerance** sẽ làm chương trình dừng kèm thông báo, và lần chạm không tìm thấy gì sẽ báo động.

**Các giá trị mà chương trình Tormach (PathPilot) báo cáo.** Mọi giá trị đều theo đơn vị của chương trình (inch trong chương trình G20, mm trong chương trình G21). Mỗi giá trị có một dòng `DEBUG` trên phần hiển thị trạng thái, nêu rõ đơn vị; chương trình không dừng vì dòng này.

| Tham số | Tìm | Giá trị |
|---|---|---|
| `#190`, `#191` | mọi chế độ | độ lệch của mỗi trục toạ độ tìm được, theo thứ tự X, Y, Z: vị trí tìm được trừ đi vị trí dự kiến. Lỗ hoặc vấu lồi cho sai số tâm theo X (`#190`) và theo Y (`#191`) |
| `#192` | Tâm lỗ, Tâm vấu lồi, hình chữ nhật được dò theo X và Y | sai số đường kính (hoặc kích thước) theo X: đường kính đo được qua các lần chạm theo X trừ đi hai lần **Radius**, hoặc đối với hình chữ nhật là chiều dài đo được trừ đi **Length in X** |
| `#193` | Tâm lỗ, Tâm vấu lồi, hình chữ nhật được dò theo X và Y | sai số đường kính (hoặc kích thước) theo Y, tính tương tự qua các lần chạm theo Y |

Sai số đường kính dương nghĩa là lỗ hoặc vấu lồi lớn hơn kích thước danh nghĩa. Đường kính là khoảng cách giữa hai lần kích hoạt đối diện cộng đường kính bi kim dò (lỗ) hoặc trừ đi đường kính đó (vấu lồi). Đường kính bi là đường kính của dao dò. Sai số đường kính chỉ được báo cáo: không áp dụng dung sai nào cho nó, và nó không bao giờ làm thay đổi gốc tọa độ phôi. Sai số kích thước của hình chữ nhật là cùng một giá trị trên hai lần chạm đối diện của nó, và dòng `DEBUG` của nó cũng ghi `DIA ERROR`. Hình chữ nhật chỉ được dò theo một trục toạ độ (gân hoặc rãnh) có một trục toạ độ tìm được: độ lệch của nó là `#190` và sai số kích thước của nó là `#191`.

Các bộ hậu xử lý Fanuc, Haas, Sinumerik, Mazak, Doosan DNM và Tormach ghi được lệnh dò. Các bộ hậu xử lý Heidenhain và Carvera từ chối dò. Script hậu xử lý không ghi được chuyển động dò sẽ bị từ chối với thông báo nêu đích danh ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Bộ hậu xử lý Tormach báo cáo sai số kích thước của lỗ, vấu lồi và hình chữ nhật. Các bộ hậu xử lý khác chỉ đặt hoặc kiểm tra tâm.

**Các biện pháp bảo vệ.**

- Mọi chuyển động của kim dò đều được đánh giá theo mô hình: nếu bi đến gần chi tiết hơn bán kính của nó ở bất kỳ đâu trước hoặc sau điểm chạm dự kiến, thì đó là kim dò bị đẩy xuyên qua vật liệu, được đánh dấu là lẹm dao, và bộ hậu xử lý bị chặn lại. Thân đầu dò được mô hình hóa, nằm phía trên kim dò, cũng được đánh giá.
- Khoảng cách dò trên 2 mm sẽ bị đánh dấu ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Các trường hợp từ chối thường gặp:** "the back-off must not exceed the approach clearance" (khoảng lùi không được vượt quá khoảng hở tiếp cận); "probe feeds must be positive and the measuring feed no faster than the seek" (tốc độ tiến dao dò phải dương và tốc độ tiến dao đo không được nhanh hơn tốc độ tìm); "an edge is probed along X or Y, not Z" (cạnh được dò theo X hoặc Y, không theo Z); "a corner takes one X touch and one Y touch" (góc cần một lần chạm theo X và một lần chạm theo Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (lỗ có bán kính đó không đủ chỗ cho bi kim dò và khoảng lùi của nó); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (vấu lồi hoặc hốc chữ nhật cần kích thước theo X hoặc Y (nếu giá trị là số không thì bỏ qua một trục toạ độ)); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (hốc không đủ chỗ theo X cho bi kim dò và khoảng lùi của nó); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (mặt phẳng an toàn không cao hơn đối tượng được dò đủ một khoảng bằng bi kim dò cộng đoạn tiếp cận); "the probe tolerance must be positive" (dung sai dò phải dương); "the work offset to set must be one of G54..G59" (gốc tọa độ phôi cần đặt phải là một trong các gốc được phép).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

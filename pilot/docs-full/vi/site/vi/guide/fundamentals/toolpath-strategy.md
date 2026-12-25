+++
title = "Chiến lược đường chạy dao"
description = "Gia công thô thích ứng và truyền thống, phay thuận và phay nghịch, các chiến lược gia công tinh và gia công vét lượng dư."
weight = 3
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

**Gia công thô truyền thống** dọn một hốc bằng các vòng song song cách đều hoặc bằng đường chạy dao song song qua lại. Tại các góc và khi một vòng khép lại, dao đột ngột ăn vào nhiều vật liệu hơn, nên tải tăng vọt. Lượng chạy dao và chiều sâu phải được đặt theo điểm bất lợi nhất.

**Gia công thô thích ứng (phần dao tiếp xúc không đổi)** tạo hình đường chạy dao sao cho phần dao tiếp xúc với phôi ở mọi nơi luôn gần một giới hạn đã đặt, dùng cung tròn thay cho các chỗ đổi hướng gấp. Vì tải ổn định, nó cho phép cắt sâu hơn theo phương dọc trục và dùng lượng chạy dao cao hơn, đồng thời phân bố độ mòn đều trên toàn bộ chiều dài lưỡi cắt.

**Phay thuận so với phay nghịch.** Khi phay thuận, tại điểm tiếp xúc dao quay cùng chiều với lượng chạy dao: phoi bắt đầu dày và kết thúc mỏng. Cách này thường cho bề mặt tinh hơn và ít cọ xát hơn, đồng thời kéo dao vào đường cắt, nên cần máy không có độ rơ. Phay nghịch bắt đầu mỏng và kết thúc dày, và đẩy dao ra xa. Khi gia công thô lớp vảy cứng trên bề mặt, đôi khi phay nghịch có lợi hơn. Phay thuận là lựa chọn mặc định thông thường.

**Chọn chiến lược gia công tinh theo bề mặt.** Thành dốc đứng hợp với các lượt chạy dao theo mức Z không đổi (waterline). Vùng thoải và phẳng hợp với các lượt chạy dao song song bám theo bề mặt, vì ở lượt waterline khoảng cách giữa các lượt tăng lên khi bề mặt phẳng dần. Đáy hợp với một lượt phẳng duy nhất. Phần lớn chi tiết 3D cần cả hai: chia theo độ dốc, để mỗi chiến lược cắt những bề mặt mà nó làm tốt.

**Gia công vét lượng dư.** Sau khi dùng một dao lớn, vật liệu còn lại ở các góc và vùng hẹp. Một nguyên công sau với dao nhỏ hơn có thể được giới hạn chỉ trong những vùng đó thay vì cắt lại toàn bộ.

## CamCraft làm gì

- **Adaptive** là một loại nguyên công (2D). Mục **Method** của nó chọn **Spiral** hoặc **Trochoidal**, cùng với **Optimal load** và **Stock to leave** trên thẻ Passes. Phương pháp phay trochoidal còn có **Max engagement**, **Loop width** và **Return** (**Auto**, **Microlift** hoặc **Retract** (lùi dao)). **Forward step** thuộc về nguyên công riêng Trochoidal Slot (rãnh). Phay hốc 3D cũng có chiến lược thích ứng theo từng mức.
- **Climb milling** là một ô đánh dấu trên thẻ Feeds (tốc độ tiến dao) của các loại nguyên công phay.
- **3D Finish** có các chiến lược Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour (biên dạng), Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph và Flow. **Steep and shallow** chia bề mặt theo độ dốc, với một thiết lập riêng cho mỗi phía.
- **Rest roughing** là một ô đánh dấu trên nguyên công phay hốc 3D: một chuỗi bậc kết thúc sẽ cắt phần mà các mức còn chừa lại. Giữa các lần gá đặt, phôi có thể được chuyển tiếp từ lần gá đặt trước, để các phép kiểm tra sau thấy được những gì lần trước đã để lại.
- Gia công tinh Pencil chạy dọc theo các góc lõm mà một dao cầu tham chiếu lớn hơn còn chừa lại.

Danh sách đầy đủ các loại nguyên công và thiết lập của chúng nằm trên trang [Nguyên công](@/guide/operations/_index.md); việc sắp xếp chúng được trình bày trong [Thứ tự nguyên công](@/guide/check-and-post/order-of-operations.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

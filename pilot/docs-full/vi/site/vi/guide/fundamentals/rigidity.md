+++
title = "Độ cứng vững, rung động và độ võng"
description = "Vì sao dao dài, thành mỏng và gá đặt lỏng lẻo cắt kém, và cần thay đổi điều gì."
weight = 4
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

**Tỷ lệ chiều dài trên đường kính dao.** Dao bị uốn như một dầm công xôn: độ võng tăng theo lũy thừa bậc ba của chiều dài nhô dao và giảm theo lũy thừa bậc bốn của đường kính dao. Khi chiều dài nhô vượt quá khoảng bốn lần đường kính, dao cần cắt nhẹ hơn, và khi vượt quá khoảng sáu lần thì cần cắt nhẹ hơn nhiều. Dao bị võng sẽ cắt ra thành bị côn, khiến chi tiết ở đáy rộng hơn ở đỉnh.

**Thành mỏng và đáy mỏng.** Thành mỏng bị uốn ra xa khỏi dao, bật trở lại rồi bị cắt lần nữa, gây ra rung động, kích thước kém chính xác và bề mặt thô ráp. Đáy mỏng cũng bị như vậy dưới tải dọc trục.

**Chừa phôi để giữ độ cứng vững, và gia công tinh nó sau cùng.** Gia công thô khi chi tiết còn là một khối dày, cứng vững. Chừa lượng dư gia công tinh, rồi cắt các phần mỏng đến kích thước bằng một lượt chạy dao nhẹ cuối cùng, tốt nhất là bằng nhiều lượt nông để thành được đỡ bởi phần vật liệu chưa cắt bên dưới dao.

**Chi tiết bị dịch chuyển, biến dạng.** Việc cắt giải phóng ứng suất trong vật liệu, và việc kẹp có thể làm méo chi tiết mỏng. Gia công thô cả hai mặt trước khi gia công tinh bất kỳ mặt nào, và nới ra rồi kẹp nhẹ lại trước lượt chạy dao tinh, là những cách thường dùng để chi tiết ổn định lại.

**Khi bị rung.** Rung (chatter) là dao động tự kích: tiếng kêu có cao độ đều và bề mặt gợn sóng. Mỗi lần chỉ thay đổi một thứ: giảm phần dao tiếp xúc với phôi theo phương hướng tâm, rút ngắn chiều dài nhô dao, kiểm tra việc gá kẹp, rồi tăng hoặc giảm tốc độ trục chính một chút (tốc độ tránh được cộng hưởng phải tìm bằng cách thử). Giảm lượng chạy dao mà giữ nguyên tốc độ thường làm tình hình xấu hơn vì phoi trở nên quá mỏng.

## CamCraft làm gì

- **Stock to leave** trên thẻ Passes là lượng dư gia công tinh: gia công thô dừng lại cách mô hình đúng bằng lượng đó, và một nguyên công sau sẽ gia công tinh phần này. Xếp nguyên công tinh vào cuối trong thứ tự gia công; xem [Thứ tự nguyên công](@/guide/check-and-post/order-of-operations.md).
- **Cầu giữ trên biên dạng** (số cầu, chiều rộng và chiều cao) giữ cho chi tiết cắt theo biên dạng vẫn dính với phôi trong khi đường bao của nó được cắt.
- **Bước dịch dao ngang, chiều sâu cắt và phần dao tiếp xúc với phôi** được đặt theo từng nguyên công, vì vậy một lượt chạy dao tinh nhẹ trên thành mỏng là một nguyên công riêng với các thiết lập riêng.
- **Bầu kẹp dao và chiều dài nhô dao** được lưu trong dao, và va chạm với chúng được kiểm tra ([Chọn dao](@/guide/fundamentals/tool-selection.md)).
- **Workholding** và đồ gá thuộc về gá đặt, và va chạm với đồ gá được kiểm tra; xem [Gá kẹp phôi](@/guide/set-up/workholding.md).

CamCraft không mô phỏng độ võng của dao, độ uốn của chi tiết hay rung động. Phần mềm không thể cảnh báo bạn rằng một thành quá mỏng hoặc một dao quá dài cho đường cắt. Việc phán đoán đó, và việc kiểm tra lần cắt đầu tiên, là phần của bạn.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

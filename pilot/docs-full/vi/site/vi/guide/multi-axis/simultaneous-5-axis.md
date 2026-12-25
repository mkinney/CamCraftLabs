+++
title = "5 trục đồng thời"
description = "Swarf, flow, biên dạng và gia công thô với trục dao chuyển động: góc dẫn, nghiêng ngang và giới hạn nghiêng."
weight = 4
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trong gia công 5 trục đồng thời, **trục dao chuyển động so với chi tiết** trong khi các trục tuyến tính chạy theo. Máy có thể xoay đầu máy, xoay phôi, hoặc cả hai. CamCraft có tám nguyên công cho việc này: Biên dạng 5 trục, Song song 5 trục, Flow 5 trục, Swarf, Swarf nâng cao, Gia công thô đa trục, Biên dạng đa trục và Phá ba via đa trục, tất cả nằm trong nhóm **Multi-axis**. Cài đặt, giá trị mặc định, góc dẫn, nghiêng ngang, nghiêng tối đa, tránh chuôi dao và các trường hợp từ chối của từng nguyên công có trong tài liệu tham chiếu [Các nguyên công đa trục](@/guide/multi-axis/operations-multiaxis.md). Trang này trình bày những gì tài liệu đó không đề cập: máy và bộ hậu xử lý phải có những gì, các bước kiểm tra và một quy trình mẫu.

## Những gì cần có

- Máy nghiêng được theo hai hướng: `tilthead.mch` là tệp duy nhất đi kèm có hai trục quay nghiêng. Bàn xoay nghiêng đỡ hai đầu mẫu `ac-trunnion-mach4.mch` nghiêng bằng A và xoay chi tiết bằng C, nhưng bộ hậu xử lý `mach4.cps` của nó từ chối chuyển động đồng thời. Các tệp Doosan và microARC 4 chỉ có một bàn xoay A, chỉ đạt được tư thế trong mặt phẳng vuông góc với A; bước kiểm tra máy từ chối tư thế mà máy không đạt được.
- Một bộ hậu xử lý ghi được TCP: `fanuc.cps` hoặc `doosan-dnm.cps`. Mọi bộ hậu xử lý đi kèm khác đều không có chế độ 5 trục đồng thời này. Các bộ hậu xử lý Tormach và Haas hỗ trợ gia công liên tục với A quanh X, đây là một chế độ khác. Bộ hậu xử lý Mach4 chỉ hỗ trợ gia công AC định vị. Bộ hậu xử lý Haas cũng ghi được một đoạn chương trình đồng thời trên bàn xoay nghiêng đỡ hai đầu A B không dùng TCP: nó tự giải vị trí các khớp và ghi chúng ở chế độ thời gian nghịch đảo G93 (xem [Hậu xử lý](@/guide/check-and-post/posting.md)).

## Checks

Xem [Các bước kiểm tra](@/guide/multi-axis/checks.md). Tóm lại: bước kiểm tra máy đánh giá các chuyển động có đặt tư thế so với hành trình trục quay, các quy tắc tầm với cho dao nghiêng đánh giá chuôi dao và bầu kẹp dao so với chi tiết và đồ gá, còn mô phỏng phôi không đánh giá các chương trình có đặt tư thế.

## Quy trình mẫu: gia công tinh vách kẻ bằng Swarf

1. Lắp `tilthead.mch` với `fanuc.cps` hoặc `doosan-dnm.cps`.
2. Nhập một chi tiết có vách kẻ (vách bên dạng cánh hoặc dạng côn).
3. Thêm **Swarf** với dao phay cầu. Để góc dẫn và góc nghiêng ngang bằng không, đặt Max tilt là 90, và để trống **Stepover** để Cusp height quyết định giá trị này.
4. Chạy nguyên công. Nếu mô hình cong theo hai phương, thông báo từ chối sẽ nêu rõ điều đó; hãy dùng **5-Axis Parallel** thay thế.
5. Chạy hậu xử lý, sau đó đọc kết quả kiểm tra máy và mọi cảnh báo trước khi cắt.

## Chưa được hỗ trợ

- Tránh điểm kỳ dị tổng quát cho các cấu hình máy bất kỳ. Bộ giải khớp A/B được hỗ trợ giữ trạng thái trước đó và từ chối việc lật nhánh khi đang cắt, nhưng không mô hình hóa động lực học trục quay của mọi bộ điều khiển.
- Mô phỏng va chạm đầy đủ của thân máy. Thân trục chính đã khai báo có tham gia vào các bước kiểm tra đồ gá; điều đó không chứng minh là có đủ khoảng hở cho mọi đầu máy, bàn máy, dây cáp hay bộ phận khác của máy.
- Đánh giá chương trình có đặt tư thế trong mô phỏng phôi.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

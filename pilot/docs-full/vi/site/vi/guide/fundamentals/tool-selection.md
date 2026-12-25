+++
title = "Chọn dao và tầm với"
description = "Chọn dao ngắn nhất mà vẫn với tới, và cách CamCraft kiểm tra tầm với và bầu kẹp dao."
weight = 2
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

**Dao ngắn nhất mà vẫn với tới.** Độ cứng vững của dao giảm theo lập phương của chiều dài không được đỡ. Hãy dùng dao ngắn nhất và chiều dài nhô dao (chiều dài từ bề mặt bầu kẹp dao đến mũi dao) nhỏ nhất mà vẫn với tới đặc điểm sâu nhất, có khoảng hở cho bầu kẹp dao. Xem [Độ cứng vững](@/guide/fundamentals/rigidity.md).

**Đường kính so với chi tiết.** Dao không thể cắt một góc trong sắc hơn bán kính của chính nó, vì vậy bán kính góc trong nhỏ nhất giới hạn dao lớn nhất dùng để gia công tinh góc đó. Gia công thô có thể dùng dao lớn hơn; sau đó một dao nhỏ hơn dọn phần còn lại (gia công vét lượng dư, xem [Chiến lược đường chạy dao](@/guide/fundamentals/toolpath-strategy.md)). Trong một hốc hẹp, dao còn phải lọt vừa chỗ hẹp nhất mà vẫn đủ chỗ để di chuyển.

**Số me cắt và vật liệu.** Ít me cắt hơn thì có nhiều chỗ cho phoi hơn, phù hợp với vật liệu mềm, dẻo dính và rãnh sâu. Nhiều me cắt hơn cho phép lượng chạy dao cao hơn với cùng lượng ăn dao mỗi răng và cho bề mặt tinh hơn trên vật liệu cứng hơn. Dao hợp kim cứng (carbide) chạy nhanh hơn và cứng vững hơn HSS nhưng dễ mẻ hơn khi chịu va đập.

**Khoảng hở cho bầu kẹp dao.** Bầu kẹp dao rộng hơn dao cắt. Khi vươn xuống dọc một thành hoặc vào trong hốc, bầu kẹp dao hoặc chuôi dao có thể va vào chi tiết hoặc kẹp trước khi mũi dao chạm tới.

## CamCraft làm gì

Mỗi dao lưu đường kính, chiều dài lưỡi cắt, đường kính và chiều dài chuôi dao, đường kính và chiều dài bầu kẹp dao, số me, vật liệu lưỡi cắt và dao có cắt được đến tâm hay không. Bầu kẹp dao cũng có thể là một thân khối đã dựng mô hình, một lưới tam giác hoặc một biên dạng vẽ, khi đó các phép kiểm tra sẽ đọc hình đó thay vì một hình trụ đơn giản.

- **Tầm với được kiểm tra khi tạo đường chạy dao cho nguyên công khoan.** Mũi khoan không được đi vào vật liệu sâu hơn phần rãnh xoắn dùng được, và bầu kẹp của nó phải luôn tránh khỏi phôi trên mọi chuyển động. Cả hai phép kiểm tra đều từ chối và nêu đích danh, trước khi đường chạy dao có thể đến bộ hậu xử lý.
- **Ghi chú về tầm với khi phay** chỉ ra hốc, Adaptive (thích ứng), Offset hoặc biên dạng 2D nào cắt sâu hơn chiều dài lưỡi cắt của dao. Bản thân ghi chú không chặn bộ hậu xử lý; việc đó do các phép kiểm tra va chạm của chuôi dao và bầu kẹp dao quyết định.
- **Va chạm được kiểm tra trên chương trình đã mô phỏng.** Mô phỏng đánh dấu các chuyển động trong đó chuôi dao hoặc bầu kẹp dao đi xuyên qua vật liệu, trong đó một chuyển động đưa dao xuyên qua đồ gá, và trong đó chạy dao nhanh đi qua phôi. Các chuyển động bị đánh dấu được tô trong khung nhìn, và chương trình bị đánh dấu thì không được xuất qua bộ hậu xử lý. Mỗi chuyển động được xét ở độ cao của từng điểm trên nó, kể cả cung tròn và đường xoắn ốc: một đường lùi dao xoắn ốc hoặc một dao phay ren đi lên từ đáy lỗ sẽ bị nêu tên tại nơi chuôi dao hoặc bầu kẹp dao của nó đi qua một thành ở phía dưới đỉnh thành, còn một cung tròn chỉ đi xuống ngang qua thành sau khi đã ra khỏi thành đó thì không bị nêu tên.
- **Giới hạn dao của máy** (chiều dài và đường kính dao mà ổ chứa dao chấp nhận) được kiểm tra theo máy đang được gắn khi máy đó có khai báo các giới hạn này.

Điều CamCraft không có là một báo cáo riêng về "the smallest inside radius in this part against your tool." (bán kính trong nhỏ nhất của chi tiết này so với dao của bạn). Dao quá lớn so với một góc thì đơn giản là để lại vật liệu ở đó; **Deviate** hiển thị vật liệu còn lại, và gia công vét lượng dư bằng dao nhỏ hơn có thể lấy đi phần đó.

Xem [Nguyên công](@/guide/operations/_index.md) và [bảng thuật ngữ](@/guide/reference/glossary.md) để biết các thuật ngữ về bầu kẹp dao và chiều dài nhô dao.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

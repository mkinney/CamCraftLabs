+++
title = "Độ hoàn thiện bề mặt và dung sai"
description = "Bước dịch dao ngang và chiều cao nhấp nhô bề mặt, lượng dư gia công tinh, thiết lập dung sai và việc giữ kích thước qua nhiều lần gá đặt."
weight = 6
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

**Chiều cao nhấp nhô bề mặt.** Dao cầu hoặc dao đầu bo tròn khi dịch ngang trên một bề mặt cong sẽ để lại một gờ giữa các lượt chạy dao. Với dao cầu có bán kính `R` và bước dịch dao ngang `s`, chiều cao gờ là `h = R - sqrt(R^2 - (s/2)^2)`, xấp xỉ `s^2 / (8R)`. Để đạt một chiều cao mong muốn, bước dịch dao ngang vào khoảng `sqrt(8 R h)`. Giảm một nửa bước dịch dao ngang thì gờ còn một phần tư, đổi lại thời gian cắt tăng gấp đôi. Trên đáy phẳng gia công bằng dao phay ngón đầu phẳng, bước dịch dao ngang không để lại gờ, nhưng các lượt vẫn phải chồng lên nhau.

**Lượng dư gia công tinh.** Chừa lại một lớp mỏng, đều cho lượt chạy dao tinh và cắt lớp đó với tải nhẹ, không đổi. Chừa quá ít thì dao tinh bị cọ trên bề mặt gia công thô không đều; chừa quá nhiều thì dao bị võng.

**Dung sai trên mô hình so với đường chạy dao.** Mô hình có dung sai kích thước (những gì bản vẽ cho phép). Đường chạy dao có dung sai riêng: sai số lớn nhất do xấp xỉ đường cong bằng các chuyển động ngắn. Hãy giữ dung sai đường chạy dao nằm sâu trong dung sai của chi tiết, chẳng hạn chỉ bằng một phần nhỏ của nó. Giá trị chặt hơn làm chương trình lớn hơn và máy chuyển động chậm hơn.

**Giữ dung sai qua nhiều lần gá đặt.** Mỗi lần kẹp lại đều cộng thêm sai số vị trí. Các đặc điểm phải giữ quan hệ chặt chẽ với nhau tốt nhất nên được cắt trong cùng một lần gá đặt, hoặc được định vị từ một chuẩn chung như một lỗ đã qua tiện lỗ hoặc một bề mặt đã gia công.

## CamCraft làm gì

- **Cusp height** (chiều cao nhấp nhô) là một thiết lập trên các nguyên công phay. Trong các kiểu gia công tinh 3D, đó là mức cho phép của gia công tinh: các đường và các mức được giãn cách theo giá trị này, nên chiều cao nhấp nhô vào khoảng giá trị đã đặt (lớn hơn một chút khi giá trị đặt thô). Khi bước dịch dao ngang là **Auto**, CamCraft tính nó từ chiều cao nhấp nhô và dao theo quy luật nhấp nhô bề mặt; một bước dịch dao ngang được nhập cụ thể sẽ thay thế giá trị đó.
- **Chord tolerance** (dung sai dây cung) có trên các kiểu đường chạy dao gia công tinh 3D có tùy chọn khớp đoạn thẳng và cung tròn. Nó giới hạn sai số dây cung khi các chuyển động đó bám theo mô hình. **Auto** dùng một phần tư chiều cao nhấp nhô. Thiết lập này kiểm soát việc xấp xỉ đường cong, tách biệt với chiều cao gờ giữa các lượt chạy dao.
- **Kiểm tra nhấp nhô bề mặt** trên gia công tinh 3D báo cáo gờ nào nhô ra ngoài dung sai. Gờ đó được hiển thị và nêu tên trên nguyên công, nhưng đây chỉ là ghi chú về chất lượng và không bao giờ chặn bộ hậu xử lý (nó không phải lẹm dao, cũng không phải va chạm).
- **Stock to leave** là lượng dư gia công tinh.
- **Setups** chuyển tiếp phôi và gốc tọa độ phôi giữa các lần gá đặt (**Carry stock and WCS over**), và một gá đặt sau có thể thấy vật liệu mà gá đặt trước để lại. Xem [Các gá đặt](@/guide/set-up/setups.md).

CamCraft không đọc dung sai từ mô hình, và không kiểm tra kích thước đã lập trình so với bản vẽ. Chương trình là đường chạy dao hướng tới hình học của mô hình; chi tiết có đạt theo bản vẽ hay không được quyết định bằng cách đo nó. Độ chính xác gá đặt qua các lần kẹp lại phụ thuộc vào việc gá kẹp và chạm dao lấy gốc của bạn, CamCraft không thể xác nhận được.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

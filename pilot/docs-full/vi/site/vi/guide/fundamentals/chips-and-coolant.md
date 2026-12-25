+++
title = "Thoát phoi và dung dịch trơn nguội"
description = "Đưa phoi ra khỏi các đường cắt sâu, và các thiết lập dung dịch trơn nguội mà CamCraft ghi."
weight = 5
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

**Phoi phải thoát khỏi vùng cắt.** Phoi còn nằm lại trong hốc sâu hoặc rãnh sẽ bị cắt lại. Điều đó làm nóng lưỡi cắt, làm xước bề mặt và có thể làm kẹt dao. Rủi ro tăng theo chiều sâu, với rãnh hẹp (nơi phoi không có chỗ thoát) và với vật liệu dính.

**Hốc sâu và rãnh.** Cắt theo từng bước có chiều sâu giới hạn thay vì dùng hết chiều dài lưỡi cắt. Trong rãnh, phoi chỉ có rãnh thoát của dao để ra ngoài, vì vậy hãy cắt nhẹ hơn, giảm chiều sâu cắt hoặc dùng dao có ít me hơn.

**Khoan nhấp.** Trong lỗ sâu, mũi khoan lùi dao một phần hoặc hoàn toàn giữa các lần khoan nhấp để phoi được đẩy ra và dung dịch trơn nguội đến được mũi. Lỗ sâu hơn vài lần đường kính thường cần cách này.

**Khí, phun sương hay tưới tràn.** Dung dịch trơn nguội tưới tràn làm mát và cuốn trôi phoi, phù hợp với thép và các lát cắt sâu. Phun sương thì nhẹ hơn. Luồng khí thổi làm sạch phoi và tránh cho hợp kim cứng bị sốc nhiệt do dung dịch trơn nguội lúc có lúc không, là lựa chọn phổ biến cho nhôm và nhựa. Dung dịch trơn nguội qua dao đưa chất lỏng đến tận đầu dao trong lỗ sâu.

## CamCraft làm gì

- **Khoan nhấp.** **Cycle** của nguyên công khoan có **Peck** để bẻ phoi và **Deep peck (full retract)** để rút dao hoàn toàn giữa các lần khoan nhấp, bên cạnh các chu trình khoan, ta rô và tiện lỗ. **Peck depth** đặt lượng ăn sâu mỗi lần. **Dwell at bottom** áp dụng cho các chu trình có hỗ trợ nó.
- **Stepdown** giới hạn chiều sâu mỗi lớp trong hốc và rãnh.
- **Coolant** là lựa chọn theo từng nguyên công: **Off**, **Flood**, **Mist**, **Air** hoặc **Through tool**. Bộ hậu xử lý bật mã riêng của máy cho nguyên công đó. **Air** là luồng khí thổi làm sạch phoi mà không dùng chất lỏng. Một lựa chọn mà máy không khai báo mã, chẳng hạn khí trên máy không có mục khai báo khí, hoặc dung dịch trơn nguội qua dao trên máy không có chức năng này, sẽ chặn bộ hậu xử lý và được nêu đích danh, chứ không được ghi ra bằng cách đoán. Các chế độ dung dịch trơn nguội được khai báo trong tệp mô tả máy; xem [Các loại máy](@/guide/check-and-post/machines.md). Máy chỉ có khí làm dung dịch trơn nguội sẽ đặt nguyên công mới ở **Air**.
- **Mặc định lấy từ máy.** Nguyên công mới bắt đầu với dung dịch trơn nguội mà tệp mô tả máy của nó khai báo là mặc định. Các máy router Grbl, grblHAL, TinyG và Sienci AltMill đặt nguyên công mới ở **Off**: phần lớn router nghiệp dư không có dung dịch trơn nguội tưới tràn, và chân M8 của chúng thường bị bỏ trống, không đấu dây, hoặc được dùng để điều khiển một thứ khác. Flood và Mist vẫn có sẵn để chọn cho router có các chức năng này. Tệp mô tả máy không khai báo mặc định sẽ đặt nguyên công mới ở **Flood**, hoặc ở loại dung dịch trơn nguội đầu tiên của nó khi tệp không khai báo tưới tràn. Nguyên công giữ nguyên loại dung dịch trơn nguội đã lưu trong nó, nên tài liệu hiện có vẫn xuất mã như trước.
- **Tài liệu giữ bản sao riêng của máy.** Tài liệu được lưu trước khi có mặc định này vẫn đặt nguyên công mới ở **Flood**. Hãy chọn lại máy trong bộ chọn máy để nhận mặc định của máy đó.

CamCraft không mô phỏng phoi, nên không thể báo cho bạn biết rằng rãnh sẽ bị nghẽn phoi. Hãy theo dõi kỹ lát cắt đầu tiên.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

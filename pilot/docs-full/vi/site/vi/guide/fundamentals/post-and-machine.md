+++
title = "Đặc thù của bộ hậu xử lý và máy"
description = "Dòng lệnh khởi đầu, đơn vị, đầu ra theo tâm đầu dao và việc kiểm tra chương trình đầu tiên trên máy mới."
weight = 8
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Các nguyên tắc

**Mỗi bộ hậu xử lý là một phương ngữ.** Cùng một đường chạy dao được viết khác nhau cho các bộ điều khiển khác nhau: cách gọi thay dao, cách viết chu trình cố định, những từ lệnh nào bộ điều khiển chấp nhận trên cùng một dòng.

**Dòng lệnh khởi đầu an toàn.** Chương trình không nên phụ thuộc vào những gì chương trình trước để lại. Dòng lệnh đầu tiên nêu rõ các chế độ: định vị tuyệt đối (G90), hủy bù bán kính dao (G40), hủy bù chiều dài dao (G49), hủy chu trình cố định (G80), gốc tọa độ phôi (G54 và các mã cùng nhóm) và mặt phẳng. Sau đó là thay dao và bù chiều dài dao.

**Inch hay milimét.** Bộ điều khiển bị chương trình trước để ở chế độ inch sẽ đọc các số milimét thành inch, sai lệch 25 lần. Đơn vị được khai báo bằng G20 (inch) hoặc G21 (milimét), trong một dòng lệnh riêng trước mọi chuyển động, theo RS-274.

**Có điểm tâm đầu dao (TCP) hay không.** Trên máy có các trục toạ độ nghiêng, bộ điều khiển có thể giữ đầu dao tại điểm đã lập trình trong khi các trục toạ độ nghiêng (TCP, còn gọi là RTCP hoặc TCPM, với từ lệnh như G43.4), hoặc chương trình có thể được viết theo vị trí của các trục toạ độ. Máy ba trục không có cách nào trong hai cách này.

**Chương trình đầu tiên của máy mới.** Trước tiên hãy chạy dao trong không khí, không cắt vào phôi. Kiểm tra đơn vị, các giá trị gốc tọa độ phôi và bù chiều dài dao so với giá trị máy đang lưu, chiều quay trục chính và cách máy xử lý việc thay dao. Sau đó chuyển sang [chạy thử kiểm chứng](@/guide/fundamentals/proving-out.md).

## CamCraft làm gì

- **Các bộ hậu xử lý (post) tích hợp sẵn** là các tập lệnh (script). Ví dụ gồm Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera và Fanuc Lathe. Bạn cũng có thể nạp bộ hậu xử lý của riêng mình. Mỗi gá đặt chọn bộ hậu xử lý và máy của nó; xem [Gá đặt](@/guide/set-up/setups.md) và [Các loại máy](@/guide/check-and-post/machines.md).
- **Các dòng lệnh khởi đầu.** Ở mỗi nguyên công, bộ hậu xử lý họ Fanuc ghi chế độ tọa độ tuyệt đối, gốc tọa độ phôi, tắt bù bán kính dao, hủy bù chiều dài dao và hủy các chu trình khoan lỗ đóng sẵn (canned cycle), sau đó đến lệnh thay dao và bù chiều dài dao. Cả bộ hậu xử lý Fanuc và Haas đều khai báo mặt phẳng XY.
- **Đơn vị.** Thiết lập **Units** của tài liệu chọn milimét hoặc inch cho phần hiển thị và chương trình được xuất. Tệp mô tả máy không chọn đơn vị. Bộ hậu xử lý Fanuc và Haas ghi G21 (milimét) hoặc G20 (inch) trong một dòng lệnh riêng trước mọi chuyển động. Bộ hậu xử lý Carvera từ chối tài liệu dùng inch vì phần sụn (firmware) của nó chỉ chấp nhận milimét. Hãy kiểm tra dòng lệnh đầu tiên so với đơn vị mà bộ điều khiển của bạn yêu cầu.
- **Đầu ra khi dao nghiêng.** Bộ hậu xử lý Fanuc bật chế độ điểm tâm dao (tool centre point) (G43.4) khi đường chạy dao làm dao nghiêng. Luồng dữ liệu trung gian được quy định sao cho một bộ hậu xử lý giữ máy ở dạng gia công lăng trụ (không nghiêng) sẽ từ chối bản ghi có nghiêng thay vì diễn giải lại nó ([đặc tả luồng dữ liệu](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Xem [Các loại máy](@/guide/check-and-post/machines.md) và [Các nguyên công đa trục](@/guide/multi-axis/operations-multiaxis.md).
- **Tệp mô tả máy** khai báo các thông số (hành trình trục toạ độ, dải tốc độ trục chính, bộ thay dao, taro cứng, mã dung dịch trơn nguội), và chương trình được kiểm tra theo các thông số đã khai báo. Tệp mô tả máy không bảo đảm rằng máy thật là an toàn: hãy đối chiếu các con số của nó với tài liệu hướng dẫn của máy. Cách lập tài liệu cho một máy mới được trình bày trong [hướng dẫn đưa máy mới vào sử dụng](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Đầu ra của bộ hậu xử lý luôn chỉ là bản nháp đầu tiên. Trước khi chạy, hãy đọc từng dòng của chương trình đầu tiên và đối chiếu với tài liệu hướng dẫn của bộ điều khiển của bạn. Xem [Xuất chương trình (post)](@/guide/check-and-post/posting.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

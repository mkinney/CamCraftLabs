+++
title = "Cắt tia nước"
description = "Nguyên công Waterjet Profile: mạch cắt, hướng cắt, đường vào và ra dao, các cầu vật liệu giữ chi tiết, máy cắt tia nước và bộ hậu xử lý mà nó cần, cùng các lý do từ chối bạn dễ gặp nhất."
weight = 7
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham khảo cho **Biên dạng tia nước**, loại duy nhất trong nhóm **Waterjet** trên dải lệnh [nguyên công](@/guide/operations/_index.md). Về các thẻ và những gì một cú nhấp chuột chọn được, xem trang đó; về ý nghĩa chung của một lời từ chối, xem [Đọc một lời từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), lượng chạy dao bằng mm/min (in/min), thời gian bằng giây.

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

## Máy, dụng cụ cắt và bộ hậu xử lý

**Máy cắt tia nước.** Waterjet Profile cần một gá đặt có máy là máy cắt tia nước (xem [Máy](@/guide/check-and-post/machines.md)).

**Vòi phun.** Dao là một **Waterjet nozzle**, và đường kính của nó là chiều rộng mạch cắt. Loại dao khác sẽ bị từ chối ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (biên dạng cắt tia nước lắp vòi phun tia nước, không phải loại dao khác - đường kính của vòi là chiều rộng mạch cắt)).

**Bộ hậu xử lý cắt tia nước.** Bộ hậu xử lý ISO tổng quát cho cắt tia nước có hạt mài (`waterjet-iso.cps`) chỉ dùng cho máy cắt tia nước. Nó bật và tắt tia cho từng biên dạng, và có thể xuất cung tròn thành các đoạn thẳng cho bộ điều khiển không có G2/G3. Khi một bộ hậu xử lý không có các hàm móc cho tia gặp một phần cắt tia nước, cảnh báo của bộ hậu xử lý sẽ nêu tên nó ("... does not define onJetOn / onJetOff - use a waterjet post" (không định nghĩa onJetOn / onJetOff - hãy dùng bộ hậu xử lý cắt tia nước)).

## Biên dạng tia nước

{{ <icon name="op-waterjet-profile" /> }} ![Hình chiếu từ trên xuống của đường đi tia nước từ điểm Xuyên trong phần phế liệu, theo đường vào dao dạng cung tròn và vòng quanh biên dạng ngoài của tấm.](../../../operation-paths.svg#WaterjetProfile)

**Dùng cho:** cắt các chi tiết ra khỏi tấm phẳng: mỗi biên dạng một đường cắt xuyên, mạch cắt được dịch sang phía phế liệu, đường vào dao bắt đầu trong phần phế liệu, và các lỗ được cắt trước đường bao giải phóng chi tiết.

**Chọn:** các biên dạng kín và các đoạn hở cần cắt, trên thẻ Geometry. Nếu không chọn gì, nó cắt theo đường bóng chiếu xuyên suốt của mô hình.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Bề rộng mạch cắt | Nozzle: đường kính của vòi phun |
| Hình học | Bù dao | Trong máy tính (đường chạy dao đã dịch); hoặc Trong bộ điều khiển (G41/G42) |
| Hình học | Chiều cắt | Ngoài CW, lỗ CCW; hoặc Đảo chiều: ngoài CCW, lỗ CW |
| Hình học | Phía của đoạn hở | Trên đường tâm |
| Hình học | Xuất cung tròn thành đoạn thẳng | tắt (dung sai đoạn thẳng 0.01 khi bật) |
| Chiều cao | Chiều cao an toàn (tắt tia) / Đỉnh tấm / Đáy tấm | lấy từ gá đặt |
| Số lượt chạy dao | Giữ bằng cầu vật liệu | tắt |
| Lead in / Lead out (vào dao / ra dao) | Dạng đường vào/ra dao | Cung tròn |
| Lead in / Lead out (vào dao / ra dao) | Chiều dài vào dao / Chiều dài ra dao | 3 / 2 |
| Lượng chạy dao | Tốc độ tiến dao khi cắt | 100 |
| Lượng chạy dao | Thời gian Xuyên / Độ trễ hạt mài | 1 / 0 |

**Mạch cắt.** Đường chạy dao là tâm tia nước: mỗi chuyển động cắt cách chi tiết một nửa bề rộng mạch cắt về phía phế liệu. Chỉ thực hiện một lần cắt xuyên tại mặt trên của tấm; không chia bước theo chiều sâu.

**Cầu giữ.** **Hold with tabs** chừa lại các khe không cắt có bề rộng **Tab width** để giữ chi tiết trong tấm. **Automatic tabs** bố trí một số lượng cầu giữ định trước, hoặc một cầu giữ sau mỗi khoảng cách, đều nhau quanh mỗi biên dạng ngoài, tránh các góc nhọn. Khi dùng khoảng cách, không có đường cắt nào giữa hai cầu giữ dài hơn khoảng cách đó: nếu một cầu giữ phải dời khỏi góc, CamCraft thêm một cầu giữ nữa. Một vị trí cầu giữ giữ biên dạng gần tọa độ X, Y của nó nhất. Thiết lập ghi đè theo biên dạng cho biên dạng gần điểm của nó nhất các cầu giữ tự động riêng, hoặc không có cầu giữ nào. **Suppress an automatic tab** (tab Passes) bỏ cầu giữ tự động gần điểm bạn nhập nhất, trong phạm vi bằng bề rộng cầu giữ cộng bán kính mạch cắt; các cầu giữ khác giữ nguyên vị trí. Một điểm không chỉ đến cầu giữ tự động nào, hoặc hai điểm cùng chỉ đến một cầu giữ, sẽ bị từ chối và được nêu đích danh. MCP `edit_operation` đặt danh sách này bằng `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tab Passes) dời cầu giữ tự động đầu tiên của mỗi biên dạng đi một đoạn bằng giá trị này dọc theo đường cắt của nó, tính từ điểm giữa cạnh dài nhất; các cầu giữ còn lại đi theo, số lượng không đổi, và độ dịch được quấn vòng quanh biên dạng. 0 (mặc định) đặt các cầu giữ đúng vị trí như trước nay. MCP `edit_operation` đặt giá trị này bằng `{"tabs": {"start_offset": 10}}`.

**Vòng lặp góc và cắt quá.** Giống như trên [Cắt biên dạng plasma](@/guide/operations/operations-plasma.md), một góc ngoài làm đường cắt đổi hướng một góc bằng hoặc lớn hơn giá trị đã khai báo có thể được thêm một vòng lặp hình tam giác hoặc hình cung trong phần phế liệu, và **cắt quá** cắt tiếp mỗi biên dạng kín vượt qua điểm đầu của nó. Chúng được thiết lập qua MCP (`corner_loops` và `overcut`), bị từ chối khi dùng bù dao **In control**, và được kiểm tra so với chi tiết và các chi tiết lân cận có tính đến mạch cắt. Vòng lặp không đủ chỗ sẽ được thu ngắn, hoặc bị từ chối và được nêu đích danh.

**Đoạn vào dao và ra dao.** Điểm xuyên nằm trong phần phế liệu. Đoạn vào dao hoặc ra dao không đủ chỗ bên cạnh chi tiết sẽ được rút ngắn, và lỗ chật được xuyên tại tâm lỗ.

**Tốc độ tiến dao.** Hãy nhập chế độ cắt cho vật liệu và độ dày tấm theo bảng thông số của đầu phun. Tốc độ tiến dao và thời gian xuyên mặc định chỉ là giá trị khởi đầu an toàn.

**Các thông báo từ chối thường gặp:** "waterjet profile: no contour to cut" (không có biên dạng để cắt); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (cắt biên dạng bằng tia nước: mặt dưới của tấm nằm cao hơn mặt trên); "the kerf width must be a positive number (it is ...)" (bề rộng mạch cắt phải là số dương); "the cut feed must be a positive number (it is ...)" (tốc độ tiến dao khi cắt phải là số dương).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

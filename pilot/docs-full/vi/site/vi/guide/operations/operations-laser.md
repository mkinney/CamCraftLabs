+++
title = "Cắt laser"
description = "Nguyên công biên dạng Laser Profile: mạch cắt, chiều cắt, đường vào/ra dao, cầu vật liệu giữ chi tiết (tabs), công suất, máy cắt laser cần có và các lời từ chối bạn dễ gặp nhất."
weight = 8
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham chiếu cho **Biên dạng laser**, loại duy nhất trong nhóm **Laser** trên dải lệnh [nguyên công](@/guide/operations/_index.md). Về chính các thẻ và những gì một cú nhấp chọn được, xem trang đó; về ý nghĩa chung của một lời từ chối, xem [Đọc một lời từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), tốc độ tiến dao tính bằng mm/min (in/min), thời gian tính bằng giây, công suất tính theo phần trăm công suất tối đa của nguồn laser.

Màu xanh dương thể hiện hành trình của nguyên công; màu xám thể hiện phôi. Sơ đồ không phải là đường chạy dao NC được tạo ra và không theo tỷ lệ.

## Máy, dụng cụ cắt và bộ hậu xử lý

**Máy cắt laser.** Laser Profile cần một gá đặt có máy là máy cắt laser (loại máy `laser`, xem [Máy](@/guide/check-and-post/machines.md)).

**Đầu laser.** Dụng cụ cắt là **Laser head**, và đường kính của nó là bề rộng mạch cắt. Danh mục khởi đầu có `LZ-KERF-020` (mạch cắt 0.2 mm). Loại dụng cụ cắt khác bị từ chối ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (nguyên công biên dạng laser lắp đầu laser, không phải loại khác - đường kính của nó là bề rộng mạch cắt)).

**Bộ hậu xử lý Grbl 1.1 Laser.** Mẫu máy đi kèm `Grbl laser cutter (template)` (chế độ máy **Laser cutting**) chỉ định bộ hậu xử lý `Grbl 1.1 Laser`, và đó là bộ hậu xử lý duy nhất mà máy cắt laser nhận được. Với mỗi đường cắt, nó ghi một lệnh chạy dao nhanh đến điểm xuyên, một lần xuyên ở công suất không đổi (`M3` kèm `G4` có thời gian dừng bằng thời gian xuyên, không có khi thời gian xuyên là 0), sau đó cắt ở công suất động (`M4`), và `M5` trước lần chạy dao nhanh tiếp theo. Từ S là công suất: công suất tối đa là S1000 trừ khi bạn đổi tùy chọn `maxPower` của bộ hậu xử lý. Phần đầu chương trình yêu cầu bạn đặt `$32=1` (chế độ laser) và đặt `$30` bằng giá trị đó trên bộ điều khiển trước khi chạy.

Bộ hậu xử lý từ chối, kèm thông báo nêu đích danh: đoạn chương trình không có công suất laser (đường chạy dao phay, plasma hoặc tia nước), máy không phải máy cắt laser, tốc độ trục chính, dung dịch trơn nguội, bù dao **In control** (G41/G42), đường cắt có thay đổi Z, chu trình đóng gói và đường cắt nằm ngoài hành trình đã khai báo. Bộ hậu xử lý khác dùng trên máy cắt laser bị từ chối kèm thông báo nêu đích danh. Mô phỏng phôi không đánh giá phần vật liệu do laser lấy đi.

## Biên dạng laser

{{ <icon name="op-laser-profile" /> }} ![Hình chiếu từ trên của chùm tia cắt lỗ trước từ một điểm xuyên bên trong lỗ, sau đó cắt đường bao của tấm từ một điểm xuyên trong phần phế liệu.](../../../operation-paths.svg#LaserProfile)

**Dùng để:** cắt các chi tiết ra khỏi tấm phẳng bằng chùm laser: mỗi biên dạng một đường cắt xuyên, với mạch cắt được dịch về phía phế liệu, các đường vào/ra dao bắt đầu trong phần phế liệu, và các lỗ được cắt trước đường bao làm rời chi tiết. Việc cắt tuân theo cùng quy tắc như [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Đối tượng chọn:** các biên dạng kín và các đoạn hở cần cắt, trên thẻ Geometry. Nếu không chọn gì, nó cắt theo hình bóng xuyên suốt của mô hình. Cả một biên dạng DXF đã được đặt cũng dùng làm nguồn được: mọi chuỗi của phác thảo được đọc theo vị trí đặt của nó, mạch cắt nằm ở phía phế liệu (bên ngoài đường bao, bên trong lỗ), và các lỗ được cắt trước. Vòng không hợp lệ bị từ chối kèm thông báo nêu đích danh. Các chuỗi được chọn riêng của một biên dạng DXF hiện vẫn bị từ chối kèm thông báo nêu đích danh.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Bề rộng mạch cắt | Đầu laser: đường kính của đầu laser |
| Hình học | Bù dao | Trong máy tính (đường chạy dao đã dịch); hoặc Trong bộ điều khiển (G41/G42) |
| Hình học | Chiều cắt | Ngoài CW, lỗ CCW; hoặc Đảo chiều: ngoài CCW, lỗ CW |
| Hình học | Phía của đoạn hở | Trên đường tâm |
| Hình học | Xuất cung tròn thành đoạn thẳng | tắt (dung sai đoạn thẳng 0.01 khi bật) |
| Chiều cao | Chiều cao an toàn (tắt tia) / Mặt trên tấm / Mặt dưới tấm | lấy từ gá đặt |
| Số lượt chạy dao | Giữ bằng cầu vật liệu | tắt |
| Lead in / Lead out (vào dao / ra dao) | Dạng đường vào/ra dao | Cung tròn |
| Lead in / Lead out (vào dao / ra dao) | Chiều dài vào dao / Chiều dài ra dao | 2 / 1 |
| Lượng chạy dao | Tốc độ tiến dao khi cắt | 600 |
| Lượng chạy dao | Công suất | 50 % |
| Lượng chạy dao | Thời gian xuyên | 0.5 |

**Mạch cắt.** Đường chạy dao là tâm chùm tia: mỗi chuyển động cắt cách chi tiết một nửa bề rộng mạch cắt về phía phế liệu. Chỉ thực hiện một đường cắt xuyên tại mặt trên tấm; không có các bước chiều sâu.

**Cầu giữ.** **Hold with tabs** chừa lại các khe không cắt có bề rộng **Tab width** để giữ chi tiết trong tấm. **Automatic tabs** bố trí một số lượng cầu giữ định trước, hoặc một cầu giữ sau mỗi khoảng cách, đều nhau quanh mỗi biên dạng ngoài, tránh các góc nhọn. Khi dùng khoảng cách, không có đường cắt nào giữa hai cầu giữ dài hơn khoảng cách đó: nếu một cầu giữ phải dời khỏi góc, CamCraft thêm một cầu giữ nữa. Một vị trí cầu giữ giữ biên dạng gần tọa độ X, Y của nó nhất. Thiết lập ghi đè theo biên dạng cho biên dạng gần điểm của nó nhất các cầu giữ tự động riêng, hoặc không có cầu giữ nào. **Suppress an automatic tab** (tab Passes) bỏ cầu giữ tự động gần điểm bạn nhập nhất, trong phạm vi bằng bề rộng cầu giữ cộng bán kính mạch cắt; các cầu giữ khác giữ nguyên vị trí. Một điểm không chỉ đến cầu giữ tự động nào, hoặc hai điểm cùng chỉ đến một cầu giữ, sẽ bị từ chối và được nêu đích danh. MCP `edit_operation` đặt danh sách này bằng `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (tab Passes) dời cầu giữ tự động đầu tiên của mỗi biên dạng đi một đoạn bằng giá trị này dọc theo đường cắt của nó, tính từ điểm giữa cạnh dài nhất; các cầu giữ còn lại đi theo, số lượng không đổi, và độ dịch được quấn vòng quanh biên dạng. 0 (mặc định) đặt các cầu giữ đúng vị trí như trước nay. MCP `edit_operation` đặt giá trị này bằng `{"tabs": {"start_offset": 10}}`.

**Vòng lặp góc và cắt quá.** Giống như trên [Cắt biên dạng plasma](@/guide/operations/operations-plasma.md), một góc ngoài làm đường cắt đổi hướng một góc bằng hoặc lớn hơn giá trị đã khai báo có thể được thêm một vòng lặp hình tam giác hoặc hình cung trong phần phế liệu, và **cắt quá** cắt tiếp mỗi biên dạng kín vượt qua điểm đầu của nó. Chúng được thiết lập qua MCP (`corner_loops` và `overcut`), bị từ chối khi dùng bù dao **In control**, và được kiểm tra so với chi tiết và các chi tiết lân cận có tính đến mạch cắt. Vòng lặp không đủ chỗ sẽ được thu ngắn, hoặc bị từ chối và được nêu đích danh.

**Công suất.** Công suất là phần trăm so với mức tối đa của nguồn: lớn hơn 0 và không quá 100. Trang sẽ nêu rõ giá trị công suất nằm ngoài khoảng đó, và lệnh sẽ từ chối nó.

**Tốc độ tiến dao.** Hãy khai báo công suất và tốc độ tiến dao cho vật liệu và độ dày tấm theo dữ liệu cắt của nguồn. Các giá trị mặc định chỉ là điểm khởi đầu.

**Các thông báo từ chối thường gặp:** "laser profile: no contour to cut" (cắt biên dạng laser: không có biên dạng để cắt); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (công suất nằm ngoài khoảng cho phép so với mức tối đa của nguồn); "laser profile: the kerf width must be a positive number (it is ...)" (bề rộng mạch cắt phải là số dương); "laser profile: the sheet's bottom (...) stands above its top (...)" (mặt dưới của tấm nằm cao hơn mặt trên).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

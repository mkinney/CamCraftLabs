+++
title = "Cắt plasma"
description = "Nguyên công cắt biên dạng Plasma Profile: mạch cắt, hướng cắt, đoạn dẫn dao, lỗ nhỏ, bàn plasma và bộ hậu xử lý cần có, cùng các thông báo từ chối bạn dễ gặp nhất."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham khảo cho **Plasma Profile** và **Center Punch** trong nhóm **Plasma** trên thanh ribbon [các nguyên công](@/guide/operations/_index.md). Về bản thân các tab và đối tượng được chọn khi nhấp chuột, hãy xem trang đó; về ý nghĩa của thông báo từ chối nói chung, hãy xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), tốc độ tiến dao tính bằng mm/min (in/min).

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

## Máy, dụng cụ cắt và bộ hậu xử lý

**Bàn plasma.** Nguyên công cắt biên dạng Plasma Profile cần một gá đặt có máy là bàn plasma, chẳng hạn **Tormach 1300PL** có sẵn; máy phay, máy tiện hoặc máy tiện phay (có đầu dao động lực) bị từ chối ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first" (nguyên công này là cắt plasma, hãy lắp bàn plasma trước)). Ngược lại, bàn plasma không nhận loại nguyên công nào khác ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)" (máy của gá đặt là bàn plasma, chỉ cắt các nguyên công plasma)).

**Mỏ cắt.** Dao là một mỏ cắt plasma, và đường kính của nó là bề rộng mạch cắt. Mọi loại khác đều bị từ chối ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width" (cắt biên dạng plasma phải lắp mỏ cắt plasma; đường kính của nó là bề rộng mạch cắt)); mỏ cắt không khai báo số vòng/phút ("a plasma torch turns no spindle - its rpm must be 0 ..." (mỏ cắt plasma không quay trục chính)).

**Bộ hậu xử lý plasma.** Bộ hậu xử lý **Tormach PathPilot Plasma** phục vụ các bàn plasma, và chỉ các bàn plasma. Phần kiểm tra máy đối chiếu hành trình X/Y và tốc độ tiến dao với bàn, và từ chối lệnh trục chính, chuyển động nghiêng hoặc xoay, hoặc số dao nhiều hơn mức bàn mang được. Z là cơ cấu nâng mỏ cắt: bộ điều khiển của máy CNC đặt chiều cao xuyên và chiều cao cắt, nên chiều sâu cắt và hành trình Z không được kiểm tra, và mô phỏng phôi 3D không chạy cho mỏ cắt. Thay vào đó, đường cắt xuyên suốt được kiểm tra theo các quy tắc plasma tại bước kiểm soát của bộ hậu xử lý (bên dưới).

## Cắt biên dạng plasma (Plasma Profile)

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Hình chiếu từ trên của hành trình mỏ cắt từ điểm xuyên, dọc theo đoạn dẫn dao và biên dạng ngoài của tấm.](../../../operation-paths.svg#PlasmaProfile)

Nguyên công cắt biên dạng Plasma Profile nhận một điểm bắt đầu và một điểm ra dao. Điểm xuyên nằm ở đầu đoạn vào dao kết thúc tại điểm bắt đầu. Đoạn ra dao và việc tắt mỏ cắt nằm ở điểm ra dao. Lựa chọn mà một quy tắc plasma không thể đáp ứng sẽ bị từ chối và được nêu đích danh.

<a id="stored-torch-recipes"></a>

### Công thức mỏ cắt đã lưu

Một mỏ cắt plasma có thể lưu các công thức dữ liệu cắt theo vật liệu và độ dày tấm chính xác. Mỗi công thức khai báo tốc độ tiến dao khi cắt và mạch cắt của nó. Công thức cũng có thể chứa chiều cao cắt, chiều cao xuyên và chiều cao chuyển tiếp, độ trễ xuyên, tỷ lệ phần trăm và thời gian dừng khi nhảy qua vũng kim loại nóng chảy (puddle jump), cường độ dòng điện, điện áp hồ quang, khả năng xuyên và cờ bắt đầu từ mép. Giá trị tùy chọn để trống nghĩa là dùng bảng riêng của bộ điều khiển; không có giá trị nào trong biểu đồ cắt được cung cấp sẵn hoặc suy ra.

Công thức được đưa vào qua dự án, thư viện dao hoặc định nghĩa dao qua MCP. Trình chỉnh sửa dao giữ nguyên các công thức nhưng chưa có trình chỉnh sửa công thức. **Công thức đã lưu chưa đặt tham số nguyên công, đường chạy dao hay mã xuất ra.** Hãy tiếp tục thiết lập rõ ràng nguyên công hoặc bảng của bộ điều khiển.

Công thức không hợp lệ sẽ bị từ chối, thông báo nêu tên dao. Độ dày, mạch cắt và tốc độ tiến dao phải là số dương. Các mục trùng cả vật liệu lẫn độ dày bị từ chối. Tấm dày hơn khả năng xuyên đã khai báo bắt buộc phải bắt đầu từ mép. Chỉ riêng vật liệu không bao giờ chọn được công thức theo độ dày, và không dùng độ dày gần nhất.

### Thiết lập nguyên công

**Dùng để:** cắt các chi tiết ra khỏi tấm phẳng: mỗi biên dạng một đường cắt xuyên suốt, với mạch cắt được dịch về phía phế liệu, đoạn dẫn dao dạng cung, cắt các lỗ trước đường bao làm rời chi tiết, và với lỗ nhỏ thì cắt chậm hơn, xuyên tại tâm.

**Lựa chọn:** các biên dạng kín và chuỗi hở cần cắt, trên tab Geometry. Nếu không chọn gì, nguyên công sẽ cắt theo hình bóng xuyên suốt của mô hình. Biên dạng kín được cắt với mạch cắt nằm ở phía phế liệu; chuỗi hở được cắt trên đường tâm của nó, không có phía mạch cắt và không có đoạn dẫn dao.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Bề rộng mạch cắt | Mỏ cắt: đường kính của mỏ cắt |
| Hình học | Bù dao | Trong máy tính (đường chạy dao đã dịch); hoặc Trong bộ điều khiển (G41/G42) |
| Hình học | Chiều cắt | Ngoài CW, lỗ CCW; hoặc Đảo chiều: ngoài CCW, lỗ CW |
| Chiều cao | Khoảng hở an toàn (mỏ cắt tắt) | 25 phía trên mặt trên của phôi |
| Chiều cao | Mặt trên của tấm / Mặt dưới của tấm | đỉnh mô hình / đáy mô hình |
| Chiều cao | Chiều cao xuyên / Chiều cao cắt | Bộ điều khiển (để trống) |
| Số lượt chạy dao | Lỗ nhỏ dưới mức | 32 |
| Số lượt chạy dao | Tốc độ tiến dao cho lỗ nhỏ | 65 % |
| Số lượt chạy dao | Cắt lấn qua điểm đầu (Overburn) | 0 |
| Số lượt chạy dao | Giữ bằng cầu vật liệu | tắt |
| Lead in / Lead out (vào dao / ra dao) | Chiều dài vào dao / Chiều dài ra dao | 5 / 3 |
| Lượng chạy dao | Tốc độ tiến dao khi cắt / Độ trễ xuyên | AutoFS (để trống: bảng vật liệu của bộ điều khiển) |

**Mạch cắt.** Đường chạy dao là tâm mỏ cắt: mọi chuyển động khi mỏ cắt đang bật đều cách chi tiết một nửa mạch cắt về phía phế liệu. **In control** xuất đường bao của chi tiết kèm G41/G42 và để bộ điều khiển của máy CNC tự bù lệch; chế độ này cần các đoạn dẫn dao thẳng dài ít nhất bằng bán kính mạch cắt.

**Hướng cắt.** Mặc định, các biên dạng ngoài chạy theo chiều kim đồng hồ và các lỗ chạy ngược chiều kim đồng hồ, để cạnh vuông do hồ quang tạo ra nằm trên chi tiết và cạnh vát nằm trên phần phế liệu. **Reversed** đổi ngược cả hai, và đường chạy dao có ghi rõ điều đó.

**Đoạn dẫn dao.** Là các cung ở phía phế liệu. Đoạn dẫn dao không đủ chỗ bên cạnh chi tiết sẽ được thu ngắn, và đường chạy dao nêu rõ điều đó ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (đoạn vào dao bị thu ngắn vì chiều dài đã khai báo không đủ chỗ bên cạnh chi tiết)). Khoảng trống được kiểm tra dọc toàn bộ đoạn dẫn dao, theo từng dây cung, nên một chi tiết lân cận mỏng nằm giữa hai điểm của đoạn dẫn dao không bao giờ bị cắt ngang qua: đoạn dẫn dao được thu ngắn, hoặc bị từ chối và được nêu đích danh khi không có chiều dài nào đặt vừa. Cùng phép kiểm tra này áp dụng cho đoạn dẫn dao của tia nước và laser, đoạn vào dao của lỗ nhỏ và đường xuyên.

**Lỗ nhỏ.** Lỗ có bề ngang nhỏ hơn **Small hole below**, hoặc nhỏ hơn 1.5x độ dày tấm, được dẫn dao vào từ gần tâm lỗ, không có đoạn ra dao (thay vào đó, **Overburn** chạy vượt qua điểm đầu) và được cắt ở mức **Small hole feed** của tốc độ tiến dao khi cắt.

**Cầu giữ.** **Hold with tabs** chừa lại các khe không cắt có bề rộng **Tab width** để giữ chi tiết trong tấm, sao cho chi tiết không thể bật nghiêng lên chạm vào mỏ cắt. **Automatic tabs** bố trí một số lượng cầu giữ định trước, hoặc một cầu giữ sau mỗi khoảng cách, đều nhau quanh mỗi biên dạng ngoài, tránh các góc nhọn. Khi dùng khoảng cách, không có đường cắt nào giữa hai cầu giữ dài hơn khoảng cách đó: nếu một cầu giữ phải dời khỏi góc, CamCraft thêm một cầu giữ nữa. Một vị trí cầu giữ giữ biên dạng gần tọa độ X, Y của nó nhất. Thiết lập ghi đè theo biên dạng cho biên dạng gần điểm của nó nhất các cầu giữ tự động riêng, hoặc không có cầu giữ nào. Biên dạng có cầu giữ được cắt thành từng đoạn: mỏ cắt tắt tại mỗi cầu giữ và được mồi lại sau cầu giữ, với đoạn dẫn dao thẳng. Cầu giữ trên lỗ nhỏ, hoặc trên biên dạng có điểm bắt đầu hay điểm ra dao, sẽ bị từ chối và được nêu đích danh. Mỗi đoạn cắt lấy chiều dài đoạn dẫn dao của biên dạng chứa nó, kể cả giá trị ghi đè đoạn dẫn dao; kiểu dẫn dao nào sẽ chạy đè lên cầu giữ thì được đặt vuông góc với đường cắt. Khi bắt đầu từ mép, mỗi đoạn cắt tự bắt đầu từ bên ngoài mép tấm, và đoạn cắt nào không có đường chạy dao thẳng từ mép tấm tới được sẽ bị từ chối và được nêu đích danh.

**Bỏ một cầu giữ tự động.** Các hàng về cầu vật liệu giữ chi tiết trên thẻ Passes hiển thị **Suppress an automatic tab** khi một biên dạng có cầu giữ tự động. Hãy nhập cho nó một điểm: cầu giữ tự động có điểm giữa khe hở nằm gần điểm đó nhất, trong phạm vi bằng chiều rộng cầu giữ cộng bán kính mạch cắt, sẽ bị bỏ đi, còn các cầu giữ khác giữ nguyên vị trí. **Remove suppressed tab** xóa điểm đó đi. Một điểm không chỉ đến cầu giữ tự động nào, hai điểm cùng chỉ đến một cầu giữ, một điểm không phải giá trị hữu hạn và một lệnh bỏ cầu giữ trên nguyên công không có cầu giữ tự động đều bị từ chối, thông báo nêu đích danh mục bị từ chối. MCP `edit_operation` đặt danh sách bằng `{"tabs": {"suppress": [[x, y]]}}` và xóa danh sách bằng một danh sách rỗng.

**Dịch chuyển các cầu giữ tự động.** **Automatic tabs start offset** (thẻ Passes, hiển thị khi một biên dạng có cầu giữ tự động) dời cầu giữ tự động đầu tiên của mỗi biên dạng đi một khoảng bằng giá trị này dọc theo đường cắt của nó, ngược chiều kim đồng hồ, tính từ điểm giữa cạnh dài nhất của biên dạng. Các cầu giữ khác đi theo với cùng khoảng cách giữa các cầu, và số lượng không thay đổi. Độ dời này quay vòng quanh biên dạng, và mỗi cầu giữ vẫn tự dời khỏi góc nhọn hoặc cầu giữ đặt thủ công như trước. 0 (mặc định) đặt các cầu giữ đúng vị trí như trước nay. Giá trị không phải là số, giá trị âm, giá trị lớn hơn 100000 mm, và độ dời khi không có cầu giữ tự động đều bị từ chối, thông báo nêu đích danh mục bị từ chối. MCP `edit_operation` đặt giá trị này bằng `{"tabs": {"start_offset": 10}}`.

**Vòng lượn ở góc và cắt quá.** Mỗi góc ngoài làm đường cắt đổi hướng một góc bằng hoặc lớn hơn góc đã khai báo có thể được thêm một vòng lượn trong phần phế liệu, dạng tam giác hoặc dạng cung tròn: đường cắt chạy thẳng quá góc, quay đầu trong phần phế liệu rồi trở lại cạnh tiếp theo, để mỏ cắt không chạy chậm lại và không có thời gian dừng trên chi tiết tại góc. **Cắt quá** cắt mỗi biên dạng kín vượt qua điểm bắt đầu của nó; đoạn ra dao đi ra từ cuối đoạn cắt quá. Cả hai được đặt qua MCP (`corner_loops` với `min_angle`, `size` và `shape`, và `overcut` tính bằng mm); thẻ Passes không hiển thị chúng. Mỗi vòng lượn được kiểm tra với chi tiết và các chi tiết lân cận đã nới rộng thêm bằng bán kính mạch cắt. Vòng lượn không đủ chỗ sẽ được thu ngắn (tổng cộng bốn lần thử, thử kích thước đã khai báo trước tiên), và ghi chú đường chạy dao sẽ cho biết điều đó; nếu không lần thử nào đặt vừa, nguyên công bị từ chối, thông báo nêu tên nguyên công. Ghi chú đường chạy dao cho biết tầm vươn lớn nhất của các vòng lượn đã đặt: hãy đối chiếu nó với mép tấm và các gá kẹp. Cả hai đều bị từ chối khi dùng bù dao **In control**. Biên dạng có cầu giữ không nhận vòng lượn và không cắt quá, và lỗ nhỏ không nhận vòng lượn (lỗ nhỏ vẫn giữ **Overburn**). Điểm ra dao plasma phải nằm tại hoặc sau đoạn cắt quá.

**Quy tắc đường chạy dao và điểm tác động.** Các hàng trên thẻ Passes và thẻ Lead in / Lead out (vào dao / ra dao) hiển thị và cho sửa các quy tắc làm thay đổi tốc độ tiến dao dọc đường cắt. Mỗi quy tắc là một hàng công tắc; các hàng của nó chỉ hiển thị khi quy tắc đang bật, và hệ số tốc độ tiến dao hiển thị dưới dạng phần trăm của tốc độ tiến dao cắt.

- **Lock THC on small holes** khóa giữ bộ điều khiển chiều cao mỏ cắt trên các lỗ nhỏ.
- **Corner rule:** góc nhỏ hơn **Corner under angle** được cắt với **Corner feed**, từ khoảng **Corner before** trước góc đến khoảng **Corner after** sau góc, có thể kèm **Corner THC lock**. **Corner dwell** (mặc định tắt) dừng mỏ cắt đang cháy tại mỗi góc như vậy trong thời gian dừng **Corner dwell time**, từ 0.001 đến 60 s. Bộ hậu xử lý plasma Tormach PathPilot ghi `G4 P<seconds>` tại đó; bộ hậu xử lý không ghi được lệnh thời gian dừng sẽ từ chối, thông báo nêu tên mục này. Không kết hợp được thời gian dừng ở góc với vòng lượn ở góc.
- **Cut end rule:** đoạn **Cut end distance** cuối cùng của một đường cắt chạy với **Cut end feed**, có thể kèm khóa.
- **Lead-in rule** (thẻ Lead in / Lead out): đoạn vào dao chạy với **Lead-in feed**, có thể kèm khóa.
- **Action points:** **Add action point** tạo một điểm (X, Y), một chiều dài, một hệ số tốc độ tiến dao, một khóa THC và một tên tín hiệu tùy chọn (A-Z, 0-9, `_`). Điểm này tác động lên đoạn đường cắt gần vị trí của nó nhất, trên chiều dài của nó. Tối đa 256 điểm được lưu; **Remove action point** xóa một điểm.

Các quy tắc này cần bù mạch cắt do máy tính thực hiện, không phải G41/G42. Nút Apply ghi nhận chúng thành một lần chỉnh sửa có thể hoàn tác.

**Chiều cao và tốc độ tiến dao.** Một lần cắt xuyên suốt tại mặt trên của tấm; không có các bước chiều sâu. Chiều cao, tốc độ tiến dao và thời gian trễ xuyên để trống được giao cho bộ điều khiển (AutoFS); giá trị đã khai báo phải là số dương ("a stated feed must be positive - leave it blank for the controller's").

**Các luật plasma.** Khi tạo đường chạy dao, mọi chuyển động có mỏ đang cháy mà mạch cắt sẽ lấn vào chi tiết đều bị từ chối, cũng như mọi cạnh mà mạch cắt không bao giờ với tới được. Tại cổng hậu xử lý, lỗi thứ tự cắt và cắt chéo đường đã cắt bị từ chối; mạch cắt đi gần nhau và chi tiết bị lật nghiêng thì chỉ cảnh báo, được nêu tên trên dòng thông báo:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused";
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf";
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed";
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut";
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf".

Hai cảnh báo này không chặn việc hậu xử lý. Verify (kiểm tra kết quả cắt) liệt kê mỗi cảnh báo thành một phát hiện thuộc loại `plasma_kerf_crossing` hoặc `plasma_tip_up`, với `blocks_post: false`. Nội dung tương tự cũng có trong các cảnh báo của nguyên công. Hãy đọc chúng trước khi hậu xử lý: kết quả kiểm tra sạch lỗi không có nghĩa là không có cảnh báo plasma.

**Các trường hợp từ chối thường gặp:** "plasma profile: no contour to cut"; "picked contour ... crosses itself - a cut path cannot cross its own kerf"; "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around"; "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm"; "the clearance plane (...) must stand above the cut plane (...)"; "plasma profile: the plate's bottom (...) stands above its top (...)".

## Center Punch

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Hình chiếu từ trên của đầu cắt tại tâm mỗi đường tròn nhỏ, với một dấu ở mỗi tâm và không có dấu trong đường tròn lớn.](../../../operation-paths.svg#CenterPunch)

Center Punch chấm dấu tâm của mỗi lỗ quá nhỏ để xuyên được gọn. Mũi khoan sẽ khoan theo dấu sau đó. Nguyên công này không cắt gì cả.

- **Geometry.** Chọn các đường tròn, hoặc dùng mô hình: mỗi đường tròn kín trong đường bao của mô hình là một ứng viên. **Minimum diameter** và **Maximum diameter** tạo thành một dải. Đường tròn có đường kính nằm trong dải nhận một dấu tại tâm. Các đường tròn khác và các biên dạng khác không được chấm dấu. Nếu không có đường tròn nào nằm trong dải, nguyên công bị từ chối, thông báo nêu tên nguyên công.
- **Dwell.** Thời gian dừng cho mỗi dấu, từ 0.001 s đến 60 s.
- **Mark with.** **Torch** đánh lửa mỏ cắt trong suốt thời gian dừng: bộ hậu xử lý ghi `M200`, `M209 P<dwell>`, `G15`, `G16` và `M205`, không có chuyển động cắt. **Marking head** dùng đầu thứ hai của máy. Tệp mô tả máy khai báo đầu này (xem [Máy](../../check-and-post/machines/)). Bộ hậu xử lý đưa mỏ cắt đến vị trí dấu trừ đi độ lệch của đầu này, rồi ghi mã bật của đầu, `G4 P<dwell>` và mã tắt của nó. Mỏ cắt không đánh lửa.

Đặt Center Punch trước các đường cắt trong cùng gá đặt của nó. Chương trình được hậu xử lý theo thứ tự của cây. Center Punch nằm sau Plasma Profile bị từ chối tại cổng hậu xử lý, thông báo nêu tên nó: đường cắt đã làm chi tiết rời ra, nên chấm dấu sau đó là không an toàn.

Phần kiểm tra máy đánh giá vị trí mỏ cắt đi đến cho mỗi dấu, có tính đến độ lệch của đầu. Dấu nào đưa mỏ cắt ra ngoài đường chạy của trục X hoặc Y bị từ chối, thông báo nêu đích danh dấu đó. Đầu chấm dấu mà tệp mô tả máy không khai báo cũng bị từ chối, thông báo nêu tên đầu đó.

Các gá đặt cắt tia nước và cắt laser chưa có nguyên công này.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

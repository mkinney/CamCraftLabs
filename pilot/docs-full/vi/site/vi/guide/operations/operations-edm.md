+++
title = "EDM cắt dây và EDM xung định hình"
description = "Các nguyên công Wire Contour, Sinker Burn và Sinker Side Burn: máy EDM và các bộ thông số mà chúng cần, các thiết lập và giá trị mặc định, cùng những thông báo từ chối bạn dễ gặp nhất."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham chiếu cho các loại EDM trên dải lệnh [nguyên công](@/guide/operations/_index.md): **Wire Contour**, loại duy nhất trong nhóm **Wire EDM**, cùng với **Sinker Burn** và **Sinker Side Burn** (có nhãn **Side Burn**), hai loại trong nhóm **Sinker EDM**. Về bản thân các tab và những gì một cú nhấp chọn được, xem trang đó; về ý nghĩa chung của một thông báo từ chối, xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu hệ inch); tốc độ tiến dao tính bằng mm/min. Các loại cắt dây được trình bày trước; các loại xung định hình được trình bày tiếp từ [EDM xung định hình](#sinker-edm).

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Cắt dây EDM: máy, dây và bộ hậu xử lý

**Máy cắt dây EDM.** Wire Contour cần một gá đặt có tệp mô tả máy khai báo loại `wire_edm`. Thư viện có sẵn **Sodick ALC400G**; hành trình và giới hạn côn của máy này được nêu rõ. Thư viện cũng kèm một bộ khởi đầu làm ví dụ: ba bộ thông số, độ cao dẫn hướng và luồn dây tự động (xem **Bộ thông số** bên dưới). Các ví dụ này cho phép tạo và xuất mã một nguyên công Wire Contour đầu tiên. Chúng không phải là số liệu của Sodick: hãy thay chúng trước khi cắt. Đối với máy khác, hãy cung cấp một tệp có dữ liệu riêng của máy đó (các khóa được liệt kê trong [Các loại máy](@/guide/check-and-post/machines.md)). Nhóm **Wire EDM** trên dải lệnh chỉ hiển thị khi một máy như vậy được lắp. Trên bất kỳ máy nào khác, nguyên công bị từ chối ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (đây là công việc cắt dây EDM; hãy lắp máy cắt dây EDM trước)), và ngược lại máy cắt dây EDM không nhận loại nào khác ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (máy cắt dây EDM chỉ cắt các nguyên công cắt dây EDM)).

**Không dùng dao trong thư viện.** Dây không phải là dao trong thư viện dao: đường kính dây và khe hở phóng điện lấy từ **bộ thông số** EDM của máy, là nguồn duy nhất cho cả hai. Nguyên công có chỉ định dao sẽ bị từ chối ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (nguyên công này không lắp dao từ thư viện - dây thuộc bộ thông số EDM của máy; hãy để trống ô dao)).

**Bộ thông số.** Tệp mô tả máy liệt kê các bộ thông số trong `edm.conditions`, mỗi bộ có một `id` và, đối với đường cắt dây, một `gap` (mỗi bên) và một `wire_diameter`, lấy từ sổ tay của máy bạn. CamCraft chỉ đọc hai con số đó; công suất và việc xối rửa vẫn do bộ điều khiển của máy CNC đảm nhận, bộ điều khiển chọn chúng theo id của bộ thông số.

Tệp **Sodick ALC400G** kèm ba bộ thông số ví dụ cho dây 0.25 mm: `C110` (gia công thô, khe hở 0.04 mm), `C120` (cắt tinh, khe hở 0.02 mm) và `C130` (tinh hoàn thiện, khe hở 0.01 mm). Mỗi bộ có ghi chú "EXAMPLE - not a Sodick figure" (ví dụ - không phải số liệu của Sodick). Tệp cũng nêu các độ cao dẫn hướng ví dụ (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) và `edm.awt: true`, nên bộ hậu xử lý Sodick ghi T91 / T90. Để thay thế các ví dụ:

1. Sao chép `sodick-alc400g.mch` và đặt cho bản sao tên kiểu máy của riêng bạn.
2. Trong `edm.conditions`, viết một hàng cho mỗi bộ thông số trong bảng của bộ điều khiển của bạn: số C của nó làm `id`, khe hở phóng điện mỗi bên làm `gap`, và dây của nó làm `wire_diameter`.
3. Xóa các hàng ví dụ không có trong bảng của bạn.
4. Đặt `edm.lower_guide_z` và `edm.upper_guide_z` theo độ cao dẫn hướng của bạn. Đặt `edm.awt` thành `false` nếu máy của bạn không có bộ luồn dây tự động.
5. Gắn bản sao vào gá đặt. Nguyên công chỉ định một id ví dụ đã bị xóa sẽ bị từ chối, thông báo nêu đích danh id đó.

**Xuất mã và kiểm tra.** Các bộ hậu xử lý tích hợp sẵn **Generic ISO Wire EDM** và **Sodick Wire EDM (Mark 21)** dùng cho máy cắt dây EDM. Bộ hậu xử lý `.cps` của người dùng có thể khai báo `wireEdm = true`; manifest của nó và khả năng hỗ trợ của máy được kiểm tra trước khi xuất mã. Xem [Xuất mã](@/guide/check-and-post/posting.md). Mã EDM và bộ thông số cắt của máy phải lấy từ tài liệu hướng dẫn của bộ điều khiển thực tế. Chương trình kiểm tra mạch cắt của dây, biên dạng, điểm luồn dây, phương án giải phóng chi tiết và các giới hạn máy đã khai báo. Simulate không loại bỏ phôi đối với gia công cắt dây: việc đánh giá do các phép kiểm tra dây thực hiện.

Bộ hậu xử lý Sodick chỉ hỗ trợ cắt 2 trục thẳng đứng. Nó từ chối cắt côn, biên dạng 4 trục, các chuyển động dùng từ lệnh góc không được hỗ trợ và bù dịch G41/G42 theo thanh ghi H ở phía bộ điều khiển, đồng thời nêu tên nguyên công. CamCraft kiểm tra đường chạy dao tâm dây do chính nó tạo ra, không kiểm tra lượng bù được chọn riêng tại bộ điều khiển. Không hỗ trợ bù dịch cho các lượt cắt tinh trên cùng một đường chạy dao. Khi máy cắt dây khai báo **Tank** (ngập hoặc không ngập) và **Flushing** (cao hoặc thấp) trong trình chỉnh sửa máy, bộ hậu xử lý Sodick ghi T94 / T89 và T84 / T85 sau mỗi lần luồn dây, trước từ lệnh bộ thông số cắt; nếu không khai báo, chúng không được lập trình và được đặt tại bộ điều khiển. Các từ lệnh bơm đầy bể, xả bể, bơm sục rửa và chạy dây không bao giờ được ghi. Kết quả xuất cho Sodick vẫn chưa được kiểm chứng trên bộ điều khiển thực.

<a id="wire-contour"></a>

## Biên dạng cắt dây

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Hình chiếu từ trên của hành trình dây từ lỗ mồi đi quanh biên dạng cối.](../../../operation-paths.svg#WireContour)

**Công dụng:** cắt một biên dạng xuyên qua phôi bằng dây thẳng đứng hoặc nghiêng côn. **Cối** giữ lại phần lỗ mở (dây chạy bên trong biên dạng và phần lõi rơi ra); **chày** giữ lại chi tiết (dây chạy bên ngoài biên dạng). Đường cắt bắt đầu tại lỗ mồi, đi thẳng vào đường chạy dao, đi một vòng quanh biên dạng ngược chiều kim đồng hồ rồi đi ra theo đúng đường đã vào.

**Đối tượng chọn:** một biên dạng kín cần cắt, trên thẻ Geometry. Nếu không chọn, nó cắt theo hình bóng xuyên suốt của mô hình, khi đó hình bóng này phải là một đường bao duy nhất. Cắt đứt kiểu hở dùng một đoạn hở chạm tới cạnh phôi ở cả hai đầu và phía **Left** hoặc **Right**. **Run-out clearance** quy định điểm luồn dây và điểm chạy thoát nằm cách ra ngoài phôi bao xa.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Side | Die - dây chạy bên trong biên dạng; hoặc Punch - dây chạy bên ngoài biên dạng |
| Hình học | Khai báo lỗ mồi | tắt |
| Hình học | X lỗ mồi / Y lỗ mồi | 0 / 0 khi đánh dấu chọn lần đầu |
| Hình học | Góc trong sắc theo bán kính dây | tắt theo mặc định |
| Hình học | Góc côn | 0 độ (thẳng đứng) |
| Hình học | 4 trục (biên dạng trên và dưới) | tắt |
| Chiều cao | Mặt trên của phôi | mặt trên của mô hình |
| Chiều cao | Mặt dưới của phôi | mặt dưới của mô hình |
| Số lượt chạy dao | Điều kiện | (chưa chọn) |

Không có thẻ Lead in / Lead out (vào dao / ra dao) và cũng không có thẻ Feeds (tốc độ tiến dao): đoạn dẫn vào là đường thẳng từ lỗ mồi, và máy phát của bộ điều khiển đặt tốc độ cắt theo bộ thông số cắt.

**Mạch cắt.** Đường chạy dao là tâm dây: nó cách biên dạng một khoảng bằng bán kính dây + khe hở phóng điện, về phía bạn khai báo. Phía này không bao giờ được đoán từ hình học. Ghi chú của đường chạy dao được tạo cho biết phía, lượng dịch và hai thành phần của nó, bề rộng mạch cắt (hai lần lượng dịch) và lỗ mồi.

**Bù dao.** Wire Contour có chế độ bù dao: computer, control hoặc wear (bù mòn dao). Với bù dao computer, bộ hậu xử lý ghi đường chạy dao tâm dây. Với bù dao control, bộ hậu xử lý có hỗ trợ chế độ này (bộ hậu xử lý Sodick LN2W) ghi biên dạng của chi tiết và để bộ điều khiển áp dụng lượng dịch dây theo G41 / G42. Trong mọi chế độ, các quy tắc kiểm tra dây vẫn đánh giá đường chạy dao tâm dây. Bộ hậu xử lý không ghi được lượng bù ở bộ điều khiển sẽ từ chối và nêu đích danh trường hợp đó.

**Tầm với của bộ dẫn hướng.** Chi tiết có gốc tọa độ ở mặt dưới chi tiết vẫn xuất mã được khi bộ dẫn hướng dưới ở Z0. Phép kiểm tra tầm với của bộ dẫn hướng không coi sai số làm tròn số thực là khe hở, và thông báo của nó không bao giờ in "-0.000".

**Lỗ mồi.** Nhập tọa độ X và Y của lỗ; không chọn nó trong khung nhìn. Với cối, đó là một lỗ trên phần lõi, bên trong biên dạng; với chày, đó là một lỗ hoặc cạnh phôi nằm ngoài biên dạng. Trong cả hai trường hợp, nó phải cách biên dạng một khoảng lớn hơn lượng dịch mạch cắt.

**Chiều cao.** Một lượt chạy dao xuyên qua phôi. Biên dạng được đọc ở mặt trên, còn đường chạy dao được lập trình trên mặt phẳng dưới; mặt dưới phải nằm thấp hơn mặt trên.

**Bộ thông số cắt.** Danh sách Condition đưa ra các bộ thông số cắt mà máy đang gắn khai báo. Bộ thông số cắt mà máy không còn khai báo vẫn hiển thị là "... (not stated by the machine)" (máy không khai báo) cho đến khi bạn chọn bộ khác.

**Lượt cắt và giải phóng chi tiết.** **Add skim** thêm một lượt chạy dao sau lượt cắt gia công thô. Chọn bộ thông số cắt, cờ đảo chiều và thứ tự trong danh sách cho từng lượt cắt tinh. Dùng các nút di chuyển và xóa để thay đổi thứ tự đó. Không thể kết hợp lượt cắt tinh với cắt côn, 4 trục, cầu vật liệu giữ chi tiết hoặc đốt bỏ lõi. **Freed piece captured** khai báo rằng có cơ cấu hứng, nam châm hoặc cơ cấu giữ của máy bắt lấy phần được cắt rời. Cách khác, **Hold with tabs** cần khai báo rõ số lượng, bề rộng, vị trí trên biên dạng và **Tab cut-off condition**. **Burn out the pocket (no core)** loại bỏ phần bên trong bằng các vòng dịch dần; **Wall clearance** phải ít nhất bằng lượng dịch mạch cắt. Phương án giải phóng chi tiết không đầy đủ sẽ bị từ chối.

**Closing overlap** (biên dạng kín) cho đường cắt chạy quá điểm nối một đoạn bằng chiều dài đã khai báo trước đoạn ra dao, để không còn vết ở điểm bắt đầu. Lượt cắt tinh cũng dùng cùng đoạn chồng này. Nó bị từ chối khi có cầu vật liệu giữ chi tiết, trên đoạn hở và khi chiều dài âm. Với đoạn hở, phía **Centre** cắt một khe dọc theo đường của đoạn: mạch cắt ăn sang cả hai phía và không phía nào được giữ lại. Lượt cắt tinh cũng dùng được trên đoạn hở. Mỗi lượt cắt tinh lại đi vào từ khoảng trống ngoài vật liệu ở đầu bắt đầu của đoạn. Lượt cắt tinh đảo chiều trên đoạn hở bị từ chối và được nêu đích danh.

**Côn.** **Taper angle** dương làm biên dạng rộng dần xuống dưới kể từ mặt phẳng trên; giá trị âm làm nó hẹp dần. Máy phải khai báo góc côn tối đa. Việc đặt góc côn khác không bị từ chối khi bấm Apply nếu thiếu `edm.max_taper_deg`, góc vượt quá giá trị đó, hoặc máy U/V không có các mặt phẳng dẫn hướng. Máy U/V dùng hình học bộ dẫn hướng của chúng. Còn bộ điều khiển dùng từ lệnh góc thì cần khai báo rõ chiều của góc dương và quy tắc góc trong `edm.taper_angle`, cùng với các mã côn. CamCraft mô phỏng các quy tắc góc `mitre` và `cone`. Đoạn vào dao kiểu cone gặp một góc sẽ bị từ chối; hãy dời lỗ mồi. Bộ điều khiển dùng từ lệnh góc không thể cắt biên dạng trên và dưới khác nhau.

**Biên dạng 4 trục.** Chọn một biên dạng trên ở mặt phẳng trên và một biên dạng dưới ở mặt phẳng dưới. Chọn ghép cặp theo chiều dài cung hoặc **By sync points**, và đặt **Twist tolerance**. Có thể nhập các cặp điểm đồng bộ hoặc thu thập chúng bằng **Pick sync points in the viewport**: nhấp một đỉnh của biên dạng trên, rồi một đỉnh của biên dạng dưới. **Apply** lưu các cặp. Kiểu hình quạt có thể giữ yên một đầu mút trong khi đầu kia đi hết một đoạn. Các cặp có thứ tự bắt chéo nhau, các đường sinh trùng nhau và trường hợp không xác định được có quay trọn một vòng hay không tại một đầu mút đều bị từ chối. Các đoạn hở riêng rẽ không được nối thành một biên dạng; hãy chọn một bề mặt hoặc một chuỗi cạnh kín.

Ở chỗ hai biên dạng xoay lệch so với nhau, một sợi dây thẳng không thể nằm trong bề mặt giữa chúng: dây lệch ra tối đa bằng dung sai xoắn. **Stand off** quy định vị trí lệch. **Only where the surface twists** (mặc định) cắt mọi đoạn thẳng đúng kích thước và chỉ cho dây lệch ra tại chỗ xoắn. **The same all round** cho mọi đoạn lệch ra bằng mức mà đoạn xấu nhất cần. Chỗ xoắn cần lệch nhiều hơn dung sai bị từ chối ngay tại vị trí của nó.

**Verify tolerance.** Phép kiểm tra trước khi xuất mã đọc các mặt tam giác (facet) của mô hình. Các facet của mô hình dạng loft nhô ra ngoài bề mặt thật của nó tối đa bằng dung sai dây cung đã dùng khi chia facet cho mô hình, vì vậy một đường cắt 4 trục đúng vẫn có thể bị đọc là lẹm dao vài micrômét. Hãy khai báo dung sai đó làm **Verify tolerance** của đường cắt: khi đó phép kiểm tra cho mạch cắt ăn vào facet tối đa đúng bằng mức ấy và không hơn, và báo cáo cho biết giá trị đọc sâu nhất mà nó đã cho qua. 0 (mặc định) kiểm tra các facet đúng như hiện có. Lỗi lẹm dao luôn bị từ chối kèm giá trị đọc sâu nhất ở bất kỳ chiều cao nào, để bạn có thể thấy dung sai của mô hình có giải thích được nó hay không. Giá trị này phải nhỏ hơn lượng dịch mạch cắt và không quá 0.25 mm.

Đường cắt có **Taper angle** được đánh giá theo cam kết dung sai dây cung của chính trình nhập, 0.005 mm. Mô hình được nhập với độ trung thực giảm không bao giờ làm nới rộng dung sai đó: mô hình thô làm phép kiểm tra chặt hơn, không lỏng hơn. Mô hình mà CamCraft không biết độ chính xác (dự án được lưu trước khi CamCraft ghi lại độ trung thực của lưới) bị từ chối bằng thông báo nêu tên mô hình; hãy nhập lại mô hình để phép kiểm tra có độ chính xác đã biết.

**Góc trong.** Trên **Geometry**, **Sharp inside corners at the wire radius** tắt theo mặc định: góc, rãnh hoặc đoạn thắt hẹp mà mạch cắt không vào tới được sẽ bị từ chối. Chỉ bật tùy chọn này khi chấp nhận được bán kính góc do chính dây tạo ra. Tại góc trong sắc, đường chạy dao vẫn giữ khoảng cách bằng bán kính dây + khe hở phóng điện, và ghi chú của nó cho biết phần vật liệu sót lại chưa cắt lớn nhất cùng vị trí của phần đó. Ví dụ, dây 0.25 mm với khe hở phóng điện 0.02 mm để lại bán kính góc 0.145 mm. Mức cho phép này chấp nhận góc sắc từ 60 độ trở lên; nó không chấp nhận rãnh hẹp tùy ý hay góc nhọn. Thông báo từ chối có nội dung "even with sharp inside corners stated" (ngay cả khi đã khai báo góc trong sắc) nghĩa là phần sót lại vượt quá bán kính dây + khe hở đó. Hãy mở góc ra ít nhất 60 độ, bo tròn góc trong mô hình, hoặc chọn bộ thông số cắt dùng dây mảnh hơn.

Ghi chú cũng nêu các khe khuyết hẹp: khe khuyết nông hoặc rãnh hẹp hơn hai lần (bán kính dây + khe hở) sẽ không được cắt, và ghi chú cho biết điều đó kèm theo bề rộng này. Khi có các lượt cắt tinh, ghi chú cho biết phần mà lượt cuối để lại, vì không lượt nào đi gần biên dạng hơn lượt cuối; ghi chú kết thúc bằng "(after the last pass, skim N)" (sau lượt cuối, cắt tinh N) và thay thế ghi chú của lượt gia công thô.

<a id="agie-wire-edm-agievision"></a>

## Cắt dây EDM Agie (AgieVision)

Gắn **AGIECUT Classic 2S (template)** và cấu hình nó theo máy đã lắp đặt. Trong phần cài đặt **EDM** của máy, thêm bộ thông số gia công thô `AGIE_QN2` cho thép làm khuôn dập nguội (vật liệu 0001) và dây Berco Cut 0.25 mm. Đặt khe hở xem trước là 0.005 mm. Dùng phôi chữ nhật nằm trong khoảng XY 350 × 250 mm, với gốc tọa độ phôi đầu tiên, không xoay, nằm trên mặt trên của phôi. Khe hở xem trước xác định vị trí dây trong CamCraft. Bộ điều khiển dùng công nghệ riêng của nó để bù biên dạng danh nghĩa.

Tạo một **Wire Contour** thẳng đứng và chọn **Cắt dây EDM Agie (AgieVision)** trong **Post**. Chọn **One program** và một thư mục công việc mới. Đặt **Separation cut length (mm)** là 1.0 cho các đường cắt kín và 0 cho đường cắt đứt hở. Công việc mở ra với số bước ăn mòn bằng không. Giữ các tệp ISO, SBR và SBL của nó cùng nhau. Xem lại chất lượng thực tế và gán công nghệ TECCUT tương ứng trên bộ điều khiển. Kiểm tra gốc tọa độ phôi thực tế, hành trình và các giá trị bù trong FORMALCHECK và GRAFICHECK trước khi cắt. Với các đường cắt kín, kiểm tra việc tách rời và đỡ từng chi tiết được cắt rời.

### Độ dày phôi và lượng bù cho QN2

Với chày được dựng mô hình, QN2 chấp nhận các độ dày phôi đo được dưới đây. Cối, đường cắt đứt thẳng, nhóm hai chày và chày có cung tròn từ DXF đều yêu cầu phôi 20 mm. Kích thước trong bảng tính bằng milimét.

| Chiều dày phôi | Gia công thô | Cắt tinh 1 | Cắt tinh 2 | Cắt tinh 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft dùng lượng bù gia công thô đo được cho độ dày đã chọn để kiểm tra các góc. Khoảng dư cho bề mặt thẳng bao gồm bán kính dây và được làm tròn lên 0.4 mm ở các độ dày này. Các góc ngoài sắc có thể cần thêm chỗ. Bộ hậu xử lý từ chối các độ dày nằm ngoài bảng.

### Chày được dựng mô hình có góc trong

Dùng một khối đặc kín, thẳng đứng, có hai đầu phẳng nằm tại các mặt phẳng của phôi. Chọn toàn bộ chày và đặt **Side** là **Punch**. Xác nhận **Freed piece captured**. Đặt trọn lỗ luồn dây 2 mm trong phần phế liệu bên trong phôi. Đường dẫn vuông góc cần dài ít nhất 3 mm tính từ lỗ và cần ít nhất 3 mm bề mặt thẳng ở mỗi bên của điểm vào dao.

Khe khuyết hướng vào trong có thể đạt nếu đường bù gia công thô tới được từng góc danh nghĩa trong phạm vi 0.002 mm. CamCraft cũng kiểm tra rằng mỗi đoạn có đủ chỗ cho các mối nối góc của nó và vùng dây quét qua không chạm các bề mặt không kề nhau. CamCraft từ chối khe khuyết quá hẹp hoặc chày không có đường dẫn thông thoáng từ một bề mặt ngoài.

### Lỗ xuyên lồi

Trong **Geometry**, chọn toàn bộ vành trên của một lỗ xuyên lồi trên tấm 20 mm thẳng đứng và đặt **Side** là **Die**. Xác nhận **Freed piece captured** khi gá đặt giữ được lõi cắt rời. CamCraft đối chiếu vành đã chọn với lỗ có đủ chiều cao và từ chối đáy kín, vành không đầy đủ hoặc cạnh ngoài của tấm.

Đặt trọn lỗ luồn dây 2 mm bên trong lỗ xuyên. Đường dẫn phải đi từ bên trong lỗ xuyên tới một thành thẳng và không chạm các thành khác. CamCraft kiểm tra phần tấm được giữ lại và khả năng vươn tới các góc với lượng bù gia công thô 0.245 mm. Góc vuông không đạt kiểm tra khả năng vươn tới. Công việc ghi rõ phía cối, nên bộ điều khiển bù vào phía trong lỗ xuyên.

### Cắt đứt hở theo đường thẳng

Trong **Geometry**, chọn một cạnh thẳng song song với X hoặc Y của khối đặc được giữ lại có đủ chiều cao, cạnh này phải chạm tới hai bề mặt đối diện của phôi 20 mm. Chọn **Left** hoặc **Right** để đặt mạch cắt về phía phế liệu và bỏ chọn **Start hole stated**. Đặt **Run-out clearance** tối đa là 3.6 mm.

Trong **Passes**, xác nhận **Both pieces clamped through all passes** và **Stock centered in installed XY travel**. Bộ hậu xử lý kéo dài đường cắt thêm 4 mm ra khoảng trống ngoài phôi ở mỗi đầu và đặt các điểm vào dao và ra dao riêng biệt cách 3 mm về phía phế liệu. Nó kiểm tra các góc phôi và hành trình với lượng bù gia công thô và bán kính dây. Gá đặt ghi lại phía đã chọn và hai điểm cuối nằm trong khoảng trống ngoài phôi, với chiều dài cắt tách bằng không.

### Hai chày trong một công việc

Dùng hai nguyên công **Wire Contour** trên cùng một phôi 20 mm và cùng một gá đặt. Chọn một chày hoàn chỉnh khác nhau cho mỗi nguyên công. Dùng cùng một loại dây và cùng bộ thông số QN2. Khai báo lỗ luồn dây và xác nhận việc giữ chi tiết cho từng chày. Các vùng cắt phải có khoảng trống rõ ràng giữa chúng theo X hoặc Y. Mỗi vùng bao gồm chày, lỗ và đường dẫn của nó, góc gia công thô xa nhất và bán kính dây. CamCraft từ chối toàn bộ công việc nếu không thể tách các vùng theo trục toạ độ nào trong hai trục.

Dùng tên công việc dài tối đa bảy chữ cái viết hoa hoặc chữ số, bắt đầu bằng một chữ cái. Công việc có hai đối tượng ISO, một SBR và một SBL. Gán công nghệ và kiểm tra trình tự cắt rời cho từng work (đối tượng gia công trong AgieVision) trên bộ điều khiển.

### Chày hình tròn hoặc hình đường đua từ DXF

Nhập một tệp DXF, đặt nó lên mặt trên của phôi và chọn một chuỗi kín trong **Geometry** cho một **Punch** thẳng đứng được giữ. Dùng phôi 20 mm và QN2. Hình tròn cần bán kính từ 6 đến 15 mm và đường dẫn hướng tâm nằm ngang hoặc thẳng đứng. Hình đường đua cần hai nửa đường tròn tiếp tuyến bằng nhau và hai cạnh thẳng song song với X hoặc Y, mỗi cạnh dài ít nhất 6 mm. Đặt lỗ cách biên dạng ít nhất 3 mm và đi vào hình đường đua qua một cạnh thẳng, với ít nhất 3 mm thành thẳng ở mỗi bên của điểm vào dao.

Bộ hậu xử lý yêu cầu các tâm, bán kính và điểm cuối nằm trên lưới ISO năm chữ số thập phân. Nó kiểm tra rằng đường cắt gia công thô không chạm phần còn lại của bản vẽ và nằm trong phạm vi phôi. Phần xem trước dùng một đa giác bao quanh các cung. Đối tượng ISO cho AgieVision ghi các cung `G03` danh nghĩa ngược chiều kim đồng hồ với tâm `I` và `J` theo tọa độ tương đối.

### Yêu cầu CCB035 cho một chày

Với một chày đa giác kín trên thép 20 mm dùng dây Berco Cut 0.25 mm, thêm bộ thông số gia công thô `AGIE_BERCO_RA035` với cùng khe hở xem trước 0.005 mm và chọn nó trong **Passes**. Công việc yêu cầu **CCB035** với Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm và bật tùy chọn tốc độ. Công việc mở ra với số bước ăn mòn bằng không. Các độ dày khác, lỗ cối, đường cắt đứt hở, nhóm chày và chày có cung tròn từ DXF đều bị từ chối với bộ thông số này.

Trước khi gán công nghệ, hãy kiểm tra rằng TECCUT hiển thị `TYPE:VS` và chọn sẵn `estbca25nsn060b035020`. Kiểm tra năm lượng bù theo thứ tự: 0.234, 0.189, 0.154, 0.139 và 0.129 mm. CamCraft dùng lượng bù đầu tiên cho các kiểm tra khoảng hở khi gia công thô. Dừng lại nếu công nghệ hoặc các lượng bù khác đi. Ra 0.35 µm là độ nhám bề mặt được yêu cầu.

### Yêu cầu dây cắt Cobra Cut D 0.25 mm cho một chày 40 mm

Với một chày đa giác kín trên thép 40 mm dùng dây Cobra Cut D 0.25 mm, thêm bộ thông số gia công thô `AGIE_COBRA_RA030` (chất lượng **CCD030**, Ra 0.30 µm, 4 lượt) hoặc `AGIE_COBRA_RA070` (chất lượng **CCD070**, Ra 0.70 µm, 3 lượt) với cùng khe hở xem trước 0.005 mm. Cả piece và work đều đặt dây Cobra. Kiểm tra các lượng bù theo thứ tự: 0.250, 0.170, 0.145 và 0.135 mm cho CCD030; 0.245, 0.165 và 0.140 mm cho CCD070. Các độ dày khác, lỗ cối, đường cắt đứt hở, nhóm chày và chày có cung tròn từ DXF đều bị từ chối với các bộ thông số này.

### Kiểm tra danh nghĩa trên Classic Cut 2S

Dùng **Setup → Post → Agie nominal inspection** để tạo một gá đặt kiểm tra từ một lỗ kín trong DXF. Dùng phôi tham chiếu 10 mm có gốc tọa độ phôi Z ở mặt trên và dụng cụ cắt là dây 0.25 mm. Chỉ định tâm của lỗ luồn dây 3 mm nằm trọn bên trong lỗ kín đó. Chọn nguyên công đã lưu và dùng **Export Agie inspection setup**.

Bản xuất cho AgieVision chứa hình học danh nghĩa và không có bước gia công nào. Dùng nó để kiểm tra hình học trên bộ điều khiển. Xem [quy trình xuất để kiểm tra](@/guide/automate/mcp.md#agie-nominal-inspection) để biết các lệnh CLI và MCP cùng các thông báo kiểm tra của bộ điều khiển.

## Các trường hợp Wire Contour bị từ chối

Khi nhấn **Apply** hoặc khi tạo, về bộ thông số cắt:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (nguyên công cắt biên dạng bằng dây cần một máy cắt dây EDM được gắn trên gá đặt của nó - các bộ thông số EDM của máy nêu đường kính dây và khe hở phóng điện);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (nguyên công cắt biên dạng bằng dây không nêu bộ thông số EDM nào - hãy chọn một bộ thông số của máy) - chọn một bộ trên thẻ Passes; "it states none - add edm.conditions to the machine file" (máy không nêu bộ nào - hãy thêm edm.conditions vào tệp mô tả máy) nghĩa là tệp mô tả máy không liệt kê bộ nào;
- "machine ... states no EDM condition \"...\" (it states ...)" (máy không nêu bộ thông số EDM này) - mã id không có trong tệp mô tả máy;
- "machine ...: EDM condition \"...\" states no gap" (bộ thông số không nêu khe hở) (hoặc "no wire_diameter" (không có wire_diameter)) - thêm số còn thiếu vào bộ thông số đó.

Khi nhấn **Generate**, về hình học và lỗ mồi (mỗi thông báo bắt đầu bằng "wire contour:" (cắt biên dạng bằng dây)):

- "no profile to cut" (không có biên dạng để cắt);
- Biên dạng hở với phía Die hoặc Punch: dùng Left hoặc Right cho đường cắt hở được hỗ trợ. Nhiều biên dạng kín cần các nguyên công và điểm bắt đầu riêng.
- "the profile crosses itself - a wire path cannot cross its own kerf" (biên dạng tự cắt chính nó - đường chạy dao của dây không thể cắt ngang mạch cắt của chính nó);
- Biên dạng không có diện tích, hoặc đoạn thắt, rãnh hay góc trong hẹp hơn mức mạch cắt cho phép: hãy sửa biên dạng hoặc dùng bộ thông số cho dây mảnh hơn.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (chưa khai báo lỗ mồi để luồn dây - biên dạng kín được cắt từ điểm luồn dây; không thể luồn dây xuyên qua vật liệu khối đặc) - đánh dấu **Start hole stated** và nhập X và Y;
- Lỗ mồi nằm trên đường chạy dao hoặc nằm trong khoảng bù mạch cắt của đường đó: hãy dời lỗ ra xa biên dạng hơn. Với cối, dây được luồn bên trong phần phế rơi ra; với chày, dây được luồn bên ngoài chi tiết được giữ lại.
- "the workpiece's bottom (...) does not stand below its top (...)" (đáy của phôi không nằm thấp hơn mặt trên của nó).

Có thể nhấp vào thông báo nêu tên một vị trí để đưa vị trí đó vào khung nhìn. Với các thông báo khác, xem [Khắc phục sự cố](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## EDM xung định hình

Máy xung định hình (sinker EDM, die-sink) tạo lòng khuôn bằng cách đưa một điện cực đã tạo hình đi xuống theo Z vào phôi; bề mặt của điện cực được sao chép vào chi tiết, lớn hơn một khe hở phóng điện. CamCraft có hai loại nguyên công xung định hình: **Sinker Burn**, một lần ăn dao dọc trục đến chiều sâu (có thể thêm chuyển động quỹ đạo (orbit) ở đáy), và **Sinker Side Burn**, cũng lần ăn dao dọc trục đó rồi thêm một chuyển động ngang đẩy một thành ra ngoài.

**Máy xung định hình.** Cả hai loại đều cần một gá đặt có tệp mô tả máy khai báo loại `sinker_edm`, và tệp đó phải khai báo trục toạ độ Z ("Z axis: required for a sinker EDM machine"). Không có tệp mô tả máy xung định hình nào được cung cấp kèm. Nhóm **Sinker EDM** trên ribbon chỉ hiện khi đã lắp một máy như vậy. Trên mọi máy khác, nguyên công này bị từ chối ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), và máy xung định hình không nhận công việc phay, tiện, plasma hay cắt dây.

**Điện cực là một dao trong thư viện.** Khác với dây, điện cực là một dao thuộc loại **Sinker electrode** trong thư viện dao. Bề mặt của nó có thể là một khối hình chữ nhật góc sắc hoặc một đường bao kín được đùn theo Z. Lệnh MCP `electrode_from_faces` tạo ra điện cực từ các bề mặt của lòng khuôn, kể cả hốc bo tròn, hình chữ L và hình chữ nhật xoay. Dùng `list_features` để xác định đáy nằm ngang và mọi thành phẳng thẳng đứng. Cung cấp các đối tượng đã chọn đó, một `undersize` hoặc một id `condition` của máy (không dùng cả hai), `stub` của đầu kẹp dao và độ lệch `pickup`. Bán kính `orbit` tùy chọn cũng làm thu nhỏ đường bao của điện cực. Phép kiểm tra lần gia công tia lửa điện áp dụng khe hở phóng điện của bộ thông số máy phát cho bề mặt được tạo ra. Trên trang dao:

| Trường của dao | Nghĩa |
|---|---|
| Kích thước X của điện cực | kích thước theo X của bề mặt gia công tia lửa điện |
| Kích thước Y của điện cực | kích thước theo Y của bề mặt gia công tia lửa điện |
| Chiều dài lưỡi cắt | chiều dài của điện cực bên dưới đầu kẹp dao: độ sâu lớn nhất nó có thể gia công mà không làm đầu kẹp dao lún vào |
| Chiều dài chuôi dao | độ lệch điểm lấy chuẩn (pickup), tính từ bề mặt trên của điện cực lên đến điểm pickup mà bộ điều khiển dùng làm gốc đo |

Với điện cực dạng thân khối, X và Y là kích thước bao của đường bao. Dự án và thư viện dao lưu giữ đường bao đó; việc đổi kích thước mà không có đường bao tương ứng sẽ bị từ chối. Bản xem trước dao vẫn là hình chữ nhật, nên nó không thể hiện mặt cắt thực của thân khối.

Điện cực không làm quay trục chính nào, nên số vòng quay rpm của nó là 0 và nó không có bán kính góc. Dao bị từ chối khi khai báo khác đi:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (điện cực xung định hình không làm quay trục chính - rpm của nó phải bằng không);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (điện cực xung định hình khai báo kích thước Y ở chiều rộng; đường kính của nó là kích thước X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (bề mặt của điện cực xung định hình có góc sắc - bán kính góc không được mô hình hóa).

Nguyên công xung định hình chỉ lắp điện cực xung định hình, và không loại nguyên công nào khác lắp được điện cực này: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (không có điện cực xung định hình trong các dao - nguyên công Sinker Burn cắt bằng điện cực; hãy thêm nó vào thư viện dao), hoặc "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (nguyên công Sinker Burn cắt bằng điện cực xung định hình).

**Bộ thông số máy phát.** Tệp mô tả máy liệt kê các bộ thông số máy phát của máy dưới `edm.conditions`, giống như với máy cắt dây EDM. Một bộ thông số xung định hình khai báo `gap` (khe hở phóng điện mỗi bên, lớn hơn 0 và tối đa 0.5 mm) và có thể khai báo `undersize` (lượng thu nhỏ kích thước điện cực mỗi bên mà nó yêu cầu, tối đa 1 mm, không nhỏ hơn khe hở); nó không bao giờ khai báo `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Lần gia công tia lửa điện chỉ đọc khe hở: đầu điện cực dừng cách đáy gia công một khoảng bằng khe hở đó.

**Chuyển động quỹ đạo.** Sinker Burn có thể chạy quỹ đạo ở đáy. Tệp mô tả máy cho biết bộ điều khiển của máy có những kiểu quỹ đạo nào, dưới `edm.orbits` (mỗi mục gồm một `kind` - `circular`, `vector` hoặc `planetary` - và `word` riêng của bộ điều khiển cho kiểu đó), cùng bán kính quỹ đạo lớn nhất được phép, `edm.max_orbit_radius`. Không giá trị nào được giả định sẵn: máy không liệt kê quỹ đạo nào thì không nhận quỹ đạo nào, và máy không khai báo giá trị lớn nhất cũng không nhận quỹ đạo nào.

**Xuất chương trình.** Bộ hậu xử lý "Sinker EDM (ISO)" phục vụ máy xung định hình, và đó là bộ duy nhất làm được việc này: mọi bộ hậu xử lý khác đều dừng với thông báo "... does not serve ..., a sinker EDM machine". Nó tự viết các từ lệnh chuyển động và lấy mọi mã EDM từ `edm.codes` của tệp mô tả máy - từ lệnh đơn vị (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, tùy chọn thêm `{f}`) và `end`. Nếu máy không khai báo một mã, bộ hậu xử lý dừng và nêu tên mã đó. Nó viết Sinker Burn đi thẳng và, cho Sinker Side Burn, các đoạn tiến dao ngang song song với trục toạ độ. Đoạn tiến dao ngang phải giữ Z không đổi và có tốc độ tiến dao dương. Máy phải cung cấp `edm.codes.side` có `{x}`, `{y}`, `{z}` và `{f}`. Chuyển động ngang nhỏ hơn độ phân giải của chương trình bị từ chối. Bộ thông số máy phát không có trong `edm.conditions` của máy, cũng như chuyển động quỹ đạo, đều bị từ chối và thông báo nêu rõ tên. Chưa được chạy thử trên bộ điều khiển EDM thực.

**Kiểm chứng.** Kết quả kiểm tra chương trình cắt phôi bằng bề mặt của điện cực, được nới rộng thêm khe hở phóng điện, ở mọi chuyển động. Điện cực dạng thân khối dùng đúng đường bao thực của nó; điện cực hình chữ nhật dùng khối hộp của nó. Chế độ xem phôi chưa vẽ điện cực xung định hình và thông báo điều đó: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (chế độ xem phôi chưa có phần tử điện cực xung định hình - kết quả kiểm tra chương trình đánh giá lần gia công tia lửa điện).

## Sinker Burn

<!-- catalog:examples:start -->
**Các ví dụ**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Hình chiếu cạnh của điện cực ăn dao dọc trục vào lòng khuôn rồi lùi dao.](../../../operation-paths.svg#SinkerBurn)

**Công dụng:** gia công tia lửa điện một lòng khuôn có hình dạng của bề mặt điện cực, đi thẳng xuống theo Z. Điện cực chạy nhanh đến mặt phẳng tiếp cận phía trên điểm gia công, tiến dao xuống đến chiều sâu gia công (đầu điện cực cách đáy gia công một khe hở phóng điện), có thể chạy quỹ đạo tại đó để mở rộng lòng khuôn theo phương ngang, rồi chạy nhanh trở lên. Chọn nguyên công này cho lòng khuôn kín, gân hoặc chi tiết nhỏ mà dao phay không với tới được; một nguyên công là một lần ăn dao dọc trục tại một điểm.

**Chọn đối tượng:** điểm gia công được nhập bằng X và Y; đó là tâm bề mặt của điện cực. Chuyển động quỹ đạo còn có các hàng tùy chọn **Orbit start stated** và **Orbit exit stated** với tọa độ X và Y nhập bằng số. Sinker Side Burn có các hàng **Side move start stated** và **Side move exit stated**. Đây là các điểm nhập bằng số, không phải chọn trên khung nhìn. Lần ăn dao dọc trục thẳng không có quỹ đạo thì không nhận điểm bắt đầu hay điểm ra dao.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Gia công tại X / Gia công tại Y | 0 / 0 |
| Hình học | Bộ thông số EDM | (trống) - nhập id bộ thông số máy phát của máy |
| Chiều cao | Mặt phẳng tiếp cận | mặt phẳng an toàn của bản nháp |
| Chiều cao | Mặt trên phôi | mặt trên của mô hình |
| Chiều cao | Chuẩn đáy lòng khuôn | mặt dưới của mô hình |
| Số lượt chạy dao | Chiều sâu tính từ | Mặt trên phôi (chiều sâu đi xuống); hoặc Đáy lòng khuôn (khoảng chừa đi lên); hoặc Đầu điện cực (đi xuống từ mặt phẳng tiếp cận) |
| Số lượt chạy dao | Chiều sâu | 5 mm |
| Số lượt chạy dao | Xoay góc nhìn | None (chỉ ăn dao dọc trục); hoặc Circular, Vector, Planetary |
| Số lượt chạy dao | Bán kính quỹ đạo | 0.1 mm khi một kiểu quỹ đạo được chọn lần đầu |
| Số lượt chạy dao | Số hướng (chỉ Vector) | 4, từ 1 đến 72 |
| Số lượt chạy dao | Số vòng (chỉ Planetary) | 1, từ 1 đến 20 |
| Lượng chạy dao | Tốc độ tiến dao servo | 50 mm/min |

Không có thẻ Lead in / Lead out (vào dao / ra dao): điện cực đi thẳng xuống.

**Chiều sâu.** Chiều sâu được tính từ chuẩn bạn chọn: đi xuống từ mặt trên phôi, đi lên từ chuẩn đáy lòng khuôn (khoảng chừa lại phía trên chuẩn; 0 thì gia công đúng đến chuẩn), hoặc đi xuống từ mặt phẳng tiếp cận. Dù chọn cách nào, đáy gia công không được vượt quá chuẩn đáy lòng khuôn hoặc điểm thấp nhất của mô hình, và nó phải nằm thấp hơn mặt trên phôi.

**Quỹ đạo.** Quỹ đạo tròn chạy một vòng theo đường tròn có bán kính quỹ đạo tại đáy gia công; quỹ đạo vector đi ra rồi quay về dọc theo số hướng cách đều đã cho; quỹ đạo hành tinh đi xoắn ốc ra ngoài qua số vòng đã cho rồi chạy đường tròn. Mỗi kiểu đều trở về tâm trước khi lùi dao. Kiểu quỹ đạo phải là kiểu máy có liệt kê và bán kính phải nằm trong giá trị lớn nhất của máy.

Ghi chú của đường chạy dao được tạo ra cho biết chiều sâu và chuẩn, Z của đáy gia công và của đầu điện cực, khe hở phóng điện và chuẩn đáy lòng khuôn, cùng kiểu quỹ đạo, bán kính và số chuyển động.

**Định kích thước khi gia công thô và tinh.** **Electrode pass** chọn Single electrode (một điện cực), Rough (undersized) (gia công thô, điện cực thu nhỏ) hoặc Finish (to size) (gia công tinh, đạt kích thước). Rough và Finish còn khai báo **Finished cavity X/Y**. Lượng thu nhỏ (undersize) của bộ thông số máy phát quyết định kích thước điện cực. Phép kiểm tra kích thước tính cả hai lần tổng của khe hở phóng điện và bán kính quỹ đạo XY. Lần gia công thô phải nằm bên trong lòng khuôn đã hoàn thiện; lần gia công tinh phải đạt đến kích thước của lòng khuôn đó. Khoảng cách từ đầu điện cực đến đáy bằng lượng thu nhỏ trừ bán kính quỹ đạo. Quỹ đạo vector khi gia công tinh cần số hướng chia hết cho bốn để với tới cả bốn thành. Quỹ đạo gia công lẹm quá kích thước hoặc làm lần gia công tinh còn thiếu kích thước sẽ bị từ chối.

**Lớp và bù mòn.** **Layer step** có thể chia chuyển động ăn dao dọc trục thành nhiều lớp. **Measured wear** và **Measured over** cho biết chiều dài bị mòn mất trên chiều sâu đã gia công. Bắt buộc phải có cả hai giá trị. Lượng mòn đo được được ưu tiên hơn tốc độ mòn của bộ thông số; nếu không có lượng mòn đo được lẫn tốc độ mòn của bộ thông số thì lần gia công tia lửa điện không được bù mòn. Ghi chú của đường chạy dao cho biết tốc độ mòn, bước lớp, vị trí đầu điện cực sâu nhất được lệnh và chiều dài điện cực còn lại. Việc bù mòn vẫn phải tuân theo các kiểm tra về đáy và chiều dài điện cực.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Các ví dụ**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Hình chiếu cạnh của điện cực ăn dao dọc trục xuống, di chuyển về phía một thành rồi quay lại.](../../../operation-paths.svg#SinkerSideBurn)

**Dùng để:** dời một thành của lòng khuôn đã gia công tia lửa điện ra ngoài một lượng nhỏ, sau khi ăn dao dọc trục. Điện cực ăn dao dọc trục như trong Sinker Burn, sau đó tiến ngang dọc theo một trục toạ độ với tốc độ tiến dao một đoạn bằng lượng bạn nêu, trở về tâm rồi chạy nhanh lên. Chọn nguyên công này để gia công tinh hoặc chỉnh kích thước một phía của lòng khuôn bằng điện cực được làm nhỏ hơn kích thước; nếu cần mở rộng đều ở mọi phía, hãy dùng Sinker Burn có chuyển động quỹ đạo (orbit).

Các thẻ Geometry, Heights và Feeds, cùng **Depth from** và **Depth** trên thẻ Passes, giống của Sinker Burn, với cùng giá trị mặc định. Thay cho chuyển động quỹ đạo, thẻ Passes có:

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Số lượt chạy dao | Thành gia công | Thành +X; hoặc thành -X, thành +Y, thành -Y |
| Số lượt chạy dao | Thành dời đi một đoạn | 0.1 mm |
| Số lượt chạy dao | Lượng thu nhỏ của điện cực | 0.2 mm (mỗi phía) |

**Lượng dịch chuyển cho phép.** Điện cực nhỏ hơn lòng khuôn hoàn thiện một lượng thu nhỏ ở mỗi phía; khe hở phóng điện đã dùng một phần lượng đó. Vì vậy thành chỉ có thể dời tối đa bằng lượng thu nhỏ trừ đi khe hở của bộ thông số. Lượng dời lớn hơn sẽ gia công lẹm vào chi tiết và bị từ chối kèm thông báo nêu đích danh, không bao giờ được tự động rút ngắn cho bạn. Các số ban đầu chỉ là bản nháp để chỉnh sửa, không phải giá trị cho máy của bạn.

Ghi chú của đường chạy dao được tạo ra cho biết lượng dời và thành được dời, Z gia công và Z đầu điện cực, lượng thu nhỏ, khe hở phóng điện và lượng dịch chuyển cho phép còn lại.

Side Burn cũng có **Layer step**, **Measured wear** và **Measured over**. Chỉ áp dụng bù mòn dọc trục theo số đo; riêng tốc độ mòn của bộ thông số không bù cho side burn. Chuyển động ngang và chuyển động quay về chạy ở vị trí đầu điện cực đã bù sau cùng. Bù mòn cạnh bên không được thực hiện: mòn cạnh bên không làm chuyển động ngang dài thêm.

## Các trường hợp Sinker bị từ chối

Khi bấm **Apply** hoặc khi tạo nguyên công, đối với các số của side burn (mỗi thông báo bắt đầu bằng "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (lượng dịch ngang này không dời thành nào - hãy nêu một lượng dương, hữu hạn);
- "an electrode undersize of ... per side is not a finite, non-negative number" (lượng thu nhỏ mỗi phía của điện cực không phải là số hữu hạn, không âm);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (chuyển động ngang gia công lẹm vào chi tiết - nó vượt quá lượng thu nhỏ mỗi phía của điện cực);
- khi đã nêu tên bộ thông số, còn có các lời từ chối về bộ thông số và về lượng dịch chuyển cho phép được liệt kê ở phần Generate bên dưới.

Khi bấm **Generate**, về máy và bộ thông số (thông báo của side burn ghi "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn gia công trên máy xung EDM; máy của gá đặt lại là loại khác);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (Sinker Burn chưa nêu bộ thông số EDM - hãy nêu một bộ thông số của máy; khe hở phóng điện của nó định vị điện cực) - nhập tên một bộ trên thẻ Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (máy không khai báo mục EDM, nên không có bộ thông số đó) - thêm mục `edm` có `conditions` vào tệp mô tả máy;
- "machine ... states no EDM condition \"...\"" (máy không khai báo bộ thông số EDM đó) - id này không có trong tệp mô tả máy;
- "machine ...: EDM condition \"...\" states no gap" (bộ thông số EDM không khai báo khe hở) - thêm khe hở vào bộ thông số đó.

Về chuyển động quỹ đạo (chỉ Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (máy không liệt kê kiểu quỹ đạo này trong edm.orbits - hãy gia công không dùng quỹ đạo, hoặc chọn một kiểu mà máy hỗ trợ);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (máy không khai báo bán kính quỹ đạo lớn nhất - không thể kiểm tra quỹ đạo theo giới hạn đó);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (bán kính quỹ đạo vượt quá bán kính quỹ đạo lớn nhất của máy);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (quỹ đạo với bán kính này không tạo chuyển động nào - hãy nêu một bán kính dương).

Về chiều sâu và điện cực (mỗi thông báo bắt đầu bằng "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (chiều sâu này không gia công gì cả - hãy nêu một chiều sâu dương);
- "the servo feed ... must be positive" (tốc độ tiến dao servo phải là số dương);
- "the cavity floor datum (...) stands above the work top (...)" (chuẩn đáy lòng khuôn nằm cao hơn mặt trên phôi);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (chiều sâu này vượt quá chuẩn đáy lòng khuôn) - hãy gia công nông hơn, hoặc hạ chuẩn xuống nếu lòng khuôn thực sự sâu hơn;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (chiều sâu này vượt quá đáy của mô hình);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (đáy gia công không đi vào phôi);
- "the approach plane Z ... must stand above the work top Z ..." (mặt phẳng tiếp cận phải nằm cao hơn mặt trên phôi) - nâng mặt phẳng tiếp cận trên thẻ Heights;
- Khe hở phóng điện lớn bằng chiều sâu gia công: hãy gia công sâu hơn hoặc chọn khe hở nhỏ hơn để điện cực đi vào phôi.
- Lần gia công sâu hơn chiều dài điện cực: hãy dùng điện cực dài hơn hoặc gia công nông hơn để đầu kẹp dao luôn nằm phía trên phôi.

Về lượng dịch chuyển cho phép của side burn (mỗi thông báo bắt đầu bằng "sinker side burn:"):

- Khe hở lớn hơn lượng thu nhỏ của điện cực: hãy chọn bộ thông số có khe hở phù hợp với lượng thu nhỏ.
- Lượng dời lớn hơn lượng thu nhỏ trừ đi khe hở: hãy dời thành ít hơn hoặc dùng điện cực có lượng thu nhỏ lớn hơn.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn di chuyển dọc một trục toạ độ - nó không nhận chuyển động quỹ đạo; muốn chạy quỹ đạo thì dùng Sinker Burn).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

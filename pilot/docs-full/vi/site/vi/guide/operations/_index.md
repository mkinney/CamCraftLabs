+++
title = "Nguyên công"
description = "Các loại nguyên công, các tab cài đặt của chúng và việc tạo đường chạy dao."
sort_by = "weight"
weight = 3
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Một nguyên công là một bước gia công: một dao, một vùng cần cắt và cách cắt vùng đó. Thanh ribbon hiển thị các nhóm nguyên công mà máy đang gắn có thể chạy, vì vậy tài liệu máy phay không có nguyên công tiện và tài liệu máy tiện không có phay 3D. Máy tiện phay (máy tiện có đầu dao động lực) hiển thị cả hai.

## Các loại nguyên công

| Nhóm | Nguyên công |
|---|---|
| Phay 2D | Phay mặt đầu (Face), Biên dạng (Contour), Phay hốc (Pocket), Rãnh (Slot), Rãnh phay trochoidal (Trochoidal slot), Undercut rãnh (Slot Undercut), Chạy theo đường cong (Trace), Thích ứng (Adaptive), Offset, Khắc (Engrave), V-Carve, Vát mép (Chamfer), Tròn (Circular), Ren (Thread) |
| Phay 3D | Phay hốc 3D (Pocket), Gia công tinh 3D (Finish), Phá ba via (Deburr) |
| Khoan lỗ | Khoan (Drill), Phay lỗ (Bore), Đo dò (Probe) |
| Đa trục | Biên dạng 5 trục (Contour), Song song 5 trục (Parallel), Swarf, Swarf nâng cao (Adv. Swarf), Biên dạng trục quay (Rotary Contour), Song song trục quay (Rotary Parallel), Offset trục quay (Rotary Offset), Flow trục quay (Rotary Flow), Trục quay có dẫn hướng (Rotary Guided), Gia công thô đa trục (Multi-Axis Rough), Flow 5 trục, Biên dạng đa trục (Multi-Axis Contour), Phá ba via đa trục (Multi-Axis Deburr) |
| Tiện | Tiện mặt đầu (Facing), Gia công thô biên dạng (Profile Rough), Gia công tinh biên dạng (Profile Finish), Gia công thô rãnh (Groove Rough), Gia công tinh rãnh (Groove Finish), Cắt đứt (Part), Cắt ren (Threading), Vát mép (Chamfer), Tiện côn (Taper), Nhiều lượt chạy dao (Multi-Pass), Tiện định hình (Form), Tiện lỗ (Bore) |
| Plasma | Biên dạng plasma, Đột dấu tâm |
| Cắt dây EDM | Biên dạng cắt dây |
| EDM xung định hình | Xung định hình, Xung cạnh bên |
| Cắt tia nước | Biên dạng tia nước |
| Laser | Biên dạng laser |

Mỗi loại phay 3D có một mục riêng, kèm cài đặt, giá trị mặc định và các trường hợp từ chối thường gặp, trong [Các nguyên công phay 3D](@/guide/operations/operations-3d.md).

Một số loại có nhiều chiến lược. Các loại 3D bao gồm gia công thô thích ứng theo từng mức, waterline, song song, scallop, hướng tâm, xoắn ốc, morph, flow, chạy dao tinh dọc theo góc trong (pencil) và gia công tinh vùng dốc/vùng thoải. Khoan bao gồm các chu trình khoan tâm, khoan, khoan nhấp, khoan lỗ sâu, taro bằng mũi taro và tiện lỗ, còn **Detect holes** tìm các lỗ trong mô hình giúp bạn. Các nguyên công phay cũng có thể được định vị (gia công 3+2) theo một mặt phẳng nghiêng trên máy có khả năng nghiêng.

Mỗi loại phay 2D và gia công lỗ có một mục riêng, kèm cài đặt, giá trị mặc định và các trường hợp từ chối thường gặp, trong [Các nguyên công phay 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Các tab cài đặt

Trang của một nguyên công nhóm các cài đặt của nó theo tab. Mỗi loại chỉ hiển thị những tab mà nó có cài đặt. Biên dạng 2D là ngoại lệ: trang của nó là một cột gồm các nhóm thu gọn được, với một dải trạng thái ở trên cùng (xem [Biên dạng 2D](@/guide/operations/operations-2d.md#2d-contour)).

Các tab gồm:

- **Geometry:** dao và đối tượng cần cắt. Chọn các bề mặt, cạnh hoặc vòng cạnh trong khung nhìn, sau đó đặt đường bao giới hạn, lượng offset, phần kéo dài và các đường biên bổ sung hoặc đường biên hở nếu loại nguyên công có vùng gia công. Khi **Source** được đặt là Selection, nút **Align WCS (3-2-1)** chỉ hiển thị với các loại nhận lựa chọn chuẩn (một bề mặt phẳng, một chuỗi cạnh thẳng và một đỉnh hoặc lỗ). Flow trục quay, Trục quay có dẫn hướng, Biên dạng đa trục, Biên dạng cắt dây, Xung định hình và Xung cạnh bên không nhận các lựa chọn như vậy, nên không hiển thị nút này.
- **Heights:** các chiều cao an toàn, lùi dao, đỉnh và đáy, và mỗi chiều cao được đo từ đâu.
- **Passes:** bước dịch dao ngang, chiều sâu cắt, lượng dư và các cài đặt chiến lược riêng của loại nguyên công.
- **Lead in / Lead out:** cách dao vào dao, di chuyển giữa các mức và ra dao khỏi đường cắt, cùng các đoạn nối giữa các lượt cắt.
- **Feeds:** tốc độ trục chính và các tốc độ tiến dao.
- **Machine:** chỉ có ở một số ít loại nguyên công điều khiển một chức năng máy của riêng loại đó.

Các chỉnh sửa trên một trang ở trạng thái chờ cho đến khi bạn nhấp **Apply** hoặc {{ <icon name="act-generate" /> }} **Generate**. **Close** và việc chuyển sang trang khác cũng áp dụng chúng; **Discard edits** trong menu more của trang thì hủy bỏ chúng. Các chỉnh sửa đã áp dụng có thể hoàn tác bằng Ctrl+Z (Cmd+Z trên macOS).

Mỗi loại tiện có một mục riêng, kèm cài đặt, giá trị mặc định và các trường hợp từ chối thường gặp, trong [Các nguyên công tiện](@/guide/operations/operations-turning.md).

## Một cú nhấp chọn được gì

Các nút **Pick** dùng sắc tô chọn mờ khi ở trạng thái chờ. Nút đang kích hoạt dùng màu chọn đậm đầy đủ và có đường viền. Điều này đánh dấu đích chọn đang hoạt động. Di chuột lên một bề mặt, cạnh hoặc góc đã chọn trong khung nhìn để làm nổi bật hàng tương ứng trên tab Geometry.

Mọi trang nhận lựa chọn từ khung nhìn (hình học của nguyên công, đường biên, căn chỉnh gá đặt, ràng buộc đồ gá, gốc tọa độ phôi) đều theo cùng một quy tắc:

- **Một bề mặt là toàn bộ bề mặt đó.** Nhấp vào bất kỳ đâu trên một bề mặt phẳng, hoặc trên một vách cong trơn, sẽ chọn toàn bộ, không bao giờ chỉ chọn một trong các tam giác dùng để vẽ mô hình.
- **Một cú nhấp chọn một bề mặt; nhấp đúp chọn các bề mặt tiếp tuyến.** Một cú nhấp thường chọn đúng một bề mặt dưới con trỏ. Nhấp đúp thêm các bề mặt nối tiếp từ nó mà không có nếp gấp (một góc lượn và các vách mà nó nối chuyển tiếp), trong cùng bước hoàn tác với cú nhấp đầu tiên. Gợi ý của chế độ Face ghi như sau: "Click: one face · Double-click: tangent faces" (Nhấp: một bề mặt · Nhấp đúp: các bề mặt tiếp tuyến). Chọn bằng khung lấy một mục cho mỗi bề mặt phẳng hoặc cong. **Do not touch** theo cùng quy tắc: một cú nhấp bảo vệ một bề mặt, và nhấp đúp bảo vệ dải tiếp tuyến.
- **Một cạnh là một cạnh thật của mô hình:** nơi hai bề mặt gặp nhau tại một nếp gấp, hoặc đường biên hở của một mặt mỏng. Các đường giữa những tam giác bên trong một bề mặt, hoặc quanh một vách trơn, không bao giờ chọn được.
- **Điểm là một góc** nơi các cạnh của mô hình gặp nhau, hoặc là đầu mút của một cạnh hở. Một đỉnh nằm bên trong một bề mặt hoặc dọc theo một cạnh tròn không phải là điểm.
- **Chỉ những gì bạn nhìn thấy.** Một cú nhấp lấy bề mặt ở phía trước, và chỉ lấy một cạnh hoặc một góc khi nó nhìn thấy được tại đó. Không có gì phía sau chi tiết được chọn xuyên qua chi tiết; hãy xoay khung nhìn để với tới nó.
- **Chỉ những gì trang yêu cầu.** Khi ở gần một đặc điểm hình học, góc được ưu tiên hơn cạnh và cạnh được ưu tiên hơn bề mặt, nhưng chỉ trong số các loại mà trang nhận: mặt phẳng được chọn bằng một bề mặt, nên nó không bao giờ bắt dính vào cạnh.

Chế độ Edge chọn bề mặt nằm giữa các cạnh khi không có cạnh nào dưới con trỏ; Alt+click (Option+click trên macOS) chọn một đoạn cạnh đơn thay vì cả chuỗi. Quy tắc này cũng áp dụng cho các lựa chọn mà tác tử AI thực hiện qua MCP theo id của đặc điểm hình học: một id mà cú nhấp không thể chọn được sẽ bị từ chối, và thông báo nêu đích danh id đó.

## Thứ tự

Bộ hậu xử lý xuất mã G cho các nguyên công theo đúng thứ tự mà khung Browser liệt kê chúng. Nên chọn thứ tự nào, và vì sao, được trình bày trong [Thứ tự các nguyên công](@/guide/check-and-post/order-of-operations.md).

## Công thức cắt

Một công thức cắt lưu lại các thiết lập của một nguyên công đã cắt tốt, để bạn có thể dùng lại chúng trên hình học khác. Nó chứa loại nguyên công, dao của nguyên công, mọi tham số (các chiều sâu, chiều sâu cắt mỗi lớp, lượng chạy dao, các cầu vật liệu giữ chi tiết, các đoạn vào và ra dao, các đoạn vào dao theo đường nghiêng) và vật liệu phôi đang áp dụng. Các công thức được lưu trong thư viện công thức riêng của bạn, không lưu trong tài liệu.

- **Lưu:** nhấp chuột phải vào một nguyên công trong khung Browser và chọn **Save as Cut Recipe**. Nhập **Recipe name** và nhấp **Save**. Nếu tên đã có trong thư viện, chương trình sẽ hỏi trước khi thay thế công thức cắt đó.
- **Áp dụng:** nhấp chuột phải vào hàng **Operations** và chọn **Apply Cut Recipe…**. Chọn một công thức cắt, rồi nhấp **Apply to Current Pick** để thêm nguyên công trên mô hình hoặc hình học mà bạn đã chọn trước khi mở danh sách, hoặc **Apply to Stock** (áp dụng cho phôi). Nguyên công mới là một bước hoàn tác và chưa được tạo đường chạy dao cho đến khi bạn tạo nó.

Một công thức bị từ chối, kèm thông báo nêu tên công thức, khi dao của nó không còn trong tài liệu, hoặc khi vật liệu của nó không phải là vật liệu đang áp dụng; mọi phép kiểm tra đối với một nguyên công mới cũng được áp dụng. Qua MCP, `save_cut_recipe`, `list_cut_recipes` và `apply_cut_recipe` làm việc tương tự. Trong cửa sổ đang mở, `save_cut_recipe`, `rename_cut_recipe` hoặc `delete_cut_recipe` của một tác tử sẽ chờ bạn cho phép ghi tệp.

Công thức này không giống với dữ liệu cắt của dao tia nước hoặc dao laser (theo từng vật liệu và độ dày) trên trang [Máy](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Tạo đường chạy dao

{{ <icon name="act-generate" /> }} **Generate** tính đường chạy dao và kiểm tra nó. Một nguyên công có thể ở một trong ba trạng thái (thể hiện bằng biểu tượng của nó trong khung Browser):

- {{ <icon name="badge-never" /> }} **Never generated:** (chưa từng được tạo) nguyên công chưa từng được tạo đường chạy dao.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** (cần tạo lại) một thứ mà nó phụ thuộc vào (mô hình, phôi, dao, gốc tọa độ phôi hoặc thiết lập của chính nó) đã thay đổi kể từ khi nó được tạo. Hãy tạo lại.
- {{ <icon name="badge-ok" /> }} **Up to date:** (đã cập nhật) đường chạy dao lưu trong bộ nhớ đệm khớp với các dữ liệu đầu vào của nó.

Trong ứng dụng máy tính, đường chạy dao được tạo ở chế độ nền. Trong khi nó chạy, một thẻ ở giữa phía trên của khung nhìn hiển thị **Tạo đường chạy dao** cùng tên nguyên công, "(2 of 5)" khi còn các nguyên công khác đang chờ đến lượt, số giây đã chạy, một thanh tiến trình và nút **Cancel generation**. Thẻ biến mất khi đường chạy dao đã tạo xong, khi việc tạo bị từ chối (lý do vẫn nằm trong thẻ **Issues**), hoặc khi bạn hủy. Việc hủy giữ lại đường chạy dao cũ và bỏ các nguyên công đang chờ.

Trong lúc đó cửa sổ vẫn dùng được: bạn có thể xoay khung nhìn, chọn và chỉnh sửa. Nếu bạn chỉnh sửa, hoàn tác hoặc xóa nguyên công trong khi nó đang được tạo, kết quả của nó bị loại bỏ và một thông báo yêu cầu bạn tạo lại, nhờ đó kết quả cũ không bao giờ ghi đè lên thiết lập mới hơn. **Regenerate all stale** dùng cùng tiến trình nền và thẻ tiến trình đó. Cả loạt được đưa vào thành một bước có thể hoàn tác. **Cancel generation** dừng cả loạt mà không thay thế các đường chạy dao cũ. Một lệnh Generate đơn lẻ mà bạn khởi chạy trong lúc đó sẽ chờ đến khi cả loạt kết thúc.

Khi CamCraft không thể tính được đường chạy dao an toàn cho một phần nào đó của một nguyên công {{ <icon name="badge-warning" /> }}, nó không đưa cho bạn một đường chạy dao dở dang hoặc phỏng đoán: việc tạo dừng lại với một thông báo nêu tên thiết lập hoặc hình học gây lỗi. Các chuyển động mà phép kiểm tra đánh dấu là không an toàn được đánh dấu trong khung nhìn, và thông báo có nêu một vị trí thì có thể nhấp vào để đưa vị trí đó vào khung nhìn.

### Trạng thái thất bại, tiến trình và hủy

Một lần tạo bị từ chối dẫn đến trạng thái thứ tư, **Failed**: nguyên công lưu lý do và vị trí, hiển thị lý do tại nơi nó hiển thị trạng thái của nguyên công, và không bao giờ được xuất qua bộ hậu xử lý. Xem [Đọc thông báo từ chối](@/guide/reference/refusals.md) để biết cách xóa trạng thái này.

Trong khi một tác vụ đang chạy, trang nguyên công và thẻ tiến trình cho biết nó đã đi được đến đâu. Nguyên công 3D hiển thị phần trăm, hoặc "step 7" (bước) khi chỉ đếm được số bước. Nguyên công 2D không hiển thị phần trăm: thẻ ở phía trên khung nhìn hiển thị nguyên công, số giây đã chạy và một thanh trống, còn dòng trạng thái của trang nguyên công chỉ ghi "Generating". Thanh chỉ được lấp đầy, và phần trăm chỉ hiện ra, khi bộ tạo đường chạy dao biết tổng khối lượng của nó. Phần trăm không bao giờ lùi lại, và chỉ hiện 100 % khi đường chạy dao đã tạo xong.

**Cancel generation** trên lớp phủ dừng tiến trình nền ở điểm kiểm tra tiếp theo của nó. Một tác vụ bị hủy không ghi đường chạy dao nào và không ghi mục lịch sử nào, nên một nguyên công chưa từng được tạo thì vẫn như vậy, còn đường chạy dao cũ vẫn giữ nguyên trạng thái riêng của nó, còn hiện hành hoặc đã cũ. Việc hủy cũng xóa các tác vụ đang chờ trong hàng đợi và một lượt Regenerate All. Bộ tạo đường chạy dao 2D chỉ được dừng tại hai điểm kiểm tra của nó: lệnh hủy sau điểm thứ hai sẽ bỏ kết quả, nhưng phép tính có thể vẫn chạy cho xong ở chế độ nền. Các vấn đề chưa giải quyết của một nguyên công, kể cả nguyên công thất bại, cũng hiển thị trên [Thẻ Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Kiểm tra

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} khi đang ẩn) hiển thị cùng lúc mọi đường chạy dao đã lưu trong bộ nhớ đệm.
- {{ <icon name="act-simulate" /> }} **Simulate** chạy mô phỏng chương trình trên phôi. Thẻ phát lại ở phía dưới khung nhìn có nút lùi, phát hoặc tạm dừng và tiến, một dòng thời gian với mỗi nguyên công là một đoạn có tên, thời gian, tốc độ, và **Stop** để thoát mô phỏng. Nhấp hoặc kéo trên dòng thời gian để di chuyển đầu phát; nhấp vào tên một nguyên công để đến điểm bắt đầu của nó. Giữ chuột trên phần của một nguyên công trên dòng thời gian để đọc tên, thời gian, điểm bắt đầu và điểm kết thúc của nó. Thời gian của tất cả các nguyên công cộng lại bằng tổng thời gian. Dòng thời gian không tính việc thay dao, tạm dừng hoặc đổi gá đặt. Đây là thời gian mô phỏng: chúng dùng các tốc độ của máy, và đoạn chạy dao nhanh đến một nguyên công được tính vào nguyên công đó. Chúng khác với các ước tính trên danh sách dao, trang nguyên công, phiếu công nghệ và trong MCP, là những nơi tính đường chạy dao riêng của từng nguyên công với tốc độ chạy dao nhanh 100 mm/s và cộng thêm 20 s cho mỗi lần thay dao. Trong cửa sổ quá thấp không đủ chỗ cho thẻ, Pause và Stop vẫn nằm trong một dải nhỏ ở góc dưới bên phải khung nhìn. **Next op** (Page Down) và **Previous op** (Page Up) tạm dừng phát lại tại điểm bắt đầu của một nguyên công, với phôi ở trạng thái mà các nguyên công trước đó để lại. Phần hiển thị thông tin nêu tên nguyên công và con dao đang cắt, kèm số T của nó. Một vạch mảnh trên dòng thời gian đánh dấu mỗi lần thay dao, và chú giải của mỗi đoạn cho biết số T của nguyên công đó. Khi cửa sổ quá thấp không đủ chỗ cho các nút điều khiển phát lại, một dải nhỏ ở góc dưới bên phải khung nhìn vẫn giữ **Pause** (hoặc **Play**) và **Stop**, nên bạn luôn có thể dừng phát lại.
- {{ <icon name="tree-stock" /> }} **Deviate** so sánh phôi đã gia công với mô hình và tô màu những chỗ còn sót vật liệu hoặc những chỗ chương trình đã cắt lẹm vào chi tiết. **Frame rest** và **Frame gouge** đưa khung nhìn đến vị trí tệ nhất của từng loại.

Các loại nguyên công đa trục, Probe, Plasma Profile, Waterjet Profile, Laser Profile và các loại EDM (Wire Contour, Sinker Burn, Sinker Side Burn) đều có tài liệu tham khảo riêng, gồm các thiết lập, giá trị mặc định và những lần từ chối thường gặp: [Nguyên công đa trục](@/guide/multi-axis/operations-multiaxis.md), [Đo dò](@/guide/operations/operations-probing.md), [Cắt plasma](@/guide/operations/operations-plasma.md), [Cắt tia nước](@/guide/operations/operations-waterjet.md), [Cắt laser](@/guide/operations/operations-laser.md) và [EDM cắt dây và EDM xung định hình](@/guide/operations/operations-edm.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

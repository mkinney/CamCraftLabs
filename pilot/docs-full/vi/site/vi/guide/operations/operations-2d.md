+++
title = "Nguyên công phay 2D"
description = "Mỗi loại nguyên công phay 2D và gia công lỗ có một mục riêng: nó dùng để làm gì, các thiết lập chính và giá trị mặc định, nó chọn gì, và những lần từ chối bạn dễ gặp nhất."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham khảo cho các loại nguyên công trong nhóm **Milling 2D** và **Drilling** trên dải lệnh [nguyên công](@/guide/operations/_index.md) (xem [Đo dò](@/guide/operations/operations-probing.md) về Probe). Về bản thân các tab và một cú nhấp chọn gì, hãy xem trang đó; về ý nghĩa chung của một lần từ chối, xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), lượng chạy dao tính bằng mm/min (in/min). Các giá trị mặc định dưới đây là giá trị ban đầu của một nguyên công vừa được tạo: lượng chạy dao 1200, lượng chạy dao khi ăn dao dọc trục 300, bật phay thuận, chiều cao an toàn (clearance) 25 phía trên mặt trên của phôi, mặt trên tại đỉnh mô hình, đáy tại đáy mô hình, chiều sâu cắt mỗi lớp 5, bước dịch dao ngang 3 và, với loại nguyên công nào có, mặt phẳng lùi dao cao hơn mặt trên của phôi 10. Nguyên công được đổi loại vẫn giữ các số mà nó đã có. Pocket, 2D Adaptive và 2D Offset đặt kích thước đường xoắn ốc vào dao bằng 0.4 x bán kính dao khi được tạo cùng với một con dao.

Mỗi loại nguyên công đều kiểm tra dao của mình. Phay mặt đầu (Face), biên dạng (Contour), phay hốc (Pocket), thích ứng (Adaptive), Offset, rãnh (Slot), rãnh phay trochoidal (Trochoidal slot), Circular và phay lỗ (Bore) cắt bằng dao phay ngón đáy phẳng hoặc dao phay góc R; rãnh (Slot) có **Floor radius** (rãnh đáy tròn) cắt bằng dao phay ngón đầu cầu; chạy theo đường cong (Trace) và khắc (Engrave) dùng được mọi dao phay hoặc dao côn; V-Carve chỉ dùng dao vát mép (mũi V); Slot Undercut chỉ dùng dao phay rãnh chữ T, dao phay rãnh then, dao đuôi én hoặc dao lollipop. Dao sai loại bị từ chối và thông báo nêu đích danh dao đó ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), còn với tài liệu không có dao phù hợp, thông báo yêu cầu thêm một dao vào thư viện dao.

Dùng Ctrl+click để tạo một lựa chọn feature từ nhiều cạnh. CamCraft chấp nhận cạnh đầu tiên ngay cả khi riêng cạnh đó không xác định được một vùng; **Generate** kiểm tra lựa chọn đã hoàn chỉnh. Hàng Boundary đang chờ chọn sẽ nhận bề mặt và cạnh, bất kể chế độ chọn trên thanh công cụ. Đường biên hở của nó có thể chứa các chuỗi riêng biệt, giữ lại vùng nằm giữa chúng. Các chuỗi cắt nhau, chạm nhau hoặc không rõ ràng bị từ chối; biên dạng (Contour) vẫn chỉ chạy theo một chuỗi biên hở. Đường biên Include và Exclude phải luôn khép kín. Đường biên Include hoặc Exclude cũng có thể là một chuỗi khép kín hoặc cả một lớp của bản phác thảo DXF đã đặt. Chuỗi hở ở đó bị từ chối và thông báo nêu đích danh chuỗi đó ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Đường biên hoặc giới hạn đường chạy dao, hoặc bị từ chối. Trên một nguyên công phá vùng như 2D Pocket (phay hốc), một Include nằm hoàn toàn bên trong vùng đã được gia công thì "adds no area, so it limits nothing" (không thêm vùng nào nên không giới hạn gì) và bị từ chối khi bạn tạo đường chạy dao, thông báo từ chối có nêu đích danh nó: để giữ đường cắt bên trong vòng đó, hãy đặt nó làm **Boundary**. Đường biên mà khi nhìn dọc theo trục dao của nguyên công chỉ thấy cạnh của nó thì không bao vùng nào theo hướng đó, và bị từ chối ngay khi bạn đặt nó. Đường chạy dao được lưu trước khi có quy tắc này sẽ hiện **Stale** một lần rồi được tạo lại.

Trên **Geometry > Boundary > Tool**, **Inside boundary offset** dịch cạnh hoặc vòng cạnh của bề mặt đã chọn trước khi áp dụng đường bao giới hạn dao: giá trị dương mở rộng vùng ra ngoài, giá trị âm thu nhỏ vùng. **Outside boundary offset** chỉ dịch giới hạn phía phôi của một đường biên hở; cạnh đã chọn giữ nguyên vị trí. Ví dụ, Outside boundary offset -2 mm kéo các lượt chạy trong khoảng không vào trong 2 mm mà không dịch cạnh phía chi tiết. Vùng khép kín không có phía ngoài, nên thiết lập đó không có tác dụng ở đấy. Các đường biên cắt nhau hoặc không rõ ràng vẫn bị từ chối; hãy sửa lại các đối tượng chọn thay vì thêm offset.

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

<a id="dxf-profiles"></a>

## Biên dạng DXF

Biên dạng DXF thuộc về phôi của một gá đặt; nó không phải là mô hình khối đặc. Xem [Đặt một biên dạng DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Nguyên công 2D có thể chỉ định biên dạng này làm nguồn. **2D Contour (biên dạng), 2D Chamfer (vát mép), Trace (chạy theo đường cong), Engrave (khắc), Slot (rãnh), Trochoidal slot (rãnh phay trochoidal), 2D Pocket (phay hốc), 2D Adaptive (thích ứng) và 2D Offset tạo đường chạy dao từ các chuỗi hoặc lớp đã chọn.** Các loại 2D khác, kể cả Face (phay mặt đầu), bị từ chối, thông báo nêu đích danh loại đó, và không để lại đường chạy dao nào. 2D Contour, 2D Chamfer, Trace và Engrave cũng tạo được đường chạy dao từ cả một biên dạng. Chamfer (vát mép) yêu cầu các chuỗi vẽ khép kín: bản vẽ hở không cho biết phía nào là vật liệu. Để vát mép một cạnh hở của chi tiết, hãy chọn cạnh đó trên mô hình; cạnh hở trên mô hình lấy phía của nó từ thành nằm bên dưới. Contour (biên dạng), Trace và Engrave (khắc) cũng hỗ trợ chuỗi hở, kèm các hạn chế riêng. Cả một biên dạng bị từ chối khi làm nguồn cho 2D Pocket (phay hốc), Adaptive (thích ứng) và Offset. Thay vào đó, hãy chọn các chuỗi khép kín cần gia công hoặc một lớp. Slot (rãnh) và Trochoidal slot (rãnh phay trochoidal) yêu cầu chọn một đường bao rãnh hoặc một đường tâm, không phải cả biên dạng. Một nguyên công cắt một chuỗi: hãy tạo một nguyên công cho mỗi rãnh của một lớp. Đường tâm có thể thẳng hoặc cong (đoạn thẳng và cung tiếp tuyến, xem phần Slot bên dưới). Chuỗi khép kín luôn được hiểu là đường bao rãnh, không bao giờ là đường tâm. Wire Contour, nằm ngoài nhóm phay, hỗ trợ một chuỗi khép kín đã chọn, tùy theo các kiểm tra về dây và phôi của nó. Biên dạng không có đỉnh hay đáy mô hình: hãy dùng tham chiếu chiều cao theo phôi hoặc cố định. Các nguyên công 3+2 nghiêng trên biên dạng bị từ chối.

Với [2D Chamfer (vát mép)](#2d-chamfer), một chuỗi vẽ không cho phép vát cạnh một chi tiết được giữ lại. Phép kiểm tra chồng lấn trên toàn bộ lựa chọn dùng các vùng được lấy mẫu, với mức dung sai cho đường cong và lưới được mô tả bên dưới. Đây không phải là phép kiểm tra giao nhau chính xác trên các đường cong gốc. Các chuỗi trùng nhau và các chuỗi lồng nhau có chung đường biên cũng bị từ chối. Các kiểm tra này được áp dụng trước khi tạo đường chạy dao, ở mọi giá trị offset mũi dao và mọi phía vật liệu, kể cả Auto. Các vùng lấy mẫu tách rời, lồng hẳn vào nhau, chạm cạnh hoặc chạm điểm vẫn hợp lệ, tùy theo các kiểm tra về phía, dao và khoảng hở offset bên dưới. Các đường cong lồng nhau về mặt giải tích nhưng gần nhau hơn sai số lấy mẫu có thể có đường biên lấy mẫu cắt nhau và bị từ chối. Sai lệch rất nhỏ do lưới lấy mẫu cũng có thể biến một chỗ chạm thật thành lỗi từ chối vì đường biên trùng nhau; không có gì bảo đảm rằng mọi chỗ chạm thật hoặc mọi đường cong lồng nhau đều tạo được đường chạy dao.

## Lượng dư phôi ở đáy (Floor stock)

Trên **Heights** trong **Face**, **Biên dạng 2D (Contour)** hoặc **Phay hốc 2D (Pocket)**, đặt **Lượng dư phôi ở đáy (Floor stock)** để điều chỉnh tầng cắt cuối cùng. Giá trị dương để lại vật liệu phía trên **Bottom Z** hoặc **Cut Z**. Giá trị âm cắt xuống dưới chiều cao đó ở nơi các kiểm tra chi tiết, phôi và đồ gá cho phép. Khi giá trị bằng không, các tầng cắt thông thường được giữ nguyên. **Stock to leave** vẫn đặt lượng dư hướng tâm trên thành. CamCraft từ chối tầng cuối nằm ngang bằng hoặc cao hơn **Top Z** của nguyên công. Với lượng dư **Face** khác không, hãy bật **Stage down to Cut Z** và đặt **Top Z** cùng **Stepdown**. **Top Z** cho CamCraft một giới hạn rõ ràng cho đường cắt cuối. Với **Face** một mặt phẳng mà không có **Top Z**, hãy để **Lượng dư phôi ở đáy (Floor stock)** bằng không.

Các dự án cũ và công thức cắt không lưu **Lượng dư phôi ở đáy (Floor stock)** được nạp với giá trị không. Thư viện có chứa bất kỳ lượng dư nào khác số không thì dùng công thức cắt phiên bản 2. CamCraft phiên bản cũ hơn từ chối cả thư viện chừng nào trong đó còn công thức có lượng dư khác số không. Thư viện chỉ có các lượng dư bằng số không thì dùng phiên bản 1.

## Phay mặt đầu (Face)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Hình chiếu từ trên xuống của các lượt khỏa mặt song song ngang qua mặt trên của phôi.](../../../operation-paths.svg#Face)

**Công dụng:** cắt bỏ phôi phía trên chi tiết, thường là nguyên công đầu tiên. Một nguyên công phay mặt đầu (Face) mới cắt theo từng bậc từ mặt trên của phôi xuống đến đỉnh chi tiết. Điểm bắt đầu và điểm ra dao là **Automatic**. Trong nhóm **Geometry** đang mở, **Pick start** hoặc **Pick exit** rồi một cú nhấp vào chi tiết hoặc phôi sẽ ghi điểm đó; bộ tạo đường chạy dao bắt điểm vào một góc của bề mặt. **Type X Y** bắt đầu từ góc tự động. Hãy chọn nguyên công này thay vì phay hốc khi vùng cần phá là toàn bộ mặt trên của phôi, không phải một vùng bên trong chi tiết.

**Đối tượng chọn:** không cần chọn gì. Mặc định, nguyên công phay mặt toàn bộ đường bao phôi (bề mặt trên); các đối tượng chọn sẽ giới hạn nó vào một vùng nhỏ hơn.

Khi bạn chọn một bề mặt, bảng chú giải chiều cao trong khung nhìn hiển thị hàng **Picked face** dưới **Cut**: chiều cao của bề mặt và phôi phía trên nó. Hàng này không thay đổi chiều cao nào. Nếu đối tượng chọn không cho ra mặt phẳng, hàng này cho biết lý do và cần chọn gì thay thế. Ví dụ, một "open body" (thân hở) có lỗ thủng trong lưới của nó: hãy sửa lưới, hoặc chọn một bề mặt của thân kín. Trong khung nhìn hẹp, hàng này dùng hai dòng, hoặc chỉ hiển thị chiều cao hay nguyên nhân.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Cut Z | đỉnh mô hình + 0 (mặt trên phôi + 0 khi chưa nạp chi tiết nào) |
| Chiều cao | Cắt theo từng bậc xuống Cut Z (Top Z, chiều sâu cắt Stepdown) | bật: Top Z để trống (tính từ mặt trên phôi), chiều sâu cắt (Stepdown) 0.5 mm |
| Chiều cao | Lượng dư phôi ở đáy (Floor stock) | 0 |
| Số lượt chạy dao | Bước dịch dao ngang (khoảng cách theo Y) | 3 |
| Số lượt chạy dao | Lỗ (Holes) | Lift over (nhấc dao vượt qua) (hoặc Cut across air, lift over islands: cắt ngang qua khoảng trống, nhấc dao vượt qua đảo; Cut straight through: cắt thẳng ngang qua) |
| Số lượt chạy dao | Lượt chạy dao bắt đầu tại (Pass starts at) | Auto, không được dùng: các hàng chạy từ cạnh này sang cạnh kia, nên không có thứ tự từ trong ra hay từ ngoài vào |

Trên **Passes**, bật **Arc turns at row ends** để bo tròn các đoạn quay đầu giữa các hàng khỏa mặt. Với **Arc radius = half the row spacing**, đoạn quay đầu là một nửa đường tròn ở nơi đủ chỗ. Để đặt **Arc radius** nhỏ hơn, hãy bỏ chọn ô đó. Ở nơi có đủ chỗ, CamCraft nối hai cung một phần tư bằng một đoạn chạy thẳng bên ngoài vùng khỏa mặt.

**Do not touch** nằm trên **Geometry > Boundary > Boundaries**. Chọn **Pick protected**, chọn các bề mặt hoặc chuỗi cạnh của mô hình, rồi chọn **Done** và **Apply**. **Clearance** thêm khoảng hở quanh toàn bộ cụm dao (rãnh xoắn, chuôi dao và đầu kẹp dao). Các hàng khỏa mặt dừng trước các đối tượng được bảo vệ khi mọi tầng vẫn còn khoảng trống an toàn; vật liệu ở đó không được phay mặt. Khi một đối tượng được bảo vệ chặn một hoặc nhiều tầng khỏa mặt phía dưới, khiến bề mặt sẽ dừng ở phía trên **Cut Z**, CamCraft từ chối nguyên công và nêu đích danh đối tượng đó (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), thay vì dừng sớm mà chỉ kèm một ghi chú. Khi không tầng nào có khoảng trống an toàn để khỏa mặt, CamCraft từ chối với thông báo `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Các đối tượng được bảo vệ vẫn được tô sáng trong khi nguyên công đang được chọn.

**Bước dịch dao ngang lớn nhất.** Nguyên công phay mặt đầu (Face) từ chối bước dịch dao ngang lớn hơn bề rộng mà dao của nó cắt sạch được trong một hàng: khi đó một gân sẽ còn sót lại giữa hai hàng. Dao phay ngón cắt sạch bề rộng bằng đường kính của nó. Dao phay góc R cắt sạch phần đáy phẳng của nó, tức đường kính trừ hai lần bán kính góc: dao phay góc R 10 mm có bán kính góc 1 mm cho phép tối đa 8 mm. Dao phay mặt đầu gắn mảnh cắt cắt sạch bề rộng bằng đường kính cắt tại đầu dao (DC) trừ hai lần bán kính mũi dao, chứ không phải đường kính lớn hơn ở đỉnh phần cắt của nó: dao 45 độ có DC 50 và mũi dao 0.8 mm cho phép tối đa 48.4 mm. Nguyên công Face mới bắt đầu ở 3 mm với mọi dao, vì vậy hãy đặt bước dịch dao ngang nhỏ hơn cho dao phay ngón 2 mm. Bề mặt chỉ cần một hàng thì không dùng đến giá trị bước dịch dao ngang.

**Những chỗ phần đáy phẳng không với tới.** Dao phay góc R hoặc dao phay có góc nghiêng lưỡi cắt để lại vật liệu phía trên Cut Z ở những chỗ phần đáy phẳng của nó không với tới: dọc theo thành, dọc theo các cạnh của một bề mặt rộng hơn phần đáy phẳng mà chỉ cần một hàng, và bên cạnh một lỗ được bắc ngang. Khi đó nguyên công ở trạng thái incomplete (chưa hoàn tất), và ghi chú của nó cho biết kích thước: bề rộng của một dải, chiều cao và bề rộng của một gờ ở góc, hoặc diện tích bên cạnh các lỗ. Dao phay ngón đầu phẳng không để lại gờ như vậy.

**Các thông báo từ chối thường gặp:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (bước dịch dao ngang để lại các dải mà dao không với tới được); "staged facing needs a positive stepdown" (khỏa mặt theo tầng cần chiều sâu cắt dương); "Top Z (first cut level) is below Cut Z" (Top Z, mức cắt đầu tiên, thấp hơn Cut Z); "clearance plane not above the first cut level" (mặt phẳng an toàn không nằm trên mức cắt đầu tiên); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (không thể gia công mặt đầu xuống đến Cut Z mà vẫn tránh được các đối tượng 'Do not touch' được bảo vệ).

<a id="2d-contour"></a>

## Biên dạng 2D (Contour)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Hình chiếu từ trên của một biên dạng offset chạy quanh một thành.](../../../operation-paths.svg#Contour)

**Dùng cho:** một thành, trong hoặc ngoài, được chạy theo một loạt cao độ: biên dạng, vấu lồi và lỗ tròn. Hãy chọn nguyên công này thay cho phay hốc khi chỉ cần cắt thành.

**Đối tượng chọn:** các bề mặt hoặc chuỗi cạnh kín làm thành; có thể thêm một chuỗi hở làm đường biên hở.

**Trang Contour.** 2D Contour có một trang một cột, không chia thẻ. Dải trạng thái ở trên cùng hiển thị một từ trạng thái: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** hoặc **Blocked**. Bên dưới là sáu nhóm thu gọn được chứa các thiết lập: **Tool and cutting data** (dao và chế độ cắt), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** và **Accuracy and output**. Nhóm đang thu gọn hiển thị tóm tắt các giá trị trên một dòng, và nhóm có vấn đề hiển thị dấu cảnh báo. Mỗi hàng cao độ (**Clearance**, **Retract** (lùi dao), **Top**, **Bottom**) hiển thị kết quả ngay bên dưới dưới dạng giá trị Z trong gốc tọa độ phôi của gá đặt; khi không thể xác định Z theo gốc tọa độ phôi (WCS bị xoay, bị lật hoặc ở trạng thái chi tiết nằm trong trục chính), hàng đó hiển thị Z toàn cục và nêu lý do. **Generate**, **Apply** và **Close** nằm ở chân trang; **Rename**, **Clear toolpath**, **Discard edits** và **Delete operation** nằm trong menu more của trang.

**Finish in this operation** (nhóm Passes) cắt một trình tự gia công tinh sau lượt gia công thô. Khi tắt, nguyên công không có bản ghi gia công tinh. Khi bật, nó bắt đầu với **Finish allowance** (`A`) là 0.25 mm (lượng vật liệu theo phương hướng tâm, nằm thêm bên trên **Stock to leave** `S`, mà các lượt gia công tinh sẽ cắt đi), **Finishing passes** (`N`) là 1 (từ 1 đến 64), và **Spring passes** là 0 (từ 0 đến 4).

- **Các dải hướng tâm:** dải gia công thô cắt tại `S + A`, mỗi lượt gia công tinh `i` (`1..=N`) cắt tại `S + A * ((N - i) / N)` sao cho lượt gia công tinh cuối cùng dừng tại `S`, và mỗi lượt tinh lặp chạy lại đường chạy dao cuối cùng trên thành tại `S`. Giá trị **Stock to leave** (`S`) cuối cùng được giữ lại trên thành và đáy. Ví dụ, `S = 0` mm, `A = 0.30` mm, `N = 2` và `1` lượt tinh lặp cho lượng dư của các dải là `0.30, 0.15, 0, 0` mm: dải gia công thô để lại `0.30` mm, lượt gia công tinh 1 để lại `0.15` mm, lượt gia công tinh 2 cắt đến `0` mm (`S`), và lượt tinh lặp chạy lại đường chạy dao trên thành ở `0` mm đó. Với `S = 0.10` mm và cùng `A`, `N` và lượt tinh lặp, lượng dư của mọi dải đều tăng thêm `0.10` mm (`0.40, 0.25, 0.10, 0.10`) và còn lại `0.10` mm lượng dư để lại trên phôi; lượng dư gia công tinh `A` là phần vật liệu nằm giữa dải gia công thô và `S`, không phải lượng dư cuối cùng trên phôi.
- **Finish feed** (tốc độ tiến dao tinh): khi được bật, **Override finish feed** (nhóm Tool) sao chép giá trị **Feed** hiện tại vào **Finish feed**, rồi giữ giá trị này độc lập với các lần sửa **Feed** sau đó; khi bỏ chọn, các lượt gia công tinh và lượt tinh lặp lại kế thừa **Feed** trở lại. Giá trị ghi đè vẫn được lưu trong nguyên công khi trình tự gia công tinh đang tắt.
- **Đường dẫn vào/ra, lùi dao và từ chối:** mọi dải đều dùng lại thiết lập đường dẫn vào/ra của nguyên công và lùi dao về mặt phẳng an toàn giữa các dải hướng tâm. Các hạn chế hiện có về bù bán kính dao (G41/G42) vẫn áp dụng, và nếu một dải về sau không thể cắt sạch, nguyên công bị từ chối kèm theo tên.
- **Khi nào dùng nguyên công riêng:** hãy dùng nguyên công gia công thô và nguyên công tinh riêng khi gia công tinh cần dao khác hoặc cách vào dao khác, và dùng một lượt tinh **Phay hốc 2D (Pocket)** riêng cho việc dọn hốc thay vì lặp lại đường chạy dao dọn vùng. Apply gửi các giá trị qua cùng thao tác chỉnh sửa có thể hoàn tác như MCP, và giá trị không hợp lệ bị từ chối kèm theo tên.

Với biên dạng DXF đã được đặt, mỗi chuỗi phác thảo hở có lựa chọn **Centerline** (đường tâm), **Left** hoặc **Right** trong **Per-chain overrides**. Left và Right đặt tâm dao cách chuỗi một khoảng bằng bán kính dao cộng **Stock to leave**. Đối tượng cơ bản đầu tiên theo thứ tự nhập thuộc chuỗi sẽ xác định hướng của chuỗi. Các đối tượng trực tiếp đứng trước các INSERT đã bung; các đối tượng riêng của một block đứng trước các INSERT lồng bên trong. Phép đối xứng gương được áp dụng trước lựa chọn này. Các đối tượng cơ bản có hướng lẫn lộn thì không có một hướng vẽ duy nhất, vì vậy hãy kiểm tra các điểm đầu mút được báo và bản xem trước. Left và Right dùng hướng đó sau khi áp dụng **Reverse**; thay đổi thiết lập phay thuận của nguyên công sẽ đổi chiều cắt, không đổi phía vật lý đã chọn. Centerline giữ nguyên cách chạy dao hiện có ngay trên chuỗi. Lựa chọn Left/Right tường minh được ưu tiên hơn thiết lập Side của nguyên công đối với chuỗi đó. Các chuỗi phác thảo kín vẫn giữ các lựa chọn Auto, Inside và Outside.

Chọn lại hình học hoặc đổi nguồn sẽ xóa các lựa chọn Left/Right được kế thừa của những chuỗi không còn được chọn; Undo khôi phục nguồn cùng với các lựa chọn của nó. Các hàng Inside/Outside hoặc Reverse cũ không hoạt động thì không có tác dụng. Một hàng Left/Right được cung cấp tường minh phải chỉ tên một chuỗi hở đang được chọn; nếu không, nó bị từ chối kèm theo tên, kể cả sau khi mở dự án. Nếu không đọc được biên dạng đã chọn, CamCraft giữ nguyên các lựa chọn của biên dạng đó và báo lỗi đọc thay vì âm thầm xóa chúng.

MCP dùng cùng thiết lập này trong `set_operation_geometry`: một lựa chọn `sketch_chain` có thể mang `"side":"left"` hoặc `"side":"right"`, kèm tùy chọn `"reverse":true`. Với đường tâm hở, hãy bỏ qua `side` hoặc đặt `null`. Với chuỗi phác thảo hở, `list_features` trả về `drawn_start` và `drawn_end` theo tọa độ toàn cục. Hãy chọn Left/Right theo hướng nhìn từ `drawn_start` về phía `drawn_end`, rồi áp dụng Reverse. Cả hai trường đều là null đối với chuỗi kín. Các trường cũ hơn `start` và `end` giữ nguyên thứ tự chuẩn cho các client hiện có và cho chuyển động không đổi trên đường tâm chưa đặt phía; chúng không cho biết hướng vẽ. Inside/Outside trên chuỗi hở và Left/Right trên chuỗi kín bị từ chối kèm theo tên chuỗi. Các lựa chọn theo từng chuỗi này không thay đổi các tùy chọn phía vật liệu của **Boundaries** và không áp dụng cho Vát mép 2D.

Chuỗi phác thảo có chọn phía mà tự chạm vào chính nó, chạy ngược lại trên đường cũ hoặc có đường offset bị gập sẽ bị từ chối kèm theo tên chuỗi. Đường chạy chính, chuyển động ăn dao dọc trục, đường dẫn vào/ra và phần kéo dài đường dẫn của nó phải cách các thành kín đã chọn và các thành hở có chọn phía, tại chiều sâu cắt, ít nhất một khoảng bằng bán kính dao cộng **Stock to leave**. Mức cho phép sượt là giá trị nhỏ hơn giữa 0.01 mm và một nửa khoảng offset đó; tiếp xúc thực sự vẫn bị từ chối. Đường dẫn vào/ra cắt ngang một nhánh khác của thành đó sẽ bị từ chối, kể cả với công việc chỉ có phôi. Đường chạy dao của chuỗi kín cũng được kiểm tra với các thành hở có chọn phía, kể cả cao độ đỉnh nguồn của chúng khi được đưa vào đường cắt. Thông báo từ chối nêu tên thành và chuỗi đang được cắt, hoặc cho biết đó là một nhóm khi nhiều vòng kín được cắt trong một lượt. Các đường tâm hở chưa đặt phía không phải là thành và giữ nguyên chuyển động đã yêu cầu, nhưng đường cắt cuối của chúng cũng phải tránh được thành có chọn phía trong cùng nguyên công. Hãy dùng một nguyên công đường tâm riêng nếu cố ý cắt ngang qua. Khi không có chuỗi hở có chọn phía, hành vi hiện có không thay đổi. Các đường tâm chưa đặt phía cũng giữ nguyên các thông báo từ chối hiện có. Tabs (cầu giữ chi tiết) và điểm chọn bắt đầu/ra dao trên nguồn cũng bị từ chối đối với đường chạy đó. Các kiểm tra hiện có cho chuỗi hở về bù dao tại bộ điều khiển CNC (control) và bù mòn dao (wear) vẫn áp dụng; đường dẫn vào/ra, các mức chiều sâu, cách vào dao và đoạn nối giữ nguyên hành vi hiện có. Hãy kiểm tra bản xem trước và đường chạy dao đã tạo trước khi hậu xử lý.

Các kiểm tra thành được bổ sung này dùng phép xấp xỉ bằng dây cung, không dùng khoảng cách chính xác đến đường cong. Cung CL yêu cầu độ võng dây cung 0.001 mm; các mẫu lấy trên chuỗi DXF yêu cầu 0.0001-0.0005 mm, tùy theo dung sai của nguyên công. Mỗi bộ lấy mẫu giới hạn một cung ở tối đa 1024 đoạn. Khi đạt được các mức sai số yêu cầu đó, khoảng hở thực tế có thể nhỏ hơn kết quả lấy mẫu khoảng 0.0015 mm, ngoài mức cho phép sượt. Với cung rất lớn, giới hạn của bộ lấy mẫu có thể làm các dây cung kém chính xác hơn. Khi đó phép kiểm tra đòi hỏi khoảng hở lớn hơn, nên giới hạn trên vẫn đúng. Cung vào dao thẳng đứng (XZ hoặc YZ) có thể bị từ chối khi ở ngay phía trên vật liệu, trong phạm vi hai lần sai số dây cung của chính nó. Nếu các dây cung của một chuỗi hở có chọn phía sai lệch quá lớn, không thể kiểm tra đường chạy của chính nó, thì chuỗi đó bị từ chối kèm theo tên. Hãy chia đường cong đó thành các cung ngắn hơn. Chuỗi kín không bị từ chối chỉ vì lý do này, mà chỉ khi một đường cắt có chọn phía đi đến gần nó.

Việc thay đổi hình học đã nhập, các lớp hoặc thứ tự vẽ trong bản vẽ nguồn sẽ làm nguyên công có chuỗi Left/Right trở nên lỗi thời. Điều này bao gồm cả những chuỗi bạn không chọn, và cả những thay đổi vẫn giữ nguyên mọi ID chuỗi. Hãy tạo lại nguyên công.

Khi có **Do not touch**, bản xem trước vẫn hiển thị đường chạy danh nghĩa. Nó đọc các đối tượng được bảo vệ để khớp với quyết định của bước tạo đường chạy dao; Generate kiểm tra đường chạy dao cắt còn lại sau khi các vùng được bảo vệ cắt xén nó. Trong gá đặt có gốc tọa độ phôi bị nghiêng, bản xem trước có thể hiển thị một đường chạy mà Generate từ chối.

| Nhóm | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Side | Auto (Inside, Outside); Auto có thể được xác định thành Inside dựa trên các vòng đã chọn, và có thông báo điều đó |
| Chiều cao | Lùi dao (giữa các lượt chạy dao) | mặt trên phôi + 10 |
| Chiều cao | Chiều sâu cắt | 5 |
| Chiều cao | Lượng dư phôi ở đáy (Floor stock) | 0 |
| Số lượt chạy dao | Lượng dư | 0 |
| Số lượt chạy dao | Số cầu giữ / chiều rộng / chiều cao | 0 / 5 / 1 |
| Lead in / Lead out (vào dao / ra dao) | Vào dao/ra dao | Linear, chiều dài 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Ăn dao dọc trục, bán kính đường xoắn ốc 1 |
| Độ chính xác và đầu ra | Dung sai | 0.01 |

Cầu giữ không được cao hơn chiều sâu cắt. Khi bật cầu giữ, chiều cao cầu lớn hơn chiều sâu cắt (Top Z trừ Bottom Z) sẽ bị từ chối kèm thông báo nêu đích danh, ví dụ "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (chiều cao cầu giữ lớn hơn chiều sâu cắt), nhờ vậy bước nhảy qua cầu giữ không bao giờ có thể vượt lên quá mặt phẳng an toàn.

**Vị trí cầu giữ.** Theo mặc định, các cầu giữ được phân bố đều quanh mỗi vòng kín. Để đặt từng cầu giữ đúng nơi công việc cần, hãy khai báo vị trí của nó bằng một điểm X/Y trên mô hình: trên MCP là `edit_operation` với `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (số lượng phải bằng số vị trí); tệp dự án lưu chúng dưới `picks.tabs`, và tệp như vậy được lưu ở phiên bản 104 để CamCraft cũ hơn từ chối tệp thay vì chia đều các cầu giữ. Hiện tại trang Contour chỉ hiển thị số cầu giữ. Mỗi vị trí thuộc về vòng kín gần nó nhất - hãy chọn trên thành hoặc cạnh thành, trong phạm vi một lần rưỡi đường kính dao cộng với lượng dư tính từ đường chạy dao - và một cầu giữ được đặt tâm tại đó. Mọi vòng mà chế độ theo số lượng cầu giữ sẽ đặt cầu - mỗi vòng được cắt xuống dưới đỉnh cầu giữ, còn với nguyên công biên dạng toàn mô hình là các vòng của mọi dải chiều sâu - đều cần ít nhất một vị trí: vòng không có vị trí nào có thể làm chi tiết bị cắt rời, nên nguyên công biên dạng bị từ chối và vị trí báo trong thông báo từ chối đánh dấu vòng đó. Chỉ vòng không đặt vừa cầu giữ nào mới được để nguyên toàn bộ dưới đỉnh cầu giữ, giống như khi dùng số lượng cầu giữ. Thông báo từ chối gọi cầu giữ theo số thứ tự của nó trong danh sách. Cầu giữ này tuân theo cùng quy tắc như cầu giữ đặt theo số lượng: một đoạn bằng chiều rộng cầu cộng đường kính dao được để lại không cắt dưới đỉnh cầu giữ, rộng hơn ở nơi góc hoặc đoạn vào/ra dao đòi hỏi để giữ đủ chiều rộng, và không bao giờ bị dời đi. Vị trí mà quy tắc này không thể đáp ứng sẽ bị từ chối kèm thông báo nêu đích danh và không có gì được cắt: nằm ngoài mọi vòng, hai cầu giữ chồng lên nhau hoặc nhập thành một, cầu giữ dài hơn vòng của nó, vòng không được cắt xuống dưới đỉnh cầu giữ, cầu giữ bị một đường cắt khác cắt lẹm vào. Hiện tại, điểm bắt đầu dùng cùng với các vị trí đã khai báo, biên dạng nghiêng (gia công 3+2), nguồn phác thảo DXF, các đoạn hở và các đối tượng **Do not touch** đều từ chối vị trí khai báo; việc chọn chúng trong khung nhìn và danh sách trên trang Contour sẽ có ở đợt phát triển tiếp theo.

**Side Auto trên vòng đã chọn** đọc chi tiết tại chính mức của vòng đó. Nó xét ngay dưới đỉnh và ngay trên đáy của khoảng chiều cao các đối tượng đã chọn, rồi xác định phía nào có vật liệu. Do đó, mép của lỗ kín (không thông) được cắt từ bên trong, mặc dù đáy lỗ lấp kín đường bao của chi tiết khi nhìn từ trên xuống. Nếu hai mức cho kết quả khác nhau, hoặc cả hai phía đều có vật liệu, Auto từ chối kèm thông báo nêu đích danh: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside" (Side Auto không xác định được phía nào của vòng đã chọn có vật liệu; hãy đặt Side là Inside hoặc Outside). Khi đó hãy tự đặt Side. Nếu không mức nào cho thấy có vật liệu ở phía nào (chi tiết dạng tấm), đường bao của chi tiết sẽ quyết định.

Vòng đã chọn mà phía được chọn nằm trong chi tiết ở mọi mức cũng bị từ chối, thay vì chỉ cắt mặt phẳng trên cùng trong khoảng không. Ví dụ, chọn Outside trên thành lỗ: thông báo nêu tên vòng, mặt trên chi tiết và cách khắc phục: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment" (dao ở phía ngoài vòng này nằm trong vật liệu chi tiết; nếu vòng bao quanh một lỗ, hãy đặt Side là Inside; nếu không, hãy kiểm tra đường bao giới hạn dao). Nguyên công Contour toàn mô hình không thay đổi. Ở nơi Contour toàn mô hình để lại phôi giữa các đường quét của hai đường bao, một ghi chú sẽ nêu vị trí và chiều cao ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off" (phôi còn lại giữa hai đường quét, biên dạng không dọn phần này, và thành mỏng tại đó có thể gãy rời)). Đường chạy dao vẫn như cũ; hãy dọn phần phôi đó bằng nguyên công phay hốc, hoặc kiểm tra xem thành có đứng vững được không.

Đoạn hở được chọn trên chi tiết sẽ cắt ở phía không có vật liệu của nó, dịch ra một khoảng bằng bán kính dao cộng lượng dư. Còn với đoạn được chọn trên phôi, **Side** chọn hướng dịch: Inside đi về phía phôi và Outside đi ra xa phôi. Auto đi ra xa chi tiết; chế độ này cần một chi tiết mà ở mọi mức đều xác định rõ được phía của nó. Phía không xác định rõ sẽ bị từ chối. Hãy kiểm tra đường chạy dao đã tạo trước khi xuất chương trình. CamCraft từ chối đoạn hở có phía không có vật liệu bị thay đổi hoặc có đường dịch cắt vào chi tiết cần giữ lại. Đoạn hở lấy nguồn từ chi tiết mà bên cạnh không có vật liệu của chi tiết thì vẫn chạy theo đường tâm, và ghi chú đường chạy dao cho biết điều đó.

Trên **Passes**, bật **Arc turns at corners** để bo tròn các góc ngoặt về phía không có vật liệu. Các góc ngoặt về phía chi tiết vẫn giữ sắc, và ghi chú đường chạy dao chỉ ra các góc đó. **Arc radius = tool radius** là thiết lập tự động. Bỏ chọn nó để nhập **Arc radius**.

Kiểu vào dao **Ramp** phía trong đi xuống dọc theo đoạn vào dao và vòng theo góc vào dao. Nếu không đặt góc vào dao thì góc là 3 độ, độc lập với góc của đoạn nối. Nếu không đủ chỗ cho đường nghiêng đó, đường chạy dao báo phương án thay thế của nó và dùng tốc độ tiến dao khi ăn dao dọc trục. Hãy đọc các ghi chú vào dao được tạo ra.

Trên biên dạng ngoài, **Ramp** cũng đi xuống từng mức dọc theo đoạn vào dao và vòng. **Helix** dùng cùng kiểu đường nghiêng đó, không phải quỹ đạo theo đường xoắn ốc; một ghi chú đường chạy dao giải thích việc thay thế này một lần. Mặc định **Plunge** không thay đổi. Ở nơi có cầu giữ tại mức đó, hoặc đoạn vào dao và vòng quá ngắn so với góc nghiêng, đường chạy dao thay bằng cách cắm dao xuống kiểu sượt qua (grazing dive) tại đoạn vào dao và nêu lý do. Hãy kiểm tra các ghi chú này và đường đi xuống được tạo ra. Điều này không bảo đảm có đường nghiêng giữa mọi vòng ở cùng một chiều sâu.

Kiểu vào dao **Arc** trên biên dạng ngoài đi xuống bên cạnh thành, theo một cung kết thúc theo hướng của đường cắt đầu tiên. Đoạn chạy dao nhanh dừng tại **Plunge height** phía trên mặt trên phôi (mặc định 2 mm), giống như các kiểu vào dao khác. Sau đó dao đi xuống điểm đầu của cung với tốc độ tiến dao khi ăn dao dọc trục. Toàn bộ cung chạy ở tốc độ tiến dao khi cắt, kể cả phần đầu dốc đứng của nó. Để cung chạy chậm hơn, hãy đặt **Entry feeds > Ramp / helix / arc feed**.

Đường nghiêng trên đoạn vào dao cong hoặc dạng cung nằm trong phần khoảng không của đoạn vào dao khi độ hạ xuống gói gọn được trong đó, và chỉ chạy trên vòng khi đoạn vào dao rỗng hoặc quá ngắn. Các nhánh cung của đường nghiêng được ghi thành cung xoắn ốc theo dung sai của nguyên công, không phải thành nhiều dây cung thẳng ngắn; góc nghiêng được giữ đúng trên cả hai. Cách này thay cho đường nghiêng trước đây chạy tiếp vào tới thành.

Với bù dao trên bộ điều khiển hoặc bù mòn dao (**In control (G41/G42)** hoặc **Wear (G41/G42)** trong **Accuracy and output > Cutter compensation > Compensation**), kiểu vào dao theo đường nghiêng (Ramp) và đường xoắn ốc (Helix) (**Entry > Type**) hoặc chuyển mức theo các kiểu này (**Linking > Level to level**) bị từ chối kèm thông báo nêu đích danh (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Vì đường nghiêng đi xuống dọc theo đoạn vào dao và vòng trước khi G41/G42 có hiệu lực, thanh ghi bán kính dao hoặc bù mòn của bộ điều khiển không áp dụng cho đoạn đi xuống đó và đoạn này có thể cắt vào thành đã gia công tinh. Hãy dùng kiểu vào dao và chuyển mức **Plunge** hoặc **Arc**, hoặc chuyển sang bù dao **In computer**; không được bỏ phép kiểm tra bù dao để có được đường chạy dao.

**Bù dao trên bộ điều khiển và bù mòn dao trên biên dạng hở.** **In control** và **Wear** cũng dùng được trên biên dạng hở đã biết phía có vật liệu: chuỗi phác thảo đặt là Left hoặc Right, biên hở với đường bao giới hạn Inside hoặc Outside, và đoạn cạnh hở được chọn trên chi tiết có vật liệu ở bên cạnh. Đường tâm hở không có thành để dịch ra từ đó và vẫn bị từ chối kèm thông báo nêu đích danh: chuỗi phác thảo chưa đặt phía, biên hở chạy trên đường tâm của nó (đường bao giới hạn On), hoặc đoạn không có vật liệu chi tiết ở bên cạnh. Hãy chọn **In computer** cho các trường hợp đó. G41/G42 có hiệu lực trên đường đi vào và G40 hủy bù trên đường đi ra, vì vậy các đoạn vào/ra dao cần có chỗ: đoạn Perpendicular hoặc Linear dài ít nhất bằng bán kính dao, hoặc, với đoạn Arc hay Tangential, phần kéo dài **Before lead-in** và **After lead-out** (**Lead in / Lead out > Extensions**) mỗi phần ít nhất bằng bán kính dao. Đoạn Linear kéo dài quá các đầu hở trong khoảng không, nên một rãnh hở hẹp vẫn có thể vào và ra trên các làn song song. Cầu giữ, bo trộn góc, **Overlap past the start**, đoạn nối giữ nguyên chiều sâu, kiểu vào dao Ramp và Helix cùng các gá đặt nghiêng (gia công 3+2) vẫn bị từ chối khi dùng bù dao trên bộ điều khiển hoặc bù mòn dao; việc cắt xén bởi **Do not touch** và góc trong hoặc cung quá hẹp đối với dao ở chế độ bù trên bộ điều khiển cũng vậy.

<div class="guide-pair">

![Đường chạy dao biên dạng 2D không có đoạn vào dao, ăn dao dọc trục thẳng xuống góc phôi](../../../images/guide/op-2d-lead-before.png) *Trước: Lead đặt là None thì dao ăn dao dọc trục trực tiếp lên biên dạng.*

![Đường chạy dao biên dạng 2D với đoạn vào dao dạng cung sáu milimét lượn tiếp tuyến vào thành](../../../images/guide/op-2d-lead-after.png) *Sau: đoạn vào dao dạng cung đi vào theo tiếp tuyến từ vùng không có phôi.*

</div>

**Các trường hợp từ chối thường gặp:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (lỗ hẹp hơn dao; hãy chuyển Side sang Outside hoặc chọn dao nhỏ hơn); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (không cắt được khe hở vì khe hẹp hơn đường kính dao); "a Contour's open boundary must be an open chain" (đường biên hở của nguyên công biên dạng phải là chuỗi hở); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (bù dao này không đi cùng được với kiểu vào dao hoặc chuyển mức đó).

Nguyên công biên dạng 2D Contour nhận các bề mặt và cạnh **Do not touch** (nhóm Geometry, **Boundaries**). Toàn bộ dao luôn tránh xa chúng khi cắt, khi vào dao và ra dao, ở các đoạn nối và khi ăn dao dọc trục. Đường cắt nào không thể tránh được thì bị từ chối, và thông báo nêu đích danh nó.

**Trình tự gia công tinh.** Khi bật **Finish in this operation** (nhóm Passes), nguyên công biên dạng Contour cắt một trình tự tinh trên các vòng kín đã chọn, trên các đoạn hở đã chọn và trên các nguồn toàn mô hình và phôi. Dải gia công thô cắt ở mức lượng dư cộng thêm **Finish allowance**. Sau đó các lượt chạy gia công tinh tiến dần vào theo từng phần bằng nhau cho đến mức lượng dư, và mỗi lượt chạy tinh lặp lại (spring pass) cắt ở mức lượng dư. Đáy giữ nguyên lượng dư ở mọi dải. Dải gia công thô cắt với **Feed**; các dải gia công tinh và dải chạy lặp lại cắt với **Finish feed**, hoặc với Feed khi không đặt giá trị ghi đè, còn tốc độ tiến dao khi vào và ra dao theo tốc độ tiến dao của dải tương ứng. Mỗi dải được lập lại từ đầu với các đoạn vào/ra dao và các mức chiều sâu riêng, và dao nâng lên mặt phẳng an toàn giữa các dải. Một dải hướng tâm được cắt trọn vẹn, gồm mọi vòng, đoạn hở và mức chiều sâu của nó, trước khi dải tiếp theo bắt đầu. Dải nào không cắt được thì nguyên công bị từ chối, và thông báo nêu đích danh dải đó cùng khoảng cách từ thành đến nó, ví dụ `rough band 1 of 2 at 6.0000 mm from the wall`.

Một danh sách chọn có thể chứa cả vòng kín lẫn đoạn hở. Khi đó mỗi dải hướng tâm cắt các vòng của nó trước rồi đến các đoạn hở, và dao nâng lên mặt phẳng an toàn giữa hai phần này. Cầu vật liệu giữ chi tiết (tabs), các mục **Do not touch**, bù dao Control hoặc bù mòn dao Wear, góc nghiêng trong gia công 3+2 và nguồn phác thảo DXF đều bị từ chối khi dùng cùng trình tự này, thông báo nêu đích danh mục đó, chứ không được cắt thành một lượt đơn.

**Điểm bắt đầu trên đoạn hở.** Điểm bắt đầu mà bạn chọn trên một đoạn hở của chi tiết hoặc của phôi được lấy tại đầu đoạn nơi đường cắt bắt đầu. Điểm này là một điểm thuộc đoạn hở, không phải thuộc đường chạy dao. Việc chọn ở đầu kia, chọn dọc theo đoạn, hoặc chọn một điểm bắt đầu mà cả hai đầu đều có thể nhận đều bị từ chối, thông báo nêu đích danh và cho biết cần chọn đầu nào.

**Chi tiết không đọc được thì bị từ chối.** Nguyên công biên dạng Contour không còn báo là đã có đường cắt, hay "the part is solid below it" (chi tiết là khối đặc ở phía dưới), khi không đọc được một mặt cắt theo chiều sâu của chi tiết. Các đường chạy dao theo toàn mô hình, theo chi tiết, đường tránh và đường đã chọn đều từ chối và nêu rõ rằng không đọc được mặt cắt (ví dụ vỏ lưới hở hoặc non-manifold). Đường bao ngoài mà sau khi chuẩn hóa không còn lại gì thì không còn được hiểu là vùng trống. Hãy sửa hoặc nhập lại mô hình, rồi tạo lại đường chạy dao.

**Dao không cắt tâm.** Dao không cắt tâm chỉ đâm xuống tại đoạn vào dao, hoặc từ mức này xuống mức khác, ở nơi toàn bộ đĩa dao nằm ngoài phôi đã khai báo của gá đặt. CamCraft chứng minh điều này dựa trên một vùng bao phủ phôi theo hướng thận trọng, được nới thêm bằng sai số lưới của phôi (với thanh tròn, vùng này gồm cả phần tròn thực nằm giữa các dây cung của lưới). Khi không khai báo phôi, hoặc khi đĩa dao chồng lên vùng bao phủ, cú đâm xuống bị từ chối, thông báo nêu đích danh; phôi có độ trung thực lưới không xác định cũng bị từ chối như vậy.

**Chiều cao bắt đầu tiến dao.** Nhóm **Feed start** trên tab Lead in / Lead out (vào dao / ra dao), nơi ăn dao dọc trục chuyển từ chạy dao nhanh sang tốc độ tiến dao, chỉ được nguyên công biên dạng 2D Contour và nguyên công phay hốc 2D Pocket đọc. Mọi loại nguyên công khác từ chối chiều cao được chỉ định, thông báo nêu đích danh (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** vẫn được chấp nhận ở mọi loại. Dự án được lưu bằng bản phát hành trước với chiều cao chỉ định trên loại nguyên công khác sẽ mở ra với chiều cao được đọc là Auto, kèm ghi chú khi tải nêu tên nguyên công.

## Phay hốc 2D (Pocket)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Hình chiếu từ trên xuống của các lượt chạy dao dọn sạch bên trong một hốc.](../../../operation-paths.svg#Pocket)

**Dùng để:** dọn sạch bên trong một vùng kín (hốc) xuống đến đáy, chừa lại các đảo. **Detect pockets / slots** trên trang Model tìm các hốc và tạo mỗi hàng một hốc.

**Chọn:** một bề mặt đáy hoặc một chuỗi cạnh kín; chuỗi hở bị từ chối đối với đường biên bao gồm hoặc loại trừ.

Trên biên dạng DXF, hãy chọn các chuỗi kín hoặc một lớp của biên dạng. Chuỗi nằm bên trong một chuỗi đã chọn khác của cùng biên dạng là một đảo. Các chuỗi thuộc những biên dạng khác nhau không bao giờ tạo đảo cho nhau. Một vòng đã chọn của biên dạng này bao quanh đảo của biên dạng khác thì cũng dọn sạch luôn đảo đó. Chuỗi hở và các chuỗi kín chồng lấn một phần bị từ chối khi bạn chọn, thông báo nêu đích danh chúng. Hốc trên các chuỗi DXF không nhận góc nghiêng. Hãy xóa góc nghiêng. Đặt các chiều cao theo phôi, vì biên dạng DXF không có chiều cao mô hình. 2D Adaptive (thích ứng) và 2D Offset nhận cùng kiểu chọn.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Số lượt chạy dao | Chiến lược | Auto (Zigzag, Waterline, Offset rings); Auto chọn Waterline cho đường bao tròn, còn lại chọn Zigzag |
| Số lượt chạy dao | Bước dịch dao ngang | 3 |
| Số lượt chạy dao | Lượng dư | 0 |
| Số lượt chạy dao | Optimal load (% của D) | khoảng 14.6 (dùng cho Offset rings) |
| Số lượt chạy dao | Lượt chạy dao bắt đầu tại (Pass starts at) | Auto (Inside, Outside); dùng cho Waterline và Offset rings |
| Chiều cao | Chiều sâu cắt | 5 |
| Chiều cao | Lượng dư phôi ở đáy (Floor stock) | 0 |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Helix, bán kính 1 (Plunge, Ramp, Arc) |

**Bước quá nhỏ để xuất mã.** Khoảng cách giữa các lượt (stepover, hoặc bước do **Optimal load** tính ra) phải ít nhất là 0.001 mm, là bước nhỏ nhất mà tọa độ đã xuất có thể thể hiện. Bước nhỏ hơn sẽ xuất ra các chuyển động bị làm tròn thành cùng một từ lệnh, nên bị từ chối, thông báo nêu đích danh, trước khi dựng bất kỳ hình học nào ("stepover ... mm is below the 0.001 mm posting lattice", hoặc "optimal-load step ...").

**Ramp không đặt góc nghiêng.** Kiểu vào dao **Ramp** không đặt góc nghiêng sẽ đi xuống với góc 3 degrees dọc theo đường cắt đầu tiên, không bao giờ dốc hơn. Ở chỗ đường nghiêng đó không đặt vừa, một đường xoắn ốc được dùng thay và ghi chú đường chạy dao nêu tên nó. Ở chỗ đường xoắn ốc cũng không đặt vừa, nguyên công bị từ chối, thông báo nêu đích danh ("entry refused: no ramp at the default ramp angle and no helix fits"); hãy thử bán kính xoắn nhỏ hơn hoặc kiểu vào dao khác. Kiểu vào dao này không bao giờ ăn dao dọc trục vào phôi khối đặc để thay cho đường nghiêng.

![Nguyên công phay hốc 2D đang được chọn, với bảng tham số Passes và đường chạy dao phay hốc nhiều mức trong khung nhìn](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Đường chạy dao phay hốc 2D kiểu zigzag với stepover rộng bốn phẩy năm milimét, để lại khoảng cách lượt thưa](../../../images/guide/op-2d-stepover-before.png) *Trước: stepover rộng hơn (4.5 mm) làm các lượt cách xa nhau hơn.*

![Đường chạy dao phay hốc 2D kiểu zigzag với stepover mịn một phẩy tám milimét, phủ dày các lượt trên đáy](../../../images/guide/op-2d-stepover-after.png) *Sau: stepover nhỏ hơn (1.8 mm) xếp các lượt sát nhau trên khắp đáy.*

</div>

<div class="guide-pair">

![Đường chạy dao phay hốc 2D kiểu waterline dùng cách vào dao ăn dao dọc trục thẳng đứng, đâm thẳng xuống đáy hốc](../../../images/guide/op-2d-entry-before.png) *Trước: kiểu vào dao Plunge đâm thẳng dọc theo Z.*

![Đường chạy dao phay hốc 2D kiểu waterline dùng cách vào dao theo đường xoắn ốc, xuống dần từng mức chiều sâu của hốc](../../../images/guide/op-2d-entry-after.png) *Sau: kiểu vào dao Helix đi xoắn xuống theo bán kính đã lập trình.*

</div>

**Pass starts at** (tab Passes) đặt vị trí bắt đầu của mỗi mức vòng. Đây là cùng một tùy chọn như trên 2D Offset:

- **Auto** cắt các vòng từ giữa vùng ra ngoài. Khi vùng có đảo và mép ngoài của vùng nằm ngoài phôi ở mọi phía, Auto bắt đầu từ mép ngoài, giống như **Outside**. Khi đó đường cắt xuyên không làm rời dải phôi nằm giữa đảo và mép phôi.
- **Outside** bắt đầu từ mép ngoài của vùng và đi dần vào trong. Với đường bao giới hạn Outside, mép ngoài là mép phôi.
- **Inside** bắt đầu từ thành của đảo hoặc của chi tiết và đi dần ra ngoài.

Chỉ các chiến lược chạy vòng (Waterline, Offset rings) mới có thứ tự vòng. Với các lượt chạy vòng quanh chi tiết, đoạn nối giữa các vòng không thể giữ nguyên chiều sâu sẽ nâng lên mặt phẳng **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** nâng lên chiều cao an toàn, còn **Retract plane** hoặc **Keep down** nâng lên mặt phẳng lùi dao, và mặt phẳng này được nêu tên trong ghi chú gộp về các lần nâng dao. Chọn **Helix**, **Ramp** hoặc **Plunge** cùng với **Inside** hoặc **Outside** trên Waterline hoặc Offset rings vẫn giữ kiểu vào dao đó và đưa ra một cảnh báo khuyến nghị (`entry_not_recommended`) đề xuất **Arc**. Các hàng Zigzag và gia công vét lượng dư giữ thứ tự riêng và các đoạn nối như trước. Khi bạn đặt Inside hoặc Outside cho chúng, ghi chú đường chạy dao cho biết tùy chọn này không được dùng.

**Do not touch** cũng áp dụng cho nguyên công phay hốc 2D Pocket, kể cả gia công vét lượng dư. Tại **Geometry > Boundary > Boundaries**, chọn **Pick protected** rồi chọn các bề mặt mô hình hoặc chuỗi cạnh. Chọn **Done**, đặt **Clearance**, rồi chọn **Apply**. Vùng cấm bảo vệ trước phần rãnh cắt, chuôi dao và đầu kẹp dao khi cắt, khi vào dao, ở các đoạn nối giữ dao ở dưới, ở các đoạn nối chạy dao nhanh và khi nâng dao an toàn lần cuối. Clearance cộng thêm khoảng cách vào **Stock to leave** (lượng dư phôi). Đường cắt không có đủ chỗ an toàn bị từ chối, thông báo nêu đích danh; hãy kiểm tra phần phôi còn lại quanh các mục được bảo vệ. Công cụ MCP `set_operation_do_not_touch` thiết lập cùng chế độ bảo vệ này.

Phần cắt thoát góc đã được lập kế hoạch mà không lượt chạy dao nào tới được thì không phải là đường cắt đã hoàn thành. Ghi chú nguyên công chỉ ra góc của đường biên đó: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Mỗi góc bị bỏ sót được nêu tên một lần, kể cả khi trải qua nhiều mức. Vật liệu vẫn còn lại ở góc đó. Hãy kiểm tra đường chạy dao và thay đổi dao, đường biên hoặc lựa chọn thoát góc nếu cần; tạo lại và kiểm tra so với mô hình trước khi xuất mã.

**Entry positions (pre-drilled)** (tab Lead in / Lead out, tức vào dao / ra dao): chú thích hiện khi rê chuột lên công tắc cho biết rằng dao ăn dao dọc trục thẳng xuống một lỗ khoan sẵn từ một nguyên công khoan trước đó trong gá đặt này khi lỗ đủ chỗ cho dao đi xuống đến mức đó; các mức khác giữ phương pháp Entry (vào dao) nằm phía trên tùy chọn này.

**Cảnh báo dao không lọt vừa ngay khi chỉnh sửa:** khi dao của 2D Pocket không có vị trí nào nằm trong đúng vùng mà Generate sẽ cắt (sau khi đã trừ bán kính dao và **Stock to leave**), CamCraft cảnh báo ngay lúc chỉnh sửa thay vì đợi đến khi việc tạo đường chạy dao bị từ chối. Cùng lời khuyên đó xuất hiện trên tab **Geometry** của nguyên công trong ứng dụng và ở dạng trường `warning` cấp cao nhất trong phản hồi của các lệnh MCP `add_operation`, `edit_operation`, `set_tool` và `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Việc chỉnh sửa vẫn thành công và vẫn hoàn tác được. Không có cảnh báo nào khi dao lọt vừa (ví dụ với đường bao giới hạn **Outside** cắt vào từ khoảng trống), khi gia công vét lượng dư đang bật, hoặc khi không thể dựng vùng của bộ tạo đường chạy dao ngay lúc chỉnh sửa (chẳng hạn hệ nghiêng trong gia công 3+2, WCS bị xoay hoặc biên dạng phác thảo), nhờ vậy một hốc hợp lệ không bao giờ bị cảnh báo chỉ dựa trên ước tính sơ bộ.

**Các từ chối thường gặp:** "pocket is narrower than the tool" (hốc hẹp hơn dao) (với dải phôi lấy từ nguồn phôi bao quanh một chi tiết, thông báo từ chối nêu dải phôi, đường kính dao, lượng dư trên mỗi thành và, với dải hình chữ nhật, chiều rộng cạnh bên tối thiểu, đồng thời gợi ý dùng dao nhỏ hơn, lề phôi rộng hơn hoặc nguyên công biên dạng 2D Contour); "stepover leaves bands the tool cannot reach" (bước dịch dao ngang để lại các dải mà dao không với tới được); một lựa chọn mà "projects to a line from above and bounds no area" (khi chiếu từ trên xuống chỉ thành một đường thẳng và không bao quanh diện tích nào).

Pocket, 2D Adaptive và 2D Offset cũng có thể dùng hai cạnh hở của chi tiết làm hai thành của một dải. Đường bao phôi đóng kín hai đầu dải. Cả hai thành phải bằng nhau ở cùng một độ cao và chạy dọc theo nhau mà không cắt nhau. **Extend past** kéo dài các đầu hở của dải dọc theo hai thành, không làm dải rộng thêm. Khi độ kéo dài bằng không, tâm dao dừng cách mép phôi một bán kính về phía trong; độ kéo dài ít nhất một bán kính sẽ vượt qua mép đó. Lựa chọn trộn cạnh hở và cạnh kín, dải không xác định rõ và đường bao giới hạn dao On hoặc Outside đều bị từ chối.

Rãnh kín một đầu hình chữ U có thể dùng bề mặt đáy của nó hoặc cả ba cạnh miệng. Hai thành bên và đầu kín xác định rãnh; đường bao phôi đóng miệng hở của rãnh. **Extend past** mở miệng đó ra quá mép phôi. Thiếu một thành, hai thành cao không bằng nhau hoặc miệng không xác định rõ đều bị từ chối.

**Arc turns at corners and links** bo tròn các góc của nhóm nguyên công phay hốc. **Arc radius** là tùy chọn; nếu không nêu, giá trị mặc định là bán kính dao. Bán kính được nêu phải ít nhất 0.01 mm và không lớn hơn bán kính dao. Ghi chú của đường chạy dao báo phần vật liệu còn lại ở góc do việc bo tròn. Phương pháp phay trochoidal của Adaptive từ chối tùy chọn này vì các vòng lặp của nó đã tạo sẵn chuyển động cung tròn.

**Rest machining** trên **Passes** cho phép dao nhỏ hơn cắt phần mà gia công thô trước đó còn để lại. Bật tùy chọn này, chọn **Rest stock from > Previous operations**, rồi nhấn **Apply**. Ở mỗi độ sâu cắt, CamCraft đọc phần phôi mà các nguyên công trước trong gá đặt này còn để lại; các kích thước dao trước đã nhập sẽ được ẩn đi. **Rest allowance** mở rộng vùng vét để chồng lên đường cắt trước đó. Ví dụ, gia công thô một hốc bằng dao phay 12 mm, sau đó đặt một nguyên công Pocket 6 mm phía sau để dọn các góc còn lại. Hãy tạo chương trình theo thứ tự. Nếu các nguyên công trước không cắt được gì ở các độ sâu đó thì toàn bộ hốc được cắt; nếu không còn lại gì, quá trình tạo sẽ báo "no rest material" (không còn vật liệu để vét).

Gia công vét lượng dư hỗ trợ Waterline, Offset rings và Zigzag; Auto dùng Waterline. Chiến lược Pocket Adaptive cũ bị từ chối. Đường chạy dao trước đó bị thiếu hoặc đã cũ sẽ bị từ chối kèm theo tên: "generate the program in order" (hãy tạo chương trình theo thứ tự) hoặc "regenerate the program in order" (hãy tạo lại chương trình theo thứ tự). Một nguyên công trước đó đang bị tắt (suppressed) nhưng có đường cắt đã ghi lại cũng gây từ chối; hãy bỏ tắt nó hoặc chọn **Entered tool**, tùy chọn này tin theo các kích thước bạn nhập thay vì đọc các đường cắt trước. Gia công vét theo các nguyên công trước bị từ chối trên Pocket bị nghiêng; hãy bỏ góc nghiêng hoặc dùng Entered tool. Không thể kết hợp vào dao qua lỗ khoan sẵn với gia công vét; hãy tắt một trong hai.

**Lỗ xuyên qua đáy không phải là đảo.** Lỗ mở xuyên qua đáy đã chọn của một hốc sẽ được cắt băng qua, không bị chừa lại thành đảo: lỗ bậc nằm trên một lỗ xuyên được phay hốc bằng dao lọt vừa lỗ bậc, và rãnh có các lỗ xuyên qua đáy không còn gân nào chắn ngang. **Detect pockets / slots** (và công cụ MCP `detect_pockets`) chỉ tính là đảo những vòng trong có vật liệu nhô cao hơn đáy, còn các vòng khác được liệt kê là `holes`.

**Hốc hở được cắt vượt quá cạnh hở.** 2D Pocket trên một đáy đã chọn sẽ đi vượt qua mỗi cạnh hở, nơi không có vật liệu chi tiết nào nhô lên phía ngoài cạnh đó: tâm dao đi quá cạnh một nửa bán kính dao, nhờ vậy dao phay vượt qua cạnh một lần rưỡi bán kính và không để lại lớp vật liệu mỏng dọc theo cạnh hay vật liệu ở các góc nơi thành gặp cạnh. **Stock to leave** chỉ áp dụng cho các thành, không áp dụng cho cạnh hở. Hốc kín không thay đổi, vùng do bạn tự vẽ bằng **Boundaries** cũng vậy. Một khe hở rộng hơn dao một chút thì được cắt; khe hẹp hơn dao bị từ chối kèm theo tên (đáy hở đã chọn có góc trong sắc dưới khoảng 84 độ cũng vậy). 3D Pocket áp dụng cùng quy tắc này trên các bề mặt đã chọn.

<a id="pre-drilled-entry"></a>

### Vào dao qua lỗ khoan sẵn

Khi bật **Entry positions (pre-drilled)**, các nguyên công phay hốc 2D Pocket và 3D Pocket, phay thích ứng 2D Adaptive và phay rãnh Slot sẽ ăn dao dọc trục thẳng xuống một lỗ do nguyên công Drill (khoan) đứng trước chúng trong cùng gá đặt tạo ra. Mọi loại nguyên công khác đều từ chối công tắc vào dao này kèm theo tên. Lỗ chỉ được dùng khi đã được xác nhận:

- lỗ đã khoan ít nhất phải bằng đường kính dao cộng thêm 0.1 mm ở mỗi phía;
- phần phôi mà chương trình chạy trước đó để lại phải trống bên dưới đĩa dao, xuống đến tận mức được vào dao;
- phần côn của mũi khoan chỉ được tính ở chỗ nó rộng hơn đĩa dao.

Lỗ chưa được xác nhận không bao giờ được coi là khoảng trống. Khi không có lỗ nào được xác nhận (không có nguyên công Drill đứng trước, mũi khoan quá nhỏ, lỗ dừng phía trên mức cắt, dao không cắt được ở tâm, tư thế gia công 3+2), phương pháp vào dao mà bạn đã chọn được giữ nguyên, và một ghi chú trên đường chạy dao cho biết lý do.

- **2D Pocket:** dùng lỗ đã được xác nhận mà từ đó đường cắt có thể đi ra ngoài; mỗi mức đều ăn dao dọc trục xuống lỗ đó.
- **Slot:** hành trình chạy dọc rãnh được chia tại điểm gần lỗ nhất: phần đuôi được cắt theo chiều tiến, sau đó phần đầu được cắt theo chiều ngược lại sau một lần vào dao mới xuống lỗ. Rãnh đáy tròn (**Floor radius** lớn hơn 0) chưa đọc được các lỗ và thông báo điều đó kèm theo tên.
- **2D Adaptive:** kế hoạch Spiral phát triển ra từ lỗ, lấy đĩa dao làm lòng lỗ, và mỗi mức đều ăn dao dọc trục xuống lỗ đó, không dùng đường xoắn ốc và không vào dao theo đường nghiêng. Việc này cần một lỗ được xác nhận là thông xuống đến mức cắt cuối cùng, có tâm nằm sâu ít nhất 0.05 mm bên trong vùng tâm dao phay, dao cắt được ở tâm và **Pass starts at** đặt là Auto. Gia công vét lượng dư, phương pháp phay trochoidal và các đối tượng **Do not touch** chưa đọc được các lỗ, và mỗi trường hợp đều nêu điều đó trong một ghi chú.
- **3D Pocket:** trên chuỗi bậc mức cắt thông thường, mỗi mức ăn dao dọc trục xuống một lỗ thông đến mặt phẳng của mức đó, có tâm nằm trong vùng tâm dao phay của mức đó, và từ đó một dây cung nằm trong vùng ấy đi tới được kế hoạch cắt mà không cắt ngang lượt chạy dao đã lập. **Pass starts at** đặt là Inside hoặc Outside, và các mức do kế hoạch HSM đảm nhận, vẫn giữ cách vào dao riêng của chúng.

**Điểm vào dao nhập tay (2D Pocket).** Một lỗ không do nguyên công Drill nào tạo ra có thể được khai báo bằng tay, qua lệnh MCP `edit_operation` với `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` và `hole_exists`). Điểm này chỉ được chấp nhận khi có lựa chọn tường minh `hole_exists: true`, tức là khẳng định lỗ thực sự có ở đó, và chỉ trên 2D Pocket đã bật vào dao qua lỗ khoan sẵn. Nếu không có lựa chọn đó, trên loại nguyên công khác, hoặc với số không dùng được, điểm bị từ chối kèm theo tên. Khi tạo đường chạy dao, điểm bị từ chối kèm theo các con số khi đường kính nhỏ hơn đường kính dao cộng thêm 0.1 mm ở mỗi phía, khi tâm của nó nằm ngoài vùng mà nguyên công phay hốc cắt, khi `bottom_z` nằm cao hơn đường cắt sâu nhất, khi hốc ở tư thế gia công 3+2, hoặc khi cột ăn dao dọc trục của nó đi vào vùng cấm **Do not touch**. Điểm vượt qua các kiểm tra sẽ được gộp cùng các lỗ của những nguyên công Drill đứng trước; đường chạy dao có một ghi chú nêu tên điểm đó và cho biết điểm này dựa trên lựa chọn của bạn, vì không có nguyên công nào xác nhận nó. Chỉnh sửa điểm này làm đường chạy dao trở nên lỗi thời.

## 2D Adaptive

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Hình chiếu từ trên của các lượt phay hốc dạng vòng lặp với phần dao tiếp xúc hướng tâm nhỏ.](../../../operation-paths.svg#Adaptive2D)

**Công dụng:** gia công thô một hốc với tải ngang không đổi trên dao, nhờ đó dao có thể chạy sâu hơn và nhanh hơn mức mà bước dịch dao ngang cố định cho phép. Chọn nó thay cho Pocket khi gặp vật liệu cứng hoặc gia công thô sâu; đây chính là cơ chế phay hốc của Pocket, với khoảng cách giữa các lượt do tải quyết định.

**Chọn đối tượng:** như Pocket. Trên biên dạng DXF, áp dụng các cách chọn và từ chối của 2D Pocket.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Số lượt chạy dao | Optimal load (% của D) | khoảng 14.6 |
| Số lượt chạy dao | Lượng dư | 0 |
| Chiều cao | Chiều sâu cắt | 5 |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Đường xoắn ốc, bán kính 1 |

Adaptive và Offset rings đặt khoảng cách giữa các lượt chạy dao bằng **Optimal load** x đường kính dao, không dùng bước dịch dao ngang. Lời gọi MCP hoặc script nêu `stepover` cho 2D Adaptive, hoặc cho 2D hay 3D Pocket dùng Adaptive hoặc Offset rings, sẽ bị từ chối kèm theo tên: hãy đặt `optimal_load` (bước dịch dao ngang / đường kính dao, tối đa 0.5) và bỏ `stepover` ra. Bước dịch dao ngang do lời gọi trước đó đã lưu thì không bị từ chối.

Kiểu vào dao theo đường xoắn ốc được giữ đủ thoải để vòng đầu tiên sau đó vẫn nằm trong giới hạn tải của bộ lập đường chạy. Bước xoắn dốc hơn sẽ bị giữ ở giới hạn đó, và đường chạy dao ghi rõ điều này ("adaptive: helix pitch held at ... mm") (thích ứng: bước xoắn được giữ ở mức đã nêu). Khi giới hạn đòi hỏi nhiều vòng hơn mức một đường xoắn ốc có thể xuất qua bộ hậu xử lý, hốc bị từ chối và thông báo nêu đích danh hốc đó; hãy dùng kiểu vào dao nghiêng (ramp) hoặc ăn dao dọc trục, hoặc một mức sâu hơn.

Các lượt dọn sạch kiểu phay trochoidal của phay thích ứng 2D và 3D được kiểm tra theo giới hạn phần dao tiếp xúc với phôi. Nếu một lượt dọn sạch ăn nhiều hơn giới hạn, lượt đó tự chia thành các bước theo chiều sâu và đường chạy dao hiển thị một cảnh báo khuyến nghị có tên.

Khi bật **Entry positions (pre-drilled)**, phương án Spiral có thể bắt đầu tại một lỗ khoan đã được chứng minh của một nguyên công Drill (khoan) trước đó trong gá đặt; xem [Vào dao tại lỗ khoan sẵn](#pre-drilled-entry).

**Method** chọn Spiral hoặc Trochoidal. Kiểu phay trochoidal (Trochoidal) đi theo các làn trung tuyến của hốc, gồm cả các nhánh song song quanh các đảo, rồi dọn sạch các góc. Với **Method = Trochoidal**, các điều khiển bổ sung sau xuất hiện:

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Số lượt chạy dao | Phần tiếp xúc tối đa | 90 độ; bước tiến tới được thu ngắn để giữ giới hạn này |
| Số lượt chạy dao | Bề rộng vòng lặp | Toàn bộ khoảng trống; có thể tùy chọn giới hạn dải mà tâm các vòng lặp quét qua |
| Số lượt chạy dao | Đường quay về | Auto: nhấc dao nhỏ (microlift) 0.3 mm nếu chiều cao an toàn cho phép, nếu không thì Retract (lùi dao) |
| Số lượt chạy dao | Chiều cao microlift | 0.3 mm khi chọn Microlift |
| Lượng chạy dao | Tốc độ tiến dao khi quay về | Tốc độ tiến dao khi cắt; có thể tùy chọn khai báo một tốc độ tiến dao khác |

Phần tiếp xúc tối đa phải lớn hơn 0 và không quá 180 độ. Bề rộng vòng lặp nếu khai báo phải là số dương; bề rộng của rãnh sẵn có giới hạn bề rộng thực tế của vòng lặp. Microlift cao hơn chiều cao an toàn bị từ chối. Chọn Retract (lùi dao) khi đường quay về phải nâng cao hơn. Các điều khiển này không áp dụng cho Spiral.

**Pass starts at** (thẻ Passes) đặt nơi mỗi mức bắt đầu. Đây là cùng tùy chọn như trên 2D Offset:

- **Auto** là phương án mà phay thích ứng 2D từ trước đến nay luôn cắt.
- **Outside** bắt đầu ở mép ngoài của vùng và đi dần vào trong. Ở nơi vùng vươn qua mép phôi và có chỗ để vào dao ở khoảng trống ngoài vật liệu, phương án thích ứng cắt dải đó từ khoảng trống vào trong và kết thúc trên thành chi tiết. Ở nơi không được như vậy (ví dụ một đường bao giới hạn Outside dừng tại chỗ dao chạm vào phôi, hoặc một hốc kín), các vòng Offset cắt vùng đó từ mép ngoài vào trong, và ghi chú của nguyên công nói rõ điều này.
- **Inside** bắt đầu ở giữa một hốc không có đảo và mở rộng dần ra đến thành hốc (phương án thích ứng). Vùng có đảo hoặc có một chi tiết bên trong được cắt bằng các vòng Offset từ thành đảo hoặc thành chi tiết ra ngoài, và ghi chú nói rõ điều này.

Phương pháp phay trochoidal (Trochoidal) không có thứ tự vòng: nó từ chối Inside và Outside.

**Do not touch** (thẻ Geometry, **Boundaries**): như 2D Offset, với cả hai phương pháp. Phay thích ứng 2D lập một vùng cho tất cả các mức, nên vùng cấm của nó bao trùm mọi mức từ đáy lên đến chiều cao an toàn. Bên cạnh một đối tượng được bảo vệ thấp hơn đỉnh của phần cắt, nó để lại nhiều phôi hơn so với 2D Offset, vốn lập vùng cấm theo từng mức.

**Các trường hợp từ chối thường gặp:** như Pocket (phay hốc). Với **Method = Trochoidal** (phay trochoidal), một giá trị **Pass starts at** khác Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Hình chiếu từ trên của các lượt chạy Offset đồng tâm bên trong một hốc.](../../../operation-paths.svg#Offset2D)

**Dùng cho:** gia công thô một hốc theo các vòng đồng tâm từ đường biên vào trong với bước dịch dao ngang cố định. Chọn nó thay cho Adaptive (phay thích ứng) khi muốn có mẫu đường chạy đồng dạng đều hơn là tải không đổi.

**Đối tượng chọn:** như Pocket (phay hốc). **Thiết lập:** bước dịch dao ngang 3, chiều sâu cắt 5, lượng dư 0, vào dao theo đường xoắn ốc bán kính 1.

Trên một biên dạng DXF, 2D Offset nhận cùng các đối tượng chọn như phay hốc 2D.

**Vấn đề đã biết trong 0.26.0:** **Inside** và **Outside** trên 2D Offset có thể tạo ra các đường cắt thẳng có độ nghiêng và các lần nhấc dao thay vì các vòng ngang mức như dự định. Hãy kiểm tra các đường chạy dao này trước khi xuất qua bộ hậu xử lý; dùng **Auto** nếu điều này ảnh hưởng đến công việc. Ghi chú phát hành này còn áp dụng cho đến khi có bản dựng chứa các bản sửa lỗi.

**Pass starts at** (thẻ Passes) đặt nơi mỗi mức bắt đầu:

- **Auto** cắt các vòng của một hốc kín từ giữa vùng ra ngoài. Đây là thứ tự mà 2D Offset từ trước đến nay luôn cắt. Khi đi quanh một chi tiết, **Auto** chọn Inside hoặc Outside (xem bên dưới).
- **Outside** bắt đầu ở mép ngoài của vùng và đi dần vào trong. Mỗi vòng lùi vào một bước dịch dao ngang so với vòng trước. Thành chi tiết được cắt sau cùng. Với đường bao giới hạn Outside, mép ngoài là mép phôi: mỗi mức bắt đầu bên ngoài phôi và kết thúc trên thành chi tiết. Dùng nó để tránh các rãnh cắt toàn bề rộng trong phôi.
- **Inside** bắt đầu tại thành chi tiết hoặc thành đảo và đi dần ra ngoài. Mỗi vòng đi theo các thành, và mép ngoài được cắt sau cùng.
- Ở nơi các vòng offset của hai thùy nhập vào nhau, các vòng không còn cắt một lượt toàn bề rộng tại chỗ nhập.
- Một số đường cắt vẫn ăn toàn bộ bề rộng dao. Khi đó đường chạy dao hiển thị cảnh báo **Pass start** nêu tên trường hợp:
  - **Outside** trên một hốc kín: vòng đầu tiên chạy dọc theo thành hốc.
  - **Inside** trên một đường bao giới hạn Outside: vòng đầu tiên chạy dọc theo thành chi tiết.
  - **Inside** quanh một đảo: vòng đầu tiên chạy dọc theo thành đảo.
  - Một chỗ hẹp hơn dao cộng thêm một bước dịch dao ngang, hoặc phần phôi mà mép bắt đầu không với tới.
- Vật liệu bên trong một lỗ (lòng lỗ của một vấu lồi rỗng, phôi bên trong một chi tiết hình vành) bắt đầu từ mép của chính nó. Với **Inside**, nó không có lỗ nào để bắt đầu, nên được cắt từ giữa ra ngoài, giống như **Auto** cắt, và một ghi chú nói rõ điều này.
- Nếu các vòng từ phía bắt đầu sẽ để sót vật liệu, thì vùng đó được cắt theo thứ tự của **Auto**, và cảnh báo **Pass start** cho biết các vòng kia lẽ ra đã để sót bao nhiêu diện tích.

Ở nơi vùng đi quanh một chi tiết (đường bao giới hạn Outside), Auto, Inside và Outside cắt cùng các vòng. Các vòng là đường offset của chi tiết, được xén theo vùng mà tâm dao có thể với tới. Ở nơi các vòng từ hai phía của chi tiết nhập vào nhau, các vòng lấp đầy với bước nhỏ hơn sẽ cắt dải nằm giữa chúng. Lựa chọn này chỉ thay đổi phía bắt đầu và thứ tự các vòng:

- **Inside** cắt thành chi tiết trước và đi dần ra ngoài.
- **Outside** cắt cùng các vòng đó theo thứ tự ngược lại. Mép ngoài được cắt đầu tiên và thành chi tiết được cắt sau cùng. Không vòng nào dừng trên thành chi tiết.
- **Auto** chọn Outside khi phôi đã biết và mép ngoài của vùng nằm ở khoảng trống ngoài vật liệu trên toàn bộ chu vi. Trong mọi trường hợp khác, nó chọn Inside.

Mỗi đường cắt toàn bộ bề rộng dao đều được nêu tên trên đường chạy dao. Hãy đọc các ghi chú này trước khi xuất qua bộ hậu xử lý.

**Start** và **Exit** (nhóm Entry and exit) đặt nơi mỗi mức vào dao và ra dao. Nhấp **Type X Y** và nhập X và Y theo mô hình, hoặc nhấp **Pick start** hay **Pick exit** rồi nhấp vào khung nhìn.

- Vòng đầu tiên của mỗi mức bắt đầu tại điểm của nó gần điểm bắt đầu nhất. Kiểu ăn dao dọc trục, đường xoắn ốc hoặc đường nghiêng (ramp) đi xuống tại đó. Kiểu vào dao Arc đi xuống ở khoảng trống bên ngoài phôi, và cung tròn của nó gặp vòng tại đó. **Pass starts at** chọn vòng nào là vòng đầu tiên.
- Vòng cuối cùng của mỗi mức chạy tiếp đến điểm của nó gần điểm ra dao nhất, và dao nhấc lên tại đó.
- Một điểm có thể cách vòng của nó tối đa 1.5 lần đường kính dao. Điểm ở xa hơn, hoặc kiểu vào dao không đủ chỗ tại đó, sẽ bị từ chối và thông báo nêu đích danh nó. Điểm không bị di chuyển.
- 2D Offset nghiêng (gia công 3+2) không nhận các điểm này.

**Approach distance** (thẻ **Lead in / Lead out**, nhóm **Approach**) áp dụng khi **Pass starts at** là **Inside** hoặc **Outside**. Đó là khoảng cách bên ngoài mép phôi tại đó dao đi xuống đến chiều sâu cắt, ở khoảng trống ngoài vật liệu, trước khi tiến vào đường cắt đầu tiên. Giá trị mặc định là 2 mm, và cho phép bằng không. Hàng này bị ẩn đối với Auto. Phay hốc 2D và phay thích ứng 2D có cùng hàng này. Một lần chỉnh sửa là một bước hoàn tác, và tệp dự án lưu giữ giá trị đó. Các tác nhân (agent) đặt nó dưới dạng `links.approach.approach_distance` bằng `edit_operation` hoặc `add_operation`. Giá trị âm bị từ chối và thông báo nêu đích danh lỗi: "the approach distance outside the stock must be zero or a positive length in mm" (khoảng cách tiếp cận bên ngoài phôi phải bằng không hoặc là một chiều dài dương tính bằng mm).

**Đoạn nối vòng trong mặt phẳng và các lần nhấc dao được nêu tên:** với các lượt chạy vòng Waterline và Offset bao quanh một chi tiết (trên 2D Offset, 2D Pocket và phương án vòng dự phòng của 2D Adaptive) khi **Pass starts at** đặt là **Inside**, **Outside** hoặc **Auto**, các vòng giữ nguyên độ sâu và nối với nhau trong mặt phẳng cắt. Với **Inside** và **Outside**, tại nơi mép phôi nằm gần một thành chi tiết cong, CamCraft đọc thành chi tiết là một thành duy nhất (dùng dung sai đường biên 10 um, đủ bao cả sai khác do làm phẳng cung ở hai phía) thay vì tách ra các đoạn thành rất nhỏ; nhờ vậy tránh được việc nhấc dao đi ngang qua chi tiết đến các đoạn rất nhỏ rồi ăn dao dọc trục vào vật liệu ở đó. CamCraft chứng minh được hoặc một dây cung thẳng chạy với tốc độ tiến dao đi qua vùng trống hay vật liệu đã cắt, hoặc một đường đi dọc mép của vùng gia công trong phạm vi **Max stay-down distance** mà không cắt với toàn bộ bề rộng dao. Dao chỉ được nhấc lên khi không chứng minh được đoạn nối nào trong mặt phẳng, theo **Lead in / Lead out > Linking > Between passes**: dao nhấc lên đến độ cao an toàn khi **Between passes** là **Clearance plane**, hoặc lùi dao đến mặt phẳng rút dao khi **Between passes** là **Retract plane** hoặc **Keep down**. Các lần nhấc dao được nhóm theo lý do và mặt phẳng. Mỗi nhóm thêm một ghi chú nêu tên mặt phẳng (`the tool lifted to the clearance height` hoặc `the tool lifted to the retract plane`), số lần nhấc, vị trí nhấc đầu tiên và lý do (rời khỏi vùng trống, chạm đồ gá Do not touch, cắt ngang một đường cắt đã lập kế hoạch, cắt phần phôi chưa cắt với toàn bộ bề rộng dao, vượt quá khoảng cách giữ dao tối đa, hoặc không có vùng nào được chứng nhận). Các hốc kín, hàng Zigzag và đường xoắn ốc thích ứng (Adaptive) vẫn giữ các đoạn nối như trước.

**Kiểu vào dao Arc ở vùng trống:** với các lượt chạy vòng bao quanh một chi tiết có **Pass starts at** đặt là **Inside** hoặc **Outside** (hoặc **Auto** sau khi đã được xác định), việc chọn **Entry > Type = Arc** cho kiểu vào dao **Arc**: dao ăn xuống dọc trục ở vùng trống, bên ngoài khối bao phôi một khoảng bằng bán kính dao cộng **Approach distance**, tiến dao xuống đến chiều sâu cắt, rồi di chuyển trong mặt phẳng cắt vào vòng đầu tiên bằng một cung G17 tiếp tuyến. **Arc radius** mặc định bằng đường kính dao (`Auto`) và **Arc sweep** mặc định là 90 degrees (`Auto`, tối đa 90 degrees); nếu bán kính danh nghĩa không vừa, CamCraft thử tối đa bốn lần chia đôi liên tiếp và thêm một ghi chú khi dùng bán kính nhỏ hơn. Bán kính danh nghĩa cùng bốn bán kính nhỏ hơn này cho tối đa năm lần thử. Khi không có kiểu vào dao từ vùng trống nào vừa ở phía **Outside** với **Arc**, việc tạo đường chạy dao bị từ chối kèm thông báo nêu rõ lỗi (`entry refused: no air room for an Outside entry...`) thay vì chuyển sang dùng đường xoắn ốc hoặc đường nghiêng; khi dao vào lại tại chỗ còn vật liệu sau một lần nhấc dao, chương trình thử dẫn dao vào từ vùng trống trước, sau đó thử ăn dao dọc trục xuống đáy đã cắt sẵn ở độ sâu đó, và từ chối kèm thông báo nêu rõ lỗi nếu cả hai cách đều không vừa. Khoảng trống để vào từ vùng trống được tính theo toàn bộ đường bao bóng của phôi nhìn dọc theo trục dao, nên một mặt bích mỏng của phôi dạng mô hình cũng được tính đến: 2D Offset, và 2D Adaptive khi chuyển sang phương án dự phòng là các vòng, không bao giờ đi xuống xuyên qua nó. Khi không có đường dẫn vào nào từ vùng trống tới được chi tiết ở phía bên kia mặt bích, mức đó bị từ chối kèm thông báo nêu rõ lỗi ("no air room for an Outside entry"). Mặt bích chỉ nhô về một phía và rộng hơn thân khối thì bị từ chối đối với **Outside**, và 2D Offset đặt **Auto** ở gần mặt bích như vậy cũng bị từ chối, không chuyển sang dùng Inside. Ở phía **Inside** với **Arc**, khi không có kiểu vào dao từ vùng trống nào vừa, CamCraft dùng Helix hoặc Ramp thay thế có nêu tên (cảnh báo nhắc nhở `entry_stand_in`) hoặc từ chối kèm thông báo nêu rõ lỗi nếu cả hai đều không vừa.

**Cảnh báo ăn dao dọc trục thay thế:** trên 2D Pocket và các chuỗi mức phẳng khác, khi kiểu vào dao đã chọn (đường xoắn ốc, đường nghiêng hoặc cung) không vừa tại một mức, một lần ăn dao dọc trục với tốc độ tiến dao khi ăn xuống sẽ thay thế cho nó. Khi đó nguyên công mang một cảnh báo nhắc nhở (`stand_in_dive` qua MCP), cảnh báo này đếm số mức và nêu tên chuyển động đầu tiên; các ghi chú đường chạy dao cho biết mỗi lần ăn dao dọc trục đi xuống ở đâu. Trước đây, chỉ các ghi chú nói điều đó. Việc xuất mã qua bộ hậu xử lý không bị chặn, vì đường cắt vẫn được kiểm chứng. Hãy dùng bán kính đường xoắn ốc, góc nghiêng hoặc bán kính cung nhỏ hơn, hoặc vùng rộng hơn, để kiểu vào dao đã chọn vừa được, và dùng dao có thể cắt theo kiểu ăn dao dọc trục nếu bạn giữ phương án thay thế.

**Tự động chuyển sang Arc trên 2D Offset:** khi đổi **Pass starts at** từ **Auto** sang **Inside** hoặc **Outside** trong lúc **Entry > Type** vẫn là **Helix** mặc định, **Entry** tự động chuyển sang **Arc** khi bạn chọn **Apply** hoặc **Generate** (một bước Undo khôi phục cả **Auto** lẫn **Helix**). Việc chuyển tương tự cũng áp dụng với `add_operation` và `edit_operation` qua MCP khi bỏ qua `"entry"`. CamCraft giữ kiểu vào dao bạn đã chọn khi `"entry"` được đặt rõ ràng trong cùng lệnh gọi MCP đó, khi áp dụng một công thức cắt, khi **Plunge** hoặc **Ramp** đã được chọn từ trước, khi bạn chuyển lại về **Auto**, hoặc khi bạn chọn lại **Helix** sau khi đã chuyển sang **Inside** hoặc **Outside**.

**Kiểu vào dao Helix, Ramp hoặc Plunge được chọn rõ ràng:** cả bốn kiểu vào dao (**Plunge**, **Ramp**, **Helix** và **Arc**) vẫn chọn được tại **Lead in / Lead out > Entry > Type**. Khi **Pass starts at** là **Inside** hoặc **Outside** và bạn giữ **Helix**, **Ramp** hoặc **Plunge**, CamCraft chạy kiểu vào dao đã chọn đúng như vậy (không tự động chuyển sang đường nghiêng cụt dự phòng), hiển thị khuyến nghị dùng Arc ngay bên dưới **Type** trên trang **Lead in / Lead out** của **2D Offset**, và đưa ra một cảnh báo nhắc nhở không chặn khi tạo đường chạy dao (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Việc xuất mã qua bộ hậu xử lý không bị chặn vì cảnh báo nhắc nhở này một khi đường cắt đã được kiểm chứng.

**Do not touch** (thẻ Geometry, **Boundaries**): chọn các bề mặt hoặc chuỗi cạnh cần bảo vệ khỏi mọi đường cắt, chuyển động ăn dao dọc trục, đường nghiêng, đường xoắn ốc, đoạn nối giữ dao ở độ sâu và đoạn nối chạy dao nhanh, xét trên toàn bộ cụm dao (rãnh xoắn, chuôi dao và đầu kẹp dao). **Clearance** đặt thêm khoảng cách 3D ngoài **Stock to leave**. Các bề mặt và cạnh được bảo vệ vẫn được tô sáng trong khung nhìn khi nguyên công đang được chọn.

**Thay đổi định dạng tệp gây mất tương thích:** các nguyên công có bảo vệ yêu cầu định dạng dự án phiên bản 73. Bản dựng cũ hơn, chỉ hỗ trợ phiên bản 72 trở xuống, sẽ từ chối tệp mới hơn. Nó không thể mở tệp rồi bỏ qua phần bảo vệ. Các dự án cũ hơn được tải mà không có đối tượng bảo vệ nào được chọn. Hãy giữ một bản sao cũ nếu bạn phải quay lại bản dựng cũ hơn.

**Các trường hợp từ chối thường gặp:** giống như Pocket; chọn một đối tượng đã có trong phần chọn gia công của nguyên công hoặc trong đường biên Include; hoặc không chừa được khoảng cắt an toàn quanh một đối tượng được bảo vệ.

## Rãnh (Slot)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Hình chiếu từ trên xuống của các lượt chạy dao thẳng giữa hai điểm đầu cuối của rãnh.](../../../operation-paths.svg#Slot)

**Dùng cho:** rãnh thẳng có chiều rộng cho trước giữa hai điểm. Rãnh được nhập bằng tay hoặc lấy giá trị ban đầu từ hình học rãnh phù hợp đã chọn; **Detect pockets / slots** có thể tạo một rãnh dọc theo đường tâm của rãnh đã được nhận dạng.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Hình học | Chiều rộng rãnh | 4 |
| Hình học | Kéo dài quá A / Kéo dài quá B | 0 / 0 |
| Hình học | Bán kính đáy | 0 (đáy phẳng) |
| Số lượt chạy dao | Bước dịch dao ngang / Lượng dư | 3 / 0 |
| Số lượt chạy dao | Lượt chạy dao bắt đầu tại (Pass starts at) | Auto (cố định) |
| Chiều cao | Chiều sâu cắt | 5 |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Ăn dao dọc trục, bán kính đường xoắn ốc 1 |

Slot cắt một lượt chạy dao liên tục ở mỗi độ sâu. Nó đi theo đường tâm khi chiều rộng cắt bằng đường kính dao. Đường cắt rộng hơn thì nối các hàng lại và kết thúc bằng một vòng chạy dọc theo các thành.

**Đường tâm cong từ biên dạng DXF.** Chọn một chuỗi hở gồm các đoạn thẳng và cung tiếp tuyến. Hai đầu rãnh được lấy từ hai đầu chuỗi, còn chiều rộng đã nhập được giữ nguyên. Slot và Trochoidal slot đi theo chuỗi, và vùng gia công là lòng rãnh mà chiều rộng đó quét dọc theo chuỗi. Các trường hợp sau bị từ chối kèm thông báo nêu rõ lỗi: góc gãy (chỗ nối không tiếp tuyến) trong chuỗi ("the picked centerline has a sharp corner"), cung có bán kính nhỏ hơn một nửa chiều rộng rãnh ("the picked centerline bends at a radius of ..."), và rãnh hẹp hơn dao. Trên đường tâm cong, hiện chưa có phần kéo dài ở đầu, đáy tròn, điểm bắt đầu hoặc điểm ra dao được chọn, kiểu vào dao qua lỗ khoan sẵn và cung chuyển hướng ở cuối hàng. Tại chỗ uốn, Trochoidal slot có thể từ chối các vòng lặp chiếm hết lòng rãnh ("the centre line turns too tightly for loops this wide"): hãy đặt chiều rộng vòng lặp nhỏ hơn lòng rãnh một chút.

Trên **Passes**, bật **Arc turns at row ends** để bo tròn các góc nơi các hàng của rãnh nối với nhau. **Arc radius = tool radius** là thiết lập tự động. Bỏ chọn nó để nhập **Arc radius**. Rãnh chỉ có một hàng thì không có chỗ chuyển hướng nào để bo tròn. Với các rãnh rộng hơn, hãy đọc các ghi chú đường chạy dao để biết vật liệu còn sót lại do bo tròn.

Trên Face, 2D Contour và Slot, cung chuyển hướng mặc định là tắt. Bán kính nhập rõ ràng phải tối thiểu là 0.01 mm và tối đa bằng bán kính dao.

Các trường A và B nằm trong mục **Manual** riêng trên thẻ Geometry; Slot width và các hàng kéo dài nằm ngoài mục đó. Khi thẻ Geometry đang mở trên nguyên công, không có gì được chọn và Properties đang hiển thị, khung nhìn đánh dấu A và B bằng dấu chữ thập và vẽ đường nối giữa chúng. Các dấu này cập nhật theo mỗi lần sửa trước khi bạn chọn Apply. Chúng chỉ để hiển thị; thay đổi đã được xác nhận mới là thay đổi tham số có thể hoàn tác.

**Kiểm tra chiều rộng và lượng dư khi chỉnh sửa:** việc thay đổi **Slot width**, **Stock to leave** hoặc **Floor radius** sẽ kiểm tra xem dao có lọt vừa hay không khi bạn xác nhận thay đổi (trong ứng dụng là khi nhấn **Apply**, và qua `edit_operation` của MCP), giữ nguyên tài liệu nếu dao không thể lọt vừa. Khoảng trống khả dụng là `width - 2 * stock_to_leave`; cho phép cắt theo đường tâm với toàn bộ bề rộng khi đường kính dao bằng khoảng trống đó, còn mọi dao rộng hơn đều bị từ chối kèm thông báo nêu rõ lỗi (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, hoặc `no tool fits - make the stock to leave smaller` khi `width - 2 * stock_to_leave <= 0`). Việc sửa các trường không liên quan, như tốc độ tiến dao hoặc các độ cao, trên một rãnh hẹp đã có vẫn thành công, để các nguyên công cũ vẫn chỉnh sửa được.

**Các trường hợp từ chối thường gặp:** "slot is narrower than the tool" (rãnh hẹp hơn dao); "slot width must be positive" (chiều rộng rãnh phải là số dương); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (dao rộng hơn mức cho phép của rãnh: hãy chọn dao nhỏ hơn).

**Floor radius** tạo rãnh đáy tròn (rãnh tròn theo bán kính), cắt bằng dao phay ngón đầu cầu. Giá trị bằng không là đáy phẳng. Bottom Z là điểm thấp nhất của đáy tròn: mũi bi chạm tới điểm đó trên đường tâm, và tâm bi nằm cao hơn nó một bán kính bi. Bán kính đáy bằng bán kính bi cho một lượt chạy dao dọc đường tâm ở mỗi chiều sâu. Bán kính đáy lớn hơn cho các hàng cách nhau không quá **Stepover**. Luôn có một hàng nằm trên đường tâm, và các hàng ở hai bên đối xứng qua hàng đó. Mỗi hàng được cắt tới chiều sâu mà bi chạm vào đáy, và dao nâng lên chiều cao an toàn giữa các hàng. Bước dịch dao ngang nhỏ hơn để lại gờ sót thấp hơn trên đáy. **Stock to leave** được giữ lại trên các thành và trên đáy tròn, đo theo phương pháp tuyến với đáy.

Ở hai đầu, mỗi hàng chạy ở chiều sâu đầy đủ của nó tới thành đầu tròn. Do đó mặt cắt ngang tròn kéo dài tới tận thành đầu: phần cuối của đáy không phải là hình tròn xoay (hình cầu). Hãy dùng nguyên công 3D nếu chi tiết cần đầu dạng cầu.

Bị từ chối, kèm thông báo nêu đích danh: dao phay ngón đầu cầu trên đáy phẳng (các góc đáy không được cắt tới), dao phay ngón đầu phẳng hoặc dao phay bo góc trên đáy tròn, bán kính đáy nhỏ hơn bán kính bi, bán kính đáy nhỏ hơn một nửa chiều rộng rãnh, và rãnh quá nông so với đáy tròn của nó.

Khi bật **Entry positions (pre-drilled)**, nguyên công rãnh (Slot) ăn dao dọc trục xuống một lỗ mà một nguyên công khoan (Drill) đứng trước nó trong cùng gá đặt đã bảo đảm là lỗ trống; nếu không, phương pháp vào dao mà bạn đã yêu cầu được giữ nguyên, và một ghi chú cho biết lý do. Xem [Vào dao qua lỗ khoan sẵn](#pre-drilled-entry).

**Extend past A** và **Extend past B** cho lượt chạy dao đi quá mỗi đầu, dọc theo chiều dài rãnh. Các giá trị phải hữu hạn và không âm. Các đoạn kéo dài vẫn phải qua các bước kiểm tra đối với chi tiết gia công. Đoạn kéo dài vào phần vật liệu cần giữ lại sẽ chặn việc post.

## Rãnh phay trochoidal (Trochoidal slot)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Hình chiếu từ trên của các vòng lặp chồng lên nhau tiến dần dọc theo một rãnh.](../../../operation-paths.svg#TrochoidalSlot)

**Dùng cho:** rãnh rộng hơn dao, được phá bằng các lượt chạy dao dạng vòng lặp nhỏ để giữ phần dao tiếp xúc với phôi ở mức thấp. Chọn nguyên công này thay cho rãnh (Slot) khi vật liệu cứng hoặc khi cắt rãnh toàn chiều rộng sẽ làm dao quá tải.

**Hình học:** nhập số như ở rãnh (Slot).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | A / B | (-20, 0) / (20, 0) |
| Hình học | Chiều rộng rãnh | 16 |
| Hình học | Bề rộng vòng lặp | Toàn bộ khoảng trống (chiều rộng trừ đi dao) |
| Chiều cao | Chiều sâu cắt | 5 |
| Số lượt chạy dao | Bước tiến | 1 |
| Số lượt chạy dao | Phần tiếp xúc tối đa | 90 deg |
| Số lượt chạy dao | Đường quay về | Microlift, chiều cao 0.3 (hoặc lùi dao Retract) |
| Số lượt chạy dao | Bán kính làm trơn | 1 |
| Số lượt chạy dao | Lượt chạy dao bắt đầu tại (Pass starts at) | Auto (cố định) |
| Lượng chạy dao | Tốc độ tiến dao khi quay về | 2 x lượng chạy dao khi cắt |

Ở mỗi chiều sâu, dao mở một lỗ vào dao và cắt các vòng lặp chồng lên nhau dọc theo rãnh. Đường về Microlift đi ngược lại cung vừa cắt ở Z cao hơn một chút. Việc cắt tiến theo trình tự này để mỗi vòng lặp bắt đầu từ chỗ vật liệu đã được lượt cắt trước đó lấy đi.

**Bước tiến dài nhất.** Giữa hai vòng lặp còn lại một gờ sót nhỏ trên thành, và khoảng hở từ lỗ vào dao đến vòng lặp đầu tiên còn rộng hơn nữa: trên rãnh rộng, nó rộng hơn một bán kính dao. Nguyên công từ chối bước tiến có gờ sót cao hơn 6.7 % đường kính dao (0.67 mm đối với dao 10 mm) và nêu bước dài nhất phù hợp. Bước bằng một bán kính dao phù hợp với rãnh hẹp; rãnh rộng cần bước ngắn hơn, và với rãnh rất rộng thì không bước tiến nào phù hợp - thông báo từ chối sẽ nêu một dao lớn hơn, hoặc phay hốc (Pocket) hay nguyên công thích ứng (Adaptive). Giới hạn phần dao tiếp xúc mặc định 90 độ sẽ cắt ngắn bước dài hơn. Khi nên chạy thêm một đường biên dạng gia công tinh, một ghi chú sẽ nêu gờ sót.

**Các lỗi từ chối thường gặp:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot"; "a loop width of ... leaves the channel"; "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)"; "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher".

<a id="slot-undercut"></a>

## Undercut rãnh (Slot Undercut)

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Hình cắt cho thấy dao đi xuống bên ngoài thành, chạy ngang vào dưới phần trần rồi đi ngược ra.](../../../operation-paths.svg#SlotUndercut)

**Dùng cho:** phần của rãnh mà phía dưới rộng hơn miệng: rãnh chữ T, rãnh then (keyseat), rãnh đuôi én, rãnh tròn dạng undercut. Đầu cắt của dao rộng hơn cổ dao, nên dao không thể đi xuống rãnh từ phía trên. Dao đi xuống bên ngoài thành, tiến ngang vào rãnh ở chiều sâu cắt, thực hiện mọi lượt cắt tại đó, đi ngược ra theo đúng đường cũ và chỉ sau đó mới nâng lên.

**Dao:** dao rãnh chữ T, dao keyseat, dao đuôi én hoặc dao lollipop. Trong thư viện dao, đường kính là của đầu cắt, chiều dài lưỡi cắt là chiều cao đầu cắt, còn đường kính và chiều dài chuôi dao là của cổ dao. Góc mũi của dao đuôi én là góc giữa bề mặt đáy và mặt bên của nó (60 đối với dao đuôi én 60 độ). Chiều dài lưỡi cắt của dao lollipop tính đến chỗ cổ dao rời khỏi phần bi.

**Hình học:** nhập bằng số. A và B là hai đầu đường tâm của rãnh. Bulge 0 là rãnh thẳng; giá trị khác bất kỳ làm đường tâm thành một cung từ A đến B (tang của một phần tư góc ở tâm của cung, dương khi ngược chiều kim đồng hồ).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | A / B | (-20, 0) / (20, 0) |
| Hình học | Độ phình | 0 (thẳng) |
| Hình học | Chiều rộng undercut | 20 |
| Hình học | Đoạn chạy vào dao | 15 |
| Hình học | Chiều rộng rãnh cho cổ dao | 0 (không có gì phía trên cổ dao) |
| Chiều cao | Bottom Z | đáy của phần undercut (mũi dao) |
| Số lượt chạy dao | Bước dịch dao ngang | 3 |

Chiều rộng undercut được đo tại điểm rộng nhất của dao: vành của dao rãnh chữ T hoặc dao keyseat, góc mũi của dao đuôi én, đường xích đạo của dao lollipop. Lượt chạy dao đầu tiên đi trên đường tâm. Mỗi cặp lượt chạy dao sau đó mở rộng phần undercut thêm một bước dịch dao ngang.

**Bước dịch dao ngang lớn nhất.** Slot Undercut từ chối bước dịch dao ngang để lại một dải giữa hai lượt chạy dao. Dao phay rãnh chữ T hoặc dao phay rãnh then bán nguyệt cắt sạch phần phẳng ở đáy của nó: đường kính đầu cắt trừ hai lần bán kính góc, nên dao 10 mm có bán kính góc 1 mm cho phép tối đa 8 mm. Dao đuôi én cắt sạch đầu hẹp của phần đầu cắt: dao đuôi én 20 mm, 60 độ có đầu cắt cao 5 mm cho phép tối đa 14.226 mm. Dao lollipop cho phép tối đa bằng đường kính viên cầu của nó; viên cầu để lại các gờ trên đáy, và một ghi chú nêu tên chúng khi chúng cao. Rãnh quá hẹp để còn sót một dải thì nhận bất kỳ bước dịch dao ngang nào.

Đoạn chạy vào dao là khoảng cách từ A, lùi ngược theo đường của rãnh, đến điểm mà dao đi xuống và đi lên. Hãy đặt điểm đó bên ngoài phôi, hoặc trong một hốc mà một nguyên công trước đó đã cắt.

Trước tiên hãy cắt rãnh cho cổ dao bằng một nguyên công rãnh (Slot), rồi nhập chiều rộng của nó làm chiều rộng rãnh cho cổ dao. Rãnh đuôi én hoặc rãnh then (keyseat) hở phía trên thì không cần rãnh cho cổ dao.

**Các kiểm tra chặn việc post:** chuyển động Z trong khi có vật liệu nằm trong hoặc phía trên đầu cắt của dao ("moves the undercut cutter in Z with material in or over its head"); cổ dao hoặc đầu kẹp dao nằm trong vật liệu phía trên đầu cắt ("shank/ holder ... collides with the uncut stock"), đây là hậu quả khi thiếu rãnh cho cổ dao hoặc rãnh đó quá hẹp; đầu cắt hoặc cổ dao nằm bên trong chi tiết.

**Các lỗi từ chối thường gặp:** "entry slot ... mm is too narrow for the ... mm cutter neck"; "undercut width ... mm is narrower than the ... mm cutter head"; "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (bước dịch dao ngang để lại các dải mà dao không với tới được; kèm giá trị lớn nhất cắt được cho dao này); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter".

**Mô phỏng:** phần hiển thị phôi cắt bỏ đúng hình dạng đầu cắt và cổ dao, nên phần undercut hiện ra dưới phần trần của nó. Trước khi post, có một bước kiểm tra chương trình; bước kiểm tra này đọc phôi từ phía trên và để nguyên phôi ở phần undercut như trước đó; thay vào đó, các kiểm tra ở trên đánh giá phần undercut.

## Trace

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Hình chiếu từ trên của đường chạy dao theo đường tâm bám theo một chuỗi đã chọn.](../../../operation-paths.svg#Trace)

**Dùng cho:** cho tâm dao chạy chính xác dọc theo các cạnh đã chọn ở một chiều sâu: rãnh, đường vạch dấu, cắt dọc theo một chuỗi. Không áp dụng bù dao, nên có thể dùng bất kỳ dao phay hoặc dao côn nào.

**Đối tượng chọn:** chuỗi cạnh, hở hoặc kín. **Thiết lập:** Top Z, Bottom Z và chiều sâu cắt (Stepdown) 5 trên Heights, lượng chạy dao trên Feeds. Không có tab Passes. **Lỗi từ chối thường gặp:** "empty trace region" khi không chọn được gì dùng được.

Để đánh dấu lên phôi mà không cần chi tiết 3D, hãy đặt một phác thảo lên phôi rồi chọn biên dạng, từng chuỗi riêng hoặc một lớp. Trace và nguyên công khắc (Engrave) bám theo các chuỗi hở và kín, đồng thời giữ nguyên các cung tròn. Dao nâng lên giữa các nét rời nhau. Bước xác minh kiểm tra dấu so với phôi và có thể chặn việc post nếu đường cắt không an toàn.

**Do not touch** trên **Geometry > Boundary > Boundaries** bảo vệ các bề mặt của mô hình hoặc các chuỗi cạnh. Chọn **Pick protected**, hoàn tất việc chọn, rồi **Apply**. Trace chia các đoạn chạy cắt quanh những đối tượng được bảo vệ và kiểm tra các đường vào dao, các lần nâng dao và các đoạn nối chạy dao nhanh đối với toàn bộ cụm dao. **Clearance** tăng thêm khoảng cách tránh; đường cắt bị chặn hoàn toàn sẽ bị từ chối, kèm thông báo nêu đích danh. Thông báo từ chối nêu tên mọi đối tượng được bảo vệ mà dao chạm vào, không chỉ đối tượng đầu tiên, nên bạn có thể sửa tất cả trong một lần. Không đưa cùng một đối tượng vào cả lựa chọn gia công lẫn lựa chọn bảo vệ.

Trace nhận một **Start point** và một **Exit point**, được nhập theo X và Y của mô hình (cùng các hàng như ở nguyên công biên dạng 2D Contour) hoặc đặt qua `edit_operation` của MCP. Vòng gần điểm bắt đầu nhất được chạy trước, từ chỗ điểm đó gặp vòng; vòng gần điểm ra dao nhất được chạy sau cùng, và dừng tại chỗ điểm ra dao gặp vòng. Việc chọn điểm chỉ di chuyển điểm xuất phát của các vòng kín và đổi thứ tự các vòng, nên đường cắt vẫn giống như khi không chọn điểm. Một điểm đã chọn bị từ chối, kèm thông báo nêu tên điểm đó, khi nó ngoài tầm với (cách một vòng hơn 1.5 lần đường kính dao), khi nó cách đều hai chỗ, khi một vòng kín không thể chứa cả điểm bắt đầu lẫn điểm ra dao, và trên Trace nghiêng hoặc Trace được chọn từ phác thảo.

## Khắc (Engrave)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Hình chiếu từ trên xuống của đường chạy dao khắc đi theo đường tâm của dấu cần khắc.](../../../operation-paths.svg#Engrave)

**Công dụng:** chạy dao theo đường tâm giống như Trace, được đặt tên riêng để khắc chữ và ký hiệu bằng V-bit. Chọn Engrave khi công việc là khắc dấu, chọn Trace khi đó là rãnh chức năng; đường chạy dao là như nhau.

**Lựa chọn và thiết lập:** như Trace.

**Do not touch** trên **Geometry > Boundary > Boundaries** cũng áp dụng cho nguyên công khắc Engrave. Chọn các bề mặt mô hình hoặc chuỗi cạnh được bảo vệ và đặt **Clearance** như ở Trace. Đường chạy dao chừa khoảng trống quanh chúng và giữ cho rãnh thoát phoi, chuôi dao và đầu kẹp dao không chạm vào, kể cả khi vào dao, nhấc dao và ở các đoạn nối chạy dao nhanh. Đường cắt không có đủ chỗ an toàn sẽ bị từ chối. Chọn **Apply** để xác nhận các lựa chọn.

Nguyên công khắc Engrave nhận **Start point** và **Exit point** của Trace, với cùng tầm với 1.5 lần đường kính dao và cùng các trường hợp từ chối: vòng gần điểm bắt đầu nhất được cắt trước, từ chỗ điểm đó gặp vòng, và vòng gần điểm ra dao nhất được cắt sau cùng. Việc chọn điểm cùng với các đối tượng **Do not touch**, trên Engrave theo nét phác thảo hoặc trên Engrave nghiêng (gia công 3+2) sẽ bị từ chối kèm thông báo nêu tên, chứ không bị bỏ qua. Nếu không chọn điểm, đường chạy dao không thay đổi.

<a id="typed-text"></a>

### Văn bản nhập vào

Để khắc mã chi tiết hoặc nhãn, hãy gõ nội dung trên trang Engrave. Trong danh sách **Source**, chọn **New text…**. Một biểu mẫu mở ra bên dưới hàng Source, gồm: văn bản, chiều cao chữ hoa, khoảng cách chữ, X và Y trên phôi và góc. **Pick on stock** điền X và Y từ một điểm trên mặt trên của phôi. **Engrave this text** đặt văn bản thành một biên dạng trên mặt trên của phôi và đặt nó làm Source của nguyên công này, trong một bước hoàn tác.

Biểu mẫu từ chối cùng những dữ liệu nhập mà trang Stock từ chối, và nêu tên từng trường hợp: văn bản trống, ký tự không có glyph (kể cả chữ thường), chiều cao hoặc khoảng cách ngoài giới hạn, hoặc không có phôi. Văn bản bị từ chối vẫn nằm trong biểu mẫu để bạn sửa.

Khi Source là văn bản đã nhập, **Update text** thay đổi biên dạng đó trong một bước hoàn tác. Đổi vị trí là di chuyển biên dạng; đổi văn bản, chiều cao hoặc khoảng cách thì biên dạng được tạo lại với cùng tên. Biên dạng này là một biên dạng phôi bình thường: nó được liệt kê trong **Stock → Profiles**, và nguyên công khác cũng có thể dùng nó. Một lần cập nhật sẽ thay đổi nó cho mọi nguyên công đang dùng nó, và các nguyên công đó cần được tạo lại. **Close text** đóng biểu mẫu; **Edit text** mở lại biểu mẫu. Biểu mẫu biết các giá trị của văn bản được tạo trong phiên làm việc này; sau khi mở lại dự án, hãy chọn **New text…** để tạo văn bản mới.

## V-Carve

<!-- catalog:examples:start -->
**Các ví dụ**

Chưa có ví dụ nào trong danh mục.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Hình chiếu từ trên xuống của mũi V-bit đi theo đường tâm của một đường bao đã chọn.](../../../operation-paths.svg#VCarve)

**Công dụng:** khắc chữ, logo và các hình kín khác bằng phần côn của V-bit. Mũi dao đi theo đường tâm của từng đường bao đã chọn và xuống sâu tương ứng với bề rộng của hình tại chỗ đó, nhờ vậy phần côn chạm đồng thời cả hai thành. Chọn V-Carve thay cho nguyên công khắc Engrave khi hình có bề rộng, không chỉ là một nét.

Đường tâm là **trục giữa (medial axis)**: tập hợp tâm của các đường tròn nằm lọt bên trong đường bao và tiếp xúc với các thành của nó. Bán kính cục bộ của chúng và góc đỉnh của V-bit quyết định độ sâu mũi dao bên dưới Top Z. Ví dụ, V-bit 90 độ trong một nét thẳng rộng 2 mm cần sâu khoảng 1 mm (đường chạy dao chừa một lượng dư nhỏ trên thành); nét hẹp hơn thì đường chạy dao đi lên gần bề mặt hơn. **Bottom Z** trên **Heights** giới hạn độ sâu đó. Nếu Bottom Z chỉ thấp hơn Top Z 0.5 mm, nét này sẽ còn phần đáy chưa được dọn, trừ khi bật **Flat clearing** trên **Passes**. Hãy chọn các đường bao kín và một V-bit; các thông báo từ chối về dao và thiếu chiều cao bên dưới nêu rõ cần sửa gì.

**Dao:** một dao vát mép (V-bit). Góc mũi dao quyết định phần côn, và rãnh thoát phoi của dao phải đủ dài cho đường cắt sâu nhất.

**Lựa chọn:** các đường bao kín. V-bit cắt bên trong chúng.

Khi nguồn là toàn bộ một mô hình, dao V-bit cắt bên trong đường viền mà mô hình có tại Top Z. Hãy dùng mô hình chỉ gồm các chữ cho việc này, với mỗi lỗ của một chữ (như trong chữ O) thông xuống đến đáy của mô hình. Chi tiết có các chữ được khắc vào nó, hoặc có một mặt phẳng thấp hơn bên cạnh đường viền, sẽ bị từ chối: đường khắc sẽ cắt vào mặt trên đã hoàn thiện của nó. Thay vào đó hãy chọn các cạnh của hình khắc.

Khi nguồn là phôi, dao V-bit cắt bên trong đường viền của phôi. Phôi chứa một chi tiết như vậy cũng bị từ chối, khi đường khắc đủ sâu để chạm đến chi tiết. Điều tương tự cũng đúng với chi tiết có mặt dốc hoặc mặt tròn phía trên Bottom. Thông báo nêu tên chi tiết đó. Để chỉ khắc phần phôi phía trên chi tiết, hãy đặt Bottom cao hơn chi tiết.

Việc chọn trên phôi, ví dụ mặt trên của nó, theo cùng quy tắc đó khi vùng được chọn phủ lên mặt trên của một chi tiết như vậy, kể cả của một chi tiết được chọn nằm cạnh phôi. Các cạnh của hình khắc, và phần nền xung quanh các chữ nổi, được khắc. Đặt Bottom tại đáy của hình khắc, hoặc tại mặt nền: Bottom sâu hơn sẽ bị từ chối. Dao V-bit cũng phải đi theo được các thành của hình khắc. Khi một thành thoải hơn sườn của dao V-bit, hoặc khi có một mặt dốc đứng nằm trong hốc được chọn, V-Carve bị từ chối và thông báo cho biết chiều sâu cắt. Dao V-bit có góc rộng hơn có thể đi theo thành thoải hơn. Ở chỗ hai thành gặp nhau tại một góc của chi tiết chĩa vào trong hình khắc, chúng phải dốc hơn sườn dao. Đặt Top bằng chiều cao của chi tiết bên cạnh đường viền được chọn: khi chi tiết ở đó cao hơn Top, sườn của dao V-bit sẽ cắt vào nó, và V-Carve bị từ chối.

Lưới của mô hình, hoặc của một chi tiết trong phôi, phải cho biết phía nào của nó là phía ngoài. Thân khối có các mặt lưới cuốn theo cả hai chiều, hoặc có vỏ hở, sẽ bị từ chối, vì có thể bỏ sót một hình khắc trên đó. Khe hở trong lưới rộng hơn 0.005 mm tạo thành vỏ hở. Mô hình có một khoang rỗng kín phía trên Bottom cũng bị từ chối. Hãy sửa lưới hoặc xuất lại mô hình, hoặc chọn các cạnh của hình khắc. Điều tương tự cũng đúng với việc chọn trên phôi phủ lên mặt trên của một chi tiết như vậy.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Top Z | mặt trên của mô hình (độ sâu bắt đầu) |
| Chiều cao | Bottom Z | thấp hơn Top Z 2 (độ sâu tối đa của mũi dao) |
| Chiều cao | Chiều sâu cắt | 5 |
| Số lượt chạy dao | Flat clearing | tắt |
| Số lượt chạy dao | Floor stepover | 0.25 (chỉ hiển thị khi bật flat clearing) |

Ở chỗ hình rộng hơn phần côn tại độ sâu tối đa, mũi dao dừng ở Bottom Z. Khi đó Flat clearing cắt phẳng phần đáy ấy theo floor stepover; khi tắt, những chỗ rộng vẫn còn lại phần vật liệu mà phần côn không với tới.

**Floor stepover lớn nhất.** Flat clearing từ chối floor stepover có thể để lại một gân cao bằng toàn bộ chiều sâu. Giới hạn là một nửa bề rộng mà phần côn cắt được tại độ sâu tối đa: V-bit 90 độ sâu 2 mm chỉ được tối đa 1.990 mm. Mũi dao nhọn để lại các gờ nhỏ ở mỗi bước dịch dao; khi các gờ này cao, sẽ có ghi chú nêu ra.

**Các thông báo từ chối thường gặp:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve cắt bằng phần côn của V-bit nên cần dao vát mép); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (rãnh thoát phoi trên phần côn ngắn hơn độ sâu tối đa); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (floor stepover để lại các dải mà dao không với tới); "V-Carve needs Top of Part Z: set the height" (cần Z mặt trên của chi tiết: hãy đặt chiều cao); "this model has a flat floor ... mm under Top beside that outline" (mô hình này có một đáy phẳng dưới Top bên cạnh đường viền đó); "this model closes a hole of that outline under Top" (mô hình này bịt một lỗ của đường viền đó ở dưới Top); "the model has a body with facets that are wound both ways" (mô hình có thân khối với các mặt lưới cuốn theo cả hai chiều), "with an open shell" (có vỏ hở), "with an edge that more than two facets share" (có cạnh được dùng chung bởi nhiều hơn hai mặt lưới), "with no volume" (không có thể tích) hoặc "that is wound inside-out" (bị cuốn lộn từ trong ra ngoài) (cũng áp dụng cho khoang rỗng kín phía trên Bottom of Part Z: hãy đặt Bottom cao hơn khoang đó); "the picked recess has a steep finished face that the V-bit cannot follow" (hốc được chọn có một mặt đã hoàn thiện dốc đứng mà dao V-bit không đi theo được); "this part stands over Top of Part Z beside the picked area" (chi tiết này nhô cao hơn Top of Part Z bên cạnh vùng được chọn).

<a id="2d-chamfer"></a>

## Vát mép 2D (Chamfer)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Hình cắt thể hiện phần côn của dao vát mép nằm dọc theo bề mặt vát mép.](../../../operation-paths.svg#Chamfer2D)

**Công dụng:** vát cạnh trên bằng dao vát mép trong một lượt chạy dao: phần côn của dao nằm trên bề mặt vát mép. Chọn nguyên công này thay cho nguyên công phá ba via Deburr khi cần vát mép có bề rộng xác định trên các cạnh 2D.

**Lựa chọn:** các cạnh, hoặc các bề mặt có cạnh trên cần vát mép. Cần dao côn (vát mép) có phần côn khớp với góc vát.

Nguyên công vát mép 2D Chamfer thẳng đứng trên các vòng kín có độ dịch mũi dao bằng số không thì nhận một **Start point** và một **Exit point**, trên trang nguyên công và qua MCP. Mỗi vòng vẫn được cắt trọn một vòng theo chiều riêng của nó, vào dao và ra dao tại điểm nối đã chọn. Khi hai điểm đã chọn nằm trên hai vòng khác nhau, vòng bắt đầu được cắt trước và vòng ra dao được cắt sau cùng. Các trường hợp sau bị từ chối kèm thông báo nêu tên: hai vị trí tách biệt trên cùng một vòng, đường chạy hở hoặc hỗn hợp, đầu vào là phác thảo, dao nghiêng và có độ dịch mũi dao.

Trên gá đặt thẳng đứng có phôi, một biên dạng DXF đã đặt vị trí hoặc các chuỗi phác thảo kín được chọn có thể điều khiển nguyên công mà không cần mô hình chi tiết. **Auto** đọc quan hệ lồng nhau trong từng biên dạng: vòng ngoài là cạnh vấu lồi và lỗ là cạnh lỗ. **Inside** và **Outside** dùng phía vật liệu được chỉ định. Mọi chuỗi được chọn phải kín và còn giữ được một vùng không rỗng trên lưới 0.000001 mm. Một chuỗi hở hoặc bị co sập trên lưới làm toàn bộ lựa chọn bị từ chối, kèm thông báo nêu tên chuỗi đó, thay vì lặng lẽ biến mất bên cạnh một chuỗi khác.

Phác thảo không cho phép cắt vào chi tiết cần giữ lại. Các kiểm tra hiện có về phần côn, tầm với, độ dịch mũi dao, khoảng hở và post vẫn được áp dụng. Các chuỗi phác thảo tròn được khớp cung trong mặt phẳng XY với sai lệch bị chặn bởi dung sai và có thể post ra G2/G3; cạnh thẳng vẫn là đoạn thẳng. Trước khi tạo bất kỳ đường chạy dao nào, mọi cặp được chọn đều được kiểm tra ở tất cả các độ dịch mũi dao và các phía vật liệu. Các chuỗi trùng nhau, các đường biên lấy mẫu xung đột nhau và các chuỗi nằm trong nhau có chung một cạnh bị từ chối, kèm thông báo nêu tên cả hai. Chọn phía khác không bỏ qua được kiểm tra này.

Kiểm tra này dùng các đường bao đã lấy mẫu và làm tròn theo lưới, không dùng quan hệ chính xác giữa các đường cong gốc. Một đường biên liên thông mà ở chỗ này nằm hẳn bên ngoài một vùng khác, còn ở chỗ khác lại lấn vào trong vùng đó xa hơn mức cho phép của cặp, sẽ bị từ chối, ngay cả khi bước dọn dẹp Boolean làm mất phần diện tích mỏng bị cắt ra của nó. Các kiểm tra hiện có về độ sâu giao nhau và độ lấn vào trong cũng được áp dụng. Phép tính số học trên lưới có kiểm tra, nếu không hợp lệ hoặc bị tràn số, sẽ từ chối kèm thông báo nêu tên.

Mức cho phép của cặp bằng tổng sai số dây cung thực tế của cả hai chuỗi, các phần bù thêm cho phép tính số học khi đặt vị trí và 0.000016 mm cho ảnh hưởng của lưới. Sai số dây cung yêu cầu là từ 0.0001 đến 0.0005 mm, nhưng giới hạn 1,024 bước (một nghìn không trăm hai mươi bốn) có thể làm sai số thực tế của cung lớn cao hơn. Ở dung sai 0.01, hai đường tròn R4 bằng nhau có mức cho phép khoảng 0.001012884 mm; hai đường tròn R200 bằng nhau khoảng 0.001898476 mm. Một số chỗ giao cắt nhỏ hơn mức cho phép vẫn được chấp nhận; không phải mọi chỗ chồng lấn đều được phát hiện.

Không phải mọi trường hợp chạm nhau hoặc nằm hẳn trong nhau đều được chấp nhận. Cụ thể:

- Hai đường tròn R4 chồng lấn nhau 0.0001 mm có thể có các điểm lấy mẫu tách rời và vẫn post được.
- Một hình vẽ bên trong một hình khác, tiếp xúc với hình đó hoặc cách nó một khe hở rất nhỏ, có thể bị từ chối khi việc lấy mẫu bất kỳ loại đường cong được hỗ trợ nào thành các đoạn thẳng làm các đường bao cắt nhau trước khi làm tròn theo lưới. Ở dung sai 0.01 mm, R4 tại `(0,0)` và R2 tại `(1.19994,1.59992)` có khe hở vẽ là 0.0001 mm, nhưng các đường bao lấy mẫu của chúng vẫn cắt nhau và bị từ chối. Không có cam kết về khe hở lớn nhất, cũng không bảo đảm mọi khe hở lớn hơn đều được chấp nhận; các đường cong lớn chạm giới hạn 1,024 (một nghìn không trăm hai mươi bốn) bước có thể có sai số lấy mẫu lớn hơn.
- Các tiếp xúc thật rất nhỏ giữa các cạnh thẳng có thể bị làm tròn thành các biên lưới trùng nhau và bị từ chối.
- Một hình có cạnh thẳng **đúng như đã vẽ** có thể tiếp xúc với hình khác từ bên trong hoặc có khe hở dương nhỏ hơn lưới, rồi sau khi làm tròn lại nằm một phần bên ngoài. Nếu chính đường bao liên thông đó vươn vào bên trong xa hơn mức cho phép, nó bị từ chối. Một khe hở vẽ nhỏ có thể bị mất; không đưa ra giá trị chính xác của khe hở lớn nhất bị mất, cũng không bảo đảm cho mọi trường hợp tiếp xúc hay hình lồng nhau. Điều này liên quan đến việc làm tròn theo lưới, tách biệt với việc lấy mẫu đường cong. Các tiếp xúc chỉ ở phía ngoài và hình lấy mẫu vẫn nằm bên trong sau khi làm tròn không bị từ chối thêm bởi giới hạn làm tròn này.

Các trường hợp đối chứng trên lưới gồm thành thẳng, cạnh xiên nằm bên trong, hình tách rời và hình lồng nhau có thể tạo đường chạy dao và xuất mã (post). Các trường hợp đối chứng cung/thành xiên cũng xuất mã được ở dung sai nối mặc định và 0.00001 mm. Một trường hợp đối chứng đường tròn tiếp xúc trong tại trục toạ độ tạo được đường chạy dao, nhưng phát hiện hiện có "cross in XY at shared depth" chặn việc xuất mã của nó. Một cạnh xiên bên trong lệch lưới và một đường tròn tiếp xúc trong theo hướng không được lấy mẫu đều bị từ chối. Đây là các trường hợp đối chứng cụ thể, không phải cam kết cho mọi bản vẽ có cùng mô tả chung. Hãy xem lại thông báo từ chối có nêu tên và chuyển động đã tạo; chỉ tạo được đường chạy dao thôi không bảo đảm được phép xuất mã.

Khi độ lệch mũi dao khác không, một đường đi lệch của côn chồng lên đường đi của côn được chọn bên cạnh cũng bị từ chối, thông báo nêu tên chuỗi; phép kiểm tra khoảng hở hiện có không được nới lỏng theo mức cho phép do lấy mẫu. Phép thử dải lệch hiện có cũng có giới hạn lưới: phần chồng hoặc khe hở giữa các dải nhỏ hơn lưới có thể bị mất khi làm tròn. Với các thành tại X=0 và X=2 và bán kính côn nhỏ nhất 1.0000002 mm, phần chồng dải lý tưởng 0.0000004 mm nhỏ hơn lưới đó. Phép kiểm tra lựa chọn mới không thay đổi giới hạn hiện có này. Giữ các thiết lập **Boundary** ở giá trị mặc định: côn vát mép nằm trên thành đã chọn, nên đường đi của nó không thể bù lệch hay cắt xén. Việc từ chối hiện có này áp dụng như nhau cho nguồn mô hình và nguồn phác thảo; thay vào đó, hãy chọn các chuỗi khác.

Qua MCP, hãy chỉ định tên biên dạng làm nguồn của `add_operation`, hoặc dùng `list_features` và `set_operation_geometry` để chọn ID chuỗi hoặc ID lớp của nó. Phía và chiều vẫn là tham số của nguyên công. Tạo đường chạy dao và kiểm tra trước khi xuất mã. Lưu và mở lại vẫn giữ các chuỗi đã chọn và đường chạy dao. Mục dấu mới chỉ dành cho nguyên công vát mép từ phác thảo (sketch Chamfer) làm các đường chạy dao do các bản PR trước lưu bị lỗi thời, nên một đường chạy dao chồng lấn cũ không thể được xuất mã chỉ vì đầu vào của nó không đổi. Hãy tạo lại nó theo các phép kiểm tra lựa chọn mới. Sketch Chamfer cũng lấy dấu vân tay hình học nguyên thuỷ chính xác của mỗi bản vẽ được dùng, một lần. Việc thay một bản vẽ bằng bản khác cùng tên không còn có thể để đường chạy dao cũ vẫn là hiện hành chỉ vì ID chuỗi của nó không đổi. Sửa bất kỳ phần nào khác của chính bản vẽ đó cũng có thể làm nguyên công lỗi thời; hãy tạo lại nó. ID chuỗi dùng để chọn vẫn ổn định. Dấu của nguyên công vát mép từ mô hình (model Chamfer), phá ba via (Deburr) và các nguyên công khác không đổi.

Để chỉ vát mép một phần vòng cạnh của mô hình khối đặc, hãy chọn một hoặc nhiều chuỗi hở. Các đoạn chọn nối liền nhau tạo thành một lượt chạy. Các chuỗi tách rời tạo thành các lượt chạy riêng. Dao đi vào và đi ra mỗi lượt chạy ở phía trống, không có vật liệu. Mỗi lượt chạy cần có thành mô hình tại chiều sâu vát mép. Khi **Top of Part Z** cao hơn cạnh đã chọn và không tìm thấy thành tại chiều sâu vát mép bên dưới nó, lượt chạy sẽ đọc thành ngay dưới cạnh đã chọn, và côn làm việc từ chính độ cao của cạnh. Một lượt chạy không có thành ở cả hai vị trí sẽ bị từ chối: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Đối với chuỗi hở, hãy giữ các thiết lập **Boundary** định hình vùng ở trạng thái tắt.

**Do not touch** trên thẻ Geometry bảo vệ các bề mặt mô hình hoặc chuỗi cạnh khỏi nguyên công vát mép 2D Chamfer. Chọn **Pick protected**, chọn các đối tượng rồi **Apply**. **Clearance** thêm khoảng cách giữ xa. Các thiết lập Boundary khác vẫn không áp dụng. Đường đi của côn là cạnh đã chọn, nên nó không bị dời hay cắt xén quanh đối tượng. Mọi lượt cắt, chuyển động ăn dao dọc trục và đoạn nối đều được kiểm tra với toàn bộ dao: côn, rãnh xoắn phía trên côn, chuôi dao và đầu kẹp dao. Côn được tính đúng là hình côn, không phải hình trụ bao quanh nó. Các đoạn nối chạy dao nhanh vượt lên trên đối tượng được bảo vệ trong gá đặt thẳng đứng. Một đường đi của côn vẫn đến gần hơn khoảng hở sẽ bị từ chối, thông báo nêu tên đối tượng (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) và không xuất mã gì. Hãy chọn các chuỗi hở để chỉ vát mép những cạnh tránh được đối tượng. Không thể bảo vệ một bề mặt thuộc chính cạnh được vát mép: côn sẽ cắt nó, và thông báo từ chối nêu tên bề mặt đó.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Chiều rộng vát mép | 0.8 |
| Hình học | Góc vát mép | 45° |
| Hình học | Side | Auto |
| Hình học | Dung sai | 0.01 |

Không đặt đáy: đáy được suy ra từ chiều rộng và góc. Nguyên công này không có thẻ Passes.

**Các trường hợp từ chối thường gặp:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (cần dao vát mép, vì bề mặt vát được cắt bằng côn); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (góc côn không khớp góc vát mép); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (rãnh xoắn của côn ngắn hơn chiều sâu của bề mặt).

Trên lượt chạy dao kín lấy nguồn từ mô hình, nguyên công vát mép 2D Chamfer ghi các cung bằng nội suy cung tròn (G2/G3) ở những chỗ cung khớp nằm trong dung sai.

## Circular

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Hình chiếu từ trên của các lượt chạy dao đồng tâm phá một hốc tròn.](../../../operation-paths.svg#Circular)

**Dùng cho:** hốc tròn có tâm và bán kính cho trước, được cắt theo các vòng, có đáy phẳng hoặc đáy vòm (**Vault - dome floor**). Chọn nguyên công này thay cho Pocket khi đường tròn là một kích thước, không phải bề mặt mô hình.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Tâm X / Tâm Y | 0 / 0 |
| Hình học | Bán kính | 25 |
| Hình học | Vault - đáy vòm | tắt |
| Số lượt chạy dao | Bước dịch dao ngang / Lượng dư | 3 / 0 |
| Chiều cao | Chiều sâu cắt | 5 |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Ăn dao dọc trục, bán kính đường xoắn ốc 1 |

Một nguyên công Circular đáy phẳng cắt tất cả các vòng của một tầng trong một lượt đi liên tục ở chiều sâu đó, với một lần vào dao cho mỗi tầng, tại vòng đầu tiên theo thứ tự của **Pass starts at**. Đoạn nối từ vòng này sang vòng kế tiếp là một chuyển động hướng tâm với lượng chạy dao cắt trong mặt phẳng cắt, được quy tắc vòng chứng minh là thông thoáng, nên dao không đi lên rồi vào dao lại ở mỗi vòng. Đoạn nối không chứng minh được sẽ nhấc dao lên, và một ghi chú trên đường chạy dao nêu lý do. Bán kính các vòng và các cung của mỗi vòng không thay đổi.

Một nguyên công Circular đáy phẳng nhận một điểm bắt đầu và một điểm ra dao (trên thẻ Geometry, hoặc bằng cách nhấp trong khung nhìn). Mỗi điểm được hiểu là một tia từ tâm đường tròn; chỉ X và Y của nó có tác dụng. Vòng đầu tiên theo thứ tự của **Pass starts at** bắt đầu trên tia bắt đầu, và mỗi vòng tiếp theo bắt đầu trên tia đối diện. Ở tầng cuối, vòng cuối cắt trọn một vòng rồi chạy tiếp, theo chiều cắt, đến tia ra dao. Điểm đặt tại tâm, ngoài đường tròn, hoặc trên nguyên công Circular đáy vòm hay Circular nghiêng đều bị từ chối, thông báo nêu rõ tên. Khi không đặt điểm nào, đường chạy dao không thay đổi.

Với kiểu ra dao **Perpendicular**, vòng cuối của mỗi tầng rời thành với lượng chạy dao cắt, đi thẳng về phía tâm đường tròn, trước khi dao nhấc lên. Vòng quá nhỏ so với đoạn ra dao thì không đủ chỗ để rời sang ngang: tại đó dao tiến thẳng lên khỏi vết cắt của chính nó, và đường chạy dao ghi rõ điều này. Khi không đặt đoạn ra dao, đường chạy dao không thay đổi.

Đoạn nối đã nhấc dao đi xuống lại bằng Ramp hoặc Helix mà bạn đã chọn. Ở chỗ không thể làm vậy, dao sẽ ăn dao dọc trục. Nếu lần ăn dao dọc trục đó đi vào một cột mà chưa có lượt cắt nào trước đó làm trống, đường chạy dao cảnh báo bằng `EntryStandIn` (đếm từng lần ăn dao như vậy), và ghi chú ghi "plunged into material at the plunge feed" (đã ăn dao dọc trục vào vật liệu ở tốc độ tiến dao dọc trục). Cảnh báo này chỉ mang tính tham khảo: việc xuất mã không bị giữ lại. Dao không cắt tâm không bao giờ thực hiện lần ăn dao dọc trục đó; các đoạn nối đã nhấc của nó đi xuống lại theo đường xoắn ốc. Tâm lệch khỏi lưới micrômét một phần nhỏ của micrômét vẫn nối các vòng trong mặt phẳng như mọi tâm khác.

Đáy **Vault** giữ thứ tự từng vòng một: mỗi vòng có thang chiều sâu riêng, và Circular đi lên thẳng đứng đến mặt phẳng **Clearance** đặt trên **Heights**, di chuyển ngang tại đó, rồi vào vòng kế tiếp. Ví dụ, với Top Z 0 và Clearance Z 10 mm, việc chuyển giữa các vòng vòm đi ngang tại Z 10 ngay cả khi các vòng cắt dưới Z 0. Lỗi "clearance plane below the first cut level" (mặt phẳng an toàn thấp hơn tầng cắt đầu tiên) khiến nguyên công bị từ chối; hãy nâng Clearance trước khi tạo đường chạy dao.

**Các trường hợp từ chối thường gặp:** "circle radius must be positive" (bán kính đường tròn phải dương); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (bước dịch dao ngang phải nằm trong bán kính dao - vòng cuối có thể để lại phần lõi chưa cắt).

## Ren (Thread)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Hình chiếu của đường dao chạy xoắn ốc quanh một ren trong.](../../../operation-paths.svg#Thread)

**Dùng cho:** phay ren trong bằng dao phay ren chạy xoắn ốc. Chọn nguyên công này thay cho chu trình taro đối với ren lớn, vật liệu cứng, hoặc máy không có trục chính hỗ trợ taro cứng (rigid tap) bằng mũi taro. Bước ren được lấy từ dao.

**Chọn:** các lỗ, được tìm bằng **Detect holes**. Dao: dao phay ren (một dao loại mũi taro mang thông số bước ren).

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Bottom Z | đáy riêng của từng lỗ (có thể ghi đè, không bắt buộc) |
| Số lượt chạy dao | Lượng tiến dao hướng tâm mỗi lượt | 0.1 |
| Lượng chạy dao | Phay thuận | bật (ren phải) |

**Ren nằm dưới lỗ bậc** được cắt từ đáy lỗ bậc trở xuống, trong phần tiện lỗ hẹp hơn bên dưới nó. Ba trường hợp bị từ chối kèm thông báo nêu đích danh, cùng tọa độ X Y của lỗ: lỗ tiện không chạy liền mạch xuống đến đáy của ren ("thread milling cuts only a bore it can see" (phay ren chỉ cắt lỗ tiện mà nó thấy được)); ren vươn vào bậc, tại đó phần tiện lỗ hẹp sâu chưa đến một bước ren phía trên đáy của ren; và bậc nằm lấn vào trong đường kính ngoài của ren, tại đó răng của dao phay sẽ cắt vào nó.

**Lỗ thông** được cắt ren đến tận lối ra của nó. Dao phay chạy quá lối ra một khoảng **Break-through** (thẻ Heights). Mặc định là một bước ren, hoặc một phần tư bước xoắn đối với ren có nhiều hơn 4 đầu mối, vì cung dẫn vào leo lên một phần tư bước xoắn trước khi phần ren bắt đầu. Nếu bạn khai báo khoảng break-through ngắn hơn độ leo đó, nguyên công có một ghi chú cho biết đoạn lỗ không có ren ở lối ra dài bao nhiêu. Dao phay cần từng đó khoảng trống bên dưới chi tiết.

**Các trường hợp từ chối thường gặp:** "thread milling needs at least one hole" (phay ren cần ít nhất một lỗ); "a thread mill needs a positive pitch to time its helix against" (dao phay ren cần bước ren dương để định nhịp cho đường xoắn ốc của nó); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (lượng lấn dao phải nằm trong khoảng từ không đến chiều sâu ren ứng với bước ren này); "the thread at (...) reaches into the step ..." (ren tại vị trí đó vươn vào bậc); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (bậc phía trên ren nằm lấn vào trong đường kính ngoài của ren).

## Khoan (Drill)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Hình chiếu cạnh của một hành trình khoan dọc trục và lùi dao.](../../../operation-paths.svg#Drill)

**Dùng cho:** khoan, khoan mồi, taro và tiện móc lỗ theo chu trình bằng các chu trình có sẵn. **Detect holes** điền danh sách lỗ từ mô hình; một nguyên công Khoan mới ban đầu để trống và từ chối tạo đường chạy dao cho đến khi có lỗ.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Mặt phẳng R (lượng chạy dao bắt đầu từ đây) (`top_z` trong MCP) | đỉnh mô hình + 2 mm |
| Chiều cao | Bottom Z | đáy riêng của từng lỗ; **Override the hole floors** để đặt một giá trị |
| Số lượt chạy dao | Chu trình | Auto: dao quyết định (mũi taro thì taro, cán dao tiện lỗ thì tiện lỗ, mũi khoan thì chọn theo chiều sâu trong vật liệu so với đường kính của nó); hoặc Khoan mồi, Khoan, Khoan nhấp, Taro (cứng), Tiện lỗ, Tiện lỗ ngược, Taro (đầu kẹp dao nổi), Doa, Tiện lỗ tinh, Khoan nhấp sâu (lùi dao hoàn toàn), Taro (cứng, bẻ phoi) |
| Số lượt chạy dao | Chiều sâu mỗi lần khoan nhấp | Auto (theo chu trình) |
| Số lượt chạy dao | Thời gian dừng ở đáy | 0 s |

Dao: mũi khoan, mũi taro hoặc cán dao tiện lỗ.

Trong MCP (`add_operation`, `edit_operation` và `list_operation_types`), `top_z` là mặt phẳng R của các chu trình khoan: độ cao mà tại đó chuyển động chạy dao nhanh dừng lại và chuyển động theo lượng chạy dao bắt đầu, không phải miệng lỗ. Một nguyên công Khoan mới đặt mặc định `top_z` cao hơn đỉnh mô hình 2 mm, để dao tiếp cận mà không chạm bề mặt và mũi taro có đoạn chạy vào. Nếu bạn đặt mặt phẳng R ngay trên đỉnh lỗ, CamCraft vẫn tạo và xuất mã nguyên công, đồng thời thêm một ghi chú (`R plane on hole top:`) để cảnh báo rằng không có khoảng hở tiếp cận hoặc đoạn chạy vào cho mũi taro.

Auto đo chiều sâu của từng lỗ từ miệng lỗ, không phải từ mặt phẳng R. Khoảng trống giữa mặt phẳng R và lỗ không được tính. Mũi khoan dùng chu trình Khoan (`G81`) đến chiều sâu trong vật liệu bằng một lần đường kính, chu trình Khoan nhấp bẻ phoi (`G73`) đến bốn lần đường kính, và chu trình khoan nhấp lùi dao hoàn toàn (`G83`) khi sâu hơn mức đó. Chọn **Deep peck (full retract)** để có `G83` trên bất kỳ lỗ nào, ví dụ trong vật liệu dẻo dính làm phoi bị nén chặt.

Chọn **Tap (rigid, chip break)** (`chip_break_tap` trong MCP) cho mũi taro phải bẻ phoi trong lỗ sâu hoặc vật liệu cho phoi dây. Mũi taro cắt một đoạn bằng **Peck depth**, lùi ra khỏi ren rồi cắt tiếp. Cách này chỉ an toàn trên bộ điều khiển giữ được trục chính và lượng chạy dao đồng bộ trong khi mũi taro lùi ra. Vì vậy nó không bao giờ được chọn tự động, và nó cần nhập chiều sâu mỗi lần nhấp của mũi taro: Auto bị từ chối kèm thông báo nêu đích danh. Chỉ bộ hậu xử lý Fanuc xuất được nó, dưới dạng `Q` trên `G84` sau `M29 S`, và chỉ khi tùy chọn **Rigid tap M29 before G84** của nó được bật. Mọi bộ hậu xử lý khác đều từ chối nguyên công này, nêu đích danh nó, và không ghi tệp nào. Bộ điều khiển quyết định mỗi lần lùi ra đi bao xa (một đoạn ngắn hoặc đến mặt phẳng R; tham số Fanuc 5200 bit 5). Đường chạy dao và mô phỏng thể hiện mỗi lần lùi ra đến mặt phẳng R, là đoạn dài hơn trong hai đoạn.

Khi khoan, nếu độ cao nhảy, đáy, chiều sâu khoan nhấp hoặc đáy đã tính ra không phải là số hữu hạn thì sẽ bị từ chối, kèm thông báo nêu đích danh giá trị đó, trước khi lập các bước khoan nhấp. Cross Drill còn kiểm tra từng chuyển động chạy dao nhanh đi vào đoạn theo lượng chạy dao so với bán kính phôi, và từ chối chuyển động chạy dao nhanh cắt ngang trục chính hoặc đưa mép mũi khoan vào trong bán kính phôi.

Lỗ xuyên tâm là công việc của đầu dao động lực: chúng cần máy tiện hoặc máy tiện phay có đài dao. Trên máy phay, máy cắt plasma, máy cắt tia nước, máy laser, máy cắt dây EDM hoặc máy xung EDM, **Generate** từ chối nguyên công khoan Cross Drill và nêu đích danh nó ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (lỗ xuyên tâm là công việc của đầu dao động lực - máy đang lắp không có đài dao)). **Detect holes** trên máy phay bỏ qua lỗ hướng tâm và cho biết nó ở đâu và cần làm gì: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (lỗ hướng tâm đã bị bỏ qua: máy là máy phay không có đài dao - hãy khoan nó trong một gá đặt hướng về phía lỗ).

Nguyên công khoan ngang (cross drill) có thể dùng mô hình độ trung thực giảm khi sai số lưới của nó vẫn còn chừa lại một dung sai kiểm tra dương. CamCraft tăng khoảng cách dừng trước, đoạn vào dao, tầm với và khoảng hở đầu kẹp dao theo yêu cầu để bù cho sai số đó. Nó cũng siết chặt các phép kiểm tra va chạm với chi tiết và kiểm tra chạy dao nhanh hướng tâm. Nếu sai số dùng hết toàn bộ dung sai, hãy nhập lại mô hình với ngân sách mặt tam giác STEP cao hơn.

Chu trình **Bore** (chu trình tiện móc lỗ được khai triển thành các chuyển động riêng: tiến vào theo lượng chạy dao, rồi chạy dao nhanh ra) cần dừng trục chính trước khi lùi dao. Heidenhain, TinyG và Carvera không làm được điều đó, nên chúng từ chối chu trình này, dù có hay không có thời gian dừng: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (tiện móc lỗ cần dừng trục chính trước khi lùi dao nhanh - bộ hậu xử lý này không hỗ trợ chu trình tiện móc lỗ được khai triển thành các chuyển động riêng; bị từ chối, không xuất mã). Khoan thông thường vẫn dùng được trên các bộ hậu xử lý đó. Hãy chọn bộ hậu xử lý khác hoặc chu trình khác.

Việc phát hiện lỗ giữ riêng các lỗ đồng trục nằm trên những tấm tách biệt. Hai lỗ tiện thẳng hàng với nhau qua một khoang kín (khoang có thành rộng hơn các thành ở mỗi bên của nó, nên dù từ đầu nào cũng không có dao thẳng nào với tới được) là hai lỗ, mỗi lỗ là lỗ kín tại khoang đó, chứ không phải một lỗ xuyên có bậc đi ngang qua khoảng trống.

Trên các nguyên công Khoan (Drill), Phay lỗ (Bore) và Ren (Thread), mỗi nhóm Start point (điểm bắt đầu) và Exit point (điểm ra dao) có một nút **Pick**: nhấp vào một lỗ sẽ ghi tâm của lỗ đó. Nhấp mà không trúng lỗ nào thì không ghi gì, và dòng trạng thái cho biết điều đó. Nguyên công Khoan có taro (**Tap (rigid)**, **Tap (floating holder)**, hoặc Auto với mũi taro) từ chối lỗ chưa được khoan bởi bất cứ thứ gì. CamCraft đọc phôi thô bên trong vòng tròn đường kính trong của ren từ đỉnh xuống đến điểm thấp nhất của mũi taro, và ở chỗ phôi thô cản đường thì đọc phần phôi mà các nguyên công trước đó của gá đặt để lại. Lỗ vẫn còn kín bị từ chối, kèm thông báo nêu đích danh lỗ đó, cùng vị trí của nó, độ cao đang cản đường và đường kính trong của ren cần khoan: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (thêm một nguyên công khoan có đường kính tối thiểu bằng đường kính trong của ren, sâu hơn mũi taro, trước khi taro). Nếu trước đó không có gì được cắt, hoặc không đọc được một chương trình chạy trước, thì lỗ được tính là chưa mở. Gá đặt không có phôi không bao giờ được coi là khoảng trống, nên ở đó chỉ chương trình chạy trước mới có thể mở lỗ. Di chuyển nguyên công Khoan ra sau nguyên công taro sẽ đánh dấu nguyên công taro là đã lỗi thời.

Khoan (Drill), Phay lỗ (Bore) và Ren (Thread) không còn báo lẹm dao ở mọi chuyển động khi một lỗ kín có đáy mỏng nằm trên một khoảng hở phía dưới và dao lọt vừa lỗ. Đáy mỏng không còn làm khoảng hở bên dưới hiện ra như một thành của lỗ. Một thành nằm trong lỗ, chẳng hạn mặt phẳng của lỗ hình chữ D, hoặc một lỗ trên mô hình hẹp hơn lỗ đã khai báo, vẫn chặn việc xuất mã.

**Các trường hợp từ chối thường gặp:** "no holes to drill" (không có lỗ nào để khoan); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (mũi dao gặp thép sau miệng lỗ, chưa đạt chiều sâu yêu cầu - hãy chỉnh chiều sâu và kích thước khớp với mô hình); "tap leaves no thread core" (mũi taro không chừa lại lõi ren); taro vào một lỗ chưa được khoan.

## Gia công lỗ (Bore)

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Hình chiếu nội suy tròn bên trong một lỗ.](../../../operation-paths.svg#Bore)

**Dùng cho:** phá thô và gia công tinh một lỗ bằng dao phay ngón nhỏ hơn lỗ. Chiến lược **Rings** cắt các lỗ rộng theo những vòng đồng tâm, từng tầng một: ở mỗi tầng, dao ăn xuống tại tâm, các đường quét hướng tâm mở từng dải vòng, và vòng cuối cùng gia công tinh thành lỗ. Chiến lược **Helical** cắt một lỗ bậc hoặc một lỗ có đường kính tối đa gấp đôi đường kính dao mà không ăn dao dọc trục (xem bên dưới). Hãy chọn nguyên công Phay lỗ (Bore) thay vì chu trình tiện móc lỗ của nguyên công Khoan (Drill) khi không có cán dao tiện lỗ đúng kích thước.

**Chọn:** các lỗ, được tìm bằng **Detect holes**.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Chiều sâu cắt (bước của đường xoắn ốc, Helix pitch, đối với Helical) | 5 |
| Chiều cao | Bottom Z | đáy riêng của từng lỗ |
| Số lượt chạy dao | Chiến lược | Rings (từng tầng một) |
| Số lượt chạy dao | Lượt chạy tinh lặp lại (chỉ Helical) | tắt |
| Số lượt chạy dao | Lượt chạy bắt đầu tại (chỉ Rings) | Auto |
| Số lượt chạy dao | Lượng dư | 0 |
| Số lượt chạy dao | Dung sai | 0.01 |

**Pass starts at** đặt thứ tự của các vòng ở mỗi tầng. **Auto** cắt từ tâm ra ngoài và kết thúc trên thành lỗ. Lỗ không có thành trong, nên **Inside** cho cùng thứ tự đó. **Outside** cắt vòng sát thành trước rồi đi dần vào tâm. Mỗi tầng vẫn bắt đầu bằng việc ăn xuống tại tâm.

**Các trường hợp từ chối thường gặp:** "boring needs at least one hole" (nguyên công Phay lỗ (Bore) cần ít nhất một lỗ); "clearance plane below a hole entry" (mặt phẳng an toàn thấp hơn điểm vào dao của một lỗ).

Với lỗ kín, khoảng cách giữa các vòng được tính theo tầm với của dao tại đáy, nhờ đó dao phay bo góc không để lại gờ sót trên đáy ở phía trong. Lỗ nhỏ chỉ giữ một vòng khi các dải đáy của vòng đó gặp nhau. Phương án cần hơn 4,096 (bốn nghìn không trăm chín mươi sáu) vòng sẽ bị từ chối trước khi tạo đường chạy dao; hãy xem lại kích thước lỗ và dao.

Trang Phay lỗ (Bore) có nhóm **Entry**: ăn dao dọc trục (mặc định), **Ramp** hoặc **Helix**. Góc đường nghiêng và góc đường xoắn ốc khi tiếp cận giới hạn mỗi lần đi xuống. Kiểu vào dao theo đường nghiêng hoặc đường xoắn ốc dùng được cả với lỗ chỉ rộng hơn dao 0.025 mm. Kiểu vào dao Arc bị từ chối, và thông báo nêu đích danh kiểu này.

Kiểu vào dao **Ramp** của Phay lỗ (Bore) đi zíc zắc dọc theo lượt quét hướng tâm đầu tiên. Nếu không đặt góc vào dao thì góc là 3 độ. Góc của đoạn nối được đặt riêng không làm đường vào dốc hơn. Nếu lượt quét quá ngắn, đường chạy dao ghi rõ rằng nó thay bằng ăn dao dọc trục ở tốc độ tiến dao ăn dọc trục; lần đi xuống lại một vòng cũng được nêu trong các ghi chú vào dao.

### Chiến lược Helical

Đặt **Strategy** thành **Helical** trên tab Passes. Với mỗi lỗ, dao di chuyển đến phía trên lỗ ở chiều cao an toàn và đi xuống đến chiều cao ăn dao dọc trục phía trên vật liệu. Sau đó dao cắt một đường xoắn ốc liên tục, với lưỡi cắt nằm trên thành lỗ hoàn thiện, từ đó đến đáy lỗ. Tại đáy, dao chạy một vòng tròn phẳng trọn vẹn để loại bỏ bậc dốc còn lại. Sau đó dao rời thành lỗ vào tâm và lùi dao. **Spring pass** thêm một vòng tròn đáy thứ hai, không tăng thêm chiều sâu. Với lỗ xuyên, đường xoắn ốc tiếp tục đi quá đáy một đoạn bằng khoảng xuyên quá (break-through).

Tab Heights gọi chiều sâu cắt là **Helix pitch**: độ hạ xuống sau mỗi vòng của đường xoắn ốc. **Climb milling** trên tab Feeds đặt chiều chạy (phay thuận là ngược chiều kim đồng hồ, G3). Đường xoắn ốc dùng tốc độ tiến dao theo đường nghiêng của tab vào dao (Lead-in) nếu bạn có đặt, nếu không thì dùng tốc độ tiến dao khi cắt. Khi giới hạn **Engagement** của tab vào dao (Lead-in) được bật, tốc độ tiến dao của đường xoắn ốc và của vòng tròn đáy thứ nhất được điều chỉnh tỷ lệ theo giới hạn, và các ghi chú của đường chạy dao nêu rõ điều đó. Lượt spring pass giữ nguyên tốc độ tiến dao khi cắt. Các đoạn nối giữa các mức của tab vào dao (Lead-in) không áp dụng, vì đường xoắn ốc không có các mức.

Một đường xoắn ốc chỉ dọn sạch đáy khi mép trong của dao chạm tới tâm. Với dao phay ngón đầu phẳng, lỗ lớn nhất bằng hai lần đường kính dao (cộng hai lần lượng dư): dao phay ngón Ø6 cắt được lỗ đến Ø12. **Detect holes** bỏ qua lỗ rộng hơn và nêu tên lỗ đó. Hãy dùng chiến lược Rings hoặc dao lớn hơn cho lỗ đó.

Dao không cắt tâm có một lõi không cắt ở trục dao (bằng một phần tư đường kính dao, cùng quy tắc như khi ăn dao dọc trục). Đường xoắn ốc chỉ cắt đến trục lỗ khi đường tròn trên thành lỗ cách trục ít nhất bằng khoảng đó, vì vậy lỗ nhỏ nhất cho loại dao này bằng đường kính dao cộng một nửa đường kính dao (cộng hai lần lượng dư): Ø9 với dao phay ngón Ø6. Dao cắt tâm không có giới hạn này.

**Pass starts at** không áp dụng cho chiến lược Helical, vì một đường xoắn ốc cho mỗi lỗ thì không có thứ tự các vòng. Hãy giữ ở **Auto**.

Ví dụ: một lỗ bậc M6, Ø11 x 7 sâu, dùng dao phay ngón đầu phẳng Ø6 và bước xoắn 1 mm. Dao bắt đầu đường xoắn ốc ở 2 mm phía trên vật liệu (chiều cao ăn dao dọc trục mặc định) và chạy chín vòng xuống đến đáy. Sau đó dao cắt một vòng tròn đáy.

**Các trường hợp Helical bị từ chối:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (lỗ quá rộng cho một đường xoắn ốc với dao này: đường xoắn ốc để lại một lõi ở đáy); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (đường xoắn ốc trong lỗ đi xuống quá dốc: hãy đặt chiều sâu cắt, tức bước xoắn, bằng giá trị đã nêu hoặc nhỏ hơn) (giá trị này được làm tròn xuống, nên bạn có thể nhập đúng như hiển thị). Đường xoắn ốc dốc hơn 15 độ thì gần như là ăn dao dọc trục. Điều này xảy ra ở lỗ chỉ rộng hơn dao một chút. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (lỗ quá nhỏ cho đường xoắn ốc với dao không cắt tâm); "Pass starts at ... is not available with the Helical strategy" (không dùng được Pass starts at với chiến lược Helical).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

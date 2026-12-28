+++
title = "Các nguyên công phay 3D"
description = "Mỗi mục dành cho một loại phay 3D: công dụng, các thiết lập chính và giá trị mặc định, những gì nó chọn, và các trường hợp từ chối bạn dễ gặp nhất."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này là tài liệu tham chiếu cho các loại trong nhóm **Milling 3D** trên ribbon [nguyên công](@/guide/operations/_index.md): 3D Pocket (phay hốc), 3D Finish (gia công tinh) và Deburr (phá ba via). Về bản thân các tab và những gì một cú nhấp chọn được, xem trang đó; về ý nghĩa chung của một lần từ chối, xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

Chiều dài tính bằng mm (inch trong tài liệu dùng inch), tốc độ tiến dao tính bằng mm/min (in/min). Các giá trị mặc định dưới đây là giá trị ban đầu của một nguyên công vừa tạo: tốc độ tiến dao 1200, tốc độ tiến dao khi ăn dao dọc trục 300, phay thuận bật, chiều cao an toàn 25 phía trên đỉnh phôi, đỉnh đặt tại đỉnh mô hình, đáy đặt tại đáy mô hình, chiều sâu cắt 5 và bước dịch dao ngang 3. Nguyên công được đổi loại vẫn giữ các số nó đã có. Một nguyên công 3D Pocket (phay hốc) mới được tạo kèm dao sẽ đặt kích thước đường xoắn ốc vào dao bằng 0.4 x bán kính dao, làm tròn đến 0.01 mm và giới hạn không quá bán kính dao. Khi không có dao, bán kính đường xoắn ốc ban đầu là 1.

Cả ba loại làm việc trực tiếp từ mô hình: vùng gia công là bóng của mô hình nhìn từ trên xuống, còn các mức, bề mặt và cạnh được lấy từ các mặt tam giác (facet) của mô hình. Deburr (phá ba via) có thể thu hẹp tập cạnh bằng các chuỗi được chọn, như mô tả dưới đây. 3D Pocket (phay hốc) và 3D Finish (gia công tinh) dùng các thiết lập Boundary trên tab Geometry (đường bao giới hạn, lượng offset, các đường biên bổ sung) để gia công một vùng nhỏ hơn; **3D Pocket** còn hỗ trợ các bề mặt và cạnh được bảo vệ **Do not touch** (giữ cho rãnh xoắn, chuôi dao và đầu kẹp dao không chạm vào chúng trong mọi lượt cắt, lần vào dao, lần nâng dao giữa các lớp vỏ, lượt cắt phần dư và đoạn nối chạy dao nhanh, ở khoảng **Clearance** đã cấu hình cộng với **Stock to leave**, được tô sáng trong khung nhìn khi đang được chọn). Deburr không có vùng nào để giới hạn.

**Thay đổi định dạng tệp không tương thích ngược:** tính năng bảo vệ Do not touch dùng định dạng dự án phiên bản 73. Các bản dựng chỉ đọc được phiên bản 72 trở về trước sẽ từ chối tệp mới hơn thay vì bỏ phần bảo vệ. Các dự án cũ hơn được mở với phần bảo vệ để trống. Hãy giữ một bản sao cũ khi bạn cần dùng bản dựng cũ hơn.

Trong một gá đặt phay được căn theo chi tiết, **3D Pocket**, **3D Adaptive** và **3D Finish** đọc mô hình, các độ cao và các mục điều khiển vùng theo hệ tọa độ của gá đặt đó. Các bề mặt nguồn được chọn và các mục điều khiển Boundary được hỗ trợ ở đó. Điều này không cho phép nghiêng mặt phẳng nguyên công hay các loại khác chưa được kiểm chứng; những trường hợp đó vẫn bị từ chối với thông báo nêu đích danh. Xem [Gá đặt](@/guide/set-up/setups.md).

Mỗi loại đều kiểm tra dao của nó: 3D Pocket (phay hốc) cắt bằng dao phay ngón đầu phẳng, dao phay cầu hoặc dao phay bo góc; 3D Finish (gia công tinh) bằng dao phay cầu (hoặc, chỉ riêng trong kiểu Waterline, dao phay ngón đầu phẳng hoặc dao phay bo góc); Deburr (phá ba via) bằng dao vát mép. Dao sai loại bị từ chối, và thông báo nêu đích danh dao đó ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), còn tài liệu không có dao phù hợp sẽ được yêu cầu thêm một dao vào thư viện dao.

Màu xanh dương thể hiện chuyển động của nguyên công; nét đứt màu cam thể hiện tiếp cận và lùi dao; màu xám thể hiện phôi. Các sơ đồ này không phải là đường chạy dao NC được tạo ra và không có tỷ lệ.

<a id="3d-pocket"></a>

## 3D Pocket (phay hốc)

<!-- catalog:examples:start -->
**Các ví dụ**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Hình chiếu các lượt gia công thô ở những mức kế tiếp nhau quanh một mô hình 3D.](../../../operation-paths.svg#Pocket3D)

**Dùng để:** gia công thô một chi tiết 3D theo từng mức, từ Top Z xuống Bottom Z. Ở mỗi mức, dao dọn sạch xung quanh phần vật liệu nhô cao hơn mức đó, nên các mức đi theo hình dạng của mô hình chứ không theo một đáy phẳng duy nhất. Chọn nó thay cho 2D Pocket (phay hốc) khi chi tiết có hình dạng 3D, và chừa lại lượng dư để một nguyên công 3D Finish (gia công tinh) cắt đi.

**Đối tượng chọn:** không cần chọn gì; nó gia công thô xung quanh toàn bộ mô hình. Các nguyên công đứng trước nó trong chương trình được tính đến: nó chỉ cắt ở nơi vật liệu vẫn còn lại sau các nguyên công đó.

Đường chạy dao gia công thô toàn mô hình dọn ra đến đường bao phôi, kể cả phôi nằm xa bên ngoài đường bao bóng của mô hình. Tại rãnh khuyết hở một bên, nó chạy quá cạnh hở để không để lại gờ rộng bằng bán kính dao. Các chi tiết khác vẫn được bảo vệ; đường chạy dao cắt vào một chi tiết như vậy sẽ sinh cảnh báo và không thể xuất qua bộ hậu xử lý. Các vùng được chọn và các vùng do Boundary khống chế vẫn giữ các giới hạn đã nêu của chúng. **3D Adaptive** dùng chính đường chạy dao gia công thô này với chiến lược thích ứng của nó.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Chiều sâu cắt | 5 |
| Chiều cao | Nhảy dao thấp hơn mức an toàn (lùi dao Retract Z) | tắt: mọi đoạn nối đều đi lên đến Clearance Z |
| Số lượt chạy dao | Bước dịch dao ngang | 3 |
| Số lượt chạy dao | Lượng dư | 0 |
| Số lượt chạy dao | Chiến lược | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Số lượt chạy dao | Lượt chạy dao bắt đầu tại (Pass starts at) | Auto (Inside, Outside: được Waterline, Offset rings và các mức dự phòng của chiến lược thích ứng (Adaptive) sử dụng) |
| Số lượt chạy dao | Optimal load (% của D) | khoảng 14.6 (được chiến lược thích ứng (Adaptive) và Offset rings sử dụng) |
| Số lượt chạy dao | Phương pháp (chỉ cho chiến lược thích ứng) | Spiral (phay Trochoidal) |
| Số lượt chạy dao | Lớp vỏ offset (Offset shells) | tắt |
| Số lượt chạy dao | Gia công thô phần dư (Rest roughing) | tắt |
| Số lượt chạy dao | Tối ưu tốc độ tiến dao | tắt |
| Lead in / Lead out (vào dao / ra dao) | Vào dao | Đường xoắn ốc (Helix), bán kính theo cỡ dao (1 khi không có dao); cũng có Plunge (ăn dao dọc trục), Ramp và Arc |
| Lead in / Lead out (vào dao / ra dao) | Giữa các lượt cắt / Giữa các mức | Giữ dao ở dưới / Mặt phẳng Clearance |

Chiến lược thích ứng (Adaptive) lập đường cho mỗi mức với tải không đổi; mức nào bị bộ lập đường của nó từ chối thì được cắt bằng Offset rings, và đường chạy dao nêu rõ điều đó. Mức như vậy bắt đầu các vòng tại nơi mà **Pass starts at** chỉ định (Inside hoặc Outside); với Auto, nó giữ thứ tự của Offset rings, và một ghi chú của đường chạy dao nêu tên phía bắt đầu. Với chiến lược thích ứng, **Method** chọn Spiral hoặc Trochoidal. Kiểu phay trochoidal (Trochoidal) dọn từng mức bằng các vòng lặp nằm trong vùng của mức đó. Các vòng lặp vào dao bằng đường xoắn ốc tiện lỗ riêng của chúng và nối với nhau phía trên mặt phẳng lùi dao, nên các thiết lập Entry và đoạn nối không được dùng ở mức trochoidal. Mức mà các vòng lặp không cắt được sẽ được cắt theo phương án Spiral, và đường chạy dao nêu Z của mức đó. Offset shells và gia công thô phần dư (Rest roughing) giữ Offset rings. **Offset shells** cho các vòng đi theo bề mặt của mô hình giữa các mức, nên thành dốc đứng được cắt như đường chạy dao theo mức Z không đổi (waterline) thay vì thành bậc thang. **Rest roughing** thêm một loạt mức kết thúc với bước bằng một nửa cho phần mà các mức còn để sót lại. **Feed optimization** giảm tốc độ ở những lát cắt nặng hơn xuống dưới tốc độ tiến dao đã lập trình (không bao giờ vượt quá tốc độ đó).

**Bước dịch dao ngang lớn nhất.** Bước dịch dao ngang rộng hơn bề rộng mà đầu dao cắt sạch được sẽ để lại các gờ giữa các hàng của Zigzag và Auto, hoặc một cột vật liệu chưa cắt ở giữa các vòng của Waterline. Do đó giới hạn phụ thuộc vào đầu dao, và các vòng lấy một nửa bước dịch dao ngang của các hàng:

| Công cụ | Zigzag và Auto | Waterline |
|---|---|---|
| Dao phay ngón đầu phẳng | đường kính | một nửa đường kính |
| Dao phay góc R | phần đáy phẳng (đường kính trừ hai lần bán kính góc) hoặc 0.6 lần đường kính, lấy giá trị lớn hơn | một nửa giá trị đó |
| Dao phay cầu | 0.6 lần đường kính | 0.3 lần đường kính |
| Dao phay gắn mảnh có góc nghiêng chính nhỏ hơn 90 degrees | phần phẳng ở đầu dao: 48.4 mm đối với dao phay mặt đầu 45 độ, dù đường kính công bố của nó là 60 mm | một nửa phần phẳng ở đầu dao: 24.2 mm |

Dao phay cầu, hoặc dao phay góc R có bán kính góc lớn, tại giới hạn của nó để lại các gờ cao nhiều nhất bằng một phần mười đường kính của nó.

Bước dịch dao ngang lớn hơn sẽ bị từ chối, và thông báo nêu đích danh lỗi này ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (bước dịch dao ngang để lại các dải mà dao không với tới được)). Rotary Offset và Multi-Axis Rough có cùng các giới hạn này.

Khi **3D Adaptive** phải chuyển sang dùng Offset rings, nó đưa ra cảnh báo **Adaptive fell back to Offset rings**, đếm một lần cho mỗi mức (và vùng) phải chuyển. Phần trạng thái trên trang nguyên công liệt kê từng ghi chú chuyển đổi bên dưới cảnh báo: các ghi chú nêu tên từng vùng và lý do bộ lập đường chạy dao thích ứng không cắt được vùng đó. Ví dụ, một lớp vỏ bù (offset shell) vẫn giữ Offset rings vì các đường quay về có nhấc dao của phương án thích ứng chỉ được chứng minh an toàn trên mặt phẳng. Cảnh báo chuyển đổi này chỉ mang tính tham khảo: **việc xuất mã (post) không bị chặn**, vì các vòng vẫn được kiểm tra xác minh. Cảnh báo va chạm hoặc lẹm dao vẫn chặn việc xuất mã. Để thay đổi phương án, hãy xem vùng được nêu tên, điều chỉnh chiến lược hoặc thông số của nó, rồi tạo lại.

**Đoạn nối cạnh phôi còn sót.** Ở nơi một nguyên công trước đã để lại phôi trên thành (ví dụ lượng dư chừa lại, hoặc do dao quá lớn so với góc), đoạn nối đi xuống cạnh thành đó sẽ không chạy dao nhanh xuyên qua phần phôi này. Nó chạy dao nhanh xuống đến ngay phía trên phần phôi còn sót rồi đi tiếp với tốc độ tiến dao khi ăn dao dọc trục, trên cùng một đường thẳng. Với dao phay cầu hoặc dao phay góc R, góc dao cũng được tính đến: nếu một lần chạy dao nhanh có góc bo của dao quét qua phần phôi còn sót cạnh thành thì đoạn đó cũng được chạy với tốc độ tiến dao theo cách tương tự. Ghi chú của đường chạy dao cho biết điều này, và nếu trong chương trình vẫn còn một lần chạy dao nhanh xuyên qua phần phôi như vậy, Verify sẽ từ chối và nêu đích danh nó.

**Các thông báo từ chối thường gặp:** "nothing to cut: the model fills the pocket at every level" (không có gì để cắt: mô hình lấp đầy hốc ở mọi mức); "nothing left to cut - the operations ahead in the program already machined this area" (không còn gì để cắt - các nguyên công trước trong chương trình đã gia công vùng này); "helix radius must be positive and at most the tool radius" (bán kính đường xoắn ốc phải dương và không lớn hơn bán kính dao); "optimal load must be in (0, 50] % of the tool diameter" (tải tối ưu phải nằm trong khoảng phần trăm này của đường kính dao); "retract plane sits inside the material" (mặt phẳng lùi dao nằm bên trong vật liệu).

Khi vẫn còn khoảng trống nhưng dao không lọt vào được, thông báo từ chối nêu đường kính dao và lượng dư chừa lại. Chỉ dùng dao nhỏ hơn hoặc giảm lượng dư gia công nếu công việc cho phép. Trường hợp này khác với trường hợp mô hình lấp đầy mọi mức, khi đó không có gì để phá.

Trước khi tạo một 3D Pocket thẳng đứng, CamCraft kiểm tra xem phần cán dao hoặc đầu kẹp dao rộng hơn có chạm tới vật liệu tại **Bottom of Part Z** hay không. Chỉ chạm nhẹ cũng bị từ chối. Thông báo nêu tên dao và dải cán dao hoặc đầu kẹp dao của nó: hãy nâng Bottom of Part Z hoặc dùng dao có tầm với dài hơn. Phép kiểm tra chiều sâu này thiên về an toàn, không tính đến khoảng trống ngang hay vật liệu đã được lấy đi trước đó, nên một công việc sâu vẫn có thể bị từ chối ngay cả khi có vẻ còn khoảng hở bên hông.

3D Pocket nhận một điểm bắt đầu và một điểm ra dao. Mỗi mức đi xuống trên vòng đầu tiên của nó tại điểm gần điểm bắt đầu nhất. Các hàng Zigzag bắt đầu từ đầu gần hơn của chúng. Nguyên công kết thúc trên vòng cuối cùng tại điểm gần điểm ra dao nhất. Điểm chọn không thể thực hiện được sẽ bị từ chối, và thông báo nêu đích danh nó. Chiến lược thích ứng (Adaptive) và gia công thô phần sót (Rest roughing) từ chối các điểm chọn này, và thông báo nêu đích danh chúng.

Một mức hình tròn dưới Adaptive (thích ứng) dùng đường xoắn ốc ngắn. Nhiễu làm tròn số khi offset trong đường bao không còn tạo ra phương án dài gấp ba lần nữa.

Nguyên công gia công phần sót (3D Pocket, Multi-Axis Rough, rest 2D Pocket hoặc 2D Adaptive) mô phỏng các nguyên công phía trước trong tác vụ nền của nó. GUI và các lệnh gọi MCP vẫn phản hồi trong khi nguyên công đang được chuẩn bị.

Khi một lượt chạy dao bắt đầu lại bên trong một mức sau khi nhảy qua ở Retract Z hoặc Clearance Z (ví dụ, ở phía bên kia của một đảo), CamCraft kiểm tra xem trước đó đã có chuyển động cắt thẳng nào ở độ sâu đó hoặc thấp hơn đi qua điểm bắt đầu lại hay chưa, để chứng minh rằng toàn bộ đĩa dao đều thông thoáng (các cung tròn không chứng minh được sự thông thoáng của toàn bộ đĩa). Nếu không chứng minh được toàn bộ đĩa thông thoáng và **Entry** không phải là **Plunge**, CamCraft thử các cách đi xuống sau theo thứ tự mà không cắt ngang một chuyển động trước đó hay ăn dao dọc trục vào khối đặc: **Entry** của chính nguyên công (**Helix**, **Ramp** hoặc **Arc**) từ mặt phẳng cắt phía trên; vào dao nghiêng kiểu zig-zag dọc theo lượt chạy dao (ghi chú `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); hoặc ăn dao dọc trục thẳng xuống (ghi chú `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Khi **Entry** là **Plunge** với dao cắt tâm, hoặc khi đã chứng minh được toàn bộ đĩa thông thoáng, điểm bắt đầu lại ăn dao dọc trục mà không có ghi chú.

Nếu dao đã tắt **Centre cutting**, khi một lượt chạy dao bắt đầu lại bên trong một mức, CamCraft cũng kiểm tra xem các chuyển động cắt trước đó ở độ sâu đó hoặc thấp hơn đã làm sạch vùng lõi của dao hay chưa (trong phạm vi một nửa bán kính dao, hoặc một phần tư đường kính dao, quanh đường tâm tại điểm bắt đầu lại). Khi vùng lõi vẫn còn nằm trong phôi chưa cắt, CamCraft thử **Helix** hoặc vào dao nghiêng kiểu zig-zag dọc theo đường cắt đầu tiên, và nếu cả hai đều không vừa thì từ chối nguyên công, đồng thời nêu đích danh lỗi (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Khi các đường cắt trước đã làm sạch vùng lõi, CamCraft vẫn thử **Helix** hoặc **Ramp** không vướng vật liệu trước; nếu cả hai đều không vừa, nó không từ chối nguyên công mà ăn dao dọc trục trên vùng lõi đã làm sạch, kèm ghi chú `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Các bề mặt đã chọn giới hạn việc phá vật liệu.** 3D Pocket có chọn bề mặt chỉ phá trong vùng hình chiếu của các bề mặt đã chọn, được xác định theo cách 3D Finish xác định chúng và được cắt gọn theo vùng gia công. Lựa chọn không thể giới hạn việc phá vật liệu sẽ bị từ chối kèm thông báo nêu đích danh, chứ không được hiểu là toàn bộ mô hình: không có bề mặt nào, một thành chỉ nhìn thấy theo cạnh dọc theo trục dao, điểm chọn trên nhiều mô hình, hoặc vùng hình chiếu nằm ngoài vùng gia công. 3D Pocket không có điểm chọn, hoặc chọn toàn bộ đối tượng, sẽ phá toàn bộ mô hình. Hốc hở ra cạnh chi tiết được cắt vượt qua cạnh hở, như trong 2D Pocket; rãnh khuyết hẹp hơn dao sẽ bị từ chối kèm thông báo nêu đích danh.

**Dao không cắt tâm (dao phay mặt đầu).** CamCraft vào dao ở mỗi mức theo thứ tự sau: từ khoảng trống bên ngoài, cách xa chi tiết, rồi tiến dao vào theo phương ngang; nếu không được thì vào dao nghiêng; không bao giờ ăn dao dọc trục vào kim loại. Với mọi dao loại này, 3D Pocket cho toàn bộ mô hình vào mỗi mức bằng cách ăn dao dọc trục trong khoảng trống bên ngoài phôi, áp dụng cho các phương án Adaptive (thích ứng), và cho Offset rings và Waterline bắt đầu từ **Outside**. **Stock to leave** làm rộng dải trống đó, nên khi có lượng dư chừa lại, mức vẫn được vào dao từ khoảng trống. Bên trong một mức, khi lượt chạy dao bắt đầu lại sau một lần nhấc dao, trước tiên dao đi xuống tại đầu gần nhất, trong phạm vi một đường kính dao, của một đường cắt thẳng trước đó, nơi đĩa dao đã được làm sạch, rồi tiến dao vào từ đó; nếu không chứng minh được có đầu nào như vậy thì quy tắc vào dao ở trên vẫn áp dụng. Đoạn nối dùng để ghép hoặc bắt đầu lại không bao giờ cắt ngang một đường tiến dao đã thực hiện ở độ sâu của mức đó. Dao cũng có thể ăn dao dọc trục ở nơi chương trình phía trước (hoặc phần gia công sót của chính nguyên công, trong lượt thô của nó) đã làm sạch mọi thứ bên dưới đĩa dao, vì vậy dao phay mặt đầu gia công tinh sau khi gia công thô sẽ đi thẳng xuống nơi bước thô đã lấy hết phôi, thay vì vào dao nghiêng từ trên đỉnh.

Ở các mức Offset rings và Waterline bắt đầu từ **Outside**, vòng nào mà khoảng trống bên cạnh phôi chạm tới được sẽ được vào dao từ bên hông: dao đi xuống trong khoảng trống bên cạnh phôi rồi dẫn vào theo đường thẳng từ cạnh phôi gần nhất, thay cho vào dao nghiêng hoặc đường xoắn ốc. Đường dẫn vào chỉ được dùng khi đã chứng minh được là an toàn so với toàn bộ đường bao phôi và không cắt ngang đường cắt của chính mức đó; nếu không thì vòng đó giữ cách vào dao nêu ở trên. Các vòng ở những mức này được xuất qua bộ hậu xử lý dưới dạng các cung tròn đã khớp, không phải nhiều đoạn thẳng ngắn.

Khi bật **Entry positions (pre-drilled)**, mỗi mức của dãy mức thông thường vào dao bằng cách ăn dao dọc trục thẳng xuống một lỗ đã được chứng minh của một nguyên công khoan (Drill) phía trước trong cùng lần gá đặt; xem [Vào dao qua lỗ khoan sẵn](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D pocket: các mức gia công thô hốc kiểu waterline đang phá phôi phía trên một bề mặt vòm cong](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Các ví dụ**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Hình ảnh các lượt gia công tinh song song đi theo một bề mặt cong.](../../../operation-paths.svg#Finish3D)

**Dùng cho:** gia công tinh các bề mặt 3D bằng dao phay cầu, theo dung sai đã nêu. Một loại nguyên công bao gồm mọi kiểu đường chạy dao tinh; hãy chọn kiểu theo địa hình bề mặt. Dùng nó sau khi 3D Pocket đã gia công thô chi tiết.

**Điểm chọn:** không cần; đường chạy dao phủ toàn bộ mô hình. Với các thiết lập Boundary, đường chạy dao cho toàn bộ mô hình được cắt gọn theo vùng đó, và nó rời đi rồi vào lại qua mặt phẳng an toàn.

**Do not touch** trên **Geometry > Boundary > Boundaries** cũng bảo vệ các bề mặt hoặc chuỗi cạnh của mô hình trên 3D Finish. Chọn **Pick protected**, chọn các đối tượng, chọn **Done**, đặt **Clearance**, rồi nhấn **Apply**. CamCraft giới hạn vùng gia công tinh để toàn bộ cụm dao (rãnh xoắn, chuôi dao và bầu kẹp dao) không chạm vào các đối tượng đó, từ các độ sâu cắt lên đến mặt phẳng an toàn. Giá trị Clearance được cộng thêm vào **Stock to leave** khi giá trị này dương. Bước kiểm tra cuối cùng bao gồm các đường cắt, các đoạn vào dao, các đoạn nhấc dao và các đoạn nối chạy dao nhanh; đường chạy dao không an toàn sẽ bị từ chối và không thể xuất mã qua bộ hậu xử lý. Các đối tượng được bảo vệ vẫn được tô sáng khi nguyên công đang được chọn.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Chiều cao | Top Z / Bottom Z | đỉnh mô hình / đáy mô hình: mặt phẳng của vòng đầu tiên và mặt phẳng của mức cuối cùng |
| Chiều cao | Nhảy dao thấp hơn mức an toàn (lùi dao Retract Z) | tắt |
| Số lượt chạy dao | Kiểu chạy dao (Pattern) | Parallel |
| Số lượt chạy dao | Chiều cao nhấp nhô | 0.05 |
| Số lượt chạy dao | Dung sai dây cung | Auto: một phần tư chiều cao nhấp nhô (cusp) |
| Số lượt chạy dao | Bước dịch dao ngang | Auto: tính từ chiều cao nhấp nhô (cusp) và dao theo quy luật nhấp nhô bề mặt |
| Số lượt chạy dao | Bước tối thiểu | Auto |
| Số lượt chạy dao | Đoạn nghiêng giữa các đường / Vào dao theo đường nghiêng cho vòng | tắt / tắt |
| Số lượt chạy dao | Góc nghiêng (khi vào dao theo đường nghiêng) | 45° |
| Số lượt chạy dao | Bước dịch dao ngang vùng dốc (chỉ Steep and shallow) | Auto |
| Số lượt chạy dao | Đầu cầu tham chiếu (chỉ Pencil) | None: mọi góc lõm |
| Lượng chạy dao | Lượt chạy theo biên trước (chỉ Parallel) | tắt |
| Lượng chạy dao | Lượng chạy dao theo biên (cùng với lượt chạy theo biên) | Auto: lượng chạy dao của nguyên công |

**Boundary pass first** cắt một lượt dọc theo cạnh của vùng chạy dao song song kiểu Parallel trước các đường của nó, với **Boundary feed**. Khi đó, mỗi đường bắt đầu trong phần vật liệu mà lượt này đã cắt, nên chỉ phải cắt đúng bước dịch dao ngang của nó. Lượt này đi theo hình chữ nhật bao quanh các đường chạy dao song song. Nó có các giới hạn sau:

- Nó chỉ chạy với kiểu Parallel. Mọi kiểu khác đều bị từ chối khi ô này đang bật.
- Nó cần dao đầu cầu. Dao phay ngón phẳng hoặc dao phay bo góc bị từ chối khi ô này đang bật.
- Hình chữ nhật phải là cạnh của vùng mà các đường chạy dao cắt. Vùng tròn hoặc hình chữ L, hoặc hướng chạy bị xoay lệch khỏi các cạnh của vùng, sẽ bị từ chối: lượt này sẽ để lại một đoạn cạnh chưa được cắt. Thông báo nêu điểm mà lượt chạy không tới được.
- Điểm bắt đầu và điểm ra dao bị từ chối khi ô này đang bật.
- Các thiết lập Boundary, các bề mặt đã chọn và các đối tượng **Do not touch** cắt xén lượt này giống như mọi chuyển động khác. Lượt này không đi theo cạnh mà chúng tạo ra. Nếu chúng cắt vào vùng chạy dao song song, nguyên công bị từ chối khi ô này đang bật: hãy nới lỏng chúng, hoặc tắt ô này.

Tắt ô này để tạo nguyên công không có lượt chạy đó.

**Chord tolerance** giới hạn sai số khi các đoạn thẳng và cung tròn được khớp bám theo mô hình. Nó tách biệt với **Cusp height**, là thông số điều khiển khoảng cách giữa các lượt chạy dao. Hàng này bị ẩn đối với Pencil, Corner và Geodesic, là các kiểu không dùng thiết lập này.

Đối với các kiểu có thêm các vòng trên thành sau các lượt chạy vùng thoải, **Passes > Steep flanks** mặc định là **Waterlines**. Chọn **Leave uncut** (`waterlines: false`) để bỏ qua các vòng trên những sườn dốc hơn 45°. Nguyên công cảnh báo rằng các sườn dốc vẫn chưa được cắt. Kiểm tra lượng phôi còn lại trước nguyên công tiếp theo. Việc tạo đường chạy dao sẽ từ chối nguyên công nếu không có đường cắt nào ở vùng thoải. Waterline, Blend và Morph bắt buộc phải có các vòng này.

**Fill openings** mặc định là **Off**: đường chạy dao bám theo mô hình, kể cả các lỗ và mọi chi tiết hình dạng khác. Khi bạn nhập một bề rộng, các lỗ kín và hốc mà một đĩa có bề rộng đó không lọt vào được sẽ được che bằng một nắp tại miệng, nên các lượt chạy dao lướt qua phía trên và thành của chúng vẫn chưa được cắt. Nắp đi theo bề mặt xung quanh bắc ngang qua lỗ hở, nên các lượt chạy vẫn trơn tru khi đi qua nó. Ở nơi miệng lỗ quá cao, quá rộng hoặc có quá ít điểm để khớp nắp như vậy, lỗ hở giữ nắp phẳng, và ghi chú đường chạy dao cho biết có bao nhiêu lỗ như thế. Bước kiểm tra lẹm dao vẫn dùng mô hình thật. Geodesic, Pencil và Corner không thể che lỗ hở và bị từ chối, thông báo nêu đích danh kiểu đó; hãy xóa **Fill openings** hoặc chọn kiểu khác.

Khi **Ramp ring entries** đang bật, một đoạn nghiêng cho vòng không thể tạo được sẽ khiến nguyên công bị từ chối; nó không được thay bằng ăn dao dọc trục thẳng xuống, vì không có gì chứng minh rằng cú ăn dao dọc trục đó tránh được phần phôi còn lại. Thông báo từ chối nêu độ cao của đoạn nghiêng bị từ chối ("ramp entry at z ... refused", nghĩa là đoạn nghiêng vào dao tại z ... bị từ chối). Hãy dùng đường tiếp cận thông thoáng đã được chứng minh hoặc một chiến lược gia công tinh khác.

**Gap link** (`gap_link`) chọn cách 3D Finish vượt qua khoảng trống giữa các đoạn chạy trên bề mặt. **Jump**, mặc định, giữ cú nhảy có lùi dao. **Straight** thử một đoạn nối chạy với tốc độ tiến dao ở độ cao đầu dao của các đoạn chạy và kiểm tra quét đầu cầu so với mô hình. Ở nơi đường thẳng đó sẽ cắt vào mô hình, CamCraft giữ đoạn nối kiểu Jump. Vì vậy, Straight không bảo đảm chạy dao liên tục qua mọi khoảng trống. Lựa chọn này áp dụng cho các đoạn chạy dao song song; các vòng geodesic vẫn giữ các cú nhảy của chúng. Các dự án cũ hơn giữ Jump.

Khi **Hop below clearance (Retract Z)** đang bật, đoạn nối giữa hai vòng ở cùng một mức di chuyển ở độ cao lùi dao. CamCraft kiểm tra đoạn nối đó so với mô hình bằng cách quét đầu cầu. Nếu đoạn nối sẽ chạm vào mô hình, nó di chuyển ở độ cao an toàn (clearance). Chỉ độ cao của đoạn nối đó thay đổi. Đoạn nối không chạm mô hình thì giữ độ cao lùi dao. Chuyển động đi xuống vòng tiếp theo được kiểm tra từ độ cao mà đoạn nối đó dùng.

Với dao phay cầu thì không có chiều sâu cắt (stepdown): các mức hạ xuống theo 2 x sqrt(bán kính dao x Cusp height), nên nhấp nhô dưới đầu cầu xấp xỉ bằng Cusp height (lớn hơn một chút khi Cusp height thô).

**Dao phay ngón phẳng hoặc dao phay bo góc (chỉ Waterline).** Chọn kiểu Waterline và nhập **Stepdown**. Mọi mức từ Top đến Bottom được cắt thành các vòng kín trọn vẹn quanh chi tiết bằng các chuyển động thẳng, được tính theo đúng hình dạng của dao, nên vùng thoải giữa các mức còn lại vết bậc. Dao chạy dao nhanh không thấp hơn 1 mm phía trên đỉnh mô hình và phôi, và từ đó đi xuống, đi lên với lượng chạy dao. Các mức được tính trên lưới đã nhập và được kiểm tra so với lưới đó, giống như với dao phay cầu: lưới STEP mặc định có thể nằm sâu tới 0.005 mm bên trong bề mặt thật, nên đường chạy dao không chạm lưới vẫn có thể ăn vào mô hình CAD sâu tới mức đó. Verify kiểm tra lẹm dao cho các đường cắt này bằng dao thật và đo lượng phôi mà chúng để lại. Vết bậc giữa các mức được hiển thị dưới dạng ghi chú nhấp nhô bề mặt và không chặn việc xuất mã qua bộ hậu xử lý, nên một đường Waterline sạch vẫn được xuất mã. Phôi còn sót ở góc hẹp hơn dao được nêu trong thông báo ("... mm left near move <n> where the flat or bull-nose cannot form the model") và chặn việc xuất mã: hãy dùng dao có bán kính phù hợp với góc. Mọi kiểu khác đều từ chối các dao này, thông báo nêu đích danh dao. Fill openings, vào dao theo đường nghiêng, đoạn nối thẳng qua khoảng trống, dung sai dây cung được nhập, các thiết lập điều khiển vùng, bề mặt đã chọn, các đối tượng 'Do not touch' và điểm bắt đầu hoặc điểm ra dao được chọn cũng bị từ chối đối với các dao này, thông báo nêu đích danh mục bị từ chối.

![Các lượt gia công tinh song song 3D của CamCraft chạy trơn tru trên mái vòm hình cầu bằng dao phay cầu](../../../images/guide/op-3d-finish-parallel.png)

Các kiểu chạy dao, theo thứ tự trong danh sách Pattern:

- **Waterline:** chỉ các vòng cùng mức trên thành.
- **Parallel**, **Parallel - multi**, **Scallop:** trước tiên là các đường trên vùng phẳng (dọc theo một trục toạ độ, cả hai trục toạ độ, hoặc các đường chéo), sau đó các vòng gia công các thành. **Ramp** là Parallel với vào dao nghiêng luôn bật.
- **Radial**, **Spiral**, **Morphed spiral:** các dây cung đi qua tâm, một đường cong cuộn dần vào trong, hoặc đường cong đó với khoảng cách vòng tính theo độ dốc bên dưới.
- **Contour**, **Project:** các vòng đồng tâm theo đường bao của mô hình, hoặc đường bao được chiếu nâng lên bề mặt.
- **Steep and shallow:** các vòng không đi vào vùng thoải, và các thành dùng khoảng cách riêng (Steep stepover).
- **Blend:** các đường đảm nhận vùng phẳng, còn các vòng đảm nhận mọi đoạn chạy trên vùng dốc hơn 30 độ, nên dải dốc đến 45 độ được cắt bởi cả hai và bậc thang ở ranh giới được gọt đi.
- **Flat:** chỉ các đáy.
- **Pencil**, **Corner:** chạy dọc theo từng góc lõm, làm sạch phần mà đầu cầu tham chiếu lớn hơn (Pencil) hoặc đầu cầu của chính nguyên công (Corner) để lại ở đó.
- **Geodesic:** các vòng tiến dần ra từ cạnh hở của mô hình dọc theo bề mặt. Khối đặc kín không có cạnh hở và bị từ chối.
- **Morph:** các vòng waterline cộng thêm một đường dẫn hướng nằm ở chính giữa, cách đều hai mức của mỗi cặp mức.
- **Flow:** các đường chạy theo thớ tự nhiên của bề mặt; trên vùng không có thớ, chúng trở thành đường chạy dao song song thẳng.

**Các thông báo từ chối thường gặp:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (gia công tinh cần dao phay cầu, còn dao đã nêu là loại khác); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (dao đã nêu là dao phay ngón phẳng: kiểu Parallel cắt bằng dao phay cầu - hãy chọn kiểu Waterline và nhập chiều sâu cắt, hoặc dùng dao phay cầu); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (Waterline với dao phay ngón phẳng hạ xuống theo lượng được nhập - hãy đặt chiều sâu cắt); "3D finish tolerance ... mm reaches the scallop ceiling" (dung sai gia công tinh chạm trần nhấp nhô bề mặt); "no surface reaches within one ball radius of the requested depths" (không có bề mặt nào nằm trong phạm vi một bán kính đầu cầu tính từ các độ sâu yêu cầu); "... needs ... levels (cap ...): refine the spacing or the tolerance" (cần số mức vượt giới hạn: hãy chỉnh lại khoảng cách hoặc dung sai); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (chạy dao song song cần số đường vượt giới hạn: hãy tăng bước dịch dao ngang hoặc dung sai); "geodesic needs an open boundary to march from - this model is a closed shell" (geodesic cần một biên hở để bắt đầu tiến ra - mô hình này là một vỏ kín); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (gia công tinh vùng phẳng không tìm thấy đáy nào phẳng trong phạm vi một dung sai ở các độ sâu đã lập trình); "pencil reference diameter ... does not exceed the op's ball" (đường kính tham chiếu của pencil không lớn hơn đầu cầu của nguyên công).

3D Finish nhận một điểm bắt đầu và một điểm ra dao. Hai điểm này chọn góc của đường chạy dao zigzag Parallel nơi đường cắt bắt đầu và nơi lượt chạy dao cuối cùng kết thúc. Điểm chọn mà đường chạy dao zigzag không thể giữ được sẽ bị từ chối, thông báo nêu đích danh điểm đó. Lượt chạy dao tinh kết thúc trên thành có thể lùi dao: phép kiểm tra không còn coi lần lùi dao đó là chạy dao nhanh trong chi tiết.

<a id="deburr"></a>

## Phá ba via

<!-- catalog:examples:start -->
**Các ví dụ**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Hình chiếu của đường chạy dao đi theo các cạnh hở của một mô hình 3D.](../../../operation-paths.svg#Deburr)

**Dùng để:** bẻ các cạnh hở của mô hình bằng dao vát mép: vành của một mô hình hở, hoặc một nếp gấp lồi nơi hai bề mặt gặp nhau. Mặt côn của dao nằm trên chỗ bẻ cạnh. Chọn nguyên công này thay cho 2D Chamfer khi cần bẻ nhẹ các cạnh của chính mô hình ở bất kỳ độ cao nào; chọn 2D Chamfer khi cần vát mép có chiều rộng và góc xác định trên các cạnh đã chọn.

**Chọn:** các chuỗi cạnh chỉ chọn những cạnh hở nằm trên các chuỗi đó. Khi chọn cả mô hình, hoặc khi phần chọn không chứa chuỗi cạnh nào, phá ba via tự động tìm các cạnh. Việc chọn bề mặt dùng để chỉ định mô hình; nó không giới hạn đường đi của dao trong bề mặt đó. Các thiết lập đường biên giới hạn bị từ chối: không có vùng nào để giới hạn. Thiết lập kích thước và số lượt nằm ở Geometry; không có tab Passes hay tab vào dao / ra dao (Lead in / Lead out) riêng.

| Thẻ | Thiết lập | Mặc định |
|---|---|---|
| Hình học | Chế độ bẻ cạnh | Constant width (hoặc Constant depth) |
| Hình học | Bề rộng vát cạnh | 0.5; hiển thị ở chế độ Constant width |
| Hình học | Chiều sâu bẻ cạnh | 0.25; hiển thị ở chế độ Constant depth |
| Hình học | Biên dạng bẻ cạnh | Chamfer (vát mép); Round (bo tròn) bị từ chối với dao vát mép hiện tại |
| Hình học | Số lượt chạy dao | 1 (1 đến 100) |
| Hình học | Góc cạnh tối thiểu | 40 độ đối với nguyên công mới |
| Hình học | Bỏ qua lỗ tròn | tắt; đường kính lỗ nhỏ nhất và lớn nhất là tùy chọn |
| Hình học | Cạnh không với tới được | Skip with note (hoặc Refuse) |
| Chiều cao | Window Top Z / Window Bottom Z | đỉnh mô hình / đáy mô hình |
| Lượng chạy dao | Tốc độ tiến dao / Tốc độ tiến dao khi ăn dao dọc trục | 1200 / 300 |

Trên **Geometry**, **Constant width** giữ cố định **chiều rộng dây cung** của mặt vát mép ngang qua cạnh. **Constant depth** giữ cố định chiều sâu vuông góc tính từ cạnh ban đầu đến bề mặt vát mép. Cả hai đều không phải là độ dịch Z trực tiếp của mũi dao: CamCraft tìm các điểm tiếp xúc của mặt côn với cả hai bề mặt kề nhau. Vành hở dùng một bề mặt thứ hai ảo, vuông góc. Bề mặt không có điểm tiếp xúc hợp lệ với mặt côn sẽ bị từ chối, chứ không được gán một đường cắt gần đúng.

Ví dụ, dây cung 0.5 mm trên cạnh 90 độ có chiều sâu bẻ cạnh vuông góc là 0.25 mm. Đặt **Number of passes** thành 2 để đạt đến mức bẻ cạnh đó bằng hai bước có kích thước bằng nhau, từ nông đến đủ kích thước. Mỗi lượt lùi dao về chiều cao an toàn trước khi vào lại. **Constant width** bỏ qua các góc nêm nhọn hơn 30 độ; **Constant depth** bỏ qua các góc nêm tù hơn 150 độ. Ghi chú của đường chạy dao báo cáo các cạnh bị bỏ qua này.

Các mặt phẳng **Window Top Z / Window Bottom Z** giới hạn mũi dao, không giới hạn bản thân cạnh. Cạnh chạy ra ngoài cửa sổ sẽ bị cắt ngắn dọc theo chính đường của nó. Mọi lượt chạy dao đều phải nằm lọt trong cửa sổ: "a pass leaves the tip window" (một lượt ra ngoài cửa sổ của mũi dao) nghĩa là hãy mở rộng cửa sổ hoặc dùng ít lượt hơn. **Round** vẫn chưa dùng được với dao vát mép côn đầu nhọn: "a Round break profile needs a ball-tipped cutter" (biên dạng bẻ cạnh bo tròn cần dao đầu cầu); hãy chọn **Chamfer**.

**Thay đổi tệp không tương thích:** định dạng dự án phiên bản 76 lưu cách định kích thước bẻ cạnh mới. Khi nạp nguyên công phá ba via của phiên bản 75 trở về trước, chiều rộng cũ được nhân với sqrt(2), chuyển khoảng lùi cạnh cũ thành chiều rộng dây cung trên cạnh 90 độ, và chọn một lượt Chamfer (vát mép) Constant width. Ví dụ, chiều rộng cũ 0.5 mm trở thành khoảng 0.7071 mm. Các bản dựng cũ hơn không đọc được định dạng dự án mới; nếu cần, hãy giữ một bản sao cũ, và tạo lại nguyên công phá ba via để kiểm tra các điểm tiếp xúc thực tế trên bề mặt trước khi xuất mã.

Trên Geometry, **Exclude the picked edges** thêm các chuỗi cạnh đã chọn vào danh sách loại trừ. Các cạnh bị loại trừ vẫn giữ sắc, kể cả khi chúng cũng được chọn để cắt. Nếu một chuỗi bị loại trừ không còn tồn tại thì bị từ chối, thông báo nêu đích danh chuỗi đó.

Góc cạnh tối thiểu loại các nếp gấp lồi nông ra khỏi tập cạnh tự động. Bộ lọc lỗ giữ nguyên, không gia công, vành của các lỗ tròn được nhận dạng có đường kính nằm trong khoảng đã nêu. Hai bộ lọc này không loại bỏ cạnh được chọn một cách tường minh. Mỗi nhóm bị bỏ qua tạo một ghi chú đường chạy dao. Các tệp cũ không có góc tối thiểu giữ giá trị không độ, nên tập cạnh tự động của chúng không thay đổi. Phần chọn chuỗi cạnh đã lưu nay chỉ cắt đúng các cạnh đó và phải tạo lại một lần.

**Unreachable edges** quy định cách xử lý các cạnh dốc hơn mức mặt côn có thể với tới. **Skip with note** để nguyên các cạnh đó và báo cáo số cạnh bị bỏ qua. **Refuse** dừng việc tạo, nêu số cạnh đó và không để lại đường chạy dao nào. Các cạnh nằm ngoài cửa sổ độ cao không được tính. Hãy đọc các ghi chú trước khi xuất mã.

**Các thông báo từ chối thường gặp:** "Deburr rides its cone over the edge - it needs a chamfer mill" (phá ba via cho mặt côn chạy trên cạnh - cần dao vát mép); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (chỗ bẻ cạnh lấn lên mặt bên của phần côn quá chiều dài rãnh thoát của dao); "deburr found no exposed edge inside the programmed window" (phá ba via không tìm thấy cạnh hở nào trong cửa sổ đã lập trình); "deburr clearance plane below the window top - the plunge would start inside the cut" (mặt phẳng an toàn của phá ba via nằm dưới đỉnh cửa sổ - việc ăn dao dọc trục sẽ bắt đầu bên trong vùng cắt).

Phá ba via nhận một điểm bắt đầu và một điểm ra dao. Chuỗi gần điểm bắt đầu nhất được cắt trước tiên, từ đầu gần nhất của nó. Chuỗi gần điểm ra dao nhất được cắt sau cùng. Điểm chọn không thể thực hiện được sẽ bị từ chối, thông báo nêu đích danh điểm đó. Điều này bao gồm trường hợp điểm bắt đầu và điểm ra dao cùng nằm trên một chuỗi trong khi vẫn còn các chuỗi khác.

## Trên mô hình có độ trung thực giảm

Mô hình STEP được nhập thô hơn mức mà trình nhập cam kết sẽ bị đánh dấu là có độ trung thực giảm. 3D Pocket và 3D Finish vẫn được kiểm tra theo mô hình đó, với dung sai được siết chặt tương ứng với mức thô hơn: nghiêm ngặt hơn, không bao giờ lỏng hơn. Khi phần vượt quá dùng hết toàn bộ một dung sai (đối với 3D Finish là Cusp height của chính nó), bộ hậu xử lý từ chối nguyên công: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (mô hình được nhập quá thô để kiểm tra; hãy nhập lại với ngân sách mặt tam giác STEP lớn hơn). Các phép kiểm tra của phá ba via chưa đọc được phần vượt quá này, nên nguyên công bị từ chối trên mọi mô hình có độ trung thực giảm: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (loại nguyên công này không thể được kiểm tra theo mô hình đó; hãy nhập lại với ngân sách mặt tam giác STEP lớn hơn).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

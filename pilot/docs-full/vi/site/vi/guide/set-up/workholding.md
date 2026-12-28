+++
title = "Cơ cấu gá kẹp và đồ gá"
description = "Ê tô, tấm, phụ kiện, mâm cặp và đồ gá được nhập, cùng cách các bước kiểm tra xử lý chúng."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Đồ gá là phần thép mà máy không được va vào. CamCraft đưa nó vào các bước kiểm tra va chạm: cổng kiểm tra của bộ hậu xử lý đọc trực tiếp trạng thái hiện tại của đồ gá, nên dao hoặc đầu kẹp dao sẽ đâm vào hàm ê tô hay kẹp đều bị từ chối, kèm thông báo nêu tên, trước khi bất cứ thứ gì được xuất ra. Mô hình hóa cơ cấu gá kẹp là cách để việc kiểm tra kết quả cắt so với mô hình trở nên đáng tin cậy. Đồ gá không bao giờ được gia công; nguyên công có nguồn là đồ gá sẽ bị từ chối.

Mọi mục bên dưới đều được thêm tại nút {{ <icon name="tree-fixture" /> }} **Fixtures** của gá đặt trong khung Browser (mỗi gá đặt có nút riêng), và mỗi lần đặt hoặc chỉnh sửa là một bước hoàn tác. Mỗi thao tác cũng có một công cụ MCP, được nêu tên trong từng loại.

## Ê tô dựng sẵn

**Add built-in vise…** mở một hộp thoại có danh sách kích cỡ (chiều rộng hàm) và danh sách **5-axis self-centering**. Ê tô tiêu chuẩn có một hàm tĩnh và một hàm di động; ê tô tự định tâm đóng cả hai hàm về tâm của nó, nên phôi nằm ở giữa. **Place** đặt ê tô lên máy, được lắp ghép theo phôi của gá đặt: hộp thoại cho biết ê tô sẽ nằm ở đâu và các hàm mở bao xa trước khi bạn đặt, hoặc báo rằng gá đặt chưa có phôi (khi đó hộp thoại đưa ra **Open the Stock page**). Khi **Fit to the stock** được đánh dấu, **Turn about Z (yaw)** chấp nhận các góc quay theo bội số một phần tư vòng (`0`, `90`, `180` hoặc `270` độ) để các hàm kẹp theo phương Y hoặc X; nếu phôi quá rộng ở góc quay hiện tại mà quay 90 độ thì lắp ghép vừa, thông báo từ chối sẽ nêu góc quay đó.

Trên hàng của ê tô, **Jaw opening** cùng với **Set opening** dùng để chỉnh độ mở, còn **Open to stock** đóng hàm di động vào phôi. MCP: `add_builtin_vise` (kèm `turn_deg` tùy chọn khi `fit_to_stock` là true), `set_vise`.

## Phụ kiện

**Add accessory…** thêm căn đệm song song, khối 1-2-3, khối bậc, kẹp thanh hoặc hàm mềm, mỗi loại được tạo từ một vài kích thước mà bạn có thể chỉnh sửa sau. MCP: `add_accessory`, `set_accessory`.

Hàm mềm có thể bắt đầu từ một trong chín mẫu đặt sẵn tiêu chuẩn: hàm 4 in cỡ 4 x 2 x 1 và 4 x 1.5 x 1, hàm 5 in cỡ 5.2 x 2 x 1, hàm 6 in cỡ 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 và 6 x 2.5 x 1, và hàm 8 in cỡ 8 x 3 x 1 và 8 x 3 x 1.5 (dài x cao x dày, tính bằng inch). Danh sách này chỉ để tiện dùng, không phải danh mục của nhà cung cấp. Hàm mềm cũng ghi lại khoảng cách tâm bu lông, loại vít (văn bản thuần dài tối đa 40 ký tự) và vật liệu của nó, `aluminum` hoặc `steel`. Khoảng cách tâm bu lông phải là số dương và nhỏ hơn chiều rộng hàm. Hiện chưa có chức năng nào đọc vật liệu này. MCP `add_accessory` nhận `preset`; `add_accessory` và `set_accessory` nhận `bolt_centres`, `screw` và `material`. Các dự án cũ vẫn được mở mà không bị thay đổi.

![Ê tô dựng sẵn sáu inch kẹp phôi trên căn đệm song song, với các đường chạy dao phay mặt đầu và biên dạng tránh được các hàm](../../../images/guide/workholding-vise-toolpath.png)

Cũng hộp thoại đó thêm mâm cặp máy tiện: mâm cặp 3 chấu kẹp, mâm cặp 4 chấu kẹp hoặc mâm cặp ống kẹp. Khi **Fit to the stock** được đánh dấu, mâm cặp đóng vào phôi tròn của gá đặt, với bề mặt của nó nằm tại mặt dưới của phôi; ô này được đánh dấu sẵn khi mở nếu phôi là phôi tròn. Mâm cặp có chấu kẹp còn có thêm hai lựa chọn:

- **Grip**: **Outside** (các chấu kẹp đóng vào phôi gia công) hoặc **Inside (in a bore)** (các chấu kẹp mở ra trong lỗ tiện của phôi gia công; đường kính kẹp là đường kính lỗ đó và các chấu kẹp đi vào phía trong kể từ lỗ). Kiểu kẹp trong được đặt theo vị trí, vì phôi không cho biết lỗ của nó.
- **Step height** và **Step depth**: chấu kẹp bậc. Phôi gia công tựa trên bậc, nên khi mâm cặp được đặt khớp theo phôi, mặt đầu của mâm cặp nằm thấp hơn phôi một khoảng bằng chiều cao bậc. Để cả hai bằng 0 nếu dùng chấu kẹp phẳng.

## Tấm đồ gá và ê tô mô-đun

**Add fixture plate…** thêm một tấm lưới lỗ (tấm gá): kích cỡ, khoảng cách giữa các lỗ, độ lệch của lỗ đầu tiên và ren. Các vị trí trên lưới được đặt tên như ô trong bảng tính. Hàng của tấm có **Add mod vise pair…**: một khối hàm tĩnh và một khối hàm điều chỉnh được, bắt bu lông vào các lỗ lưới đã chọn, với **Place pair**. **Edit jaw block…** có **Set figures** và **Re-fit to stock**. Tấm được nhập có thể được dò tìm lưới lỗ. Các tấm dựng sẵn được vẽ dạng khối đặc (các lỗ được lấp đầy), là phía an toàn cho các bước kiểm tra. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Đồ gá được nhập và thư viện

**Import fixture…** đọc một tệp lưới hoặc tệp STEP làm đồ gá. Các bước dành cho mô hình của nhà cung cấp (kiểm tra đơn vị, hướng, vị trí đặt) có trong [trang đồ gá của nhà cung cấp](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** lưu giữ một đồ gá (chương trình sẽ hỏi trước khi thay thế mục trùng tên) và **Insert from library…** đặt một đồ gá đã lưu vào gá đặt hoặc tài liệu khác. MCP: `add_fixture`.

Các cửa sổ thư viện hiển thị tệp thư viện ở phía trên và giữ các nút ở phần chân cố định. **Save fixture to library** có một ô đánh dấu cho mỗi đồ gá của gá đặt, một lựa chọn **Placed by** (**Model origin** hoặc **Bottom centre**) và một **Note** không bắt buộc. **Insert from library** liệt kê các đồ gá đã lưu cùng số mặt tam giác và ghi chú của chúng, đồng thời nhận chuẩn (X, Y, Z và ba góc xoay) nơi đồ gá được đặt vào trong gá đặt. Các câu hỏi **Replace in the library** và **Delete from the library** mở ra đè lên cửa sổ: thao tác xóa sẽ sửa tệp thư viện và không thể hoàn tác. Phím Enter không trả lời câu hỏi nào trong hai câu; hãy nhấp **Replace** hoặc **Delete**, còn Cancel hoặc Escape giữ nguyên cửa sổ và chỉ bỏ câu hỏi.

Đặt vị trí cho đồ gá bằng **Place…** trên dòng của nó (X, Y, Z và góc xoay yaw) hoặc bằng **Locate part…**, lệnh này ràng buộc một bề mặt hoặc đỉnh của chi tiết với một bề mặt hoặc đỉnh của đồ gá (từ một đến ba ràng buộc, chẳng hạn một mặt đáy, một hàm và một cữ chặn). Nếu một vị trí đặt làm cho chi tiết hoặc phôi nằm bên trong đồ gá, sẽ có cảnh báo nêu tên cả hai và một điểm gần chỗ chồng lấn. Đó là cảnh báo, không phải từ chối, vì ê tô thường được vẽ ở trạng thái đã đóng lên một chi tiết kích thước danh nghĩa.

## Gá kẹp khi tiện

Mâm cặp là một phụ kiện tích hợp sẵn (ở trên) hoặc một đồ gá được nhập hay lấy từ thư viện. Với mâm cặp, là thứ quay cùng chi tiết, hãy để **Fixed (does not turn with the part)** không được chọn. Hãy chọn ô này cho ụ động hoặc bàn máy, là những thứ đứng yên trong khi trục quay quay chi tiết, và được kiểm tra trong hệ tọa độ máy.

Gá đặt trên máy tiện hoặc máy tiện phay (đầu dao động lực) còn có **Workholding max rpm** trên trang Setups (**Apply rpm** / **Clear rpm**), là số vòng quay tối đa định mức của mâm cặp hoặc ống kẹp. Giới hạn này được áp dụng như sau:

- Tốc độ cắt không đổi (G96) bị giới hạn ở mức thấp nhất trong các giá trị tối đa của máy, của dao và của gá kẹp.
- Một nguyên công chạy số vòng quay không đổi (G97) vượt giới hạn này sẽ bị từ chối khi chạy bộ hậu xử lý, không bao giờ bị âm thầm hạ xuống mức trần: đường cắt đã được lập với số vòng quay đó, nên việc sửa là của bạn.
- Việc quay phôi trên trục quay C (đầu dao động lực) được đánh giá bằng tốc độ quay trục C của máy so với giới hạn này.

MCP: `set_workholding_max_rpm`.

Thân đầu kẹp dao tiện cũng được kiểm tra với phần gá kẹp của gá đặt: các chấu kẹp của mâm cặp, quay cùng chi tiết, và phần thép đứng yên, chẳng hạn ụ động hoặc giá đỡ (luy-nét). Khi trục quay thứ 4 quay phôi quanh X để xoay đến góc cố định, bộ hậu xử lý kiểm tra rằng phôi đang quay không chạm vào bề mặt mà trục quay được bắt bu lông lên và các đồ gá cố định dọc theo nó. Nếu có va chạm, bộ hậu xử lý từ chối xuất mã và nêu tên đối tượng va chạm, còn phần thép đứng yên mà phép kiểm tra vùng quay không đọc được thì được nêu tên là chưa được đánh giá.

## Máy router và plasma

CamCraft không có mô hình bàn hút chân không hay bàn thanh đỡ. Với tấm phẳng trên máy router, [Sheet job](@/guide/check-and-post/machines.md) khai báo tấm, vị trí gốc tọa độ Z (mặt trên của tấm hay tấm lót hy sinh), độ sâu cho phép khi cắt xuyên ăn vào tấm lót hy sinh và khoảng hở so với kẹp. Đồ gá là phần thép cần tránh, vì vậy vít hoặc kẹp có thể được mô hình hóa thành đồ gá nhập vào hoặc đồ gá phụ kiện, và không có gì giữ tấm thay cho bạn.

## Khi phôi thay đổi

Đồ gá được khớp với phôi một lần. Nó không di chuyển khi sau đó bạn thay đổi kích thước hoặc vị trí của phôi. Nếu khi đó ê tô, căn đệm song song, một tấm, một khối hoặc mâm cặp đứng cách phôi hoặc lấn vào phôi, thẻ Issues cho biết cái nào và bao nhiêu, và việc hậu xử lý bị chặn. Nhấn **Seat on the stock**, hoặc **Part hangs here** nếu không có gì đỡ chi tiết và các hàm kẹp giữ nó. Khi phôi đã dời hẳn ra khỏi ê tô duy nhất hoặc khỏi khối duy nhất, hàng đó cho biết khoảng cách: hãy khớp lại đồ gá với phôi, hoặc dời nó đến đó. Mâm cặp không thể đóng vào phôi mới, chẳng hạn trên một khối chữ nhật, cũng chặn việc hậu xử lý: hãy dùng mâm cặp hoặc phôi vừa nhau, hoặc thể hiện các chấu kẹp thực bằng một đồ gá được nhập. Mặt tựa của đồ gá được nhập hoặc được vẽ không được kiểm tra ở đây: hãy tự kiểm tra.

## Đồ gá đứng chồng lên nhau

Trên máy, một khối hoặc ê tô đứng trên vật nằm bên dưới nó. Khi mô hình cho thấy có khe hở giữa một đồ gá nằm dưới chi tiết và đồ gá bên dưới nó, thì trên máy đồ gá phía dưới nằm cao hơn so với trong mô hình, và một đường cắt có thể chạm vào nó. Khi đó việc hậu xử lý bị chặn: "is modelled 2.000 mm over fixture ... and stands on nothing" (được dựng cao hơn đồ gá kia và không đứng trên gì cả). **Issues** hiển thị cùng dòng đó. Hãy sửa các chiều cao bằng **Place…**. Nếu khe hở đó cũng có trên máy, nhấn **Gap is right**. Câu trả lời đó chỉ dành cho khoảng cách này: khe hở khác sẽ được hỏi lại. Khi một lưới có quá nhiều mặt để đọc, thông báo nêu tên từng đồ gá không được đánh giá: hãy so các chiều cao đó với máy trước khi xác nhận. Đồ gá thấp nhất đứng trên bàn máy và không cần câu trả lời. Chốt, bu lông hoặc đai ốc chỉ treo trong tấm thì không đỡ gì cả: khi đó thông báo nói rằng đồ gá "rests only on" (chỉ tựa trên) nó, "which is not shown to stand" (vật mà không được cho thấy là đang đứng trên gì). Chỉ tiếp xúc phẳng, nằm ngang mới được tính. Thanh tròn, khối V hoặc miếng chêm "touches ... on a line or a slope only" (chỉ chạm trên một đường hoặc một mặt dốc) hoặc hiển thị một khoảng cách, kể cả khi chiều cao của nó đúng: hãy so với máy và nhấn **Gap is right**. Cơ cấu kẹp có khoảng không bên dưới không được đánh giá. MCP: `confirm_fixture_gap`.

## Gá đặt thứ hai

**New setup** có chọn **Carry stock and WCS over** sẽ sao chép phôi và gốc tọa độ phôi; hãy đặt lại bản sao để mô tả lần kẹp lại. Gá đặt có nguồn phôi là phần mà gá đặt trước để lại sẽ kiểm tra các đồ gá của nó theo thân khối được chuyển sang đó. Hàm ê tô hoặc kẹp nằm bên trong vật liệu mà gá đặt trước để lại sẽ bị từ chối: đồ gá của gá đặt "stands inside the stock carried from" (nằm bên trong phôi được chuyển từ) gá đặt trước, vì vậy hãy di chuyển đồ gá hoặc kiểm tra lại cách giữ phôi.

**Fit to the stock**, **Open to stock** và các phép lắp ghép căn đệm song song, mâm cặp và ê tô mô-đun cũng dùng thân khối được chuyển sang đó. Khi gá đặt đầu tiên đã phay mặt đầu phía trên và gá đặt thứ hai lật chi tiết lại, ê tô nằm dưới phía đã phay và các hàm đóng vào phần nằm giữa chúng. Nếu một nguyên công của gá đặt trước đã lỗi thời, phép lắp ghép bị từ chối và thông báo nêu tên nguyên công đó: hãy tạo lại nguyên công đó trước, hoặc đặt ê tô theo vị trí.

Ê tô tích hợp sẵn trong một gá đặt như vậy phải đứng đúng với phôi đó. Chi tiết phải nằm trên đáy ê tô, hoặc trên các căn đệm song song đặt trên đáy, và cả hai hàm phải chạm vào chi tiết. Nếu không, thẻ Issues cho biết điều gì sai và sai bao nhiêu, phép kiểm tra Fixture không đạt, và việc xuất mã bằng bộ hậu xử lý bị giữ lại. Có hai cách trả lời:

- **Seat on the stock** di chuyển ê tô cùng các căn đệm song song của nó đến đúng vị trí theo phôi và đóng các hàm, trong một bước hoàn tác. Không có gì di chuyển trước khi bạn nhấn nút này.
- **Part hangs here** cho biết rằng không có gì đỡ chi tiết và các hàm giữ nó ở độ cao này, ví dụ vì bạn đã lấy các căn đệm song song ra. Câu trả lời này chỉ áp dụng cho độ cao. Khi phôi, hàm, căn đệm song song hoặc ê tô thay đổi, CamCraft sẽ hỏi lại.

Chi tiết nằm trên tấm, khối hoặc căn đệm song song mà không có ê tô thì phải chạm vào một trong số đó. Kẹp hoặc cữ chặn trên tấm không làm thay đổi điều đó. Đáy hốc định vị của hàm mềm cũng được tính. CamCraft chưa kiểm tra các đồ gá đứng trên cái gì: khi ê tô hoặc khối đứng phía trên một tấm mà có khe hở, bộ hậu xử lý yêu cầu bạn kiểm tra các độ cao đó.

Khi gá đặt trước đã cắt rời chi tiết khỏi khung phôi của nó, chỉ mảnh chứa chi tiết được giữ. Khung đó vẫn còn trong phôi của gá đặt: hãy cho gá đặt một phôi riêng để có thể kẹp ở chỗ khung từng nằm. Mặt tựa của ê tô nhập vào không được kiểm tra, và bộ hậu xử lý thông báo điều đó. Hãy so sánh mô hình với máy và nhấn **I checked the seat**: dòng thông báo sẽ mất cho đến khi phôi, một chi tiết hoặc một đồ gá thay đổi. Thanh tròn đặt nằm và đã được cắt trong gá đặt trước cũng có câu trả lời tương tự, vì các mặt bên tròn của nó chỉ được biết với độ chính xác khoảng nửa milimét. Phần lệch xa hơn mức đó sẽ bị giữ lại, kèm theo khoảng cách lệch. MCP: `seat_fixture`.

Hàm mềm cho nguyên công 2 là một phụ kiện trong gá đặt thứ hai. Xem [Gá đặt](@/guide/set-up/setups.md).

## Các trường hợp từ chối thường gặp

| Bạn đã làm | Bạn thấy | Cách khắc phục |
|---|---|---|
| Dao hoặc đầu kẹp dao chạm tới đồ gá | dòng báo lỗi `<operation>: <hit>` của cổng kiểm tra, nêu tên chuyển động và phần thép bị va | di chuyển đồ gá, hoặc thay đổi đường chạy dao hay dao |
| Không thể đánh giá một đồ gá (lưới hở) | đồ gá được đánh giá theo hộp bao của nó, cách này nghiêng về phía báo va chạm | sửa lưới, hoặc chấp nhận hộp bao |
| Đã đặt đồ gá vào bên trong chi tiết hoặc phôi | cảnh báo: chi tiết "would sit inside the fixture" (sẽ nằm bên trong đồ gá), hoặc phôi "would sink into the fixture" (sẽ lún vào đồ gá) | đặt lại hoặc ràng buộc lại |
| Đã hậu xử lý trong khi một đồ gá được vẽ lấn vào chi tiết hoặc vào phôi chưa cắt | đồ gá "is drawn inside" (được vẽ bên trong) chi tiết hoặc phôi, kèm một điểm | đặt đồ gá đúng nơi nó đứng trên máy, hoặc sửa kích thước của nó, mô hình hoặc phôi |
| Đồ gá của một gá đặt sau được vẽ trong vùng phôi mà một gá đặt trước có thể đã cắt | "not checked for steel inside the work" (không được kiểm tra xem có thép nằm bên trong phôi gia công hay không), kèm đồ gá và phôi | bảo đảm rằng đồ gá đứng ở nơi phôi đã được cắt bỏ |
| Chấu kẹp của mâm cặp nằm bên trong phôi của gá đặt được chuyển sang | đồ gá "stands inside the stock carried from" (nằm bên trong phôi được chuyển từ) gá đặt trước | di chuyển đồ gá |
| Một đồ gá được dựng phía trên một khe hở | đồ gá "is modelled N mm over fixture ... and stands on nothing" (được dựng cao hơn đồ gá kia và không đứng trên gì cả) | sửa các chiều cao, hoặc nhấn **Gap is right** trong Issues |
| Ê tô được lắp trước khi gá đặt trước phay mặt đầu phía tựa của nó | "the stock that 'NAME' leaves starts N mm over its floor" (phôi mà gá đặt đó để lại bắt đầu ở phía trên đáy của ê tô) | **Seat on the stock** trên dòng của nó trong Issues |
| Đã thay đổi phôi sau khi bạn khớp ê tô | "the stock starts N mm over the parallels" (phôi bắt đầu ở phía trên căn đệm song song), hoặc "a jaw stands N mm off the stock" (một hàm kẹp đứng cách phôi) | **Seat on the stock** trên dòng của nó trong Issues |
| Lắp ghép trong một gá đặt có các nguyên công trước đó đã lỗi thời | phôi mà gá đặt trước để lại "is not known" (chưa biết) | tạo lại nguyên công đó, rồi lắp ghép lại |
| G97 vượt mức định mức của mâm cặp | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (quay phôi vượt số vòng quay tối đa của gá kẹp trong gá đặt) | giảm số vòng quay của dao, hoặc khai báo đúng định mức thực của mâm cặp |
| Quay trên trục C vượt định mức, hoặc chưa khai báo tốc độ quay trục C | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (quay phôi trên trục quay C vượt mức tối đa của gá kẹp trong gá đặt), hoặc "the machine states no C rate" (máy không khai báo tốc độ quay trục C) | khai báo định mức thực của mâm cặp hoặc tốc độ quay trục C của máy |
| Đã sửa độ mở của một đồ gá nhập vào | "is not a built-in vise (an imported fixture has a fixed shape)" (không phải ê tô tích hợp sẵn; đồ gá nhập vào có hình dạng cố định) | dựng mô hình đúng với độ mở bạn sẽ dùng, hoặc dùng ê tô tích hợp sẵn |
| Giới hạn dưới 1 rpm hoặc vượt mức trần | "a workholding maximum must be at least 1 rpm" (mức tối đa của gá kẹp phải ít nhất là một vòng/phút) | nhập một giá trị định mức thực |

## Không đưa vào

Việc gia công hàm mềm và mũi tâm ụ động không có mô hình riêng trong CamCraft. Chiều dài nhô dao ngắn hơn chiều sâu của ê tô chỉ lộ ra dưới dạng đầu kẹp dao hoặc dao va vào hàm ê tô, chứ không có thông báo riêng.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

+++
title = "Khắc phục sự cố"
description = "Tìm thông báo bạn thấy, tìm hiểu ý nghĩa của nó và cách khắc phục."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Trang này được sắp xếp theo những gì bạn nhìn thấy. Tìm thông báo (hoặc phần đầu của nó; các phần trong dấu ngoặc nhọn được điền bằng nguyên công, dao hoặc con số của bạn), đọc ý nghĩa của nó, rồi làm theo cách khắc phục. Về các quy tắc đằng sau những lần từ chối, xem [Cách đọc một thông báo từ chối](@/guide/reference/refusals.md).

## Ứng dụng không mở được cửa sổ

### `no GPU adapter could render to this window`

**Ý nghĩa.** CamCraft vẽ bằng card đồ họa, và không có adapter nào mà nó đã thử có thể hiển thị lên cửa sổ. Phần tiếp theo của thông báo liệt kê những gì đã được thử và những gì đã bị bỏ qua.

**Nguyên nhân.** Trình điều khiển đồ họa cũ hoặc bị thiếu; máy tính từ xa hoặc máy ảo không có GPU; trình điều khiển chỉ hoạt động với một backend đồ họa.

**Cách khắc phục.**
1. Cập nhật trình điều khiển đồ họa và khởi động lại ứng dụng.
2. Chọn một backend: khởi động CamCraft với `--gpu-backend dx12`, `metal`, `vulkan` hoặc `gl`, hoặc đặt biến môi trường `CAMCRAFT_GPU_BACKEND` thành một trong các giá trị đó. Cờ được ưu tiên hơn biến.
3. Nếu card được chọn không đúng, hãy chỉ định card bạn muốn bằng `--gpu <part of its name>` (hoặc `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Ý nghĩa.** Backend bạn yêu cầu không thuộc bốn backend này. CamCraft từ chối và nêu rõ tên đó, chứ không âm thầm chọn một backend khác.

**Cách khắc phục.** Sửa lại chính tả trong `--gpu-backend` hoặc `CAMCRAFT_GPU_BACKEND`. Cờ không có giá trị (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) cũng bị từ chối theo cách tương tự: hãy cung cấp giá trị cho nó.

## Môi trường desktop bị treo hoặc khởi động lại khi mở CamCraft (Linux, hai GPU)

**Ý nghĩa.** Bạn có nhiều hơn một card đồ họa, và CamCraft đã vẽ cửa sổ của nó trên một card rời không cắm màn hình nào, trong khi các màn hình của bạn nằm trên card còn lại (thường là card tích hợp trong bộ xử lý). Một số môi trường desktop Wayland không lấy được hình ảnh từ card không điều khiển màn hình nào. Hiện tượng này đã gặp với KDE Plasma 6.8 và card Intel Arc trên một máy tính để bàn: môi trường desktop ghi `Vulkan device lost` vào log và có thể bị sập, làm đóng mọi cửa sổ đang mở. Các chương trình khác trên cùng card đó cũng bị như vậy, ví dụ `vkcube`, nên nguyên nhân là do môi trường desktop và trình điều khiển đồ họa, không phải do CamCraft.

Log (`camcraft.log`) cho biết card nào đã được sử dụng. Khi có card thứ hai, log còn chứa một dòng bắt đầu bằng `gpu: drawing on the discrete`.

**Cách khắc phục.** Chọn card mà các màn hình của bạn được cắm vào:
1. Khởi động CamCraft với `--gpu <part of its name>`, ví dụ `--gpu "UHD Graphics 630"`, hoặc đặt `CAMCRAFT_GPU` thành cùng đoạn văn bản đó. Tên các card nằm trong các dòng `gpu: seen` của log.
2. Hoặc chạy ứng dụng qua X11 thay vì Wayland, cách này vẫn giữ card rời: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## Tính toán trên GPU chuyển sang dùng CPU

Log có thể báo `uncaptured GPU error` hoặc `GPU compute device lost`. Khi đó, thiết bị tính toán dùng chung sẽ bị vô hiệu hóa trong suốt phần còn lại của tiến trình. CamCraft giữ lại nguyên nhân lỗi đầu tiên, ghi nó vào log một lần, và dùng nhánh xử lý trên CPU cho các phép tính cắt phôi về sau. Nó không liên tục tạo lại thiết bị tính toán đã bị lỗi.

Để khởi động với tính toán GPU bị tắt, hãy đặt `CAMCRAFT_GPU_COMPUTE=off` trước khi khởi động CamCraft. Thao tác này không chọn adapter dùng để vẽ cửa sổ. Việc chuyển phần tính toán sang CPU không giúp khôi phục được mọi lỗi của trình điều khiển đồ họa: nếu cửa sổ không hiển thị được, hãy làm theo các bước khắc phục sự cố cửa sổ ở trên. Việc chuyển sang CPU không bỏ qua bước kiểm chứng và cũng không xác lập rằng máy an toàn.

## Xuất chương trình

Tất cả các thông báo này hiện trong cửa sổ **Post refused**; không có gì được ghi vào tệp.

### `no operations to post`

**Ý nghĩa.** Tài liệu không có nguyên công nào để ghi ra.

**Cách khắc phục.** Thêm một nguyên công, rồi tạo đường chạy dao cho nó và post lại.

### `no operations to post: every operation is suppressed`

**Ý nghĩa.** Có các nguyên công, nhưng tất cả đều bị tắt, nên chương trình sẽ trống.

**Cách khắc phục.** Bỏ trạng thái vô hiệu (un-suppress) cho các nguyên công cần có trong chương trình.

### `<operation>: no toolpath yet - generate it first`

**Ý nghĩa.** Đường chạy dao của nguyên công chưa bao giờ được tạo, nên không có gì để post.

**Cách khắc phục.** Chọn nguyên công và nhấp **Generate**, rồi post lại.

### `<operation>: inputs moved since generation - regenerate before posting`

**Ý nghĩa.** Đường chạy dao của nguyên công đã lỗi thời. Mô hình, phôi, dao, gốc tọa độ phôi hoặc các thiết lập riêng của nguyên công đã thay đổi sau khi nó được tạo. Trang nguyên công hiển thị cùng trạng thái này là `Stale`, kèm lý do.

**Cách khắc phục.** Chọn nguyên công và nhấp **Generate**. Để tìm mọi nguyên công đã lỗi thời, hãy tìm `Stale` trên các trang nguyên công. Một dao trùng tên được nạp từ tệp thư viện dao cũng làm cho các nguyên công dùng nó trở thành lỗi thời: hãy tạo lại chúng.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Ý nghĩa.** Dao dùng để tạo nguyên công đã bị xóa, không còn là dao, hoặc không thể cắt loại nguyên công này (thông báo nêu rõ nguyên công cần gì). Tạo lại cũng không giải quyết được, nên việc post bị chặn, kèm thông báo nêu rõ tên.

**Cách khắc phục.** Mở nguyên công, chọn một dao phù hợp trên thẻ Geometry của nó (hoặc thêm lại dao đó), rồi nhấp **Generate** lần nữa.

### `<operation>: tool <n> is not in the library`

**Ý nghĩa.** Số hiệu dao của nguyên công không có trong thư viện dao của tài liệu.

**Cách khắc phục.** Thêm dao đó, hoặc chọn dao khác cho nguyên công, rồi tạo lại.

### `post blocked - <operation>: <n> warning(s): ...`

**Ý nghĩa.** Các phép kiểm tra của chính nguyên công đã phát hiện điều không an toàn trong đường chạy dao của nó. Các chuyển động bị gắn cờ được đánh dấu trong khung nhìn. Các mục bên dưới giải thích những cảnh báo thường gặp.

**Cách khắc phục.** Đọc các cảnh báo, sửa thiết lập hoặc hình học mà từng cảnh báo nêu tên, rồi tạo lại.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Ý nghĩa.** Mô phỏng toàn bộ chương trình phát hiện vật liệu bị cắt mất khỏi chi tiết, tại một số ô lưới, kèm chiều sâu lớn nhất và vị trí.

**Nguyên nhân.** Lượng dư quá nhỏ hoặc âm; dao quá lớn so với một góc; phôi hoặc mô hình được đặt sai vị trí so với nhau; đường chạy dao của một nguyên công trước đó cắt vào bề mặt tinh.

**Cách khắc phục.**
1. Chạy **Simulate** và **Deviate** để xem vị trí.
2. Sửa nguyên công cắt tại đó (kiểm tra lượng dư, dao và các chiều sâu của nó) rồi tạo lại.
3. Post lại.

### `stock sim did not judge this program: ...`

**Ý nghĩa.** Mô phỏng phôi không kiểm tra được chương trình, nên CamCraft không thể kết luận rằng chương trình an toàn. Khi cũng không có phép kiểm tra nào khác bao quát các nguyên công, việc post bị từ chối chứ không được cho qua khi chưa được đánh giá.

**Cách khắc phục.** Đọc lý do sau dấu hai chấm. Các lý do thường gặp là thiếu phôi (xem mục `no stock yet` bên dưới) hoặc một nguyên công chưa có kết quả mới: hãy thiết lập phôi, tạo lại các nguyên công được nêu tên và post lại.

### `<operation> carries no generator-time verify verdict`

**Ý nghĩa.** Đường chạy dao của nguyên công được tạo mà không có bước kiểm tra an toàn vốn chạy khi tạo, nên chưa có gì đánh giá nó.

**Cách khắc phục.** Tạo lại nguyên công.

## Các nguyên công bị lỗi thời sau khi cập nhật

Bản dựng mới có thể sửa một lỗi trong bộ tạo đường chạy dao. Khi bản sửa đó làm thay đổi đường chạy dao, mỗi đường chạy dao lưu đệm mà dự án đã lưu trước bản sửa sẽ báo lỗi thời một lần. Hãy tạo lại các nguyên công đó trước khi hậu xử lý. Nhờ vậy, một chuyển động sai cũ không bao giờ có thể được xuất ra mà không có thông báo.

## Cảnh báo kiểm tra (va chạm)

Các cảnh báo này hiển thị trên trang nguyên công và trong khung nhìn, đồng thời chặn việc hậu xử lý.

### `shank/holder at move <n> collides with the uncut stock` (hoặc `... the part or an island`)

**Ý nghĩa.** Chuôi dao hoặc đầu kẹp dao lấn vào vật liệu ở chuyển động đó: dao quá ngắn so với chiều sâu, hoặc đầu kẹp dao quá rộng so với khoảng trống.

**Cách khắc phục.** Dùng dao dài hơn hoặc tăng chiều dài nhô dao (**Tools**, đầu kẹp và chiều dài của dao), dùng đầu kẹp dao mảnh hơn, hoặc giảm bước xuống dao, rồi tạo lại.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Ý nghĩa.** Đầu kẹp dao đến gần chi tiết hoặc vật liệu còn lại hơn mức khoảng hở quy định cho nó.

**Cách khắc phục.** Giống như trên: tăng chiều dài nhô dao hoặc dùng đầu kẹp dao nhỏ hơn.

Mô phỏng NC của một chương trình bên ngoài (chương trình không do CamCraft tạo ra) cũng đọc dao đúng như khi nó được lắp: chiều dài nhô dao, cổ dao đã vẽ và thân đầu kẹp dao, được đánh giá so với chi tiết, chứ không phải một hình trụ trơn. Vì vậy, khi vành đầu kẹp dao va vào chi tiết trong một chương trình như thế, nó được báo là một phát hiện về thân trong kết quả mô phỏng, chứ không được cho qua mà không có thông báo.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Ý nghĩa.** Một chuyển động nhanh sẽ đi xuyên qua phôi thay vì đi phía trên phôi. Chuyển động đó nằm dưới mặt phẳng an toàn, hoặc nằm tại mặt phẳng an toàn trong khi chính mặt phẳng đó nằm bên trong phôi. Trong trường hợp thứ hai, nguyên công còn kèm ghi chú `Clearance in stock: ...` cùng các chiều cao.

**Cách khắc phục.** Nâng chiều cao an toàn trên thẻ Heights của nguyên công lên bằng đỉnh phôi hoặc cao hơn, rồi tạo lại. Việc khỏa mặt phôi xuống thấp ở một nguyên công trước đó không khắc phục được mặt phẳng an toàn nằm bên trong phôi: chuyển động đầu tiên của nguyên công vẫn phải đi phía trên, không chạm vào phôi theo hình dạng ban đầu của phôi (xem mục về lần chạy dao nhanh đầu tiên bên dưới).

Mô phỏng NC của một chương trình đã hậu xử lý hoặc chương trình bên ngoài sẽ cắt phôi theo thứ tự của chương trình và đánh giá từng lần chạy dao nhanh so với phôi mà các chuyển động trước đó để lại, nên một lần chạy dao nhanh vào phần phôi chưa được cắt cũng được phát hiện tại đó. Một lần chạy dao nhanh mà phép kiểm tra không thể xét tới trong ngân sách tính toán của nó sẽ hiện "rapid move <n> was not judged (station budget spent)" (chuyển động nhanh chưa được đánh giá vì đã dùng hết ngân sách trạm). Đó không phải là đạt.

### `tool meets the part on rapid move <n>`

**Ý nghĩa.** Dao, chuôi dao hoặc đầu kẹp dao chạm vào chi tiết thành phẩm trong một chuyển động nhanh. Chuyển động đó có thể là nâng lên hoặc hạ xuống, không chỉ là di chuyển ngang. Đây không phải thông báo về phôi ở trên: mặt phẳng an toàn có thể vẫn đúng. Phần chẩn đoán hiển thị các lần chạy dao nhanh chạm chi tiết trong một nhóm riêng, tách khỏi các lần chạy dao nhanh chạm phôi, mỗi lần kèm số chuyển động. MCP `verify` báo loại `rapid_in_part`. Phát hiện này chặn việc hậu xử lý.

**Cách khắc phục.** Chọn chuyển động được nêu tên trong khung nhìn. Dời đường vào dao hoặc đoạn nối ra xa chi tiết, nâng chiều cao lùi dao hoặc chiều cao an toàn, hoặc dùng cụm dao ngắn hơn hay mảnh hơn. Sau đó tạo lại.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Ý nghĩa.** Sau khi thay dao, máy không biết dao đang đứng ở đâu phía trên bàn máy. Trước tiên nó đi lên hoặc xuống đến chiều cao an toàn, rồi di chuyển ngang ở chiều cao đó đến điểm bắt đầu của nguyên công. Chuyển động đó có thể đi qua phía trên bất kỳ phần nào của phôi hoặc bất kỳ đồ gá nào. (Thay vào đó, bộ hậu xử lý Haas đi lên chiều cao an toàn của máy khi tệp mô tả máy có khai báo, và đi xuống tại điểm bắt đầu của nguyên công. Phép kiểm tra vẫn như vậy.) Ở đây, chiều cao an toàn `Z<h>` thấp hơn đỉnh của phôi hoặc của một đồ gá (`Z<t>`), nên chuyển động có thể đâm vào đó. Phép kiểm tra xét toàn bộ phôi như lúc ban đầu và mọi đồ gá trong lần gá đặt, dù chúng nằm ở đâu, vì không biết dao đi đến từ vị trí nào. Với nguyên công nghiêng (gia công 3+2), các chiều cao được đo dọc theo dao đang nghiêng, từ gốc tọa độ của mặt phẳng nghiêng.

**Cách khắc phục.** Nâng chiều cao an toàn trên thẻ Heights của nguyên công lên trên `Z<t>`, rồi tạo lại. Điều này cũng áp dụng cho một nguyên công trong một hốc mà nguyên công trước đó đã cắt: chiều cao an toàn của nó vẫn phải cao hơn đỉnh phôi như lúc ban đầu và cao hơn đỉnh của từng đồ gá.

Khi hậu xử lý và khi **Verify**, phép kiểm tra này được thực hiện lại đối với các đồ gá và phôi theo hiện trạng, mà không cần tạo lại. Đồ gá mà bạn thêm hoặc nâng cao sau khi Generate sẽ bị phát hiện khi hậu xử lý, còn đồ gá mà bạn dời ra khỏi đường của chuyển động đầu tiên thì không còn giữ việc hậu xử lý lại nữa. Khi lần đọc mới đó không thể hoàn tất, hoặc không thể đánh giá bàn máy, các kết luận của lần Generate gần nhất được giữ nguyên, và dòng thông báo hậu xử lý sẽ cho biết như vậy. Trang nguyên công hiển thị kết luận của lần Generate gần nhất cho đến khi nguyên công được tạo lại.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Ý nghĩa.** Cùng phép kiểm tra như mục ở trên, đối với nguyên công nghiêng (gia công 3+2). Các chiều cao được đo dọc theo dao đang nghiêng. `<h>` là chiều cao an toàn theo thiết lập của nguyên công, còn `<t>` là góc cao nhất của phôi hoặc của một đồ gá, được đo theo cùng cách đó. Góc cao nhất nằm ở phía được nâng lên do nghiêng, nên nó có thể cao hơn đỉnh phôi khi phôi ở tư thế thẳng đứng.

**Cách khắc phục.** Nâng chiều cao an toàn trên thẻ Heights của nguyên công thêm ít nhất `<d>` mm, rồi tạo lại.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Ý nghĩa.** Dao, đầu kẹp dao hoặc một lần chạy dao nhanh va vào ê tô, kẹp hoặc đồ gá khác trong lần gá đặt. Phép kiểm tra dùng dao đúng như khi nó được lắp: chiều dài nhô dao, cổ dao đã vẽ và thân đầu kẹp dao. Mô phỏng NC của một chương trình đã hậu xử lý cũng đánh giá chính hình dạng lắp đặt đó so với các đồ gá.

**Cách khắc phục.** Di chuyển hoặc đổi kích thước đồ gá trên trang Fixtures của lần gá đặt, hoặc thay đổi nguyên công để nó tránh được đồ gá (dao dài hơn, hướng tiếp cận khác), rồi tạo lại.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Ý nghĩa.** Lần gá đặt có đồ gá kẹp phôi, và phép kiểm tra đồ gá đã chạy mà không tính đến vỏ trục chính, vì tệp mô tả máy không khai báo kích thước cho nó (hoặc không có máy nào được gắn: khi đó dòng thông báo ghi "no machine is mounted" (không có máy nào được gắn)). Dao, chuôi dao và đầu kẹp dao đã được kiểm tra. CamCraft không bao giờ tự giả định kích thước vỏ. Báo cáo kiểm tra và mô phỏng NC đều đưa ra dòng này. Đây là dòng "not judged" (chưa được đánh giá), không phải là đạt.

**Cách khắc phục.** Khai báo đường kính và chiều dài thân trục chính trên đầu máy (`body_diameter` và `body_length` trong tệp `.mch`), hoặc gắn một máy có khai báo các giá trị đó, rồi kiểm tra lại. Cho đến lúc đó, hãy kiểm tra trên máy khoảng hở giữa vỏ trục chính và đồ gá kẹp phôi.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Ý nghĩa.** Lần gá đặt có đồ gá kẹp phôi, và tệp mô tả máy chỉ khai báo mũi trục chính (`body_nose_only: true`). Phép kiểm tra đồ gá đã đánh giá dao, chuôi dao, đầu kẹp dao và mũi trục chính, nhưng không đánh giá phần đầu trục chính rộng hơn nằm phía trên mũi. Các tệp của Tormach PCNC 770 và PCNC 1100 đưa ra dòng này: Tormach công bố kích thước mũi, nhưng không công bố hình dạng đầy đủ của đầu trục chính. Đây là dòng "not judged" (chưa được đánh giá), không phải là đạt.

**Cách khắc phục.** Kiểm tra trên máy khoảng hở giữa đầu trục chính và đồ gá kẹp phôi cao. Nếu bạn biết hình dạng đầu máy của mình, hãy khai báo một thân bao trọn nó trong bản sao tệp mô tả máy của riêng bạn và xóa `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Ý nghĩa.** Bộ kiểm tra Envelope đã kiểm tra các chuyển động cắt thẳng, dao đứng thẳng của dao phay ngón đầu phẳng hoặc dao phay góc R so với khối đặc của mô hình để tìm lẹm dao (chuyển động cung tròn hoặc nghiêng không được cho qua mà bị coi là lẹm dao), nhưng nó không đo phôi còn lại đối với các loại dao đó. Nó có đo đối với nguyên công tinh 3D Finish Waterline tại chiều sâu cắt (Stepdown) đã khai báo; bạn vẫn thấy cảnh báo này ở đó khi mô hình có nhiều bề mặt hơn số mà phép kiểm tra lấy mẫu, hoặc có một bề mặt hướng xuống nằm trong phạm vi các mức. MCP `verify` báo điều này với loại `rest_unjudged`.

**Cách khắc phục.** Vì phôi còn lại chưa đo không bao giờ được coi là bằng không, cảnh báo này giữ việc hậu xử lý lại. Dùng dao phay cầu cho các nguyên công gia công tinh Envelope, hoặc kiểm tra chế độ nguyên công và loại dao trước khi hậu xử lý.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Ý nghĩa.** Nguyên công tinh 3D Finish Waterline dùng dao phay ngón đầu phẳng hoặc dao phay góc R để lại phôi mà dao không thể với tới: nếu đặt dao chạm vào mô hình tại đó, nó sẽ cắt vào một bề mặt lân cận. Nguyên nhân thường gặp là một góc trong có bán kính nhỏ hơn bán kính dao. Con số là lượng phôi còn lại lớn nhất, được đo từ các đường cắt của nguyên công này. MCP `verify` báo điều này với loại `rest_unformed`.

**Cách khắc phục.** Cảnh báo này giữ việc hậu xử lý lại, ngay cả khi một nguyên công sau đó sẽ gia công góc đó. Dùng dao có bán kính không lớn hơn bán kính của góc.

## Giới hạn của máy

### `machine <name>: <n> limit problem(s): ...`

**Ý nghĩa.** Chương trình đòi hỏi nhiều hơn khả năng mà máy được gắn khai báo là thực hiện được. Mỗi vấn đề đều được nêu tên. Hai vấn đề bạn sẽ thường thấy:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (hoặc `below`): tốc độ trục chính nằm ngoài dải của máy.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: một chuyển động đi quá đầu mút của một trục toạ độ.

**Nguyên nhân.** Chương trình thực sự nằm ngoài dải của máy, hoặc con số trong tệp mô tả máy bị sai.

**Cách khắc phục.**
1. Đối với rpm, thay đổi tốc độ trục chính của nguyên công (hoặc của dao).
2. Đối với hành trình, dời gốc tọa độ phôi hoặc dời chính chi tiết để chuyển động nằm trong hành trình, hoặc chọn máy khác.
3. Nếu con số trong tệp mô tả máy bị sai, hãy sửa nó trong trình chỉnh sửa máy theo sổ tay của máy.

## Phôi, gá đặt và đồ gá

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Ý nghĩa.** Nguyên công cần phôi để tính toán, nhưng gá đặt không có phôi.

**Cách khắc phục.** Vào Setup > Stock và khai báo phôi (xem [Gá đặt](@/guide/set-up/setups.md)), sau đó tạo lại. Hộp thoại ê tô nói cùng điều đó theo cách khác: ê tô kẹp phôi, không kẹp mô hình đã nhập.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Ý nghĩa.** Ê tô và phôi chồng lấn lên nhau, nên không thể đặt ê tô.

**Cách khắc phục.** Dời ê tô ra khỏi phôi (hoặc sửa kích thước hay vị trí của phôi trên trang Stock) rồi đặt lại ê tô.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Ý nghĩa.** Nguyên công phay hốc 2D, phay thích ứng 2D hoặc 2D Offset lấy nguồn từ phôi, chạy quanh vật liệu của chi tiết được giữ lại, không thể đặt dao cắt ở bất kỳ đâu trong dải phôi sau khi đã tính các tùy chọn kiểm soát vùng và lượng dư chừa lại. Với dải phôi và chi tiết dạng chữ nhật, thông báo có kèm `(minimum side width <w>)`; các dải cong, lõm hoặc nhiều đảo không nêu chiều rộng đó. Mọi chiều dài đều tính theo đơn vị của tài liệu.

**Cách khắc phục.** Dùng dao nhỏ hơn, tăng lề phôi trong phần gá đặt tại Setup > Stock, giảm lượng dư, hoặc thay vào đó cắt mặt ngoài của chi tiết bằng nguyên công phay biên dạng **2D Contour**.

## Công cụ

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Ý nghĩa.** Một dao tiện không có hướng mảnh cắt, nên CamCraft không thể biết góc nào được dùng để chạm dao lấy chuẩn.

**Cách khắc phục.** Mở dao trong trình chỉnh sửa dao và đặt hướng dao tiện của nó thành số từ 1 đến 9 khớp với mảnh cắt.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Ý nghĩa.** Đầu kẹp dao mà bạn đã vẽ, nhập hoặc chọn từ thư viện không được chấp nhận. Lý do được nêu ở phía sau. Với đầu kẹp dao trong thư viện, lý do có thể là `a Ø<d> mm shank does not fit - the holder takes <sizes>` hoặc `there is no holder '<name>' in the holder library`; với thân dao, là `the tool body reaches into the flutes`.

**Cách khắc phục.** Chọn đầu kẹp dao nhận được chuôi dao của dao đó, hoặc sửa biên dạng để nó bắt đầu tại cuối chuôi dao, rồi áp dụng lại. Dao vẫn giữ hình trụ đầu kẹp dao của nó cho đến khi một biên dạng được chấp nhận.

## Chương trình không được ghi

### `cannot write <path>: <reason>`

**Ý nghĩa.** Không thể lưu chương trình NC vào vị trí bạn đã chọn. Chưa có gì được bộ hậu xử lý xuất ra.

**Nguyên nhân.** Thư mục không tồn tại hoặc chỉ cho phép đọc, tệp đang được mở trong một chương trình khác, hoặc ổ đĩa đã đầy.

**Cách khắc phục.** Đóng tệp ở nơi đang mở nó, chọn một thư mục mà bạn có quyền ghi, rồi chạy bộ hậu xử lý lại.

### `<operation>: no post resolved for its setup`

**Ý nghĩa.** Gá đặt của nguyên công không có bộ hậu xử lý.

**Cách khắc phục.** Mở trang Post của gá đặt và chọn một bộ hậu xử lý có sẵn, hoặc nạp một tập lệnh hậu xử lý `.cps` bằng **Load post (.cps)**.

## Nhập mô hình

### `file is empty`

**Ý nghĩa.** Tệp bạn đã chọn không có nội dung.

**Cách khắc phục.** Xuất lại mô hình từ chương trình CAD của bạn rồi nhập tệp mới.

### `corrupt STL: <reason>` (cũng như `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Ý nghĩa.** Không thể đọc tệp theo định dạng mà phần mở rộng của nó khai báo. Lý do sau dấu hai chấm cho biết lỗi xảy ra ở đâu. Không có gì được nhập.

**Nguyên nhân.** Tệp bị cụt do sao chép hoặc tải xuống không thành công; tệp bị đổi tên sang phần mở rộng khác; lần xuất đã ghi ra thứ không phải là mô hình.

**Cách khắc phục.** Xuất lại từ chương trình CAD và kiểm tra rằng tệp mở được trong chương trình đó.

### `STEP model not meshed: <reason>`

**Ý nghĩa.** Tệp STEP đã được đọc, nhưng CamCraft không thể tạo cho một khối nào đó một lưới nằm trong dung sai nhập. Lý do nêu tên khối đó và điều đã khiến việc tạo lưới dừng lại. Không có gì được nhập: lưới vượt ngoài dung sai không bao giờ được dùng cho đường chạy dao.

**Nguyên nhân.** Thường gặp nhất là do giới hạn của bộ tạo lưới, không phải do tệp bị lỗi. Ví dụ, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` cho biết bộ tạo lưới đã ngừng làm mịn bề mặt 0 khi các tam giác của nó vẫn còn lệch 0.27 mm so với bề mặt, trong khi việc nhập cần 0.005 mm. Các lý do khác nêu tên một khối quá lớn so với dung sai, hoặc một lưới không khép kín.

**Cách khắc phục.** Với bề mặt hoặc cạnh bị `capped`, hãy xuất lại bề mặt hoặc đường cong đó ở dạng đơn giản hơn (ví dụ dưới dạng B-spline bậc 3), hoặc nhập tệp STL của chi tiết. Với các lý do khác, hãy xuất lại mô hình, hoặc nhập tệp STL.

### Việc chia nhỏ đường cong STEP bị từ chối

**Ý nghĩa.** Một cạnh hoặc đường cong quét bị gián đoạn, sinh ra các điểm không hữu hạn, hoặc vượt quá hạn mức tính toán đã định. Thông báo nêu tên cạnh và vỏ (shell), hoặc bề mặt quét. CamCraft dừng lần nhập đó thay vì tốn thời gian không giới hạn để chia nhỏ nó.

**Cách khắc phục.** Sửa hoặc xuất lại hình học nguồn. Một nút B-spline được nối có thể hợp lệ; còn một bước nhảy thực sự thì không thể được làm cho an toàn bằng dung sai thô.

Một vỏ (shell) liệt kê cùng một bề mặt nhiều hơn một lần sẽ bị từ chối khi vỏ được đọc, trước khi bất kỳ bề mặt nào được tạo lưới. Thông báo nêu tên bề mặt, ví dụ "face #53 is used twice" (bề mặt được dùng hai lần). Hãy sửa mô hình nguồn; không nới rộng dung sai để vượt qua lỗi này.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Ý nghĩa.** Đây là một ghi chú, không phải từ chối. Một mô hình bề mặt (một tấm, không phải khối đặc kín) có hai bề mặt với các cạnh hở chạy sát cạnh nhau nhưng không được nối: một vết nứt bên trong tấm. Ghi chú nêu tên mỗi cặp bề mặt một lần (tám cặp đầu tiên, sau đó là "and N more" (và N cặp nữa)) cùng khe hở rộng nhất. Tấm vẫn được nhập như trước. Với tấm rất lớn, thay vào đó sẽ có thông báo "the free edges of the sheet were not checked for gaps between its faces" (các cạnh tự do của tấm không được kiểm tra khe hở giữa các bề mặt của nó).

**Cách khắc phục.** Nếu vết nứt ảnh hưởng đến đường chạy dao, hãy khâu nối các bề mặt đó trong chương trình CAD rồi nhập lại tệp.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Ý nghĩa.** Không thể tạo lưới khép kín cho một khối đặc, và CamCraft không thể nêu tên các bề mặt còn để hở. CamCraft từ chối lần nhập thay vì đưa ra một mô hình có lỗ thủng mà không thông báo nào chỉ ra.

**Cách khắc phục.** Sửa hoặc xuất lại khối đặc trong chương trình CAD.

### Việc nhập STEP bị từ chối do một đỉnh nằm lệch khỏi các cạnh của nó

**Ý nghĩa.** Sau khi sửa chữa hình học, khối đặc vẫn còn khe hở tại điểm cuối lớn hơn giới hạn nhập. Giới hạn là 0.001 mm khi tệp không nêu dung sai; tệp có nêu dung sai thì được áp dụng dung sai đó, trong khoảng 0.001 đến 0.01 mm. Thông báo từ chối nêu giới hạn đã dùng, cho biết khe hở và tọa độ của đỉnh có khe hở lớn nhất theo milimét, ví dụ `vertex (40.000000, 40.000000, 60.500000) mm`, để bạn có thể tìm nó trong chương trình CAD.

**Cách khắc phục.** Sửa hoặc xuất lại mô hình tại đỉnh đó.

Một số tệp được đọc ít gặp trục trặc hơn trước. Khối đặc không còn bị từ chối khi nhân hình học kết thúc một đường cong được dựng trên bề mặt ở vị trí hụt so với cạnh của bề mặt đó một khoảng bằng sai số làm tròn (một cạnh elip của Fusion trên một bán kính bo góc). Tệp có các cạnh cong nằm lệch khỏi bề mặt của chúng và có nêu dung sai thì có thể được tạo lưới thêm một lần nữa với dung sai thô hơn dung sai được yêu cầu, trong phạm vi mà các khe hở cạnh của nó cho phép. Mô hình đó có độ trung thực giảm, và các phép kiểm tra xử lý nó đúng như vậy; tệp mà ngay cả khi đó vẫn không tạo lưới được thì bị từ chối, và thông báo nêu dung sai được yêu cầu. Việc hủy đọc STEP giờ đây cũng dừng được ngay trong lúc đang dựng đường cong của một bề mặt có nhiều cạnh.

### mô hình '<model>' đã `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Ý nghĩa.** Mô hình đã được nạp để xem xét, nhưng một vỏ (shell) STEP kín bị thiếu thành sau khi tạo lưới. Trang mô hình và trạng thái nhập nêu tên lỗ thủng. Mọi nguyên công trên mô hình đều bị từ chối ở bước hậu xử lý vì không phép kiểm tra lẹm dao nào đối với nó có thể tin cậy được.

**Cách khắc phục.** Xuất lại mô hình hoặc nhập một tệp STL lành lặn. Tăng hạn mức số mặt tam giác giúp xử lý bề mặt thô, chứ không khắc phục được các thành bị thiếu này. Việc nhập thân dao và đồ gá vẫn từ chối những vỏ (shell) như vậy thay vì nạp chúng ở trạng thái không đầy đủ.

### `unsupported file type: <ext>`

**Ý nghĩa.** CamCraft đọc các tệp STEP, STL và OBJ; phần mở rộng này không thuộc loại nào trong số đó.

**Cách khắc phục.** Xuất mô hình dưới dạng STEP (tốt nhất, giữ được bề mặt chính xác), STL hoặc OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Ý nghĩa.** Các tệp IGES (`.iges`, `.igs`) và tệp CAD gốc (ví dụ `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) bị từ chối, và thông báo nêu đích danh chúng: CamCraft không có bộ đọc cho các tệp này. Ứng dụng máy tính có một hàng **cadmpeg program** trong **Settings > Tools and import** dành cho bộ chuyển đổi từ tệp gốc sang STEP, nhưng chưa có định dạng gốc nào được chuyển đổi qua nó. Trong bản chạy trên trình duyệt, các tệp đó cũng bị từ chối trước khi việc nhập bắt đầu.

**Cách khắc phục.** Xuất lại mô hình từ chương trình CAD của bạn dưới dạng STEP.

### `model exceeds the import limit`

**Ý nghĩa.** Mô hình có nhiều mặt tam giác hơn mức một lần nhập được phép chứa.

**Cách khắc phục.** Xuất lưới thô hơn, hoặc một tệp STEP (tệp này được chia tam giác theo một hạn mức khi nhập).

### `imported mesh contains non-finite coordinates`

**Ý nghĩa.** Tệp chứa một tọa độ không phải là số, nên không thể tin cậy mô hình.

**Cách khắc phục.** Sửa hoặc xuất lại mô hình trong chương trình CAD.

### `the STEP file states no length unit`

**Ý nghĩa.** Tệp STEP không có đơn vị chiều dài trong các ngữ cảnh đơn vị của nó. CamCraft không đọc mô hình theo một đơn vị đoán, vì đoán sai sẽ làm chi tiết lớn hơn hoặc nhỏ hơn 25.4 lần.

**Cách khắc phục.** Trong ứng dụng máy tính, chọn đơn vị ở câu hỏi **Length unit** mà bước nhập hiển thị. Tập lệnh hoặc máy khách MCP thì nhập lại tệp với `units` được đặt thành `"mm"` hoặc `"in"`. Với đầu kẹp dao hoặc đồ gá, hãy xuất lại tệp có nêu đơn vị. CamCraft không lưu câu trả lời: lần nhập tệp tiếp theo, kể cả lần nhập diễn ra sau khi một tệp liên kết thay đổi, sẽ hỏi lại.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Ý nghĩa.** Một tệp STEP khai báo nhiều hơn một đơn vị chiều dài và chúng không khớp nhau. CamCraft từ chối thay vì đoán tỷ lệ chi tiết của bạn.

**Cách khắc phục.** Xuất lại tệp STEP với một đơn vị chiều dài duy nhất. Tệp dùng inch mà khi nhập vào bị nhỏ hơn hoặc lớn hơn 25.4 lần là tệp đã được xuất không khai báo đơn vị: hãy kiểm tra kích thước trên trang mô hình và xuất lại bằng milimét.

### Lưới gia công bị từ chối hoặc được tạo lại

Lưới gia công là bề mặt mà các phép kiểm tra lẹm dao đọc. Nếu độ lệch đo được của nó so với mô hình vượt quá dung sai yêu cầu, CamCraft thử lại một lần với một nửa dây cung, giữ nguyên mọi tiêu chí chấp nhận, và ghi dây cung mịn hơn đó vào báo cáo lưới. Độ lệch trên các bề mặt spline và bề mặt tròn xoay được đo bằng phép chiếu vuông góc, và cận này bao cả phần bề mặt nằm giữa các điểm lấy mẫu, không chỉ tại các điểm lấy mẫu. Lưới có cận vẫn vượt quá dung sai sẽ bị từ chối, và thông báo nêu rõ tên. Hãy xuất lại mô hình với các bề mặt đơn giản hơn, hoặc chỉ chấp nhận dung sai lỏng hơn nếu chi tiết cho phép.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Ý nghĩa.** Mô hình STEP đã được chia lưới thô hơn mức giới hạn thông thường để không vượt ngân sách số mặt tam giác, và trang mô hình thông báo điều đó.

**Cách khắc phục.** Nếu cần kiểm tra chặt chẽ hơn, hãy tăng **STEP facet budget** trên trang mô hình và nhập lại. Khi một bề mặt chạm giới hạn số lần đánh giá lúc làm mịn, hoặc không thể đo được một bề mặt cong, ngân sách lớn hơn không giúp được gì: hãy xuất lại mô hình, hoặc nhập tệp STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Ý nghĩa.** Các phép kiểm tra an toàn của nguyên công cần mô hình mịn hơn mô hình đã nhập, nên bộ hậu xử lý bị chặn thay vì cho qua mà không được đánh giá. Một dạng liên quan kết thúc bằng `imported too coarsely to verify; re-import with a larger STEP facet budget`. Hai dạng khác nêu rõ nguyên nhân: `imported too coarsely to verify because a face hit the refinement evaluation cap` và `imported too coarsely to verify because a curved face could not be measured`. Nguyên nhân được lưu cùng mô hình qua các lần chỉnh sửa, hoàn tác và trong tệp dự án.

**Cách khắc phục.** Làm theo thông báo. Với dạng chung, hãy nhập lại mô hình với **STEP facet budget** lớn hơn, rồi tạo lại. Với trường hợp chạm giới hạn số lần đánh giá hoặc bề mặt cong không đo được, ngân sách lớn hơn không giúp được gì: hãy xuất lại mô hình từ chương trình CAD của bạn, hoặc nhập tệp STL, rồi tạo lại.

## Tiện

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Ý nghĩa.** Một nguyên công tiện được gán một dao không phải là mảnh dao tiện. Thông báo với cùng cách diễn đạt cũng xuất hiện cho Profile Rough, Profile Finish, Chamfering, Taper Turning và Multi-Pass Turning.

**Cách khắc phục.** Chọn một mảnh dao tiện trên thẻ Geometry của nguyên công.

### `the part's axis of revolution is not the lathe spindle: ...`

**Ý nghĩa.** Chi tiết bị nghiêng, hoặc nằm lệch khỏi đường tâm trục chính, nên nếu tiện theo đúng chương trình được xuất thì sẽ cắt ra mặt côn hoặc mặt lệch tâm. Thông báo cho biết độ nghiêng và độ lệch.

**Cách khắc phục.** Căn trục tròn xoay của chi tiết trùng với trục Z toàn cục và dời gốc tọa độ phôi lên trục chính, như thông báo chỉ dẫn, rồi tạo lại.

### `a Plasma Profile operation cannot be posted through a lathe post` (cả Probe)

**Ý nghĩa.** Bộ hậu xử lý cho máy tiện quay phôi ở tốc độ của dao; một nguyên công không phải nguyên công tiện sẽ bị ghi ra sai. Thông báo bắt đầu bằng `a <kind> operation would be posted on the work spindle` là cùng kiểu từ chối đó đối với nguyên công phay.

**Cách khắc phục.** Xuất chương trình qua bộ hậu xử lý dành cho đúng máy của nguyên công đó, cắt nó bằng đầu dao động lực với trục C nếu máy có, hoặc tạm tắt nguyên công.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Ý nghĩa.** Dao của nguyên công không phải là mỏ cắt.

**Cách khắc phục.** Chọn một dao loại mỏ cắt; đường kính của nó là bề rộng mạch cắt.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Ý nghĩa.** Một nguyên công plasma không có đường chạy dao, nên các phép kiểm tra thứ tự cắt và mạch cắt không có gì để đánh giá.

**Cách khắc phục.** Chọn nguyên công, nhấp **Generate**, rồi xuất lại bằng bộ hậu xử lý.

### `the 3D stock sim does not run for plasma`

**Ý nghĩa.** Đây không phải là lỗi: báo cáo cho biết mỏ cắt được đánh giá theo các quy tắc plasma (thứ tự cắt, cắt ngang qua mạch cắt và tương tự) chứ không theo mô phỏng phôi 3D.

**Cách khắc phục.** Không cần làm gì; nếu các quy tắc plasma từ chối chương trình thì bộ hậu xử lý sẽ nêu rõ vấn đề.

## Báo cáo sự cố hoặc yêu cầu tính năng

Mở **Report an issue** trên dải trạng thái, bên cạnh **Debug info**. Nhập một tiêu đề ngắn, rồi chọn **Report a bug** hoặc **Request a feature**. CamCraft mở trong trình duyệt của bạn một issue GitHub đã điền sẵn. Tiêu đề, thông tin chẩn đoán và nhãn lỗi hoặc cải tiến đã được điền. Hãy bổ sung điều đã xảy ra và các bước tái hiện, rồi gửi issue trên GitHub. Việc mở trình duyệt không tự gửi issue thay bạn.

Cũng nút đó yêu cầu chụp ảnh màn hình toàn bộ cửa sổ ứng dụng và sao chép ảnh vào bộ nhớ tạm. Dán ảnh vào phần mô tả của issue GitHub. Dòng trạng thái xác nhận đã sao chép hoặc báo rằng không nhận được ảnh chụp nào. Trước tiên hãy xem các issue đang mở để tránh trùng lặp. Nếu CamCraft không đọc lại được hình ảnh cửa sổ, dòng trạng thái sẽ báo như vậy và không dừng mãi ở trạng thái đang sao chép. Báo cáo dạng văn bản đầy đủ vẫn được giữ lại.

## Cài đặt kết nối AI Chat

Mở **AI Chat** từ **View > Panels**. Chọn một **Provider** và một **Model**. Các bản dựng cho máy tính để bàn hỗ trợ Anthropic, OpenAI (các mô hình ChatGPT), Gemini và Ollama. Mọi cấu hình đặt sẵn cục bộ của bảng đều dùng Ollama. Bảng không có trường endpoint. Với các runtime khác và tác tử bên ngoài, xem [hướng dẫn về AI](../../automate/ai/). Khóa đám mây được lấy từ `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` hoặc `GEMINI_API_KEY` trước, sau đó mới đến kho khóa của hệ điều hành. Dùng **Set API key...** trong bảng để lưu khóa vào kho khóa của hệ điều hành; khóa không được lưu trong dự án hay trong tùy chọn.

**Offline only** (trong **Settings > AI**) được ghi nhớ giữa các lần chạy và chỉ cho phép các endpoint loopback trên máy tính này. Tắt tùy chọn này để dùng nhà cung cấp đám mây. Endpoint HTTP thuần không cục bộ bị từ chối. Đây chỉ là chỉ dẫn ngắn về kết nối; xem [hướng dẫn về AI](../../automate/ai/) để biết đầy đủ các bước thiết lập.

## Chưa được đề cập

Các thông báo từ chối của cắt dây EDM và xung định hình EDM chưa có trên trang này. Nếu bạn gặp một thông báo không có ở đây, hãy [báo cáo thông báo đó](https://github.com/NeoTech/Camcraft/issues) kèm nội dung thông báo và, nếu được, tệp dự án.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

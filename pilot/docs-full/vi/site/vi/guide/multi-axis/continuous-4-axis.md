+++
title = "4 trục liên tục: các nguyên công trục quay"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow và Rotary Guided: gia công tinh và gia công thô trên trục quay."
weight = 3
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trong gia công 4 trục liên tục, trục quay xoay trong khi dao đang cắt. Trong CamCraft, nhóm này gồm năm nguyên công **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow và Rotary Guided. Ba nguyên công đầu gia công hình tròn xoay, chẳng hạn trục hoặc phôi cam. Rotary Flow gia công dải nằm giữa các chuỗi dẫn hướng đã chọn; Rotary Guided chạy các lượt dao dọc theo chiều dài chi tiết, được lái theo các chuỗi dẫn hướng đã chọn. Thiết lập, giá trị mặc định và các trường hợp từ chối của chúng có trong tài liệu tham chiếu [Nguyên công đa trục](@/guide/multi-axis/operations-multiaxis.md); trang này trình bày những gì tài liệu tham chiếu không đề cập: trục toạ độ liên hệ với máy ra sao, lượng chạy dao, các bộ hậu xử lý và một ví dụ thực hành từng bước.

## Cách xác định trục toạ độ

Trên thẻ Passes, **Rotation axis** khai báo hướng trục toạ độ của nguyên công. Khi nguyên công không có trục toạ độ, CamCraft dùng đường trục quay của máy đã gắn đi qua gốc tọa độ phôi. Khi cả hai đều không được khai báo, nó suy ra trục toạ độ bằng cách khớp với lưới. Mô hình phải phù hợp với trục toạ độ đã xác định. Nếu không khớp, việc này bị từ chối và thông báo nêu đích danh.

Đặt gốc tọa độ phôi trên đường tâm trục quay. Trên bàn A quay quanh X, trục toạ độ chạy dọc theo X. Chữ cái được xuất ra lấy từ máy đã gắn: A trên Doosan DNM, microARC 4 hoặc HRT210, và C trên `millturn.mch`. Phép kiểm tra máy khi xuất chương trình vẫn đánh giá tầm với và hành trình.

## Lượng chạy dao của lệnh di chuyển có trục quay

`tormach.cps` dùng lượng chạy dao theo thời gian nghịch đảo (`G93`) cho các lệnh di chuyển đồng thời có A quanh X. Thời gian của lệnh là giá trị lớn hơn trong hai giá trị: thời gian để dao đi dọc quỹ đạo đã xuất ở tốc độ tiến dao của nguyên công, và thời gian để A quay ở tốc độ mà tệp mô tả máy khai báo. Lệnh di chuyển chỉ quay A vẫn ở `G94` với F tính bằng độ trên phút. `G94` được đưa trở lại trước mỗi lệnh di chuyển không phải là lệnh chạy dao `G93` và ở cuối phân đoạn. Tệp mô tả máy phải khai báo tốc độ của A (`max_normal_speed`), nếu không bộ hậu xử lý sẽ từ chối. [Chương trình 4 trục liên tục đầu tiên của bạn](@/guide/getting-started/first-continuous-4axis-part.md) đọc từng dòng một chương trình như vậy.

`haas.cps` dùng cùng quy tắc thời gian cho A quanh X, với ba điểm khác biệt xuất phát từ các sổ tay của Haas. Lệnh di chuyển chỉ quay A cũng là lệnh `G93`: trong `G94`, bộ điều khiển đổi F thành tốc độ quay A thông qua Setting 34 (đường kính chi tiết), là thứ bộ hậu xử lý không thể thấy. Lệnh chạy dao nhanh có quay A được xuất thành `G93 G1` ở lượng chạy dao thẳng nhanh nhất mà máy khai báo, không phải `G0`: khi chạy dao nhanh, các trục toạ độ của Haas đến đích vào những thời điểm khác nhau. Từ F tối đa là 45000, giá trị F lớn nhất của `G93` mà sổ tay Haas NGC cho phép. Với tùy chọn **Use rotary brake codes**, M11 đứng trước lệnh di chuyển `G93` đầu tiên và M10 đứng sau `G94`.

Các bộ hậu xử lý còn lại đi kèm phần mềm ghi một từ F thông thường, không chuyển đổi sang tốc độ tiến dao theo thời gian nghịch đảo hay theo độ trên phút cho chuyển động quay. Khi tệp mô tả máy có khai báo tốc độ của một trục quay, bước kiểm tra máy đánh giá chuyển động theo tốc độ đó, và `fanuc-lathe.cps` từ chối chạy dao nhanh trục C khi máy không khai báo tốc độ trục C. Với các bộ hậu xử lý này, bộ điều khiển yêu cầu tốc độ tiến dao theo thời gian nghịch đảo cho chuyển động đồng thời không thể dùng nguyên trạng chương trình đã xuất.

## Bộ hậu xử lý cho chuyển động liên tục của trục quay

Các bộ hậu xử lý có đầu ra TCP ghi được trục quay thay đổi trong khi cắt: `fanuc.cps` và `doosan-dnm.cps`. `tormach.cps` ghi trục A quay quanh X thay đổi bên trong một nguyên công mà không dùng TCP: nó tự chuyển từng điểm vào hệ tọa độ của bàn, giữ cho giá trị A đếm tiếp quá 360 (PathPilot không tự quay vòng A về lại), và ghi các chuyển động quay A theo thời gian nghịch đảo (`G93`), được giới hạn theo tốc độ tiến dao và theo tốc độ trục A mà máy khai báo. `haas.cps` cũng xuất chuyển động liên tục của trục A quanh X không dùng TCP, với các quy tắc tốc độ tiến dao ở trên. Các bộ hậu xử lý không hỗ trợ chế độ đó sẽ từ chối nó. Xem [Máy, động học và TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Các nguyên công trục quay chạy một phép kiểm tra trường hướng tâm: đối chiếu dải cắt của dao với lớp bề mặt đã khớp, phôi và chi tiết để phát hiện lẹm dao. Nếu lưới được nhập thô hơn mức đã cam kết, phần sai vượt được trừ vào mức sai lệch cho phép của phép kiểm tra, và khi vượt quá mức đó thì nguyên công bị từ chối. Phôi là khối đặc phôi của gá đặt.

## Mặt đầu và mâm cặp

Rotary Parallel gia công tinh toàn bộ mô hình, kể cả hai mặt đầu của nó, xuống đến tận trục xoay. Thanh phôi trên trục quay được kẹp ở một đầu. Nếu mô hình kết thúc tại chỗ thanh còn kéo dài tiếp vào mâm cặp, một lượt chạy dao trên mặt đầu đó sẽ cắt ngang qua thanh. Vì vậy Rotary Parallel đọc phôi. Khi phôi kéo dài quá một đầu của mô hình hơn một đường kính dao, tâm của đầu cầu không đi quá đầu đó: mặt đầu được chừa lại, và một ghi chú trên nguyên công nêu tên đầu đó. Khi phôi kết thúc cùng với mô hình, hoặc kéo dài thêm một đường kính dao trở xuống, mặt đầu được cắt đến trục xoay. Hãy tạo phôi dài bằng thanh thực tế, để CamCraft thấy được vật liệu đang có ở đó, và kiểm chứng chương trình bằng một lần chạy thử không cắt vào phôi. Không có thiết lập nào thay đổi quy tắc này.

Rotary Offset cần hai vòng quay của trục quay cho mỗi lớp có cắt. Tệp microARC 4 đi kèm không khai báo giới hạn hành trình A và cho phép giá trị A đếm liên tục. Việc từ chối theo hành trình -360..360 trước đây không còn áp dụng. Tệp mô tả máy tùy chỉnh có thể khai báo hành trình A; bộ hậu xử lý từ chối giá trị đếm vượt quá giới hạn đó. Điều này không kiểm chứng các thiết lập của bộ điều khiển, dây cáp hay đồ gá của một máy thực.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Trục quay ở phía bên phải bàn máy

Các bài hướng dẫn từng bước ([xoay theo góc chia](@/guide/getting-started/first-4axis-part.md) và [liên tục](@/guide/getting-started/first-continuous-4axis-part.md)) đặt mâm cặp ở đầu -X: X0 nằm tại mặt đầu tự do của thanh và thanh chạy về phía -X. Một microARC 4 cũng có thể đặt ở phía bên phải bàn máy. Khi đó mâm cặp ở đầu +X và thanh chạy về phía +X từ X0. Những điểm thay đổi:

1. **Tệp mô tả máy.** Dấu của vectơ `axis` của trục quay xác định chiều quay của A (`assets/machines/AGENTS.md`). Ở phía bên phải, cụm trục quay được xoay đảo đầu, nên A dương quay chi tiết theo chiều ngược lại quanh trục +X của máy. Hãy gắn **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Đó là tệp cho phía bên trái `tormach-770mx-microarc4.mch` có thêm `"axis": [-1.0, 0.0, 0.0]` trên bộ phận `arc4`. Bộ hậu xử lý Tormach đảo dấu các từ A đối với tệp này: góc nghiêng 90 độ được xuất thành `G0 A-90` (được cố định bởi `a_reversed_a_vector_posts_the_angle_negated` trong `crates/app/tests/tormach_fourth_axis.rs`). Đừng chỉ quyết định dựa vào phía đặt trên bàn: hãy quyết định bằng phép kiểm tra MDI bên dưới.
2. **Hướng đặt chi tiết.** Đặt mặt đầu tự do của thanh tại G54 X0 và đầu phía mâm cặp ở +X. Y0 và Z0 vẫn nằm trên đường tâm trục A như trước. Đặt mô hình và phôi sao cho thanh chạy về phía +X từ X0, đúng như cách nó nằm trên máy. Rotary Parallel chừa lại mặt đầu phía mâm cặp của mô hình, nay là đầu +X, khi phôi kéo dài quá nó hơn một đường kính dao; ghi chú trên nguyên công nêu tên đầu đó. Hãy tạo phôi dài bằng thanh thực tế.
3. **Kiểm tra chiều quay A trên máy.** Ở chế độ MDI, với dao cách xa an toàn, chạy `G0 A90` từ A0. Nếu mặt bên đang hướng về phía trước máy (-Y) quay lên trên, hãy dùng `tormach-770mx-microarc4.mch`. Nếu mặt sau (+Y) quay lên, hãy dùng tệp cho phía bên phải. Xuất lại chương trình sau khi thay đổi. Không chạy chương trình trước khi phép kiểm tra này đạt.

**Kết quả bộ hậu xử lý đưa ra.** Chi tiết trong [bài hướng dẫn xoay theo góc chia](@/guide/getting-started/first-4axis-part.md), khi được xoay đảo đầu sang phía bên phải và dùng tệp cho phía bên phải, cho ra chương trình của phía bên trái với dấu của mỗi từ X, Y, I và J bị đổi. Các từ Z không thay đổi. Các từ A của phía bên trái là `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Ở phía bên phải chúng giống như vậy, nhưng bề mặt nằm dưới thanh được xuất thành `G0 A-180`. Đó là cùng một vị trí với A180, nhưng từ A90 trục quay sẽ quay 270 độ theo chiều ngược lại, không phải 90 độ. Z ở `G53 G0 Z0` trước mỗi lần xoay đến góc chia. Bài kiểm thử `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) cố định hành vi này.

Trang này chưa có số đọc từ trình mô phỏng cho chương trình phía bên phải, và cũng chưa có cho thiết lập PathPilot đảo chiều A. Nếu bạn đặt một thiết lập như vậy trên bộ điều khiển, A bị đảo hai lần (một lần ở bộ hậu xử lý, một lần ở bộ điều khiển), vì vậy chỉ dùng một trong hai, và kiểm chứng bằng phép kiểm tra MDI ở trên cùng một lần chạy thử không cắt vào phôi.

## Quy trình mẫu: gia công tinh một trục trên bàn xoay A

1. Gắn máy Doosan DNM hoặc microARC 4, và bộ hậu xử lý của máy đó.
2. Nhập chi tiết trục sao cho đường tâm của nó nằm dọc theo X, và đặt gốc tọa độ phôi trên đường tâm của trục quay.
3. Thêm **Rotary Offset** để gia công thô: đặt **Stepdown** hướng tâm và các trạm trên và dưới.
4. Thêm **Rotary Parallel** với dao đầu cầu, Cusp height 0.05, góc nghiêng dẫn và góc nghiêng bên bằng không.
5. Chạy cả hai và đọc các thông báo từ chối, nếu có. Xuất chương trình bằng bộ hậu xử lý Doosan.

Để gia công thô bằng chính các lượt chạy dao dùng để gia công tinh chi tiết, đặt **Stepdown (radial)** trên thẻ Passes của một Rotary Parallel thay cho Rotary Offset, kèm **Stock to leave** dành cho bước tinh. Khi đó nó cắt các lượt theo từng lớp, từ bán kính ngoài của phôi xuống đến lượng dư, và bỏ qua các chuyển động chỉ chạy trong khoảng trống mà không cắt vào phôi. Gia công tinh bằng một Rotary Parallel thứ hai không đặt chiều sâu cắt. Xem [Chiều sâu cắt trên Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Chọn **Rotary Flow** trong nhóm **Multi-axis** của ứng dụng máy tính, hoặc tạo một nguyên công `rotary_flow` qua MCP. Dùng dao phay cầu và chọn các chuỗi dẫn hướng trên mô hình. Hai chuỗi giới hạn một dải; từ ba chuỗi trở lên thì gia công các dải kế tiếp nhau. Một chuỗi xoắn ốc có thể xác định trọn một vòng quay. Nguyên công kiểm tra đầu cầu quét qua so với chi tiết. Các tùy chọn về trục, thiết lập và trường hợp từ chối của nó có trong [tài liệu tham chiếu Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Để gia công thô một chi tiết không tròn (hình ô-van, chi tiết nhiều thùy, cánh) từ phôi thanh, đặt **Stepdown (radial)** trên thẻ Passes. Khi đó nguyên công cắt cùng một kiểu đường chạy dao theo từng lớp, mỗi lớp được giữ sâu vào trong một chiều sâu cắt so với lớp bên trên, từ bán kính ngoài của phôi xuống đến lượng dư, và bỏ qua các chuyển động chỉ chạy trong khoảng trống mà không cắt vào phôi. Một dải không phủ hết toàn bộ phôi sẽ để lại một thành đứng bên cạnh, và chuôi dao ở lớp sâu có thể va vào thành đó: khi ấy bước kiểm tra kết quả cắt sẽ chặn việc xuất mã. Sau đó gia công tinh bằng một Rotary Flow thứ hai không đặt chiều sâu cắt. Xem [Chiều sâu cắt trên Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Chọn **Rotary Guided** trong nhóm **Multi-axis** của ứng dụng máy tính, bên cạnh Rotary Flow, hoặc tạo một nguyên công `rotary_guided` qua MCP. Dùng dao phay cầu và chọn một hoặc nhiều chuỗi dẫn hướng trên mô hình, chẳng hạn một cạnh rãnh xoắn của thanh bị xoắn. Mỗi lượt chạy dao đi theo một chiều suốt chiều dài chi tiết, uốn theo các đường dẫn hướng: đường dẫn hướng dẫn lái các lượt chạy dao và không giới hạn vùng gia công. Các lượt chạy dao phủ chi tiết trọn một vòng tròn; **Axial window** trên thẻ Passes giới hạn chúng dọc theo trục xoay.

Quy trình mẫu chi tiết cho một thanh có chiều xoắn đổi giữa trái và phải:

1. Gá thanh trên trục toạ độ A như với Rotary Parallel, với một phôi tròn bao ngoài nó.
2. Thêm **Rotary Guided** với dao đầu cầu (ví dụ đầu cầu 6 mm).
3. Trên thẻ Geometry, chọn các chuỗi cạnh của một rãnh xoắn: những cạnh chạy dọc theo thanh theo hướng của các lượt chạy dao, không phải các vòng ở đầu (Rotary Flow dùng những vòng đó). Ctrl+click thêm từng đoạn của cạnh rãnh xoắn, và các thẻ nhãn hiển thị **Guide 1**. Chọn chuỗi thứ hai cho **Guide 2** ở chỗ chuỗi thứ nhất không vươn tới dọc theo trục xoay; các đường dẫn hướng chồng lên nhau dọc theo trục xoay phải xoắn giống nhau, nếu không nguyên công sẽ từ chối và nêu tên chúng.
4. Đặt **Cusp height** (hoặc một **Stepover** xác định) và, để gia công một phần chiều dài, đặt **Axial window**.
5. Tạo đường chạy dao. Phần ghi chú cho biết vị trí chiều xoắn đổi hướng; trục toạ độ A đảo chiều tại đó. Xuất mã bằng bộ hậu xử lý Tormach PathPilot: đây là bộ hậu xử lý mà chương trình chuẩn (golden) của loại nguyên công này và ca kiểm thử trong danh mục cố định theo.

Để gia công thô thanh phôi bằng chính các lượt chạy dao đó trước khi gia công tinh, hãy đặt **Stepdown (radial)** trên thẻ Passes của một nguyên công trục quay Rotary Guided thứ nhất, kèm **Stock to leave** cho bước gia công tinh. Nguyên công này cắt các lượt chạy dao theo từng lớp, mỗi lớp được giữ ở phía trong lớp trước nó (gần trục quay hơn) một chiều sâu cắt, tính từ bán kính ngoài của phôi trở vào, và bỏ qua phần chạy trong không khí. Nguyên công cần phôi của lần gá đặt và một dao đầu cầu cắt được ở tâm. Sau đó gia công tinh bằng một nguyên công Rotary Guided thứ hai không đặt chiều sâu cắt. Xem [Chiều sâu cắt trên Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Vòng ở đầu chi tiết hoặc một đường dẫn hướng khác quay ngược lại dọc theo trục toạ độ, hai đường dẫn hướng không khớp nhau tại cùng một vị trí, dao phẳng, và góc nghiêng dẫn hoặc nghiêng ngang được chỉ định đều bị từ chối, kèm thông báo nêu đích danh. Các thiết lập và danh sách đầy đủ có trong [tài liệu tham chiếu về nguyên công trục quay Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Chưa được hỗ trợ

- Quấn một bản vẽ 2D (chữ khắc hoặc hoa văn) quanh một hình trụ. Engrave (khắc) và Trace cắt trên các mặt phẳng; không có nguyên công nào trải bản vẽ lên trục quay.
- Tốc độ tiến dao theo thời gian nghịch đảo cho các cấu hình trục quay bất kỳ. Các chế độ liên tục của Tormach và Haas hỗ trợ bàn A quay quanh X.
- Thiết lập giới hạn dọc trục cho nguyên công trục quay Rotary Parallel. Chỉ riêng phôi quyết định mặt đầu nào được chừa lại.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

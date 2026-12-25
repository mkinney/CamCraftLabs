+++
title = "Đơn vị và tọa độ"
description = "Mỗi con số dùng đơn vị nào, và mỗi tọa độ được đo từ hệ quy chiếu nào."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Phần lớn sai sót về đơn vị và tọa độ xuất phát từ việc cho rằng hai con số dùng chung một đơn vị hoặc một gốc tọa độ trong khi thực tế không phải vậy. Trang này liệt kê, với từng loại con số trong CamCraft, nó được đo bằng đơn vị nào và tính từ đâu.

## Đơn vị tài liệu và đơn vị chương trình

Bên trong CamCraft, mọi chiều dài luôn luôn là milimét. **Đơn vị tài liệu** (milimét hoặc inch, được chọn bằng cài đặt **Units** trên trang Setup > Stock) chỉ là một lăng kính: nó thay đổi cách hiển thị và nhập chiều dài và tốc độ tiến dao, cũng như cách các thông báo nêu các giá trị đó. Giá trị nhập bằng inch được đổi sang milimét ngay khi nhập, và hình học cùng các tham số đã lưu không thay đổi khi bạn chuyển lăng kính trở lại.

**Đơn vị của chương trình** là đơn vị mà bộ hậu xử lý ghi ra, và đó là đơn vị của tài liệu: mỗi bộ hậu xử lý được cho biết lựa chọn đó, không bao giờ lấy đơn vị của tệp mô tả máy.

- Hầu hết các bộ hậu xử lý ghi chương trình bằng milimét hoặc inch. Đặt tài liệu sang inch và tạo chương trình bằng inch.
- Các bộ hậu xử lý Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie cắt dây EDM và Sodick LN2W chỉ ghi milimét, và từ chối tài liệu dùng inch bằng thông báo nêu rõ tên.
- Lựa chọn đơn vị cuối chương trình trên trang **Post** ("Program's unit", "Inch (G20)", "mm (G21)") chỉ quy định từ đơn vị nào được một bộ hậu xử lý có hỗ trợ ghi ra trước phần kết thúc chương trình, để bộ điều khiển không bị để lại ở đơn vị kia. Mặc định thì đơn vị của chính chương trình vẫn có hiệu lực.

Kiểm tra từ đơn vị và một vài tọa độ trong chương trình đầu tiên của bạn trước khi chạy nó.

<a id="imported-models"></a>

## Mô hình được nhập

- **STEP** khai báo đơn vị chiều dài trong tệp. CamCraft đọc đơn vị này trước khi dựng bất kỳ hình học nào: milimét, mét và các tiền tố SI khác, cùng các đơn vị dựa trên quy đổi như inch, đều được đổi tỷ lệ sang milimét khi nhập. Bản tóm tắt nhập trên dòng trạng thái nêu tên đơn vị, ví dụ `length unit: in (stated by the file)`. Tệp có các ngữ cảnh đơn vị không thống nhất, hoặc có đơn vị mà CamCraft không quy đổi được, sẽ bị từ chối kèm thông báo nêu rõ tên, thay vì đoán.
- **Tệp STEP không khai báo đơn vị chiều dài** không bao giờ được đọc theo một đơn vị phỏng đoán. Ứng dụng trên máy tính hỏi đơn vị đã dùng khi vẽ mô hình: **Millimeters (mm)** hoặc **Inches (in)**. Sau đó ứng dụng nhập tệp theo đơn vị đó, và bản tóm tắt ghi `stated at import`. **Cancel** thì không nhập gì cả. Câu hỏi sẽ xuất hiện lại ở lần nhập tệp đó tiếp theo. Tập lệnh hoặc ứng dụng khách MCP khai báo đơn vị bằng `units` (`"mm"` hoặc `"in"`); nếu không có thì việc nhập bị từ chối. Đầu kẹp dao hoặc đồ gá lấy từ tệp như vậy bị từ chối: hãy xuất lại tệp kèm đơn vị của nó.
- **STL** và **OBJ** không mang thông tin đơn vị. Các trình đọc không áp dụng tỷ lệ nào, nên các con số được lấy nguyên như trong tệp, tức là coi là milimét. Vì vậy, mô hình được xuất bằng inch khi nhập vào sẽ nhỏ hơn 25.4 lần.
- **Biên dạng DXF và SVG** là các bản vẽ 2D nằm trên bề mặt trên của phôi trong một gá đặt (`import_dxf` và `import_svg` qua MCP, `cam.importDxf` và `cam.importSvg` trong script). Tệp DXF khai báo đơn vị của nó trong `$INSUNITS`. Tệp SVG khai báo kích thước của nó trong `width` và `height` của phần tử `<svg>`: mm, cm, in, pt, pc hoặc px (96 px trên một inch), còn `viewBox` cho đơn vị vẽ. Bản vẽ không khai báo thông tin nào trong hai thông tin trên sẽ bị từ chối, kèm thông báo nêu đích danh, cho đến khi bạn cho biết đơn vị của một đơn vị vẽ (mm hoặc in); đơn vị này không bao giờ được đoán. Trục toạ độ Y của SVG hướng xuống, nên CamCraft lật nó lại: bản vẽ trông giống như trong Inkscape hoặc Illustrator. Cung tròn vẫn là cung tròn; đường Bezier và các đường elip khác trở thành những đoạn thẳng ngắn trong phạm vi 0.005 mm. Khi nhập, các phép biến đổi nhóm được áp dụng, và nhãn hoặc ID của các nhóm cấp cao nhất được dùng làm lớp phác thảo. Hậu tố đơn vị của một kích thước như `10MM` được đọc không phân biệt chữ hoa chữ thường. Với tệp SVG không có kích thước vật lý, hãy truyền `units: "mm"` hoặc `units: "in"` trong tùy chọn nhập. Với tệp SVG có kích thước, hãy bỏ qua `units`. Khi nhập, văn bản, hình ảnh, đường cắt xén (clip path), mặt nạ và ký hiệu đầu mút (marker) bị bỏ qua và được đếm trong phản hồi. Hãy chuyển văn bản thành đường nét (path) trong trình soạn thảo trước khi xuất. Phần tô (fill) và nét (stroke) không được đọc: một hình có nét được nhập thành đường tâm của nó, không phải thành đường bao của nét. Để cắt đường bao đó, hãy chuyển nét thành đường nét (path) trong trình soạn thảo. Bảng kiểu (style sheet) chỉ được chứa các quy tắc về màu tô và văn bản. Tệp có quy tắc ẩn, di chuyển hoặc đổi kích thước một hình, có phần tử hoạt ảnh, hoặc có tham chiếu đến một thực thể DOCTYPE sẽ bị từ chối kèm thông báo nêu đích danh: việc nhập không bao giờ cắt một hình mà trình soạn thảo hiển thị ở kích thước khác hoặc không hiển thị.
- **Kiểm tra kích thước sau mỗi lần nhập.** Trang Stock báo cáo kích thước và phạm vi bao của các mô hình. Hãy so sánh một kích thước mà bạn biết, ví dụ một tấm 2 in phải đọc là 50.8 mm (hoặc 2.0000 in khi tài liệu dùng inch). Kết quả sai lệch 25.4 lần nghĩa là đơn vị của tệp không phải là đơn vị đã giả định.
- **Ngân sách mặt tam giác STEP** là số tam giác tối đa mà một lần nhập STEP được phép tạo ra khi chia lưới (trường trên trang mô hình; đối số `facetBudget` của `cam.import` trong script). Đây là giới hạn về chất lượng, không phải đơn vị, nhưng ngân sách đặt quá thấp sẽ cho mô hình thô. Giá trị ngoài khoảng cho phép bị từ chối kèm thông báo nêu đích danh, và ngân sách chỉ được ghi cùng mô hình khi nó khác giá trị mặc định.

## Dao, thư viện dao, máy và bầu kẹp dao

- Tệp **thư viện dao** (`format: camcraft-tools`) có một trường `units` tùy chọn ở cấp cao nhất. Các trình đọc chỉ chấp nhận `mm` (hoặc không có `units`) và từ chối mọi giá trị khác ("lengths are mm"). Mọi số trong tệp đều là milimét, bất kể đơn vị của tài liệu.
- **Tệp mô tả máy** (`.mch`) khai báo đơn vị chiều dài riêng trong `kinematics.default.units.length`: `mm`, hoặc `inch` / `inches`. Khi tệp ghi inch, trình đọc nhân mọi khoảng cách và mọi giá trị khoảng cách trên phút với 25.4 khi tải, vì vậy hành trình, vị trí lùi dao an toàn và các số tương tự được ghi theo đơn vị của tệp và được dùng theo milimét. Bảng thuộc tính máy hiển thị các số đúng như tệp ghi. `units.angle` là độ. Đơn vị chiều dài khác mm hoặc inch khiến tệp bị từ chối.
- **Bầu kẹp dao và đồ gá** là các lưới, nên chúng theo quy tắc của mô hình: các số trong lưới là milimét, trừ khi tệp STEP khai báo khác. Tệp STEP không khai báo đơn vị sẽ bị từ chối ở đó. Chiều dài truyền cho các lệnh công cụ và MCP là milimét, không phải đơn vị của tài liệu.

## Hệ quy chiếu và tọa độ

1. **Hệ quy chiếu mô hình.** Tọa độ của hình học đã nhập (tính bằng milimét, sau khi áp dụng đơn vị STEP).
2. **Hệ quy chiếu gá đặt.** Mỗi gá đặt có thể giữ chi tiết theo cách khác nhau: phép căn chỉnh chi tiết của nó là phép biến đổi cứng từ hệ quy chiếu mô hình sang gá đặt, xác định bề mặt nào nằm trên bàn máy hoặc cạnh nào chạy dọc theo X. Phôi, WCS và đồ gá của gá đặt được đặt trong hệ quy chiếu đó.
3. **WCS (hệ tọa độ phôi).** Mỗi gá đặt có đúng một hệ: một gốc tọa độ và các trục. Các thao tác chọn để thiết lập nó (vai trò gốc tọa độ, X, Y, Z lấy từ các đối tượng trong khung nhìn, hoặc lưới điểm neo) đều đưa cùng một lệnh có thể hoàn tác vào hàng đợi. Các chiều cao "from the work offset" (tính từ gốc tọa độ phôi) đọc chính WCS này.
4. **Từ lệnh gốc tọa độ phôi.** `G54` đến `G59` chỉ là nhãn mà bộ hậu xử lý ghi cho WCS của gá đặt. Đổi nhãn này không di chuyển gì cả; nó không chọn gốc tọa độ đã lưu nào. Gá đặt không có nhãn sẽ ghi `G54`. Chương trình một tệp, trong đó hai gá đặt xuất cùng một từ lệnh với vị trí khác nhau, bị từ chối, vì bộ điều khiển chỉ giữ một thanh ghi cho mỗi từ lệnh.
5. **Hệ quy chiếu máy.** Tọa độ riêng của bộ điều khiển. Chương trình được viết theo WCS: bộ hậu xử lý trừ gốc tọa độ WCS khỏi tọa độ thế giới, và khi chạy, bộ điều khiển cộng lại giá trị `G54` đã lưu của nó. Gốc tọa độ máy là bất cứ giá trị nào bạn đặt trong bộ điều khiển bằng cách chạm dao lấy gốc.

Bộ hậu xử lý mang theo phép tịnh tiến, và gốc tọa độ phôi xoay quanh Z trên các bộ hậu xử lý và nguyên công hỗ trợ nó (tính sẵn vào XY, hoặc dùng phép xoay riêng của bộ điều khiển). Gốc tọa độ phôi bị nghiêng sẽ bị từ chối kèm thông báo nêu đích danh. Phép xoay quanh Z cũng bị từ chối ở những nơi nó chưa được kiểm chứng, ví dụ đo dò, EDM, tiện, trục quay, gia công đa trục và gia công 3+2 nghiêng; ở đó hãy dùng phép căn chỉnh chi tiết của gá đặt.

**Vì sao gốc tọa độ Z quan trọng.** Mọi giá trị Z được xuất ra đều tính tương đối so với gốc tọa độ WCS. Nếu gốc tọa độ nằm trên mặt trên của phôi, chiều sâu 5 mm được xuất thành `Z-5`; nếu nó nằm trên bàn máy, cùng đường cắt đó được xuất thành giá trị Z dương. Hãy chạm dao lấy gốc trên bộ điều khiển tại đúng vị trí bạn đặt gốc tọa độ WCS, nếu không chương trình sẽ bị lệch đi một khoảng bằng độ chênh đó.

## Phôi

Phôi là một khối hộp, hình trụ hoặc khối đặc tạo từ mô hình, được đặt trong hệ quy chiếu của gá đặt, giống như WCS. Gốc tọa độ WCS là gốc tọa độ mà chương trình được viết theo, còn phôi chỉ là vật liệu; cái này không xác định cái kia. Với khối hộp hoặc hình trụ đặt vuông góc với gá đặt, việc xoay chi tiết vẫn giữ lượng dư của phôi ở mỗi phía, nên mặt trên vẫn là mặt trên. Gá đặt thứ hai có thể thay vào đó lấy phần vật liệu mà gá đặt trước để lại.

## Trục quay và máy tiện

- Góc ở mọi nơi đều tính bằng độ: tệp mô tả máy, hành trình trục quay và các từ lệnh trong chương trình.
- Vectơ `axis` của một trục quay cho biết phương của trục quay đó, và dấu của vectơ là chiều quay của nó: `[1, 0, 0]` nghĩa là giá trị A dương quay dao so với chi tiết quanh +X theo quy tắc bàn tay phải. Máy quay theo chiều ngược lại thì ghi `[-1, 0, 0]`, và bộ hậu xử lý Tormach đảo dấu các từ lệnh A cho máy đó.
- Các bộ hậu xử lý cho máy tiện (Fanuc Lathe, Tormach lathe) dùng X theo **đường kính**: từ lệnh X bằng hai lần bán kính tính từ trục quay của trục chính, trong mặt phẳng G18 (ZX).

## Lỗi thường gặp

- Một lược đồ (schema) hoặc script báo cho agent sai đơn vị của độ lệch bầu kẹp dao sẽ khiến bầu kẹp bị đặt sai 25.4 lần: các số của công cụ và MCP là milimét, bất kể tài liệu hiển thị gì.
- Tệp STL hoặc OBJ theo inch được nhập mà không kiểm tra kích thước (nhỏ hơn 25.4 lần).
- Đo gốc tọa độ Z từ sai vị trí, hoặc gắn nhãn `G55` cho một gá đặt trong khi `G55` của bộ điều khiển chưa hề được chạm dao lấy gốc.
- Đọc các số trong tệp mô tả máy là milimét trong khi tệp ghi `inch`.
- Đọc từ lệnh X của máy tiện là bán kính.
- Đọc một con số trong thông báo từ chối theo sai đơn vị: hãy kiểm tra đơn vị mà thông báo nêu.

Xem thêm [Gá đặt](@/guide/set-up/setups.md) và [Hậu xử lý](@/guide/check-and-post/posting.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

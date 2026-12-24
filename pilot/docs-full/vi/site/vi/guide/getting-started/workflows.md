+++
title = "Quy trình làm việc thường gặp"
description = "Hướng dẫn từng tác vụ, từ khỏa mặt một khối phôi đến chạy lại hậu xử lý cho một máy khác."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Các hướng dẫn thao tác ngắn, mỗi bài cho một tác vụ. Đây không phải tài liệu tham chiếu: mỗi bài đều liên kết đến trang giải thích chi tiết màn hình đó. Bài nào cũng kết thúc theo cùng một cách: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, rồi {{ <icon name="act-post" /> }} **Post**; bước cuối này từ chối và nêu rõ tên vấn đề nếu có điều gì không an toàn (xem [Đọc thông báo từ chối](@/guide/reference/refusals.md)). Hậu xử lý thành công không phải là sự bảo đảm; hãy đọc chương trình và chạy thử không cắt ([Hậu xử lý](@/guide/check-and-post/posting.md)).

Các công thức dùng một chi tiết mẫu: `testdata/models/Milling-test.step` trong kho mã nguồn, một mô hình STEP nhỏ. Bất kỳ chi tiết STEP nào của riêng bạn cũng dùng được như vậy.

Mọi công thức đều bắt đầu giống nhau: {{ <icon name="folder-open" /> }} **Model** để nhập chi tiết, {{ <icon name="tree-stock" /> }} **Stock** để mô tả khối phôi, {{ <icon name="tree-wcs" /> }} **Origin** để đặt gốc tọa độ phôi, {{ <icon name="tools" /> }} **Tools** > **New tool…** để tạo các dao ([Lần chạy đầu tiên](@/guide/getting-started/first-run.md)).

## Phay mặt đầu trên của phôi

1. Trên trang **Stock**, chọn Box và dùng **Fit to Models** để khối phôi bao phủ chi tiết. Trước tiên, Fit to Models áp dụng trục toạ độ phôi, hình dạng, vị trí và góc xoay mà bạn đã soạn trên trang, vì vậy bạn không cần nhấp Apply trước đó. Mỗi bề mặt của khối hộp có lượng dư riêng: hãy cho mặt trên phần vật liệu thêm mà bạn muốn phay bỏ.
2. Tạo một dao phay đầu phẳng hoặc dao phay mặt đầu trong **Tools** > **New tool…**, lớn hơn bề rộng lượt chạy dao mà bạn muốn.
3. Thêm **Face** trên thẻ **2D**. Nguyên công này cắt từ đỉnh phôi xuống đến đỉnh chi tiết, theo các bước 0.5 mm. Để thay đổi, dùng **Cut Z** và, trong **Levels**, dùng **Stepdown** trên **Heights**. Trên **Passes**, đặt **Stepover (Y spacing)**.
4. Nhấp **Generate**, rồi **Simulate**: dao phải quét sạch toàn bộ đỉnh phôi. **Deviate** hiển thị phần vật liệu còn sót lại.

Xem thêm: [Nguyên công](@/guide/operations/_index.md).

## Gia công vuông vức một khối phôi bằng hai lần gá đặt

1. Thiết lập mặt thứ nhất như trên: **Face**, rồi **Contour** quanh phía ngoài, chừa lại phần phôi bạn muốn giữ cho lượt chạy dao cuối.
2. Setup > **Setups** > **New setup**, với **Carry stock and WCS over** được đánh dấu. Lần gá đặt mới bắt đầu từ bản sao phôi và gốc tọa độ phôi của lần gá đặt thứ nhất.
3. Đặt lại phôi và gốc tọa độ phôi để mô tả khối đã lật (trang Settings của lần gá đặt có phần căn chỉnh, gồm cả các kiểu lật như **Flip over X**).
4. Trên trang Settings của lần gá đặt mới, đặt nguồn phôi là phần mà lần gá đặt thứ nhất để lại, để việc kiểm tra thấy được khối đã phay mặt đầu và gia công biên dạng.
5. Thêm **Face** để đạt chiều dày cuối cùng. **Generate**, **Simulate**.
6. **Post** ghi chương trình cho từng lần gá đặt. CamCraft từ chối phôi chuyển tiếp mà nó không thể kiểm tra được, chẳng hạn giữa các lần gá đặt trên các máy khác nhau.

Xem thêm: [Gá đặt](@/guide/set-up/setups.md).

## Phay hốc và chạy biên dạng cho chi tiết 2D

1. Nhập mô hình STEP và đặt phôi như trên.
2. Thêm **Pocket** trên thẻ **2D**. Trên **Geometry**, chọn bề mặt đáy của hốc hoặc vòng biên của nó trong khung nhìn (một cú nhấp chọn cả bề mặt).
3. Trên **Heights**, đặt **Bottom Z** tại đáy hốc và đặt **Stepdown** trong **Levels**. Trên **Passes**, đặt **Stepover** và **Stock to leave** để bước gia công thô chừa lại vật liệu cho lượt chạy dao tinh.
4. Nhấp **Generate**. Thêm một **Pocket** thứ hai hoặc một **Contour** trên cùng hình học đó với **Stock to leave** đặt bằng số không cho lượt chạy dao tinh, và thêm **Contour** quanh phía ngoài theo cách tương tự. Để gia công tinh thành bằng một dao duy nhất, bạn cũng có thể bật **Finish in this operation** trong **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** và **Spring passes**) thay vì thêm nguyên công thứ hai; hãy giữ nguyên công gia công thô và nguyên công tinh riêng biệt mỗi khi bạn cần dao khác, chiến lược vào dao khác hoặc một lượt chạy dao tinh **Pocket** riêng.
5. **Simulate** và **Deviate**; các nút **Frame gouge** và **Frame rest** đưa khung nhìn đến những vị trí tệ nhất.

## Khoan và taro một mảng lỗ

1. Thêm **Drill** trên thẻ **Drill**. Nhấp **Detect holes** để tìm các lỗ trong mô hình, hoặc tự chọn lỗ: nhấp **Pick holes** trên thẻ Geometry, rồi nhấp vào thành lỗ hoặc cạnh tròn của lỗ trong khung nhìn để thêm lỗ đó, và nhấp vào một lỗ trong danh sách để bỏ nó ra. Mỗi lần chọn là một bước hoàn tác. Các cú nhấp hoạt động trong chế độ chọn Models mặc định, và cú nhấp thứ hai của một lần nhấp đúp không bỏ lỗ ra lại. Nhấp **Stop picking holes** khi bạn đã chọn xong. Tiện lỗ (Bore) và ren (Thread) cũng có nút tương tự; qua MCP, `add_picked_hole` và `remove_picked_hole` làm việc tương tự.
2. Chọn chu trình (**Cycle**): khoan dấu tâm, khoan, khoan nhấp, khoan sâu hoặc taro. Với khoan nhấp, đặt **Peck depth**.
3. Thêm một nguyên công cho mỗi dao: trước tiên là mũi khoan dấu tâm, sau đó là mũi khoan, rồi mũi taro (hoặc một nguyên công **Thread** trên thẻ **2D** để gia công bằng dao phay ren).
4. **Generate** từng nguyên công, **Simulate**, rồi **Post**. Taro cứng cần một máy có khai báo hỗ trợ chức năng này; máy không có chức năng đó sẽ bị từ chối, kèm thông báo nêu đích danh.

## Vát mép và phá ba via các cạnh

1. Thêm **Chamfer** trên thẻ **2D** cho các cạnh bạn chọn, hoặc **Deburr** trên thẻ **3D** để vát nhẹ, làm mất độ sắc ở mọi cạnh.
2. Dùng dao vát mép hoặc dao phay đầu cầu nhỏ; đặt kích thước dao trong **Tools**.
3. **Generate**, rồi **Deviate** để kiểm tra phần vát nhẹ cạnh sắc so với mô hình.

## Gia công thô và tinh một bề mặt 3D

1. Thêm **Adaptive** trên thẻ **2D** hoặc một chiến lược gia công thô 3D trong **3D Pocket**, với **Stock to leave** trên **Passes** dành cho bước tinh.
2. Thêm **3D Finish** và chọn một chiến lược (song song, scallop, đường chạy dao theo mức Z không đổi, chạy dao tinh dọc theo góc trong và các chiến lược khác). Dùng dao phay đầu cầu.
3. Để gia công vét lượng dư, dùng thiết lập **Rest roughing** trên nguyên công gia công thô để nó gia công phần mà nguyên công trước để lại.
4. **Generate** từng nguyên công, **Simulate**, **Deviate**: trước tiên tìm chỗ lẹm dao, sau đó tìm phần vật liệu còn sót lại.

## Tiện một chi tiết đơn giản trên máy tiện

1. Nhấp nút chế độ máy bên cạnh các thẻ ribbon và chọn **Turning**. Ribbon lúc này có thêm thẻ **Turn**.
2. Đặt phôi là hình trụ và đặt gốc tọa độ phôi tại mâm cặp hoặc tại mặt đầu.
3. Thêm **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** và **Part** theo đúng thứ tự đó, mỗi nguyên công dùng dao riêng.
4. **Generate** từng nguyên công theo thứ tự, **Simulate**, rồi **Post** bằng bộ hậu xử lý Fanuc Lathe.

## Cắt chi tiết từ tấm

Trên máy router: làm theo hướng dẫn đầy đủ trong [Chi tiết router đầu tiên của bạn](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, góc `G54`, `Drill`, `2D Pocket` và `2D Contour` với các cầu vật liệu giữ chi tiết — **Tab count**, **Tab width** và **Tab height** trong **Passes** — cùng các ghi chú cho xưởng dùng router với RichAuto DSP A11).

Trên bàn cắt plasma: nhấp nút chế độ máy và chọn **Plasma cutting**, thêm một **Plasma Profile**, rồi đặt **Compensation** và **Direction** trên trang của nó. Tạo dao mỏ cắt với **Kerf width**; **Pierce height** nằm trên trang của nguyên công.

**Simulate** và **Post** như thường lệ.

## Xuất lại mã cho một công việc trên máy khác

1. Mở trang **Machine** của lần gá đặt và **Load machine (.mch)**, hoặc chọn một máy khác, sau đó chọn bộ hậu xử lý của máy đó trên trang **Post**.
2. Tạo lại các nguyên công đã lỗi thời (**Regenerate all stale**, hoặc **Generate** trên từng nguyên công).
3. **Post**. Đọc nội dung bị từ chối: thông báo từ chối do giới hạn máy nêu tên trục toạ độ hoặc thiết lập và giới hạn đó. Hãy sửa lần gá đặt, đừng sửa giới hạn.

## Sử dụng thư viện dao

**Tools** có thể xuất một thư viện (**Export library…**) và **Import library…** đọc lại thư viện đó, nhờ vậy dao được dùng lại cho nhiều công việc.

## Lưu cách bố trí bảng

Mở **View > Panels > Panel setups...** sau khi đã sắp xếp các bảng. Nhập một tên và chọn **Save current setup**. Chọn **Load** bên cạnh một cách bố trí đã lưu để khôi phục nó, hoặc **Delete** để xóa nó. **Reset layout** trở về cách bố trí mặc định.

Cách bố trí đã lưu giữ lại các bảng đang mở, kích thước các phần chia, thứ tự thẻ, thẻ đang hoạt động, các bảng đã thu gọn và vị trí các cửa sổ nổi.

Bạn không cần một thiết lập bảng đã lưu để giữ các bảng ở nơi bạn đã đặt. Khi CamCraft đóng, nó giữ cách bố trí tại thời điểm đó, và lần khởi động sau mở ra với cách bố trí ấy: khung Properties mà bạn đã chuyển sang trái, bên dưới Browser, vẫn nằm ở đó. **Open with the panels as they were at the last close** được bật theo mặc định. Tắt nó để khởi động với bố cục mặc định. Nếu đặt lại (**Reset layout**, hoặc **Reset to default** trong cửa sổ này) trước khi đóng thì lần khởi động sau sẽ có bố cục mặc định. Nếu không đọc được cách bố trí của lần đóng gần nhất, thiết lập bạn đã lưu hoặc nạp gần nhất được dùng, nếu không có thì dùng bố cục mặc định, và dòng trạng thái cho biết lý do.

Các thiết lập bảng là cài đặt ứng dụng nằm trong `panel-setups.json`, tách biệt với dự án. Việc nạp một cách bố trí làm thay đổi trạng thái hiển thị và không được ghi vào lịch sử hoàn tác.

## Chưa có

Việc nhập thư viện dao từ một hệ thống khác và chế độ máy router (hiện nay các cầu vật liệu giữ chi tiết đã hoạt động với nguyên công biên dạng Contour trên máy phay) không được mô tả ở đây vì chúng chưa có trên `main`.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

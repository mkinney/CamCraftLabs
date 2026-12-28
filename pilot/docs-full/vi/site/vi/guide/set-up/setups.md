+++
title = "Gá đặt"
description = "Phôi, gốc tọa độ phôi, máy, bộ hậu xử lý và đồ gá, theo từng gá đặt."
weight = 1
aliases = ["guide/setups/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Một gá đặt chứa phôi, gốc tọa độ phôi, máy, bộ hậu xử lý, đồ gá và dao cho một lần kẹp. **Create first setup** (Setup > Setups) biến phôi và gốc tọa độ phôi của tài liệu thành một gá đặt tường minh. **New setup** thêm một gá đặt khác. Một gá đặt trống không có máy được kế thừa sẽ dùng máy **Set as default** của Machines Library. Các nguyên công bị lỗi và bị tạm tắt (suppressed) vẫn được tính. **Issues** giải thích các giá trị mặc định bị bỏ qua hoặc bị từ chối trong khi gá đặt nằm trong dự án đang mở và chưa có máy.

## Gá đặt trong khung Browser

Mỗi gá đặt xuất hiện trong khung Browser. Nhấp vào dòng của chính gá đặt {{ <icon name="tree-setup" /> }} để mở trang **Settings** của nó: nó có phải là gá đặt đang hoạt động hay không, phôi của nó lấy từ đâu, chi tiết được căn chỉnh thế nào và nhãn WCS mà bộ hậu xử lý ghi ra. Bên dưới là các dòng của gá đặt:

- {{ <icon name="tree-wcs" /> }} **WCS:** gốc tọa độ phôi của gá đặt.
- {{ <icon name="tree-stock" /> }} **Stock:** phôi của gá đặt.
- {{ <icon name="tree-op-group" /> }} **Operations:** các nguyên công của gá đặt.
- {{ <icon name="tree-machine" /> }} **Machine:** máy của gá đặt. Gá đặt có thể dùng theo máy của tài liệu hoặc mang máy riêng. **Load machine (.mch)** nạp một tệp máy. Trong trình duyệt, tệp máy hoặc tệp bộ hậu xử lý mà bạn nạp chỉ tồn tại trong phiên làm việc và được đánh dấu **(this session)** trong các danh sách. Việc nạp một tệp có tên máy đã được dùng, nhưng nội dung khác, sẽ bị từ chối và bản gốc vẫn dùng được. Một tệp máy hoặc tệp bộ hậu xử lý đơn lẻ lớn hơn 32 MiB sẽ bị từ chối trước khi trình duyệt đọc nó. Trên máy quay phôi bằng trục quay, trang này còn ghi gốc tọa độ WCS của gá đặt tính từ tâm quay của trục quay, là giá trị mà bộ hậu xử lý cần: xem [Độ văng khi xoay phôi đến góc cố định (index swing)](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** bộ hậu xử lý mà gá đặt dùng để xuất: một bộ hậu xử lý tích hợp sẵn, hoặc **Load post (.cps)** cho script của riêng bạn.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** ê tô, kẹp và các đồ gá kẹp khác, được nhập vào hoặc đặt từ thư viện đồ gá. Xem [Gá kẹp và đồ gá](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** các dao mà nguyên công của gá đặt này sử dụng, theo thứ tự thay dao.

![Tổng quan gá đặt trong CamCraft, hiển thị cây Browser, chi tiết, đường bao phôi, gốc tọa độ phôi và các đường chạy dao 2D đã tạo](../../../images/guide/setup-overview.png)

## Nhóm trong khung Browser

Các mô hình có thể được sắp xếp thành các **nhóm mô hình** được lưu lại lâu dài trong khung Browser. Mỗi nhóm có một khóa cố định (`ModelGroup1`, `ModelGroup2`, ...) không bao giờ thay đổi và một nhãn hiển thị mà bạn có thể đổi tên. Một mô hình chỉ thuộc tối đa một nhóm, và nhóm không chứa hình học: nó không bao giờ là nguồn của một nguyên công, và không làm thay đổi phôi, mô phỏng hay kết quả xuất của bộ hậu xử lý.

Nhấp chuột phải vào một mô hình và, trong mục **Group**, chọn **Add to group…** (mục này đưa ra **New model group…** và các nhóm hiện có), **Move to group…** hoặc **Remove from group**. Nhấp chuột phải vào dòng của một nhóm để dùng **Rename**, **Add models…**, **Hide group** hoặc **Show group**, và **Delete group (keep models)**. Dòng nhóm mở trang Model Group; nó chọn nhóm chứ không chọn các thành viên. Nút mở rộng trên dòng dùng để hiện hoặc ẩn các thành viên. **Hide group** ẩn các thành viên trong khung nhìn, chồng thêm lên biểu tượng con mắt riêng của từng mô hình, nên mô hình mà bạn đã ẩn vẫn bị ẩn khi nhóm được hiện lại. Xóa một nhóm vẫn giữ lại các mô hình của nó, và hoàn tác việc xóa một mô hình sẽ đưa nó về đúng vị trí trong nhóm của nó.

Các nhóm được lưu trong tệp dự án, và tệp không có nhóm thì không thay đổi. Các công cụ MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` và `remove_model_from_group` làm những việc giống như khung Browser, mỗi công cụ là một bước hoàn tác. Biến đổi nhóm, sao chép nhóm, mảng nhóm và nhóm lồng nhau không có trong bản phát hành này.

<a id="place-a-dxf-profile"></a>

## Đặt một biên dạng DXF

Bản vẽ DXF là một biên dạng trên phôi của một gá đặt, không phải mô hình khối đặc. Hãy tạo phôi trước. Trên trang **Stock**, mở **DXF profiles** và chọn **Add DXF profile…**. Trong ứng dụng máy tính, bạn cũng có thể thả một tệp `.dxf` vào cửa sổ để nhập nó lên phôi của gá đặt đang hoạt động. Thao tác thả khi chưa có phôi sẽ bị từ chối: "make a stock first (Setup > Stock)" (hãy tạo phôi trước). Thao tác thả trên trình duyệt web bị từ chối; hãy dùng ứng dụng máy tính cho quy trình này.

Các lệnh tự động hóa `import_dxf` (MCP) và `cam.importDxf(path, { setup, units, join_tol, name })` (script) đặt nó lên mặt trên của phôi, tại gốc tọa độ của chính khối phôi (stock origin). Với phôi dạng hộp và hình trụ, gốc tọa độ đó là tâm XY. Phôi được di chuyển hoặc đổi kích thước sẽ mang theo biên dạng của nó.

Mỗi dòng biên dạng có **Profile X**, **Profile Y** và **Profile angle (deg)**. Chọn **Place profile** để áp dụng vị trí đặt, **Hide profile** hoặc **Show profile** để thay đổi khả năng hiển thị, hoặc **Delete profile** để xóa nó. Ví dụ, X 10 mm, Y 5 mm và góc 90 đặt bản vẽ cách 10 mm theo chiều ngang và 5 mm theo chiều dọc trên bề mặt phôi, xoay một phần tư vòng. Lệnh tự động hóa tương đương là `move_dxf_profile`. Biên dạng nằm trên bề mặt đó; nó không có chuyển động Z độc lập. Việc nhập, đặt vị trí và xóa đều hoàn tác được; việc ẩn chỉ là trạng thái hiển thị.

Bản vẽ không có đơn vị sẽ chờ tại **DXF units**, hiển thị chiều rộng và chiều cao của nó theo cả hai cách hiểu đơn vị. Chọn **Millimeters** hoặc **Inches** theo đơn vị mà bản vẽ được dự định dùng. **Cancel** không đặt gì cả; CamCraft không bao giờ đoán đơn vị. Tự động hóa từ chối việc nhập cho đến khi đơn vị được chỉ định. Hãy đọc bản tóm tắt nhập để biết các đối tượng DXF bị bỏ qua.

Hai lỗi bản vẽ không còn làm mất toàn bộ đường bao nữa. Đỉnh polyline bị lặp (một đoạn có chiều dài bằng không) được bỏ qua và được đếm trong bản tóm tắt nhập với tên "zero-length polyline segment", trong khi trước đây lỗi này khiến bản vẽ bị từ chối. Một đoạn thẳng hoặc cung có hai đầu nằm trong phạm vi dung sai nối thì riêng nó bị từ chối, thông báo nêu đích danh nó, và các đoạn lân cận chỉ nối với nhau ở nơi chính các đầu của chúng nằm trong phạm vi dung sai, nhờ đó phần còn lại của đường bao kín vẫn giữ được vòng của nó và khe hở rộng hơn vẫn để hở.

**Chỉnh sửa các chuỗi của một biên dạng.** Mỗi hàng biên dạng DXF hoặc SVG trên trang Stock (phôi) có hai thao tác, là cùng những lệnh hoàn tác được như các công cụ MCP. Đánh dấu chọn các chuỗi, nhập tên lớp đích rồi chọn **Move chains to layer**: nếu tên lớp là mới thì lớp đó được tạo ra. **Split into parts** tách biên dạng thành mỗi phần một biên dạng. Thông báo từ chối ("DXF profile chains not moved: ..." hoặc "DXF profile not split: ...") hiện trên trang và không thay đổi gì: ví dụ khi tên lớp để trống, không chuỗi nào được đánh dấu chọn, hoặc biên dạng chỉ có một phần.

Khi nhập DXF, các block được bung ra. Mỗi INSERT đặt các đoạn thẳng, cung, đường tròn, spline và elip của block tương ứng. Phép đặt có thể di chuyển, xoay, co giãn theo tỷ lệ và lấy đối xứng block, và có thể lặp lại block theo hàng và cột. Các block lồng nhau được đọc đến 8 cấp. Tỷ lệ không đều, cũng như spline và elip ở từng kích thước được đặt, trở thành các cung tiếp tuyến trong phạm vi 1 µm. Block chứa chính nó, block bị thiếu và quá nhiều bản sao đều bị từ chối, thông báo nêu đích danh. Tệp bị hỏng làm ẩn một bản ghi MPOLYGON hoặc bản ghi bề mặt 3D trong một phần (section) không có hình học sẽ bị từ chối, chứ không được đọc mà thiếu bản ghi đó.

**Các nguyên công được hỗ trợ:** 2D Contour (biên dạng), 2D Chamfer (vát mép), Trace và Engrave (khắc) có thể tạo đường chạy dao từ toàn bộ biên dạng hoặc từ các chuỗi hay lớp được chọn. Chamfer (vát mép) yêu cầu các chuỗi kín. 2D Pocket (phay hốc), 2D Adaptive (thích ứng) và 2D Offset yêu cầu chọn các chuỗi kín hoặc lớp, và từ chối dùng toàn bộ biên dạng làm nguồn. Slot (rãnh) và Trochoidal slot (rãnh phay trochoidal) yêu cầu chọn một chuỗi; Wire Contour yêu cầu chọn một chuỗi kín. Mỗi loại vẫn giữ các kiểm tra riêng về dao, phôi và hình học. Các loại khác từ chối tạo từ biên dạng, thông báo nêu đích danh loại đó. Xem [biên dạng DXF](@/guide/operations/operations-2d.md#dxf-profiles) để biết các giới hạn phay còn lại. Nguyên công 3D cần một mô hình khối đặc. Các chiều cao đỉnh mô hình và đáy mô hình không có giá trị đối với biên dạng; hãy dùng tham chiếu theo phôi hoặc tham chiếu cố định.

**Thay đổi tệp không tương thích ngược:** biên dạng yêu cầu định dạng dự án phiên bản 71 trở lên. Bản dựng chỉ đọc được phiên bản 70 trở về trước sẽ từ chối tệp mới hơn, thay vì mở gá đặt mà thiếu các biên dạng của nó. Hãy giữ một bản sao cũ khi bạn cần quay lại bản dựng cũ hơn.

## Chữ nhập vào dưới dạng hình đường bao

Chữ đường bao tạo ra các hình chữ cái kín theo một phông chữ **TrueType**. Nó khác với các nét đơn dùng để khắc chữ. Vòng bên trong của chữ cái, chẳng hạn lỗ trong chữ O, vẫn là lỗ. Các hình được lưu trong dự án dưới dạng một biên dạng trên mặt trên của phôi thuộc gá đặt; không cần phông chữ để mở lại biên dạng đó.

Hiện chưa có hộp thoại phông chữ đường bao hay bộ chọn phông chữ trên ứng dụng máy tính. Trước tiên hãy tạo phôi, sau đó dùng một [tác tử MCP](@/guide/automate/mcp.md) được kết nối với ứng dụng để gọi `insert_outline_text`. Ví dụ, các đối số công cụ dưới đây đặt đầu trái của đường cơ sở cách gốc tọa độ 10 mm theo chiều ngang và 5 mm theo chiều dọc trên mặt trên của phôi. Thay đường dẫn phông chữ bằng một tệp trên máy tính đang chạy CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` là chiều cao chữ hoa của phông chữ tính bằng mm, từ 0.5 đến 1000. `angle` xoay đường cơ sở ngược chiều kim đồng hồ, tính bằng độ, khi nhìn từ trên xuống. `letter_spacing` thêm khoảng cách tính bằng mm giữa các chữ cái. Hãy dùng tệp `.ttf` hoặc tệp `.otf` có đường bao TrueType. Đường bao CFF, bộ sưu tập phông chữ, ký tự bị thiếu, đường bao cắt nhau hoặc chạm nhau và văn bản trống đều bị từ chối, thông báo nêu đích danh. Gá đặt phải có phôi.

Kết quả xuất hiện cùng các **DXF profiles** khác trên trang Stock (phôi). Dùng **Profile X**, **Profile Y**, **Profile angle (deg)** và **Place profile** để di chuyển nó như mô tả ở trên. Thao tác chèn là một bước hoàn tác. Khi lưu dự án, các hình kín được giữ lại. Các nguyên công biên dạng được hỗ trợ và các giới hạn của chúng nêu ở trên cũng áp dụng cho chữ đường bao, kể cả quy tắc chồng lấn theo vùng lấy mẫu đối với 2D Chamfer (vát mép). Ví dụ, 2D Contour (biên dạng) có thể chạy theo đường bao của chữ cái, hoặc 2D Chamfer có thể bẻ cạnh vành kín của nó; cả hai nguyên công đều không coi đường bao là một chi tiết khối đặc, cũng không cho phép cắt vào chi tiết được giữ lại. 2D Pocket (phay hốc), Adaptive (thích ứng) hoặc Offset sẽ phay sạch các chuỗi kín được chọn của các chữ cái. Vòng bên trong của chữ cái (ví dụ trong "O") chỉ là đảo khi nó cũng được chọn.

## Chữ nhập vào để khắc

Nhập chữ trên trang nguyên công Engrave (khắc): xem [Engrave: Chữ nhập vào](../../operations/operations-2d/#typed-text). Trên trang **Stock**, trong nhóm biên dạng, **Add text…** mở cùng biểu mẫu đó. **Insert text** tạo một biên dạng có thể hoàn tác; hãy chọn nó làm **Source** của một nguyên công Engrave. Nút điều khiển này bị tắt khi gá đặt chưa có phôi, và văn bản bị từ chối vẫn nằm lại trong biểu mẫu để bạn sửa. Khi mở hoặc bắt đầu một dự án khác, bản nháp chữ bị xóa.

## Mô hình liên kết

Khi nhập mô hình từ tệp trên ứng dụng máy tính, một liên kết đến tệp nguồn đó được ghi lại. Khi tệp đó thay đổi, CamCraft nhập lại nó bằng lệnh nhập thông thường. Cách này giữ nguyên định danh của mô hình và làm các đường chạy dao phụ thuộc trở nên lỗi thời. Hãy tạo lại và kiểm tra công việc sau khi tệp nguồn thay đổi. Theo mặc định, không có gì được tự động tạo hay xuất mã (post). Việc nhập là một bước hoàn tác. Hoàn tác sẽ giữ mô hình cũ cho đến khi tệp thay đổi lần nữa. Nếu tệp bị thiếu hoặc không đọc được thì mô hình được giữ nguyên và sự cố được báo trên dòng trạng thái.

Để các đường chạy dao tự cập nhật theo mà không cần nhấp chuột, hãy bật **Regenerate toolpaths when a linked model changes** trên trang **Tools and import** của **Settings**. Tùy chọn này mặc định là tắt. Khi bật, CamCraft đợi đến khi tệp không thay đổi trong khoảng một giây, nhập lại nó, rồi tạo lại các nguyên công mà thay đổi đó đã làm thành Stale, giống như **Regenerate all stale**. Nguyên công đã ở trạng thái Stale từ trước khi có thay đổi được để lại cho bạn xử lý. Nguyên công không thể tạo lại sẽ giữ đường chạy dao cũ, vẫn ở trạng thái Stale và được nêu tên trên dòng trạng thái. Không có gì được xuất mã (post) hay lưu. Việc tạo lại là một bước hoàn tác riêng, sau bước nhập. Nếu tệp thay đổi trong khi đang tạo lại, CamCraft để quá trình đó chạy xong rồi mới nhập tệp và tạo lại lần nữa.

Mô hình từ tệp SolidCraft `.sc` giữ được các lựa chọn của nó qua lần nhập lại như vậy khi có thể. Lựa chọn bề mặt hoặc mảng (patch) đi theo bề mặt có cùng tên SolidCraft, và lựa chọn chuỗi cạnh đi theo chuỗi nằm giữa cùng các bề mặt được đặt tên ở mỗi bên. Một lựa chọn chỉ đi theo khi các tên không để lại nghi ngờ nào. Lựa chọn không thể đi theo sẽ giữ nguyên như cũ, báo cáo nhập lại nêu tên nó (ví dụ một cạnh được nêu là `edge 'F2:bottom | F2:side:a'`), nguyên công được báo là cần xem lại, và việc tạo đường chạy dao vẫn từ chối lựa chọn bị mất, thông báo nêu đích danh nó.

**Save As** vào một thư mục khác vẫn giữ mỗi liên kết tương đối trỏ đến cùng một tệp. Trước khi lưu, CamCraft ghi lại từng liên kết tương đối theo thư mục mới (`parts/x.stl` được lưu từ `old/` sang `new/` trở thành `../old/parts/x.stl`), thành một bước hoàn tác chỉ được đưa vào lịch sử khi việc lưu thành công. Nếu lưu thất bại, các liên kết được trả về như cũ. Các liên kết tuyệt đối và trường hợp lưu vào cùng thư mục thì không thay đổi, lần lưu đầu tiên của một dự án chưa từng được lưu cũng vậy. Liên kết không thể ghi dưới dạng tương đối (tệp trên ổ đĩa khác, hoặc thư mục không đọc được) sẽ trở thành đường dẫn tuyệt đối. Cửa sổ, lệnh script `cam.save` và lệnh MCP `save_project` đều làm như vậy, và dòng trạng thái cho biết đã ghi lại bao nhiêu liên kết.

Để ngừng cập nhật, nhấp chuột phải vào mô hình trong khung duyệt mô hình (browser) của ứng dụng và chọn **Unlink from** kèm theo tên tệp của nó. Hoàn tác sẽ khôi phục liên kết. Lệnh MCP `set_model_link` có thể liên kết đến một đường dẫn khác hoặc xóa liên kết. Tệp nguồn đã bị di chuyển cần một liên kết mới; trong cửa sổ hiện chưa có nút điều khiển Link to file. Xem [mở tệp từ dòng lệnh](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Gốc tọa độ phôi

Mỗi gá đặt sở hữu một hệ tọa độ làm việc {{ <icon name="tree-wcs" /> }}. G54 đến G59 chỉ là nhãn mà bộ hậu xử lý ghi cho nó. Các chiều cao được đo từ gốc tọa độ phôi sẽ đọc gốc tọa độ phôi của gá đặt.

Trên trang WCS, **Pick markers in viewport** chấp nhận các điểm đánh dấu trên khối hộp, các góc chi tiết và tâm của các cạnh tròn. Khi các điểm chồng lên nhau, điểm đánh dấu trên khối hộp được ưu tiên. Nhấp vào một góc chi tiết sẽ đặt gốc tọa độ tại đó; cạnh tròn thì cung cấp tâm của nó.

Trên gá đặt phay, trang WCS vô hiệu hóa **Tilt about X (roll)**, **Tilt about Y (pitch)** và các nút **Turn X+**, **Turn X-**, **Turn Y+** và **Turn Y-**, vì phay cắt dọc theo trục Z của máy và việc tạo đường chạy dao từ chối gốc tọa độ phôi bị nghiêng lệch khỏi Z. Một gợi ý chỉ đến **Part alignment** trên trang Setup, chức năng này xoay chi tiết thay vào đó. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** và **Level** vẫn hoạt động. Một giá trị đã nhập được áp dụng khi bạn rời ô của nó, thành một bước hoàn tác. Trên máy tiện, các ô nghiêng và cả sáu nút xoay vẫn hoạt động. Nếu một gốc tọa độ phôi phay hiện có đã bị nghiêng, trang sẽ cảnh báo rằng việc tạo đường chạy dao sẽ từ chối nó: hãy nhấp **Level**, rồi xoay chi tiết bằng Part alignment.

Các điều khiển căn chỉnh của gá đặt có thể căn chỉnh chi tiết theo các bề mặt, đường trục, ba điểm hoặc thành trụ. Với hình trụ, hãy chọn **Pick wall**, chọn thành cong của nó, chọn trục toạ độ đích cùng góc hoặc đảo chiều (tùy chọn), rồi chọn **Apply cylinder**. **Place origin** có thể dùng hộp phôi, hộp mô hình hoặc đỉnh đã chọn mà vẫn giữ nguyên góc xoay của WCS. Các thay đổi này có thể hoàn tác. MCP cũng cung cấp chính các lệnh hình trụ và gốc tọa độ đó.

Khi một trục toạ độ của điểm gốc phôi bị đảo chiều, trang WCS hiển thị thông báo từ chối của bộ hậu xử lý đối với việc đảo chiều đó nếu bộ hậu xử lý từ chối nó. Trang chỉ thông báo chương trình bị lật đối xứng gương khi bộ hậu xử lý cho phép đảo chiều. Khi không có trục toạ độ nào bị đảo chiều, trang không hiển thị ghi chú đảo chiều.

Các nguyên công mặt đầu (Face), biên dạng (Contour), phay hốc (Pocket) và 2D Adaptive (thích ứng) có thể tạo đường chạy dao cho các feature đã chọn trong một gá đặt phay đã căn chỉnh. **3D Pocket**, **3D Adaptive** và **3D Finish** cũng hoạt động ở đó, kể cả các điều khiển vùng gia công và đường biên đã chọn trong hệ tọa độ của gá đặt. Các điều khiển vùng bổ sung trên các loại 2D, việc nghiêng kết hợp với các lựa chọn và các loại nguyên công chưa được kiểm chứng vẫn nhận thông báo từ chối nêu đích danh. Hãy giữ mỗi lựa chọn đi cùng gá đặt dự định của nó; thay đổi căn chỉnh sẽ làm các đường chạy dao bị ảnh hưởng trở nên lỗi thời.

<a id="carrying-stock-to-the-next-setup"></a>

## Chuyển phôi sang gá đặt tiếp theo

**New setup** khi đã đánh dấu chọn **Carry stock and WCS over** sẽ bắt đầu gá đặt mới từ một bản sao phôi và vị trí điểm gốc phôi của gá đặt đang hoạt động; hãy đặt lại bản sao để mô tả cách chi tiết được kẹp lại.

Bản sao chỉ được tạo một lần. Nếu sau đó phôi của gá đặt đầu tiên được làm lớn hơn mà gá đặt mới vẫn dùng bản sao riêng chưa chỉnh sửa của nó, việc xuất hậu xử lý bị chặn: thông báo nêu tên cả hai gá đặt và cho biết phôi lớn hơn nhô ra ngoài bản sao bao xa. Hãy đặt lại phôi của gá đặt mới, hoặc để nó lấy phần mà gá đặt trước đó để lại. Bản sao của một bản sao được so sánh với phôi đầu tiên mà nó bắt nguồn. Phôi do chính bạn đặt thì không được so sánh.

Trên trang Settings của bất kỳ gá đặt nào sau gá đặt đầu tiên, nguồn phôi có thể được chọn là phần mà gá đặt trước nó để lại. Khi đó việc kiểm tra kết quả cắt, gia công vét lượng dư và kiểm tra đồ gá của gá đặt đó sẽ tính theo vật liệu mà gá đặt trước để lại, không phải phôi thô. CamCraft từ chối lựa chọn đó, kèm thông báo nêu đích danh nó, khi không thể kiểm chứng việc chuyển phôi, ví dụ giữa các gá đặt trên các máy khác nhau.

Gá đặt xoay nghiêng sang bên (side-on) có thể mang phôi trước đó qua bất kỳ phép xoay nào quanh X, Y hoặc Z, không chỉ một phần tư vòng (90 độ): góc nghiêng 30 độ của bàn xoay nghiêng đỡ hai đầu và phép xoay xiên cũng chuyển được. Những trường hợp vẫn bị từ chối, kèm thông báo nêu đích danh, là chuyển phôi giữa các gá đặt trên các máy khác nhau, phép xoay làm chi tiết bị lật đối xứng gương, chuyển phôi trên máy không phải máy phay, và phép xoay nghiêng trên phôi do bộ máy trường (field engine) lưu giữ. Khi chuyển phôi side-on, mô phỏng cột giữ một bao ngoài (hull) an toàn: nó có thể giữ lại vật liệu dư, nhưng không bao giờ loại bỏ vật liệu chỉ vì gá đặt đã xoay. Hãy đọc ghi chú chuyển phôi trong báo cáo kiểm tra.

Khi lịch sử cắt quá lớn để đọc chính xác (số cột nhân với số lần cắt vượt quá mười triệu), như sau khi gia công thô toàn mô hình, gá đặt side-on được chuyển phôi dưới dạng bao ngoài cột (column hull) chứ không bị từ chối. Bao ngoài không bao giờ nhỏ hơn thân khối và lớn hơn nhiều nhất một ô trên bề mặt đã xoay, còn các lần cắt sau phép xoay được ghi vào các cột. Gá đặt tiếp theo không còn được đánh giá theo khối phôi thô, nên các kiểm tra đầu kẹp dao và chuôi dao của nó không coi phôi chưa cắt là chi tiết. Mọi lý do từ chối khác của phép đọc chính xác, chẳng hạn hình học không hữu hạn, vẫn bị từ chối kèm thông báo nêu đích danh.

Phôi hình hộp còn giữ lịch sử cắt cũng giữ lại các thành và hốc đã gia công qua một phép xoay side-on, dù có phải một phần tư vòng hay không, chứ không chỉ giữ chiều cao các cột. Việc chuyển phôi giữ hình học quét của dao và đọc các khoảng vật liệu riêng biệt dọc theo các cột mới, và các lần cắt, lần xén phôi và phép xoay sau đó đều giữ chúng. Kiểm tra đồ gá dùng các khoảng đó, nên đồ gá có thể chạm vào thành đã gia công xong hoặc nằm trong hốc mà không báo va chạm sai. Lần cắt sau đó xuyên vào chi tiết vẫn bị phát hiện.

Kết luận vẫn giữ lại vết cắt lẹm dao trước phép xoay, ngay cả khi bao ngoài đó che khuất nó trong góc nhìn mới. Trước khi giữ lại các vết lẹm dao, nó trừ ra các vát mép, phá ba via và khắc dấu đã khai báo của gá đặt vừa rời đi, kể cả khi gá đặt tiếp theo bắt đầu từ một khối phôi mới. Vết cắt sâu hơn phần vát mép, phá ba via hoặc khắc dấu đã khai báo vẫn là lẹm dao; gá đặt sau không thể xóa nó.

## Chỉ là phôi thô

Phôi tạo từ mô hình có thể là vật đúc hoặc phôi mà ngay khi đưa vào đã nằm thấp hơn chi tiết. Đánh dấu chọn **The source model is raw stock only (not judged as the part)** trên trang Stock khi mô hình nguồn là phôi đó và chi tiết hoàn thiện là một mô hình riêng. Khi đó kiểm tra lẹm dao của bộ hậu xử lý không đánh giá mô hình nguồn là chi tiết. Một nguyên công gia công mô hình nguồn sẽ đánh giá nó trở lại. CamCraft thông báo nêu đích danh khi một dấu chọn không còn khớp với mô hình của nó.

Khi đã bật dấu chọn, phôi mà ở các chiều cao đầu vào đã thấp hơn chi tiết vẫn chặn việc xuất hậu xử lý, như một lỗi lẹm dao. Để chấp nhận phôi đó trong phiên làm việc, hãy xác nhận các phần thiếu hụt kế thừa: khi đó bộ hậu xử lý so sánh phôi nó nhận được với phôi mà chương trình để lại, trên cùng lưới mô phỏng, và ghi chú số ô vẫn ở chiều cao đầu vào, độ sâu lớn nhất và vị trí của nó. Phần thiếu hụt mới hoặc sâu hơn vẫn chặn việc xuất hậu xử lý. Có thể xác nhận qua MCP: `set_raw_stock_only` với `report_inherited_deficits`. Xác nhận chỉ có hiệu lực trong phiên làm việc; mở dự án sẽ xóa xác nhận và giữ dấu chọn.

Việc xác nhận có phạm vi hẹp. Nó chỉ báo cáo các phần thiếu hụt không thay đổi cho một gá đặt thẳng đứng trên bộ máy phôi dạng cột. Nó không gỡ bỏ chúng trong các trường hợp sau:

- lượt duyệt phôi trải qua nhiều hơn một gá đặt;
- một nguyên công đã lập dùng dao cắt undercut;
- chương trình có mỏ cắt: mỏ cắt loại bỏ vật liệu mà mô hình phôi dạng cột không bao giờ thấy;
- đầu dò chạm chạy trong một gá đặt khác.

Chương trình cắt dây không bao giờ đọc ghi chú này. Mô phỏng phôi từ chối đường cắt dây trong mọi trường hợp và nêu tên các quy luật của dây, vì chính các quy luật của dây kiểm chứng nó.

Chương trình chỉ gồm đầu dò chạm hoặc mỏ cắt thì không cắt gì cả, nên các nguyên công của nó không đánh giá phôi nào. Lượt duyệt phôi đánh giá chương trình đó, và bộ hậu xử lý từ chối nó, kèm thông báo nêu đích danh, khi lượt duyệt không thể chuyển phôi của nó qua các gá đặt.

Ngoài phạm vi đó, kiểm tra lẹm dao đầy đủ vẫn giữ nguyên hiệu lực.

## Gá đặt có hướng dẫn: Gá đặt mới

Trên trang **Setups** (**Setup > Setups**), nhấp **Guided setup…** để mở cửa sổ **Gá đặt có hướng dẫn: Gá đặt mới**. Cửa sổ đi qua bốn bước (hoặc hai bước khi **Set stock and WCS now** tắt), rồi tạo và kích hoạt gá đặt mới trong một bước hoàn tác:

1. **Machine**: chọn **Machine** và **Post processor** cho gá đặt này mà không thay đổi máy của tài liệu hay bất kỳ gá đặt nào khác. Danh sách **Post processor** chứa các bộ hậu xử lý phục vụ máy đã chọn và bắt đầu bằng bộ hậu xử lý riêng của tệp mô tả máy (khi đó là bộ hậu xử lý tích hợp sẵn, phục vụ máy đó và khác với bộ hậu xử lý của tài liệu). Bỏ chọn **Set stock and WCS now** (mặc định bật) để bỏ qua các trang Stock và Work origin: khi đó gá đặt dùng các giá trị mặc định, và khối phôi hoặc gốc tọa độ đã nhập trước đó không được áp dụng.
2. **Stock**: đánh dấu chọn **Replace stock with a block** (gá đặt đầu tiên) hoặc **Define a block** (gá đặt sau) để đặt một khối phôi thẳng hàng với các trục toạ độ theo **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** và **Bottom Z**.
3. **Work origin**: đánh dấu chọn **Place the origin at XYZ** để đặt **Origin X**, **Origin Y** và **Origin Z** trong khi giữ nguyên hướng hiện có (dùng trình chỉnh sửa thông thường để chọn trong khung nhìn hoặc thay đổi hướng).
4. **Review**: kiểm tra phần tóm tắt gá đặt trước khi nhấn **Finish**. Khi tạo gá đặt đầu tiên mà đang có các nguyên công chưa được gán, hãy đánh dấu chọn **I understand these changes affect unassigned operations** để tiếp tục.

Cửa sổ hướng dẫn giữ chiều cao phần thân và vùng trạng thái cố định để **Back**, **Next**, **Finish** và **Cancel** luôn nằm trên một hàng. Mọi lý do khiến bạn không thể tiếp tục được hiển thị dưới dạng gợi ý đơn giản, không phải lỗi, và **Next** và **Finish** là các nút chính. Phần hướng dẫn của công cụ MCP không đặt bộ hậu xử lý.

<a id="machines"></a>

## Máy

Nút không gian làm việc trên nhóm Setup gắn một máy tích hợp sẵn cho Phay, Tiện, Tiện phay (máy tiện phay), Cắt plasma, Cắt dây EDM, EDM xung định hình hoặc Cắt laser, và thanh ribbon chỉ hiển thị các nguyên công mà máy đó chạy được. Máy tiện phay là máy tiện có đầu dao động lực (live tooling), không phải là tiện trên máy phay: xem [Máy tiện phay](@/guide/check-and-post/machines.md#mill-turn). CamCraft cũng cung cấp sẵn tệp mô tả máy cho một số máy phay Tormach. Cửa sổ **Machines**, mở từ nút Machine của một gá đặt trong Browser, dùng để chọn và chỉnh sửa máy. Trang **Library** của nó duyệt, kiểm tra hợp lệ và chỉnh sửa các tệp mô tả máy `.mch`. Xem [Các loại máy](@/guide/check-and-post/machines.md) để biết mỗi loại cho phép những gì.

Cửa sổ **Machines** có hai trang: **This setup** và **Library**. Cửa sổ mở ở trang **This setup**. Trang Library có một ô tìm kiếm và các nút nguồn **All**, **Shipped**, **My machines**, **In project** và **Favourites**. Bảng bên dưới các nút có một nhóm cho mỗi loại máy: máy phay, máy tiện, máy tiện phay, Plasma, cắt tia nước, Laser, cắt dây EDM và xung định hình EDM. **My machines** liệt kê các tệp mô tả máy mà bạn đã thêm. Tệp mô tả máy mà bạn thêm (tạo mới, sao chép, nhập) được gắn một ngôi sao, và bạn có thể bỏ ngôi sao đó. **Favourites** liệt kê các máy có gắn sao; trang mở ở mục này khi có máy được gắn sao, nếu không thì mở ở **All**. Máy mà gá đặt đang dùng vẫn nằm trong danh sách ở mọi nút. Khi tìm kiếm hoặc bấm một nút nguồn, mọi nhóm có kết quả đều được mở ra. Thẻ chi tiết hiển thị các thuộc tính của máy đang chọn. **New...** ở chân cửa sổ liệt kê các loại máy và tạo một tệp mô tả máy mới thuộc loại đó. Chân cửa sổ luôn hiển thị khi bạn cuộn bảng hoặc thẻ.

Bấm một lần sẽ chọn một máy để xem, và không thay đổi gá đặt. Danh sách **Use for** ở đầu trang cho biết tên gá đặt đang hoạt động, và nút ở chân cửa sổ ghi **Use for <setup>** kèm tên đó. Bấm nút này, hoặc bấm đúp vào một dòng hợp lệ, chưa được lắp trong bảng, để gán máy đã chọn cho gá đặt đang hoạt động trong một bước hoàn tác (Ctrl+Z hoặc Cmd+Z khôi phục máy trước đó). Cửa sổ có thể hiển thị một gá đặt không phải là gá đặt đang hoạt động. Khi đó trang Library ghi `<setup> is not the active setup`, còn nút và thao tác bấm đúp vẫn ghi vào máy của gá đặt đang hoạt động. Nếu máy đã chọn đã được lắp rồi, nút bị tắt và `Cannot assign:` cho biết điều đó. Máy không vượt qua kiểm tra hợp lệ hiển thị `Cannot assign - fails validation`; các lý do từ chối nó là các dòng trong Issues.

Danh sách máy, danh sách đầu kẹp dao của cửa sổ thư viện dao, các danh sách vật liệu của các dòng thông số cắt và các danh sách dao nguồn, đầu kẹp dao nguồn của trình hướng dẫn dao đều có một ô nhập chữ ở đầu danh sách đang mở. Khi gõ chữ, các mục được lọc (không phân biệt chữ hoa chữ thường, khớp với bất kỳ đoạn nào của tên); các phím mũi tên dùng để di chuyển, Enter để chọn và Escape để đóng danh sách và giữ giá trị cũ.

Tệp mô tả máy nêu các thông số như đường chạy của trục toạ độ, dải tốc độ trục chính và khả năng hỗ trợ ta rô cứng. CamCraft kiểm tra chương trình theo các thông số mà máy đang lắp nêu ra trước khi xuất mã G. Tệp mô tả máy không bảo đảm rằng máy thật chạy an toàn: hãy đối chiếu các con số trong tệp với sổ tay máy của bạn.

## Các gá đặt trên những máy khác nhau

Các gá đặt có thể nằm trên những máy hoặc bộ hậu xử lý khác nhau. Mỗi nhóm như vậy được tạo đường chạy dao trên máy riêng của nó, và Post ghi một tệp NC cho mỗi cặp máy và bộ hậu xử lý, mỗi tệp được kiểm tra theo máy riêng của nó.

<a id="setup-sheets"></a>

## Phiếu gia công

Trang Setups liệt kê các dao của từng gá đặt theo thứ tự thay dao, kèm chiều dài cắt, chiều dài chạy dao nhanh và thời gian ước tính. **Export setup sheets…** ghi một trang văn bản cho mỗi gá đặt. Việc xuất mã G (post) không ghi các trang này.

Mỗi nguyên công đã tạo đường chạy dao cũng hiển thị thời gian ước tính riêng: trên dòng của nó trong Browser ("est 2:06"), trên dải trạng thái của trang Properties của nó, và trên dòng của nó bên dưới dao tương ứng trong Tool list, với thời gian cắt và thời gian chạy dao nhanh tách riêng (thời gian cắt bao gồm các thời gian dừng của chu trình). Nguyên công đã cũ, bị lỗi, bị chặn hoặc chưa từng được tạo không hiển thị thời gian ("stale" hoặc "-"), không bao giờ hiển thị 0. Mỗi dòng dao của Tool list là tổng các nguyên công của dao đó cộng thêm 20 s cho mỗi lần nạp dao, được hiển thị thành một dòng "tool change" riêng. Khi một nguyên công đã cũ, đường chạy dao cũ của nó vẫn được tính trong dòng dao, nên các dòng nguyên công cộng lại không bằng dòng dao cho đến khi bạn tạo lại nguyên công đó. Qua MCP, `get_job` cung cấp `est_s`, `est_cut_s` và `est_rapid_s` tính bằng giây cho mỗi nguyên công còn hiện hành.

Bên dưới dòng của nguyên công có bật **Entry positions (pre-drilled)**, phiếu yêu cầu người vận hành khoan các lỗ vào dao trước. Khi đường chạy dao còn hiện hành và đi xuống theo các lỗ đã khoan, phiếu liệt kê từng điểm vào dao: vị trí của nó, Z thấp nhất của lần ăn dao dọc trục tại đó, đường kính mũi khoan, cùng tên và dao của nguyên công Drill. Nếu đường chạy dao không đi xuống lỗ đã khoan nào (ví dụ mũi khoan quá nhỏ), phiếu cho biết điều đó và cho biết cách vào dao của nguyên công vẫn giữ nguyên. Nếu đường chạy dao không còn hiện hành, phiếu cho biết các vị trí vào dao chưa xác định: hãy tạo lại nguyên công. Các vị trí này là những nơi một đoạn hạ dao thẳng theo lượng chạy dao của nguyên công trùng với một đoạn như vậy của một nguyên công Drill trước đó trong cùng gá đặt, trong phạm vi 0.001 mm. Nguyên công không bật tùy chọn này thì không in gì cả.

Để biết mỗi con số dùng đơn vị và gốc tọa độ nào, xem [Đơn vị và hệ tọa độ](@/guide/reference/units-and-coordinates.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

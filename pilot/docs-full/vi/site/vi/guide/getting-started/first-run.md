+++
title = "Lần chạy đầu tiên"
description = "Cửa sổ, ribbon và đường chạy dao đầu tiên."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

## Dùng thử trên trình duyệt trước

Khi bản phát hành của trang này có phiên bản chạy trên trình duyệt, [CamCraft trên trình duyệt](@/app.md) sẽ mở phiên bản đó mà không cần cài đặt gì (cần trình duyệt có WebGL2: Chrome, Firefox, Edge hoặc Safari bản hiện hành), để bạn có thể xem qua cửa sổ được mô tả bên dưới; nếu không có, trang đó sẽ cho biết, và trang chủ cũng cho biết là có hay không. Phiên bản trình duyệt mở mô hình hoặc dự án bằng hộp chọn tệp của trình duyệt. Save và Save As tải dự án về. Post tải chương trình về khi Output được đặt là một chương trình gộp duy nhất; tùy chọn mỗi nguyên công một tệp bị từ chối. Phiếu công nghệ, danh sách dao, tệp STL của phôi sau gia công và bản xuất thư viện dao cũng được tải về dưới dạng tệp. Các lệnh về tệp cần một thư mục hoặc một hộp chọn mà trình duyệt chưa có (tệp gần đây, tệp giao diện, tệp đồ gá và thư viện đồ gá, cùng một vài kiểu xuất như tệp kiểm tra Agie, DXF biên dạng và tệp đầu kẹp dao) thì bị làm mờ, hoặc bị từ chối kèm lý do trên dòng trạng thái. Để làm việc thực tế, hãy cài đặt [bản cho máy tính để bàn](@/guide/getting-started/install.md).

## Cửa sổ

Các phím tắt trên trang này được viết với Ctrl. Trên macOS, hãy nhấn Cmd thay cho Ctrl (Cmd+N, Cmd+O, v.v.): CamCraft gán chúng cho phím command trên hệ đó.

- **Thanh ứng dụng** là dải màu tối ở trên cùng. Bên trái có tên CamCraft và các menu **File**, **Edit**, **View**, **Operations**, **Window** và **Help**; tiếp theo là các thao tác nhanh **Save**, **Undo** và **Redo**, nút **Home** (trang bắt đầu, xem bên dưới) và một tab cho tài liệu đang mở kèm nút đóng. Bên phải là **Donate**, **Feedback**, **Help** và **Settings**. Mỗi menu được tạo từ cùng một bảng lệnh với ribbon, nên mỗi lệnh chỉ nằm trên một menu, và hàng nào mở hộp thoại thì kết thúc bằng "…". **Operations** liệt kê Setups, Stock và Origin, một menu con cho mỗi nhóm nguyên công, Generate, cùng Simulate, Paths và Deviate. **View** có menu con **Panels** (hiện hoặc ẩn các khung browser, properties, machines và AI Chat, các cách bố trí khung, đặt lại bố cục) và menu con **Theme** (các giao diện, **Browse…** và các chế độ cho người rối loạn sắc giác). Khi cửa sổ quá hẹp, các menu không đủ chỗ sẽ được chuyển vào menu **More**.
- **Ribbon** là một thẻ nằm dưới thanh ứng dụng. Các tab của nó theo thứ tự công việc: **Setup**, mỗi nhóm nguyên công mà máy chạy được có một tab, **Simulate** và **Post**. Máy phay có Setup, 2D, 3D, Drill, Multi-axis, Simulate và Post; máy tiện có Setup, Drill, Turn, Simulate và Post. Khi mở một nguyên công, tab của nhóm chứa nó được chọn. Mỗi cụm có tên nằm dưới các nút của cụm (trên tab Setup là File, Setup, Edit và View; trên tab của nhóm nguyên công là Create, Toolpath, Inspect và Output; trên Simulate là Playback, Stock và View; trên Post là Output và File). Nhấp vào tên một cụm để mở menu gồm tất cả lệnh của cụm đó. Trong cửa sổ cao ít nhất 800 điểm, các nút có nhãn; trong cửa sổ thấp hơn, hàng chỉ hiện biểu tượng, và chú giải của mỗi nút cho biết lệnh của nó. Trong cửa sổ hẹp, các nút thu hẹp lại, sau đó một cụm gộp thành một nút, rồi chuyển vào menu **»** ở cuối hàng; không lệnh nào bị bỏ. Phím Left và Right di chuyển giữa các tab.
  - **Setup:** cụm File có {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (nhập mô hình, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (mở dự án, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) và **Save As** (Ctrl+Shift+S). Cụm Setup có {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (gốc tọa độ phôi) và {{ <icon name="tools" /> }} **Tools**. Cụm Edit có **Undo** (Ctrl+Z) và **Redo** (Ctrl+Y). Cụm View có **Panels** và **Theme**. **Panels** hiện hoặc ẩn Browser, Properties, Machines và AI Chat. **Panel setups...** lưu các cách sắp xếp khung; **Reset layout** khôi phục bố cục mặc định.
  - **Chế độ máy** (Phay, Tiện, Phay-tiện) là một nút nằm bên trái hàng tab. Nhấp vào nút, rồi nhấp một hàng, để chuyển không gian làm việc.
  - **Các tab nguyên công** tùy thuộc vào chế độ máy. Chế độ phay có **2D**, **3D**, **Drill** và **Multi-axis**; máy tiện có **Turn**. Cụm Create liệt kê các nguyên công. Nhấp chuột phải vào một nguyên công để ghim nó (tối đa bốn mục ghim). Cụm Toolpath có {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) và **Delete**. Inspect có {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) và {{ <icon name="act-frame-all" /> }} **Frame** (F). Output có **Post** (Ctrl+P).
  - Tab của một nhóm nguyên công hiển thị các nguyên công của nó trên một hàng. Nếu tab quá hẹp, các mục cuối được gộp vào sau nút **More**, nút này liệt kê tất cả chúng. Nguyên công bị làm mờ cho biết lý do trong chú giải của nó.
  - **Simulate:** chạy mô phỏng đường chạy dao bằng **Simulate**, so sánh phôi sau gia công bằng **Deviate**, hiện **Paths**, hoặc dùng **Frame** để đưa toàn cảnh vào khung nhìn.
  - **Post:** {{ <icon name="act-post" /> }} **Post** ghi ra chương trình; **Save** và **Save As** lưu dự án.
  - **Search commands** là ô nằm ở đầu bên phải của hàng tab. Nhấn **S** (khi không có ô văn bản nào đang nhận bàn phím) hoặc nhấp vào ô, gõ một phần của tên lệnh, tab, cụm hoặc đường dẫn menu, rồi nhấn Enter hoặc nhấp vào một hàng để chạy lệnh, dù lệnh nằm trên tab nào. Lệnh hiện không chạy được thì được liệt kê ở dạng làm mờ.
  - **Fold** thu ribbon lại chỉ còn hàng tab, để vùng nhìn có thêm chỗ của hàng lệnh; **Open** đưa ribbon trở lại. CamCraft ghi nhớ lựa chọn này cho lần khởi động sau.
- **Khung Browser** liệt kê nội dung tài liệu: các mô hình {{ <icon name="tree-part" /> }}, các gá đặt {{ <icon name="tree-setup" /> }} cùng phôi {{ <icon name="tree-stock" /> }}, máy {{ <icon name="tree-machine" /> }}, post {{ <icon name="act-post" /> }}, đồ gá {{ <icon name="tree-fixture" /> }} và dao {{ <icon name="tools" /> }} của chúng, và các nguyên công {{ <icon name="tree-op-group" /> }}.
  - Mỗi hàng nguyên công có một từ chỉ trạng thái: **current**, **never** (chưa được tạo lần nào), **stale**, **review**, **refused** (bộ hậu xử lý từ chối nó) hoặc **blocked**. Hàng không có vấn đề hoặc hàng có lưu ý hiển thị từ trạng thái ở cuối hàng; hàng stale hoặc review, hoặc hàng có cảnh báo, còn mang thêm dấu cảnh báo. Hàng bị từ chối hoặc bị chặn, hoặc hàng tạo đường chạy dao thất bại, mang dấu lỗi và một nút "Show ... in Issues" (kèm tên nguyên công) thay cho từ trạng thái. Nút này mở thẻ Issues tại hàng của nó, nơi nêu lý do. Văn bản hiện khi rê chuột bắt đầu bằng từ trạng thái và loại nguyên công, và chứa các cảnh báo của hàng.
  - Các hàng thu gọn bằng mũi tên của chúng, và biểu tượng con mắt trên một hàng dùng để ẩn hoặc hiện hàng đó. Nút chọn tròn trên hàng gá đặt làm cho gá đặt đó thành gá đặt đang hoạt động. Kéo một nguyên công để đổi thứ tự trong chương trình: thả vào 30 phần trăm phía trên của một hàng sẽ đặt nguyên công trước hàng đó, còn thả vào phần còn lại sẽ đặt nó sau hàng đó.
  - Bàn phím dùng được trong cây: các phím mũi tên di chuyển qua các hàng, phím Left và Right thu gọn và mở rộng, phím Enter mở một hàng giống như khi nhấp chuột, còn F2 đổi tên một nhóm mô hình.
  - Các dao của tài liệu thuộc về cửa sổ **Tool library** - mở từ ô Tools trên ribbon, hoặc từ menu View của Browser này: cửa sổ liệt kê mọi dao và cho phép mở, sửa và xóa từng dao. Bên dưới một gá đặt, **Tools in this setup** liệt kê các dao mà các nguyên công của gá đặt đó sử dụng, kèm số hiệu dao.
  - Hàng Machine hiển thị **not set** kèm dấu cảnh báo khi gá đặt chưa có máy; nhấp vào sẽ mở trang máy.
  - Khi chương trình chưa có nguyên công nào, một gợi ý ở cuối trình duyệt hiển thị "Setup first: machine, stock and work zero, then the operations in program order." (Trước tiên là gá đặt: máy, phôi và gốc tọa độ phôi, sau đó là các nguyên công theo thứ tự trong chương trình.)
  - Cùng một trạng thái, số cảnh báo và số lần bị bộ hậu xử lý từ chối được hiển thị trong dải Properties, các nhãn dạng viên thuốc, hàng trong trình duyệt và dòng trạng thái. Nguyên công bị bộ hậu xử lý từ chối không bao giờ hiển thị "OK" hoặc "up to date" (đã cập nhật).
- **Ngăn thuộc tính** hiển thị trang của bất cứ thứ gì bạn đã chọn. Với một dao, ngăn này hiển thị các thiết lập của dao đó; việc duyệt thư viện dao được thực hiện trong cửa sổ **Tool library** riêng (xem [Dao](@/guide/set-up/tools.md)).
- **Khung nhìn** hiển thị mô hình, phôi, các đường chạy dao và mô phỏng. Đó là khoảng trống mà các thẻ trình duyệt và thuộc tính chừa lại, và nó được vẽ bên dưới các thẻ đó. Nó không có thanh tab.
- **Thông báo** hiện dưới dạng các ô nhỏ ở góc dưới bên phải khung nhìn. Thông báo thông thường tự biến mất sau vài giây; thông báo từ chối hoặc cảnh báo vẫn còn cho đến khi bạn đóng nó. Lần xuất bị bộ hậu xử lý từ chối và lần nhập thất bại cũng được giữ lại trong thẻ **Issues**.
- **Dải trạng thái** ở phía dưới hiển thị ba nhãn nhỏ ở bên phải: **đơn vị**, **gốc tọa độ phôi** mà bộ hậu xử lý của gá đặt sử dụng (ví dụ G54, hoặc `preset 1` trên bộ hậu xử lý Heidenhain) và **bộ hậu xử lý**. Di chuột lên một nhãn để đọc xem nó là gì. Dải này không hiển thị số nguyên công. **Regenerate all stale** chạy ở chế độ nền với một thẻ tiến trình và **Cancel**, và cửa sổ vẫn sử dụng được.

### Thẻ, thu gọn và nhãn dạng viên thuốc

Trình duyệt, ngăn thuộc tính và các ngăn khác là những thẻ có góc bo tròn, cách nhau một khoảng nhỏ và có bóng mờ. Không gian làm việc chạy trên hệ thống quản lý bảng của SolidCraft: bạn có thể mở, đóng, thu gọn, đổi kích thước, xếp chồng và thả nổi một thẻ, và lưu cách bố trí thành một bố cục bảng (**View > Panels**). Các bố cục bảng được lưu bởi bản dựng cũ hơn sẽ được chuyển đổi khi nạp. Bố cục không chuyển đổi được sẽ bị từ chối kèm thông báo nêu tên của nó, và bố cục mặc định được giữ nguyên; việc nạp không bao giờ ghi lại tệp đã lưu, nên bản dựng cũ hơn vẫn đọc được tệp đó.

Thu gọn một thẻ bên thì thẻ vẫn nằm tại chỗ dưới dạng dải tiêu đề của nó: tay nắm, tiêu đề kèm trạng thái bằng chữ, và một mũi tên mở rộng, ở đầu cột của nó và rộng bằng thẻ khi mở. Phần còn lại của cột được dành cho khung nhìn. Nhấp một lần vào mũi tên để mở lại thẻ ở đúng vị trí và kích thước cũ. Nhấp hoặc kéo trên dải đã thu gọn không chọn đối tượng và không xoay góc nhìn trong khung nhìn. Việc thu gọn là một trạng thái hiển thị: nó không phải là lệnh và không thêm gì vào Undo.

### Trong khung nhìn

- **Thanh viên thuốc Display** ở giữa cạnh dưới là thanh công cụ của khung nhìn. Nó chứa **Display** và, theo mặc định, các nút điều khiển khung nhìn: hình chiếu từ trước, từ trên, từ phải và hình chiếu trục đo, xoay góc nhìn, dịch chuyển, thu phóng và hiển thị vừa toàn bộ. Các đường chạy dao và công tắc khung dây không có trên thanh mặc định. Hiện các đường chạy dao bằng **Paths** trong nhóm Inspect của ribbon, và chọn kiểu hiển thị khung dây trong menu Display, dưới **Display mode**. Bạn có thể đưa cả hai nút trở lại thanh. Nhấp chuột phải vào thanh công cụ, hoặc mở **Settings > Viewport toolbar**, để thêm một nút (các hình chiếu khác, phép chiếu, đường chạy dao, khung dây, Generate, Simulate, Post), bỏ một nút, chuyển một nút sang trái hoặc sang phải, hoặc khôi phục các nút mặc định. Thanh chứa được tối đa 12 nút. Lựa chọn này được lưu cho riêng bạn, không lưu trong dự án. Các công cụ khác (Move, Rotate, chọn xuyên qua, Orbit, Pan, Zoom, trục toạ độ thế giới, phép chiếu) nằm trong menu Display, trong nhóm **Tools** ở đầu menu. Trong khung nhìn hẹp, thanh viên thuốc thu lại chỉ còn nút Display, và menu của nó liệt kê các nút trên thanh công cụ thành từng hàng. Nó vẫn hiển thị với khung nhìn nhỏ đến mức rộng 128 điểm và cao 260 điểm; nhỏ hơn mức đó, khung nhìn không hiển thị thanh viên thuốc và la bàn góc nhìn.
- **Measure features** (một hàng của nhóm **Look at** trong menu Display, phím **I**, hoặc **Measure** trong Search commands) mở bảng **Measure**. Hàng này được đánh dấu khi công cụ đang bật; chọn lại hàng đó hoặc nhấn **I** lần nữa để đóng công cụ. Nhấp vào một bề mặt, một cạnh hoặc một điểm của chi tiết, đồ gá hoặc phôi: lần chọn thứ nhất đọc đặc điểm của đối tượng đó (chiều cao, diện tích và pháp tuyến của bề mặt, đường kính và độ sâu của lỗ, chiều dài của cạnh, tọa độ X Y Z của điểm), và lần chọn thứ hai bổ sung dX, dY, dZ, khoảng cách thẳng và, với hai bề mặt phẳng song song, khe hở giữa chúng. Số đọc được tính theo WCS của gá đặt đang hoạt động (mặc định) hoặc theo World, và cho biết lưới của mô hình chính xác đến mức nào. Việc đo không thay đổi gì và không thêm bước hoàn tác. Qua MCP, `measure` cho cùng các số đọc đó.
- **Dòng gợi ý** bên dưới viên thuốc cho biết kiểu nhập đang hoạt động. Khi không thao tác, nó liệt kê các thao tác chuột. Với cử chỉ trên màn hình cảm ứng, nó hiển thị chạm, xoay góc nhìn bằng một ngón, dịch chuyển bằng hai ngón và chụm để thu phóng. Với cử chỉ trên bàn di chuột chính xác, nó hiển thị dịch chuyển và chụm để thu phóng. Dòng này cũng cho biết chế độ máy ảnh trong khi đang kéo.
- **Chú giải độ cao** ở góc trên bên trái liệt kê các độ cao của nguyên công đang mở, mỗi độ cao kèm màu và giá trị. Độ cao theo Z hiển thị trong khung nhìn dưới dạng một mặt phẳng. Ở nguyên công trục quay, độ cao là bán kính được hiển thị dưới dạng một hình trụ trong suốt quanh trục toạ độ quay, và giá trị của nó bắt đầu bằng "R".
- **Chú giải Move types** ở góc trên bên trái liệt kê các loại chuyển động của những đường chạy dao mà khung nhìn đang hiển thị: Feed (chạy dao theo tốc độ tiến dao), Plunge (ăn dao dọc trục), Rapid (chạy dao nhanh), mỗi loại kèm màu đường chạy dao của nó. Chú giải này hiện khi các đường chạy dao được hiển thị, và trên tab Simulate. Nó nhường chỗ cho chú giải độ cao khi nhóm Heights của một nguyên công đang mở, nên hai thẻ không bao giờ xuất hiện cùng lúc.
- **Mũi tên chỉ hướng** trên đường chạy dao là các mũi tên đặc nhỏ có màu thứ hai (xanh mòng két trên khung nhìn nền tối). Kích thước của chúng gần như không đổi ở mọi mức thu phóng, và trên một đường chạy dao dài, mỗi đoạn dài chạy theo tốc độ tiến dao chỉ có một mũi tên.
- **La bàn góc nhìn** ở góc trên bên phải khung nhìn có sáu đầu trục toạ độ. Nhấp vào một đầu để nhìn dọc theo trục toạ độ đó; nhấp lần nữa để nhìn từ phía đối diện. **Home** đưa toàn bộ cảnh vào vừa khung nhìn, còn kéo trên la bàn sẽ xoay góc nhìn. Hình chiếu trục đo là nút **Iso** trên thanh công cụ. Chú thích bên dưới la bàn cho biết gốc tọa độ phôi đang hoạt động và hướng nhìn.
- **Góc nhìn mặc định** nhìn từ phía người vận hành, từ phía trước và phía trên (+X, -Y, +Z).
- **WCS page** cho biết, trong văn bản hiện khi di chuột lên một nút xoay một phần tư vòng đang bị làm mờ, vì sao nút đó bị làm mờ. Các hàng Flip X, Flip Y và Flip Z trông giống như nút bấm.

### Giao diện và độ tương phản

Giao diện dùng bảng màu của SolidCraft, các kiểu chữ IBM Plex và quy tắc tương phản của nó: trên các chủ đề có sẵn, chữ nội dung đạt ít nhất 4.5:1 và nhãn phụ đạt ít nhất 3:1. Tab nguyên công đang mở và các nút chính đang được kích hoạt dùng màu nhấn đậm hơn để nhãn của chúng đáp ứng quy tắc đó. Viên thuốc **Donate** là một nút điều khiển thông thường trên thanh ứng dụng, cùng sắc độ với thanh, để **Generate** vẫn là thao tác chính duy nhất. Cảnh báo, lỗi và thành công giữ màu riêng của chúng. Cửa sổ, hộp thoại và menu có đường viền mảnh, góc bo tròn hơn và bóng mờ, còn các phần tử biểu mẫu (hộp kiểm, nút, danh sách thả xuống, ô nhập số) là của bộ giao diện; ô nhập số mà bạn rời khỏi khi không gõ gì sẽ giữ nguyên giá trị chính xác của nó.

Di chuột lên bất kỳ nút nào trên ribbon để đọc xem nó làm gì. Nguyên công bị làm mờ cho biết lý do trong chú giải công cụ của nó, ví dụ "No tool yet - add one (Setup > Tools)" (chưa có dao - hãy thêm một dao) hoặc "No stock yet - set up stock first (Setup > Stock)" (chưa có phôi - hãy thiết lập phôi trước).

Mọi phím tắt và thao tác chuột, cho Windows, Linux và macOS, đều có trên trang [Bàn phím và chuột](@/guide/getting-started/keyboard-and-mouse.md).

### Trang bắt đầu

Khi bạn khởi động CamCraft mà không chỉ định tệp, chương trình sẽ mở lại dự án đang mở ở lần thoát bình thường gần nhất nếu **Reopen the last project at start** đang bật (Settings > Appearance). Nếu không, chương trình hiển thị trang bắt đầu thay cho các khung. Trang này liệt kê các dự án gần đây của bạn, mới nhất xếp trước. Nhấp vào một dự án để mở. Tệp dự án không còn ở đó sẽ bị làm mờ và đánh dấu **(missing)**; di chuột lên để xem trước đây tệp nằm ở đâu. Trang này cũng có **Open project…**, **New project** và **Back to the project**.

Nút **Home** trên thanh ứng dụng hiển thị lại trang này bất cứ lúc nào. Nhấn nút đó lần nữa, hoặc chọn **Back to the project**, để quay lại tài liệu của bạn. Trang tự đóng khi tài liệu thay đổi, ví dụ khi một dự án được mở. Khi mở một dự án từ trang này, chương trình sẽ hỏi trước nếu bạn có thay đổi chưa lưu, giống như mọi thao tác mở dự án khác. Ribbon hiển thị số phiên bản khi còn chỗ.

### Mở một dự án mẫu

Gói phát hành có kèm các dự án mẫu trong thư mục `examples` nằm cạnh chương trình. Chọn {{ <icon name="file-import" /> }} **Open** trong nhóm File trên tab **Setup**, sau đó chọn **Open example** và chọn một dự án. Danh sách hiển thị các tệp dự án (`.cc` và `.camproj`) trong thư mục đó theo thứ tự tên. Nếu thư mục không có tệp nào, mục này ghi **No example projects**. Mục này không xuất hiện khi thiếu thư mục và trong bản chạy trên trình duyệt. Khi mở một dự án mẫu, chương trình sẽ hỏi trước nếu bạn có thay đổi chưa lưu, giống như mọi thao tác mở dự án khác.

### Mở tệp từ dòng lệnh

Tệp thực thi trên máy tính nhận một tệp trên dòng lệnh:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Tệp mô hình được nhập vào; tệp dự án được mở ra. Có thể kèm các tùy chọn cùng với đường dẫn. Tệp không đọc được, phần mở rộng không xác định hoặc nhiều đường dẫn tệp sẽ tạo ra thông báo trạng thái `open refused` và để lại một dự án trống. Xem [Dòng lệnh](@/guide/automate/cli.md#open-a-file-in-the-window) để biết các phần mở rộng được hỗ trợ và điểm khác biệt so với công cụ chạy không giao diện. Khi mở không giao diện một dự án có tệp mô hình liên kết đã thay đổi kể từ lần lưu cuối, dự án vẫn được mở: tệp đã thay đổi được nhập lại, và lần mở đó không bị tính là thất bại.

### Những gì bạn thấy sau khi mở tài liệu

Khi mở tài liệu, camera được căn khung theo chi tiết và phôi vừa mở, nên thao tác xoay quanh sẽ xoay quanh chi tiết chứ không quanh điểm nhìn cũ. Nhấn F để căn khung lại bất cứ lúc nào. Trên máy tiện, khung nhìn đặt trục quay của trục chính theo hướng từ trái sang phải, với bàn trượt ngang hướng lên (máy tiện phay, tức máy tiện có đầu dao động lực, vẫn giữ kiểu nhìn phay). Việc này chỉ thay đổi cách nhìn, không thay đổi gốc tọa độ phôi hay chương trình đã xuất.

### Thông báo cập nhật

Ứng dụng trên máy tính kiểm tra GitHub Releases khi khởi động, tối đa một lần trong 24 giờ. Khi tìm thấy phiên bản mới hơn, **Update available: vX.Y.Z** xuất hiện trên ribbon. Chọn dòng này để mở ghi chú phát hành trong trình duyệt. Để tắt việc kiểm tra khi khởi động, bỏ chọn **Check for updates** trong **Settings**.

### Giới thiệu

**Settings** có mục **Giới thiệu**: CamCraft là gì, liên kết đến người bảo trì và kho mã nguồn, **Version**, **Build time** và **Source commit** của bản dựng, liên kết đến các thông báo của bên thứ ba và giấy phép CamCraft, cùng danh sách **Contributors** gồm các tên đăng nhập GitHub công khai. Danh sách được lưu trong bản dựng và hiển thị được khi ngoại tuyến; bản dựng không có danh sách sẽ nói rõ điều đó. Bot, người bảo trì và các tên đăng nhập trong danh sách từ chối hiển thị không được liệt kê. CamCraft độc lập với Autodesk, công ty sở hữu nhãn hiệu HSMWorks.

### Chủ đề và trình đọc màn hình

Ribbon, chú thích nhóm trên ribbon, các tab nguyên công và cây trình duyệt lấy kích thước và màu sắc từ chủ đề, nên chữ và biểu tượng hiển thị rõ ràng ở cả Horizon Day lẫn Teal Night. Các hàng trong cây trình duyệt, nút bật tắt hình con mắt của chúng và các hàng trong menu ngữ cảnh đều có nhãn trợ năng, nên trình đọc màn hình hoặc kiểm thử tự động có thể gọi tên chúng.

Danh sách chủ đề trên trang **Appearance** của **Settings** có **Dark** và **Light** đứng đầu, sau đó là các chủ đề tích hợp theo phong cách của SolidCraft, như Nord, Gruvbox, Tokyo Night và SolidCraft 95. Các danh sách chủ đề rút gọn (**View > Theme** và nút chủ đề trên ribbon) kết thúc bằng **More themes…**, mục này mở trang đó. Chủ đề thay đổi cửa sổ, menu và bảng điều khiển; khung nhìn 3D vẫn giữ nền của Dark hoặc Light, nên đường chạy dao, các chuyển động và cảnh báo hiển thị giống nhau ở mọi chủ đề. **Browse…** nạp một tệp chủ đề theo định dạng riêng của CamCraft hoặc theo định dạng chủ đề của SolidCraft. Chủ đề mà chế độ thị giác màu đang bật không đọc được sẽ bị từ chối ngay khi chọn, kèm thông báo nêu tên chủ đề đó ("theme not selected: ..."), và không có gì thay đổi.

### Độ rộng nét và khử răng cưa

Mở **Settings** trên thanh ứng dụng, sau đó chọn **Graphics** để thiết lập cách khung nhìn vẽ hình:

- **Line width** (1, 1.5, 2 hoặc 3 pt; mặc định là 1.5) đặt độ rộng nét của đường chạy dao, mặt phẳng cao độ, đường bao và các trục. Các đường này luôn có cạnh mịn.
- **Anti-aliasing** (Off, 2x hoặc 4x; mặc định là 4x) làm mịn cạnh của mô hình và phôi. 4x dùng nhiều bộ nhớ đồ họa nhất; hãy giảm mức này nếu chip đồ họa tích hợp chạy chậm. Mức mà thiết bị đồ họa không hỗ trợ vẫn được hiển thị nhưng không chọn được.

Cả hai lựa chọn được giữ lại cho lần khởi động sau.

Cửa sổ **Settings** có danh sách trang ở bên trái và ô tìm kiếm để tìm một cài đặt trên mọi trang. Lựa chọn hiển thị tác dụng ngay, nhưng chỉ được ghi lại khi bạn nhấp **Apply** hoặc **OK**. **Cancel**, hoặc Esc, hoàn lại mọi thay đổi. **Restore page defaults** đưa trang đang mở về giá trị mặc định. Các cài đặt không nằm trong lịch sử hoàn tác.

## Thẻ Issues

**Issues card** là cửa sổ thông tin và lỗi nằm dưới khung nhìn. Đây là một thẻ của vùng chứa bảng điều khiển như các thẻ khác, nên bạn có thể gắn cố định, thu gọn và thả nổi nó. Bố cục mới bắt đầu với thẻ này ở trạng thái đóng, và thẻ đã đóng hiển thị dưới dạng một nút viên thuốc. Hàng tab của thẻ có ba tab: **Issues**, kèm số vấn đề đang mở; **Jobs**, kèm số tác vụ tạo đường chạy dao đang chạy và đang chờ; và **Checks**. Thẻ mở ra ở tab Issues.

### Issues

Tab Issues có một hàng cho mỗi vấn đề đang mở. Mỗi hàng là một phiếu báo cáo: tiêu đề là nguyên nhân gói trong một câu, phụ đề là từ chỉ mức độ (failed, stale, review hoặc note), và có một nút khắc phục. Mở rộng một hàng để xem chi tiết; **Copy details** sao chép toàn bộ nguyên nhân, và nguyên nhân cũng có trong chú thích khi di chuột lên hàng. Nút **Report** của thẻ mở cửa sổ để báo cáo sự cố. Nút **Delete** của thẻ không xóa gì cả: một vấn đề chỉ biến mất khi nguyên nhân của nó được khắc phục, và dòng trạng thái cho biết như vậy. Các hàng thất bại xếp trước, và con số trên tab đếm tất cả các hàng.

| Nguyên nhân | Nút | Chức năng |
|---|---|---|
| Dao không phù hợp với nguyên công | **Choose tool** | Mở trang nguyên công tại hàng Tool (dao) |
| Bộ hậu xử lý từ chối nguyên công | **Show warnings** | Mở trang nguyên công |
| Lần tạo đường chạy dao gần nhất của nguyên công đã thất bại (trạng thái Failed được lưu lại, xem [Đọc thông báo từ chối](@/guide/reference/refusals.md)) | **Regenerate** | Tạo lại đường chạy dao của nguyên công, giống như nút Generate của nguyên công đó |
| Một cửa sổ **Post refused** đang mở | **Show refusal** | Đưa cửa sổ đó lên phía trước |
| Đường chạy dao đã lỗi thời | **Regenerate** | Tạo lại đường chạy dao của nguyên công, giống như nút Generate của nguyên công đó |
| Nguyên công có cảnh báo cần đọc | **Show warnings** | Mở trang nguyên công |
| Nguyên công chỉ có các ghi chú về vào dao | **Show warnings** | Mở trang nguyên công |
| Một gá đặt chưa có máy | **Choose machine** | Mở trang Machine của gá đặt đó |

Nguyên công chưa từng được tạo đường chạy dao thì không có hàng; cây trình duyệt hiển thị nó là **never**. Các hàng đọc cùng một trạng thái nguyên công với cây trình duyệt, dải Properties và dòng trạng thái, nên bốn nơi này không bao giờ mâu thuẫn nhau. Thẻ này là nơi duy nhất cho biết lý do thất bại: khi một lần tạo thất bại, thẻ mở ra tại hàng tương ứng, còn dải Properties và hàng trong cây trình duyệt chỉ đến đó. Hàng về việc từ chối vẫn còn sau khi bạn sửa tài liệu, và có thêm dòng "The document has changed since." (tài liệu đã thay đổi kể từ đó). Hàng này biến mất khi một lần hậu xử lý thành công, khi bạn đóng cửa sổ **Post refused**, hoặc khi bạn mở hay bắt đầu một tài liệu khác.

### Jobs

Tab Jobs có một hàng cho tác vụ tạo đường chạy dao đang chạy: nguyên công, thời gian đã chạy, tiến độ đến đâu (phần trăm, hoặc bước hiện tại khi bộ tạo không cho biết tổng số), một thanh tiến độ và **Cancel**. Mỗi công việc đang chờ cũng có một hàng với **Cancel**. Nút Cancel của một hàng chỉ dừng công việc đó, và hàng đợi vẫn tiếp tục; **Cancel generation** trên lớp phủ của khung nhìn vẫn dừng công việc đang chạy và hủy cả hàng đợi. Bên dưới, tab liệt kê các nguyên công thất bại và bị từ chối (mỗi mục ghi "see Issues" (xem Issues)), lỗi mà không trạng thái nguyên công nào ghi lại, kèm toàn bộ nguyên nhân, và các tác vụ vừa kết thúc do đã tạo xong hoặc bị hủy. Nhãn tab đếm riêng số thất bại và số bị từ chối, ví dụ "Jobs 0 · 1 failed". Lần hậu xử lý đang chạy nằm ở hàng đầu tiên.

### Checks

Thẻ Checks có ba hàng: **Collision**, **Machine travel** và **Fixture**. Mỗi hàng ghi đạt, không đạt hoặc không chạy. Một phép kiểm tra chỉ đạt khi mọi nguyên công đều có đường chạy dao hiện hành và không phát hiện gì; nếu không thì nó không chạy và cho biết có bao nhiêu nguyên công. Khi không có máy, các phép kiểm tra hành trình và đồ gá không chạy. Hàng Fixture đếm số thân khối của nó. Nếu nó không phát hiện va chạm nào và bỏ qua một thân khối, nó hiển thị **partly checked** và "Not checked: ghost (no geometry to read)." (chưa kiểm tra: không có hình học để đọc). Phép kiểm tra không đạt được hiện trên nhãn thẻ ("Checks · 1 failed"). Cổng chặn khi xuất mã (post) vẫn áp dụng.

### Nhãn Issues (Issues pill)

Thu gọn hoặc đóng khung này, nó sẽ trở thành **Issues pill** ở góc dưới bên trái của khung nhìn. Nhãn này ghi "Issues", tiếp theo là một ký hiệu và các số đếm dưới dạng chữ, ví dụ "1 failed · 1 note". Một cửa sổ **Post refused** đang mở được đếm riêng là "refused" (bị từ chối), vì vậy số "failed" bằng số nguyên công bị lỗi và bị từ chối trong nhãn của trình duyệt đối tượng. Nhấp một lần vào nhãn để mở lại khung. Nút đóng của nhãn không xóa nó ("Issues cannot be cleared"): các vấn đề chỉ mất đi khi nguyên nhân của chúng được khắc phục.

<a id="a-first-toolpath"></a>

## Đường chạy dao đầu tiên

1. **Nhập một mô hình.** Nhấp {{ <icon name="folder-open" /> }} **Model** và chọn một tệp STL, OBJ hoặc STEP. Nếu lưới nhập vào có lỗ hổng, trang của mô hình có **Repair mesh**, lệnh này hàn các đỉnh, lấp các lỗ hổng và báo cáo những gì nó đã thay đổi. Các vỏ lưới STL và OBJ kín có chiều cuốn hướng vào trong được lật ra ngoài khi nhập, để các phép kiểm tra khối đặc của chúng dùng phía ngoài của chi tiết. Một vỏ kín STEP khi chia lưới bị thiếu thành có thể được tải ở dạng **Incomplete** để xem và gá đặt. Trang của nó nêu tên lỗ hổng; mọi nguyên công trên nó đều bị từ chối khi hậu xử lý (post). Hãy xuất lại một mô hình không lỗi hoặc nhập tệp STL; tăng ngân sách số mặt không sửa được các thành bị thiếu.
2. **Thiết lập phôi.** Nhấp {{ <icon name="tree-stock" /> }} **Stock**. Phôi là một hình hộp, một hình trụ hoặc một bản sao của mô hình.
3. **Đặt gốc tọa độ phôi.** Nhấp {{ <icon name="tree-wcs" /> }} **Origin** để thiết lập hệ tọa độ phôi (WCS) mà chương trình được viết theo.
4. **Thêm một dao.** Nhấp {{ <icon name="tools" /> }} **Tools**, rồi **New tool…**. Điền loại và kích thước của dao, sau đó chọn **Add tool**. Xem [Dao và thư viện dao](@/guide/set-up/tools.md) về đầu kẹp dao, số hiệu dao, và việc nhập, xuất các thư viện `.camtools`.
5. **Thêm một nguyên công.** Chọn một nguyên công từ một nhóm nguyên công, ví dụ {{ <icon name="op-face" /> }} **Face** trên thẻ **2D**. Trang của nó mở ra với các thẻ: Geometry, Heights, Passes, Lead in / Lead out (vào dao / ra dao), Feeds (lượng chạy dao) (và Machine đối với một vài loại). Mỗi loại chỉ hiện những thẻ mà nó có thiết lập.
6. **Tạo đường chạy dao.** Nhấp {{ <icon name="act-generate" /> }} **Generate** ở cuối trang. **Apply** ghi nhận các thiết lập đã chỉnh sửa mà không tạo lại; **Clear toolpath** xóa đường chạy dao nhưng giữ lại nguyên công.
7. **Kiểm tra.** Dùng {{ <icon name="act-simulate" /> }} **Simulate** để chạy mô phỏng chương trình trên phôi, và {{ <icon name="tree-stock" /> }} **Deviate** để so sánh phôi đã gia công với mô hình.
8. {{ <icon name="device-floppy" /> }} **Save** dự án (`.cc`) và {{ <icon name="act-post" /> }} [xuất mã G (post)](@/guide/check-and-post/posting.md) cho nó.

Các tác vụ khác: [Quy trình làm việc thường gặp](@/guide/getting-started/workflows.md).

Hướng dẫn trọn vẹn làm chi tiết đầu tiên, mỗi bài trên một máy: [Chi tiết đầu tiên của bạn trên máy router](@/guide/getting-started/first-router-part.md) (một công việc router trên vật liệu dạng tấm) và [Chi tiết 4 trục đầu tiên của bạn](@/guide/getting-started/first-4axis-part.md) (gia công 3+1 chia độ trên máy Tormach 770MX với microARC 4). Trên cùng máy đó, [Chương trình 4 trục liên tục đầu tiên của bạn](@/guide/getting-started/first-continuous-4axis-part.md) xuất mã và chạy thử không cắt vào phôi một chương trình có quay trục A trong các chuyển động theo lượng chạy dao.

## Hoàn tác

Mọi thay đổi đối với tài liệu đều là một lệnh, vì vậy Ctrl+Z và Ctrl+Y (Cmd+Z và Cmd+Y trên macOS) đi từng bước qua các lần nhập, phôi, dao, thiết lập nguyên công và gá đặt. Việc đổi giao diện, di chuyển khung nhìn, rê chuột và vị trí phát của mô phỏng không thuộc lịch sử.

Trước khi nhập một mô hình, hãy đọc [Đơn vị và tọa độ](@/guide/reference/units-and-coordinates.md): tệp STL hoặc OBJ không có đơn vị, và sai lệch 25.4 lần rất dễ bị bỏ sót.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

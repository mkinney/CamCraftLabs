+++
title = "Bàn phím và chuột"
description = "Mọi phím tắt và thao tác con trỏ, cho Windows, Linux và macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Trang này liệt kê các phím và thao tác con trỏ mà CamCraft hiện đang gán. Mỗi hàng đã được đối chiếu với mã nguồn. Các phím dùng phím lệnh của nền tảng: Ctrl trên Windows và Linux, Cmd trên macOS. Khi một hàng ghi **Control**, đó là phím Control vật lý trên mọi nền tảng, không phải Cmd. Những gì không có trong bảng thì nằm ở [Chưa được gán](#not-bound-yet).

## Tệp và chỉnh sửa

| Hành động | Windows/Linux | macOS |
|---|---|---|
| Tài liệu mới | Ctrl+N | Cmd+N |
| Mở một mô hình | Ctrl+I | Cmd+I |
| Mở một dự án | Ctrl+O | Cmd+O |
| Lưu | Ctrl+S | Cmd+S |
| Lưu thành | Ctrl+Shift+S | Cmd+Shift+S |
| Hậu xử lý chương trình | Ctrl+P | Cmd+P |
| Thoát | Ctrl+Q | Cmd+Q (lệnh Quit trong menu ứng dụng cũng làm như vậy) |
| Hoàn tác | Ctrl+Z | Cmd+Z |
| Làm lại | Ctrl+Y hoặc Ctrl+Shift+Y | Cmd+Y hoặc Cmd+Shift+Y |
| Sao chép nguyên công đã chọn | Ctrl+C | Cmd+C |
| Dán nguyên công đã sao chép | Ctrl+V | Cmd+V |
| Xóa mục đã chọn | Delete | Fn+Delete (phím xóa về phía trước; chưa kiểm tra trên phần cứng) |
| Xác nhận một giá trị đã gõ (các trường tham số và ngân sách mặt tam giác STEP) | Enter | Enter (Return) |

Các lệnh tạo mới, mở, lưu, xuất mã, thoát, sao chép, dán và xóa không làm gì khi một ô văn bản đang nhận bàn phím, vì vậy một chữ được gõ không bao giờ mở hộp thoại. Hoàn tác và làm lại hoạt động ở mọi nơi.

Các phím làm thay đổi tài liệu nằm phía sau một cửa sổ (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P và I) cũng không làm gì trong khi một cửa sổ thư viện, trình chỉnh sửa, cài đặt hoặc hộp nhắc đang mở, chẳng hạn thư viện dao, và dòng trạng thái cho biết cửa sổ nào đang giữ phím; các phím File (New, Open, Save, Post, Quit) vẫn hoạt động.

## Cửa sổ và hộp thoại nhắc

Escape đóng cửa sổ trên cùng của một chồng cửa sổ: **Tips**, **Keyboard shortcuts**, **Panel setups**, ô nhập **Set API key** và các cửa sổ tương tự. Một lần nhấn đóng một cửa sổ, không bao giờ đóng cửa sổ nằm dưới nó, và Escape phải chờ khi một hộp thoại nhắc đang mở. Đóng ô nhập **Set API key** thì không lưu gì cả.

Enter không bao giờ trả lời một hộp thoại nhắc yêu cầu quyết định. Trong **Unsaved changes**, nhấp **Save**, **Don't Save** hoặc **Cancel**; trong hộp thoại nhắc ghi đè, nhấp **Save As**, **Overwrite** hoặc **Cancel**. Escape và nút đóng tương đương với **Cancel**.

## Nguyên công

| Hành động | Windows/Linux | macOS |
|---|---|---|
| Tạo đường chạy dao cho nguyên công đã chọn | Ctrl+G | Cmd+G |
| Mô phỏng | Ctrl+M | Cmd+M |
| Tìm lệnh (khi không ở trong ô văn bản) | S | S |

## Khung nhìn

| Hành động | Windows/Linux | macOS |
|---|---|---|
| Thu toàn bộ cảnh vào khung nhìn | F | F |
| Chuyển giữa phép chiếu phối cảnh và trực giao | P | P |
| Xoay góc nhìn 15 độ | Phím mũi tên: Left, Right, Up hoặc Down | Giống vậy |
| Xoay góc nhìn 90 độ | Shift cùng một phím mũi tên | Giống vậy |
| Phóng to hoặc thu nhỏ theo hệ số 1.25, quanh tâm khung nhìn | PageUp hoặc PageDown | Giống vậy |
| Đo đặc trưng: kích hoạt hoặc đóng (ngoài ô nhập văn bản) | I | I |
| Tăng tỷ lệ giao diện | Ctrl+Plus hoặc Ctrl+Equals | Cmd+Plus hoặc Cmd+Equals |
| Giảm tỷ lệ giao diện | Ctrl+Minus | Cmd+Minus |
| Đặt lại tỷ lệ giao diện | Ctrl+0 | Cmd+0 |

## Chuột trong khung nhìn

| Hành động | Windows/Linux | macOS |
|---|---|---|
| Xoay góc nhìn | Kéo bằng nút trái (sau khi di chuyển quá 4 px), hoặc kéo bằng nút giữa | Giống vậy. Thao tác kéo bằng nút giữa cần chuột có nút giữa |
| Di chuyển khung nhìn | Kéo bằng nút phải | Giống vậy |
| Thu phóng | Con lăn chuột cuộn theo dòng hoặc theo trang, thu phóng về phía con trỏ (xem cài đặt con lăn bên dưới) | Giống vậy |
| Chọn (chọn một mô hình, hoặc một bề mặt, cạnh hay đỉnh trong các chế độ tương ứng) | Nhấp chuột trái mà không kéo | Nhấp chuột trái mà không kéo |
| Bắt về một góc nhìn tiêu chuẩn từ la bàn góc nhìn | Nhấp chuột trái vào đầu một trục toạ độ (nhấp lại để chuyển sang phía đối diện) | Giống vậy |
| Đưa toàn bộ vào khung hình từ la bàn góc nhìn | Nhấp chuột trái vào **Home** | Giống vậy |
| Xoay góc nhìn từ la bàn góc nhìn | Kéo trên la bàn | Giống vậy |

Các cài đặt con lăn nằm trong **Settings > Navigation**, bên dưới kiểu gán chuột:

- **Reverse zoom direction**: mặc định tắt. Tùy chọn này đảo chiều thu phóng bằng con lăn, chụm ngón và kéo. **SolidWorks** bật tùy chọn này khi bạn chọn kiểu gán đó.
- **Zoom to the cursor**: mặc định bật. Khi tắt, việc thu phóng diễn ra quanh tâm khung nhìn.
- **Mouse wheel zoom speed**: mặc định 1.00x, từ 0.25x đến 4.00x. Giá trị này nhân tỷ lệ cho mỗi nấc con lăn.
- **Smooth wheel zoom**: mặc định bật. Khi tắt, mỗi nấc được áp dụng trong một khung hình.

Các phím mũi tên và các phím PageUp, PageDown chỉ có tác dụng khi con trỏ nằm trên khung nhìn, không có ô nhập hay điều khiển nào đang nhận bàn phím, và không có menu hay cửa sổ bật lên nào đang mở. Khi mô phỏng đang phát, các phím mũi tên thuộc về mô phỏng. Khi mô phỏng đang mở, PageUp và PageDown thuộc về mô phỏng.

Các hàng Xoay góc nhìn và Di chuyển khung nhìn là kiểu gán chuột riêng của CamCraft, cũng là mặc định. Để thay đổi chức năng của nút giữa và nút phải, mở **Settings > Navigation** và chọn một **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD hoặc HFSS. Danh sách này giống danh sách của SolidCraft, nên cả hai chương trình có thể dùng chung một kiểu gán. Dòng bên dưới danh sách cho biết chuột làm gì, và dòng gợi ý trong khung nhìn thay đổi theo kiểu gán. Kéo bằng nút trái sẽ xoay góc nhìn trong mọi kiểu gán, trừ khi kiểu gán đó dành cho thao tác kéo này một chức năng khác khi giữ Shift hoặc Alt. Lựa chọn này được lưu cho riêng bạn, không lưu trong dự án.

Các nút Orbit, Pan và Zoom khóa giữ một công cụ cho **chuột vật lý**. Công cụ này nhận thao tác kéo chuột bằng bất kỳ nút chuột nào. Cử chỉ chạm trực tiếp và cử chỉ trên bàn di chuột chính xác không dùng công cụ chuột đang khóa giữ này.

Nhấp đơn thuần vào khoảng trống trong chế độ mô hình sẽ bỏ chọn. Nhấp chuột phải trong khung nhìn không mở menu; thao tác này bắt đầu thao tác kéo phải của kiểu gán chuột (mặc định là di chuyển khung nhìn), nên nhấp chuột phải mà không di chuyển thì không có gì xảy ra.

## Màn hình cảm ứng và bàn di chuột

Trên màn hình cảm ứng, chạm để chọn và kéo một ngón để xoay góc nhìn, giống như nút trái. Hai ngón tay di chuyển khung nhìn, và chụm ngón thu phóng quanh tâm của cử chỉ. Một cử chỉ chạm giữ quyền điều khiển khung nhìn cho đến khi ngón tay cuối cùng nhấc lên, nên việc nhấc một ngón không bao giờ vô tình bắt đầu xoay góc nhìn hay chọn.

Trên bàn di chuột chính xác của Windows, di chuyển hai ngón sẽ di chuyển khung nhìn, và chụm ngón thu phóng về phía con trỏ. Con lăn chuột vẫn thu phóng như trước.

Trong khi một cử chỉ đang diễn ra, dòng gợi ý trong khung nhìn hiển thị các thao tác cảm ứng hoặc bàn di chuột thay cho thao tác chuột ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom" (Cảm ứng: chạm để chọn · một ngón xoay góc nhìn · hai ngón di chuyển khung nhìn · chụm ngón thu phóng)). Các thao tác này chỉ thay đổi khung nhìn: chúng không phải là bước hoàn tác.

Công cụ chuột đang khóa giữ không thay đổi các thao tác cảm ứng và bàn di chuột này. Con lăn chuột gửi tín hiệu cuộn theo dòng hoặc theo trang vẫn giữ chức năng thu phóng của chuột. Thao tác chạm trực tiếp nắm quyền nhập liệu khi các ngón tay đang ở trên màn hình, nên thao tác cuộn giả lập không thể thêm một lần di chuyển khung nhìn hay thu phóng thứ hai.

## Di chuyển và xoay trên thanh khung nhìn

Khi tay nắm Move hoặc Rotate đang hoạt động, giữ **Shift** trong khi kéo một tay nắm để bắt theo bước **Snap** của thanh. Bước di chuyển ban đầu là 1 mm; bước xoay ban đầu là 90 độ. Thay đổi Snap cho phù hợp với công việc. Khoảng di chuyển dùng đơn vị hiển thị của tài liệu; góc dùng đơn vị độ.

Để nhập giá trị bằng bàn phím, chọn X, Y hoặc Z trên thanh khung nhìn, nhập khoảng cách hoặc góc có dấu, rồi nhấn **Enter** hoặc chọn **Set**. Khi cả hai bộ tay nắm đều hiển thị, trước hết hãy chọn **Move value** hoặc **Rotate value**. Giá trị này là lượng di chuyển hoặc xoay tương đối, không phải tọa độ tuyệt đối. Giá trị nhập hợp lệ dùng cùng lệnh có thể hoàn tác như khi kéo tay nắm. Dữ liệu nhập không hợp lệ hoặc không hữu hạn bị từ chối và chi tiết không bị di chuyển.

## Phím bổ trợ khi chọn

Trong các chế độ Face (bề mặt), Edge (cạnh) và Vertex (đỉnh), đối tượng được chọn trong khung nhìn sẽ được thêm vào hình học của nguyên công đang mở. Nhấp đơn thuần sẽ thay thế các đối tượng đã chọn.

| Hành động | Windows/Linux | macOS |
|---|---|---|
| Thay các đối tượng đã chọn bằng đối tượng này | Nhấp chuột | Nhấp chuột |
| Thêm một bề mặt, đỉnh hoặc cạnh vào các đối tượng đã chọn | Ctrl+nhấp hoặc Shift+nhấp | Cmd+nhấp hoặc Shift+nhấp |
| Thêm một cạnh, hoặc bỏ cạnh đó nếu đã được chọn (chế độ Edge) | Ctrl+nhấp hoặc Shift+nhấp | Cmd+nhấp hoặc Shift+nhấp |
| Chọn toàn bộ vòng biên của bề mặt mà cạnh nằm trên đó (chế độ Edge) | Nhấp đúp vào cạnh | Nhấp đúp vào cạnh |
| Chọn một đoạn lưới thay vì cả chuỗi (chế độ Edge, đường biên giới hạn) | Alt+nhấp | Option+nhấp |
| Bỏ một cạnh khỏi các đối tượng đã chọn | Ctrl+nhấp hoặc Shift+nhấp vào cạnh đã chọn | Cmd+nhấp hoặc Shift+nhấp vào cạnh đã chọn |

Đây là các thao tác chọn của SolidCraft.

Trong đường biên giới hạn, Ctrl hoặc Shift (Cmd hoặc Shift trên macOS) bật/tắt một lựa chọn, nhấp đúp vào một cạnh sẽ khép kín các lựa chọn quanh vòng biên bề mặt của nó, và Alt lấy một đoạn, dùng cùng các phím như trên. Nhấp đúp vào một bề mặt sẽ lấy các bề mặt tiếp tuyến. Ctrl-nhấp, Cmd-nhấp hoặc Shift-nhấp vào một bề mặt hoặc đỉnh đã chọn sẽ bỏ chọn nó, giống như với cạnh.

Trên macOS, phím bổ trợ khi chọn là Cmd (phím lệnh của nền tảng), nên Control vẫn được dành cho chức năng nhấp phụ.

## Chọn bề mặt hoặc cạnh bằng khung chọn

Mở một nguyên công và chọn chế độ chọn Face (bề mặt) hoặc Edge (cạnh). Giữ Ctrl hoặc Shift (Cmd hoặc Shift trên macOS) và kéo bằng nút trái để thêm đặc trưng vào hình học của nguyên công. Trong kiểu gán chuột dùng chung với SolidCraft (mọi kiểu trừ kiểu riêng của CamCraft và OpenSCAD), kéo đơn thuần bằng nút trái trên khoảng trống cũng vẽ khung chọn, và nút trái không di chuyển camera, giống như trong SolidCraft. Trong kiểu gán riêng của CamCraft, kéo đơn thuần bằng nút trái sẽ xoay góc nhìn. Thao tác này không dùng được khi một công cụ chọn hình học khác đang hoạt động: trong khi đang chọn điểm Start/Exit (điểm bắt đầu/ra dao) hoặc bất kỳ công cụ chọn nào khác đang thu thập, thao tác kéo không vẽ khung chọn và không bao giờ thay thế hình học gia công của nguyên công.

Kéo sang phải để chọn các đặc trưng nằm hoàn toàn trong khung. Kéo sang trái để chọn các đặc trưng nằm trong khung hoặc chạm vào khung. Đặc trưng bị ẩn không được chọn, trừ khi **Pick through** đang bật. Lần chọn này thêm một bước hoàn tác.

## Menu nhấp chuột phải

| Hành động | Windows/Linux | macOS |
|---|---|---|
| Nguyên công trong khung Browser: menu của nó (các lệnh thao tác và danh sách đổi kiểu) | Nhấp chuột phải vào hàng | Control-nhấp hoặc nhấp bằng hai ngón |
| Mô hình trong khung Browser: dùng hoặc ngừng dùng làm đồ gá | Nhấp chuột phải vào hàng | Giống vậy |
| Hàng Operations của một gá đặt: Paste | Nhấp chuột phải vào hàng | Giống vậy |
| Nút nguyên công trên ribbon: ghim hoặc bỏ ghim | Nhấp chuột phải vào nút | Giống vậy |
| Dòng thông báo lỗi trong một trang hoặc hộp thoại: Copy message | Nhấp chuột phải vào dòng đó | Giống vậy |

## Trình đọc màn hình và thứ tự các ô

Mỗi ô nhập trên các trang nguyên công đều có tên trợ năng cho trình đọc màn hình: nhãn của hàng chứa nó. Các ô trên trang nguyên công tuân theo thứ tự di chuyển bằng Tab và Enter. Điều này bao gồm số cầu vật liệu giữ chi tiết khi cắt dây và góc côn, các vectơ và số vòng của chuyển động lắc điện cực khi xung định hình, bộ thông số EDM, số lượt phá ba via và tải tối ưu.

Trong khung Properties hẹp, ví dụ ở kích thước 1280 x 720, nút **Set** của giới hạn số mặt tam giác STEP và nút **Edit** của danh sách dao trong gá đặt vẫn bấm tới được.

<a id="not-bound-yet"></a>

## Chưa được gán

Hiện nay các thao tác sau chưa được gán phím hoặc chuột trong ứng dụng:

- Ctrl cùng các phím mũi tên để di chuyển khung nhìn.
- Phím tắt cho Paths (đường chạy dao) và Deviate, hoặc cho các lệnh của nhóm Setup (gá đặt): Setup (gá đặt), Stock (phôi), Origin (gốc tọa độ), Tools (dao).
- Chọn tất cả (Cmd+A hoặc Ctrl+A) bên ngoài ô nhập văn bản.
- Trong kiểu gán chuột mặc định: di chuyển khung nhìn bằng cách kéo kèm Ctrl, Shift hoặc Alt, hoặc chỉ bằng nút giữa. Các kiểu gán khác có những thao tác này.
- Escape hoặc Enter trong trình chỉnh sửa máy và trình chỉnh sửa hình dạng dao. Cả hai đều giữ một bản nháp do bạn nhập, nên không phím nào áp dụng hay hủy bỏ nó: hãy dùng **Apply**, **Revert to mounted** hoặc nút đóng.
- Nhấp nút giữa mà không kéo (không có tác dụng gì).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

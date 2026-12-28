+++
title = "Dao và thư viện dao"
description = "Tạo dao, đặt đầu kẹp dao và số hiệu dao, và trao đổi thư viện dao CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

<a id="create-and-edit-a-tool"></a>

## Tạo và chỉnh sửa dao

Mở {{ <icon name="tools" /> }} **Tools** ở bên trái của ribbon. Chọn **New...**, rồi **New tool…**, đặt cho dao một tên không trùng và chọn loại dao. Nhập các giá trị của phần cắt, rãnh xoắn, chuôi dao, đầu kẹp dao, tốc độ và lượng chạy dao. Chọn **Add tool** để lưu dao.

**Tools** mở cửa sổ **Tool library** riêng, không phải một khung neo. Bạn có thể để cửa sổ này mở bên cạnh khung nhìn trong khi Properties hiển thị đối tượng khác. Thẻ neo Tool library cũ không còn nữa. **View > Tool library…** cũng mở cửa sổ này. Trên trang **Cutting tools**, chọn **Document** để xem các dao của công việc hoặc **Catalog** để xem các dao có sẵn. Bộ lọc theo loại dao và tên áp dụng cho cả hai nguồn. **My library** hiển thị các chi tiết dao của riêng bạn (xem [Chi tiết dao và chồng lắp ghép](#tool-components-and-stacks)).

Mỗi trang của cửa sổ có một phần đầu và một phần chân. Phần đầu có nút quay lại, tên trang, và các thẻ **Cutting tools** (dao cắt) và **Holders** (đầu kẹp dao). Phần chân hiển thị một gợi ý và các nút của trang: **Close** ở trang danh sách, hoặc **Duplicate**, **More**, **Revert** và **Apply** ở một dao đang mở. Dao mới có **Cancel** và **Add tool** ở đó.

**Duplicate** bị tắt khi trình chỉnh sửa đang giữ một bản nháp mà bạn chưa áp dụng: các trường của dao, một đầu kẹp dao vừa chọn hoặc một đường bao đầu kẹp dao Custom, một thân khối được nhập hoặc được đặt lại, hoặc một chồng cụm lắp ghép khác với chồng đã lưu. Chữ hiện khi trỏ chuột nêu tên từng bản nháp có thay đổi chưa áp dụng. **Apply** áp dụng tất cả chúng. Bấm vào nút đang tắt không làm gì cả và vẫn giữ bản nháp. Sau khi bạn áp dụng bản nháp, Duplicate hoạt động trở lại. **Export…** và **Save to My tools** trong **More** cũng chờ vì cùng lý do đó: chúng ghi dao đã lưu, không phải các giá trị bạn đã gõ.

Danh sách dao có một dòng tiêu đề với một ô tìm kiếm, **Search tools**. Ô tìm kiếm tìm theo tên, loại, đường kính, đầu kẹp dao, số hiệu dao, mã chi tiết và nhà cung cấp. Dòng tiêu đề hiển thị "N of M tools". Thanh bên trái hiển thị từng nhóm dao. Danh sách có một cột **Recipes** và một cột **in document**.

Bấm vào tiêu đề cột để sắp xếp danh sách: lần bấm đầu sắp xếp từ A đến Z, lần tiếp theo từ Z đến A, và lần thứ ba trở về thứ tự liệt kê ban đầu. Các tiêu đề từ **T** đến **Recipes** sắp xếp được; cột bản vẽ và các cột đánh dấu thì không. Việc sắp xếp chỉ thay đổi cách hiển thị: nó không thay đổi dao nào và không thêm gì vào Undo.

Trong danh sách Document, cột **Holder** cho biết dao có loại đầu kẹp dao nào:

| Đầu kẹp dao | Dao có | Chiều dài chuẩn |
|---|---|---|
| Một tên, ví dụ "BT40 ER32 x 115" | một đầu kẹp dao từ thư viện | chiều dài tính từ đường chuẩn trục chính (gauge length) cộng với chiều dài nhô dao |
| **Drawn** | một biên dạng đầu kẹp dao được vẽ | **Unknown** |
| **Body** và tên tệp | một thân khối được nhập | **Unknown**, hoặc dấu gạch ngang đối với thân dao tiện |
| **Assembly** | một chồng chi tiết | dấu gạch ngang: mở dao để xem chồng chi tiết của nó |
| **No holder** | không có đầu kẹp dao | dấu gạch ngang |

Biên dạng được vẽ và thân khối được nhập không nêu chiều dài tính từ đường chuẩn trục chính, và CamCraft không đoán giá trị này từ đường bao. Trỏ chuột vào ô Holder để xem các phép kiểm tra va chạm dùng gì. Đối với dao phay có **No holder**, các phép kiểm tra dùng hình trụ đầu kẹp dao lấy từ kích thước của dao, và dòng chữ cho biết kích cỡ của hình trụ đó.

Để thay đổi một dao của tài liệu trong cửa sổ này, chọn nó trong danh sách Document và chọn **Edit...**. Dao chiếm toàn bộ cửa sổ, với hình vẽ của nó bên cạnh các ô; **‹ List** quay lại danh sách. Các ô nằm trong các mục **Tool**, **Geometry**, **Holder**, **Cutting data** và **Details** (nhóm vật liệu và các thông tin catalog). Thay đổi các ô và chọn **Apply**: các con số, đầu kẹp dao và tên là một bước hoàn tác. Nếu một trong số đó bị từ chối, không có gì được lưu và mọi giá trị đã gõ vẫn còn. Khi bạn rời dao bằng **‹ List**, sang trang khác hoặc bằng **Close**, các thay đổi của bạn cũng được áp dụng. **Revert** bỏ chúng đi. Cửa sổ giữ bản nháp riêng của nó; việc gõ ở đó không ghi đè lên bản nháp riêng của Properties. Chọn một dao trong cửa sổ không làm Properties chuyển sang dao đó.

Một dao đang mở hiển thị tên, số hiệu dao, số me, góc của đường xoắn, vật liệu dao và khả năng cắt tâm. Nó cũng hiển thị chiều dài nhô dao và chiều dài tính từ đường chuẩn trục chính suy ra từ đó. Phép kiểm tra phạm vi kẹp báo cho bạn biết khi chuôi dao nằm ngoài phạm vi kẹp của đầu kẹp dao. Chiều dài nhô dao đi theo chiều dài của dao bên ngoài đầu kẹp dao (rãnh xoắn và chuôi cộng lại) cho đến khi bạn gõ số đo của riêng mình. Nó không bao giờ có thể dài hơn chiều dài đó: trang sẽ báo khi một dao ngắn hơn làm giảm nó. Hình hiển thị mặc định là hình vẽ dao nhìn từ bên theo đúng tỷ lệ.

Khi bạn thêm dao trên một máy có các ổ dao dành riêng, cửa sổ hiển thị số hiệu dao tiếp theo giống với số mà **Add tool** cấp. Máy có tất cả các ổ dành cho đầu dò đang được dùng sẽ nhận một thông báo từ chối cho biết cần làm gì. Nếu tốc độ của dao nằm ngoài dải tốc độ trục chính của máy đang lắp, cửa sổ và công cụ MCP `add_tool` cảnh báo ngay. Phép kiểm tra máy nêu cách khắc phục: sửa tốc độ của dao, hoặc áp dụng chế độ cắt.

Bạn vẫn có thể chọn một dao của tài liệu trong khung Browser để chỉnh sửa các thiết lập của nó trong Properties. **Edit tool shape** mở cửa sổ hình dạng hiện có; nếu Properties đang hiển thị một dao khác, trước hết nó chuyển sang dao này để chỉnh sửa hình dạng. Các chỉnh sửa và lần nhập được ghi vào lịch sử hoàn tác. Một thay đổi hình học có thể làm các nguyên công dùng dao đó trở nên lỗi thời. Hãy tạo lại các nguyên công đó trước khi xuất mã bằng bộ hậu xử lý.

Nguồn **Catalog** trong cửa sổ thư viện dao cung cấp các dao tích hợp sẵn. Chọn **Add** bên cạnh một mục có sẵn để sao chép nó vào tài liệu. Sau đó có thể chỉnh sửa bản sao. Mục **Details** của trình chỉnh sửa lưu nhóm vật liệu, mã sản phẩm, nhà cung cấp, lớp phủ và ghi chú; góc nghiêng đường xoắn nằm ở mục **Geometry**. Chúng đi theo dao trong dự án và trong thư viện. Khi nhập, dao được đối chiếu theo tên, không theo mã sản phẩm.

Mũi taro lưu chiều ren của nó. Trình chỉnh sửa mũi taro có ô chọn **Left-hand tap**. Gợi ý của hàng này cho biết rằng bộ hậu xử lý không khai báo `leftHandTapping` sẽ từ chối mũi taro này khi xuất mã. Các dao cũ hơn là loại chiều phải. Bộ hậu xử lý Haas xuất chu trình taro cứng ren trái dưới dạng G74 với M04. Mỗi bộ hậu xử lý tích hợp khác không xuất chu trình taro ren trái nào, vì vậy CamCraft từ chối mũi taro ren trái trên đó khi xuất mã, trước khi bất kỳ tệp NC nào được ghi. Thông báo nêu tên nguyên công: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Đầu ra cho ren phải không thay đổi. Chiều ren đi theo dao trong dự án, thư viện dao và khi hoàn tác.

Dao cắt cũng lưu chiều cắt của nó. Mỗi loại dao làm quay trục chính đều có hàng **Left-hand cutter (M4)**. Dao cắt chiều trái được xuất với `M4`. Bộ hậu xử lý không thể đảo chiều trục chính sẽ từ chối dao cắt chiều trái và nêu tên nó, cả khi tạo lẫn khi xuất mã. Việc đổi chiều cắt làm các nguyên công dùng dao đó trở nên lỗi thời. Dự án có dao cắt chiều trái cần tệp dự án phiên bản 83 trở lên.

Chọn **Edit tool shape** để mở `Tool shape: <name>`. Thư viện đầu kẹp dao đứng đầu tiên, tiếp theo là các thẻ **Body** và **Profile**. Thân khối nhập vào và biên dạng vẽ được chỉnh sửa tại đó; Properties giữ các thiết lập của dao. **Close** đóng cửa sổ hình dạng và giữ lại dao.

Bản xem trước nhìn ngang vẽ các dải của đầu kẹp dao được dùng khi kiểm tra va chạm. Với đầu kẹp dao mặc định của máy mà bạn chưa thay đổi, nó bao gồm cả phần trụ tham số tối thiểu theo hướng an toàn mà các phép kiểm tra sử dụng. Khung nhìn thân khối 3D xuất hiện khi một nút Pick đang được kích hoạt để chọn đỉnh dao hoặc trục của dao.

Bản xem trước 3D của cửa sổ thư viện dao vẽ các rãnh thoát phoi xoắn trên mỗi dao có phần cắt: dao phay ngón, dao phay cầu và dao phay bo góc, dao phay côn (vát mép), các dao phay rãnh then bán nguyệt, rãnh chữ T, đuôi én và lollipop, dao phay định hình, các dao phay ren, mũi khoan xoắn và mũi taro. Số me và góc xoắn của đường xoắn được lấy từ dao. Dao tiện, đầu dò, điện cực cùng các dụng cụ cắt bằng tia và bằng dây vẫn giữ mô hình tròn xoay trơn. Các rãnh xoắn chỉ là hình ảnh: các phép kiểm tra va chạm, lẹm dao và kiểm tra kết quả cắt, phần mô phỏng và các đường chạy dao vẫn dùng toàn bộ đường bao tròn xoay của dao. Giao diện màu (theme) tô màu đầu kẹp dao, chuôi dao và rãnh xoắn bằng các khóa `tool_model_holder`, `tool_model_shank` và `tool_model_flute`.

**Waterjet nozzle** là một loại dụng cụ cắt dành cho máy cắt tia nước (xem [Các loại máy](@/guide/check-and-post/machines.md)).

**Dao phay rãnh chữ T, rãnh then bán nguyệt và đuôi én** cắt một phần undercut bằng nguyên công [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut). Đường kính là đường kính của đầu dao, chiều dài lưỡi cắt là chiều cao của đầu dao, còn đường kính và chiều dài chuôi dao là của phần cổ dao. Dao đuôi én còn có **Flank angle**, là góc giữa bề mặt đáy và mặt bên của nó, và **Corner radius**, là bán kính của góc ở đỉnh dao. Đầu dao rộng nhất tại đường xích đạo của góc đó, cao hơn đỉnh dao một lượng bằng bán kính góc; bán kính góc bằng 0 là góc nhọn. Hình học undercut, các phép kiểm tra lẹm dao và mô phỏng phôi đều đọc bán kính góc, và trình chỉnh sửa dao hiển thị giá trị này.

**Lollipop cutter** có đầu cầu trên một cổ dao nhỏ hơn. Đường kính là đường kính của đầu cầu. Chiều dài lưỡi cắt cho biết vị trí cổ dao tách khỏi đầu cầu, không phải chiều cao của đầu cầu: đầu cầu còn kéo dài đến một đường kính phía trên đỉnh dao. Đầu cầu 10 mm với cổ dao 4 mm chấp nhận chiều dài lưỡi cắt từ 5 mm đến khoảng 9.583 mm; chiều dài lưỡi cắt 10 mm bị từ chối. Đường kính và chiều dài chuôi dao là của phần cổ dao, và dao cắt đã khai báo phải chứa trọn đầu cầu. Các phép kiểm tra lẹm dao và mô phỏng phôi xét toàn bộ đầu cầu.

**Centre cutting** cho biết dao cắt có thể ăn dao dọc trục vào vật liệu hay không. Hãy đặt theo thông số kỹ thuật của dao thực. Dao tiện còn có các thiết lập hướng dao hoặc góc đã chạm dao. Chúng mô tả điểm được chạm dao trên máy; xem [Tiện](@/guide/operations/operations-turning.md).

### Dao tiện trong danh mục

Năm dao tiện của danh mục tích hợp sẵn (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` và `TD-1732-60`) khai báo vật liệu dao là carbide, nên phần gợi ý chế độ cắt có kết quả cho chúng. `TN-1600-0R8` bắt đầu ở 2500 rpm, nằm trong giới hạn trục chính của máy Tormach 15L Slant-PRO, nên nguyên công tiện mặt đầu (Facing) đầu tiên trên máy đó xuất mã được.

## Chế độ cắt cho gỗ và nhựa

Trên thẻ **Feeds** của một nguyên công, mở **Cutting data** và chọn **Workpiece material**. Các lựa chọn gồm có **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** và **HDPE**. Danh sách còn có kim loại **Copper (C11000)**, với các hàng chế độ cắt riêng. Hãy khai báo cả **Tool material** và **Flutes** của dao. Phần gợi ý hiển thị tốc độ cắt, lượng ăn dao mỗi răng, rpm của trục chính và tốc độ tiến dao. **Apply suggestion** ghi giá trị trục chính và tốc độ tiến dao thành một thay đổi có thể hoàn tác; trước đó hãy áp dụng hoặc hoàn lại mọi chỉnh sửa khác trên trang nguyên công.

Ví dụ, với một hốc trên ván ép gia công bằng dao phay ngón carbide, hãy chọn Plywood, Carbide và số me thực tế của dao. Đọc rpm và tốc độ tiến dao được gợi ý cùng mọi ghi chú về giới hạn của máy trước khi áp dụng. Các bảng vật liệu cho máy router dùng đường kính dao cắt để chọn lượng ăn dao mỗi răng. Giới hạn trục chính làm thay đổi rpm được gợi ý và tính lại tốc độ tiến dao ở rpm đó để giữ nguyên lượng ăn dao mỗi răng; phần hiển thị kết quả sẽ cho biết khi điều này xảy ra. Đây là các gợi ý ban đầu: hãy đối chiếu chúng với thông số kỹ thuật của dao cắt và của máy.

Thiếu vật liệu, vật liệu dao hoặc số me thì kết quả là **No suggestion** kèm lý do. Hãy cung cấp dữ liệu được nêu tên; CamCraft không tự đoán. Nhóm **Cutting data** của trình chỉnh sửa dao còn có **Add material row** để lưu rpm và tốc độ tiến dao của riêng bạn cho từng vật liệu. **Apply** lưu các hàng đó. Vật liệu bị lặp, hoặc rpm hay tốc độ tiến dao không dương, sẽ bị từ chối và thông báo nêu tên dao. Các hàng và lựa chọn vật liệu đi theo dự án.

## Recipes (công thức cắt)

Trong cửa sổ thư viện dao, mục **Cutting data** của một dao đang mở chứa một công thức cắt cho mỗi vật liệu gia công. Công thức cắt là tốc độ trục chính và tốc độ tiến dao của dao đối với vật liệu đó. Mục này giải thích điều đó ở phía trên. Hàng của vật liệu phôi có dấu sao. Mỗi hàng cũng hiển thị tốc độ cắt và lượng ăn dao mỗi răng suy ra từ tốc độ trục chính và tốc độ tiến dao của hàng đó.

- **Add material…** thêm một hàng cho vật liệu mà dao chưa có hàng nào.
- **Suggest feeds and speeds** điền tốc độ tiến dao và tốc độ vào một hàng từ các bảng chế độ cắt.
- **Copy recipes from tool…** sao chép các hàng của một dao khác.

Chọn **Apply** để giữ lại các hàng. Hãy đối chiếu từng giá trị được gợi ý với thông số kỹ thuật của dao cắt và của máy.

<a id="holders-and-profiles"></a>

## Đầu kẹp dao và biên dạng

Dao phay không có thân khối tùy chỉnh sẽ dùng hình trụ đầu kẹp dao được xác định bởi đường kính và chiều dài của nó. Thẻ **Profile** của trình chỉnh sửa cung cấp **Draw holder** và **Draw cutter**. Biên dạng đầu kẹp dao tùy chỉnh là một bảng gồm các vị trí dọc trục, bán kính và bán kính cung tùy chọn. Chọn **Apply profile** để lưu nó. **Draw cutter** chỉnh sửa đường bao của phần cắt, cổ dao và chuôi dao; chọn **Apply cutter** để lưu đường bao đó.

**Holder library** bên dưới biên dạng đầu kẹp dao cung cấp sẵn các đầu kẹp dao BT30, BT40, CAT40, Tormach TTS và loại chuôi thẳng. Chọn **Library holder**, đặt chiều dài chuẩn (gauge length) và độ nhô, rồi chọn **Apply holder**. Chiều dài chuẩn được tính từ đường chuẩn của trục chính đến đầu mũi của đầu kẹp dao. Độ nhô được tính từ đỉnh dao đến đầu mũi của đầu kẹp dao. Bộ chọn kiểm tra xem chuôi dao có lắp ghép được với kiểu kẹp đã chọn hay không. Dao lưu đầu kẹp dao đã áp dụng theo tên trong thư viện, và Properties hiển thị đường kính và chiều dài đầu kẹp dao của mục đó. Bảng biên dạng hiển thị đường bao của nó. Nếu bạn sửa một điểm và chọn **Apply profile**, đầu kẹp dao trở thành biên dạng tùy chỉnh.

Đầu kẹp dao từ thư viện là một tham chiếu: tên mục, chiều dài chuẩn (gauge length) và độ nhô của nó đi theo dao. Vì vậy, một mục thư viện đã được sửa đúng sẽ có hiệu lực cho các dao nêu tên mục đó. Mục không xác định hoặc lắp ghép không hợp lệ sẽ bị từ chối và thông báo nêu tên; CamCraft không thay bằng đầu kẹp dao khác. Áp dụng một đường bao không thay đổi thì tham chiếu được giữ nguyên. Sửa một điểm sẽ biến nó thành tùy chỉnh.

**Thay đổi tệp làm mất tương thích:** tham chiếu đầu kẹp dao yêu cầu định dạng dự án phiên bản 70 trở lên, và `.camtools` phiên bản 4 trở lên. Các bản dựng cũ hơn chỉ hỗ trợ dự án phiên bản 69 hoặc thư viện dao phiên bản 3 sẽ từ chối các tệp mới hơn này. Một bản sao dạng vẽ cũ hơn được tải thành biên dạng tùy chỉnh có cùng đường bao. Hình trụ đầu kẹp dao cũ hơn giữ nguyên các kích thước riêng của nó; cả hai đều không bị tự động chuyển thành tham chiếu thư viện.

Thư viện đầu kẹp dao hiện có thêm các loại côn và đầu kẹp dao:

- Các đầu kẹp dao HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 và ISO30 cho router, mỗi loại đều có đầu kẹp dao dùng ống kẹp ER và đầu kẹp dao khóa bên Weldon. Mỗi loại côn HSK cũng là một kiểu lắp trục chính mà tệp mô tả máy có thể nêu tên.
- Các đầu kẹp dao BT50 và CAT50 với đầu mũi ER và Weldon.
- Bầu kẹp dao SK50 (ER16 đến ER50, Weldon) và đầu kẹp dao dùng ống kẹp ER50 trên các côn BT40, CAT40, SK40, BT50, CAT50 và SK50.
- Đầu kẹp dao co nhiệt DIN 69882-8 trên mọi côn, trừ TTS, HSK-A125 và HSK-E25. Bộ chọn gộp chúng thành một mục "<taper> Shrink", ví dụ "HSK-A100 Shrink".
- Đầu kẹp dao giãn nở thủy lực trên HSK-A63, cho các lỗ kẹp từ 6 đến 32 mm. Bộ chọn hiển thị một hàng, "HSK-A63 Hydraulic". Thân được vẽ thành một hình trụ thẳng duy nhất, rộng hơn đầu kẹp dao thật, nên việc kiểm tra nghiêng về phía an toàn.
- Ống kẹp ER tích hợp sẵn từ ER11 đến ER40. Một đầu kẹp dao ER tích hợp sẵn, một ống kẹp và một dao nguyên khối tích hợp sẵn tạo thành một chồng dao.

Thẻ **Holders** của cửa sổ thư viện dao mở trang **Holders**. Ô tìm kiếm của trang, **Search taper, clamp, size or name**, đọc côn, kiểu kẹp, một kích cỡ và tên. Các bầu kẹp dao của thư viện nằm trong các mục thu gọn được, mỗi côn một mục; các bầu kẹp dao của riêng bạn nằm trong một danh sách riêng. Nhấp vào một bầu kẹp dao, hoặc nhấn Enter hay Space trên hàng đang được chọn, để xem thông tin của nó và các dao đang dùng nó. Không thể chỉnh sửa bầu kẹp dao tích hợp sẵn. Chọn **Copy as user holder** để tạo một bầu kẹp dao mà bạn có thể chỉnh sửa. Bầu kẹp dao của người dùng mở ra trong một biểu mẫu: côn, kiểu kẹp, dải kẹp, chiều dài chuẩn và các đường kính. Một bản vẽ thể hiện đầu trục chính và dải chuôi dao. **Apply** cập nhật mọi dao đang dùng bầu kẹp dao đó trong một bước hoàn tác. CamCraft từ chối chỉnh sửa làm hỏng sự lắp ghép của một dao, và nêu tên dao đó.

Trong biểu mẫu, **Body diameter** là phần thép rộng nhất của thân bên dưới mặt bích. Chỉ bầu kẹp dao co nhiệt mới chỉnh sửa được giá trị này: thân ER hoặc Weldon rộng bằng phần mũi của nó, nên hãy chỉnh **Nose diameter** ở đó. **Largest diameter** là trường chỉ đọc và hiển thị giá trị của bản vẽ: mặt bích hoặc thân, tùy phần nào rộng hơn. Bầu kẹp dao co nhiệt có thân bị mặt bích che phủ không thể được đọc lại với thân nhỏ hơn phần thép của nó: biểu mẫu và công cụ MCP `edit_user_holder` từ chối và nêu tên bầu kẹp dao đó, hoặc bầu kẹp dao sẽ mở trong trình chỉnh sửa chi tiết.

**Export…** ghi các bầu kẹp dao người dùng của tài liệu vào một tệp bầu kẹp dao (`.camcomponents`). **Import…** đọc một tệp như vậy và thêm các bầu kẹp dao trong đó thành bầu kẹp dao người dùng của tài liệu, trong một bước hoàn tác. Các công cụ MCP `export_holders` và `import_holders` làm việc tương tự.

Biểu mẫu bầu kẹp dao người dùng cũng có thể chỉnh sửa đường bao theo từng điểm. **Edit outline…** mở lưới **Outline points**: mỗi điểm một hàng, với **Height** và **Radius** của điểm tính bằng mm, cùng một biểu tượng thùng rác để xóa điểm. **Add point** thêm một hàng, và **Cancel outline** hủy chỉnh sửa. Mỗi ô nhận một độ dài từ 0 đến 1000 mm; giá trị không phải là độ dài, hoặc nằm ngoài dải đó, sẽ bị từ chối kèm tên ô (ví dụ "Point 3 radius must be from 0 to 1000 mm") và không thay đổi gì. Hai điểm nằm trên đường tâm của bầu kẹp dao, và mọi điểm mà nếu xóa đi sẽ còn ít hơn ba điểm, không có biểu tượng thùng rác. **Apply outline** cũng nhận cả giá trị bạn đang gõ dở; đây là một bước hoàn tác và cập nhật mọi dao đang dùng bầu kẹp dao đó. **Import model (STEP)…** lấy đường bao từ tệp `.step` hoặc `.stp`. Với bầu kẹp dao có chức năng kẹp (ống kẹp ER, lỗ Weldon hoặc lỗ kẹp co nhiệt), đường bao phải bao phủ bầu kẹp dao từ mặt đầu phần mũi lên đến đường chuẩn, và trên suốt đoạn đó bán kính của nó phải lớn hơn bán kính của chuôi dao lớn nhất mà bầu kẹp dao kẹp được. Đường bao hoặc thân khối STEP nằm bên trong lỗ mà nó kẹp sẽ bị từ chối và được nêu tên, kèm chiều cao và bán kính, và không có gì được áp dụng. Cả hai nút đều bị vô hiệu hóa khi các trường còn thay đổi chưa được áp dụng.

Hãy kiểm tra các kích thước so với cụm lắp ráp thực tế. Một mục trong thư viện không đo bầu kẹp dao đã lắp trên máy của bạn.

<a id="imported-and-modular-tool-bodies"></a>

## Thân dao nhập từ tệp và thân dao dạng mô-đun

Hãy thêm dao trước khi nhập thân khối. Trên **Body**, chọn **Import body…** rồi chọn một mô hình bầu kẹp dao hoặc cụm lắp ráp dạng STEP, STL hoặc OBJ. Với dao dùng trên trục chính, hãy đặt **Tool axis (model direction, tip to spindle)** và **Tip offset (model origin above the tip)**. **Pick tip** và **Pick axis** có thể đặt các giá trị này từ phần xem trước. Chọn **Apply body** để lưu vị trí đặt. Thao tác xoay góc nhìn, thu phóng và chọn làm thay đổi phần xem trước cho đến khi được áp dụng.

Bầu kẹp dao tiện dùng phương hướng tâm, phương trục chính và một điểm mũi dao trong hệ tọa độ tiện. Cán dao tiện lỗ có thể chọn hệ tọa độ thân của nó. Hãy kiểm tra phần xem trước và mọi thiết lập vùng mảnh cắt trước khi áp dụng thân khối.

Thân khối nhập từ tệp có thể chứa nhiều phần mô-đun. Mục **Assembly** liệt kê từng phần và các hệ tọa độ có tên của nó. Chọn **Attach piece…** để thêm một đầu chuyển tiếp hoặc bộ phận kẹp dạng STEP, STL hoặc OBJ. Để trống các trường **Target CSYS** và **Piece CSYS** là yêu cầu tự động tạo ràng buộc giữa một cặp `MCS` và `CSW` duy nhất theo ISO 13399. Để giải quyết trường hợp ràng buộc không rõ ràng, chọn **Target piece** và nhập tên của hai hệ tọa độ. Danh sách phần dùng chỉ số bắt đầu từ số không. **Remove** xóa một phần dưới dạng thay đổi có thể hoàn tác; lệnh này không thể xóa phần cuối cùng còn lại.

STL và OBJ không mang theo các hệ tọa độ STEP có tên. Nếu lắp ráp tự động không có hệ tọa độ phù hợp, hãy dùng các mô hình STEP phù hợp có chứa hệ tọa độ được đặt tên hoặc các tùy chọn đặt vị trí tường minh có sẵn qua [MCP](@/guide/automate/mcp.md). CamCraft từ chối các ràng buộc bị thiếu hoặc không rõ ràng thay vì phỏng đoán. Thân khối đã ghép được lưu cùng dự án và thư viện dao.

**Clear body** xóa thân khối đã áp dụng. Khi đó dao phay trở về hình trụ bầu kẹp dao của nó. Dao tiện không có thân khối thì không có bầu kẹp dao được đánh giá. Hãy đọc các cảnh báo của nguyên công và phần [các trường hợp từ chối](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Chi tiết dao và chồng chi tiết

Một dao có thể được tạo từ các chi tiết: ví dụ một bầu kẹp dao, một ống kẹp và một thân dao cắt, hoặc một bầu kẹp dao máy tiện và một mảnh cắt. Danh sách các chi tiết tạo nên một dao là chồng chi tiết của nó. Tài liệu lưu một bảng các chi tiết dùng chung. Một lần chỉnh sửa một chi tiết sẽ cập nhật mọi dao đang dùng nó trong một bước hoàn tác, và các nguyên công của những dao đó chuyển sang Stale. CamCraft từ chối việc xóa một chi tiết mà dao đang dùng, cũng như một chồng có các chi tiết không lắp ghép được, và nêu tên cụ thể.

CamCraft đọc mã mảnh cắt ISO 1832 và mã bầu kẹp dao ISO 5608. Phần mềm kiểm tra rằng mảnh cắt lắp ghép được vào đế của bầu kẹp dao và chuôi dao lắp ghép được vào khớp nối. Mỗi chỗ không khớp đều có lý do được nêu rõ.

Trong cửa sổ thư viện dao:

- Thẻ **Tool** hiển thị **Component stack** của dao. **Apply stack** áp dụng chồng đó trong một bước hoàn tác. **Detach to standalone tool** giữ lại dao nhưng bỏ các liên kết của nó đến các chi tiết.
- Chồng chi tiết hiển thị chiều dài chuẩn, đường kính cắt và bán kính góc của cả chồng. **Swap** đặt một chi tiết lắp ghép được vào vị trí của một chi tiết, trong một bước hoàn tác.
- Nguồn **My library** hiển thị thư viện chi tiết của bạn và bảng chi tiết của tài liệu. **Show compatible parts** chỉ hiển thị các chi tiết lắp ghép được với chi tiết đã chọn.
- Trình chỉnh sửa chi tiết cho phép sửa tên, mã mảnh cắt và chiều dài chuẩn của bầu kẹp dao. **Apply** của trình này cập nhật mọi dao được tạo từ chi tiết đó, trong một bước hoàn tác.

Dao phay mặt đầu và dao phay ngón gắn mảnh nhiều đế lấy toàn bộ bản ghi dao từ các chi tiết của tài liệu: số me, chiều dài lưỡi cắt, khả năng cắt tâm, vật liệu dao và các hàng chế độ cắt. Một lần chỉnh sửa mảnh cắt dùng chung sẽ cập nhật mọi dao như vậy.

Cán dao tiện lỗ đặt trong bạc VDI có lỗ tròn hoặc lỗ Weldon cũng tạo thành một dao tiện. Chồng chi tiết nằm trên trạm dọc trục, hướng dao được suy ra từ chiều trái/phải của đế và của mảnh cắt, và cán dao tựa vào cữ chặn trong lỗ mà bạc khai báo, hoặc nằm ở chiều dài nhô dao đã khai báo của nó. Chiều dài nhô dao là giá trị **Stick-out** ở hàng của cán dao: khoảng cách từ mặt đầu phần mũi của lỗ đến điểm cắt. Cách này cũng dùng được với lỗ xuyên không có cữ chặn; khi đó cữ chặn đã khai báo chỉ giới hạn độ sâu mà cán dao có thể vào. Chiều dài nhô dao đã khai báo được ưu tiên hơn cữ chặn trong lỗ, và đầu chuyển tiếp đặt trong lỗ cũng có thể khai báo giá trị này. Các giá trị của chồng hiển thị chiều dài nhô dao và tỷ số của nó so với đường kính cán dao. Các dải khoảng hở được đọc trên các thân khối của cả chồng, gồm cả bạc và cán dao, với cán dao ở chiều dài nhô dao đã khai báo. Chiều dài nhô dao bằng 0 hoặc nhỏ hơn, không để lại phần chuôi dao nào trong lỗ, hoặc đẩy chuôi dao vượt quá cữ chặn trong lỗ sẽ bị từ chối và được nêu tên. Lỗ không chạy dọc theo đường tâm của bạc, khối VDI, và chồng trong đó một chi tiết có thân khối dao tiện còn chi tiết khác không có đều bị từ chối và được nêu tên; xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

CamCraft cũng cảnh báo, nhưng không chặn thao tác nào, khi một cán dao hoặc đầu chuyển đổi lắp trong lỗ gá tròn hoặc lỗ gá kiểu Weldon nhô ra quá 4 x đường kính chuôi dao (D) của nó, hoặc khi phần chuôi dao được kẹp trong lỗ gá ngắn hơn 3 x D. Đây là các giới hạn khuyến nghị mà CamCraft đưa ra cho cán dao tiện lỗ bằng thép. Cụm ghép hiển thị cảnh báo (ví dụ "overhang 4.6 x D exceeds 4 x D"), và phản hồi MCP `get_tool_assembly` đưa ra danh sách `warnings` tại vị trí lắp đó. Chuôi dao không rõ đường kính thì không có cảnh báo. Hãy kiểm tra giới hạn thực tế của nhà sản xuất cho cán dao của bạn.

Có thể dựng một dao tiện từ một đầu kẹp dao tiện hoặc cán dao tiện lỗ và một mảnh cắt. **Component stack** cung cấp các đầu kẹp dao tiện và các mảnh cắt lắp ghép được với chúng. Nó hiển thị bán kính mũi dao, hướng và đường tròn nội tiếp. Cụm ghép cho ra điểm mũi dao tính theo tâm mũi, hướng (1 đến 8), bán kính mũi dao và một thân khối khoảng hở chung cho cả cụm. Khi sửa mảnh cắt, mọi dao dùng mảnh cắt đó đều được cập nhật.

Dự án lưu bảng chi tiết của nó và cụm ghép chi tiết của từng dao (phiên bản tệp dự án 84). Các chi tiết của riêng bạn nằm trong thư viện chi tiết người dùng, `components.camcomponents`, bên cạnh các đầu kẹp dao tích hợp sẵn và các dao khởi đầu. **Save to My library** thêm một chi tiết vào đó. Thay đổi trong thư viện chỉ đi vào dự án khi bạn chọn **Sync from library**, và đó là một bước hoàn tác. Việc mở dự án không bao giờ tự áp dụng thay đổi của thư viện.

Thư viện chi tiết cũng lưu các thông số dao phay của một chi tiết và dữ liệu vận hành của một mảnh cắt, dưới dạng các mục tùy chọn. **Sync from library** sao chép vào tài liệu các giá trị mà mục thư viện có nêu, qua cùng thao tác sửa chi tiết và trong một bước hoàn tác chung với các dao phụ thuộc vào nó. Mục thư viện cũ thiếu một trường nào đó thì giá trị của tài liệu được giữ nguyên. Thư viện vẫn từ chối thân khối máy tiện và bản ghi lưới.

Chừng nào tệp thư viện chưa tồn tại, **My library** hiển thị "My library is empty" và nêu đường dẫn nơi lần lưu đầu tiên sẽ tạo tệp đó. **Change location…** trên dòng đó mở hộp thoại chọn thư mục và chuyển **My library** đến thư mục bạn chọn; **Default location** đưa về vị trí mặc định. Lựa chọn này được giữ sau khi khởi động lại. CamCraft kiểm tra thư mục mới trước: đường dẫn tương đối, thư mục không tồn tại hoặc tệp thư viện ở đó không đọc được sẽ bị từ chối với thông báo "My library location not changed: ..." và vị trí cũ được giữ nguyên. Thư mục mới chưa có tệp thư viện sẽ nhận một bản sao các mục của riêng bạn; tệp cũ không bị động đến.

**Body from file…** trong trình sửa chi tiết đặt thân khối của một chi tiết từ tệp STEP, STL hoặc OBJ, trong một bước hoàn tác, và trong bước đó mọi dao dựng từ chi tiết này được dựng lại. Chọn kiểu đánh giá thân khối: Trục chính (Spindle) hoặc Máy tiện (Lathe). Tệp STEP mang theo các hệ tọa độ ISO 13399 của riêng nó; với tệp STL hoặc OBJ, nhóm **Mesh body** nhận tên, gốc tọa độ, trục toạ độ Z và trục toạ độ X cho mỗi hệ tọa độ (**Add frame**, **Remove frame**). Nhóm này hiển thị tên tệp đã lưu và các hệ tọa độ dưới dạng văn bản chỉ đọc. Lời từ chối hiện trên dòng báo lỗi của trình sửa với tiền tố "mesh body not set:" (chưa đặt được thân khối lưới). Khi sửa thân khối bằng tay, bản ghi về tệp bị bỏ. Trong bản chạy trên trình duyệt, nút này bị vô hiệu hóa, giống như **Attach piece…**.

Các tác nhân (agent) dùng cùng các lệnh này thông qua `list_tool_components` và các công cụ khác của [MCP](@/guide/automate/mcp.md).

## Công thức cho mỏ cắt plasma

Một mỏ cắt plasma có thể mang các công thức chế độ cắt cho một vật liệu và một chiều dày tấm chính xác. Một công thức lưu tốc độ tiến dao khi cắt, mạch cắt và dữ liệu xuyên thủng và chiều cao (tùy chọn). Dự án, thư viện dao và định nghĩa dao MCP đều giữ lại các dòng này. Trang dao giữ lại chúng nhưng chưa hiển thị chúng như các dòng vật liệu thông thường và chưa có trình sửa công thức.

Công thức đã lưu chưa làm thay đổi nguyên công hay chương trình đã xuất. Xem [Công thức mỏ cắt đã lưu](@/guide/operations/operations-plasma.md#stored-torch-recipes) để biết các trường, việc kiểm tra hợp lệ và các hạn chế hiện tại.

## Nhập và xuất

**Export library…** ghi tất cả dao của tài liệu vào một tệp `.camtools`, một bảng dao Tormach PathPilot `.csv`, hoặc một thư viện Hurco WinMax `.TCM` (chọn bằng bộ lọc lưu hoặc phần mở rộng). Nếu tên tệp đã chọn không có phần mở rộng, CamCraft thêm `.camtools`. Định dạng gốc là JSON với `format: "camcraft-tools"`, một `version`, `units: "mm"` và một mảng `tools` gồm các bản ghi `{name, definition}`. Trình ghi chọn phiên bản mà dữ liệu dao đã lưu yêu cầu; thư viện có tham chiếu đầu kẹp dao cần ít nhất phiên bản 4. Thư viện có dao cắt trái cần phiên bản 7. Phiên bản 8 mang theo các chi tiết dao và các cụm dao ghép. Khi nhập, các chi tiết dao được thêm trong cùng bước hoàn tác và chi tiết có nội dung giống nhau được dùng lại. Chi tiết khác nhưng có cùng id bị từ chối. Chiều dài trong `.camtools` vẫn tính bằng milimét ngay cả khi màn hình dùng inch. Số hiệu dao của bộ điều khiển thuộc về tài liệu và không được lưu trong các định nghĩa `.camtools`.

**Import library…** chấp nhận các tệp `.camtools` hoặc `.json` ở định dạng gốc này, các bảng dao phay Tormach PathPilot `.csv`, và các thư viện dao Hurco WinMax `.TCM`. Nó cũng chấp nhận một mảng JSON trần gồm các bản ghi `{name, definition}`, chẳng hạn các dao được MCP `get_job` liệt kê. Chỉ riêng phần mở rộng `.json` không làm cho thư viện của nhà cung cấp trở nên tương thích. Định dạng thư viện của Fusion và HSMWorks không được hỗ trợ.

Chọn chế độ nhập trước khi mở tệp:

| Chế độ | Tác dụng |
| --- | --- |
| **Add (rename duplicates)** | Giữ các dao hiện có. Bỏ qua dao giống hệt. Đổi tên một dao khác nhưng trùng tên đã dùng thành `Name (2)`, sau đó là hậu tố còn trống tiếp theo. |
| **Update same-named** | Cập nhật tại chỗ các dao có tên trùng khớp. Giữ nguyên số hiệu dao trên bộ điều khiển và các tham chiếu từ nguyên công của chúng. Thêm các tên mới. |
| **Replace library** | Cập nhật các tên trùng khớp và thêm các tên mới. Xóa các dao của tài liệu không có trong tệp, trừ khi có nguyên công đang dùng dao đó. |

**Import tool holders** (trong **Settings > Tools and import**; menu **Import…** có liên kết đến đó) quyết định các thân khối được nhập có đi kèm dao hay không. Tùy chọn này được chọn sẵn và được ghi nhớ như một tùy chọn của người dùng. Ở chế độ Add, bỏ chọn thì chỉ thêm các bản ghi dao trần. Ở chế độ Update hoặc Replace, bỏ chọn thì giữ nguyên đầu kẹp dao hiện có trong tài liệu; tệp không có thân khối cũng giữ nguyên đầu kẹp dao đó. Đầu kẹp dao được giữ lại phải lắp ghép được với dao nhập vào. Thân khối thay đổi do nhập có thể làm các nguyên công trở thành Stale.

Cùng mục đó của ứng dụng máy tính có dòng **cadmpeg program**: đường dẫn đầy đủ của bộ chuyển đổi cadmpeg cho các tệp CAD gốc. Để trống để tìm trong PATH. Đường dẫn phải là tuyệt đối; đường dẫn bị từ chối được nêu tên trên dòng trạng thái và không thay đổi gì. Chưa có định dạng gốc nào được chuyển đổi qua nó.

Toàn bộ tệp và kế hoạch nhập được kiểm tra trước khi có bất kỳ thay đổi nào. Một lần nhập là một bước hoàn tác. Kết quả cho biết những dao nào đã được thêm, đổi tên, bỏ qua, cập nhật, thay thế hoặc xóa, và những đầu kẹp dao nào đã được nhập vào. Xem [CLI](@/guide/automate/cli.md) và [MCP](@/guide/automate/mcp.md) để trao đổi dữ liệu không cần giao diện.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Bảng dao của máy (Tormach PathPilot và Hurco WinMax)

CamCraft nhập và xuất bảng dao của bộ điều khiển để số hiệu dao và đường kính trong công việc của bạn khớp với máy hoặc trình mô phỏng mà không phải gõ lại từng dòng.

### Tormach PathPilot (.csv)

**Đưa dao từ PathPilot vào CamCraft:**

1. Trên bộ điều khiển PathPilot (hoặc PathPilot Hub), mở thẻ **Offsets** và chọn **Export**.
2. Gõ tên tệp và lưu tệp `.csv`. Trên máy, sao chép tệp sang ổ USB từ thẻ **File**.
3. Trong CamCraft, đặt đơn vị của tài liệu (**mm** hoặc **Inches**) khớp với đơn vị máy PathPilot của bạn (hoặc truyền `"units"` trong các lệnh gọi MCP/script).
4. Mở **Tool library**, chọn chế độ nhập (dùng **Replace library** nếu thay thế một bộ dao hiện có dùng chung các số `T`), và chọn **Import library…** để chọn tệp `.csv`.

CamCraft đọc số hiệu dao (1–1000), đường kính, mô tả và các mã tùy chọn (`R:` bán kính góc, `loc:` chiều dài lưỡi cắt, `<n>FL` số me, vật liệu, và số `[part]` của Tormach) của mỗi dòng có dữ liệu. Nó giữ `Description` của PathPilot làm tên dao và bỏ qua các vị trí dao trống. Các giá trị `Z offset` của PathPilot là giá trị giữ chỗ của máy và không được coi là chiều dài nhô dao; các giá trị `Max RPM` âm (chẳng hạn `-2.0` ở đầu dò) là dấu đánh dấu, không phải tốc độ trục chính. Hãy bổ sung trong CamCraft các trường còn thiếu như số me, chiều dài lưỡi cắt, tốc độ cắt/tốc độ tiến dao và hình học đầu kẹp dao trước khi tạo đường chạy dao.

**Gửi dao từ CamCraft đến PathPilot Hub hoặc máy:**

1. Gán cho mỗi dao số hiệu dao trên bộ điều khiển mà bạn muốn xuất (`1`–`1000`). Khi xuất chương trình, CamCraft ghi các số hiệu dao đó thành `T<n>` (và số bù chiều dài dao `H<n>`).
2. Trong **Tool library**, chọn **Export library…** và lưu với phần mở rộng `.csv` (dùng đơn vị tài liệu khớp với máy PathPilot hoặc cấu hình Hub của bạn). CamCraft ghi dòng tiêu đề bắt buộc `Mill Tool Table` và các cột `Tool number,Description,Z offset,Diameter,...` với các giá trị bù bằng không.
3. Trong PathPilot hoặc PathPilot Hub, mở thẻ **Offsets**, chọn **Import**, và chọn tệp `.csv` đã xuất để trình mô phỏng hoặc máy có cùng số hiệu dao và đường kính như chương trình `.nc` bạn đã xuất. Chạm dao để đo hoặc nhập giá trị bù chiều dài dao theo Z trên bộ điều khiển trước khi cắt.

### Hurco WinMax (.TCM)

**Import library…** cũng đọc được thư viện dao XML `.TCM` của Hurco WinMax, giữ nguyên số hiệu dao, tên, đường kính, số rãnh xoắn, chiều dài rãnh xoắn/chiều dài dao, góc, bán kính mũi, bước ren, tên nhà sản xuất và `AbsoluteGaugeLength` (dùng làm chiều dài chuẩn của đầu kẹp dao). Các mã `ToolType` của Hurco được ánh xạ chặt chẽ sang các loại dao của CamCraft; mọi loại dao WinMax mà CamCraft không có loại tương ứng (chẳng hạn dao phay rãnh then, dao đuôi én, dao bo tròn góc hoặc dao khỏa mặt sau) đều bị từ chối, kèm thông báo nêu tên loại đó, chứ không bị đoán.

**Export library…** với phần mở rộng `.TCM` sẽ ghi XML UTF-8 có BOM và ký tự xuống dòng CRLF, chỉ chứa các trường hình học dao do CamCraft quản lý. Trạng thái của bộ điều khiển (`UsedTime`, `Flags`, `GeometryFlags` và các chỉ số offset đầu dò) được lược bỏ, nên việc nhập vào WinMax không đặt lại tuổi thọ dao hay dữ liệu đầu dò. Việc bộ điều khiển WinMax 9.01 có chấp nhận các tệp `.TCM` một phần được xuất ra hay không vẫn cần được xác minh trên máy.

Giá trị mà tệp ghi cho `AbsoluteGaugeLength` tùy thuộc vào đầu kẹp dao của dao:

| Đầu kẹp dao | `AbsoluteGaugeLength` |
| --- | --- |
| Không có thân đầu kẹp dao | Chiều dài đầu kẹp dao của dao, như đã nhập trên dao |
| Đầu kẹp dao trong thư viện (được chọn, hoặc mặc định của máy) | Chiều dài chuẩn trong thư viện |
| Thân đầu kẹp dao tiện (cán dao tiện lỗ) | Chiều dài đầu kẹp dao của dao, như đã nhập trên dao |
| Biên dạng đầu kẹp dao được vẽ, thân đầu kẹp dao được nhập, cụm chi tiết xếp chồng | Không có tệp: việc xuất từ chối dao đó |

Đầu kẹp dao được vẽ hoặc được nhập, hoặc một chồng cụm lắp ghép, không khai báo chiều dài dao tính từ đường chuẩn trục chính (gauge length), và không rõ bộ điều khiển WinMax làm gì với dao thiếu phần tử đó. Việc xuất từ chối dao như vậy, nêu đích danh nó và không ghi tệp nào. Hãy xuất nó sang `.camtools`, định dạng giữ nguyên vẹn đầu kẹp dao.

Lệnh xuất cũng từ chối dao có đường kính đầu kẹp dao mà tệp không thể lưu được: khi nhập, dao có chiều dài chuẩn được gán một đầu kẹp dao có đường kính gấp hai lần đường kính chuôi dao, tối thiểu 20 mm. Đầu kẹp dao rộng hơn, chẳng hạn đầu kẹp dao trong thư viện, bị từ chối, kèm thông báo nêu tên; hãy dùng `.camtools` để giữ lại nó.

## Đánh số dao

**Tool number** đặt số dao trên bộ điều khiển của máy. Khi giá trị là số không, CamCraft dùng vị trí của dao trong danh sách dao của tài liệu, bắt đầu từ một. Số được chỉ định rõ phải nằm trong khoảng từ 1 đến 99999. Máy có thể khai báo giới hạn nhỏ hơn của bộ điều khiển (`tooling.max_tool_number`, xem [Máy](@/guide/check-and-post/machines.md)); mọi bộ hậu xử lý đều từ chối số hiệu dao lớn hơn giới hạn đó. Số hiệu dao cung cấp từ `T` được xuất ra và số hiệu của ô nhớ bù chiều dài dao (không phải giá trị bù) ở những chỗ bộ hậu xử lý đó dùng đến. Các dao được nhập từ bảng `.csv` của PathPilot hoặc `.TCM` của Hurco giữ nguyên số trên bộ điều khiển của tệp (`T<n>`), và việc nhập là một bước có thể hoàn tác.

Hai dao khác nhau không thể dùng cùng một số được chỉ định rõ. Một bước kiểm tra sau đó của bộ hậu xử lý cũng phát hiện trường hợp số được chỉ định rõ trùng với số tự động theo vị trí trong danh sách. Việc kiểm tra áp dụng cho các dao được dùng trên từng máy, kể cả các dao được dùng bởi những gá đặt khác nhau trên máy đó. Trước khi xuất chương trình, hãy gán các số riêng biệt khớp với bảng dao của máy thực.

## Các trường hợp từ chối thường gặp

| Thông báo hoặc tình trạng | Hành động |
| --- | --- |
| `the document has no tools to export` | Thêm một dao trước khi xuất. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, phiên bản không được hỗ trợ hoặc đơn vị không được hỗ trợ | Dùng tệp `.camtools`, tệp `.csv` của PathPilot hoặc tệp `.TCM` của Hurco hợp lệ. Giữ nguyên hàng 1 của PathPilot. |
| Một dao xuất hiện hai lần, không có tên hoặc có kích cỡ không hợp lệ | Sửa bản ghi được nêu tên. Các kích cỡ phải hữu hạn và hợp lệ đối với loại dao. |
| Loại dao Hurco không có loại dao CamCraft tương ứng | Xóa hoặc chuyển đổi loại dao Hurco không được hỗ trợ đã được nêu tên (ví dụ dao phay rãnh then, dao đuôi én hoặc dao khỏa mặt sau). |
| `tool number T<n> is already '<other>'s` | Trước tiên hãy dùng chế độ **Replace library** hoặc đánh số lại dao bị trùng trong tài liệu. |
| `nothing to import` | Mọi dao được nhập đều đã khớp với tài liệu. Không cần thay đổi gì. |
| `replace would remove tool` | Giữ dao đó trong thư viện hoặc gán dao khác cho nguyên công được nêu tên. |
| Thân khối được giữ lại hoặc được nhập không lắp ghép vừa | Sửa kích thước hoặc vị trí đặt của dao và thân khối. Lệnh nhập không áp dụng bất cứ thay đổi nào. |
| Một ràng buộc ghép bị thiếu hoặc không xác định duy nhất | Cung cấp các khung tọa độ cần thiết và chọn hệ tọa độ đích cùng hệ tọa độ của phần được ghép đã được nêu tên. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Dùng bộ hậu xử lý Haas, bộ này ghi mũi taro ren trái thành G74. Trên mỗi bộ hậu xử lý khác, hãy dùng mũi taro ren phải hoặc gia công ren theo cách khác. |
| `would both post as T` | Gán cho hai dao được nêu tên các số khác nhau trên bộ điều khiển. |

Các bước kiểm tra này không thay thế cho việc đo đạc, một bảng dao đúng của máy hay [chạy thử kiểm chứng chương trình](@/guide/fundamentals/proving-out.md).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

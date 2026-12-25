> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Điều khiển SolidCraft và CamCraft bằng một tác tử bên ngoài

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Một client MCP bên ngoài, chẳng hạn Claude Code, có thể kết nối với cả hai ứng dụng trên máy tính trong cùng một cuộc hội thoại. SolidCraft tạo chi tiết. CamCraft nhập hình học đã lưu và lập chương trình cho các đường cắt của chi tiết. Đây không phải là AI Chat tích hợp sẵn của CamCraft đóng vai trò client của SolidCraft.

Hướng dẫn này dùng các tệp cục bộ và hai cửa sổ ứng dụng hiển thị trên màn hình. Hướng dẫn dừng ở bước kiểm tra bằng phần mềm. Nó không chạy máy và không xác lập độ an toàn của máy. Các ví dụ lệnh đã được đối chiếu với mã nguồn và phần trợ giúp, nhưng chưa được chạy thử thành một phiên hai ứng dụng hoàn chỉnh. Hãy dùng lược đồ công cụ của các phiên bản bạn đã cài đặt.

## Kết nối cả hai cửa sổ

Trước tiên, hãy cài đặt cả hai ứng dụng trên máy tính và các CLI tương ứng. Đưa các CLI vào `PATH`, hoặc dùng đường dẫn đầy đủ đến tệp thực thi của chúng ở các phần bên dưới. Tạo một thư mục cục bộ dành riêng cho ví dụ này. Thư mục phải tồn tại trước khi SolidCraft khởi động. Ở mọi chỗ bên dưới, hãy thay `/home/USER/cad-cam-demo` bằng đường dẫn tuyệt đối của thư mục đó. Không cấp cho tác tử quyền truy cập toàn bộ thư mục home của bạn.

Khởi động các ứng dụng trong các terminal riêng:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Đây là hai cổng loopback khác nhau, không phải URL HTTP. Hãy giữ chúng ở phạm vi cục bộ; không chuyển tiếp chúng đến máy tính khác và không để chúng lộ ra công khai. SolidCraft đọc token điều khiển từ tệp mà ứng dụng của nó ghi cho cổng đó. Không sao chép token vào cuộc trò chuyện hoặc cấu hình client. Xem [tài liệu MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) công khai của SolidCraft để biết về các gói chạy trong sandbox và cách tìm tệp token.

Với Claude Code, hãy gộp các mục này vào `.mcp.json` của dự án. Giữ nguyên mọi mục đã có. Thay tên tệp thực thi bằng đường dẫn đầy đủ nếu cần. Trên Windows, hãy thoát ký tự dấu gạch chéo ngược trong đường dẫn JSON thành `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Khởi động lại client và phê duyệt hai mục máy chủ. Mỗi máy chủ phía client giao tiếp MCP qua stdio. Mỗi CLI làm cầu nối đến cửa sổ ứng dụng của riêng nó. Với client MCP khác, hãy dùng định dạng cấu hình máy chủ stdio của client đó với cùng các lệnh và mảng đối số; `.mcp.json` là tệp riêng của Claude Code. Không đăng ký các cổng này làm điểm cuối Streamable HTTP.

Dùng danh sách công cụ của client để xác nhận cả hai kết nối. Yêu cầu SolidCraft thực hiện `version {}` và `inspect_design {}`. Yêu cầu CamCraft thực hiện `get_job {}`. Xác nhận rằng các phản hồi mô tả đúng những cửa sổ bạn định dùng trước khi thực hiện thay đổi. Client có thể thêm tên máy chủ làm tiền tố cho tên công cụ. Trong hướng dẫn này, **SolidCraft** và **CamCraft** chỉ máy chủ; các tên viết dạng mã là những công cụ mà mỗi máy chủ công bố, chưa có tiền tố riêng của client.

Nếu không có `--connect`, CamCraft tạo một tài liệu headless (không có giao diện) riêng. Cửa sổ của CamCraft sẽ không hiển thị các chỉnh sửa đó. Máy chủ headless của nó ghi lại các liên kết mô hình nhưng không chạy trình theo dõi tệp của cửa sổ.

## Ví dụ: một tấm có một lỗ xuyên

Dùng các tài liệu ví dụ trống, không dùng công việc đã có. Lưu mọi công việc đang làm trước khi bắt đầu. Nói với tác tử:

> Dùng SolidCraft để tạo một tấm theo đơn vị milimét, kích thước 40 x 30 x 10, có một lỗ xuyên 6 mm tại X20 Y15. Lưu nó cục bộ. Nhập nó vào CamCraft và chuẩn bị một nguyên công khoan trên phôi đã cắt sẵn đúng cỡ. Tạo đường chạy dao và kiểm tra, nhưng không chạy hậu xử lý. Hỏi trước khi thay đổi máy hoặc bộ hậu xử lý. Dừng lại khi có bất kỳ lỗi nào hoặc kích thước không như mong đợi. Không gửi ảnh chụp màn hình hay dữ liệu CAD đến nhà cung cấp đám mây khi chưa có sự cho phép rõ ràng của tôi.

### 1. Tạo và lưu chi tiết trong SolidCraft

Kiểm tra rằng đơn vị tài liệu của SolidCraft là milimét. Dùng công cụ `describe_command` của nó với `{"id":"solid.box"}` và `{"id":"solid.hole"}` để kiểm tra quy cách của các lệnh đã cài đặt. [Tài liệu tham chiếu dựng mô hình](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) công khai mô tả dạng của các lệnh này. Gửi từng dòng đến **SolidCraft**, theo đúng thứ tự:

| Công cụ | Đối số |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Khối hộp bắt đầu từ góc thấp của nó, không phải từ tâm. Lỗ không có `depth` thì xuyên suốt. Kiểm tra để chắc chắn có một thân khối cuối cùng, giới hạn từ [0,0,0] đến [40,30,10], và lỗ đi xuyên qua bề mặt trên. Kiểm tra lỗi của các tính năng trước khi lưu. Giữ bộ nhớ đệm mô hình gốc ở trạng thái bật khi lưu `.sc`. Không coi thông báo thành công của một công cụ là bằng chứng về hình dạng.

CamCraft đọc các tệp chứa `.sc` và `.solidcraft`, nhưng chỉ đọc hình học cuối cùng được lưu trong bộ nhớ đệm của chúng. Nó không chạy lại các tham số, phác thảo hay lịch sử tính năng của SolidCraft. Trình đọc hiện tại yêu cầu:

- một thân khối B-rep cuối cùng, không phải nhiều thân khối, thân lưới hay một thể hiện cụm lắp ráp;
- một thân khối thuộc gốc của thiết kế, không phải thân khối nằm trong một chi tiết (component). CamCraft từ chối thân khối của thiết kế được liên kết, của bản sao được đặt hoặc của chi tiết đã bị di chuyển, và nêu tên thân khối đó. Nó chưa áp dụng vị trí đặt của chi tiết (#6707).
- đơn vị tài liệu `mm`, `cm`, `m`, `in` hoặc `ft` (với mỗi đơn vị, mô hình đều có kích thước thực của nó);
- bộ nhớ đệm hợp lệ, có mã băm SHA-256 của tài liệu và của dữ liệu đều khớp;
- bố cục tệp chứa/bộ nhớ đệm được hỗ trợ và kiểu mã hóa thân khối `SCBREP05`.

Các bố cục bộ nhớ đệm hiện tại là `solidcraft-model-cache/8` và `solidcraft-model-cache/10`, với trình tạo `solidcraft-truck-adapter/4`. Tệp do phiên bản SolidCraft mới hơn lưu có thể không tương thích, ngay cả khi phần mở rộng là `.sc`. Hãy đọc thông báo từ chối; không tìm cách bỏ qua nó và không đổi phần mở rộng.

Nếu việc nhập trực tiếp tệp gốc bị từ chối, hãy dùng `export` của **SolidCraft** với `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Sau đó dùng đường dẫn STEP đó cho bước nhập và liên kết trong CamCraft bên dưới. Khi thiết kế có các thân khối khác, chỉ xuất chi tiết cần dùng; dùng bộ lọc xuất `bodies` của SolidCraft với đúng tên các thân khối. STEP là cách chuyển giao hình học, không phải chuyển lịch sử tham số hay lịch sử giữa các ứng dụng. Bản sao STEP của một thiết kế có thành phần (component) (thiết kế được liên kết, bản sao được đặt hoặc thành phần đã bị di chuyển) là một tệp STEP cụm lắp ráp. CamCraft từ chối tệp đó, có nêu tên, khi cụm lắp ráp di chuyển, xoay hoặc lặp lại một chi tiết, vì nó chưa áp dụng vị trí đặt trong cụm lắp ráp (#6707).

### 2. Nhập và kiểm tra liên kết trong CamCraft

Gửi các lệnh gọi này đến **CamCraft**. Khi được hỏi trong cửa sổ, chỉ cho phép đọc đúng tệp đó:

| Công cụ | Đối số |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Khi nhập từ một tệp, mô hình đã được liên kết sẵn. Trong `get_job`, hãy kiểm tra `models[].source`: mục này ghi lại `path` và `sha256`. Xác nhận các kích thước và hướng đặt trong cửa sổ. Nếu dùng tên mà một mô hình đã có thì mô hình đó bị cập nhật, vì vậy đừng dùng lại `Plate` cho một chi tiết không liên quan.

Để liên kết tường minh một mô hình đã có, dùng `set_model_link` của **CamCraft** với `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Lệnh này ghi lại mã băm hiện tại của tệp; nó **không** nhập tệp. Dùng `import_model` để đồng bộ hình học khác biệt trước khi đặt liên kết. Để ngừng theo dõi, dùng `{"model":"Plate","path":null}` với cùng công cụ đó. `set_model_link` nằm trong sổ đăng ký do `tools.rs::all()` tập hợp. `LinkWatch` là một dịch vụ nội bộ của cửa sổ, không phải công cụ MCP để gọi.

### 3. Tạo nguyên công khoan trong CamCraft

Ví dụ này bắt đầu với phôi đã có sẵn kích cỡ bằng hộp bao ngoài của tấm. Ví dụ không phay mặt đầu phôi và không phay biên ngoài của phôi. Trước tiên, hãy kiểm tra và tự tay phê duyệt lựa chọn máy của ví dụ. Đó là một mẫu trong phần mềm, không phải định nghĩa đã được xác nhận của máy thực tế của bạn.

| Công cụ | Đối số |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Xác nhận rằng `DR-0600` là mũi khoan 6 mm trong danh mục đã cài đặt. Trước khi tạo đường chạy dao, hãy kiểm tra tầm với, đầu kẹp dao, các lượng chạy dao, tốc độ trục chính, tọa độ lỗ, các chiều sâu, đoạn khoan vượt qua đáy lỗ, phôi và WCS của nó. WCS ở đây là góc trên của tấm. `detect_holes` điền dữ liệu lỗ vào một nguyên công Drill (khoan), Bore (khoét lỗ) hoặc Thread (ren) đã có; đối số của nó là `name` của nguyên công, không phải mô hình. Kiểm tra rằng nó tìm được đúng lỗ cần gia công. Không tiếp tục nếu danh sách lỗ trống hoặc không như mong đợi.

Còn với chi tiết có hốc, `detect_pockets` của **CamCraft** với `{"model":"Plate"}` liệt kê các hốc và rãnh nhận dạng được mà không tạo nguyên công. Sau khi kiểm tra, hãy gọi lại lệnh này với `index` của tính năng được trả về làm `create`, một `tool` (dao) tương thích có trong tài liệu, và `name` cho nguyên công. Ví dụ, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` chỉ hợp lệ sau khi dao đó đã được thêm và tính năng 0 đã được xác nhận. Tấm có lỗ xuyên không cần nguyên công phay hốc. Việc nhận dạng dựa trên hình học, không bảo đảm rằng mọi tính năng CAD đều ứng với một nguyên công CAM.

### 4. Tạo đường chạy dao, kiểm tra và lưu trong CamCraft

| Công cụ | Đối số |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Đọc mọi ghi chú khi tạo đường chạy dao và mọi phát hiện khi kiểm tra. `verify` báo cáo `ok`, `held_by`, các phát hiện theo nguyên công và một `gate` ở cấp chương trình. Trao đổi MCP thành công không có nghĩa là kiểm tra đã đạt. Dừng lại khi có lệnh bị từ chối, đường chạy dao đã lỗi thời, cảnh báo chặn hoặc cổng kiểm tra không đạt. Khắc phục nguyên nhân rồi kiểm tra lại; không gỡ bỏ kiểm tra an toàn để được đạt. Phê duyệt việc ghi dự án khi được hỏi. Giữ tệp dự án `.cc` đã lưu tách riêng khỏi tệp CAD.

## Thay đổi tệp CAD mà không âm thầm thay đổi chương trình

Lưu thay đổi hình học có chủ ý trong SolidCraft vào cùng đường dẫn `.sc`. Với phương án dự phòng bằng STEP, hãy xuất STEP lại vào cùng đường dẫn STEP đã liên kết; chỉ lưu `.sc` thì tệp STEP đó không thay đổi.

Khi dự án CamCraft đang mở trong cửa sổ trên máy tính, `LinkWatch` kiểm tra các tệp được liên kết khoảng một lần mỗi giây. Nó kiểm tra mã băm sau khi kích thước hoặc thời gian sửa đổi thay đổi. Một SHA-256 mới sẽ đưa vào hàng đợi việc nhập lại dưới cùng tên mô hình thông qua `UpdateModel`. Các nguyên công bị ảnh hưởng chuyển thành **Stale**; phôi được tạo từ mô hình đó cũng được cập nhật. Không có gì tự tạo lại đường chạy dao hay tự xuất mã G. Nếu nguồn bị thiếu hoặc không đọc được, mô hình cũ được giữ nguyên và vấn đề được báo ra. Hãy đợi nhập xong rồi kiểm tra trạng thái mô hình và nguyên công bằng `get_job` trước khi tiếp tục.

Sau khi sửa lỗ, hãy kiểm tra lại các lựa chọn đặc trưng và chạy lại `detect_holes`. Sau khi sửa hốc, hãy xem lại `detect_pockets` và rà soát hình học cùng các chiều sâu của nguyên công hốc đó. Sau đó chủ động tạo lại đường chạy dao và kiểm tra lại. CamCraft chạy không giao diện không có bộ theo dõi tự động: bạn phải tự chạy lại `import_model` với cùng tên mô hình. Đường dẫn tuyệt đối tránh được nhầm lẫn; các liên kết tương đối của cửa sổ được phân giải theo thư mục của dự án đã lưu.

## Lựa chọn bề mặt đi theo tên của SolidCraft

Bản thiết kế SolidCraft `.sc` (định dạng bộ nhớ đệm mô hình 10) lưu tên SolidCraft của từng bề mặt bên cạnh các mảnh lưới (facet) của mô hình. Tệp định dạng 10 có tên không khớp với các mảnh lưới vẫn được nhập như trước, kèm một ghi chú.

Khi nhập lại mô hình, lựa chọn bề mặt hoặc mảng bề mặt của một nguyên công đi theo bề mặt của nó nhờ tên SolidCraft. Lựa chọn chỉ đi theo khi các tên không để lại nghi ngờ nào: đúng một bề mặt mới cùng loại có cùng các tên đó. Việc đi theo này thuộc bước hoàn tác của lần cập nhật.

Nguyên công có lựa chọn đã đi theo sẽ nhận một dòng yêu cầu xem lại. Dòng này chặn việc xuất mã G cho đến khi bạn đánh dấu nguyên công là đã xem lại. Mỗi lựa chọn không thể đi theo đều được nêu tên trong thông báo nhập lại và trong khóa `picks` của kết quả `import_model`. Hãy chọn lại các bề mặt đó. Tệp dự án lưu bản ghi bề mặt nguồn của mô hình dưới khóa tùy chọn `source_faces`.

## Giới hạn về hoàn tác, phê duyệt và quyền riêng tư

- **Hai ngăn xếp hoàn tác:** `undo {}` của CamCraft chỉ thay đổi lịch sử của CamCraft. `undo {}` của SolidCraft chỉ thay đổi lịch sử của SolidCraft. Một cuộc hội thoại không phải là một giao dịch phân tán. **Undo Turn** trong AI Chat của CamCraft không hoàn tác các thay đổi mà ứng dụng khách bên ngoài đã thực hiện trong SolidCraft. Hãy kiểm tra cả hai ứng dụng trước khi hoàn tác; có thể đã có người chỉnh sửa giữa các lần gọi của tác nhân.
- **Các tệp tách biệt nhau:** hoàn tác một lần nhập không hoàn tác việc lưu của SolidCraft. Sau khi hoàn tác, bộ theo dõi của cửa sổ không áp dụng lại ngay đúng mã băm tệp đó; một thay đổi tệp khác có thể kích hoạt một lần nhập nữa. Hãy chủ động lưu hình học CAD đã khôi phục nếu đó là trạng thái dùng chung mà bạn muốn.
- **Xác nhận thủ công:** luôn bật các bước phê duyệt của ứng dụng khách bên ngoài. Yêu cầu xác nhận rõ ràng cho `post`, `load_machine` và `edit_machine`, với các đối số chính xác được hiển thị. Cổng phê duyệt trên cửa sổ đang chạy của CamCraft không bao giờ tự động phê duyệt các lệnh gọi đó. Các thay đổi về tệp và giới hạn cũng có thể yêu cầu xác nhận. Khi một lệnh gọi bị chặn ở cổng chạy trên cửa sổ đang mở, CamCraft mở hộp thoại `"Approve <tool>?"` trong cửa sổ CamCraft và từ chối lệnh gọi cho đến khi bạn phê duyệt tại đó, sau đó ứng dụng khách phải gửi lại đúng lệnh gọi đó với cùng các đối số (nếu một hộp thoại CamCraft khác đang mở, hãy đóng nó trước rồi thử lại). Máy chủ chạy không giao diện không cung cấp giao diện phê duyệt trên cửa sổ này; đừng cho rằng nó có. Bài hướng dẫn này không thực hiện lệnh gọi `post` nào. Trước bất kỳ lần xuất mã G nào sau này, một người phải xác nhận máy, bộ điều khiển, bộ hậu xử lý, gá kẹp, dao, các giá trị bù (offset) và đường dẫn đầu ra. Việc kiểm tra bằng phần mềm không thể chứng nhận một máy.
- **Quyền riêng tư trên đám mây:** kết nối MCP cục bộ không làm cho tác nhân bên ngoài trở thành cục bộ. Đối số và phản hồi của công cụ có thể gửi tham số CAD, tên, kích thước, đường dẫn tệp và ảnh chụp màn hình đến nhà cung cấp mô hình của nó. Phải có được sự cho phép rõ ràng đối với dữ liệu đó trước khi dùng mô hình đám mây. Nếu không, hãy dùng tác nhân và mô hình thực sự cục bộ/ngoại tuyến. Kiểm tra cài đặt mạng, ghi nhật ký và lưu giữ dữ liệu của chính ứng dụng khách đó. Giữ các tệp CAD chuyển giao trên đĩa cục bộ; không dán nội dung byte thô của chúng vào cuộc hội thoại.
- **Không kế thừa cổng bảo vệ quyền riêng tư:** `ai_offline_only` trong ứng dụng CamCraft, các công tắc vùng chọn/ảnh chụp màn hình và các giới hạn phản hồi của nhà cung cấp không điều khiển ứng dụng khách bên ngoài. Đừng cho rằng nó loại bỏ các khối hình ảnh hay thực thi chính sách đám mây theo từng máy chủ đang được đề xuất. Hãy tắt các công cụ trả về hình ảnh trong ứng dụng khách bên ngoài, trừ khi đã được phê duyệt. Xem xét cả các lệnh gọi chỉ đọc: việc đọc một bản thiết kế có thể làm lộ nó ngay cả khi không tệp nào thay đổi.

## Nguồn và tài liệu đọc thêm

Các hợp đồng giao diện của CamCraft đã được kiểm tra tại `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Sổ đăng ký công cụ và lược đồ](../../crates/app/src/mcp/tools.rs), [công cụ liên kết mô hình](../../crates/app/src/mcp/model_link_tools.rs) của nó, và [tài liệu tham chiếu công cụ được tạo tự động](../agents/mcp-tools.md).
- [Cầu nối CLI](../../crates/app/src/mcp/bridge.rs), [các tùy chọn khởi động](start-options.md), và [cổng phê duyệt trực tiếp](../../crates/app/src/mcp/live.rs).
- [Trình đọc SolidCraft gốc](../../crates/kernel/src/solidcraft/mod.rs), [các hạn chế của bộ nhớ đệm](../../crates/kernel/src/solidcraft/cache.rs), và [bộ theo dõi liên kết của cửa sổ](../../crates/ui/src/model_link_watch.rs).

Tài liệu MCP công khai và tài liệu tham chiếu dựng mô hình của SolidCraft được liên kết ở trên tại `69ac4646de58dc64befd804157e95120a1622803`. Hãy đọc chúng để biết các thay đổi theo phiên bản đã cài đặt. Đây là tài liệu tham chiếu giao diện, không phải bằng chứng rằng bài hướng dẫn này đã được chạy trên cả hai ứng dụng.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28vi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28vi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

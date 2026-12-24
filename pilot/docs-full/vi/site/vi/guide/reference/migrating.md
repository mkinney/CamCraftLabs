+++
title = "Chuyển từ hệ thống CAM khác"
description = "Những gì bạn có thể đưa vào CamCraft từ hệ thống CAM hiện tại, cách đưa vào, và những gì bạn phải làm lại."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

CamCraft đọc các định dạng riêng của nó và các định dạng trung lập. Nó không đọc tệp thư viện dao, tệp dự án hay bộ hậu xử lý của bất kỳ hệ thống CAM nào khác, và không có gì ở đây yêu cầu nó làm vậy. Bạn chuyển một chi tiết và một danh sách dao sang bằng các định dạng thông thường, rồi tạo lại phần còn lại. Trang này hướng dẫn các bước đó, bắt đầu với dao.

## Nâng cấp lên 0.26.0

CamCraft 0.26.0 lưu dự án ở định dạng **78**. Nó mở các dự án cũ hơn còn được hỗ trợ và chuyển đổi chúng khi tải. Các bản dựng cũ hơn, kể cả 0.25.0, từ chối dự án được lưu bởi 0.26.0. Hãy giữ một bản sao cũ nếu người khác vẫn cần dùng bản dựng cũ. Lần thay đổi định dạng này bao gồm ý nghĩa của bề rộng dây cung trong nguyên công phá ba via (Deburr), thứ tự tạo các gá đặt và các chỗ dành trước cho dao được lưu lại.

Hãy tạo lại từng nguyên công **part-off** (cắt đứt chi tiết) trước khi xuất chương trình từ một dự án cũ. Mạch cắt giờ nằm hoàn toàn về phía phôi thanh của mặt phẳng cắt đứt; đường chạy dao đã lưu đệm trước đây không thể xuất cho đến khi được tạo lại.

Các bản phát hành sau đó lại thay đổi định dạng dự án. Ghi chú phát hành liệt kê từng thay đổi, và CamCraft phiên bản cũ hơn từ chối dự án mới hơn.

Với tệp **STEP** không có đơn vị chiều dài, ứng dụng trên máy tính hỏi mô hình được vẽ theo **milimét** hay **inch**. Hãy chọn đơn vị đúng ý định; Cancel sẽ không nhập gì cả. CamCraft không còn mặc định là milimét. Khi nhập qua MCP và tập lệnh, phải nêu `units` (`"mm"` hoặc `"in"`). Xem [Đơn vị và tọa độ](@/guide/reference/units-and-coordinates.md#imported-models) để biết các quy tắc đơn vị hiện hành và các giới hạn đối với đầu kẹp dao và đồ gá.

## Công cụ

Cách làm như sau: xuất danh sách dao từ hệ thống CAM hiện tại ở dạng trung lập (đa số hệ thống ghi được danh sách dao dạng CSV hoặc bảng tính), ánh xạ các cột của nó vào các trường dao của CamCraft, ghi một tệp thư viện dao CamCraft, rồi nhập tệp đó.

Bảng dao Tormach PathPilot (`.csv`) hoặc bảng Hurco WinMax (`.TCM`) không cần tệp như vậy: CamCraft nhập trực tiếp. Xem [Bảng dao của máy](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Tệp thư viện dao

Thư viện dao là một tệp JSON theo định dạng `camcraft-tools` riêng của CamCraft, phiên bản 1. Ứng dụng gợi ý phần mở rộng `.camtools`; tên `.json` cũng dùng được. Tệp có dạng như sau:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` phải đúng y như đã nêu. `version` là 1 với dạng đơn giản này; CamCraft đọc các phiên bản từ 1 đến 11 (một dao có nêu `max_chip_load` làm cho tệp thành phiên bản 11). `units` không bắt buộc, và nếu có thì phải là `"mm"`: mọi chiều dài trong tệp đều tính bằng milimét, bất kể ứng dụng hiển thị theo đơn vị nào. Hãy đổi các phiếu dao ghi theo inch sang milimét trước khi ghi tệp.
- Mỗi dao cần một `name` không rỗng và không trùng. Tên bị lặp, thiếu định nghĩa, hoặc định nghĩa không đạt phép kiểm tra hợp lệ của CamCraft sẽ khiến toàn bộ tệp bị từ chối, kèm theo tên của mục gây lỗi; không có gì được nhập dở dang.
- Một danh sách trần gồm các đối tượng `{name, definition}` không có lớp bao ngoài cũng được chấp nhận.

`definition` của một dao chứa các trường sau. Mọi trường đều bắt buộc trừ khi được ghi là không bắt buộc; dùng `0` khi một trường không áp dụng cho loại dao đó:

| Trường | Ý nghĩa |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, các loại dao tiện `turning`, `groove`, `thread` và `form`, cùng các loại khác; với loại không được liệt kê ở đây, hãy sao chép từ chỉ loại trong tệp xuất của một dao thuộc loại đó (xem bên dưới). |
| `diameter` | Đường kính cắt, mm. Phải lớn hơn 0 và không quá 500. |
| `corner_r` | Bán kính góc, mm. `0` với dao phay ngón đầu phẳng; không quá một nửa đường kính. |
| `tip_angle` | Góc ở đỉnh tính bằng độ, được dùng cho mũi khoan (ví dụ `118`). Không bắt buộc, mặc định là `0`. |
| `pitch` | Bước ren tính bằng mm trên mỗi vòng quay, được dùng cho mũi taro. Không bắt buộc, mặc định là `0`. |
| `flute_len` | Chiều dài các me cắt, mm. |
| `shank_d`, `shank_len` | Đường kính và chiều dài chuôi dao, mm. |
| `holder_d`, `holder_len` | Đường kính và chiều dài hình trụ của đầu kẹp dao, mm: thân đầu kẹp dao đơn giản mà các phép kiểm tra va chạm sử dụng. |
| `material_group` | Nhãn văn bản ghi vật liệu mà các thông số cắt gợi ý áp dụng cho. |
| `rpm`, `feed` | Tốc độ trục chính (rpm) và tốc độ tiến dao (mm/min) gợi ý. |

Các trường không bắt buộc gồm `flutes` (số lưỡi cắt, được dùng cho gợi ý lượng chạy dao trên mỗi răng) và `number` (số hiệu dao trên bộ điều khiển; nếu không có, dao được xuất với số hiệu bằng số thứ tự vị trí của nó trong danh sách).

Cách nhanh nhất để xem mọi trường của loại bạn cần là thêm một dao loại đó trong ứng dụng, chạy **Export library...** trên trang **Tool library** rồi mở tệp; tệp xuất là JSON được định dạng dễ đọc, bạn có thể đọc và sửa bằng tay.

### Ví dụ cụ thể: từ CSV sang `camcraft-tools`

Giả sử tệp xuất danh sách dao của bạn có dạng như sau (chiều dài tính bằng mm; tên cột là tên mà hệ thống của bạn ghi ra, bạn chỉ cần ánh xạ một lần):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Tệp CamCraft tương ứng chứa đúng ba dao đó:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Hãy chú ý những gì việc chuyển đổi đã phải quyết định. Cột `stick_out` trở thành `shank_len`; kích thước đầu kẹp dao không có trong CSV, nên tập lệnh đưa vào một hình trụ đầu kẹp dao mặc định (ở đây là 40 mm x 50 mm) mà sau đó bạn thay bằng đầu kẹp dao thực của mình; `tip_angle` là góc ở đỉnh của mũi khoan, CSV không có thông tin này, nên tập lệnh ghi 118 độ. Hãy đối chiếu từng mục này với phiếu dao của bạn.

Một tập lệnh ngắn thực hiện việc chuyển đổi. Đây là Python 3, không cần gói bổ sung nào:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Chạy bằng lệnh `python convert.py tools.csv shop.camtools`. Nếu phiếu dao của bạn tính bằng inch, hãy nhân các chiều dài với 25.4 và các lượng chạy dao (inch mỗi phút) với 25.4 trong tập lệnh. Kiểm tra đầu ra của tập lệnh bằng cách nhập nó: CamCraft từ chối tệp mà nó không hiểu và nêu tên dao và trường bị lỗi.

### Nhập thư viện

Trên trang **Tool library**, chọn **Import library...** rồi chọn tệp. Bên cạnh nút đó, một lựa chọn chế độ quy định cách xử lý các tên mà tài liệu đã có:

- **Add (rename duplicates)**: không bao giờ ghi đè. Dao giống hệt một dao bạn đã có sẽ bị bỏ qua; dao trùng tên nhưng khác nội dung được đưa vào dưới một tên mới, ví dụ `Name (2)`.
- **Update same-named**: dao trùng tên nhận định nghĩa trong tệp ngay tại chỗ và giữ nguyên số hiệu dao, nên các nguyên công dùng nó vẫn được liên kết và hiện là lỗi thời cho đến khi bạn tạo lại chúng. Những tên mà tài liệu chưa có sẽ được thêm vào.
- **Replace library**: tệp trở thành toàn bộ tập dao của tài liệu. Các dao không có trong tệp bị xóa; nếu một nguyên công đang dùng một trong số đó thì toàn bộ lần nhập bị từ chối và không có gì thay đổi.

Việc nhập sẽ báo cáo những gì đã làm (đã thêm, đổi tên, bỏ qua, cập nhật, và với Replace là đã xóa), và mỗi lần nhập là một bước hoàn tác. Cũng có thể nhập như vậy từ tập lệnh bằng `cam.importTools(path, "add" | "update" | "replace")`, và `cam.exportTools(path)` ghi các dao của tài liệu trở lại thành một tệp thư viện, đây cũng là một bản sao lưu tiện lợi. Chạy tập lệnh bằng `camcraft-cli script`; các lệnh được liệt kê trong `assets/scripts/cam.d.ts`.

### Đầu kẹp dao

Ban đầu, một dao có hình trụ đầu kẹp dao đơn giản lấy từ `holder_d` và `holder_len`. Dao cũng có thể mang một biên dạng đầu kẹp dao được vẽ hoặc một mô hình đầu kẹp dao được đặt vào, thiết lập trong mục Body của trình chỉnh sửa dao (**Import body...**). Tệp thư viện mang các thân khối như vậy dưới khóa `body` và nhập chúng theo mặc định (`holders` là true trong `cam.importTools`; truyền `false` để bỏ chúng ra, khi đó bản tóm tắt sẽ đếm số đầu kẹp dao bị bỏ ra). Mô hình đầu kẹp dao nhập từ tệp STEP của nhà cung cấp tuân theo cùng các phép kiểm tra đơn vị và vị trí đặt được mô tả trong [hướng dẫn đồ gá của nhà cung cấp](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Kiểm tra trước khi cắt

Sau khi nhập, hãy đối chiếu một vài dao với phiếu dao của bạn: đường kính, chiều dài lưỡi cắt, chiều dài nhô dao và số hiệu dao. Số hiệu dao là quan trọng nhất. Dao không có `number` được xuất với số hiệu bằng số thứ tự vị trí của nó trong danh sách, và CamCraft từ chối xuất một chương trình trong đó hai dao sẽ được xuất ra cùng một số hiệu.

## Mô hình

Đưa chi tiết vào bằng **File > Model**. STEP là định dạng được ưu tiên; lưới STL và OBJ cũng được chấp nhận. Mô hình được lưu theo milimét. Tệp STEP khai báo đơn vị inch được đọc theo inch và hiển thị theo milimét, vì vậy hãy đối chiếu một kích thước đã biết với bản vẽ của bạn: nếu lệch 25.4 lần, hãy sửa tệp trước khi tiếp tục.

Mô hình STEP được chuyển thành lưới tam giác. Giới hạn của lưới đó là ngân sách mặt tam giác STEP, mặc định là 30 million tam giác. Mô hình quá lớn so với ngân sách sẽ được nhập ở dạng rút gọn, và CamCraft cho biết các bề mặt của nó được xấp xỉ sát đến mức nào: các phép kiểm tra đối chiếu với nó sẽ nghiêm ngặt hơn, và các nguyên công trên mô hình quá thô để kiểm tra sẽ bị từ chối ở bước hậu xử lý. Để gỡ tình trạng đó, hãy nhập lại mô hình với ngân sách lớn hơn: đặt **STEP facet budget (next import)** trên trang mô hình trước khi nhập, hoặc truyền giá trị này từ tập lệnh, `cam.import(path, name, facetBudget)`. Cách nào cũng chấp nhận từ 1 000 đến 60 000 000.

## Máy và bộ hậu xử lý

Chọn máy và bộ hậu xử lý có sẵn gần giống máy của bạn nhất trong phần gá đặt **Setup**; xem [Gá đặt](@/guide/set-up/setups.md) và [Xuất chương trình](@/guide/check-and-post/posting.md). CamCraft cung cấp sẵn các tệp mô tả máy (`.mch`) cho máy phay thông dụng, một máy tiện và một máy tiện phay (máy tiện có đầu dao động lực), cùng một số máy Tormach và máy khác, và các bộ hậu xử lý (tập lệnh `.cps`) cho Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera và Fanuc Lathe. Đối với máy chưa có, hướng dẫn dành cho người đóng góp [Đưa máy mới vào](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) cho biết tệp mô tả máy ghi những gì và các thông số trong đó lấy từ đâu.

Bộ hậu xử lý của hệ thống bạn đang dùng không chuyển sang được, và không nên sao chép đầu ra của nó sang. Hãy tạo lại máy trong một tệp `.mch` dựa trên tài liệu hướng dẫn của chính máy đó, và dùng hoặc viết một bộ hậu xử lý CamCraft. Không có gì được nhập từ tệp máy hay tệp hậu xử lý của hệ thống khác.

Chương trình đầu tiên mà CamCraft xuất cho một máy phải được kiểm chứng như với mọi bộ hậu xử lý mới: đọc mã G, chạy thử không tải với trục chính tắt và Z được nâng lên, rồi chạy từng khối lệnh trước khi để nó cắt bất cứ thứ gì. Việc vượt qua các phép kiểm tra của CamCraft không phải là chứng nhận rằng máy của bạn an toàn.

## Khái niệm

Hệ thống bạn đang dùng có tên gọi riêng cho các khái niệm này; tên gọi trong CamCraft là:

| Khái niệm | Trong CamCraft |
|---|---|
| Một cách kẹp và định hướng chi tiết | Một **setup** (gá đặt), có máy và bộ hậu xử lý riêng nếu bạn muốn |
| Hệ tọa độ phôi | **work offset** (gốc tọa độ phôi) của gá đặt, được đặt từ **Setup > Origin** |
| Vật liệu thô | **Stock** (phôi), có thể được kế thừa từ một gá đặt trước đó |
| Một bước cắt | Một **operation** (nguyên công), trong danh sách của gá đặt |
| Một dao cắt | Một **tool** (dao) trong thư viện dao, có số dao trên hệ điều khiển |
| Trình ghi tệp NC | Một **post** (bộ hậu xử lý, `.cps`), chạy với các thông số máy trong `.mch` |

CamCraft từ chối xuất chương trình khi không thể chứng minh chương trình đó an toàn đối với mô hình, phôi, đồ gá và các thông số máy mà nó biết. Điều này có thể khiến bạn thấy nghiêm ngặt hơn mức bạn vẫn quen; xem [Khi CamCraft từ chối](@/guide/reference/refusals.md).

## Những gì không chuyển sang được

Đường chạy dao và chương trình NC đã có không được nhập vào. Các nguyên công được tạo lại trong CamCraft từ chi tiết, và chương trình được xuất lại. Lượng chạy dao, tốc độ và mọi tham số nguyên công đều phải nhập lại; hãy để phiếu công nghệ cũ bên cạnh màn hình khi làm việc này. Máy và bộ hậu xử lý được tạo lại như mô tả ở trên.

## Danh sách kiểm tra cho công việc đầu tiên

1. Cài đặt và kiểm tra ứng dụng ([Cài đặt](@/guide/getting-started/install.md), [Lần chạy đầu tiên](@/guide/getting-started/first-run.md)).
2. Nhập danh sách dao của bạn và so sánh với phiếu dao của bạn.
3. Nhập chi tiết và kiểm tra một kích thước, kể cả đơn vị của nó.
4. Đặt máy, bộ hậu xử lý, phôi và gốc tọa độ phôi ([Gá đặt](@/guide/set-up/setups.md)).
5. Thêm các nguyên công và tạo chúng; đọc các thông báo chẩn đoán.
6. Xuất chương trình ([Xuất chương trình](@/guide/check-and-post/posting.md)). Việc bị từ chối là một kết quả, không phải một lỗi: hãy đọc nó ([Các trường hợp từ chối](@/guide/reference/refusals.md)).
7. Đọc mã G. Chạy thử không tải với trục chính tắt và Z được nâng lên, rồi chạy từng khối lệnh trên bộ điều khiển trước khi cắt vật liệu.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

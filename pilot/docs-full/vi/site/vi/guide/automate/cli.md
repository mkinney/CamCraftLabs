+++
title = "Dòng lệnh"
description = "Xử lý dự án và tập lệnh mà không cần cửa sổ, hoặc gửi lệnh gọi MCP đến một cửa sổ đang chạy."
weight = 1
aliases = ["guide/cli/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

`camcraft-cli` thường chạy không giao diện (headless): cùng các lệnh và cùng cổng kiểm tra khi xuất mã (post gate) như cửa sổ, nhưng không có UI. Với `--ui`, nó điều khiển một cửa sổ đã có sẵn. Hãy build nó như trình bày trong [Cài đặt](@/guide/getting-started/install.md) (bản debug là `target/debug/camcraft-cli`; bản release là `target/release/camcraft-cli`). Các ví dụ đầu ra ở chế độ không giao diện bên dưới được chạy với bản build 0.18.0 từ kho mã này, tại thư mục gốc của kho mã, và đầu ra được cắt bớt ở những chỗ có ghi chú. Các dòng nhật ký (có dấu thời gian) được rút gọn chỉ còn phần thông báo.

<a id="open-a-file-in-the-window"></a>

## Mở một tệp trong cửa sổ

Dùng tệp thực thi trên máy tính `camcraft-ui` để mở một tệp từ dòng lệnh. Thao tác này khởi động một cửa sổ mới; nó tách biệt với kết nối `--ui` đến cửa sổ đã có sẵn được mô tả bên dưới.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Cửa sổ chấp nhận `.stl`, `.obj`, `.step`, `.stp`, các thiết kế Solidcraft gốc `.sc` và `.solidcraft`, cùng các dự án (`.cc`, hoặc tệp `.camproj` cũ hơn). Mô hình đi qua lệnh nhập thông thường; dự án đi qua lệnh mở thông thường. Giá trị của một tùy chọn không được coi là đường dẫn tệp.

Nếu có nhiều hơn một tệp, phần mở rộng không xác định hoặc đường dẫn không phải là tệp thì sẽ bị từ chối, và thông báo (`open refused: ...`) nêu đích danh mục bị từ chối. Cửa sổ vẫn khởi động với một dự án trống. Cách này không chuyển tệp đến một cửa sổ đang chạy. Trên macOS, truyền đường dẫn cho tệp nhị phân thì hoạt động; các sự kiện mở tệp của `open -a` không được hỗ trợ bởi cách nhận đường dẫn qua đối số khởi động này.

`camcraft-ui --read-only job.cc` mở dự án ở chế độ chỉ đọc. Hãy dùng nó cho một ví dụ kèm theo phần mềm, một công việc đã phát hành hoặc một bản sao tham khảo trên thư mục dùng chung. Bạn vẫn có thể thay đổi. Lệnh Save không ghi đè lên tệp đã mở: nó mở hộp thoại Save As. Chọn một đường dẫn khác để ghi bản sao của riêng bạn và tiếp tục chỉnh sửa nó. Việc chọn chính tệp đã mở trong Save As sẽ bị từ chối. Thanh tiêu đề hiển thị **(read-only)** cho đến khi bạn lưu sang một tệp khác. Tệp mô hình được nhập như bình thường, vì lệnh nhập tạo ra một dự án mới. Tác tử (agent) đạt được kết quả tương tự bằng công cụ MCP `open_project` và `read_only: true`.

## Điều khiển một cửa sổ đang chạy

Trước tiên, hãy khởi động CamCraft. Chế độ `--ui` gửi cùng các [công cụ MCP](@/guide/automate/mcp.md) đó đến cửa sổ ấy. Mỗi lệnh gọi chạy trên chính tài liệu và lịch sử hoàn tác của cửa sổ: các thay đổi hiện ra tại đó, và **Ctrl+Z** hoàn tác chúng. Nó không bao giờ chuyển sang dùng một tài liệu không giao diện riêng biệt.

Dùng các dạng lệnh sau (không phải đầu ra được ghi lại):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` liệt kê ID tiến trình, phiên bản và đường dẫn của các dự án đang mở, lấy từ các tệp phát hiện. Một cửa sổ bị treo sập có thể để lại tệp cũ. Khi có nhiều cửa sổ, hãy chọn một cửa sổ bằng `--window` cùng với ID tiến trình hoặc đường dẫn dự án đang mở của nó. `call` nhận tên một công cụ MCP và một đối tượng JSON tùy chọn. Nó in câu trả lời của công cụ. `mcp` làm cầu nối phiên MCP stdio của một tác tử đến cửa sổ; nó không khởi động một tài liệu khác. `script` và `process` không nhận `--ui`.

- Không có cửa sổ nào đang chạy (hoặc chỉ có các tệp liên kết cũ hay chưa được xác thực): thoát với mã 3, không chạy gì cả.
- Có nhiều cửa sổ mà không chọn cửa sổ nào, hoặc đối số không hợp lệ: thoát với mã 2.
- Một lệnh gọi công cụ bị từ chối: thoát với mã 1.
- Cửa sổ đang bận với một lệnh khác: thoát với mã 4. Liên kết chỉ phục vụ một máy khách tại một thời điểm. Trong khi một lệnh đang chạy (chẳng hạn một lệnh `generate` kéo dài) hoặc một phiên `--ui mcp` đang mở giữ liên kết, kết nối `call` hoặc `mcp` thứ hai sẽ chờ bắt tay tối đa 5 giây, in `is busy with another call (nothing ran)` kèm ID tiến trình và dự án của cửa sổ (hoặc `an unsaved document`), rồi thoát với mã 4. Hãy chờ lệnh gọi đang chạy hoàn tất rồi thử lại, thay vì khởi động lại cửa sổ hoặc xóa các tệp liên kết.
- Một lệnh gọi thành công: thoát với mã 0.

Việc phát hiện cửa sổ dùng thư mục liên kết cục bộ của người dùng hiện tại. Không chia sẻ các tệp trong đó: chúng chứa mã thông báo kết nối. `CAMCRAFT_UI_LINK_DIR` thay thế thư mục đó. Cửa sổ được khởi động với `CAMCRAFT_UI_LINK=off` không có liên kết.

## Trợ giúp và phiên bản

Dùng `camcraft-cli help` để xem danh sách lệnh, hoặc thêm `--help` vào một lệnh để đọc các cờ của lệnh đó mà không chạy nó. `camcraft-cli --ui --help` mô tả chế độ cửa sổ đang chạy. Bản ghi không giao diện cũ hơn bên dưới cho thấy màn hình cách dùng của phiên bản 0.18.0, không phải danh sách lệnh đầy đủ hiện tại.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Tạo đường chạy dao và hậu xử lý dự án

`process` nạp một dự án (`.cc`, hoặc `.camproj` cũ hơn), tạo các đường chạy dao của dự án, chạy các phép kiểm tra giống như Post và, khi có `-o`, ghi chương trình NC. Khi có `-o`, `--post-option <key=value>` ghi đè một tùy chọn của tập lệnh hậu xử lý; lặp lại nó để ghi đè thêm tùy chọn.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Không có `-o`, lệnh chỉ tạo đường chạy dao và kiểm tra, không ghi gì cả (ở đây cũng thoát với mã 0).

Chọn bộ hậu xử lý bằng `--cps`: tên tích hợp sẵn (phân biệt chữ hoa chữ thường, như được liệt kê trong thông báo lỗi bên dưới) hoặc đường dẫn của một tệp `.cps`.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Xuất công việc mô phỏng

Công việc mô phỏng là những gì một mô phỏng cần cho một gá đặt: chi tiết, phôi, gá kẹp, các dao và đường chạy dao đã lập của từng nguyên công. Nó là một thư mục `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` chỉ định tên gá đặt, và bắt buộc khi dự án có nhiều hơn một gá đặt. Thư mục phải mới hoặc rỗng. Các đường chạy dao phải đã được tạo và còn cập nhật: `sim-job` không tạo đường chạy dao. Mã thoát: 0 đã ghi, 1 bị từ chối, 2 sai cách dùng.

| Tệp | Nội dung |
|---|---|
| `setup.json` | bản kê khai, gốc tọa độ của gốc tọa độ phôi và, với hình hộp hoặc hình trụ, phôi dạng giải tích |
| `tools.json` | các dao của các nguyên công: loại, phần cắt, chuôi dao và đầu kẹp dao, cùng góc đỉnh bao gồm của mũi khoan (`tip_angle_deg`) |
| `part.stl` | chi tiết, được xoay theo đúng tư thế mà gá đặt giữ nó |
| `stock.stl` | phôi, khi nó không phải là hình hộp vuông góc với các trục toạ độ hoặc hình trụ đứng |
| `workholding/NN.stl` | các đồ gá của gá đặt và bàn máy |
| `plan/NN.cl` | đường chạy dao theo tâm dao của từng nguyên công, theo thứ tự trong chương trình |

Mọi chiều dài đều tính bằng milimét trong hệ tọa độ gá đặt, kể cả các độ cao Z của đường chạy dao đã lập. Tọa độ chương trình bằng tọa độ gá đặt trừ đi gốc tọa độ của gốc tọa độ phôi.

`sim-job` không ghi gì cả và nêu lý do khi công việc không thể mô tả đúng sự thật: đường chạy dao cũ hoặc bị thiếu, không có phôi hoặc chi tiết, phôi còn lại do một gá đặt trước đó để lại, dao không phải dao phay ngón đầu phẳng, đầu cầu hay đầu bo góc (bull) và cũng không phải mũi khoan đầu nhọn (mũi khoan dấu tâm, mũi khoan đáy phẳng, mũi taro và các dụng cụ cắt lỗ khác bị từ chối), nguyên công tiện, tấm, cắt dây, nghiêng hoặc dùng trục quay, mảng đã được hậu xử lý, hoặc gốc tọa độ phôi bị xoay hay lật. Công việc mô phỏng chỉ nêu hình học và đường chạy dao. Nó không chứng minh rằng chương trình không có va chạm.

<a id="run-a-script"></a>

## Chạy tập lệnh

`script` chạy một công việc JavaScript (tệp `.js` hoặc `.camscript`) thông qua các lệnh `cam` (được khai báo kiểu trong `assets/scripts/cam.d.ts`; một mẫu chạy được là `assets/scripts/example-batch.js`). Mọi thay đổi đối với mô hình dữ liệu đều đi qua cùng các lệnh hoàn tác được như trong cửa sổ. `cam.log` ghi vào nhật ký, và câu trả lời của lệnh cuối cùng trong tập lệnh được in dưới dạng JSON ra stdout.

Nhập một mô hình và một thư viện dao (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log` in mỗi đối số trên một dòng riêng.) `importTools` nhận chế độ `"add"`, `"update"` hoặc `"replace"`, `holders` tùy chọn, `format` tùy chọn (`"auto"`, `"camtools"`, `"pathpilot"` hoặc `"hurco"`), và `units` tùy chọn (`"mm"` hoặc `"inch"`). `exportTools` cũng nhận `format` và `units` tùy chọn (hoặc nhận biết PathPilot `.csv` và Hurco `.TCM` từ phần mở rộng của đường dẫn). Việc xuất Hurco `.TCM` từ chối dao mà đầu kẹp dao của nó không khai báo chiều dài dao tính từ đường chuẩn trục chính (gauge length) (hãy xuất dao như vậy sang `.camtools`). Đọc [Dao và thư viện dao](@/guide/set-up/tools.md) trước khi thay thế một thư viện. Trang đó giải thích các định dạng được hỗ trợ, số hiệu dao và các trường hợp từ chối nhập. Hãy xuất một bản sao trước khi thay thế nếu bạn cần giữ lại thư viện hiện tại.

Tạo đường chạy dao và hậu xử lý dự án (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

`cam.save()` không kèm đường dẫn sẽ lưu đè lên tệp mà `cam.load` đã mở. Lệnh từ chối, và nêu tên tệp, khi tệp đó trên đĩa đã thay đổi sau lần nạp hoặc lần lưu cuối. Ví dụ, một cửa sổ CamCraft thứ hai, một lệnh `git pull` hoặc một đồng nghiệp trong thư mục dùng chung đã ghi vào tệp. Hãy lưu sang một đường dẫn khác, hoặc thay thế tệp bằng `cam.save(null, { overwrite: true })`.

## Mã thoát

| Mã | Ý nghĩa | Đã quan sát |
|---|---|---|
| 0 | đạt: lần chạy đã hoàn tất và, với `process`, bước kiểm tra đã đạt | tất cả các lần chạy ở trên |
| 1 | bị từ chối hoặc thất bại: hậu xử lý bị từ chối, thiếu tệp, tên bộ hậu xử lý không xác định, lỗi tập lệnh | bên dưới |
| 2 | sai cách dùng: không có lệnh hoặc lệnh không xác định, thiếu đối số, tệp tập lệnh không đọc được, hoặc `--ui` khi có nhiều cửa sổ mà không có `--window` | bên dưới |
| 3 | chỉ với `--ui`: không có cửa sổ đang chạy nào trả lời (hoặc các tệp liên kết đã cũ hay chưa được xác thực); không chạy gì cả | chế độ cửa sổ đang chạy |
| 4 | chỉ với `--ui`: cửa sổ đang bận với một lệnh gọi khác; không chạy gì cả | chế độ cửa sổ đang chạy |

Các thông báo từ chối được in ra stderr, và lần hậu xử lý bị từ chối không ghi tệp nào. Khi cổng kiểm tra chương trình hoặc một cảnh báo từ chối lần hậu xử lý, stdout còn nhận thêm một dòng JSON: `reason` (đoạn văn bản trên stderr) và `findings`. Mỗi phát hiện có `op`, `move`, `kind`, `message` và `blocks_post`, giống như công cụ `verify` cung cấp; một vấn đề do cổng kiểm tra nêu còn có `gate_kind`. `kind` là `null` đối với đoạn văn bản của script hậu xử lý. Lời từ chối chỉ có văn bản, chẳng hạn các trường hợp dưới đây, không in ra JSON.

Với `-o`, câu trả lời JSON của `process` có `post_findings`: các cảnh báo của chương trình đã được ghi ra, vốn không chặn gì cả. Trong script công việc, `cam.post` trả về chúng dưới dạng `findings`, và lỗi của một `cam.post` bị từ chối cũng có `findings`.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

Dòng về đối số của `script` ở trên hiển thị văn bản hiện tại.

Trong tập lệnh shell, hãy kiểm tra mã thoát, không kiểm tra văn bản: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Cài đặt kỹ năng cho tác tử

`camcraft-cli --skill <folder|claude|copilot> install` ghi một kỹ năng cho tác tử AI để dạy dòng lệnh này: các chế độ, mã thoát, ví dụ và toàn bộ văn bản trợ giúp. `folder` ghi `SKILL.md` vào thư mục mà `--dir` chỉ định; `claude` ghi `.claude/skills/camcraft-cli/SKILL.md` trong thư mục hiện tại, hoặc trong thư mục chính của người dùng khi có `--user`; `copilot` ghi một tệp `.github/instructions/camcraft-cli.instructions.md`. `--force` thay thế tệp kỹ năng đã có sẵn.

Việc cài đặt từ chối liên kết tượng trưng tại thư mục bạn chỉ định hoặc ở bất kỳ đâu bên dưới nó, kể cả liên kết treo và Windows junction, ngay cả khi có `--force`. Thông báo chẩn đoán cho biết đường dẫn của liên kết. Liên kết tượng trưng nằm phía trên thư mục được chỉ định thì được phép, chẳng hạn `/tmp` trên macOS. `--force` vẫn thay thế một tệp thông thường.

## Kiểm tra chương trình đã hậu xử lý bằng camcraft-sim

`camcraft-sim` là một chương trình độc lập. `camcraft-sim check` đọc lại một tệp mã G đã hậu xử lý và đánh giá nó dựa trên phôi, các dao, tệp mô tả máy và các đồ gá, không cần cửa sổ. Mã thoát của nó là 0 khi mọi phép kiểm tra đều đã chạy và đạt (điều này cần `--start`), 1 khi đầu vào sai, 2 khi có phép kiểm tra không đạt (mỗi phát hiện nêu dòng NC của nó) và 3 khi có phép kiểm tra không được đánh giá.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` và mỗi `--fixture` nhận một hình hộp `x0,y0,z0,x1,y1,z1` tính bằng mm, trong hệ tọa độ của gốc tọa độ phôi đầu tiên trong chương trình. `--tools` gán cho mỗi số hiệu dao đường kính của nó tính bằng mm, kèm các từ tùy chọn: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` và `holder=<diameter>x<length>`, ví dụ `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Phép kiểm tra trục chính đánh trượt mọi chuyển động chạy dao theo lượng chạy dao, cung tròn hoặc chu trình nào cắt vào phôi trong khi trục chính đang dừng (không có `M3` hay `M4` nào kể từ khi bắt đầu chương trình, kể từ một `M5` hoặc kể từ một lần thay dao); với `--dialect haas`, chu trình taro `G84` có tốc độ lớn hơn số không thì tự khởi động trục chính, nên trục chính quay trong các chuyển động của chu trình, và trục chính lại dừng sau chu trình (một `G84` không có từ `S` hoặc có `S0`, và một `G74`, vẫn bị tính là cắt khi trục chính dừng); `probe` đánh dấu một đầu dò tiếp xúc, vốn không lấy đi phôi, và miễn kiểm tra cho dao đó. Chuyển động khi trục chính dừng mà chạy trong phạm vi khoảng hai ô phôi tính từ vật liệu, nhưng không có vết cắt nào mà lưới phôi thể hiện được, sẽ được nêu là không được đánh giá. `--wcs G54=x,y,z` cho biết vị trí theo tọa độ máy của một gốc tọa độ phôi, mỗi gốc từ G54 đến G59 dùng một lần khai báo. Phép kiểm tra cần vị trí theo tọa độ máy của một gốc mà không `--wcs` nào cung cấp sẽ được nêu là không được đánh giá. Vị trí đó là chỗ của mũi trục chính khi nó ở vị trí số không (zero) của gốc: phép kiểm tra cộng thêm toàn bộ chiều dài của mỗi dao (phần me cắt, chuôi và đầu kẹp dao). Dao không có `flute=` hoặc không có `holder=` sẽ được nêu là không được đánh giá trên mô hình máy, và đối với cuối hành trình của Z khi mũi dao của nó không vượt quá cuối hành trình phía trên. Trên tệp mô tả máy không có mô hình URDF, mỗi dòng mà G28, G30 hoặc G53 khai báo một giá trị Z sẽ được nêu là không được đánh giá: tệp không cho biết cuối hành trình của bàn trượt Z. `--cell <mm>` đặt kích thước ô của lưới phôi; nếu không có, kích thước ô được lấy theo dao nhỏ nhất. `--passive-m 10,11` (hoặc `M10,M11`) nêu tên các mã M của máy không làm di chuyển trục toạ độ nào, chẳng hạn mã cho kẹp hoặc cửa: mỗi mã được giữ lại và không di chuyển gì cả. Mã mà trình đọc đã biết sẵn (M0 đến M9, M30, M88, M89) và M98 hoặc M99 đều bị từ chối.

**Ăn dao dọc trục thẳng.** Phép kiểm tra `entry` đọc từng chuyển động đi thẳng xuống phôi theo lượng chạy dao. Nó đánh trượt, kèm dòng NC, khi dao không có lưỡi cắt ở tâm hoặc khi lỗ sâu hơn phần me cắt. Hãy khai báo dao bằng `center-cut` hoặc `no-center-cut` và bằng `flute=` trong `--tools`, ví dụ `T1=10:flute=20:no-center-cut`; dao `ball` không cần từ nào. Chuyển động ăn dao dọc trục của dao không khai báo các thông tin đó sẽ được nêu là không được đánh giá. Tương tự với chuyển động ăn dao dọc trục tại đáy mỏng, gờ mép hoặc thành mà lưới phôi không phân biệt được với vùng không có phôi, khi dao không thể thực hiện chuyển động đó; `--cell` nhỏ hơn đọc sát hơn. Chuyển động ăn dao dọc trục ở trục A đã phân độ, hoặc sau một vết cắt ở tư thế đó, cũng không được đánh giá.

Chuyển động đi xuống theo lượng chạy dao mà không thẳng đứng chỉ được đọc trong một trường hợp: nó dốc hơn 30 độ so với phương ngang, và dao của nó khai báo `no-center-cut` hoặc không khai báo từ nào trong hai từ. Với dao như vậy thì đó không phải là đường dốc vào dao, và cũng không phải là ăn dao dọc trục thẳng. Khi nó đi vào vật liệu, hoặc đến quá gần vật liệu so với độ phân giải của lưới phôi, nó được nêu là không được đánh giá, kèm dòng NC. Đường dốc vài độ và đường xoắn G2 hoặc G3 không được đọc, và dòng PASS của phép kiểm tra nói rõ điều đó.

Phép kiểm tra phải biết vị trí mà một chuyển động theo lượng chạy dao dọc theo Z xuất phát: X, Y và Z. Nó không biết giá trị nào trong ba giá trị đó trước chuyển động đầu tiên khi không có `--start`, và sau một chuyển động G28, G30 hoặc G53 trong một gốc tọa độ phôi không có `--wcs`. Một trục toạ độ được biết lại sau một dòng G0 hoặc G1 ở chế độ G90 có khai báo nó, và vị trí được biết khi cả ba trục đã được biết. Chuyển động theo lượng chạy dao dọc theo Z trước thời điểm đó được nêu là không được đánh giá, kèm dòng NC; hãy truyền `--wcs` và `--start`, hoặc khai báo X, Y và Z trong các chuyển động chạy dao nhanh trước khi ăn dao dọc trục. Đầu dò tiếp xúc (`probe`) đi thẳng vào vật liệu theo lượng chạy dao cũng được nêu là không được đánh giá, và không cần từ `center-cut` hay `flute=`.

### Kiểm tra đối chiếu với công việc mô phỏng

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Với `--job`, phôi, dao, đồ gá và gốc tọa độ phôi được lấy từ công việc mô phỏng của một gá đặt, vì vậy `--stock`, `--tools` và `--fixture` bị từ chối. `--job` cũng nhận chính dự án `.cc` hoặc `.camproj`, kèm `--setup` khi dự án có nhiều gá đặt: `camcraft-cli` nằm cùng thư mục với `camcraft-sim` ghi công việc vào một thư mục tạm, thư mục này sau đó bị xóa.

Phép kiểm tra từ chối chương trình dùng gốc tọa độ phôi khác với gốc của công việc, hoặc dùng `G10`, `G52` hay `G92`. Nó không đánh giá những gì công việc không nêu chính xác, và cho biết điều đó: phôi được cho dưới dạng lưới, dao không có đầu kẹp dao đầy đủ, và công việc không có đồ gá hoặc có danh sách đồ gá không đầy đủ (một bàn máy không có mô hình đồ gá là một danh sách như vậy). Đồ gá có lưới không kín được đánh giá theo hộp bao của nó.

Mũi khoan được cắt với phần côn ở đỉnh, qua từng lần khoan nhấp của chu trình đóng. Lệnh chạy dao nhanh đi thẳng lên đọc mũi khoan kèm phần côn đó, nên việc rút ra khỏi lỗ không bị báo lỗi. Mọi lệnh chạy dao nhanh khác đọc mũi khoan với đường kính đầy đủ xuống tận đỉnh, nên có thể báo vật liệu mà đỉnh côn thực ra không chạm tới, ví dụ lệnh chạy dao nhanh đi trở xuống vào lỗ đã khoan. Trục chính đã dừng mà chỉ chạm vào lỗ đã khoan thì không được đánh giá. Dao không được nêu loại trong `tools.json` được đánh giá như dao phay ngón, dao phay cầu hoặc dao phay bo góc, và có một ghi chú nêu tên dao đó.

Phép kiểm tra `entry` cũng chạy trên một công việc. Mũi khoan của công việc cắt được ở tâm của nó. Công việc không khai báo điều này cho dao thuộc loại khác, nên chuyển động ăn dao dọc trục thẳng của nó vào vật liệu được nêu là không được đánh giá.

Kết quả đạt **không** có nghĩa là chương trình khớp với các đường chạy dao đã lập của công việc, hay chương trình không phạm vào chi tiết: cả hai điều này đều không được so sánh.

Phần mô phỏng phôi không giao diện cũ hơn cho CLFile nay là `camcraft-sim cl`. `camcraft-sim cl --help` và `camcraft-sim check --help` in ra các tùy chọn của từng lệnh.

**Phương ngữ.** `--dialect` là một trong `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` hoặc `carvera`, hoặc `--post` lấy phương ngữ từ một bộ hậu xử lý. Các quy tắc đọc sau đã được bổ sung:

- `P` trên `G84` là thời gian dừng ở đáy lỗ được cắt ren bằng mũi taro trong phương ngữ FANUC (tính bằng mili giây theo đơn vị P của chu trình), phương ngữ Tormach và phương ngữ LinuxCNC (tính bằng giây). Thời gian dừng được giữ hiệu lực qua cả chuỗi lỗ, giống thời gian dừng của các chu trình khác, và chuyển động của mũi taro không thay đổi. Mọi phương ngữ khác vẫn từ chối `P` trên `G84` theo số dòng. Tên `linuxcnc` trước đây được ánh xạ tới bộ đọc `rs274` thuần. Vì vậy phương ngữ LinuxCNC đọc được chu trình mũi taro mà `linuxcnc.cps` ghi ra, và phương ngữ Tormach đọc lại được đầu ra mũi taro của `tormach.cps`.
- `G97` được đọc trong các phương ngữ LinuxCNC, Tormach và FANUC, trong đó `S` vẫn tính bằng rpm, và bị từ chối trong các phương ngữ khác, kèm thông báo nêu tên mã. `G92.1` được đọc trong các phương ngữ RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG và Carvera, và bị từ chối trong các phương ngữ FANUC và Haas. Bộ đọc kiểm tra `G92.1` đối chiếu với các từ lệnh khác thuộc nhóm 0, và kiểm tra dòng lệnh có hai từ lệnh chế độ trục chính. `G96`, `G92`, `G92.2` và `G92.3` bị từ chối, kèm thông báo nêu tên mã. Trên Carvera, các từ trục toạ độ trên dòng lệnh đặt lại không gây chuyển động nào, và dòng lệnh đặt lại có mã chuyển động ghi rõ thì bị từ chối. Do đó phần mở đầu mà bộ hậu xử lý LinuxCNC ghi ra được đọc lại trọn vẹn.

**Trục quay A phân độ.** `--indexed-a +X` (hoặc `-X` cho chiều ngược lại) khai báo rằng máy có trục quay A quay quanh X, đi qua Y0 Z0 của gốc tọa độ phôi, giống như các nguyên công trục thứ 4 của CamCraft. Từ A đứng một mình trên dòng lệnh (G0, G1 hoặc không có mã chuyển động) làm quay chi tiết và không di chuyển điểm dao nào; G91 cộng thêm vào góc phân độ. Mỗi góc phân độ mới bắt đầu một đoạn mới. `--stock` khai báo phôi tại A0. Các chuyển động cắt ở góc phân độ A khác 0 được đánh giá trên phôi và theo quy tắc đầu kẹp dao trong hệ tọa độ chi tiết (ví dụ, phát hiện ghi "part frame, A90"), và trên hành trình X, Y, Z theo các từ lệnh trong chương trình. Đồ gá và mô hình máy không được đánh giá với các chuyển động này, và đoạn phân độ có gốc tọa độ phôi khác với gốc của phôi theo Y hoặc Z được nêu là không được đánh giá trong phép kiểm tra phôi. Các trường hợp sau bị từ chối theo số dòng: dòng lệnh có từ A đi kèm X, Y hoặc Z, từ lệnh cung tròn, lệnh thay dao, từ lệnh mặt phẳng, đơn vị hoặc bù bán kính dao; cung tròn hoặc chu trình đóng ở góc phân độ khác 0; hoặc bất kỳ từ B hay C nào.

**Mô hình máy URDF.** `--machine <file.mch>` đọc tệp mô tả máy. Khi tệp đó khai báo `kinematics.default.urdf`, mô hình máy được dựng từ tệp URDF, tệp này được đọc từ thư mục của tệp `.mch`, còn các lưới của nó được đọc từ thư mục của tệp URDF. Bộ nạp nhận các khâu dạng hộp, trụ, cầu và lưới STL hoặc OBJ, đổi mét sang mm và radian sang độ, rồi đặt tư thế mô hình theo chữ cái trục toạ độ. Tệp URDF hoặc lưới bị thiếu, không đọc được hay không hợp lệ sẽ bị từ chối với mã thoát 1 và không bao giờ quay về dùng mô hình do chương trình tạo tự động; tệp `.mch` không có `urdf` thì vẫn dùng mô hình do chương trình tạo tự động. Phép kiểm tra va chạm giữa các bộ phận máy chạy trên các thân khối URDF và đánh giá mỗi chuyển động như một lần quét, và phát hiện nêu điểm tiếp xúc đầu tiên. `travel` của tệp mô tả máy vẫn là giới hạn cho chương trình. Chuyển động vượt quá cữ chặn của khớp URDF bị báo không đạt theo số dòng, là lỗi giới hạn cơ khí, và không có giá trị nào bị kẹp về giới hạn. Giới hạn URDF không khớp với tệp mô tả máy sẽ tạo một ghi chú.

## Máy chủ cho agent

`camcraft-cli mcp` khởi động một máy chủ Model Context Protocol trên stdio cho agent AI; `--connect <host:port>` làm cầu nối tới một cửa sổ đang chạy được khởi động với `--mcp-port`. Các ví dụ ở trên không đề cập đến phần này.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

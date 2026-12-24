+++
title = "API của bộ hậu xử lý"
description = "Bản kê khai (manifest) .cps, các hook, bản ghi, hàm hỗ trợ và quy trình gỡ lỗi."
weight = 8
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Một bộ hậu xử lý CamCraft là một tệp JavaScript thuần có phần mở rộng `.cps`. Engine đánh giá tệp này một lần, sau đó gọi các hook của nó cho từng bản ghi đầu vào. Không có lệnh import, lời gọi hệ thống tệp hay kết nối với hệ điều khiển. Dùng tài liệu tham chiếu này để xem xét một bộ hậu xử lý được nạp qua **Load post (.cps)**.

Trang này mô tả định dạng riêng của CamCraft. Các nguồn của nó là `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` và `crates/post/src/post/`. Mã nguồn quy định hành vi hiện tại.

## Bản kê khai (manifest)

Đặt các giá trị của manifest ở cấp cao nhất, trước các hook. Các cờ khả năng kiểu Boolean phải là `true`. Chỉ đặt cờ sau khi bộ hậu xử lý đã hiện thực và kiểm thử hành vi đó. Việc khai báo không tự hiện thực khả năng hỗ trợ của hệ điều khiển.

| Thuộc tính | Giá trị và mục đích |
|---|---|
| `description` | Tên bộ hậu xử lý để người đọc hiểu, cũng được dùng trong các thông báo từ chối. |
| `vendor` | Văn bản ghi tác giả hoặc nhà cung cấp. Các bộ hậu xử lý mới của dự án dùng `"Camcraft"`. |
| `legal` | Văn bản pháp lý hoặc nguồn gốc. |
| `certificationLevel` | Siêu dữ liệu mô tả tính tương thích; nó không chứng nhận độ an toàn của máy. |
| `minimumRevision` | Siêu dữ liệu mô tả phiên bản sửa đổi; nó không chọn ngữ nghĩa của engine. |
| `extension` | Phần đuôi của tệp đầu ra, chẳng hạn `"nc"`, cho tên tệp do ứng dụng tạo. CLI độc lập dùng đường dẫn đầu ra được chỉ định rõ cho nó. |
| `setCodePage` | Phép gán siêu dữ liệu tương thích được các bộ hậu xử lý hiện có sử dụng; nó không cấu hình bộ mã hóa đầu ra. |
| `capabilities` | Mặt nạ số: 1 cho phay, 2 cho tiện. Ứng dụng dùng nó để xác định bộ hậu xử lý điều khiển trục chính nào. |
| `serves` | Chuỗi hoặc mảng chỉ loại máy: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Các bộ hậu xử lý có sẵn còn có một định danh trong sổ đăng ký. |
| `programUnits` | Các đơn vị chương trình được hỗ trợ, thường là `"mm inch"` hoặc `"mm"`. Yêu cầu xuất theo inch đòi hỏi phải có `inch`. |
| `endUnits` | Các từ lệnh đơn vị, chẳng hạn `"G20 G21"` hoặc `"G700 G710"`; `"note"` cho phép dùng một ghi chú thay thế. Bắt buộc đối với tùy chọn EndUnits. |
| `coolantModes` | Đọc `Coolant` và ghi mã dung dịch trơn nguội của máy đã chọn. Nếu không có nó, các yêu cầu không phải tưới tràn sẽ bị từ chối. |
| `afterModes` | Hiện thực `AfterOperation`, bao gồm các lệnh dừng hoặc lệnh về vị trí gốc của máy được yêu cầu, và các lệnh dừng khi đổi gá đặt. |
| `liveTooling` | Hiện thực gia công hướng kính bằng đầu dao động lực với các góc C của trục chính. |
| `partInSpindle` | Ghi một đoạn chương trình chi tiết-trên-trục-chính (part-in-spindle) trên máy phay: `G43 H` của phôi, gốc tọa độ phôi của vị trí trên bàn máy và `M3` hoặc `M4`, không thay dao, và X là bán kính. |
| `axisInversion` | Hiện thực luồng X/Y đối xứng gương của engine, bao gồm các thay đổi về cung tròn và bù dao. Cũng bắt buộc đối với các phép lật WCS. |
| `probeAxisInversion` | Hiện thực việc dò đo đã được kiểm chứng trên các trục máy đối xứng gương. |
| `threadHands` | Đọc `SpindleDirection` và ghi chiều quay trục chính cần thiết cho chiều ren. |
| `workOffsetIndex` | Nhận `WorkOffset` dưới dạng số đếm từ 1. Nếu không có nó, các gốc tọa độ phôi 1–6 được truyền đến dưới dạng `G54`–`G59`. |
| `workOffsetMax` | Số gốc tọa độ phôi lớn nhất được hỗ trợ; mặc định là 6. Khai báo hợp lệ là một số nguyên từ 1 đến 1000. |
| `failOnWarning` | `true` sẽ từ chối toàn bộ chương trình nếu engine hoặc tập lệnh báo một cảnh báo. |
| `continuousThreading` | Hiện thực các lần ngắt để bẻ phoi thành một chuỗi đồng bộ duy nhất. Tài liệu của hệ điều khiển phải xác nhận hỗ trợ đồng bộ qua các khối lệnh liên tiếp. |
| `taperThreading` | Đọc `TaperThread` và `Taper` của ren (độ thay đổi đường kính trên mỗi đơn vị chiều dài dọc theo ren), rồi ghi ren côn bằng các từ lệnh côn của bộ điều khiển (các lượt `G32 X Z F`, hoặc từ lệnh `R` của `G76`, trên bộ hậu xử lý cho máy tiện Fanuc). Nếu không có nó, ren côn bị từ chối, không bao giờ được xuất thành ren thẳng. |
| `rotariesBeforeTraverse` | `true` cho biết tập lệnh quay các trục quay đến tư thế của từng đoạn chương trình tại Z an toàn, trước lần di chuyển ngang X/Y đầu tiên. Khi đó phép kiểm tra lần di chuyển ngang đầu tiên xét phôi gia công ở tư thế của chính nguyên công đó. Nếu không có nó, phép kiểm tra xét mọi tư thế mà chương trình trước đó có thể để lại. Tập lệnh do người dùng tự viết có khai báo nó sẽ nhận một ghi chú trên đường chạy dao. |
| `uprightReturn` | `true` cho biết tập lệnh lùi dao lên độ cao an toàn và quay các trục quay về vị trí số không (zero) ở đầu mỗi đoạn chương trình nằm sau một đoạn nghiêng, trước lần di chuyển ngang X/Y đầu tiên của đoạn đó. Nếu không có nó, engine sẽ từ chối, và nêu tên trong thông báo, đoạn bắt đầu mà không có góc được chỉ định sau một đoạn đã để một trục quay nằm lệch khỏi vị trí số không (zero). |
| `uprightReturnModel` | Tên kiểu máy mà `uprightReturn` có hiệu lực, dành cho tập lệnh chỉ ghi trục quay (trục toạ độ) trên một kiểu máy duy nhất, ví dụ `"FluidNC 4-axis"`. Trên mọi máy khác, engine coi tập lệnh như không khai báo `uprightReturn`. Nếu không có nó, khai báo có hiệu lực trên mọi máy. |
| `traverseAtAxisTop` | `true` cho biết trong mỗi đoạn chương trình, tập lệnh rút dao theo trục dao lên đỉnh hành trình của trục đó, dừng lại để người vận hành kiểm tra chiều cao mũi dao và đường chạy dao X/Y, thực hiện lần di chuyển ngang X/Y đầu tiên ở đỉnh đó, rồi đi xuống điểm bắt đầu đã lập trình theo cột của điểm bắt đầu. Khi đó, tại thời điểm xuất chương trình, phép kiểm tra lần di chuyển ngang đầu tiên chỉ đối chiếu chiều cao an toàn với mặt trên của phôi và với các đồ gá nằm trong cột đó. Nếu không có nó, phép kiểm tra đối chiếu chiều cao an toàn với từng đồ gá của gá đặt. Khai báo này chỉ được chấp nhận từ bộ hậu xử lý đi kèm sản phẩm: tập lệnh do người dùng tự viết được đọc như không có nó. Bộ hậu xử lý Heidenhain Klartext có đặt khai báo này. |
| `manualToolChange` | Danh sách các chế độ thay dao thủ công mà tập lệnh ghi lệnh dừng cho chúng, để người vận hành có thể kiểm tra từng lần thay dao, ví dụ `["manual-retract-top"]`. Các chế độ này là các chế độ trong `tooling.tool_change` của máy: `manual` và `manual-retract-top`. Nếu máy khai báo một chế độ thủ công mà tập lệnh không liệt kê, engine sẽ từ chối, và nêu tên trong thông báo cùng với bộ hậu xử lý và máy, trước khi bất kỳ hook nào chạy. Tập lệnh có liệt kê một chế độ cũng có thể từ chối từng máy mà trình tự dừng của nó chưa được kiểm tra trên đó, vì việc lùi dao và dừng phụ thuộc vào các tham số máy. |
| `trunnionInverseKinematics` | `true` cho biết tập lệnh xuất được đoạn chương trình 5 trục đồng thời trên máy AC kiểu bàn-bàn (table-table) không có RTCP (`controller.rtcp: false`). Engine giải mỗi khối lệnh ra tọa độ máy `X Y Z A C` (B bằng 0) và cấp cho mỗi khối lệnh có lượng chạy dao giá trị lượng chạy dao theo thời gian nghịch đảo dưới dạng `InverseTimeFeed` (min^-1, cho G93; null đối với chạy dao nhanh và đối với khối lệnh định vị đầu tiên). `FeedRate` vẫn giữ đơn vị mm/min. Engine sẽ từ chối, và nêu tên trong thông báo: cung tròn, chu trình đóng gói, bù bán kính dao, bản ghi dò đo, cắt ren, mỏ cắt hoặc tia cắt, hình học trunnion (bàn xoay nghiêng đỡ hai đầu) không đầy đủ, và tư thế giải ra nằm ngoài hành trình thẳng đã khai báo. Nếu không có nó, tập lệnh nhận luồng dữ liệu không thay đổi. |
| `trunnionDatum` | `true` cho biết script đọc giá lắp trunnion của gá đặt (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, mỗi tham số là `X Y Z` tính bằng mm) và ghi từng dòng lệnh của phân đoạn theo điểm chuẩn gia công đó. PARAM nào vắng mặt thì giữ giá trị mặc định: `A.pivot` của tệp mô tả máy, độ lệch chi tiết bằng không, điểm chuẩn ở tâm mâm xoay C. Nếu không khai báo, engine từ chối phân đoạn có nêu một trong ba tham số này và nêu tên phân đoạn đó. Ngoại lệ là phân đoạn đồng thời do bước `trunnionInverseKinematics` hậu xử lý. |
| `lineEnding` | `"lf"` (mặc định) hoặc `"crlf"`: ký tự kết thúc của mỗi dòng chương trình. Engine đọc giá trị này sau `onClose`, nên `onOpen` có thể đặt nó từ một tùy chọn đã khai báo. Các giá trị khác bị từ chối, thông báo nêu rõ tên. |
| `linearizeArcs` | `true` ghi mỗi bản ghi cung tròn thành các dây cung thẳng qua `onLinear`, dành cho bộ điều khiển không có G2/G3. Độ võng của dây cung là `chordTolerance` (mm, là 0.01 khi không nêu). Engine đọc cả hai sau `onOpen`; `chordTolerance` không phải là số dương thì bị từ chối, thông báo nêu rõ tên. |
| `explains` | `"paren"` hoặc `"semi"`. Bộ hậu xử lý phải nối thêm `explain(...)` vào các dòng lệnh của nó. |
| `commentMax` | Độ dài tối đa của chú thích giải thích, tính cả dấu phân cách; mặc định là 60. Giá trị này phải là số nguyên từ 8 đến 255 khi Explain đang bật. |
| `explainWords` | Các nghĩa theo phương ngữ, tùy chọn: văn bản, `""` để bỏ một nghĩa, hoặc `{said: "...", takes: "S"}` để kèm theo một từ lệnh giá trị. |
| `explainTool` | `"station-offset"` dành cho các từ lệnh dao tiện như T0101; nếu không thì dùng cách diễn giải dao dùng chung. |
| `declaredOptions` | Các tùy chọn có định kiểu, được chương trình chủ hiển thị và được nhận qua CLI, MCP và script. Xem bên dưới. |
| `wireEdm` | Hiện thực các phân đoạn cắt dây, kể cả bộ thông số EDM của chúng. |
| `floatingTapping` | Hiện thực taro với đầu kẹp tự lựa khi được yêu cầu rõ ràng. Nó không biến taro cứng thành taro tự lựa. |
| `tapChipBreak` | Ghi bước nhấp khi taro bẻ phoi bằng mũi taro (chu trình taro có `Q` lớn hơn không) trong một chu trình giữ đồng bộ trục chính với lượng chạy dao, hoặc từ chối và nêu rõ tên. Nếu không khai báo, việc taro bẻ phoi bị từ chối. Chỉ bộ hậu xử lý Fanuc đặt khai báo này: `Q` trên `G84` sau `M29 S`, khi tùy chọn **Rigid tap M29 before G84** của nó đang bật. |
| `fineBoring` | Hiện thực chu trình tiện lỗ tinh với lượng dịch ngang đã đo của nó. |
| `millSpindleReverse` | Hiện thực M04 cho dao phay cắt trái. |
| `leftHandTapping` | Đọc `TapHand left` và ghi chu trình taro ren trái (G74 dưới M04 trên bộ hậu xử lý Haas). Nếu không khai báo, việc dùng mũi taro ren trái bị từ chối. |
| `wcsRotation` | Hiện thực phép xoay WCS ở phía bộ điều khiển. Máy cũng phải nêu là có hỗ trợ xoay hệ tọa độ. |
| `toolChangeMacros` | Các chuỗi NC tùy chọn `{before: "...", after: "..."}` đặt quanh lần thay dao đầu tiên và quanh mỗi số hiệu dao khác nhau. Số hiệu dao lặp lại vẫn gọi hook. |

Định nghĩa `workOffsetName(n)` để hiển thị trên giao diện tên mà bộ điều khiển dùng cho gốc tọa độ phôi có chỉ số `n`. Đây là hàm hỗ trợ hiển thị, không phải hook chuyển động. Gá đặt kiểu chi tiết trên trục chính hậu xử lý mỗi phân đoạn tại gốc tọa độ phôi của vị trí trên bàn của dao thuộc phân đoạn đó, không phải tại ô gốc tọa độ phôi của gá đặt. Thông báo từ chối gốc tọa độ phôi bị xoay có nêu từ lệnh vị trí đó. Mô phỏng NC cũng làm như vậy với gá đặt kiểu chi tiết trên trục chính đang hoạt động: chương trình có nêu một từ lệnh vị trí bị từ chối, thông báo nêu rõ tên (từ lệnh, dao trên bàn và gá đặt, và gốc tọa độ do bên gọi cung cấp cũng không gỡ bỏ việc từ chối), còn từ lệnh mà không vị trí đang dùng nào nêu ra thì bị từ chối vì không khớp, thông báo nêu các từ lệnh vị trí. Bộ hậu xử lý đặt phân đoạn như vậy trên mặt kinh tuyến XZ và lấy đối xứng vị trí `+X`, điều mà hệ tọa độ mô phỏng không thể đảo ngược. Mã G đã hậu xử lý không thay đổi. Gốc tọa độ phôi bị xoay trên gá đặt kiểu chi tiết trên trục chính bị từ chối kèm lý do: phân đoạn tại vị trí trên bàn là vị trí của chi tiết nhìn từ dao trên bàn, và nó không mang phép xoay WCS nào. Mô phỏng NC cũng từ chối WCS bị xoay, vì nó chỉ ánh xạ WCS vuông góc (một gốc tọa độ và dấu của trục toạ độ, không xoay).

`serves` không được khai báo thì không chấp nhận công việc plasma hay EDM. Trên các máy khác, ứng dụng còn kiểm tra xem bộ hậu xử lý dùng phương ngữ phay hay tiện.

Mỗi mục `declaredOptions` có một `type` và một `default` tương ứng. Các kiểu là `boolean`, `integer`, `number`, `string` và `enum`. Các trường tùy chọn là `title`, `description`, `group`, `min` và `max`. Kiểu enum cần `choices` không rỗng: các chuỗi hoặc các đối tượng `{id, title}`. Ví dụ: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Bộ hậu xử lý đọc giá trị đã phân giải dưới dạng `postOptions.pauses`. Tên các tùy chọn của chương trình chủ, gồm `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` và `BetweenSetups`, được dành riêng.

## Thứ tự hook và đối số

Bước khởi tạo nạp script, kiểm tra các tùy chọn và các phép biến đổi tọa độ được hỗ trợ, rồi công bố `machine`, `program`, `programTools` và `postOptions`. Nó gọi `onOpen()` một lần. Sau đó các bản ghi chạy theo thứ tự trong luồng. Bảng mô tả các sự kiện, chứ không yêu cầu phải gọi mọi hàng. `onClose()` chạy một lần sau bản ghi cuối cùng.

| Sự kiện | Hook và đối số |
|---|---|
| Bắt đầu chương trình | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Tiếp đó, tham số `SpindleSpeed` gọi `onSpindleSpeed()` không có đối số. |
| `TOOL` | `onToolChange(number, name)`, nằm bên trong mọi macro thay dao. |
| Ranh giới phân đoạn | `onSection()` và `onSectionEnd()`. Nhãn không phải là đối số. |
| Chuyển động | Trước tiên là `onCommand(name)`: `Rapid`, `Linear` hoặc `Circular`; sau đó là `onRapid()`, `onLinear()` hoặc `onCircular()`. Chuyển động ăn dao dọc trục dùng `onPlunge()` nếu đã được định nghĩa, nếu không thì dùng `onLinear()`. |
| Chu trình | `onCommand("Drilling")`, rồi `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` khi thời gian dừng là số dương, và `onCycleEnd()`. |
| Cảnh báo | `onComment(text)`. Nó vẫn được tính là một cảnh báo ngay cả khi hook không xuất ra gì. |
| Bù dao | `onRadiusCompensation(side)`, trong đó side là `left`, `right` hoặc `off`. |
| Ranh giới chu trình ren | `onThreadCycle()` và `onThreadCycleEnd()`. Các lượt chuyển động tường minh vẫn theo sau; bộ hậu xử lý dùng chu trình gốc phải tự lọc bỏ các lượt đó. |
| Xử lý chi tiết | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Yêu cầu đo | `onProbe()`. Sự kiện này tách biệt với chuyển động dò. |
| Chuyển động dò và kết quả | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Tiêu đề plasma và mỏ cắt | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Đánh dấu | `onMark()`: một dấu tại điểm kết thúc của bản ghi chuyển động gần nhất trước đó, dưới tiêu đề `PLASMA` có nêu `MARK<ms>`. `properties.MarkDwell` là thời gian tính bằng giây. `properties.MarkHead` là `torch` hoặc `marker`; với `marker`, `machine.markingHead` cho `dx`, `dy` (mm), `on` và `off`, hoặc là `null` khi tệp mô tả máy không nêu đầu đánh dấu nào. Engine từ chối `MARK` khi script không có `onMark`, khi không tiêu đề nào nêu thời gian dừng, hoặc khi mỏ cắt đang bật lửa. |
| Khóa THC plasma | `onThcOff()` bắt đầu khóa điều khiển chiều cao trước chuyển động đầu tiên của nó. `onThcOn()` kết thúc khóa sau chuyển động cuối cùng của nó. Cả hai hook đều không nhận đối số. |
| Thời gian dừng của mỏ cắt plasma | `onTorchDwell(seconds)`: mỏ cắt đang bật lửa đứng yên trong `seconds` (0.001 đến 60) tại điểm kết thúc của bản ghi chuyển động gần nhất trước đó - thời gian dừng theo quy tắc góc tại một góc sắc. Engine từ chối `DWELL` khi script không có `onTorchDwell` hoặc khi không có mỏ cắt nào đang bật lửa. |
| Tín hiệu plasma có tên | `onSignalOn()` bắt đầu tín hiệu trước chuyển động đầu tiên của nó. `onSignalOff()` kết thúc tín hiệu sau chuyển động cuối cùng của nó. Cả hai hook đều không nhận đối số; tên nằm trong `properties.Signal`. |
| Tia cắt nước | `onJetOn()` và `onJetOff()`: tia mở trước bản ghi chuyển động kế tiếp và đóng sau bản ghi trước đó, dưới tiêu đề `WATERJET` của phân đoạn. |
| Kết thúc chương trình | `onClose()` |

Chỉ giá trị `false` đúng nguyên văn do `onCommand` trả về mới lọc bỏ chuyển động hoặc chu trình đó. Engine đếm các bản ghi bị lọc và hiển thị chúng trong bản theo vết. Chuyển động bị lọc không làm thay đổi vị trí của engine: bản ghi kế tiếp bắt đầu tại điểm cuối cùng mà chương trình đã ghi. Chu trình bị lọc vẫn bắt đầu chuỗi kế tiếp tại lỗ (X, Y, R). Chương trình có bản ghi bị lọc là chương trình không hoàn chỉnh. Ứng dụng từ chối nó và không ghi tệp nào; thông báo từ chối nêu số lượng và từng `message()` của bộ hậu xử lý. Công cụ `post` cũng từ chối nó, trừ khi bạn đưa vào `--allow-swallowed`. Các hook vòng đời, kể cả sự kiện dò và mỏ cắt, không đi qua `onCommand`. Hầu hết hook có thể vắng mặt, nhưng engine từ chối việc thiếu hook cho bù dao, dò có bảo vệ hoặc điều khiển mỏ cắt khi các bản ghi đó xuất hiện. Khóa THC và tín hiệu có tên yêu cầu cả hai hook trong cặp và một mỏ cắt đang bật lửa. Các hành vi không được hỗ trợ khác phải gọi `message()` kèm nguyên nhân rõ ràng.

## Bản ghi đầu vào

Luồng `.cnc` bắt đầu bằng `; HSMW-CNC v1`. Nếu không có tiêu đề này, bộ phân tích chấp nhận định dạng cũ `.cl`. Hình học dùng micrômét số nguyên; tốc độ tiến dao dùng mm/min nhân với 1000; từ lệnh trục quay dùng mili độ. Hook nhận milimét, mm/min, độ và giây. Bộ phân tích chuẩn hóa các dấu chu trình kiểu cũ về thứ tự chương trình trước khi gán chỉ số bản ghi cho bản theo vết.

| Bản ghi | Nội dung |
|---|---|
| `PARAM name value` | Giá trị có tên; chuỗi có thể chứa khoảng trắng. Giá trị số thực được bộ ghi viết với sáu chữ số thập phân. |
| `WARN text` | Cảnh báo kiểm tra, được đếm và chuyển cho `onComment`. |
| `TOOL number name` | Số hiệu dao trong thư viện, đánh số từ 1, và tên dao. |
| `SECTION label` / `ENDSECTION` | Ranh giới nguyên công. |
| `Rapid X i Y i Z i` | Điểm cuối tuyệt đối của chạy dao nhanh. |
| `Feed X i Y i Z i F i` | Điểm cuối tuyệt đối của chuyển động cắt và lượng chạy dao. |
| `Plunge X i Y i Z i F i` | Điểm cuối tuyệt đối của chuyển động ăn dao dọc trục và lượng chạy dao. |
| `Arc CW` hoặc `Arc CCW`, theo sau là XYZ/F và hai từ lệnh tâm | `I J` chọn XY, `I K` chọn XZ, `J K` chọn YZ. Tâm là tọa độ tuyệt đối, bất kể tên thuộc tính là `IJKIncrement`. |
| Hậu tố chuyển động `A i B i C i` | Các góc dao được lệnh. Chúng định vị mũi dao; chúng không hàm ý có bù dao theo tâm xoay. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Chu trình có sẵn. R là chiều cao rút dao, ENTRY là chiều cao vào dao, Q là bước khoan nhấp, P là thời gian dừng tính bằng mili giây, AT là điểm neo của chuỗi. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Bật hoặc hủy bù dao ở chuyển động kế tiếp. Khi không có WEAR, đường chạy dao theo sau là biên dạng chi tiết; khi có WEAR, đó là đường chạy của tâm dao. |
| `THREAD …` / `THREAD END` | Mô tả chu trình cắt ren gốc bao quanh các lượt chạy dao tường minh. Các từ lệnh bắt buộc được liệt kê bên dưới. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Xử lý chi tiết; các trạm chuyển được đánh số từ 1. |
| `PROBE i` | Yêu cầu dung sai đo. |
| `GUARD x y z F feed` | Định vị đầu dò có bảo vệ, dừng khi chạm. |
| `TOUCH x y z EXPECT x y z F feed M index` | Đích dò, điểm kích hoạt dự kiến, lượng chạy dao và chỉ số phép đo. Dùng `-` khi không đo. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Chuyển động lùi tương đối khỏi điểm kích hoạt đầu dò, điểm cuối dự kiến và lượng chạy dao. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Kết quả dò: đặt gốc tọa độ phôi n (0–5) hoặc chỉ xác nhận. Lặp lại các nhóm AXIS cho các trục toạ độ được đo. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Bề rộng mạch cắt, các chiều cao, độ trễ, chế độ bù dao và chế độ tốc độ tiến dao của phân đoạn. Các chiều cao và độ trễ không được nêu thuộc về phần tự động hóa của bộ điều khiển. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, có thể kèm `PARENTid SMALLfactor` | Bắt đầu một biên dạng; SMALL là hệ số tốc độ tiến dao nhân với 1000. |
| `TORCH OFF Cid` | Kết thúc chính biên dạng đó. Không được phép chạy dao nhanh khi đang bật lửa. |
| `MARK` | Một dấu (một chấm đột tâm) tại điểm cuối của bản ghi chuyển động trước đó. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Khóa chiều cao mỏ cắt plasma và các tín hiệu có tên. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Phần đầu của một phần cắt tia nước, đứng trước `SECTION` của phần đó. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Mở hoặc đóng tia cho một biên dạng. |
| `START X i Y i Z i` / `END` | Các dấu vị trí kiểu cũ, được đọc qua mà không gọi hook nào. |

Các loại chu trình là `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` và `FINEBORE`. Trình phân tích cú pháp cũng chấp nhận các từ có khóa viết liền hoặc viết tách, chẳng hạn `X1000`, `X 1000`, `X:1000` hoặc `X=1000`. Bản ghi ren yêu cầu `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; các cờ tùy chọn là `ALT 1`, `REP 1`, `DIP 1` và `AIR 1` (chuyển động lấn dao bằng chạy dao nhanh của chu trình nằm trong khoảng trống, không chạm vật liệu). LEAD là giá trị milimét dạng thập phân; ANGLE tính bằng độ. Các từ hình học còn lại tính bằng micromét. HAND là `right` hoặc `left`.

## Các thuộc tính mà hook dùng được

`properties` (cũng là `W`) chứa các tham số tích lũy và các giá trị của bản ghi hiện tại. Hãy kiểm tra các giá trị tùy chọn trước khi dùng. Các từ trục quay bị thiếu thì không tồn tại, chứ không phải có giá trị bằng không. Trừ `OriginX/Y/Z` khỏi các vị trí tuyệt đối để xuất theo gốc tọa độ phôi. Không trừ gốc tọa độ khỏi các giá trị gia số. Bộ máy xử lý áp dụng các phép biến đổi WCS và trục máy đã khai báo trước khi gọi hook.

| Thuộc tính | Ý nghĩa |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Điểm trước bản ghi và điểm cuối của bản ghi, tính bằng mm. XYZ của chu trình là tâm XY và Z đáy. |
| `A`, `B`, `C` | Các góc lệnh tùy chọn, tính bằng độ. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Đối tượng tâm tuyệt đối `{I,J}`, `{I,K}` hoặc `{J,K}`; mặt phẳng `XY`, `XZ`, `YZ`; chiều `CW` hoặc `CCW`. |
| `FeedRate` | Tốc độ tiến dao tính bằng mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Thông tin nhận dạng và hình học của dao. Bán kính góc chỉ được đưa vào khi có giá trị dương. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; yêu cầu trục chính `reverse` tùy chọn; gia công bằng dao quay truyền động `radial` tùy chọn. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Chỉ số gốc tọa độ phôi hoặc từ G kiểu cũ, và gốc tọa độ của lần gá đặt tính bằng mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Giới hạn phôi và bán kính quét khi tiện, tính bằng mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Các chữ cái X/Y bị lật; góc xoay yaw của WCS tính bằng độ; chế độ xoay `bake` hoặc `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Yêu cầu dung dịch trơn nguội, hành động ở cuối phần và tên lần gá đặt tiếp theo khi đổi gá đặt. Nếu không nêu dung dịch trơn nguội thì nghĩa là tưới tràn; nếu không nêu hành động thì nghĩa là tiếp tục. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Các chiều cao của phần, tính bằng mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Thông tin nhận dạng và chú thích; hướng dao tiện 1–9 cũng xác định điểm điều khiển mũi dao cho các phần tiện có áp dụng. |
| `command` | Tên sự kiện chuyển động hoặc vòng đời. |
| `Advance`; `From`, `To`; `Tolerance` | Khoảng đẩy phôi khi nạp tính bằng mm, các trạm chuyển, dung sai đo tính bằng mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Phía bù, bán kính tính bằng mm, và `control` hoặc `wear`. |
| `CycleType`, `TappingMode` | Mục đích của chu trình; FLOATINGTAP trở thành `TAP` kèm `floating`, còn TAP dùng `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Các chiều cao lùi dao/vào dao của chu trình, bước khoan nhấp tính bằng mm, thời gian dừng tính bằng giây, tốc độ tiến dao; tốc độ tiến dao của chu trình kiểu cũ có thể là null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Tốc độ tiến dao và Z thấp nhất của chuỗi đã khai triển; độ dịch ngang khi tiện lỗ tinh. Các giá trị này có thể là null khi không có. |
| `LinearMovementIncludeOpts` | `{L:[1]}` cho các chuyển động ăn dao dọc trục. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Điểm cuối và các kích thước của chu trình ren. Góc tính bằng độ, chiều dài tính bằng mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Các giá trị boolean của chu trình ren. Một PARAM đứng trước cũng có thể nêu tên ChipBreakDips. |
| `SetWorkOffset` | Đích ghi kết quả dò: **đánh số từ 0**, 0–5 ứng với G54–G59; -1 nghĩa là không đặt gốc nào. Giá trị này khác với WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Điểm kích hoạt danh định của lần chạm dò tính bằng mm, tốc độ tiến dao khi dò tính bằng mm/min, và chỉ số phép đo (-1 nghĩa là không có). Chuyển động dò có bảo vệ (probe guard) cũng dùng Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Khoảng lùi gia số của đầu dò khi rút ra, tính bằng mm. Điểm EXPECT của nó cập nhật vị trí trong bộ máy xử lý. |
| `Axes` | Mảng kết quả dò gồm `{Axis, Expected, Measures}`: chữ cái trục toạ độ, tọa độ mong đợi tính bằng mm và các chỉ số phép đo. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Mạch cắt tính bằng mm; `control`/`computer`; các chiều cao tùy chọn tính bằng mm và thời gian trễ tính bằng giây; `auto`/`stated`; chiều đảo ngược. Được xóa tại ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id biên dạng của mỏ cắt, `outer`/`inner`/`open`, biên dạng cha tùy chọn và hệ số tốc độ tiến dao. |
| `EdmCondition`, `WireSide` | Id bộ thông số cắt dây và chú thích `die`/`punch`. Các chuyển động cắt dây mô tả đường chạy dao của tâm dây. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Bộ thông số xung định hình, giá trị pickup tính bằng mm, kiểu và bán kính chuyển động lắc ngang của điện cực (orbit). Bộ hậu xử lý xung định hình hiện tại từ chối chuyển động lắc này. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Góc côn tính bằng độ, độ lệch của dẫn hướng trên tính bằng mm, hoặc mô tả cách ghép cặp 4 trục. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Côn theo từ góc: `angle`, `mitre`/`cone`, Z của mặt phẳng lập trình, góc có dấu. Các giá trị này thay cho U/V khi áp dụng được. |

## Biến toàn cục và hàm trợ giúp dựng sẵn

`currentPosition` là vị trí `{X,Y,Z}` trước bản ghi chuyển động hiện tại. `program` chứa `{number, numbered, comment}`; `programNumber` là cùng số đó. Số mặc định là 1; chú thích mặc định để trống. `programTools` là mảng gồm `{number, name, diameter, kind}` dùng cho phần đầu. `postOptions` chứa các lựa chọn của phần mềm chủ và các tùy chọn đã khai báo, đã được phân giải. Dùng `postOptions.Units` (mặc định là `mm`) làm đơn vị của chương trình. Khi xuất theo inch, chia các chiều dài và tốc độ tiến dao cho 25.4 và ghi chế độ đơn vị trước chuyển động. `machine.units` mô tả đơn vị riêng của tệp mô tả máy.

`machine` cung cấp tên/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` và `safeRetractZ`. Loại máy và thông tin EDM được đưa vào khi áp dụng được. Nếu chưa biết chiều cao lùi dao thì giá trị này là null. Không bao giờ được giả định Z0 của máy là an toàn. Đầu ra RTCP yêu cầu máy có hỗ trợ về mặt hình học.

| Hàm trợ giúp | Cách hoạt động |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Nối thêm vào dòng đang chờ. writeWord bỏ qua null, undefined và chuỗi rỗng. |
| `writeln(s)` | Nối thêm rồi đẩy ra dòng đang chờ nếu dòng không rỗng. |
| `writeBlock(...parts)` | Đẩy ra dòng đang chờ, ghép các thành phần không rỗng bằng dấu cách và xuất ra một dòng lệnh. |
| `writeAddress(letter, value, dp)` | Nối thêm một chữ cái và số đã định dạng; bỏ qua giá trị null/undefined. Hàm không thêm dấu cách. |
| `writeComment(s)` | Xuất cặp ngoặc đơn; thay các ngoặc đơn lồng bên trong và các ký tự điều khiển bằng dấu cách. |
| `writeBlankLine()`; `linesWritten()` | Xuất một dòng trống; đẩy ra dòng đang chờ và trả về số dòng đầu ra. |
| `getProperty(k)`; `setProperty(k,v)` | Đọc hoặc thay đổi đối tượng thuộc tính hiện tại. |
| `message(s)` | Thêm một cảnh báo. Hàm không xuất văn bản NC nào và chặn việc ghi tệp của ứng dụng. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Số chữ số thập phân cố định, mọi số không (zero) ở cuối đều được bỏ; mặc định 3 chữ số thập phân. Số không hợp lệ trở thành `"0"`; hãy kiểm tra hợp lệ trước. Các hàm này không chuyển đổi đơn vị. |
| `formatFeed(v)` | Làm tròn tốc độ tiến dao dương hữu hạn thành số nguyên; giá trị không hợp lệ hoặc không dương trở thành `"0"`. |
| `setLanguageVersion(v)` | Được chấp nhận và bị bỏ qua. |
| `explain(...words)` | Chú thích giải thích, hoặc văn bản rỗng khi Explain đang tắt. Cũng chấp nhận một mảng. Bộ hậu xử lý phải tự nối thêm chú thích này. |
| `rotaryRate(letter)` | Giới hạn tốc độ tiến dao của trục quay trên máy, nếu không có thì lấy giới hạn chạy dao nhanh, tính bằng độ/min; 0 khi không được nêu. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Giới hạn trên của tốc độ tiến dao, tính từ chiều dài thẳng theo mm và các cặp `[degrees, degrees/min]`. Chế độ là `composite` hoặc `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Trả về `{feed,capped}` hoặc `{refuse:text}` cho hình học đã qua hậu xử lý. prev giữ các góc trước đó; step và gốc tọa độ mô tả cách làm tròn đầu ra. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Đọc lại tốc độ tiến dao đã làm tròn theo mm/min; tạo một từ F đã bị giới hạn và làm tròn theo hướng an toàn, hoặc văn bản rỗng khi thấp hơn mức tối thiểu dùng được. |

Bộ máy xử lý sở hữu bộ đệm đầu ra `OUT`, dòng đang chờ `LINE` và mảng cảnh báo `MESSAGES`. Hãy dùng các hàm trợ giúp thay vì thay đổi trực tiếp các bộ đệm đó. `onComment` mặc định lặp lại văn bản. Các hook mặc định cho việc nạp, dỡ và chuyển chi tiết gia công chỉ ghi chú thích; `onProbe` mặc định ghi dung sai dưới dạng chú thích. Các mặc định này không thực hiện bộ cấp phôi, việc chuyển trạm hay giao thức đo.

Không được phụ thuộc vào thời gian hoặc tính ngẫu nhiên. Đầu vào giống nhau phải cho đầu ra giống nhau. Hook bị giới hạn về số vòng lặp, độ đệ quy, ngăn xếp và lượng đầu ra. Vượt giới hạn là một lỗi, không phải là sự cho phép xuất ra chương trình dở dang.

## Từ chối: nguyên nhân và cách khắc phục

Ứng dụng kiểm tra tài liệu trước khi chạy bộ hậu xử lý. Ứng dụng cũng từ chối mọi cảnh báo từ bộ máy xử lý. Khi từ chối, ứng dụng giữ nguyên tệp đầu ra hiện có. Công cụ độc lập xử lý cảnh báo theo cách khác, được mô tả bên dưới. Thông báo có thể kèm tên nguyên công, gá đặt, máy hoặc bộ hậu xử lý đứng trước phần văn bản trong bảng này. Hãy đọc các tên đó để tìm thiết lập bị ảnh hưởng.

| Văn bản thông báo hoặc các từ nhận biết | Nguyên nhân và cách khắc phục |
|---|---|
| `no operations to post` / `every operation is suppressed` | Tạo một nguyên công hoặc đưa một nguyên công vào chương trình. |
| `fix the tool before posting` | Thiếu dao hoặc dao không phù hợp. Chọn một dao hợp lệ trước khi tạo đường chạy dao. |
| `no toolpath yet - generate it first` | Tạo đường chạy dao cho nguyên công được nêu tên. |
| `inputs moved since generation - regenerate before posting` | Một đầu vào đã thay đổi. Tạo lại và kiểm tra nguyên công. |
| `post blocked -` theo sau là các vấn đề khi kiểm tra | Khắc phục vấn đề được nêu tên về lẹm dao, va chạm, giới hạn, đồ gá, rà soát hoặc gá đặt. Xem [Đọc thông báo từ chối](@/guide/reference/refusals.md). |
| Loại máy / bộ hậu xử lý không khớp; `serves` | Chọn bộ hậu xử lý cho đúng loại máy thực tế. Bộ hậu xử lý tùy chỉnh phải khai báo các loại máy mà nó hỗ trợ. |
| Đơn vị chương trình / `programUnits` | Chọn đơn vị chương trình được hỗ trợ hoặc một bộ hậu xử lý đã được thử nghiệm cho đơn vị đó. |
| `EndUnits` / `endUnits` | Bỏ yêu cầu đổi đơn vị ở cuối, hoặc dùng bộ hậu xử lý có thực hiện việc đó. |
| `Explain G-code is on` | Tắt Explain hoặc triển khai một dạng chú thích được hỗ trợ. Sửa commentMax hoặc bảng giải thích không hợp lệ. |
| `does not declare coolantModes` | Dùng Flood hoặc bộ hậu xử lý đọc được dung dịch trơn nguội được yêu cầu. Nếu máy thiếu mã dung dịch trơn nguội thì cũng cần khắc phục. |
| `does not declare afterModes` | Dùng Continue, chọn chế độ Between setups (giữa các lần gá đặt) phù hợp, hoặc dùng bộ hậu xử lý ghi được lệnh dừng/về vị trí gốc máy cần thiết. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` hoặc `millSpindleReverse` | Bộ hậu xử lý không thể biểu diễn hoạt động trục chính/ren được yêu cầu. Chọn một bộ hậu xử lý có hỗ trợ và đã được thử nghiệm; không được chỉ thêm cờ. |
| `floatingTapping is not declared` / độ dịch hoặc khả năng tiện lỗ tinh | Dùng bộ hậu xử lý có thực hiện chu trình đó. Với tiện lỗ tinh, hãy kiểm tra độ dịch ngang đã tạo ra. Bộ hậu xử lý Fanuc chỉ ghi `G76` kèm `Q` khi tệp mô tả máy nêu `spindle.orientation: true` và `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` hoặc `-Y`, theo cách tham số No. 5101 của bộ điều khiển thiết lập) và độ dịch của nguyên công nằm theo đúng hướng đó. |
| `does not declare tapChipBreak` | Dùng bộ hậu xử lý Fanuc với tùy chọn **Rigid tap M29 before G84** được bật, hoặc chọn chu trình taro thường (không bẻ phoi). Không được chỉ thêm cờ: bộ điều khiển phải giữ trục chính và tốc độ tiến dao đồng bộ trong khi mũi taro lùi ra. |
| `work offset … is not a work offset number` | Đặt số gốc tọa độ phôi là số nguyên từ 1 đến 1000, trong giới hạn của bộ hậu xử lý. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Chọn gốc tọa độ phôi mà bộ điều khiển/bộ hậu xử lý hỗ trợ, hoặc dùng bộ hậu xử lý có hỗ trợ. |
| `axisInversion` / `probeAxisInversion` / từ chối do trục bị đảo | Dùng bộ hậu xử lý đã được thử nghiệm với đúng cấu hình trục toạ độ thực tế. Sửa định nghĩa trục máy không được hỗ trợ. |
| `WcsRotation Control` / `wcsRotation` | Dùng Bake into XY hoặc một bộ điều khiển và bộ hậu xử lý có hỗ trợ. Không thể kết hợp phép xoay trên bộ điều khiển với các trục bị đảo. |
| `on a rotated work offset is not supported` | Dùng lần gá đặt không xoay cho chức năng được nêu tên: dò, EDM, cắt ren, dao quay truyền động, trục quay hoặc cung tròn ngoài mặt phẳng XY. |
| `does not define onRadiusCompensation` | Dùng bù dao bằng máy tính, hoặc triển khai các hook bù dao của bộ điều khiển và các đoạn dẫn vào/ra an toàn. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` hoặc `onProbeResult` | Dùng bộ hậu xử lý có giao thức dò có bảo vệ theo yêu cầu. Chuyển động chạy theo tốc độ tiến dao thông thường không phải là phương án thay thế an toàn. |
| `wireEdm` / `does not serve a sinker EDM` | Chọn đúng bộ hậu xử lý EDM và cung cấp dữ liệu bộ thông số/mã của máy cho nó. |
| Cảnh báo về mỏ cắt/phần đầu/biên dạng | Sửa luồng bản ghi: một phần đầu, các id ON/OFF khớp nhau, không chạy dao nhanh khi mỏ cắt đang bật, và mỏ cắt không được còn bật ở cuối phần hoặc cuối chương trình. Triển khai cả hai hook mỏ cắt. |
| `post blocked - … warning(s)` | Xem xét mọi cảnh báo, kể cả WARN trong luồng và các lệnh gọi message của script. Khắc phục nguyên nhân rồi chạy hậu xử lý lại. |
| `post engine:` / lỗi script / lỗi phân tích cú pháp | Sửa dòng mã nguồn, bản ghi đầu vào, tùy chọn hoặc dữ liệu máy được nêu tên. |
| `post output line limit exceeded` / giới hạn vòng lặp hoặc đệ quy | Loại bỏ việc khai triển hoặc đệ quy mất kiểm soát. Không được dùng đầu ra dở dang. |

Bộ hậu xử lý cũng có thể từ chối do các giới hạn riêng của bộ điều khiển: tốc độ trục chính, lùi dao an toàn, khoảng hở, tốc độ tiến dao của chu trình đóng gói, hỗ trợ taro hoặc bộ thông số EDM. Dùng thông tin được nêu tên để sửa máy hoặc nguyên công. Giữ nguyên việc từ chối khi hành vi của bộ điều khiển vẫn chưa được xác nhận.

## Chạy riêng một bộ hậu xử lý

Từ bản mã nguồn đã checkout, chỉ build công cụ độc lập:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Các bản build đã cài đặt có thể gọi trực tiếp `post` (`post.exe` trên Windows). Thêm `--machine path/to/machine.mch` để cung cấp thông tin về máy. Thêm `--option key=value`, có thể lặp lại, cho các tùy chọn đã khai báo; công cụ sẽ kiểm tra khóa, kiểu và phạm vi giá trị. `--units` chỉ chấp nhận `mm` hoặc `inch`. `--program <n>` đặt số chương trình của từ O (1 đến 99999), còn `--comment <text>` đặt chú thích chương trình trên dòng của từ O. Ví dụ, `--option airTest=true` cho ra một chương trình Haas chạy thử không cắt vào phôi (air-test). Ba đường dẫn theo vị trí luôn là: tập lệnh, luồng đầu vào, chương trình đầu ra.

Đọc `example.nc`, danh sách cảnh báo và `trace.txt`. Mỗi khối trong tệp vết nêu tên bản ghi đầu vào và các dòng mà nó tạo ra. Một bản ghi bị lọc bỏ sẽ ghi `(no output)`; khối đầu và khối kết thúc không có chỉ số bản ghi. Thông báo chẩn đoán JavaScript chỉ đến `user.cps` với vị trí trong mã nguồn đánh số từ 1.

**Công cụ này không chạy bước kiểm tra xác minh tài liệu.** Nó ghi đầu ra và báo thành công ngay cả khi bộ máy xử lý đưa ra cảnh báo. Có một ngoại lệ: khi `onCommand` đã lọc bỏ một bản ghi, công cụ không ghi chương trình nào và báo thất bại. `--allow-swallowed` ghi ra chương trình không đầy đủ; một chuyển động bị nuốt mất vẫn đứng yên tại điểm cuối cùng đã ghi, và một chu trình bị nuốt mất vẫn bắt đầu tại lỗ. Cảnh báo được đưa ra stderr, hoặc vào `--log` nếu có chỉ định, kể cả khi thất bại theo cách đó, và tệp vết cũng được ghi. Tệp nhật ký chỉ được ghi khi có cảnh báo, nên một tệp nhật ký cũ có thể đã lỗi thời; hãy dùng đường dẫn mới cho mỗi lần chạy. Lỗi phân tích cú pháp, lỗi tập lệnh, lỗi tùy chọn và lỗi tệp đều báo thất bại. Công cụ ghi chương trình, nhật ký và tệp vết vào một tệp tạm bên cạnh tệp đích, rồi đổi tên tệp tạm đè lên tệp đích. Nếu ghi thất bại, thông báo lỗi nêu tên tệp, và chương trình đã có sẵn tại đường dẫn đó được giữ nguyên: không có chương trình ghi dở nào nằm lại dưới tên của nó. Không gửi đầu ra gỡ lỗi này đến máy như một chương trình đã được xác minh.

## Ví dụ nhỏ hoàn chỉnh

Bộ hậu xử lý này tạo ra một bản ghi vết dạng văn bản, không phải mã G chạy được. Nó cố ý từ chối các loại chuyển động khác để bản ghi không được hỗ trợ vẫn hiện rõ. Lưu nó thành `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Lưu nội dung này thành `example.cnc` rồi chạy lệnh ở trên:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Đầu ra gồm đúng bốn dòng sau, mỗi dòng kết thúc bằng một ký tự xuống dòng:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

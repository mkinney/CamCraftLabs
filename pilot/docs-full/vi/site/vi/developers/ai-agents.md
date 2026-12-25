+++
title = "Đóng góp bằng tác tử AI"
description = "Bắt đầu dùng Claude Code với CamCraft, quy trình từ issue đến merge, và những gì chúng tôi học được khi chạy tác tử trên nhiều máy tính."
weight = 5
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Phần lớn các thay đổi của CamCraft được viết bởi các tác tử AI lập trình (Claude Code, Codex và các tác tử khác) mà người đóng góp chạy trên máy tính của chính họ. Trang này nói về mặt thực hành: cách bắt đầu, công việc đi từ một issue đến `main` như thế nào, và những cạm bẫy chúng tôi đã gặp. Bản thân các quy tắc nằm trong [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); khi trang này và `AGENTS.md` khác nhau thì `AGENTS.md` là đúng.

Việc hỏi đáp và phối hợp diễn ra trên [CamCraft Discord](https://discord.gg/bBWjkAgX5).

## Giờ đầu tiên của bạn

1. **Hãy chào hỏi** trên [CamCraft Discord](https://discord.gg/bBWjkAgX5): bạn có máy CNC nào, và bạn muốn làm việc gì.
2. **Những thứ bạn cần:**
   - một tài khoản GitHub, và [GitHub CLI](https://cli.github.com/) đã đăng nhập (`gh auth login`) - các tác tử dùng nó để đọc issue và mở PR;
   - [Rust](https://rustup.rs/) bản stable, và `git`; trên Linux, bản build giao diện đồ họa (GUI) còn cần `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` và `libx11-dev` (tên gói trên Debian/Ubuntu);
   - một tác tử AI lập trình. Claude Code cần gói Claude trả phí hoặc tín dụng API; gói Pro là đủ để bắt đầu, còn dùng nhiều hơn thì cần gói Max. Các tác tử khác (Codex và tương tự) cũng dùng được - chúng đọc cùng tệp `AGENTS.md`;
   - dung lượng đĩa trống: khoảng 30 GB để bắt đầu, và thêm nữa cho mỗi worktree bổ sung (xem bên dưới).
3. **Fork, clone, build:** fork `NeoTech/Camcraft` trên GitHub, clone bản fork của bạn, thêm kho gốc làm `upstream`, rồi xem nó chạy:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Lần build đầu tiên mất một lúc; các lần sau thì nhanh. Skill `/fork-sync` giữ cho `main` và các tệp quy trình trong bản fork của bạn đồng bộ với dự án.
4. **Tìm issue đầu tiên:** các lỗi đang mở, chưa ai nhận, có nhãn mức công sức nhỏ - [lỗi P3/P7, mức công sức low hoặc medium](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Đọc issue và các bình luận của nó, rồi nhận issue bằng một bình luận.
5. **Yêu cầu tác tử của bạn thực hiện:** trong Claude Code, `/work-issue <number>` chạy toàn bộ quy trình bên dưới. Hãy đọc PR nháp của nó trước khi bạn đánh dấu PR là sẵn sàng.

## Bắt đầu với Claude Code

1. Cài đặt [Claude Code](https://claude.com/claude-code) và bộ công cụ Rust bản stable, rồi fork và clone kho mã nguồn.
2. Khởi động Claude Code trong bản clone. Nó tự động đọc `AGENTS.md`, và các skill của dự án trong `.claude/skills/` có sẵn dưới dạng lệnh gạch chéo:
   - `/work-issue` - nhận một issue, tạo nhánh từ `main` mới nhất, sửa lỗi kèm một bài kiểm thử cố định hành vi (pinning test), chạy cổng kiểm thử nhanh, mở một PR nháp.
   - `/gh-issues` - đọc, tạo và cập nhật issue theo cách dự án yêu cầu.
   - `/gate` - chạy một cấp của cổng kiểm thử.
3. Tùy chọn: CamCraft có một máy chủ MCP (`camcraft-cli mcp`), nhờ đó tác tử có thể điều khiển một tài liệu CAM không cần giao diện để tái hiện lỗi hoặc kiểm tra kết quả ([AI và tự động hóa](@/guide/automate/ai.md)).

Một nhiệm vụ đầu tiên phù hợp là issue `P3` hoặc `P7` có nhãn `effort:low` hoặc `effort:medium`. Việc sửa lỗi (`P1`-`P3`) luôn được hoan nghênh nhất.

## Từ issue đến `main`

1. **Trước tiên hãy xem những gì đang mở.** Trước khi bắt đầu, hãy tìm trong các PR và issue đang mở xem có cùng thay đổi đó không: một số issue khác cho cùng một lỗi, hoặc một PR thay đổi cùng các tệp (`gh pr list --state open --json number,title,files`). Nếu đã có người làm, hãy bình luận ở đó thay vì bắt đầu một bản thứ hai - hai PR cho một thay đổi không thể cùng được merge.
2. **Chọn và nhận việc.** Các issue đang mở là danh sách công việc, sắp theo mức ưu tiên (`P1` trước; `P?` đang tạm dừng, đừng đụng vào). Nhận một issue bằng cách bình luận `claimed: <who> · <plan>` - một bình luận chính là lời nhận việc. Hãy đọc các bình luận trước: nếu người khác đã nhận và lời nhận đó còn hiệu lực thì issue đã có người làm.
3. **Tạo nhánh từ `main` mới nhất**, mỗi nhánh một issue, tốt nhất là mỗi issue một git worktree.
4. **Sửa lỗi kèm một bài kiểm thử cố định hành vi (pinning test)** - bài kiểm thử thất bại trước khi sửa và đạt sau khi sửa. Chạy cổng kiểm thử nhanh: `cargo xtask gate quick --base main`.
5. **Mở một PR nháp.** Phần mô tả được người review kiểm tra, vì vậy hãy ghi đầy đủ ngay từ lần đầu:
   - những gì đã thay đổi, các số đo (con số, trước và sau), tên các bài kiểm thử cố định hành vi, và những gì *chưa* được chạy thử;
   - `Changelog:` kèm một dòng (hoặc `none` đối với tài liệu/kiểm thử);
   - `Fixes #N` (hoặc `Refs #N` nếu chỉ làm một phần công việc);
   - `Process change: yes` nếu bạn đã đụng đến một tệp quy trình (`AGENTS.md`, `.claude/`, `xtask/`, các script của cổng kiểm thử);
   - **ảnh chụp màn hình trước/sau** cho mọi thay đổi giao diện nhìn thấy được, dưới dạng ảnh trên một nhánh chỉ chứa ảnh trong bản fork của bạn (không bao giờ đặt trong chính nhánh PR);
   - lý do cho mọi tệp nhị phân kiểm thử cấp cao nhất mới (hoặc thêm bài kiểm thử vào một bộ kiểm thử đã có).
6. **Đánh dấu PR là sẵn sàng** khi cổng kiểm thử đạt (xanh) và phần mô tả đã đầy đủ.
7. **Review.** Người review của dự án kiểm tra PR: họ build nó sau khi merge với `main`, chạy các bài kiểm thử mà nó đụng đến và đọc nó đối chiếu với các quy tắc của dự án. Những thay đổi có thể ảnh hưởng đến mã G do bộ hậu xử lý xuất ra, va chạm, mô phỏng hoặc hình học được review an toàn kỹ hơn. Các phát hiện được gửi lại dưới dạng bình luận trên PR; hãy sửa chúng trên cùng nhánh đó bằng lệnh push thông thường (không bao giờ force-push).
8. **Merge.** Khi review không còn vấn đề gì, những người bảo trì sẽ merge PR. Nếu `main` đã thay đổi và PR của bạn bị xung đột, hãy merge `main` vào nhánh của bạn khi được yêu cầu - bạn không cần chạy theo mọi lần merge.

**Một loạt PR bắt đầu từ hình dạng của nó.** Nếu một tính năng cần nhiều PR xếp chồng, hãy mở PR đầu tiên trước và nói rõ rằng nó mở đầu một loạt. Khi PR đó định ra một hình dạng mà các phần khác dựa vào (một kiểu dữ liệu, một định dạng tệp, một API, một trường trong tệp dự án), nó được review thiết kế trước khi các phần sau được đưa vào - như vậy rẻ hơn là làm lại năm PR.

Thiếu giấy tờ (ảnh chụp màn hình, `Process change:`, `Changelog:`) là lý do phổ biến nhất khiến phải có vòng review thứ hai. Bỏ ra mười giây cho phần mô tả sẽ tiết kiệm một giờ review lại.

## Mẹo và cạm bẫy

- **Đĩa.** Mỗi worktree có `target/` riêng: 10-25 GB cho một bản build bình thường, và 150-200 GB sau khi các lượt kiểm thử nặng ở chế độ release đã chạy trong đó. Hãy xóa worktree khi PR của nó đã được merge (`git worktree remove`), và theo dõi dung lượng trống nếu bạn chạy nhiều tác tử.
- **Bộ đệm biên dịch.** [sccache](https://github.com/mozilla/sccache) giúp một worktree mới không tốn nhiều công: `cargo xtask gate` tự động dùng nó khi nó có trong `PATH`. Không bao giờ đặt `CARGO_TARGET_DIR` (nó làm hỏng bộ đệm giữa các worktree và trộn lẫn các crate giữa những bản build chạy đồng thời). Nếu build bị treo, có thể một máy chủ sccache đã bị kẹt: `sccache --stop-server` rồi build lại.
- **Mỗi bản checkout một cổng kiểm thử.** Không pull hoặc chuyển nhánh trong một bản checkout khi đang có cổng kiểm thử chạy ở đó; hãy cho mỗi công việc chạy đồng thời một worktree riêng.
- **Lệnh chạy lâu.** Build và cổng kiểm thử mất vài phút. Hãy chạy chúng ở chế độ nền (hoặc trong một tác tử phụ) thay vì để chúng chặn phiên làm việc.
- **Lỗi không phải do bạn.** Nếu một bài kiểm thử nặng thất bại, trước tiên hãy kiểm tra nó trên `main` nguyên bản: lỗi cũng xảy ra trên `main` thì không chặn PR của bạn.
- **Windows.** Kho mã nguồn cố định ký tự kết thúc dòng là LF (`.gitattributes`). Các bài kiểm thử giao diện dùng GPU có thể chạy không ổn định trên máy tính xách tay có GPU lai (hai bộ điều hợp đồ họa).
- **macOS.** Phân vùng APFS mặc định không phân biệt chữ hoa chữ thường: các bài kiểm thử tạo ra những tệp có tên chỉ khác nhau ở chữ hoa chữ thường sẽ hoạt động khác đi trên đó.

## Nhiều hơn một máy tính

Tác tử mở rộng tốt trên nhiều máy tính nếu mỗi máy chạy một nhóm công việc nhỏ của riêng nó:

- **Mỗi máy tính một hàng đợi.** Một tệp văn bản chứa các công việc (`work N`, `review N`, `fixup N`) và số công việc tối đa được chạy đồng thời; một vòng lặp khởi động công việc tiếp theo khi có một chỗ trống. Một phiên điều phối nạp công việc vào các hàng đợi qua SSH.
- **Mỗi công việc một worktree và một `target/`.** Các thư mục build dùng chung sẽ làm hỏng lẫn nhau.
- **Tránh làm trùng việc.** Trước khi đưa một lượt review hoặc một bản sửa vào hàng đợi, hãy kiểm tra rằng không có máy tính nào khác đang chạy việc đó cho cùng PR và commit. Hai người review trong một worktree sẽ ghi đè lên nhau.
- **Giao việc phù hợp với từng máy tính.** Các PR lớn (gate có 1,000+ (hơn một nghìn) bước kiểm thử) nên chạy trên những máy nhanh nhất; các lượt review nhỏ chạy ở máy nào cũng được.
- **Phân bổ hạn mức gói thuê bao.** Đặt cho mỗi gói AI một ngân sách hằng tuần và trải đều ra cả tuần, để một ngày bận rộn không dùng cạn nó; giao việc rẻ (phân loại issue, rà soát hàng loạt issue, nghiên cứu) cho các mô hình rẻ hơn.

## Sử dụng subagent

- Để các **subagent** chạy gate, review và nghiên cứu trong khi phiên làm việc chính tiếp tục lập kế hoạch; kết quả của chúng được trả về dưới dạng bản tóm tắt ngắn.
- **Không bao giờ dùng chính agent đã viết thay đổi để review thay đổi của bạn** - một người review độc lập sẽ tìm ra những điều mà ngữ cảnh của tác giả che khuất.
- Dùng **mô hình mạnh hơn cho công việc thuộc mức an toàn** (đường chạy dao, bộ hậu xử lý, mô phỏng, hình học) và các mô hình rẻ hơn để kiểm tra giấy tờ và phân loại issue.
- Giữ bản giao việc cho subagent thật cụ thể: số issue hoặc PR, cần kiểm tra gì và không được đụng vào gì.

## Không phải lập trình viên? Những cách giúp đỡ không cần agent

### Các issue chính là danh sách việc tồn đọng

Mọi phần việc của CamCraft đều là một [GitHub issue](https://github.com/NeoTech/Camcraft/issues) đang mở: lỗi, tính năng, nghiên cứu, tài liệu. Không có lộ trình riêng nào khác. Điều đó có nghĩa là danh sách issue chính là nơi đón nhận sự giúp đỡ, kể cả khi bạn không viết mã:

- **Đọc và bình luận.** "Tôi cũng gặp lỗi này, trên <machine>, ở phiên bản X" hoặc một mô hình cho thấy vấn đề sẽ giúp issue dễ sửa hơn và được ưu tiên hơn.
- **Tạo issue chất lượng.** Dùng các mẫu có sẵn (lỗi, đường chạy dao, UI/UX, tính năng). Một báo cáo lỗi tốt gồm: bạn đã làm gì, điều gì đã xảy ra, bạn mong đợi điều gì, phiên bản CamCraft, máy và hệ điều khiển của bạn, và tệp dự án (`.cc`) hoặc mô hình nếu bạn có thể chia sẻ. Mỗi issue chỉ một vấn đề.
- **Kiểm tra bản sửa lỗi.** Khi một issue ghi "fixed in PR #N" (đã sửa trong PR), việc thử bản sửa trên máy của bạn và bình luận kết quả là sự giúp đỡ thiết thực.

### Đóng góp bằng thiết kế

Chi tiết thử nghiệm rất có giá trị: hình dạng thực tế sẽ phát hiện ra lỗi thực tế. Nếu bạn thiết kế chi tiết (trong SolidCraft hoặc bất kỳ phần mềm CAD nào):

- Chia sẻ các mô hình **của chính bạn**, hoặc mô hình có giấy phép cho phép chia sẻ, kèm theo issue mà chúng cho thấy có vấn đề (đính kèm một tệp STEP, hoặc dự án `.cc` có chứa mô hình đó).
- Loại tốt nhất là một chi tiết "lẽ ra phải dễ gia công nhưng CamCraft lại từ chối hoặc cắt sai". Hãy nói rõ bạn mong đợi điều gì xảy ra.
- Không tải lên dữ liệu CAD của nhà cung cấp hoặc mô hình tải về có giấy phép cấm chia sẻ; thay vào đó, hãy mô tả hình dạng.

## Tôi có máy CNC - làm thế nào để máy chạy được với CamCraft?

1. **Kiểm tra những gì đã có.** CamCraft cung cấp sẵn các tệp mô tả máy trong [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) và các bộ hậu xử lý (phương ngữ mã G) trong [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak và nhiều loại khác. Nếu đã có phương ngữ của hệ điều khiển bạn dùng, hãy chọn một tệp mô tả máy tương tự và đặt hành trình của máy bạn - bạn có thể bắt đầu ngay hôm nay.
2. **Nếu chưa có máy CNC của bạn**, hãy mở một issue (hoặc hỏi trên Discord) với tiêu đề `Machine: <make model>`, kèm theo:
   - hệ điều khiển và phiên bản của nó (ví dụ "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - hành trình theo X, Y và Z, và đơn vị inch hoặc mm;
   - dải tốc độ trục chính, bộ thay dao tự động hay thay dao thủ công, dung dịch trơn nguội, đầu dò;
   - các gốc tọa độ phôi bạn sử dụng (G54...);
   - một chương trình ngắn mà bạn biết chắc hệ điều khiển chấp nhận, do bạn tự viết tay hoặc lấy từ sổ tay của hệ điều khiển.
3. **Lần cắt đầu tiên là chạy dao trên không, không cắt vào phôi.** Chạy mọi chương trình mới ở phía trên chi tiết (hoặc trong trình mô phỏng của hệ điều khiển) trước khi bạn cắt kim loại hoặc gỗ, và báo lại hệ điều khiển đã làm gì - các cảnh báo (alarm), dòng lệnh mà nó dừng lại, bất cứ điều gì bất thường.

## Phát triển kiểu phòng sạch (clean room): những gì chúng tôi được và không được dùng

CamCraft là một dự án phòng sạch (clean-room): nó chỉ được xây dựng từ các tiêu chuẩn công khai, sổ tay hệ điều khiển và sổ tay máy, kiến thức gia công chung và các thử nghiệm của chính chúng tôi - không bao giờ từ mã hoặc dữ liệu xuất ra của một sản phẩm CAM khác. Nhờ đó dự án luôn được sử dụng và chia sẻ tự do. Trên thực tế:

- **Hoan nghênh:** mô hình và tệp dự án của chính bạn; chương trình bạn tự viết tay; sổ tay hệ điều khiển và sổ tay máy; tài liệu tham khảo mã G công khai (RS-274, ISO 6983); số liệu đo và ảnh chụp từ máy của chính bạn.
- **Xin đừng gửi:** mã G hoặc bộ hậu xử lý do một chương trình CAM khác tạo ra (ví dụ Fusion 360 hoặc HSMWorks), thư viện dao của chúng, ảnh chụp màn hình các hộp thoại của chúng hoặc văn bản sao chép từ phần trợ giúp của chúng. Ngay cả khi chỉ để làm ví dụ "nó nên trông như thế này", chúng tôi cũng không được đọc. Thay vào đó, hãy mô tả bằng lời của bạn hành vi mà bạn muốn.

## Agent của bạn giúp được nhiều việc hơn là viết mã

Hãy hỏi nó bằng ngôn ngữ thông thường mỗi khi có điều gì cản trở bạn:

- **Giải thích một bước.** "Bình luận review này yêu cầu tôi làm gì?", "Lỗi này nghĩa là gì?", "Hướng dẫn tôi từng bước qua issue này."
- **Ảnh chụp màn hình.** Nó có thể cắt ảnh chụp màn hình chỉ còn phần quan trọng, hoặc kết xuất một bảng của CamCraft ở chế độ không giao diện (headless) thông qua bộ công cụ kiểm thử UI - tiện cho các ảnh trước/sau mà một thay đổi UI cần có.
- **Viết lại thành văn bản.** Biến những gì bạn thấy thành một báo cáo lỗi, mô tả PR hoặc bình luận rõ ràng, có đủ các chi tiết mà người review cần tìm.
- **Đọc sổ tay giúp bạn.** Tìm phần quan trọng trong sổ tay hệ điều khiển của bạn, hoặc kiểm tra từng dòng một chương trình mã G ngắn.
- **Kiểm tra trước khi gửi.** "Phần mô tả PR của tôi đã có đủ mọi thứ mà người review muốn chưa?"

## Nếu có điều gì chưa rõ

1. Trước tiên hãy hỏi agent của bạn - nó đã đọc các quy tắc của dự án.
2. Hỏi trên [CamCraft Discord](https://discord.gg/bBWjkAgX5). Không có câu hỏi nào là quá nhỏ.
3. Nếu trang này hoặc tài liệu hướng dẫn chưa rõ, đó là một lỗi: hãy báo trên Discord hoặc mở một issue. Chúng tôi thà sửa tài liệu còn hơn mất đi một người giúp đỡ.

## Tất cả chúng tôi đều là tình nguyện viên

Mọi người ở đây đều đóng góp bằng thời gian riêng của mình, và mỗi chút đều có ích: một bình luận, một lần thử trên máy của bạn, một lỗi chính tả được sửa, một mô hình cho thấy lỗi, một PR. Hãy kiên nhẫn - một lượt review có thể mất vài giờ hoặc một ngày. Hãy tử tế - tin vào thiện ý của người khác, cảm ơn mọi người, và chỉ góp ý về công việc, không nhắm vào con người. Người giúp đỡ mới luôn được chào đón.

## Câu hỏi thường gặp

**Tôi không biết Rust. Tôi vẫn giúp được chứ?** Được. Agent viết mã Rust; bạn điều hướng nó, đọc những gì nó nói đã làm, và kiểm tra xem kết quả có làm đúng điều issue yêu cầu không. Rất nhiều việc giúp đỡ hoàn toàn không cần viết mã: thử một bản build trên máy và hệ điều khiển thật của bạn, gửi một mô hình và đoạn mã G bị sai, đối chiếu một bộ hậu xử lý với sổ tay hệ điều khiển của bạn, dùng thử một bản phát hành và cho biết điều gì làm bạn bối rối, hoặc cải thiện tài liệu hướng dẫn.

**AGENTS.md dài quá. Tôi có phải đọc nó không?** Không - agent của bạn sẽ đọc. Hãy bắt đầu với mục "Giờ đầu tiên của bạn" ở trên. Khi một lượt review yêu cầu điều gì, bình luận sẽ nói rõ cần làm gì và tại sao.

**Tôi lo mình sẽ làm hỏng thứ gì đó.** Bạn không thể làm hỏng `main`: mọi thay đổi đều đi qua một PR, một lượt review và các bài kiểm thử, và không có gì đến được máy gia công nếu chưa qua các bước đó. Một PR nháp không đi đến đâu cũng chẳng tốn gì; hãy đóng nó và thử một issue khác.

**Agent của tôi đã đi sai hướng.** Hãy dừng nó lại, xem nó đã thay đổi những gì (`git diff`), rồi hướng nó quay lại hoặc làm lại từ đầu trên một nhánh mới. Giữ cho issue nhỏ gọn: một lỗi, một PR.

**Tốn bao nhiêu tiền và bao nhiêu thời gian?** Một bản sửa nhỏ thường chỉ cần một phiên làm việc với agent và một hoặc hai giờ bạn để mắt đến, trải ra trong một ngày (việc review diễn ra trong khi bạn làm việc khác). Lúc đầu hãy chọn các issue `effort:low` hoặc `effort:medium`; chúng dùng ít hạn mức gói AI của bạn nhất.

**Máy tính của tôi yếu hoặc chậm.** Mỗi lần chỉ làm một issue trong một worktree, cài sccache, và xóa các worktree sau khi PR của chúng được merge. Thử nghiệm và báo lỗi cũng giúp ích nhiều như viết mã.

**Tôi có máy CNC nhưng không có môi trường phát triển.** Chủ máy CNC là một trong những người giúp đỡ hữu ích nhất: hệ điều khiển thật phát hiện được những điều mà kiểm thử không thể. Xem mục "Tôi có máy CNC" ở trên, và cho biết bạn có máy gì trên Discord; chúng tôi sẽ gửi các chương trình nhỏ để kiểm tra (luôn chạy dao trên không hoặc chạy thử không tải (dry-run) trước).

**Tôi bị choáng ngợp. Nên bắt đầu từ đâu?** Hãy chào hỏi trên Discord và cho chúng tôi biết bạn có gì và bạn thích làm gì. Sẽ có người chỉ cho bạn một việc nhỏ. Mọi người đóng góp ở đây đều đã bắt đầu từ một issue nhỏ.

## Trao đổi ở đâu

- [CamCraft Discord](https://discord.gg/bBWjkAgX5) - hỏi đáp, máy thử nghiệm, phối hợp công việc.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft và SolidCraft, cặp đôi CAM và CAD mã nguồn mở, kèm liên kết đến trang web, GitHub và bảng trạng thái của từng dự án.

Cảm ơn tài liệu hướng dẫn cho người đóng góp của SolidCraft; chúng tôi đã điều chỉnh và áp dụng tại đây các ý tưởng "xem trước những gì đang mở", "chạy được trong vài phút" và "PR đầu tiên của một chuỗi" từ tài liệu đó (Apache-2.0).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

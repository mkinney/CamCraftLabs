+++
title = "Dùng AI với CamCraft"
description = "Thiết lập AI Chat hoặc một MCP agent bên ngoài, tạo một công việc CAM, hoàn tác chỉnh sửa và xác nhận xuất mã G."
weight = 3
aliases = ["guide/ai/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Dùng **AI Chat** để dùng một mô hình AI ngay trong ứng dụng, hoặc kết nối một MCP agent bên ngoài với cửa sổ đang mở. Cả hai cách đều dùng các lệnh trên tài liệu và các phép kiểm tra an toàn. Câu trả lời của AI chỉ là một đề xuất. Hãy kiểm tra các thẻ công cụ, hình học và đường chạy dao của nó trước khi chấp nhận một chương trình.

## Thiết lập bảng điều khiển trong ứng dụng

Dùng ứng dụng desktop gốc. Mở **View > Panels > AI Chat**. Chọn **Provider**, chọn một mô hình từ **Choose model** hoặc gõ tên mô hình vào **Model**, rồi gõ vào **Prompt**. Chọn **Send** để bắt đầu một lượt. **Cancel** dừng các thao tác tiếp theo; sau đó hãy kiểm tra các thẻ công cụ đã hoàn tất.

### Nhà cung cấp đám mây

API key là một chuỗi bí mật cho phép CamCraft dùng tài khoản của bạn tại nhà cung cấp. Hãy giữ bí mật như mật khẩu. Không đưa nó vào lời nhắc trò chuyện hay tệp dự án. Việc dùng dịch vụ đám mây có thể tốn tiền, tính riêng với gói thuê bao trò chuyện.

Chọn một **Provider** đám mây, rồi chọn **Set API key...**. Dán khóa vào ô mật khẩu và chọn **Save key** (hoặc **Cancel key entry** để đóng mà không lưu). CamCraft lưu khóa trong keychain của hệ điều hành. Ô này được xóa trống sau khi lưu, hủy hoặc đổi nhà cung cấp. CamCraft không bao giờ hiển thị khóa đã lưu. Để thay khóa, dùng lại **Set API key...**.

Trạng thái xuất hiện khi bạn chọn một nhà cung cấp. **Ready (key from keychain)** hoặc **Ready (key from environment; overrides the keychain)** nghĩa là CamCraft đã tìm thấy một khóa. Trạng thái này không chứng minh rằng khóa hoạt động hay tài khoản còn tín dụng. **No key - Set API key...** nghĩa là bạn phải thêm khóa. **Test** bị vô hiệu cho đến khi CamCraft tìm thấy khóa. Chọn **Test** để kiểm tra quyền truy cập bằng một yêu cầu nhỏ gửi đến mô hình đã chọn. CamCraft loại bỏ khoảng trắng ở đầu và cuối nội dung trong **Model**. Nếu **Model** để trống, mô hình mặc định của nhà cung cấp được dùng và ID đó được hiển thị làm chữ gợi ý trong ô. Kết quả nêu tên mô hình đã được thử. Nếu bạn sửa **Model** sau khi thử, trạng thái sẽ là `Model changed. Click Test to test this model.`. Mở **API key help** trong bảng điều khiển để xem các liên kết về khóa, thanh toán và giới hạn chi tiêu của nhà cung cấp. Khi thử thất bại, màn hình hiển thị nguyên nhân (ví dụ khóa bị từ chối, mô hình không xác định, thanh toán, giới hạn tốc độ hoặc mạng), mô hình và máy chủ, việc nên thử, và nội dung lỗi từ nhà cung cấp. Khóa không bao giờ được hiển thị. Nhật ký ứng dụng nhận cùng nội dung đó, nên bạn có thể thêm vào báo cáo lỗi. Nhà cung cấp có thể tính phí cho yêu cầu này. Bỏ chọn **Offline only** trong **Settings > AI** trước khi thử dịch vụ đám mây. **Remove** chỉ xóa mục trong keychain. Nó không thu hồi khóa ở phía nhà cung cấp và không xóa biến môi trường.

#### Lấy khóa Anthropic

1. Đăng nhập vào [Anthropic console](https://platform.claude.com/settings/keys), rồi mở **Settings > API keys**.
2. Chọn **Create key**. Đặt tên cho khóa, ví dụ **CamCraft on my Mac**. Việc này giúp sau này bạn thu hồi riêng khóa này. Nếu console hỏi **Where does your code run?**, hãy chọn **Somewhere else - Use an API key**. Các lựa chọn khác không cấp khóa.
3. Sao chép khóa ngay. Khóa bắt đầu bằng `sk-ant-`, và console chỉ hiển thị khóa một lần.
4. Dán khóa vào **Set API key...** trong CamCraft và lưu lại.
5. Giữ bí mật khóa. Để thu hồi, hãy xóa khóa trên chính trang API keys đó.
6. Kiểm tra [thanh toán](https://platform.claude.com/settings/billing) và [giới hạn chi tiêu](https://platform.claude.com/settings/spend-limits) trước khi dùng. Các yêu cầu đám mây tiêu tốn tín dụng.

Xem [hướng dẫn về API key](https://platform.claude.com/docs/en/get-api-key) của Anthropic.

#### Lấy khóa OpenAI

1. Đăng nhập vào [trang API keys của OpenAI](https://platform.openai.com/api-keys).
2. Tạo một khóa bí mật. Đặt tên cho khóa, ví dụ **CamCraft on my Mac**.
3. Sao chép khóa ngay. Lưu chuỗi bí mật khi trang hiển thị nó.
4. Dán khóa vào **Set API key...** trong CamCraft và lưu lại.
5. Giữ bí mật khóa. Để thu hồi, hãy xóa khóa trên chính trang API keys đó.
6. Kiểm tra [thanh toán API](https://platform.openai.com/settings/organization/billing/overview) và [giới hạn](https://platform.openai.com/settings/organization/limits) trước khi dùng. Gói thuê bao ChatGPT không cung cấp tín dụng API.

#### Lấy khóa Gemini

Gói thuê bao ứng dụng Gemini không kèm API key. Hãy tạo khóa trong Google AI Studio bằng tài khoản Google của bạn.

1. Đăng nhập vào [Google AI Studio](https://aistudio.google.com/api-keys).
2. Tạo một API key cho dự án Google Cloud của bạn. Đặt cho khóa một tên giúp nhận ra máy tính này.
3. Sao chép khóa và giữ bí mật.
4. Dán khóa vào **Set API key...** trong CamCraft và lưu lại.
5. Để thu hồi khóa, hãy xóa khóa trên chính trang API keys đó.
6. Đọc [thông tin thanh toán Gemini API](https://ai.google.dev/gemini-api/docs/billing). Kiểm tra thanh toán và hạn mức của dự án trước khi dùng.

#### Khóa trong biến môi trường và lựa chọn mô hình

| Lựa chọn nhà cung cấp | Thông tin xác thực | Mô hình mặc định | Cách thiết lập |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Chọn mục đặt sẵn này để dùng mặc định, hoặc chọn hay gõ một ID mô hình Claude khác vào **Model**. |
| OpenAI (ChatGPT models) | OPENAI_API_KEY | `gpt-6.2-sol` | Dùng Responses API. Không thể dùng mô hình chỉ hỗ trợ Chat Completions. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Chọn mục đặt sẵn này để dùng mặc định, hoặc chọn hay gõ một ID mô hình Google Gemini khác. |

Bỏ chọn **Offline only** trong **Settings > AI** để dùng nhà cung cấp đám mây. Gửi một yêu cầu chỉ đọc: “Đọc công việc hiện tại và cho tôi biết gá đặt nào đang hoạt động. Không thay đổi gì cả.” Kiểm tra rằng gá đặt được trả về khớp với Browser.

Ứng dụng đọc biến môi trường không rỗng trước, rồi mới đến keychain của hệ điều hành. Khóa trong biến môi trường được ưu tiên hơn khóa đã lưu, kể cả khóa thay thế mà bạn lưu. Để dùng khóa đã lưu, hãy xóa biến đó khỏi môi trường khởi chạy của ứng dụng. Khởi động lại ứng dụng sau khi thay đổi môi trường khởi chạy. Ứng dụng được mở từ Dock thường không nhận các biến từ shell của bạn.

Dịch vụ keychain là **camcraft-ai**. Các tài khoản là **anthropic**, **openai** và **gemini**. Kho lưu trữ gốc của hệ thống là macOS Keychain, Windows Credential Manager hoặc freedesktop Secret Service trên Linux. CamCraft báo lỗi truy cập keychain và nêu rõ tên của lỗi đó. Khóa không được lưu trong dự án CAM hay tệp tùy chọn.

#### Hộp thoại xin quyền truy cập keychain của hệ điều hành

Ở lần **Send** đầu tiên sau khi bạn lưu khóa, macOS có thể thông báo rằng CamCraft muốn dùng thông tin mật được lưu trong **camcraft-ai**. macOS có thể hỏi mật khẩu keychain **login**. Đây thường là mật khẩu đăng nhập máy Mac của bạn. Nhập mật khẩu vào hộp thoại của macOS, tuyệt đối không nhập vào ô khóa của CamCraft. Chọn **Always Allow** để cho phép các lần đọc sau. **Allow** chỉ cho phép đọc một lần, nên macOS có thể hỏi lại ở lần **Send** tiếp theo. Việc kiểm tra trạng thái sẵn sàng hoặc **Test** cũng có thể làm xuất hiện hộp thoại này.

CamCraft không được ký mã (code-signing). Sau khi cập nhật, macOS có thể hỏi lại vì ứng dụng đã thay đổi. Đây là điều bình thường.

Windows lưu khóa trong **Credential Manager**. Windows có thể yêu cầu cấp quyền hoặc xác thực tài khoản, hoặc có thể cho phép truy cập mà không hỏi. Linux dùng **Secret Service**, chẳng hạn keyring của môi trường desktop. Môi trường desktop có thể yêu cầu bạn mở khóa keyring hoặc chấp thuận quyền truy cập. Nếu không có Secret Service nào, CamCraft báo rằng không có kho lưu trữ khả dụng.

### Ollama và chế độ chỉ ngoại tuyến

Cài đặt Ollama từ [trang tải về](https://ollama.com/download), rồi khởi động nó. Làm theo [hướng dẫn bắt đầu nhanh](https://docs.ollama.com/quickstart) để cài một mô hình. Ví dụ, chạy `ollama pull ornith-1.5:35b` trong Terminal. Chọn một mô hình vừa với bộ nhớ máy tính của bạn.

Ollama chạy tại http://localhost:11434. Bảng này dùng endpoint tương thích OpenAI của Ollama tại http://localhost:11434/v1. CamCraft không tự khởi động Ollama. Trước tiên, hãy khởi động ứng dụng Ollama hoặc chạy `ollama serve`. Nếu ứng dụng Ollama đang nằm trên thanh menu thì máy chủ đã chạy sẵn. Nếu ứng dụng không chạy, hãy khởi động máy chủ bằng `ollama serve`. Kiểm tra máy chủ bằng `curl http://localhost:11434/api/version` hoặc `ollama list`. Trên Linux, `systemctl status ollama` kiểm tra dịch vụ đã cài đặt. Dòng trạng thái cho biết máy chủ không khả dụng hoặc mô hình chưa được cài đặt trước khi bạn gửi prompt. Khi máy chủ không khả dụng, CamCraft kiểm tra lại máy chủ sau mỗi 5 giây. **Test** hiển thị **Testing...**, sau đó là kết quả đạt hoặc không đạt. Hãy khởi động Ollama nếu máy chủ không khả dụng. Nếu thiếu mô hình, hãy cài đặt đúng mô hình có tên ghi trong **Model**, rồi chọn **Test** lần nữa.

1. Chọn **Offline local (Ollama)** (hoặc **Local Prompt-JSON** hay **Local Q&A (Read-Only)**).
2. Để trống **Model** (`Automatic: installed tool-capable model`), hoặc chọn một mô hình đã cài đặt từ **Choose model**, hoặc gõ đúng tên của mô hình vào **Model**. Chọn **Get Ollama models** để duyệt thư viện Ollama, hoặc mở **Ollama setup** để xem các liên kết tải xuống và cài đặt.
3. Đánh dấu **Offline only** trong **Settings > AI**. AI Chat có liên kết đến mục này.
4. Gửi yêu cầu chỉ đọc ở trên.

Khi **Model** để trống ở một cấu hình sẵn cục bộ, **Send** gọi `GET /api/tags` và kiểm tra từng mô hình đã cài đặt theo thứ tự của máy chủ bằng `POST /api/show`. CamCraft chọn mô hình đã cài đặt đầu tiên có hỗ trợ công cụ, đồng thời giữ nguyên chế độ xác nhận của cấu hình sẵn đã chọn. Tên được ghi rõ trong **Model** được giữ nguyên như đã nhập và không bao giờ bị tự động thay thế. Nếu việc thăm dò khả năng của một mô hình thất bại, CamCraft kiểm tra các mô hình đã cài đặt còn lại. Quá trình dò tìm dừng ở mức 5 s cho mỗi yêu cầu và 20 s cho tổng cộng. Khi đã kiểm tra tất cả mô hình đã cài đặt mà không tìm thấy mô hình nào hỗ trợ công cụ, CamCraft cho biết lý do và đề xuất `ollama pull ornith-1.5:35b`. Nếu hết tổng thời gian cho phép, CamCraft yêu cầu bạn nhập tên mô hình vào **Model**. Nếu yêu cầu lấy danh sách mô hình thất bại, CamCraft yêu cầu bạn khởi động Ollama rồi gửi lại. Nếu một yêu cầu chat thất bại sau khi chọn tự động, thông báo lỗi sẽ nêu `automatic model` đã được chọn.

Đặt các biến môi trường sau trước khi chạy `ollama serve`:

| Biến | Tác dụng |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Đổi cổng. Client sẽ cần `http://127.0.0.1:11500/v1`. Bảng này chưa có trường nhập endpoint; hãy giữ địa chỉ mặc định cho CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Mở máy chủ cho các máy tính khác truy cập. Bất kỳ ai trên mạng đó đều có thể sử dụng máy chủ. Bảng cục bộ của CamCraft chỉ kết nối đến loopback; nó chưa thể kết nối đến máy chủ GPU từ xa. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Cho danh sách công cụ thêm không gian ngữ cảnh. Dùng biến này nếu máy tính có đủ bộ nhớ. Ngữ cảnh nhỏ có thể làm các công cụ bị cắt bớt. |
| `OLLAMA_KEEP_ALIVE=30m` | Giữ mô hình được nạp giữa các tin nhắn. Nhờ đó không phải nạp lại mỗi lần Send. |

Với **Offline local (Ollama)**, mỗi lần **Send**, CamCraft hỏi Ollama xem mô hình được nêu tên có thể làm gì. Mô hình hỗ trợ công cụ sẽ thay đổi dự án. Mô hình không hỗ trợ công cụ sẽ đề xuất thay đổi, và bạn xác nhận từng thay đổi. Mô hình không thể chat sẽ bị từ chối, kèm thông báo nêu tên mô hình đó. **Local Prompt-JSON** luôn hỏi trước mỗi lần chỉnh sửa tài liệu. **Local Q&A (Read-Only)** không chạy công cụ nào và hiển thị một biểu ngữ. Hai cấu hình này giữ nguyên chế độ của chúng với mọi mô hình Ollama.

Bộ công cụ cục bộ có cả `rename_operation`, `edit_tool` và `set_work_material`. Vì vậy, mô hình cục bộ có thể đổi tên một nguyên công, chỉnh sửa một dao và đặt vật liệu phôi. Các công cụ này vẫn giữ các bước kiểm tra, xác nhận và hoàn tác như thường lệ.

**Offline only** nằm trong **Settings > AI** và được lưu trong tùy chọn của ứng dụng. Nó chặn các cấu hình sẵn đám mây trước khi yêu cầu rời khỏi ứng dụng. HTTP client cũng giới hạn kết nối chỉ đến các endpoint loopback. Nó không cấu hình tác tử bên ngoài: hãy đặt riêng mô hình và chính sách mạng của tác tử đó.

### Các runtime cục bộ khác: giới hạn hiện tại

Thư viện nhà cung cấp định nghĩa các endpoint sau:

| Runtime | Endpoint | Giới hạn thiết lập trong bảng của bản phát hành |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | Địa chỉ cơ sở của runtime là http://127.0.0.1:8888. Không có cấu hình sẵn nào để chọn trong bảng. |
| LM Studio | http://localhost:1234/v1 | Không có cấu hình sẵn nào để chọn trong bảng. |
| llama-server | http://127.0.0.1:8080/v1 | Cấu hình sẵn gọi công cụ của thư viện yêu cầu runtime được khởi động với **--jinja**. Không có cấu hình sẵn nào để chọn trong bảng. |

Bảng này không có trường nhập endpoint. Cả ba lựa chọn cục bộ trong bảng đều kết nối đến Ollama. Việc khởi động Unsloth Studio, LM Studio hoặc llama-server không làm cho bảng kết nối đến chúng. Trong phiên bản này, không có cách thiết lập nào trong bảng được hỗ trợ cho các runtime này. Hãy dùng một tác tử MCP bên ngoài tương thích nếu nó hỗ trợ runtime của bạn. Cấu hình kết nối đó trong tác tử bên ngoài. Cờ **--jinja** là của llama-server, không phải của CamCraft.

### Một lượt chat Native gửi những gì

Ở chế độ Native, mỗi lượt gửi danh sách công cụ và một system prompt ngắn gồm ba phần: các quy tắc MCP dùng chung (văn bản mà `camcraft-cli mcp prompt` in ra), các quy tắc của cuộc chat, và một dòng về tài liệu đang mở. Các quy tắc chat quy định rằng `params` là một đối tượng phẳng duy nhất, không bao giờ được bọc trong tên loại; rằng `source` là `"stock"` hoặc tên của một mô hình hay biên dạng trong tài liệu; rằng phải dùng `edit_operation` thay vì xóa rồi thêm; và phải hỏi bạn trước khi xóa. Dòng về tài liệu nêu đơn vị, các mô hình, biên dạng, dao và nguyên công (các nguyên công kèm theo loại của chúng), mỗi danh sách tối đa hai mươi tên, sau đó là "and N more (see get_job)". Prompt bị giới hạn ở 4,000 (bốn nghìn) ký tự vì nó được gửi kèm theo mọi yêu cầu. Nhờ có các tên này, mô hình ít phải đoán tên và dạng tham số hơn. Các chế độ Prompt-JSON và Read-Only không thay đổi.

Trên **Offline local (Ollama)**, chế độ của một lượt tùy theo mô hình. Trước khi tạo payload công cụ, và khi cấu hình sẵn không cố định chế độ, worker hỏi Ollama về mô hình một lần cho mỗi lượt: mô hình hỗ trợ công cụ được dùng Native, còn mô hình chat không hỗ trợ công cụ được dùng Prompt-JSON. Lỗi khi thăm dò sẽ dừng lượt đó, và mô hình không thể chat sẽ bị từ chối, kèm thông báo nêu tên mô hình đó. **Local Prompt-JSON** và **Local Q&A (Read-Only)** giữ chế độ riêng của chúng, và việc thăm dò không bao giờ chọn chế độ chỉ đọc. Danh sách nhà cung cấp có một dòng OpenAI, **OpenAI (ChatGPT models)**.

### Máy chủ MCP bên ngoài trong tùy chọn

Tệp tùy chọn có thể liệt kê các máy chủ MCP bên ngoài trong `externalMcpServers`. Mỗi mục có một `id` (không gian tên của các công cụ thuộc máy chủ đó, khi đó các công cụ có dạng `<id>__<tool>`), một `command` được khởi chạy trực tiếp mà không qua shell, `args` của lệnh, và `enabled`, mặc định là tắt; CamCraft chỉ khởi chạy mục có `enabled: true`. CamCraft có một client stdio cho các máy chủ này, nhưng chưa có trang cài đặt cho chúng và bảng chat chưa sử dụng chúng. Tiến trình con nhận một môi trường đã được xóa sạch: chỉ một danh sách ngắn các tên biến được truyền qua (PATH, HOME, USER, LANG, thư mục tạm và màn hình hiển thị, cùng các biến tương đương trên Windows), cộng với các tên mà mục đó liệt kê trong `passEnv`. `passEnv` chỉ chứa tên biến, không bao giờ chứa giá trị. Dòng lệnh có vẻ mang thông tin bí mật sẽ bị từ chối. Một mục cũng có thể chứa `trustedHash`, `allowCloudData` và `allowReadOnlyAuto`; CamCraft lưu chúng nhưng chưa thực hiện gì theo chúng. Mục bị CamCraft từ chối sẽ không được đưa vào danh sách mà CamCraft sử dụng, kèm một ghi chú khi tùy chọn được nạp. Tệp vẫn giữ nguyên văn bản của mục đó, không thay đổi, cho đến khi bạn tự chỉnh sửa danh sách.

## Kết nối một tác tử bên ngoài

Làm theo [Thiết lập MCP client](@/guide/automate/mcp.md#setting-up-an-mcp-client) để biết đường dẫn của các tệp thực thi đã cài đặt và các ví dụ đầy đủ ở chế độ headless hoặc attached cho Claude Code, Claude Desktop, Codex CLI và Cursor. Trang đó cũng giải thích về tệp cấu hình, cách đặt dấu ngoặc kép, việc khởi động lại và các lỗi kết nối. Các client khác, chẳng hạn Gemini CLI hoặc Antigravity CLI, cần có hỗ trợ MCP qua stdio cục bộ; hãy dùng hướng dẫn cấu hình hiện hành của chúng với cùng cầu nối này.

Chọn chế độ **attached** cho công việc mà bạn có thể theo dõi. Cấu hình này khởi chạy `camcraft-ui --mcp-port 7777`, sau đó client khởi chạy `camcraft-cli mcp --connect 127.0.0.1:7777` với các đường dẫn đã cài đặt. Tác tử dùng chung tài liệu đang mở và lịch sử hoàn tác của tài liệu. Chế độ headless giữ một tài liệu riêng, không phải tài liệu trong cửa sổ. Xác nhận kết nối bằng [lần kiểm tra đầu tiên](#first-check) trước khi chỉnh sửa. Ứng dụng chỉ lắng nghe trên loopback và mỗi lúc chỉ phục vụ một client. Ngắt kết nối client thứ nhất trước khi gắn một client khác. Client không hoạt động sẽ bị ngắt kết nối sau năm phút không có yêu cầu hoàn chỉnh nào.

### Viết script ở chế độ headless

Để có một tài liệu độc lập mà không có cửa sổ ứng dụng, hãy đăng ký cùng máy chủ đó chỉ với đối số **mcp**, hoặc khởi chạy:

```text
camcraft-cli mcp
```

Máy chủ đọc từ đầu vào chuẩn, mỗi dòng một thông điệp JSON-RPC. Nó ghi các phản hồi giao thức ra đầu ra chuẩn. Script phải giữ cho tiến trình tiếp tục chạy trong suốt công việc, gửi các yêu cầu theo thứ tự, và kiểm tra từng phản hồi trước khi gửi một yêu cầu phụ thuộc vào phản hồi đó.

Khởi tạo phiên, gửi thông báo initialized, rồi yêu cầu schema hiện hành:

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Các ví dụ dưới đây là từng yêu cầu `tools/call` riêng lẻ. Thông thường, tác tử bên ngoài tạo các yêu cầu này cho bạn. Script headless có thể gửi chúng trực tiếp. Chế độ headless không có lời nhắc xác nhận trên bảng, vì vậy người vận hành script phải kiểm soát đường dẫn tệp và việc xuất chương trình (post). Hãy lưu dự án trước khi tiến trình kết thúc nếu bạn cần giữ lại tài liệu của nó.

## Bốn bài toán CAM giải mẫu

Trong ví dụ này, hãy dùng một chi tiết giá đỡ dạng STEP có đáy hốc phẳng. Kiểm tra đơn vị, việc căn chỉnh và kích thước của nó trước khi bắt đầu. Phôi trong ví dụ là 100 × 60 × 25 mm, đặt giữa theo XY, từ Z=0 đến Z=25. Phôi phải bao trọn chi tiết thực tế của bạn. Điều chỉnh các kích thước này và WCS theo phôi và đồ gá của bạn. Dùng một tài liệu mới cho bài tập này.

Mỗi khối JSON dưới đây là một yêu cầu riêng. Hãy thay đường dẫn mô hình, tên trong danh mục và ID tính năng bằng các giá trị thật từ phiên làm việc của bạn. Các yêu cầu này cho thấy các đối số của công cụ; chúng không khẳng định rằng một giá đỡ (bracket), dao cắt hay máy cụ thể nào là an toàn.

## 1. Nhập một mô hình và tạo một gá đặt và phôi

Lời nhắc trong bảng: “Nhập bracket.step với tên bracket. Tạo một gá đặt tên là Top. Đặt phôi hình hộp 100 x 60 x 25 mm. Đặt gốc tọa độ phôi tại tâm mặt trên của phôi. Cho tôi xem kết quả và dừng lại trước khi bạn thêm nguyên công.”

Lệnh nhập sẽ xin quyền truy cập tệp. Hãy kiểm tra đường dẫn của nó và chọn **Allow**, hoặc **Deny** nếu đường dẫn sai.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Kiểm tra gá đặt đang hoạt động, vị trí đặt mô hình, phôi và WCS trong cửa sổ. Một gá đặt được khai báo sẽ trở thành gá đặt đang hoạt động. Các lệnh về phôi và WCS tác động lên gá đặt đó. Nếu vị trí mô hình khác thì cần đặt phôi hoặc căn chỉnh khác đi; chỉ riêng kích thước của hộp thì không căn chỉnh được chi tiết.

## 2. Phay hốc trên một bề mặt đã chọn, tạo đường chạy dao và đọc cảnh báo

Chọn đáy phẳng của hốc trong khung nhìn. Đánh dấu **Attach selection** trước khi gửi: “Thêm một nguyên công 2D Pocket tên là Pocket floor trên bề mặt này. Dùng một dao phay ngón phù hợp trong danh mục. Tạo đường chạy dao cho nó, kiểm tra (verify) nguyên công đó, và báo cáo mọi cảnh báo. Không xuất mã G (post).”

Đọc lựa chọn thực tế và kiểm tra các dao cùng tham số hiện có:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Dùng một tên có thật trong danh mục cho dao cắt vừa với hốc. Nguyên công hiển thị là **2D Pocket** dùng loại **Pocket**. Hãy xác nhận các tham số hiện tại của nó trong danh sách nguyên công được trả về.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Sao chép **model** và **id** của bề mặt đã chọn từ **geometry_picks**. Hoặc dùng dòng bề mặt tương ứng lấy từ `list_features`. Thay ID bên dưới; tuyệt đối không đoán ID. Không sao chép **name** hiển thị vào trường ID. Chế độ không giao diện (headless) không có lựa chọn trong khung nhìn, vì vậy hãy dùng danh sách tính năng và kiểm tra hình học dự định chọn trước khi tạo đường chạy dao.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Đọc từng mục trong **findings**: **op**, **move**, **kind**, **message** và **blocks_post**. Các phát hiện ở cấp chương trình có thể không gắn với nguyên công hay chuyển động nào. Một lệnh gọi công cụ hoàn tất thành công không chứng minh được chương trình là an toàn. Hãy xử lý các phát hiện gây chặn và kiểm tra đường chạy dao đã tạo trên chi tiết. Xem [Đọc một thông báo từ chối](@/guide/reference/refusals.md).

## 3. Thay đổi một tham số và hoàn tác lượt đó

Trước tiên hãy đọc `get_job` và lược đồ tham số của loại nguyên công đó. Ghi lại tốc độ tiến dao hiện tại. Trong một lượt riêng trên bảng, hãy yêu cầu: “Đổi tốc độ tiến dao của Pocket floor thành 300 mm/min. Không sửa gì khác. Cho tôi biết giá trị trước đó và giá trị mới.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Kiểm tra giá trị mới và trạng thái lỗi thời (stale). Chọn **Undo Turn** trên lượt đã hoàn tất đó để khôi phục cùng lúc các thay đổi của nó. Nút này chỉ dùng được khi các chỉnh sửa của lượt đó vẫn là những mục mới nhất trong lịch sử. Một chỉnh sửa thủ công về sau sẽ vô hiệu hóa nút này; đừng mong nó ghi đè lên công việc làm sau đó. Đọc lại công việc để xác nhận tốc độ tiến dao ban đầu.

Đối với tác tử (agent) bên ngoài, `undo` hoàn tác lệnh cuối cùng, không phải một lượt trò chuyện được chỉ định theo tên. Trong ví dụ chỉ có một chỉnh sửa này, một lệnh gọi là khôi phục được tốc độ tiến dao:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

Không gửi thêm lệnh gọi đó sau khi đã dùng **Undo Turn**. Nó sẽ hoàn tác một lệnh trước đó. Sau khi thay đổi tham số hoặc hoàn tác, hãy tạo lại đường chạy dao và kiểm tra lại mỗi khi nguyên công ở trạng thái lỗi thời.

## 4. Kiểm tra một chương trình và xuất mã G với xác nhận trên bảng

Trước tiên hãy chọn đúng máy và đúng bộ hậu xử lý (post) cho bộ điều khiển thực tế. Dùng các trang gá đặt và máy để kiểm tra hành trình, dao, đầu kẹp dao, đồ gá, gốc tọa độ phôi và giới hạn. Các thay đổi về máy cũng cần được phê duyệt. Không dùng một bộ hậu xử lý chỉ vì tiện để loại bỏ một thông báo từ chối.

Lời nhắc trong bảng: “Tạo lại đường chạy dao cho công việc và kiểm tra toàn bộ chương trình. Giải thích từng phát hiện. Nếu đạt, hãy đề xuất ghi bracket.nc bằng bộ hậu xử lý tôi đã chọn. Chờ tôi xác nhận.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Kiểm tra kết quả **ok** của toàn chương trình, các vấn đề **gate** và **findings**. Trước tiên hãy xử lý mọi phát hiện gây chặn. Ví dụ tiếp theo chỉ dùng Fanuc khi nó khớp với máy và bộ điều khiển đã chọn; nếu không, hãy thay bằng đúng tên bộ hậu xử lý tích hợp sẵn hoặc đường dẫn .cps của bạn.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Bảng hiển thị **Confirmation required**, công cụ và các đối số của nó. Hãy kiểm tra đích ghi và bộ hậu xử lý. **Allow** cho phép yêu cầu này; **Deny** từ chối nó. Trong ứng dụng đang chạy, việc xuất mã G luôn cần được phê duyệt. Phê duyệt không bỏ qua được cổng kiểm tra khi xuất mã (post gate). Một nguyên công lỗi thời, lẹm dao, va chạm hoặc vượt giới hạn máy vẫn khiến việc xuất bị từ chối.

Kiểm tra các đường dẫn tệp được trả về. Kiểm tra chương trình NC trong trình xem mã G và chạy thử để xác nhận nó trên máy theo quy trình thông thường của xưởng trước khi cắt. Xem [Xuất mã G](@/guide/check-and-post/posting.md).

## Quyền riêng tư và xử lý sự cố

Các yêu cầu đám mây gửi lời nhắc, mô tả công cụ, cùng nội dung cuộc trò chuyện và kết quả công cụ đến nhà cung cấp đã chọn. Mô hình AI có thể đọc chi tiết của tài liệu thông qua các công cụ của nó. Chỉ dùng nhà cung cấp đám mây cho dữ liệu mà bạn được phép gửi đến đó. **Attach selection** là tùy chọn phải tự bật. **Attach screenshot** bị vô hiệu hóa vì không chụp được khung nhìn. Chế độ chỉ ngoại tuyến (offline-only) kiểm soát việc truyền dữ liệu bên trong ứng dụng, không kiểm soát các chương trình khác hay hoạt động mạng của chúng.

| Triệu chứng | Những điều cần kiểm tra |
|---|---|
| Mô hình AI không gọi được công cụ | Với mô hình Ollama không hỗ trợ công cụ, CamCraft dùng các thay đổi đề xuất, và bạn xác nhận từng thay đổi. Hãy chọn mô hình có hỗ trợ công cụ để chạy trực tiếp các thay đổi đó. |
| Cửa sổ ngữ cảnh nhỏ làm mất các chi tiết trước đó | Làm việc theo các lượt ngắn, mỗi lượt một việc. Yêu cầu lại công việc hiện tại và kiểm tra các phản hồi của công cụ. Không coi một câu trả lời chưa đầy đủ là một chỉnh sửa đã hoàn tất. |
| Lỗi kết nối bị từ chối hoặc “could not be reached” (không thể kết nối tới) | Trước tiên hãy khởi động môi trường chạy cục bộ hoặc trình lắng nghe của ứng dụng. Kiểm tra chính xác máy chủ và cổng. Các thiết lập sẵn cục bộ trên bảng cần Ollama ở cổng 11434. Cầu nối MCP dùng cổng riêng của ứng dụng, là 7777 trong hướng dẫn này. |
| HTTP 401 hoặc 403, hoặc khóa bị từ chối | Kiểm tra biến môi trường hoặc tài khoản keychain được nêu tên, quyền truy cập nhà cung cấp và ID mô hình. Khóa cũ trong biến môi trường sẽ được ưu tiên hơn keychain. Khởi động lại sau khi thay đổi môi trường khởi chạy. Không dán khóa vào cuộc trò chuyện. |
| “offline-only mode blocks cloud provider” (chế độ chỉ ngoại tuyến chặn nhà cung cấp đám mây) | Chọn một thiết lập sẵn cục bộ, hoặc bỏ chọn Offline only khi bạn chủ ý dùng đám mây. |
| Một công cụ bị từ chối | Đọc lý do được nêu cho việc từ chối và kiểm tra tài liệu hiện tại. Một lệnh gọi công cụ thất bại không phải là một chỉnh sửa thành công. |
| Tác tử đang kết nối trực tiếp không mở được dự án | Tự mở dự án bằng File > Open. Các phiên trực tiếp không cho phép thay thế tài liệu thông qua `open_project`. |

Một số công cụ đọc, chẳng hạn `list_features`, nhận `compact` để giữ cho phản hồi ngắn gọn, và các mô hình cục bộ được cấp một bộ công cụ cốt lõi nhỏ hơn. Hướng dẫn này mô tả các điều khiển, cờ lệnh và công cụ đã được phát hành.

<a id="first-check"></a>

## Kiểm tra đầu tiên

Đối với ứng dụng khách bên ngoài, trước tiên hãy kiểm tra trạng thái máy chủ CamCraft và danh sách công cụ của nó. Việc liệt kê công cụ (`tools/list`) không cần yêu cầu đến mô hình AI hay lệnh gọi trả phí đến nhà cung cấp. Nếu bạn dùng lời nhắc cho tác tử, nhà cung cấp của tác tử có thể tính phí cho cuộc trò chuyện đó:

> Chỉ dùng máy chủ CamCraft. Liệt kê các công cụ của nó, sau đó gọi `list_operation_types` với `{}`. Báo cáo các loại nguyên công hiện có. Không nhập, chỉnh sửa, tạo đường chạy dao, lưu hay xuất mã G bất cứ thứ gì.

Thành công nghĩa là có danh sách công cụ không rỗng và một kết quả gồm các loại nguyên công, tham số và giá trị mặc định, chứ không chỉ là mô hình AI nói rằng nó đã kết nối. Ở chế độ kết nối vào cửa sổ (attached), hãy gọi thêm `get_job` và so sánh gá đặt của nó với cửa sổ đang mở. Thao tác này chỉ đọc. Ở chế độ không giao diện (headless), một công việc độc lập trống là bình thường. Cả hai phép kiểm tra đều không chứng minh được rằng một chương trình gia công là an toàn. Khi gặp lỗi, hãy dùng [Chẩn đoán kết nối](@/guide/automate/mcp.md#connection-diagnostics). Đối với bảng trong ứng dụng, hãy dùng lời nhắc chỉ đọc về công việc hiện tại trong phần thiết lập nhà cung cấp ở trên; cấu hình ứng dụng khách bên ngoài không cấu hình AI Chat.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

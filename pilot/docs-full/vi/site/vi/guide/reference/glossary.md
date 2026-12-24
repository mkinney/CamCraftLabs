+++
title = "Bảng thuật ngữ"
description = "Ý nghĩa các thuật ngữ của CamCraft, theo đúng từ ngữ mà ứng dụng sử dụng, kèm trang hướng dẫn nói về từng thuật ngữ."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

Mỗi mục cho biết CamCraft dùng thuật ngữ đó như thế nào và liên kết đến trang hướng dẫn trình bày chi tiết về nó. Các thuật ngữ được liệt kê theo thứ tự bảng chữ cái tiếng Anh.

**Adaptive.** Một loại nguyên công phay trong Milling 2D, gia công thô một vùng bằng các lượt chạy dao thích ứng, đồng thời là một trong các chiến lược phay hốc 3D Pocket. Xem [Nguyên công](@/guide/operations/_index.md).

**Khả năng.** Mặt nạ mà một bộ hậu xử lý `.cps` khai báo trong manifest của nó: 1 cho phay và 2 cho tiện. Bộ hậu xử lý không khai báo mặt nạ được hiểu là không hỗ trợ tiện, nên CamCraft không bao giờ đoán một phương ngữ hỗ trợ những gì. Xem [Xuất chương trình qua post](@/guide/check-and-post/posting.md#post-processors).

**Phôi mang sang.** Vật liệu mà một gá đặt để lại. Gá đặt sau có thể lấy nó làm nguồn phôi thay cho phôi thô, nhờ đó việc kiểm tra kết quả cắt và gia công vét lượng dư nhận biết được vật liệu đã được lấy đi. Gá đặt mới cũng có thể mang theo phôi và gốc tọa độ phôi từ gá đặt đang hoạt động. Xem [Gá đặt](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Va chạm.** Một chuyển động đụng vào đồ gá. Bộ hậu xử lý kiểm tra va chạm trên toàn bộ chương trình và từ chối ghi chương trình khi có chuyển động đụng vào đồ gá. Xem [Xuất chương trình qua post](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Dữ liệu CL.** Dữ liệu vị trí dao cắt (cutter location): danh sách vị trí dao ở dạng trung lập mà CAM tạo ra trước khi bất kỳ bộ hậu xử lý nào chuyển nó thành mã G. Xem [Từ mô hình đến máy](@/guide/model-to-machine.md#the-five-steps).

**Phương ngữ.** Biến thể mã G riêng của hệ điều khiển, do một tập lệnh post ghi ra. Trang Post cung cấp các phương ngữ để chọn theo tên. Xem [Xuất chương trình qua post](@/guide/check-and-post/posting.md#post-processors).

**Chạy thử không cắt.** Chạy một chương trình mà không cắt (chạy dao không cắt vào phôi), để phát hiện báo động và chuyển động sai một cách an toàn. Xem [Từ mô hình đến máy](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Một trình chuyển đổi riêng, chuyển tệp CAD gốc thành thiết kế SolidCraft (`.sc`). Nó không phải là một phần của CamCraft. Xem [Từ mô hình đến máy](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Tính toán đường chạy dao của một nguyên công và kiểm tra nó. Lần tạo nào không thể lập được đường chạy dao an toàn sẽ dừng lại với thông báo nêu tên cài đặt hoặc hình học gây lỗi, và không bao giờ để lại đường chạy dao dở dang. Xem [Nguyên công](@/guide/operations/_index.md#generating).

**Lẹm dao.** Vật liệu bị lấy mất khỏi chi tiết tại chỗ chương trình cắt vào mô hình. Bộ hậu xử lý từ chối chương trình có lẹm dao, và Deviate cho biết vị trí lẹm. Xem [Đọc thông báo từ chối](@/guide/reference/refusals.md#common-post-refusals).

**Đầu kẹp dao.** Đầu kẹp dao là bộ phận kẹp dao cắt. Biên dạng đầu kẹp dao được vẽ trong trình biên tập dao hoặc lấy từ thư viện đầu kẹp dao, và đầu kẹp dao đụng vào chi tiết sẽ được đánh dấu bằng một cảnh báo trên nguyên công. Tài liệu hướng dẫn trình bày chi tiết trong [Dao và thư viện dao](@/guide/set-up/tools.md#holders-and-profiles).

**Thân đầu kẹp dao.** Thân của đầu kẹp dao, là đoạn phía trên phần mũi của đầu kẹp, được vẽ trong thẻ Body của trình biên tập dao. Nó được kiểm tra va chạm với chi tiết giống như phần còn lại của đầu kẹp dao. Xem [Dao và thư viện dao](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Đầu dao động lực.** Dao được dẫn động trên đài dao của máy tiện hoặc máy tiện phay. Khi một đường chạy dao chỉ định các góc C của trục chính thì đó là gia công bằng đầu dao động lực: từ lệnh S điều khiển đầu dao động lực, còn phôi chỉ quay theo C. Xem [Gá đặt](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` chạy CamCraft như một máy chủ MCP, nhờ đó một tác tử AI có thể điều khiển CamCraft không cần giao diện, thông qua chính các lệnh có thể hoàn tác mà cửa sổ ứng dụng sử dụng. Xem [Xuất chương trình qua post](@/guide/check-and-post/posting.md#headless-posting).

**Máy tiện phay.** Trong CamCraft, đây là máy tiện (trung tâm tiện đa nhiệm) còn phay được bằng đầu dao động lực, thường trên trục toạ độ C, nên nó vừa phay vừa tiện trong một gá đặt. Chế độ Mill-turning trên nhóm Setup hiển thị cả nhóm nguyên công phay lẫn nhóm nguyên công tiện. Máy tích hợp sẵn là `millturn.mch` (Multitasking 5-axis). Từ tiếng Anh này đôi khi cũng được dùng để chỉ việc tiện trên máy phay, vốn là một kiểu gá đặt khác: xem mục đó. Xem [Gá đặt](@/guide/set-up/setups.md#machines).

**Mô hình.** Lưới 3D, tệp STEP hoặc thiết kế SolidCraft (STL, OBJ, STEP, `.sc` hoặc `.solidcraft`) được nhập vào, mô tả chi tiết. Nhập mô hình bằng **Model** trên nhóm File. Xem [Lần chạy đầu tiên](@/guide/getting-started/first-run.md#a-first-toolpath).

**Tệp gốc.** Tệp riêng của một chương trình CAD (`.f3d`, `.sldprt`), có lịch sử tính năng chỉnh sửa được. CamCraft không mở tệp này: hãy xuất ra STEP, hoặc chuyển đổi bằng Dutchman. Xem [Từ mô hình đến máy](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Nguyên công.** Một bước gia công: một dao, một vùng cần cắt và cách cắt vùng đó, được thiết lập trên các thẻ Geometry, Heights, Passes, Lead in / Lead out (vào dao / ra dao), Feeds (tốc độ tiến dao) và (ở một vài loại) Machine. Xem [Nguyên công](@/guide/operations/_index.md).

**Chi tiết.** Vật thể thực đang được gia công. Các mô hình mô tả nó, phôi được cắt để tạo ra nó, và Deviate so sánh phôi sau gia công với nó. Xem [Lần chạy đầu tiên](@/guide/getting-started/first-run.md#a-first-toolpath).

**Post.** Bộ hậu xử lý: một tập lệnh `.cps` chuyển các nguyên công thành chương trình NC cho một hệ điều khiển. Mỗi gá đặt chọn bộ hậu xử lý của mình trên trang Post, hoặc tự nạp bộ riêng bằng **Load post (.cps)**. Xem [Xuất chương trình qua post](@/guide/check-and-post/posting.md#post-processors).

**Độ trung thực giảm.** Mô hình STEP được nhập với lưới thô hơn mức mà trình nhập cam kết. Trang mô hình đánh dấu tình trạng này, và cổng kiểm tra chương trình từ chối xuất qua post dựa trên những kết luận mà nó không thể bảo đảm, cho đến khi mô hình được nhập lại với ngân sách mặt tam giác STEP cao hơn. Xem [Lần chạy đầu tiên](@/guide/getting-started/first-run.md#a-first-toolpath).

**Từ chối.** CamCraft không thực hiện một thao tác mà nó không thể bảo đảm an toàn. Khi việc xuất qua post, thay đổi hoặc tạo đường chạy dao bị từ chối, không có gì được ghi ra và lý do được nêu rõ; đây không phải là sự cố treo hay thoát ứng dụng. Xem [Đọc thông báo từ chối](@/guide/reference/refusals.md).

**Vật liệu còn sót.** Vật liệu vẫn chưa được cắt sau các nguyên công trước, là cơ sở cho các nguyên công sau và gia công vét lượng dư. **Frame rest** đưa góc nhìn đến vị trí chưa cắt nghiêm trọng nhất. Xem [Nguyên công](@/guide/operations/_index.md#checking).

**Gá đặt.** Một cách giữ chi tiết trên một máy: phôi, gốc tọa độ phôi, máy, bộ hậu xử lý, đồ gá, dao và các nguyên công của nó. Xem [Gá đặt](@/guide/set-up/setups.md).

**Phiếu gia công.** Một trang văn bản cho một gá đặt, liệt kê các dao theo thứ tự thay dao, kèm chiều dài cắt, chiều dài chạy dao nhanh và thời gian ước tính. **Export setup sheets…** ghi các phiếu này; việc xuất chương trình qua post thì không. Xem [Gá đặt](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Chế độ của bộ điều khiển chạy một dòng lệnh rồi chờ. Đây là cách an toàn để chạy từng bước một chương trình mới. Xem [Chạy thử kiểm chứng](@/guide/fundamentals/proving-out.md).

**Stale.** Nguyên công có đường chạy dao không còn khớp với dữ liệu đầu vào: mô hình, phôi, dao, gốc tọa độ phôi hoặc cài đặt của chính nó đã thay đổi sau khi đường chạy dao được tạo. Nguyên công ở trạng thái này chặn việc xuất qua post cho đến khi được tạo lại. Xem [Nguyên công](@/guide/operations/_index.md#generating).

**Chiều sâu cắt mỗi lượt.** Chiều sâu cắt của mỗi lượt chạy dao dọc theo trục dao, một cài đặt trên thẻ Passes. Xem [Nguyên công](@/guide/operations/_index.md#the-settings-tabs).

**Bước dịch dao ngang.** Khoảng cách theo phương ngang giữa các lượt chạy dao liền kề, một cài đặt trên thẻ Passes. Auto áp dụng quy luật nhấp nhô bề mặt ở những loại nguyên công có cung cấp tùy chọn này. Xem [Nguyên công](@/guide/operations/_index.md#the-settings-tabs).

**Chiều dài nhô dao.** Chiều dài từ đỉnh dao đến bề mặt mũi của đầu kẹp dao: phần rãnh xoắn cộng với chuôi dao, được hiển thị trên biên dạng đầu kẹp dao của dao đó. Xem [Dao và thư viện dao](@/guide/set-up/tools.md#holders-and-profiles).

**Phôi.** Khối vật liệu thô mà từ đó chi tiết được cắt ra: hình hộp, hình trụ hoặc bản sao của một mô hình, được thiết lập bằng **Stock** trên nhóm Setup. Verify và mô phỏng cắt vào phôi này. Xem [Gá đặt](@/guide/set-up/setups.md).

**Lượng dư để lại.** Vật liệu được để lại trên chi tiết cho một nguyên công sau lấy đi, được thiết lập bằng **Stock to leave** trên thẻ Passes. Xem [Nguyên công](@/guide/operations/_index.md#the-settings-tabs).

**Số hiệu dao.** Số `T` mà chương trình gọi (còn gọi là số ổ dao). Số này phải khớp với dao được lắp tại vị trí đó trên máy, và với dòng của dao đó trong bảng dao của bộ điều khiển. Xem [Dao và thư viện dao](@/guide/set-up/tools.md).

**Bù chiều dài dao và bán kính dao.** Chiều dài (`H`) và bán kính (`D`) đo được của một dao, được lưu trong bộ điều khiển theo số hiệu dao. Xem [Từ mô hình đến máy](@/guide/model-to-machine.md#at-the-machine).

**Trục chính dao.** Trục chính làm quay dao cắt, khác với trục chính phôi là trục giữ mâm cặp. Lệnh S của bộ hậu xử lý phay điều khiển trục này. Xem [Gá đặt](@/guide/set-up/setups.md#machines).

**Đường chạy dao.** Các chuyển động của dao cắt do một nguyên công tạo ra và lưu đệm trên nguyên công đó. **Paths** hiển thị cùng lúc mọi đường chạy dao đã lưu đệm. Xem [Nguyên công](@/guide/operations/_index.md#generating).

**Tiện trên máy phay.** Máy phay được dùng như máy tiện: chi tiết quay trong trục chính máy phay, các dao tiện đứng trên bàn máy, và mỗi dao có gốc tọa độ phôi riêng. Một số xưởng cũng gọi cách này là "mill-turn", nhưng đây không phải kiểu Mill-turn (máy tiện phay) của CamCraft (đầu dao động lực trên máy tiện). CamCraft có chế độ chi tiết gắn trên trục chính (part-in-spindle) cho cách này trên một gá đặt phay, chỉ thiết lập được qua MCP. Phần mũi ống kẹp và các dao bên cạnh trên bàn máy chưa được kiểm tra va chạm: hãy tự kiểm tra các khoảng hở đó.

**Kiểm tra.** Phép kiểm tra toàn bộ chương trình trước khi chương trình được ghi ra: phôi mô phỏng không bị lẹm dao, không chuyển động nào va vào đồ gá, và không chuyển động nào vượt quá giới hạn mà máy đang được lắp công bố. Xem [Xuất chương trình](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Hệ tọa độ phôi mà chương trình được viết theo. Mỗi gá đặt sở hữu một hệ, và bộ hậu xử lý gắn nhãn cho nó từ G54 đến G59. Xem [Gá đặt](@/guide/set-up/setups.md#work-offset).

**Gốc tọa độ phôi.** Vị trí đặt WCS trên phôi, được thiết lập bằng **Origin** trong nhóm Setup. Các chiều cao đo từ gốc tọa độ phôi đọc gốc tọa độ phôi của gá đặt. Xem [Gá đặt](@/guide/set-up/setups.md#work-offset).

**Trục chính phôi.** Trục chính giữ mâm cặp trên máy tiện hoặc máy tiện phay. Một phần tiện mở đầu trên trục này, và tốc độ vòng quay không đổi (G97) vượt quá định mức mâm cặp của gá đặt sẽ bị từ chối chứ không bị hạ xuống mức trần. Xem [Gá đặt](@/guide/set-up/setups.md#machines).

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=vi&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

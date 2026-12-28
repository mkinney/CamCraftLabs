+++
title = "Agent AI (MCP)"
description = "Cho agent AI điều khiển CamCraft: cài đặt, chế độ chạy, công cụ, hoàn tác và an toàn."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Đang hoàn thiện.** Đây là bản xem trước của bản dịch, không phải tài liệu chính thức. Để xem tài liệu chính thức, hãy truy cập <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Trang này là bản dịch máy. Chưa có người bản ngữ nào kiểm tra. Nếu nội dung khác với trang tiếng Anh thì trang tiếng Anh là đúng. Các thuật ngữ xưởng của ngôn ngữ này kém chắc chắn hơn so với các ngôn ngữ khác.

CamCraft có kèm một máy chủ [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Agent AI kết nối với máy chủ này có thể dựng một công việc theo cách bạn làm trong cửa sổ: nhập mô hình, thiết lập phôi, thêm dao và nguyên công, tạo đường chạy dao, kiểm tra chúng, xuất chương trình NC bằng bộ hậu xử lý, và hoàn tác những gì nó đã làm. Mọi thay đổi do agent thực hiện đều chạy đúng lệnh có thể hoàn tác mà cửa sổ sử dụng, nên các phép kiểm tra và lịch sử hoàn tác hoạt động giống hệt nhau.

## Khởi động máy chủ

Máy chủ là một thành phần của công cụ dòng lệnh:

```
camcraft-cli mcp
```

Máy chủ giao tiếp bằng JSON-RPC 2.0 qua đầu vào và đầu ra chuẩn, mỗi thông điệp một dòng (phương thức truyền stdio của MCP), nên không có gì khác được in ra stdout. Thông thường bạn không tự chạy nó: một client MCP khởi động nó như một tiến trình con và trao đổi với nó.

### Các chế độ chạy

| Chế độ | Khởi động | Đối tượng agent điều khiển |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | Một tài liệu được máy chủ giữ trong bộ nhớ. Không có cửa sổ. |
| **Gắn vào ứng dụng đang mở** | Khởi động ứng dụng với `camcraft-ui --mcp-port <port>` (hoặc đặt `CAMCRAFT_MCP_PORT`), sau đó client chạy `camcraft-cli mcp --connect 127.0.0.1:<port>` | Tài liệu trong cửa sổ đang mở, theo thời gian thực: bạn xem agent làm việc, và các bước của nó được ghi vào lịch sử hoàn tác của cửa sổ. |

Chế độ gắn kết bị tắt trừ khi bạn yêu cầu. Ứng dụng chỉ lắng nghe trên địa chỉ loopback (127.0.0.1), mỗi lần chỉ phục vụ một client, và theo mặc định ngắt kết nối client không gửi dòng hoàn chỉnh nào trong 300 giây. Một phiên `--mcp-port` đang hoạt động cũng nhường chỗ sau 30 phút (hoặc sau `--mcp-idle-timeout` khi giá trị đó dài hơn) nếu có client khác đang chờ kết nối. Client đang xếp hàng đã gửi một thông điệp trước khi đóng sạch vẫn được tính là đang chờ, vì TCP không thể phân biệt việc đóng sạch với việc chỉ đóng chiều gửi (write-side half-close) trong khi đang chờ câu trả lời. Cổng `0` chọn một cổng còn trống.

Đặt `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` để cho phép thời gian rảnh dài hơn. `CAMCRAFT_MCP_IDLE_TIMEOUT` cung cấp cùng giá trị đó; tùy chọn dòng lệnh được ưu tiên. Dùng số giây nguyên không âm nằm trong phạm vi số nguyên không dấu 64-bit. `0` tắt việc hết hạn khi rảnh, kể cả sau khi xác thực trên liên kết UI, và tắt việc nhường phiên sau 30 phút. Biến môi trường để trống thì dùng giá trị mặc định. Giá trị không hợp lệ làm dừng quá trình khởi động và báo lỗi nêu rõ tên. Liên kết UI vẫn yêu cầu một thông điệp hello hợp lệ trong vòng năm giây. Giới hạn dòng, quyền sở hữu của một client duy nhất và cách tắt máy chủ không thay đổi. Đặt tùy chọn này trên ứng dụng, không đặt trên cầu nối stdio. Cầu nối không tự động kết nối lại khi ứng dụng đóng kết nối.

<a id="setting-up-an-mcp-client"></a>

### Thiết lập client MCP

Dùng máy chủ **stdio cục bộ** trong client của bạn. Client khởi động `camcraft-cli`; không nhập địa chỉ TCP của ứng dụng làm URL HTTP hoặc SSE. Chế độ gắn kết vẫn dùng CLI làm cầu nối stdio.

Các hướng dẫn này đã được đối chiếu với mã nguồn CamCraft sau v0.26.0 và tài liệu client được liên kết. Menu của client có thể thay đổi.

#### Tìm tệp thực thi đã cài đặt

Hãy dùng đường dẫn đầy đủ, không dùng lệnh trần phụ thuộc vào PATH của client. Giữ nguyên toàn bộ bản cài đặt, kể cả các tài nguyên đi kèm.

| Hệ điều hành và kiểu cài đặt | Đường dẫn CLI | Đường dẫn ứng dụng cho chế độ gắn kèm |
|---|---|---|
| macOS, ứng dụng đã chuyển vào `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Trình cài đặt Windows, thư mục mặc định theo người dùng | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Bản zip portable cho Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB hoặc RPM | `/usr/lib/camcraft/camcraft-cli` (cũng được bọc bởi `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (cũng được bọc bởi `/usr/bin/camcraft`) |
| Gói tarball Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Trên macOS, vị trí ứng dụng khác sẽ làm thay đổi phần đầu đường dẫn. Trình cài đặt Windows mặc định cài theo từng người dùng. Chế độ **all users** của nó lại đề xuất `%ProgramFiles%\camcraft`. Cả hai thư mục đều có thể thay đổi. Hãy dùng thư mục thực tế lấy từ đích của lối tắt. Khai triển `%LOCALAPPDATA%` hoặc `%ProgramFiles%` thành đường dẫn đầy đủ trước khi đưa vào mục cấu hình của client; các dạng viết tắt trong bảng này không phải là biến client dùng được ở mọi nơi. Bản lưu trữ portable có thể giải nén vào bất kỳ đâu. Với AppImage, Flatpak hoặc Snap, hãy dùng cơ chế khởi chạy của gói đó; đừng cho rằng tệp thực thi bên trong có cùng đường dẫn như trong tarball.

Các thư mục trên Windows và Linux cần có `assets/posts` và `assets/machines` bên cạnh tệp thực thi. Gói macOS giữ chúng trong `Contents/Resources/assets`. Liên kết tượng trưng đến tệp thực thi đã cài được hỗ trợ từ v0.25.0. Chỉ một **bản sao** của tệp nhị phân thì không phải là bản cài đặt: nó không tìm được các tài nguyên đó. Đừng chuyển nó ra khỏi thư mục của nó.

Các ví dụ dưới đây dùng đường dẫn macOS. Trước khi dùng, hãy thay bằng đường dẫn đã cài của bạn. Trong JSON, hãy thoát (escape) dấu gạch chéo ngược của Windows, ví dụ `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. Trong TOML, chuỗi nguyên văn như `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` không cần nhân đôi dấu gạch chéo ngược. Không đặt dấu nháy (đơn hoặc kép) kiểu shell bên trong giá trị lệnh của JSON hoặc TOML.

#### Chọn chế độ không giao diện hoặc gắn kèm

| Client | Cấu hình không giao diện | Cấu hình gắn kèm |
|---|---|---|
| Claude Code | `claude mcp add` với đối số cuối `mcp`, như trình bày bên dưới | Cùng lệnh đó với `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Cùng mục cấu hình đó với `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Cùng bảng đó với `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Cùng mục cấu hình đó với `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Với chế độ **attached**, trước tiên hãy khởi động ứng dụng đã cài. Trong Terminal của macOS:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Trên Linux, đặt đường dẫn đầy đủ của ứng dụng đã cài trong dấu ngoặc kép theo cách tương tự. Trong Windows PowerShell, hãy dùng toán tử gọi và đường dẫn thực tế của bạn, ví dụ:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Giữ ứng dụng này mở. Dùng cùng một cổng trong cấu hình client. Ngắt kết nối các client gắn kèm khác: ứng dụng chỉ phục vụ một client mỗi lần. Với cổng `0`, hãy đọc cổng được chọn trong nhật ký của ứng dụng và thay `7777` bên dưới. Chế độ không giao diện không cần ứng dụng và không dùng chung tài liệu hay lịch sử hoàn tác của cửa sổ đang mở. Mỗi tiến trình không giao diện giữ tài liệu riêng trong bộ nhớ. Hãy lưu dự án một cách tường minh nếu bạn cần giữ các chỉnh sửa về sau khi tiến trình đã thoát.

#### Claude Code

Chạy **một** trong các lệnh này trong shell của bạn. Các tùy chọn trước `--` thuộc về Claude Code; lệnh và các đối số sau nó thuộc về CamCraft. Phạm vi người dùng (user scope) lưu mục cấu hình vào `~/.claude.json`, dùng chung cho các dự án.

Không giao diện:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Gắn kèm:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Trên Windows, dùng cùng lệnh đó với đường dẫn tệp thực thi Windows đặt trong dấu ngoặc kép. Không thêm `&` vào trước đường dẫn đó: Claude Code, không phải PowerShell, là bên khởi chạy nó. Để đổi chế độ, hãy xóa mục cấu hình cũ bằng `claude mcp remove --scope user camcraft`, rồi thêm dạng còn lại. Bắt đầu một phiên Claude Code mới. Dùng `claude mcp get camcraft` hoặc `/mcp` để xem trạng thái kết nối và quyền dùng công cụ. Xem [tài liệu tham chiếu MCP của Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Mở **Settings > Developer > Edit Config**. Gộp mục cấu hình `camcraft` vào đối tượng `mcpServers` hiện có; giữ lại các máy chủ khác của bạn.

| Hệ điều hành | Tệp cấu hình |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Không giao diện:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Gắn kèm, sau khi khởi động trình lắng nghe của ứng dụng:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Lưu, thoát hẳn Claude Desktop, rồi mở lại. Xem **Connectors** để tìm các công cụ của CamCraft. Bản thân CamCraft không cần Node.js hay trình bọc `npx`. Xem [hướng dẫn thiết lập máy chủ cục bộ](https://modelcontextprotocol.io/docs/develop/connect-local-servers) chính thức.

#### Codex

Gộp **một** bảng vào `~/.codex/config.toml` (hoặc vào cấu hình trong `CODEX_HOME` tùy chỉnh của bạn). Không khai báo cùng một bảng hai lần. Tệp `.codex/config.toml` của một dự án được tin cậy cũng có thể chứa mục cấu hình này.

Không giao diện:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Gắn kèm:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Bắt đầu một phiên Codex mới. `codex mcp list` hiển thị các máy chủ đã đăng ký; dùng `/mcp` trong client trên terminal để xem các công cụ có sẵn. Xem [tài liệu tham chiếu MCP của Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Dùng `.cursor/mcp.json` trong dự án, hoặc `~/.cursor/mcp.json` cho mọi dự án trên máy tính này. Gộp máy chủ vào đối tượng hiện có. Đây là các cài đặt cục bộ cho trình soạn thảo/CLI, không phải thiết lập Cloud Agent được lưu trữ trên đám mây.

Không giao diện:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Gắn kèm:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Lưu tệp. Xem máy chủ trong phần cài đặt MCP của Cursor, bật nó lên và kết nối lại nếu cần. Giữ bật phê duyệt công cụ trong lần kiểm tra đầu tiên. Xem [tài liệu tham chiếu MCP của Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Chẩn đoán kết nối

| Triệu chứng | Kiểm tra và xử lý |
|---|---|
| Không tìm thấy tệp thực thi, `ENOENT`, hoặc tiến trình không khởi động được | Kiểm tra đường dẫn đầy đủ từ môi trường của client. Giữ các dấu cách bên trong một chuỗi lệnh duy nhất. Dùng `camcraft-cli.exe` trên Windows. PATH của terminal có thể khác với PATH của client trên desktop. |
| `no posts folder found` hoặc `no machines folder found` | Khôi phục gói đầy đủ. Dùng tệp thực thi đã cài của gói hoặc một liên kết tượng trưng, không dùng tệp nhị phân được sao chép. Chỉ riêng việc liệt kê công cụ thành công không chứng minh được rằng có đủ tài nguyên post. |
| `camcraft-cli: mcp --connect ...` báo kết nối bị từ chối | Trước tiên hãy khởi động ứng dụng với `--mcp-port 7777`. Đặt cổng cho khớp. Không cấu hình HTTP/SSE. |
| Client gắn kèm phải chờ hoặc bị ngắt kết nối | Ngắt kết nối client kia. Kết nối lại sau khi hết thời gian chờ không hoạt động năm phút. Kiểm tra nhật ký ứng dụng và nhật ký MCP của client. |
| Không có công cụ nào sau khi sửa cấu hình | Kiểm tra cú pháp JSON/TOML, khởi động lại hoặc kết nối lại client, và xem trạng thái máy chủ cùng quyền của nó. |
| Một công cụ từ chối đường dẫn tệp | Đọc lý do được nêu. Dùng đường dẫn tuyệt đối trên máy tính đang chạy máy chủ. Kiểm tra quyền truy cập và các hạn chế của công cụ. Khi gắn kèm vào cửa sổ ứng dụng đang mở, `open_project` và `new_document` từ chối thay thế tài liệu đang mở; hãy dùng File > Open hoặc File > New trong ứng dụng. Không nới lỏng việc từ chối chỉ để một phép thử đạt. |

## Tác nhân (agent) có thể làm gì

Quy trình thông thường là `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. Phản hồi của máy chủ cho thông điệp đầu tiên của client cũng nói như vậy, và `get_job` trả về toàn bộ tài liệu bất cứ lúc nào. Danh sách công cụ hiện hành, có giá trị chính thức, là những gì lệnh gọi `tools/list` của client trả về; các nhóm dưới đây là các công cụ trong `main` hiện tại.

| Lĩnh vực | Công cụ |
|---|---|
| Tài liệu và lịch sử | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Trợ giúp | `list_tips` |
| Mô hình, nhóm mô hình và hình học dùng chung | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Biên dạng DXF và SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Chữ khắc | `insert_text` |
| Nguyên công nhanh (hình dạng theo kích thước) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Chữ theo phông đường viền (hình kín) | `insert_outline_text` |
| Gá đặt và gốc tọa độ phôi | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Đồ gá và gá kẹp phôi | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Dao và đầu kẹp dao | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Vật liệu và chế độ cắt | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Phiếu gia công | `export_setup_sheet_pdf` |
| Công việc mô phỏng | `export_sim_job` |
| Thân dao và số dao | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Chi tiết thành phần và cụm lắp ráp của dao | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Nguyên công | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Thư mục mảng | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Mảng lỗ từ số liệu (không cần mô hình) | `add_hole_pattern` |
| Xếp phôi trên tấm (bố trí không lưu trạng thái) | `nest_sheet` |
| Thêm vào hoặc bỏ khỏi danh sách lỗ một lỗ đã chọn | `add_picked_hole`, `remove_picked_hole` |
| Mặt phẳng nghiêng (gia công 3+2) của một nguyên công phẳng, lấy từ một bề mặt phẳng đã chọn | `set_tilt_from_face` |
| Chọn hình học | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Tạo đường chạy dao, kiểm tra, post | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Kiểm tra danh nghĩa Agie | `create_agie_inspection`, `export_agie_inspection` |
| Nhập kết quả đo bằng đầu dò | `import_probe_results` |

Các công cụ thẻ tài liệu chỉ hoạt động trong cửa sổ trực tiếp được gắn kèm. `list_documents` trả về các mã định danh ổn định và cho biết thẻ đang hoạt động. `activate_document` và `close_document` từ chối khi một lượt post đang chạy hoặc đang dừng. Các công cụ MCP khác tác động lên thẻ đang hoạt động; việc chuyển thẻ trên GUI không được thông báo cho tác nhân. Công việc đang tạm gác sẽ chờ đến khi thẻ của nó hoạt động trở lại.

Hình học dùng chung là một danh sách chọn có tên mà các nguyên công sau này sẽ có thể dùng chung; hiện các nguyên công chưa thể liên kết đến nó. `create_shared_geometry` nhận `picks` (các id từ `list_features` trên mô hình chi tiết hoặc biên dạng DXF; các mục trùng lặp hoàn toàn bị loại bỏ) và một nhãn tùy chọn, rồi cấp cho hình học một khóa `GeometryN` ổn định. Các công cụ đổi tên và xóa nhận khóa hoặc nhãn. Đổi tên giữ nguyên khóa và các mục chọn; xóa không đụng đến mô hình nào, và hoàn tác sẽ khôi phục các mục chọn của nó. Mỗi thay đổi là một bước hoàn tác, còn mục chọn không hợp lệ, nhãn trống hoặc đã được dùng, hay tên không xác định sẽ bị từ chối kèm thông báo nêu đích danh, và không có gì thay đổi. `list_shared_geometries` chỉ đọc. Các hình học dùng chung được lưu trong tệp dự án; dự án có chứa hình học dùng chung không thể mở bằng bản dựng cũ hơn.

`list_tips` trả về các mẹo trong phần Trợ giúp dưới dạng dữ liệu. Nó chỉ đọc và không thay đổi tài liệu cũng như lịch sử hoàn tác. Bốn mẹo đó cũng có trong **Help > Tips** trên cửa sổ, và trang bắt đầu có thể hiển thị một mẹo bên dưới các thao tác thông thường. Mẹo trên trang bắt đầu bị ẩn trong khi đang chạy việc tạo đường chạy dao, nhập tệp, công việc AI hoặc tính trước phôi. **Don't show again** được lưu trong tùy chọn riêng của từng người dùng, còn **Help > Tips** vẫn dùng được và có thể khôi phục mẹo trên trang bắt đầu. **Show me** mở trang hướng dẫn của một mẹo.

`finish_setup_guide` tạo một gá đặt mới chỉ trong một lần gọi. Tham số tùy chọn `builtin` hoặc `path` gán cho gá đặt một máy riêng, và tham số tùy chọn `post` (tên một post tích hợp sẵn lấy từ `list_posts`) gán cho nó bộ hậu xử lý riêng; nếu bỏ qua `post` thì gá đặt dùng theo post của tài liệu. Lần gọi có đặt post sẽ hỏi trước, giống như mọi thay đổi post khác.

`list_operation_types` trả về các tham số của từng loại nguyên công, kiểu và giá trị mặc định của chúng; `list_tool_catalog` và `list_holder_library` trả về các dao và đầu kẹp dao tích hợp sẵn mà tác nhân có thể thêm. `list_tool_catalog` nhận một bộ lọc: `kind` (ví dụ `"drill"`), khoảng `min_diameter` / `max_diameter` tính bằng mm, `query` (văn bản trong tên) và `compact: true` để lấy các dòng rút gọn. Toàn bộ danh mục quá dài so với giới hạn độ dài phản hồi của bảng chat AI.

`import_model` trả lời kèm `source`, gồm `path` và `sha256` của tệp mà mô hình được liên kết đến, cả khi nhập lần đầu lẫn khi cập nhật. Nó nhận các tệp SolidCraft `.sc` và `.solidcraft`. Khi cập nhật, nó còn trả về `changes`, làm cho các nguyên công của mô hình trở nên lỗi thời, và không tạo đường chạy dao cũng không post. `set_model_link` thuộc bộ công cụ cốt lõi mà bảng AI Chat gửi cho mô hình cục bộ.

`turn_part` xoay các chi tiết của một gá đặt giống như các hàng xoay trên trang Setups. `deg` là ba góc quanh X, Y và Z: các chi tiết được xoay **đến** các góc đó tính từ tư thế như khi dựng mô hình, hoặc, với `by: true`, được xoay **thêm** các góc đó từ vị trí hiện tại. `pivot` giữ điểm của chi tiết đang nằm tại gốc tọa độ WCS ở nguyên đó (`wcs_origin`, mặc định) hoặc giữ nguyên vị trí tâm khung bao của các chi tiết (`part_centre`). `setup` chỉ định tên gá đặt; nếu không có, gá đặt đang hoạt động được dùng. Mỗi lệnh gọi là một bước hoàn tác. Lệnh gọi bị từ chối, kèm theo tên của mục gây lỗi, khi gá đặt không tồn tại, `deg` không phải là ba số, pivot là giá trị khác, gá đặt không có chi tiết nào, hoặc phép xoay không thay đổi gì.

`add_operation` và `edit_operation` nhận `rest.source` với một trong hai từ mà `list_operation_types` liệt kê, `entered_tool` hoặc `previous_operations`. Một khóa mà nhóm rest không có, chẳng hạn `rest.previous_tool`, vẫn bị từ chối và được nêu tên.

Đối với nguyên công `Drill`, `top_z` là mặt phẳng R của các chu trình khoan (nơi chuyển động chạy dao nhanh dừng lại và chuyển động theo lượng chạy dao bắt đầu, không phải miệng lỗ). Một nguyên công `Drill` mới đặt mặc định `top_z` cao hơn mặt trên của mô hình 2 mm (hoặc cao hơn mặt trên của phôi 2 mm đối với `add_hole_pattern`). Nếu đặt `top_z` ngay tại đỉnh lỗ thì vẫn tạo được đường chạy dao và vẫn xuất được mã, kèm ghi chú `R plane on hole top:`.

Đối với nguyên công `Contour`, `add_operation` và `edit_operation` nhận tham số tùy chọn `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, mặc định `0.25`, `1`, `0`) và `finish_feed` (số dương, mm/min). Truyền `"finish": {}` sẽ bật trình tự này với các giá trị mặc định, `"finish": null` sẽ gỡ bỏ nó, `"finish_feed": null` sẽ xóa giá trị ghi đè lượng chạy dao để các lượt gia công tinh và các lượt chạy tinh lặp lại kế thừa `feed`, còn nếu bỏ qua một trong hai khóa thì giá trị hiện tại của khóa đó được giữ nguyên.

`add_accessory` nhận `preset` cho hàm mềm, là một trong chín cỡ tiêu chuẩn (xem [Gá kẹp](@/guide/set-up/workholding.md)). `add_accessory` và `set_accessory` nhận `bolt_centres`, `screw` và `material` cho hàm mềm; `null` xóa các tâm bu lông hoặc xóa vít. Một preset không xác định, `preset` dùng cho loại phụ kiện khác và một vật liệu không xác định đều bị từ chối kèm theo tên của mục đó.

### Tài liệu tham chiếu công cụ và prompt cho mô hình cục bộ

`camcraft-cli mcp reference` in ra một bảng Markdown gồm mọi công cụ, kèm các đối số và mô tả đầy đủ của chúng. Lệnh này đọc cùng một bảng với `tools/list`, nên không bao giờ bị lỗi thời. `camcraft-cli mcp prompt` in ra một prompt rút gọn cho mô hình cục bộ (ví dụ qua Ollama, LM Studio hoặc `llama-server`): các quy tắc làm việc, sau đó mỗi công cụ một dòng. Preset Local Prompt-JSON của bảng AI Chat gửi đi cùng các quy tắc đó.

### Căn chỉnh và gốc tọa độ

`align_part_cylinder` nhận một `pick` là thành trụ lấy từ `list_features`. Chọn `target: "x"`, `"y"` hoặc `"z"` (mặc định là Z). Tham số tùy chọn `flip` đảo chiều trục căn chỉnh của chi tiết; `angle_deg` xoay chi tiết đã căn chỉnh quanh trục đó. Thao tác này thay đổi việc căn chỉnh chi tiết, không thay đổi WCS.

`place_setup_origin` giữ nguyên góc xoay của WCS. Đặt `source` thành `model_box` hoặc `stock_box`, với `point: "corner"` hoặc `"centre"`. Dùng `source: "vertex"` với một `pick` là đỉnh để đặt nó lên một feature. Cả hai công cụ đều nhận một `setup` được nêu tên; nếu bỏ qua thì gá đặt đang hoạt động được dùng. Mỗi thay đổi là một bước hoàn tác.

### Tùy chọn hậu xử lý

`get_post_options {}` đọc các tùy chọn của tài liệu. Truyền `setup` để đọc các tùy chọn đã phân giải của một gá đặt được nêu tên và trạng thái `follows_document` của nó. `set_post_options` cũng chỉ định đích tường minh như vậy: nếu không có `setup` thì nó thay đổi tài liệu, ngay cả khi một gá đặt khác đang hoạt động. Các trường bị bỏ qua giữ nguyên giá trị hiện tại.

Ví dụ, `set_post_options {"setup":"Finish","per_op":true}` cho Finish các tùy chọn riêng. `set_post_options {"setup":"Finish","follow":true}` đưa nó trở lại dùng theo tài liệu. Không kết hợp `follow: true` với các trường tùy chọn. Các tùy chọn gồm `skip_stops`, `per_op`, `threading` (`g32` hoặc `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` và `explain`. Đọc `tools/list` để biết các giá trị được chấp nhận.

`detect_holes` báo cáo các lỗ mà nó không tạo nguyên công trong trường `skipped`: hãy đọc trường này trước khi cho rằng mỗi lỗ đều đã thành một nguyên công. Khi nguyên công phay lỗ (Bore) bị từ chối, chương trình không âm thầm thay nó bằng nguyên công khoan (Drill). Với `model`, mỗi lỗ có một `floor`: `through`, `confirmed`, hoặc `unresolved` (lỗ thoát ra khoảng trống, không phải đáy lỗ).

### Mô phỏng NC bên ngoài

`simulate_gcode` dùng được qua MCP headless trên stdio cục bộ. Hãy cung cấp một tệp thường UTF-8 cục bộ, đáng tin cậy, nằm trong thư mục làm việc của máy chủ. Việc kiểm tra đường dẫn là một quy ước dành cho dữ liệu đầu vào đáng tin cậy. Một mục trong thư mục có thể thay đổi giữa lúc kiểm tra và lúc mở. Tệp bị giới hạn ở 16 MiB và ngân sách phân tích cú pháp là 100,000 (một trăm nghìn) chuyển động. Các chu trình đóng sẵn được tính theo số chuyển động khai triển ước tính trước khi chạy. Truyền `path` và `initial_position_mm` thực tế dưới dạng `[X, Y, Z]` trong hệ tọa độ phôi của chuyển động đầu tiên. Dùng `tool_map` để gán một số hiệu dao trong chương trình cho một dao trong tài liệu, ví dụ `{"7":"EM-0400-2FL"}`. Các số T khác dùng số hiệu dao của tài liệu. Cung cấp `setup` để chọn một gá đặt được nêu tên, hoặc bỏ qua để dùng gá đặt đang hoạt động. `dialect` mặc định là `rs274`. Xem `tools/list` để biết các phương ngữ mã G ISO phay được hỗ trợ. PICOMAX Klartext nằm ngoài phạm vi của công cụ này.

Phản hồi gồm số đoạn và số chuyển động, phôi được lấy mẫu, và độ sai lệch khi gá đặt có mô hình đích. Các phát hiện kèm số thứ tự của dòng mã nguồn khi có. Các vấn đề và ghi chú ở cấp toàn chương trình mô tả những kiểm tra không gắn với dòng mã nguồn nào hoặc không thực hiện được. Đồ gá được đánh giá theo lưới kín của chúng, như trong `verify`, nên dao có thể đi qua khe hở trong ê tô. Đồ gá không có lưới kín được đánh giá theo hộp bao của nó. Báo cáo không thay đổi gì tài liệu và các nguyên công đã tạo của tài liệu.

### Script hậu xử lý

`list_posts {}` liệt kê các bộ hậu xử lý tích hợp sẵn và các tệp `.cps` của người dùng. Mỗi hàng cho biết các loại máy được hỗ trợ, đơn vị của chương trình, phần mở rộng tệp và các tùy chọn đã khai báo. `select_post {"post":"Haas"}` chọn bộ hậu xử lý của tài liệu trong một bước hoàn tác. Truyền đường dẫn `.cps` để dùng script tùy chỉnh hoặc `null` để dùng mặc định.

`preview_post` chạy một script và trả về nội dung chương trình mà không ghi tệp. Truyền `source` hoặc `path`, và một `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Bỏ qua `sample` để dùng các nguyên công của tài liệu và các máy đã gắn cho chúng. Chỉ truyền `machine` khi dùng mẫu. Lỗi script trả về `ok: false` và số thứ tự của dòng có lỗi, các dòng được đánh số từ một. `findings` đưa ra các cảnh báo theo cùng cấu trúc với các phát hiện của `verify`.

Khi cổng kiểm tra chương trình hoặc một cảnh báo từ chối `post` hoặc `preview_post`, câu trả lời vẫn giữ văn bản của nó và thêm nội dung có cấu trúc: `reason` (cùng văn bản đó) và `findings`, theo cùng cấu trúc với các phát hiện của `verify`. Một `post` đã ghi được liệt kê các cảnh báo của riêng nó trong `findings`.

`save_post_script {"file":"my-post","source":"..."}` lưu vào `CAMCRAFT_POSTS`, hoặc vào `camcraft/posts` trong thư mục dữ liệu người dùng. Chỉ truyền tên tệp đơn thuần. Dùng `"overwrite": true` để thay thế tệp đã có. Ứng dụng đang chạy sẽ hỏi trước khi lưu hoặc chọn một bộ hậu xử lý. Khởi động máy chủ headless (`camcraft-cli mcp`) với `--allow-post-save` để cho phép lưu.

`get_readback {}` chạy bộ hậu xử lý đã gắn của tài liệu mà không ghi tệp. Nó có thể kiểm tra một chương trình từ bộ hậu xử lý Heidenhain Klartext tích hợp sẵn trong một hệ tọa độ được hỗ trợ. Báo cáo mang tính tham khảo cho biết `verdict`, `blocks_post`, `findings` và số phát hiện bị lược bỏ (`more`). Mỗi phát hiện gồm quy tắc, mức độ nghiêm trọng, dòng chương trình hoặc `null`, và thông báo. Với đầu ra không được hỗ trợ, kết luận là `not-checked` và báo cáo nêu lý do. Nếu bộ hậu xử lý từ chối chương trình, công cụ trả về nội dung từ chối đó. Phản hồi của `post` có kèm báo cáo `readback` cho chương trình mà nó đã ghi, kể cả khi dùng bộ hậu xử lý ghi đè.

<a id="agie-nominal-inspection"></a>

### Kiểm tra danh nghĩa Agie

Gắn mẫu Classic 2S vào gá đặt đang hoạt động. Đặt một bản DXF lên mặt trên của một hộp tham chiếu 10 mm và đặt gốc tọa độ Z của phôi tại mặt trên đó. Dùng `list_features` để xác định chuỗi đường khép kín. Truyền ID của chuỗi, tên bản vẽ, tên nguyên công, dao dây 0.25 mm và tâm của lỗ 3 mm cho `create_agie_inspection`. Tọa độ bắt đầu là XY toàn cục, tính bằng milimét. Nguyên công này không có bộ thông số máy phát khi cắt và có thể được lưu rồi mở lại.

Gọi `export_agie_inspection` với tên nguyên công đã lưu và một thư mục mới. Phần cuối của tên thư mục được dùng làm tên gốc của tệp DOS, viết hoa. Lệnh CLI tương đương là `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Biểu mẫu tạo trên máy tính nằm trong **Setup → Post → Agie nominal inspection**. Chọn nguyên công đã lưu để dùng **Export Agie inspection setup**.

Nhập hình học ISO và giữ tệp SBR của nó bên cạnh tệp SBL trong khi nhập script. Tạo một chi tiết mới và xác nhận rằng số bước gia công là không. Chi tiết gốc trên máy có chiều dài và chiều rộng bằng không vì kích thước XY của phôi thực không được biết. Nguyên công biên dạng dùng chuẩn gốc gia công (work datum) của dự án. Vị trí Z của phôi thực và hành trình khi không có giới hạn máy được khai báo vẫn chưa được xác minh. Công việc chọn đường vào/ra dao vuông góc mặc định của hệ điều khiển. Việc kẹp giữ, đường chạy dao khi vào dao và ra dao thực tế, và các thiết lập ăn mòn có hiệu lực vẫn chưa được xác minh.

Trên máy Classic 2S ngoại tuyến, phép kiểm tra chính thức đối với công việc báo công nghệ chưa được định nghĩa (`Technologie: te definiëren`). Kiểm tra toàn bộ chi tiết cũng báo rằng các kích thước của nó quá nhỏ (`Dimensions X, Y, Z: Waarde te laag`), vì chi tiết kiểm tra ghi chiều dài và chiều rộng chưa biết của nó là số không.

### Công việc mô phỏng

`export_sim_job` ghi sim job của một gá đặt vào một `directory` mới hoặc trống; cần có `setup` khi dự án có nhiều hơn một gá đặt. Đây là cùng một thao tác xuất như [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), nơi liệt kê các tệp và các trường hợp bị từ chối. Nó không thay đổi tài liệu nào.

### Thư viện dao và bảng dao của máy

`import_tool_library` và `export_tool_library` nhận các tệp `.camtools` gốc cũng như bảng dao `.csv` của Tormach PathPilot và thư viện `.TCM` của Hurco WinMax. Có thể truyền thêm `format` (`"auto"`, `"camtools"`, `"pathpilot"` hoặc `"hurco"`) và `units` (`"mm"` hoặc `"inch"`, mặc định là đơn vị của tài liệu đối với các bảng của hệ điều khiển). Việc xuất Hurco `.TCM` từ chối dao mà đầu kẹp dao của nó không khai báo chiều dài dao tính từ đường chuẩn trục chính (gauge length) (biên dạng được vẽ, thân khối được nhập, chồng cụm lắp ghép): hãy xuất dao như vậy sang `.camtools`. Xem [Dao và thư viện dao](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) để biết cách ánh xạ trường và các trường hợp bị từ chối.

### Chi tiết thành phần và cụm lắp ráp của dao

Dao gắn mảnh có thể được dựng từ các chi tiết: một đầu kẹp dao hoặc đầu nối, một thân dao có các ổ lắp mảnh cắt, và một mảnh cắt hợp kim thay được. `list_tool_components` liệt kê các chi tiết có sẵn, thư viện chi tiết của bạn và các chi tiết của tài liệu. Với `compatible_with`, lệnh chỉ giữ lại những chi tiết lắp ghép được với một chi tiết cho trước, ví dụ các thân dao nhận một mảnh cắt nào đó. `set_tool_assembly` xếp chồng các chi tiết của tài liệu lên một dao, và đường kính, bán kính góc cùng thân đầu kẹp dao của dao đó được suy ra từ chồng chi tiết này. `get_tool_assembly` đọc lại chồng chi tiết. `upsert_tool_component` sửa một chi tiết dùng chung, và mọi dao dựng từ chi tiết đó đều thay đổi trong cùng một bước hoàn tác. `set_tool_component_mesh` gán cho một chi tiết phần thân lấy từ tệp STEP, STL hoặc OBJ, được định vị theo hệ tọa độ lắp của nó, giống như đối với thân của trục chính hoặc của máy tiện. `edit_user_holder` sửa một đầu kẹp dao theo hình dạng của nó (côn, kẹp, lỗ lắp chuôi dao, chiều dài tính từ đường chuẩn trục chính, phần mũi và đường kính lớn nhất), giống như biểu mẫu đầu kẹp dao, trong một bước hoàn tác. `sync_tool_component` đưa bản trong thư viện của một chi tiết vào tài liệu. `save_library_component` và `delete_library_component` thay đổi tệp thư viện chi tiết của bạn. Đây là các thao tác sửa tệp và không hoàn tác được. Các chi tiết có sẵn chỉ đọc được.

### Tạo đường chạy dao trong nền và hủy

Ở chế độ **Headless** (`camcraft-cli mcp`), `generate` chạy trên một luồng xử lý nền (với `generate {}` không nêu tên, mỗi lần một nguyên công theo thứ tự chương trình, bỏ qua những nguyên công đã cập nhật hoặc đã bị xóa trước khi đến lượt). Chế độ gắn kèm (`--connect`) vẫn chạy đồng bộ.

Một nguyên công bị từ chối không làm dừng lệnh `generate` không nêu tên: mọi nguyên công phía sau vẫn được tạo, và mỗi lần tạo là một bước thật, hoàn tác được, giống như trong ứng dụng. Sau đó lệnh gọi trả lời bằng một lỗi nêu tên từng nguyên công bị từ chối, mỗi nguyên công một dòng theo thứ tự chương trình, và một dòng cuối `generated: A, B` gồm các nguyên công mà lệnh đã tạo được. Lệnh `generate` có nêu tên sẽ tạo lại các nguyên công được nêu, bất kể trạng thái của chúng. `cam.generate()` trong tập lệnh cũng hoạt động như vậy. Để dựng lại mọi nguyên công, dù đã cập nhật hay chưa, xem [Tạo lại tất cả](@/guide/automate/mcp-regenerate-all.md).

Trong khi một tiến trình nền của `generate` đang chạy ở chế độ headless:

- Các lệnh gọi khác được trả lời ngay trên luồng của phiên, nên các phản hồi JSON-RPC có thể đến không theo thứ tự yêu cầu (đối chiếu theo `id`).
- `get_job` đọc ngay tài liệu đang mở và báo trạng thái hiện tại của nguyên công (`"never"` hoặc `"stale"`) cho đến khi tiến trình nền chạy xong và đưa đường chạy dao vào tài liệu (`"ok"`).
- `save_project` trả lời ngay và ghi tài liệu đúng theo hiện trạng, không gồm đường chạy dao chưa được đưa vào (các quy tắc thông thường về chỉ đọc và `overwrite` đối với tệp đã cũ vẫn áp dụng).
- Lệnh `generate` thứ hai bị từ chối khi đang có một tiến trình nền hoạt động, kể cả khi một tiến trình nền đã bị hủy vẫn đang dừng lại (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` và `new_document` bị từ chối khi một tiến trình nền đang chạy (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Được phép sửa hoặc hoàn tác nguyên công đích trong khi tiến trình nền của nó đang chạy, nhưng khi tiến trình nền chạy xong, CamCraft kiểm tra xem nguyên công và đường chạy dao lưu đệm có còn khớp với những gì đã được chuẩn bị hay không; nếu chúng đã thay đổi, kết quả bị loại bỏ và `generate` trả lời bằng một lỗi (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Xóa nguyên công đích trong khi tiến trình nền của nó đang chạy (`delete_operation`, `undo` thao tác thêm nguyên công đó, hoặc đổi tên) sẽ làm dừng việc tạo. Lệnh gọi đã xóa nguyên công được trả lời trước. Sau đó `generate` trả lời ngay bằng một lỗi (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), kèm một dòng `not generated: A, B` cho các nguyên công đang xếp hàng mà nó bỏ lại. Tiến trình nền bị hủy như mô tả bên dưới và giải phóng suất chạy của nó khi đến điểm hủy kế tiếp.
- Gửi thông báo JSON-RPC `notifications/cancelled` kèm `{ "requestId": <id> }` sẽ hủy lệnh `generate` headless tương ứng: các nguyên công còn đang xếp hàng bị xóa khỏi hàng, không có phản hồi nào được gửi cho thông báo hoặc cho ID yêu cầu đã hủy, và mọi kết quả đang xử lý dở bị bỏ đi mà không đụng đến tài liệu hay lịch sử hoàn tác. Các bộ tạo đường chạy dao có hỗ trợ sẽ chủ động kiểm tra yêu cầu hủy để dừng sớm và giải phóng suất chạy của tiến trình nền: chuỗi mức của phay hốc 3D Pocket và các vòng waterline ở mỗi mức Z, họ raster (Parallel, Scallop, Blend và Swarf) ở đường kế tiếp, Morph loft ở mức kế tiếp, các lượt chạy dao Pencil và Corner ở cạnh hoặc đoạn chạy kế tiếp, phép kiểm tra chuôi dao và đầu kẹp dao của bộ kiểm chứng ở mỗi chiều cao cắt, và tại các ranh giới bắt đầu và post-rest của một công việc tạo đường chạy dao. Bộ tạo đã bị hủy không trả về đường chạy dao nào. Các kiểu lượt chạy dao khác hoàn tất bước hiện tại rồi mới giải phóng suất chạy, nên lệnh `generate` thứ hai có thể bị từ chối trong một lúc. Khi đầu vào chuẩn gặp EOF, máy chủ chờ tiến trình nền đang hoạt động và chưa bị hủy chạy xong và ghi phản hồi của nó rồi mới thoát.

### Xếp phôi trên tấm

`nest_sheet` xếp các chi tiết 2D lên các tấm hình chữ nhật và trả lời bằng bố cục dưới dạng một đề xuất không lưu trạng thái: vị trí đặt trên từng tấm, các số lượng và tỷ lệ sử dụng, cùng các chi tiết chưa được đặt kèm lý do của bộ giải. Mỗi vị trí đặt cho biết `tx`, `ty`, `angle_deg` và `mirrored`. Áp dụng chúng theo thứ tự sau: lấy đối xứng X (`x` thành `-x`) khi `mirrored` được đặt, sau đó xoay ngược chiều kim đồng hồ quanh gốc tọa độ của chi tiết một góc `angle_deg`, rồi dịch chuyển theo `tx` và `ty`. Với chi tiết được lấy đối xứng ở 90 hoặc 270 degrees, thứ tự khác sẽ cho vị trí khác.

## Phiên làm việc mẫu

Mỗi lệnh gọi là một `tools/call`; các câu trả lời bên dưới đã được rút gọn.

1. `import_model { "path": "bracket.step" }` - mô hình được thêm vào tài liệu.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - phôi cho gá đặt đang hoạt động. Phôi hộp hoặc trụ giữ nguyên vị trí của phôi hộp hoặc trụ trong gá đặt (ví dụ sau `fit_stock`); đưa `origin` ([x, y, z], mm) để đặt vị trí cho phôi. Gá đặt chưa có phôi, hoặc có phôi lấy từ mô hình, thì phôi mới bắt đầu tại gốc tọa độ. Phôi lấy từ mô hình nằm ngay trên mô hình của nó và không chấp nhận `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - dao được đưa vào tài liệu.
4. `list_operation_types {}`, sau đó `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - một nguyên công được khởi tạo với các giá trị mặc định của loại đó. Nguyên công này chưa được tạo đường chạy dao.
5. `generate {}` - tạo đường chạy dao cho mọi nguyên công chưa cập nhật.
6. `verify {}` - các phát hiện theo từng nguyên công và cổng kiểm soát post ở cấp chương trình; `"ok"` chỉ đúng khi một tệp post sẽ được ghi ra.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - tên các tệp đã ghi, hoặc các lý do từ chối.
8. `undo {}` - hoàn lại thay đổi gần nhất nếu kết quả không như bạn muốn.

## Bảng AI Chat

Cửa sổ có một ngăn gắn cạnh để trò chuyện với mô hình AI mà không cần rời ứng dụng. Mở ngăn này từ **View > Panels > AI Chat**; nó mở bên cạnh Properties. Nó gọi cùng các công cụ MCP như một tác tử bên ngoài, nên mỗi chỉnh sửa đều là một lệnh hoàn tác được với cùng các bước kiểm tra.

Những gì ngăn này cung cấp:

- **Provider** và **Model**. Các nhà cung cấp là Anthropic (Cloud), OpenAI (các mô hình ChatGPT), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON và Local Q&A (Read-Only). **Choose model** liệt kê các mô hình của nhà cung cấp. Các dòng bên dưới cho biết nhà cung cấp chạy ở đâu và mô hình làm được gì.
- **Offline only** từ chối mọi cấu hình đặt sẵn dùng đám mây trước khi bất cứ thứ gì được gửi đi.
- **Attach selection** gửi phần bạn đang chọn kèm theo câu lệnh nhắc. Tùy chọn này tắt cho đến khi bạn đánh dấu chọn. **Attach screenshot** bị vô hiệu hóa: ngăn thông báo rằng không chụp được ảnh màn hình khung nhìn.
- Một ô **Prompt** có **Send** và **Cancel**. Mỗi công cụ mà mô hình gọi hiện thành một thẻ kèm trạng thái của nó.
- Mô hình có công cụ sẽ chạy trực tiếp phần lớn các công cụ đó, nhưng hỏi trước đối với công cụ post, xóa thứ gì đó (mọi công cụ `delete_`), thay thế tài liệu, đọc hoặc ghi tệp (mọi lệnh gọi có `path` hoặc `output`), hoặc thay đổi máy, post, trunnion, công việc trên tấm, chế độ chi tiết trên trục chính hoặc định mức của gá kẹp. Ví dụ: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** và **load_machine**. Mô hình cục bộ không có công cụ, và **Local Prompt-JSON**, hỏi trước mọi công cụ làm thay đổi tài liệu. **Local Q&A (Read-Only)** không chạy công cụ nào và hiện một biểu ngữ. Lời nhắc hiện **Confirmation required**, công cụ và các đối số của nó, kèm **Allow** và **Deny**. Deny báo cho mô hình biết người dùng đã từ chối.
- **Undo Turn** hoàn lại tất cả thay đổi của một lượt trò chuyện chỉ bằng một lần nhấp. Nút này bị vô hiệu hóa, và từ chối thực hiện, khi bạn đã chỉnh sửa bằng tay sau đó.

Ngăn gốc trên máy tính kết nối với các nhà cung cấp đám mây và Ollama cục bộ. Khóa được lấy từ biến môi trường trước, hoặc từ kho khóa của hệ điều hành thông qua **Set API key...** trong bảng. Tất cả cấu hình đặt sẵn cục bộ của bảng đều dùng Ollama, và bảng không có trường nhập điểm cuối (endpoint). Xem [Dùng AI với CamCraft](@/guide/automate/ai.md) để biết cách thiết lập nhà cung cấp, các ứng dụng khách bên ngoài, các giới hạn hiện tại và bốn tác vụ CAM có lời giải từng bước.

## Hoàn tác và làm lại

Mỗi công cụ làm thay đổi dữ liệu là một bước hoàn tác, và `undo` / `redo` đi theo cùng một lịch sử như Ctrl+Z / Ctrl+Y. Ở chế độ gắn kèm, đó là lịch sử của cửa sổ đang mở, nên bạn có thể hoàn tác bằng tay một bước của tác tử, và tác tử có thể hoàn tác bước của bạn.

## Từ chối

Công cụ không thể làm điều được yêu cầu sẽ trả lời bằng một lỗi nêu tên công cụ và lý do, ví dụ `edit_operation: ...`, và tài liệu không thay đổi. Đối số mà công cụ không biết sẽ bị từ chối chứ không bị bỏ qua, nên một lỗi gõ không bao giờ bị hiểu là "done" (đã xong). Các lý do mà cửa sổ đưa ra cũng áp dụng ở đây: xem [Đọc thông báo từ chối](@/guide/reference/refusals.md). Lỗi nội bộ bất ngờ được bắt lại và báo dưới dạng một lần từ chối; nó không làm kết thúc phiên.

`save_project` ghi đè lên tệp được mở hoặc lưu gần nhất sẽ bị từ chối khi tệp đó trên đĩa đã thay đổi sau khi phiên mở hoặc lưu nó. Ví dụ, một cửa sổ CamCraft thứ hai, một `git pull` hoặc một đồng nghiệp trong thư mục dùng chung đã ghi vào tệp. Lỗi nêu tên tệp. Hãy lưu vào một đường dẫn khác, hoặc gọi lại công cụ với `overwrite: true` để thay thế tệp. Trong cửa sổ, Save hiện lời nhắc cho cùng trường hợp này.

Một số chỉnh sửa vẫn thành công nhưng có trường `warning` ở cấp cao nhất, thay vì bị từ chối. Với nguyên công phay hốc **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` và `set_operation_area` kèm theo `"warning"` khi dao không có vị trí nào nằm trong đúng vùng mà `generate` sẽ cắt (sau khi trừ bán kính dao và `stock_to_leave`), để cảnh báo rằng `generate` sẽ từ chối vùng đó vì hẹp hơn dao. Ngược lại, một lệnh `edit_operation` trên **Slot** làm thay đổi `width`, `stock_to_leave` hoặc `floor_radius` khiến dao rộng hơn `width - 2 * stock_to_leave` thì bị từ chối hoàn toàn và tài liệu được giữ nguyên.

## An toàn

Tác tử phải tuân theo cùng các quy tắc như bạn. `verify` báo cáo những gì sẽ chặn việc hậu xử lý, còn `post` từ chối và nêu lý do khi một nguyên công đã lỗi thời, khi các kiểm tra riêng của một nguyên công phát hiện điều không an toàn, khi mô phỏng phát hiện lẹm dao, hoặc khi vượt quá một giới hạn của máy. Tác tử không có cách nào bỏ qua các kiểm tra này. Chương trình đã xuất vẫn phải được chạy kiểm chứng theo cách thông thường: xem lại trong trình xem mã G, và chạy kiểm chứng trên máy (chạy thử không cắt vào phôi, chạy từng dòng lệnh, giảm phần trăm điều chỉnh tốc độ tiến dao) trước khi cắt vật liệu. Xem [Hậu xử lý](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Kiểm tra đầu tiên

Trước tiên, hãy kiểm tra trạng thái máy chủ CamCraft và danh sách công cụ trên ứng dụng khách. Việc liệt kê công cụ (`tools/list`) không cần yêu cầu đến mô hình hay lệnh gọi nhà cung cấp trả phí. Nếu bạn dùng câu lệnh nhắc cho tác tử, nhà cung cấp của tác tử có thể tính phí cuộc hội thoại đó:

> Chỉ dùng máy chủ CamCraft. Liệt kê các công cụ của nó, sau đó gọi `list_operation_types` với `{}`. Báo cáo các loại nguyên công hiện có. Không nhập, chỉnh sửa, tạo đường chạy dao, lưu hay xuất mã G bất cứ thứ gì.

Thành công nghĩa là có danh sách công cụ không rỗng và một kết quả gồm các loại nguyên công, tham số và giá trị mặc định, chứ không chỉ là mô hình nói rằng nó đã kết nối. Ở chế độ gắn kèm, hãy gọi thêm `get_job` và so sánh thiết lập gá đặt trong đó với cửa sổ đang mở. Thao tác này chỉ đọc. Ở chế độ không giao diện, một công việc độc lập trống là bình thường. Cả hai phép kiểm tra đều không chứng minh rằng một chương trình gia công là an toàn. Nếu thất bại, hãy đọc [Chẩn đoán kết nối](#connection-diagnostics) trước khi yêu cầu bất kỳ chỉnh sửa nào.

---

**Đề xuất thay đổi:** [sửa bản dịch](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28vi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) hoặc [sửa văn bản tiếng Anh](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28vi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=vi&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

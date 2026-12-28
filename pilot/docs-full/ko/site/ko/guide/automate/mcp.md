+++
title = "AI 에이전트(MCP)"
description = "AI 에이전트가 CamCraft를 조작하게 하십시오: 설정, 실행 모드, 도구, 실행 취소, 안전."
weight = 2
aliases = ["guide/mcp/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

CamCraft에는 [Model Context Protocol](https://modelcontextprotocol.io)(MCP) 서버가 포함되어 있습니다. 이 서버에 연결된 AI 에이전트는 창에서 직접 하는 것과 같은 방식으로 CAM 가공 작업 전체를 구성할 수 있습니다. 모델을 가져오고, 소재를 설정하고, 공구와 작업을 추가하고, 툴패스를 생성하고, 이를 검증하고, 포스트 프로세서로 NC 프로그램을 출력하고, 자신이 한 일을 실행 취소할 수 있습니다. 에이전트가 하는 모든 변경은 창에서 사용하는 것과 동일한 실행 취소 가능 명령을 실행하므로, 검사와 실행 취소 기록이 똑같이 동작합니다.

## 서버 시작하기

서버는 명령줄 도구의 일부입니다:

```
camcraft-cli mcp
```

서버는 표준 입력과 표준 출력을 통해 JSON-RPC 2.0으로 통신하며 한 줄에 메시지 하나를 주고받으므로(MCP stdio 전송), stdout에는 그 밖의 어떤 것도 출력되지 않습니다. 보통은 직접 실행하지 않습니다. MCP 클라이언트가 자식 프로세스로 시작하여 서버와 통신합니다.

### 실행 모드

| 모드 | 시작 방법 | 에이전트가 조작하는 대상 |
|---|---|---|
| **Headless** | `camcraft-cli mcp` | 서버가 메모리에 보관하는 문서 하나. 창은 없습니다. |
| **열려 있는 앱에 연결** | `camcraft-ui --mcp-port <port>`로 앱을 시작하고(또는 `CAMCRAFT_MCP_PORT`를 설정하고), 그런 다음 클라이언트가 `camcraft-cli mcp --connect 127.0.0.1:<port>`를 실행합니다 | 열려 있는 창의 문서를 실시간으로 조작합니다. 에이전트가 작업하는 것을 지켜볼 수 있으며, 에이전트의 각 단계는 창의 실행 취소 기록에 남습니다. |

연결 모드는 요청하지 않으면 꺼져 있습니다. 앱은 루프백 주소(127.0.0.1)에서만 수신 대기하고, 한 번에 클라이언트 하나만 처리하며, 기본적으로 300초 동안 완전한 줄을 보내지 않는 클라이언트의 연결을 끊습니다. 활성 `--mcp-port` 세션도 다른 클라이언트가 연결을 기다리고 있으면 30분 후(`--mcp-idle-timeout` 값이 더 길면 그 시간 후)에 자리를 내줍니다. 메시지를 보낸 후 정상적으로 연결을 닫은 대기 중인 클라이언트는 여전히 대기 중인 것으로 간주합니다. TCP는 정상 종료와 응답을 기다리는 쓰기 측 반종료(half-close)를 구별할 수 없기 때문입니다. 포트 `0`을 지정하면 비어 있는 포트를 선택합니다.

유휴 허용 시간을 늘리려면 `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800`처럼 설정하십시오. `CAMCRAFT_MCP_IDLE_TIMEOUT`도 같은 값을 지정하며, 둘 다 있으면 옵션이 우선합니다. 64비트 부호 없는 정수 범위에 들어가는, 음수가 아닌 정수 초 값을 사용하십시오. `0`은 UI 링크에서 인증한 후를 포함하여 유휴 만료를 비활성화하고, 30분 세션 양보도 비활성화합니다. 환경 변수가 비어 있으면 기본값을 사용합니다. 잘못된 값이면 오류 이름이 표시되고 시작이 중단됩니다. UI 링크에서는 여전히 다섯 초 이내에 유효한 hello가 필요합니다. 줄 길이 제한, 클라이언트 하나만의 점유, 종료 동작은 그대로입니다. 이 옵션은 stdio 브리지가 아니라 앱에 설정하십시오. 앱이 연결을 닫아도 브리지는 자동으로 다시 연결하지 않습니다.

<a id="setting-up-an-mcp-client"></a>

### MCP 클라이언트 설정하기

클라이언트에서 **로컬 stdio** 서버를 사용하십시오. 클라이언트가 `camcraft-cli`를 시작합니다. 앱의 TCP 주소를 HTTP 또는 SSE URL로 입력하지 마십시오. 연결 모드에서도 CLI를 stdio 브리지로 사용합니다.

이 안내는 v0.26.0 이후의 CamCraft 소스와 링크된 클라이언트 문서를 기준으로 확인했습니다. 클라이언트의 메뉴는 바뀔 수 있습니다.

#### 설치된 실행 파일 찾기

클라이언트의 PATH에 의존하는 명령 이름만 쓰지 말고 전체 경로를 사용하십시오. 에셋을 포함한 설치 전체를 그대로 유지하십시오.

| OS 및 설치 방식 | CLI 경로 | 연결 모드용 앱 경로 |
|---|---|---|
| macOS, 앱을 `/Applications`로 옮긴 경우 | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows 설치 프로그램, 기본 사용자별 폴더 | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows 포터블 zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB 또는 RPM | `/usr/lib/camcraft/camcraft-cli` (`/usr/bin/camcraft-cli` 래퍼로도 실행 가능) | `/usr/lib/camcraft/camcraft-ui` (`/usr/bin/camcraft` 래퍼로도 실행 가능) |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS에서는 앱 위치가 다르면 경로의 앞부분이 달라집니다. Windows 설치 프로그램은 기본적으로 사용자별로 설치합니다. **all users** 모드에서는 대신 `%ProgramFiles%\camcraft`를 제안합니다. 두 폴더 모두 변경할 수 있습니다. 바로 가기의 대상에 있는 실제 폴더를 사용하십시오. `%LOCALAPPDATA%` 또는 `%ProgramFiles%`는 클라이언트 항목에 넣기 전에 전체 경로로 바꿔 쓰십시오. 이 표의 약식 표기는 모든 클라이언트에서 통용되는 변수가 아닙니다. 포터블 압축 파일은 어디에나 풀 수 있습니다. AppImage, Flatpak 또는 Snap은 해당 패키지의 실행 방식을 사용하십시오. 그 내부 실행 파일의 경로가 tarball의 경로와 같다고 가정하지 마십시오.

Windows와 Linux의 폴더에는 실행 파일 옆에 `assets/posts`와 `assets/machines`가 있어야 합니다. macOS 번들은 이를 `Contents/Resources/assets` 아래에 보관합니다. 설치된 실행 파일을 가리키는 심볼릭 링크는 v0.25.0부터 지원됩니다. 바이너리만 **복사**한 것은 설치가 아닙니다. 복사본은 이 에셋을 찾지 못합니다. 바이너리를 해당 폴더 밖으로 옮기지 마십시오.

아래 예시는 macOS 경로를 사용합니다. 사용하기 전에 실제 설치 경로로 바꾸십시오. JSON에서는 Windows 백슬래시를 이스케이프해야 합니다. 예: `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. TOML에서는 `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` 같은 리터럴 문자열은 백슬래시를 두 번 쓸 필요가 없습니다. JSON 또는 TOML의 명령 값 안에 셸 따옴표를 넣지 마십시오.

#### 헤드리스 또는 연결 모드 선택하기

| 클라이언트 | 헤드리스 구성 | 연결 모드 구성 |
|---|---|---|
| Claude Code | 아래와 같이 마지막 인수를 `mcp`로 지정한 `claude mcp add` | 같은 명령에 `mcp --connect 127.0.0.1:7777` 사용 |
| Claude Desktop | `mcpServers.camcraft` JSON, `args: ["mcp"]` | 같은 항목에 `args: ["mcp", "--connect", "127.0.0.1:7777"]` 사용 |
| Codex | `[mcp_servers.camcraft]` TOML, `args = ["mcp"]` | 같은 테이블에 `args = ["mcp", "--connect", "127.0.0.1:7777"]` 사용 |
| Cursor | `mcpServers.camcraft` stdio JSON, `args: ["mcp"]` | 같은 항목에 `args: ["mcp", "--connect", "127.0.0.1:7777"]` 사용 |

**연결** 모드에서는 설치된 앱을 먼저 시작하십시오. macOS 터미널에서:

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linux에서는 같은 방식으로 설치된 앱의 전체 경로를 따옴표로 묶으십시오. Windows PowerShell에서는 호출 연산자와 실제 경로를 사용하십시오. 예:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

이 앱을 열어 두십시오. 클라이언트 구성에 같은 포트를 사용하십시오. 연결 모드로 접속한 다른 클라이언트는 연결을 해제하십시오. 앱은 한 번에 하나만 처리합니다. 포트 `0`의 경우에는 앱 로그에서 선택된 포트를 확인하여 아래의 `7777` 대신 사용하십시오. 헤드리스 모드는 앱이 필요 없으며 열려 있는 창의 문서나 실행 취소 기록을 공유하지 않습니다. 각 헤드리스 프로세스는 자체 문서를 메모리에 보유합니다. 프로세스가 종료된 뒤에도 이후의 편집 내용을 유지해야 한다면 프로젝트를 명시적으로 저장하십시오.

#### Claude Code

쉘에서 다음 명령 중 **하나**를 실행하십시오. `--` 앞의 옵션은 Claude Code에 속하고, 그 뒤의 명령과 인수는 CamCraft에 속합니다. 사용자 범위는 항목을 `~/.claude.json`에 저장하며 모든 프로젝트에 적용됩니다.

헤드리스:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

연결 모드:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windows에서는 따옴표로 묶은 Windows 실행 파일 경로로 같은 명령을 사용하십시오. 그 경로 앞에 `&`를 붙이지 마십시오. 이 경로는 PowerShell이 아니라 Claude Code가 실행합니다. 모드를 전환하려면 `claude mcp remove --scope user camcraft`로 기존 항목을 제거한 다음 다른 형식을 추가하십시오. 새 Claude Code 세션을 시작하십시오. 연결 상태와 도구 권한을 확인하려면 `claude mcp get camcraft` 또는 `/mcp`를 사용하십시오. [Claude Code MCP 참조 문서](https://code.claude.com/docs/en/mcp)를 참조하십시오.

#### Claude Desktop

**Settings > Developer > Edit Config**를 여십시오. `camcraft` 항목을 기존 `mcpServers` 객체에 병합하고, 다른 서버는 그대로 두십시오.

| OS | 구성 파일 |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

헤드리스:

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

연결 모드(앱의 리스너를 시작한 후):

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

저장하고 Claude Desktop을 완전히 종료한 다음 다시 여십시오. **Connectors**에서 CamCraft 도구를 확인하십시오. CamCraft 자체에는 Node.js나 `npx` 래퍼가 필요하지 않습니다. 공식 [로컬 서버 설정 안내서](https://modelcontextprotocol.io/docs/develop/connect-local-servers)를 참조하십시오.

#### Codex

**하나**의 테이블을 `~/.codex/config.toml`(또는 사용자 지정 `CODEX_HOME` 아래의 구성)에 병합하십시오. 같은 테이블을 두 번 선언하지 마십시오. 신뢰할 수 있는 프로젝트의 `.codex/config.toml`에도 이 항목을 둘 수 있습니다.

헤드리스:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

연결 모드:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

새 Codex 세션을 시작하십시오. `codex mcp list`는 등록된 서버를 표시합니다. 사용 가능한 도구를 확인하려면 터미널 클라이언트에서 `/mcp`를 사용하십시오. [Codex MCP 참조 문서](https://developers.openai.com/codex/mcp)를 참조하십시오.

#### Cursor

프로젝트에서는 `.cursor/mcp.json`을 사용하고, 이 컴퓨터의 모든 프로젝트에 적용하려면 `~/.cursor/mcp.json`을 사용하십시오. 서버를 기존 객체에 병합하십시오. 이는 로컬 편집기/CLI 설정이며, 호스팅되는 Cloud Agent 설정이 아닙니다.

헤드리스:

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

연결 모드:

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

파일을 저장하십시오. Cursor의 MCP 설정에서 서버를 확인하고 활성화한 다음, 필요하면 다시 연결하십시오. 첫 확인 중에는 도구 승인을 켜 두십시오. [Cursor MCP 참조 문서](https://cursor.com/docs/context/mcp)를 참조하십시오.

<a id="connection-diagnostics"></a>

#### 연결 진단

| 증상 | 확인 사항 및 조치 |
|---|---|
| 실행 파일을 찾을 수 없음, `ENOENT` 또는 프로세스가 시작되지 않음 | 클라이언트 환경에서 전체 경로를 확인하십시오. 공백은 하나의 명령 문자열 안에 두십시오. Windows에서는 `camcraft-cli.exe`를 사용하십시오. 터미널의 PATH는 데스크톱 클라이언트의 PATH와 다를 수 있습니다. |
| `no posts folder found` 또는 `no machines folder found` | 전체 패키지를 복원하십시오. 복사한 바이너리가 아니라 설치된 실행 파일이나 심볼릭 링크를 사용하십시오. 도구 목록이 정상적으로 표시된다는 것만으로는 포스트 프로세서 자산이 있다는 증거가 되지 않습니다. |
| `camcraft-cli: mcp --connect ...`에서 연결 거부를 보고함 | 먼저 `--mcp-port 7777` 옵션으로 앱을 시작하십시오. 포트를 일치시키십시오. HTTP/SSE를 구성하지 마십시오. |
| 연결 모드 클라이언트가 대기하거나 연결이 끊김 | 다른 클라이언트의 연결을 해제하십시오. 오 분의 유휴 시간 초과 후에 다시 연결하십시오. 앱 로그와 클라이언트의 MCP 로그를 확인하십시오. |
| 구성 편집 후 도구가 없음 | JSON/TOML 구문을 확인하고, 클라이언트를 다시 시작하거나 다시 연결한 다음, 서버 상태와 권한을 확인하십시오. |
| 도구가 파일 경로를 거부함 | 메시지에 명시된 이유를 읽으십시오. 서버를 실행하는 컴퓨터의 절대 경로를 사용하십시오. 접근 권한과 도구의 제한 사항을 확인하십시오. 실행 중인 앱에 대한 `open_project` 및 `new_document` 호출은 열려 있는 문서를 교체하는 것을 거부합니다. 앱에서 File > Open 또는 File > New를 사용하십시오. 테스트를 통과시키려고 거부 조건을 완화하지 마십시오. |

## 에이전트가 할 수 있는 일

일반적인 순서는 `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`입니다. 클라이언트의 첫 메시지에 대한 서버의 응답에도 같은 내용이 있으며, `get_job`은 언제든지 전체 문서를 반환합니다. 현재 기준이 되는 도구 목록은 클라이언트의 `tools/list` 호출이 반환하는 내용입니다. 아래 그룹은 현재 `main`에 있는 도구입니다.

| 영역 | 도구 |
|---|---|
| 문서 및 기록 | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| 도움말 | `list_tips` |
| 모델, 모델 그룹 및 공유 지오메트리 | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF 및 SVG 프로파일 | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| 각인 텍스트 | `insert_text` |
| 빠른 작업(치수로 만드는 형상) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| 윤곽 글꼴 텍스트(닫힌 형상) | `insert_outline_text` |
| 셋업 및 공작물 좌표계 오프셋 | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| 고정구 및 공작물 고정 | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| 공구 및 공구 홀더 | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| 재질 및 절삭 데이터 | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| 셋업 시트 | `export_setup_sheet_pdf` |
| 시뮬레이션 작업 | `export_sim_job` |
| 공구 바디 및 번호 | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| 공구 구성 요소 및 어셈블리 | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| 작업 | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| 패턴 폴더 | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| 수치로 만드는 구멍 패턴(모델 없음) | `add_hole_pattern` |
| 시트 네스팅(상태를 저장하지 않는 레이아웃) | `nest_sheet` |
| 선택한 구멍 하나를 구멍 목록에 추가하거나 목록에서 제거 | `add_picked_hole`, `remove_picked_hole` |
| 선택한 평평한 면 하나로 평면 기반 작업의 경사 평면(3+2) 설정 | `set_tilt_from_face` |
| 지오메트리 선택 | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| 생성, 검증, 포스트 프로세서 실행 | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie 공칭 검사 | `create_agie_inspection`, `export_agie_inspection` |
| 프로브 측정값 가져오기 | `import_probe_results` |

문서 탭 도구는 연결된 실행 중인 창에서만 작동합니다. `list_documents`는 고정된 ID를 반환하고 활성 탭을 식별합니다. `activate_document`와 `close_document`는 포스트 프로세서가 실행 중이거나 중지하는 중일 때에는 거부합니다. 다른 MCP 도구는 활성 탭을 대상으로 합니다. GUI에서 탭을 전환해도 에이전트에는 전달되지 않습니다. 보류된 작업은 해당 탭이 다시 활성화될 때까지 기다립니다.

공유 지오메트리는 이름이 지정된 선택 목록으로, 앞으로 작업에서 공유할 수 있게 됩니다. 아직은 작업을 여기에 연결할 수 없습니다. `create_shared_geometry`는 `picks`(부품 모델 또는 DXF 프로파일의 `list_features` ID이며, 완전히 중복된 항목은 제외됨)와 선택 사항인 라벨을 받고, 지오메트리에 고정된 `GeometryN` 키를 부여합니다. 이름 변경 도구와 삭제 도구는 키 또는 라벨을 받습니다. 이름을 변경해도 키와 선택 항목은 유지됩니다. 삭제는 어떤 모델도 건드리지 않으며, 실행 취소하면 선택 항목이 복원됩니다. 각 변경은 실행 취소 한 단계이며, 잘못된 선택, 비어 있거나 이미 사용 중인 라벨, 알 수 없는 이름은 해당 항목의 이름을 밝히며 거부되고 아무것도 변경되지 않습니다. `list_shared_geometries`는 읽기 전용입니다. 공유 지오메트리는 프로젝트 파일에 저장됩니다. 공유 지오메트리가 포함된 프로젝트는 이전 빌드에서 열 수 없습니다.

`list_tips`는 도움말 팁을 데이터로 반환합니다. 읽기 전용이며 문서와 실행 취소 기록을 변경하지 않습니다. 같은 네 가지 팁이 창의 **Help > Tips**에 있으며, 시작 페이지에서는 일반 동작 아래에 팁 하나를 표시할 수 있습니다. 생성, 가져오기, AI 작업 또는 소재 사전 계산이 실행되는 동안에는 시작 페이지의 팁이 숨겨집니다. **Don't show again**은 사용자별 환경 설정에 저장되며, **Help > Tips**는 계속 사용할 수 있고 시작 페이지의 팁을 복원할 수 있습니다. **Show me**는 팁의 안내서 페이지를 엽니다.

`finish_setup_guide`는 한 번의 호출로 새 셋업을 만듭니다. 선택 사항인 `builtin` 또는 `path`로 셋업에 자체 기계를 지정하고, 선택 사항인 `post`(`list_posts`에 있는 내장 포스트 프로세서 이름)로 자체 포스트 프로세서를 지정합니다. `post`를 생략하면 문서의 포스트 프로세서를 따릅니다. 포스트 프로세서를 설정하는 호출은 포스트 프로세서를 변경할 때와 마찬가지로 먼저 확인을 요청합니다.

`list_operation_types`는 각 작업 종류의 매개변수와 그 유형 및 기본값을 반환합니다. `list_tool_catalog`와 `list_holder_library`는 에이전트가 추가할 수 있는 내장 공구와 공구 홀더를 반환합니다. `list_tool_catalog`는 필터를 받습니다: `kind`(예: `"drill"`), mm 단위의 `min_diameter` / `max_diameter` 범위, `query`(이름에 포함된 텍스트), 그리고 짧은 행을 위한 `compact: true`입니다. 전체 카탈로그는 AI 채팅 패널의 응답 길이 제한을 초과합니다.

`import_model`은 처음 가져올 때와 업데이트할 때 모두 `source`, 즉 모델이 연결된 파일의 `path`와 `sha256`를 응답합니다. SolidCraft `.sc` 및 `.solidcraft` 파일을 받습니다. 업데이트는 `changes`도 반환하고 모델의 작업을 오래된 상태로 만들며, 생성이나 포스트 프로세서 실행은 하지 않습니다. `set_model_link`는 AI Chat 패널이 로컬 모델에 보내는 핵심 도구 세트에 속합니다.

`turn_part`는 Setups 페이지의 회전 행과 같은 방식으로 셋업의 부품을 회전합니다. `deg`는 X, Y, Z를 중심으로 한 세 각도입니다. 부품은 모델링된 상태를 기준으로 해당 각도**까지** 회전하고, `by: true`를 지정하면 현재 놓인 위치에서 해당 각도**만큼** 회전합니다. `pivot`은 공작물 좌표계 원점에 있는 부품의 점을 유지하거나(`wcs_origin`, 기본값), 부품 경계의 중심을 제자리에 유지합니다(`part_centre`). `setup`은 셋업의 이름을 지정하며, 생략하면 활성 셋업을 사용합니다. 한 번의 호출은 실행 취소 한 단계입니다. 알 수 없는 셋업, 세 개의 숫자가 아닌 `deg`, 다른 pivot 값, 부품이 없는 셋업, 아무것도 바꾸지 않는 회전은 해당 항목의 이름을 밝히며 거부됩니다.

`add_operation`와 `edit_operation`는 `rest.source`에 `list_operation_types`가 나열하는 두 단어 `entered_tool` 또는 `previous_operations` 중 하나를 받습니다. `rest.previous_tool`처럼 rest 그룹에 없는 키는 여전히 해당 항목의 이름을 밝히며 거부됩니다.

`Drill` 작업에서 `top_z`는 드릴링 사이클의 R 평면입니다(급속 이송 이동이 끝나고 절삭 이송 이동이 시작되는 위치이며, 구멍 입구가 아닙니다). 새 `Drill` 작업의 `top_z` 기본값은 모델 윗면보다 2 mm 위입니다(`add_hole_pattern`의 경우에는 소재 윗면보다 2 mm 위). `top_z`를 구멍의 윗면에 설정해도 생성과 포스트 프로세서 실행은 되며, `R plane on hole top:` 안내가 함께 표시됩니다.

`Contour` 작업에서 `add_operation`와 `edit_operation`는 선택 사항인 `finish`(`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, 기본값 `0.25`, `1`, `0`)와 `finish_feed`(양수, mm/min)를 받습니다. `"finish": {}`를 전달하면 기본값으로 정삭 시퀀스가 활성화되고, `"finish": null`은 이를 제거하며, `"finish_feed": null`은 이송 속도 재지정을 지워 정삭 패스와 스프링 패스가 `feed`를 상속하게 합니다. 두 키 중 하나를 생략하면 그 키의 현재 값이 유지됩니다.

`add_accessory`는 소프트 조에 대해 아홉 가지 기성 크기 중 하나인 `preset`을 받습니다([공작물 고정](@/guide/set-up/workholding.md) 참조). `add_accessory`와 `set_accessory`는 소프트 조에 대해 `bolt_centres`, `screw`, `material`을 받으며, `null`은 볼트 중심 또는 나사를 지웁니다. 알 수 없는 프리셋, 다른 액세서리 종류에 지정한 `preset`, 알 수 없는 재질은 해당 항목의 이름을 밝히며 거부됩니다.

### 도구 참조 및 로컬 모델 프롬프트

`camcraft-cli mcp reference`는 모든 도구를 인수 및 전체 설명과 함께 Markdown 표로 출력합니다. `tools/list`와 같은 표를 읽으므로 내용이 뒤처지는 일이 없습니다. `camcraft-cli mcp prompt`는 로컬 모델(예: Ollama, LM Studio 또는 `llama-server`를 통해 실행)용 간결한 프롬프트를 출력합니다. 여기에는 작업 규칙과 그 뒤에 도구마다 한 줄씩이 담깁니다. AI Chat 패널의 Local Prompt-JSON 프리셋도 같은 규칙을 보냅니다.

### 정렬과 원점

`align_part_cylinder`는 `list_features`에서 얻은 원통 벽 `pick`을 받습니다. `target: "x"`, `"y"` 또는 `"z"`를 선택합니다(기본값 Z). 선택 항목인 `flip`은 축을 반전하고, `angle_deg`는 정렬된 부품을 그 축을 중심으로 회전합니다. 이 명령은 부품 정렬을 변경하며, 공작물 좌표계(WCS)는 변경하지 않습니다.

`place_setup_origin`은 공작물 좌표계(WCS)의 회전을 유지합니다. `source`를 `model_box` 또는 `stock_box`로 설정하고, `point: "corner"` 또는 `"centre"`를 함께 지정합니다. 원점을 피처 위에 놓으려면 `source: "vertex"`를 꼭짓점 `pick`과 함께 사용합니다. 두 도구 모두 이름으로 지정한 `setup`을 받으며, 생략하면 활성 셋업을 사용합니다. 각 변경은 실행 취소 한 단계입니다.

### 포스트 프로세서 옵션

`get_post_options {}`는 문서 옵션을 읽습니다. 이름으로 지정한 셋업의 최종 적용 옵션과 `follows_document` 상태를 읽으려면 `setup`을 지정합니다. `set_post_options`도 같은 방식으로 대상을 명시합니다. `setup`이 없으면 다른 셋업이 활성 상태이더라도 문서를 변경합니다. 생략한 필드는 현재 값을 유지합니다.

예를 들어 `set_post_options {"setup":"Finish","per_op":true}`는 Finish에 자체 옵션을 부여합니다. `set_post_options {"setup":"Finish","follow":true}`는 Finish가 다시 문서를 따르도록 되돌립니다. `follow: true`를 옵션 필드와 함께 사용하지 마십시오. 옵션에는 `skip_stops`, `per_op`, `threading`(`g32` 또는 `g76`), `end_units`(`leave`, `inch`, `mm`), `smoothing`, `between_setups`, `explain`이 있습니다. 허용되는 값은 `tools/list`를 읽어 확인하십시오.

`detect_holes`는 생성하지 않은 구멍을 `skipped` 필드에 보고합니다. 모든 구멍이 작업이 되었다고 가정하기 전에 이 필드를 읽으십시오. 거부된 Bore는 알림 없이 Drill로 대체되지 않습니다. `model`을 사용하면 각 구멍에 `floor` 값이 있습니다. 값은 `through`, `confirmed` 또는 `unresolved`(바닥면이 아니라 허공으로 빠져나가는 출구)입니다.

### 외부 NC 시뮬레이션

`simulate_gcode`는 로컬 stdio를 통한 헤드리스 MCP에서 사용할 수 있습니다. 서버의 작업 디렉터리 아래에 있는, 신뢰할 수 있는 로컬 UTF-8 일반 파일을 지정하십시오. 경로 검사는 신뢰할 수 있는 입력을 전제로 한 관례입니다. 검사와 열기 사이에 디렉터리 항목이 바뀔 수 있습니다. 파일은 16 MiB, 파서 한도는 이동 100,000개로 제한됩니다. 고정 사이클은 실행 전에 예상 전개량으로 계산됩니다. `path`와 함께, 첫 번째 동작의 작업 좌표계를 기준으로 한 실제 `initial_position_mm`를 `[X, Y, Z]` 형식으로 전달하십시오. 프로그램의 공구 번호를 문서의 공구에 연결하려면 `tool_map`을 사용합니다. 예: `{"7":"EM-0400-2FL"}`. 그 밖의 T 번호는 문서의 공구 번호를 사용합니다. 이름으로 셋업을 선택하려면 `setup`을 지정하고, 활성 셋업을 사용하려면 생략합니다. `dialect`의 기본값은 `rs274`입니다. 지원되는 밀링 ISO G코드 방언은 `tools/list`를 참조하십시오. PICOMAX Klartext는 이 도구의 지원 범위 밖입니다.

응답에는 구간 수와 이동 수, 샘플링한 소재, 그리고 셋업에 목표 형상이 있으면 편차가 포함됩니다. 검출 항목에는 가능한 경우 원본 줄 번호가 붙습니다. 프로그램 전체에 해당하는 문제와 참고 사항은 원본 줄이 없거나 수행할 수 없었던 검사를 설명합니다. 고정구는 `verify`에서와 같이 닫힌 메시로 판정하므로, 공구가 바이스의 틈새를 관통해 지나갈 수 있습니다. 닫힌 메시가 없는 고정구는 경계 상자로 판정합니다. 이 보고는 문서와 생성된 작업을 변경하지 않습니다.

### 포스트 프로세서 스크립트

`list_posts {}`는 내장 포스트 프로세서와 사용자 `.cps` 파일을 나열합니다. 각 행에는 지원하는 기계 종류, 프로그램 단위, 파일 확장자, 선언된 옵션이 표시됩니다. `select_post {"post":"Haas"}`는 문서의 포스트 프로세서를 실행 취소 한 단계로 선택합니다. 사용자 정의 스크립트는 `.cps` 경로를 지정하고, 기본값을 사용하려면 `null`을 지정합니다.

`preview_post`는 스크립트를 실행하고, 파일을 쓰지 않은 채 프로그램 텍스트를 반환합니다. `source` 또는 `path`, 그리고 `sample`(`Facing`, `Contour`, `Pocket`, `Drilling`)을 지정하십시오. 문서의 작업과 거기에 장착된 기계를 사용하려면 `sample`을 생략합니다. `machine`은 샘플에만 지정하십시오. 스크립트 오류가 나면 `ok: false`와 함께 오류가 난 줄 번호를 반환하며, 줄 번호는 하나부터 셉니다. `findings`는 `verify`의 검출 항목과 같은 형태로 경고를 제공합니다.

프로그램 게이트나 경고가 `post` 또는 `preview_post`를 거부하면, 응답은 텍스트를 그대로 유지하면서 구조화된 콘텐츠를 추가합니다. 추가되는 항목은 `reason`(같은 텍스트)과 `verify`의 검출 항목과 같은 형태의 `findings`입니다. 파일을 작성한 `post`는 자체 경고를 `findings`에 나열합니다.

`save_post_script {"file":"my-post","source":"..."}`는 `CAMCRAFT_POSTS` 아래, 또는 사용자 데이터 폴더의 `camcraft/posts` 아래에 저장합니다. 경로 없는 파일 이름만 지정하십시오. 기존 파일을 바꾸려면 `"overwrite": true`를 사용합니다. 실행 중인 앱은 포스트 프로세서를 저장하거나 선택하기 전에 확인을 요청합니다. 저장을 허용하려면 헤드리스 서버(`camcraft-cli mcp`)를 `--allow-post-save` 옵션으로 시작하십시오.

`get_readback {}`는 파일을 쓰지 않고 문서에 장착된 포스트 프로세서를 실행합니다. 지원되는 좌표 프레임에서 내장 Heidenhain Klartext 포스트 프로세서가 출력한 프로그램 하나를 검사할 수 있습니다. 참고용 보고서는 `verdict`, `blocks_post`, `findings`, 그리고 생략된 검출 항목 수(`more`)를 제공합니다. 각 검출 항목에는 규칙, 심각도, 프로그램 줄 또는 `null`, 메시지가 있습니다. 지원되지 않는 출력이면 판정은 `not-checked`이며 보고서에 그 이유가 표시됩니다. 포스트 프로세서가 프로그램을 거부하면 도구는 그 거부를 반환합니다. `post` 응답에는 작성한 프로그램에 대한 `readback` 보고서가 포함되며, 포스트 프로세서를 재지정하여 사용한 경우에도 마찬가지입니다.

<a id="agie-nominal-inspection"></a>

### Agie 공칭 검사

활성 셋업에 Classic 2S 템플릿을 장착합니다. DXF를 10 mm 기준 상자의 윗면에 배치하고, 그 윗면에 공작물 Z 원점을 설정합니다. `list_features`를 사용하여 닫힌 체인을 식별합니다. 체인의 ID, 도면 이름, 작업 이름, 0.25 mm 와이어 공구, 3 mm 구멍의 중심을 `create_agie_inspection`에 전달합니다. 시작 좌표는 밀리미터 단위의 월드 XY입니다. 이 작업에는 가공 조건이 없으며, 저장했다가 다시 열 수 있습니다.

저장한 작업 이름과 새 디렉터리를 지정하여 `export_agie_inspection`을 호출합니다. 디렉터리 이름의 마지막 부분이 대문자 DOS 파일 이름(확장자 제외)이 됩니다. CLI에서 같은 기능은 `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`입니다. 데스크톱의 생성 양식은 **Setup → Post → Agie nominal inspection**에 있습니다. **Export Agie inspection setup**을 사용하려면 저장한 작업을 선택합니다.

ISO 형상을 가져오고, 스크립트를 가져오는 동안 해당 SBR을 SBL 옆에 두십시오. 새 피스를 만들고 작업 단계가 영 개인지 확인합니다. 실제 소재의 XY를 알 수 없으므로 네이티브 피스의 길이와 너비는 영입니다. 윤곽은 프로젝트의 작업 데이텀을 사용합니다. 실제 소재의 Z와, 기계 한계가 명시되지 않은 이동은 검증되지 않은 상태로 남습니다. 워크는 컨트롤러의 수직 리드 기본값을 선택합니다. 공작물 고정, 실제 진입 및 진출 경로, 유효한 방전 가공 설정은 검증되지 않은 상태로 남습니다.

오프라인 Classic 2S에서 워크의 형식 검사를 하면 기술 조건이 정의되지 않았다고 보고합니다(`Technologie: te definiëren`). 전체 피스를 검사하면 치수가 너무 작다고도 보고합니다(`Dimensions X, Y, Z: Waarde te laag`). 검사용 피스는 알 수 없는 길이와 너비를 영으로 기록하기 때문입니다.

### 시뮬레이션 작업

`export_sim_job`은 셋업 하나의 시뮬레이션 작업을 새 디렉터리 또는 빈 디렉터리(`directory`)에 씁니다. 프로젝트에 셋업이 둘 이상이면 `setup`이 필요합니다. 이는 [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job)과 같은 내보내기이며, 해당 문서에 파일과 거부 조건이 나와 있습니다. 문서는 변경하지 않습니다.

### 공구 라이브러리와 기계 공구 테이블

`import_tool_library`와 `export_tool_library`는 네이티브 `.camtools` 파일과 함께 Tormach PathPilot `.csv` 공구 테이블, Hurco WinMax `.TCM` 라이브러리도 지원합니다. 선택 항목인 `format`(`"auto"`, `"camtools"`, `"pathpilot"` 또는 `"hurco"`)과 `units`(`"mm"` 또는 `"inch"`, 컨트롤러 테이블은 기본값이 문서 단위)를 전달할 수 있습니다. Hurco `.TCM` 내보내기는 홀더에 게이지 길이가 지정되지 않은 공구(직접 그린 프로파일, 가져온 바디, 구성 요소 스택)를 거부합니다. 이러한 공구는 `.camtools`로 내보내십시오. 필드 대응 관계와 거부 조건은 [공구와 공구 라이브러리](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)를 참조하십시오.

### 공구 구성 요소 및 어셈블리

인덱서블 공구는 홀더 또는 어댑터, 인서트 시트가 있는 커터 바디, 인서트 같은 구성 요소로 만들 수 있습니다. `list_tool_components`는 내장 구성 요소, 사용자의 구성 요소 라이브러리, 문서의 구성 요소를 나열합니다. `compatible_with`를 지정하면 주어진 구성 요소에 맞는 것만 남깁니다. 예를 들면 어떤 인서트를 장착할 수 있는 커터 바디입니다. `set_tool_assembly`는 문서의 구성 요소를 공구에 쌓아 조립하며, 공구의 지름, 코너 반경, 홀더 바디는 이 조립 구성에 따라 정해집니다. `get_tool_assembly`는 조립 구성을 다시 읽습니다. `upsert_tool_component`는 공유 구성 요소를 편집하며, 이 구성 요소로 만든 모든 공구가 같은 실행 취소 단계에서 변경됩니다. `set_tool_component_mesh`는 STEP, STL 또는 OBJ 파일에서 구성 요소의 바디를 스핀들 바디 또는 선반 바디로 지정하며, 장착 좌표 프레임에 따라 배치합니다. `edit_user_holder`는 홀더 양식과 마찬가지로 홀더의 형상(테이퍼, 클램프, 구멍, 게이지 길이, 노즈, 최대 지름)을 실행 취소 한 단계로 편집합니다. `sync_tool_component`는 구성 요소의 라이브러리 사본을 문서로 가져옵니다. `save_library_component`와 `delete_library_component`는 사용자의 구성 요소 라이브러리 파일을 변경합니다. 이는 파일 편집이므로 실행 취소할 수 없습니다. 내장 구성 요소는 읽기 전용입니다.

### 백그라운드 생성과 취소

**Headless** 모드(`camcraft-cli mcp`)에서 `generate`는 백그라운드 작업자 스레드에서 실행됩니다(이름을 지정하지 않은 `generate {}`는 프로그램 순서대로 한 번에 작업 하나씩 처리하며, 이미 최신 상태이거나 차례가 오기 전에 제거된 작업은 건너뜁니다). 연결 모드(`--connect`)는 계속 동기식입니다.

거부된 작업이 있어도 이름을 지정하지 않은 `generate`는 멈추지 않습니다. 이후의 모든 작업은 계속 생성되며, 각 생성은 앱에서와 같이 실행 취소할 수 있는 실제 단계입니다. 그런 다음 호출은 오류로 응답합니다. 이 오류에는 거부된 각 작업의 이름이 프로그램 순서대로 한 줄씩 표시되고, 마지막 줄 `generated: A, B`에는 실제로 생성한 작업이 표시됩니다. 이름을 지정한 `generate`는 지정한 작업을 상태와 관계없이 다시 생성합니다. 스크립트의 `cam.generate()`도 같은 방식으로 동작합니다. 최신 여부와 관계없이 모든 작업을 다시 만들려면 [모두 다시 생성](@/guide/automate/mcp-regenerate-all.md)을 참조하십시오.

헤드리스 `generate` 작업자가 실행되는 동안:

- 다른 호출은 세션 스레드에서 즉시 응답하므로, JSON-RPC 응답이 요청 순서와 다르게 도착할 수 있습니다(`id`로 대응시킵니다).
- `get_job`은 현재 문서를 즉시 읽으며, 작업자가 완료되어 경로를 반영할 때(`"ok"`)까지 작업의 현재 상태(`"never"` 또는 `"stale"`)를 보고합니다.
- `save_project`는 즉시 응답하며, 아직 반영되지 않은 툴패스를 제외한 현재 상태 그대로 문서를 씁니다(읽기 전용 및 오래된 파일에 대한 일반 `overwrite` 규칙은 그대로 적용됩니다).
- 워커가 활성 상태인 동안에는 두 번째 `generate`가 거부됩니다. 취소된 워커가 아직 중지 중인 동안에도 마찬가지입니다(`generate: another generate is running (<name>) - wait for its worker to finish`).
- 워커가 실행되는 동안에는 `open_project`와 `new_document`가 거부됩니다(`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- 워커가 실행되는 동안 대상 작업을 편집하거나 실행 취소할 수는 있지만, 워커가 끝나면 CamCraft는 작업과 캐시된 경로가 준비해 둔 것과 여전히 일치하는지 확인합니다. 변경되었으면 결과는 버려지고 `generate`는 오류로 응답합니다(`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- 워커가 실행되는 동안 대상 작업을 삭제하면(`delete_operation`, 해당 작업 추가에 대한 `undo` 또는 이름 바꾸기) generate가 중지됩니다. 작업을 제거한 호출이 먼저 응답합니다. 그런 다음 `generate`가 즉시 오류로 응답하며(`generate: <name> - stopped: the operation was deleted or renamed while it generated`), 처리하지 않고 남기는 대기 중인 작업에 대해서는 `not generated: A, B` 줄이 함께 표시됩니다. 워커는 아래와 같이 취소되며, 다음 취소 지점에 도달하면 슬롯을 비웁니다.
- JSON-RPC 알림 `notifications/cancelled`를 `{ "requestId": <id> }`와 함께 보내면 일치하는 헤드리스 `generate`가 취소됩니다. 대기 중인 나머지 작업은 지워지고, 알림이나 취소된 요청 id에 대해서는 응답을 보내지 않으며, 처리 중이던 결과는 문서나 실행 취소 기록을 건드리지 않고 버려집니다. 지원되는 생성기는 일찍 중지하고 워커 슬롯을 비울 수 있도록 다음 지점에서 협조적으로 취소 여부를 확인합니다. 3D Pocket(포켓) 래더와 워터라인 링은 각 Z 레벨에서, 래스터 계열(Parallel, Scallop, Blend, Swarf)은 다음 라인에서, Morph 로프트는 다음 레벨에서, Pencil 및 Corner 패스는 다음 모서리 또는 런에서, 검증기의 섕크 및 홀더 검사는 각 절삭 높이에서, 그리고 생성 잡의 시작 경계와 rest 이후 경계에서 확인합니다. 취소된 생성기는 툴패스를 반환하지 않습니다. 그 밖의 패스는 현재 단계를 끝낸 후에 슬롯을 해제하므로, 두 번째 `generate`가 한동안 거부될 수 있습니다. 표준 입력이 EOF가 되면, 서버는 취소되지 않은 활성 워커가 작업을 마치고 응답을 기록할 때까지 기다린 후 종료합니다.

### 시트 네스팅

`nest_sheet`는 2D 부품을 직사각형 시트에 배치하고, 그 레이아웃을 상태를 저장하지 않는 제안으로 응답합니다. 여기에는 시트별 배치, 개수와 사용률, 그리고 배치되지 않은 부품과 솔버가 제시한 이유가 포함됩니다. 각 배치에는 `tx`, `ty`, `angle_deg`, `mirrored`가 명시됩니다. 다음 순서로 적용하십시오. `mirrored`가 설정되어 있으면 X를 미러링하고(`x`에서 `-x`로), 그다음 부품 좌표의 원점을 중심으로 `angle_deg`만큼 반시계 방향으로 회전한 후, `tx`와 `ty`만큼 이동합니다. 90 또는 270도에서 미러링된 부품은 순서가 다르면 위치가 달라집니다.

## 세션 예시

각 호출은 `tools/call`입니다. 아래의 응답은 줄여서 표시했습니다.

1. `import_model { "path": "bracket.step" }` - 모델이 문서에 추가됩니다.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - 활성 셋업의 소재입니다. 박스 또는 원통 소재는 셋업에 있던 박스 또는 원통 소재의 위치를 유지합니다(예: `fit_stock` 이후). 위치를 지정하려면 `origin`([x, y, z], mm)를 지정하십시오. 아직 소재가 없거나 모델에서 만든 소재가 있는 셋업은 원점에서 시작합니다. 모델에서 만든 소재는 해당 모델 위에 놓이며 `origin`를 거부합니다.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - 공구가 문서에 추가됩니다.
4. `list_operation_types {}`, 그다음 `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - 해당 종류의 기본값으로 채워진 작업이 만들어집니다. 아직 생성되지는 않은 상태입니다.
5. `generate {}` - 최신 상태가 아닌 모든 작업의 툴패스를 생성합니다.
6. `verify {}` - 작업별 검사 결과와 프로그램 수준의 포스트 프로세서 게이트입니다. `"ok"`는 포스트 프로세서 출력이 기록될 수 있는 경우에만 true입니다.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - 기록된 파일 이름 또는 거부 이유를 반환합니다.
8. `undo {}` - 결과가 원하던 것이 아니면 마지막 변경을 되돌립니다.

## AI Chat 패널

창에는 앱을 벗어나지 않고 AI 모델과 대화할 수 있는 도킹 패널이 있습니다. **View > Panels > AI Chat**에서 열면 Properties 옆에 열립니다. 이 패널은 외부 에이전트와 동일한 MCP 도구를 호출하므로, 모든 편집은 동일한 검사를 거치는 실행 취소 가능한 명령입니다.

패널에서 제공하는 기능:

- **Provider** 및 **Model**. 제공자는 Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON, Local Q&A (Read-Only)입니다. **Choose model**은 제공자의 모델 목록을 표시합니다. 그 아래의 줄은 제공자가 어디에서 실행되는지와 모델이 무엇을 할 수 있는지 알려 줍니다.
- **Offline only**는 어떤 클라우드 프리셋이든 아무것도 전송되기 전에 거부합니다.
- **Attach selection**은 현재 선택 항목을 프롬프트와 함께 보냅니다. 체크하기 전까지는 꺼져 있습니다. **Attach screenshot**은 비활성화되어 있으며, 패널에는 뷰포트 스크린샷 캡처를 사용할 수 없다고 표시됩니다.
- **Send**와 **Cancel**이 있는 **Prompt** 상자. 모델이 호출하는 각 도구는 상태가 표시된 카드로 나타납니다.
- 도구를 사용하는 모델은 대부분의 도구를 바로 실행하지만, 다음과 같은 도구는 먼저 확인을 요청합니다. 포스트 프로세서를 실행하는 도구, 무언가를 삭제하는 도구(각 `delete_` 도구), 문서를 교체하는 도구, 파일을 읽거나 쓰는 도구(`path` 또는 `output`가 있는 모든 호출), 또는 기계, 포스트 프로세서, 트러니언, 시트 작업, 부품 스핀들 장착(part-in-spindle) 모드나 공작물 고정 정격을 변경하는 도구입니다. 예: **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library**, **load_machine**. 도구를 사용하지 않는 로컬 모델과 **Local Prompt-JSON**은 문서를 변경하는 모든 도구 앞에서 확인을 요청합니다. **Local Q&A (Read-Only)** 모드는 도구를 실행하지 않으며 배너를 표시합니다. 확인 프롬프트에는 **Confirmation required**, 도구와 그 인수가 **Allow** 및 **Deny**와 함께 표시됩니다. Deny를 선택하면 모델에게 사용자가 거부했다고 알려 줍니다.
- **Undo Turn**은 한 번의 채팅 턴에서 이루어진 모든 변경을 클릭 한 번으로 되돌립니다. 이후에 직접 편집을 하면 비활성화되며 실행을 거부합니다.

네이티브 데스크톱 패널은 클라우드 제공자와 로컬 Ollama에 연결합니다. 키는 먼저 환경 변수에서 가져오고, 없으면 패널의 **Set API key...** 항목을 통해 OS 키체인에서 가져옵니다. 로컬 패널 프리셋은 모두 Ollama를 사용하며, 패널에는 엔드포인트 필드가 없습니다. 제공자 설정, 외부 클라이언트, 현재의 제한 사항, 그리고 네 가지 CAM 작업 예제는 [CamCraft에서 AI 사용하기](@/guide/automate/ai.md)를 참조하십시오.

## 실행 취소와 다시 실행

변경을 수행하는 각 도구는 실행 취소 한 단계이며, `undo` / `redo`는 Ctrl+Z / Ctrl+Y와 동일한 기록을 따라 이동합니다. 연결 모드에서는 이것이 열려 있는 창의 기록이므로, 에이전트의 단계를 사용자가 직접 실행 취소할 수 있고 에이전트도 사용자의 단계를 실행 취소할 수 있습니다.

## 거부

요청받은 일을 할 수 없는 도구는 도구 이름과 이유를 밝히는 오류(예: `edit_operation: ...`)로 응답하며, 문서는 변경되지 않습니다. 도구가 알지 못하는 인수는 무시하지 않고 거부하므로, 오타가 "done"(완료)으로 읽히는 일은 없습니다. 창에서 제시하는 것과 동일한 이유가 적용됩니다. [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오. 예기치 않은 내부 오류는 포착되어 거부로 보고되며, 세션이 종료되지는 않습니다.

마지막으로 열었거나 저장한 파일에 덮어쓰는 `save_project`는, 세션에서 그 파일을 열거나 저장한 후 디스크의 파일이 변경된 경우 거부됩니다. 예를 들어 두 번째 CamCraft 창, `git pull` 또는 공유 폴더를 함께 쓰는 동료가 파일을 쓴 경우입니다. 오류에는 해당 파일 이름이 표시됩니다. 다른 경로에 저장하거나, 파일을 교체하려면 `overwrite: true`로 도구를 다시 호출하십시오. 창에서는 같은 경우에 Save가 확인 메시지를 표시합니다.

일부 편집은 거부되지 않고 최상위 `warning` 필드와 함께 성공합니다. **2D Pocket**의 경우, `generate`가 절삭할 정확한 영역(공구 반경과 `stock_to_leave`를 뺀 영역) 안에 공구가 들어갈 수 있는 위치가 없으면 `add_operation`, `edit_operation`, `set_tool`, `set_operation_area`에 `"warning"`가 포함되어, `generate`가 해당 영역이 공구보다 좁다는 이유로 거부할 것임을 경고합니다. 이와 달리, `width`, `stock_to_leave` 또는 `floor_radius`를 변경하여 공구가 `width - 2 * stock_to_leave`보다 넓어지게 하는 **Slot** `edit_operation`은 즉시 거부되며 문서는 변경되지 않습니다.

## 안전

에이전트에게도 사용자와 동일한 규칙이 적용됩니다. `verify`는 포스트 프로세서 출력을 차단할 항목을 보고하며, `post`는 작업이 최신 상태가 아니거나, 작업 자체 검사에서 안전하지 않은 사항이 발견되거나, 시뮬레이션에서 과절삭이 발견되거나, 기계 한계를 초과하면 이유를 밝히고 거부합니다. 에이전트가 이러한 검사를 건너뛸 방법은 없습니다. 포스트 프로세서로 출력한 프로그램은 여전히 일반적인 방법으로 검증해야 합니다. G-code 뷰어에서 살펴본 다음, 재료를 절삭하기 전에 기계에서 검증하십시오(에어컷, 싱글 블록, 이송 속도 오버라이드 낮춤). [포스트 프로세서 출력](@/guide/check-and-post/posting.md)을 참조하십시오.

<a id="first-check"></a>

## 첫 번째 확인

먼저 클라이언트의 CamCraft 서버 상태와 도구 목록을 확인하십시오. 도구 목록 조회(`tools/list`)에는 모델 요청이나 유료 제공자 호출이 필요하지 않습니다. 에이전트 프롬프트를 사용하면 해당 제공자가 그 대화에 요금을 부과할 수 있습니다.

> CamCraft 서버만 사용하세요. 서버의 도구 목록을 표시한 다음 `{}` 인수로 `list_operation_types` 도구를 호출하세요. 사용 가능한 작업 종류를 보고하세요. 아무것도 가져오거나, 편집하거나, 생성하거나, 저장하거나, 포스트 프로세서로 출력하지 마세요.

성공했다는 것은 모델이 연결되었다고 말하는 것만이 아니라, 비어 있지 않은 도구 목록과 작업 종류, 매개변수, 기본값이 담긴 결과가 나오는 것을 뜻합니다. 연결 모드에서는 `get_job`도 호출하여 그 셋업을 열려 있는 창과 비교하십시오. 이 호출은 읽기 전용입니다. 헤드리스 모드에서는 독립된 빈 잡이 정상입니다. 어느 검사도 가공 프로그램이 안전하다는 것을 증명하지는 않습니다. 실패하면 편집을 요청하기 전에 [연결 진단](#connection-diagnostics)을 읽으십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

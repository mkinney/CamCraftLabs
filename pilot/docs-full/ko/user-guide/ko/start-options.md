> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraft 시작하기: 옵션 및 환경 변수

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

모든 시작 옵션과 모든 환경 변수를 출력하려면 `camcraft-ui --help`를 실행하십시오. 창은 열리지 않습니다. `camcraft-ui --version`은 버전을 출력합니다.

옵션 값은 `--option value` 또는 `--option=value` 형식으로 붙일 수 있습니다. 옵션은 해당 환경 변수보다 우선합니다. 프로그램이 알지 못하는 옵션을 지정하면 그 옵션의 이름을 알려 주는 오류가 발생합니다. 이 경우 프로그램은 시작되지 않습니다.

## 옵션

| 옵션 | 값 | 환경 변수 | 기본값 | 기능 |
|---|---|---|---|---|
| `--help`, `-h` | 없음 | 없음 | 꺼짐 | 도움말 텍스트를 출력하고 종료합니다. |
| `--version` | 없음 | 없음 | 꺼짐 | 버전을 출력하고 종료합니다. |
| `--headless` | 없음 | 없음 | 꺼짐 | 창 없이 실행합니다. 3D 뷰의 간단한 자체 점검입니다. 파일을 지정하면 해당 파일을 열어 샘플 대신 그립니다. 열리지 않는 파일이면 실행이 실패합니다. |
| `--ui` | `<name>` | 없음 | `egui` | 인터페이스를 선택합니다. `egui`만 있습니다. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` 또는 `gl` | `CAMCRAFT_GPU_BACKEND` | 자동 | 이 그래픽 시스템을 먼저 시도합니다. |
| `--gpu` | 어댑터 이름의 일부 | `CAMCRAFT_GPU` | 자동 | 이름에 이 텍스트가 포함된 그래픽 카드를 사용합니다. |
| `--mcp-port` | 포트 번호 | `CAMCRAFT_MCP_PORT` | 꺼짐 | 이 로컬 포트에서 AI 에이전트용 MCP 서버를 엽니다. |
| `--mcp-idle-timeout` | 정수 초(u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | 라이브 MCP 클라이언트와 인증된 UI 링크 클라이언트의 유휴 허용 시간입니다. `0`은 유휴 만료와 세션 양보 제한을 비활성화합니다. 토큰이 없는 `--mcp-port` 세션은 30분(이 허용 시간이 더 길면 이 허용 시간)이 지난 후 다른 클라이언트가 연결하면 양보합니다. 메시지를 보낸 후 정상적으로 연결을 닫은 대기 중인 클라이언트는 여전히 대기 중인 것으로 간주합니다. UI 링크 hello에는 여전히 자체 제한 시간인 오 초가 적용됩니다. |
| `--no-activate` | 없음 | 없음 | 꺼짐 | 창을 표시하되 전경 창으로 만들지 않습니다. 포커스가 있는 창이 포커스를 그대로 유지합니다. |
| `--minimized` | 없음 | 없음 | 꺼짐 | 창을 최소화한 상태로 시작합니다. 이 창은 포커스를 가져가지 않으며 다른 창을 가리지 않습니다. 이 옵션은 `--no-activate`도 함께 설정합니다. |
| `--read-only` | 없음 | 없음 | 꺼짐 | 프로젝트 파일을 읽기 전용으로 엽니다. Save는 파일을 덮어쓰지 않고 Save As를 열어 사용자의 별도 사본을 저장합니다. 제목 표시줄에 읽기 전용이라고 표시됩니다. 변경은 허용됩니다. 모델 파일은 평소처럼 가져옵니다. |

## 옵션이 없는 환경 변수

| 변수 | 기본값 | 기능 |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | 로그에 기록하는 정보의 양입니다. `RUST_LOG`가 대체값으로 사용됩니다. |
| `CAMCRAFT_CONFIG_DIR` | 사용자 설정 폴더 | 최근 파일 목록을 저장하는 폴더입니다. |
| `CAMCRAFT_MACHINES` | 사용자 데이터 폴더 | 사용자 기계 파일용 폴더입니다. |
| `CAMCRAFT_FIXTURES` | 사용자 데이터 폴더 | 사용자 고정구 라이브러리용 폴더입니다. |
| `CAMCRAFT_THEMES` | 프로그램 옆의 `assets/themes` | 테마 파일이 들어 있는 폴더입니다. |

옵션 표는 `crates/ui/src/cli_options.rs`에 있습니다. 도움말 텍스트와 옵션 검사는 모두 이 표를 읽습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ko&commit=485ba2026fa8702e87091060be95f53cab10e857) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ko&commit=485ba2026fa8702e87091060be95f53cab10e857).

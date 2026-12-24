> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# 외부 에이전트 하나로 SolidCraft와 CamCraft 조작하기

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

Claude Code와 같은 외부 MCP 클라이언트 하나가 한 대화에서 두 데스크톱 앱에 모두 연결할 수 있습니다. SolidCraft는 부품을 만듭니다. CamCraft는 저장된 형상을 가져와 그 절삭 프로그램을 작성합니다. 이는 CamCraft에 내장된 AI Chat이 SolidCraft 클라이언트로 동작하는 것이 아닙니다.

이 안내서에서는 로컬 파일과 화면에 보이는 데스크톱 창 두 개를 사용합니다. 소프트웨어 검증까지만 다룹니다. 기계를 가동하지 않으며 기계의 안전성을 입증하지도 않습니다. 명령 예제는 소스 및 도움말과 대조하여 확인했지만, 두 앱을 사용하는 전체 세션으로 실행해 보지는 않았습니다. 설치된 버전의 도구 스키마를 사용하십시오.

## 두 창 연결하기

먼저 두 데스크톱 앱과 각 앱에 맞는 CLI를 설치하십시오. CLI를 `PATH`에 추가하거나, 아래에서 전체 실행 파일 경로를 사용하십시오. 이 예제 전용 로컬 폴더를 만드십시오. 이 폴더는 SolidCraft를 시작하기 전에 있어야 합니다. 아래의 모든 `/home/USER/cad-cam-demo`를 해당 폴더의 절대 경로로 바꾸십시오. 에이전트에게 홈 폴더 전체에 대한 접근 권한을 주지 마십시오.

별도의 터미널에서 각 앱을 시작하십시오.

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

이 둘은 서로 다른 루프백 포트이며 HTTP URL이 아닙니다. 로컬에서만 사용하십시오. 다른 컴퓨터로 포워딩하거나 외부에 공개하지 마십시오. SolidCraft는 앱이 해당 포트용으로 기록하는 파일에서 제어 토큰을 읽습니다. 토큰을 채팅이나 클라이언트 설정에 복사하지 마십시오. 샌드박스 패키지와 토큰 파일 탐색에 대해서는 공개 [MCP 문서](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md)를 참조하십시오.

Claude Code의 경우 다음 항목을 프로젝트의 `.mcp.json`에 병합하십시오. 기존 항목은 모두 그대로 두십시오. 필요하면 실행 파일 이름을 전체 경로로 바꾸십시오. Windows에서는 JSON 경로의 백슬래시를 `\\`처럼 이스케이프하십시오.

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

클라이언트를 다시 시작하고 서버 항목 두 개를 승인하십시오. 클라이언트와 연결되는 각 서버는 stdio를 통해 MCP로 통신합니다. 각 CLI는 자신의 앱 창에 연결을 중계합니다. 다른 MCP 클라이언트에서는 해당 클라이언트의 stdio 서버 설정 형식에 같은 명령과 인수 배열을 사용하십시오. `.mcp.json`은 Claude Code 전용입니다. 이 포트들을 Streamable HTTP 엔드포인트로 등록하지 마십시오.

클라이언트의 도구 목록으로 두 연결을 모두 확인하십시오. SolidCraft에 `version {}`와 `inspect_design {}`를 요청하십시오. CamCraft에는 `get_job {}`을 요청하십시오. 변경하기 전에 응답이 의도한 창의 내용을 나타내는지 확인하십시오. 클라이언트가 도구 이름 앞에 서버 이름을 붙일 수 있습니다. 이 안내서에서 **SolidCraft**와 **CamCraft**는 서버를 가리키며, 코드로 표기한 이름은 클라이언트별 접두사가 붙기 전의, 각 서버가 제공하는 도구입니다.

`--connect` 없이 실행하면 CamCraft는 별도의 헤드리스 문서를 만듭니다. CamCraft 창에는 그 편집 내용이 표시되지 않습니다. 헤드리스 서버는 모델 링크를 기록하지만 창의 파일 감시 기능은 실행하지 않습니다.

## 예제: 관통 구멍 하나가 있는 판

기존 작업 파일이 아닌 빈 예제 문서를 사용하십시오. 시작하기 전에 기존 작업 내용을 저장하십시오. 에이전트에게 다음과 같이 지시하십시오.

> SolidCraft를 사용하여 X20 Y15에 6 mm 관통 구멍 하나가 있는 40 × 30 × 10 크기의 밀리미터 단위 판 하나를 만드십시오. 로컬에 저장하십시오. 이를 CamCraft로 가져와, 미리 치수에 맞춰 둔 소재에 드릴 작업 하나를 준비하십시오. 생성하고 검증하되, 포스트 프로세서 출력은 하지 마십시오. 기계나 포스트 프로세서를 변경하기 전에는 물어보십시오. 오류나 예상 밖의 치수가 하나라도 나오면 중지하십시오. 내 명시적인 허락 없이 스크린샷이나 CAD 데이터를 클라우드 제공업체에 보내지 마십시오.

### 1. SolidCraft에서 부품을 만들고 저장하기

SolidCraft의 문서 단위가 밀리미터인지 확인하십시오. SolidCraft의 `describe_command` 도구를 `{"id":"solid.box"}` 및 `{"id":"solid.hole"}`과 함께 사용하여 설치된 명령 규격을 확인하십시오. 공개된 [모델링 참조 문서](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md)에 이 명령 형식이 설명되어 있습니다. 각 행을 순서대로 **SolidCraft**에 보내십시오.

| 도구 | 인수 |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

상자는 중심이 아니라 낮은 쪽 모서리에서 시작합니다. `depth`가 없는 구멍은 전체를 관통합니다. 최종 바디가 하나인지, 경계가 [0,0,0]에서 [40,30,10]까지인지, 구멍이 윗면을 관통하는지 확인하십시오. 저장하기 전에 피처 오류를 검사하십시오. `.sc`를 저장할 때는 네이티브 모델 캐시를 켜 둔 상태로 유지하십시오. 도구의 성공 메시지를 형상이 올바르다는 증거로 여기지 마십시오.

CamCraft는 `.sc` 및 `.solidcraft` 컨테이너를 읽지만, 그 안에 캐시된 최종 형상만 읽습니다. SolidCraft의 파라미터, 스케치 또는 피처 이력을 재실행하지 않습니다. 현재 리더의 요구 사항은 다음과 같습니다.

- 최종 B-rep 바디 하나. 여러 바디, 메시 바디 또는 어셈블리 인스턴스는 안 됩니다.
- 구성 요소 안의 바디가 아니라 설계 루트의 바디. CamCraft는 연결된 설계, 배치된 복사본 또는 이동된 구성 요소의 바디를 거부하며, 거부 메시지에 해당 항목의 이름을 표시합니다. 아직 구성 요소의 배치를 적용하지 않습니다(#6707).
- 문서 단위가 `mm`, `cm`, `m`, `in` 또는 `ft`일 것(어느 단위에서나 모델은 실제 크기를 가집니다).
- 문서와 페이로드의 SHA-256 다이제스트가 일치하는 유효한 캐시.
- 지원되는 컨테이너/캐시 구조와 `SCBREP05` 바디 인코딩.

현재 캐시 구조는 `solidcraft-model-cache/8`과 `solidcraft-model-cache/10`이며, 생성기는 `solidcraft-truck-adapter/4`입니다. 더 새로운 SolidCraft에서 저장한 파일은 확장자가 `.sc`이어도 호환되지 않을 수 있습니다. 거부 메시지를 읽으십시오. 거부를 우회하거나 확장자를 바꾸지 마십시오.

네이티브 가져오기가 거부되면 **SolidCraft**의 `export`를 `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`와 함께 사용하십시오. 그런 다음 아래의 CamCraft 가져오기와 링크에 그 STEP 경로를 사용하십시오. 설계에 다른 바디가 있으면 의도한 부품만 내보내십시오. SolidCraft의 `bodies` 내보내기 필터에 실제 바디 이름을 지정하십시오. STEP은 형상을 넘겨주는 방식일 뿐이며, 파라메트릭 이력이나 앱 간 이력을 전달하지 않습니다. 구성 요소(연결된 설계, 배치된 복사본 또는 이동된 구성 요소)가 있는 설계의 STEP 사본은 어셈블리 STEP 파일입니다. 어셈블리가 부품을 이동, 회전 또는 반복 배치하면 CamCraft는 이 파일을 거부하고 거부 메시지에 해당 이름을 표시합니다. 아직 어셈블리 배치를 적용하지 않기 때문입니다(#6707).

### 2. CamCraft에서 가져오고 링크 검사하기

다음 호출을 **CamCraft**에 보내십시오. 창에 확인 요청이 표시되면 바로 그 파일에 대해서만 읽기를 허용하십시오.

| 도구 | 인수 |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

파일에서 가져오면 모델이 이미 링크됩니다. `get_job`에서 `models[].source`를 검사하십시오. 여기에는 `path`와 `sha256`가 기록됩니다. 창에서 치수와 방향을 확인하십시오. 이미 어떤 모델이 사용 중인 이름을 지정하면 그 모델이 업데이트되므로, 관련 없는 부품에 `Plate`를 다시 사용하지 마십시오.

기존 모델을 명시적으로 링크하려면 **CamCraft**의 `set_model_link`를 `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`와 함께 사용하십시오. 이 호출은 현재 파일의 다이제스트를 기록하며, 파일을 가져오지는 **않습니다**. 링크를 설정하기 전에 다른 형상을 동기화하려면 `import_model`을 사용하십시오. 감시를 중지하려면 같은 도구에 `{"model":"Plate","path":null}`을 사용하십시오. `set_model_link`는 `tools.rs::all()`이 구성하는 레지스트리에 있습니다. `LinkWatch`는 내부 창 서비스이며, 호출할 수 있는 MCP 도구가 아닙니다.

### 3. CamCraft에서 드릴 작업 만들기

이 예제는 판의 외곽 상자 크기에 이미 맞춰진 소재로 시작합니다. 소재의 윗면을 페이스 가공하거나 바깥쪽을 밀링하지 않습니다. 먼저 예제의 기계 선택을 검사하고 직접 승인하십시오. 이는 소프트웨어 템플릿일 뿐이며, 실제 사용하는 기계의 확인된 정의가 아닙니다.

| 도구 | 인수 |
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

`DR-0600`이 설치된 카탈로그에서 6 mm 드릴인지 확인하십시오. 생성하기 전에 유효장, 공구 홀더, 이송 속도, 주축 회전수, 구멍 좌표, 깊이, 관통 여유, 소재 및 공작물 좌표계를 확인하십시오. 여기서 공작물 좌표계는 판의 윗면 모서리입니다. `detect_holes`는 기존의 드릴, 보링 또는 나사 작업을 채웁니다. 인수는 모델이 아니라 작업의 `name`입니다. 의도한 구멍만 정확히 찾았는지 확인하십시오. 구멍 목록이 비어 있거나 예상과 다르면 계속하지 마십시오.

대신 포켓이 있는 부품이라면, **CamCraft**의 `detect_pockets`를 `{"model":"Plate"}`과 함께 사용하면 작업을 만들지 않고 인식된 포켓과 슬롯을 나열합니다. 검사한 후, 반환된 피처 `index`를 `create`로, 문서의 호환되는 공구를 `tool`로, 작업 이름을 `name`으로 지정하여 다시 호출하십시오. 예를 들어 `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}`은 해당 공구를 추가하고 피처 0을 확인한 후에만 유효합니다. 관통 구멍이 있는 이 판에는 포켓 작업이 필요하지 않습니다. 인식은 형상을 기반으로 하며, 모든 CAD 피처가 CAM 작업에 대응된다고 보장하지는 않습니다.

### 4. CamCraft에서 생성, 검증 및 저장하기

| 도구 | 인수 |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

모든 생성 참고 사항과 검증 결과를 읽으십시오. `verify`는 `ok`, `held_by`, 작업별 검출 사항 및 프로그램 수준의 `gate`를 보고합니다. MCP 통신이 성공했다고 해서 검증을 통과한 것은 아닙니다. 거부, 오래된(stale) 경로, 진행을 차단하는 경고 또는 게이트 실패가 있으면 중지하십시오. 원인을 바로잡고 다시 검증하십시오. 통과시키려고 안전 검사를 제거하지 마십시오. 확인 요청이 표시되면 프로젝트 쓰기를 승인하십시오. 저장한 `.cc` 프로젝트는 CAD 파일과 분리하여 보관하십시오.

## 프로그램이 모르는 사이에 바뀌지 않도록 CAD 파일 변경하기

SolidCraft에서 의도적으로 변경한 형상은 같은 `.sc` 경로에 저장하십시오. STEP 대체 방식을 사용하는 경우에는 링크된 것과 같은 STEP 경로에 STEP을 다시 내보내십시오. `.sc`만 저장해서는 그 STEP 파일이 바뀌지 않습니다.

데스크톱 창에 CamCraft 프로젝트가 열려 있는 동안 `LinkWatch`는 대략 초당 한 번씩 링크된 파일을 확인합니다. 크기나 수정 시각이 바뀌면 다이제스트를 확인합니다. 새 SHA-256이 나오면 `UpdateModel`를 통해 같은 모델 이름으로 다시 가져오기가 대기열에 추가됩니다. 영향을 받는 작업은 **Stale** 상태가 되고, 해당 모델로 만든 소재도 업데이트됩니다. 어떤 것도 저절로 다시 생성되거나 포스트 프로세서로 출력되지 않습니다. 원본 파일이 없거나 읽을 수 없으면 이전 모델을 그대로 두고 문제를 보고합니다. 진행하기 전에 가져오기가 끝날 때까지 기다린 후 `get_job`로 모델과 작업 상태를 점검하십시오.

구멍을 편집한 후에는 피처 선택을 다시 확인하고 `detect_holes`를 다시 실행하십시오. 포켓을 편집한 경우에는 `detect_pockets`를 다시 점검하고 해당 작업의 형상과 깊이를 검토하십시오. 그런 다음 생성과 검증을 직접 다시 실행하십시오. 헤드리스 CamCraft에는 자동 감시 기능이 없으므로 같은 모델 이름으로 `import_model`를 직접 다시 실행하십시오. 절대 경로를 사용하면 모호함을 피할 수 있습니다. 창 기준 상대 링크는 저장된 프로젝트의 폴더를 기준으로 해석됩니다.

## 면 선택은 SolidCraft 이름을 따라갑니다

SolidCraft `.sc` 설계(모델 캐시 형식 10)는 모델의 패싯과 함께 각 면의 SolidCraft 이름을 보관합니다. 이름이 패싯과 맞지 않는 형식 10 파일은 이전처럼 가져오며, 알림이 하나 표시됩니다.

모델을 다시 가져올 때 작업의 면 선택이나 패치 선택은 SolidCraft 이름으로 해당 면을 따라갑니다. 선택은 이름으로 보아 의심의 여지가 없을 때, 즉 같은 종류의 새 면 중 정확히 하나만 같은 이름을 가질 때에만 따라갑니다. 이 따라가기는 업데이트의 실행 취소 단계에 포함됩니다.

선택이 따라간 작업에는 검토 줄이 표시됩니다. 작업을 검토 완료로 표시할 때까지 검토 줄이 포스트 프로세서 출력을 보류합니다. 따라갈 수 없는 선택은 각각 다시 가져오기 메시지와 `import_model` 결과의 `picks` 키에 이름이 표시됩니다. 해당 면을 다시 선택하십시오. 프로젝트 파일은 모델의 원본 면 기록을 선택적 키 `source_faces` 아래에 저장합니다.

## 실행 취소, 승인 및 개인정보 보호의 경계

- **두 개의 실행 취소 스택:** CamCraft `undo {}`는 CamCraft의 기록만 변경합니다. SolidCraft `undo {}`는 SolidCraft의 기록만 변경합니다. 대화는 분산 트랜잭션이 아닙니다. CamCraft의 AI Chat **Undo Turn**은 외부 클라이언트가 SolidCraft에서 한 변경을 실행 취소하지 않습니다. 실행 취소하기 전에 두 앱을 모두 점검하십시오. 에이전트의 호출 사이에 사람이 편집했을 수 있습니다.
- **파일은 서로 별개입니다:** 가져오기를 실행 취소해도 SolidCraft의 저장은 취소되지 않습니다. 창 감시 기능은 실행 취소 후 같은 파일 다이제스트를 바로 다시 적용하지 않습니다. 파일이 또 변경되면 다시 가져오기가 시작될 수 있습니다. 복원한 CAD 형상이 의도한 공유 상태라면 직접 명시적으로 저장하십시오.
- **수동 확인:** 외부 클라이언트의 승인 컨트롤을 켜 두십시오. `post`, `load_machine`, `edit_machine`에는 정확한 인수를 표시한 상태에서 명시적 확인을 요구하십시오. CamCraft의 라이브 창 게이트는 이 호출들을 절대 자동 승인하지 않습니다. 파일 및 한계값 변경에서도 확인 요청이 표시될 수 있습니다. 게이트가 적용되는 호출이 라이브 창을 대상으로 실행되면 CamCraft는 CamCraft 창에 `"Approve <tool>?"` 대화 상자를 열고, 사용자가 거기에서 승인할 때까지 호출을 거부합니다. 승인 후에는 클라이언트가 같은 호출을 같은 인수로 다시 보내야 합니다(다른 CamCraft 대화 상자가 열려 있으면 먼저 닫고 다시 시도하십시오). 헤드리스 서버는 이 창 승인 UI를 제공하지 않으므로, 제공한다고 가정하지 마십시오. 이 따라하기에서는 `post` 호출을 하지 않습니다. 이후에 포스트 프로세서 출력을 하기 전에는 반드시 사람이 기계, 컨트롤, 포스트 프로세서, 공작물 고정, 공구, 오프셋, 출력 경로를 확인해야 합니다. 소프트웨어 검증은 기계를 인증할 수 없습니다.
- **클라우드 개인정보 보호:** 로컬 MCP 연결을 사용한다고 해서 외부 에이전트가 로컬이 되는 것은 아닙니다. 도구 인수와 응답을 통해 CAD 파라미터, 이름, 치수, 파일 경로, 스크린샷이 해당 모델 제공업체로 전송될 수 있습니다. 클라우드 모델을 사용하기 전에 그 데이터에 대한 명시적 허가를 받으십시오. 그렇지 않으면 진정한 로컬/오프라인 에이전트와 모델을 사용하십시오. 해당 클라이언트 자체의 네트워크, 로깅, 보존 설정을 확인하십시오. CAD 전달 파일은 로컬 디스크에 보관하고, 파일의 원시 바이트를 대화에 붙여 넣지 마십시오.
- **개인정보 보호 게이트는 상속되지 않습니다:** CamCraft 앱 내의 `ai_offline_only`, 선택 항목/스크린샷 스위치, 제공업체 응답 제한은 외부 클라이언트를 제어하지 않습니다. 외부 클라이언트가 이미지 블록을 제거하거나 제안된 서버별 클라우드 정책을 적용한다고 가정하지 마십시오. 승인되지 않았다면 외부 클라이언트에서 이미지를 반환하는 도구를 비활성화하십시오. 읽기 전용 호출도 검토하십시오. 파일이 변경되지 않더라도 설계를 읽는 것만으로 설계가 공개될 수 있습니다.

## 출처 및 추가 자료

`034e91b8b78fa64989d18e1d5d17344531c4762c`에서 확인한 CamCraft 계약:

- [도구 레지스트리 및 스키마](../../crates/app/src/mcp/tools.rs), 해당 [모델 링크 도구](../../crates/app/src/mcp/model_link_tools.rs), [생성된 도구 참조 문서](../agents/mcp-tools.md).
- [CLI 브리지](../../crates/app/src/mcp/bridge.rs), [시작 옵션](start-options.md), [라이브 승인 게이트](../../crates/app/src/mcp/live.rs).
- [SolidCraft 네이티브 리더](../../crates/kernel/src/solidcraft/mod.rs), [캐시 제한 사항](../../crates/kernel/src/solidcraft/cache.rs), [창 링크 감시 기능](../../crates/ui/src/model_link_watch.rs).

SolidCraft의 공개 MCP 문서와 모델링 참조 문서는 위에 `69ac4646de58dc64befd804157e95120a1622803` 기준으로 링크되어 있습니다. 설치된 버전의 변경 사항은 해당 문서에서 확인하십시오. 이것들은 인터페이스 참조 문서이며, 이 따라하기를 두 애플리케이션에서 실행했다는 증거가 아닙니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

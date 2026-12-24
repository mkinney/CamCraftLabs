+++
title = "문제 해결"
description = "화면에 표시된 메시지를 찾아 그 의미와 해결 방법을 확인하십시오."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

이 페이지는 화면에 나타나는 현상별로 구성되어 있습니다. 메시지(또는 메시지의 앞부분. 꺾쇠괄호 안의 부분은 해당 작업, 공구 또는 숫자로 채워집니다)를 찾아 그 의미를 읽은 다음 해결 방법을 따르십시오. 거부의 근거가 되는 규칙은 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

## 앱 창이 열리지 않음

### `no GPU adapter could render to this window`

**의미.** CamCraft는 그래픽 카드로 화면을 그리는데, 시도한 어댑터 중 어느 것도 창에 화면을 표시하지 못했습니다. 메시지에는 이어서 시도한 항목과 건너뛴 항목이 나열됩니다.

**원인.** 그래픽 드라이버가 오래되었거나 없는 경우, GPU가 없는 원격 데스크톱 또는 가상 머신, 하나의 그래픽 백엔드에서만 작동하는 드라이버.

**해결 방법.**
1. 그래픽 드라이버를 업데이트하고 앱을 다시 시작하십시오.
2. 백엔드를 선택하십시오. `--gpu-backend dx12`, `metal`, `vulkan` 또는 `gl` 옵션으로 CamCraft를 시작하거나, 환경 변수 `CAMCRAFT_GPU_BACKEND`를 이 중 하나로 설정하십시오. 플래그가 변수보다 우선합니다.
3. 특정 카드에 문제가 있으면 `--gpu <part of its name>`(또는 `CAMCRAFT_GPU`)로 사용할 카드의 이름을 지정하십시오.

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**의미.** 요청한 백엔드가 네 가지 중 어느 것도 아닙니다. CamCraft는 말없이 다른 백엔드를 선택하지 않고, 해당 이름을 명시하여 거부합니다.

**해결 방법.** `--gpu-backend` 또는 `CAMCRAFT_GPU_BACKEND`의 철자를 바로잡으십시오. 값이 없는 플래그(`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`)도 같은 방식으로 거부되므로 값을 지정하십시오.

## CamCraft를 열면 데스크톱이 멈추거나 다시 시작됨(Linux, GPU 두 개)

**의미.** 그래픽 카드가 두 개 이상이고, 모니터는 다른 카드(흔히 프로세서에 내장된 카드)에 연결되어 있는데 CamCraft가 모니터가 연결되지 않은 외장 카드에 창을 그렸습니다. 일부 Wayland 데스크톱은 모니터를 구동하지 않는 카드에서 화면을 가져오지 못합니다. 이 현상은 한 데스크톱 PC의 KDE Plasma 6.8과 Intel Arc 카드에서 확인되었습니다. 데스크톱은 `Vulkan device lost` 로그를 남기고 충돌할 수 있으며, 그러면 열려 있는 모든 창이 닫힙니다. 같은 카드를 사용하는 다른 프로그램, 예를 들어 `vkcube`에서도 같은 현상이 나타나므로, 원인은 CamCraft가 아니라 데스크톱과 그래픽 드라이버입니다.

로그(`camcraft.log`)에는 어떤 카드가 사용되었는지 기록됩니다. 두 번째 카드를 사용할 수 있었던 경우에는 `gpu: drawing on the discrete`로 시작하는 줄도 있습니다.

**해결 방법.** 모니터가 연결된 카드를 선택하십시오.
1. `--gpu <part of its name>` 옵션으로 CamCraft를 시작하거나(예: `--gpu "UHD Graphics 630"`), `CAMCRAFT_GPU`를 같은 텍스트로 설정하십시오. 이름은 로그의 `gpu: seen` 줄에 있습니다.
2. 또는 Wayland 대신 X11에서 실행하십시오. 이렇게 하면 외장 카드를 계속 사용할 수 있습니다: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## GPU 컴퓨트가 CPU로 대체됨

로그에 `uncaptured GPU error` 또는 `GPU compute device lost`가 보고될 수 있습니다. 그러면 공유 컴퓨트 장치는 프로세스가 끝날 때까지 비활성화된 상태로 유지됩니다. CamCraft는 첫 번째 실패 원인을 보존하여 한 번만 로그에 기록하고, 이후의 소재 절삭 계산에는 CPU 경로를 사용합니다. 실패한 컴퓨트 장치를 반복해서 다시 생성하지 않습니다.

컴퓨트를 비활성화한 상태로 시작하려면 CamCraft를 시작하기 전에 `CAMCRAFT_GPU_COMPUTE=off`로 설정하십시오. 이 설정은 창을 그리는 어댑터를 선택하지 않습니다. 컴퓨트 대체 기능이 모든 그래픽 드라이버 오류를 복구하는 것은 아닙니다. 창을 렌더링할 수 없으면 위의 창 문제 해결 절차를 사용하십시오. CPU 대체 기능은 검증을 건너뛰지 않으며, 기계의 안전을 입증하지도 않습니다.

## 포스트 처리

다음 메시지는 모두 **Post refused** 창에 표시되며, 파일에는 아무것도 기록되지 않았습니다.

### `no operations to post`

**의미.** 문서에 출력할 작업이 없습니다.

**해결 방법.** 작업을 추가하고 생성한 다음 포스트 프로세서를 다시 실행하십시오.

### `no operations to post: every operation is suppressed`

**의미.** 작업은 있지만 모두 꺼져 있어 프로그램이 비게 됩니다.

**해결 방법.** 프로그램에 포함해야 하는 작업의 억제를 해제하십시오.

### `<operation>: no toolpath yet - generate it first`

**의미.** 작업이 한 번도 생성되지 않아 포스트 프로세서로 출력할 내용이 없습니다.

**해결 방법.** 작업을 선택하고 **Generate**를 클릭한 다음 포스트 프로세서를 다시 실행하십시오.

### `<operation>: inputs moved since generation - regenerate before posting`

**의미.** 작업의 툴패스가 최신 상태가 아닙니다. 생성한 후에 모델, 소재, 공구, 공작물 좌표계 오프셋 또는 작업 자체의 설정이 변경되었습니다. 작업 페이지에도 같은 상태가 그 이유와 함께 `Stale`로 표시됩니다.

**해결 방법.** 작업을 선택하고 **Generate**를 클릭하십시오. 오래된 상태의 작업을 모두 찾으려면 작업 페이지에서 `Stale` 표시를 확인하십시오. 공구 라이브러리 파일에서 이름이 같은 공구를 불러온 경우에도 그 공구를 사용하는 작업이 오래된 상태가 되므로, 해당 작업을 다시 생성하십시오.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**의미.** 작업을 만들 때 사용한 공구가 삭제되었거나, 더 이상 공구가 아니거나, 이 종류의 작업을 절삭할 수 없습니다(메시지에 작업에 필요한 것이 명시됩니다). 다시 생성해도 해결되지 않으므로, 해당 이름을 명시하여 포스트 프로세서 출력이 차단됩니다.

**해결 방법.** 작업을 열고 Geometry 탭에서 적합한 공구를 선택한 다음(또는 공구를 다시 추가한 다음) **Generate**를 다시 실행하십시오.

### `<operation>: tool <n> is not in the library`

**의미.** 작업의 공구 번호가 문서의 공구 라이브러리에 없습니다.

**해결 방법.** 공구를 추가하거나 작업에 사용할 다른 공구를 선택한 다음 다시 생성하십시오.

### `post blocked - <operation>: <n> warning(s): ...`

**의미.** 작업 자체의 검사에서 툴패스에 안전하지 않은 요소가 발견되었습니다. 표시된 이동은 뷰포트에 표시됩니다. 아래 행에서는 자주 발생하는 경고를 설명합니다.

**해결 방법.** 경고를 읽고 각 경고에 명시된 설정이나 형상을 수정한 다음 다시 생성하십시오.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**의미.** 전체 프로그램을 시뮬레이션한 결과, 여러 격자 셀에서 부품의 재료가 제거된 것이 발견되었으며, 가장 큰 깊이와 그 위치가 함께 표시됩니다.

**원인.** 정삭 여유(Stock to leave)가 너무 작거나 음수인 경우, 코너에 비해 공구가 너무 큰 경우, 소재 또는 모델의 상대 위치가 잘못 배치된 경우, 이전 작업의 툴패스가 정삭 표면을 절삭하는 경우.

**해결 방법.**
1. **Simulate**와 **Deviate**를 실행하여 위치를 확인하십시오.
2. 그 위치를 절삭하는 작업을 수정하고(정삭 여유, 공구 및 깊이 확인) 다시 생성하십시오.
3. 포스트 프로세서를 다시 실행하십시오.

### `stock sim did not judge this program: ...`

**의미.** 소재 시뮬레이션이 프로그램을 검사할 수 없었으므로, CamCraft는 프로그램이 안전하다고 판단할 수 없습니다. 작업을 검사하는 다른 검사도 없는 경우에는, 판정 없이 통과시키지 않고 포스트 프로세서 출력을 거부합니다.

**해결 방법.** 콜론 뒤의 이유를 읽으십시오. 일반적인 이유는 소재가 없거나(아래의 `no stock yet` 항목 참조) 작업에 최신 결과가 없는 것입니다. 소재를 설정하고, 명시된 작업을 다시 생성한 다음 포스트 프로세서를 다시 실행하십시오.

### `<operation> carries no generator-time verify verdict`

**의미.** 작업의 툴패스가 생성 시에 실행되는 안전 검사 없이 생성되었으므로, 어떤 검사도 이를 판정하지 않았습니다.

**해결 방법.** 작업을 다시 생성하십시오.

## 업데이트 후 작업이 오래된 상태가 됨

새 빌드에서는 툴패스 생성기의 결함이 수정될 수 있습니다. 그러한 수정으로 툴패스가 달라지는 경우, 수정 전에 프로젝트에 저장된 각 캐시 툴패스는 한 번 오래된 상태로 표시됩니다. 포스트 프로세서를 실행하기 전에 해당 작업을 다시 생성하십시오. 그러면 이전의 잘못된 이동이 아무 알림 없이 출력되는 일은 결코 없습니다.

## Verify 경고(충돌)

다음 경고는 작업 페이지와 뷰포트에 표시되며, 포스트 프로세서 출력을 차단합니다.

### `shank/holder at move <n> collides with the uncut stock` (또는 `... the part or an island`)

**의미.** 해당 이동에서 공구의 섕크 또는 공구 홀더가 재료 안으로 들어갑니다. 깊이에 비해 공구가 너무 짧거나, 공간에 비해 공구 홀더가 너무 넓습니다.

**해결 방법.** 더 긴 공구를 사용하거나 돌출 길이를 늘리거나(**Tools**에서 공구의 홀더와 길이 설정), 더 가는 공구 홀더를 사용하거나, 절입 깊이(step-down)를 줄인 다음 다시 생성하십시오.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**의미.** 공구 홀더가 부품 또는 미절삭 소재에 홀더의 안전 거리보다 더 가깝게 접근합니다.

**해결 방법.** 위와 같습니다. 돌출 길이를 늘리거나 더 작은 공구 홀더를 사용하십시오.

외부 프로그램(CamCraft가 생성하지 않은 프로그램)의 NC 시뮬레이션도 공구를 장착된 상태 그대로 읽습니다. 즉, 단순한 원통이 아니라 돌출 길이, 작도된 넥, 홀더 바디를 읽어 부품에 대해 판정합니다. 따라서 이러한 프로그램에서 홀더 칼라가 부품에 부딪히면 시뮬레이션의 바디 발견 항목으로 보고되며, 아무 알림 없이 통과되지 않습니다.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**의미.** 급속 이동이 소재 위가 아니라 소재를 관통하여 지나가게 됩니다. 이동이 안전 거리 평면 아래에 있거나, 안전 거리 평면에 있는데 그 평면 자체가 소재 안에 있습니다. 두 번째 경우에는 작업에 높이 값이 포함된 `Clearance in stock: ...` 메모도 표시됩니다.

**해결 방법.** 작업의 Heights 탭에서 안전 거리 높이를 소재 상단 이상으로 올리고 다시 생성하십시오. 이전 작업에서 소재 윗면을 페이싱하여 낮춰도 소재 안에 있는 안전 거리 평면 문제는 해결되지 않습니다. 작업의 첫 번째 이동은 여전히 시작 시점 상태의 소재를 피해 지나가야 합니다(아래의 첫 급속 이동 항목 참조).

포스트 프로세서로 출력한 프로그램이나 외부 프로그램의 NC 시뮬레이션은 프로그램 순서대로 소재를 절삭하면서, 각 급속 이송을 앞선 이동들이 남긴 소재를 기준으로 판정합니다. 따라서 아직 절삭되지 않은 소재 안으로 들어가는 급속 이송도 여기에서 발견됩니다. 검사가 주어진 계산 한도 안에 도달하지 못한 급속 이송은 "rapid move <n> was not judged (station budget spent)"(급속 이송이 판정되지 않음, 계산 한도 소진)로 표시됩니다. 이것은 합격이 아닙니다.

### `tool meets the part on rapid move <n>`

**의미.** 공구, 공구의 섕크 또는 홀더가 급속 이동 중에 완성 부품에 닿습니다. 이 이동은 수평 이동뿐 아니라 상승이나 하강일 수도 있습니다. 위의 소재 관련 메시지와는 다릅니다. 안전 거리 평면은 올바를 수 있습니다. 진단에서는 부품에 닿는 급속 이송을 소재 관련 급속 이송과 분리된 별도 그룹에 이동 번호와 함께 표시합니다. MCP `verify`는 `rapid_in_part` 종류로 보고합니다. 이 검출 결과는 포스트 프로세서 출력을 차단합니다.

**해결.** 뷰포트에서 메시지에 표시된 번호의 이동을 선택하십시오. 진입 이동이나 연결 이동을 부품에서 떨어뜨리거나, 후퇴 높이 또는 안전 거리 높이를 높이거나, 더 짧거나 가는 공구 어셈블리를 사용하십시오. 그런 다음 다시 생성하십시오.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**의미.** 공구 교환 후 기계는 공구가 테이블 평면상의 어느 위치에 있는지 알지 못합니다. 먼저 안전 거리 높이까지 올라가거나 내려간 다음, 그 높이에서 작업의 시작점으로 수평 이동합니다. 이 이동은 소재의 어느 부분이나 어느 고정구 위로도 지나갈 수 있습니다. (Haas 포스트 프로세서는 기계 파일에 기계의 안전 높이가 지정되어 있으면 대신 그 높이까지 올라가고, 작업의 시작점에서 내려옵니다. 검사는 동일합니다.) 여기에서는 안전 거리 높이 `Z<h>`가 소재 또는 고정구의 상단(`Z<t>`)보다 낮으므로 이 이동이 거기에 부딪힐 수 있습니다. 공구가 어디에서 오는지 알 수 없으므로, 검사는 시작 시점 상태의 소재 전체와 셋업의 모든 고정구를 그 위치에 관계없이 확인합니다. 기울인(3+2) 작업에서는 높이를 기울어진 평면의 원점에서부터 기울어진 공구를 따라 측정합니다.

**해결.** 작업의 Heights 탭에서 안전 거리 높이를 `Z<t>`보다 높게 올리고 다시 생성하십시오. 이는 앞선 작업에서 이미 절삭한 포켓 안의 작업에도 적용됩니다. 해당 작업의 안전 거리 높이는 여전히 시작 시점 상태의 소재 상단과 각 고정구의 상단보다 높아야 합니다.

포스트 프로세서 출력과 **Verify**는 다시 생성하지 않고도 현재 상태의 고정구와 소재를 기준으로 이 검사를 다시 수행합니다. Generate 이후에 추가하거나 높인 고정구는 포스트 프로세서 출력 시 검출되며, 첫 이동에 걸리지 않도록 옮긴 고정구는 더 이상 출력을 막지 않습니다. 이 새 확인이 끝까지 완료되지 못하거나 기계 테이블을 판정할 수 없으면 마지막 Generate의 판정이 유지되며, 포스트 프로세서의 출력 줄에 그 사실이 표시됩니다. 작업 페이지에는 작업을 다시 생성할 때까지 마지막 Generate의 판정이 표시됩니다.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**의미.** 위 항목과 같은 검사이며, 기울인(3+2) 작업에 대한 것입니다. 높이는 기울어진 공구를 따라 측정합니다. `<h>`는 작업에 설정된 안전 거리 높이이고, `<t>`는 같은 방식으로 측정한 소재 또는 고정구의 가장 높은 모서리입니다. 가장 높은 모서리는 틸팅으로 들어 올려지는 쪽에 있으므로, 소재가 수평으로 놓였을 때의 소재 상단보다 높을 수 있습니다.

**해결.** 작업의 Heights 탭에서 안전 거리 높이를 최소 `<d>` mm 올리고 다시 생성하십시오.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**의미.** 공구, 홀더 또는 급속 이송이 셋업의 바이스, 클램프 또는 기타 고정구에 부딪힙니다. 검사는 장착된 상태 그대로의 공구, 즉 돌출 길이, 공구에 그려 넣은 넥 형상, 홀더 바디를 사용합니다. 포스트 프로세서로 출력한 프로그램의 NC 시뮬레이션도 같은 장착 형상을 고정구에 대해 판정합니다.

**해결.** 셋업의 Fixtures 페이지에서 고정구를 옮기거나 크기를 변경하십시오. 또는 작업이 고정구를 피하도록 변경하십시오(더 긴 공구, 다른 접근 방식). 어느 경우든 그런 다음 다시 생성하십시오.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**의미.** 셋업에 공작물 고정 장치가 있는데, 기계 파일에 스핀들 하우징의 크기가 지정되어 있지 않아 고정구 검사가 스핀들 하우징 없이 실행되었습니다(또는 장착된 기계가 없으며, 이 경우 해당 줄에는 "no machine is mounted"(장착된 기계 없음)라고 표시됩니다). 공구, 섕크, 홀더는 검사되었습니다. CamCraft는 하우징 크기를 절대 임의로 가정하지 않습니다. 검증 보고서와 NC 시뮬레이션 모두 이 줄을 표시합니다. 이것은 "not judged"(판정 안 됨) 줄이며, 합격이 아닙니다.

**해결.** 기계의 헤드에 스핀들 바디의 직경과 길이를 지정하거나(`.mch` 파일의 `body_diameter` 및 `body_length`), 이 값이 지정된 기계를 장착한 다음 다시 검증하십시오. 그때까지는 기계에서 스핀들 하우징과 공작물 고정 장치 사이의 안전 거리를 확인하십시오.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**의미.** 셋업에 공작물 고정 장치가 있는데, 기계 파일에는 스핀들 노즈만 지정되어 있습니다(`body_nose_only: true`). 고정구 검사는 공구, 섕크, 홀더, 노즈는 판정했지만 노즈 위의 더 넓은 스핀들 헤드는 판정하지 않았습니다. Tormach PCNC 770 및 PCNC 1100 파일은 이 줄을 표시합니다. Tormach는 노즈 크기는 공개하지만 헤드의 전체 형상은 공개하지 않습니다. 이것은 "not judged"(판정 안 됨) 줄이며, 합격이 아닙니다.

**해결.** 기계에서 스핀들 헤드와 높이가 높은 공작물 고정 장치 사이의 안전 거리를 확인하십시오. 헤드의 형상을 알고 있으면, 기계 파일의 사용자 사본에 그 형상을 포함하는 바디를 지정하고 `body_nose_only`를 제거하십시오.

### `flat or bull-nose rest unmeasured from move <n>`

**의미.** Envelope 검증기는 직선이면서 공구가 수직인 플랫 엔드밀 또는 불노즈 절삭 이동의 과절삭 여부를 모델 솔리드에 대해 검사했지만(원호 이동이나 기울어진 이동은 안전을 위해 과절삭으로 처리합니다), 이러한 커터에 대해 남은 소재는 측정하지 않았습니다. 3D Finish Waterline의 경우에는 지정된 Stepdown(절입 깊이)에서 남은 소재를 측정합니다. 다만 모델의 면 수가 검사에서 샘플링하는 수보다 많거나, 레벨 범위 안에 아래를 향한 면이 있으면 이 경우에도 이 경고가 표시됩니다. MCP `verify`는 이를 `rest_unjudged` 종류로 보고합니다.

**해결.** 측정되지 않은 남은 소재는 절대 영으로 간주하지 않으므로, 이 경고는 포스트 프로세서 출력을 보류합니다. Envelope 정삭 작업에는 볼 커터를 사용하거나, 포스트 프로세서로 출력하기 전에 작업 모드와 공구 종류를 확인하십시오.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**의미.** 플랫 엔드밀 또는 불노즈를 사용한 3D Finish Waterline은 커터가 도달할 수 없는 소재를 남깁니다. 그 위치에서 모델에 닿도록 커터를 놓으면 인접한 면을 파고들게 됩니다. 일반적인 원인은 공구보다 반경이 작은 내측 코너입니다. 표시되는 숫자는 이 작업의 절삭을 기준으로 측정한, 가장 많이 남은 소재량입니다. MCP `verify`는 이를 `rest_unformed` 종류로 보고합니다.

**해결.** 이후 작업에서 해당 코너를 가공하더라도 이 경고는 포스트 프로세서 출력을 보류합니다. 반경이 코너 반경보다 크지 않은 공구를 사용하십시오.

## 기계 한계

### `machine <name>: <n> limit problem(s): ...`

**의미.** 프로그램이 장착된 기계에 명시된 능력을 초과하는 것을 요구합니다. 각 문제는 항목별로 표시됩니다. 자주 보게 되는 두 가지는 다음과 같습니다.

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>`(또는 `below`): 주축 회전수가 기계의 범위를 벗어납니다.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: 이동이 축의 끝을 넘어갑니다.

**원인.** 프로그램이 실제로 기계의 범위를 벗어났거나, 기계 파일의 수치가 잘못되었습니다.

**해결 방법.**
1. rpm의 경우, 작업의 주축 회전수(또는 공구의 주축 회전수)를 변경하십시오.
2. 스트로크의 경우, 이동이 스트로크 안에 유지되도록 공작물 좌표계 오프셋이나 부품을 옮기거나, 다른 기계를 선택하십시오.
3. 기계 파일의 수치가 잘못된 경우, 기계 설명서와 대조하여 기계 편집기에서 수정하십시오.

## 소재, 셋업 및 고정구

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**의미.** 작업을 계산하려면 소재가 필요한데, 셋업에 소재가 없습니다.

**해결.** Setup > Stock으로 이동해 소재를 정의한 다음([셋업](@/guide/set-up/setups.md) 참조) 다시 생성하십시오. 바이스 대화 상자에도 같은 내용이 다른 말로 표시됩니다. 바이스는 가져온 모델이 아니라 소재를 물립니다.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**의미.** 바이스와 소재가 겹치므로 바이스를 배치할 수 없습니다.

**해결.** 바이스를 소재와 겹치지 않게 옮기고(또는 Stock 페이지에서 소재의 크기나 위치를 수정하고) 다시 배치하십시오.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**의미.** 남겨 둘 부품 재료 주위를 가공하는 소재 기준(stock-source) 2D Pocket(포켓), 2D Adaptive 또는 2D Offset(오프셋) 작업에서, 영역 제한 설정과 정삭 여유를 적용하고 나면 소재 띠 안의 어디에도 커터를 배치할 수 없습니다. 소재와 부품 사이의 띠가 직사각형이면 메시지에 `(minimum side width <w>)`가 포함됩니다. 곡선형, 오목형 또는 아일랜드가 여러 개인 띠에서는 이 폭이 생략됩니다. 모든 길이는 문서 단위입니다.

**해결.** 더 작은 공구를 사용하거나, Setup > Stock 설정에서 소재 여유 폭을 늘리거나, 정삭 여유를 줄이거나, 대신 **2D Contour**(윤곽)로 부품의 바깥쪽을 절삭하십시오.

## 도구

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**의미.** 선반 공구에 인서트 방향이 없으므로, 어느 코너가 터치 오프되는지를 CamCraft가 판단할 수 없습니다.

**해결.** 공구 편집기에서 공구를 열고, 선반 방향을 인서트에 맞는 1부터 9까지의 번호로 설정하십시오.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**의미.** 직접 그렸거나, 가져왔거나, 라이브러리에서 선택한 홀더가 승인되지 않았습니다. 그 이유가 뒤에 표시됩니다. 라이브러리 홀더의 경우 `a Ø<d> mm shank does not fit - the holder takes <sizes>` 또는 `there is no holder '<name>' in the holder library`일 수 있고, 공구 바디의 경우 `the tool body reaches into the flutes`일 수 있습니다.

**해결.** 공구의 섕크를 끼울 수 있는 홀더를 선택하거나, 프로파일이 섕크 끝에서 시작하도록 수정한 다음 다시 적용하십시오. 프로파일이 승인될 때까지 공구에는 원통형 홀더가 유지됩니다.

## 프로그램이 저장되지 않음

### `cannot write <path>: <reason>`

**의미.** 선택한 위치에 NC 프로그램을 저장할 수 없었습니다. 포스트 프로세서 출력은 전혀 이루어지지 않았습니다.

**원인.** 폴더가 없거나 읽기 전용이거나, 파일이 다른 프로그램에서 열려 있거나, 디스크가 가득 찼습니다.

**해결 방법.** 다른 곳에서 열려 있는 파일을 닫고, 쓰기 가능한 폴더를 선택한 다음, 포스트 프로세서를 다시 실행하세요.

### `<operation>: no post resolved for its setup`

**의미.** 해당 작업의 셋업에 포스트 프로세서가 없습니다.

**해결 방법.** 셋업의 Post 페이지를 열고 내장 포스트 프로세서를 선택하거나, **Load post (.cps)** 항목으로 `.cps` 포스트 프로세서 스크립트를 불러오세요.

## 모델 가져오기

### `file is empty`

**의미.** 선택한 파일에 내용이 없습니다.

**해결 방법.** CAD 프로그램에서 모델을 다시 내보내고 새 파일을 가져오세요.

### `corrupt STL: <reason>` (`corrupt OBJ: ...`, `corrupt STEP: ...`도 해당)

**의미.** 파일을 확장자가 나타내는 형식으로 읽을 수 없습니다. 콜론 뒤의 이유는 어디에서 문제가 생겼는지 알려 줍니다. 아무것도 가져오지 않았습니다.

**원인.** 복사나 다운로드 실패로 중간에 잘린 파일, 다른 확장자로 이름을 바꾼 파일, 모델이 아닌 것을 기록한 내보내기입니다.

**해결 방법.** CAD 프로그램에서 다시 내보내고, 그 프로그램에서 파일이 열리는지 확인하세요.

### `STEP model not meshed: <reason>`

**의미.** STEP 파일은 읽었지만, CamCraft가 한 바디에 대해 가져오기 공차 이내를 유지하는 메시를 만들지 못했습니다. 이유에는 해당 바디의 이름과 메시 생성이 중단된 원인이 표시됩니다. 아무것도 가져오지 않았습니다. 공차를 벗어난 메시는 툴패스에 절대 사용하지 않습니다.

**원인.** 대부분은 파일의 결함이 아니라 메시 생성기의 한계입니다. 예를 들어 `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm`은 삼각형이 아직 표면에서 0.27 mm 벗어난 상태에서 메시 생성기가 0번 면의 세분화를 중단했으며, 가져오기에는 0.005 mm가 필요하다는 뜻입니다. 다른 이유로는 공차에 비해 너무 큰 바디나 닫히지 않는 메시가 표시됩니다.

**해결 방법.** `capped` 처리된 면이나 모서리는 해당 표면이나 곡선을 더 단순한 형태(예: 3차 B-스플라인)로 다시 내보내거나, 부품의 STL을 가져오세요. 그 밖의 이유라면 모델을 다시 내보내거나 STL을 가져오세요.

### STEP 곡선 세분화 거부

**의미.** 모서리 또는 스윕 곡선이 불연속이거나, 유한하지 않은 점을 생성하거나, 제한된 계산 한도를 초과합니다. 메시지에는 해당 모서리와 쉘, 또는 스윕 면이 표시됩니다. CamCraft는 세분화에 끝없이 시간을 쓰지 않고 해당 가져오기를 중단합니다.

**해결 방법.** 원본 형상을 수정하거나 다시 내보내세요. 연결된 B-스플라인 노트는 유효할 수 있지만, 실제 불연속(점프)은 느슨한 공차로도 안전하게 만들 수 없습니다.

같은 면을 두 번 이상 나열하는 쉘은 어떤 면도 메시로 만들기 전에, 쉘을 읽는 시점에 거부됩니다. 메시지에는 해당 면이 표시됩니다(예: "face #53 is used twice"). 원본 모델을 수정하세요. 이를 통과시키려고 공차를 넓히지 마세요.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**의미.** 거부가 아니라 참고 알림입니다. 서피스 모델(닫힌 솔리드가 아닌 시트)에서 두 면의 열린 모서리가 나란히 이어지지만 연결되어 있지 않습니다. 즉, 시트 내부에 균열이 있습니다. 알림에는 각 면 쌍이 한 번씩 표시되고(처음 여덟 개 다음에는 "and N more"), 가장 넓은 틈도 표시됩니다. 시트는 이전과 같이 가져옵니다. 매우 큰 시트의 경우에는 대신 "the free edges of the sheet were not checked for gaps between its faces"가 표시됩니다.

**해결 방법.** 균열이 툴패스에 영향을 준다면, CAD 프로그램에서 해당 면들을 스티치하거나 꿰맨 다음 파일을 다시 가져오세요.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**의미.** 솔리드를 닫힌 메시로 만들 수 없었고, CamCraft가 열린 채 남는 면을 특정할 수 없었습니다. 어떤 메시지도 가리키지 않는 구멍이 있는 모델을 제공하는 대신 가져오기를 거부합니다.

**해결 방법.** CAD 프로그램에서 솔리드를 수정하거나 다시 내보내세요.

### 모서리에서 벗어난 꼭짓점 때문에 STEP 가져오기 거부

**의미.** 복구 후에도 솔리드에 가져오기 한계보다 큰 끝점 틈이 남아 있습니다. 파일에 공차가 명시되지 않은 경우 한계는 0.001 mm입니다. 공차가 명시된 파일에는 0.001~0.01 mm 범위 내에서 그 공차가 적용됩니다. 거부 메시지에는 사용한 한계, 틈, 그리고 틈이 가장 큰 꼭짓점의 좌표가 밀리미터 단위로 표시되므로(예: `vertex (40.000000, 40.000000, 60.500000) mm`), CAD 프로그램에서 해당 위치를 찾을 수 있습니다.

**해결 방법.** 해당 꼭짓점에서 모델을 수정하거나 다시 내보내세요.

일부 파일은 이전보다 문제없이 읽힙니다. 커널이 면 위에 생성한 곡선이 모서리에 반올림 오차만큼 못 미쳐 끝나는 경우(코너 반경 위의 Fusion 타원 모서리)에도 솔리드가 더 이상 거부되지 않습니다. 곡선 모서리가 표면에서 벗어나 있고 공차를 명시한 파일은, 모서리 틈이 허용하는 범위까지, 요청한 것보다 느슨한 공차로 한 번 더 메시를 만들 수 있습니다. 이렇게 만든 모델은 정밀도가 낮아지며 검사에서도 그렇게 취급됩니다. 그렇게 해도 메시를 만들 수 없는 파일은 거부되며, 메시지에는 요청한 공차가 표시됩니다. 이제 STEP 읽기를 취소하면 모서리가 많은 면의 곡선 생성 중에도 중단됩니다.

### 모델 '<model>'이(가) `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**의미.** 모델은 검토용으로 불러왔지만, 닫힌 STEP 쉘에 메시 생성 후 누락된 벽이 있습니다. 모델 페이지와 가져오기 상태에 해당 구멍이 표시됩니다. 이 모델에 대한 과절삭 검사는 신뢰할 수 없으므로, 모델의 모든 작업은 포스트 프로세서 단계에서 거부됩니다.

**해결 방법.** 모델을 다시 내보내거나 정상적인 STL을 가져오세요. 패싯 한도를 높이면 거친 표면은 개선되지만, 이러한 누락된 벽은 해결되지 않습니다. 공구 바디와 고정구 가져오기는 이러한 쉘을 불완전한 상태로 불러오지 않고 여전히 거부합니다.

### `unsupported file type: <ext>`

**의미.** CamCraft는 STEP, STL, OBJ 파일을 읽습니다. 이 확장자는 그중 어느 것도 아닙니다.

**해결 방법.** 모델을 STEP(가장 좋으며 정확한 표면이 유지됨), STL 또는 OBJ로 내보내세요.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**의미.** IGES 파일(`.iges`, `.igs`)과 네이티브 CAD 파일(예: `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`)은 형식 이름을 명시한 메시지와 함께 거부됩니다. CamCraft에는 이 파일들을 읽는 기능이 없습니다. 데스크톱 앱의 **Settings > Tools and import**에는 네이티브 파일을 STEP으로 변환하는 변환기를 위한 **cadmpeg program** 행이 있지만, 아직 이를 거쳐 변환되는 네이티브 형식은 없습니다. 브라우저 빌드에서는 같은 파일이 가져오기를 시작하기 전에 거부됩니다.

**해결 방법.** CAD 프로그램에서 모델을 STEP으로 다시 내보내세요.

### `model exceeds the import limit`

**의미.** 모델의 패싯 수가 가져오기에서 담을 수 있는 수보다 많습니다.

**해결 방법.** 더 거친 메시를 내보내거나 STEP 파일을 내보내세요(STEP은 가져올 때 한도에 맞춰 테셀레이션됩니다).

### `imported mesh contains non-finite coordinates`

**의미.** 파일에 숫자가 아닌 좌표가 있어 모델을 신뢰할 수 없습니다.

**해결 방법.** CAD 프로그램에서 모델을 수정하거나 다시 내보내세요.

### `the STEP file states no length unit`

**의미.** STEP 파일의 단위 컨텍스트에 길이 단위가 없습니다. CamCraft는 추측한 단위로 모델을 읽지 않습니다. 추측이 틀리면 부품이 25.4배 너무 크거나 너무 작아지기 때문입니다.

**해결 방법.** 데스크톱 앱에서는 가져오기 중에 표시되는 **Length unit** 질문에서 단위를 선택하세요. 스크립트나 MCP 클라이언트는 `units`를 `"mm"` 또는 `"in"`(으)로 설정하여 파일을 다시 가져옵니다. 공구 홀더나 고정구의 경우에는 단위를 명시하여 파일을 다시 내보내세요. CamCraft는 답변을 저장하지 않습니다. 연결된 파일이 변경된 후의 가져오기를 포함하여, 해당 파일을 다음에 가져올 때 다시 묻습니다.

### `the file states two length units (<a> mm and <b> mm per unit)`

**의미.** STEP 파일에 길이 단위가 두 개 이상 선언되어 있고 서로 일치하지 않습니다. CamCraft는 부품의 축척을 추측하지 않고 거부합니다.

**해결 방법.** 길이 단위를 하나만 사용하여 STEP 파일을 다시 내보내세요. 인치 단위 파일이 25.4배 너무 작거나 크게 들어온다면 단위를 명시하지 않고 내보낸 것입니다. 모델 페이지에서 크기를 확인하고 밀리미터 단위로 다시 내보내세요.

### 가공용 메시가 거부되거나 다시 시도되는 경우

가공용 메시는 과절삭 검사가 읽는 표면입니다. 모델에 대해 측정한 편차가 요청한 공차를 초과하면, CamCraft는 모든 합격 검사를 유지한 채 현을 절반으로 줄여 한 번 다시 시도하고, 더 미세해진 현을 메시 보고서에 기록합니다. 스플라인 면과 회전 면의 편차는 직교 투영으로 측정하며, 편차 상한은 샘플 점뿐만 아니라 샘플 점 사이의 표면까지 포함합니다. 상한이 여전히 공차를 초과하는 메시는 이름을 명시한 메시지와 함께 거부됩니다. 더 단순한 면으로 모델을 다시 내보내거나, 부품이 허용하는 경우에만 더 느슨한 공차를 받아들이세요.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**의미.** 패싯 한도를 넘지 않도록 STEP 모델을 일반적인 상한보다 거칠게 테셀레이션했으며, 모델 페이지에 그 내용이 표시됩니다.

**해결 방법.** 더 정밀한 검사가 필요하면 모델 페이지에서 **STEP facet budget**을 높이고 다시 가져오세요. 면이 세분화 계산 상한에 도달했거나 곡면을 측정할 수 없었던 경우에는 한도를 늘려도 도움이 되지 않습니다. 모델을 다시 내보내거나 STL을 가져오세요.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**의미.** 해당 작업의 안전 검사에는 가져온 것보다 더 정밀한 모델이 필요하므로, 판정 없이 통과시키지 않고 포스트 프로세서 출력을 차단합니다. 관련 형식의 메시지는 `imported too coarsely to verify; re-import with a larger STEP facet budget`(으)로 끝납니다. 다른 두 가지 형식은 원인을 명시합니다: `imported too coarsely to verify because a face hit the refinement evaluation cap` 및 `imported too coarsely to verify because a curved face could not be measured`. 원인은 편집, 실행 취소, 프로젝트 파일을 거쳐도 모델과 함께 유지됩니다.

**해결 방법.** 메시지의 지시를 따르세요. 일반 형식의 경우에는 더 큰 **STEP facet budget**으로 모델을 다시 가져온 다음 재생성하세요. 계산 상한에 도달했거나 곡면을 측정하지 못한 경우에는 한도를 늘려도 도움이 되지 않습니다. CAD 프로그램에서 모델을 다시 내보내거나 STL을 가져온 다음 재생성하세요.

## 선삭

### `Facing needs a turning insert, '<tool>' is a <kind>`

**의미.** 선삭 작업에 선삭 인서트가 아닌 공구가 지정되었습니다. Profile Rough, Profile Finish, Chamfering, Taper Turning, Multi-Pass Turning의 메시지도 같은 문구로 시작합니다.

**해결 방법.** 작업의 Geometry 탭에서 선삭 인서트를 선택하십시오.

### `the part's axis of revolution is not the lathe spindle: ...`

**의미.** 부품이 기울어져 있거나 스핀들 중심선에서 벗어나 있어, 포스트 출력된 그대로 선삭하면 테이퍼나 편심 형상이 절삭됩니다. 메시지에 기울기와 오프셋이 표시됩니다.

**해결 방법.** 메시지의 안내대로 부품의 축을 월드 Z에 정렬하고 공작물 좌표계 오프셋을 스핀들 중심선에 오도록 옮긴 다음 다시 생성하십시오.

### `a Plasma Profile operation cannot be posted through a lathe post` (Probe(프로브)에도 해당)

**의미.** 선반 포스트 프로세서는 공작물을 공구의 회전 속도로 회전시키므로, 선삭이 아닌 작업은 잘못 출력됩니다. `a <kind> operation would be posted on the work spindle`(으)로 시작하는 메시지는 밀링 작업에 대한 같은 거부입니다.

**해결 방법.** 해당 기계용 포스트 프로세서로 출력하거나, 기계에 C축 라이브 툴링이 있으면 그것으로 절삭하거나, 작업을 억제하십시오.

## 플라즈마

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**의미.** 작업의 공구가 토치가 아닙니다.

**해결 방법.** 토치 공구를 선택하십시오. 토치 공구의 직경이 커프 폭입니다.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**의미.** 플라즈마 작업에 툴패스가 없어 절단 순서 검사와 커프 검사에서 판정할 대상이 없었습니다.

**해결 방법.** 작업을 선택하고 **Generate**를 클릭한 다음 포스트 프로세서로 다시 출력하십시오.

### `the 3D stock sim does not run for plasma`

**의미.** 오류가 아닙니다. 보고서의 내용은 토치가 3D 소재 시뮬레이션이 아니라 플라즈마 규칙(절단 순서, 커프 교차 등)으로 판정된다는 뜻입니다.

**해결 방법.** 필요 없습니다. 플라즈마 규칙이 프로그램을 거부하면 포스트 프로세서가 문제를 알려 줍니다.

## 문제 신고 또는 기능 요청

상태 표시줄에서 **Debug info** 옆에 있는 **Report an issue**를 여십시오. 짧은 제목을 입력한 다음 **Report a bug** 또는 **Request a feature**를 선택하십시오. CamCraft가 브라우저에서 미리 작성된 GitHub 이슈를 엽니다. 제목, 진단 정보, bug 또는 enhancement 레이블이 채워져 있습니다. 어떤 일이 있었는지와 이를 재현하는 단계를 추가한 다음 GitHub에서 이슈를 제출하십시오. 브라우저를 여는 것만으로는 이슈가 제출되지 않습니다.

같은 버튼은 애플리케이션 창 전체의 스크린샷을 요청하여 클립보드에 복사합니다. 이미지를 GitHub 이슈 설명에 붙여 넣으십시오. 상태 표시줄에서 복사가 확인되거나 스크린샷이 도착하지 않았다고 알려 줍니다. 중복을 피하려면 먼저 열려 있는 이슈를 확인하십시오. CamCraft가 창 이미지를 다시 읽을 수 없으면 상태 표시줄에 그렇게 표시되며 복사 중 상태에 머무르지 않습니다. 전체 텍스트 보고서는 유지됩니다.

## AI Chat 연결 설정

**View > Panels**에서 **AI Chat**을 여십시오. **Provider**와 **Model**을 선택하십시오. 데스크톱 빌드는 Anthropic, OpenAI(ChatGPT 모델), Gemini, Ollama를 지원합니다. 패널의 모든 로컬 프리셋은 Ollama를 사용합니다. 패널에는 엔드포인트 입력란이 없습니다. 다른 런타임과 외부 에이전트는 [AI 가이드](../../automate/ai/)를 참조하십시오. 클라우드 키는 먼저 `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` 또는 `GEMINI_API_KEY`에서 가져오고, 그다음에 OS 키체인에서 가져옵니다. 키를 OS 키체인에 저장하려면 패널의 **Set API key...** 항목을 사용하십시오. 키는 프로젝트나 환경설정에 저장되지 않습니다.

**Offline only**(**Settings > AI**에 있음)는 다음 실행에도 기억되며, 이 컴퓨터의 루프백 엔드포인트만 허용합니다. 클라우드 제공자를 사용하려면 이 옵션을 끄십시오. 로컬이 아닌 일반 HTTP 엔드포인트는 거부됩니다. 여기서는 연결 방법을 간단히 안내할 뿐입니다. 전체 설정 절차는 [AI 가이드](../../automate/ai/)를 참조하십시오.

## 아직 다루지 않는 내용

와이어 EDM과 형조 EDM의 거부 메시지는 아직 이 페이지에 없습니다. 여기에 없는 메시지가 나오면 메시지 텍스트와, 가능하면 프로젝트 파일을 함께 첨부하여 [신고해 주십시오](https://github.com/NeoTech/Camcraft/issues).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

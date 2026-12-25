+++
title = "기계 유형"
description = "밀, 라우터, 선반, 밀턴(라이브 툴링), 플라즈마, EDM: 각 유형에서 허용되는 것과, 유형에 따라 셋업 및 포스트 처리가 어떻게 달라지는지 설명합니다."
weight = 3
aliases = ["guide/machines/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/machines.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/machines.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

기계 파일(`.mch`)은 **종류**를 선언합니다: `mill`, `router`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet` 또는 `laser`. 아무것도 선언하지 않은 파일은 축 구성으로 판독합니다(선반의 X/Z 축 쌍이나 선삭용 로터리 축이 없으면 밀로 판독). 플라즈마, EDM, 워터젯, 레이저는 절대 추정하지 않으며 선언해야만 합니다. 종류에 따라 문서에서 허용하는 작업, 선택 목록에 표시되는 포스트 프로세서, 프로그램을 검사할 때 적용하는 한계가 정해집니다. 기계 장착은 [셋업](@/guide/set-up/setups.md)을, 아래 메시지는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오. 기계 파일과 포스트 프로세서의 차이, 그리고 CAD와 기계 사이에서 둘의 위치는 [모델에서 기계까지](@/guide/model-to-machine.md#machine-file-and-post-what-each-one-answers)를 참조하십시오.

| 종류 | 허용되는 작업 계열 | 지원하는 포스트 프로세서 | 기본 제공 기계 파일 |
|---|---|---|---|
| 밀 | 2D 밀링, 3D 밀링, 드릴링, 다중 축 | 모든 밀링 포스트 프로세서 | VMC 3-axis, Tilt-head 5-axis, Tormach, Carvera |
| 라우터 | 밀과 동일한 작업에 라우터 옵션 추가 | 모든 밀링 포스트 프로세서 | Tormach 24R, xsTECH, Sienci AltMill |
| 선반 | 선삭 및 축 방향 드릴 | Fanuc Lathe, Haas Lathe, Tormach PathPilot Lathe, Siemens Sinumerik Lathe(808D 및 801T, 초안), Centroid CNC12 Lathe(초안), Doosan Puma Lathe(초안) | Turning center 2-axis, Tormach 8L, 15L, 15LX |
| 밀턴(라이브 툴링) | 밀링 및 선삭 | Heidenhain Klartext를 제외한 모든 밀링 및 선반 포스트 프로세서 | Multitasking 5-axis |
| 플라즈마 | 플라즈마 프로파일만 | Tormach PathPilot Plasma | Tormach 1300PL |
| 와이어 / 싱커 EDM | 와이어 윤곽(Wire Contour)(와이어 EDM), 싱커 방전(Sinker Burn), 측면 방전(Side Burn)(싱커 EDM) | Generic ISO Wire EDM, Sodick Wire EDM (Mark 21), Sodick Wire EDM (LN2W), Agie Wire EDM (AgieVision), G-EDM Wire EDM, Brother HS Wire EDM, Sinker EDM (ISO) | Sodick ALC400G, Sodick AQ600L(두 파일 모두 EDM 데이터를 완성해야 함), AGIECUT Classic 2S(템플릿, Agie Wire EDM (AgieVision) 포스트 프로세서 전용), G-EDM Wire EDM(템플릿, G-EDM Wire EDM 포스트 프로세서용. 사용하는 기계의 이동 거리와 가공 조건을 입력), Brother HS-70A(이동 거리를 입력하고 예시 조건을 교체). 싱커 기계 파일은 직접 준비 |

**워터젯** 기계 파일에는 직선 X축과 Y축이 필요하며, Z축은 선택 사항입니다. 스핀들, 라이브 툴링, 로터리 축 또는 밀링 절삭유를 명시하면 해당 항목의 이름을 표시하며 거부합니다. 이에 대응하는 **Waterjet nozzle** 공구 종류는 스핀들을 회전시키지 않고(rpm은 반드시 영이어야 함), 양수의 커프가 필요하며, 재질과 두께별 절단 레시피를 저장할 수 있습니다: 절단 이송 속도, 커프, 피어싱 시간, 연마재 지연, 재피어싱 시간, 피어싱 방법. 기계 검사는 원호의 극점을 포함하여 X/Y 이동 거리와 이송 속도 한계를 판정하고, 적용되지 않는 Z 및 스핀들 검사가 무엇인지 알려 줍니다. [워터젯 프로파일](@/guide/operations/operations-waterjet.md) 작업이 이 기계에서 절단합니다. CamCraft는 아직 이 작업을 포스트 처리하지 않습니다: 포스트 게이트는 워터젯 작업을 그 이름을 표시하며 거부하고, 워터젯 기계를 지원하는 내장 포스트 프로세서는 없습니다. 함께 제공되는 `waterjet-iso.cps`는 독립 실행형 포스트 도구를 통해서만 실행되며, 이 도구는 어떤 검사도 하지 않습니다.

**레이저** 기계 파일에는 워터젯 파일과 같은 규칙이 적용됩니다: 직선 X축과 Y축, 선택 사항인 Z축(초점 높이)이 있고, 스핀들, 라이브 툴링, 로터리 축, 절삭유는 없습니다. 공구는 **Laser head**입니다: 스핀들 없음(rpm 영), 양수의 커프, 절단 레시피 없음(출력과 이송 속도는 작업에서 지정). 기계 검사는 동일한 X/Y 이동 거리와 이송 속도 한계를 판정합니다. [레이저 프로파일](@/guide/operations/operations-laser.md) 작업이 이 기계에서 절단하며, 내장 **Grbl 1.1 Laser** 포스트 프로세서(`grbl-laser.cps`, 컨트롤에서 검증되지 않음)가 이를 포스트 처리합니다. 소재 시뮬레이션은 레이저의 재료 제거를 판정하지 않으며, 포스트 게이트가 이를 알려 줍니다.

선택 목록에는 셋업의 기계 종류에 맞는 포스트 프로세서가 표시됩니다. 불러온 포스트 프로세서도 표현할 수 없는 작업이나 이동은 그 이름을 표시하며 거부합니다.

## 밀

기본값입니다. 리본에는 밀링 그룹(2D, Drill(드릴), 3D, Probe(프로브))이 표시됩니다. 파일에 로터리 축이 있으면 로터리 및 다중 축 작업이 있는 Multi-axis 그룹이 추가됩니다. 기울어지는 방향을 명시한 축(틸팅 헤드 또는 트러니언)은 커터를 기울이지만, C 테이블은 부품을 돌리기만 합니다. 기계가 구현할 수 없는 틸팅을 요구하는 프로그램은 거부되며, 메시지에 해당 항목의 이름이 표시됩니다.

3+2, 연속 4축 및 5축 작업의 설정 방법, 이를 허용하는 기계와 포스트 프로세서, 검사 항목은 [4축 및 5축 가공](@/guide/multi-axis/_index.md)을 참조하십시오.

기계 파일에 명시된 경우, 포스트 처리 시 다음 항목을 기계 파일과 대조하여 검사합니다: 축 이동 거리(원호의 볼록 부분 포함), 이송 속도 상한, 스핀들 rpm 범위, 스핀들 출력, 공구 테이블 기준의 공구 길이와 지름, 공구 교환 장치 용량, 로터리 축 문자와 각도.

기계 파일에는 슬라이드의 길이(`stroke`, mm 단위, 축에 지정)도 명시할 수 있습니다. 그러면 검사는 각 위치뿐 아니라 하나의 셋업에서 프로그램이 도달하는 전체 구간을 판정합니다: 500 mm 슬라이드에서 X-300에서 X+300까지의 이동은 거부됩니다. 급속 이송과 원호의 볼록 부분도 포함됩니다. 범위 안에 들어가는 프로그램에도 알림이 표시됩니다. 파일에는 프리셋이 슬라이드의 어느 위치에 있는지가 없기 때문입니다: 프리셋 위치에서 전체 구간이 슬라이드 안에 남는지 컨트롤에서 확인하십시오. 기본 제공 파일은 공개 자료에 슬라이드 길이가 있는 경우에만 스트로크를 명시합니다. 두 자료의 길이가 다르면 파일에는 더 작은 값을 넣습니다(Tormach PCNC 1100의 Z는 16.25 in). 선반이나 플라즈마 테이블은 스트로크를 명시하지 않습니다. 해당 종류에서는 스트로크를 읽는 구간 검사가 없기 때문입니다. 기계 편집기는 축 목록에 스트로크를 표시합니다(예: `stroke 500 mm`). 스트로크를 명시하지 않은 축은 구간을 판정하지 않습니다.

Z 슬라이드는 스핀들을 싣고 있으므로, 그 구간은 게이지 라인에서 측정합니다: 공구 끝의 Z에 공구 길이를 더한 값입니다. 하나의 셋업에서 길이가 다른 두 공구를 사용하면, 평면 프로그램이라도 Z 슬라이드는 두 공구의 길이 차이만큼 더 움직입니다. 길이를 명시하지 않은 공구는 Z 스트로크를 판정할 수 없으며, 검사는 그 공구의 이름을 표시하며 거부합니다. 구간 검사는 포스트 프로세서 실행 시, 패턴 복사본, 외부 프로그램의 NC 시뮬레이션(장착된 공구 길이 사용), 시뮬레이션 뷰어에서 실행됩니다.

포스트 프로세서: Fanuc(기본값), Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Doosan DNM, Makera Carvera, Centroid CNC12 Mill(초안). 기계 파일: `3axis-vmc`, `vmc`, `tilthead`, Carvera 두 종, Tormach 밀 기종들. Tormach PathPilot(`.csv`) 또는 Hurco WinMax(`.TCM`)와 공구 테이블을 교환하려면 [기계 공구 테이블](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)을 참조하십시오.

라이브러리에는 **Makera Z1 Pro**(`makera-z1-pro.mch`)도 있으며, Makera Carvera 포스트 프로세서를 통해 포스트 처리합니다. 이 파일은 X와 Y ±200 mm, Z ±100 mm의 이동 거리, 13000 rpm 스핀들, 그리고 각 축의 절삭 이송 속도와 급속 이송 2000 mm/min을 명시합니다.

**3040 router (FluidNC)**(`fluidnc-3040.mch`)는 범용 3040 취미용 라우터를 위한 밀 파일이며, **FluidNC** 포스트 프로세서를 통해 포스트 처리합니다. 이 포스트 프로세서는 Grbl 1.1 워드를 출력하고, 드릴 사이클은 일반 이동으로, 공구 교환은 `M0`으로 출력하며, 헤더에 이 포스트 프로세서가 기계에서 검증되지 않았다고 명시합니다. FluidNC 구성에 수동 ATC(`atc_manual:`), 공구 교환 장치, `m6_macro:` 또는 여러 개의 스핀들이 있으면 포스트 프로세서의 **Tool change** 옵션을 **T M6**로 설정하십시오: 그러면 모든 공구 교환이 후퇴 이동 후 `T<n> M6`이 되며, 추가 `M0` 정지는 없습니다. 수동 ATC는 여전히 공구를 교환할 수 있도록 일시 정지합니다. 기계 파일에는 특정 제조사의 데이터 시트가 아니라 일반적인 값이 들어 있습니다: X ±300 mm, Y ±400 mm, Z ±70 mm의 이동 거리, 6000에서 24000 rpm의 800 W 스핀들, 수동 콜릿 교환, 절삭유 없음, 안전 후퇴 없음. X와 Y는 2000 mm/min으로 절삭하고 급속 이송은 2500 mm/min입니다. Z는 800 mm/min으로 절삭하고 급속 이송은 1000 mm/min입니다. 포스트 처리하기 전에 Machines 파일 편집기에서 각 값을 사용하는 기계에 맞는지 확인하십시오. **FluidNC 4-axis**(`fluidnc-4axis.mch`)는 +X를 중심으로 하는 A 테이블이 있는 FluidNC 밀의 예제입니다. [포스트 처리](@/guide/check-and-post/posting.md)의 "FluidNC A axis"를 참조하십시오. **Doosan DNM 5700**은 3축 기계이고, **Doosan DNM 5700 + rotary table**은 별도의 로터리 구성입니다. 설치된 하드웨어에 맞는 것을 선택하십시오.

{{ <icon name="tree-machine" /> }} Machine 페이지에는 **Library** 선택기와 **Load other**, **Edit**, **Clear** 동작이 있습니다. 개요에는 파일에 명시된 한계가 표시됩니다. 빈칸은 **not stated**을 뜻합니다. 편집기는 잘못된 입력의 이름을 표시하고, 모든 거부 사항을 해결할 때까지 저장을 막습니다. 편집기는 스핀들 최소/최대 속도 거부 메시지를 스핀들 출력 필드 아래가 아니라 두 속도 필드 아래에만 표시합니다.

Machines 파일 편집기에서는 기계의 축을 추가, 이동, 제거합니다. 또한 직선 축의 방향을 반전하고 로터리 축의 방향을 설정합니다.

트러니언이나 틸팅 헤드의 경우, **Rotaries and limits** 그룹에 각 로터리 축의 필드가 있습니다: **pivot**과 **offset**(숫자 세 개, 예: `0, 0, -80`), 도 단위의 **zero offset**(영점 오프셋), **rollover**(true 또는 false). **Offset**은 해당 로터리 축을 싣고 있는 로터리 축을 기준으로 측정하므로, 다른 로터리 축에 실린 로터리 축에만 있습니다. 로터리 축이 있는 기계에는 **Tool-tip control (RTCP)** 옵션도 있습니다: 로터리 축이 회전할 때 컨트롤이 공구 끝을 제자리에 유지하면 true입니다. 빈 필드는 명시되지 않았음을 뜻합니다.

포스트 프로세서는 기계 파일에서 다음 컨트롤 및 툴링 설정을 읽습니다.

- `controller.haas_control`은 **Control generation**이 **From machine**으로 설정된 경우 Haas 포스트 프로세서에 `classic` 또는 `ngc`를 선택합니다. Haas VF-7 Classic 템플릿은 `classic`을 선택합니다. 이 필드가 없으면 포스트 프로세서는 NGC를 사용합니다.
- `controller.work_offset_max`는 컨트롤의 마지막 프리셋 행입니다. 포스트 프로세서는 이보다 높은 공작물 좌표계 오프셋을 거부하고 해당 셋업의 이름을 표시합니다.
- `general.pallet_changer` 값은 true 또는 false입니다. true는 기계에 팔레트 두 개짜리 셔틀이 있음을 뜻합니다. 이 경우 LinuxCNC 포스트 프로세서는 서로 다른 팔레트를 지정한 두 구간 사이에서, 후퇴 후에, 그 두 이름에 대해서만 M60을 출력합니다. true나 false가 아닌 값은 거부되며, 거부 메시지에 그 항목의 이름이 표시됩니다. 세 번째 팔레트를 지정하거나 일부 구간에만 팔레트를 지정한 프로그램은 거부되며, 거부 메시지에 해당 이름이 표시됩니다. 포스트 프로세서는 프로그램 스트림에서 팔레트를 읽습니다.
- `tooling.marking_head`는 플라스마, 워터젯 또는 레이저 기계의 마킹 헤드를 명시합니다: `{ "dx": 2.0, "dy": -1.0, "on_code": 110, "off_code": 111 }`. `dx`와 `dy`는 절단 헤드를 기준으로 한 마킹 헤드의 위치이며, 파일의 길이 단위를 사용합니다. `on_code`와 `off_code`는 1부터 999까지의 M 코드 번호입니다. 컨트롤이 이미 사용하는 코드(M0-M9, M30, M60, M200-M213)는 거부되며 이때 해당 코드가 명시됩니다. 서로 같은 두 코드, 값이 영인 오프셋, 다른 종류의 기계에 지정한 마킹 헤드도 마찬가지로 거부됩니다. 마킹 헤드로 마킹하는 Center Punch에는 이 블록이 필요합니다.
- `tooling.max_tool_number`는 공구 테이블의 가장 큰 공구 번호입니다. 모든 포스트 프로세서는 이보다 큰 공구 번호를 프로그램을 쓰기 전에 그 번호를 명시하여 거부합니다: "tool number ... is above the machine tool table maximum ...". 공구 번호를 다시 매기거나 기계 파일에 컨트롤의 실제 한계를 명시하십시오. 한계를 명시하지 않은 기계에는 포스트 프로세서 자체의 규칙이 그대로 적용됩니다. 기본 제공되는 Tormach PathPilot 밀은 1000을, PathPilot 선반은 99를 명시합니다.
- `tooling.d_number: "tool-number"`를 지정하면 Siemens 840D 포스트 프로세서가 공구 번호 T와 같은 절삭날 D를 씁니다.
- `tooling.spindle_mount`는 스핀들의 테이퍼를 명시합니다. SK50을 포함하여 홀더 라이브러리의 각 테이퍼는 모두 스핀들 장착 규격입니다.
- `tooling.tool_change`로 수동 공구 교환을 명시할 수 있습니다: `manual` 또는 `manual-retract-top`. 해당 수동 공구 교환을 쓰지 않는 포스트 프로세서는 그런 기계를 이름을 명시하여 거부합니다.
- `tooling.manual_change_verified`는 `manual-retract-top` 기계가 해당 절차에 대해 점검되었음을 명시합니다: `{ "m92_is_change_position": true, "halts_on_m0": true }`. 첫 번째 플래그는 M92 Z 데이텀이 상부 공구 교환 위치라는 뜻입니다. 두 번째 플래그는 컨트롤이 M0에서 프로그램을 정지한다는 뜻입니다. 각 플래그는 기계에서 직접 확인한 후에만 설정하십시오. 두 Heidenhain 포스트 프로세서는 두 플래그가 모두 true가 아니면 `manual-retract-top` 기계를 거부하며, 메시지에는 누락된 각 플래그의 이름이 표시됩니다. 이 필드가 생기기 전에 저장한 프로젝트는 이 필드가 없는 이전 기계 사본을 보관하고 있으며, 포스트 프로세서는 그 사본도 거부합니다. 기계 라이브러리 또는 해당 `.mch` 파일에서 기계를 다시 불러온 다음 포스트 프로세서를 실행하십시오.

**Fehlmann Picomax 55** 파일은 이동 거리 한계, 리지드 태핑, 프리셋 행 5개, 254까지의 공구 번호, 수동 공구 교환의 두 플래그를 명시합니다. 또한 각 축의 절삭 이송 속도 한계를 명시합니다: X와 Y는 11,000 mm/min, Z는 6,000 mm/min입니다. 축의 한계를 넘는 밀링 이송 속도는 포스트 프로세서 단계에서 거부되며, 메시지에는 해당 이동과 축이 표시됩니다. 라이브러리에는 Y 이동 거리가 -508 ~ 508 mm인 **Haas VF-2SS YT**(`haas-vf2ssyt.mch`)도 있습니다.

브라우저의 View 컨트롤에서 **Show work envelope**를 선택하면 활성 셋업의 기계 이동 범위가 윤곽으로 그려집니다. 먼저 기계를 장착하십시오. 윤곽은 기계에 명시된 이동 거리와 공작물 원점을 사용합니다. 밀의 윤곽은 테이블 평면(Z = 0) 위에 서며, 기계의 프로그램 좌표 공간상 이동 범위가 테이블 아래까지 미치더라도 Z 이동 높이 전체를 유지합니다. X와 Y는 셋업의 공작물 원점을 그대로 기준으로 삼으며, 툴팁에 이 기준이 표시됩니다. 이동 거리 데이터가 없으면 추측한 영역 대신 그 이유가 표시됩니다. 이 기능은 표시 보조 기능이며, 포스트 처리 시에는 여전히 경로를 기계 한계와 대조하여 검사합니다.

그 아래의 **Show machine**을 선택하면 생성된 기계 모델이 부품 주위에 그려집니다. 테이블과 각 슬라이드는 블록으로, 스핀들은 원기둥으로 표시됩니다. 이 모델은 기계 파일에 명시된 이동 거리와 스핀들 바디 크기로 만들어집니다. 크기는 대략적이며, 부품에 대한 모델의 위치는 판정하지 않습니다. 테이블 윗면은 바닥(그리드)에 놓입니다. 스핀들 노즈는 Z 이동 거리의 맨 위에서 셋업의 공작물 원점 위에 위치합니다. 시뮬레이션 중에는 노즈가 공구를 따라가고, 각 슬라이드는 해당 프레임의 축 값만큼 이동합니다. 뷰포트에서는 부품이 가만히 있으므로 기계가 부품 주위를 움직입니다. 이 버전은 3축 밀만 그립니다. 로터리 축이 있는 기계, 선반, 또는 부품 트리나 스핀들 바디 크기가 없는 기계 파일에서는 체크박스가 비활성화된 상태로 유지되며, 툴팁에 그 이유가 표시됩니다. 이 기능도 표시 보조 기능이며, 어떤 검사도, 포스트 처리된 어떤 프로그램도 바꾸지 않습니다.

자주 발생하는 거부 메시지: `a <kind> operation cannot run on its setup's milling machine`(밀에서의 선삭 또는 플라스마 작업), `move <i> tilts the tool; <machine> states no tilting rotary`, 그리고 `move <i> commands <axis> <angle> deg, the travel is <lo>..<hi>`.

## LinuxCNC 3축

LinuxCNC 밀의 경우 **LinuxCNC 3축**(`linuxcnc-3axis.mch`)를 장착하고 **LinuxCNC** 포스트 프로세서(`linuxcnc.cps`, 프로그램 확장자 `.ngc`)를 선택하십시오. 이것은 일반적인 예시이므로 이동 거리, 이송 속도, 스핀들 한계를 실제 기계와 대조하여 확인하십시오. 선형 축 세 개를 지원하며, 로터리 가공, 기울어진 이동, 컨트롤 보정 G41/G42는 거부됩니다.

기본 후퇴 방식은 기계에 명시된 `safe_retract` Z로 가는 **G53**입니다. 일반 파일에는 의도적으로 이 값이 없습니다. 안전 후퇴 값을 명시하거나 적합한 다른 방식을 선택할 때까지 포스트 처리가 거부됩니다. **G28**과 **G30**은 컨트롤러에 저장된 Z 위치만 사용합니다. **None**은 해당 이동을 컨트롤러 또는 M6 리맵에 맡깁니다. 사용하기 전에 이러한 컨트롤러 설정을 확인하십시오.

포스트 프로세서는 보통 M6 뒤에 G43 H를 씁니다. **Write G43 H after M6**는 리맵이 공구 길이를 직접 적용하는 경우에만 끄십시오. 경로 컨트롤의 기본값은 블렌드 공차 0.025 mm의 G64 P이며, G61은 정확한 경로를 요청합니다. 리지드 태핑은 G33.1을 사용하며, 리지드 태핑 지원이 명시되어 있어야 하고 스핀들 인코더가 필요합니다. 일반 파일에는 그러한 명시가 없습니다. 플로팅 홀더 태핑은 G84를 사용합니다.

라이브러리에는 **Mikron WF3 DCM (LinuxCNC)**(`mikron-wf3-dcm-linuxcnc.mch`)도 포함되어 있습니다. 이것은 LinuxCNC와 EtherCAT 서보로 개조한 Mikron WF3 DCM이며, 같은 **LinuxCNC** 포스트 프로세서를 사용합니다. 이 파일은 프로그램 좌표 기준 이동 거리 X와 Y ±500 mm 및 Z ±350 mm, X와 Z 3000 mm/min, Y 2100 mm/min, 3000 rpm ISO 40 스핀들, 플러드 절삭유(M8)를 명시합니다. 공구 교환은 수동입니다. 리지드 태핑은 명시하지 않으므로 플로팅 홀더(G84)로 탭 가공을 하거나 스레드 밀을 사용하거나, 스핀들 인덱스를 연결한 후 리지드 태핑을 명시하십시오. 안전 후퇴를 명시하지 않으므로 위의 후퇴 방식 선택이 이 기계에도 적용됩니다.

## 라우터

라우터는 기계 파일에서 `router`를 선언합니다. 라우터는 명시된 이동 거리, 스핀들 회전 범위, 공구 테이블을 사용하여 밀의 작업, 포스트 처리, 안전 규칙을 따릅니다. Tormach 24R, xsTECH, Sienci AltMill, Shapeoko, X-Carve, Genmitsu 3030-PROVer Ultra 파일이 이 종류를 선언합니다.

라이브러리에는 **Maxicam S0609**(`maxicam-s0609.mch`)도 있습니다. 이 라우터는 공작물 원점에서의 스트로크가 X 600 mm, Y 900 mm, Z 100 mm이고, X와 Y의 급속 이송이 6000 mm/min이며, 1.5 kW 스핀들과 수동 공구 위치 하나를 갖추고 있고, 리지드 태핑은 없습니다. 이 파일은 Z 급속 이송, 주축 회전수, 이송 속도, 절삭유, 공구 장착 규격, 안전 후퇴를 명시하지 않으므로, 작업에 필요한 경우 셋업에서 설정하십시오. 파일 설명에는 소프트웨어 버전 없이 Weihong NK105 G2 컨트롤이 기록되어 있으며, 파일이 포스트 프로세서를 지정하지 않으므로 셋업에서 포스트 프로세서를 선택하십시오.

라우터 옵션은 **Milling** 작업 공간에 있으며, 별도의 Router 탭은 없습니다. Setups 페이지의 **Sheet job**에는 시트 크기, 두께, Z 원점, 스포일보드 절입 허용량, 클램프 안전 거리가 모여 있습니다. 2D 클리어링 페이지에서는 도그본 및 T본 릴리프를 위한 **Corner relief**를 제공합니다. 이러한 컨트롤은 기계를 장착하지 않은 경우에도 제공됩니다. 일반 밀에서는 새 라우터 옵션이 제공되지 않지만, 기계를 바꿔도 기존 시트 작업과 릴리프 설정은 숨겨지거나 삭제되지 않고 계속 사용할 수 있습니다.

예를 들어 **Sienci AltMill 4x4**를 장착한 다음 **Sheet job**에서 Z 원점이 윗면에 있는 18 mm 시트와 0.3 mm의 관통 절단 허용 깊이를 명시합니다. 그러면 가장 깊은 절삭은 Z -18.3 mm입니다. 적용하기 전에 실제 고정구 안전 거리를 명시하십시오. 라우터를 장착해도 밀의 검사는 완화되지 않습니다. 이동 거리를 벗어난 이동이나 과도한 스핀들 rpm은 해당 항목을 명시하여 거부됩니다.

라이브러리는 **grblHAL** 포스트 프로세서와 짝을 이루는 **Sienci AltMill 2x4**, **4x4**, **4x8** 기계도 제공합니다. 취미용 프레임으로는 **Grbl 1.1** 포스트 프로세서와 짝을 이루는 **Carbide 3D Shapeoko 5 Pro**(4x4, 4x2, 2x2), **Inventables X-Carve 2021 1000 mm**, **Inventables X-Carve Pro**(4x4, 4x2), **SainSmart Genmitsu 3030-PROVer Ultra**를 제공합니다. 이 파일들은 제조사가 공개한 이동 거리와 스핀들만 명시합니다(3030-PROVer Ultra는 2,000 mm/min의 축 속도도 명시합니다). 기계 Z 후퇴는 명시하지 않으므로 Z 상승은 공작물 좌표계 오프셋 안에서 이루어지며, 각 공구 교환은 M0 정지입니다. Shapeoko 파일은 Carbide Motion이 프로그램을 실행한다고 명시합니다. Carbide 3D의 가이드 "Supported G-codes"에는 M6가 Carbide Motion의 공구 교환으로, M0가 프로그램 일시 정지 및 종료로 나와 있으므로, Shapeoko에서 포스트 프로세서는 모든 M0 정지를 해당 항목을 명시하여 거부합니다. 즉, 첫 번째 공구 이후의 공구 교환과 작업 뒤의 Program stop이 거부됩니다. 각 공구를 별도의 프로그램으로 포스트 처리하십시오. **grblHAL 3-axis**와 **TinyG 3-axis**는 일반적인 컨트롤러 예시입니다. 사용하기 전에 이동 거리, 스핀들, 후퇴 설정을 실제 기계와 대조하여 확인하십시오. Sienci AltMill 4x4에서의 시트재 가공 전체 과정(및 RichAuto DSP A11용 작업장 라우터 참고 사항)은 [첫 번째 라우터 부품](@/guide/getting-started/first-router-part.md)을 참조하십시오.

## 선반

워크 스핀들이 부품을 회전시키며, X는 지름입니다. 리본에는 Turning(선삭)과 Drill(축 방향 드릴)이 표시됩니다. 선반에서는 밀링 작업이 거부되며, Drill(드릴)은 스핀들 축을 따라 뚫는 구멍이 터렛에서 가장 단순한 구멍이기 때문에 허용될 뿐입니다. 축에서 벗어난 구멍은 거부되며, 메시지에 해당 항목의 이름이 표시됩니다.

선반 셋업에는 척 또는 콜릿의 정격 최댓값인 **공작물 고정 rpm 한계**를 지정할 수 있습니다. 주속 일정 제어(G96)에서는 포스트 프로세서가 출력하는 rpm 상한이 기계, 공구, 공작물 고정 장치의 한계 중 가장 낮은 값이 됩니다. 회전수 일정 제어(G97)에서는 한계를 넘는 작업이 프로그램 게이트에서 거부되며, 알림 없이 값을 제한하는 일은 없습니다. 슬라이드 스트로크는 포스트 프로세서가 출력한 경로를 기준으로 판정합니다.

Tormach 8L, 15L Slant-PRO, 15LX Slant-PRO 파일에는 리지드 태핑이 지정되어 있으므로(각 기계의 사용 설명서 기준), Machines 창에 **yes**로 표시됩니다. 뷰포트에서 선반의 스핀들 축은 왼쪽에서 오른쪽으로 놓이며, 작업 영역은 그 축을 중심으로 한 원통입니다.

포스트 프로세서: Fanuc Lathe(선반의 기본값), Tormach PathPilot Lathe, Siemens Sinumerik Lathe(808D 및 801T, 초안 — 해당 행에 **지원됨**이라고 표시되려면 먼저 해당 기계를 가진 사용자가 에어컷을 실행하고 **Machine support report**를 제출해야 합니다).

자주 발생하는 거부 메시지: `a Drill operation would be posted on the work spindle with a hole off the spindle axis (X.. Y.. from the work offset)`, `turns the work at <rpm> rpm (G97), over setup '<name>''s workholding maximum of <limit> rpm`, `move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`, `<post> does not serve <machine>, a turning machine`(선반 셋업에 밀링 포스트 프로세서를 사용한 경우).

<a id="mill-turn"></a>

## 밀턴

> **"밀턴(mill-turn)"의 두 가지 의미.**
>
> - **밀턴(라이브 툴링)**: 터렛의 구동 공구로 밀링도 하는 선반 또는 복합 선삭 센터로, 보통 C축이 있고 Y축이 있는 경우도 있습니다. CamCraft에서 **밀턴**이라고 부르는 기계 종류가 이것입니다. 내장 `millturn.mch`(Multitasking 5-axis)와 **Mill-turning** 작업 공간이 여기에 해당합니다.
> - **밀에서의 선삭**: 밀을 선반처럼 사용하는 방식입니다. 부품은 밀 스핀들에서 회전하고, 선삭 공구는 테이블에 세워 두며, 공구마다 자체 공작물 좌표계 오프셋이 있습니다. 밀의 셋업에서는 이를 부품 스핀들 장착(part-in-spindle) 모드로 지정하며, MCP에서만 지정할 수 있습니다(`set_part_in_spindle`, `set_table_station`). 이 모드는 선삭과 축 방향 드릴을 허용하고, 콜릿의 최대 rpm이 필요하며, Tormach PathPilot 밀링 포스트 프로세서를 통해 출력합니다. **콜릿 노즈와 인접한 테이블 공구는 아직 충돌 검사를 하지 않습니다**([이슈 #3408](https://github.com/NeoTech/Camcraft/issues/3408)). 프로그램을 실행하기 전에 해당 안전 거리를 직접 확인하십시오.
>
> 이 안내서에서 "밀턴"은 항상 라이브 툴링 방식을 뜻합니다.

두 계열이 모두 허용됩니다. 워크 스핀들에서의 선삭과, 공구 스핀들의 라이브 툴링을 이용한 밀링(C축)입니다. 사용할 수 있는 포스트 프로세서는 Heidenhain Klartext를 제외한 모든 밀링 및 선반 포스트 프로세서입니다. 라이브 공구 이동에서는 기계의 C축 속도를 판정하며, 공작물의 척 rpm 한계는 워크 스핀들에서 실행되는 섹션에 적용됩니다. 함께 제공되는 각 포스트 프로세서 스크립트는 `capabilities`에 자신의 방식을 선언합니다(1 = 밀링, 2 = 선삭).

기계는 `.mch` 파일에 C 로터리 축이 -Z 방향이라고 지정할 수 있습니다. 그러면 CamCraft는 양의 C를 +Z를 기준으로 시계 방향으로 해석합니다. 기계 검사를 할 때는 비대칭 C축 이동 범위를 반전하며, Fanuc Lathe 포스트 프로세서는 C의 부호를 반대로 하여 출력합니다. 셋업 시트의 MACHINE AXES 항목에는 "C rotary turns clockwise about +Z (-Z axis) - posted C is negated for this machine"(C 로터리 축이 시계 방향으로 회전하며, 이 기계에서는 출력되는 C의 부호가 반대라는 뜻)라고 표시됩니다. Z를 따르지 않는 C축이나 축이 유한한 벡터가 아닌 C축은 해당 항목의 이름을 명시하여 거부됩니다. 이제 곡선(원호) 이동도 C축 회전과 함께 실행할 수 있습니다. CamCraft는 이러한 이동을 공차 이내의 짧은 현으로 분할합니다.

자주 발생하는 거부 메시지: `<post> is not a turning post - on <machine>, a mill-turning machine, these sections turn the work`(선삭 섹션을 밀링 포스트 프로세서로 출력하는 경우), 선반과 동일한 축을 벗어난 드릴 거부, 그리고 `turns the work on the C axis at up to <rpm> rpm ... over setup '<name>''s workholding maximum`.

## 플라즈마

공구 없이 하는 절단입니다. 스핀들이 없으므로 rpm과 스핀들 동력은 판정하지 않으며, 스핀들이나 로터리 축을 지정한 플라즈마 기계 파일은 거부됩니다. Z는 컨트롤이 관리하는 토치 승강축(피어싱 높이와 절단 높이)이므로, Z 깊이와 Z 이동 거리는 검사하지 않고 해당 항목을 명시한 메모를 남깁니다. XY 이동 거리, XY 이송 속도, 공구 교환 장치의 공구 수는 검사합니다. 작업은 Plasma Profile(프로파일)만 있으며, 플라즈마 테이블에서만 허용됩니다(밀턴 기계에서는 허용되지 않음). 스핀들 워드, 기울이거나 회전시키는 이동은 거부되며, 플라즈마 규칙(절단 순서, 교차, 커프, 팁업)은 포스트 프로세서 게이트에서 실행됩니다. 3D 소재 시뮬레이션은 토치에 대해서는 실행되지 않습니다.

포스트 프로세서: Tormach PathPilot Plasma. 기본값이며, 플라즈마를 지원하는 유일한 포스트 프로세서입니다. 기계 파일: `tormach-1300pl`.

자주 발생하는 거부 메시지: `a <kind> operation is <family> work - a plasma table cuts only plasma operations`, `tool <n> states <rpm> rpm - a plasma table has no spindle to turn`, `move <i> tilts or turns the tool - <machine> states no rotary axis`, 그리고 기계 파일을 읽을 때는 `a plasma machine has no spindle - a torch states no rpm, power, speed range or tapping` 및 `a plasma table cuts flat sheet in X and Y - it states no rotary axis`.

## 레이저

기계 파일은 `laser` 종류를 선언할 수 있으며, 공구를 레이저 헤드로 지정할 수 있습니다. [Laser Profile(레이저 프로파일)](@/guide/operations/operations-laser.md) 작업은 이 기계에서 절단합니다. 레이저 기계의 기본값인 **Grbl 1.1 Laser** 포스트 프로세서가 이를 지원하는 유일한 포스트 프로세서입니다. 3D 소재 시뮬레이션은 레이저에 의한 제거를 판정하지 않으며, 포스트 프로세서 게이트에서 이를 알려 줍니다. 기계 파일: `grbl-laser.mch`.

<a id="wire-and-sinker-edm"></a>

## 와이어 EDM 및 형조 EDM

라이브러리에는 **Sodick ALC400G**(`sodick-alc400g.mch`)가 포함되어 있습니다. X/Y 이동 거리는 400/300 mm이고 U/V 이동 거리는 150/150 mm입니다. 파일은 작업 원점이 테이블의 어디에 있는지 알 수 없으므로, X와 Y를 작업 원점에서 각 방향으로의 전체 스트로크로 지정합니다. U와 V는 수직 와이어를 중심으로 합니다. 명시된 최대 테이퍼는 공작물 높이 130 mm에서 25도입니다. 파일에는 예시용 기본 세트가 들어 있습니다. 가공 조건 `C110`, `C120`, `C130`, 가이드 높이 0 및 130 mm, 자동 와이어 결선입니다. 이 값들은 Sodick의 공식 수치가 아닙니다. 절단하기 전에 사용하는 컨트롤의 가공 조건표에 있는 행과 기계의 가이드 높이로 바꾸십시오([가공 조건](@/guide/operations/operations-edm.md#wire-edm-the-machine-the-wire-and-the-post)). 파일은 와이어 직경 목록과 EDM 코드를 제공하지 않습니다. Sodick 포스트 프로세서는 수직 2축 절단만 출력하므로 테이퍼는 거부합니다. ALC400G 컨트롤이 Mark 21 포스트 프로세서와 맞는지는 확인되지 않았습니다.

라이브러리에는 LN2W 컨트롤용 **Sodick AQ600L**(`sodick-aq600l.mch`)도 포함되어 있습니다. 기본 포스트 프로세서는 **Sodick Wire EDM (LN2W)** 포스트 프로세서입니다. 파일에는 X/Y 이동 거리 600/400 mm, U/V 이동 거리 80/80 mm로 지정되어 있습니다. 이 수치를 사용하는 기계의 사양서와 대조하여 확인하십시오. 최대 테이퍼는 15도로 지정되어 있으며, 이는 LN1W / LN2W 컨트롤에 대한 Sodick 교육 매뉴얼의 표준 가이드 한계입니다. 더 큰 테이퍼에는 다른 가이드와 플러싱 노즐이 필요합니다. 기계에 이것들이 있으면 `edm.max_taper_deg` 값을 높이십시오. 파일에는 와이어 직경 목록이 없으므로, 사용하는 기계의 와이어 치수를 거기에 입력하십시오. 가공 조건 `C001`, `C002`, `C903`와 가이드 높이는 예시입니다. 절단하기 전에 바꾸십시오.

**Sodick Wire EDM (LN2W)** 포스트 프로세서는 각 절단을 다음 순서로 시작합니다: 한 줄에 `G00 X Y U0. V0.`, 그다음 `Z0.`, `T91`, `T84`, `T94`, `C` 워드, 이어서 첫 번째 `G01`. 컨트롤에서 Z0를 부품에서 상부 헤드까지의 높이로 설정하십시오. 포스트 프로세서는 `G20`이나 `G21`을 출력하지 않습니다. LN2W 컨트롤이 `G21`을 거부하기 때문입니다. 이 포스트 프로세서는 밀리미터 문서만 출력하며, 컨트롤의 단위 설정은 반드시 밀리미터여야 합니다. 일정한 테이퍼는 4축 프로그램으로 출력합니다. `C` 워드 다음에 `TP`(작업 테이블 위에서 절단 바닥면까지의 높이), `TN`(작업 테이블 위에서 절단 윗면까지의 높이), `G74`를 출력합니다. 각 절단은 `G01 X Y U V` 형식입니다. X Y는 절단 바닥면의 좌표이고, U V는 윗면에서 바닥면을 뺀 값입니다. 마지막 절단 다음에는 `G75`가 옵니다. CamCraft는 고정구 높이를 알 수 없으므로, 포스트 프로세서 옵션 **Part bottom above the worktable (mm)** 필드에서 설정해야 합니다. 설정하지 않으면 포스트 프로세서는 모든 테이퍼를 거부합니다. 이 옵션 값은 프로그램의 첫 번째 테이퍼 절단의 `TP`, 즉 작업 테이블 위에서 그 절단의 바닥면까지의 높이입니다. 바닥면 높이가 다른 이후의 테이퍼 절단에는 그 차이만큼 이동한 `TP`가 적용됩니다. 각 섹션 메모에는 해당 `TP`가 나타내는 작업물 Z가 표시되므로(예: `TP 13. IS WORK Z8. ABOVE THE WORKTABLE`), 기계에서 그 평면을 확인하십시오. 이 수치상 바닥면이 작업 테이블보다 아래에 있는 테이퍼 절단은 포스트 프로세서가 거부합니다. 이 옵션에는 프로그램 전체에 대해 높이 하나만 지정되므로, 각 셋업의 테이퍼는 별도의 프로그램으로 출력하십시오. 포스트 프로세서는 프로파일이 두 개인 4축 절단, 테이퍼 절단 안의 원호, 각도 형식(`G51` / `G52` `A`), 테이퍼에서의 와이어 오프셋(G41 / G42)을 거부합니다. 이 출력 결과는 컨트롤에서 검증되지 않았습니다.

LN2W 포스트 프로세서는 컨트롤이 와이어 오프셋을 적용하도록 할 수도 있습니다. Wire Contour의 보정 설정을 control로 지정하십시오([Wire Contour](@/guide/operations/operations-edm.md#wire-contour) 참조). 그러면 포스트 프로세서는 리드 인 앞에 G41 / G42 Hnnn을 출력하고, 이 보정이 적용된 상태로 부품 윤곽을 출력합니다. H001부터 패스마다 레지스터 하나를 사용하고, 각 리드 아웃에 G40을 출력합니다. 오프셋 반경보다 짧은 리드 인이나 리드 아웃은 거부합니다.

**Sodick Wire EDM (Mark 21)** 프로그램 헤더에는 Mark 21 / EX21 컨트롤이 명시됩니다. LN1W/LN2W는 지원되지 않는다는 경고가 들어 있습니다(`G21` 알람 E00170 및 서로 다른 테이퍼 워드). 또한 프로그램이 수행하는 와이어 결선 방식인 AWT를 사용하는 T91이 명시됩니다.

와이어 윤곽(Wire Contour)은 `wire_edm`을 선언한 기계 파일에서 실행됩니다. **Generic ISO Wire EDM** 포스트 프로세서는 EDM 워드를 파일의 `edm.codes`에서 가져옵니다. 사용자 `.cps` 파일도 매니페스트에 `wireEdm`을 선언할 수 있습니다. **Sodick Wire EDM (Mark 21)** 포스트 프로세서는 2축 윤곽을 출력합니다. 테이퍼 절단과 4축 절단은 거부합니다. 이 출력은 Sodick 컨트롤에서 검증되지 않았습니다. **G-EDM Wire EDM** 포스트 프로세서는 G-EDM 컨트롤러(G-RBLv3)용으로 2축 윤곽 하나를 출력합니다. `edm.codes`가 필요 없으며, 방전 전력은 컨트롤러에서 설정합니다. 프로그램을 시작하기 전에 시작점에서 와이어를 결선하십시오. 테이퍼, 4축 절단, 스킴(skim) 가공, 와이어 오프셋(G41 / G42)은 거부합니다. 이 출력은 G-EDM 컨트롤러에서 검증되지 않았습니다.

각도 워드 방식의 테이퍼를 사용하려면 기계 파일에 `edm.taper_angle`을 명시해야 하며, 여기에는 측면 규칙과 마이터(mitre) 또는 원뿔(cone) 코너 규칙이 포함됩니다. 범용 와이어 포스트 프로세서는 명시된 그 각도 워드를 출력합니다. 검증에도 동일한 코너 규칙을 사용합니다. 다른 컨트롤의 코드나 코너 규칙으로 대체하지 마십시오.

형조 EDM 종류는 `sinker_edm`을 선언한 기계 파일에서 Sinker Burn과 Sinker Side Burn을 허용합니다. **Sinker EDM (ISO)** 포스트 프로세서는 모든 EDM 코드를 파일의 `edm.codes`에서 가져옵니다. Machine 창의 형조 방전 조건 표에서 각 조건의 마모율과 메모를 편집할 수 있습니다. 사용하는 전극과 공작물 재질에 대해 측정한 데이터를 사용하십시오. 작업과 그 설정 및 거부 조건은 [와이어 및 형조 EDM](@/guide/operations/operations-edm.md)에 설명되어 있습니다.

## 셋업의 기계 변경

작업은 포스트 프로세서 처리 시점의 기계를 기준으로 판정되므로, 셋업을 다른 기계로 바꿔도 그 작업이 다시 작성되지는 않습니다. 새 기계 종류가 허용하지 않는 작업이나 새 파일에 명시된 한계는 포스트 프로세서 처리를 할 때 거부됩니다. 기계 종류를 지원하지 않는 포스트 프로세서는 선택 목록에서 걸러지며, 그래도 장착된 경우에는 포스트 프로세서 처리 시 해당 이름을 명시한 메시지(`<post> does not serve <machine>, a <kind> machine`)와 함께 거부됩니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Fmachines.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Fmachines.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Fmachines.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Fmachines.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

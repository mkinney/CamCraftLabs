+++
title = "포스트 프로세서 API"
description = ".cps 매니페스트, 훅, 레코드, 헬퍼 및 디버깅 절차."
weight = 8
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

CamCraft 포스트 프로세서는 `.cps` 확장자를 가진 일반 JavaScript 파일입니다. 엔진은 이 파일을 한 번 평가한 다음, 입력 레코드마다 해당 훅을 호출합니다. import, 파일 시스템 호출, 컨트롤러 연결은 없습니다. **Load post (.cps)**를 통해 불러온 포스트 프로세서를 살펴볼 때 이 참조 문서를 사용하십시오.

이 페이지는 CamCraft 자체 형식을 설명합니다. 출처는 `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md`, `crates/post/src/post/`입니다. 현재 동작은 코드가 정의합니다.

## 매니페스트

매니페스트 값은 최상위 수준에서 훅보다 앞에 설정하십시오. 불리언 기능 플래그는 `true`이어야 합니다. 포스트 프로세서가 해당 동작을 구현하고 테스트한 후에만 설정하십시오. 선언한다고 해서 컨트롤러 지원이 구현되는 것은 아닙니다.

| 속성 | 값과 용도 |
|---|---|
| `description` | 사람이 읽을 수 있는 포스트 프로세서 이름이며, 거부 메시지에도 사용됩니다. |
| `vendor` | 작성자 또는 공급업체 텍스트. 새 프로젝트 포스트 프로세서는 `"Camcraft"`를 사용합니다. |
| `legal` | 법적 고지 또는 출처 텍스트. |
| `certificationLevel` | 설명용 호환성 메타데이터이며, 기계의 안전을 인증하지 않습니다. |
| `minimumRevision` | 설명용 리비전 메타데이터이며, 엔진의 동작 의미를 선택하지 않습니다. |
| `extension` | 앱이 생성하는 파일 이름의 출력 접미사(예: `"nc"`). 독립 실행형 CLI는 명시적으로 지정한 출력 경로를 사용합니다. |
| `setCodePage` | 기존 포스트 프로세서가 사용하는 호환성 메타데이터 대입이며, 출력 인코더를 구성하지 않습니다. |
| `capabilities` | 숫자 마스크: 1은 밀링, 2는 선삭. 앱은 이 값으로 포스트 프로세서가 어느 스핀들을 구동하는지 판단합니다. |
| `serves` | 기계 종류 문자열 또는 배열: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. 내장 항목에는 레지스트리 식별자도 있습니다. |
| `programUnits` | 지원하는 프로그램 단위이며, 보통 `"mm inch"` 또는 `"mm"`입니다. 인치 요청에는 `inch`가 필요합니다. |
| `endUnits` | 단위 워드(예: `"G20 G21"` 또는 `"G700 G710"`). `"note"`는 대신 주석을 지원합니다. EndUnits 옵션에 필요합니다. |
| `coolantModes` | `Coolant`를 읽고, 선택한 절삭유에 해당하는 기계 코드를 씁니다. 이 선언이 없으면 플러드 이외의 요청은 거부됩니다. |
| `afterModes` | `AfterOperation`를 구현합니다. 요청된 정지나 원점 복귀 이동, 셋업 변경 정지도 포함합니다. |
| `liveTooling` | 스핀들 C 각도를 사용하는 반경 방향 라이브 툴 가공을 구현합니다. |
| `partInSpindle` | 밀링 머신에서 부품을 스핀들에 장착한 상태로 가공하는(part-in-spindle) 섹션을 씁니다. 내용은 소재의 `G43 H`, 테이블 스테이션의 공작물 좌표계 오프셋과 `M3` 또는 `M4`이며, 공구 교환은 없고 X는 반경 값입니다. |
| `axisInversion` | 원호와 보정의 변경을 포함하여, 엔진의 미러링된 X/Y 스트림을 구현합니다. 공작물 좌표계 뒤집기(flip)에도 필요합니다. |
| `probeAxisInversion` | 미러링된 기계 축에서의 검증된 프로빙을 구현합니다. |
| `threadHands` | `SpindleDirection`를 읽고, 나사 방향(왼나사/오른나사)에 필요한 스핀들 회전 방향을 씁니다. |
| `workOffsetIndex` | `WorkOffset`를 1부터 시작하는 번호로 받습니다. 이 선언이 없으면 오프셋 1–6은 `G54`–`G59`로 전달됩니다. |
| `workOffsetMax` | 지원하는 가장 큰 오프셋 번호이며, 기본값은 6입니다. 유효한 선언 값은 1부터 1000까지의 정수입니다. |
| `failOnWarning` | `true`이면 엔진이나 스크립트가 경고를 보고할 때 프로그램 전체를 거부합니다. |
| `continuousThreading` | 칩 브레이크 딥을 하나의 동기화된 체인으로 구현합니다. 컨트롤러 설명서에서 연속 블록에 걸친 동기화를 지원해야 합니다. |
| `taperThreading` | `TaperThread`와 나사의 `Taper`(나사를 따라 단위 길이당 지름 변화)를 읽고, 컨트롤의 테이퍼 워드로 테이퍼 나사를 씁니다(Fanuc 선반 포스트 프로세서에서는 `G32 X Z F` 패스 또는 `G76`의 `R` 워드). 이 선언이 없으면 테이퍼 나사는 거부되며, 스트레이트 나사로 출력되는 일은 없습니다. |
| `rotariesBeforeTraverse` | `true`는 스크립트가 첫 X/Y 이동 전에 안전한 Z에서 로터리 축을 각 섹션의 자세로 회전시킨다는 뜻입니다. 그러면 첫 이동 검사는 해당 작업 자체의 자세를 기준으로 공작물을 읽습니다. 이 선언이 없으면 검사는 이전 프로그램이 남길 수 있는 모든 자세를 읽습니다. 사용자가 직접 작성한 스크립트가 이를 선언하면 경로에 참고 메시지가 붙습니다. |
| `uprightReturn` | `true`는 스크립트가 기울어진 섹션 다음에 오는 각 섹션의 시작에서, 첫 X/Y 이동 전에, 안전한 높이로 후퇴하고 로터리 축을 영점으로 회전시킨다는 뜻입니다. 이 선언이 없으면 엔진은 로터리 축을 영점에서 벗어난 상태로 남긴 섹션 다음에, 각도를 명시하지 않고 시작하는 섹션을 해당 이름을 명시하여 거부합니다. |
| `uprightReturnModel` | `uprightReturn`가 적용되는 기계 모델 이름입니다. 하나의 기계 모델에서만 로터리 축을 쓰는 스크립트에 사용하며, 예를 들면 `"FluidNC 4-axis"`입니다. 다른 기계에서는 엔진이 이 스크립트를 `uprightReturn`를 선언하지 않은 것으로 읽습니다. 이 속성이 없으면 선언은 모든 기계에 적용됩니다. |
| `traverseAtAxisTop` | `true`는 스크립트가 각 섹션에서 공구축을 이동 범위의 최상단까지 후퇴시키고, 작업자가 공구 끝 높이와 X/Y 경로를 확인하도록 정지한 다음, 그 최상단에서 첫 X/Y 이동을 하고, 이어서 시작점의 수직선상에서 프로그램된 시작 위치로 하강한다는 뜻입니다. 그러면 포스트 프로세서 출력 시 첫 이동 검사는 안전 거리 높이를 소재 상면과, 그 수직선상에 있는 고정구에 대해서만 비교하여 읽습니다. 이 선언이 없으면 검사는 안전 거리 높이를 셋업의 각 고정구에 대해 비교하여 읽습니다. 이 선언은 CamCraft와 함께 제공되는 포스트 프로세서에 대해서만 인정됩니다. 사용자가 직접 작성한 스크립트는 이 선언이 없는 것으로 읽습니다. Heidenhain Klartext 포스트 프로세서는 이를 설정합니다. |
| `manualToolChange` | 작업자가 각 공구 교환을 확인할 수 있도록 스크립트가 정지를 쓰는 수동 공구 교환 모드의 목록이며, 예를 들면 `["manual-retract-top"]`입니다. 모드는 기계의 `tooling.tool_change`에 있는 `manual` 및 `manual-retract-top`입니다. 기계가 스크립트 목록에 없는 수동 모드를 명시하면, 엔진은 훅이 실행되기 전에 해당 모드 이름을 명시하고 포스트 프로세서와 기계도 함께 밝히며 거부합니다. 후퇴와 정지는 기계 파라미터에 따라 달라지므로, 모드를 목록에 넣은 스크립트도 정지 시퀀스를 확인하지 않은 기계는 각각 거부할 수 있습니다. |
| `trunnionInverseKinematics` | `true`는 스크립트가 RTCP가 없는(`controller.rtcp: false`) AC 테이블-테이블 기계에서 동시 5축 섹션을 포스트 프로세서로 출력한다는 뜻입니다. 엔진은 각 블록을 기계의 `X Y Z A C`로 풀고(B는 0), 각 이송 블록에 역시간 이송 속도를 `InverseTimeFeed`로 제공합니다(G93용 min^-1. 급속 이송과 첫 위치결정 블록에서는 null). `FeedRate`는 mm/min을 유지합니다. 엔진은 원호, 고정 사이클, 공구경 보정, 프로빙, 나사 가공, 토치 또는 제트 레코드, 불완전한 트러니언 형상, 명시된 직선축 이동 범위를 벗어나는 해석 자세를 해당 이름을 명시하여 거부합니다. 이 선언이 없으면 스크립트는 스트림을 변경 없이 받습니다. |
| `trunnionDatum` | `true`는 스크립트가 셋업의 트러니언 장착 정보(`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, 각각 mm 단위의 `X Y Z`)를 읽고, 섹션의 각 블록을 해당 공작물 데이텀 기준으로 쓴다는 뜻입니다. PARAM이 없으면 기본값이 유지됩니다. 즉, 기계 파일의 `A.pivot`, 영(zero)인 부품 오프셋, C 플래터 중심의 데이텀입니다. 이 선언이 없으면 엔진은 세 가지 중 하나를 명시한 섹션을 해당 이름을 명시하여 거부합니다. 예외는 `trunnionInverseKinematics` 패스가 포스트 프로세서로 출력하는 동시 가공 섹션입니다. |
| `lineEnding` | `"lf"`(기본값) 또는 `"crlf"`: 각 프로그램 줄의 끝 문자입니다. 엔진은 `onClose` 다음에 이 값을 읽으므로, `onOpen`에서 선언된 옵션에 따라 설정할 수 있습니다. 그 밖의 값은 해당 이름을 명시하여 거부됩니다. |
| `linearizeArcs` | `true`이면 G2/G3가 없는 컨트롤을 위해 각 원호 레코드를 `onLinear`를 통해 직선 현으로 씁니다. 현의 새지타(sagitta)는 `chordTolerance`입니다(mm, 명시하지 않으면 0.01). 엔진은 두 값을 모두 `onOpen` 다음에 읽습니다. 양수가 아닌 `chordTolerance`는 해당 이름을 명시하여 거부됩니다. |
| `explains` | `"paren"` 또는 `"semi"`. 포스트 프로세서는 자신의 블록에 `explain(...)`를 덧붙여야 합니다. |
| `commentMax` | 구분 기호를 포함한 설명 주석의 최대 길이이며, 기본값은 60입니다. Explain이 켜져 있으면 8부터 255까지의 정수여야 합니다. |
| `explainWords` | 선택 사항인 방언(dialect)별 의미: 텍스트, 의미를 생략하는 `""`, 또는 값 워드를 포함하는 `{said: "...", takes: "S"}`. |
| `explainTool` | T0101과 같은 선반 공구 워드에는 `"station-offset"`를 사용하고, 그 외에는 공통 공구 해석을 사용합니다. |
| `declaredOptions` | 호스트에 표시되며 CLI, MCP, 스크립트를 통해 입력받는, 데이터 타입이 지정된 옵션입니다. 아래를 참조하십시오. |
| `wireEdm` | 와이어 섹션을 EDM 가공 조건까지 포함하여 구현합니다. |
| `floatingTapping` | 명시적으로 요청한 플로팅 홀더 태핑을 구현합니다. 리지드 태핑을 플로팅 태핑으로 바꾸지 않습니다. |
| `tapChipBreak` | 칩 브레이크 탭(`Q` 값이 영보다 큰 탭 사이클)의 펙 동작을 스핀들과 이송의 동기를 유지하는 사이클로 쓰거나, 해당 이름을 명시하여 거부합니다. 이 선언이 없으면 칩 브레이크 탭은 거부됩니다. Fanuc 포스트 프로세서만 이를 설정합니다. **Rigid tap M29 before G84** 옵션을 켠 상태에서 `M29 S` 다음의 `G84`에 `Q`를 씁니다. |
| `fineBoring` | 측정된 가로 방향 시프트 양을 사용하는 파인 보링 사이클을 구현합니다. |
| `millSpindleReverse` | 좌회전 절삭 밀링 공구를 위한 M04를 구현합니다. |
| `leftHandTapping` | `TapHand left`를 읽고 왼나사 태핑 사이클을 씁니다(Haas 포스트 프로세서에서는 M04 상태의 G74). 이 선언이 없으면 왼나사 탭은 거부됩니다. |
| `wcsRotation` | 컨트롤 측 공작물 좌표계 회전을 구현합니다. 기계에도 좌표 회전 지원이 명시되어 있어야 합니다. |
| `toolChangeMacros` | 첫 번째 공구 교환과 공구 번호가 달라지는 각 교환의 앞뒤에 넣는 선택 사항인 `{before: "...", after: "..."}` NC 문자열입니다. 같은 공구 번호가 반복되어도 훅은 호출됩니다. |

UI에서 인덱스 오프셋 `n`에 대한 컨트롤러의 명칭을 표시하려면 `workOffsetName(n)`을(를) 정의하십시오. 이것은 표시용 헬퍼이며 모션 훅이 아닙니다. 부품을 스핀들에 장착하는 셋업에서는 포스트 프로세서가 각 섹션을 해당 셋업의 공작물 좌표계 오프셋 슬롯이 아니라 그 섹션 공구가 있는 테이블 스테이션의 공작물 좌표계 오프셋으로 출력합니다. 회전된 공작물 좌표계 오프셋의 거부 메시지에는 그 스테이션 워드가 명시됩니다. NC 시뮬레이션도 활성 상태의 부품 스핀들 장착 셋업에 대해 똑같이 처리합니다. 스테이션 워드를 지정한 프로그램은 해당 항목을 명시하며 거부되고(워드, 테이블 공구, 셋업을 명시하며, 호출자가 원점을 지정해도 거부는 해제되지 않습니다), 사용 중인 어떤 스테이션도 지정하지 않는 워드는 스테이션 워드들을 명시하는 불일치로 거부됩니다. 포스트 프로세서는 이러한 섹션을 XZ 자오면에 배치하고 `+X` 스테이션을 미러링하는데, 시뮬레이션 좌표계는 이를 역변환할 수 없습니다. 출력되는 G 코드는 변하지 않습니다. 부품을 스핀들에 장착하는 셋업에서 회전된 공작물 좌표계 오프셋은 이유와 함께 거부됩니다. 테이블 스테이션 섹션은 테이블 위의 공구에서 본 부품의 위치이며 공작물 좌표계 회전 정보를 담지 않기 때문입니다. NC 시뮬레이션은 직각 공작물 좌표계만 매핑하므로(원점과 축 부호만 있고 회전은 없음) 회전된 공작물 좌표계도 거부합니다.

`serves`이(가) 선언되지 않으면 플라즈마 또는 EDM 가공은 허용되지 않습니다. 그 밖의 기계에서는 앱이 포스트 프로세서가 밀링 방언을 사용하는지 선삭 방언을 사용하는지도 확인합니다.

각 `declaredOptions` 항목에는 `type`와(과) 이에 맞는 `default`이(가) 있습니다. 타입은 `boolean`, `integer`, `number`, `string`, `enum`입니다. 선택 필드는 `title`, `description`, `group`, `min`, `max`입니다. enum에는 비어 있지 않은 `choices`이(가) 필요하며, 문자열 또는 `{id, title}` 객체로 지정합니다. 예: `declaredOptions = { pauses: {type: "boolean", default: false} };`. 포스트 프로세서는 확정된 값을 `postOptions.pauses`(으)로 읽습니다. `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain`, `BetweenSetups`을(를) 포함한 호스트 옵션 이름은 예약되어 있습니다.

## 훅 순서와 인수

초기화 단계에서는 스크립트를 로드하고 옵션과 지원되는 좌표 변환을 검증한 다음 `machine`, `program`, `programTools`, `postOptions`을(를) 공개합니다. `onOpen()`은(는) 한 번 호출됩니다. 그런 다음 레코드가 스트림 순서대로 실행됩니다. 표는 이벤트를 설명하는 것이며 모든 행을 호출해야 한다는 요구 사항이 아닙니다. `onClose()`은(는) 마지막 레코드 뒤에 한 번 실행됩니다.

| 이벤트 | 훅과 인수 |
|---|---|
| 프로그램 시작 | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. 이어서 `SpindleSpeed` 파라미터는 `onSpindleSpeed()`을(를) 인수 없이 호출합니다. |
| `TOOL` | `onToolChange(number, name)`. 모든 공구 교환 매크로의 안쪽에서 호출됩니다. |
| 섹션 경계 | `onSection()` 및 `onSectionEnd()`. 라벨은 인수가 아닙니다. |
| 모션 | 먼저 `onCommand(name)`: `Rapid`, `Linear` 또는 `Circular`. 그다음 `onRapid()`, `onLinear()` 또는 `onCircular()`. 플런지는 `onPlunge()`이(가) 정의되어 있으면 이를 사용하고, 그렇지 않으면 `onLinear()`을(를) 사용합니다. |
| 사이클 | `onCommand("Drilling")`, 그다음 `onCycle()`, `onCyclePoint()`, 정지 시간이 양수이면 `onDwell(seconds)`, 그리고 `onCycleEnd()`. |
| 경고 | `onComment(text)`. 훅이 아무것도 출력하지 않아도 경고 횟수에는 계속 포함됩니다. |
| 보정 | `onRadiusCompensation(side)`. 여기서 side는 `left`, `right` 또는 `off`입니다. |
| 나사 사이클 경계 | `onThreadCycle()` 및 `onThreadCycleEnd()`. 명시적 이동 패스는 그대로 뒤따릅니다. 네이티브 사이클 포스트 프로세서는 그 패스를 직접 걸러내야 합니다. |
| 부품 핸들링 | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| 측정 요청 | `onProbe()`. 프로빙 모션과는 별개입니다. |
| 프로빙 모션과 결과 | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| 플라즈마 헤더와 토치 | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| 마킹 | `onMark()`: `MARK<ms>`을(를) 지정한 `PLASMA` 헤더 아래에서, 마지막 모션 레코드가 끝난 지점에 마크 하나를 찍습니다. `properties.MarkDwell`은(는) 초 단위 시간입니다. `properties.MarkHead`은(는) `torch` 또는 `marker`입니다. `marker`인 경우 `machine.markingHead`은(는) `dx`, `dy`(mm), `on`, `off`을(를) 제공하며, 기계 파일에 마킹 헤드가 지정되어 있지 않으면 `null`입니다. 스크립트에 `onMark`이(가) 없거나, 정지 시간을 지정한 헤더가 없거나, 토치가 점화되어 있으면 엔진은 `MARK`을(를) 거부합니다. |
| 플라즈마 THC 잠금 | `onThcOff()`은(는) 첫 번째 모션 전에 높이 제어 잠금을 시작합니다. `onThcOn()`은(는) 마지막 모션 후에 잠금을 종료합니다. 두 훅 모두 인수를 받지 않습니다. |
| 플라즈마 토치 정지 시간 | `onTorchDwell(seconds)`: 점화된 토치가 마지막 모션 레코드가 끝난 지점에서 `seconds`(0.001~60) 동안 정지해 있습니다. 이는 날카로운 코너에서 코너 규칙에 따른 정지 시간입니다. 스크립트에 `onTorchDwell`이(가) 없거나 점화된 토치가 없으면 엔진은 `DWELL`을(를) 거부합니다. |
| 플라즈마 명명 신호 | `onSignalOn()`은(는) 첫 번째 모션 전에 신호를 시작합니다. `onSignalOff()`은(는) 마지막 모션 후에 신호를 종료합니다. 두 훅 모두 인수를 받지 않으며, 이름은 `properties.Signal`에 있습니다. |
| 워터젯 제트 | `onJetOn()` 및 `onJetOff()`: 섹션의 `WATERJET` 헤더 아래에서 제트는 다음 모션 레코드 전에 열리고 이전 모션 레코드 뒤에 닫힙니다. |
| 프로그램 종료 | `onClose()` |

`onCommand`이(가) 반환하는 리터럴 `false`만 해당 모션이나 사이클을 걸러냅니다. 엔진은 걸러진 레코드를 세어 트레이스에 표시합니다. 걸러진 이동은 엔진 위치를 옮기지 않으므로, 다음 레코드는 프로그램이 마지막으로 출력한 점에서 시작합니다. 걸러진 사이클이라도 다음 체인은 그 구멍(X, Y, R)에서 시작합니다. 걸러진 레코드가 있는 프로그램은 불완전합니다. 앱은 이를 거부하고 파일을 쓰지 않으며, 거부 메시지에는 그 개수와 포스트 프로세서의 각 `message()`이(가) 표시됩니다. `post` 도구도 `--allow-swallowed`을(를) 지정하지 않으면 이를 거부합니다. 프로빙 및 토치 이벤트를 포함한 라이프사이클 훅은 `onCommand`을(를) 거치지 않습니다. 대부분의 훅은 없어도 되지만, 보정, 보호 프로빙 또는 토치 제어 레코드가 나타나는데 해당 훅이 없으면 엔진이 거부합니다. THC 잠금과 명명 신호에는 각 쌍의 두 훅과 점화된 토치가 모두 필요합니다. 그 밖의 지원되지 않는 동작은 원인을 명확히 밝혀 `message()`을(를) 호출해야 합니다.

## 입력 레코드

`.cnc` 스트림은 `; HSMW-CNC v1`(으)로 시작합니다. 이 헤더가 없으면 파서는 레거시 `.cl` 형식을 받아들입니다. 지오메트리는 정수 마이크로미터를 사용하고, 이송 속도는 mm/min에 1000을 곱한 값을 사용하며, 로터리 축 워드는 밀리도를 사용합니다. 훅은 밀리미터, mm/min, 도, 초 단위를 받습니다. 파서는 트레이스용 레코드 인덱스를 부여하기 전에 레거시 사이클 마커를 프로그램 순서로 정규화합니다.

| 레코드 | 내용 |
|---|---|
| `PARAM name value` | 이름이 있는 값입니다. 문자열에는 공백이 포함될 수 있습니다. 실수 값은 라이터에서 소수점 이하 여섯 자리를 사용합니다. |
| `WARN text` | 검증 경고입니다. 횟수에 포함되며 `onComment`에 전달됩니다. |
| `TOOL number name` | 1부터 시작하는 라이브러리 공구 번호와 그 이름입니다. |
| `SECTION label` / `ENDSECTION` | 작업 경계입니다. |
| `Rapid X i Y i Z i` | 절대 좌표의 급속 이송 끝점입니다. |
| `Feed X i Y i Z i F i` | 절대 좌표의 이송 끝점과 이송 속도입니다. |
| `Plunge X i Y i Z i F i` | 절대 좌표의 플런지 끝점과 이송 속도입니다. |
| `Arc CW` 또는 `Arc CCW`, 뒤에 XYZ/F와 중심 워드 두 개가 옵니다 | `I J`은(는) XY를, `I K`은(는) XZ를, `J K`은(는) YZ를 선택합니다. 속성 이름은 `IJKIncrement`이지만 중심은 절대 좌표입니다. |
| 모션 접미사 `A i B i C i` | 지령된 공구 각도입니다. 이 각도는 공구 끝의 위치를 정하는 것이며, 피벗 보정을 의미하지 않습니다. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | 고정 사이클입니다. R은 후퇴 높이, ENTRY는 진입 높이, Q는 펙 드릴 깊이, P는 밀리초 단위 정지 시간, AT는 체인 기준점입니다. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | 다음 이동에서 보정을 적용하거나 취소합니다. WEAR(마모)가 없으면 이어지는 경로는 부품 윤곽이고, WEAR가 있으면 커터 중심 경로입니다. |
| `THREAD …` / `THREAD END` | 명시적 패스를 감싸는 네이티브 나사 가공 사이클 설명입니다. 필수 워드는 아래에 나열되어 있습니다. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | 부품 핸들링입니다. 이송 스테이션은 1부터 시작합니다. |
| `PROBE i` | 측정 공차 요청입니다. |
| `GUARD x y z F feed` | 접촉하면 정지하는 보호 프로브 위치 결정입니다. |
| `TOUCH x y z EXPECT x y z F feed M index` | 프로브 목표점, 예상 트립 지점, 이송 속도, 측정 인덱스입니다. 측정이 없으면 `-`을(를) 사용합니다. |
| `RETREAT dx dy dz EXPECT x y z F feed` | 프로브 트립에서의 증분 후퇴량, 예상 끝점, 이송 속도입니다. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | 프로브 결과: 오프셋 n(0–5)을 설정하거나 확인만 합니다. 측정한 축마다 AXIS 그룹을 반복합니다. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | 섹션의 커프, 높이, 지연 시간, 보정 및 이송 속도 모드입니다. 지정하지 않은 높이와 지연 시간은 컨트롤러 자동화에 맡깁니다. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, 선택적으로 `PARENTid SMALLfactor` | 윤곽을 시작합니다. SMALL은 1000을 곱한 이송 속도 계수입니다. |
| `TORCH OFF Cid` | 같은 윤곽을 종료합니다. 점화 상태에서는 급속 이송이 허용되지 않습니다. |
| `MARK` | 이전 모션 레코드의 끝에 마크(센터 펀치) 하나를 찍습니다. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | 플라즈마 토치 높이 잠금과 명명 신호입니다. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | 워터젯 섹션의 헤더로, 해당 `SECTION` 앞에 옵니다. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | 윤곽 하나에 대해 제트를 열거나 닫습니다. |
| `START X i Y i Z i` / `END` | 레거시 위치 마커로, 훅 없이 처리됩니다. |

사이클 타입은 `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM`, `FINEBORE`입니다. 파서는 `X1000`, `X 1000`, `X:1000`, `X=1000`처럼 붙여 쓰거나 분리해 쓴 키 워드도 받아들입니다. 나사 레코드에는 `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`이(가) 필요하며, 선택 플래그는 `ALT 1`, `REP 1`, `DIP 1` 및 `AIR 1`(이 마지막 플래그는 사이클의 급속 이송 진입이 소재가 없는 빈 공간에서 이루어짐을 뜻함)입니다. LEAD(리드)는 소수 밀리미터 값이고, ANGLE은 도 단위입니다. 그 밖의 지오메트리 워드는 마이크로미터 단위입니다. HAND는 `right` 또는 `left`입니다.

## 훅에서 사용할 수 있는 속성

`properties`(`W`라고도 함)에는 누적된 파라미터와 현재 레코드의 값이 들어 있습니다. 선택 값은 사용하기 전에 확인하십시오. 누락된 로터리 축 워드는 값이 영인 것이 아니라 아예 없는 것입니다. 공작물 좌표계 오프셋 출력을 위해서는 절대 위치에서 `OriginX/Y/Z`을(를) 빼십시오. 증분값에서는 원점을 빼지 마십시오. 엔진은 선언된 공작물 좌표계 변환과 기계 축 변환을 훅보다 먼저 적용합니다.

| 속성 | 의미 |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | 레코드 이전의 점과 레코드의 끝점이며, mm 단위입니다. 사이클의 XYZ는 중심 XY와 바닥 Z입니다. |
| `A`, `B`, `C` | 도 단위의 선택적 지령 각도입니다. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | 절대 좌표의 중심 객체 `{I,J}`, `{I,K}` 또는 `{J,K}`; 평면 `XY`, `XZ`, `YZ`; 방향 `CW` 또는 `CCW`. |
| `FeedRate` | mm/min 단위의 이송 속도입니다. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | 공구 식별 정보와 형상입니다. 코너 반경은 양수일 때만 포함됩니다. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; 선택적 `reverse` 스핀들 요청; 선택적 `radial` 라이브 툴 가공. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | 오프셋 인덱스 또는 레거시 G 워드, 그리고 mm 단위의 셋업 원점입니다. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | mm 단위의 소재 경계와 선삭 스윕 반경입니다. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | 반전된 X/Y 문자; 도 단위의 공작물 좌표계 요(yaw); 회전 모드 `bake` 또는 `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | 절삭유 요청, 섹션 종료 동작, 셋업 변경 시의 다음 셋업 이름입니다. 절삭유를 지정하지 않으면 플러드를 의미하고, 동작을 지정하지 않으면 계속 진행을 의미합니다. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | mm 단위의 섹션 높이입니다. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | 식별 정보와 주석입니다. 선반 방향 1–9는 해당되는 선삭 섹션의 노즈 컨트롤 포인트도 정의합니다. |
| `command` | 모션 또는 라이프사이클 이벤트 이름입니다. |
| `Advance`; `From`, `To`; `Tolerance` | mm 단위의 로드 전진량, 이송 스테이션, mm 단위의 측정 공차입니다. |
| `Compensation`, `CompensationRadius`, `CompensationType` | 보정 방향, mm 단위의 반경, 그리고 `control` 또는 `wear`. |
| `CycleType`, `TappingMode` | 사이클 의도입니다. FLOATINGTAP은 `floating`이(가) 지정된 `TAP`이(가) 되고, TAP은 `rigid`을(를) 사용합니다. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | 사이클의 후퇴/진입 높이, mm 단위의 펙 드릴 깊이, 초 단위의 정지 시간, 이송 속도입니다. 레거시 사이클의 이송 속도는 null일 수 있습니다. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | 전개된 체인의 이송 속도와 가장 낮은 Z, 파인 보링의 측면 이동량입니다. 사용할 수 없는 경우 null일 수 있습니다. |
| `LinearMovementIncludeOpts` | 플런지의 경우 `{L:[1]}`. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | 나사 사이클의 끝점과 치수입니다. 각도는 도 단위, 길이는 mm 단위입니다. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | 나사 사이클의 불리언 값입니다. 앞선 PARAM에서도 ChipBreakDips를 지정할 수 있습니다. |
| `SetWorkOffset` | 프로브 결과 저장 대상: **0부터 시작**하며, 0–5는 G54–G59에 해당합니다. -1은 아무것도 설정하지 않습니다. 이는 WorkOffset과 다릅니다. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | 프로브 터치의 공칭 트립 지점(mm), 프로빙 이송 속도(mm/min), 측정 인덱스(없으면 -1)입니다. 프로브 가드도 Feed를 사용합니다. |
| `DeltaX`, `DeltaY`, `DeltaZ` | 프로브 후퇴의 증분 백오프 거리(mm)입니다. 해당 EXPECT 지점이 엔진 위치를 갱신합니다. |
| `Axes` | `{Axis, Expected, Measures}`의 프로브 결과 배열입니다. 축 문자, 예상 좌표(mm), 측정 인덱스입니다. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | 커프(mm), `control`/`computer`, 선택적 높이(mm)와 지연 시간(초), `auto`/`stated`, 역방향입니다. ENDSECTION에서 지워집니다. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | 토치 윤곽 ID, `outer`/`inner`/`open`, 선택적 상위 윤곽과 이송 속도 계수입니다. |
| `EdmCondition`, `WireSide` | 와이어 조건 ID와 `die`/`punch` 설명입니다. 와이어 이동은 와이어 중심 경로를 나타냅니다. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | 싱커 조건, 픽업(mm), 요동(orbit) 종류와 반경입니다. 현재 싱커 포스트 프로세서는 요동(orbit)을 거부합니다. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | 테이퍼 각도(도), 상부 가이드 오프셋(mm), 또는 4축 페어링 설명입니다. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | 각도 워드 방식 테이퍼: `angle`, `mitre`/`cone`, 프로그래밍된 평면 Z, 부호 있는 각도입니다. 해당하는 경우 U/V를 대신합니다. |

## 전역 변수와 프렐류드 도우미 함수

`currentPosition`은 현재 동작 레코드 이전의 `{X,Y,Z}` 위치입니다. `program`에는 `{number, numbered, comment}`가 들어 있으며, `programNumber`는 같은 번호입니다. 기본 번호는 1이고 기본 주석은 비어 있습니다. `programTools`는 헤더용 `{number, name, diameter, kind}`의 배열입니다. `postOptions`에는 호스트의 선택 사항과 해석이 끝난 선언 옵션이 들어 있습니다. 프로그램의 단위에는 `postOptions.Units`(기본값 `mm`)를 사용하십시오. 인치 출력의 경우 길이와 이송 속도를 25.4로 나누고, 동작 전에 단위 모드를 기록하십시오. `machine.units`는 머신 파일 자체의 단위를 나타냅니다.

`machine`은 이름/모델, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated`, `safeRetractZ`를 제공합니다. 머신 종류와 EDM 정보는 해당하는 경우에 포함됩니다. 후퇴 높이를 알 수 없으면 null입니다. 머신 Z0이 안전하다고 절대 가정하지 마십시오. RTCP 출력에는 머신의 기하학적 지원이 필요합니다.

| 도우미 함수 | 동작 |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | 대기 중인 줄에 덧붙입니다. writeWord는 null, undefined, 빈 문자열을 무시합니다. |
| `writeln(s)` | 덧붙인 다음, 비어 있지 않은 대기 줄을 플러시합니다. |
| `writeBlock(...parts)` | 대기 중인 줄을 플러시하고, 비어 있지 않은 항목들을 공백으로 연결하여 블록을 출력합니다. |
| `writeAddress(letter, value, dp)` | 문자와 서식이 적용된 숫자를 덧붙입니다. null/undefined 값은 무시합니다. 공백은 추가하지 않습니다. |
| `writeComment(s)` | 괄호를 출력합니다. 내부에 포함된 괄호와 제어 문자는 공백으로 바꿉니다. |
| `writeBlankLine()`; `linesWritten()` | 빈 줄을 출력합니다. 플러시한 후 출력 줄 수를 반환합니다. |
| `getProperty(k)`; `setProperty(k,v)` | 현재 속성 객체를 읽거나 변경합니다. |
| `message(s)` | 경고를 추가합니다. NC 텍스트는 출력하지 않으며 앱의 파일 쓰기를 차단합니다. |
| `formatUnit(v,dp)`; `formatMotion(v)` | 끝자리의 영을 제거한 고정 소수점 형식이며, 기본값은 소수점 이하 3자리입니다. 잘못된 숫자는 `"0"`이 되므로 먼저 유효성을 검사하십시오. 이 함수들은 단위를 변환하지 않습니다. |
| `formatFeed(v)` | 양의 유한한 이송 속도를 정수로 반올림합니다. 잘못된 값이나 양수가 아닌 값은 `"0"`이 됩니다. |
| `setLanguageVersion(v)` | 받아들이지만 무시합니다. |
| `explain(...words)` | 설명 주석을 반환하며, Explain이 꺼져 있으면 빈 텍스트를 반환합니다. 배열 하나도 받습니다. 포스트 프로세서가 이를 직접 덧붙여야 합니다. |
| `rotaryRate(letter)` | 머신 로터리 이송 속도 한계이며, 없으면 급속 이송 한계를 사용합니다. 단위는 도/min이고, 명시되지 않았으면 0입니다. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | 직선 길이(mm)와 `[degrees, degrees/min]` 쌍을 바탕으로 이송 속도의 상한을 정합니다. 모드는 `composite` 또는 `path`입니다. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | 포스트 출력된 형상에 대해 `{feed,capped}` 또는 `{refuse:text}`를 반환합니다. prev는 이전 각도를 보관하며, step과 원점(origin)은 출력 반올림을 나타냅니다. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | 반올림된 이송 속도를 mm/min 단위로 다시 읽습니다. 보수적으로 반올림하고 상한을 적용한 F 워드를 생성하며, 사용 가능한 최솟값 미만이면 빈 텍스트를 반환합니다. |

출력 버퍼 `OUT`, 대기 중인 `LINE`, 경고 배열 `MESSAGES`은 엔진이 소유합니다. 이 버퍼들을 직접 변경하지 말고 도우미 함수를 사용하십시오. 기본 `onComment`는 텍스트를 그대로 출력합니다. 기본 부품 훅은 주석을 기록하고, 기본 `onProbe`는 공차를 주석으로 기록합니다. 이러한 기본값은 피더, 스테이션 이송, 측정 프로토콜을 구현하지 않습니다.

시간이나 난수에 의존하지 마십시오. 같은 입력은 반드시 같은 출력을 생성해야 합니다. 훅에는 루프, 재귀, 스택, 출력의 한도가 정해져 있습니다. 한도 초과는 오류이며, 일부만 생성된 프로그램을 내보내도 된다는 허가가 아닙니다.

## 거부: 원인과 해결 방법

앱은 포스트 프로세서를 실행하기 전에 문서를 검사합니다. 또한 엔진 경고가 하나라도 있으면 거부합니다. 거부할 때는 기존 출력 파일을 변경하지 않고 그대로 둡니다. 독립 실행형 도구는 아래에 설명한 것처럼 경고 처리 방식이 다릅니다. 메시지에는 이 표의 텍스트 앞에 작업, 셋업, 머신 또는 포스트 프로세서 이름이 포함될 수 있습니다. 해당 이름을 읽고 영향을 받는 설정 항목을 찾으십시오.

| 메시지 텍스트 또는 식별 문구 | 원인과 해결 방법 |
|---|---|
| `no operations to post` / `every operation is suppressed` | 작업을 만들거나, 프로그램에 작업을 하나 포함하십시오. |
| `fix the tool before posting` | 공구가 없거나 적합하지 않습니다. 생성하기 전에 유효한 공구를 선택하십시오. |
| `no toolpath yet - generate it first` | 메시지에 이름이 표시된 작업을 생성하십시오. |
| `inputs moved since generation - regenerate before posting` | 입력이 변경되었습니다. 작업을 다시 생성하고 검증하십시오. |
| `post blocked -` 뒤에 검증 문제가 이어지는 경우 | 메시지에 표시된 과절삭(gouge), 충돌, 한계, 공작물 고정, 검토 또는 셋업 문제를 해결하십시오. [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오. |
| 머신 종류 / 포스트 프로세서 불일치, `serves` | 실제 머신 종류에 맞는 포스트 프로세서를 선택하십시오. 사용자 정의 포스트 프로세서는 자신이 구현하는 종류를 명시해야 합니다. |
| 프로그램 단위 / `programUnits` | 지원되는 프로그램 단위를 선택하거나, 해당 단위에 대해 테스트된 포스트 프로세서를 선택하십시오. |
| `EndUnits` / `endUnits` | 요청한 종료 단위 변경을 제거하거나, 이를 구현하는 포스트 프로세서를 사용하십시오. |
| `Explain G-code is on` | Explain을 끄거나, 지원되는 주석 형식을 구현하십시오. 잘못된 commentMax 또는 설명 테이블을 수정하십시오. |
| `does not declare coolantModes` | Flood를 사용하거나, 요청한 절삭유를 읽는 포스트 프로세서를 사용하십시오. 머신의 절삭유 코드가 누락된 경우에도 수정해야 합니다. |
| `does not declare afterModes` | Continue를 사용하거나, 적합한 Between setups(셋업 간) 모드를 선택하거나, 필요한 정지/원점 복귀를 기록하는 포스트 프로세서를 사용하십시오. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` 또는 `millSpindleReverse` | 포스트 프로세서가 요청한 스핀들/나사 동작을 표현할 수 없습니다. 이를 지원하며 테스트된 포스트 프로세서를 선택하십시오. 플래그만 추가하지 마십시오. |
| `floatingTapping is not declared` / 파인 보링 시프트 또는 기능 | 해당 사이클을 구현하는 포스트 프로세서를 사용하십시오. 파인 보링의 경우 생성된 측면 시프트를 확인하십시오. Fanuc 포스트 프로세서는 머신 파일에 `spindle.orientation: true`와 `spindle.fine_bore_shift`(컨트롤의 파라미터 No. 5101 설정에 따라 `+X`, `-X`, `+Y` 또는 `-Y`)가 명시되어 있고 작업의 시프트가 그 방향을 따르는 경우에만 `G76`을 `Q`와 함께 기록합니다. |
| `does not declare tapChipBreak` | Fanuc 포스트 프로세서를 **Rigid tap M29 before G84** 옵션을 켠 상태로 사용하거나, 일반 탭 사이클을 선택하십시오. 플래그만 추가하지 마십시오. 탭이 빠져나오는 동안 컨트롤은 스핀들과 이송 속도를 동기화된 상태로 유지해야 합니다. |
| `work offset … is not a work offset number` | 1부터 1000까지의 정수 오프셋을 설정하되, 포스트 프로세서의 한도를 따르십시오. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | 컨트롤/포스트 프로세서가 지원하는 오프셋을 선택하거나, 이를 지원하는 포스트 프로세서를 사용하십시오. |
| `axisInversion` / `probeAxisInversion` / 반전 축 거부 | 실제 축 구성에 대해 테스트된 포스트 프로세서를 사용하십시오. 지원되지 않는 머신 축 정의를 수정하십시오. |
| `WcsRotation Control` / `wcsRotation` | Bake into XY를 사용하거나, 지원되는 컨트롤러와 포스트 프로세서를 사용하십시오. 컨트롤 회전은 반전 축과 함께 사용할 수 없습니다. |
| `on a rotated work offset is not supported` | 메시지에 표시된 프로빙, EDM, 나사 가공, 라이브 툴, 로터리 또는 비-XY 원호 동작에는 회전되지 않은 셋업을 사용하십시오. |
| `does not define onRadiusCompensation` | 컴퓨터 보정을 사용하거나, 컨트롤의 보정 훅과 안전한 리드를 구현하십시오. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` 또는 `onProbeResult` | 필요한 보호 프로빙 프로토콜을 갖춘 포스트 프로세서를 사용하십시오. 일반 이송 속도 이동은 안전한 대체 수단이 아닙니다. |
| `wireEdm` / `does not serve a sinker EDM` | 올바른 EDM 포스트 프로세서를 선택하고 해당 머신의 조건/코드 데이터를 제공하십시오. |
| 토치/헤더/윤곽 경고 | 스트림을 수정하십시오. 헤더는 하나여야 하고, ON/OFF ID가 서로 일치해야 하며, 토치가 점화된 동안에는 급속 이송이 없어야 하고, 섹션이나 프로그램이 끝날 때 토치가 점화되어 있으면 안 됩니다. 두 토치 훅을 모두 구현하십시오. |
| `post blocked - … warning(s)` | 스트림 WARN과 스크립트의 message 호출을 포함한 모든 경고를 확인하십시오. 원인을 해결한 후 다시 포스트 프로세서를 실행하십시오. |
| `post engine:` / 스크립트 오류 / 구문 분석 오류 | 메시지에 표시된 소스 줄, 입력 레코드, 옵션 또는 머신 데이터를 수정하십시오. |
| `post output line limit exceeded` / 루프 또는 재귀 한도 | 제어되지 않는 확장이나 재귀를 제거하십시오. 일부만 생성된 출력은 사용하지 마십시오. |

포스트 프로세서는 컨트롤러별 한계인 주축 회전수, 안전한 후퇴, 안전 거리, 고정 사이클 이송 속도, 태핑 지원 또는 EDM 조건 때문에도 거부할 수 있습니다. 메시지에 표시된 정보를 사용하여 머신이나 작업을 수정하십시오. 컨트롤러 동작이 확인되지 않은 상태라면 거부를 그대로 유지하십시오.

## 포스트 프로세서 단독 실행

소스 체크아웃에서 독립 실행형 도구만 빌드합니다.

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

설치된 빌드에서는 `post`(Windows에서는 `post.exe`)를 직접 호출할 수 있습니다. 머신 정보를 제공하려면 `--machine path/to/machine.mch`를 추가하십시오. 선언된 옵션에는 반복 지정할 수 있는 `--option key=value`를 추가하십시오. 도구가 키, 유형, 범위를 검증합니다. `--units`는 `mm` 또는 `inch`만 받습니다. `--program <n>`은 O 워드의 프로그램 번호(1부터 99999까지)를 설정하고, `--comment <text>`는 O 워드 줄의 프로그램 주석을 설정합니다. 예를 들어 `--option airTest=true`는 Haas 에어컷 테스트 프로그램을 만듭니다. 세 개의 위치 지정 경로는 항상 스크립트, 입력 스트림, 출력 프로그램 순서입니다.

`example.nc`, 경고 목록, `trace.txt`를 읽으십시오. 추적 블록에는 입력 레코드와 그 레코드가 생성한 줄이 표시됩니다. 걸러진 레코드에는 `(no output)`라고 표시되며, 헤더 블록과 종료 블록에는 레코드 인덱스가 없습니다. JavaScript 진단은 `user.cps`를 1부터 시작하는 소스 위치로 나타냅니다.

**이 도구는 문서 검증 게이트를 실행하지 않습니다.** 엔진이 경고를 보고해도 출력을 기록하고 성공을 반환합니다. 예외가 하나 있습니다. `onCommand`가 레코드를 걸러낸 경우, 도구는 프로그램을 기록하지 않고 실패를 반환합니다. `--allow-swallowed`는 불완전한 프로그램을 기록합니다. 이때 삼켜진(누락된) 이동은 여전히 마지막으로 기록된 지점에 머물러 있고, 삼켜진 사이클은 여전히 구멍에서 시작합니다. 경고는 stderr로 출력되며, `--log`를 지정하면 해당 파일에 기록됩니다. 이는 위의 실패 시에도 마찬가지이며, 추적 파일도 기록됩니다. 로그는 경고가 있을 때만 기록되므로 오래된 로그가 남아 있을 수 있습니다. 실행할 때마다 새 경로를 사용하십시오. 구문 분석, 스크립트, 옵션, 파일 오류는 실패를 반환합니다. 도구는 프로그램, 로그, 추적을 대상 파일 옆의 임시 파일에 기록한 다음 이름을 바꾸어 대상 파일을 대체합니다. 쓰기에 실패하면 오류에 파일 이름이 표시되고, 해당 경로에 이미 있던 프로그램은 그대로 유지됩니다. 절반만 기록된 프로그램이 그 이름으로 남지 않습니다. 이 디버깅 출력을 검증된 프로그램으로 여겨 머신에 보내지 마십시오.

## 간단한 전체 예제

이 포스트 프로세서는 실행 가능한 G-code가 아니라 텍스트 추적을 생성합니다. 지원하지 않는 레코드가 눈에 띄도록 다른 동작 종류는 의도적으로 거부합니다. 다음 내용을 `example.cps`로 저장하십시오.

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

다음 내용을 `example.cnc`로 저장하고 위의 명령을 실행하십시오.

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

출력은 정확히 다음 네 줄이며, 각 줄은 줄 바꿈 문자로 끝납니다.

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

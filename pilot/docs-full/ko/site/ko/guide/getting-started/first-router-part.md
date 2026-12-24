+++
title = "첫 번째 라우터 부품"
description = "Sienci AltMill 4x4(grblHAL)에서 시트 자재 부품을 프로그램하고, RichAuto DSP A11 작업장용 라우터를 위한 출력을 준비합니다."
weight = 5
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 가이드는 CamCraft의 **Sienci AltMill 4x4** 기계 프로파일과 내장 **grblHAL** 포스트 프로세서(`assets/posts/grblhal.cps`)를 사용하여, 시트 자재 CNC 라우터 가공을 소재 설정부터 검사를 마친 `.nc` 파일까지 차례로 설명하며, 휴대형 **RichAuto DSP A11** 라우터에 대한 작업장 참고 사항도 함께 다룹니다.

저장소의 함께 제공되는 프로젝트: `examples/first-router-part.camproj` (`200 × 160 × 12 mm` 시트 소재의 중앙에 놓인 `140 × 100 × 12 mm` 브래킷 판). 앱에서 **Open**으로 열거나, [CLI 가이드](@/guide/automate/cli.md)를 통해 GUI 없이 실행할 수 있습니다:

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## 단계별 안내: 2D 도면에서 라우터 프로그램까지

아래의 각 절에서는 함께 제공되는 프로젝트 부품을 자세히 살펴봅니다. 같은 단계는 2D 도면을 바탕으로 절단하는 모든 시트 부품에 적용할 수 있습니다:

1. **시트와 기계를 설정합니다.** 라우터 기계(예: **Tormach 24R** 또는 **Sienci AltMill 4x4**)를 불러오고, **Stock** 페이지에서 시트의 두께와 치수에 맞는 **Box** 소재를 설정한 다음, 2D DXF 프로파일을 소재 윗면으로 가져옵니다.
2. **고정 탭을 남기고 윤곽을 절단합니다.** 외곽 프로파일 체인에 **2D Contour** 작업을 추가하고 플랫 엔드밀(예: `EM-0400-2FL`)을 선택한 다음, **Passes** 탭에서 **Tab count**, **Tab width**, **Tab height** 값을 설정하여 마지막 바닥 패스에서도 부품이 시트에 붙어 있도록 합니다. `Tab count` 값이 `0`보다 크면 고정 탭이 켜지며, 별도의 켜기/끄기 스위치는 없습니다. **Generate**를 클릭하고 뷰포트에서 툴패스를 검사합니다.
3. **포스트 프로세서 출력과 에어컷.** **Post**를 클릭하여 라우터 컨트롤러용 G-code 파일을 작성합니다. 재료를 절삭하기 전에 항상 스포일보드 위에서 드라이 에어컷을 실행해야 합니다.

## 기계, 시트 소재와 코너 G54

1. **라우터 프로파일과 포스트 프로세서를 선택합니다.** 기계 선택기를 열고 **Sienci AltMill 4x4**를 선택합니다(`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, 스핀들 `1200–24000 RPM`). 포스트 프로세서를 **grblHAL**(`grblhal.cps`)로 설정합니다. CamCraft가 `mill` 기계 종류에서 라우터를 모델링하는 방식은 [기계](@/guide/check-and-post/machines.md)를 참조하십시오.
2. **시트 소재를 정의합니다(`Setup > Stock`).** `140 × 100 × 12 mm` 모델 둘레에 `200 × 160 × 12 mm` 크기의 `Box` 소재를 사용합니다. 그러면 네 변 모두에 `30 mm`의 고정용 여백이 남아, MDF 스포일보드 위에서 둘레 클램프, 황동 나사 또는 양면테이프를 사용할 수 있습니다.
3. **클램프가 절삭 부위 근처에 있으면 모델링합니다.** CamCraft에는 아직 라우터용 전용 스포일보드, 진공 테이블 또는 클램프 생성기가 없습니다. 실제 클램프를 고정구로 모델링하거나([공작물 고정](@/guide/set-up/workholding.md) 참조), 후퇴 높이를 체결구 머리보다 안전하게 높게 유지하십시오.
4. **코너 공작물 좌표계 오프셋(`G54`)을 설정합니다.** **Setup > Origin**에서 `G54`를 시트 소재의 **앞쪽 왼쪽 상단 코너**에 둡니다(문서 좌표로 `X = -100`, `Y = -80`, `Z = 12`). 포스트 프로세서가 출력한 G-code(`G54`)에서 모든 X/Y 좌표는 `0..200 mm × 0..160 mm` 범위 안에서 양수로 유지됩니다. 절삭 깊이는 시트 상면을 기준으로 음수입니다. 윤곽은 `-12 mm`까지 도달하고, 드릴은 관통을 위해 `-14.803 mm`까지 도달합니다(`12 mm` 소재 아래로, 전체 직경이 지나는 `1 mm`에 `118°` 드릴 팁 분량 `1.803 mm`를 더한 값). 이는 시트 위에 놓은 코너 Z 터치판 또는 원점 퍽과 일치합니다. 공작물 좌표계 방향에 대한 자세한 내용은 [단위와 좌표](@/guide/reference/units-and-coordinates.md)를 참조하십시오.

## 공구 선택(플랫 엔드밀과 드릴)

**Setup > Tools**를 열고 카탈로그 커터 두 개를 추가합니다:

- **플랫 엔드밀(`EM-0600-4FL`):** 직경 `6 mm`, 코너 반경 `0 mm`, 날장 `15 mm`, 섕크 직경 `8 mm`, `9500 RPM`, 이송 속도 `1800 mm/min`. 플랫 선단 공구 하나로 포켓 바닥면과 외곽 프로파일을 모두 절삭합니다. 프로파일 가공 전에는 항상 사용 가능한 날장을 시트 두께와 비교하십시오. 여기서는 `15 mm` 날장이 `12 mm` 시트를 여유 있게 넘어서지만, `18 mm` 시트였다면 더 굵은 `8 mm` 섕크가 절삭되지 않은 소재 벽에 밀려 닿게 되어 유효장 거부가 발생합니다.
- **드릴(`DR-0600`):** 네 개의 `Ø6.2 mm` 코너 장착 구멍용 `6 mm` 트위스트 드릴(날장 `18 mm`, `7500 RPM`, 이송 속도 `620 mm/min`). 밀링 절삭으로 부품이 느슨해지기 전에 트위스트 드릴로 관통 구멍을 뚫습니다.

건조 목재, MDF 또는 합판에서는 각 작업에서 **Coolant = Off**로 설정하여 포스트 프로세서가 플러드 절삭유(`M8`)를 켜지 않도록 합니다. [공구](@/guide/set-up/tools.md)와 [셋업](@/guide/set-up/setups.md)을 참조하십시오.

## 절삭 순서와 작업

마지막 절삭까지 주변 시트가 부품을 단단히 잡아 주도록 작업 순서를 안쪽에서 바깥쪽으로 정합니다([작업 순서](@/guide/check-and-post/order-of-operations.md)와 [2D 작업](@/guide/operations/operations-2d.md) 참조):

1. **`Drill1` (Drill 탭 > Drill).** 시트가 아직 완전히 온전할 때 `router-part`에서 **Detect holes**를 클릭하여 네 개의 관통 구멍을 작업에 추가합니다. **Cycle**은 `Auto`로 두고(`4 mm` 펙 드릴 깊이를 설정하면 `grblhal.cps`가 `G73` 칩 브레이크 펙 드릴을 출력합니다), 안전 거리 높이 **Clearance**는 `Top of stock + 15 mm`, 후퇴 높이 **Retract**는 `Top of stock + 5 mm`, 절삭유는 **Coolant = Off**로 둡니다. 감지된 관통 구멍에는 `12 mm` 소재 아래로 전체 직경 부분이 더 관통하는 `1 mm`(여기에 `118°` 드릴 팁 분량 `1.803 mm` 추가)가 포함됩니다. 포스트 프로세서가 출력하는 드릴 바닥 깊이는 `G54`에서 `-14.803 mm`입니다(첫 번째 구멍은 `G73 X53 Y50 Z-14.803 R0 Q4 F115`). 드릴을 실행하기 전에 이 깊이를 확인하십시오.
2. **`2D Pocket1` (2D 탭 > Pocket).** `EM-0600-4FL`을 사용하여 `50 × 30 × 4 mm` 중앙 오목부의 바닥면을 선택합니다. `Waterline` 전략, **Entry = Helix**(헬리컬 반경 `1.2 mm`), 스텝 오버 `3 mm`, 절입 깊이 `2 mm`, 플런지 이송 속도 `400 mm/min`를 사용하고 절삭유는 **Coolant = Off**로 설정합니다.
3. **`2D Contour1` (2D 탭 > Contour — 마지막, 고정 탭 사용).** 같은 `EM-0600-4FL` 플랫 엔드밀을 사용하여 `router-part`의 외곽 하단 모서리 체인을 선택하면 `Drill` -> `Pocket` -> `Contour` 윤곽 가공 순서에서 수동 공구 교환(`T1 M6` -> `T2 M6`)은 한 번만 수행됩니다:
   - **Side = Outside**와 커터 보정 **In computer**(`G40`)를 유지합니다.
   - **Top**은 `Top of stock (0 mm)`, **Bottom**은 `Bottom of stock (0 mm)`, **Stepdown**은 `4 mm`로 설정합니다(세 번의 깊이 패스: `-4`, `-8`, `-12 mm`).
   - **Passes** 탭에서 고정 탭을 **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`** 값으로 설정합니다. 마지막 전체 깊이 패스에서 커터는 둘레의 네 개 `8 mm` 탭을 타고 넘으므로, 완성된 브래킷이 떨어져 나가 비트에 말려들지 않고 시트에 고정된 상태로 남습니다.

## 시뮬레이션, 안전 거리 확인, 포스트 프로세서로 `.nc` 출력

**Simulate**를 클릭하고 `Drill1` -> `2D Pocket1` -> `2D Contour1` 순서로 스크럽하며 **Deviate**를 확인합니다:

- 과절삭이 `0`건인지 확인하고, 둘레의 네 개 고정 탭이 바깥쪽 시트 잔재에 계속 연결되어 있는지 확인합니다.
- 날카로운 `90°` 포켓 코너 안쪽에는 작은 `3 mm` 내측 코너 필렛이 절삭되지 않고 남습니다(이는 `6 mm` 원형 엔드밀이 남긴 여분의 재료이며 과절삭이 아닙니다).
- 윤곽(`G54`에서 Z `-12 mm`)과 드릴 관통(Z `-14.803 mm`: `12 mm` 소재 아래로, 전체 직경이 지나는 `1 mm`에 드릴 팁 분량 `1.803 mm`를 더한 값) 모두의 안전 거리를 확인합니다. 스포일보드가 이 침투 깊이를 허용하는지, 그리고 모든 나사와 기타 체결구가 드릴 및 윤곽 경로의 전체 절삭 깊이에 걸쳐 경로에서 떨어져 있는지 확인하십시오.

(**grblHAL**을 선택한 상태에서) **Post**를 클릭하여 `first-router-part.nc`를 작성합니다. 올바른 프로그램은 `grblhal.cps`의 미터법 헤더로 시작하고, 각 `T<n> M6` 앞에서 `G53 G0 Z0`로 상승하며, `G54`, `Drill1`의 `G73` 펙 드릴, `2D Pocket1`의 헬리컬 진입, `2D Contour1`의 고정 탭이 있는 둘레 패스를 실행한 뒤 `G53 G0 Z0` / `M30`로 깔끔하게 끝납니다(`G43`, `G49` 또는 `%` 줄은 출력하지 않습니다):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## 자주 발생하는 라우터 거부

`.nc` 파일이 작성되기 전에 여러 안전 장치가 라우터 작업을 보호합니다([포스트 처리와 검증](@/guide/check-and-post/posting.md) 및 [거부 참조](@/guide/reference/refusals.md) 참조):

- **`G41` / `G42` 커터 보정:** `grblhal.cps`는 Control(컨트롤) 또는 Wear(마모) 보정을 해당 항목을 명시한 메시지와 함께 거부합니다(`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). **In computer**를 선택한 상태로 두십시오.
- **리지드 태핑(`G84`):** `grblhal.cps`는 `G84` 태핑 사이클을 거부합니다(`rigid tapping (G84) is not in grblHAL's G-code set`).
- **안전 거리 높이 또는 후퇴 높이 누락 / `AfterOperation::Home`:** `grblhal.cps`는 안전 거리 평면이나 후퇴 평면이 지정되지 않은 작업을 거부하며, 작업 뒤의 `Home` 동작도 거부합니다.
- **주축 회전수 제한:** `24000`를 초과하는 RPM 값(또는 음수이거나 유한하지 않은 값)은 `Sienci AltMill 4x4`의 스핀들 범위에 따라 거부됩니다.
- **grblHAL에서의 프로빙:** 프로빙 작업은 `grblhal.cps`에서 거부됩니다.
- **섕크 유효장 및 테이블 / 고정구 충돌:** 더 굵은 섕크를 가진 공구로 사용 가능한 `flute_len`를 초과하는 깊은 컷아웃을 가공하거나, 툴패스가 고정구 또는 Z 한계와 충돌하면 검증에 실패하고 포스트 프로세서 출력이 차단됩니다.

## RichAuto DSP A11을 사용하는 작업장 라우터

CamCraft는 **RichAuto DSP A11** 전용 `richauto.cps` 포스트 프로세서를 제공합니다. 이 포스트 프로세서는 미터법 `.mmg` 파일을 작성합니다. Laguna와 Grizzly 기계 프로파일은 아직 제공되지 않으므로, 사용하는 라우터에 맞는 기계 파일을 구성하고 확인하십시오. 위의 grblHAL 프로그램은 RichAuto 프로그램이 아닙니다.

RichAuto 포스트 프로세서는 기본적으로 프로그램당 공구 하나를 사용합니다. 한 프로그램 안에서 수동 공구 교환을 하려면 `ReadT` 포스트 프로세서 옵션, Read T로 설정한 펜던트, 그리고 수동 공구 교환을 명시한 기계 파일이 필요합니다. 공개된 RichAuto DSP A11 OEM 작업자 설명서에 있는 다음의 컨트롤러 준비 방법을 따르십시오:

- **USB 메모리 포맷(`FAT16` / `FAT32`)과 `8.3` 파일 이름:** USB 플래시 드라이브를 **`FAT32`**(또는 `FAT16`)로 포맷하고(일반적으로 `2–8 GB` 드라이브가 가장 안정적이며, exFAT나 NTFS는 피하십시오), 모든 파일 이름은 공백 없는 ASCII 대문자를 사용하여 **`8.3`** 형식을 엄격히 지켜 지정합니다(예: `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). 수백 킬로바이트보다 큰 프로그램은 시작을 누르기 전에 `U-Disk`에서 DSP 내부 메모리(`512 MB`)로 복사하여, USB 연결이 끊겨도 절삭 중에 동작이 멈추지 않도록 하십시오.
- **`G Code Setup`(`MENU -> Auto Pro Setup -> G Code Setup`) 확인:**
  - **`AbsCntr = Off`** 값으로 설정하여 증분 원호 중심(`G91.1`과 일치하는 `I`/`J`)이 사용되도록 합니다. 그렇지 않으면 `I`/`J`가 절대 중심 좌표로 해석되어, 작은 원호가 크게 휘도는 원으로 망가집니다.
  - 소재를 절삭하기 전에 `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49`, `Ign G40` 항목을 라우터 배선에 맞춰 확인합니다.
- **Z 터치오프 퍽 교정(`C.A.D Thickness`):** 알루미늄 또는 황동 터치오프 퍽의 높이를 캘리퍼스로 밀리미터 단위로 측정하고, 그 정확한 값을 **`MENU -> Machine Setup -> C.A.D Thickness`** 항목에 저장합니다. X와 Y를 조그하여 시트의 앞쪽 왼쪽 코너(`G54` `(0, 0)`)로 이동한 다음 **`XY→0`** 버튼을 눌러 X/Y 공작물 원점을 설정합니다. **`ORIGIN/OK`** 버튼은 기존 공작물 원점으로 복귀할 뿐이며 원점을 설정하지 않습니다. [RichAuto A11 OEM 설명서, 2.3절과 5.4.1절](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf)을 참조하십시오. 비트 아래의 시트 표면에 퍽을 평평하게 놓고(필요하면 접지 클립을 연결), **`ON/OFF + MENU`** 버튼을 눌러 Z 영점을 자동으로 설정합니다(또는 종이 필러로 터치오프하고 Z 영점을 수동으로 설정합니다).
- **기본 포스트 프로세서 설정에서는 비트마다 `.mmg` 파일 하나를 사용합니다.** CamCraft에서 다른 공구의 작업을 억제하고, RichAuto DSP A11 포스트 프로세서를 선택한 다음 커터마다 **공구 하나만 사용하는** 파일을 하나씩 출력합니다. `DR-0600`용으로 `DRILL1.MMG`, 그다음 `EM-0600-4FL`용으로 `MILL1.MMG`를 출력합니다. 공작물 위에서 **에어컷**을 하기 전에 프로그램과 펜던트 설정이 의도한 공작물 원점과 안전 거리에 맞는지 확인합니다. 한 프로그램 안에서 수동 공구 교환을 하기 위한 조건은 위에 설명되어 있습니다.

## 스크린샷 체크리스트

헤드리스 UI 캡처를 사용할 수 있습니다. 다음 가이드 이미지는 아직 캡처하고 확인해야 합니다:

- 소재 상자(`200 × 160 × 12 mm`), 브래킷 모델, 앞쪽 왼쪽 `G54` 원점
- 중앙 오목부 안의 `2D Pocket1` 헬리컬 램프와 동심 waterline 패스
- 마지막 패스에서 네 개의 `8 mm` 고정 탭을 보여 주는 `2D Contour1` 둘레 경로
- 고정 탭이 있는 완성된 브래킷의 `Simulate` + `Deviate` 재료 제거 뷰

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

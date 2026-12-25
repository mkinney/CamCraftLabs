+++
title = "키보드와 마우스"
description = "Windows, Linux, macOS용 모든 키보드 단축키와 포인터 제스처입니다."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지에는 현재 CamCraft에 지정되어 있는 키와 포인터 제스처가 나와 있습니다. 모든 행은 코드와 대조하여 확인했습니다. 키는 플랫폼의 명령 키를 사용합니다. Windows와 Linux에서는 Ctrl, macOS에서는 Cmd입니다. 행에 **Control**이라고 표시된 경우, 해당 키는 모든 플랫폼에서 Cmd가 아닌 실제 Control 키입니다. 표에 없는 것은 [아직 지정되지 않은 항목](#not-bound-yet)에 있습니다.

## 파일 및 편집

| 동작 | Windows/Linux | macOS |
|---|---|---|
| 새 문서 | Ctrl+N | Cmd+N |
| 모델 열기 | Ctrl+I | Cmd+I |
| 프로젝트 열기 | Ctrl+O | Cmd+O |
| 저장 | Ctrl+S | Cmd+S |
| 다른 이름으로 저장 | Ctrl+Shift+S | Cmd+Shift+S |
| 프로그램을 포스트 프로세서로 출력하기 | Ctrl+P | Cmd+P |
| 종료 | Ctrl+Q | Cmd+Q(앱 메뉴의 Quit도 동일) |
| 실행 취소 | Ctrl+Z | Cmd+Z |
| 다시 실행 | Ctrl+Y 또는 Ctrl+Shift+Y | Cmd+Y 또는 Cmd+Shift+Y |
| 선택한 작업 복사 | Ctrl+C | Cmd+C |
| 복사한 작업 붙여넣기 | Ctrl+V | Cmd+V |
| 선택한 항목 삭제 | Delete | Fn+Delete(앞으로 삭제 키, 하드웨어에서는 확인하지 않음) |
| 입력한 값 확정(매개변수 및 스텝 예산 필드) | Enter | Enter(Return) |

텍스트 필드에 키보드 포커스가 있는 동안에는 새로 만들기, 열기, 저장, 포스트 실행, 종료, 복사, 붙여넣기, 삭제가 동작하지 않으므로, 입력한 문자 때문에 대화 상자가 열리는 일은 없습니다. 실행 취소와 다시 실행은 어디에서나 동작합니다.

창 뒤의 문서를 변경하는 키(Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P, I)도 Tool library와 같은 라이브러리, 편집기, 설정 또는 프롬프트 창이 열려 있는 동안에는 아무 동작도 하지 않으며, 상태 표시줄에 어느 창이 키를 차지하고 있는지 표시됩니다. File 키(New, Open, Save, Post, Quit)는 계속 작동합니다.

## 창과 확인 프롬프트

Escape는 겹쳐 있는 창 중 맨 위의 창을 닫습니다. **Tips**, **Keyboard shortcuts**, **Panel setups**, **Set API key** 입력 창과 이와 비슷한 창이 해당합니다. 한 번 누르면 창 하나만 닫히고 그 아래의 창은 닫히지 않으며, 프롬프트가 열려 있는 동안에는 Escape가 창을 닫지 않고 대기합니다. **Set API key** 입력 창을 닫으면 아무것도 저장되지 않습니다.

결정을 요구하는 프롬프트에는 Enter가 절대 응답하지 않습니다. **Unsaved changes**에서는 **Save**, **Don't Save** 또는 **Cancel**을 클릭합니다. 덮어쓰기 프롬프트에서는 **Save As**, **Overwrite** 또는 **Cancel**을 클릭합니다. Escape와 닫기 버튼은 **Cancel**에 해당합니다.

## 작업

| 동작 | Windows/Linux | macOS |
|---|---|---|
| 선택한 작업 생성 | Ctrl+G | Cmd+G |
| 시뮬레이션 | Ctrl+M | Cmd+M |
| 명령 검색(텍스트 필드 밖에서) | S | S |

## 뷰

| 동작 | Windows/Linux | macOS |
|---|---|---|
| 전체 장면을 화면에 맞추기 | F | F |
| 원근 투영과 직교 투영 전환 | P | P |
| 뷰를 15도 돌리기 | 화살표 키: 왼쪽, 오른쪽, 위쪽 또는 아래쪽 | 동일 |
| 뷰를 90도 돌리기 | Shift와 화살표 키 | 동일 |
| 뷰 중심을 기준으로 1.25배 확대 또는 축소 | PageUp 또는 PageDown | 동일 |
| 피처 측정: 활성화 또는 닫기(텍스트 필드 밖에서) | I | I |
| 인터페이스 배율 높이기 | Ctrl+Plus 또는 Ctrl+Equals | Cmd+Plus 또는 Cmd+Equals |
| 인터페이스 배율 낮추기 | Ctrl+Minus | Cmd+Minus |
| 인터페이스 배율 초기화 | Ctrl+0 | Cmd+0 |

## 뷰포트 마우스 조작

| 동작 | Windows/Linux | macOS |
|---|---|---|
| 회전 | 왼쪽 버튼으로 드래그(4 px 이동을 넘은 후) 또는 가운데 버튼으로 드래그 | 동일. 가운데 버튼 드래그에는 가운데 버튼이 필요함 |
| 화면 이동 | 오른쪽 버튼으로 드래그 | 동일 |
| 확대/축소 | 줄 또는 페이지 단위 마우스 휠, 커서 방향으로(아래의 휠 설정 참조) | 동일 |
| 선택(모델 선택, 또는 해당 모드에서는 면, 모서리, 꼭짓점 선택) | 드래그하지 않고 왼쪽 클릭 | 드래그하지 않고 왼쪽 클릭 |
| 뷰 나침반에서 표준 뷰로 맞추기 | 축 끝을 왼쪽 클릭(다시 클릭하면 반대쪽) | 동일 |
| 뷰 나침반에서 전체를 화면에 맞추기 | **Home**을 왼쪽 클릭 | 동일 |
| 뷰 나침반에서 회전 | 나침반 위에서 드래그 | 동일 |

휠 설정은 **Settings > Navigation**의 마우스 매핑 아래에 있습니다.

- **Reverse zoom direction**: 기본값은 꺼짐입니다. 휠, 핀치, 드래그 확대/축소의 방향을 뒤집습니다. **SolidWorks** 매핑을 선택하면 이 설정이 켜집니다.
- **Zoom to the cursor**: 기본값은 켜짐입니다. 끄면 뷰 중심을 기준으로 확대/축소합니다.
- **Mouse wheel zoom speed**: 기본값은 1.00x이며 범위는 0.25x부터 4.00x까지입니다. 휠 한 칸마다의 확대/축소량에 이 배율을 적용합니다.
- **Smooth wheel zoom**: 기본값은 켜짐입니다. 끄면 휠 한 칸의 변화를 한 프레임에 적용합니다.

화살표 키와 PageUp 및 PageDown 키는 포인터가 뷰 위에 있고, 어떤 필드나 컨트롤에도 키보드 포커스가 없으며, 열려 있는 메뉴나 팝업이 없을 때만 동작합니다. 시뮬레이션이 재생 중이면 화살표 키는 시뮬레이션에서 사용합니다. 시뮬레이션이 열려 있으면 PageUp과 PageDown은 시뮬레이션에서 사용합니다.

회전 행과 화면 이동 행은 기본값인 CamCraft 자체 마우스 매핑입니다. 가운데 버튼과 오른쪽 버튼의 동작을 바꾸려면 **Settings > Navigation**을 열고 **Mouse mapping**에서 Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD, HFSS 중 하나를 선택합니다. 이 목록은 SolidCraft의 목록과 같으므로 두 프로그램에서 같은 매핑을 사용할 수 있습니다. 목록 아래의 줄은 마우스의 동작을 알려 주며, 뷰의 힌트 줄도 선택한 매핑에 맞게 바뀝니다. 매핑에서 Shift나 Alt를 누른 상태의 왼쪽 드래그에 다른 동작을 지정한 경우를 제외하면, 모든 매핑에서 왼쪽 드래그는 뷰를 회전합니다. 이 선택은 프로젝트가 아니라 사용자 설정으로 저장됩니다.

회전, 화면 이동, 확대/축소 버튼은 **physical mouse**용 도구를 고정합니다. 이 도구는 어느 마우스 버튼으로 드래그하든 그 마우스 드래그를 가져갑니다. 직접 터치와 정밀 트랙패드 제스처는 이렇게 고정한 마우스 도구를 사용하지 않습니다.

모델 모드에서 빈 공간을 일반 클릭하면 선택이 해제됩니다. 뷰포트에서 오른쪽 클릭을 해도 메뉴가 열리지 않으며, 마우스 매핑의 오른쪽 드래그(기본값은 화면 이동)가 시작됩니다. 따라서 마우스를 움직이지 않고 오른쪽 클릭만 하면 아무 일도 일어나지 않습니다.

## 터치스크린과 터치패드

터치스크린에서는 왼쪽 버튼과 마찬가지로 탭하면 선택되고 한 손가락으로 드래그하면 뷰가 회전합니다. 두 손가락은 뷰를 이동하고, 핀치는 제스처 중심을 기준으로 확대/축소합니다. 터치 제스처는 마지막 손가락을 뗄 때까지 뷰 조작을 유지하므로, 손가락 하나를 떼어도 실수로 회전이나 선택이 시작되지 않습니다.

Windows 정밀 터치패드에서는 두 손가락을 움직이면 뷰가 이동하고, 핀치하면 포인터 방향으로 확대/축소합니다. 마우스 휠은 이전과 같이 확대/축소합니다.

제스처가 진행되는 동안에는 뷰의 힌트 줄에 마우스 컨트롤 대신 터치 또는 터치패드 컨트롤이 표시됩니다("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom", 터치: 탭하면 선택, 한 손가락으로 회전, 두 손가락으로 화면 이동, 핀치로 확대/축소). 이러한 동작은 뷰만 바꾸며, 실행 취소 단계에 포함되지 않습니다.

고정(latch)된 마우스 도구는 이러한 터치 및 터치패드 동작을 바꾸지 않습니다. 줄 또는 페이지 스크롤로 전달되는 마우스 휠 입력은 마우스 Zoom 동작을 유지합니다. 손가락이 화면에 닿아 있는 동안에는 직접 터치가 입력을 점유하므로, 합성된 스크롤이 두 번째 화면 이동이나 확대/축소를 추가할 수 없습니다.

## 뷰포트 바에서 이동 및 회전

Move 또는 Rotate 핸들이 활성화된 상태에서 핸들을 끌 때 **Shift**를 누르고 있으면 바의 **Snap** 간격에 맞춰 스냅됩니다. 초기 이동 간격은 1 mm이고, 초기 회전 간격은 90도입니다. 작업에 맞게 Snap을 변경하십시오. 이동 거리는 문서에 표시되는 단위를 따르며, 각도는 도 단위를 사용합니다.

값을 직접 입력하려면 뷰포트 바에서 X, Y 또는 Z를 선택하고 부호가 있는 거리나 각도를 입력한 다음 **Enter**를 누르거나 **Set**을 선택합니다. 두 핸들 세트가 모두 표시된 경우에는 먼저 **Move value** 또는 **Rotate value**를 선택합니다. 이 값은 절대 좌표가 아니라 상대 이동량 또는 회전량입니다. 유효한 입력은 핸들 끌기와 동일한 실행 취소 가능 명령을 사용합니다. 유효하지 않거나 유한하지 않은 입력은 부품을 이동하지 않고 거부됩니다.

## 선택 보조 키

면, 모서리, 꼭짓점 모드에서 뷰포트의 선택 항목은 열려 있는 작업의 형상에 추가됩니다. 일반 클릭은 선택 항목을 교체합니다.

| 동작 | Windows/Linux | macOS |
|---|---|---|
| 선택 항목을 이 항목으로 교체 | 클릭 | 클릭 |
| 면, 꼭짓점 또는 모서리를 선택 항목에 추가 | Ctrl+클릭 또는 Shift+클릭 | Cmd+클릭 또는 Shift+클릭 |
| 모서리 하나를 추가하거나, 이미 선택된 경우 제거(모서리 모드) | Ctrl+클릭 또는 Shift+클릭 | Cmd+클릭 또는 Shift+클릭 |
| 모서리가 놓인 면 루프 전체 선택(모서리 모드) | 모서리 더블 클릭 | 모서리 더블 클릭 |
| 전체 체인 대신 메시 세그먼트 하나 선택(모서리 모드, 경계) | Alt+클릭 | Option+클릭 |
| 선택 항목에서 모서리 제거 | 선택된 모서리를 Ctrl+클릭 또는 Shift+클릭 | 선택된 모서리를 Cmd+클릭 또는 Shift+클릭 |

이들은 SolidCraft의 선택 제스처입니다.

경계에서는 Ctrl 또는 Shift(macOS에서는 Cmd 또는 Shift)로 선택을 전환하고, 모서리를 더블 클릭하면 해당 면 루프를 따라 선택이 닫히며, Alt는 세그먼트 하나를 선택합니다. 키는 위와 같습니다. 면을 더블 클릭하면 접선으로 이어진 면들이 선택됩니다. 이미 선택된 면이나 꼭짓점을 Ctrl, Cmd 또는 Shift를 누른 채 클릭하면 모서리와 마찬가지로 선택에서 다시 제외됩니다.

macOS에서 선택 보조 키는 Cmd(플랫폼 명령 키)이므로, Control은 보조 클릭 용도로 계속 사용할 수 있습니다.

## 상자로 면 또는 모서리 선택

작업을 열고 면 또는 모서리 선택 모드를 선택합니다. Ctrl 또는 Shift(macOS에서는 Cmd 또는 Shift)를 누른 채 왼쪽 버튼으로 끌면 해당 작업의 형상에 피처가 추가됩니다. SolidCraft와 공유하는 마우스 매핑(CamCraft 자체 매핑과 OpenSCAD를 제외한 모든 매핑)에서는 빈 공간을 왼쪽 버튼으로 그냥 끌어도 상자가 그려지며, SolidCraft와 마찬가지로 왼쪽 버튼은 카메라를 움직이지 않습니다. CamCraft 자체 매핑에서는 왼쪽 버튼으로 그냥 끌면 뷰가 회전합니다. 다른 형상 선택기가 활성 상태인 동안에는 이 제스처를 사용할 수 없습니다. Start/Exit 점 선택기나 다른 선택기가 입력을 받는 동안에는 끌어도 상자가 그려지지 않으며, 작업의 가공 형상을 교체하는 일도 없습니다.

오른쪽으로 끌면 상자 안에 완전히 들어온 피처가 선택됩니다. 왼쪽으로 끌면 상자 안에 있거나 상자에 닿는 피처가 선택됩니다. **Pick through**가 켜져 있지 않으면 숨겨진 피처는 제외됩니다. 이 선택은 실행 취소 단계 하나를 추가합니다.

## 오른쪽 클릭 메뉴

| 동작 | Windows/Linux | macOS |
|---|---|---|
| 브라우저의 작업: 해당 메뉴(명령 및 유형 변경 목록) | 행을 오른쪽 클릭 | Control-클릭 또는 두 손가락 클릭 |
| 브라우저의 모델: 고정구로 사용 또는 사용 해제 | 행을 오른쪽 클릭 | 동일 |
| 셋업의 Operations(작업) 행: Paste | 행을 오른쪽 클릭 | 동일 |
| 리본의 작업 버튼: 고정 또는 고정 해제 | 버튼을 오른쪽 클릭 | 동일 |
| 페이지 또는 대화 상자의 오류 메시지 줄: Copy message | 줄을 오른쪽 클릭 | 동일 |

## 화면 낭독기와 필드 순서

작업 페이지의 각 입력란에는 화면 낭독기가 읽을 수 있는 접근성 이름이 있으며, 그 이름은 해당 행의 레이블입니다. 작업 페이지의 필드는 Tab 및 Enter 필드 순서를 따릅니다. 여기에는 와이어 탭 개수와 테이퍼 각도, 싱커 오비트(요동) 벡터와 오비트 횟수, EDM 조건, 디버링 패스 횟수, 최적 부하가 포함됩니다.

예를 들어 1280 x 720처럼 Properties 창이 좁은 경우에도 STEP 패싯 예산의 **Set** 버튼과 셋업 공구 목록의 **Edit** 버튼은 계속 누를 수 있는 위치에 있습니다.

<a id="not-bound-yet"></a>

## 아직 할당되지 않은 항목

다음 항목에는 현재 앱에서 키보드 또는 마우스 할당이 없습니다:

- Ctrl과 화살표 키로 화면 이동.
- Paths(경로)와 Deviate의 단축키, 또는 Setup(셋업) 그룹의 명령(Setup(셋업), Stock(소재), Origin(원점), Tools(공구))의 단축키.
- 텍스트 필드 밖에서 모두 선택(Cmd+A 또는 Ctrl+A).
- 기본 마우스 매핑에서: Ctrl, Shift 또는 Alt를 누른 채 끌거나 가운데 버튼만으로 화면 이동. 다른 매핑에는 이 기능이 있습니다.
- 기계 편집기와 공구 형상 편집기의 Escape 또는 Enter. 두 편집기 모두 사용자가 입력 중인 초안을 보관하므로, 어떤 키도 초안을 적용하거나 버리지 않습니다. **Apply**, **Revert to mounted** 또는 닫기 버튼을 사용하십시오.
- 끌지 않는 가운데 버튼 클릭(아무 동작도 하지 않습니다).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

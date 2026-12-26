+++
title = "용어집"
description = "앱에서 쓰는 표현으로 설명한 CamCraft 용어의 뜻과, 각 용어를 다루는 가이드 페이지."
weight = 2
aliases = ["guide/glossary/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

각 항목은 CamCraft에서 해당 용어를 어떻게 쓰는지 설명하고, 이를 자세히 다루는 가이드 페이지로 연결합니다. 용어는 알파벳순으로 나열되어 있습니다.

**Adaptive.** 적응형 패스로 영역을 황삭하는 Milling 2D(밀링) 작업 종류이며, 3D Pocket(포켓) 전략 중 하나이기도 합니다. [작업](@/guide/operations/_index.md)을 참조하십시오.

**기능(Capabilities).** `.cps` 포스트 프로세서가 매니페스트에 선언하는 마스크입니다. 1은 밀링, 2는 선삭입니다. 마스크를 선언하지 않은 포스트 프로세서는 선삭을 지원하지 않는 것으로 간주하므로, CamCraft는 방언이 무엇을 지원하는지 절대 추측하지 않습니다. [포스트 처리](@/guide/check-and-post/posting.md#post-processors)를 참조하십시오.

**이월 소재.** 셋업이 끝난 뒤 남는 재료입니다. 이후 셋업은 원소재 대신 이것을 소재 원본으로 사용할 수 있으므로, 검증과 잔삭 가공에서 이미 제거된 재료가 반영됩니다. 새 셋업은 활성 셋업에서 소재와 공작물 좌표계 오프셋을 이어받을 수도 있습니다. [셋업](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup)을 참조하십시오.

**충돌.** 고정구에 부딪치는 이동입니다. 포스트 프로세서는 프로그램 전체에 충돌이 있는지 검사하며, 어떤 이동이 고정구에 부딪치면 프로그램 쓰기를 거부합니다. [포스트 처리](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written)를 참조하십시오.

**CL 데이터.** 커터 위치 데이터(Cutter location data)로, 포스트 프로세서가 G 코드로 변환하기 전에 CAM이 생성하는 중립 형식의 공구 위치 목록입니다. [모델에서 기계까지](@/guide/model-to-machine.md#the-five-steps)를 참조하십시오.

**방언(Dialect).** 컨트롤러 고유의 G 코드 형식으로, 포스트 프로세서 스크립트가 작성합니다. Post 페이지에서는 방언을 이름으로 선택할 수 있습니다. [포스트 처리](@/guide/check-and-post/posting.md#post-processors)를 참조하십시오.

**드라이 런.** 알람과 잘못된 이동을 안전하게 찾기 위해 절삭 없이 프로그램을 실행하는 것(에어컷)입니다. [모델에서 기계까지](@/guide/model-to-machine.md#at-the-machine)를 참조하십시오.

**Dutchman.** 네이티브 CAD 파일을 SolidCraft 설계(`.sc`)로 변환하는 별도의 변환기입니다. CamCraft에 포함되지 않습니다. [모델에서 기계까지](@/guide/model-to-machine.md#design-files-native-and-neutral)를 참조하십시오.

**Generate.** 작업의 툴패스를 계산하고 검사합니다. 안전한 경로를 만들 수 없는 생성은 문제가 있는 설정이나 형상의 이름을 알려 주는 메시지와 함께 중단되며, 불완전한 경로를 남기는 일은 없습니다. [작업](@/guide/operations/_index.md#generating)을 참조하십시오.

**과절삭(Gouge).** 프로그램이 모델 안쪽으로 절삭해 들어가 부품에서 제거되는 재료입니다. 포스트 프로세서는 과절삭이 있는 프로그램을 거부하며, Deviate는 그 위치를 보여 줍니다. [거부 메시지 읽기](@/guide/reference/refusals.md#common-post-refusals)를 참조하십시오.

**홀더.** 커터를 고정하는 공구 홀더입니다. 홀더 프로파일은 공구 편집기에서 그리거나 홀더 라이브러리에서 가져오며, 부품에 부딪치는 홀더는 해당 작업에 경고로 표시됩니다. 자세한 내용은 가이드의 [공구 및 공구 라이브러리](@/guide/set-up/tools.md#holders-and-profiles)에 있습니다.

**홀더 바디.** 홀더의 바디로, 공구 편집기의 Body 탭에서 그리는 홀더 노즈 윗부분입니다. 홀더의 나머지 부분과 마찬가지로 부품과 간섭하는지 검사합니다. [공구 및 공구 라이브러리](@/guide/set-up/tools.md#imported-and-modular-tool-bodies)를 참조하십시오.

**라이브 툴링.** 선반 또는 밀턴 기계의 터렛에 장착된 구동 공구입니다. 경로에 스핀들 C 각도가 지정되어 있으면 라이브 툴 작업입니다. S 워드는 라이브 툴을 구동하고, 공작물은 C축으로만 회전합니다. [셋업](@/guide/set-up/setups.md#machines)을 참조하십시오.

**MCP.** 모델 컨텍스트 프로토콜(Model Context Protocol)입니다. `camcraft-cli mcp`는 CamCraft를 MCP 서버로 제공하므로, AI 에이전트가 창에서 사용하는 것과 동일한 실행 취소 가능한 명령으로 화면 없이(headless) CamCraft를 구동할 수 있습니다. [포스트 처리](@/guide/check-and-post/posting.md#headless-posting)를 참조하십시오.

**밀턴(Mill-turn).** CamCraft에서는 라이브 툴링으로 밀링도 하는 선반(멀티태스킹 터닝 센터)을 말합니다. 보통 C축을 사용하므로 한 번의 셋업에서 밀링과 선삭을 모두 수행합니다. Setup 그룹의 Mill-turning은 밀링 작업 그룹과 선삭 작업 그룹을 모두 표시합니다. 내장 기계는 `millturn.mch`(멀티태스킹 5축)입니다. 같은 용어가 밀링 머신에서의 선삭을 뜻하는 데 쓰이기도 하지만, 이는 다른 셋업입니다. 해당 항목을 참조하십시오. [셋업](@/guide/set-up/setups.md#machines)을 참조하십시오.

**모델.** 부품을 나타내는, 가져온 3D 메시, STEP 파일 또는 SolidCraft 설계(STL, OBJ, STEP, `.sc` 또는 `.solidcraft`)입니다. **File > Import model…** 항목으로 가져옵니다. [첫 실행](@/guide/getting-started/first-run.md#a-first-toolpath)을 참조하십시오.

**네이티브 파일.** 편집 가능한 피처 이력이 담긴 CAD 프로그램 고유의 파일(`.f3d`, `.sldprt`)입니다. CamCraft는 이 파일을 열지 않습니다. STEP으로 내보내거나 Dutchman으로 변환하십시오. [모델에서 기계까지](@/guide/model-to-machine.md#design-files-native-and-neutral)를 참조하십시오.

**작업.** 하나의 가공 단계입니다. 공구, 절삭할 영역, 절삭 방법으로 이루어지며, Geometry, Heights, Passes, Lead in / Lead out(리드 인 / 리드 아웃), Feeds(이송 속도), 그리고 (일부 종류에서는) Machine 탭에서 설정합니다. [작업](@/guide/operations/_index.md)을 참조하십시오.

**부품.** 가공하는 실물입니다. 모델은 부품을 나타내고, 소재를 절삭해 부품을 만들며, Deviate는 가공된 소재를 부품과 비교합니다. [첫 실행](@/guide/getting-started/first-run.md#a-first-toolpath)을 참조하십시오.

**포스트 프로세서(Post).** 작업들을 특정 컨트롤러의 NC 프로그램으로 변환하는 `.cps` 스크립트입니다. 셋업은 Post 페이지에서 포스트 프로세서를 선택하거나, **Load post (.cps)** 항목으로 자체 포스트 프로세서를 불러옵니다. [포스트 처리](@/guide/check-and-post/posting.md#post-processors)를 참조하십시오.

**낮은 충실도.** 가져오기 기능이 보장하는 것보다 성긴 메시로 가져온 STEP 모델입니다. 모델 페이지에 이 상태가 표시되며, 프로그램 게이트는 더 높은 스텝 예산으로 모델을 다시 가져올 때까지, 보장할 수 없는 판정에 근거한 포스트 프로세서 출력을 거부합니다. [첫 실행](@/guide/getting-started/first-run.md#a-first-toolpath)을 참조하십시오.

**거부.** CamCraft가 안전하게 만들 수 없는 동작을 수행하지 않는 것입니다. 거부된 포스트 프로세서 출력, 변경 또는 생성은 아무것도 쓰지 않고 그 이유를 알려 줍니다. 이는 프로그램 비정상 종료가 아닙니다. [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

**잔삭 재료.** 앞선 작업 후에도 아직 절삭되지 않고 남은 재료로, 이후 작업과 잔삭 가공은 이를 기준으로 합니다. **Frame rest**는 미절삭이 가장 심한 지점으로 뷰를 이동합니다. [작업](@/guide/operations/_index.md#checking)을 참조하십시오.

**셋업.** 하나의 기계에서 부품을 고정하는 한 가지 방식으로, 소재, 공작물 좌표계 오프셋, 기계, 포스트 프로세서, 고정구, 공구, 작업을 포함합니다. [셋업](@/guide/set-up/setups.md)을 참조하십시오.

**셋업 시트.** 한 셋업의 공구를 교환 순서대로 나열하고 절삭 길이와 급속 이송 길이, 예상 시간을 함께 보여 주는 텍스트 페이지입니다. **Export setup sheets…** 항목으로 작성합니다. 포스트 처리에서는 작성되지 않습니다. [셋업](@/guide/set-up/setups.md#setup-sheets)을 참조하십시오.

**싱글 블록.** 한 줄을 실행한 뒤 대기하는 컨트롤 모드입니다. 새 프로그램을 한 단계씩 실행하는 안전한 방법입니다. [시험 가공](@/guide/fundamentals/proving-out.md)을 참조하십시오.

**Stale.** 툴패스가 더 이상 입력과 일치하지 않는 작업입니다. 생성한 뒤에 모델, 소재, 공구, 공작물 좌표계 오프셋 또는 작업 자체의 설정이 변경된 경우입니다. Stale 작업이 있으면 다시 생성할 때까지 포스트 처리가 차단됩니다. [작업](@/guide/operations/_index.md#generating)을 참조하십시오.

**절입 깊이.** 공구축 방향의 패스당 절삭 깊이로, Passes 탭의 설정입니다. [작업](@/guide/operations/_index.md#the-settings-tabs)을 참조하십시오.

**스텝 오버.** 인접한 패스 사이의 가로 방향 거리로, Passes 탭의 설정입니다. 해당 작업 종류에서 제공하는 경우 Auto는 커습 법칙을 적용합니다. [작업](@/guide/operations/_index.md#the-settings-tabs)을 참조하십시오.

**돌출 길이.** 공구 끝에서 홀더의 노즈 면까지의 길이로, 플루트에 섕크를 더한 길이입니다. 공구의 홀더 프로파일에 표시됩니다. [공구 및 공구 라이브러리](@/guide/set-up/tools.md#holders-and-profiles)를 참조하십시오.

**소재.** 부품을 깎아 내는 원재료 블록으로, 직육면체, 원기둥 또는 모델의 복사본이며, Setup 그룹의 **Stock**으로 설정합니다. Verify와 시뮬레이션은 이 소재를 절삭합니다. [셋업](@/guide/set-up/setups.md)을 참조하십시오.

**정삭 여유.** 이후 작업에서 제거하도록 부품에 남겨 두는 재료로, Passes 탭의 **Stock to leave**로 설정합니다. [작업](@/guide/operations/_index.md#the-settings-tabs)을 참조하십시오.

**공구 번호.** 프로그램이 호출하는 `T` 번호입니다(포켓 번호라고도 합니다). 이 번호는 기계의 해당 위치에 장착된 공구 및 컨트롤의 공구 테이블에 있는 해당 공구의 행과 일치해야 합니다. [공구 및 공구 라이브러리](@/guide/set-up/tools.md)를 참조하십시오.

**공구 오프셋.** 측정한 공구 길이(`H`)와 반경(`D`) 값으로, 컨트롤에 해당 공구 번호로 저장됩니다. [모델에서 기계까지](@/guide/model-to-machine.md#at-the-machine)를 참조하십시오.

**공구 스핀들.** 커터를 회전시키는 스핀들로, 척을 장착하는 공작물 스핀들과 구별됩니다. 밀링 포스트 프로세서의 S는 이 스핀들을 구동합니다. [셋업](@/guide/set-up/setups.md#machines)을 참조하십시오.

**툴패스.** 작업이 생성하여 해당 작업에 캐시해 두는 커터 이동입니다. **Paths**는 캐시된 모든 툴패스를 한 번에 표시합니다. [작업](@/guide/operations/_index.md#generating)을 참조하십시오.

**밀링 머신에서의 선삭.** 밀링 머신을 선반처럼 사용하는 방식입니다. 부품은 밀링 머신의 스핀들에서 회전하고, 선삭 공구는 테이블 위에 세워 두며, 각 공구에는 자체 공작물 좌표계 오프셋이 있습니다. 일부 작업장에서는 이것도 "mill-turn"이라고 부르지만, CamCraft의 Mill-turn 종류(선반의 라이브 툴링)는 아닙니다. CamCraft에는 밀링 셋업에서 이를 위한 부품 스핀들 장착(part-in-spindle) 모드가 있으며, MCP를 통해서만 설정합니다. 콜릿 노즈와 테이블 위의 인접 공구는 아직 충돌 검사를 하지 않으므로, 해당 안전 거리는 직접 확인하십시오.

**Verify.** 프로그램을 쓰기 전에 프로그램 전체를 검사하는 것입니다. 시뮬레이션한 소재에 과절삭이 없고, 고정구에 부딪치는 이동이 없으며, 장착된 기계에 명시된 한계를 초과하는 이동이 없어야 합니다. [포스트 처리](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written)를 참조하십시오.

**WCS.** 프로그램을 작성하는 기준이 되는 공작물 좌표계입니다. 각 셋업에는 하나의 공작물 좌표계가 있으며, 포스트 프로세서는 이를 G54~G59로 지정합니다. [셋업](@/guide/set-up/setups.md#work-offset)을 참조하십시오.

**공작물 좌표계 오프셋.** 소재에서 공작물 좌표계가 놓이는 위치로, Setup 그룹의 **Origin**으로 설정합니다. 공작물 좌표계 오프셋을 기준으로 측정하는 높이는 셋업의 오프셋을 읽습니다. [셋업](@/guide/set-up/setups.md#work-offset)을 참조하십시오.

**공작물 스핀들.** 선반 또는 밀턴 기계에서 척을 장착하는 스핀들입니다. 선삭 구간은 이 스핀들을 기준으로 시작하며, 셋업의 척 정격을 초과하는 회전수 일정 제어(G97) 속도는 상한값으로 낮추지 않고 거부합니다. [셋업](@/guide/set-up/setups.md#machines)을 참조하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

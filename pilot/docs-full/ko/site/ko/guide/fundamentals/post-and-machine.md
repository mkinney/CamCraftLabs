+++
title = "포스트 프로세서와 기계의 특이 사항"
description = "시작 블록, 단위, 공구 중심점 출력, 그리고 새 기계에서의 첫 프로그램 확인."
weight = 8
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 원칙

**포스트 프로세서는 일종의 방언입니다.** 같은 툴패스도 컨트롤에 따라 다르게 작성됩니다. 공구 교환을 호출하는 방식, 고정 사이클을 작성하는 방식, 컨트롤이 한 줄에서 허용하는 워드가 다릅니다.

**안전한 시작 블록.** 프로그램은 이전 프로그램이 남긴 상태에 의존해서는 안 됩니다. 첫 블록에는 모드를 명시적으로 지정합니다. 절대 좌표 지령(G90), 공구 지름 보정 취소(G40), 공구 길이 보정 취소(G49), 고정 사이클 취소(G80), 공작물 좌표계 오프셋(G54 및 관련 코드), 평면입니다. 그다음에 공구 교환과 공구 길이 보정이 옵니다.

**인치 또는 밀리미터.** 이전 프로그램 때문에 인치 상태로 남은 컨트롤은 밀리미터 수치를 인치로 읽어 25배의 오차가 생깁니다. 단위는 RS-274에 따라 모든 이동 전에 단독 블록에서 G20(인치) 또는 G21(밀리미터)로 지정합니다.

**공구 중심점(TCP) 사용 여부.** 틸팅 축이 있는 기계에서는 축이 기울어지는 동안 컨트롤이 공구 끝을 프로그램된 점에 유지하거나(TCP, RTCP 또는 TCPM이라고도 하며 G43.4 같은 워드를 사용), 프로그램을 축 위치 기준으로 작성할 수 있습니다. 세 축 기계에는 둘 다 해당되지 않습니다.

**새 기계의 첫 프로그램.** 먼저 에어컷을 하십시오. 단위, 공작물 좌표계 오프셋과 공구 길이의 수치가 기계에 저장된 값과 맞는지, 스핀들 회전 방향, 그리고 공구 교환 동작을 확인하십시오. 그런 다음 [프로그램 검증](@/guide/fundamentals/proving-out.md)으로 진행하십시오.

## CamCraft가 하는 일

- **내장 포스트 프로세서**는 스크립트입니다. 예로는 Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera, Fanuc Lathe가 있습니다. 직접 만든 것을 불러올 수도 있습니다. 포스트 프로세서와 기계는 셋업에서 선택합니다. [셋업](@/guide/set-up/setups.md) 및 [기계 유형](@/guide/check-and-post/machines.md)을 참조하십시오.
- **시작 블록.** Fanuc 계열 포스트 프로세서는 각 작업마다 절대 모드, 공작물 좌표계 오프셋, 공구 지름 보정 취소, 공구 길이 보정 취소, 고정 사이클 취소를 출력한 다음 공구 교환과 공구 길이 보정을 출력합니다. Fanuc와 Haas 포스트 프로세서는 모두 XY 평면을 지정합니다.
- **단위.** 문서의 **Program units** 설정에 따라 화면 표시와 포스트 처리된 프로그램의 단위가 밀리미터 또는 인치로 정해집니다. 기계 파일은 단위를 정하지 않습니다. Fanuc와 Haas 포스트 프로세서는 모든 이동 전에 단독 블록에 G21(밀리미터) 또는 G20(인치)을 출력합니다. Carvera 포스트 프로세서는 펌웨어가 밀리미터만 지원하므로 인치 문서를 거부합니다. 첫 블록이 컨트롤에서 요구하는 단위와 맞는지 확인하십시오.
- **틸팅 출력.** Fanuc 포스트 프로세서는 경로에서 공구가 기울어지면 공구 중심점 모드(G43.4)를 활성화합니다. 중간 스트림은, 기계를 공구 기울임 없이 직선 축으로만 움직이는(prismatic) 상태로 유지하는 포스트 프로세서가 틸팅 레코드를 다르게 해석하지 않고 거부하도록 규정되어 있습니다([스트림 사양](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). [기계 유형](@/guide/check-and-post/machines.md) 및 [다중 축 작업](@/guide/multi-axis/operations-multiaxis.md)을 참조하십시오.
- **기계 파일**은 기계의 사양(축 이동 거리, 스핀들 회전 범위, 공구 교환 장치, 리지드 태핑, 절삭유 코드)을 명시하며, 프로그램은 명시된 사양을 기준으로 검사됩니다. 기계 파일은 실제 기계가 안전하다는 보증이 아닙니다. 파일의 수치를 매뉴얼과 대조해 확인하십시오. 새 기계를 문서화하는 방법은 [기계 등록 안내서](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)에 설명되어 있습니다.

포스트 프로세서의 출력은 항상 초안입니다. 첫 프로그램은 실행하기 전에 컨트롤 매뉴얼과 대조하며 한 줄씩 읽으십시오. [포스트 프로세서 출력](@/guide/check-and-post/posting.md)을 참조하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

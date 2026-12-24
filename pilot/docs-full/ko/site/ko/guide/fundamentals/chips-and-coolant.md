+++
title = "칩 배출과 절삭유"
description = "깊은 절삭에서 칩을 빼내는 방법과 CamCraft가 쓰는 절삭유 설정."
weight = 5
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 원칙

**칩은 절삭 부위에서 빠져나가야 합니다.** 깊은 포켓이나 슬롯에 남은 칩은 다시 절삭됩니다. 그러면 절삭날이 가열되고 표면에 흠집이 생기며 공구가 걸려 멈출 수 있습니다. 이 위험은 깊이가 깊어질수록, 슬롯이 좁을수록(칩이 갈 곳이 없음), 재료가 끈적할수록 커집니다.

**깊은 포켓과 슬롯.** 날 길이 전체를 쓰지 말고 깊이를 제한하여 단계적으로 절삭하십시오. 슬롯에서는 칩이 빠져나갈 길이 날 홈뿐이므로, 더 가볍게 절삭하거나 절입 깊이를 줄이거나 날 수가 적은 공구를 사용하십시오.

**펙 드릴 가공.** 깊은 구멍에서는 칩이 제거되고 절삭유가 선단에 닿을 수 있도록, 펙 드릴 동작 사이에 드릴이 일부 또는 완전히 후퇴합니다. 지름의 몇 배보다 깊은 구멍에는 보통 이 방식이 필요합니다.

**에어, 미스트 또는 플러드.** 플러드 절삭유는 냉각하면서 칩을 씻어 내며, 강과 깊은 절삭에 적합합니다. 미스트는 이보다 약합니다. 에어 분사는 칩을 날려 보내고, 초경에 절삭유가 간헐적으로 닿아 생기는 열충격을 피하므로 알루미늄과 플라스틱에 흔히 선택됩니다. 공구 관통 절삭유는 깊은 구멍의 선단에 유체를 공급합니다.

## CamCraft가 하는 일

- **펙 드릴 가공.** 드릴 작업의 **Cycle**에서는 드릴링, 탭핑, 보링 사이클과 함께, 칩 브레이킹용 **Peck**과 펙 드릴 동작 사이에 완전히 빠져나오는 **Deep peck (full retract)**(완전 후퇴)을 선택할 수 있습니다. **Peck depth**는 증분량을 설정합니다. **Dwell at bottom**은 이를 지원하는 사이클에 적용됩니다.
- **Stepdown**은 포켓과 슬롯에서 레벨당 깊이를 제한합니다.
- **Coolant**는 작업별로 선택합니다: **Off**, **Flood**, **Mist**, **Air** 또는 **Through tool**. 포스트 프로세서는 해당 작업에 대해 기계 고유의 코드를 켭니다. **Air**는 유체 없이 칩을 날려 보내는 에어 분사입니다. 에어 항목이 없는 기계에서의 에어나 공구 관통 절삭유가 없는 기계에서의 공구 관통 절삭유처럼 기계에 코드가 명시되지 않은 항목을 선택하면, 추측한 코드를 쓰지 않고 해당 항목의 이름을 밝히며 포스트 프로세서 출력을 차단합니다. 절삭유 모드는 기계 파일에 선언됩니다. [기계 유형](@/guide/check-and-post/machines.md)을 참조하십시오. 절삭유가 에어뿐인 기계에서는 새 작업이 **Air**로 시작합니다.
- **기본값은 기계에서 가져옵니다.** 새 작업은 기계 파일에 기본값으로 명시된 절삭유로 시작합니다. Grbl, grblHAL, TinyG 및 Sienci AltMill 라우터는 새 작업을 **Off**로 시작합니다. 대부분의 취미용 라우터에는 플러드 절삭유가 없고, M8 핀은 배선되어 있지 않거나 다른 장치를 구동하는 경우가 많기 때문입니다. Flood와 Mist를 갖춘 라우터를 위해 두 항목은 계속 선택할 수 있습니다. 기본값을 명시하지 않은 기계 파일에서는 새 작업이 **Flood**로 시작하며, 플러드가 명시되어 있지 않으면 첫 번째 절삭유로 시작합니다. 작업은 저장된 절삭유를 그대로 유지하므로, 기존 문서는 이전과 똑같이 포스트 프로세서로 출력됩니다.
- **문서는 기계의 자체 사본을 보관합니다.** 이 기본값이 생기기 전에 저장한 문서에서는 새 작업이 여전히 **Flood**로 시작합니다. 해당 기계의 기본값을 적용하려면 기계 선택기에서 기계를 다시 선택하십시오.

CamCraft는 칩을 모델링하지 않으므로 슬롯에 칩이 꽉 찰지는 알려 줄 수 없습니다. 첫 절삭을 잘 살펴보십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

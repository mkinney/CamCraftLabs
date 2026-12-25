+++
title = "이송 속도와 주축 회전수"
description = "절삭 속도, 칩 로드, 공구 물림, 칩 씨닝, 그리고 CamCraft가 이를 저장하고 제한하는 위치."
weight = 1
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이송 속도와 주축 회전수는 절삭이 빠르고 깨끗하며 공구가 견딜 수 있는지를 결정하는 두 가지 수치, 즉 공구가 얼마나 빨리 회전하고 얼마나 빨리 움직이는지를 나타냅니다.

## 원칙

**Surface speed**는 공구 바깥지름에서 절삭날이 재료를 지나가는 속도입니다. 이 값은 공구 크기가 아니라 공작물 재질과 공구 재질에 따라 달라집니다. **칩 로드**(날당 이송량, `fz`)는 각 날이 한 회전마다 깎아 내는 재료의 양입니다. 너무 작으면 절삭하지 못하고 문지르게 되어 절삭날이 마모되고, 너무 크면 절삭날에 과부하가 걸립니다.

이 값들을 기계 설정값으로 바꾸는 두 가지 공식은 다음과 같습니다.

- 주축 회전수: `n = Vc x 1000 / (pi x D)`, 여기서 `Vc`는 m/min, `D`는 mm, `n`은 rpm 단위입니다(인치 단위에서는 `n = Vc x 12 / (pi x D)`이며, `Vc`는 분당 피트, `D`는 인치 단위입니다).
- 이송 속도: `vf = fz x z x n`, 여기서 `z`는 날 수입니다.

**공구 물림.** 반경 방향 물림(`ae`, 스텝 오버)은 지름 중 옆 방향으로 절삭에 참여하는 폭이고, 축 방향 물림(`ap`, 절입 깊이)은 절삭 깊이입니다. 축 방향 깊이를 크게 하고 반경 방향 물림을 작게 하는 것이 날 길이 전체를 활용하는 일반적인 방법입니다.

**칩 씨닝.** 반경 방향 물림이 지름의 절반보다 작으면, 각 날은 전체 두께의 칩을 깎기 전에 절삭 부위를 벗어납니다. 실제 칩은 `fz`보다 얇습니다. 직각 숄더 절삭에서 이 비율은 `2 x sqrt(r - r^2)`이며, 여기서 `r = ae / D`입니다. 스텝 오버가 작을 때 의도한 칩 두께를 유지하려면 프로그램에 지정한 이송 속도를 이 비율의 역수만큼 높이십시오. 이 보정에는 한계가 있습니다. 스텝 오버가 매우 작으면 계수가 급격히 커지므로 계수를 제한합니다.

**플런지 및 램프 이송 속도.** 플런지는 공구에 축 방향 하중을 주는데, 이 방향은 엔드밀이 가장 약하고 칩이 빠져나가지 못하므로 플런지 이송 속도는 절삭 이송 속도보다 훨씬 낮습니다. 램프 또는 헬리컬 진입은 하강을 더 긴 경로에 나누어 줍니다.

**절삭 상태 읽기.** 일정하고 고른 소리가 나면 정상입니다. 날카로운 비명 소리나 채터는 속도나 공구 물림이 잘못되었다는 뜻입니다. 칩은 색이 고르고 깨끗하게 말린 형태로 나와야 합니다. 강에서 파랗거나 검게 변한 칩, 또는 알루미늄에서 녹아 엉겨 붙은 칩은 이송 속도에 비해 열이 너무 많다는 뜻입니다. 이는 첫 절삭에서 참고할 신호이며 수치가 아닙니다.

**강성이 낮은 기계**에서는 속도를 낮추기 전에 먼저 공구 물림을 줄이고 이송 속도를 낮춰야 합니다. 보통 가장 먼저 바꾸는 것은 반경 방향 물림을 줄이는 것입니다.

## CamCraft가 하는 일

작업의 **Feeds** 탭에서:

- **Spindle speed**는 rpm 또는 공구 직경을 기준으로 환산한 절삭 속도로 표시되고 편집할 수 있습니다. 밀리미터 문서에서는 m/min, 인치 문서에서는 분당 표면 피트(SFM)입니다. 이 속도는 공구에 저장됩니다.
- **Feed**와 **Plunge feed**는 작업에서 서로 별개의 값입니다.
- **Climb milling**은 확인란입니다([툴패스 전략](@/guide/fundamentals/toolpath-strategy.md) 참조).
- **Cutting data** 그룹에는 문서의 공작물 재질, 공구의 날 재질(HSS 또는 초경), 날 수가 담깁니다. 세 가지를 모두 지정하면 **Suggested**에 위 공식으로 계산한 시작 rpm과 이송 속도가 표시됩니다. **Apply suggestion**을 클릭하기 전에는 아무것도 바뀌지 않으며, 적용은 한 번에 실행 취소할 수 있는 단일 단계입니다.
- `camcraft-tools speeds`는 직경이 영이거나, 음수이거나, 유한하지 않거나, 1000 mm를 초과하는 공구와, 직경이 너무 작아 주축 회전수나 이송 속도가 오버플로되는 경우를 거부합니다. 이때는 아무 수치도 출력하지 않습니다. 거부 메시지에는 공구 재질과 직경이 명시됩니다. 이 명령은 0보다 크고 1000 mm 이하인 직경을 받습니다. 공구 라이브러리의 **Suggest feeds and speeds**도 영보다 크지 않은 직경은 거부합니다.
- 제안 수치는 금속, 플라스틱, 목재 계열 라우터 재료 등 공작물 재질 그룹을 담은 소규모 내장 표에서 가져오며, 보수적인 시작값입니다. 이는 출발점이지 한계값이 아닙니다. 제안은 셋업에 지정된 기계의 스핀들 한계를 넘지 않습니다. 장착된 기계가 없으면 기본 기계 파일의 한계를 따르는데, 포스트 프로세서가 셋업을 검사할 때 기준으로 삼는 파일이 바로 이것이므로 제안된 rpm은 포스트 프로세서를 통과합니다. 이때 노트에 그 사실이 표시됩니다("no machine is mounted on this setup: the post checks it against the default machine file" (이 셋업에 장착된 기계가 없어 포스트 프로세서가 기본 기계 파일을 기준으로 검사함)). 이 표가 모든 공구 종류를 다루지는 않습니다. 제안할 수 없는 경우에는 해당 종류의 이름을 명시해 알려 줍니다.
- 칩 두께 감소 보정은 작업에 최적 물림 부하가 지정된 경우에만 적용됩니다. 어댑티브 황삭(Adaptive clearing)에는 지정되어 있습니다.
- 선반 공구에는 일정 절삭 속도와 회전당 이송 속도를 지정할 수 있으며, 이 경우 포스트 프로세서는 최대 rpm 제한과 함께 일정 절삭 속도를 출력합니다.

**CamCraft가 강제하는 한계.** 제안값은 장착된 기계에 명시된 스핀들 회전 범위와 이송 속도 상한 이내로 제한되며, 제한이 적용될 때마다 제안에 그 내용이 표시됩니다. 이와는 별도로, 프로그램 게이트는 공구가 기계에 명시된 rpm보다 높거나 낮게 회전하는 작업과, 추정 스핀들 동력이 기계에 명시된 동력을 초과하는 작업의 포스트 프로세서 출력을 거부합니다(동력 검사는 기계, 재질, 날 수, 공구 물림이 모두 명시된 경우에만 합니다. CamCraft는 명시되지 않은 수치를 근거로 어떤 판단도 하지 않습니다).

공작물을 회전시키는 셋업에는 **공작물 고정 rpm 한계**(척 또는 콜릿의 정격)를 지정할 수도 있습니다. 일정 절삭 속도에서는 기계, 공구, 공작물 고정 장치의 한계 중 가장 낮은 값이 rpm 상한이 됩니다. 일정 rpm에서는 이 한계를 넘는 작업은 rpm을 상한으로 낮추지 않고 작업 이름을 명시해 거부합니다. 그 속도를 전제로 절삭을 계획했기 때문입니다. 여기에는 밀링 머신에서 부품을 스핀들에 물려 하는 선삭도 포함되며, 이 경우 콜릿 정격이 필요합니다. 일반 밀링은 공작물을 회전시키지 않습니다. [셋업](@/guide/set-up/setups.md) 및 [공작물 고정](@/guide/set-up/workholding.md)을 참조하십시오.

CamCraft는 소리나 칩 색상을 측정하지 않으며 기계 강성을 모델링하지 않습니다. 수치가 적절한지는 첫 절삭에서 알게 됩니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

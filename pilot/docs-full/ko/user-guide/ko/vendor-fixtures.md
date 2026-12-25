> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# 공급업체의 고정구 또는 바이스 STEP 사용하기

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

고정구 판, 서브 플레이트, 모듈식 바이스 공급업체는 자사 하드웨어의 STEP 모델을 배포합니다. 이 페이지에서는 그 모델을 CamCraft에 고정구로 가져오고, 올바른 방향으로 돌리고, 기계에 배치한 다음, 고정구 라이브러리에 저장하는 방법을 설명합니다. 아래의 라벨은 앱에 표시되는 그대로입니다.

## 1. 모델 열기: 단위와 축척

1. **File > Model**(Ctrl+O)를 선택하고 `.step`(또는 `.stp`) 파일을 고르십시오.
2. 인치를 선언한 STEP 파일은 인치로 읽어 밀리미터로 표시합니다. 알고 있는 치수 하나를 공급업체의 도면과 대조하여 확인하십시오(예: 판의 전체 길이). 25.4배 차이가 나면 파일의 단위가 도면에 적힌 것과 다른 것입니다. 계속하기 전에 공급업체에 미터법 모델이나 수정된 모델을 요청하십시오.
3. 셋업의 **Post** 페이지에는 **Program units** 선택 항목이 있으며, **Millimeters** 또는 **Inches**를 고를 수 있습니다. 이 항목은 숫자를 표시하고 입력하는 방식과 포스트 출력되는 프로그램의 단위를 바꿉니다. 모델 자체는 항상 밀리미터로 저장됩니다.
4. 인스턴스(occurrence)를 통해 부품을 이동, 회전 또는 반복하는 STEP 어셈블리는 거부되며, 메시지에 해당 바디의 이름이 표시됩니다. CamCraft는 아직 어셈블리 배치를 적용하지 않습니다(#6707). #6707 이전에는 이러한 부품이 잘못된 위치에 들어오거나 사본 하나만 들어왔습니다. 공급업체에 모델을 단일 부품으로 요청하거나, CAD 프로그램에서 어셈블리 구조가 없는 단일 부품으로 내보내십시오.

## 2. 테이블에 놓이도록 방향 맞추기

모델은 장착면이 아래로 향한 상태로 기계 테이블 위에 놓여야 합니다.

1. 브라우저 트리에서 가져온 모델을 선택하여 **Model** 페이지를 여십시오. **Turn X+ / X- / Y+ / Y- / Z+ / Z-** 버튼은 모델을 월드 축을 중심으로 사분의 일 바퀴 회전시키며 즉시 적용됩니다.
2. 그 밖의 각도는 **Tilt about X (roll)**, **Tilt about Y (pitch)**, **Turn about Z (yaw)** 값을 도 단위로 입력한(이동하려면 **X**, **Y**, **Z**도 입력) 다음 **Apply** 버튼을 누르십시오. 모든 변경은 각각 실행 취소 한 단계가 됩니다. (**Setup > Origin**의 회전 컨트롤과 **Align WCS (3-2-1)** 컨트롤은 모델이 아니라 셋업의 공작물 좌표계를 이동합니다. 고정구를 세우는 데에는 사용하지 마십시오.)
3. 계속하기 전에 모델을 위에서 확인하십시오. 부품은 기계에 놓일 모습 그대로 서 있어야 합니다.

## 3. 고정구로 지정하기

1. 브라우저 트리에서 모델의 메뉴를 열고 **Use as fixture**를 선택하십시오(취소하려면 **Stop using as fixture**).
2. 고정구는 툴패스와의 충돌이 검사됩니다. 고정구는 가공되지 않습니다. CamCraft는 소스가 고정구인 작업을 거부합니다.
3. 파일에서 고정구를 바로 추가하려면 셋업의 **Fixtures** 노드를 열고 **Import fixture…** 항목을 선택하십시오.

## 4. 기계에 배치하기

1. **Setup > Setups**를 열고 **Fixtures** 섹션에서 고정구를 찾은 다음, 해당 행에서 **Locate part…** 항목을 선택하십시오.
2. 메이트를 하나에서 세 개까지 지정하십시오. 부품의 면이나 꼭짓점을 고른 다음, 그것이 놓일 고정구의 면이나 꼭짓점을 고릅니다. 일반적인 메이트는 바닥면, 고정 조, 스토퍼입니다(세 점, 3-2-1).
3. 필요하면 오프셋을 밀리미터로, 또는 회전을 도 단위로 설정한 다음 **Apply locate**를 선택하십시오. CamCraft는 부품이 고정구 내부에 놓이는 배치를 거부하고 그 이유를 알려 줍니다.
4. 같은 배치 작업은 모델 페이지에 있는 부품의 **Locate in fixture** 행에서도 시작할 수 있습니다.

## 5. 라이브러리에 저장하고 다시 사용하기

1. 셋업의 **Fixtures** 노드에서 **Save fixture to library…** 항목을 선택하십시오. CamCraft는 같은 이름의 항목을 덮어쓰기 전에 확인을 요청합니다.
2. 다른 셋업이나 문서에서 **Fixtures** 노드를 열고 **Insert from library…** 항목을 선택한 다음 항목을 고르십시오.

## 6. 알아 두어야 할 제한 사항

- **조 벌림이 고정되어 있습니다.** 공급업체의 바이스 모델은 조 벌림이 하나뿐입니다. 사용할 벌림 크기로 모델링하거나, 내장 파라메트릭 바이스를 사용하십시오(PR #802, #788에서 제공됨).
- **고정구 판의 구멍 그리드.** 내장 고정구 판은 구멍 그리드에 고정구를 한 번에 배치합니다(PR #823, #819에서 제공됨). 판 그리드에 있지 않은 고정구를 배치하려면 **Locate part…** 항목을 사용하십시오.
- **안전 거리를 확인하십시오.** 모델의 정확도는 공급업체 파일의 정확도를 넘지 못합니다. 첫 절삭 전에 실제 하드웨어를 기준으로 안전 거리를 확인하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

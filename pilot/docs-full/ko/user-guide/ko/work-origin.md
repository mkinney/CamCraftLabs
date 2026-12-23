> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# 공작물 원점의 위치와 변경 방법

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

모든 셋업에는 공작물 원점(WCS, 공작물 좌표계)이 하나씩 있습니다. 이 점은 프로그램이 X0 Y0 Z0이라고 부르는 점이며, 기계에서 터치 오프하는 점입니다. 기계의 영점과 CamCraft의 원점이 같은 점이 아니면 프로그램은 잘못된 위치를 절삭합니다. 예를 들면 부품 위의 허공에서 움직입니다. 첫 절삭 전에 확인하십시오.

## CamCraft가 원점 위치를 알려 주는 곳

- **WCS(공작물 좌표계) 페이지**(브라우저에서 해당 공작물 설치의 **WCS** 행을 클릭). 제목 아래 줄에 원점이 어디인지 글로 표시됩니다. 예: `G54 origin: top of stock, front-left corner - the program's zero point`.
- **셋업 시트**에는 WCS(공작물 좌표계) 수치 아래의 `origin:` 줄에 같은 문구가 있습니다.
- **뷰포트**는 원점을 WCS(공작물 좌표계)의 세 축 표시로 그립니다.

이 문구는 원점의 위치를 소재 상자를 기준으로, 소재가 없으면 모델의 경계를 기준으로 나타냅니다. 왼쪽과 오른쪽은 X 방향, 앞과 뒤는 Y 방향(작업자는 -Y 쪽인 앞에 섭니다), 아래와 위는 Z 방향입니다. 원점이 상자의 모서리, 가장자리 중점 또는 중심에 있지 않으면, 대신 상자의 왼쪽 면, 앞면, 윗면으로부터의 거리로 표시됩니다.

이 문구는 항상 기계 테이블에 놓인 상태의 소재를 기계 앞쪽에서 본 기준으로 말합니다. 부품을 정렬했거나 다시 클램핑한(뒤집거나 돌린) 공작물 설치에서도, 공작물 원점을 회전한 경우에도 마찬가지입니다. 소재 상자는 테이블 위에 놓이며, 원점을 회전하면 프로그램의 축이 바뀔 뿐 영점이 있는 모서리는 바뀌지 않습니다.

새 공작물 설치의 원점은 직접 배치하기 전까지 월드 원점에 있습니다.

## 변경 방법

WCS(공작물 좌표계) 페이지에서 다음 중 하나를 수행합니다.

- 아홉 개의 **Anchor on** 점 중 하나를 클릭합니다(먼저 그 점의 Z 높이를 선택). 그러면 원점이 즉시 배치됩니다. 또는
- **X / Y / Z origin** 원점 값과 각도를 입력한 다음, 페이지 하단의 **Close** 옆에 있는 **Set origin** 버튼을 클릭합니다. 입력한 값 중 적용을 기다리는 것이 없으면 이 버튼은 회색으로 비활성화됩니다.

입력한 값이 아직 적용되지 않은 동안에는 바닥글에 **Origin not applied** 표시가 나타납니다. 페이지를 닫아도 그 값은 적용되지 않습니다. 직각 회전과 **Level**은 즉시 적용됩니다.

페이지 아래쪽의 공작물 좌표계 오프셋 드롭다운(G54-G59)은 포스트 프로세서가 출력하는 워드만 선택합니다. 원점은 이동하지 않습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

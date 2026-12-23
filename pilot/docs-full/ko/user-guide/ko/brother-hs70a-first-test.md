> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Brother HS-70A 포스트 프로세서 테스트

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

포스트 프로세서 `brother-hs-wire.cps`("Brother HS Wire EDM")와 기계 파일 `brother-hs70a.mch`("Brother HS-70A")는 실제 작동 중인 컨트롤이 아니라 Brother 설명서를 바탕으로 작성되었습니다(#7518). 아직 아무도 HS-70A에서 그 출력을 실행해 본 적이 없습니다. 이 페이지에서는 첫 테스터에게 프로그램을 단계별로 안전하게 확인하는 방법과 보고할 내용을 안내합니다.

출처와 각 사실이 실린 페이지는 `docs/decisions/7518-brother-hs-wire-post.md`에 있습니다.

## 포스트 프로세서가 출력하는 내용

기본 옵션으로 포스트 처리한 20 x 20 mm 정사각형 펀치는 다음 프로그램입니다(골든 파일 `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`).

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

0.165 mm 오프셋은 예시 조건(와이어 0.25 mm, 갭 0.04 mm)에 따른 값입니다.

- `G92 X Y`는 "와이어가 지금 이 점에 있다"는 뜻입니다. HS-70A 조작 설명서에서 가공 시작점에 대해 설명한 대로, 사이클 스타트 전에 와이어를 수직으로 한 상태에서 그 위치에 놓습니다(조그, 모서리 찾기 또는 홀 중심 맞추기).
- 프로그램은 와이어를 결선하고 조건을 불러올 수 있도록 정지하고(`M00`), 와이어를 절단하고 슬러그를 제거할 수 있도록 다시 정지합니다.
- `F` 워드 없음: 절삭 속도는 조건이 정합니다.
- `G41` / `G42` 없음: 와이어 오프셋(와이어 반경 + 스파크 갭)은 이미 경로에 반영되어 있습니다. 컨트롤의 오프셋을 제로로 설정하십시오. 그렇게 하지 않으려면 오프셋 레지스터를 호출하지 마십시오.
- 원호는 `G2` / `G3`이며, `I J`는 원호 시작점에서 측정합니다.

## 첫 테스트 전에

1. "Brother HS-70A"에서 Machine 편집기를 여십시오. 사용하는 기계의 X, Y, U, V 이동 거리를 입력하십시오. 설명서에는 이 값이 없으므로 파일에도 없습니다.
2. 예시 조건 `1`과 `2`를 교체하십시오. 컨트롤에서 불러올 조건의 와이어 지름과 스파크 갭을 설정하십시오. 경로 오프셋은 와이어 지름의 절반에 갭을 더한 값입니다. 예시 수치를 그대로 쓰면 부품 치수가 틀려집니다.
3. 두께 약 10 mm의 평평한 자투리 판에 20 x 20 mm 정사각형 펀치를 포스트 프로세서로 출력하십시오(Wire Contour(와이어 윤곽), side Punch, 시작점은 정사각형 바깥 10 mm).

## 1단계 - 컨트롤 화면에서 프로그램 확인(축 이동 없음)

1. 파일을 컨트롤에 불러오십시오(방법은 아래 질문 참조). 프로그램을 불러오거나 편집하려면 데이터 보호 키가 OFF에 있어야 합니다.
2. PROGRAM 화면에서 프로그램을 읽어 보십시오. 컨트롤이 프로그램을 읽을 때 알람이 발생하는지 살펴보십시오. 각 알람의 번호와 문구를 적어 두십시오.
3. 머신 록([M.LCK])을 켜고 MEM 모드에서 프로그램을 실행하십시오. 축은 움직이지 않습니다. 그래픽 화면 또는 위치 화면에서 다음을 확인하십시오.
   - 경로가 20 x 20 정사각형이며, 20 x 20 µm도 아니고 1000배 크지도 않은지(소수점 문제)
   - 시작점이 프로그램 주석에 적힌 위치인지
   - 프로그램이 각 `M00`에서 정지하는지
   - 실행이 알람 없이 `M02`에서 끝나는지
4. 머신 록을 끄십시오.

## 2단계 - 와이어를 결선하지 않은 상태의 드라이 런

1. 상부 노즐이 판에서 충분히 떨어지도록 Z를 올리십시오.
2. 와이어를 결선하지 마십시오. 가공 전원([ELEC])과 물은 꺼 두십시오.
3. 가이드를 시작점에 놓으십시오.
4. MEM 모드에서 느린 이송 속도(드라이 런 모드 또는 가장 낮은 테이블 속도)로 프로그램을 실행하십시오. 각 `M00`에서 [START]를 다시 누르십시오.
5. 가이드가 정사각형을 따라가는지 지켜보십시오. 노즐이 클램프에 가까워지면 [HOLD]로 정지하십시오.

## 3단계 - 자투리 재료에서 정사각형 절단

1. 자체 조건표에서 부드러운 조건(낮은 파워)을 사용하십시오.
2. 와이어를 수직으로 한 상태로 시작점에서 와이어를 결선하십시오.
3. 프로그램을 실행하십시오. 첫 번째 `M00`에서 조건을 불러온 다음 [START]를 누르십시오.
4. 절단이 끝난 후 두 번째 `M00`에서 와이어를 절단하고 슬러그를 제거하십시오.
5. 정사각형을 측정하십시오. 측정한 치수와 사용한 와이어, 갭, 오프셋을 보고하십시오.

## 컨트롤이 워드를 거부할 때 시도할 포스트 프로세서 옵션

| 옵션 | 기본값 | 다음과 같을 때 시도 |
|---|---|---|
| 숫자 형식 | 소수점(`X12.5`) | 정사각형이 1000배 작거나 컨트롤이 소수점을 거부하는 경우: Integer um(`X12500`)을 선택 |
| 시작점 | `G92 X Y` | 컨트롤이 `G92`를 거부하는 경우: Work offset(공작물 좌표계 오프셋)을 선택하고 컨트롤에서 공작물 원점을 설정 |
| G21 / G20 출력 | 켜짐 | 컨트롤이 `G21`을 거부하는 경우 |
| O 행 출력 | 켜짐 | 컨트롤이 파일의 `O` 행을 거부하는 경우 |
| 조건 호출 | `M00` 정지와 안내 주석 | `G210 U<n>`이 저장된 조건을 호출한다는 것을 확인한 경우 |
| 줄 끝 문자 | LF | 전송에 CR LF가 필요한 경우 |

## 미해결 질문

각 질문에 대한 답을 이슈 또는 PR에 남겨 주시고, 알람 문구가 있으면 함께 적어 주십시오.

1. HS-70A는 소수점(`X12.5`)을 읽습니까, 아니면 정수 µm(`X12500`)를 읽습니까?
2. `G21`과 `G20`을 받아들입니까?
3. `G92 X Y`를 받아들입니까? 그렇지 않다면 어떤 코드가 시작점을 설정합니까?
4. 파일에 있는 `%`와 `O` 행을 받아들입니까?
5. 어떤 코드가 저장된 조건을 호출합니까(`G210 U<n>`)? 아니면 조건을 화면에서만 설정합니까?
6. AWT를 사용하는 경우: 어떤 M 코드가 와이어를 결선하고(M522?), 어떤 M 코드가 와이어를 절단합니까?
7. 어떤 코드가 테이퍼를 켜며, 어떤 워드로 각도를 지정합니까? (이것이 확인될 때까지 포스트 프로세서는 테이퍼를 거부합니다.)
8. 작업장에서 `G41` / `G42 H<n>`(컨트롤의 와이어 오프셋)를 사용합니까?
9. 컨트롤이 `M01`을 받아들입니까? (포스트 프로세서는 정지할 때마다 `M00`을 출력합니다.)
10. 프로그램은 어떻게 컨트롤로 전송합니까(Ethernet, RS-232C, 플로피, USB)? 줄 끝 문자, 보 레이트, 패리티는 무엇입니까?
11. X, Y, U, V, Z 스트로크와 최대 테이퍼 각도는 얼마입니까?
12. 코너 모따기/둥글기 기능은 기본적으로 켜져 있습니까?

테스트를 마치면 "Machine support report"(기계 지원 보고) 이슈 양식으로 보고하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

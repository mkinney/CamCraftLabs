+++
title = "다른 CAM 시스템에서 옮겨 오기"
description = "현재 사용하는 CAM 시스템에서 CamCraft로 가져올 수 있는 것, 가져오는 방법, 다시 만들어야 하는 것을 설명합니다."
weight = 5
aliases = ["guide/migrating/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

CamCraft는 자체 형식과 중립 형식을 읽습니다. 다른 어떤 CAM 시스템의 공구 라이브러리 파일, 프로젝트 파일, 포스트 프로세서도 읽지 않으며, 이 문서에서 그렇게 하도록 요구하는 것도 없습니다. 부품과 공구 목록은 일반 형식으로 옮겨 오고, 나머지는 다시 만듭니다. 이 페이지에서는 공구부터 시작하여 그 과정을 안내합니다.

## 0.26.0으로 업그레이드

CamCraft 0.26.0은 프로젝트 형식 **78**로 저장합니다. 지원되는 이전 프로젝트를 열고 불러올 때 변환합니다. 0.25.0을 포함한 이전 빌드는 0.26.0에서 저장한 프로젝트를 거부합니다. 다른 사람에게 아직 이전 빌드가 필요하다면 이전 사본을 보관하십시오. 이번 형식 변경에는 디버링(Deburr) 현 너비의 의미, 셋업 생성 순서, 저장된 공구 예약이 포함됩니다.

이전 프로젝트를 포스트 프로세서로 출력하기 전에 각 **part-off** 작업을 다시 생성하십시오. 이제 커프(kerf)는 전부 절단 평면의 환봉 쪽에 놓입니다. 이전에 캐시된 경로는 다시 생성할 때까지 포스트 프로세서로 출력할 수 없습니다.

이후 릴리스에서 프로젝트 형식이 다시 변경되었습니다. 릴리스 노트에 각 변경 사항이 나와 있으며, 이전 버전의 CamCraft는 더 새로운 프로젝트를 거부합니다.

길이 단위가 없는 **STEP** 파일의 경우, 데스크톱 앱은 모델이 **millimetres**(밀리미터)와 **inches**(인치) 중 어느 단위로 작성되었는지 묻습니다. 의도한 단위를 선택하십시오. Cancel을 선택하면 아무것도 가져오지 않습니다. CamCraft는 더 이상 밀리미터로 가정하지 않습니다. MCP 및 스크립트 가져오기에서는 `units`(`"mm"` 또는 `"in"`)를 반드시 지정해야 합니다. 기존 단위 규칙과 홀더 및 고정구의 제한 사항은 [단위와 좌표](@/guide/reference/units-and-coordinates.md#imported-models)를 참조하십시오.

## 도구

절차는 다음과 같습니다. 현재 사용하는 CAM 시스템에서 공구 목록을 중립 형식으로 내보내고(대부분의 시스템은 CSV나 스프레드시트 형식의 공구 목록을 작성할 수 있습니다), 그 열을 CamCraft의 공구 필드에 대응시킨 다음, CamCraft 공구 라이브러리 파일을 작성하여 가져옵니다.

Tormach PathPilot 공구 테이블(`.csv`)이나 Hurco WinMax 테이블(`.TCM`)은 이런 파일이 필요 없습니다. CamCraft가 직접 가져옵니다. [기계 공구 테이블](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)을 참조하십시오.

### 공구 라이브러리 파일

공구 라이브러리는 CamCraft 고유의 `camcraft-tools` 형식 버전 1로 된 JSON 파일입니다. 앱은 `.camtools` 확장자를 제안하며, `.json` 이름도 사용할 수 있습니다. 파일의 모습은 다음과 같습니다.

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format`은 표시된 것과 정확히 같아야 합니다. 이 단순한 형태에서 `version`은 1입니다. CamCraft는 버전 1부터 11까지 읽습니다(`max_chip_load`를 지정한 공구가 있으면 파일이 버전 11이 됩니다). `units`는 선택 사항이며, 지정하는 경우 반드시 `"mm"`이어야 합니다. 앱에 어떤 단위가 표시되든 파일의 모든 길이는 밀리미터입니다. 인치 단위 공구 시트의 값은 파일을 작성하기 전에 밀리미터로 환산하십시오.
- 각 공구에는 비어 있지 않고 고유한 `name`이 필요합니다. 이름이 중복되거나, 정의가 없거나, 정의가 CamCraft의 타당성 검사를 통과하지 못하면 파일 전체가 거부되고 문제가 된 이름이 표시됩니다. 일부만 가져오는 일은 없습니다.
- 바깥 래퍼 없이 `{name, definition}` 객체만 나열한 목록도 허용됩니다.

공구의 `definition`에는 다음 필드가 들어갑니다. 선택 사항으로 표시되지 않은 모든 필드는 필수입니다. 해당 공구 종류에 적용되지 않는 필드에는 `0`을 사용하십시오.

| 항목 | 의미 |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, 선삭 종류인 `turning`, `groove`, `thread`, `form` 등이 있습니다. 여기에 나열되지 않은 종류는 해당 종류의 공구를 내보낸 파일에서 단어를 복사하십시오(아래 참조). |
| `diameter` | 절삭 직경, mm. 0보다 커야 하고 500 이하여야 합니다. |
| `corner_r` | 코너 반경, mm. 평엔드밀은 `0`입니다. 직경의 절반 이하여야 합니다. |
| `tip_angle` | 선단각(양쪽 날 사이의 전체 각도), 도 단위이며 드릴에서 읽습니다(예: `118`). 선택 사항이며 기본값은 `0`입니다. |
| `pitch` | 나사 피치, 회전당 mm 단위이며 탭에서 읽습니다. 선택 사항이며 기본값은 `0`입니다. |
| `flute_len` | 절삭 날(플루트)의 길이, mm. |
| `shank_d`, `shank_len` | 섕크 직경과 길이, mm. |
| `holder_d`, `holder_len` | 홀더 원통의 직경과 길이, mm: 충돌 검사에서 사용하는 단순 홀더 바디입니다. |
| `material_group` | 제안 절삭 조건이 적용되는 재질의 텍스트 라벨입니다. |
| `rpm`, `feed` | 제안 주축 회전수(rpm)와 이송 속도(mm/min)입니다. |

선택 필드에는 `flutes`(절삭날 수이며, 날당 이송 속도 제안에서 읽습니다)와 `number`(컨트롤러 공구 번호이며, 없으면 포스트 프로세서가 목록에서의 위치를 공구 번호로 출력합니다)가 있습니다.

필요한 종류의 모든 필드를 가장 빨리 확인하는 방법은 앱에서 해당 종류의 공구를 하나 추가하고, **Tool library** 페이지에서 **Export library...** 항목을 실행한 다음 파일을 여는 것입니다. 내보낸 파일은 읽고 직접 편집할 수 있도록 보기 좋게 정렬된 JSON입니다.

### 작업 예제: CSV를 `camcraft-tools`로 변환

내보낸 공구 목록이 다음과 같다고 가정합니다(길이는 mm입니다. 열 이름은 사용하는 시스템이 기록하는 대로이며, 대응 관계는 한 번만 지정하면 됩니다).

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

이에 대응하는 CamCraft 파일에는 같은 세 개의 공구가 들어 있습니다.

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

변환할 때 결정해야 했던 사항에 주목하십시오. `stick_out` 열은 `shank_len`이 되었습니다. CSV에는 홀더 크기가 없으므로 스크립트가 기본 홀더 원통 하나(여기서는 40 mm × 50 mm)를 넣으며, 나중에 실제 홀더로 교체해야 합니다. `tip_angle`은 드릴의 선단각인데 CSV에 들어 있지 않았으므로 스크립트가 118도로 지정합니다. 이 항목들을 각각 공구 시트와 대조하여 확인하십시오.

짧은 스크립트로 변환합니다. 추가 패키지가 필요 없는 Python 3 스크립트입니다.

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

`python convert.py tools.csv shop.camtools`와 같이 실행합니다. 공구 시트가 인치 단위이면 스크립트에서 길이에 25.4를 곱하고, 이송 속도(분당 인치)에도 25.4를 곱하십시오. 스크립트의 출력은 가져오기를 해서 확인하십시오. CamCraft는 이해할 수 없는 파일을 거부하고, 문제가 있는 공구와 필드의 이름을 알려 줍니다.

### 라이브러리 가져오기

**Tool library** 페이지에서 **Import library...** 항목을 선택하고 파일을 고르십시오. 버튼 옆의 모드 선택 항목에서 문서에 이미 있는 이름을 어떻게 처리할지 지정합니다.

- **Add (rename duplicates)**: 절대 덮어쓰지 않습니다. 이미 있는 공구와 동일한 공구는 건너뜁니다. 이름은 같지만 내용이 다른 공구는 `Name (2)`와 같은 새 이름으로 들어옵니다.
- **Update same-named**: 이름이 같은 공구는 공구 번호를 유지한 채 그 자리에서 파일의 정의를 적용받습니다. 따라서 그 공구를 사용하는 작업은 연결이 유지되며, 다시 생성할 때까지 오래된(stale) 상태로 표시됩니다. 문서에 없는 이름은 추가됩니다.
- **Replace library**: 파일이 문서의 전체 공구 세트가 됩니다. 파일에 없는 공구는 제거됩니다. 작업에서 그중 하나라도 사용하고 있으면 가져오기 전체가 거부되고 아무것도 변경되지 않습니다.

가져오기는 수행한 내용(추가, 이름 변경, 건너뜀, 업데이트, 그리고 Replace의 경우 제거)을 보고하며, 가져오기 한 번은 실행 취소 한 단계입니다. 같은 가져오기를 스크립트에서 `cam.importTools(path, "add" | "update" | "replace")`로 실행할 수 있고, `cam.exportTools(path)`는 문서의 공구를 다시 라이브러리 파일로 저장하므로 편리한 백업도 됩니다. 스크립트는 `camcraft-cli script`로 실행합니다. 명령어 목록은 `assets/scripts/cam.d.ts`에 있습니다.

### 홀더

공구는 처음에 `holder_d`와 `holder_len`으로 만든 단순 홀더 원통을 갖습니다. 공구에는 직접 그린 홀더 프로파일이나 배치한 홀더 모델을 지정할 수도 있으며, 공구 편집기의 Body 섹션(**Import body...**)에서 설정합니다. 라이브러리 파일은 이러한 바디를 `body` 키 아래에 담고 기본적으로 함께 가져옵니다(`cam.importTools`에서 `holders`는 true입니다. `false`를 전달하면 바디를 제외하며, 이때 요약에 제외된 홀더 수가 표시됩니다). 공급업체 STEP 파일에서 가져온 홀더 모델에는 [공급업체 고정구 안내서](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md)에 설명된 것과 동일한 단위 및 배치 검사가 적용됩니다.

### 절삭하기 전에 확인

가져온 후에는 공구 몇 개를 골라 직경, 날 길이, 돌출 길이, 공구 번호를 공구 시트와 비교하십시오. 공구 번호가 가장 중요합니다. `number`가 없는 공구는 포스트 프로세서에서 목록 내 위치가 번호로 출력되며, CamCraft는 두 공구가 같은 번호로 출력되는 프로그램의 포스트 프로세서 출력을 거부합니다.

## 모델

**File > Model**로 부품을 가져오십시오. STEP이 권장 형식이며 STL 및 OBJ 메시도 사용할 수 있습니다. 모델은 밀리미터 단위로 저장됩니다. 인치로 선언된 STEP 파일은 인치로 읽어 밀리미터로 표시하므로, 알고 있는 치수 하나를 도면과 대조하여 확인하십시오. 25.4배 차이가 나면 계속 진행하기 전에 파일을 수정하십시오.

STEP 모델은 삼각형 메시로 변환됩니다. 이 메시의 한도는 STEP 패싯 예산이며, 기본값은 삼각형 30백만 개입니다. 예산을 초과하는 큰 모델은 축소하여 가져오며, CamCraft는 표면이 얼마나 정밀하게 근사되었는지 알려 줍니다. 이 모델에 대한 검사는 더 엄격해지고, 너무 거칠어 검사할 수 없는 모델의 작업은 포스트 프로세서 단계에서 거부됩니다. 이를 해결하려면 더 큰 예산으로 다시 가져오십시오. 가져오기 전에 모델 페이지에서 **STEP facet budget (next import)** 값을 설정하거나, 스크립트에서 `cam.import(path, name, facetBudget)`로 전달하십시오. 어느 방법이든 1 000부터 60 000 000까지의 값을 받습니다.

## 기계와 포스트 프로세서

**Setup**에서 사용하는 기계에 가장 가까운 내장 기계와 포스트 프로세서를 선택하십시오. [셋업](@/guide/set-up/setups.md) 및 [포스트 프로세서 출력](@/guide/check-and-post/posting.md)을 참조하십시오. CamCraft는 범용 밀링 머신, 선반, 밀턴(회전 공구가 있는 선반), 여러 Tormach 및 기타 기계용 기계 파일(`.mch`)과, Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera, Fanuc Lathe용 포스트 프로세서(`.cps` 스크립트)를 제공합니다. 해당 파일이 없는 기계의 경우, 기여자 안내서 [기계 온보딩](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)에 기계 파일이 기록하는 내용과 그 정보의 출처가 설명되어 있습니다.

현재 시스템의 포스트 프로세서는 옮겨 올 수 없으며, 그 출력을 그대로 복사해 사용해서도 안 됩니다. 사용하는 기계의 설명서를 바탕으로 `.mch` 파일에 기계를 다시 작성하고, CamCraft 포스트 프로세서를 사용하거나 직접 작성하십시오. 다른 시스템의 기계 파일이나 포스트 프로세서 파일에서는 아무것도 가져오지 않습니다.

CamCraft가 어떤 기계용으로 처음 출력하는 프로그램은 새 포스트 프로세서와 똑같이 검증해야 합니다. G코드를 읽고, 스핀들을 끄고 Z를 올린 상태에서 드라이 런을 한 다음, 무엇이든 절삭하기 전에 싱글 블록으로 실행하십시오. CamCraft의 검사를 통과했다고 해서 기계가 안전하다는 인증은 아닙니다.

## 개념

현재 사용하는 시스템에는 다음 항목을 가리키는 고유한 명칭이 있습니다. CamCraft의 명칭은 다음과 같습니다.

| 개념 | CamCraft 지원 |
|---|---|
| 부품의 고정 방식과 방향 | **셋업**. 원하면 셋업마다 고유한 기계와 포스트 프로세서를 지정할 수 있습니다 |
| 공작물 좌표계 | 셋업의 **공작물 좌표계 오프셋**. **Setup > Origin**에서 설정합니다 |
| 원재료 | **Stock**. 이전 셋업에서 이어받을 수 있습니다 |
| 절삭 단계 | 셋업의 목록에 있는 **operation** |
| 커터 | 공구 라이브러리의 **tool**. 컨트롤러 번호가 있습니다 |
| NC 파일 작성기 | **포스트 프로세서**(`.cps`). 기계의 `.mch` 정보를 사용하여 실행됩니다 |

CamCraft는 알고 있는 모델, 소재, 고정구, 기계 정보에 비추어 프로그램이 안전함을 입증할 수 없으면 포스트 프로세서 출력을 거부합니다. 익숙한 방식보다 엄격하게 느껴질 수 있습니다. [CamCraft가 거부하는 경우](@/guide/reference/refusals.md)를 참조하십시오.

## 이전되지 않는 항목

기존 툴패스와 NC 프로그램은 가져오지 않습니다. 작업은 CamCraft에서 부품으로부터 다시 생성하고, 프로그램은 포스트 프로세서로 다시 출력합니다. 이송 속도, 회전수, 모든 작업 파라미터는 다시 입력해야 합니다. 입력하는 동안 이전 셋업 시트를 화면 옆에 두십시오. 기계와 포스트 프로세서는 위에서 설명한 대로 다시 만듭니다.

## 첫 작업 체크리스트

1. 앱을 설치하고 확인합니다([설치](@/guide/getting-started/install.md), [첫 실행](@/guide/getting-started/first-run.md)).
2. 공구 목록을 가져와 공구 시트와 비교합니다.
3. 부품을 가져와 치수 하나를 단위까지 포함하여 확인합니다.
4. 기계, 포스트 프로세서, 소재, 공작물 좌표계 오프셋을 설정합니다([셋업](@/guide/set-up/setups.md)).
5. 작업을 추가하고 생성한 다음 진단 메시지를 읽습니다.
6. 포스트 프로세서로 출력합니다([포스트 프로세서 출력](@/guide/check-and-post/posting.md)). 거부는 결함이 아니라 결과입니다. 그 내용을 읽으십시오([거부](@/guide/reference/refusals.md)).
7. G-code를 읽으십시오. 스핀들을 끄고 Z를 올린 상태에서 드라이런한 다음, 재료를 절삭하기 전에 컨트롤에서 싱글 블록으로 실행하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

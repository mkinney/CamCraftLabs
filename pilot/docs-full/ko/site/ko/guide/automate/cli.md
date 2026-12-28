+++
title = "명령줄"
description = "창 없이 프로젝트와 스크립트를 처리하거나, 실행 중인 창으로 MCP 호출을 보냅니다."
weight = 1
aliases = ["guide/cli/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

`camcraft-cli` 명령은 보통 헤드리스로 실행됩니다. 창과 같은 명령, 같은 포스트 프로세서 게이트를 사용하지만 UI는 없습니다. `--ui` 옵션을 사용하면 대신 기존 창을 제어합니다. [설치](@/guide/getting-started/install.md) 문서에 나온 대로 빌드하세요(디버그 빌드는 `target/debug/camcraft-cli`, 릴리스 빌드는 `target/release/camcraft-cli`입니다). 아래의 헤드리스 출력 예는 이 저장소의 0.18.0 빌드를 저장소 루트에서 실행한 것이며, 명시한 곳에서는 출력을 일부 생략했습니다. 로그 줄(타임스탬프)은 메시지만 남기고 줄였습니다.

<a id="open-a-file-in-the-window"></a>

## 창에서 파일 열기

명령줄에서 파일 하나를 열려면 데스크톱 실행 파일 `camcraft-ui` 명령을 사용하세요. 이 명령은 새 창을 시작합니다. 아래에 설명하는, 기존 창에 대한 `--ui` 연결과는 별개입니다.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

창에서는 `.stl`, `.obj`, `.step`, `.stp` 파일, 네이티브 `.sc` 및 `.solidcraft` Solidcraft 설계, 프로젝트(`.cc` 또는 이전 형식인 `.camproj` 파일)를 열 수 있습니다. 모델은 일반 가져오기 명령을 거치고, 프로젝트는 일반 열기 명령을 거칩니다. 옵션의 값은 파일 경로로 취급하지 않습니다.

파일이 둘 이상이거나, 알 수 없는 확장자이거나, 파일이 아닌 경로이면 거부되며, 메시지(`open refused: ...`)에 해당 항목의 이름이 표시됩니다. 이 경우에도 창은 빈 프로젝트로 시작합니다. 이 방식은 이미 실행 중인 창으로 파일을 전달하지 않습니다. macOS에서는 바이너리에 경로를 전달하면 작동하지만, `open -a` 파일 이벤트는 이 시작 인수 방식에서 지원되지 않습니다.

`camcraft-ui --read-only job.cc` 명령은 프로젝트를 읽기 전용으로 엽니다. 함께 제공되는 예제, 배포된 잡, 공유 폴더의 참조 사본에 사용하세요. 변경은 할 수 있습니다. Save는 열어 둔 파일을 덮어쓰지 않고 Save As를 엽니다. 다른 경로를 선택하여 자신의 사본을 저장하고 계속 편집하세요. Save As에서 열어 둔 파일을 선택하면 거부됩니다. 다른 파일로 저장할 때까지 제목 표시줄에 **(read-only)** 문구가 표시됩니다. 모델 파일은 평소대로 가져옵니다. 가져오기는 새 프로젝트를 만들기 때문입니다. 에이전트는 MCP 도구 `open_project`에 `read_only: true` 값을 지정하여 같은 결과를 얻습니다.

## 실행 중인 창 제어하기

먼저 CamCraft를 시작하십시오. `--ui` 레인은 동일한 [MCP 도구](@/guide/automate/mcp.md)를 그 창으로 보냅니다. 각 호출은 창 자체의 문서와 실행 취소 기록에서 실행됩니다. 변경 사항은 그 창에 나타나며 **Ctrl+Z**로 실행 취소할 수 있습니다. 별도의 헤드리스 문서로 대체해 실행하는 일은 없습니다.

다음 명령 형식을 사용하십시오(캡처한 출력이 아닙니다).

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows`는 검색용 파일에서 프로세스 ID, 버전, 열려 있는 프로젝트 경로를 나열합니다. 비정상 종료된 창은 오래된 파일을 남길 수 있습니다. 창이 여러 개이면 `--window`와 함께 프로세스 ID 또는 열려 있는 프로젝트 경로를 지정하여 하나를 선택하십시오. `call`은 MCP 도구 이름과 선택적 JSON 객체를 받습니다. 그리고 도구의 응답을 출력합니다. `mcp`는 에이전트의 stdio MCP 세션을 창에 연결하며, 다른 문서를 시작하지 않습니다. `script`와 `process`는 `--ui`를 받지 않습니다.

- 실행 중인 창이 없는 경우(또는 오래되었거나 확인되지 않은 링크 파일만 있는 경우): 종료 코드 3, 아무것도 실행되지 않습니다.
- 창이 여러 개인데 선택하지 않았거나 인수가 잘못된 경우: 종료 코드 2.
- 도구 호출이 거부된 경우: 종료 코드 1.
- 창이 다른 명령을 처리 중인 경우: 종료 코드 4. 링크는 한 번에 하나의 클라이언트만 처리합니다. 실행 중인 명령(오래 걸리는 `generate` 등)이나 열려 있는 `--ui mcp` 세션이 링크를 점유하고 있으면, 두 번째 `call` 또는 `mcp` 연결은 핸드셰이크를 최대 5초 동안 기다린 뒤 창의 프로세스 ID 및 프로젝트(또는 `an unsaved document`)와 함께 `is busy with another call (nothing ran)`를 출력하고 종료 코드 4로 종료합니다. 창을 다시 시작하거나 링크 파일을 삭제하지 말고, 진행 중인 호출이 끝날 때까지 기다린 후 다시 시도하십시오.
- 호출에 성공한 경우: 종료 코드 0.

창 검색에는 현재 사용자의 로컬 링크 폴더를 사용합니다. 이 폴더의 파일에는 연결 토큰이 들어 있으므로 공유하지 마십시오. `CAMCRAFT_UI_LINK_DIR`는 이 폴더를 다른 폴더로 지정합니다. `CAMCRAFT_UI_LINK=off`로 시작한 창에는 링크가 없습니다.

## 도움말 및 버전

명령 목록을 보려면 `camcraft-cli help`를 사용하고, 명령을 실행하지 않고 플래그를 확인하려면 명령에 `--help`를 추가하십시오. `camcraft-cli --ui --help`는 실행 중인 창 레인을 설명합니다. 아래의 이전 헤드리스 캡처는 0.18.0의 사용법 화면이며, 현재의 전체 명령 목록이 아닙니다.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## 프로젝트 생성 및 포스트 프로세서 출력

`process`는 프로젝트(`.cc` 또는 이전 형식인 `.camproj`)를 불러와 툴패스를 생성하고, Post와 동일한 검사를 실행하며, `-o`를 지정하면 NC 프로그램을 씁니다. `-o`를 지정한 경우 `--post-option <key=value>`는 포스트 프로세서 스크립트의 옵션 하나를 재정의합니다. 옵션이 더 있으면 반복해서 지정하십시오.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

`-o`가 없으면 생성과 검증만 하고 아무것도 쓰지 않습니다(이 경우에도 종료 코드 0).

`--cps`로 포스트 프로세서를 선택하십시오. 내장 이름(대소문자 구분, 아래 오류 메시지에 나열됨) 또는 `.cps` 파일의 경로를 지정합니다.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## 시뮬레이션 작업 데이터 내보내기

시뮬레이션 작업 데이터(sim job)는 셋업 하나의 시뮬레이션에 필요한 것, 즉 부품, 소재, 공작물 고정 장치, 공구, 그리고 각 작업의 계획된 툴패스입니다. 형식은 `camcraft.sim-bundle.v1` 디렉터리입니다.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup`는 셋업의 이름을 지정하며, 프로젝트에 셋업이 둘 이상이면 필요합니다. 디렉터리는 새 디렉터리이거나 비어 있어야 합니다. 툴패스는 생성되어 있고 최신 상태여야 합니다. `sim-job`은 생성하지 않습니다. 종료 코드: 0 작성됨, 1 거부됨, 2 사용법 오류.

| 파일 | 내용 |
|---|---|
| `setup.json` | 매니페스트, 공작물 좌표계 오프셋 원점, 그리고 직육면체나 원통인 경우 해석적 소재 정의 |
| `tools.json` | 작업에 사용하는 공구: 종류, 커터, 섕크와 홀더, 드릴의 선단각(`tip_angle_deg`) |
| `part.stl` | 셋업에서 고정하는 방향으로 돌려 놓은 부품 |
| `stock.stl` | 소재가 축에 정렬된 직육면체나 곧게 선 원통이 아닌 경우의 소재 |
| `workholding/NN.stl` | 셋업의 고정구와 기계 테이블 |
| `plan/NN.cl` | 각 작업의 커터 중심 경로(프로그램 순서) |

계획 경로의 Z 높이를 포함하여 모든 길이는 셋업 좌표계 기준의 밀리미터 단위입니다. 프로그램 좌표는 셋업 좌표에서 공작물 좌표계 오프셋의 원점을 뺀 값입니다.

작업 데이터가 사실을 정확히 나타낼 수 없는 경우 `sim-job`은 아무것도 쓰지 않고 그 이유를 알려 줍니다. 해당하는 경우는 툴패스가 오래되었거나 없음, 소재나 부품이 없음, 이전 셋업에서 남은 소재, 엔드밀, 볼 엔드밀, 불 엔드밀 또는 끝이 뾰족한 드릴 이외의 공구(스폿 드릴, 바닥이 평평한 드릴, 탭 및 그 밖의 구멍 가공 공구는 거부됩니다), 선반, 시트, 와이어, 경사 또는 로터리 작업, 포스트 프로세서로 출력된 패턴, 회전되거나 뒤집힌 공작물 좌표계 오프셋입니다. 작업 데이터는 형상과 경로를 기술합니다. 프로그램에 충돌이 없다는 증명은 아닙니다.

<a id="run-a-script"></a>

## 스크립트 실행

`script`는 `cam` 동사(verb)를 통해 JavaScript 작업(`.js` 또는 `.camscript` 파일)을 실행합니다(타입 정의는 `assets/scripts/cam.d.ts`에 있으며, 실행 가능한 예시는 `assets/scripts/example-batch.js`입니다). 모든 상태 변경은 창에서와 동일한, 실행 취소 가능한 명령을 거칩니다. `cam.log`는 로그에 기록하며, 스크립트의 마지막 동사 응답은 stdout에 JSON으로 출력됩니다.

모델과 공구 라이브러리를 가져옵니다(`scratch/import.js`).

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(`cam.log`는 각 인수를 별도의 줄에 출력합니다.) `importTools`는 모드 `"add"`, `"update"` 또는 `"replace"`, 선택 항목인 `holders`, 선택 항목인 `format`(`"auto"`, `"camtools"`, `"pathpilot"` 또는 `"hurco"`), 선택 항목인 `units`(`"mm"` 또는 `"inch"`)를 받습니다. `exportTools`도 선택 항목인 `format`과 `units`를 받습니다(또는 경로의 확장자로 PathPilot `.csv`와 Hurco `.TCM`를 감지합니다). Hurco `.TCM` 내보내기는 홀더에 게이지 길이가 지정되지 않은 공구를 거부합니다(이러한 공구는 `.camtools`로 내보내십시오). 라이브러리를 교체하기 전에 [공구 및 공구 라이브러리](@/guide/set-up/tools.md)를 읽으십시오. 해당 페이지에서는 지원 형식, 공구 번호, 가져오기 거부 사유를 설명합니다. 현재 라이브러리를 보존해야 하면 교체하기 전에 사본을 내보내십시오.

프로젝트를 생성하고 포스트 프로세서로 출력합니다(`scratch/job.js`).

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

경로 없이 `cam.save()`를 호출하면 `cam.load`가 연 파일에 덮어써 저장합니다. 불러온 후 또는 마지막 저장 후에 디스크의 해당 파일이 변경된 경우에는 저장을 거부하고 파일 이름을 알려 줍니다. 예를 들어 두 번째 CamCraft 창, `git pull` 또는 공유 폴더를 사용하는 동료가 파일을 쓴 경우입니다. 다른 경로에 저장하거나 `cam.save(null, { overwrite: true })`로 파일을 교체하십시오.

## 종료 코드

| 코드 | 의미 | 확인된 사례 |
|---|---|---|
| 0 | 성공: 실행이 완료되었고, `process`의 경우 검증도 통과함 | 위의 모든 실행 |
| 1 | 거부 또는 실패: 포스트 프로세서 출력 거부, 파일 없음, 알 수 없는 포스트 프로세서 이름, 스크립트 오류 | 아래 |
| 2 | 사용법 오류: 명령이 없거나 알 수 없음, 인수 누락, 스크립트 파일을 읽을 수 없음, 또는 창이 여러 개인데 `--window` 없이 `--ui`를 사용함 | 아래 |
| 3 | `--ui`에만 해당: 응답한 실행 중인 창이 없음(또는 링크 파일이 오래되었거나 확인되지 않음). 아무것도 실행되지 않음 | 실행 중인 창 레인 |
| 4 | `--ui`에만 해당: 창이 다른 호출을 처리 중임. 아무것도 실행되지 않음 | 실행 중인 창 레인 |

거부 메시지는 stderr에 출력되며, 거부된 포스트 프로세서 실행은 파일을 쓰지 않습니다. 프로그램 게이트나 경고가 포스트 프로세서 실행을 거부하면 stdout에도 JSON 한 줄이 출력됩니다. 이 JSON에는 `reason`(stderr에 출력된 텍스트)과 `findings`가 들어 있습니다. 각 검출 항목에는 `verify` 도구가 제공하는 것과 같은 `op`, `move`, `kind`, `message`, `blocks_post`가 있으며, 게이트 문제에는 `gate_kind`도 있습니다. 포스트 프로세서 스크립트의 텍스트인 경우 `kind`는 `null`입니다. 아래의 예처럼 텍스트만 있는 거부는 JSON을 출력하지 않습니다.

`-o`를 사용하면 `process`의 JSON 응답에 `post_findings`가 포함됩니다. 이는 작성된 포스트 프로세서 출력의 경고이며, 아무것도 차단하지 않습니다. 작업 스크립트에서는 `cam.post`가 이 경고를 `findings`로 반환하며, 거부된 `cam.post`의 오류에도 `findings`가 있습니다.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

위의 `script` 인수 관련 줄은 현재의 메시지 텍스트를 보여 줍니다.

셸 스크립트에서는 출력 텍스트가 아니라 종료 코드를 검사하십시오: `camcraft-cli process job.cc -o out.nc || exit 1`.

## 에이전트 스킬 설치

`camcraft-cli --skill <folder|claude|copilot> install`은 이 명령줄의 사용법, 즉 레인, 종료 코드, 예시, 전체 도움말 텍스트를 알려 주는 AI 에이전트 스킬을 작성합니다. `folder`는 `--dir`로 지정한 폴더에 `SKILL.md`를 씁니다. `claude`는 현재 폴더에, `--user`를 지정하면 홈 폴더에 `.claude/skills/camcraft-cli/SKILL.md`를 씁니다. `copilot`은 `.github/instructions/camcraft-cli.instructions.md` 파일을 씁니다. `--force`는 이미 있는 스킬 파일을 교체합니다.

지정한 폴더 또는 그 아래 어디에든 심볼릭 링크가 있으면, 대상이 없는 링크와 Windows 정션을 포함하여, `--force`를 사용해도 설치가 거부됩니다. 진단 메시지에는 해당 링크의 경로가 표시됩니다. 지정한 폴더보다 상위에 있는 심볼릭 링크는 허용됩니다(예: macOS의 `/tmp`). 일반 파일은 `--force`로 여전히 교체됩니다.

## camcraft-sim으로 포스트 프로세서 출력 프로그램 검사

`camcraft-sim`은 독립 실행형 프로그램입니다. `camcraft-sim check`는 포스트 프로세서로 출력한 G-code 파일을 다시 읽어, 창 없이 소재, 공구, 기계 파일, 고정구를 기준으로 판정합니다. 종료 코드는 모든 검사가 실행되어 통과하면 0(이를 위해서는 `--start`가 필요함), 입력이 잘못되면 1, 검사에 불합격하면 2(각 발견 사항에 해당 NC 줄이 표시됨), 판정되지 않은 검사가 있으면 3입니다.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock`과 각 `--fixture`는 프로그램의 첫 번째 공작물 좌표계 오프셋 기준으로 mm 단위의 직육면체 `x0,y0,z0,x1,y1,z1`를 받습니다. `--tools`는 각 공구 번호를 mm 단위의 지름에 대응시키며, `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>`, `holder=<diameter>x<length>`를 선택적으로 덧붙일 수 있습니다(예: `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`). 스핀들 검사는 스핀들이 정지한 상태(시작 이후 `M3`이나 `M4`가 없거나, `M5` 또는 공구 교환 이후)에서 소재를 절삭하는 모든 절삭 이송 이동, 원호 이동, 사이클 이동을 불합격 처리합니다. `--dialect haas`를 사용하면 회전수가 영보다 큰 `G84` 태핑 사이클은 스스로 스핀들을 기동하므로 해당 사이클의 이동에서는 스핀들이 회전하며, 사이클이 끝나면 스핀들은 다시 정지합니다(`S` 워드가 없거나 `S0`인 `G84`, 그리고 `G74`는 여전히 스핀들이 정지한 상태의 절삭으로 간주합니다). `probe`는 터치 프로브를 표시합니다. 터치 프로브는 소재를 제거하지 않으므로 해당 공구는 이 검사에서 제외됩니다. 스핀들이 정지한 상태의 이동이 재료로부터 소재 격자 셀 약 두 개 이내를 지나가지만 소재 격자가 나타낼 수 있는 절삭이 없으면, 판정되지 않음으로 표시됩니다. `--wcs G54=x,y,z`는 공작물 좌표계 오프셋의 기계 좌표 위치를 지정하며, G54부터 G59까지 오프셋마다 하나씩 지정합니다. 어떤 `--wcs`에도 지정되지 않은 오프셋의 기계 좌표 위치가 필요한 검사는 판정되지 않음으로 표시됩니다. 이 위치는 스핀들 노즈가 해당 오프셋의 원점에 있을 때 스핀들 노즈가 놓이는 자리입니다. 검사는 여기에 각 공구의 전체 길이(날, 섕크, 홀더)를 더합니다. `flute=`가 없거나 `holder=`가 없는 공구는 기계 모델에서 판정되지 않음으로 표시되며, Z축 이동 한계에 대해서도 공구 팁이 상한 이동 한계를 넘어서 있지 않으면 판정되지 않음으로 표시됩니다. URDF 모델이 없는 기계 파일에서는 G28, G30 또는 G53이 Z를 지정하는 각 줄이 판정되지 않음으로 표시됩니다. 파일에 Z 슬라이드의 이동 한계 정보가 없기 때문입니다. `--cell <mm>`는 소재 격자의 셀 크기를 설정합니다. 지정하지 않으면 셀 크기는 가장 작은 공구를 기준으로 정해집니다. `--passive-m 10,11`(또는 `M10,M11`)은 클램프나 도어처럼 어떤 축도 움직이지 않는 기계 M 코드를 지정합니다. 각 코드는 유지되며 아무것도 움직이지 않습니다. 판독기가 이미 알고 있는 코드(M0~M9, M30, M88, M89)와 M98 또는 M99는 지정이 거부됩니다.

**직선 플런지.** `entry` 검사는 소재 속으로 곧게 내려가는 모든 이송 속도 이동을 읽습니다. 공구의 중심에 절삭날이 없거나 구멍이 날 길이보다 깊으면 해당 NC 줄을 지목하여 불합격 처리합니다. `--tools`에서 공구마다 `center-cut` 또는 `no-center-cut` 중 하나를 지정하고, 어느 경우든 `flute=`도 함께 지정하십시오(예: `T1=10:flute=20:no-center-cut`). `ball` 공구에는 워드가 필요하지 않습니다. 이 정보를 지정하지 않은 공구의 플런지는 판정되지 않음으로 표시됩니다. 얇은 바닥면, 테두리 또는 벽에서의 플런지도 소재 격자가 그 부분을 빈 공간과 구별할 수 없고 공구가 해당 플런지를 수행할 수 없는 경우에는 마찬가지로 표시됩니다. `--cell`을 더 작게 하면 더 정밀하게 판독합니다. 인덱싱된 A에서의 플런지, 또는 그러한 A에서 절삭한 이후의 플런지도 판정되지 않습니다.

수직으로 곧게 내려가지 않는 하향 이송 속도 이동은 한 가지 경우에만 읽습니다. 즉, 수평에서 30도보다 가파르고, 그 공구에 `no-center-cut`이 지정되어 있거나 두 워드가 모두 지정되지 않은 경우입니다. 이러한 공구에게 이 이동은 램프가 아니며, 수직으로 곧게 내려가는 직선 플런지도 아닙니다. 이 이동이 재료 속으로 들어가거나 소재 격자로 판별하기에는 재료에 너무 가까이 지나가면, 해당 NC 줄을 지목하여 판정되지 않음으로 표시합니다. 몇 도의 램프와 G2 또는 G3 헬리컬 이동은 읽지 않으며, 검사의 PASS 줄에 그 사실이 표시됩니다.

검사는 Z 방향 이송 속도 이동이 시작하는 위치, 즉 X, Y, Z를 알아야 합니다. `--start` 없이는 첫 번째 이동 전에 셋 중 어느 것도 알지 못하며, `--wcs`가 지정되지 않은 공작물 좌표계 오프셋에서 G28, G30 또는 G53 이동을 한 후에도 마찬가지입니다. 각 축은 G90 상태에서 해당 축을 지정한 G0 또는 G1 줄 이후에 다시 알 수 있게 되며, 세 축을 모두 알아야 위치를 알 수 있습니다. 그전에 수행하는 Z 방향 이송 속도 이동은 해당 NC 줄을 지목하여 판정되지 않음으로 표시합니다. `--wcs`와 `--start`를 지정하거나, 플런지 전에 급속 이송으로 X, Y, Z를 지정하십시오. 재료 속으로 곧게 이송 속도로 들어가는 터치 프로브(`probe`)도 판정되지 않음으로 표시되며, `center-cut`이나 `flute=` 워드는 필요하지 않습니다.

### 시뮬레이션 작업 데이터와 대조하여 검사하기

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

`--job`을 사용하면 소재, 공구, 고정구, 공작물 좌표계 오프셋을 한 셋업의 시뮬레이션 작업 데이터에서 가져오므로 `--stock`, `--tools`, `--fixture`는 거부됩니다. `--job`은 `.cc` 또는 `.camproj` 프로젝트 자체도 받으며, 프로젝트에 셋업이 여러 개이면 `--setup`을 함께 지정합니다. 이때 `camcraft-sim`과 같은 폴더에 있는 `camcraft-cli`가 작업 데이터를 임시 폴더에 쓰며, 이 폴더는 이후 삭제됩니다.

검사는 작업 데이터와 다른 공작물 좌표계 오프셋을 사용하거나 `G10`, `G52` 또는 `G92`를 사용하는 프로그램을 거부합니다. 작업 데이터에 정확히 지정되지 않은 것은 판정하지 않으며, 그 사실을 알려 줍니다. 여기에는 메시로 주어진 소재, 홀더 정보가 완전하지 않은 공구, 고정구가 없거나 고정구 목록이 완전하지 않은 작업 데이터(고정구 모델이 없는 기계 테이블이 있으면 이러한 목록에 해당합니다)가 포함됩니다. 메시가 닫혀 있지 않은 고정구는 경계 상자로 판정합니다.

드릴은 고정 사이클의 각 펙 드릴 단계 전체에서 선단 원추 형상으로 절삭합니다. 곧게 위로 올라가는 급속 이송은 드릴을 이 원추 형상으로 읽으므로, 구멍에서 빠져나오는 이동은 문제가 없습니다. 그 밖의 모든 급속 이송은 드릴의 전체 지름이 끝까지 이어지는 것으로 읽으므로, 선단에는 닿지 않을 재료를 보고할 수 있습니다. 예를 들면 드릴 가공한 구멍 안으로 다시 내려가는 급속 이송이 그렇습니다. 정지한 스핀들이 드릴 가공한 구멍에 닿기만 하는 경우는 판정하지 않습니다. `tools.json`에 종류가 지정되지 않은 공구는 엔드밀, 볼 엔드밀 또는 불 엔드밀로 판정하며, 참고 메시지에 해당 공구를 표시합니다.

`entry` 검사는 작업 데이터에도 실행됩니다. 작업 데이터의 드릴은 중심에서 절삭합니다. 작업 데이터는 다른 종류의 공구에 대해서는 이를 명시하지 않으므로, 그러한 공구가 재료 속으로 직선 플런지하면 판정되지 않음으로 표시됩니다.

합격했다고 해서 프로그램이 작업 데이터에 계획된 툴패스와 일치한다거나 부품을 손상시키지 않는다는 뜻은 **아닙니다**. 둘 다 비교하지 않기 때문입니다.

CLFile을 처리하는 이전의 헤드리스 소재 시뮬레이션은 이제 `camcraft-sim cl`입니다. 각각의 옵션은 `camcraft-sim cl --help`와 `camcraft-sim check --help`로 출력합니다.

**방언(dialect).** `--dialect`는 `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` 또는 `carvera` 중 하나이며, 또는 `--post`로 포스트 프로세서에서 가져옵니다. 다음 판독 규칙이 추가되었습니다.

- `G84`의 `P`는 FANUC 방언(사이클 P 단위인 밀리초), Tormach 방언, LinuxCNC 방언(초 단위)에서 탭 가공한 구멍 바닥에서의 정지 시간입니다. 정지 시간은 다른 사이클의 정지 시간처럼 일련의 구멍에 걸쳐 계속 유지되며, 탭 이동은 바뀌지 않습니다. 그 밖의 모든 방언은 여전히 `G84`의 `P`를 해당 행을 지목하여 거부합니다. 이전에는 `linuxcnc` 이름이 일반 `rs274` 리더에 연결되었습니다. 따라서 LinuxCNC 방언은 `linuxcnc.cps`가 출력하는 탭 사이클을 읽고, Tormach 방언은 `tormach.cps`의 탭 출력을 다시 읽어 들입니다.
- `G97`은 LinuxCNC, Tormach, FANUC 방언에서 읽으며, 이때 `S`는 rpm 그대로입니다. 그 밖의 방언에서는 이름을 명시하여 거부합니다. `G92.1`은 RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG, Carvera 방언에서 읽고, FANUC 및 Haas 방언에서는 거부합니다. 리더는 `G92.1`을 다른 그룹 0 워드와 대조하여 검사하며, 스핀들 모드 워드가 두 개 있는 블록도 검사합니다. `G96`, `G92`, `G92.2`, `G92.3`은 이름을 명시하여 거부합니다. Carvera에서는 리셋 블록의 축 워드가 이동을 일으키지 않으며, 모션 코드를 명시한 리셋 블록은 거부됩니다. 따라서 LinuxCNC 포스트 프로세서가 출력하는 프리앰블은 전체가 그대로 다시 읽힙니다.

**인덱싱 A축.** `--indexed-a +X`(반대 회전 방향은 `-X`)는 CamCraft의 4축 작업처럼, 기계에 공작물 좌표계 오프셋의 Y0 Z0을 지나는 X축 방향의 A축이 있음을 지정합니다. 블록에 A 워드만 있으면(G0, G1 또는 모션 코드 없음) 부품이 회전하고 공구점은 이동하지 않습니다. G91에서는 인덱스 값이 더해집니다. 새 인덱스는 새 구간을 시작합니다. `--stock`은 A0에서의 소재를 지정합니다. 0이 아닌 A 인덱스에서의 절삭 이동은 부품 좌표계에서 소재와 공구 홀더 규칙을 기준으로 판정하고(검사 결과에는 예를 들어 "part frame, A90"(부품 좌표계)라고 표시됩니다), 프로그램에 적힌 워드 값이 기계의 X, Y, Z 이동 범위 안에 있는지도 판정합니다. 고정구와 기계 모델은 이 이동에 대해 판정하지 않으며, 공작물 좌표계 오프셋이 Y 또는 Z에서 소재의 오프셋과 다른 인덱스 구간은 소재 검사에서 판정하지 않았다고 명시됩니다. A 워드와 함께 X, Y 또는 Z, 원호 워드, 공구 교환, 평면·단위·공구 지름 보정 워드가 있는 블록, 0이 아닌 인덱스에서의 원호나 고정 사이클, 그리고 B 또는 C 워드가 하나라도 있는 블록은 해당 행을 지목하여 거부합니다.

**URDF 기계 모델.** `--machine <file.mch>`은 기계 파일을 읽습니다. 이 파일에 `kinematics.default.urdf`가 지정되어 있으면 URDF 파일로 기계 모델을 만듭니다. URDF 파일은 `.mch` 파일이 있는 폴더에서 읽고, 메시는 URDF 파일이 있는 폴더에서 읽습니다. 로더는 박스, 원기둥, 구, STL 또는 OBJ 메시 링크를 받아들이고, 미터는 mm로, 라디안은 도로 변환하며, 축 문자에 따라 모델의 자세를 잡습니다. URDF 파일이나 메시가 없거나 읽을 수 없거나 잘못된 경우에는 종료 코드 1로 거부하며, 생성된 모델로 대체하는 일은 절대 없습니다. `urdf`가 없는 `.mch`는 생성된 모델을 그대로 사용합니다. 기계 부품의 충돌 검사는 URDF 바디를 대상으로 실행되고 각 이동을 스윕으로 판정하며, 검사 결과에는 첫 번째 접촉점이 표시됩니다. 기계 파일의 `travel`은 계속 프로그램 한계로 적용됩니다. URDF 관절 정지 한계를 넘는 이동은 기계적 한계 위반으로서 해당 행을 지목하여 실패하며, 어떤 값도 한계에 맞춰 잘라내지 않습니다. URDF 한계가 기계 파일과 일치하지 않으면 참고 메시지가 표시됩니다.

## 에이전트 서버

`camcraft-cli mcp`는 AI 에이전트를 위해 stdio에서 Model Context Protocol 서버를 시작합니다. `--connect <host:port>`는 `--mcp-port`로 시작한 실행 중인 창에 연결합니다. 위의 예시에서는 다루지 않습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

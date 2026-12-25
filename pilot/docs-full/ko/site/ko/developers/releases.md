+++
title = "릴리스"
description = "버전, 이슈, 풀 리퀘스트, 릴리스 컷."
weight = 4
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 버전

버전은 컷 범위의 커밋에서 도출하는 시맨틱 버저닝을 따릅니다(Conventional Commits: `feat:`, `fix:`, `docs:` 등). 범위는 이전 태그부터 분할 지점까지이며, 여기에 컷에 복사해 넣은 수정 사항이 더해집니다:

| 컷 범위의 커밋 | 릴리스 |
|---|---|
| 호환성을 깨는 변경(`feat!:`, `fix!:` 또는 `BREAKING CHANGE:` 푸터) | 메이저(메이저가 0인 동안에는 마이너) |
| `feat`이 하나라도 있음 | 마이너 |
| `fix`, `perf` 또는 `refactor`만 있음 | 자체 릴리스 없음, 다음 마이너에 포함되어 배포 |
| `docs`, `test`, `ci`, `build` 또는 `chore`만 있음 | 릴리스 없음 |

릴리스 컷은 마이너와 메이저 릴리스에만 하며, `vX.Y.0` 태그로 만듭니다.

## 이슈에서 main까지

작업은 GitHub 이슈로 추적하며, `P1`부터 `P9`까지의 우선순위에 따라 낮은 번호부터 선택하고(`P1` 안전하지 않거나 잘못된 출력, 비정상 종료 또는 데이터 손실; `P2` 깨진 `main` 또는 우회 방법이 없는 회귀; `P3` 우회 방법이 있는 잘못된 동작; `P4`부터 `P9`까지 계획된 작업, 개선, 마무리 다듬기, 나중에 검토할 아이디어), 작업량으로 가중치를 매깁니다(`effort:low`부터 `effort:max`까지).

1. 코드를 작성하기 전에 댓글을 달아 이슈를 **맡습니다**.
2. 최신 `main`에서 **브랜치를 만듭니다**(`issue/<N>-<short-name>`).
3. 변경 사항을 고정하는 테스트와 함께 **수정하고**, 내린 결정은 모두 `docs/decisions/<N>-<slug>.md`에 기록합니다.
4. `cargo xtask gate quick`로 **게이트를 통과시킵니다**.
5. **초안 풀 리퀘스트를 엽니다**. 무엇이 바뀌었는지, 어떻게 테스트했는지, 무엇을 실행해 보지 않았는지, `Changelog:` 줄을 적고, `Fixes #N`(부분 작업이면 `Refs #N`)로 끝맺습니다.
6. PR은 게이트를 통과하면 준비 완료로 표시하고, 이후 작성자가 아닌 검토자가 **검토합니다**. `main`은 보호되어 있어 모든 변경은 풀 리퀘스트를 거쳐 반영되며, 병합 커밋만 사용합니다.

`fix`, `perf`, `refactor` 또는 `feat` PR은 검토에서 문제가 없으면 병합하며, 호환성을 깨는 PR도 마찬가지입니다. 일부 변경은 메인테이너의 승인도 기다립니다. 예를 들어 에이전트 규칙을 완화하는 변경이 그렇고, 외부에서 온 일부 풀 리퀘스트도 그렇습니다.

## 릴리스 컷

컷은 분할, 게이트, 태그, 역병합 순으로 진행합니다. 컷이 진행되는 동안에도 `main`에는 계속 병합됩니다.

1. **컷 목록.** 메인테이너가 열려 있는 이슈와 풀 리퀘스트 중 어떤 것을 컷에 포함할지 결정합니다. 목록에 있고 컷이 기다리는 각 풀 리퀘스트는 호환성을 깨는 것까지 포함하여 먼저 `main`에 병합합니다.
2. **분할 지점.** `release/vX.Y.0` 브랜치는 `main`의 커밋 하나에서 시작합니다. 이 브랜치에는 릴리스 커밋과 컷용 수정 사항의 복사본이 들어갑니다. 릴리스 커밋: `cargo xtask decisions --version X.Y.0`가 결정 파일을 `RECOMMENDED.md`에 모으고, 릴리스 노트, `CHANGELOG.md` 행, 기여자 매니페스트, 스냅샷 기준 파일을 작성한 다음, `cargo xtask release --version X.Y.0 --no-tag --skip-gate`로 버전 올림을 커밋합니다. 컷에 필요한 수정 사항은 먼저 `main`에 병합한 후 `git cherry-pick -x`로 복사합니다.
3. **릴리스 게이트.** `cut.yml` 워크플로의 `gate` 단계가 자체 호스팅 러너에서 릴리스 브랜치에 대해 릴리스 게이트 등급을 실행합니다.
4. **릴리스 PR** `chore(release): X.Y.0`: 릴리스 브랜치에서 `main`으로 보내는 PR입니다. 태그를 붙이기 전에 리뷰하고, 태그가 생길 때까지 보류합니다.
5. **태그.** `cut.yml`의 `tag` 단계는 게이트를 통과한 릴리스 브랜치의 끝 커밋에 `vX.Y.0` 태그를, 분할 지점에 `split/vX.Y.0` 태그를 붙이고 `release.yml`를 시작합니다. 이 워크플로는 릴리스 패키지를 빌드하고, GitHub 릴리스를 에셋과 함께 게시하며, 태그가 붙은 같은 트리에서 이 사이트를 빌드하여 게시합니다.
6. **다시 병합.** 태그를 붙인 후 릴리스 풀 리퀘스트를 병합 커밋으로 `main`에 병합합니다.

릴리스할 때마다 사이트를 덮어쓰므로 사이트는 항상 최신 릴리스를 설명합니다. 이전 버전은 [릴리스 페이지](https://github.com/NeoTech/Camcraft/releases)에 남아 있습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).

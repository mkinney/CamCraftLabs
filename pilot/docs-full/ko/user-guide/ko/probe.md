> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# 프로브 작업: 각 포스트 프로세서가 결과를 저장하는 위치

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

프로브 작업은 터치 프로브를 부품에 접촉시켜 측정합니다. **Bore** 및 **Boss** 모드에서는 X와 Y에서 피처의 중심을 측정하고, X와 Y의 직경 오차도 측정합니다. 직경 오차는 측정 폭에서 공칭 직경을 뺀 값이며, 프로그램의 단위(mm 또는 inch)를 사용합니다. 양의 오차는 피처가 공칭보다 크다는 뜻이고, 음의 오차는 더 작다는 뜻입니다.

프로그램은 각 값을 컨트롤의 파라미터에 저장합니다. 표에는 각 포스트 프로세서의 파라미터가 나와 있습니다. 구멍 또는 보스에서는 처음 두 파라미터가 중심 편차(X, 그다음 Y)이고, 다음 두 파라미터가 직경 오차입니다.

| 포스트 프로세서 실행 | 중심 편차 X, Y | 직경 오차 X, Y | 값을 확인하는 위치 |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | 값마다 `DEBUG` 줄 하나, 정지 없음 |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | 값마다 `DEBUG` 줄 하나, 정지 없음 |
| Fanuc | `#190`, `#191` | `#192`, `#193` | 측정 전용: `#3006` 정지에서 파라미터 이름을 알려 줌 |
| Haas | `#190`, `#191` | `#192`, `#193` | 측정 전용: `#3006` 정지에서 파라미터 이름을 알려 줌 |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | 측정 전용: `#3006` 정지에서 파라미터 이름을 알려 줌 |
| Mach4 | `#190`, `#191` | `#192`, `#193` | 측정 전용: `#3006` 정지에서 파라미터 이름을 알려 줌 |
| Mazak | `#190`, `#191` | `#192`, `#193` | 측정 전용: `M00` 앞의 정지 주석에서 파라미터 이름을 알려 줌 |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | 측정 전용: `M0` 앞의 `MSG`에서 파라미터 이름을 알려 줌 |

- Haas 포스트 프로세서에서 첫 번째 파라미터는 포스트 프로세서 옵션 `probeResultVar`입니다(설정하지 않으면 190). 지름 오차는 편차 다음에 이어집니다. `probeResultVar`가 500이면 지름 오차는 `#502`와 `#503`입니다. 값이 공통 변수(`#100`-`#199`, `#500`-`#999`) 범위 밖이나 트립 변수에 저장되게 되는 경우에는 포스트 프로세서를 실행할 때 거부됩니다.
- Fanuc 방식 컨트롤(Fanuc, Haas, Doosan DNM, Mach4, Mazak)과 Siemens 840D는 정지할 때만 메시지를 표시합니다. 작업에서 공작물 좌표계 오프셋을 설정하는 경우에는 프로그램이 값을 보여 주기 위해 정지하지 않으므로, 컨트롤의 변수 화면에서 파라미터를 확인하십시오.
- 지름 오차는 보고만 됩니다. 공차 검사를 하지 않으며, 공작물 좌표계 오프셋이나 공구 오프셋을 변경하지 않습니다.
- 한 축으로만 측정하는 슬롯이나 직사각형은 편차 하나와 지름 오차 하나를 갖습니다. Y 슬롯에서는 `#190`과 `#191`입니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

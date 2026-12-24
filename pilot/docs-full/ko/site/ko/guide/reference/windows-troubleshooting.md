+++
title = "Windows 문제 해결"
description = "다른 그래픽 백엔드를 사용해 보고, PC가 멈추는 현상을 점검하고, 유용한 문제 보고 자료를 수집합니다."
weight = 6
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 앱이 시작되지 않거나 바로 종료되는 경우

다른 그래픽 백엔드, 즉 CamCraft가 창을 그리는 데 사용하는 방식을 바꿔 보십시오. CamCraft를 닫고 Windows 바로 가기를 마우스 오른쪽 버튼으로 클릭한 다음 **Properties**를 선택하고 **Target**을 편집하십시오. 실행 파일 경로는 따옴표로 묶은 상태로 두고, 닫는 따옴표 뒤에 옵션을 추가하십시오. 예를 들면 다음과 같으며, 경로는 실제 설치 경로로 바꾸십시오.

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

**Apply**를 클릭하고 해당 바로 가기를 실행하십시오. 백엔드는 한 번에 하나씩 시험하십시오.

- `--gpu-backend vulkan`는 Vulkan을 사용합니다. 내장 AMD 어댑터에서는 CamCraft가 이미 Direct3D 12보다 Vulkan을 먼저 시도합니다. 자동 선택에서 화면이 검게 변하면 이 옵션부터 사용해 보십시오.
- `--gpu-backend dx12`는 Windows의 기본 그래픽 인터페이스인 Direct3D 12를 사용합니다. 외장 그래픽 카드와 하이브리드 노트북에서는 여전히 이 백엔드를 먼저 시도합니다.
- `--gpu-backend gl`는 또 다른 그래픽 인터페이스인 OpenGL을 사용하며, 드라이버가 다른 백엔드에서 문제를 일으킬 때 도움이 될 수 있습니다.

이 옵션들은 드라이버를 복구하지 않으며, 특정 백엔드가 사용자의 PC에서 작동한다고 보장하지도 않습니다. 어느 백엔드가 정상적으로 시작되는지 기록하십시오. 자동 선택으로 되돌리려면 옵션을 제거하십시오. 이름이 표시되는 오류 메시지는 [문제 해결](@/guide/reference/troubleshooting.md)을 참조하십시오.

## PC 전체가 멈추거나 화면에 “눈” 같은 노이즈가 나타나는 경우

바탕 화면이 멈추거나 화면이 깨지면, CamCraft가 3D 뷰를 그리는 동안 그래픽 드라이버 또는 하드웨어의 멈춤이 발생했을 수 있습니다. 이는 CamCraft 창만 닫히는 현상과는 다릅니다. 증상만으로는 결함이 있는 구성 요소를 특정할 수 없습니다. 한 보고 사례는 Radeon 내장 그래픽이 있는 데스크톱용 Ryzen 5에 관한 것이었지만, 이것만으로 비슷한 모든 PC에 같은 문제가 있다고 할 수는 없습니다.

시험하기 전에 작업 내용을 저장하십시오. 한 번에 하나씩만 변경하면서 다음 점검을 순서대로 수행하십시오.

1. [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) 또는 [NVIDIA](https://www.nvidia.com/en-us/drivers/)에서 그래픽 하드웨어와 Windows 버전에 맞는 적합한 최신 그래픽 드라이버를 설치하십시오. 다시 시작한 후 다시 시도하십시오.
2. 내장 그래픽은 PC의 주 RAM을 공유합니다. BIOS에서 **XMP** 또는 **EXPO** 메모리 프로파일이 활성화되어 있으면 이를 끄고 표준 RAM 설정으로 시험해 보십시오. 복원할 수 있도록 원래 설정을 기록해 두십시오. 메인보드에 **UMA Frame Buffer Size** 항목이 있으면 일반적인 **Auto** 설정에서 시작하십시오. 2–4 GB 수동 할당은 보드 제조사가 지원하고 RAM이 충분한 경우에만 시도하십시오. 선택 가능한 옵션과 적절한 크기는 설치된 RAM에 따라 다릅니다. 이는 진단을 위한 시험이며, 입증된 멈춤 해결 방법이 아닙니다. 이 설정은 RAM을 그래픽용으로 예약하므로 Windows가 사용할 수 있는 양이 줄어듭니다. [AMD의 UMA 안내](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html)를 참조하십시오.
3. PC 또는 메인보드 제조사의 지원 페이지에서 BIOS 업데이트가 있는지 확인하십시오. 사용 중인 정확한 모델에 대한 제조사의 지침을 따르고, 업데이트하는 동안 전원이 계속 연결되어 있도록 하십시오.
4. CPU와 그래픽 온도를 하드웨어 제조사의 한계값과 비교하여 확인하십시오. 온도가 한계값을 넘어 상승하면 시험을 중지하십시오. 냉각 상태를 점검하고, PC가 계속 불안정하면 하드웨어 지원을 받으십시오.

## PC 자체 시험

먼저 작업을 저장하고 다른 응용 프로그램을 닫으십시오. 스트레스 테스트를 하면 불안정한 PC가 멈추거나 다시 시작될 수 있습니다. 다음 도구들은 개인용 무료 버전을 제공합니다. 진단 방법의 예로 소개한 것이며, CamCraft가 보증하는 것은 아닙니다.

| 도구 | 점검 항목 |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | USB 드라이브로 부팅한 후 RAM을 시험합니다. USB 설정 지침을 따르십시오. 테스트 이미지를 기록하면 선택한 USB 드라이브의 내용이 지워집니다. |
| [OCCT](https://www.ocbase.com/occt) | 온도를 모니터링하면서 CPU, RAM 및 그래픽의 안정성을 시험합니다. 한 번에 하나의 시험만 실행하십시오. |
| [HWiNFO64](https://www.hwinfo.com/) | CPU와 그래픽 온도를 포함한 하드웨어 센서 값을 표시합니다. 이 프로그램 자체는 스트레스 테스트를 하지 않습니다. |

시험을 통과했다고 해서 모든 구성 요소나 드라이버가 정상임이 입증되는 것은 아닙니다. 멈추는 PC에 같은 시험을 억지로 반복하지 말고, 오류와 온도를 기록하십시오.

## 보내 주실 정보

CamCraft **버전**, Windows 버전, 시도한 백엔드, 그리고 실패한 정확한 단계를 알려 주십시오. CamCraft만 닫혔는지, PC 전체가 응답하지 않게 되었는지 알려 주십시오. 오류 메시지 내용과, 공유할 수 있다면 문제를 재현하는 작은 프로젝트도 함께 보내 주십시오.

**Windows+R**을 누르고 `dxdiag`을 입력한 다음 **Enter**를 누르고 **Save All Information**을 선택하십시오. 이 보고서에는 그래픽 하드웨어와 드라이버에 대한 설명이 들어 있습니다. **PC name**도 포함됩니다. 공유하기 전에 보고서를 읽고, 공개하고 싶지 않은 개인 정보는 삭제하십시오.

CamCraft는 로그 파일 `%APPDATA%\camcraft\camcraft.log`을 저장하며, 앱을 실행한 터미널에도 동일한 진단 정보를 출력합니다. 시작할 때마다 파일에 내용이 추가됩니다. 파일을 찾으려면 **Windows+R**을 누르고 `%APPDATA%\camcraft`를 입력한 다음 **Enter**를 누르십시오.

다른 그래픽 백엔드를 시험하려면 **Command Prompt**(`cmd.exe`)를 열고, 실행 파일의 경로를 사용하여 다음을 실행하십시오.

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

문제를 재현한 다음 CamCraft를 닫으십시오. 로그를 공유하기 전에 개인 정보가 있는지 확인하십시오. PC 전체가 멈추면 마지막 메시지가 기록되지 않을 수 있습니다.

보고서와 확보한 로그를 [GitHub 이슈](https://github.com/NeoTech/Camcraft/issues) 또는 [CamCraft Discord](https://discord.gg/bBWjkAgX5)로 보내 주십시오. 그곳에 올린 보고는 공개될 수 있습니다.

## ARM 기반 Windows와 가상 머신

Windows 릴리스는 x64 빌드입니다. ARM용 Windows 11은 x64 에뮬레이션으로 이 빌드를 실행하므로 오버헤드가 추가됩니다. 가상 머신은 Windows에 노출하는 그래픽 어댑터와 드라이버의 영향도 받습니다.

보고된 사례 중 Parallels ARM 가상 머신 한 대는 소프트웨어 렌더러를 사용하여 CamCraft를 실행했습니다. 이 렌더러는 CPU로 화면을 그리며 더 느렸습니다. 이는 해당 설정에서 보고된 결과일 뿐이며, 다른 가상 머신이나 ARM PC와의 호환성을 보장하지 않습니다. 보고서에 가상 머신 제품, Windows 버전, 그래픽 어댑터를 포함하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

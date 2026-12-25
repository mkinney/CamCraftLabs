+++
title = "자주 묻는 질문"
description = "빠른 답변과 도움을 받을 수 있는 곳."
weight = 7
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## Windows에서 CamCraft가 시작되지 않거나 PC가 멈춥니다. 어떻게 해야 합니까?

먼저 [Windows 문제 해결](@/guide/reference/windows-troubleshooting.md)을 참조하십시오. 그래픽 백엔드 옵션, PC가 멈출 때의 점검 방법, 문제 보고에 포함할 내용을 설명합니다. CamCraft에 거부 메시지가 표시되면 [문제 해결](@/guide/reference/troubleshooting.md)에서 찾아보십시오.

## 포스트 출력한 프로그램이 온라인 G-code 뷰어에서 잘못 보입니다

먼저 프로그램을 CamCraft의 툴패스 뷰와 비교하십시오. 툴패스 뷰가 올바르게 보이면, 포스트 프로세서 버그를 보고하기 전에 뷰어 설정을 확인하십시오.

- **선반 또는 직경 모드**: 밀링 프로그램에는 선반/직경 모드를 끄십시오(예를 들어 NC Viewer의 **Diameter Mode (Lathe)** 옵션은 X 값을 절반으로 줄이고 원호를 왜곡합니다).
- **단위**: 뷰어 단위(`mm` 또는 `inch`)를 포스트 프로세서 출력에 맞추십시오.
- **원호 중심 모드**: `G90.1`(절대) 또는 `G91.1`(증분)를 포스트 프로세서가 출력하는 방식에 맞추십시오.

이 설정들을 확인한 뒤에도 프로그램이 잘못 보이면, 버그 보고에 포스트 프로세서 이름, 프로젝트 파일, 포스트 출력한 G-code를 포함하십시오.

<a id="support-camcraft"></a>

## CamCraft 후원

[GitHub Sponsors](https://github.com/sponsors/NeoTech)를 통해 CamCraft를 후원하거나 [Ko-fi에서 기부](https://ko-fi.com/camcraft)하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

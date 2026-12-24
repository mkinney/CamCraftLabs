+++
title = "CamCraft에서 AI 사용"
description = "AI Chat이나 외부 MCP 에이전트를 설정하고, CAM 작업을 만들고, 편집을 실행 취소하고, 포스트 프로세서 출력을 승인합니다."
weight = 3
aliases = ["guide/ai/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

앱 안에서 모델을 사용하려면 **AI Chat**을 사용하고, 그렇지 않으면 외부 MCP 에이전트를 열려 있는 창에 연결하세요. 두 방법 모두 문서 명령과 안전 검사를 사용합니다. AI의 답변은 제안입니다. 프로그램을 승인하기 전에 도구 카드, 형상, 툴패스를 검사하세요.

## 앱 내 패널 설정

네이티브 데스크톱 앱을 사용하세요. **View > Panels > AI Chat**을 엽니다. **Provider**를 선택하고, **Choose model**에서 모델을 고르거나 **Model**에 모델 이름을 입력한 다음, **Prompt**에 입력합니다. **Send**를 선택하여 턴을 시작합니다. **Cancel**은 이후의 작업을 중지합니다. 그 후 완료된 도구 카드를 검사하세요.

### 클라우드 제공업체

API 키는 CamCraft가 제공업체 계정을 사용할 수 있게 해 주는 비밀 값입니다. 비밀번호처럼 비밀로 유지하세요. 채팅 프롬프트나 프로젝트 파일에 넣지 마세요. 클라우드 사용에는 채팅 구독과 별도로 비용이 들 수 있습니다.

클라우드 **Provider**를 고른 다음 **Set API key...** 항목을 선택합니다. 암호 입력란에 키를 붙여넣고 **Save key**를 선택합니다(저장하지 않고 닫으려면 **Cancel key entry**를 선택합니다). CamCraft는 키를 OS 키체인에 저장합니다. 저장, 취소 또는 제공업체 변경 후에는 입력란이 지워집니다. CamCraft는 저장된 키를 절대 표시하지 않습니다. 키를 교체하려면 **Set API key...** 항목을 다시 사용하세요.

제공업체를 고르면 상태가 표시됩니다. **Ready (key from keychain)** 또는 **Ready (key from environment; overrides the keychain)** 옵션은 CamCraft가 키를 찾았다는 뜻입니다. 키가 작동한다거나 계정에 크레딧이 있다는 것을 보장하지는 않습니다. **No key - Set API key...** 항목은 키를 추가해야 한다는 뜻입니다. **Test**는 CamCraft가 키를 찾을 때까지 비활성 상태입니다. **Test**를 선택하면 선택한 모델에 작은 요청을 보내 접근을 확인합니다. CamCraft는 **Model** 텍스트 앞뒤의 공백을 제거합니다. **Model**이 비어 있으면 제공업체의 기본 모델을 사용하며, 해당 ID를 입력란 힌트로 표시합니다. 결과에는 테스트한 모델의 이름이 표시됩니다. 테스트 후에 **Model**을 편집하면 상태에 `Model changed. Click Test to test this model.`라고 표시됩니다. 제공업체의 키, 결제, 지출 한도 링크는 패널의 **API key help**를 열어 확인하세요. 테스트에 실패하면 원인(예: 거부된 키, 알 수 없는 모델, 결제, 요청 속도 제한 또는 네트워크), 모델과 호스트, 시도해 볼 조치, 제공업체의 오류 텍스트가 표시됩니다. 키는 절대 표시되지 않습니다. 앱 로그에도 같은 텍스트가 기록되므로 버그 보고에 첨부할 수 있습니다. 제공업체는 이 요청에 요금을 청구할 수 있습니다. 클라우드 테스트 전에 **Settings > AI**에서 **Offline only**의 선택을 해제하세요. **Remove**는 키체인 항목만 삭제합니다. 제공업체의 키를 폐기하거나 환경 변수를 제거하지는 않습니다.

#### Anthropic 키 발급

1. [Anthropic 콘솔](https://platform.claude.com/settings/keys)에 로그인한 다음 **Settings > API keys**를 엽니다.
2. **Create key**를 선택합니다. 이름을 지정합니다. 예: **CamCraft on my Mac**. 그러면 나중에 이 키만 폐기하는 데 도움이 됩니다. 콘솔에서 **Where does your code run?** 질문을 받으면 **Somewhere else - Use an API key**를 고르세요. 다른 선택지로는 키를 받을 수 없습니다.
3. 키를 바로 복사합니다. 키는 `sk-ant-`로 시작하며, 콘솔은 키를 한 번만 표시합니다.
4. CamCraft의 **Set API key...** 항목에 붙여넣고 저장합니다.
5. 키를 비밀로 유지하세요. 폐기하려면 같은 API 키 페이지에서 삭제하세요.
6. 사용하기 전에 [결제](https://platform.claude.com/settings/billing)와 [지출 한도](https://platform.claude.com/settings/spend-limits)를 확인하세요. 클라우드 요청은 크레딧을 사용합니다.

Anthropic의 [API 키 안내](https://platform.claude.com/docs/en/get-api-key)를 참조하세요.

#### OpenAI 키 발급

1. [OpenAI API 키 페이지](https://platform.openai.com/api-keys)에 로그인합니다.
2. 비밀 키를 만듭니다. 이름을 지정합니다. 예: **CamCraft on my Mac**.
3. 바로 복사합니다. 페이지에 비밀 키가 표시될 때 저장해 두세요.
4. CamCraft의 **Set API key...** 항목에 붙여넣고 저장합니다.
5. 키를 비밀로 유지하세요. 폐기하려면 같은 API 키 페이지에서 삭제하세요.
6. 사용하기 전에 [API 결제](https://platform.openai.com/settings/organization/billing/overview)와 [한도](https://platform.openai.com/settings/organization/limits)를 확인하세요. ChatGPT 구독은 API 크레딧을 제공하지 않습니다.

#### Gemini 키 발급

Gemini 앱 구독에는 API 키가 포함되지 않습니다. Google 계정으로 Google AI Studio에서 키를 만드세요.

1. [Google AI Studio](https://aistudio.google.com/api-keys)에 로그인합니다.
2. Google Cloud 프로젝트용 API 키를 만듭니다. 이 컴퓨터를 식별할 수 있는 이름을 지정하세요.
3. 키를 복사하고 비밀로 유지하세요.
4. CamCraft의 **Set API key...** 항목에 붙여넣고 저장합니다.
5. 키를 폐기하려면 같은 API 키 페이지에서 삭제하세요.
6. [Gemini API 결제](https://ai.google.dev/gemini-api/docs/billing)를 읽으세요. 사용하기 전에 프로젝트의 결제와 할당량을 확인하세요.

#### 환경 변수 키와 모델 선택

| 제공업체 선택 항목 | 자격 증명 | 기본 모델 | 설정 |
|---|---|---|---|
| Anthropic (클라우드) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | 기본값을 사용하려면 이 프리셋을 선택하고, 그렇지 않으면 **Model**에서 다른 Claude 모델 ID를 고르거나 입력하세요. |
| OpenAI (ChatGPT 모델) | OPENAI_API_KEY | `gpt-6.2-sol` | Responses API를 사용합니다. Chat Completions만 지원하는 모델은 사용할 수 없습니다. |
| Gemini (클라우드) | GEMINI_API_KEY | `gemini-4-hydrogen` | 기본값을 사용하려면 이 프리셋을 선택하고, 그렇지 않으면 다른 Google Gemini 모델 ID를 고르거나 입력하세요. |

클라우드 제공업체를 사용하려면 **Settings > AI**에서 **Offline only**의 선택을 해제하세요. 읽기 전용 요청을 보내세요: “현재 작업을 읽고 어느 셋업이 활성 상태인지 알려 줘. 아무것도 변경하지 마.” 답변에 나온 셋업이 브라우저와 일치하는지 확인하세요.

앱은 먼저 비어 있지 않은 환경 변수를 읽고, 그다음 OS 키체인을 읽습니다. 환경 변수의 키는 저장된 키보다 우선하며, 새로 저장한 교체 키보다도 우선합니다. 저장된 키를 사용하려면 앱의 실행 환경에서 해당 변수를 제거하세요. 실행 환경을 변경한 후에는 앱을 다시 시작하세요. Dock에서 시작한 앱은 일반적으로 셸의 변수를 전달받지 않습니다.

키체인 서비스는 **camcraft-ai**입니다. 계정은 **anthropic**, **openai**, **gemini**입니다. 네이티브 저장소로는 macOS Keychain, Windows Credential Manager, 또는 Linux의 freedesktop Secret Service를 사용합니다. CamCraft는 키체인 접근에 실패하면 그 실패의 이름을 명시하여 알립니다. 키는 CAM 프로젝트나 환경설정 파일에 저장되지 않습니다.

#### OS 키체인 권한 요청 창

키를 저장한 후 처음 **Send**를 선택하면, macOS에서 CamCraft가 **camcraft-ai**에 저장된 기밀 정보를 사용하려 한다고 알릴 수 있습니다. **login** 키체인 암호를 요청할 수 있습니다. 이 암호는 보통 Mac 로그인 암호입니다. 암호는 macOS 요청 창에 입력하고, CamCraft의 키 입력란에는 절대 입력하지 마세요. 이후의 읽기를 허용하려면 **Always Allow**를 고르세요. **Allow**는 한 번의 읽기만 허용하므로, 다음 **Send** 때 macOS가 다시 물을 수 있습니다. 준비 상태 확인이나 **Test**에서도 이 요청 창이 나타날 수 있습니다.

CamCraft는 코드 서명이 되어 있지 않습니다. 업데이트 후에는 애플리케이션이 변경되었으므로 macOS가 다시 물을 수 있습니다. 이는 정상적인 동작입니다.

Windows는 키를 **Credential Manager**에 저장합니다. Windows는 권한이나 계정 인증을 요청할 수도 있고, 요청 창 없이 접근을 허용할 수도 있습니다. Linux는 데스크톱 키링과 같은 **Secret Service**를 사용합니다. 데스크톱 환경에서 키링 잠금을 해제하거나 접근을 승인하라고 요청할 수 있습니다. 사용할 수 있는 Secret Service가 없으면 CamCraft는 저장소를 사용할 수 없다고 알립니다.

### Ollama와 오프라인 전용 모드

[다운로드 페이지](https://ollama.com/download)에서 Ollama를 설치한 다음 시작합니다. [빠른 시작](https://docs.ollama.com/quickstart)에 따라 모델을 설치합니다. 예를 들어 터미널에서 `ollama pull ornith-1.5:35b`를 실행합니다. 컴퓨터 메모리에 맞는 모델을 선택하세요.

Ollama는 http://localhost:11434 주소에서 실행됩니다. 패널은 http://localhost:11434/v1 주소에 있는 Ollama의 OpenAI 호환 엔드포인트를 사용합니다. CamCraft는 Ollama를 시작하지 않습니다. 먼저 Ollama 앱을 시작하거나 `ollama serve` 명령을 실행하십시오. Ollama 앱이 메뉴 막대에 있으면 서버는 이미 실행 중입니다. 앱이 실행 중이 아니면 `ollama serve` 명령으로 서버를 시작하십시오. `curl http://localhost:11434/api/version` 또는 `ollama list` 명령으로 확인하십시오. Linux에서는 `systemctl status ollama` 명령으로 설치된 서비스를 확인합니다. 프롬프트를 보내기 전에 상태 표시에서 사용할 수 없는 서버나 설치되지 않은 모델이 무엇인지 알려 줍니다. 서버를 사용할 수 없는 동안 CamCraft는 5초마다 서버를 다시 확인합니다. **Test** 버튼을 누르면 **Testing...** 표시가 나온 다음 통과 또는 실패 결과가 표시됩니다. 서버를 사용할 수 없으면 Ollama를 시작하십시오. **Model**에 지정한 모델이 없으면 정확히 그 모델을 설치한 다음 **Test** 버튼을 다시 선택하십시오.

1. **Offline local (Ollama)** 항목을 선택하십시오(또는 **Local Prompt-JSON** 또는 **Local Q&A (Read-Only)** ).
2. **Model** 칸을 비워 두거나(`Automatic: installed tool-capable model`), **Choose model**에서 설치된 모델을 고르거나, **Model**에 모델의 정확한 이름을 입력하십시오. **Get Ollama models** 버튼을 선택하여 Ollama 라이브러리를 둘러보거나, **Ollama setup** 항목을 열어 다운로드 및 설치 링크를 확인하십시오.
3. **Settings > AI**에서 **Offline only** 항목을 선택(체크)하십시오. AI Chat에 이 설정으로 가는 링크가 있습니다.
4. 위의 읽기 전용 요청을 보내십시오.

로컬 프리셋에서 **Model** 칸이 비어 있으면 **Send** 동작이 `GET /api/tags` 요청을 호출하고, 설치된 각 모델을 서버 순서대로 `POST /api/show` 요청으로 확인합니다. CamCraft는 선택한 프리셋의 확인 모드를 유지하면서, 도구를 지원하는 첫 번째 설치 모델을 선택합니다. **Model**에 직접 지정한 이름은 입력한 그대로 유지되며 자동으로 바뀌는 일이 없습니다. 한 모델의 기능 확인이 실패하면 CamCraft는 나머지 설치 모델을 확인합니다. 모델 탐색은 요청당 5 s, 전체 20 s에서 중단됩니다. 설치된 모든 모델을 확인했는데도 도구를 지원하는 모델을 찾지 못하면 CamCraft는 그 이유를 알리고 `ollama pull ornith-1.5:35b` 명령을 제안합니다. 전체 제한 시간이 만료되면 **Model**에 모델 이름을 입력하라고 요청합니다. 모델 목록 요청이 실패하면 Ollama를 시작한 다음 다시 보내라고 요청합니다. 자동 선택 후 채팅 요청이 실패하면 오류 메시지에 선택되었던 `automatic model`의 이름이 표시됩니다.

`ollama serve` 명령을 실행하기 전에 다음 환경 변수를 설정하십시오.

| 변수 | 효과 |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | 포트를 변경합니다. 클라이언트에는 `http://127.0.0.1:11500/v1` 주소가 필요하게 됩니다. 패널에는 아직 엔드포인트 입력란이 없으므로 CamCraft에는 기본 주소를 유지하십시오. |
| `OLLAMA_HOST=0.0.0.0:11434` | 서버를 다른 컴퓨터에 노출합니다. 해당 네트워크에 있는 누구나 서버를 사용할 수 있습니다. CamCraft의 로컬 패널은 루프백에만 연결하며, 아직 원격 GPU 서버에는 연결할 수 없습니다. |
| `OLLAMA_CONTEXT_LENGTH=32768` | 도구 목록에 더 많은 컨텍스트 공간을 제공합니다. 컴퓨터의 메모리가 충분하면 사용하십시오. 컨텍스트가 작으면 도구 목록이 잘릴 수 있습니다. |
| `OLLAMA_KEEP_ALIVE=30m` | 메시지 사이에도 모델을 로드한 상태로 유지합니다. 이렇게 하면 Send 할 때마다 다시 로드하지 않아도 됩니다. |

**Offline local (Ollama)** 모드에서 CamCraft는 **Send** 때마다 지정한 모델이 무엇을 할 수 있는지 Ollama에 조회합니다. 도구를 지원하는 모델은 프로젝트를 변경합니다. 도구를 지원하지 않는 모델은 변경을 제안하며, 사용자가 각 변경을 확인합니다. 채팅을 할 수 없는 모델은 해당 모델의 이름을 밝히며 거부됩니다. **Local Prompt-JSON** 모드는 문서를 편집할 때마다 항상 먼저 확인을 요청합니다. **Local Q&A (Read-Only)** 모드는 도구를 실행하지 않으며 배너를 표시합니다. 이 두 가지는 어떤 Ollama 모델에서도 자기 모드를 유지합니다.

로컬 도구 모음에는 `rename_operation`, `edit_tool`, `set_work_material` 도구가 포함됩니다. 따라서 로컬 모델은 작업 이름을 바꾸고, 공구를 편집하고, 공작물 재질을 설정할 수 있습니다. 이 도구들에는 평소와 같은 검사, 확인 및 실행 취소가 그대로 적용됩니다.

**Offline only** 항목은 **Settings > AI**에 있으며 앱 환경설정에 저장됩니다. 이 항목은 요청이 앱을 벗어나기 전에 클라우드 프리셋을 차단합니다. HTTP 클라이언트도 연결을 루프백 엔드포인트로 제한합니다. 이 항목은 외부 에이전트를 구성하지 않습니다. 해당 에이전트의 모델과 네트워크 정책은 별도로 설정하십시오.

### 기타 로컬 런타임: 현재 제한 사항

공급자 라이브러리는 다음 엔드포인트를 정의합니다.

| 런타임 | 엔드포인트 | 배포된 패널의 설정 제한 |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | 런타임의 기본 주소: http://127.0.0.1:8888. 패널에서 선택할 수 있는 프리셋은 없습니다. |
| LM Studio | http://localhost:1234/v1 | 패널에서 선택할 수 있는 프리셋은 없습니다. |
| llama-server | http://127.0.0.1:8080/v1 | 라이브러리의 도구 호출 프리셋은 런타임이 **--jinja** 옵션으로 시작되어 있어야 합니다. 패널에서 선택할 수 있는 프리셋은 없습니다. |

패널에는 엔드포인트 입력란이 없습니다. 패널의 세 가지 로컬 선택 항목은 모두 Ollama에 연결합니다. Unsloth Studio, LM Studio 또는 llama-server를 시작해도 패널이 여기에 연결되지는 않습니다. 이 버전에는 이러한 런타임을 위한 지원되는 패널 설정이 없습니다. 사용하는 런타임을 지원하는 호환 외부 MCP 에이전트가 있으면 그것을 사용하십시오. 해당 연결은 외부 에이전트에서 구성하십시오. **--jinja** 플래그는 CamCraft가 아니라 llama-server의 옵션입니다.

### Native 채팅 턴에서 전송하는 내용

Native 모드에서는 각 턴마다 도구 목록과 세 부분으로 된 짧은 시스템 프롬프트를 전송합니다. 세 부분은 공유 MCP 규칙(`camcraft-cli mcp prompt` 명령이 출력하는 텍스트), 채팅 규칙, 그리고 열린 문서에 관한 한 줄입니다. 채팅 규칙에는 `params` 값은 종류 이름으로 감싸지 않는 하나의 평면 객체이고, `source` 값은 `"stock"` 또는 문서에 있는 모델이나 프로파일 이름이며, 삭제 후 추가하는 대신 `edit_operation` 도구를 사용하고, 삭제하기 전에 사용자에게 물어야 한다고 되어 있습니다. 문서 줄에는 단위, 모델, 프로파일, 공구 및 작업(작업은 종류와 함께)의 이름이 나열되며, 각 목록에는 최대 스무 개의 이름이 표시된 다음 "and N more (see get_job)"가 붙습니다. 프롬프트는 모든 요청에 함께 실리므로 4,000자로 제한됩니다. 이 이름들이 있으면 모델이 이름과 매개변수 형태를 추측하는 일이 줄어듭니다. Prompt-JSON 모드와 Read-Only 모드는 달라지지 않습니다.

**Offline local (Ollama)** 에서는 턴의 모드가 모델에 따라 정해집니다. 프리셋이 모드를 고정하지 않는 동안에는 도구 페이로드를 만들기 전에 워커가 턴마다 한 번씩 Ollama에 모델을 조회합니다. 도구를 지원하는 모델은 Native 모드가 되고, 도구를 지원하지 않는 채팅 모델은 Prompt-JSON 모드가 됩니다. 조회 오류가 발생하면 턴이 중단되며, 채팅을 할 수 없는 모델은 해당 모델의 이름을 밝히며 거부됩니다. **Local Prompt-JSON** 및 **Local Q&A (Read-Only)** 항목은 자기 모드를 유지하며, 조회 결과로 읽기 전용이 선택되는 일은 없습니다. 공급자 목록에는 OpenAI 행이 **OpenAI (ChatGPT models)** 하나 있습니다.

### 환경설정의 외부 MCP 서버

환경설정 파일은 `externalMcpServers`에 외부 MCP 서버를 나열할 수 있습니다. 각 항목에는 `id`(해당 서버 도구의 네임스페이스이며, 도구 이름은 `<id>__<tool>` 형식이 됨), 셸 없이 직접 시작되는 `command`, 그 `args`, 그리고 기본적으로 꺼져 있는 `enabled` 값이 있습니다. CamCraft는 `enabled: true` 항목만 시작합니다. CamCraft에는 이러한 서버용 stdio 클라이언트가 있지만, 설정 페이지는 없으며 채팅 패널은 아직 이 서버들을 사용하지 않습니다. 자식 프로세스에는 비워진 환경이 주어집니다. 짧은 목록에 있는 이름(PATH, HOME, USER, LANG, 임시 폴더 및 디스플레이와 이에 해당하는 Windows 항목)과 항목이 `passEnv`에 나열한 이름만 전달됩니다. `passEnv`에는 변수 이름만 들어가며 값은 절대 들어가지 않습니다. 비밀 정보가 담긴 것으로 보이는 명령줄은 거부됩니다. 항목에는 `trustedHash`, `allowCloudData` 및 `allowReadOnlyAuto` 값이 들어 있을 수도 있습니다. CamCraft는 이 값들을 저장하지만 아직 이에 따라 동작하지는 않습니다. CamCraft가 거부한 항목은 CamCraft가 사용하는 목록에서 제외되며, 환경설정을 불러올 때 알림이 표시됩니다. 사용자가 직접 목록을 편집하기 전까지 파일에는 해당 항목의 텍스트가 변경 없이 유지됩니다.

## 외부 에이전트 연결

설치된 실행 파일의 경로와 Claude Code, Claude Desktop, Codex CLI 및 Cursor용의 전체 헤드리스 또는 연결(attached) 예제는 [MCP 클라이언트 설정](@/guide/automate/mcp.md#setting-up-an-mcp-client)을 따르십시오. 해당 페이지에서는 구성 파일, 따옴표 처리, 재시작 및 연결 실패도 설명합니다. Gemini CLI나 Antigravity CLI 같은 다른 클라이언트에는 로컬 stdio MCP 지원이 필요합니다. 같은 브리지를 사용하되 각 클라이언트의 최신 구성 지침을 따르십시오.

지켜볼 수 있는 작업에는 **attached** 모드를 선택하십시오. 설정 과정에서는 `camcraft-ui --mcp-port 7777` 명령을 시작한 다음, 클라이언트가 설치된 경로를 사용하여 `camcraft-cli mcp --connect 127.0.0.1:7777` 명령을 시작합니다. 에이전트는 열린 문서와 그 실행 취소 기록을 공유합니다. 헤드리스 모드는 창에 있는 문서가 아닌 별도의 문서를 보유합니다. 편집하기 전에 [첫 번째 확인](#first-check)으로 연결을 확인하십시오. 앱은 루프백에서만 수신 대기하며 한 번에 클라이언트 하나만 처리합니다. 다른 클라이언트를 연결하기 전에 첫 번째 클라이언트의 연결을 끊으십시오. 유휴 클라이언트는 완전한 요청 없이 오 분이 지나면 연결이 끊어집니다.

### 헤드리스 스크립팅

앱 창 없이 독립된 문서를 사용하려면 인수를 **mcp** 하나만 지정하여 같은 서버를 등록하거나, 다음과 같이 시작하십시오.

```text
camcraft-cli mcp
```

서버는 표준 입력에서 한 줄에 JSON-RPC 메시지 하나씩을 읽습니다. 프로토콜 응답은 표준 출력에 씁니다. 스크립트는 전체 작업 동안 프로세스를 계속 유지하고, 요청을 순서대로 보내고, 앞의 응답에 의존하는 요청을 보내기 전에 각 응답을 확인해야 합니다.

세션을 초기화하고 initialized 알림을 보낸 다음, 실시간 스키마를 요청하십시오.

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

아래 예제는 개별 `tools/call` 요청입니다. 일반적으로는 외부 에이전트가 이 요청을 대신 만들어 줍니다. 헤드리스 스크립트는 이 요청을 직접 보낼 수 있습니다. 헤드리스 모드에는 패널 확인 프롬프트가 없으므로 스크립트 운영자가 파일 경로와 포스트 처리를 관리해야 합니다. 문서를 보존해야 하면 프로세스가 끝나기 전에 프로젝트를 저장하십시오.

## 네 가지 CAM 작업 예제

이 예제에는 평면 포켓 바닥면이 있는 STEP 브래킷을 사용하십시오. 시작하기 전에 단위, 정렬 및 치수를 확인하십시오. 예제 소재는 100 × 60 × 25 mm이며, XY에서 중심에 놓이고 Z=0부터 Z=25까지입니다. 이 소재는 실제 부품을 완전히 감싸야 합니다. 이 치수와 공작물 좌표계를 사용하는 소재와 고정구에 맞게 조정하십시오. 이 연습에는 새 문서를 사용하십시오.

아래의 각 JSON 블록은 별개의 요청입니다. 모델 경로, 카탈로그 이름, 피처 ID를 사용자 세션의 실제 값으로 바꾸세요. 이 요청은 도구 인수를 보여 주는 것일 뿐, 특정 브래킷, 커터, 기계가 안전하다고 보증하지 않습니다.

## 1. 모델을 가져오고 셋업과 소재 만들기

패널 프롬프트: “bracket.step 파일을 bracket이라는 이름으로 가져오세요. Top이라는 셋업을 만드세요. 100 × 60 × 25 mm 상자형 소재를 설정하세요. 작업 원점을 소재의 윗면 중심에 두세요. 결과를 보여 주고, 작업을 추가하기 전에 멈추세요.”

가져오기는 파일 접근 권한을 요청합니다. 경로를 확인한 다음 **Allow**를 선택하고, 경로가 잘못되었으면 **Deny**를 선택하세요.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

창에서 활성 셋업, 모델 배치, 소재, 공작물 좌표계를 확인하세요. 선언한 셋업은 활성 셋업이 됩니다. 소재와 공작물 좌표계 명령은 그 셋업에 적용됩니다. 모델 위치가 다르면 소재 배치나 정렬도 달라져야 합니다. 상자 치수만으로는 부품이 정렬되지 않습니다.

## 2. 선택한 면에 포켓 작업을 하고, 툴패스를 생성한 뒤 경고 읽기

뷰포트에서 평면인 포켓 바닥면을 선택하세요. 보내기 전에 **Attach selection** 항목을 체크하세요: “이 면에 Pocket floor라는 2D Pocket 작업을 추가하세요. 카탈로그에서 알맞은 엔드밀을 사용하세요. 생성하고 검증한 다음 모든 경고를 보고하세요. 포스트 프로세서로 출력하지 마세요.”

실제 선택 항목을 읽고, 사용 가능한 도구와 파라미터를 확인하세요:

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

포켓에 맞는 커터의 실제 카탈로그 이름을 사용하세요. 화면에 표시되는 **2D Pocket** 작업은 **Pocket** 종류(kind)를 사용합니다. 반환된 작업 목록에서 현재 파라미터를 확인하세요.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

**geometry_picks**에서 선택한 면의 **model**과 **id**를 복사하세요. 또는 `list_features` 결과에서 일치하는 면 행을 사용하세요. 아래 ID를 바꾸되, 절대로 추측해서 넣지 마세요. 표시용 **name**을 ID 필드에 복사하지 마세요. 헤드리스 모드에는 뷰포트 선택이 없으므로, 피처 목록을 사용하고 생성하기 전에 의도한 형상이 맞는지 확인하세요.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

모든 **findings** 항목의 **op**, **move**, **kind**, **message**, **blocks_post**를 읽으세요. 프로그램 수준의 발견 사항에는 작업이나 이동이 없을 수 있습니다. 도구 호출이 성공적으로 완료되었다고 해서 프로그램이 안전하다는 것이 증명되지는 않습니다. 출력을 차단하는 발견 사항을 해결하고, 부품 위에 생성된 경로를 확인하세요. [거부 메시지 읽기](@/guide/reference/refusals.md) 문서를 참조하세요.

## 3. 파라미터를 변경하고 턴 실행 취소하기

먼저 `get_job` 결과와 해당 종류(kind)의 파라미터 스키마를 읽으세요. 현재 이송 속도를 기록해 두세요. 별도의 패널 턴에서 다음과 같이 요청하세요: “Pocket floor의 이송 속도를 300 mm/min으로 변경하세요. 다른 편집은 하지 마세요. 이전 값과 새 값을 알려 주세요.”

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

새 값과 만료(stale) 상태를 확인하세요. 완료된 해당 턴에서 **Undo Turn** 버튼을 선택하면 그 턴의 변경 사항이 한꺼번에 복원됩니다. 이 버튼은 그 턴의 편집이 실행 기록의 가장 최근 항목인 동안에만 사용할 수 있습니다. 이후에 수동 편집을 하면 버튼이 비활성화됩니다. 나중에 한 작업을 덮어쓸 것이라고 기대하지 마세요. 잡을 다시 읽어 원래 이송 속도를 확인하세요.

외부 에이전트의 경우, `undo` 호출은 지정한 채팅 턴이 아니라 마지막 명령을 취소합니다. 편집이 하나뿐인 이 예에서는 한 번 호출하면 이송 속도가 복원됩니다:

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

**Undo Turn** 버튼을 사용한 뒤에는 그 호출까지 보내지 마세요. 그러면 더 이전의 명령이 취소됩니다. 파라미터를 변경하거나 실행 취소한 후 작업이 만료(stale) 상태이면 항상 다시 생성하고 검증하세요.

## 4. 프로그램을 검증하고 패널 확인을 거쳐 G코드를 포스트 프로세서로 출력하기

먼저 올바른 기계와 실제 컨트롤러에 맞는 포스트 프로세서를 선택하세요. 셋업 페이지와 기계 페이지에서 이동 거리, 공구, 공구 홀더, 고정구, 공작물 좌표계 오프셋, 한계값을 확인하세요. 기계 변경에도 승인이 필요합니다. 단지 거부를 없애려고 편한 포스트 프로세서를 사용하지 마세요.

패널 프롬프트: “잡을 다시 생성하고 전체 프로그램을 검증하세요. 각 발견 사항을 설명하세요. 통과하면 내가 선택한 포스트 프로세서로 bracket.nc 파일을 쓰겠다고 제안하세요. 내 확인을 기다리세요.”

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

전체 프로그램의 **ok** 결과, **gate** 문제, **findings**를 확인하세요. 먼저 출력을 차단하는 모든 발견 사항을 해결하세요. 다음 예는 선택한 기계와 컨트롤러에 맞는 경우에만 Fanuc을 사용합니다. 그렇지 않으면 올바른 내장 포스트 프로세서 이름이나 .cps 파일 경로로 바꾸세요.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

패널에는 **Confirmation required** 표시와 함께 도구와 그 인수가 나타납니다. 저장 위치와 포스트 프로세서를 확인하세요. **Allow**는 이 요청을 허용하고, **Deny**는 거부합니다. 실행 중인 앱에서 포스트 프로세서 출력에는 항상 승인이 필요합니다. 승인해도 포스트 프로세서 게이트를 우회하지는 않습니다. 만료(stale)된 작업, 과절삭, 충돌, 기계 한계 초과가 있으면 여전히 출력이 거부됩니다.

반환된 파일 경로를 확인하세요. 절삭하기 전에 G코드 뷰어에서 NC 프로그램을 확인하고, 작업장의 통상적인 절차에 따라 기계에서 검증하세요. [포스트 프로세서 출력](@/guide/check-and-post/posting.md) 문서를 참조하세요.

## 개인정보 보호와 문제 해결

클라우드 요청은 프롬프트, 도구 설명, 대화 및 도구 결과를 선택한 제공업체로 보냅니다. 모델은 도구를 통해 문서의 세부 정보를 읽을 수 있습니다. 클라우드 제공업체는 그곳으로 보내도 되는 데이터에만 사용하세요. **Attach selection** 기능은 직접 선택해야만 켜집니다(opt-in). **Attach screenshot**은 뷰포트 캡처를 사용할 수 없어 비활성화되어 있습니다. 오프라인 전용 모드는 앱 내부의 전송만 제어하며, 다른 프로그램이나 그 네트워크 활동은 제어하지 않습니다.

| 증상 | 확인할 사항 |
|---|---|
| 모델이 도구를 호출하지 못함 | CamCraft는 도구를 지원하지 않는 Ollama 모델에는 변경 제안 방식을 사용하며, 각 제안은 사용자가 확인합니다. 직접 실행하려면 도구를 지원하는 모델을 선택하세요. |
| 컨텍스트 창이 작아 이전의 세부 정보가 사라짐 | 한 번에 한 가지 일만 하는 짧은 턴으로 진행하세요. 현재 잡을 다시 요청하고 도구의 응답을 확인하세요. 불완전한 답변을 완료된 편집으로 간주하지 마세요. |
| 연결 거부 오류 또는 “could not be reached”(연결할 수 없음) | 먼저 로컬 런타임이나 앱의 리스너를 시작하세요. 호스트와 포트가 정확한지 확인하세요. 패널의 로컬 프리셋은 포트 11434의 Ollama가 필요합니다. MCP 브리지는 앱의 별도 포트를 사용하며, 이 가이드에서는 7777입니다. |
| HTTP 401 또는 403, 또는 키 거부 | 지정된 환경 변수 또는 키체인 계정, 제공업체 접근 권한, 모델 ID를 확인하세요. 환경에 남아 있는 오래된 키는 키체인보다 우선합니다. 실행 환경을 변경한 후에는 다시 시작하세요. 키를 대화에 붙여 넣지 마세요. |
| “offline-only mode blocks cloud provider”(오프라인 전용 모드가 클라우드 제공업체를 차단함) | 로컬 프리셋을 선택하거나, 클라우드를 사용할 의도라면 Offline only를 해제하세요. |
| 도구가 거부됨 | 표시된 거부 사유를 읽고 현재 문서를 확인하세요. 실패한 도구 호출은 편집에 성공한 것이 아닙니다. |
| 실행 중인 앱에 연결된 에이전트가 프로젝트를 열지 못함 | File > Open으로 직접 여세요. 라이브 세션은 `open_project` 도구를 통한 문서 교체를 거부합니다. |

`list_features` 같은 일부 읽기 도구는 응답을 작게 유지하는 `compact` 인수를 받으며, 로컬 모델에는 더 작은 핵심 도구 모음이 제공됩니다. 이 가이드는 출시된 화면 컨트롤, 플래그, 도구를 설명합니다.

<a id="first-check"></a>

## 첫 번째 확인

외부 클라이언트의 경우, 먼저 CamCraft 서버 상태와 도구 목록을 확인하세요. 도구 목록 조회(`tools/list`)에는 모델 요청이나 유료 제공업체 호출이 필요하지 않습니다. 에이전트 프롬프트를 사용하면 해당 제공업체가 그 대화에 요금을 청구할 수 있습니다:

> CamCraft 서버만 사용하세요. 서버의 도구 목록을 표시한 다음 `{}` 인수로 `list_operation_types` 도구를 호출하세요. 사용 가능한 작업 종류를 보고하세요. 아무것도 가져오거나, 편집하거나, 생성하거나, 저장하거나, 포스트 프로세서로 출력하지 마세요.

성공이란 모델이 연결되었다고 말하는 것만이 아니라, 비어 있지 않은 도구 목록과 작업 종류, 파라미터, 기본값이 담긴 결과가 나오는 것을 뜻합니다. 연결(attached) 모드에서는 `get_job` 도구도 호출하여 그 셋업을 열려 있는 창과 비교하세요. 이 호출은 읽기 전용입니다. 헤드리스 모드에서는 비어 있는 독립된 잡이 정상입니다. 어느 확인도 가공 프로그램이 안전하다는 것을 증명하지는 않습니다. 실패한 경우에는 [연결 진단](@/guide/automate/mcp.md#connection-diagnostics)을 사용하세요. 앱 내 패널의 경우에는 위의 제공업체 설정에 있는 읽기 전용 현재 잡 프롬프트를 사용하세요. 외부 클라이언트 구성은 AI Chat을 구성하지 않습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).

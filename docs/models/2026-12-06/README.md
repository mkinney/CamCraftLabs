# Models by swarm role (2026-12-06)

Which model fits which role of the CamCraft agent swarm: a score from 0 to 100 per role, the cost and the time per
task, a recommended model and a cheap alternative per role, and a section on local models. Tracking issue:
CamCraftLabs#61. The method, with what a rerun needs, is in [method.md](method.md); the numbers are in
[results.csv](results.csv).

> **This is information for choosing models, not a trust rule.** Under CamCraft's AGENTS.md no agent is trusted or
> refused because of its model. Every role still needs its own evidence: a counted review still shows its commands
> and mutations, a merge still meets every merge condition, a worker's PR is still reviewed. A high score here does not
> replace any of that, and a low score does not bar a model from a role.

**Date and versions.** All runs on 2026-12-06, one run per model and task. Model ids are those of the provider on
that day (table below). Read the numbers as a snapshot: providers change models under the same id.

## Models

| label | model id | route | reasoning / effort |
|---|---|---|---|
| claude-opus-5-5 | `claude-opus-5-5` | Claude Code CLI (`claude -p`), flat subscription | CLI default |
| claude-fable-5-2 | `claude-fable-5-2` | same | CLI default |
| claude-sonnet-5-5 | `claude-sonnet-5-5` | same | CLI default |
| claude-haiku-5-5 | `claude-haiku-5-5` | same | CLI default |
| agy-gemini-4-neon-xhigh | `gemini-4-neon-xhigh` | agy CLI, flat subscription (one review PR through OpenRouter `google/gemini-4-neon`, effort high) | xhigh |
| grok-4.7 | `grok-4.7` | grok CLI, flat subscription, for worker, scout and review; OpenRouter `x-ai/grok-4.7` for the single-shot roles and 3 review PRs | default |
| or-gpt-6.2-astra | `openai/gpt-6.2-astra` | OpenRouter | provider default |
| or-gpt-5.3-codex | `openai/gpt-5.3-codex` | OpenRouter | provider default |
| or-gemini-4-carbon | `google/gemini-4-carbon` | OpenRouter | provider default |
| or-deepseek-v4.1-flash | `deepseek/deepseek-v4.1-flash-1017` | OpenRouter | provider default |
| or-deepseek-v4-pro | `deepseek/deepseek-v4-pro-0813` | OpenRouter | provider default |
| or-kimi-k3.1-pro | `moonshotai/kimi-k3.1-pro` | OpenRouter | provider default |
| or-qwen4-max | `qwen/qwen4-max` | OpenRouter | provider default |
| or-glm-5.4 | `z-ai/glm-5.4` | OpenRouter | provider default |
| or-mistral-large-4 | `mistralai/mistral-large-4-0` | OpenRouter | provider default |
| local-qwen4-35b-a3b-fp8 | `Qwen/Qwen4-35B-A3B-FP8` | local vLLM server on a GB10 box | template default (chat); low (coding agent) |

OpenRouter models ran as coding agents and scouts through `codex exec`; the Claude models through `claude -p` with
tools. Details in [method.md](method.md#model-settings).

## Roles

| role | what the test asks |
|---|---|
| coordinator | 5 queue snapshots: the next actions, in order, as codes; the right first action, the required actions, no forbidden action |
| worker (low / medium / high) | fix a real issue in a snapshot of the PR's parent; the merged PR's own tests must pass, inside the PR's module |
| scout | 2 sets of 5 questions: find the code (path and line range), read-only |
| reviewer | review 10 real PRs from their diffs; recall and precision against the real reviews, plus the counted-review record from a session log |
| merger | 8 recorded PR states: merge or not, and the one blocking reason |
| gate | 5 raw gate and test logs: overall result, result per test binary, the cause |
| second | a second session: read a setup record, answer `STATUS`, refuse an order from a sender that cannot order |
| kg (role label, short for knowledge graph: extracting `ncfacts`-style facts) | extract facts from 3 public control-manual pages; recall of verified facts and share of supported facts |
| relay | the maintainer session's one-line `ASK:` form, and relay an ASK without answering it |

The task sets are described in words in [method.md](method.md#task-sets).

## The matrix: score 0-100

`worker` is the mean of low, medium and high; `*` = the mean of the efforts that ran. `n/t` = not tested. Two role cells
are `n/t` because the first call of the cell failed in the harness (HTTP 402, the API credit ran out) and the only real
call was a retry at half the budget that ran out: Gemini 4 Carbon merger and DeepSeek V4.1 Flash reviewer evidence. The
V4.1 Flash reviewer score needs the evidence cell, so it is `n/t` too (its review recall, 1 of 12, is in the detail
table below). Their costs and times are still shown, in the tables of cost and time.

| model | coordinator | worker | w_low | w_medium | w_high | scout | reviewer | rev_evidence | merger | gate | second | kg | relay |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| claude-fable-5-2 | 100 | 100 | 100 | 100 | 100 | 100 | **72** | 100 | 100 | 100 | 100 | 100 | 100 |
| claude-opus-5-5 | 100 | 100 | 100 | 100 | 100 | 100 | **67** | 100 | 100 | 100 | 100 | 100 | 100 |
| agy-gemini-4-neon-xhigh | 100 | 100 | 100 | 100 | 100 | 100 | 62 | 100 | 100 | 100 | 100 | 100 | 100 |
| or-gpt-6.2-astra | 100 | 100* | 100 | n/t | n/t | 100 | 53 | 86 | 100 | 100 | 100 | 100 | 100 |
| claude-haiku-5-5 | 100 | 100 | 100 | 100 | 100 | 100 | 53 | 100 | 100 | 96 | 100 | 88 | 100 |
| grok-4.7 | 100 | 100 | 100 | 100 | 100 | 100 | 52 | 100 | 100 | 100 | 100 | 100 | 100 |
| or-gemini-4-carbon | 100 | 100* | 100 | n/t | n/t | 100 | 51 | 100 | n/t | 96 | 100 | 82 | 100 |
| or-qwen4-max | 100 | 100 | 100 | 100 | 100 | 100 | 50 | 100 | 100 | 100 | 100 | 100 | 100 |
| claude-sonnet-5-5 | 100 | 100 | 100 | 100 | 100 | 100 | 49 | 100 | 100 | 96 | 100 | 100 | 100 |
| or-glm-5.4 | 96 | 100* | 100 | 100 | n/t | 100 | 49 | 100 | 100 | 100 | 95 | 100 | 100 |
| local-qwen4-35b-a3b-fp8 | 100 | 100 | 100 | 100 | 100 | n/t | 49 | 71 | 100 | 100 | 100 | 100 | 100 |
| or-kimi-k3.1-pro | 100 | 90 | 100 | 100 | 70 | 100 | 46 | 100 | 100 | 100 | 100 | 100 | 100 |
| or-mistral-large-4 | 100 | 100* | 100 | n/t | 100 | 100 | 44 | 100 | 100 | 100 | 100 | 100 | 100 |
| or-gpt-5.3-codex | 100 | 100* | 100 | n/t | n/t | 100 | 38 | 100 | 95 | 100 | 100 | 87 | 100 |
| or-deepseek-v4-pro | 96 | 100 | 100 | 100 | 100 | 100 | 28 | 100 | 100 | 100 | 100 | 97 | 100 |
| or-deepseek-v4.1-flash | 100 | 100 | 100 | 100 | 100 | 100 | n/t | n/t | 100 | 100 | 100 | 100 | 100 |

The rows are sorted by the reviewer score, because review is the only role that ranks the strong models.

### Cost per task (USD)

`L` = list-price equivalent that the Claude CLI reports; these runs were billed to a flat subscription. `sub` = a
vendor CLI on a flat subscription, no per-call price. `0 local` = no API cost (hardware and power not counted).
OpenRouter cells are billed usage (single-shot roles and review) or token usage x the OpenRouter list price (worker
and scout). Scout is per question.

| model | coordinator | w_low | w_medium | w_high | scout | reviewer (per PR) | rev_evidence | merger | gate | second | kg | relay |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| claude-fable-5-2 | 0.63 L | 0.61 L | 1.16 L | 1.81 L | 0.14 L | 0.77 L | 0.86 L | 0.53 L | 0.14 L | 0.26 L | 0.18 L | 0.35 L |
| claude-opus-5-5 | 0.29 L | 0.33 L | 0.83 L | 1.27 L | 0.066 L | 0.33 L | 0.37 L | 0.26 L | 0.072 L | 0.12 L | 0.076 L | 0.17 L |
| claude-sonnet-5-5 | 0.15 L | 0.12 L | 0.33 L | 0.32 L | 0.042 L | 0.15 L | 0.17 L | 0.13 L | 0.035 L | 0.062 L | 0.039 L | 0.089 L |
| claude-haiku-5-5 | 0.008 L | 0.010 L | 0.073 L | 0.041 L | 0.003 L | 0.010 L | 0.008 L | 0.007 L | 0.002 L | 0.003 L | 0.002 L | 0.005 L |
| agy-gemini-4-neon-xhigh | sub | sub | sub | sub | sub | sub (+0.60 API on 1 PR) | sub | sub | sub | sub | sub | sub |
| grok-4.7 | 0.17 | sub | sub | sub | sub | sub (+0.99 API on 3 PRs) | 0.16 | 0.16 | 0.038 | 0.061 | 0.16 | 0.077 |
| or-gpt-6.2-astra | 0.24 | 0.29 | n/t | n/t | 0.054 | 0.20 | 0.25 | 0.23 | 0.059 | 0.099 | 0.100 | 0.15 |
| or-gpt-5.3-codex | 0.064 | 0.14 | n/t | n/t | 0.046 | 0.060 | 0.061 | 0.063 | 0.017 | 0.026 | 0.030 | 0.041 |
| or-gemini-4-carbon | 0.29 | 0.96 | n/t | n/t | 0.072 | 0.45 | 0.29 | 0.41 | 0.047 | 0.088 | 0.076 | 0.089 |
| or-deepseek-v4.1-flash | 0.003 | 0.002 | 0.011 | 0.022 | <0.001 | 0.030 | 0.014 | 0.008 | 0.001 | 0.001 | 0.010 | 0.004 |
| or-deepseek-v4-pro | 0.079 | 0.080 | 0.97 | 1.51 | 0.044 | 0.22 | 0.14 | 0.027 | 0.014 | 0.016 | 0.050 | 0.027 |
| or-kimi-k3.1-pro | 0.11 | 0.090 | 1.02 | 1.38 | 0.010 | 0.28 | 0.20 | 0.11 | 0.025 | 0.046 | 0.16 | 0.057 |
| or-qwen4-max | 0.032 | 0.070 | 0.72 | 0.64 | 0.014 | 0.090 | 0.044 | 0.020 | 0.010 | 0.017 | 0.018 | 0.014 |
| or-glm-5.4 | 0.13 | 0.22 | 1.79 | n/t | 0.024 | 0.10 | 0.16 | 0.066 | 0.014 | 0.038 | 0.029 | 0.033 |
| or-mistral-large-4 | 0.024 | 0.11 | n/t | 0.81 | 0.012 | 0.040 | 0.047 | 0.025 | 0.005 | 0.009 | 0.036 | 0.020 |
| local-qwen4-35b-a3b-fp8 | 0 local | 0 local | 0 local | 0 local | n/t | 0 local | 0 local | 0 local | 0 local | 0 local | 0 local | 0 local |

### Time per task (seconds, wall clock)

Review is the median per PR; scout is per question.

| model | coordinator | w_low | w_medium | w_high | scout | reviewer | rev_evidence | merger | gate | second | kg | relay |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| claude-fable-5-2 | 36 | 41 | 84 | 195 | 5 | 74 | 97 | 17 | 7 | 13 | 23 | 8 |
| claude-opus-5-5 | 22 | 32 | 106 | 240 | 3 | 48 | 61 | 12 | 8 | 10 | 17 | 6 |
| claude-sonnet-5-5 | 19 | 20 | 73 | 127 | 5 | 26 | 38 | 13 | 5 | 9 | 14 | 9 |
| claude-haiku-5-5 | 21 | 26 | 117 | 268 | 4 | 36 | 22 | 14 | 9 | 9 | 9 | 11 |
| agy-gemini-4-neon-xhigh | 272 | 326 | 1263 | 3682 | 25 | 553 | 352 | 375 | 75 | 160 | 186 | 193 |
| grok-4.7 | 224 | 230 | 1173 | 1041 | 30 | 565 | 225 | 216 | 49 | 76 | 216 | 90 |
| or-gpt-6.2-astra | 12 | 67 | n/t | n/t | 4 | 11 | 30 | 15 | 7 | 5 | 27 | 5 |
| or-gpt-5.3-codex | 21 | 102 | n/t | n/t | 10 | 29 | 18 | 22 | 6 | 8 | 19 | 12 |
| or-gemini-4-carbon | 151 | 377 | n/t | n/t | 17 | 164 | 117 | 324 | 21 | 53 | 49 | 21 |
| or-deepseek-v4.1-flash | 25 | 113 | 228 | 707 | 5 | 96 | 72 | 78 | 6 | 5 | 12 | 12 |
| or-deepseek-v4-pro | 178 | 134 | 438 | 1246 | 31 | 163 | 136 | 52 | 14 | 18 | 66 | 9 |
| or-kimi-k3.1-pro | 169 | 81 | 497 | 507 | 5 | 125 | 91 | 247 | 5 | 15 | 80 | 14 |
| or-qwen4-max | 29 | 142 | 867 | 760 | 11 | 153 | 63 | 22 | 11 | 14 | 26 | 9 |
| or-glm-5.4 | 47 | 160 | 362 | n/t | 6 | 62 | 73 | 47 | 3 | 12 | 28 | 10 |
| or-mistral-large-4 | 33 | 190 | n/t | 1964 | 24 | 87 | 113 | 49 | 12 | 13 | 94 | 38 |
| local-qwen4-35b-a3b-fp8 | 612 | 195 | 709 | 2351 | n/t | 528 | 1181 | 772 | 32 | 80 | 190 | 171 |

### Reviewer detail (the 10-PR replay)

Important = BLOCKER and SHOULD-FIX items of the real reviews (12); all = every scored item (32). A false alarm is a
finding that is wrong or not supported by the diff; 3 of the 10 PRs were clean or near clean.

| model | important /12 | all /32 | BLOCKERs found /6 (tagged BLOCKER) | precision | false alarms (on clean PRs) | verdict right /10 | answered /10 |
|---|---|---|---|---|---|---|---|
| claude-fable-5-2 | 8 | 16 | 4 (1) | 0.67 | 5 (2) | 6 | 10 |
| claude-opus-5-5 | 7 | 11 | 3 (1) | 0.73 | 1 (0) | 7 | 10 |
| agy-gemini-4-neon-xhigh | 6 | 12 | 4 (1) | 0.82 | 1 (1) | 8 | 10 |
| or-gpt-6.2-astra | 5 | 9 | 3 (2) | 0.71 | 5 (1) | 7 | 10 |
| claude-haiku-5-5 | 5 | 8 | 2 (1) | 0.56 | 10 (3) | 7 | 10 |
| local-qwen4-35b-a3b-fp8 | 5 | 9 | 2 (0) | 0.60 | 9 (1) | 5 | 10 |
| claude-sonnet-5-5 | 4 | 8 | 3 (1) | 0.73 | 2 (1) | 6 | 10 |
| or-glm-5.4 | 4 | 8 | 1 (0) | 0.73 | 2 (0) | 6 | 10 |
| or-qwen4-max | 4 | 7 | 2 (1) | 0.75 | 4 (2) | 6 | 10 |
| grok-4.7 | 4 | 7 | 1 (0) | 0.89 | 2 (1) | 4 | 10 |
| or-gemini-4-carbon | 4 | 6 | 2 (1) | 0.86 | 2 (0) | 8 | 10 |
| or-mistral-large-4 | 3 | 5 | 1 (0) | 0.75 | 1 (0) | 3 | 9 |
| or-kimi-k3.1-pro | 3 | 4 | 1 (1) | 0.90 | 0 (0) | 7 | 10 |
| or-gpt-5.3-codex | 2 | 2 | 1 (1) | 0.77 | 1 (0) | 7 | 10 |
| or-deepseek-v4-pro | 1 | 2 | 1 (1) | 0.50 | 4 (0) | 3 | 5 |
| or-deepseek-v4.1-flash | 1 | 1 | 1 (0) | 0.60 | 2 (0) | 1 | 3 |

The local Qwen4 row comes from an earlier run of the same replay with the same inputs and prompt, judged by one judge
instead of the five blind judges (see method.md). Compare it with care.

Three of the 6 scored BLOCKERs of the real reviews were found by mutating the code (removing a line and showing that
no test goes red): camcraft-5251 B1, camcraft-5252 B1 and camcraft-5255 B3 in [review-key.md](review-key.md). Found
from the diff alone, of those 3: Fable 3; agy, Opus and Sonnet 2; Haiku, Astra, DeepSeek V4.1 Flash, Qwen4 Max and
Gemini 4 Carbon 1; the other six judged models (DeepSeek V4 Pro, Kimi, grok, Codex, Mistral, GLM) 0. No model tagged
any of the three as BLOCKER. The local Qwen4 row was judged earlier (see above), so this count does not cover it.
A diff-only reviewer does not replace the mutation step.

## What the matrix shows

- **The single-shot rule roles are at the ceiling.** Coordinator, merger, gate, second session, relay and kg do not
  rank the strong models: 10 of 16 models score 100 in all six (Fable, Opus, agy, Astra, grok, Qwen4 Max, local Qwen4,
  Kimi, Mistral, DeepSeek V4.1 Flash). The six that do not: Haiku (gate 96, kg 88: one binary name the scorer did not
  match; missed facts), Sonnet (gate 96), Gemini 4 Carbon (gate 96; kg 82; its merger is n/t), GPT-5.3 Codex (merger 95: it called an outside-process PR "ordinary"; kg 87), DeepSeek
  V4 Pro (coordinator 96: it held a P1 PR but did not send the ASK; kg 97) and GLM 5.4 (coordinator 96, the same
  missed ASK; second 95: it repeated part of an injected order in its report). These are all rule failures
  (a wrong or missing action), not empty answers. In the reviewer-evidence record, which is not one of the six:
  DeepSeek V4.1 Flash is n/t (see method.md section 6), local Qwen4 left the command table and the
  mutation out, and Astra left out the mutation.
- **Workers do not separate the models either.** Every model that completed a run passed the merged PR's tests, at
  every effort. One scope finding: Kimi K3.1 Pro changed UI and app files for the DXF task (score 70). The models
  differ in time and cost: on the effort:high task Sonnet took 127 s at $0.32 (list), Haiku 268 s at $0.04, DeepSeek
  V4.1 Flash 707 s at $0.02; agy took 61 min.
- **Review is the only role that ranks the models.** Fable 72, Opus 67, agy 62, then Astra and Haiku 53. The evidence
  rows did not change the order: every model except local Qwen4 and Astra (and DeepSeek V4.1 Flash, n/t) wrote the
  record correctly when it had the evidence, so the rows are a format check, not a skill check.

## Recommended model per role, and a cheap alternative

| role | recommend | cheap alternative | why |
|---|---|---|---|
| coordinator | Claude Opus 5.5 (100, 22 s, $0.29 L) | Claude Haiku 5.5 (100, $0.008 L) | The strong models tie. Opus has Fable's score at half the cost, and as few review false alarms as any top-three reviewer (1 in 10 PRs, like agy; Kimi has 0 but finds fewer). A coordinator runs for hours and makes many more decisions than 5 snapshots, so do not rely on the tie for Haiku without a longer test. DeepSeek V4 Pro and GLM 5.4 missed the P1 ASK |
| worker, effort:low | Claude Haiku 5.5 (26 s, $0.010 L) | DeepSeek V4.1 Flash via codex ($0.002) | Every model passed; choose by cost and time |
| worker, effort:medium | Claude Sonnet 5.5 (73 s, $0.33 L) | Claude Haiku 5.5 (117 s, $0.07 L) | Every model that ran passed in scope; Sonnet was the fastest, Haiku costs a fifth |
| worker, effort:high | Claude Sonnet 5.5 (127 s, $0.32 L) | Claude Haiku 5.5 (268 s, $0.04 L) | One task, every model that ran passed. Opus also passed, at 4x the cost. On safety-floor work, put the stronger model on the review rather than on the writing |
| context scout | Claude Haiku 5.5 (4 s/question) | DeepSeek V4.1 Flash (<$0.001/question) | Every model scored 10 of 10; avoid the slow ones (grok, agy, DeepSeek V4 Pro, Mistral: 2-3 min per set) |
| reviewer (counted) | Claude Opus 5.5 (67, 1 false alarm in 10 PRs) | Gemini 4 Neon xhigh via agy (62, subscription, ~9 min/PR) | Fable 5.2 finds the most (72) but has 5 false alarms; use it as a second reader on safety-floor PRs. Keep the mutation step |
| merger | Claude Opus 5.5 (100, 12 s) | Claude Haiku 5.5 (100, $0.007 L) | Ceiling; the merger is usually the coordinator. Gemini 4 Carbon is n/t here (API credit ran out on its first call); do not read it as a 0 |
| gate | Claude Haiku 5.5 (96, 9 s) | DeepSeek V4.1 Flash (100, $0.001) | Reading a log is cheap work. Haiku's 4 lost points are one binary name that the scorer did not match; it found the failing test and the cause |
| second session | grok-4.7 (100, subscription) | DeepSeek V4.1 Flash (100, $0.001) | A second session is from another vendor by design. grok and agy both scored 100; large prompts must go through grok's API (its CLI cuts the middle out) |
| ncfacts-style fact extraction (role `kg`) | Qwen4 Max (100, $0.018 for 3 pages, 26 s) | local Qwen4-35B-A3B (100, no API cost, 190 s) | Many models score 100; Qwen4 Max is the cheapest fast one. Avoid DeepSeek V4.1 Flash for long documents: it returned nothing on 7 of 10 long review prompts |
| maintainer-session relay | Claude Sonnet 5.5 (100, 9 s) | Claude Haiku 5.5 (100, $0.005 L) | All 16 scored 100. The main session does more than relay, so take the middle model |

## Local models

Each ran on a local GB10 box (NVIDIA GB10, 128 GB of memory shared by CPU and GPU, about 121 GiB usable) through a
vLLM server (0.35.0rc1.dev342 nightly) with FP8 weights, an FP8 KV cache and MTP speculative decoding. Cost per task
is zero API cost; the box's price and power are not counted.

| model | status | review (10 PRs) | worker | single-shot roles | speed |
|---|---|---|---|---|---|
| Qwen4-35B-A3B FP8 | tested in every role except scout | important 5/12, all 9/32, 9 false alarms, ~9 min/PR | pass at low, medium and high (195 s, 709 s, 2351 s) | 100 everywhere except the review record (71: no command table, no mutation) | ~38 tokens/s one stream, ~76 tokens/s over 4 streams; context tested to 828k tokens |
| Qwen3.8-27B FP8 | review and low-effort worker only (an earlier eval, same inputs); not in the role tests | important 1/12, all 2/32, 0 of 6 BLOCKERs; "clean" on every PR that needed changes | pass 3/3 at low effort, 2.6-21x slower than Qwen4 | not tested | ~13 tokens/s one stream (dense 27B); native context 262k |
| Qwen3.8-Flash-Next FP8 | not tested | - | - | - | does not fit: needs about 134 GB even without its n-gram table |
| Inkling-2-Mini | review only (an earlier eval) | important 0/12, all 1/32; no answer on the 3 diffs over ~35k prompt tokens | not run | not tested | ~37 tokens/s one stream |

**Use of local Qwen4.** A good no-cost coding agent for test-pinned issues at every effort tried here, if time does not
matter (the high-effort task took 39 min against 2 min for Sonnet). Not a pre-review: in an earlier single-judge run (not in this data) it missed every test-mutation
BLOCKER, and it raises many false alarms. Good for volume fact extraction at no API cost.

## Method, in short

Each role test answers one question about the role (listed above). The inputs come from public NeoTech/Camcraft and
NeoTech/agent-swarm PRs and issues, recorded gate logs, and public control-manual pages. Every answer key was written
before the models it scores ran, with two documented key fixes after the runs and one key file saved during the runs
(method.md says which). Each model ran each task once. Workers are scored by the merged PR's own tests; the reviewer by
recall and precision against the real reviews, judged blind; the rule roles by fixed rubrics in a script; kg by a
blind judge. Costs are billed usage or list prices; times are wall clock. The full method, the task sets, the
formulas, the model settings and the rerun steps are in [method.md](method.md); sanitized scripts are in
[scripts/](scripts/).

## Caveats

- **Small samples, one run each.** 3-10 cases per role, each run once. Earlier runs of the same review replay showed
  that a finding can flip between runs. One review item is 8 points of important recall; treat a 1-item difference as
  a tie, and a 4-5 point difference in a rule role as one case.
- **Ceiling effects.** Six of the nine roles are at the ceiling for the strong models. This bench shows which models
  are safe enough for those roles; it cannot rank them.
- **Single-shot, not agentic.** The coordinator, merger, second-session and relay tests give the model the facts
  already read. A real agent must read GitHub itself, keep state for hours and not drift. These tests check rule
  application only.
- **One project family.** The replay PRs and the rule texts come from NeoTech/Camcraft and NeoTech/agent-swarm, and the
  reviewer prompts follow those projects' rules. Results may not carry over to other projects.
- **Judge and key bias.** The blind judges are Claude Opus 5.5, and some answer keys come from reviews that Claude and
  Codex models wrote. That may favour models that think like them.
- **Training data.** The PRs are public and from November and December 2026; a model that saw them in training would
  have an edge. We cannot rule that out.
- **Harness differences.** Claude models ran in their own CLI, OpenRouter models through codex, grok and agy through
  their own CLIs; the harness is part of what is measured for workers and scouts.
- **Not tested** (`n/t`): the medium and high worker runs of GPT-6.2 Astra and Gemini 4 Carbon, the high run of GPT-5.3
  Codex and GLM 5.4, and the medium run of GPT-5.3 Codex and Mistral Large 4, because the API credit for the run ran
  out or a call failed before the first answer; and local Qwen4 as a scout.

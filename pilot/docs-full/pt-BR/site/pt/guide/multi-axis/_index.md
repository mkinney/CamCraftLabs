+++
title = "Eixos múltiplos"
description = "Trabalho indexado e simultâneo com eixos múltiplos: o que o CamCraft faz em cada tipo, como configurá-lo e o que é verificado."
sort_by = "weight"
weight = 5
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

A usinagem com eixos múltiplos acrescenta eixos rotativos aos três lineares. Esta seção aborda os quatro tipos de trabalho com eixos múltiplos, o que o CamCraft faz em cada um, o que você configura e o que ele verifica antes de um programa ser pós-processado. Ela descreve o programa na `main` e diz claramente onde um recurso ainda não existe.

| Tipo | Os eixos rotativos | Como o CamCraft o chama | Página |
|---|---|---|---|
| 4 eixos indexado (3+1) | Um eixo rotativo gira até um ângulo fixo, depois corte em 3 eixos | Um plano inclinado (3+2) somente com o ângulo A | [Trabalho indexado](@/guide/multi-axis/indexed.md) |
| 5 eixos indexado (3+2) | Dois eixos rotativos mantêm uma orientação fixa, depois corte em 3 eixos | Um plano inclinado (3+2) com A e B | [Trabalho indexado](@/guide/multi-axis/indexed.md) |
| 4 eixos contínuo | Um eixo rotativo gira durante o corte | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md) |
| 5 eixos simultâneos | Todos os eixos se movem juntos | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 eixos simultâneos](@/guide/multi-axis/simultaneous-5-axis.md) |

Leia primeiro [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md): o arquivo de máquina que você carrega decide o que é permitido, e o pós-processador que você escolhe decide se os movimentos inclinados chegam a ser pós-processados. A lista de [verificações](@/guide/multi-axis/checks.md) diz o que é recusado e o que apenas gera um aviso.

## Máquinas que vêm com um eixo rotativo

Dos arquivos de máquina em `assets/machines/`, seis declaram um eixo rotativo. Todas as outras máquinas incluídas são de 3 eixos (ou um torno).

| Arquivo de máquina | Eixos rotativos | Observações |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + mesa rotativa) | A em torno de X, curso de -360000 a 360000 graus, sem `nose_to_axis` | Mesa rotativa A. Faz par com `doosan-dnm.cps`. O catálogo não informa o valor da distância do nariz ao eixo (nose-to-axis), por isso todas as operações são recusadas até que a preparação declare o seu próprio valor (`SetSetupNoseToAxis`). A máquina simples de 3 eixos é `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A em torno de X, sem limite de curso declarado para A, `nose_to_axis` de 10.6 polegadas | Uma mesa. Faz par com `tormach.cps`, que indexa o A e pós-processa um A que gira dentro de uma operação (`G93`). O arquivo declara uma velocidade de A de 360 graus por minuto. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A em torno de X (`table_rh`), sem limite de curso declarado para A, `nose_to_axis` de 457.6 mm | Uma mesa. Faz par com `haas.cps`, que indexa o A e pós-processa um A que gira dentro de uma operação (`G93`). O arquivo declara uma velocidade de A de 4500 graus por minuto. A máquina simples de 3 eixos é `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 eixos com cabeçote inclinável) | A em torno de X e B em torno de Y, cada um de -120 a 120 graus, movendo o cabeçote | Inclinação cabeçote-cabeçote. A máquina de 5 eixos do conjunto. |
| `ac-trunnion-mach4.mch` (5 eixos com berço (trunnion) AC (Mach4, exemplo)) | A em torno de X, de -120 a 30 graus, carregando C em torno de Z, de -720 a 720 graus | Berço (trunnion) mesa-mesa para `mach4.cps`, sem controle da ponta da ferramenta. Um exemplo: todos os números são inventados, portanto substitua os cursos, o pivô do A e o deslocamento do C pelos valores medidos da sua máquina. |
| `millturn.mch` (multitarefa de 5 eixos) | C em torno de Z, de -360 a 360 graus | Torneamento e fresamento (ferramentas acionadas); um eixo C não inclina nada. |

Para adicionar um eixo rotativo ao seu próprio arquivo de máquina, siga [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): informe o componente rotativo com sua direção `axis`, seu `travel` em graus e (para uma mesa rotativa que gira a peça) seu `nose_to_axis`.

## Páginas relacionadas

- Um trabalho indexado completo na Tormach 770MX e no microARC 4, do modelo ao programa pós-processado, está em [Sua primeira peça de 4 eixos](@/guide/getting-started/first-4axis-part.md).
- Um trabalho contínuo na mesma máquina, do modelo ao programa pós-processado e a um corte em vazio, está em [Seu primeiro programa contínuo de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md).
- A referência, operação por operação, das operações de eixos múltiplos está em [Operações de eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md).
- O que cada tipo de máquina significa para as preparações e operações está em [Tipos de máquina](@/guide/check-and-post/machines.md).
- Se um pós-processamento for recusado, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).

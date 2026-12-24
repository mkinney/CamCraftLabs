+++
title = "Eixos múltiplos"
description = "Trabalho indexado e simultâneo com eixos múltiplos: o que o CamCraft faz em cada tipo, como o configurar e o que é verificado."
sort_by = "weight"
weight = 5
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

A maquinagem com eixos múltiplos acrescenta eixos rotativos aos três lineares. Esta secção aborda os quatro tipos de trabalho com eixos múltiplos, o que o CamCraft faz em cada um, o que o utilizador configura e o que o CamCraft verifica antes de um programa ser pós-processado. Descreve o programa na `main` e diz claramente onde uma funcionalidade ainda não existe.

| Tipo | Os eixos rotativos | Como o CamCraft lhe chama | Página |
|---|---|---|---|
| 4 eixos indexado (3+1) | Um eixo rotativo roda até um ângulo fixo, seguindo-se o corte em 3 eixos | Um plano inclinado (3+2) apenas com o ângulo A | [Trabalho indexado](@/guide/multi-axis/indexed.md) |
| 5 eixos indexado (3+2) | Dois eixos rotativos mantêm uma orientação fixa, seguindo-se o corte em 3 eixos | Um plano inclinado (3+2) com A e B | [Trabalho indexado](@/guide/multi-axis/indexed.md) |
| 4 eixos contínuo | Um eixo rotativo roda durante o corte | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md) |
| 5 eixos simultâneos | Todos os eixos se movem em conjunto | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [5 eixos simultâneos](@/guide/multi-axis/simultaneous-5-axis.md) |

Leia primeiro [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md): o ficheiro de máquina que carregar decide o que é permitido, e o pós-processador que escolher decide se os movimentos inclinados chegam sequer a ser pós-processados. A lista de [verificações](@/guide/multi-axis/checks.md) indica o que é recusado e o que apenas gera um aviso.

## Máquinas fornecidas com um eixo rotativo

Dos ficheiros de máquina em `assets/machines/`, seis declaram um eixo rotativo. Todas as outras máquinas fornecidas são de 3 eixos (ou um torno).

| Ficheiro de máquina | Eixos rotativos | Observações |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + mesa rotativa) | A em torno de X, curso de -360000 a 360000 graus, sem `nose_to_axis` | Mesa A. Faz par com `doosan-dnm.cps`. O catálogo não indica o valor da distância do nariz ao eixo (nose-to-axis), pelo que todas as operações são recusadas até que a preparação declare o seu próprio valor (`SetSetupNoseToAxis`). A máquina simples de 3 eixos é `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A em torno de X, sem limite de curso declarado para A, `nose_to_axis` de 10.6 polegadas | Mesa A. Faz par com `tormach.cps`, que indexa o A e pós-processa um A que roda dentro de uma operação (`G93`). O ficheiro declara uma velocidade de A de 360 graus por minuto. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A em torno de X (`table_rh`), sem limite de curso declarado para A, `nose_to_axis` de 457.6 mm | Mesa A. Faz par com `haas.cps`, que indexa o A e pós-processa um A que roda dentro de uma operação (`G93`). O ficheiro declara uma velocidade de A de 4500 graus por minuto. A máquina simples de 3 eixos é `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5 eixos com cabeça basculante) | A em torno de X e B em torno de Y, cada um de -120 a 120 graus, que movem a cabeça | Inclinação cabeça-cabeça. A máquina de 5 eixos do conjunto. |
| `ac-trunnion-mach4.mch` (5 eixos com berço (trunnion) AC (Mach4, exemplo)) | A em torno de X, de -120 a 30 graus, que transporta C em torno de Z, de -720 a 720 graus | Berço (trunnion) mesa-mesa para `mach4.cps`, sem controlo da ponta da ferramenta. Um exemplo: todos os números são inventados, por isso substitua os cursos, o pivô do A e o desvio do C pelos valores medidos da sua máquina. |
| `millturn.mch` (multitarefa de 5 eixos) | C em torno de Z, de -360 a 360 graus | Torneamento e fresagem (ferramentas motorizadas); um eixo C não inclina nada. |

Para adicionar um eixo rotativo ao seu próprio ficheiro de máquina, siga [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): declare o componente rotativo com a respetiva direção `axis`, o seu `travel` em graus e (para uma mesa da máquina que roda a peça) o seu `nose_to_axis`.

## Páginas relacionadas

- Um trabalho indexado completo na Tormach 770MX e no microARC 4, desde o modelo até ao programa pós-processado, encontra-se em [A sua primeira peça de 4 eixos](@/guide/getting-started/first-4axis-part.md).
- Um trabalho contínuo na mesma máquina, desde o modelo até ao programa pós-processado e a um corte em vazio, encontra-se em [O seu primeiro programa contínuo de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md).
- A referência, operação a operação, das operações de eixos múltiplos encontra-se em [Operações de eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md).
- O que cada tipo de máquina significa para as preparações e operações encontra-se em [Tipos de máquina](@/guide/check-and-post/machines.md).
- Se um pós-processamento for recusado, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).

+++
title = "5 eixos simultâneos"
description = "Swarf, fluxo, contorno e desbaste com o eixo da ferramenta em movimento: ângulo de antecipação, inclinação lateral e limite de inclinação."
weight = 4
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Na usinagem simultânea em 5 eixos, o **eixo da ferramenta se move em relação à peça** enquanto os eixos lineares acompanham. A máquina pode girar o cabeçote, a peça ou ambos. O CamCraft tem oito operações para isso: Contorno em 5 eixos, Paralelo em 5 eixos, Fluxo em 5 eixos, Swarf, Swarf avançado, Desbaste em eixos múltiplos, Contorno em eixos múltiplos e Rebarbação em eixos múltiplos, todas no grupo **Multi-axis**. Os ajustes, os valores padrão, o ângulo de antecipação, a inclinação lateral, a inclinação máxima, a prevenção de colisões do encabadouro e as recusas de cada operação estão na referência [Operações em eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md). Esta página trata do que essa referência não aborda: o que a máquina e o pós-processador devem oferecer, as verificações e uma receita.

## O que é necessário

- Uma máquina que inclina em duas direções: `tilthead.mch` é o único arquivo fornecido com dois eixos rotativos basculantes. O trunnion de exemplo `ac-trunnion-mach4.mch` inclina com A e gira a peça com C, mas seu pós-processador `mach4.cps` recusa um movimento simultâneo. Os arquivos Doosan e microARC 4 têm uma única mesa rotativa A, que só consegue atingir uma pose no plano transversal a A; a verificação da máquina recusa uma pose que ela não consegue atingir.
- Um pós-processador que escreva TCP: `fanuc.cps` ou `doosan-dnm.cps`. Nenhum dos outros pós-processadores fornecidos tem este modo de 5 eixos simultâneos. Os pós-processadores Tormach e Haas suportam trabalho contínuo com o eixo A em torno de X, que é um modo diferente. O pós-processador Mach4 suporta apenas trabalho AC indexado. O pós-processador Haas também escreve um trecho simultâneo em uma mesa basculante A B sem TCP: ele próprio calcula as posições das articulações e as escreve em tempo inverso G93 (consulte [Pós-processamento](@/guide/check-and-post/posting.md)).

## Checks

Consulte [Verificações](@/guide/multi-axis/checks.md). Em resumo: a verificação da máquina avalia os movimentos com orientação definida em relação ao curso disponível dos eixos rotativos, as leis de alcance com ferramenta inclinada avaliam o encabadouro e o porta-ferramenta em relação à peça e aos dispositivos de fixação da peça, e a simulação da matéria-prima não avalia programas com orientação definida.

## Receita: acabamento de uma parede regrada com Swarf

1. Monte `tilthead.mch` com `fanuc.cps` ou `doosan-dnm.cps`.
2. Importe uma peça com uma parede regrada (uma parede lateral em forma de pá ou cônica).
3. Adicione **Swarf** com uma fresa esférica como ferramenta. Deixe o ângulo de antecipação e a inclinação lateral em zero, defina Max tilt como 90 e deixe **Stepover** vazio para que Cusp height o determine.
4. Execute a operação. Se o modelo tiver dupla curvatura, a mensagem de recusa aponta isso; use então **5-Axis Parallel**.
5. Faça o pós-processamento e, antes de cortar, leia o resultado da verificação da máquina e todos os avisos.

## Não implementado

- Prevenção geral de singularidades para configurações de máquina arbitrárias. O solucionador de articulações A/B suportado mantém o estado anterior e recusa inversões de ramo durante o corte, mas não modela a dinâmica dos eixos rotativos de cada comando.
- Uma simulação completa de colisão do corpo da máquina. Um corpo de fuso informado participa das verificações do dispositivo de fixação da peça; isso não comprova que haja distância de segurança para todo cabeçote, mesa da máquina, cabo ou outro componente da máquina.
- A avaliação de um programa com orientação definida na simulação da matéria-prima.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).

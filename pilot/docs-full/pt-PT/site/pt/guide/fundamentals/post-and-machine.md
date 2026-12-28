+++
title = "Particularidades do pós-processador e da máquina"
description = "O bloco inicial, as unidades, a saída pelo ponto central da ferramenta e a verificação do primeiro programa numa máquina nova."
weight = 8
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

**Um pós-processador é um dialeto.** A mesma trajetória do utensílio é escrita de forma diferente para comandos diferentes: como se invoca uma troca de ferramenta, como se escreve um ciclo fixo, que palavras um comando aceita numa mesma linha.

**Um bloco inicial seguro.** Um programa não deve depender do que o anterior deixou ativo. O primeiro bloco declara os modos explicitamente: posicionamento absoluto (G90), correção do raio da ferramenta desativada (G40), correção do comprimento da ferramenta anulada (G49), ciclos fixos anulados (G80), o deslocamento de ponto zero (G54 e similares) e o plano. Depois vêm a troca de ferramenta e a compensação do comprimento da ferramenta.

**Polegada ou milímetro.** Um comando que o último programa deixou em polegadas lê números em milímetros como polegadas, um erro de 25 vezes. A unidade é declarada por G20 (polegada) ou G21 (milímetro), num bloco próprio antes de qualquer movimento, conforme a RS-274.

**Ponto central da ferramenta (TCP) ou não.** Numa máquina com eixos basculantes, o comando pode manter a ponta da ferramenta no ponto programado enquanto os eixos se inclinam (TCP, também chamado RTCP ou TCPM, com uma palavra como G43.4), ou o programa pode ser escrito em termos das posições dos eixos. Uma máquina de três eixos não tem nenhum dos dois.

**O primeiro programa de uma máquina nova.** Primeiro, faça um corte em vazio. Verifique as unidades, os valores do deslocamento de ponto zero e do comprimento das ferramentas em comparação com o que está guardado na máquina, o sentido de rotação do fuso e a forma como a máquina trata uma troca de ferramenta. Depois, passe à [validação do programa na máquina](@/guide/fundamentals/proving-out.md).

## O que o CamCraft faz

- **Os pós-processadores integrados** são scripts. Os exemplos incluem Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera e Fanuc Lathe. Também pode carregar o seu próprio. A preparação escolhe o pós-processador e a máquina; consulte [Preparações](@/guide/set-up/setups.md) e [Tipos de máquina](@/guide/check-and-post/machines.md).
- **Blocos iniciais.** Em cada operação, o pós-processador da família Fanuc escreve o modo absoluto, o deslocamento de ponto zero, a correção do raio da ferramenta desativada, a compensação do comprimento da ferramenta anulada e os ciclos fixos anulados e, em seguida, a troca de ferramenta e a compensação do comprimento da ferramenta. Os pós-processadores Fanuc e Haas declaram o plano XY.
- **Unidades.** A definição **Program units** do documento escolhe milímetros ou polegadas para a apresentação e para o programa pós-processado. O ficheiro de máquina não faz essa escolha. Os pós-processadores Fanuc e Haas escrevem G21 (milímetros) ou G20 (polegadas) num bloco próprio antes de qualquer movimento. O pós-processador Carvera recusa um documento em polegadas porque o firmware dele só aceita milímetros. Verifique o primeiro bloco em comparação com as unidades que o seu comando espera.
- **Saída inclinada.** O pós-processador Fanuc ativa o modo de ponto central da ferramenta (G43.4) quando a trajetória inclina a ferramenta. O fluxo intermédio está especificado de modo que um pós-processador que mantém a máquina em maquinagem prismática recuse um registo inclinado em vez de o reinterpretar ([a especificação do fluxo](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Consulte [Tipos de máquina](@/guide/check-and-post/machines.md) e [Operações com eixos múltiplos](@/guide/multi-axis/operations-multiaxis.md).
- **Os ficheiros de máquina** declaram dados (curso dos eixos, gama de rotação do fuso, trocador de ferramentas, roscagem rígida, códigos de fluido de corte), e o programa é verificado com base nos dados declarados. Um ficheiro de máquina não é garantia de que uma máquina real seja segura: verifique os valores dele com o manual. A documentação de uma máquina nova é abordada no [guia de integração de máquinas](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

A saída do pós-processador é sempre um primeiro rascunho. Leia o primeiro programa linha a linha, com o manual do seu comando, antes de o executar. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

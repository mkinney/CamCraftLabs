+++
title = "Do modelo à máquina"
description = "Como uma peça vai de um modelo 3D a uma máquina em movimento: CAD, CAM, pós-processador, comando e máquina, e onde entram o arquivo de máquina (.mch) e o pós-processador (.cps)."
weight = 0
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página responde às perguntas que os novos usuários fazem primeiro. O que é um pós-processador? Qual é a diferença entre ele e o arquivo de máquina? Qual pós-processador serve para o meu comando? Qual arquivo eu trago do meu programa de CAD? Onde entra a impressão 3D? Cada seção tem um link para a página com os detalhes.

<a id="the-five-steps"></a>

## As cinco etapas

Uma peça passa por cinco etapas. Cada etapa entrega uma coisa à seguinte.

| Etapa | O que faz | Exemplos | Entrega |
|---|---|---|---|
| 1. **CAD** | Desenha a forma. Não sabe nada sobre ferramentas nem máquinas. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Define a matéria-prima, a fixação da peça, as ferramentas e as operações. Gera a trajetória da ferramenta e depois verifica se há cortes indevidos na peça e colisões. | CamCraft | Dados CL (dentro do projeto), salvos como `.cc` |
| 3. **Post** | Converte a trajetória da ferramenta neutra no dialeto de código G de um comando específico: palavras, formato numérico, cabeçalho, troca de ferramenta, fluido de corte. | Os pós-processadores `.cps` fornecidos com o CamCraft | Código G (`.nc` e outras extensões) |
| 4. **Comando** | Lê o código G linha por linha e aciona os motores. Cada marca fala o seu próprio dialeto e recusa o que não conhece. | PathPilot, Mach3 e Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | O programa em execução, com as compensações (offsets) do operador |
| 5. **Machine** | Eixos, fuso ou fio, trocador de ferramentas, mesa rotativa. O tamanho e os limites da máquina determinam o que é possível. | Tormach, Sienci AltMill, Haas | Cavacos (ou faíscas) |

O CamCraft cobre as etapas 2 e 3. Um programa de CAD cobre a etapa 1. As etapas 4 e 5 cabem à oficina: o comando vem com a máquina.

O pós-processador é um tradutor e nada mais. Se a trajetória da ferramenta estiver errada, o pós-processador escreve fielmente um código errado. É por isso que o CamCraft verifica o programa antes de pós-processá-lo. Veja [Pós-processamento](@/guide/check-and-post/posting.md) e [Particularidades do pós-processador e da máquina](@/guide/fundamentals/post-and-machine.md).

## Conversacional: o atalho na própria máquina

A **programação conversacional** pula as etapas 1 a 3. No comando, o operador preenche um formulário para um trabalho simples (faceamento de um bloco, um bolsão retangular, furação com broca em um círculo de furos, corte de uma rosca) e o próprio comando escreve o código G. Não há modelo CAD, nem CAM, nem pós-processador.

- **Indicada para:** serviços únicos rápidos e formas simples. É rápida na máquina e não exige computador.
- **Use CAD e CAM no lugar dela para:** formas 3D de verdade, muitas operações, peças repetidas e tudo o que você queira simular e verificar quanto a cortes indevidos na peça antes do corte.

Exemplos de comandos conversacionais são o PathPilot conversacional (Tormach), o Hurco WinMax, o Mazak Mazatrol, o Haas VPS e o lado conversacional de um comando Sodick de eletroerosão a fio. Muitas oficinas usam os dois: o conversacional para trabalhos rápidos e o CAM para o restante. O CamCraft não substitui um comando conversacional.

## Tipos de máquinas CNC

As cinco etapas são as mesmas para todo tipo de máquina. O que muda é como a máquina remove material e, portanto, de quais operações, arquivo de máquina e pós-processador você precisa. [Tipos de máquina](@/guide/check-and-post/machines.md) lista o que cada tipo permite.

| Tipo | Remove material por meio de | Exemplos de máquinas | No CamCraft |
|---|---|---|---|
| Fresadora (3 eixos) | uma ferramenta de corte giratória, com a peça fixa | Tormach 770MX e 1100MX, Haas VF-2, Makera Carvera, fresadoras LinuxCNC | Sim |
| Fresadora com 4º ou 5º eixo | uma ferramenta de corte mais uma mesa rotativa ou um cabeçote inclinável | Tormach com um microARC 4 | Sim: 3+1, 4 eixos e 5 eixos (veja [Eixos múltiplos](@/guide/multi-axis/_index.md)) |
| Router | um fuso de alta rotação sobre uma mesa da máquina grande e plana | Sienci AltMill, Tormach 24R | Sim |
| Torno | uma ferramenta fixa, com a peça girando | Tormach 8L, 15L, 15LX | Sim: torneamento (veja [Torneamento](@/guide/operations/operations-turning.md)) |
| Plasma | um arco elétrico através de chapa metálica | Tormach 1300PL | Sim (veja [Plasma](@/guide/operations/operations-plasma.md)) |
| Jato d'água | um jato de água e abrasivo em alta pressão | Arquivos de máquina de jato d'água que você escreve | A operação Perfil por jato d'água e o pós-processador `waterjet-iso.cps`. Nenhum arquivo de máquina de jato d'água é fornecido. Veja [Jato d'água](@/guide/operations/operations-waterjet.md). |
| Máquina de eletroerosão a fio | faíscas de um fio fino, com a peça na água | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Sim: Contorno a fio. Os pós-processadores de eletroerosão a fio estão listados em [Pós-processamento](@/guide/check-and-post/posting.md#post-processors). Veja [Eletroerosão](@/guide/operations/operations-edm.md). |
| Eletroerosão por penetração | faíscas de um eletrodo conformado | Qualquer máquina de penetração com palavras no estilo ISO | Um modelo genérico `sinker-edm.mch` e o pós-processador `sinker-iso.cps`. Você preenche os códigos de eletroerosão da máquina. |

## A impressão 3D é um caminho diferente

Para **imprimir** uma peça em vez de fazê-la por corte, a sequência é **CAD, depois STL (ou 3MF), depois um fatiador, depois a impressora**. O fatiador corta o modelo em camadas e escreve o código G da impressora. Isso está **fora do escopo do CamCraft**. O CamCraft cria trajetórias da ferramenta para corte, não camadas para impressão.

- **Fatiadores de código aberto:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Fatiadores comerciais:** Simplify3D. Para impressoras de resina: Lychee Slicer e Chitubox.

A maioria dos fabricantes de impressoras indica um destes. Use o que tiver um perfil para a sua impressora.

<a id="design-files-native-and-neutral"></a>

## Arquivos de projeto: nativos e neutros

Cada programa de CAD salva o seu próprio arquivo **nativo**. Ele contém todo o histórico de recursos (esboços, extrusões e arredondamentos que você ainda pode editar). Um arquivo **neutro**, como o STEP, contém apenas a forma final, portanto qualquer programa pode lê-lo.

| Arquivo | Origem | Tipo | Abre no CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativo | Sim, diretamente |
| `.step`, `.stp` | Qualquer programa de CAD (exportação) | Neutro, apenas a forma | Sim, diretamente |
| `.f3d` | Fusion | Nativo | Não. O CamCraft o recusa e o cita pelo nome. Exporte em STEP ou converta-o com o Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativo | Não. Exporte em STEP ou converta-o com o Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativo | Não. Exporte em STEP ou converta-o com o Dutchman. |
| `.stl`, `.obj` | Impressão 3D, digitalizações | Apenas triângulos | Sim, mas não há curvas nem faces verdadeiras. Veja [Primeira execução](@/guide/getting-started/first-run.md). |
| `.dxf` | Desenhos 2D | Perfis 2D | Sim, como um perfil sobre a matéria-prima. Veja [Posicionar um perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipos, letreiros | Arte vetorial 2D | Sim, como um perfil sobre a matéria-prima, por meio dos comandos `import_svg` do MCP e de script. A janela da versão desktop ainda não tem um item de menu para SVG. |

Há dois caminhos a partir do programa de CAD de outra pessoa:

- **Exportar em STEP.** Mantém apenas a forma e funciona em qualquer lugar.
- **Converter com o Dutchman.** Mantém um histórico editável no SolidCraft.

O **Dutchman** é um conversor separado, de arquivos CAD nativos para projetos do SolidCraft. Ele lê arquivos nativos de vários programas de CAD e grava um projeto do SolidCraft (`.sc`). Mantém recursos editáveis onde há correspondência e mantém a forma final onde não há. Depois, o SolidCraft edita o projeto e o CamCraft o usina. O Dutchman está em fase inicial de desenvolvimento: verifique no resultado o que foi transferido. Ele não faz parte do CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Quem cobre quais etapas

| Conjunto | CAD | CAM | Pós-processamento | Comando | Máquina | Observação |
|---|---|---|---|---|---|---|
| SolidCraft e CamCraft | Sim | Sim | Sim | | | Dois aplicativos. O CamCraft abre `.sc` e STEP diretamente e vem com os seus próprios pós-processadores. |
| Fusion | Sim | Sim | Sim | | | Um único aplicativo para projeto, CAM e pós-processadores. |
| SolidWorks e um suplemento de CAM | Sim | Sim | Sim | | | CAD do SolidWorks. CAM e pós-processadores do suplemento. |
| Tormach e PathPilot | | | | Sim | Sim | O fabricante da máquina fornece o comando. O PathPilot é baseado no LinuxCNC. |
| Mach3 ou Mach4 | | | | Sim | | Um programa de comando para PC, usado em muitas máquinas de hobby e máquinas reformadas (retrofit). Precisa de uma placa de movimento. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Arquivo de máquina e pós-processador: o que cada um responde

Os dois arquivos descrevem o lado da máquina, mas para leitores diferentes. O **arquivo de máquina** é para o CamCraft. O **pós-processador** é para o comando.

**Arquivo de máquina (`.mch`): "O que esta máquina consegue fazer fisicamente?"**

- Cursos e limites dos eixos (X, Y, Z, rotativos A e B, U e V do fio).
- Cinemática: onde fica um eixo rotativo e em que sentido ele gira.
- Faixa de velocidade de rotação e potência do fuso, e limites de avanço.
- Capacidade do trocador de ferramentas.
- Para máquina de eletroerosão a fio: os códigos de eletroerosão e os dados do fio.
- Qual pós-processador o CamCraft oferece para a máquina, quando o arquivo indica um.

O CamCraft usa esse arquivo para planejar e verificar. Ele recusa uma trajetória que a máquina não consegue alcançar. **Show work envelope** desenha o curso da máquina como um contorno na vista. Um exemplo é `assets/machines/tormach-770mx-microarc4.mch`. Veja [Tipos de máquina](@/guide/check-and-post/machines.md).

**Pós-processador (`.cps`): "Como este comando quer que o programa seja escrito?"**

- Palavras G, M e T, e quais delas o comando aceita.
- Formato numérico (ponto decimal, dígitos, polegadas ou mm).
- Cabeçalho do programa, troca de ferramenta, fluido de corte e fim de programa.
- Arcos (I/J ou R), ciclos fixos e deslocamentos de ponto zero.
- Detalhes de dialeto, como Heidenhain Klartext em comparação com DIN/ISO.

Um exemplo é `assets/posts/tormach.cps`. Veja [Pós-processamento](@/guide/check-and-post/posting.md#post-processors).

Um pós-processador pode atender a muitas máquinas. Vários arquivos de máquina compartilham o pós-processador Tormach PathPilot, por exemplo. Uma máquina precisa do pós-processador que o seu comando entende. Um arquivo de máquina, por si só, não significa que exista um pós-processador correspondente.

## Ferramentas: a terceira coisa de que o pós-processador precisa

Além da peça e da máquina, o CAM precisa das suas **ferramentas de corte**: diâmetro, canais, raio de canto, comprimento e porta-ferramenta. O comando tem a sua própria **tabela de ferramentas**: números de posição do trocador, e os comprimentos e diâmetros que ele mediu. O **número** da ferramenta liga as duas coisas. O pós-processador escreve `T5 M6`, e o comando procura a ferramenta 5.

| No CamCraft | Importação e exportação |
|---|---|
| Um **catálogo** integrado de ferramentas comuns para escolher | `.camtools`: a biblioteca própria do CamCraft, com porta-ferramentas |
| A sua **biblioteca**: salve ferramentas e reutilize-as em vários projetos | `.csv`: a tabela de ferramentas do Tormach PathPilot |
| **Porta-ferramentas**: escolha na biblioteca de porta-ferramentas ou desenhe o perfil de um porta-ferramenta | `.TCM`: a biblioteca de ferramentas do Hurco WinMax |
| **Números de ferramenta** que você define de acordo com as posições do trocador da sua máquina | |

A importação da tabela de um comando traz junto os números das ferramentas, para que os programas pós-processados chamem as ferramentas certas. Veja [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) para conhecer os passos, os modos de importação e os limites.

## O que entra e sai do CamCraft

| | Importa | Exporta |
|---|---|---|
| **Modelo da peça** | STEP, `.sc`, STL, OBJ | Permanece no projeto |
| **Perfis** | DXF, SVG | Permanece no projeto |
| **Tools** | `.camtools`, `.csv` do PathPilot, `.TCM` da Hurco, modelos de corpo de ferramenta | `.camtools`, `.csv` do PathPilot, `.TCM` da Hurco |
| **Machine** | Arquivos de máquina `.mch` | Editada e salva no projeto |
| **Fixtures** | Modelos de morsa e de dispositivo de fixação da peça. Consulte [Fixação da peça](@/guide/set-up/workholding.md). | |
| **Program** | | Código G pelo pós-processador escolhido, e folhas de preparação |
| **Projeto** | `.cc` (arquivos mais antigos: `.camproj`) | `.cc` (tudo o que está acima em um único arquivo; um arquivo `.camproj` ainda abre) |

## Pares de máquina e pós-processador

Estes arquivos de máquina e pós-processadores vêm com o CamCraft. Um arquivo de máquina é um ponto de partida: confira o curso, as ferramentas e a distância de segurança dele com a sua máquina. [Pós-processamento](@/guide/check-and-post/posting.md#post-processors) tem a lista completa.

| Máquina | Comando | Arquivo de máquina | Pós-processamento | Situação |
|---|---|---|---|---|
| Tormach 770MX com microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Incluído |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Incluído |
| Sienci AltMill 2x4, 4x4 e 4x8 | grblHAL | `sienci-altmill-4x4.mch` e os outros dois tamanhos | `grblhal.cps` | Incluído |
| Fresadoras Haas | Haas | `haas-vf2.mch` e outros | `haas.cps` | Incluído |
| Fresadora com comando Heidenhain | Heidenhain TNC (DIN/ISO) | Nenhum dedicado | `heidenhain.cps` | Incluído |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Incluído |
| Fresadora LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Incluído |
| Fresadora Mach3 | Mach3 | Modelos de arquivo da época do Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Incluído. Selecione o pós-processador manualmente e confira o comando instalado. |
| Fresadora Mach4 | Mach4 | Nenhum dedicado | `mach4.cps` | Incluído |
| Máquina de eletroerosão a fio Sodick ALC400G | **Não confirmado.** O pós-processador foi escrito para Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Incluído. Selecione o pós-processador manualmente. Não foi confirmado que o comando ALC400G corresponda ao pós-processador Mark 21. |
| Máquina de eletroerosão a fio Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Incluído. Somente milímetros. Substitua os valores de tecnologia de exemplo (condições, alturas das guias) pelos valores do seu comando antes do corte. |
| Máquina de eletroerosão a fio Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Em rascunho, não verificado em um comando. Informe os cursos e substitua as condições de exemplo. Leia `docs/user-guide/brother-hs70a-first-test.md` antes do primeiro corte. |

## Qual pós-processador escolher?

1. **Identifique o seu comando.** Procure o fabricante e o modelo na tela inicial ou na placa de identificação do comando: por exemplo, Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL ou Sodick LN2W. A marca da máquina não basta: um mesmo modelo de router pode vir com comandos diferentes.
2. **Use uma correspondência exata.** Se o CamCraft tiver um pós-processador para esse comando, use-o. Use o arquivo de máquina correspondente quando houver um.
3. **Caso contrário, escolha o dialeto mais próximo.** A maioria das fresadoras no estilo Fanuc lê o pós-processador Fanuc. LinuxCNC e PathPilot são parentes próximos. Siemens e Heidenhain têm pós-processadores próprios.
4. **Primeiro, o corte em vazio.** Na primeira vez que testar um pós-processador, faça um corte em vazio (eixo-árvore desligado, Z elevado). Anote cada linha que o comando rejeitar ou sobre a qual emitir um aviso.
5. **Ainda sem um ajuste adequado?** Pergunte no [Discord do CamCraft](https://discord.gg/bBWjkAgX5) ou abra uma issue. Informe o modelo do comando e as mensagens dele. Descreva o que o comando quer. Não envie programas feitos por outro software CAM.

<a id="at-the-machine"></a>

## Na máquina

O programa está escrito. Três coisas acontecem no comando antes do corte do metal.

1. **Carregue o programa.** Use um pen drive USB, um compartilhamento de rede ou DNC. Algumas máquinas aceitam um cartão SD. PathPilot, Mach4 e LinuxCNC abrem o arquivo diretamente. Comandos industriais podem exigir um número de programa ou um nome de arquivo definido.
2. **Defina o deslocamento de ponto zero e os comprimentos das ferramentas.**
   - O **deslocamento de ponto zero** (`G54` e os outros) informa onde está o ponto zero da peça. Encontre-o com um localizador de arestas ou um apalpador.
   - Os **comprimentos das ferramentas** são obtidos por toque (touch-off), ou medidos com um tool setter, e armazenados na tabela de ferramentas do comando sob o número de cada ferramenta.
   - A folha de preparação do CamCraft informa qual ponto zero e quais ferramentas o programa espera. Consulte [Folhas de preparação](@/guide/set-up/setups.md#setup-sheets).
3. **Valide o programa.** Faça um **corte em vazio** acima da peça (um teste a seco). Depois, execute em **bloco a bloco** com o **override de avanço** reduzido nos primeiros movimentos, e mantenha uma mão perto do feed hold (parada de avanço). Confira o primeiro mergulho e cada troca de ferramenta antes de deixar o programa rodar. Consulte [Validação do programa](@/guide/fundamentals/proving-out.md).

## Como você pode ajudar o CamCraft a dar suporte à sua máquina

A maioria das máquinas e dos pós-processadores novos vem de proprietários que nos contam o que o comando deles faz. Verificações em máquinas reais são a melhor evidência que podemos obter.

**Envie-nos, por favor:**

- **Sua máquina e seu comando:** fabricante, modelo, modelo do comando e versão do software, conforme a tela inicial ou a placa de identificação.
- **Os manuais do fabricante:** manuais de programação ou de operação e listas de códigos G, M e T do fabricante da máquina ou do comando, em PDF ou por link.
- **O que o seu comando aceita**, com as suas próprias palavras. Por exemplo: "ele dá alarme em G21", "ele quer Z0 antes de rosquear", "os arcos precisam de R, não de I/J".
- **Mensagens de alarme exatas**, e a linha que causou cada uma.
- **Resultados de corte em vazio e de teste a seco** dos programas do CamCraft que enviarmos a você.
- **Os valores da sua máquina:** cursos, faixa de rotação do eixo-árvore, capacidade do trocador de ferramentas, disposição dos eixos rotativos, alturas das guias.

**Por favor, não envie:**

- Programas feitos por outro software CAM.
- Arquivos de pós-processador de outros produtos CAM.
- Capturas de tela ou documentos de outro software CAM.
- Qualquer coisa sob um NDA, ou arquivos que você não tenha permissão de repassar.

O CamCraft é desenvolvido em regime de sala limpa (clean-room). Ele pode aprender com os documentos do fabricante da máquina e com o comportamento da sua máquina. Ele nunca aprende com o código ou a saída de outro produto CAM.

Envie para o [Discord do CamCraft](https://discord.gg/bBWjkAgX5), ou abra uma issue em [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Palavras que você vai ouvir

Estes termos também estão no [glossário](@/guide/reference/glossary.md).

| Termo | Significado |
|---|---|
| **STEP** (`.step`, `.stp`) | O formato neutro de modelo 3D que a maioria dos programas CAD e CAM lê. |
| **Arquivo nativo** (`.f3d`, `.sldprt`) | O arquivo próprio de um programa CAD, com o histórico editável de recursos. |
| **Dutchman** | Um conversor de arquivos CAD nativos em projetos do SolidCraft. |
| **`.sc`** | Um arquivo de projeto do SolidCraft. O CamCraft o abre diretamente. |
| **Dados CL** | Cutter location (localização da fresa): a lista neutra de posições da ferramenta que o CAM gera antes de qualquer pós-processador. |
| **Código G** | O programa em texto que o comando executa, um movimento ou instrução por linha. |
| **Dialeto** | A variante de código G de um comando. Dois comandos podem divergir sobre a mesma palavra. |
| **Work offset** (`G54` e outros) | Onde fica o ponto zero da peça na mesa da máquina, definido pelo operador na máquina. |
| **Compensação de ferramenta** (`H`, `D`) | O comprimento e o raio medidos de uma ferramenta, armazenados no comando sob o número dessa ferramenta. |
| **Número de posição no magazine ou de ferramenta** | O número `T` que o programa chama. Ele deve corresponder à ferramenta carregada nessa posição na máquina. |
| **Bloco a bloco** | O comando executa uma linha e depois espera. É a maneira segura de percorrer um programa novo passo a passo. |
| **Teste a seco ou corte em vazio** | Executar o programa sem cortar, para encontrar alarmes e movimentos errados com segurança. |

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

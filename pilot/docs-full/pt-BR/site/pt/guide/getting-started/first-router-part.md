+++
title = "Sua primeira peça na router"
description = "Programe uma peça de chapa na Sienci AltMill 4x4 (grblHAL) e prepare a saída para routers de oficina RichAuto DSP A11."
weight = 5
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Este guia percorre um trabalho em chapa em uma router CNC, desde a preparação da matéria-prima até um arquivo `.nc` verificado, usando o perfil de máquina **Sienci AltMill 4x4** do CamCraft e o pós-processador integrado **grblHAL** (`assets/posts/grblhal.cps`), além de notas de oficina para routers com comando de mão **RichAuto DSP A11**.

Projeto complementar no repositório: `examples/first-router-part.camproj` (chapa grossa de suporte de `140 × 100 × 12 mm` centralizada na matéria-prima em chapa de `200 × 160 × 12 mm`). Você pode abri-lo no aplicativo com **Open** ou executá-lo sem interface gráfica pelo [guia da CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Passo a passo: de um desenho 2D a um programa de router

As seções abaixo percorrem em detalhes a peça do projeto complementar. Os mesmos passos valem para qualquer peça de chapa cortada a partir de um desenho 2D:

1. **Prepare a chapa e a máquina.** Carregue a sua router (por exemplo **Tormach 24R** ou **Sienci AltMill 4x4**), defina na página **Stock** uma matéria-prima **Box** que corresponda à espessura e às dimensões da sua chapa e importe o seu perfil DXF 2D sobre o topo da matéria-prima.
2. **Corte o contorno externo com pontes de fixação.** Adicione uma operação **2D Contour** na cadeia do perfil externo, escolha uma fresa de topo reto (por exemplo `EM-0400-2FL`) e, na aba **Passes**, defina **Tab count**, **Tab width** e **Tab height** para que a peça continue presa à chapa no passe do fundo. As pontes ficam ativas quando `Tab count` é maior que `0`; não há um botão separado para ativá-las. Clique em **Generate** e inspecione a trajetória da ferramenta na área de visualização.
3. **Pós-processe e faça um corte em vazio.** Clique em **Post** para gravar o arquivo de código G para o comando da sua router. Sempre faça um corte em vazio, a seco, acima da chapa de sacrifício antes de cortar o material.

## Máquina, matéria-prima em chapa e G54 no canto

1. **Selecione o perfil da router e o pós-processador.** Abra o seletor de máquinas e escolha **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, fuso `1200–24000 RPM`). Defina o pós-processador como **grblHAL** (`grblhal.cps`). Consulte [Máquinas](@/guide/check-and-post/machines.md) para saber como o CamCraft modela routers no tipo de máquina `mill`.
2. **Defina a matéria-prima em chapa (`Setup > Stock`).** Use uma matéria-prima `Box` de `200 × 160 × 12 mm` em volta do modelo de `140 × 100 × 12 mm`. Isso deixa uma borda de fixação de `30 mm` nos quatro lados para grampos no perímetro, parafusos de latão ou fita dupla face sobre a sua chapa de sacrifício de MDF.
3. **Modele os grampos se eles ficarem perto de um corte.** O CamCraft ainda não tem um gerador dedicado de chapa de sacrifício, mesa de vácuo ou grampos para routers: modele os grampos físicos como dispositivos de fixação da peça (consulte [Fixação da peça](@/guide/set-up/workholding.md)) ou mantenha a altura de retirada com segurança acima das cabeças dos elementos de fixação.
4. **Defina um deslocamento de ponto zero no canto (`G54`).** Em **Setup > Origin**, coloque `G54` no **canto superior frontal esquerdo** da matéria-prima em chapa (`X = -100`, `Y = -80`, `Z = 12` em coordenadas do documento). No código G pós-processado (`G54`), toda coordenada X/Y permanece positiva dentro de `0..200 mm × 0..160 mm`. As profundidades de corte são negativas em relação ao topo da chapa: o contorno chega a `-12 mm`, e a broca chega a `-14.803 mm` para atravessar (o diâmetro total passa `1 mm`, mais `1.803 mm` para a ponta de `118°` da broca, abaixo da matéria-prima de `12 mm`). Isso corresponde a uma placa de toque Z de canto ou a um disco de ponto zero apoiado sobre a chapa. Consulte [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md) para saber mais sobre a orientação do sistema de coordenadas da peça.

## Seleção de ferramentas (fresa de topo reto e broca)

Abra **Setup > Tools** e adicione duas ferramentas de corte do catálogo:

- **Fresa de topo reto (`EM-0600-4FL`):** diâmetro de `6 mm`, raio de canto de `0 mm`, comprimento do canal de `15 mm`, diâmetro da haste de `8 mm`, `9500 RPM`, avanço de `1800 mm/min`. A ponta plana corta o fundo do bolsão e o perfil externo com a mesma ferramenta. Antes de cortar o perfil, sempre compare o comprimento útil do canal com a espessura da chapa: aqui, os canais de `15 mm` ultrapassam com folga a chapa de `12 mm`, ao passo que uma chapa de `18 mm` empurraria a haste mais larga, de `8 mm`, contra a parede de matéria-prima não cortada e provocaria uma recusa por alcance.
- **Broca (`DR-0600`):** broca helicoidal de `6 mm` (comprimento do canal de `18 mm`, `7500 RPM`, avanço de `620 mm/min`) para os quatro furos de montagem de `Ø6.2 mm` nos cantos. A broca helicoidal faz os furos passantes antes que os cortes de fresagem soltem a peça.

Em madeira seca, MDF ou compensado, defina **Coolant = Off** em cada operação para que o pós-processador não ligue o fluido de corte em jorro (`M8`). Consulte [Ferramentas](@/guide/set-up/tools.md) e [Preparações](@/guide/set-up/setups.md).

## Ordem de corte e operações

Ordene as operações de dentro para fora, para que a chapa ao redor continue segurando a peça com rigidez até o último corte (consulte [Ordem das operações](@/guide/check-and-post/order-of-operations.md) e [Operações 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (aba Drill > Drill).** Clique em **Detect holes** em `router-part` para preencher os quatro furos passantes enquanto a chapa está totalmente intacta. Deixe **Cycle** em `Auto` (`grblhal.cps` gera a perfuração profunda com quebra de cavacos `G73` quando é definido um incremento de `4 mm` por picada), **Clearance** em `Top of stock + 15 mm`, **Retract** em `Top of stock + 5 mm` e **Coolant = Off**. Os furos passantes detectados incluem `1 mm` de passagem do diâmetro total (mais a ponta de `118°` da broca, de `1.803 mm`) abaixo da matéria-prima de `12 mm`: o fundo da furação no programa pós-processado é `-14.803 mm` em `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` para o primeiro furo). Verifique essa profundidade antes de executar a broca.
2. **`2D Pocket1` (2D tab > Pocket).** Selecione a face do fundo do rebaixo central de `50 × 30 × 4 mm` usando `EM-0600-4FL`. Use a estratégia `Waterline`, **Entry = Helix** (raio da hélice de `1.2 mm`), largura de corte de `3 mm`, profundidade de corte de `2 mm`, avanço de mergulho de `400 mm/min` e **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — por último, com pontes de fixação).** Selecione as cadeias de arestas externas inferiores de `router-part` usando a mesma fresa de topo reto `EM-0600-4FL`, para que `Drill` -> `Pocket` -> `Contour` exija apenas uma troca manual de ferramenta (`T1 M6` -> `T2 M6`):
   - Mantenha **Side = Outside** e a compensação de raio da fresa em **In computer** (`G40`).
   - Defina **Top** como `Top of stock (0 mm)`, **Bottom** como `Bottom of stock (0 mm)` e **Stepdown** como `4 mm` (três passes em profundidade: `-4`, `-8`, `-12 mm`).
   - Na aba **Passes**, configure as pontes de fixação: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. No último passe, na profundidade total, a fresa passa por cima de quatro pontes de `8 mm` no perímetro, de modo que o suporte acabado permanece preso à chapa em vez de se soltar e ir de encontro à fresa.

## Simule, verifique as folgas e pós-processe para `.nc`

Clique em **Simulate**, percorra `Drill1` -> `2D Pocket1` -> `2D Contour1` com o controle deslizante e verifique **Deviate**:

- Verifique que há `0` invasões na peça (gouges) e confirme que as quatro pontes de fixação do perímetro continuam ligadas à sobra externa da chapa.
- Pequenos arredondamentos de `3 mm` nos cantos internos ficam sem usinar dentro dos cantos vivos de `90°` do bolsão (material excedente deixado pelo corpo cilíndrico de uma fresa de topo de `6 mm`, não uma invasão na peça).
- Verifique a folga tanto para o contorno (`-12 mm` em Z em `G54`) quanto para a ultrapassagem da broca (`-14.803 mm` em Z: `1 mm` além do diâmetro total mais os `1.803 mm` da ponta da broca abaixo do material bruto de `12 mm`). Confirme que a placa de sacrifício permite essa penetração e que todos os parafusos e outros fixadores ficam fora das trajetórias da broca e do contorno em toda a profundidade de corte delas.

Clique em **Post** (com **grblHAL** selecionado) para gravar `first-router-part.nc`. Um programa válido começa com o cabeçalho métrico de `grblhal.cps`, sobe com `G53 G0 Z0` antes de cada `T<n> M6`, executa `G54`, furação com quebra-cavaco `G73` para `Drill1`, entrada em hélice para `2D Pocket1`, passes no perímetro com pontes de fixação para `2D Contour1` e termina corretamente com `G53 G0 Z0` / `M30` (e não emite linhas `G43`, `G49` ou `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Recusas comuns em routers

Várias travas de segurança protegem os trabalhos de router antes que um arquivo `.nc` seja gravado (consulte [Pós-processamento e verificação](@/guide/check-and-post/posting.md) e [Referência de recusas](@/guide/reference/refusals.md)):

- **Compensação de raio da fresa `G41` / `G42`:** `grblhal.cps` recusa a compensação Control ou Wear e a cita pelo nome na mensagem (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Mantenha **In computer** selecionado.
- **Rosqueamento rígido (`G84`):** `grblhal.cps` recusa os ciclos de rosqueamento `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Alturas de segurança ou de retração ausentes / `AfterOperation::Home`:** `grblhal.cps` recusa uma operação sem plano de distância de segurança ou plano de retração definido e recusa uma ação `Home` após uma operação.
- **Limites de velocidade de rotação do fuso:** valores de RPM acima de `24000` (ou negativos/não finitos) são recusados com base na faixa do fuso da `Sienci AltMill 4x4`.
- **Apalpação no grblHAL:** as operações de apalpação são recusadas por `grblhal.cps`.
- **Alcance da haste e colisões com a mesa da máquina / o dispositivo de fixação da peça:** recortes profundos que ultrapassam o `flute_len` útil com uma haste de diâmetro maior, ou trajetórias da ferramenta que colidem com dispositivos de fixação da peça ou com os limites de Z, são reprovados na verificação e impedem o pós-processamento.

## Routers de oficina com RichAuto DSP A11

O CamCraft inclui o pós-processador dedicado `richauto.cps` para **RichAuto DSP A11**. Ele grava arquivos `.mmg` em unidades métricas. Os perfis de máquina Laguna e Grizzly ainda não são fornecidos; configure e verifique um arquivo de máquina para o seu router. O programa grblHAL acima não é um programa RichAuto.

O pós-processador RichAuto usa, por padrão, uma ferramenta por programa. Uma troca manual dentro de um programa exige a opção de pós-processador `ReadT`, um pendant configurado em Read T e um arquivo de máquina que declare trocas manuais de ferramenta. Siga estas práticas de preparação do comando, extraídas dos manuais públicos do operador do fabricante (OEM) do RichAuto DSP A11:

- **Formatação do pendrive (`FAT16` / `FAT32`) e nomes de arquivo `8.3`:** formate o pendrive USB como **`FAT32`** (ou `FAT16`; unidades de `2–8 GB` costumam ser as mais confiáveis — evite exFAT ou NTFS) e nomeie todos os arquivos estritamente no formato **`8.3`**, em ASCII maiúsculo e sem espaços (por exemplo, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copie programas com mais de algumas centenas de kilobytes do `U-Disk` para a memória interna do DSP (`512 MB`) antes de pressionar o botão de início, para que desconexões do USB não interrompam o movimento no meio do corte.
- **Verifique `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Defina **`AbsCntr = Off`** para que sejam usados centros de arco incrementais (`I`/`J`, de acordo com `G91.1`), em vez de `I`/`J` serem interpretados como coordenadas absolutas do centro, o que deforma arcos pequenos em círculos amplos.
  - Verifique `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` e `Ign G40` de acordo com a fiação do seu router antes de cortar o material.
- **Calibre o seu bloco de zeramento do eixo Z (`C.A.D Thickness`):** meça com um paquímetro a altura do bloco de zeramento de alumínio ou latão, em milímetros, e salve esse valor exato em **`MENU -> Machine Setup -> C.A.D Thickness`**. Movimente X e Y em modo manual (jog) até o canto frontal esquerdo da sua chapa (`G54` `(0, 0)`) e pressione **`XY→0`** para definir a origem de trabalho em X/Y. **`ORIGIN/OK`** retorna à origem de trabalho existente; não define a origem. Consulte o [manual OEM do RichAuto A11, seções 2.3 e 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Coloque o bloco apoiado sobre a superfície da chapa, sob a fresa (conecte a garra de aterramento, se necessário), e pressione **`ON/OFF + MENU`** para zerar Z automaticamente (ou faça o toque usando uma folha de papel como calibre e zere Z manualmente).
- **Use um arquivo `.mmg` por fresa ou broca com as configurações padrão do pós-processador.** Suprima no CamCraft as operações da outra ferramenta, selecione o pós-processador RichAuto DSP A11 e gere um arquivo de **ferramenta única** para cada ferramenta: `DRILL1.MMG` para `DR-0600` e depois `MILL1.MMG` para `EM-0600-4FL`. Verifique as configurações do programa e do pendant quanto à origem de trabalho e à distância de segurança pretendidas antes de um **corte em vazio** acima da peça. As condições para uma troca manual dentro de um mesmo programa estão descritas acima.

## Lista de verificação de capturas de tela

A captura da interface sem tela (headless) está disponível. As seguintes imagens do guia ainda precisam ser capturadas e verificadas:

- Caixa do material bruto (`200 × 160 × 12 mm`), modelo do suporte e origem `G54` no canto frontal esquerdo
- Rampa helicoidal de `2D Pocket1` e passes waterline concêntricos dentro do rebaixo central
- Trajetória de perímetro de `2D Contour1` mostrando as quatro pontes de fixação de `8 mm` no último passe
- Vista de remoção de material de `Simulate` + `Deviate` do suporte acabado com pontes de fixação

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

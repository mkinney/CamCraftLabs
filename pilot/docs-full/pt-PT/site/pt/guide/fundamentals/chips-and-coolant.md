+++
title = "Remoção de aparas e fluido de corte"
description = "Como retirar as aparas de cortes profundos e as definições de fluido de corte que o CamCraft escreve."
weight = 5
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

**As aparas têm de sair do corte.** Uma apara que fica num bolsão profundo ou numa ranhura é cortada de novo. Isso aquece a aresta, risca a superfície e pode encravar a ferramenta. O risco aumenta com a profundidade, com ranhuras estreitas (onde as aparas não têm para onde ir) e com materiais pegajosos.

**Bolsões e ranhuras profundos.** Faça o corte em passos de profundidade limitada, em vez de usar todo o comprimento da ranhura da ferramenta. Numa ranhura, as aparas só têm o canal do canelado para sair; por isso, use um corte mais leve, uma profundidade de corte menor ou uma ferramenta com menos canelados.

**Furação com picadas.** Num furo profundo, a broca faz uma retirada parcial ou total entre picadas, para que as aparas sejam removidas e o fluido de corte possa chegar à ponta. Um furo com uma profundidade superior a alguns diâmetros precisa geralmente disto.

**Ar, névoa ou inundação.** O fluido de corte por inundação arrefece e arrasta as aparas, e é adequado para aço e cortes profundos. A névoa é mais leve. Um jato de ar remove as aparas e evita o choque térmico que o fluido de corte intermitente causa no metal duro, uma escolha comum para alumínio e plásticos. O fluido de corte pelo interior da ferramenta é levado até à ponta num furo profundo.

## O que o CamCraft faz

- **Furação com picadas.** O campo **Cycle** da operação de broca oferece **Peck** para quebrar a apara e **Deep peck (full retract)** para a retirada total entre picadas, além dos ciclos de furação, roscagem e mandrilagem. **Peck depth** define o incremento. **Dwell at bottom** aplica-se aos ciclos que o suportam.
- **Stepdown** limita a profundidade por nível em bolsões e ranhuras.
- **Coolant** é uma escolha feita por operação: **Off**, **Flood**, **Mist**, **Air** ou **Through tool**. O pós-processador ativa o código próprio da máquina para a operação. **Air** é um jato de ar que remove as aparas sem usar líquido. Uma opção para a qual a máquina não declara nenhum código, como ar numa máquina cujo ficheiro não inclui uma opção de ar, ou fluido de corte pelo interior da ferramenta numa máquina sem esse recurso, bloqueia o pós-processamento, com uma mensagem que indica a opção pelo nome, em vez de ser escrita por suposição. Os modos de fluido de corte são declarados pelo ficheiro da máquina; consulte [Tipos de máquina](@/guide/check-and-post/machines.md). Uma máquina cujo único fluido de corte é o ar inicia as novas operações em **Air**.
- **A predefinição vem da máquina.** Uma nova operação começa com o fluido de corte que o ficheiro da máquina declara como predefinido. As routers Grbl, grblHAL, TinyG e Sienci AltMill iniciam as novas operações em **Off**: a maioria das routers de passatempo não tem fluido de corte por inundação, e o respetivo pino M8 muitas vezes não tem cablagem ligada ou aciona outra coisa. Flood e Mist continuam disponíveis para uma router que os tenha. Um ficheiro de máquina que não declara uma predefinição inicia as novas operações em **Flood**, ou no seu primeiro fluido de corte quando não declara a inundação. Uma operação mantém o fluido de corte que tem guardado, pelo que um documento existente é pós-processado como antes.
- **Um documento mantém a sua própria cópia da máquina.** Um documento guardado antes de esta predefinição existir continua a iniciar as novas operações em **Flood**. Escolha novamente a máquina no seletor de máquinas para obter a predefinição dela.

O CamCraft não modela as aparas, pelo que não pode avisar que uma ranhura vai entupir. Observe com atenção o primeiro corte.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).

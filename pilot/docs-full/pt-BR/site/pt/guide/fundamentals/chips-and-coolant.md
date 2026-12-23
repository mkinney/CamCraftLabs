+++
title = "Remoção de cavacos e fluido de corte"
description = "Como tirar os cavacos de cortes profundos e as configurações de fluido de corte que o CamCraft grava."
weight = 5
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Os princípios

**Os cavacos precisam sair do corte.** Um cavaco que fica em um bolsão profundo ou em uma ranhura é cortado de novo. Isso aquece a aresta, risca a superfície e pode travar a ferramenta. O risco aumenta com a profundidade, com ranhuras estreitas (onde os cavacos não têm para onde ir) e com materiais pegajosos.

**Bolsões e ranhuras profundos.** Faça o corte em etapas de profundidade limitada, em vez de usar todo o comprimento dos canais. Em uma ranhura, os cavacos só têm o canal da ferramenta para escapar; por isso, use um corte mais leve, uma profundidade de corte menor ou uma ferramenta com menos canais.

**Perfuração profunda com quebra de cavacos.** Em um furo profundo, a broca faz uma retirada parcial ou total entre as picadas, para que os cavacos sejam removidos e o fluido de corte possa chegar à ponta. Um furo com profundidade maior que alguns diâmetros geralmente precisa disso.

**Ar, névoa ou jorro.** O fluido de corte em jorro refrigera e arrasta os cavacos, e é adequado para aço e cortes profundos. A névoa é mais leve. Um jato de ar remove os cavacos e evita o choque térmico causado no metal duro pela refrigeração intermitente, uma escolha comum para alumínio e plásticos. O fluido de corte pelo interior da ferramenta é levado até a ponta em um furo profundo.

## O que o CamCraft faz

- **Perfuração profunda com quebra de cavacos.** O campo **Cycle** da operação com broca oferece **Peck** para quebrar o cavaco e **Deep peck (full retract)** para a retirada total entre as picadas, além dos ciclos de furação, rosqueamento e mandrilamento. **Peck depth** define o incremento. **Dwell at bottom** se aplica aos ciclos que oferecem suporte a essa opção.
- **Stepdown** limita a profundidade por nível em bolsões e ranhuras.
- **Coolant** é uma escolha feita por operação: **Off**, **Flood**, **Mist**, **Air** ou **Through tool**. O pós-processador ativa o código próprio da máquina para a operação. **Air** é um jato de ar que remove os cavacos sem usar líquido. Uma opção para a qual a máquina não informa nenhum código, como ar em uma máquina sem entrada para ar, ou fluido de corte pelo interior da ferramenta em uma máquina sem esse recurso, bloqueia o pós-processamento, com uma mensagem que cita a opção pelo nome, em vez de ser gravada por suposição. Os modos de fluido de corte são declarados pelo arquivo da máquina; consulte [Tipos de máquina](@/guide/check-and-post/machines.md). Uma máquina cujo único fluido de corte é o ar inicia as novas operações em **Air**.
- **O padrão vem da máquina.** Uma nova operação começa com o fluido de corte que o arquivo da máquina informa como padrão. As fresadoras router Grbl, grblHAL, TinyG e Sienci AltMill iniciam as novas operações em **Off**: a maioria das routers de hobby não tem fluido de corte em jorro, e o pino M8 delas muitas vezes está sem fiação conectada ou aciona outra coisa. Flood e Mist continuam disponíveis para uma router que os tenha. Um arquivo de máquina que não informa um padrão inicia as novas operações em **Flood**, ou no seu primeiro fluido de corte quando não informa o jorro. Uma operação mantém o fluido de corte que tem armazenado; portanto, um documento existente é pós-processado como antes.
- **Um documento mantém sua própria cópia da máquina.** Um documento salvo antes de esse padrão existir continua iniciando as novas operações em **Flood**. Escolha a máquina novamente no seletor de máquinas para obter o padrão dela.

O CamCraft não modela os cavacos; portanto, não pode avisar que uma ranhura vai entupir. Observe com atenção o primeiro corte.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

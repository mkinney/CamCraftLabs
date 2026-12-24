> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operação de sonda: onde cada pós guarda o resultado

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

A operação de sonda toca a peça com um apalpador de contato e a mede. Nos modos **Bore** e **Boss**, ela mede o centro do elemento em X e Y e também o erro de diâmetro em X e Y: a largura medida menos o diâmetro nominal, na unidade do programa (mm ou polegada). Um erro positivo significa que o elemento é maior que o nominal; um erro negativo, que ele é menor.

O programa guarda cada valor em um parâmetro do comando. A tabela indica os parâmetros de cada pós. Em um furo ou em uma saliência, os desvios do centro são os dois primeiros parâmetros (X e depois Y), e os erros de diâmetro são os dois seguintes.

| Pós-processamento | Desvio do centro X, Y | Erro de diâmetro X, Y | Onde você lê os valores |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Uma linha `DEBUG` para cada valor, sem parada |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Uma linha `DEBUG` para cada valor, sem parada |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Somente medição: a parada `#3006` indica os nomes deles |
| Haas | `#190`, `#191` | `#192`, `#193` | Somente medição: a parada `#3006` indica os nomes deles |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Somente medição: a parada `#3006` indica os nomes deles |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Somente medição: a parada `#3006` indica os nomes deles |
| Mazak | `#190`, `#191` | `#192`, `#193` | Somente medição: o comentário de parada antes de `M00` indica os nomes deles |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Somente medição: o `MSG` antes de `M0` indica os nomes deles |

- No pós Haas, o primeiro parâmetro é a opção do pós `probeResultVar` (190 quando ela não está definida). Os erros de diâmetro vêm depois dos desvios: com `probeResultVar` 500, eles são `#502` e `#503`. Um valor que cairia fora das variáveis comuns (`#100`-`#199`, `#500`-`#999`) ou em uma variável de disparo é recusado quando você pós-processa.
- Os comandos no estilo Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) e o Siemens 840D só mostram uma mensagem com uma parada. Quando a operação define um deslocamento de ponto zero, o programa não para para mostrar os valores: leia os parâmetros na página de variáveis do comando.
- O erro de diâmetro é apenas informado. Ele não tem teste de tolerância e não altera um deslocamento de ponto zero nem uma compensação de ferramenta.
- Uma ranhura ou um retângulo medido em apenas um eixo tem somente um desvio e um erro de diâmetro: em uma ranhura em Y, eles são `#190` e `#191`.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).

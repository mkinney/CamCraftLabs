> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Operação de sonda: onde cada pós-processador guarda o resultado

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

A operação de sonda toca na peça com um apalpador de contacto e mede-a. Nos modos **Bore** e **Boss**, mede o centro do elemento em X e Y e também o erro de diâmetro em X e Y: a largura medida menos o diâmetro nominal, na unidade do programa (mm ou polegada). Um erro positivo significa que o elemento é maior do que o nominal; um erro negativo, que é menor.

O programa guarda cada valor num parâmetro do comando. A tabela indica os parâmetros de cada pós-processador. Num furo ou numa saliência, os desvios do centro são os dois primeiros parâmetros (X e depois Y) e os erros de diâmetro são os dois seguintes.

| Pós-processamento | Desvio do centro X, Y | Erro de diâmetro X, Y | Onde ler os valores |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | Uma linha `DEBUG` para cada valor, sem paragem |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | Uma linha `DEBUG` para cada valor, sem paragem |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Apenas medição: a paragem `#3006` indica os respetivos nomes |
| Haas | `#190`, `#191` | `#192`, `#193` | Apenas medição: a paragem `#3006` indica os respetivos nomes |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Apenas medição: a paragem `#3006` indica os respetivos nomes |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Apenas medição: a paragem `#3006` indica os respetivos nomes |
| Mazak | `#190`, `#191` | `#192`, `#193` | Apenas medição: o comentário de paragem antes de `M00` indica os respetivos nomes |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Apenas medição: o `MSG` antes de `M0` indica os respetivos nomes |

- No pós-processador Haas, o primeiro parâmetro é a opção do pós-processador `probeResultVar` (190 quando não está definida). Os erros de diâmetro vêm a seguir aos desvios: com `probeResultVar` 500, são `#502` e `#503`. Um valor que fosse parar fora das variáveis comuns (`#100`-`#199`, `#500`-`#999`) ou numa variável de disparo é recusado no pós-processamento.
- Os comandos do tipo Fanuc (Fanuc, Haas, Doosan DNM, Mach4, Mazak) e o Siemens 840D só mostram uma mensagem com uma paragem. Quando a operação define uma deslocação do zero peça, o programa não para para mostrar os valores: leia os parâmetros na página de variáveis do comando.
- O erro de diâmetro é apenas comunicado. Não tem teste de tolerância e não altera uma deslocação do zero peça nem uma compensação da ferramenta (comprimento ou diâmetro).
- Uma ranhura ou um retângulo medido apenas num eixo tem só um desvio e um erro de diâmetro: numa ranhura em Y, são `#190` e `#191`.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28pt%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28pt%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).

+++
title = "Vindo de outro sistema CAM"
description = "O que pode trazer do seu sistema CAM atual para o CamCraft, como o trazer e o que tem de refazer."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O CamCraft lê os seus próprios formatos e formatos neutros. Não lê os ficheiros de biblioteca de ferramentas, os ficheiros de projeto nem os pós-processadores de nenhum outro sistema CAM, e nada aqui o pede. Traz uma peça e uma lista de ferramentas em formatos simples e recria o resto. Esta página explica esse processo, começando pelas ferramentas.

## Atualização para a 0.26.0

O CamCraft 0.26.0 guarda o formato de projeto **78**. Abre os projetos antigos suportados e converte-os ao carregar. As versões mais antigas, incluindo a 0.25.0, recusam um projeto guardado pela 0.26.0. Guarde uma cópia mais antiga se outra pessoa ainda precisar de uma versão mais antiga. Esta alteração de formato inclui o significado da largura de corda do Deburr, a ordem de criação das preparações e as reservas de ferramentas armazenadas.

Gere novamente cada operação de **part-off** antes de pós-processar um projeto antigo. A largura do corte fica agora inteiramente do lado da barra em relação ao plano de separação; uma trajetória anterior em cache não pode ser pós-processada enquanto não for gerada novamente.

Versões posteriores alteraram novamente o formato de projeto. As notas de versão indicam cada alteração, e um CamCraft mais antigo recusa um projeto mais recente.

Para um ficheiro **STEP** sem unidade de comprimento, a aplicação de secretária pergunta se o modelo foi desenhado em **millimetres** (milímetros) ou em **inches** (polegadas). Escolha a unidade pretendida; Cancel não importa nada. O CamCraft já não pressupõe milímetros. As importações através de MCP e de script têm de indicar `units` (`"mm"` ou `"in"`). Consulte [Unidades e coordenadas](@/guide/reference/units-and-coordinates.md#imported-models) para ver as regras de unidades existentes e os limites para porta-ferramentas e dispositivos de fixação da peça.

## Ferramentas

O percurso é este: exporte a lista de ferramentas do seu sistema CAM atual num formato neutro (a maioria dos sistemas consegue escrever uma lista de ferramentas em CSV ou em folha de cálculo), faça corresponder as colunas aos campos de ferramenta do CamCraft, escreva um ficheiro de biblioteca de ferramentas do CamCraft e importe-o.

Uma tabela de ferramentas do Tormach PathPilot (`.csv`) ou uma tabela do Hurco WinMax (`.TCM`) não precisa de um ficheiro desses: o CamCraft importa-a diretamente. Consulte [Tabelas de ferramentas da máquina](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### O ficheiro de biblioteca de ferramentas

Uma biblioteca de ferramentas é um ficheiro JSON no formato `camcraft-tools` próprio do CamCraft, versão 1. A aplicação sugere a extensão `.camtools`; um nome `.json` também funciona. Tem este aspeto:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` tem de ser exatamente como é mostrado. `version` é 1 para este formato simples; o CamCraft lê as versões 1 a 11 (uma ferramenta com `max_chip_load` declarado torna o ficheiro de versão 11). `units` é opcional e, se estiver presente, tem de ser `"mm"`: todos os comprimentos no ficheiro são em milímetros, quaisquer que sejam as unidades que a aplicação apresenta. Converta para milímetros as folhas de ferramentas em polegadas antes de escrever o ficheiro.
- Cada ferramenta precisa de um `name` não vazio e único. Um nome repetido, uma definição em falta ou uma definição que não passe a verificação de consistência do CamCraft faz com que o ficheiro inteiro seja recusado, com indicação do nome em causa; nada é importado pela metade.
- Também é aceite uma lista simples de objetos `{name, definition}` sem o invólucro.

O `definition` de uma ferramenta contém estes campos. Todos os campos são obrigatórios, salvo se estiverem marcados como opcionais; use `0` quando um campo não se aplicar ao tipo de ferramenta:

| Campo | Significado |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, os tipos de torneamento `turning`, `groove`, `thread` e `form`, entre outros; para um tipo não indicado aqui, copie a palavra de uma exportação de uma ferramenta desse tipo (ver abaixo). |
| `diameter` | Diâmetro de corte, mm. Tem de ser superior a 0 e, no máximo, 500. |
| `corner_r` | Raio de canto, mm. `0` para uma fresa de topo reto; no máximo metade do diâmetro. |
| `tip_angle` | Ângulo de ponta incluído em graus, lido pelas brocas (por exemplo, `118`). Opcional; a predefinição é `0`. |
| `pitch` | Passo da rosca em mm por rotação, lido pelos machos de roscar. Opcional; a predefinição é `0`. |
| `flute_len` | Comprimento das ranhuras de corte, mm. |
| `shank_d`, `shank_len` | Diâmetro e comprimento do encabadouro, mm. |
| `holder_d`, `holder_len` | Diâmetro e comprimento do cilindro do porta-ferramenta, mm: o corpo simples de porta-ferramenta que as verificações de colisão usam. |
| `material_group` | Etiqueta de texto do material a que se destinam as velocidades sugeridas. |
| `rpm`, `feed` | Velocidade de rotação (rpm) e avanço (mm/min) sugeridos. |

Os campos opcionais incluem `flutes` (o número de arestas de corte, lido pela sugestão de avanço por dente) e `number` (o número da ferramenta no comando; sem ele, uma ferramenta sai no pós-processamento com o número da sua posição na lista).

A forma mais rápida de ver todos os campos de um tipo de que precisa é adicionar uma ferramenta desse tipo na aplicação, executar **Export library...** na página **Tool library** e abrir o ficheiro; a exportação é um JSON formatado que pode ler e editar à mão.

### Um exemplo prático: de CSV para `camcraft-tools`

Suponha que a exportação da sua lista de ferramentas tem este aspeto (comprimentos em mm; os nomes das colunas são os que o seu sistema escrever, só tem de lhes definir a correspondência uma vez):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

O ficheiro correspondente do CamCraft contém as mesmas três ferramentas:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Repare no que a conversão teve de decidir. A coluna `stick_out` passou a ser `shank_len`; o tamanho do porta-ferramenta não está no CSV, pelo que o script coloca um cilindro de porta-ferramenta predefinido (aqui, 40 mm por 50 mm), que depois substitui pelos seus porta-ferramentas reais; `tip_angle` é o ângulo de ponta de uma broca, que o CSV não continha, pelo que o script indica 118 graus. Confira cada um destes elementos com a sua folha de ferramentas.

Um script curto faz a conversão. Este é em Python 3, sem pacotes adicionais:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Execute-o como `python convert.py tools.csv shop.camtools`. Se a sua folha de ferramentas estiver em polegadas, multiplique no script os comprimentos por 25.4 e os avanços (polegadas por minuto) por 25.4. Verifique o resultado do script importando-o: o CamCraft recusa um ficheiro que não compreende e indica a ferramenta e o campo com problema.

### Importar a biblioteca

Na página **Tool library**, escolha **Import library...** e selecione o ficheiro. Ao lado do botão, uma opção de modo indica o que fazer com os nomes que o documento já tem:

- **Add (rename duplicates)**: nunca substitui. Uma ferramenta idêntica a uma que já tem é ignorada; uma ferramenta com o mesmo nome, mas diferente, entra com um novo nome, como `Name (2)`.
- **Update same-named**: uma ferramenta com o mesmo nome recebe a definição do ficheiro no próprio lugar, mantendo o seu número de ferramenta, de modo que as operações que a usam continuam associadas e aparecem como desatualizadas até as gerar novamente. Os nomes que o documento não tem são adicionados.
- **Replace library**: o ficheiro passa a ser o conjunto completo de ferramentas do documento. As ferramentas que o ficheiro não tem são removidas; se uma operação usar uma delas, a importação inteira é recusada e nada é alterado.

A importação comunica o que fez (adicionadas, com nome alterado, ignoradas, atualizadas e, no caso de Replace, removidas), e cada importação é um único passo de anulação. A mesma importação está disponível num script como `cam.importTools(path, "add" | "update" | "replace")`, e `cam.exportTools(path)` escreve as ferramentas do documento de volta para um ficheiro de biblioteca, o que também é uma cópia de segurança prática. Execute um script com `camcraft-cli script`; os comandos disponíveis estão indicados em `assets/scripts/cam.d.ts`.

### Porta-ferramentas

Uma ferramenta começa com o cilindro simples de porta-ferramenta definido por `holder_d` e `holder_len`. Uma ferramenta também pode ter um perfil de porta-ferramenta desenhado ou um modelo de porta-ferramenta posicionado, definido na secção Body do editor de ferramentas (**Import body...**). Um ficheiro de biblioteca contém esses corpos sob uma chave `body` e importa-os por predefinição (`holders` é true em `cam.importTools`; passe `false` para os deixar de fora, e o resumo conta então os porta-ferramentas deixados de fora). Um modelo de porta-ferramenta importado de um ficheiro STEP de um fornecedor segue as mesmas verificações de unidade e de posicionamento descritas no [guia de dispositivos de fixação da peça de fornecedores](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Verifique antes do corte

Depois de importar, compare algumas ferramentas com a sua folha de ferramentas: diâmetro, comprimento da ranhura, comprimento em balanço e número da ferramenta. Os números de ferramenta são o mais importante. Uma ferramenta sem `number` sai no pós-processamento com o número da sua posição na lista, e o CamCraft recusa-se a pós-processar um programa no qual duas ferramentas sairiam com o mesmo número.

## Modelos

Traga a peça com **File > Model**. STEP é o formato preferido; também são aceites grelhas STL e OBJ. O modelo é armazenado em milímetros. Um ficheiro STEP que declare polegadas é lido em polegadas e apresentado em milímetros, por isso confira uma cota conhecida com o seu desenho: se estiver errada por um fator de 25.4, corrija o ficheiro antes de continuar.

Um modelo STEP é transformado numa grelha de triângulos. O limite dessa grelha é o orçamento de facetas STEP, 30 milhões de triângulos por predefinição. Um modelo demasiado grande para o orçamento é importado reduzido, e o CamCraft indica com que precisão as suas superfícies estão aproximadas: as verificações em relação a ele são mais rigorosas, e as operações num modelo demasiado grosseiro para ser verificado são recusadas no pós-processamento. Para resolver isso, importe-o novamente com um orçamento maior: defina **STEP facet budget (next import)** na página do modelo antes de importar, ou passe o valor a partir de um script, `cam.import(path, name, facetBudget)`. Em qualquer dos casos, é aceite um valor de 1 000 a 60 000 000.

## Máquinas e pós-processadores

Escolha em **Setup** a máquina e o pós-processador integrados mais próximos da sua máquina; consulte [Preparações](@/guide/set-up/setups.md) e [Pós-processamento](@/guide/check-and-post/posting.md). O CamCraft fornece ficheiros de máquina (`.mch`) para fresadoras genéricas, um torno e um centro de torneamento e fresagem (um torno com ferramentas acionadas), e para várias máquinas Tormach e outras, bem como pós-processadores (scripts `.cps`) para Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera e Fanuc Lathe. Para uma máquina que não tenha nenhum, o guia do colaborador [Machine onboarding](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) explica o que um ficheiro de máquina regista e de onde vêm os seus dados.

O pós-processador do seu sistema atual não é reaproveitado, e a respetiva saída não deve ser copiada. Recrie a máquina num ficheiro `.mch` a partir do manual da sua própria máquina e utilize ou escreva um pós-processador do CamCraft. Nada é importado dos ficheiros de máquina ou de pós-processador de outro sistema.

O primeiro programa que o CamCraft pós-processa para uma máquina é validado como em qualquer pós-processador novo: leia o código G, faça um ensaio em vazio com o fuso desligado e Z subido, e execute-o bloco a bloco antes de efetuar qualquer corte. Passar nas verificações do CamCraft não é um certificado de que a sua máquina é segura.

## Conceitos

O seu sistema atual tem nomes próprios para estes conceitos; os do CamCraft são:

| Ideia | No CamCraft |
|---|---|
| Uma fixação e orientação da peça | Uma **preparação**, com máquina e pós-processador próprios, se quiser |
| O sistema de coordenadas da peça | O **deslocamento de ponto zero** da preparação, definido em **Setup > Origin** |
| A matéria-prima | **Stock**, que pode vir de uma preparação anterior |
| Uma etapa de corte | Uma **operation**, na lista da preparação |
| Uma ferramenta de corte | Uma **tool** na biblioteca de ferramentas, com um número no comando |
| O gerador do ficheiro NC | Um **pós-processador** (`.cps`), executado com os dados `.mch` da máquina |

O CamCraft recusa-se a pós-processar quando não consegue demonstrar que um programa é seguro em relação ao modelo, à matéria-prima, aos dispositivos de fixação da peça e aos dados da máquina que conhece. Isto pode parecer mais rigoroso do que aquilo a que está habituado; consulte [Quando o CamCraft recusa](@/guide/reference/refusals.md).

## O que não é migrado

As trajetórias do utensílio e os programas NC existentes não são importados. As operações são geradas novamente no CamCraft a partir da peça, e o programa é pós-processado outra vez. Os avanços, as velocidades e todos os parâmetros das operações são introduzidos novamente; mantenha a sua antiga folha de preparação ao lado do ecrã enquanto o faz. As máquinas e os pós-processadores são recriados conforme descrito acima.

## Lista de verificação para o primeiro trabalho

1. Instale e verifique a aplicação ([Instalação](@/guide/getting-started/install.md), [Primeira execução](@/guide/getting-started/first-run.md)).
2. Importe a sua lista de ferramentas e compare-a com a sua folha de ferramentas.
3. Importe a peça e verifique uma cota, incluindo a respetiva unidade.
4. Defina a máquina, o pós-processador, a matéria-prima e o deslocamento de ponto zero ([Preparações](@/guide/set-up/setups.md)).
5. Adicione as operações e gere-as; leia os diagnósticos.
6. Faça o pós-processamento ([Pós-processamento](@/guide/check-and-post/posting.md)). Uma recusa é um resultado, não uma falha: leia-a ([Recusas](@/guide/reference/refusals.md)).
7. Leia o código G. Faça um ensaio em vazio com o fuso desligado e Z subido e, em seguida, execute bloco a bloco no comando antes de cortar material.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).

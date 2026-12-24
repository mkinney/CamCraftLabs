+++
title = "Contribuir com agentes de IA"
description = "Primeiros passos com o Claude Code no CamCraft, o percurso da issue até ao merge e o que aprendemos ao executar agentes em várias máquinas."
weight = 5
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

A maioria das alterações ao CamCraft é escrita por agentes de programação de IA (Claude Code, Codex e outros) que quem contribui executa nas suas próprias máquinas. Esta página trata do lado prático: como começar, como o trabalho passa de uma issue até à `main` e as armadilhas que encontrámos. As regras propriamente ditas estão no [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); quando esta página e o `AGENTS.md` divergirem, é o `AGENTS.md` que está certo.

As dúvidas e a coordenação são tratadas no [Discord do CamCraft](https://discord.gg/bBWjkAgX5).

## A sua primeira hora

1. **Diga olá** no [Discord do CamCraft](https://discord.gg/bBWjkAgX5): que máquina CNC tem e em que gostaria de trabalhar.
2. **Aquilo de que precisa:**
   - uma conta no GitHub e o [GitHub CLI](https://cli.github.com/) com sessão iniciada (`gh auth login`) - os agentes utilizam-no para ler issues e abrir PRs;
   - [Rust](https://rustup.rs/) estável e `git`; no Linux, a compilação da interface gráfica também precisa de `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` e `libx11-dev` (nomes em Debian/Ubuntu);
   - um agente de programação de IA. O Claude Code precisa de um plano Claude pago ou de créditos de API; um plano Pro é suficiente para começar, e uma utilização mais intensa pede um plano Max. Outros agentes (Codex e semelhantes) também funcionam - leem o mesmo `AGENTS.md`;
   - espaço livre em disco: cerca de 30 GB para começar, e mais por cada worktree adicional (ver abaixo).
3. **Faça o fork, clone e compile:** faça um fork de `NeoTech/Camcraft` no GitHub, clone o seu fork, adicione o original como `upstream` e depois veja-o a funcionar:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   A primeira compilação demora algum tempo; as seguintes são rápidas. A skill `/fork-sync` mantém a `main` e os ficheiros de processo do seu fork alinhados com o projeto.
4. **Encontre uma primeira issue:** bugs abertos, que ninguém reservou e com uma etiqueta de esforço pequeno - [bugs P3/P7, esforço baixo ou médio](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Leia a issue e os respetivos comentários e depois reserve-a com um comentário.
5. **Peça ao seu agente para o fazer:** no Claude Code, `/work-issue <number>` executa todo o percurso abaixo. Leia o PR em rascunho criado pelo agente antes de o marcar como pronto.

## Primeiros passos com o Claude Code

1. Instale o [Claude Code](https://claude.com/claude-code) e um toolchain Rust estável e, em seguida, faça o fork e clone o repositório.
2. Inicie o Claude Code no clone. Ele lê o `AGENTS.md` automaticamente, e as skills do projeto em `.claude/skills/` estão disponíveis como comandos de barra:
   - `/work-issue` - reservar uma issue, criar um ramo a partir da `main` mais recente, corrigi-la com um teste que fixa o comportamento, executar o gate rápido e abrir um PR em rascunho.
   - `/gh-issues` - ler, registar e atualizar issues da forma que o projeto espera.
   - `/gate` - executar um nível do gate de testes.
3. Opcional: o CamCraft tem um servidor MCP (`camcraft-cli mcp`), pelo que um agente pode operar um documento CAM sem interface gráfica para reproduzir um bug ou verificar um resultado ([IA e automatização](@/guide/automate/ai.md)).

Uma boa primeira tarefa é uma issue `P3` ou `P7` com `effort:low` ou `effort:medium`. Os bugs (`P1`-`P3`) são sempre os mais bem-vindos.

## Da issue até à `main`

1. **Veja primeiro o que está aberto.** Antes de começar, procure a mesma alteração nos PRs e issues abertos: outro número para o mesmo bug ou um PR que altere os mesmos ficheiros (`gh pr list --state open --json number,title,files`). Se alguém já a tiver, comente lá em vez de começar uma segunda cópia - não é possível integrar dois PRs para uma mesma alteração.
2. **Escolha e reserve.** As issues abertas são a lista de trabalho, ordenada por prioridade (`P1` primeiro; `P?` está em pausa, não lhe mexa). Reserve uma issue com o comentário `claimed: <who> · <plan>` - um comentário vale como reserva. Leia primeiro os comentários: uma reserva ativa de outra pessoa significa que a issue está ocupada.
3. **Crie o ramo a partir da `main` mais recente**, uma issue por ramo, idealmente um git worktree por issue.
4. **Corrija com um teste que fixa o comportamento** - um teste que falha antes da correção e passa depois dela. Execute o gate rápido: `cargo xtask gate quick --base main`.
5. **Abra um PR em rascunho.** A descrição é verificada pelos revisores, por isso inclua tudo logo à primeira:
   - o que mudou, as leituras (números, antes e depois), os nomes dos testes que fixam o comportamento e o que *não* foi exercitado;
   - `Changelog:` com uma linha (ou `none` para documentação/testes);
   - `Fixes #N` (ou `Refs #N` para trabalho parcial);
   - `Process change: yes` se mexeu num ficheiro de processo (`AGENTS.md`, `.claude/`, `xtask/`, os scripts do gate);
   - **capturas de ecrã de antes/depois** para qualquer alteração visível na interface, como imagens num ramo do seu fork que contenha apenas imagens (nunca no próprio ramo do PR);
   - uma justificação para qualquer novo binário de teste de nível superior (ou adicione o teste a um conjunto de testes existente).
6. **Marque-o como pronto** quando o gate estiver verde e a descrição estiver completa.
7. **Revisão.** Os revisores do projeto verificam-no: compilam-no já integrado com a `main`, executam os testes que ele afeta e analisam-no à luz das regras do projeto. As alterações que podem afetar o código G pós-processado, a deteção de colisão, a simulação ou a geometria passam por uma revisão de segurança mais aprofundada. As observações chegam como um comentário no PR; corrija-as no mesmo ramo com um push normal (nunca faça force push).
8. **Merge.** Quando a revisão não tiver pendências, os responsáveis pela manutenção fazem o merge. Se a `main` tiver avançado e o seu PR tiver conflitos, faça o merge da `main` no seu ramo quando lho pedirem - não tem de acompanhar todos os merges.

**Uma série começa pela sua estrutura.** Se uma funcionalidade precisar de vários PRs empilhados, abra primeiro o primeiro deles e indique que ele inicia uma série. Quando ele define uma estrutura sobre a qual os outros assentam (um tipo, um formato de ficheiro, uma API, um campo do ficheiro de projeto), passa por uma revisão de design antes de as partes seguintes entrarem - fica mais barato do que refazer cinco PRs.

A falta de documentação (capturas de ecrã, `Process change:`, `Changelog:`) é o motivo mais comum para uma segunda ronda de revisão. Dez segundos dedicados à descrição poupam uma hora de nova revisão.

## Dicas e armadilhas

- **Disco.** Cada worktree tem o seu próprio `target/`: 10-25 GB para uma compilação normal e 150-200 GB depois de as tarefas pesadas em modo release terem sido executadas nele. Remova o worktree depois do merge do respetivo PR (`git worktree remove`) e esteja atento ao espaço livre se executar vários agentes.
- **Cache de compilação.** O [sccache](https://github.com/mozilla/sccache) torna barata a criação de um novo worktree: o `cargo xtask gate` utiliza-o automaticamente quando está no `PATH`. Nunca defina `CARGO_TARGET_DIR` (quebra a cache entre worktrees e mistura crates entre compilações simultâneas). Se as compilações ficarem paradas, um servidor do sccache pode estar encravado: `sccache --stop-server` e compile novamente.
- **Um gate por checkout.** Não faça pull nem mude de ramo num checkout enquanto um gate estiver a ser executado nele; dê a cada tarefa simultânea o seu próprio worktree.
- **Comandos demorados.** As compilações e os gates demoram minutos. Execute-os em segundo plano (ou num subagente) em vez de bloquear a sessão.
- **Falhas que não são suas.** Se um teste pesado falhar, verifique-o primeiro na `main` sem as suas alterações: uma falha que também ocorre na `main` não impede o seu PR.
- **Windows.** O repositório fixa os fins de linha em LF (`.gitattributes`). Os testes de interface com GPU podem ser instáveis em portáteis com GPU híbrida (duas placas gráficas).
- **macOS.** O volume APFS predefinido não distingue maiúsculas de minúsculas: os testes que criam ficheiros cujos nomes diferem apenas em maiúsculas e minúsculas comportam-se de forma diferente nele.

## Mais do que um computador

Os agentes escalam bem por várias máquinas se cada uma executar o seu próprio pequeno conjunto de tarefas:

- **Uma fila por máquina.** Um ficheiro de texto com tarefas (`work N`, `review N`, `fixup N`) e um número máximo de tarefas simultâneas; um ciclo inicia a tarefa seguinte quando fica livre uma vaga. Uma sessão coordenadora abastece as filas através de SSH.
- **Um worktree e um `target/` por tarefa.** Os diretórios de compilação partilhados corrompem-se uns aos outros.
- **Evite trabalho duplicado.** Antes de colocar em fila uma revisão ou uma correção, verifique se nenhuma outra máquina já está a executar uma para o mesmo PR e commit. Dois revisores no mesmo worktree substituem o trabalho um do outro.
- **Adeque a tarefa à máquina.** Os PR grandes (gates com 1,000+ (mil ou mais) passos de teste) devem ficar nas máquinas mais rápidas; as revisões pequenas correm em qualquer uma.
- **Doseie o consumo das subscrições.** Atribua a cada plano de IA um orçamento semanal e distribua-o ao longo da semana, para que um dia cheio não o esgote; envie o trabalho barato (triagem, varrimentos de issues, pesquisa) para modelos mais baratos.

## Utilização de subagentes

- Deixe que os **subagentes** executem os gates, as revisões e as pesquisas enquanto a sessão principal continua a planear; os resultados regressam sob a forma de um breve resumo.
- **Nunca reveja a sua própria alteração** com o agente que a escreveu - um revisor independente encontra o que o contexto do autor esconde.
- Utilize o **modelo mais forte para o trabalho da categoria de segurança** (trajetórias do utensílio, pós-processadores, simulação, geometria) e modelos mais baratos para as verificações da parte burocrática e a triagem.
- Mantenha específicas as instruções aos subagentes: o número da issue ou do PR, o que verificar e o que não alterar.

## Não programa? Formas de ajudar sem um agente

### As issues são o backlog

Cada item de trabalho do CamCraft é uma [issue do GitHub](https://github.com/NeoTech/Camcraft/issues) aberta: bugs, funcionalidades, pesquisa, documentação. Não existe um roadmap separado. Isto significa que é na lista de issues que a ajuda tem efeito, mesmo sem escrever código:

- **Leia e comente.** "Também vejo isto, em <machine>, na versão X" ou um modelo que mostre o problema torna uma issue mais fácil de corrigir e fá-la subir na prioridade.
- **Registe boas issues.** Utilize os modelos de formulário (bug, trajetória do utensílio, UI/UX, funcionalidade). Um bom relato de bug contém: o que fez, o que aconteceu, o que esperava, a versão do CamCraft, a sua máquina e o seu controlador, e o ficheiro de projeto (`.cc`) ou o modelo, se o puder partilhar. Um problema por issue.
- **Verifique as correções.** Quando uma issue disser "fixed in PR #N" (corrigido no PR), experimentar a correção na sua máquina e comentar o resultado é uma ajuda a sério.

### Contribua com projetos de peças

As peças de teste são valiosas: formas reais encontram bugs reais. Se projeta peças (no SolidCraft ou em qualquer CAD):

- Partilhe modelos **seus**, ou cuja licença o permita, juntamente com a issue na qual mostram um problema (anexe um STEP, ou o projeto `.cc` com o modelo).
- Uma peça que "devia ser fácil, mas o CamCraft recusa ou faz o corte de forma errada" é do melhor tipo. Diga o que esperava que acontecesse.
- Não carregue ficheiros CAD de fornecedores nem modelos transferidos cuja licença proíba a partilha; em vez disso, descreva a forma.

## Tenho uma máquina CNC - como a ponho a funcionar no CamCraft?

1. **Verifique o que já existe.** O CamCraft inclui ficheiros de máquina em [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) e pós-processadores (dialetos de código G) em [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak e outros. Se o dialeto do seu controlador lá estiver, escolha um ficheiro de máquina semelhante e defina o curso da sua máquina - pode começar hoje mesmo.
2. **Se a sua máquina CNC não constar da lista**, abra uma issue (ou pergunte no Discord) com o título `Machine: <make model>`, indicando:
   - o controlador e a respetiva versão (por exemplo "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - o curso em X, Y e Z, e se é em polegadas ou mm;
   - a gama de velocidade de rotação do mandril, se há trocador de ferramentas ou troca manual, fluido de corte, apalpador;
   - que deslocações do zero peça utiliza (G54...);
   - um programa curto que se sabe que o controlador aceita, escrito à mão por si ou retirado do manual do controlador.
3. **O primeiro corte é um corte em vazio.** Execute cada programa novo acima da peça (ou no simulador do controlador) antes de fazer o corte em metal ou madeira, e comunique o que o controlador fez - alarmes, a linha em que parou, qualquer coisa inesperada.

## Sala limpa (clean room): o que podemos e o que não podemos utilizar

O CamCraft é um projeto de sala limpa (clean room): é construído apenas a partir de normas públicas, manuais de controladores e de máquinas, conhecimentos gerais de maquinagem e os nossos próprios testes - nunca a partir do código ou do resultado de outro produto CAM. Isto mantém o projeto livre para utilizar e partilhar. Na prática:

- **São bem-vindos:** os seus próprios modelos e ficheiros de projeto; programas que escreveu à mão; manuais de controladores e de máquinas; referências públicas de código G (RS-274, ISO 6983); medições e fotografias da sua própria máquina.
- **Por favor, não envie:** código G ou pós-processadores produzidos por outro programa CAM (por exemplo Fusion 360 ou HSMWorks), as respetivas bibliotecas de ferramentas, capturas de ecrã das suas caixas de diálogo ou texto copiado da sua ajuda. Nem mesmo como exemplo de "é assim que devia ficar" o podemos ler. Em vez disso, descreva pelas suas próprias palavras o comportamento que pretende.

## O seu agente ajuda em mais do que código

Pergunte-lhe, em linguagem simples, sempre que algo estiver a atrapalhar:

- **Explicar um passo.** "O que é que este comentário de revisão me pede para fazer?", "O que significa este erro?", "Explica-me esta issue passo a passo."
- **Capturas de ecrã.** O agente pode recortar uma captura de ecrã para mostrar só a zona que importa, ou renderizar um painel do CamCraft sem interface gráfica através do harness de testes da UI - útil para as imagens de antes/depois que uma alteração da UI exige.
- **Redigir o texto.** Transformar o que viu num relato de bug claro, numa descrição de PR ou num comentário, com os pormenores que os revisores procuram.
- **Ler o manual por si.** Encontrar a parte do manual do seu controlador que importa, ou verificar linha a linha um programa curto em código G.
- **Verificar antes de enviar.** "A descrição do meu PR tem tudo o que os revisores querem?"

## Se algo não estiver claro

1. Pergunte primeiro ao seu agente - ele leu as regras do projeto.
2. Pergunte no [Discord do CamCraft](https://discord.gg/bBWjkAgX5). Nenhuma pergunta é pequena demais.
3. Se esta página ou o guia não estiver claro, isso é um bug: avise no Discord ou abra uma issue. Preferimos corrigir a documentação a perder um colaborador.

## Somos todos voluntários

Todos aqui dão o seu próprio tempo, e todos os contributos ajudam: um comentário, um teste na sua máquina, a correção de uma gralha, um modelo que mostre um bug, um PR. Tenha paciência - uma revisão pode demorar algumas horas ou um dia. Seja amável - presuma boa intenção, agradeça às pessoas e centre os comentários no trabalho, não na pessoa. Os novos colaboradores são sempre bem-vindos.

## Perguntas frequentes

**Não sei Rust. Ainda posso ajudar?** Sim. O agente escreve o código em Rust; o utilizador orienta-o, lê o que ele diz que fez e verifica se o resultado faz o que a issue pede. Muita da ajuda não exige código nenhum: testar uma compilação na sua máquina e no seu controlador reais, enviar um modelo e o código G que correu mal, confrontar um pós-processador com o manual do seu controlador, experimentar uma versão lançada e dizer o que o deixou confuso, ou melhorar o guia.

**O AGENTS.md é longo. Tenho de o ler?** Não - é o seu agente que o lê. Comece por "A sua primeira hora", acima. Quando uma revisão pedir algo, o comentário diz o quê e porquê.

**Tenho receio de estragar alguma coisa.** Não consegue estragar a `main`: todas as alterações passam por um PR, uma revisão e os testes, e nada chega a uma máquina sem isso. Um PR em rascunho que não dá em nada não custa nada; feche-o e tente outra issue.

**O meu agente seguiu na direção errada.** Interrompa-o, veja o que ele alterou (`git diff`) e, depois, volte a encaminhá-lo ou recomece num branch novo. Mantenha as issues pequenas: um bug, um PR.

**Quanto custa, e quanto tempo demora?** Uma pequena correção é, normalmente, uma sessão de agente e uma ou duas horas da sua atenção distribuídas ao longo de um dia (a revisão decorre enquanto faz outras coisas). No início, escolha issues `effort:low` ou `effort:medium`; são as que menos consomem do seu plano de IA.

**O meu computador é modesto ou lento.** Trabalhe numa issue de cada vez num único worktree, instale o sccache e remova os worktrees depois de os respetivos PR terem sido integrados (merge). Testar e comunicar problemas ajuda tanto como programar.

**Tenho uma máquina CNC, mas não tenho um ambiente de desenvolvimento.** Os proprietários de máquinas CNC estão entre os colaboradores mais úteis: os controladores reais detetam o que os testes não conseguem. Consulte "Tenho uma máquina CNC", acima, e diga no Discord o que tem; nós enviamos pequenos programas para verificar (faça sempre primeiro um corte em vazio ou um ensaio sem cortar material (dry run)).

**Sinto-me assoberbado. Por onde começo?** Diga olá no Discord e conte-nos o que tem e do que gosta. Alguém lhe indicará uma pequena tarefa. Todos os que contribuem aqui começaram com uma pequena issue.

## Onde conversar

- [Discord do CamCraft](https://discord.gg/bBWjkAgX5) - perguntas, máquinas para testes, coordenação.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft e SolidCraft, a dupla CAM e CAD de código aberto, com ligações para o site, o GitHub e o painel de estado de cada projeto.

Agradecemos ao guia do colaborador do SolidCraft, cujas ideias de "veja primeiro o que está aberto", "a funcionar em minutos" e "o primeiro PR de uma série" adaptámos aqui (Apache-2.0).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).

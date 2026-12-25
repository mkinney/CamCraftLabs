+++
title = "Como contribuir com agentes de IA"
description = "Primeiros passos com o Claude Code no CamCraft, o fluxo da issue ao merge e o que aprendemos executando agentes em várias máquinas."
weight = 5
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

A maior parte das alterações do CamCraft é escrita por agentes de programação de IA (Claude Code, Codex e outros) que os colaboradores executam em suas próprias máquinas. Esta página trata do lado prático: como começar, como o trabalho vai de uma issue até a `main` e as armadilhas que encontramos. As regras em si estão no [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); onde esta página e o `AGENTS.md` divergirem, o `AGENTS.md` é o que vale.

Dúvidas e coordenação ficam no [Discord do CamCraft](https://discord.gg/bBWjkAgX5).

## Sua primeira hora

1. **Diga olá** no [Discord do CamCraft](https://discord.gg/bBWjkAgX5): qual máquina CNC você tem e no que gostaria de trabalhar.
2. **Do que você precisa:**
   - uma conta no GitHub e o [GitHub CLI](https://cli.github.com/) com login feito (`gh auth login`) - os agentes o usam para ler issues e abrir PRs;
   - [Rust](https://rustup.rs/) estável e `git`; no Linux, a compilação da interface gráfica também precisa de `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` e `libx11-dev` (nomes no Debian/Ubuntu);
   - um agente de programação de IA. O Claude Code precisa de um plano Claude pago ou de créditos de API; um plano Pro é suficiente para começar, e um uso mais intenso pede um plano Max. Outros agentes (Codex e similares) também funcionam - eles leem o mesmo `AGENTS.md`;
   - espaço livre em disco: cerca de 30 GB para começar, e mais para cada worktree extra (veja abaixo).
3. **Faça o fork, clone e compile:** faça um fork de `NeoTech/Camcraft` no GitHub, clone o seu fork, adicione o original como `upstream` e então veja-o rodar:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   A primeira compilação demora um pouco; as seguintes são rápidas. A skill `/fork-sync` mantém a `main` e os arquivos de processo do seu fork em dia com o projeto.
4. **Encontre uma primeira issue:** bugs abertos, que ninguém assumiu e com uma etiqueta de esforço pequeno - [bugs P3/P7, esforço baixo ou médio](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Leia a issue e os comentários dela e então assuma-a com um comentário.
5. **Peça ao seu agente para fazer:** no Claude Code, `/work-issue <number>` executa todo o fluxo abaixo. Leia o PR em rascunho dele antes de marcá-lo como pronto.

## Primeiros passos com o Claude Code

1. Instale o [Claude Code](https://claude.com/claude-code) e um toolchain Rust estável, depois faça o fork e clone o repositório.
2. Inicie o Claude Code no clone. Ele lê o `AGENTS.md` automaticamente, e as skills do projeto em `.claude/skills/` ficam disponíveis como comandos de barra:
   - `/work-issue` - assumir uma issue, criar uma branch a partir da `main` mais recente, corrigi-la com um teste que fixa o comportamento, executar o gate rápido e abrir um PR em rascunho.
   - `/gh-issues` - ler, registrar e atualizar issues da forma que o projeto espera.
   - `/gate` - executar um nível do gate de testes.
3. Opcional: o CamCraft tem um servidor MCP (`camcraft-cli mcp`), de modo que um agente pode operar um documento CAM sem interface gráfica para reproduzir um bug ou conferir um resultado ([IA e automação](@/guide/automate/ai.md)).

Uma boa primeira tarefa é uma issue `P3` ou `P7` com `effort:low` ou `effort:medium`. Bugs (`P1`-`P3`) são sempre os mais bem-vindos.

## Da issue até a `main`

1. **Primeiro veja o que está aberto.** Antes de começar, procure nos PRs e issues abertos a mesma alteração: outro número para o mesmo bug ou um PR que altere os mesmos arquivos (`gh pr list --state open --json number,title,files`). Se alguém já estiver com ela, comente lá em vez de começar uma segunda cópia - não é possível integrar dois PRs para uma mesma alteração.
2. **Escolha e assuma.** As issues abertas são a lista de trabalho, ordenada por prioridade (`P1` primeiro; `P?` está pausada, não mexa nela). Assuma uma issue comentando `claimed: <who> · <plan>` - um comentário vale como reserva. Leia os comentários primeiro: se outra pessoa tiver uma reserva ativa, a issue já está ocupada.
3. **Crie a branch a partir da `main` mais recente**, uma issue por branch, de preferência um git worktree por issue.
4. **Corrija com um teste que fixa o comportamento** - um teste que falha antes da correção e passa depois dela. Execute o gate rápido: `cargo xtask gate quick --base main`.
5. **Abra um PR em rascunho.** A descrição é conferida pelos revisores, portanto inclua tudo já na primeira vez:
   - o que mudou, as leituras (números, antes e depois), os nomes dos testes que fixam o comportamento e o que *não* foi exercitado;
   - `Changelog:` com uma linha (ou `none` para documentação/testes);
   - `Fixes #N` (ou `Refs #N` para trabalho parcial);
   - `Process change: yes` se você mexeu em um arquivo de processo (`AGENTS.md`, `.claude/`, `xtask/`, os scripts de gate);
   - **capturas de tela de antes/depois** para qualquer alteração visível na interface, como imagens em uma branch do seu fork que contenha somente imagens (nunca na própria branch do PR);
   - uma justificativa para qualquer novo binário de teste de nível superior (ou adicione o teste a uma suíte existente).
6. **Marque-o como pronto** quando o gate estiver verde e a descrição estiver completa.
7. **Revisão.** Os revisores do projeto o conferem: eles o compilam já mesclado com a `main`, executam os testes que ele afeta e o analisam conforme as regras do projeto. Alterações que podem afetar o código G pós-processado, as colisões, a simulação ou a geometria passam por uma revisão de segurança mais aprofundada. Os apontamentos voltam como um comentário no PR; corrija-os na mesma branch com um push comum (nunca force push).
8. **Merge.** Quando a revisão estiver sem pendências, os mantenedores fazem o merge. Se a `main` avançou e seu PR tiver conflitos, faça o merge da `main` na sua branch quando pedirem - você não precisa acompanhar cada merge.

**Uma série começa pela sua estrutura.** Se uma funcionalidade precisar de vários PRs empilhados, abra primeiro o primeiro deles e diga que ele inicia uma série. Quando ele define uma estrutura sobre a qual os outros se apoiam (um tipo, um formato de arquivo, uma API, um campo do arquivo de projeto), ele passa por uma revisão de design antes que as partes seguintes entrem - sai mais barato do que refazer cinco PRs.

A falta de documentação (capturas de tela, `Process change:`, `Changelog:`) é o motivo mais comum para uma segunda rodada de revisão. Dez segundos na descrição poupam uma hora de nova revisão.

## Dicas e armadilhas

- **Disco.** Cada worktree tem seu próprio `target/`: 10-25 GB para uma compilação normal e 150-200 GB depois que as trilhas pesadas em modo release tiverem sido executadas nele. Remova o worktree depois do merge do PR dele (`git worktree remove`) e fique de olho no espaço livre se você executar vários agentes.
- **Cache de compilação.** O [sccache](https://github.com/mozilla/sccache) torna barato criar um novo worktree: `cargo xtask gate` o usa automaticamente quando ele está no `PATH`. Nunca defina `CARGO_TARGET_DIR` (isso quebra o cache entre worktrees e mistura crates entre compilações simultâneas). Se as compilações travarem, um servidor do sccache pode estar preso: `sccache --stop-server` e compile novamente.
- **Um gate por checkout.** Não faça pull nem troque de branch em um checkout enquanto um gate estiver sendo executado nele; dê a cada tarefa simultânea seu próprio worktree.
- **Comandos demorados.** Compilações e gates levam minutos. Execute-os em segundo plano (ou em um subagente) em vez de bloquear a sessão.
- **Falhas que não são suas.** Se um teste pesado falhar, verifique-o primeiro na `main` sem suas alterações: uma falha que também acontece na `main` não bloqueia o seu PR.
- **Windows.** O repositório fixa as terminações de linha em LF (`.gitattributes`). Testes de interface com GPU podem ser instáveis em notebooks com GPU híbrida (dois adaptadores gráficos).
- **macOS.** O volume APFS padrão não diferencia maiúsculas de minúsculas: testes que criam arquivos cujos nomes diferem apenas em maiúsculas e minúsculas se comportam de forma diferente nele.

## Mais de um computador

Os agentes escalam bem entre várias máquinas se cada uma executar seu próprio pequeno conjunto de tarefas:

- **Uma fila por máquina.** Um arquivo de texto com tarefas (`work N`, `review N`, `fixup N`) e um número máximo de tarefas simultâneas; um loop inicia a próxima tarefa quando uma vaga é liberada. Uma sessão coordenadora abastece as filas via SSH.
- **Um worktree e um `target/` por tarefa.** Diretórios de compilação compartilhados corrompem uns aos outros.
- **Evite trabalho duplicado.** Antes de colocar na fila uma revisão ou uma correção, verifique se nenhuma outra máquina já está executando uma para o mesmo PR e commit. Dois revisores no mesmo worktree sobrescrevem o trabalho um do outro.
- **Combine a tarefa com a máquina.** PRs grandes (gates com 1,000+ (mil ou mais) etapas de teste) devem ficar nas máquinas mais rápidas; revisões pequenas rodam em qualquer uma.
- **Dose o uso das assinaturas.** Dê a cada plano de IA um orçamento semanal e distribua-o ao longo da semana, para que um dia cheio não o esgote; envie o trabalho barato (triagem, varreduras de issues, pesquisa) para modelos mais baratos.

## Uso de subagentes

- Deixe que **subagentes** executem os gates, as revisões e as pesquisas enquanto a sessão principal continua planejando; os resultados voltam como um breve resumo.
- **Nunca revise sua própria alteração** com o agente que a escreveu - um revisor independente encontra o que o contexto do autor esconde.
- Use o **modelo mais forte para o trabalho da categoria de segurança** (trajetórias de ferramenta, pós-processadores, simulação, geometria) e modelos mais baratos para verificações da parte burocrática dos PRs e triagem.
- Mantenha específicas as instruções aos subagentes: o número da issue ou do PR, o que verificar e o que não tocar.

## Não programa? Formas de ajudar sem um agente

### As issues são o backlog

Cada item de trabalho do CamCraft é uma [issue do GitHub](https://github.com/NeoTech/Camcraft/issues) aberta: bugs, funcionalidades, pesquisa, documentação. Não há um roadmap separado. Isso significa que é na lista de issues que a ajuda chega, mesmo sem escrever código:

- **Leia e comente.** "Também vejo isso, em <machine>, na versão X" ou um modelo que mostre o problema torna uma issue mais fácil de corrigir e a faz subir na prioridade.
- **Registre boas issues.** Use os modelos de formulário (bug, trajetória de ferramenta, UI/UX, funcionalidade). Um bom relato de bug contém: o que você fez, o que aconteceu, o que você esperava, a versão do CamCraft, sua máquina e seu controlador, e o arquivo de projeto (`.cc`) ou o modelo, se você puder compartilhá-lo. Um problema por issue.
- **Verifique as correções.** Quando uma issue disser "fixed in PR #N" (corrigido no PR), testar a correção na sua máquina e comentar o resultado é uma ajuda de verdade.

### Contribua com projetos de peças

Peças de teste são valiosas: formas reais encontram bugs reais. Se você projeta peças (no SolidCraft ou em qualquer CAD):

- Compartilhe modelos **seus**, ou cuja licença permita isso, junto com a issue em que eles mostram um problema (anexe um STEP, ou o projeto `.cc` com o modelo).
- Uma peça que "deveria ser fácil, mas o CamCraft recusa ou faz o corte dela de forma errada" é do melhor tipo. Diga o que você esperava que acontecesse.
- Não envie arquivos CAD de fornecedores nem modelos baixados cuja licença proíba o compartilhamento; em vez disso, descreva a forma.

## Tenho uma máquina CNC - como faço para ela funcionar no CamCraft?

1. **Verifique o que já existe.** O CamCraft inclui arquivos de máquina em [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) e pós-processadores (dialetos de código G) em [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak e outros. Se o dialeto do seu controlador estiver lá, escolha um arquivo de máquina semelhante e defina o curso da sua máquina - você pode começar hoje mesmo.
2. **Se a sua máquina CNC não estiver na lista**, abra uma issue (ou pergunte no Discord) com o título `Machine: <make model>`, informando:
   - o controlador e sua versão (por exemplo "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - o curso em X, Y e Z, e se é em polegadas ou mm;
   - a faixa de velocidade de rotação do eixo-árvore, se há trocador de ferramentas ou troca manual, fluido de corte, apalpador;
   - quais deslocamentos de ponto zero você usa (G54...);
   - um programa curto que se sabe que o controlador aceita, escrito à mão por você ou retirado do manual do controlador.
3. **O primeiro corte é um corte em vazio.** Execute cada programa novo acima da peça (ou no simulador do controlador) antes de fazer o corte em metal ou madeira, e informe o que o controlador fez - alarmes, a linha em que parou, qualquer coisa inesperada.

## Sala limpa (clean room): o que podemos e o que não podemos usar

O CamCraft é um projeto de sala limpa (clean room): ele é construído somente a partir de normas públicas, manuais de controladores e de máquinas, conhecimentos gerais de usinagem e nossos próprios testes - nunca a partir do código ou da saída de outro produto CAM. Isso mantém o projeto livre para usar e compartilhar. Na prática:

- **São bem-vindos:** seus próprios modelos e arquivos de projeto; programas que você escreveu à mão; manuais de controladores e de máquinas; referências públicas de código G (RS-274, ISO 6983); medições e fotos da sua própria máquina.
- **Por favor, não envie:** código G ou pós-processadores produzidos por outro programa CAM (por exemplo Fusion 360 ou HSMWorks), as bibliotecas de ferramentas deles, capturas de tela das caixas de diálogo deles ou texto copiado da ajuda deles. Nem mesmo como um exemplo de "é assim que deveria ficar" podemos ler esse material. Em vez disso, descreva com suas próprias palavras o comportamento que você deseja.

## Seu agente ajuda com mais do que código

Pergunte a ele, em linguagem simples, sempre que algo estiver atrapalhando:

- **Explicar uma etapa.** "O que este comentário de revisão está me pedindo para fazer?", "O que significa este erro?", "Explique-me esta issue passo a passo."
- **Capturas de tela.** Ele pode recortar uma captura de tela para mostrar só o trecho que importa, ou renderizar um painel do CamCraft sem interface gráfica por meio do harness de testes de UI - útil para as imagens de antes/depois que uma alteração de UI exige.
- **Redigir o texto.** Transforme o que você viu em um relato de bug claro, uma descrição de PR ou um comentário, com os detalhes que os revisores procuram.
- **Ler o manual para você.** Encontre o trecho do manual do seu controlador que importa, ou verifique linha por linha um programa curto em código G.
- **Verificar antes de enviar.** "A descrição do meu PR tem tudo o que os revisores querem?"

## Se algo não estiver claro

1. Pergunte primeiro ao seu agente - ele leu as regras do projeto.
2. Pergunte no [Discord do CamCraft](https://discord.gg/bBWjkAgX5). Nenhuma pergunta é pequena demais.
3. Se esta página ou o guia não estiver claro, isso é um bug: avise no Discord ou abra uma issue. Preferimos corrigir a documentação a perder um colaborador.

## Somos todos voluntários

Todos aqui doam o próprio tempo, e toda contribuição ajuda: um comentário, um teste na sua máquina, a correção de um erro de digitação, um modelo que mostre um bug, um PR. Tenha paciência - uma revisão pode levar algumas horas ou um dia. Seja gentil - presuma boa intenção, agradeça às pessoas e mantenha os comentários sobre o trabalho, não sobre a pessoa. Novos colaboradores são sempre bem-vindos.

## Perguntas frequentes

**Não conheço Rust. Ainda posso ajudar?** Sim. O agente escreve o código em Rust; você o orienta, lê o que ele diz que fez e verifica se o resultado faz o que a issue pede. Muitas formas de ajudar não exigem código nenhum: testar uma compilação na sua máquina e no seu controlador reais, enviar um modelo e o código G que deu errado, conferir um pós-processador com o manual do seu controlador, experimentar uma versão lançada e dizer o que deixou você confuso, ou melhorar o guia.

**O AGENTS.md é longo. Preciso lê-lo?** Não - seu agente o lê. Comece por "Sua primeira hora", acima. Quando uma revisão pedir algo, o comentário dirá o quê e por quê.

**Tenho medo de quebrar alguma coisa.** Você não consegue quebrar a `main`: toda alteração passa por um PR, uma revisão e os testes, e nada chega a uma máquina sem isso. Um PR em rascunho que não dá em nada não custa nada; feche-o e tente outra issue.

**Meu agente seguiu na direção errada.** Interrompa-o, veja o que ele alterou (`git diff`) e então coloque-o de volta no caminho ou recomece em uma branch nova. Mantenha as issues pequenas: um bug, um PR.

**Quanto custa, e quanto tempo leva?** Uma pequena correção geralmente é uma sessão de agente e uma ou duas horas da sua atenção distribuídas ao longo de um dia (a revisão acontece enquanto você faz outras coisas). No começo, escolha issues `effort:low` ou `effort:medium`; elas são as que menos consomem do seu plano de IA.

**Meu computador é modesto ou lento.** Trabalhe em uma issue de cada vez em um único worktree, instale o sccache e remova os worktrees depois que os PRs deles receberem merge. Testar e relatar problemas ajuda tanto quanto programar.

**Tenho uma máquina CNC, mas não tenho um ambiente de desenvolvimento.** Os donos de máquinas CNC estão entre os colaboradores mais úteis: controladores reais pegam o que os testes não conseguem. Veja "Tenho uma máquina CNC", acima, e diga no Discord o que você tem; nós enviamos pequenos programas para verificar (sempre faça primeiro um corte em vazio ou uma execução de teste sem cortar material (dry run)).

**Estou perdido com tanta coisa. Por onde começo?** Dê um oi no Discord e conte o que você tem e do que gosta. Alguém indicará uma pequena tarefa para você. Todos os que contribuem aqui começaram com uma pequena issue.

## Onde conversar

- [Discord do CamCraft](https://discord.gg/bBWjkAgX5) - perguntas, máquinas para testes, coordenação.
- [craftydevs.org](https://www.craftydevs.org/) - CamCraft e SolidCraft, a dupla CAM e CAD de código aberto, com links para o site, o GitHub e o painel de status de cada projeto.

Agradecemos ao guia do colaborador do SolidCraft, cujas ideias de "veja primeiro o que está aberto", "funcionando em minutos" e "o primeiro PR de uma série" adaptamos aqui (Apache-2.0).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).

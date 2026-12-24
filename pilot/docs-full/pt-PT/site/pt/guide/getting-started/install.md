+++
title = "Instalação"
description = "Transfira o único ficheiro necessário para o seu computador e instale-o, passo a passo."
weight = 1
aliases = ["guide/install/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O CamCraft é um software para testes, ainda anterior à versão 1.0. Antes de fazer qualquer corte em metal, verifique cada programa na simulação da própria máquina e faça um ensaio em vazio com o fuso desligado e o Z elevado.

Não precisa de uma conta no GitHub para transferir. Abra a [versão mais recente](https://github.com/NeoTech/Camcraft/releases/latest), desloque-se para baixo até à lista **Assets** e clique num ficheiro. Ignore os dois ficheiros chamados **Source code**: destinam-se a programadores.

## Que ficheiro devo transferir?

| O seu computador | Transfira este ficheiro | Depois |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, por exemplo `camcraft-0.30.0-win-x64-setup.exe` | Faça duplo clique no ficheiro e siga o instalador. |
| Mac com Apple Silicon (M1 ou posterior) | `camcraft-<version>-macos-arm64.dmg`, por exemplo `camcraft-0.30.0-macos-arm64.dmg` | Abra-o e arraste o CamCraft para Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, por exemplo `camcraft-0.30.0-linux-x86_64.AppImage`, ou o `.deb` no Ubuntu ou Debian | Consulte os passos para Linux abaixo. |

`<version>` representa o número da versão, como `0.30.0`. O seu ficheiro tem o número no nome.

Macs com Intel: ainda não há uma transferência pronta a usar; pergunte no [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Transfira `camcraft-<version>-win-x64-setup.exe`.
2. Faça duplo clique no ficheiro. A instalação é feita apenas para o seu utilizador e não pede palavra-passe de administrador.
3. O Windows pode mostrar uma caixa azul **Windows protected your PC** (SmartScreen), porque o instalador é novo e ainda não foi muito transferido. Clique em **More info** e depois em **Run anyway**. Execute-o apenas se o transferiu da página de versões do CamCraft.
4. Inicie o **CamCraft** a partir do menu Iniciar.

Se a aplicação fechar ao iniciar, o ecrã bloquear ou precisar de comunicar um problema, consulte [Resolução de problemas no Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Transfira `camcraft-<version>-macos-arm64.dmg`. Destina-se a Macs com Apple Silicon (M1 ou posterior).
2. Abra-o e arraste `CamCraft.app` para Applications.
3. Abra o CamCraft a partir de Applications. Se o macOS indicar que não consegue verificar a aplicação ou a bloquear, primeiro tente abrir a aplicação uma vez. Se confia na transferência, vá a **System Settings → Privacy & Security**, desloque-se para baixo e escolha **Open Anyway**. Consulte as [instruções da Apple para a primeira abertura](https://support.apple.com/en-us/102445).

As versões compiladas com credenciais Developer ID são assinadas e autenticadas pela Apple (notarized). As outras compilações usam assinatura ad hoc, e é por isso que o macOS 15 ou posterior pode pedir o passo acima.

## Linux

AppImage (qualquer distribuição; nada é instalado):

1. Transfira o ficheiro `.AppImage`.
2. No gestor de ficheiros, clique no ficheiro com o botão direito, escolha **Properties**, depois **Permissions**, e permita a execução do ficheiro como programa (o texto varia consoante o ambiente de trabalho). Num terminal, `chmod +x` aplicado ao ficheiro faz o mesmo.
3. Faça duplo clique no ficheiro ou execute-o a partir do terminal.

Ubuntu ou Debian: transfira o `.deb`, abra-o com o instalador de software (ou instale-o com a sua ferramenta de pacotes) e depois inicie o **CamCraft** a partir do menu de aplicações ou execute `camcraft`.

## Outros formatos

- **Zip portátil para Windows:** descompacte-o em qualquer local e execute `camcraft-ui.exe`.
- **Linux DEB ou RPM:** instale o pacote e inicie o **CamCraft** a partir do menu de aplicações ou execute `camcraft`.
- **Linux TAR.GZ:** extraia-o e execute `./camcraft-ui` a partir da pasta extraída.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap` e depois execute `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak` e depois `flatpak run io.github.NeoTech.Camcraft`. O runtime Freedesktop é transferido separadamente na primeira vez.
- **Arch Linux:** instale o `pkg.tar.zst` da versão publicada ou compile a receita na pasta `aur/` do repositório com `makepkg -si`.
- **ZIP para macOS:** extraia-o em vez de usar o DMG. A aplicação é executada a partir de `CamCraft.app/Contents/MacOS/camcraft-ui`, e a ferramenta de linha de comandos (`camcraft-cli`) e o pós-processador (`post`) estão na mesma pasta `MacOS`. O ficheiro é `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` apresenta uma soma de verificação para cada ficheiro, caso queira verificar uma transferência.

## O que contêm os arquivos compactados

Os arquivos compactados portáteis incluem a aplicação de ambiente de trabalho (`camcraft-ui`), a ferramenta de linha de comandos (`camcraft-cli`), o pós-processador autónomo (`post`) e os recursos de que a aplicação precisa: pós-processadores, definições de máquinas, ícones, tipos de letra e temas. `TESTING.md`, em cada arquivo compactado, apresenta verificações para teste manual.

## Compilar a partir do código-fonte

Precisa do Rust 1.95 ou mais recente.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

A linha de comandos está descrita, com exemplos executáveis, em [Linha de comandos](@/guide/automate/cli.md).

A seguir: a sua primeira peça, em [Primeira execução](@/guide/getting-started/first-run.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).

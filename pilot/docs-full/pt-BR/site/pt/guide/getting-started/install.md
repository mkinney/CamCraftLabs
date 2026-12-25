+++
title = "Instalação"
description = "Baixe o único arquivo necessário para o seu computador e instale-o, passo a passo."
weight = 1
aliases = ["guide/install/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O CamCraft é um software para testes, ainda anterior à versão 1.0. Antes de fazer qualquer corte em metal, verifique cada programa na simulação da própria máquina e faça uma execução a seco com o fuso desligado e o Z elevado.

Você não precisa de uma conta no GitHub para baixar. Abra a [versão mais recente](https://github.com/NeoTech/Camcraft/releases/latest), role para baixo até a lista **Assets** e clique em um arquivo. Ignore os dois arquivos chamados **Source code**: eles são para programadores.

## Qual arquivo devo baixar?

| Seu computador | Baixe este arquivo | Depois |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, por exemplo `camcraft-0.30.0-win-x64-setup.exe` | Clique duas vezes no arquivo e siga o instalador. |
| Mac com Apple Silicon (M1 ou posterior) | `camcraft-<version>-macos-arm64.dmg`, por exemplo `camcraft-0.30.0-macos-arm64.dmg` | Abra-o e arraste o CamCraft para Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, por exemplo `camcraft-0.30.0-linux-x86_64.AppImage`, ou o `.deb` no Ubuntu ou Debian | Veja os passos para Linux abaixo. |

`<version>` representa o número da versão, como `0.30.0`. Seu arquivo tem o número no nome.

Macs com Intel: ainda não há um download pronto; pergunte no [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Baixe `camcraft-<version>-win-x64-setup.exe`.
2. Clique duas vezes no arquivo. A instalação é feita somente para o seu usuário e não pede senha de administrador.
3. O Windows pode mostrar uma caixa azul **Windows protected your PC** (SmartScreen), porque o instalador é novo e ainda não foi muito baixado. Clique em **More info** e depois em **Run anyway**. Execute-o somente se você o baixou da página de versões do CamCraft.
4. Inicie o **CamCraft** pelo menu Iniciar.

Se o aplicativo fechar ao iniciar, a tela congelar ou você precisar relatar um problema, consulte [Solução de problemas no Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Baixe `camcraft-<version>-macos-arm64.dmg`. Ele é para Macs com Apple Silicon (M1 ou posterior).
2. Abra-o e arraste `CamCraft.app` para Applications.
3. Abra o CamCraft em Applications. Se o macOS disser que não pode verificar o aplicativo ou o bloquear, primeiro tente abrir o aplicativo uma vez. Se você confia no download, vá até **System Settings → Privacy & Security**, role para baixo e escolha **Open Anyway**. Consulte as [instruções da Apple para a primeira abertura](https://support.apple.com/en-us/102445).

As versões compiladas com credenciais Developer ID são assinadas e autenticadas pela Apple (notarized). As outras compilações usam assinatura ad hoc, e é por isso que o macOS 15 ou posterior pode pedir o passo acima.

## Linux

AppImage (qualquer distribuição; nada é instalado):

1. Baixe o arquivo `.AppImage`.
2. No gerenciador de arquivos, clique no arquivo com o botão direito, escolha **Properties**, depois **Permissions**, e permita a execução do arquivo como programa (o texto varia conforme o ambiente de desktop). Em um terminal, `chmod +x` aplicado ao arquivo faz o mesmo.
3. Clique duas vezes no arquivo ou execute-o pelo terminal.

Ubuntu ou Debian: baixe o `.deb`, abra-o com o instalador de programas (ou instale-o com sua ferramenta de pacotes) e então inicie o **CamCraft** pelo menu de aplicativos ou execute `camcraft`.

## Outros formatos

- **Zip portátil para Windows:** descompacte-o em qualquer lugar e execute `camcraft-ui.exe`.
- **Linux DEB ou RPM:** instale o pacote e inicie o **CamCraft** pelo menu de aplicativos ou execute `camcraft`.
- **Linux TAR.GZ:** extraia-o e execute `./camcraft-ui` a partir da pasta extraída.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap` e depois execute `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak` e depois `flatpak run io.github.NeoTech.Camcraft`. O runtime Freedesktop é baixado separadamente na primeira vez.
- **Arch Linux:** instale o `pkg.tar.zst` da versão publicada ou compile a receita na pasta `aur/` do repositório com `makepkg -si`.
- **ZIP para macOS:** extraia-o em vez de usar o DMG. O aplicativo é executado a partir de `CamCraft.app/Contents/MacOS/camcraft-ui`, e a ferramenta de linha de comando (`camcraft-cli`) e o pós-processador (`post`) ficam na mesma pasta `MacOS`. O arquivo é `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` lista uma soma de verificação para cada arquivo, caso você queira verificar um download.

## O que há nos arquivos compactados

Os arquivos compactados portáteis contêm o aplicativo de desktop (`camcraft-ui`), a ferramenta de linha de comando (`camcraft-cli`), o pós-processador independente (`post`) e os recursos de que o aplicativo precisa: pós-processadores, definições de máquinas, ícones, fontes e temas. `TESTING.md`, em cada arquivo compactado, lista verificações para teste manual.

## Compilar a partir do código-fonte

Você precisa do Rust 1.95 ou mais recente.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

A linha de comando é descrita, com exemplos executáveis, em [Linha de comando](@/guide/automate/cli.md).

A seguir: sua primeira peça, em [Primeira execução](@/guide/getting-started/first-run.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).

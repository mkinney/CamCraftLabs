+++
title = "Instalación"
description = "Descargue o único ficheiro para o seu ordenador e instáleo, paso a paso."
weight = 1
aliases = ["guide/install/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

CamCraft é software anterior á versión 1.0, para probas. Antes de facer cortes en metal, comprobe cada programa na simulación propia da súa máquina e execúteo en baleiro co fuso parado e Z elevado.

Non necesita unha conta de GitHub para descargar. Abra a [última versión publicada](https://github.com/NeoTech/Camcraft/releases/latest), desprácese ata a lista **Assets** e prema nun ficheiro. Ignore os dous ficheiros chamados **Source code**: son para programadores.

## Que ficheiro descargo?

| O seu ordenador | Descargue este ficheiro | Despois |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, por exemplo `camcraft-0.30.0-win-x64-setup.exe` | Faga dobre clic nel e siga o instalador. |
| Mac con Apple Silicon (M1 ou posterior) | `camcraft-<version>-macos-arm64.dmg`, por exemplo `camcraft-0.30.0-macos-arm64.dmg` | Ábrao e arrastre CamCraft a Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, por exemplo `camcraft-0.30.0-linux-x86_64.AppImage`, ou o `.deb` en Ubuntu ou Debian | Consulte os pasos para Linux máis abaixo. |

`<version>` representa o número de versión, como `0.30.0`. O seu ficheiro leva o número no nome.

Mac con Intel: aínda non hai unha descarga lista para usar; pregunte en [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Descargue `camcraft-<version>-win-x64-setup.exe`.
2. Faga dobre clic nel. Instálase só para o seu usuario e non pide un contrasinal de administrador.
3. Windows pode mostrar un cadro azul **Windows protected your PC** (SmartScreen), porque o instalador é novo e non se descargou moito. Prema **More info** e despois **Run anyway**. Execúteo só se o descargou da páxina de versións de CamCraft.
4. Inicie **CamCraft** desde o menú Inicio.

Se a aplicación se pecha ao iniciar, a pantalla se conxela ou necesita informar dun problema, consulte [Solución de problemas en Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Descargue `camcraft-<version>-macos-arm64.dmg`. É para Mac con Apple Silicon (M1 ou posterior).
2. Ábrao e arrastre `CamCraft.app` a Applications.
3. Abra CamCraft desde Applications. Se macOS di que non pode comprobar a aplicación ou a bloquea, tente abrir primeiro a aplicación unha vez. Se confía na descarga, vaia a **System Settings → Privacy & Security**, desprácese cara abaixo e escolla **Open Anyway**. Consulte [as instrucións de Apple para o primeiro inicio](https://support.apple.com/en-us/102445).

As versións compiladas con credenciais de Developer ID están asinadas e notarizadas. As outras compilacións usan unha sinatura ad hoc, e por iso macOS 15 ou posterior pode pedir o paso anterior.

## Linux

AppImage (calquera distribución; non se instala nada):

1. Descargue o ficheiro `.AppImage`.
2. No seu xestor de ficheiros, prema nel co botón dereito, escolla **Properties** e despois **Permissions**, e permita executar o ficheiro como programa (o texto varía segundo o escritorio). Nun terminal, `chmod +x` sobre o ficheiro fai o mesmo.
3. Faga dobre clic no ficheiro ou execúteo desde o terminal.

Ubuntu ou Debian: descargue o `.deb`, ábrao co seu instalador de software (ou instáleo coa súa ferramenta de paquetes) e despois inicie **CamCraft** desde o menú de aplicacións, ou execute `camcraft`.

## Outros formatos

- **Zip portátil para Windows:** descomprímao en calquera lugar e execute `camcraft-ui.exe`.
- **DEB ou RPM para Linux:** instale o paquete e inicie **CamCraft** desde o menú de aplicacións, ou execute `camcraft`.
- **TAR.GZ para Linux:** extráiao e execute `./camcraft-ui` desde o cartafol extraído.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, e despois execute `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, e despois `flatpak run io.github.NeoTech.Camcraft`. O contorno de execución Freedesktop descárgase por separado a primeira vez.
- **Arch Linux:** instale o `pkg.tar.zst` da versión publicada, ou compile a receita do cartafol `aur/` do repositorio con `makepkg -si`.
- **ZIP para macOS:** extráiao en vez de usar o DMG. A aplicación execútase desde `CamCraft.app/Contents/MacOS/camcraft-ui`, e a ferramenta de liña de ordes (`camcraft-cli`) e o posprocesador (`post`) están no mesmo cartafol `MacOS`. O ficheiro é `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` recolle unha suma de comprobación de cada ficheiro, se quere verificar unha descarga.

## Que hai nos arquivos

Os arquivos portátiles conteñen a aplicación de escritorio (`camcraft-ui`), a ferramenta de liña de ordes (`camcraft-cli`), o posprocesador independente (`post`) e os recursos que a aplicación necesita: posprocesadores, definicións de máquinas, iconas, tipos de letra e temas. `TESTING.md` en cada arquivo enumera as comprobacións para facer a man.

## Compilar desde o código fonte

Necesita Rust 1.95 ou posterior.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

A liña de ordes descríbese, con exemplos que se poden executar, en [Liña de ordes](@/guide/automate/cli.md).

A continuación: a súa primeira peza, en [Primeira execución](@/guide/getting-started/first-run.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

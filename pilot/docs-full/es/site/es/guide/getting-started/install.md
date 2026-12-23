+++
title = "Instalación"
description = "Descargue el único archivo para su ordenador e instálelo, paso a paso."
weight = 1
aliases = ["guide/install/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

CamCraft es software anterior a la versión 1.0, para pruebas. Antes de hacer cualquier corte en metal, compruebe cada programa en la simulación propia de su máquina y haga una prueba en vacío con el husillo parado y Z elevado.

No necesita una cuenta de GitHub para descargar. Abra la [última versión publicada](https://github.com/NeoTech/Camcraft/releases/latest), desplácese hacia abajo hasta la lista **Assets** y haga clic en un archivo. No haga caso de los dos archivos llamados **Source code**: son para programadores.

## ¿Qué archivo descargo?

| Su ordenador | Descargue este archivo | Después |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, por ejemplo `camcraft-0.30.0-win-x64-setup.exe` | Haga doble clic en él y siga el instalador. |
| Mac con Apple Silicon (M1 o posterior) | `camcraft-<version>-macos-arm64.dmg`, por ejemplo `camcraft-0.30.0-macos-arm64.dmg` | Ábralo y arrastre CamCraft a Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, por ejemplo `camcraft-0.30.0-linux-x86_64.AppImage`, o el `.deb` en Ubuntu o Debian | Consulte los pasos para Linux más abajo. |

`<version>` representa el número de versión, como `0.30.0`. Su archivo tiene el número en el nombre.

Mac con Intel: todavía no hay una descarga lista para usar; pregunte en [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Descargue `camcraft-<version>-win-x64-setup.exe`.
2. Haga doble clic en él. Se instala solo para su usuario y no pide una contraseña de administrador.
3. Windows puede mostrar un cuadro azul **Windows protected your PC** (SmartScreen), porque el instalador es nuevo y se ha descargado poco. Haga clic en **More info** y después en **Run anyway**. Ejecútelo solo si lo descargó de la página de versiones publicadas de CamCraft.
4. Inicie **CamCraft** desde el menú Inicio.

Si la aplicación se cierra al arrancar, la pantalla se congela o necesita informar de un problema, consulte [Solución de problemas en Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Descargue `camcraft-<version>-macos-arm64.dmg`. Es para los Mac con Apple Silicon (M1 o posterior).
2. Ábralo y arrastre `CamCraft.app` a Applications.
3. Abra CamCraft desde Applications. Si macOS indica que no puede comprobar la aplicación o la bloquea, intente primero abrir la aplicación una vez. Si confía en la descarga, vaya a **System Settings → Privacy & Security**, desplácese hacia abajo y elija **Open Anyway**. Consulte las [instrucciones de Apple para el primer arranque](https://support.apple.com/en-us/102445).

Las versiones compiladas con credenciales Developer ID están firmadas y certificadas ante notario por Apple. Las demás compilaciones usan una firma ad hoc, por lo que macOS 15 o posterior puede pedir el paso anterior.

## Linux

AppImage (cualquier distribución; no se instala nada):

1. Descargue el archivo `.AppImage`.
2. En su gestor de archivos, haga clic derecho en él, elija **Properties**, después **Permissions**, y permita ejecutar el archivo como programa (el texto varía según el escritorio). En un terminal, `chmod +x` sobre el archivo hace lo mismo.
3. Haga doble clic en el archivo o ejecútelo desde el terminal.

Ubuntu o Debian: descargue el `.deb`, ábralo con su instalador de software (o instálelo con su herramienta de paquetes) y después inicie **CamCraft** desde el menú de aplicaciones, o ejecute `camcraft`.

## Otros formatos

- **Zip portátil para Windows:** descomprímalo en cualquier lugar y ejecute `camcraft-ui.exe`.
- **DEB o RPM para Linux:** instale el paquete e inicie **CamCraft** desde el menú de aplicaciones, o ejecute `camcraft`.
- **TAR.GZ para Linux:** extráigalo y ejecute `./camcraft-ui` desde la carpeta extraída.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap` y después ejecute `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak` y después `flatpak run io.github.NeoTech.Camcraft`. El entorno de ejecución Freedesktop se descarga por separado la primera vez.
- **Arch Linux:** instale el `pkg.tar.zst` de la versión publicada, o compile la receta de la carpeta `aur/` del repositorio con `makepkg -si`.
- **ZIP para macOS:** extráigalo en lugar de usar el DMG. La aplicación se ejecuta desde `CamCraft.app/Contents/MacOS/camcraft-ui`, y la herramienta de línea de comandos (`camcraft-cli`) y el programa de postprocesado (`post`) están en la misma carpeta `MacOS`. El archivo es `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` contiene una suma de comprobación de cada archivo, por si quiere verificar una descarga.

## Qué contienen los archivos comprimidos

Los archivos comprimidos portátiles incluyen la aplicación de escritorio (`camcraft-ui`), la herramienta de línea de comandos (`camcraft-cli`), el programa de postprocesado independiente (`post`) y los recursos que necesita la aplicación: postprocesadores (programas de postprocesado), definiciones de máquina, iconos, fuentes y temas. `TESTING.md`, en cada archivo comprimido, enumera las comprobaciones para pruebas manuales.

## Compilar desde el código fuente

Necesita Rust 1.95 o posterior.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

La línea de comandos se describe, con ejemplos ejecutables, en [Línea de comandos](@/guide/automate/cli.md).

A continuación: su primera pieza, en [Primer uso](@/guide/getting-started/first-run.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

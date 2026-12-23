+++
title = "Installer"
description = "Téléchargez l'unique fichier destiné à votre ordinateur et installez-le, étape par étape."
weight = 1
aliases = ["guide/install/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

CamCraft est un logiciel de version antérieure à la 1.0, destiné aux essais. Avant de couper du métal, vérifiez chaque programme dans la simulation propre à votre machine (et non dans celle de CamCraft) et exécutez-le à blanc avec la broche arrêtée et Z relevé.

Vous n'avez pas besoin d'un compte GitHub pour télécharger. Ouvrez la [dernière version publiée](https://github.com/NeoTech/Camcraft/releases/latest), faites défiler jusqu'à la liste **Assets** et cliquez sur un fichier. Ignorez les deux fichiers nommés **Source code** : ils sont destinés aux programmeurs.

## Quel fichier dois-je télécharger ?

| Votre ordinateur | Téléchargez ce fichier | Ensuite |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, par exemple `camcraft-0.30.0-win-x64-setup.exe` | Double-cliquez dessus et suivez le programme d'installation. |
| Mac avec Apple Silicon (M1 ou plus récent) | `camcraft-<version>-macos-arm64.dmg`, par exemple `camcraft-0.30.0-macos-arm64.dmg` | Ouvrez-le et faites glisser CamCraft dans Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, par exemple `camcraft-0.30.0-linux-x86_64.AppImage`, ou le `.deb` sous Ubuntu ou Debian | Voyez les étapes pour Linux ci-dessous. |

`<version>` représente le numéro de version, par exemple `0.30.0`. Le nom de votre fichier contient ce numéro.

Mac Intel : il n'y a pas encore de téléchargement prêt à l'emploi ; renseignez-vous sur [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Téléchargez `camcraft-<version>-win-x64-setup.exe`.
2. Double-cliquez dessus. L'installation se fait pour votre utilisateur uniquement et ne demande pas de mot de passe administrateur.
3. Windows peut afficher une boîte bleue **Windows protected your PC** (SmartScreen), car le programme d'installation est nouveau et peu téléchargé. Cliquez sur **More info**, puis sur **Run anyway**. Ne l'exécutez que si vous l'avez téléchargé depuis la page des versions de CamCraft.
4. Lancez **CamCraft** depuis le menu Démarrer.

Si l'application se ferme au démarrage, si l'affichage se fige ou si vous devez signaler un problème, consultez le [dépannage sous Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Téléchargez `camcraft-<version>-macos-arm64.dmg`. Ce fichier est destiné aux Mac Apple Silicon (M1 ou plus récent).
2. Ouvrez-le et faites glisser `CamCraft.app` dans Applications.
3. Ouvrez CamCraft depuis Applications. Si macOS indique qu'il ne peut pas vérifier l'application ou s'il la bloque, essayez d'abord d'ouvrir l'application une fois. Si vous faites confiance au téléchargement, allez dans **System Settings → Privacy & Security**, faites défiler vers le bas et choisissez **Open Anyway**. Consultez les [instructions d'Apple pour le premier lancement](https://support.apple.com/en-us/102445).

Les versions compilées avec des identifiants Developer ID sont signées et notariées. Les autres versions utilisent une signature ad hoc ; c'est pourquoi macOS 15 ou plus récent peut demander l'étape ci-dessus.

## Linux

AppImage (toute distribution ; rien n'est installé) :

1. Téléchargez le fichier `.AppImage`.
2. Dans votre gestionnaire de fichiers, faites un clic droit sur le fichier, choisissez **Properties**, puis **Permissions**, et autorisez l'exécution du fichier comme programme (le libellé varie selon le bureau). Dans un terminal, `chmod +x` appliqué au fichier fait la même chose.
3. Double-cliquez sur le fichier ou exécutez-le depuis le terminal.

Ubuntu ou Debian : téléchargez le `.deb`, ouvrez-le avec votre programme d'installation de logiciels (ou installez-le avec votre outil de paquets), puis lancez **CamCraft** depuis le menu des applications ou exécutez `camcraft`.

## Autres formats

- **Zip portable Windows :** décompressez-le à l'emplacement de votre choix et exécutez `camcraft-ui.exe`.
- **DEB ou RPM Linux :** installez le paquet et lancez **CamCraft** depuis le menu des applications ou exécutez `camcraft`.
- **TAR.GZ Linux :** extrayez-le et exécutez `./camcraft-ui` depuis le dossier extrait.
- **Snap :** `sudo snap install --dangerous ./camcraft-*.snap`, puis exécutez `camcraft`.
- **Flatpak :** `flatpak install --user ./camcraft-*.flatpak`, puis `flatpak run io.github.NeoTech.Camcraft`. Le runtime Freedesktop est téléchargé séparément la première fois.
- **Arch Linux :** installez le `pkg.tar.zst` de la version publiée ou compilez la recette du dossier `aur/` du dépôt avec `makepkg -si`.
- **ZIP macOS :** extrayez-le au lieu d'utiliser le DMG. L'application s'exécute depuis `CamCraft.app/Contents/MacOS/camcraft-ui`, et l'outil en ligne de commande (`camcraft-cli`) et le post-processeur (`post`) se trouvent dans le même dossier `MacOS`. Le fichier est `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` donne une somme de contrôle pour chaque fichier, si vous voulez vérifier un téléchargement.

## Contenu des archives

Les archives portables contiennent l'application de bureau (`camcraft-ui`), l'outil en ligne de commande (`camcraft-cli`), le post-processeur autonome (`post`) et les ressources dont l'application a besoin : post-processeurs, définitions de machines, icônes, polices et thèmes. Dans chaque archive, `TESTING.md` liste les vérifications à effectuer manuellement.

## Compiler à partir des sources

Il vous faut Rust 1.95 ou plus récent.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

La ligne de commande est décrite, avec des exemples exécutables, dans [Ligne de commande](@/guide/automate/cli.md).

Étape suivante : votre première pièce, dans [Premier lancement](@/guide/getting-started/first-run.md).

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

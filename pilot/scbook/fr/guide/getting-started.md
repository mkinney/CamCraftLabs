> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://docs.solidcraft.io/guide/getting-started.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/getting-started.html>.

> PILOTE non officiel, traduit automatiquement, du livre SolidCraft, uniquement pour évaluation. Non relu par un locuteur natif ; non approuvé par SolidCraft. L'original anglais fait foi : <https://docs.solidcraft.io/guide/getting-started.html>.

# Prise en main

SolidCraft s'exécute sur votre ordinateur (Windows, macOS et Linux) ou dans un navigateur web. Les conceptions sont enregistrées sous forme de fichiers `.sc`.

## Application de bureau

Téléchargez le programme d'installation pour votre système depuis la [section Téléchargement du README](https://github.com/tangency-labs/solidcraft#download) ou la [page des versions](https://github.com/tangency-labs/solidcraft/releases), puis suivez les étapes pour votre système ci-dessous.

### La page de démarrage

SolidCraft s'ouvre sur la page de démarrage ; la maison en haut à gauche permet d'y revenir.

<img class="dark-ui" src="../media/getting-started/start.png" alt="The start page, numbered 1 to 6">
<img class="light-ui" src="../media/getting-started/start.light.png" alt="The start page, numbered 1 to 6">

**1** Une nouvelle conception en millimètres (ou en pouces, à côté) · **2** Ouvrir une conception enregistrée · **3** Importer un fichier STEP, IGES ou de maillage comme nouvelle conception · **4** Conceptions ouvertes récemment · **5** Exemples à explorer · **6** Le menu Fichier : enregistrer, exporter, préférences, raccourcis

Un exemple s'ouvre comme une conception ordinaire que vous pouvez modifier ; un clic sur sa vignette suffit.

<video src="../media/getting-started/sample.mp4" autoplay loop muted playsinline controls width="100%" aria-label="Clicking the Sample Plate tile on the start page: the sample opens, and the view turns to look round it"></video>

À partir de là, [Visite de la fenêtre](ui-tour.md) montre ce qui se trouve où, et [L'esquisse pas à pas](sketching.md#step-by-step) vous fait commencer une pièce à vous.

### Installation sous Windows

Le programme d'installation (`solidcraft-windows-x64.msi`, aussi pour les PC ARM64 et 32 bits) demande pour qui SolidCraft est installé :

- **Install for all users (needs admin)**, le choix par défaut : dans `C:\Program Files\SolidCraft`, avec l'entrée du menu Démarrer, les fichiers `.sc` et les liens `solidcraft://` configurés pour tous les utilisateurs de l'ordinateur. Windows demande l'autorisation d'un administrateur.
- **Install just for me** : dans `%LocalAppData%\Programs\SolidCraft`, avec l'entrée du menu Démarrer, les fichiers `.sc`, les liens `solidcraft://` et `solidcraft-cli` dans le PATH configurés pour votre compte seulement. Aucun administrateur n'est nécessaire.

Les installations silencieuses, les mises à jour et la présence des deux types d'installation sur un même ordinateur sont décrites dans la [référence d'installation](install-reference.md#windows).

### macOS

Ouvrez le fichier `.dmg` de la version pour votre Mac (`aarch64` pour Apple silicon, `x86_64` pour Intel) et glissez `SolidCraft.app` sur Applications.

Le fichier `.dmg` de la version est signé avec un Developer ID et notarisé par Apple, et l'app comme l'image disque portent le ticket de notarisation ; macOS ouvre donc SolidCraft normalement, même hors ligne.

Une copie que vous compilez vous-même, ou issue d'un fork sans clés de signature, est signée ad hoc et non notarisée ; macOS bloque donc son premier lancement avec "SolidCraft can't be opened, because Apple can't verify if the app is vulnerable". Ouvrez **System Settings › Privacy & Security**, faites défiler jusqu'au message concernant SolidCraft, cliquez sur **Ouvrir quand même** et confirmez : l'app s'ouvre ensuite normalement.

<a id="linux-appimage"></a>

### Linux AppImage

Rendez exécutable le fichier `.AppImage` téléchargé et ouvrez-le. La première fois, il ajoute SolidCraft au menu de votre bureau. S'il ne démarre pas, consultez la [référence d'installation](install-reference.md#linux-appimage).

### Dépôt apt Linux

Sous Debian, Ubuntu, Mint, Pop!_OS et les autres distributions basées sur Debian (x86-64 et ARM64, glibc 2.35 ou plus récente : Ubuntu 22.04, Debian 12 et suivantes), ajoutez une fois le dépôt apt de SolidCraft, et `sudo apt update && sudo apt upgrade` apporte chaque nouvelle version comme n'importe quel autre paquet :

```sh
sudo apt install -y curl gpg
curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
sudo apt update
sudo apt install solidcraft
```

### Linux Flatpak

Installez Flatpak avec le gestionnaire de paquets de votre distribution. Pour une installation qui reçoit les mises à jour, ajoutez à la même installation utilisateur Flathub, pour le runtime Freedesktop requis, et le flux d'application de SolidCraft :

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo
flatpak install --user solidcraft io.tangencylabs.solidcraft
flatpak run io.tangencylabs.solidcraft
```

<a id="linux-snap"></a>

### Linux Snap

Sous Ubuntu et les autres distributions avec snapd, téléchargez le [paquet Snap pour x86-64](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-x86_64.snap) ou le [paquet Snap pour ARM64](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-aarch64.snap) de la dernière version. Ouvrez un terminal dans le dossier de téléchargement et installez le paquet adapté à votre ordinateur.

Pour x86-64 :

```sh
sudo snap install --dangerous ./solidcraft-linux-x86_64.snap
```

Pour ARM64 :

```sh
sudo snap install --dangerous ./solidcraft-linux-aarch64.snap
```

Les installations Snap ne se mettent pas à jour automatiquement ; la [référence d'installation](install-reference.md#linux-snap) donne les détails.

### Compiler SolidCraft vous-même

Pour compiler SolidCraft à partir des sources, installez [rustup](https://rustup.rs/), qui installe la version de Rust imposée par le dépôt (`rust-toolchain.toml`, 1.100.1) la première fois que vous exécutez `cargo` dedans :

```sh
git clone https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo run --release -p solidcraft -- --sample   # opens with a sample part
```

`solidcraft part.step` ouvre un fichier STEP, IGES, 3MF, STL ou OBJ comme nouvelle conception, et `solidcraft design.sc` ouvre une conception enregistrée. Les versions Windows se compilent en cross-compilation depuis Linux avec `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft`.

## Web

La même application s'exécute dans le navigateur : [ouvrez SolidCraft sur le web](../app/). Les conceptions sont enregistrées dans le stockage de fichiers privé du navigateur, qui exige HTTPS ou localhost. Après la première visite, l'application fonctionne aussi hors ligne.

Les navigateurs qui peuvent installer des applications web ajoutent **Installer l’app…** au menu Fichier : cela installe SolidCraft comme une application avec sa propre fenêtre et son icône de lanceur, qui fonctionne hors ligne comme la page. Dans Chrome, Edge et les autres navigateurs Chromium, cela affiche l'invite d'installation du navigateur, et une fois SolidCraft installé, l'élément disparaît. Safari n'a pas d'invite de ce genre ; l'élément affiche donc ses étapes : Partager › Sur l'écran d'accueil sur iPhone et iPad, Fichier › Ajouter au Dock sur un Mac (Safari 17 ou plus récent).

Les builds à essayer à l'avance, les liens qui ouvrent une conception, l'intégration dans une page, l'auto-hébergement avec Docker et les particularités des navigateurs sont décrits dans la [référence d'installation et d'hébergement](install-reference.md#web-app).

<a id="cli"></a>

## CLI

`solidcraft-cli` exécute les mêmes commandes sans fenêtre :

```sh
cargo run --release -p solidcraft-cli -- commands                       # every command, as JSON
cargo run --release -p solidcraft-cli -- run examples/bracket.json --out bracket.step
cargo run --release -p solidcraft-cli -- eval examples/bracket.json     # volume, area, faces…
cargo run --release -p solidcraft-cli -- snapshot examples/bracket.json --out bracket.png
cargo run --release -p solidcraft-cli -- exec solid.box '{"length": 20, "width": 10, "height": 5}'
cargo run --release -p solidcraft-cli -- run mechanism.json --in arm.sc  # with a motion.export_animation step: a GIF
```

Un script est une liste de commandes :

```json
{"commands": [
  {"command": "sketch.create", "params": {"plane": "XY"}},
  {"command": "sketch.rectangle.two_point", "params": {"p0": [0, 0], "p1": [40, 30]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "solid.extrude", "params": {"distance": 20}},
  {"command": "solid.fillet", "params": {"edges": [[0, 0, 10]], "radius": 3}}
]}
```

![L'exemple du support, rendu par solidcraft-cli snapshot](../generated/bracket.png)

Les unités sont les millimètres et les degrés, sauf si une expression dit autre chose (`"1 in"`, `"30 deg"`), et Z est vers le haut.

La [référence de la ligne de commande](cli-reference.md) traite des images avec `snapshot`, du code de sortie, de la qualité du maillage, de la définition de paramètres pour une exécution, des mesures de temps et de la transformation d'une conception en script.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fgetting-started.md%20%28fr%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=fr&commit=6bd4f8ebfa7ab119e8cd663a6d4a5ed74ae655f5) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fgetting-started.md%20%28fr%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=fr&commit=6bd4f8ebfa7ab119e8cd663a6d4a5ed74ae655f5).

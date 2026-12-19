> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://docs.solidcraft.io/guide/getting-started.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/getting-started.html>.

> PILOTE non officiel, traduit automatiquement, du livre SolidCraft, uniquement pour évaluation. Non relu par un locuteur natif ; non approuvé par SolidCraft. L'original anglais fait foi : <https://docs.solidcraft.io/guide/getting-started.html>.

# Prise en main

L'exécutable de bureau est `solidcraft`, la CLI est `solidcraft-cli`, et les conceptions sont enregistrées en `.sc` (les conceptions `.solidcraft` des versions précédentes s'ouvrent toujours, et Enregistrer conserve leur nom). Les conceptions, les paramètres et les réglages des versions publiées sous l'ancien nom du produit continuent de fonctionner (voir les [notes de compatibilité](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md)).

## Application de bureau

Téléchargez le programme d'installation pour votre système depuis la [section Téléchargement du README](https://github.com/tangency-labs/solidcraft#download) ou la [page des versions](https://github.com/tangency-labs/solidcraft/releases), ou compilez-le vous-même avec [rustup](https://rustup.rs/), qui installe la version de Rust imposée par le dépôt (`rust-toolchain.toml`, 1.99.1) la première fois que vous exécutez `cargo` dedans :

```sh
git clone https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo run --release -p solidcraft -- --sample   # opens with a sample part
```

`solidcraft part.step` ouvre un fichier STEP, IGES, 3MF, STL ou OBJ comme nouvelle conception, et `solidcraft design.sc` ouvre une conception enregistrée. Les versions Windows se compilent en cross-compilation depuis Linux avec `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft`.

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

Une mise à jour conserve ce choix : le programme d'installation, et le bouton **Installer** de SolidCraft, mettent à jour une installation pour tous les utilisateurs et une installation juste pour vous. Les deux peuvent coexister sur un ordinateur ; chacune est mise à jour et désinstallée séparément, et tant que les deux sont présentes, vos propres fichiers `.sc` et liens `solidcraft://` ouvrent la copie installée juste pour vous.

Installations silencieuses, pour les scripts et les outils de déploiement :

```bat
:: For all users (run as administrator), as before
msiexec /i solidcraft-windows-x64.msi /qn
:: Just for me, no administrator
msiexec /i solidcraft-windows-x64.msi ALLUSERS=2 MSIINSTALLPERUSER=1 /qn
:: Uninstall an install just for me
msiexec /x solidcraft-windows-x64.msi ALLUSERS=2 MSIINSTALLPERUSER=1 /qn
```

Une mise à jour silencieuse d'une installation juste pour vous exige les deux mêmes propriétés. Sans elles, une installation silencieuse est pour tous les utilisateurs, comme toujours. Une version ne peut être installée que d'une seule façon pour une personne donnée : pour changer, désinstallez-la d'abord, ou installez une version plus récente de l'autre façon. Windows Server n'autorise que les administrateurs à exécuter des programmes d'installation, sauf si la stratégie `DisableMsi` le permet ; il faut donc y mettre cette stratégie à 0 pour "just for me".

<a id="macos"></a>

### macOS

Ouvrez le fichier `.dmg` de la version pour votre Mac (`aarch64` pour Apple silicon, `x86_64` pour Intel) et glissez `SolidCraft.app` sur Applications.

Le fichier `.dmg` de la version est signé avec un Developer ID et notarisé par Apple, et l'app comme l'image disque portent le ticket de notarisation ; macOS ouvre donc SolidCraft normalement, même hors ligne.

Une copie que vous compilez vous-même, ou issue d'un fork sans clés de signature, est signée ad hoc et non notarisée ; macOS bloque donc son premier lancement avec "SolidCraft can't be opened, because Apple can't verify if the app is vulnerable". Ouvrez **System Settings › Privacy & Security**, faites défiler jusqu'au message concernant SolidCraft, cliquez sur **Ouvrir quand même** et confirmez : l'app s'ouvre ensuite normalement. Depuis un terminal, vous pouvez à la place retirer l'indicateur de quarantaine :

```sh
xattr -dr com.apple.quarantine /Applications/SolidCraft.app
```

Pour une mise à jour depuis une version publiée sous l'ancien nom du produit, suivez les [notes de mise à niveau macOS](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md#macos) afin de la remplacer au lieu d'installer une seconde copie.

Astuce : pour travailler plus facilement en ligne de commande, créez un lien symbolique de l'exécutable vers votre `usr/local/bin`, ou vers un autre emplacement de votre `PATH`.

```
sudo ln -s /Applications/SolidCraft.app/Contents/MacOS/SolidCraft /usr/local/bin/SolidCraft
sudo ln -s /Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli /usr/local/bin/solidcraft-cli
```
`SolidCraft` et `solidcraft-cli` fonctionneront désormais nativement dans le terminal.

### Linux AppImage

La première fois que vous ouvrez l'AppImage, elle ajoute une entrée de menu et des icônes sous `~/.local/share` (`applications/io.tangencylabs.solidcraft.desktop`, `icons/hicolor`), afin que le bureau affiche le bon nom et la bonne icône. Elle n'ajoute rien si [appimaged](https://github.com/probonopd/go-appimage) a déjà créé une entrée pour le fichier, ou si un lanceur tel que Gear Lever ou AppImageLauncher l'a démarrée (et elle supprime alors l'entrée que SolidCraft avait ajoutée auparavant). Pour la désactiver définitivement, créez un fichier vide `~/.local/share/solidcraft/no-desktop-integration`, ou démarrez l'AppImage avec `SOLIDCRAFT_NO_DESKTOP_INTEGRATION=1`.

Si l'AppImage ne démarre pas et affiche un message FUSE suivi de `execv error: No such file or directory`, AppImageLauncher 2.x l'intercepte : il ne peut pas démarrer les AppImages construites sur le runtime statique, comme celle de SolidCraft. Mettez AppImageLauncher à jour vers la version 3.0 (jusqu'ici publiée seulement en bêta ; 3.0.0-beta-3 ou plus récente fonctionne), ou supprimez-le.

### Dépôt apt Linux

Sous Debian, Ubuntu, Mint, Pop!_OS et les autres distributions basées sur Debian (x86-64 et ARM64, glibc 2.35 ou plus récente : Ubuntu 22.04, Debian 12 et suivantes), ajoutez une fois le dépôt apt de SolidCraft, et `sudo apt update && sudo apt upgrade` apporte chaque nouvelle version comme n'importe quel autre paquet :

```sh
sudo apt install -y curl gpg
curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
sudo apt update
sudo apt install solidcraft
```

Un `.deb` que vous avez installé à la main est le même paquet : après ces étapes, apt le met à jour.

`stable` contient les versions publiées. Pour avoir aussi les préversions, avant qu'elles deviennent une version, utilisez `beta` à la place de `stable` dans `/etc/apt/sources.list.d/solidcraft.list` ; `beta` reçoit aussi chaque version publiée, il n'est donc jamais en retard. Les versions antérieures restent dans le dépôt : `apt list -a solidcraft` les liste et `sudo apt install solidcraft=<version>` en installe une.

Le dépôt est signé avec la clé `351D F6E7 4FC0 7720 4207 6E3C FD26 3F95 FCB8 C01A` (`gpg --show-keys /usr/share/keyrings/solidcraft.gpg` l'affiche). Pour supprimer le dépôt : `sudo rm /etc/apt/sources.list.d/solidcraft.list /usr/share/keyrings/solidcraft.gpg`.

### Linux Flatpak

Installez Flatpak avec le gestionnaire de paquets de votre distribution. Pour une installation qui reçoit les mises à jour, ajoutez à la même installation utilisateur Flathub, pour le runtime Freedesktop requis, et le flux d'application de SolidCraft :

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo
flatpak install --user solidcraft io.tangencylabs.solidcraft
flatpak run io.tangencylabs.solidcraft
```

Un dépôt distant SolidCraft ajouté avant que le projet passe à `docs.solidcraft.io` (depuis `bherbruck.github.io`) ne trouve plus de mises à jour. Faites-le pointer vers la nouvelle adresse, puis mettez à jour : `flatpak remote-modify --user --url=https://docs.solidcraft.io/flatpak/repo/ solidcraft` et `flatpak update --user`.

Les versions antérieures utilisaient l'identifiant d'application `ai.storyteller.solidcraft`. Si vous l'avez installé depuis le dépôt distant SolidCraft, `flatpak update --user` le signale comme en fin de vie et propose de le remplacer par `io.tangencylabs.solidcraft` ; acceptez, et vos paramètres et vos sauvegardes automatiques suivent. Si vous avez installé un bundle `.flatpak`, installez le nouveau bundle, lancez-le une fois (il copie vos paramètres), puis exécutez `flatpak uninstall --user ai.storyteller.solidcraft` (voir les [notes de compatibilité](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md#linux-app-id)).

Vous pouvez aussi télécharger le fichier `.flatpak` de la version pour votre architecture et exécuter `flatpak install --user ./solidcraft-VERSION-linux-ARCH.flatpak`. Le bundle fournit l'adresse du dépôt runtime Flathub ; l'installation a quand même besoin d'un accès à Internet pour récupérer tout runtime manquant. Lancez avec `flatpak run io.tangencylabs.solidcraft`, plutôt que de chercher un binaire `solidcraft` de l'hôte. Les fichiers choisis par Open/Save passent par le portail de sélection de fichiers du bureau ; les chemins en ligne de commande hors de Documents peuvent exiger une autorisation supplémentaire d'accès au système de fichiers.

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

`--dangerous` est obligatoire pour un paquet local sans signature du Snap Store. Ces installations ne se mettent pas à jour automatiquement. Consultez la [page des versions](https://github.com/tangency-labs/solidcraft/releases) pour des paquets plus récents.

Après l'installation :

```sh
solidcraft                # or open SolidCraft from the app menu
solidcraft.cli --version  # the CLI, for scripts and `solidcraft.cli mcp`
```

Le snap peut ouvrir des conceptions dans votre dossier personnel (pas dans les dossiers cachés) et, par le sélecteur de fichiers, n'importe où ailleurs. Pour les clés USB et autres disques montés, exécutez `sudo snap connect solidcraft:removable-media` une fois.

## Web

La même application s'exécute dans le navigateur : [ouvrez SolidCraft sur le web](../app/) (`?sample` ouvre la pièce d'exemple, `?webgl` force WebGL2 quand WebGPU est absent ou fonctionne mal ; le navigateur s'en souvient jusqu'à `?webgpu`, et une application installée depuis Chrome ou Edge démarre aussi avec ce réglage). Les conceptions sont enregistrées dans le stockage de fichiers privé du navigateur, qui exige HTTPS ou localhost.

L'application web à `/app/` est toujours la dernière version publiée. Deux autres builds permettent d'essayer à l'avance : la [release candidate](../app-rc/) (la préversion `-rc` la plus récente ; une page l'indique tant que la première n'est pas sortie) et le [build edge](../app-edge/) (le `main` actuel, reconstruit à chaque modification). **Les deux peuvent mal fonctionner, et une conception enregistrée dedans peut ne pas s'ouvrir dans la version publiée.** Chacun garde ses conceptions, ses paramètres et ses copies de récupération séparés de ceux de la version publiée : en essayer un ne change donc jamais ce que voit la version publiée, et rien n'est copié entre eux. Pour déplacer une conception, enregistrez-la dans un fichier dans l'un et ouvrez le fichier dans l'autre. Les moteurs de recherche ont pour consigne d'ignorer les deux.

Après la première visite, l'application web fonctionne hors ligne : le navigateur en garde une copie. En ligne, chaque lancement récupère le dernier build publié (le navigateur le télécharge une fois quand il change) ; hors ligne, quand le réseau ne répond pas en quelques secondes, ou quand un nouveau build ne peut pas être téléchargé en entier, la copie conservée démarre (et le téléchargement se poursuit pour le prochain lancement).

Les navigateurs qui peuvent installer des applications web ajoutent **Installer l’app…** au menu Fichier : cela installe SolidCraft comme une application avec sa propre fenêtre et son icône de lanceur, qui fonctionne hors ligne comme la page. Dans Chrome, Edge et les autres navigateurs Chromium, cela affiche l'invite d'installation du navigateur, et une fois SolidCraft installé, l'élément disparaît. Safari n'a pas d'invite de ce genre ; l'élément affiche donc ses étapes : Partager › Sur l'écran d'accueil sur iPhone et iPad, Fichier › Ajouter au Dock sur un Mac (Safari 17 ou plus récent).

Pour le compiler vous-même :

```sh
rustup target add wasm32-unknown-unknown
cd apps/solidcraft-web && trunk serve --release --no-autoreload
```

L'utilisation hors ligne exige `--no-autoreload` : le rechargement automatique de Trunk modifie la page en la servant, elle ne correspond donc plus au build que le navigateur garderait. Les builds de débogage (`trunk serve`) ne gardent jamais de copie.

### Liens et intégrations de conceptions

Utilisez `?open=<encoded HTTPS URL>` pour ouvrir une conception `.sc` hébergée comme copie non enregistrée, avec son historique, ses contraintes et ses joints. Encodez l'URL avec `encodeURIComponent` quand elle contient des paramètres de requête. L'hôte doit autoriser les requêtes CORS venant de l'origine de l'application. Les téléchargements, y compris les URL redirigées, doivent utiliser HTTPS ou rester sur l'origine propre de l'application, et tenir dans la limite de taille de Fichier > Ouvrir une conception. Les téléchargements échoués et les conceptions invalides affichent une erreur et laissent la conception vide.

Pour l'auto-hébergement, `?open=/dutchman/jobs/abc/part.sc` est résolu par rapport à l'origine de la page, avec son schéma et son port, y compris en HTTP simple sur un réseau local. Une URL complète sur cette même origine est aussi acceptée ; les autres URL absolues exigent toujours HTTPS. Par exemple, exposez un service de proxy inverse dans Compose, qui route `/` vers `solidcraft:8080` et `/dutchman/` vers un service de conversion. Le convertisseur peut alors renvoyer un lien vers `/?open=/dutchman/jobs/abc/part.sc` sans origine distincte ni configuration CORS. Les chemins doivent commencer par un seul `/` ; les chemins relatifs au protocole (`//`), les barres obliques inverses, les caractères de contrôle et les segments `..` décodés sont refusés. Les redirections doivent aboutir à HTTPS ou à l'origine propre de la page. Le mode intégré et **Ouvrir dans SolidCraft** conservent le chemin.

Ajoutez `embed` pour afficher la zone de vue, la chronologie, l'arbre du navigateur et les commandes des joints sans le ruban, les menus de fichier ni la page de démarrage :

```html
<iframe src="https://docs.solidcraft.io/app/?embed&open=https://example.org/arm.sc"
        width="960" height="540" title="Arm design"></iframe>
```

Les conceptions intégrées n'enregistrent ni conceptions, ni préférences, ni copies de récupération dans le stockage du navigateur, et ne demandent pas de confirmation avant le déchargement. **Ouvrir dans SolidCraft** ouvre le même lien dans l'application complète, dans un nouvel onglet. `?embed` sans `open` conserve la disposition normale de l'application.

Utilisez plutôt `embed=editor` pour une page qui garde elle-même les conceptions et fait modéliser les utilisateurs dans le cadre. Il n'a besoin d'aucun `open` :

```html
<iframe src="https://docs.solidcraft.io/app/?embed=editor"
        width="1280" height="800" title="Modelling"></iframe>
```

Le ruban, l'arbre du navigateur, la chronologie et les propriétés restent ; la barre d'application et la page de démarrage non. Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+W et Ctrl+, ne font rien ici, car ils appartiennent à la page ; Ctrl+Z et Ctrl+Y annulent et rétablissent toujours. Comme avec `embed`, rien n'est conservé dans le stockage du navigateur : la page fait entrer et sortir la conception avec les méthodes de commande `document.export` et `document.import`.

### Auto-hébergement avec Docker

L'application web existe aussi sous forme d'image de conteneur, `ghcr.io/tangency-labs/solidcraft-web`, pour Linux sur x86_64 et ARM64 : `latest` est la dernière version publiée, `0.14.0` ou `0.14` une version donnée, `edge` le `main` le plus récent. Elle sert l'application avec nginx sur le port 8080 et ne garde rien sur le serveur : les conceptions restent dans le navigateur de chaque visiteur.

```sh
docker run -d --name solidcraft -p 8080:8080 --restart unless-stopped ghcr.io/tangency-labs/solidcraft-web:latest
```

Ou avec Docker Compose, en utilisant [`packaging/docker/compose.yaml`](https://github.com/tangency-labs/solidcraft/blob/main/packaging/docker/compose.yaml) (`SOLIDCRAFT_PORT` choisit un autre port) :

```sh
docker compose -f packaging/docker/compose.yaml up -d      # start
docker compose -f packaging/docker/compose.yaml pull && docker compose -f packaging/docker/compose.yaml up -d   # update
docker compose -f packaging/docker/compose.yaml up -d --build   # build the image from your checkout instead
```

Ouvrez ensuite `http://localhost:8080/`. Sur une autre machine, le navigateur n'enregistre les conceptions que sous HTTPS ; placez donc devant un proxy inverse avec un certificat (Caddy, Traefik, nginx) ; l'application fonctionne sous n'importe quel chemin d'URL, tel que `https://example.com/cad/`. Pour construire l'image sans Compose, depuis la racine du dépôt : `docker build -f packaging/docker/Dockerfile -t solidcraft-web .`

### Souris 3D dans le navigateur

L'application web lit une 3Dconnexion SpaceMouse ou SpaceNavigator par l'API Gamepad du navigateur, avec le même interrupteur et la même vitesse dans Préférences › Navigation que l'application de bureau. Edge et Chrome lisent le périphérique tel quel. Un navigateur ne montre une manette à une page qu'une fois qu'elle a été actionnée sur celle-ci ; si rien ne se passe au début, poussez fermement le capuchon une fois. 3DxWare transforme aussi le capuchon en zoom de molette dans les navigateurs ; tant que le capuchon bouge, l'application web ignore la molette et lit directement le capuchon. Avant que le navigateur montre le capuchon à la page, ce zoom passe encore, si bien que la première poussée après l'ouverture de la page peut zoomer un peu.

Firefox ne liste pas les souris 3D ([bogue Mozilla 1226575](https://bugzilla.mozilla.org/show_bug.cgi?id=1226575)). Sous Windows, il liste en revanche le joystick virtuel de 3DxWare, qui peut transmettre le capuchon à la place. Enregistrez ceci sous `%APPDATA%\3Dconnexion\3DxWare\Cfg\Firefox.xml`, puis redémarrez Firefox (et 3DxWare, si le capuchon ne fait encore que zoomer). Cela ne change que Firefox : dans ce cas, 3DxWare envoie les six axes du capuchon au joystick au lieu de la molette de la souris. Supprimez le fichier pour annuler.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<AppCfg Default="false" xmlns="" CfgFormatVersion="1.3" ThisFileVersion="1.1">
  <AppInfo>
    <Signature>
      <Name>STR_FIREFOX</Name>
      <ExecutableName>FIREFOX.EXE</ExecutableName>
      <Transport>KMJ</Transport>
    </Signature>
    <Options/>
  </AppInfo>
  <CfgProperties>
    <ID>ID_STR_FIREFOX</ID>
    <Name>STR_FIREFOX</Name>
    <InheritsFromID>ID_STR_FIREFOX</InheritsFromID>
  </CfgProperties>
  <Devices>
    <Device>
      <ID>ID_Standard_3D_Mouse</ID>
      <AxisBank>
        <Name>STR_DEFAULT_BANK</Name>
        <ID>Default</ID>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_X</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_X</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Y</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Y</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Z</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Z</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Rx</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Rx</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Ry</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Ry</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Rz</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Rz</ActionID></Output></Axis>
      </AxisBank>
    </Device>
  </Devices>
</AppCfg>
```

### Shift+clic droit dans Firefox

Dans Firefox, maintenir Shift enfoncé en faisant un clic droit ouvre le menu propre de Firefox (Enregistrer l'image sous…, Examiner, etc.), et une page web ne peut pas l'empêcher. SolidCraft n'ouvre aucun menu de son côté sous celui de Firefox, et indique dans la ligne d'état que le navigateur a pris le clic. Sous Linux, SolidCraft ne voit pas du tout le clic : la face n'est pas non plus sélectionnée. Chrome, Edge et l'application de bureau ne sont pas concernés.

Les gestes que cela bloque dans Firefox, et ce qu'il faut utiliser à la place :

- **Shift+glisser avec le bouton droit** pour s'aligner sur la vue standard ou diagonale la plus proche (tous les préréglages) : cliquez sur un axe dans la vue des axes, ou faites glisser la vue des axes en maintenant Shift, ce qui s'aligne de la même façon.
- **Shift+glisser avec le bouton droit** pour faire un panoramique avec **Tinkercad (Right orbit, Shift pan)** : le glissement avec le bouton du milieu fait aussi un panoramique.
- **Shift+glisser avec le bouton droit** pour zoomer avec **OpenSCAD (Left-drag orbit)** : Shift+glisser avec le bouton du milieu ou la molette zooment aussi.
- **Shift+Alt+glisser avec le bouton droit** pour zoomer avec **Alias (Shift+Alt mouse navigation)** : la molette zoome aussi.

Pour que Firefox transmette Shift+clic droit à la page, ouvrez `about:config`, cherchez `dom.event.contextmenu.shift_suppresses_event` et mettez-le à `false`. L'effet est immédiat, sans redémarrage. Il s'applique toutefois à tous les sites web : Shift+clic droit ne passera plus sur les pages qui bloquent le clic droit. Firefox Sync ne le copie pas ; réglez-le donc sur chaque ordinateur. Le remettre à `true` l'annule.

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

`snapshot` regarde le modèle depuis la vue isométrique. `--view NAME` prend une autre vue standard (`front`, `back`, `top`, `bottom`, `left`, `right`) ou le nom d'une vue enregistrée dans la conception avec `view.save`. Le nom d'une vue standard passe en premier, quelle que soit la casse, de sorte qu'une vue enregistrée sous le nom `Top` n'est pas atteinte par `--view Top` (`view.save` avertit pour un tel nom). `--camera JSON` accepte n'importe quelle caméra, comme le fait l'outil MCP `screenshot` (ses conventions sont dans [la page MCP](mcp.md#camera-and-close-up-recipe)). Un script qui applique lui-même une vue avec `view.apply` règle aussi la caméra. La grille du sol se trouve à Z 0 ; elle coupe donc une pièce qui la chevauche : `--no-grid` la retire de l'image, et `--no-axes` retire les axes de l'origine. `--transparent` enregistre l'image sur un fond transparent au lieu du dégradé. Là où rien n'est dessiné, l'image est entièrement transparente ; le modèle est entièrement opaque, et ses arêtes anticrénelées et ses corps translucides sont partiellement transparents. L'image est dessinée deux fois pour retrouver l'alpha, ce qui prend environ deux fois plus de temps. La grille et les axes restent, sauf si `--no-grid` et `--no-axes` les retirent. L'image est dessinée sur le GPU avec les pipelines propres de la zone de vue ; elle montre donc ce que la fenêtre montrerait (y compris une analyse de surface telle que `inspect.zebra`) ; une machine sans GPU en utilise un logiciel (lavapipe de Mesa sous Linux, WARP sous Windows), et sans l'un ni l'autre (un Mac sans Metal utilisable, un PC Linux sans Vulkan de Mesa), le rastériseur CPU la dessine, sans les couleurs d'analyse de surface, et le champ `renderer` de la réponse indique `cpu` avec un avertissement. `SOLIDCRAFT_GPU=auto|hardware|software|cpu` choisit (`hardware` et `software` échouent plutôt que de se rabattre sur le CPU), et `solidcraft-cli gpu` liste les adaptateurs et le niveau qu'un instantané utiliserait.

```sh
solidcraft-cli snapshot part.sc --out photo.png --view Photo
solidcraft-cli snapshot part.sc --out close-up.png --no-grid --no-axes --camera '{"target": [30, -20, 0], "yaw": 0.6, "pitch": 0.25, "distance": 60}'
solidcraft-cli snapshot part.sc --out cut-out.png --transparent --no-grid --no-axes
solidcraft-cli snapshot assembly.sc --out parts.png --labels bodies --no-grid --no-axes
```

`--labels bodies` nomme les corps visibles dans l'image, ou les numérote quand leurs noms ne tiennent pas. Dans un assemblage, il utilise le nom de la pièce placée. La réponse JSON donne les corps `labelled` avec leurs étiquettes et le pixel `[x, y]` vers lequel pointe chaque ligne de repère, les corps `unlabelled` qui ont des pixels visibles mais pas la place pour une étiquette, et les corps `hidden` qui sont affichés dans la conception mais n'ont aucun pixel visible dans cette vue. Les coordonnées de pixel partent du coin supérieur gauche. Les corps désactivés dans la conception sont omis.

### Voir ce que va faire une coupe ou une union

Une image répond d'un coup d'œil à ce qu'un volume ne peut pas dire : le corps de l'outil traverse-t-il la matière, et se trouve-t-il là où vous le vouliez ? `--body NAME:opacity=0.3` dessine ce corps en transparence, de sorte que tout ce qui est à l'intérieur se voit ; `--body NAME:color=#cc3333` lui donne une couleur. L'une ou l'autre clé seule conserve ce que la conception dit de l'autre, et l'option est un raccourci pour `appearance.assign`, la commande qu'exécute la boîte de dialogue Apparence : l'image est celle que la fenêtre montrerait avec la même apparence affectée.

`--tool NAME` est le cas courant en une seule option : ce corps opaque dans la couleur de l'outil, tous les autres corps transparents autour de lui. NAME peut aussi être une pièce insérée avec `parts.insert` ou `file.insert_step`, ou un de ses emplacements, désigné par le nom donné à cette insertion : les corps qu'elle contient sont ceux qui sont dessinés, de sorte qu'une image d'étape de montage peut désigner "motor screw 1" sans connaître le nom du corps à l'intérieur. `--section z=27` coupe le modèle selon un plan pour montrer l'intérieur, comme le fait `inspect.section` : un axe et la coordonnée du repère global où couper, `,flip` pour garder l'autre côté, `XY`, `XZ` ou `YZ` pour un plan passant par l'origine, ou le JSON propre à la commande.

![Une goupille à l'intérieur d'une plaque translucide, coupée par un plan de coupe](../generated/tool-preview.png)

```sh
# The pin the cut would remove, inside the plate it stops 6 mm short of.
solidcraft-cli snapshot plate.sc --out preview.png --tool Pin
solidcraft-cli snapshot plate.sc --out cut.png --tool Pin --section z=12
solidcraft-cli snapshot plate.sc --out glass.png --body "Plate:opacity=0.25" --body "Pin:color=#1a7f4b"
```

Un corps dessiné en transparence l'est partout où une image est dessinée, pas seulement ici : une apparence dont l'opacité est inférieure à 1 (`Glass - Clear` dans la bibliothèque, ou toute valeur `opacity` que vous affectez) se lit désormais comme du verre dans `snapshot`, dans les captures d'écran MCP et dans la miniature d'une conception, comme elle l'a toujours fait dans la fenêtre. Une face peinte avec un aspect transparent qui lui est propre est quand même dessinée avec l'opacité de son corps.

Windows PowerShell 5.1 supprime les guillemets doubles à l'intérieur d'un argument qu'il transmet à un programme : écrivez-les `\"` dans ce cas.

Une commande qui échoue arrête le script. Une fonction peut aussi échouer plus tard, quand une modification de paramètre la reconstruit ; `run` se termine alors avec le statut 1, liste les fonctions en échec et n'écrit aucun de ses fichiers `--out` et `--save`, car les corps n'ont pas ce que ces fonctions devaient produire. `--allow-errors` les écrit quand même. `eval` imprime son rapport en entier, avec le `error` de chaque fonction en échec dans `timeline`, puis se termine avec le statut 1 pour la même raison et liste les fonctions en échec sur stderr ; `eval --allow-errors` se termine avec le statut 0, pour une conception que vous inspectez justement parce qu'elle échoue.

Un corps que le noyau ne peut pas mesurer est exclu de chaque total, de sorte que les totaux ne représentent pas toute la pièce : sans autre corps, ils indiquent une pièce vide, et avec un corps mesurable, ils ne contiennent que la part de ce corps. `run` et `eval` nomment ces corps sur stderr et se terminent avec le statut 1, comme pour une fonction en échec ; `eval` nomme à la fois une fonction en échec et un corps non mesurable quand une conception a les deux. Le JSON est inchangé : le rapport de mesure de `run` les liste toujours dans `unmeasured_bodies`, chacun avec un `reason`, et chacun porte toujours son propre `error` dans `bodies` ; le rapport de `eval` donne les corps, de sorte que vous y lisez ce `error` sur le corps lui-même. `--allow-errors` se termine avec le statut 0 pour une conception que vous vérifiez malgré cela. Un corps simplement ouvert, qui n'entoure aucun volume, n'en fait pas partie : il est compté dans `total.open_bodies_skipped` et l'exécution réussit.

Un `--out` de maillage qui ne peut pas mailler un corps écrit quand même les autres. Chaque corps omis est nommé sur sa propre ligne sur stderr, avec la raison, même avec `--quiet`.

`--quality standard|fine|finest` règle la précision avec laquelle un STL, OBJ ou 3MF écrit par `--out` suit les faces courbes, comme le fait `quality` de `file.export` : une tolérance de corde de 2e-4, 5e-5 ou 1e-5 de la taille de chaque corps, mais jamais inférieure à 1 µm, de sorte que sur un petit corps `fine` et `finest` peuvent donner le même résultat. La valeur par défaut est `standard`.

```sh
solidcraft-cli run --in part.sc --out part.stl --quality fine
```

`--flat-faces compact` et `--curved-faces chord` rendent plus petit le maillage écrit avec `--out`, comme le font `flat_faces` et `curved_faces` de `file.export`. Avec `--flat-faces compact`, chaque face plane est maillée à partir de son seul contour, de sorte qu'une boîte fait 12 triangles. Avec `--curved-faces chord`, chaque face courbe est affinée uniquement jusqu'à la tolérance de corde, sans être façonnée selon un angle minimal. Les deux gardent le maillage fermé, et le comportement par défaut est `shaped`. Un `--out` dans un autre format, tel que STEP, est écrit comme avant.

```sh
solidcraft-cli run --in part.sc --out part.3mf --flat-faces compact --curved-faces chord
```

`--param NAME=EXPR` définit un paramètre de la conception comme le ferait `parameters.change`, pour cette exécution seulement : le fichier sur le disque n'est pas touché. Répétez-le pour en définir plusieurs ; ils s'appliquent dans l'ordre donné, avant l'exécution des commandes propres au script, de sorte qu'un paramètre ultérieur peut utiliser la valeur d'un précédent. `--params-file FILE.json` fait la même chose à partir d'un objet tel que `{"width": "30 mm", "depth": 20}` et s'applique avant tout `--param`. Le nom doit déjà être un paramètre de la conception (ou d'une de ses fonctions), ou un paramètre que le script définit lui-même ; une faute de frappe fait donc échouer l'exécution et nomme le paramètre, au lieu d'en ajouter un nouveau. Un paramètre que le script définit avec `parameters.add` (ou `parameters.change`) prend la valeur donnée au lieu de celle du script à la première étape qui le définit, de sorte qu'un simple script de commandes JSON peut servir de modèle dont les dimensions viennent de la ligne de commande ; un `parameters.change` ultérieur dans le script le modifie encore : `solidcraft-cli run cabinet.json --param "W=900 mm"`. Un script donné par `--in` s'exécute pendant son chargement, avant toute surcharge, donc les surcharges y sont refusées. Un `=` manquant, un nom ou une expression vide, ou une expression qui ne s'évalue pas fait échouer l'exécution avec le message propre à la commande, et rien n'est écrit. `eval` accepte les deux mêmes options.

```sh
solidcraft-cli run part.sc --param width=30mm --param depth=width/2 --out part.step
```

`--param-check warn|strict` vérifie chaque étape par rapport au contrat de paramètres de sa commande, pour les commandes qui en ont un (`describe_command` dans le serveur MCP les montre) ; la valeur par défaut, `off`, ne vérifie rien. Une clé facultative mal orthographiée, telle que `operaton` pour le `operation` de `solid.box`, est sinon ignorée, et l'étape se construit sans elle. `warn` exécute l'étape et imprime ``script.json: step 1: unknown key `operaton`; did you mean `operation`?`` sur stderr ; `strict` arrête l'exécution à cette étape, et rien n'est écrit.

`run` imprime le résultat de chaque commande avec `--results` (sinon la mesure), et `eval` imprime la mesure, en JSON sur stdout. `--json-out FILE` écrit ce JSON dans un fichier à la place. Le fichier est en UTF-8 pur, ce que ne donne pas partout une redirection : le `>` de Windows PowerShell ré-encode la sortie d'un programme, en UTF-16 ou en UTF-8 avec marque d'ordre des octets selon ses paramètres, et les lecteurs JSON stricts tels que le `json.load` de Python la refusent alors.

```sh
cargo run --release -p solidcraft-cli -- run examples/bracket.json --results --json-out results.json
cargo run --release -p solidcraft-cli -- eval examples/bracket.json --json-out measures.json
```

Pour trouver les étapes lentes d'un script, `--timings` imprime la durée de chaque commande à la place de la mesure : `{"timings": [{"index", "command", "ms"}], "total_ms"}`, avec `index` compté à partir de 0. `--profile` ajoute le `profile: {"boolean_ms", "tessellate_ms", "other_ms"}` de chaque commande, son temps réel dans les booléens du noyau, dans la tessellation et dans tout le reste, et imprime le tableau du profileur sur stderr : où le temps est passé, les appels du noyau aux commandes (`docs/perf.md`, "Where the time goes") ; `--profile-out trace.json` écrit aussi les intervalles sous forme de trace Chrome. `--profile` fonctionne aussi sur une conception ou un fichier STEP. Avec `--results` en plus, les résultats vont dans le même objet que `results` ; `--results` seul imprime toujours un tableau simple.

```sh
cargo run --release -p solidcraft-cli -- run examples/bracket.json --profile
```

L'historique d'une conception se transforme en un script qui la reconstruit, ce qui fait d'un bogue qui n'apparaît que sur une conception une reproduction en un seul fichier :

```sh
cargo run --release -p solidcraft-cli -- script part.sc --out repro.json
cargo run --release -p solidcraft-cli -- eval repro.json               # the same part
```

Le script commence par les paramètres utilisateur (`parameters.add`) et par les unités de la conception, les règles de tôlerie et de plastique et les matières, puis ajoute chaque fonction de la chronologie avec `timeline.add`, exactement comme le fichier de conception la contient : mêmes ids, mêmes noms et mêmes noms de paramètres, de sorte que les étapes suivantes retrouvent les esquisses et les corps qu'elles utilisent, et qu'une fonction qui a échoué dans la conception échoue de la même façon. Modifiez les valeurs d'une étape pour essayer un changement, ou supprimez les étapes après une fonction pour voir la conception telle qu'elle y était. Les apparences, les dossiers, les vues nommées et les configurations sont omis (la CLI indique lesquels), et les conceptions avec des composants ou des joints ne sont pas encore prises en charge. Dans l'application et via MCP, le même script vient de `timeline.export_script`.

Les unités sont les millimètres et les degrés, sauf si une expression dit autre chose (`"1 in"`, `"30 deg"`), et Z est vers le haut.

## Nom et compatibilité

SolidCraft a été renommé à partir d'un ancien nom de travail, et ce nom a disparu : les programmes `solidcraft` et `solidcraft-cli`, les conceptions `.sc`, les variables d'environnement `SOLIDCRAFT_*`, les dossiers de paramètres et le serveur MCP `solidcraft` utilisent tous le nom actuel. Les conceptions enregistrées par des versions antérieures s'ouvrent toujours, quelle que soit leur extension de fichier. Chaque couche de compatibilité est listée dans les [notes de compatibilité](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md).

Utilisez la documentation de SolidCraft et les URL de l'application web. GitHub redirige les liens vers le dépôt renommé ; les URL Pages et Flatpak de l'ancien nom ne sont pas maintenues comme alias permanents.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fgetting-started.md%20%28fr%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=fr&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fgetting-started.md%20%28fr%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=fr&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f).

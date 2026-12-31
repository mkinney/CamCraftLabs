> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# Démarrer CamCraft : options et variables d'environnement

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Exécutez `camcraft-ui --help` pour afficher chaque option de démarrage et chaque variable d'environnement. Aucune fenêtre ne s'ouvre. `camcraft-ui --version` affiche la version.

Une option peut suivre sous la forme `--option value` ou `--option=value`. Une option l'emporte sur sa variable d'environnement. Une option que le programme ne connaît pas donne une erreur qui la nomme. Le programme ne démarre pas dans ce cas.

## Options

| Option | Valeur | Variable d'environnement | Par défaut | Ce qu'elle fait |
|---|---|---|---|---|
| `--help`, `-h` | aucune | aucune | désactivé | Affiche le texte d'aide et quitte. |
| `--version` | aucune | aucune | désactivé | Affiche la version et quitte. |
| `--headless` | aucune | aucune | désactivé | S'exécute sans fenêtre : un court auto-contrôle de la vue 3D. Avec un fichier, l'exécution ouvre ce fichier et l'affiche à la place de l'exemple ; un fichier qui ne s'ouvre pas fait échouer l'exécution. |
| `--ui` | `<name>` | aucune | `egui` | Choisit l'interface. Seul `egui` existe. |
| `--gpu-backend` | `dx12`, `metal`, `vulkan` ou `gl` | `CAMCRAFT_GPU_BACKEND` | automatique | Essaie d'abord ce système graphique. |
| `--gpu` | partie d'un nom d'adaptateur | `CAMCRAFT_GPU` | automatique | Utilise la carte graphique dont le nom contient ce texte. |
| `--mcp-port` | numéro de port | `CAMCRAFT_MCP_PORT` | désactivé | Ouvre le serveur MCP pour les agents IA sur ce port local. |
| `--mcp-idle-timeout` | secondes entières (u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | Délai d'inactivité pour les clients MCP actifs et les clients authentifiés du lien avec l'interface utilisateur. `0` désactive l'expiration pour inactivité et la limite de cession de session. Une session `--mcp-port` sans jeton cède sa place après 30 minutes (ou après ce délai s'il est plus long) quand un autre client se connecte. Un client en file d'attente qui a envoyé un message avant une fermeture propre compte toujours comme en attente. Le message hello du lien avec l'interface utilisateur conserve son échéance de cinq secondes. |
| `--no-activate` | aucune | aucune | désactivé | Affiche la fenêtre mais n'en fait pas la fenêtre au premier plan. La fenêtre qui a le focus le garde. |
| `--minimized` | aucune | aucune | désactivé | Démarre avec la fenêtre réduite. Elle ne prend pas le focus et ne couvre aucune autre fenêtre. Cela définit aussi `--no-activate`. |
| `--read-only` | aucune | aucune | désactivé | Ouvre le fichier de projet en lecture seule. Enregistrer n'écrit pas sur le fichier : cela ouvre Enregistrer sous, qui écrit votre propre copie. La barre de titre indique lecture seule. Les modifications sont permises. Un fichier de modèle est importé comme d'habitude. |

## Variables d'environnement sans option

| Variable | Par défaut | Ce qu'elle fait |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | Niveau de détail du journal. `RUST_LOG` est la valeur de repli. |
| `CAMCRAFT_CONFIG_DIR` | dossier des réglages utilisateur | Dossier de la liste des fichiers récents. |
| `CAMCRAFT_MACHINES` | dossier des données utilisateur | Dossier des fichiers machine de l'utilisateur. |
| `CAMCRAFT_FIXTURES` | dossier des données utilisateur | Dossier de la bibliothèque de montages de l'utilisateur. |
| `CAMCRAFT_THEMES` | `assets/themes` à côté du programme | Dossier qui contient les fichiers de thème. |

Le tableau des options se trouve dans `crates/ui/src/cli_options.rs`. Le texte d'aide et la vérification des options lisent tous deux ce tableau.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=fr&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=fr&commit=14d410fb8f4a36cd00469f99c566747aa6c570dc).

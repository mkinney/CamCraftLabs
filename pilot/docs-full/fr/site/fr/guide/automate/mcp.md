+++
title = "Agents d'IA (MCP)"
description = "Laissez un agent d'IA piloter CamCraft : mise en place, modes d'exécution, outils, annulation et sécurité."
weight = 2
aliases = ["guide/mcp/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

CamCraft comprend un serveur [Model Context Protocol](https://modelcontextprotocol.io) (MCP). Un agent d'IA qui y est connecté peut construire une tâche d'usinage comme vous le feriez dans la fenêtre : importer un modèle, définir le brut, ajouter des outils et des opérations, générer les trajectoires d'outil, les vérifier, post-traiter le programme CN et annuler ce qu'il a fait. Chaque modification effectuée par un agent exécute la même commande annulable que celle utilisée par la fenêtre ; les vérifications et l'historique d'annulation se comportent donc de manière identique.

## Démarrage du serveur

Le serveur fait partie de l'outil en ligne de commande :

```
camcraft-cli mcp
```

Il communique en JSON-RPC 2.0 via l'entrée et la sortie standard, à raison d'un message par ligne (le transport stdio de MCP), de sorte que rien d'autre n'est jamais écrit sur stdout. Normalement, vous ne le lancez pas à la main : un client MCP le démarre en tant que processus enfant et dialogue avec lui.

### Modes d'exécution

| Mode | Démarrage | Ce que l'agent pilote |
|---|---|---|
| **Sans interface** | `camcraft-cli mcp` | Un seul document conservé en mémoire par le serveur. Aucune fenêtre. |
| **Rattaché à l'application ouverte** | Démarrez l'application avec `camcraft-ui --mcp-port <port>` (ou définissez `CAMCRAFT_MCP_PORT`), puis le client exécute `camcraft-cli mcp --connect 127.0.0.1:<port>` | Le document de la fenêtre ouverte, en direct : vous regardez l'agent travailler, et ses étapes s'inscrivent dans l'historique d'annulation de la fenêtre. |

Le mode rattaché est désactivé tant que vous ne le demandez pas. L'application écoute uniquement sur l'adresse de bouclage (127.0.0.1), sert un seul client à la fois et, par défaut, déconnecte un client qui n'envoie aucune ligne complète pendant 300 secondes. Une session `--mcp-port` active cède aussi sa place après 30 minutes (ou après `--mcp-idle-timeout` si cette durée est plus longue) quand un autre client attend pour se connecter. Un client en file d'attente qui a envoyé un message avant une fermeture propre compte toujours comme en attente, car TCP ne peut pas distinguer une fermeture propre d'une semi-fermeture côté écriture qui attend une réponse. Le port `0` choisit un port libre.

Définissez `camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` pour un délai d'inactivité plus long. `CAMCRAFT_MCP_IDLE_TIMEOUT` fournit la même valeur ; l'option est prioritaire. Utilisez un nombre entier de secondes, non négatif, qui tient dans un entier non signé de 64 bits. `0` désactive l'expiration pour inactivité, y compris après l'authentification sur le lien avec l'interface utilisateur, et désactive la cession de session après 30 minutes. Une variable d'environnement vide utilise la valeur par défaut. Une valeur non valide arrête le démarrage avec une erreur qui est nommée. Le lien avec l'interface utilisateur exige toujours un message hello valide dans les cinq secondes. Les limites de ligne, l'exclusivité d'un seul client et l'arrêt restent inchangés. Définissez cette option sur l'application, et non sur le pont stdio. Le pont ne se reconnecte pas automatiquement lorsque l'application ferme une connexion.

<a id="setting-up-an-mcp-client"></a>

### Configuration d'un client MCP

Utilisez un serveur **stdio local** dans votre client. Le client démarre `camcraft-cli` ; ne saisissez pas l'adresse TCP de l'application comme URL HTTP ou SSE. Le mode rattaché utilise toujours la CLI comme pont stdio.

Ces instructions ont été vérifiées avec le code source de CamCraft postérieur à la v0.26.0 et avec la documentation des clients indiquée en lien. Les menus des clients peuvent changer.

#### Trouver l'exécutable installé

Utilisez le chemin complet, et non une simple commande qui dépend du PATH du client. Conservez l'installation complète, y compris ses ressources.

| Système d'exploitation et installation | Chemin de la CLI | Chemin de l'application pour le mode rattaché |
|---|---|---|
| macOS, application déplacée dans `/Applications` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Programme d'installation Windows, dossier par utilisateur par défaut | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Archive zip portable Windows | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| DEB ou RPM Linux | `/usr/lib/camcraft/camcraft-cli` (également accessible par le lanceur `/usr/bin/camcraft-cli`) | `/usr/lib/camcraft/camcraft-ui` (également accessible par le lanceur `/usr/bin/camcraft`) |
| Archive tarball Linux | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

Sous macOS, un autre emplacement de l'application change le préfixe. Le programme d'installation Windows effectue par défaut une installation par utilisateur. Son mode **all users** propose `%ProgramFiles%\camcraft` à la place. Les deux dossiers peuvent être changés. Utilisez le dossier réel indiqué par la cible du raccourci. Remplacez `%LOCALAPPDATA%` ou `%ProgramFiles%` par le chemin complet avant de le placer dans une entrée de client ; ces abréviations du tableau ne sont pas des variables portables d'un client à l'autre. Une archive portable peut être extraite n'importe où. Pour AppImage, Flatpak ou Snap, utilisez le mécanisme de lancement de ce paquet ; ne supposez pas que son exécutable interne se trouve au même chemin que dans l'archive tarball.

Les dossiers Windows et Linux ont besoin de `assets/posts` et de `assets/machines` à côté de l'exécutable. Le bundle macOS les conserve sous `Contents/Resources/assets`. Les liens symboliques vers l'exécutable installé sont pris en charge depuis la v0.25.0. Une **copie** du seul binaire n'est pas une installation : elle ne peut pas trouver ces ressources. Ne le déplacez pas hors de son dossier.

Les exemples ci-dessous utilisent le chemin macOS. Remplacez-le par le chemin de votre installation avant utilisation. En JSON, échappez les barres obliques inverses de Windows, par exemple `"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`. En TOML, une chaîne littérale telle que `'C:\CAM Tools\CamCraft\camcraft-cli.exe'` n'a pas besoin de barres obliques inverses doublées. Ne mettez pas de guillemets de shell à l'intérieur d'une valeur de commande JSON ou TOML.

#### Choisir le mode sans interface ou rattaché

| Client | Configuration sans interface | Configuration rattachée |
|---|---|---|
| Claude Code | `claude mcp add` avec l'argument final `mcp`, comme indiqué ci-dessous | Même commande avec `mcp --connect 127.0.0.1:7777` |
| Claude Desktop | JSON `mcpServers.camcraft`, `args: ["mcp"]` | Même entrée avec `args: ["mcp", "--connect", "127.0.0.1:7777"]` |
| Codex | TOML `[mcp_servers.camcraft]`, `args = ["mcp"]` | Même table avec `args = ["mcp", "--connect", "127.0.0.1:7777"]` |
| Cursor | JSON stdio `mcpServers.camcraft`, `args: ["mcp"]` | Même entrée avec `args: ["mcp", "--connect", "127.0.0.1:7777"]` |

Pour le mode **rattaché**, démarrez d'abord l'application installée. Dans un Terminal macOS :

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Sous Linux, mettez de la même façon le chemin complet de l'application installée entre guillemets. Dans Windows PowerShell, utilisez l'opérateur d'appel et votre chemin réel, par exemple :

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

Laissez cette application ouverte. Utilisez le même port dans la configuration du client. Déconnectez les autres clients attachés : l'application n'en sert qu'un à la fois. Pour le port `0`, lisez le port choisi dans le journal de l'application et remplacez `7777` ci-dessous. Le mode sans interface ne nécessite pas l'application et ne partage ni le document ni l'historique d'annulation de la fenêtre ouverte. Chaque processus sans interface détient son propre document en mémoire. Enregistrez explicitement le projet si vous devez conserver les modifications ultérieures après la fermeture du processus.

#### Claude Code

Exécutez **une seule** de ces commandes dans votre shell. Les options placées avant `--` appartiennent à Claude Code ; la commande et les arguments placés après appartiennent à CamCraft. La portée utilisateur enregistre l'entrée dans `~/.claude.json`, pour tous les projets.

Sans interface :

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

Attaché :

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Sous Windows, utilisez la même commande avec le chemin d'un exécutable Windows entre guillemets. Ne faites pas précéder ce chemin de `&` : c'est Claude Code, et non PowerShell, qui le lance. Pour changer de mode, supprimez l'ancienne entrée avec `claude mcp remove --scope user camcraft`, puis ajoutez l'autre forme. Démarrez une nouvelle session Claude Code. Utilisez `claude mcp get camcraft` ou `/mcp` pour examiner l'état de la connexion et les autorisations des outils. Consultez la [référence MCP de Claude Code](https://code.claude.com/docs/en/mcp).

#### Claude Desktop

Ouvrez **Settings > Developer > Edit Config**. Fusionnez l'entrée `camcraft` dans l'objet `mcpServers` existant ; conservez vos autres serveurs.

| OS | Fichier de configuration |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

Sans interface :

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Attaché, après le démarrage de l'écoute de l'application :

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Enregistrez, quittez complètement Claude Desktop, puis rouvrez-le. Cherchez les outils CamCraft dans **Connectors**. CamCraft lui-même ne nécessite aucun wrapper Node.js ou `npx`. Consultez le [guide officiel de configuration des serveurs locaux](https://modelcontextprotocol.io/docs/develop/connect-local-servers).

#### Codex

Fusionnez **une seule** table dans `~/.codex/config.toml` (ou dans la configuration située sous votre `CODEX_HOME` personnalisé). Ne déclarez pas la même table deux fois. Le fichier `.codex/config.toml` d'un projet approuvé peut aussi contenir cette entrée.

Sans interface :

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

Attaché :

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

Démarrez une nouvelle session Codex. `codex mcp list` affiche les serveurs enregistrés ; utilisez `/mcp` dans le client en terminal pour examiner les outils disponibles. Consultez la [référence MCP de Codex](https://developers.openai.com/codex/mcp).

#### Cursor

Utilisez `.cursor/mcp.json` dans le projet, ou `~/.cursor/mcp.json` pour tous les projets sur cet ordinateur. Fusionnez le serveur dans l'objet existant. Il s'agit de paramètres locaux de l'éditeur ou de la CLI, et non de la configuration d'un Cloud Agent hébergé.

Sans interface :

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

Attaché :

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

Enregistrez le fichier. Examinez le serveur dans les paramètres MCP de Cursor, activez-le et reconnectez-le si nécessaire. Laissez l'approbation des outils activée pendant la première vérification. Consultez la [référence MCP de Cursor](https://cursor.com/docs/context/mcp).

<a id="connection-diagnostics"></a>

#### Diagnostic de connexion

| Symptôme | Vérification et action |
|---|---|
| Exécutable introuvable, `ENOENT`, ou échec du démarrage du processus | Vérifiez le chemin complet depuis l'environnement du client. Gardez les espaces à l'intérieur d'une seule chaîne de commande. Utilisez `camcraft-cli.exe` sous Windows. Le PATH d'un terminal peut différer du PATH d'un client de bureau. |
| `no posts folder found` ou `no machines folder found` | Restaurez le paquet complet. Utilisez son exécutable installé ou un lien symbolique, et non une copie du binaire. L'obtention d'une liste d'outils ne prouve pas à elle seule que les ressources des post-processeurs sont présentes. |
| `camcraft-cli: mcp --connect ...` signale que la connexion est refusée | Démarrez d'abord l'application avec `--mcp-port 7777`. Utilisez le même port. Ne configurez pas HTTP/SSE. |
| Le client attaché attend ou se déconnecte | Déconnectez l'autre client. Reconnectez-vous après le délai d'inactivité de cinq minutes. Vérifiez le journal de l'application et le journal MCP du client. |
| Aucun outil après une modification de la configuration | Vérifiez la syntaxe JSON/TOML, redémarrez ou reconnectez le client, et examinez l'état et les autorisations de son serveur. |
| Un outil refuse un chemin de fichier | Lisez le motif indiqué. Utilisez un chemin absolu sur l'ordinateur qui exécute le serveur. Vérifiez les droits d'accès et les restrictions de l'outil. Dans l'application ouverte, `open_project` et `new_document` refusent de remplacer le document ouvert ; utilisez File > Open ou File > New dans l'application. N'affaiblissez pas un refus pour faire réussir un test. |

## Ce qu'un agent peut faire

Le déroulement habituel est `import_model`, `set_stock`, `add_tool`, `add_operation`, `generate`, `verify`, `post`. La réponse du serveur au premier message du client l'indique également, et `get_job` renvoie le document entier à tout moment. La liste d'outils actuelle qui fait foi est celle que renvoie l'appel `tools/list` du client ; les groupes ci-dessous sont les outils de la branche `main` actuelle.

| Domaine | Outils |
|---|---|
| Document et historique | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| Aide | `list_tips` |
| Modèles, groupes de modèles et géométries partagées | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| Profils DXF et SVG | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| Texte à graver | `insert_text` |
| Opérations rapides (formes définies par des cotes) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| Texte en police de contours (formes fermées) | `insert_outline_text` |
| Réglages et décalages d'origine | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| Montages et porte-pièce | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| Outils et porte-outils | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| Matières et données de coupe | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| Fiche de réglage | `export_setup_sheet_pdf` |
| Tâche de simulation | `export_sim_job` |
| Corps et numéros d'outils | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| Composants et assemblages d'outils | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| Opérations | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| Dossiers de motifs | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| Motifs de trous à partir de valeurs numériques (sans modèle) | `add_hole_pattern` |
| Imbrication sur tôle (disposition sans état) | `nest_sheet` |
| Ajout ou retrait d'un trou sélectionné dans une liste de trous | `add_picked_hole`, `remove_picked_hole` |
| Plan incliné (3+2) d'une opération plane à partir d'une face plane sélectionnée | `set_tilt_from_face` |
| Sélection de géométrie | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| Génération, vérification, post-traitement | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Contrôle nominal Agie | `create_agie_inspection`, `export_agie_inspection` |
| Importation de mesures du palpeur | `import_probe_results` |

Les outils d'onglets de document ne fonctionnent que dans une fenêtre attachée de l'application en cours d'exécution. `list_documents` renvoie des identifiants stables et indique l'onglet actif. `activate_document` et `close_document` refusent d'agir pendant qu'un post-traitement s'exécute ou s'arrête. Les autres outils MCP s'adressent à l'onglet actif ; les changements d'onglet dans l'interface graphique ne sont pas communiqués à l'agent. Le travail mis en attente patiente jusqu'à ce que son onglet redevienne actif.

Une géométrie partagée est une liste de sélection nommée que les opérations pourront partager ; les opérations ne peuvent pas encore avoir de lien vers elle. `create_shared_geometry` prend `picks` (des identifiants `list_features` sur des modèles de pièce ou des profils DXF ; les répétitions exactes sont supprimées) et un libellé facultatif, et donne à la géométrie une clé `GeometryN` stable. Les outils de renommage et de suppression acceptent la clé ou le libellé. Le renommage conserve la clé et les sélections ; la suppression ne touche à aucun modèle, et l'annulation rétablit ses sélections. Chaque modification constitue une seule étape d'annulation, et une mauvaise sélection, un libellé vide ou déjà pris ou un nom inconnu est refusé, avec un message qui le nomme et sans aucune modification. `list_shared_geometries` est en lecture seule. Les géométries partagées sont enregistrées dans le fichier de projet ; un projet qui en contient une ne peut pas être ouvert par une version plus ancienne.

`list_tips` renvoie les conseils d'aide sous forme de données. Il est en lecture seule et ne modifie ni le document ni l'historique d'annulation. Les mêmes quatre conseils se trouvent dans **Help > Tips** dans la fenêtre, et la page de démarrage peut afficher un conseil sous les actions normales. Le conseil de la page de démarrage est masqué pendant qu'une génération, une importation, un travail de l'IA ou un précalcul du brut est en cours. **Don't show again** est conservé dans les préférences propres à chaque utilisateur, et **Help > Tips** reste disponible et permet de rétablir le conseil de la page de démarrage. **Show me** ouvre la page du guide correspondant à un conseil.

`finish_setup_guide` crée un nouveau réglage en un seul appel. Son paramètre facultatif `builtin` ou `path` donne au réglage sa propre machine, et son paramètre facultatif `post` (le nom d'un post-processeur intégré issu de `list_posts`) lui donne son propre post-processeur ; si `post` est omis, le réglage suit le post-processeur du document. Un appel qui définit un post-processeur demande d'abord confirmation, comme tout changement de post-processeur.

`list_operation_types` renvoie les paramètres de chaque type d'opération, leurs types et leurs valeurs par défaut ; `list_tool_catalog` et `list_holder_library` renvoient les outils et porte-outils intégrés qu'un agent peut ajouter. `list_tool_catalog` accepte un filtre : `kind` (par exemple `"drill"`), une plage `min_diameter` / `max_diameter` en mm, `query` (texte contenu dans le nom) et `compact: true` pour des lignes courtes. Le catalogue entier est trop long pour la limite de réponse du panneau AI Chat.

`import_model` répond avec `source`, c'est-à-dire `path` et `sha256` du fichier auquel le modèle est lié, lors d'une première importation comme lors d'une mise à jour. Il accepte les fichiers SolidCraft `.sc` et `.solidcraft`. Une mise à jour fournit aussi `changes`, rend obsolètes les opérations du modèle et ne lance ni génération ni post-traitement. `set_model_link` fait partie du jeu d'outils de base que le panneau AI Chat envoie à un modèle local.

`turn_part` fait tourner les pièces d'un réglage comme le font les lignes de rotation de la page Setups. `deg` se compose de trois angles autour de X, Y et Z : les pièces tournent **jusqu'à** ces angles à partir de leur orientation telle que modélisée, ou, avec `by: true`, **de** ces angles à partir de leur position actuelle. `pivot` maintient en place le point de la pièce situé sur l'origine du système de coordonnées pièce (`wcs_origin`, valeur par défaut) ou bien le centre de l'encombrement des pièces (`part_centre`). `setup` désigne le réglage ; sans lui, le réglage actif est utilisé. Un appel constitue une seule étape d'annulation. Il est refusé, avec un message qui nomme l'élément en cause, pour un réglage inconnu, un `deg` qui n'est pas composé de trois nombres, un autre pivot, un réglage sans pièce et une rotation qui ne change rien.

`add_operation` et `edit_operation` acceptent `rest.source` avec l'un ou l'autre des mots que `list_operation_types` énumère, `entered_tool` ou `previous_operations`. Une clé que le groupe rest ne possède pas, comme `rest.previous_tool`, est toujours refusée, avec un message qui la nomme.

Pour une opération `Drill`, `top_z` est le plan R des cycles fixes de perçage (là où le mouvement rapide s'arrête et où le mouvement d'avance commence, et non l'entrée du trou). Pour une nouvelle opération `Drill`, `top_z` vaut par défaut 2 mm au-dessus du haut du modèle (ou 2 mm au-dessus du haut du brut pour `add_hole_pattern`). Placer `top_z` au sommet d'un trou permet toujours la génération et le post-traitement, avec une note `R plane on hole top:`.

Pour une opération `Contour`, `add_operation` et `edit_operation` acceptent les paramètres facultatifs `finish` (`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`, valeurs par défaut `0.25`, `1`, `0`) et `finish_feed` (valeur positive en mm/min). Passer `"finish": {}` active la séquence avec ses valeurs par défaut, `"finish": null` la supprime, `"finish_feed": null` efface l'avance spécifique de sorte que les passes de finition et les passes à vide héritent de `feed`, et l'omission de l'une ou l'autre clé conserve sa valeur actuelle.

`add_accessory` accepte `preset` pour un mors doux, à choisir parmi les neuf tailles standard (voir [Porte-pièce](@/guide/set-up/workholding.md)). `add_accessory` et `set_accessory` acceptent `bolt_centres`, `screw` et `material` pour un mors doux ; `null` efface les entraxes de fixation ou la vis. Un préréglage inconnu, un `preset` sur un autre type d'accessoire et une matière inconnue sont refusés, avec un message qui les nomme.

### Référence des outils et prompt pour modèle local

`camcraft-cli mcp reference` affiche un tableau Markdown de tous les outils, avec leurs arguments et leur description complète. Elle lit le même tableau que `tools/list` : elle n'est donc jamais périmée. `camcraft-cli mcp prompt` affiche un prompt compact pour un modèle local (par exemple via Ollama, LM Studio ou `llama-server`) : les règles de travail, puis une ligne par outil. Le préréglage Local Prompt-JSON du panneau AI Chat envoie les mêmes règles.

### Alignement et origines

`align_part_cylinder` prend une sélection `pick` de paroi cylindrique issue de `list_features`. Choisissez `target: "x"`, `"y"` ou `"z"` (Z par défaut). L'option `flip` inverse l'axe ; `angle_deg` fait tourner la pièce alignée autour de cet axe. Cela modifie l'alignement de la pièce, pas le système de coordonnées pièce.

`place_setup_origin` conserve la rotation du système de coordonnées pièce. Réglez `source` sur `model_box` ou `stock_box`, avec `point: "corner"` ou `"centre"`. Utilisez `source: "vertex"` avec une sélection `pick` d'un sommet pour placer l'origine sur une fonction. Les deux outils acceptent un `setup` nommé ; en son absence, le réglage actif est utilisé. Chaque modification constitue une seule étape d'annulation.

### Options du post-processeur

`get_post_options {}` lit les options du document. Indiquez `setup` pour lire les options résolues d'un réglage nommé et l'état `follows_document`. `set_post_options` utilise la même cible explicite : sans `setup`, c'est le document qui est modifié, même si un autre réglage est actif. Les champs omis conservent leurs valeurs actuelles.

Par exemple, `set_post_options {"setup":"Finish","per_op":true}` donne à Finish ses propres options. `set_post_options {"setup":"Finish","follow":true}` fait de nouveau suivre le document à ce réglage. Ne combinez pas `follow: true` avec des champs d'options. Les options comprennent `skip_stops`, `per_op`, `threading` (`g32` ou `g76`), `end_units` (`leave`, `inch`, `mm`), `smoothing`, `between_setups` et `explain`. Consultez `tools/list` pour les valeurs acceptées.

`detect_holes` signale dans son champ `skipped` les trous qu'il ne crée pas : lisez ce champ avant de supposer que chaque trou est devenu une opération. Un alésage (Bore) refusé n'est pas remplacé en silence par un perçage au foret (Drill). Avec `model`, chaque trou a un champ `floor` : `through`, `confirmed` ou `unresolved` (une sortie dans le vide, pas un fond).

### Simulation CN externe

`simulate_gcode` est disponible via le MCP headless sur stdio local. Fournissez un fichier ordinaire local, fiable et en UTF-8, situé sous le répertoire de travail du serveur. La vérification du chemin est une convention pour les entrées fiables. Une entrée de répertoire peut changer entre la vérification et l'ouverture. Les fichiers sont limités à 16 MiB et à un budget d'analyse de 100,000 (cent mille) mouvements. Les cycles fixes sont comptés d'après leur développement estimé, avant leur exécution. Transmettez `path` et la valeur réelle de `initial_position_mm` sous la forme `[X, Y, Z]` dans le repère pièce du premier mouvement. Utilisez `tool_map` pour associer un numéro d'outil du programme à un outil du document, par exemple `{"7":"EM-0400-2FL"}`. Les autres numéros T utilisent les numéros d'outil du document. Fournissez `setup` pour sélectionner un réglage nommé, ou omettez-le pour utiliser le réglage actif. La valeur par défaut de `dialect` est `rs274`. Consultez `tools/list` pour les dialectes de code G ISO de fraisage pris en charge. PICOMAX Klartext n'entre pas dans le champ de cet outil.

La réponse comprend les nombres de sections et de mouvements, le brut échantillonné et l'écart lorsque le réglage a une cible. Les constats portent les numéros de ligne source lorsqu'ils sont disponibles. Les problèmes et les remarques portant sur l'ensemble du programme décrivent les vérifications qui n'ont pas de ligne source ou qui n'ont pas pu être faites. Les montages sont jugés d'après leurs maillages fermés, comme dans `verify` : un outil peut donc passer dans l'ouverture d'un étau. Un montage sans maillage fermé est jugé d'après sa boîte englobante. Le rapport ne modifie ni le document ni ses opérations générées.

### Scripts de post-processeur

`list_posts {}` liste les post-processeurs intégrés et les fichiers `.cps` de l'utilisateur. Chaque ligne indique les types de machines pris en charge, les unités du programme, l'extension de fichier et les options déclarées. `select_post {"post":"Haas"}` sélectionne le post-processeur du document en une seule étape d'annulation. Indiquez le chemin d'un fichier `.cps` pour un script personnalisé, ou `null` pour celui par défaut.

`preview_post` exécute un script et renvoie le texte du programme sans écrire de fichier. Indiquez `source` ou `path`, ainsi qu'un `sample` (`Facing`, `Contour`, `Pocket`, `Drilling`). Omettez `sample` pour utiliser les opérations du document et leurs machines montées. N'indiquez `machine` que pour un exemple. Une erreur de script renvoie `ok: false` et la ligne de l'erreur, comptée à partir de un. `findings` donne les avertissements sous la même forme que les constats de `verify`.

Quand le contrôle du programme ou un avertissement refuse `post` ou `preview_post`, la réponse conserve son texte et ajoute un contenu structuré : `reason` (le même texte) et `findings`, sous la même forme que les constats de `verify`. Un `post` écrit énumère ses propres avertissements dans `findings`.

`save_post_script {"file":"my-post","source":"..."}` enregistre sous `CAMCRAFT_POSTS`, ou sous `camcraft/posts` dans le dossier des données utilisateur. Indiquez un simple nom de fichier. Utilisez `"overwrite": true` pour remplacer un fichier existant. L'application ouverte demande une confirmation avant d'enregistrer ou de sélectionner un post-processeur. Démarrez le serveur headless (`camcraft-cli mcp`) avec `--allow-post-save` pour autoriser l'enregistrement.

`get_readback {}` exécute le post-processeur monté du document sans écrire de fichier. Il peut vérifier un programme issu du post-processeur Heidenhain Klartext intégré, dans un repère pris en charge. Le rapport consultatif donne `verdict`, `blocks_post`, `findings` et le nombre de constats omis (`more`). Chaque constat indique une règle, une gravité, une ligne du programme ou `null`, et un message. Pour une sortie non prise en charge, le verdict est `not-checked` et le rapport en donne la raison. Si le post-processeur refuse le programme, l'outil renvoie ce refus. La réponse de `post` comprend un rapport `readback` pour le programme qu'il a écrit, y compris lorsqu'un autre post-processeur est imposé.

<a id="agie-nominal-inspection"></a>

### Contrôle nominal Agie

Montez le modèle Classic 2S sur le réglage actif. Placez un DXF sur le dessus d'une boîte de référence de 10 mm et placez l'origine Z pièce sur le dessus de cette boîte. Utilisez `list_features` pour identifier la chaîne fermée. Transmettez à `create_agie_inspection` son identifiant, le nom du dessin, le nom de l'opération, l'outil fil de 0.25 mm et le centre du trou de 3 mm. Les coordonnées de départ sont les XY du repère global, en millimètres. L'opération n'a pas de conditions d'électroérosion et peut être enregistrée puis rouverte.

Appelez `export_agie_inspection` avec le nom de l'opération enregistrée et un nouveau répertoire. La dernière partie du nom du répertoire fournit le radical en majuscules du nom de fichier DOS. L'équivalent en ligne de commande est `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>`. Le formulaire de création de l'application de bureau se trouve sous **Setup → Post → Agie nominal inspection**. Sélectionnez l'opération enregistrée pour utiliser **Export Agie inspection setup**.

Importez la géométrie ISO et conservez son SBR à côté du SBL pendant l'importation du script. Créez une nouvelle pièce et confirmez qu'il y a zéro étape de travail. La pièce native a une longueur et une largeur nulles, car les dimensions XY physiques du brut sont inconnues. Le contour utilise l'origine pièce du projet. Le Z physique du brut et la course sans limites de course machine indiquées restent non vérifiés. Le travail sélectionne le mouvement d'approche perpendiculaire par défaut de la commande. Le maintien, les trajectoires réelles d'entrée et de sortie et les réglages d'érosion effectifs restent non vérifiés.

Sur la Classic 2S hors ligne, la vérification formelle du travail signale une technologie non définie (`Technologie: te definiëren`). La vérification de la pièce entière signale aussi que ses cotes sont trop petites (`Dimensions X, Y, Z: Waarde te laag`), car la pièce d'inspection enregistre zéro pour sa longueur et sa largeur inconnues.

### Tâche de simulation

`export_sim_job` écrit la tâche de simulation (sim job) d'un réglage dans un `directory` nouveau ou vide ; `setup` est nécessaire lorsque le projet en contient plusieurs. C'est le même export que [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job), où sont indiqués les fichiers et les refus. Il ne modifie aucun document.

### Tableaux d'outils et tables d'outils des machines

`import_tool_library` et `export_tool_library` acceptent les fichiers natifs `.camtools` ainsi que les tables d'outils `.csv` Tormach PathPilot et les tableaux d'outils `.TCM` Hurco WinMax. Vous pouvez transmettre `format` (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) et `units` (`"mm"` ou `"inch"` ; pour les tables des commandes, les unités du document sont prises par défaut). Une exportation Hurco `.TCM` refuse un outil dont le porte-outil n'indique aucune longueur d'outil (un profil dessiné, un corps importé, un empilement de composants) : exportez un tel outil vers `.camtools`. Consultez [Outils et tableaux d'outils](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) pour la correspondance des champs et les refus.

### Composants et assemblages d'outils

Un outil à plaquettes indexables peut être construit à partir de composants : un porte-outil ou un adaptateur, un corps de fraise avec des logements de plaquette, et une plaquette. `list_tool_components` liste les composants intégrés, votre bibliothèque de composants et les composants du document. Avec `compatible_with`, il ne garde que les composants compatibles avec un composant donné, par exemple les corps de fraise qui reçoivent une plaquette donnée. `set_tool_assembly` empile des composants du document sur un outil, et le diamètre de l'outil, son rayon d'angle et le corps du porte-outil découlent de cet empilage. `get_tool_assembly` relit l'empilage. `upsert_tool_component` modifie un composant partagé, et chaque outil construit à partir de lui change dans la même étape d'annulation. `set_tool_component_mesh` donne à un composant son corps à partir d'un fichier STEP, STL ou OBJ, placé selon son repère de montage, comme pour une broche ou un corps de tour. `edit_user_holder` modifie un porte-outil par sa forme (cône, bride, alésage, longueur de jauge, nez et plus grand diamètre), comme le fait le formulaire du porte-outil, en une seule étape d'annulation. `sync_tool_component` reprend dans le document la copie d'un composant qui se trouve dans la bibliothèque. `save_library_component` et `delete_library_component` modifient votre fichier de bibliothèque de composants. Ce sont des modifications de fichier, qui ne peuvent pas être annulées. Les composants intégrés sont en lecture seule.

### Génération en arrière-plan et annulation

En mode **Headless** (`camcraft-cli mcp`), `generate` s'exécute sur un thread de travail en arrière-plan (une opération à la fois, dans l'ordre du programme, pour un `generate {}` sans nom, en sautant les opérations déjà à jour ou supprimées avant leur tour). Le mode attaché (`--connect`) reste synchrone.

Une opération refusée n'arrête pas un `generate` sans nom : toutes les opérations suivantes sont quand même générées, et chaque génération est une véritable étape qui peut être annulée, comme dans l'application. L'appel répond alors par une erreur qui nomme chaque opération refusée, une ligne par opération dans l'ordre du programme, avec une dernière ligne `generated: A, B` qui donne les opérations qu'il a bien générées. Un `generate` nommé régénère les opérations qu'il nomme, quel que soit leur état. `cam.generate()` dans un script fonctionne de la même façon. Pour reconstruire toutes les opérations, à jour ou non, consultez [Tout régénérer](@/guide/automate/mcp-regenerate-all.md).

Pendant qu'un thread de travail `generate` headless s'exécute :

- Les autres appels répondent immédiatement sur le thread de la session : les réponses JSON-RPC peuvent donc arriver dans un ordre différent de celui des requêtes (l'association se fait par `id`).
- `get_job` lit immédiatement le document ouvert et indique l'état actuel de l'opération (`"never"` ou `"stale"`) jusqu'à ce que le thread de travail se termine et dépose la trajectoire (`"ok"`).
- `save_project` répond immédiatement et écrit le document dans son état actuel, sans la trajectoire d'outil non encore déposée (les règles `overwrite` habituelles pour les fichiers en lecture seule et les fichiers périmés s'appliquent toujours).
- Un deuxième `generate` est refusé tant qu'un thread de travail est actif, y compris tant qu'un thread de travail annulé est encore en train de s'arrêter (`generate: another generate is running (<name>) - wait for its worker to finish`).
- `open_project` et `new_document` sont refusés pendant qu'un thread de travail s'exécute (`open_project: refused while generate runs (<name>) - wait for its worker to finish`).
- Il est permis de modifier ou d'annuler l'opération cible pendant que son thread de travail s'exécute, mais quand celui-ci se termine, CamCraft vérifie que l'opération et la trajectoire en cache correspondent toujours à ce qui avait été préparé ; si elles ont changé, le résultat est abandonné et `generate` répond par une erreur (`generate: <name> - discarded: the operation changed while it generated - generate it again`).
- Supprimer l'opération cible pendant que son thread de travail s'exécute (`delete_operation`, un `undo` de son ajout ou un changement de nom) arrête la génération. L'appel qui l'a retirée répond en premier. Ensuite, `generate` répond aussitôt par une erreur (`generate: <name> - stopped: the operation was deleted or renamed while it generated`), avec une ligne `not generated: A, B` pour les opérations en file d'attente qu'il abandonne. Le thread de travail est annulé comme indiqué ci-dessous et libère son emplacement lorsqu'il atteint son prochain point d'annulation.
- L'envoi de la notification JSON-RPC `notifications/cancelled` avec `{ "requestId": <id> }` annule le `generate` sans interface (headless) correspondant : les opérations encore en file d'attente sont retirées, aucune réponse n'est envoyée pour la notification ni pour l'identifiant de la requête annulée, et tout résultat en cours de calcul est abandonné sans toucher au document ni à l'historique d'annulation. Les générateurs qui le permettent vérifient l'annulation de manière coopérative afin de s'arrêter tôt et de libérer l'emplacement du thread de travail : l'étagement de la poche 3D Pocket et les anneaux à niveau constant (waterline) à chaque niveau Z, la famille à passes parallèles (Parallel, Scallop, Blend et Swarf) à sa ligne suivante, le lissage Morph à son niveau suivant, les passes Pencil et Corner à leur arête ou tronçon suivant, le contrôle de la queue et du porte-outil par le vérificateur à chaque hauteur de coupe, ainsi que les limites de début et d'après-reprise d'une tâche de génération. Un générateur annulé ne renvoie aucune trajectoire d'outil. Les autres passes terminent leur étape en cours avant de libérer l'emplacement, de sorte qu'un deuxième `generate` peut être refusé pendant un moment. À la fin de fichier (EOF) sur l'entrée standard, le serveur attend qu'un thread de travail actif non annulé se termine et écrive sa réponse avant de quitter.

### Imbrication sur tôle

`nest_sheet` dispose des pièces 2D sur des tôles rectangulaires et renvoie la disposition sous forme de proposition sans état : les placements tôle par tôle, les quantités et le taux d'utilisation, ainsi que les pièces non placées avec la raison donnée par le solveur. Chaque placement indique `tx`, `ty`, `angle_deg` et `mirrored`. Appliquez-les dans cet ordre : mettez X en miroir (`x` devient `-x`) quand `mirrored` est activé, puis faites tourner de `angle_deg` dans le sens antihoraire autour de l'origine des coordonnées de la pièce, puis déplacez de `tx` et `ty`. Pour une pièce en miroir à 90 ou 270 degrés, un ordre différent donne une position différente.

## Exemple de session

Chaque appel est un `tools/call` ; les réponses ci-dessous sont abrégées.

1. `import_model { "path": "bracket.step" }` - le modèle est ajouté au document.
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - le brut du réglage actif. Une boîte ou un cylindre conserve l'emplacement du brut en boîte ou en cylindre du réglage (par exemple après `fit_stock`) ; donnez `origin` ([x, y, z], mm) pour le placer. Un réglage qui n'a pas encore de brut, ou dont le brut provient d'un modèle, commence à l'origine. Un brut provenant d'un modèle repose sur son modèle et refuse `origin`.
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - l'outil est ajouté au document.
4. `list_operation_types {}`, puis `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - une opération initialisée avec les valeurs par défaut de son type. Elle n'est pas encore générée.
5. `generate {}` - les trajectoires d'outil de chaque opération qui n'est pas à jour.
6. `verify {}` - les constats pour chaque opération et le contrôle avant post-traitement au niveau du programme ; `"ok"` est vrai uniquement si un post-traitement écrivait effectivement le programme.
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - les noms des fichiers écrits, ou les raisons du refus.
8. `undo {}` - annule la dernière modification si le résultat n'est pas celui que vous vouliez.

## Le panneau AI Chat

La fenêtre comporte un volet ancrable qui permet de dialoguer avec un modèle d'IA sans quitter l'application. Ouvrez-le par **View > Panels > AI Chat** ; il s'ouvre à côté de Properties. Il appelle les mêmes outils MCP qu'un agent externe ; chaque modification est donc une commande annulable soumise aux mêmes contrôles.

Ce que propose le volet :

- **Provider** et **Model**. Les fournisseurs sont Anthropic (Cloud), OpenAI (ChatGPT models), Gemini (Cloud), Offline local (Ollama), Local Prompt-JSON et Local Q&A (Read-Only). **Choose model** affiche la liste des modèles du fournisseur. Les lignes situées en dessous indiquent où le fournisseur s'exécute et ce que le modèle peut faire.
- **Offline only** refuse tout préréglage cloud avant que quoi que ce soit ne soit envoyé.
- **Attach selection** envoie votre sélection actuelle avec la requête. Cette option est désactivée tant que vous ne la cochez pas. **Attach screenshot** est grisé : le volet indique que la capture d'écran de la vue n'est pas disponible.
- Une zone **Prompt** avec **Send** et **Cancel**. Chaque outil appelé par le modèle apparaît sous forme de carte avec son état.
- Un modèle doté d'outils exécute la plupart d'entre eux directement, mais demande d'abord confirmation pour un outil qui post-traite, supprime quelque chose (chaque outil `delete_`), remplace le document, lit ou écrit un fichier (tout appel avec un `path` ou un `output`), ou modifie la machine, le post-processeur, le tourillon, la tâche d'usinage de tôle, le mode pièce dans la broche ou la capacité nominale du porte-pièce. Exemples : **post**, **open_project**, **save_project**, **import_model**, **import_tool_library**, **export_tool_library** et **load_machine**. Un modèle local sans outils, ainsi que **Local Prompt-JSON**, demandent confirmation avant chaque outil qui modifie le document. **Local Q&A (Read-Only)** n'exécute aucun outil et affiche un bandeau. La demande de confirmation affiche **Confirmation required**, l'outil et ses arguments, avec **Allow** et **Deny**. Deny indique au modèle que l'utilisateur a refusé.
- **Undo Turn** annule en un clic toutes les modifications d'un tour de conversation. Il est désactivé, et refuse d'agir, dès que vous avez fait ensuite une modification à la main.

Le volet natif de l'application de bureau se connecte aux fournisseurs cloud et à Ollama en local. Les clés proviennent d'abord des variables d'environnement, ou du trousseau du système d'exploitation au moyen de **Set API key...** dans le panneau. Tous les préréglages locaux du panneau utilisent Ollama, et le panneau n'a pas de champ pour le point de terminaison. Consultez [Utiliser l'IA avec CamCraft](@/guide/automate/ai.md) pour la configuration des fournisseurs, les clients externes, les limitations actuelles et quatre tâches de FAO détaillées en exemple.

## Annuler et rétablir

Chaque outil qui apporte une modification constitue une étape d'annulation, et `undo` / `redo` parcourent le même historique que Ctrl+Z / Ctrl+Y. En mode attaché, il s'agit de l'historique de la fenêtre ouverte : vous pouvez donc annuler à la main une étape d'un agent, et l'agent peut annuler les vôtres.

## Refus

Un outil qui ne peut pas faire ce qui lui est demandé répond par une erreur qui nomme l'outil et la raison, par exemple `edit_operation: ...`, et le document reste inchangé. Un argument que l'outil ne connaît pas est refusé au lieu d'être ignoré, de sorte qu'une faute de frappe ne passe jamais pour un "done" (terminé). Les raisons sont les mêmes que celles données par la fenêtre : consultez [Comprendre un refus](@/guide/reference/refusals.md). Une erreur interne inattendue est interceptée et signalée comme un refus ; elle ne met pas fin à la session.

`save_project` par-dessus le dernier fichier ouvert ou enregistré est refusé lorsque ce fichier a changé sur le disque après que la session l'a ouvert ou enregistré. C'est le cas, par exemple, si une deuxième fenêtre CamCraft, un `git pull` ou un collègue dans un dossier partagé l'a écrit. L'erreur nomme le fichier. Enregistrez sous un autre chemin, ou appelez de nouveau l'outil avec `overwrite: true` pour remplacer le fichier. Dans la fenêtre, Save affiche une demande de confirmation dans le même cas.

Certaines modifications réussissent avec un champ `warning` de premier niveau au lieu d'un refus. Pour une poche **2D Pocket**, `add_operation`, `edit_operation`, `set_tool` et `set_operation_area` incluent `"warning"` quand l'outil n'a aucune position possible à l'intérieur de la région exacte que `generate` va couper (après soustraction du rayon de l'outil et de `stock_to_leave`), pour avertir que `generate` la refusera comme plus étroite que l'outil. En revanche, un `edit_operation` sur une opération **Slot** qui modifie `width`, `stock_to_leave` ou `floor_radius` de telle sorte que l'outil soit plus large que `width - 2 * stock_to_leave` est purement et simplement refusé et laisse le document inchangé.

## Sécurité

Un agent est soumis aux mêmes règles que vous. `verify` signale ce qui bloquerait le post-traitement, et `post` refuse en donnant ses raisons quand une opération est périmée, quand les contrôles propres à une opération ont détecté un danger, quand la simulation détecte une entaille dans la pièce ou quand une limite de la machine est dépassée. Un agent n'a aucun moyen de sauter ces contrôles. Un programme post-traité se valide toujours de la manière habituelle : examinez-le dans le visualiseur de code G, puis testez-le sur la machine (passe à vide, bloc par bloc, correcteur d'avance réduit) avant de couper de la matière. Consultez [Post-traitement](@/guide/check-and-post/posting.md).

<a id="first-check"></a>

## Première vérification

Examinez d'abord l'état du serveur CamCraft et la liste des outils dans le client. L'obtention de la liste des outils (`tools/list`) ne nécessite ni requête à un modèle ni appel à un fournisseur payant. Si vous utilisez une requête adressée à un agent, son fournisseur peut facturer cette conversation :

> Utilisez uniquement le serveur CamCraft. Listez ses outils, puis appelez `list_operation_types` avec `{}`. Indiquez les types d'opération disponibles. N'importez, ne modifiez, ne générez, n'enregistrez et ne post-traitez rien.

La réussite se traduit par une liste d'outils non vide et un résultat contenant les types d'opérations, les paramètres et les valeurs par défaut, et pas seulement par le modèle qui affirme s'être connecté. En mode attaché, appelez aussi `get_job` et comparez son réglage avec la fenêtre ouverte. Cet appel est en lecture seule. En mode sans interface (headless), une tâche d'usinage indépendante et vide est normale. Aucune de ces deux vérifications ne prouve qu'un programme d'usinage est sûr. En cas d'échec, lisez [Diagnostic de la connexion](#connection-diagnostics) avant de demander la moindre modification.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

+++
title = "Utiliser l'IA avec CamCraft"
description = "Configurez AI Chat ou un agent MCP externe, créez une tâche d'usinage FAO, annulez des modifications et confirmez le post-traitement."
weight = 3
aliases = ["guide/ai/"]
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/ai.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Utilisez **AI Chat** pour un modèle intégré à l'application, ou connectez un agent MCP externe à la fenêtre ouverte. Les deux utilisent les commandes de document et les contrôles de sécurité. Une réponse de l'IA est une proposition. Examinez ses cartes d'appel d'outil (actions de l'IA), la géométrie et les trajectoires d'outil avant d'accepter un programme.

## Configurer le panneau intégré à l'application

Utilisez l'application de bureau native. Ouvrez **View > Panels > AI Chat**. Choisissez **Provider**, sélectionnez un modèle dans **Choose model** ou saisissez son nom dans **Model**, puis écrivez dans **Prompt**. Sélectionnez **Send** pour démarrer un échange. **Cancel** arrête la suite du travail ; examinez ensuite les cartes des appels d'outil (actions de l'IA) déjà terminés.

### Fournisseurs cloud

Une clé API est un secret qui permet à CamCraft d'utiliser votre compte fournisseur. Gardez-la secrète, comme un mot de passe. Ne la placez pas dans un message au chat ni dans un fichier de projet. L'utilisation du cloud peut être payante, en plus d'un abonnement de chat.

Choisissez un **Provider** cloud, puis sélectionnez **Set API key...**. Collez la clé dans le champ de mot de passe et sélectionnez **Save key** (ou **Cancel key entry** pour fermer sans enregistrer). CamCraft stocke la clé dans le trousseau du système d'exploitation. Le champ est vidé après un enregistrement, une annulation ou un changement de fournisseur. CamCraft n'affiche jamais la clé stockée. Pour la remplacer, utilisez à nouveau **Set API key...**.

L'état s'affiche lorsque vous choisissez un fournisseur. **Ready (key from keychain)** ou **Ready (key from environment; overrides the keychain)** signifie que CamCraft a trouvé une clé. Cela ne prouve pas que la clé fonctionne ni que le compte dispose de crédits. **No key - Set API key...** signifie que vous devez ajouter une clé. **Test** reste désactivé tant que CamCraft n'a pas trouvé de clé. Sélectionnez **Test** pour vérifier l'accès au moyen d'une petite requête au modèle sélectionné. CamCraft supprime les espaces autour du texte de **Model**. Si **Model** est vide, le modèle par défaut du fournisseur est utilisé et son identifiant s'affiche comme indication dans le champ. Le résultat nomme le modèle qui a été testé. Si vous modifiez **Model** après un test, l'état indique `Model changed. Click Test to test this model.`. Ouvrez **API key help** dans le panneau pour accéder aux liens du fournisseur concernant les clés, la facturation et les plafonds de dépenses. Un test qui échoue indique la cause (par exemple une clé rejetée, un modèle inconnu, la facturation, une limite de débit ou le réseau), le modèle et l'hôte, ce qu'il faut essayer et le texte d'erreur du fournisseur. La clé n'est jamais affichée. Le journal de l'application reçoit le même texte, vous pouvez donc le joindre à un rapport de bogue. Le fournisseur peut facturer cette requête. Décochez **Offline only** dans **Settings > AI** avant un test cloud. **Remove** supprime uniquement l'entrée du trousseau. Cela ne révoque pas la clé chez le fournisseur et ne supprime pas de variable d'environnement.

#### Obtenir une clé Anthropic

1. Connectez-vous à la [console Anthropic](https://platform.claude.com/settings/keys), puis ouvrez **Settings > API keys**.
2. Sélectionnez **Create key**. Donnez-lui un nom, par exemple **CamCraft on my Mac**. Cela vous permettra plus tard de révoquer uniquement cette clé. Si la console demande **Where does your code run?**, choisissez **Somewhere else - Use an API key**. Les autres choix ne fournissent pas de clé.
3. Copiez immédiatement la clé. Elle commence par `sk-ant-`, et la console ne l'affiche qu'une seule fois.
4. Collez-la dans **Set API key...** dans CamCraft et enregistrez-la.
5. Gardez-la secrète. Supprimez-la sur la même page des clés API pour la révoquer.
6. Vérifiez la [facturation](https://platform.claude.com/settings/billing) et les [plafonds de dépenses](https://platform.claude.com/settings/spend-limits) avant utilisation. Les requêtes cloud consomment des crédits.

Consultez les [instructions d'Anthropic sur les clés API](https://platform.claude.com/docs/en/get-api-key).

#### Obtenir une clé OpenAI

1. Connectez-vous à la [page des clés API OpenAI](https://platform.openai.com/api-keys).
2. Créez une clé secrète. Donnez-lui un nom, par exemple **CamCraft on my Mac**.
3. Copiez-la immédiatement. Enregistrez le secret au moment où la page l'affiche.
4. Collez-la dans **Set API key...** dans CamCraft et enregistrez-la.
5. Gardez-la secrète. Supprimez-la sur la même page des clés API pour la révoquer.
6. Vérifiez la [facturation de l'API](https://platform.openai.com/settings/organization/billing/overview) et les [limites](https://platform.openai.com/settings/organization/limits) avant utilisation. Un abonnement ChatGPT ne fournit pas de crédits API.

#### Obtenir une clé Gemini

Un abonnement à l'application Gemini n'inclut pas de clé API. Créez la clé dans Google AI Studio avec votre compte Google.

1. Connectez-vous à [Google AI Studio](https://aistudio.google.com/api-keys).
2. Créez une clé API pour votre projet Google Cloud. Donnez-lui un nom qui identifie cet ordinateur.
3. Copiez la clé et gardez-la secrète.
4. Collez-la dans **Set API key...** dans CamCraft et enregistrez-la.
5. Supprimez la clé sur la même page des clés API pour la révoquer.
6. Lisez la page [Facturation de l'API Gemini](https://ai.google.dev/gemini-api/docs/billing). Vérifiez la facturation et les quotas du projet avant utilisation.

#### Clés d'environnement et choix du modèle

| Choix du fournisseur | Identifiant d'accès | Modèle par défaut | Configuration |
|---|---|---|---|
| Anthropic (Cloud) | ANTHROPIC_API_KEY | `claude-sonnet-5-5` | Sélectionnez ce préréglage pour utiliser la valeur par défaut, ou choisissez ou saisissez un autre identifiant de modèle Claude dans **Model**. |
| OpenAI (modèles ChatGPT) | OPENAI_API_KEY | `gpt-6.2-sol` | Utilise l'API Responses. Un modèle qui ne prend en charge que Chat Completions ne peut pas être utilisé. |
| Gemini (Cloud) | GEMINI_API_KEY | `gemini-4-hydrogen` | Sélectionnez ce préréglage pour utiliser la valeur par défaut, ou choisissez ou saisissez un autre identifiant de modèle Google Gemini. |

Décochez **Offline only** dans **Settings > AI** pour utiliser un fournisseur cloud. Envoyez une demande en lecture seule : « Lis la tâche d'usinage en cours et dis-moi quel réglage est actif. Ne modifie rien. » Vérifiez que le réglage renvoyé correspond à celui du Browser.

L'application lit d'abord la variable d'environnement si elle n'est pas vide, puis le trousseau du système d'exploitation. Une clé d'environnement est prioritaire sur une clé stockée, y compris sur une clé de remplacement que vous enregistrez. Retirez la variable de l'environnement de lancement de l'application pour utiliser la clé stockée. Redémarrez l'application après avoir modifié son environnement de lancement. Une application démarrée depuis le Dock ne reçoit normalement pas les variables de votre shell.

Le service du trousseau est **camcraft-ai**. Les comptes sont **anthropic**, **openai** et **gemini**. Le stockage natif utilise le Trousseau macOS, le Gestionnaire d'identification Windows ou le Secret Service de freedesktop sous Linux. Lorsqu'un accès au trousseau échoue, CamCraft le signale en nommant l'échec. Les clés ne sont stockées ni dans le projet FAO ni dans le fichier de préférences.

#### Demandes d'autorisation du trousseau du système d'exploitation

Au premier **Send** après l'enregistrement d'une clé, macOS peut indiquer que CamCraft veut utiliser des informations confidentielles stockées dans **camcraft-ai**. Il peut demander le mot de passe du trousseau **login**. Il s'agit normalement du mot de passe de session de votre Mac. Saisissez-le dans la fenêtre de demande de macOS, jamais dans le champ de clé de CamCraft. Choisissez **Always Allow** pour autoriser les lectures suivantes. **Allow** autorise une seule lecture, de sorte que macOS peut redemander au prochain **Send**. Une vérification de disponibilité ou **Test** peuvent aussi provoquer cette demande.

CamCraft n'est pas signé numériquement (code signing). Après une mise à jour, macOS peut redemander l'autorisation parce que l'application a changé. Ce comportement est normal.

Windows stocke la clé dans **Credential Manager**. Windows peut demander une autorisation ou une authentification du compte, ou autoriser l'accès sans aucune demande. Linux utilise **Secret Service**, par exemple un trousseau de clés du bureau. Le bureau peut vous demander de déverrouiller le trousseau ou d'approuver l'accès. Si aucun Secret Service n'est disponible, CamCraft signale que le stockage est indisponible.

### Ollama et mode hors ligne uniquement

Installez Ollama depuis la [page de téléchargement](https://ollama.com/download), puis démarrez-le. Suivez le [guide de démarrage rapide](https://docs.ollama.com/quickstart) pour installer un modèle. Par exemple, exécutez `ollama pull ornith-1.5:35b` dans Terminal. Choisissez un modèle adapté à la mémoire de votre ordinateur.

Ollama fonctionne sur http://localhost:11434. Le panneau utilise son point de terminaison compatible OpenAI à l'adresse http://localhost:11434/v1. CamCraft ne démarre pas Ollama. Démarrez d'abord l'application Ollama ou exécutez `ollama serve`. Si l'application Ollama est dans votre barre des menus, le serveur fonctionne déjà. Si l'application n'est pas en cours d'exécution, démarrez le serveur avec `ollama serve`. Vérifiez-le avec `curl http://localhost:11434/api/version` ou `ollama list`. Sous Linux, `systemctl status ollama` vérifie le service installé. L'état nomme un serveur indisponible ou un modèle non installé avant que vous envoyiez un prompt. Tant que le serveur est indisponible, CamCraft le vérifie de nouveau toutes les 5 secondes. **Test** affiche **Testing...**, puis un résultat réussi ou échoué. Démarrez Ollama si le serveur est indisponible. Installez le modèle exact nommé dans **Model** s'il manque, puis sélectionnez de nouveau **Test**.

1. Choisissez **Offline local (Ollama)** (ou **Local Prompt-JSON** ou **Local Q&A (Read-Only)**).
2. Laissez **Model** vide (`Automatic: installed tool-capable model`), ou prenez un modèle installé dans **Choose model**, ou saisissez son nom exact dans **Model**. Sélectionnez **Get Ollama models** pour parcourir la bibliothèque Ollama, ou ouvrez **Ollama setup** pour obtenir les liens de téléchargement et d'installation.
3. Cochez **Offline only** dans **Settings > AI**. L'AI Chat contient un lien qui y mène.
4. Envoyez la requête en lecture seule ci-dessus.

Lorsque **Model** est vide avec un préréglage local, **Send** appelle `GET /api/tags` et vérifie chaque modèle installé, dans l'ordre donné par le serveur, avec `POST /api/show`. CamCraft sélectionne le premier modèle installé qui prend en charge les outils, tout en conservant le mode de confirmation du préréglage sélectionné. Un nom explicite dans **Model** reste tel que saisi et n'est jamais remplacé automatiquement. Si l'interrogation des capacités d'un modèle échoue, CamCraft vérifie les autres modèles installés. La découverte s'arrête à 5 s par requête et à 20 s au total. Lorsque la découverte a vérifié tous les modèles installés sans trouver de modèle capable d'utiliser des outils, CamCraft en indique la raison et propose `ollama pull ornith-1.5:35b`. Si le budget de temps total expire, il vous demande de saisir un nom de modèle dans **Model**. Si la requête de la liste des modèles échoue, il vous demande de démarrer Ollama et d'envoyer de nouveau. Si une requête de conversation échoue après la sélection automatique, l'erreur nomme le `automatic model` qui a été choisi.

Définissez ces variables d'environnement avant `ollama serve` :

| Variable | Effet |
|---|---|
| `OLLAMA_HOST=127.0.0.1:11500` | Change le port. Le client aurait besoin de `http://127.0.0.1:11500/v1`. Le panneau n'a pas encore de champ pour le point de terminaison ; conservez l'adresse par défaut pour CamCraft. |
| `OLLAMA_HOST=0.0.0.0:11434` | Expose le serveur à d'autres ordinateurs. Toute personne sur ce réseau peut l'utiliser. Le panneau local de CamCraft se connecte uniquement à l'interface de bouclage ; il ne peut pas encore se connecter à un serveur GPU distant. |
| `OLLAMA_CONTEXT_LENGTH=32768` | Donne plus d'espace de contexte à la liste des outils. Utilisez cette variable si l'ordinateur a assez de mémoire. Un petit contexte peut tronquer les outils. |
| `OLLAMA_KEEP_ALIVE=30m` | Garde le modèle chargé entre les messages. Cela évite un rechargement à chaque Send. |

Avec **Offline local (Ollama)**, CamCraft demande à Ollama, à chaque **Send**, ce que le modèle nommé peut faire. Un modèle doté d'outils modifie le projet. Un modèle sans outils propose des modifications, et vous confirmez chacune d'elles. Un modèle incapable de converser est refusé, et le message le nomme. **Local Prompt-JSON** demande toujours une confirmation avant chaque modification du document. **Local Q&A (Read-Only)** n'exécute aucun outil et affiche un bandeau. Ces deux préréglages conservent leur mode pour chaque modèle Ollama.

Le jeu d'outils local comprend `rename_operation`, `edit_tool` et `set_work_material`. Un modèle local peut donc renommer une opération, modifier un outil et définir la matière de la pièce. Ces outils conservent leurs vérifications, leur confirmation et leur annulation habituelles.

**Offline only** se trouve dans **Settings > AI** et est enregistré dans les préférences de l'application. Il arrête les préréglages cloud avant qu'une requête quitte l'application. Le client HTTP limite aussi la connexion aux points de terminaison de bouclage. Il ne configure pas un agent externe : définissez séparément le modèle et la politique réseau de cet agent.

### Autres environnements d'exécution locaux : limite actuelle

La bibliothèque des fournisseurs définit ces points de terminaison :

| Environnement d'exécution | Point de terminaison | Limite de configuration dans le panneau livré |
|---|---|---|
| Unsloth Studio | http://127.0.0.1:8888/v1 | L'adresse de base de l'environnement d'exécution est http://127.0.0.1:8888. Il n'y a aucun préréglage sélectionnable dans le panneau. |
| LM Studio | http://localhost:1234/v1 | Il n'y a aucun préréglage sélectionnable dans le panneau. |
| llama-server | http://127.0.0.1:8080/v1 | Le préréglage d'appel d'outils de la bibliothèque suppose que l'environnement d'exécution démarre avec **--jinja**. Il n'y a aucun préréglage sélectionnable dans le panneau. |

Le panneau n'a pas de champ pour le point de terminaison. Les trois choix locaux du panneau se connectent tous à Ollama. Démarrer Unsloth Studio, LM Studio ou llama-server ne fait pas que le panneau s'y connecte. Cette version ne prend en charge aucune configuration du panneau pour ces environnements d'exécution. Utilisez un agent MCP externe compatible s'il prend en charge votre environnement d'exécution. Configurez cette connexion dans l'agent externe. L'option **--jinja** appartient à llama-server, et non à CamCraft.

### Ce qu'envoie un tour de conversation Native

En mode Native, chaque tour envoie la liste des outils et un court prompt système en trois parties : les règles MCP partagées (le texte qu'affiche `camcraft-cli mcp prompt`), les règles de la conversation et une ligne sur le document ouvert. Les règles de la conversation indiquent que `params` est un seul objet plat qui n'est jamais enveloppé dans le nom du type, que `source` est `"stock"` ou le nom d'un modèle ou d'un profil du document, qu'il faut utiliser `edit_operation` au lieu d'une suppression suivie d'un ajout, et qu'il faut vous demander votre accord avant une suppression. La ligne du document nomme les unités, les modèles, les profils, les outils et les opérations (les opérations avec leurs types), au plus vingt noms dans chaque liste, puis "and N more (see get_job)" (et N autres, voir get_job). Le prompt est plafonné à 4,000 (quatre mille) caractères parce qu'il accompagne chaque requête. Avec ces noms, un modèle a moins de noms et de formes de paramètres à deviner. Les modes Prompt-JSON et Read-Only ne sont pas modifiés.

Avec **Offline local (Ollama)**, le mode d'un tour dépend du modèle. Avant de construire les données des outils à envoyer, et tant que le préréglage n'impose pas de mode, le processus de travail interroge Ollama sur le modèle une fois à chaque tour : un modèle doté d'outils reçoit le mode Native, et un modèle de conversation sans outils reçoit le mode Prompt-JSON. Une erreur d'interrogation arrête le tour, et un modèle incapable de converser est refusé, le message le nommant. **Local Prompt-JSON** et **Local Q&A (Read-Only)** conservent leur propre mode, et l'interrogation ne sélectionne jamais la lecture seule. La liste des fournisseurs comporte une seule ligne OpenAI, **OpenAI (ChatGPT models)**.

### Serveurs MCP externes dans les préférences

Le fichier de préférences peut énumérer des serveurs MCP externes dans `externalMcpServers`. Chaque entrée comporte un `id` (l'espace de noms de ses outils, qui se lisent alors `<id>__<tool>`), une `command` qui est lancée directement sans shell, ses `args` et `enabled`, qui est désactivé par défaut ; CamCraft démarre uniquement les entrées avec `enabled: true`. CamCraft dispose d'un client stdio pour ces serveurs, mais aucune page de paramètres n'existe pour eux et le panneau de conversation ne les utilise pas encore. Le processus enfant reçoit un environnement vidé : seule une courte liste de noms passe (PATH, HOME, USER, LANG, le dossier temporaire et l'affichage, avec leurs équivalents Windows), plus les noms que l'entrée énumère dans `passEnv`. `passEnv` contient uniquement des noms de variables, jamais des valeurs. Une ligne de commande qui semble contenir un secret est refusée. Une entrée peut aussi contenir `trustedHash`, `allowCloudData` et `allowReadOnlyAuto` ; CamCraft les enregistre et n'agit pas encore en fonction d'eux. Une entrée que CamCraft refuse est exclue de la liste que CamCraft utilise, avec une note au chargement des préférences. Le fichier conserve le texte de l'entrée, sans changement, jusqu'à ce que vous modifiiez la liste vous-même.

## Connecter un agent externe

Suivez [Configurer un client MCP](@/guide/automate/mcp.md#setting-up-an-mcp-client) pour les chemins des exécutables installés et des exemples complets, sans interface graphique ou en mode attaché, pour Claude Code, Claude Desktop, Codex CLI et Cursor. Cette page explique aussi les fichiers de configuration, l'usage des guillemets, les redémarrages et les échecs de connexion. D'autres clients, comme Gemini CLI ou Antigravity CLI, doivent prendre en charge MCP local par stdio ; suivez leurs instructions de configuration actuelles avec la même passerelle.

Choisissez le mode **attaché** pour un travail que vous pouvez suivre à l'écran. La configuration démarre `camcraft-ui --mcp-port 7777`, puis le client démarre `camcraft-cli mcp --connect 127.0.0.1:7777` avec les chemins d'installation. L'agent partage le document ouvert et son historique d'annulation. Le mode sans interface graphique détient un document séparé, et non celui de la fenêtre. Confirmez la connexion avec la [première vérification](#first-check) avant toute modification. L'application écoute uniquement sur l'interface de bouclage et sert un seul client à la fois. Déconnectez le premier client avant d'en attacher un autre. Un client inactif est déconnecté après cinq minutes sans requête complète.

### Scripts sans interface graphique

Pour un document indépendant sans fenêtre d'application, enregistrez le même serveur avec le seul argument **mcp**, ou démarrez :

```text
camcraft-cli mcp
```

Le serveur lit un message JSON-RPC par ligne sur l'entrée standard. Il écrit les réponses du protocole sur la sortie standard. Un script doit maintenir le processus en vie pendant tout le travail, envoyer les requêtes dans l'ordre et vérifier chaque réponse avant d'envoyer une requête qui en dépend.

Initialisez la session, envoyez la notification initialized, puis demandez le schéma en vigueur :

```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"cam-job","version":"1"}}}
```

```json
{"jsonrpc":"2.0","method":"notifications/initialized"}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

Les exemples ci-dessous sont des requêtes `tools/call` individuelles. Un agent externe les crée normalement pour vous. Un script sans interface graphique peut les envoyer directement. Le mode sans interface graphique n'a pas de demande de confirmation dans un panneau ; l'opérateur du script doit donc contrôler les chemins de fichiers et le post-traitement. Enregistrez le projet avant la fin du processus si vous devez conserver son document.

## Quatre tâches de FAO détaillées

Pour cet exemple, utilisez un support STEP comportant une poche à fond plan. Vérifiez ses unités, son alignement et ses cotes avant de commencer. Le brut de l'exemple mesure 100 × 60 × 25 mm, centré en XY, de Z=0 à Z=25. Il doit englober votre pièce réelle. Adaptez ces cotes et le système de coordonnées pièce à votre ébauche et à votre montage. Utilisez un nouveau document pour l'exercice.

Chaque bloc JSON ci-dessous est une requête distincte. Remplacez le chemin du modèle, le nom de l'outil dans le catalogue et l'identifiant de la fonction par des valeurs réelles de votre session. Les requêtes montrent les arguments des outils ; elles n'affirment pas qu'un support, une fraise ou une machine en particulier soit sûr.

## 1. Importer un modèle, puis créer un réglage et un brut

Demande dans le panneau : « Importez bracket.step sous le nom bracket. Créez un réglage nommé Top. Définissez un brut parallélépipédique de 100 par 60 par 25 mm. Placez l'origine pièce au centre de sa face supérieure. Montrez-moi le résultat et arrêtez-vous avant d'ajouter une opération. »

L'importation demande l'accès au fichier. Examinez son chemin et sélectionnez **Allow**, ou **Deny** s'il est incorrect.

```json
{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"import_model","arguments":{"path":"/absolute/path/bracket.step","name":"bracket"}}}
```

```json
{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"add_setup","arguments":{"name":"Top"}}}
```

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"set_stock","arguments":{"box":{"dx":100,"dy":60,"dz":25}}}}
```

```json
{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"set_wcs","arguments":{"stock_point":{"x":"center","y":"center","z":"max"}}}}
```

```json
{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Vérifiez dans la fenêtre le réglage actif, le placement du modèle, le brut et le système de coordonnées pièce. Un réglage déclaré devient actif. Les commandes de brut et de système de coordonnées pièce agissent sur ce réglage. Une position différente du modèle exige un autre placement du brut ou un autre alignement ; les cotes de la boîte ne suffisent pas à elles seules à aligner la pièce.

## 2. Usiner une poche sur une face désignée, générer les trajectoires d'outil et lire les avertissements

Désignez le fond plan de la poche dans la fenêtre graphique. Cochez **Attach selection** avant d'envoyer : « Ajoutez un 2D Pocket nommé Pocket floor sur cette face. Utilisez une fraise en bout adaptée du catalogue. Générez-le, vérifiez-le et signalez tous les avertissements. Ne lancez pas le post-traitement. »

Lisez la sélection réelle et examinez les outils et les paramètres disponibles :

```json
{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"get_selection","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"list_features","arguments":{"model":"bracket","kinds":["faces"],"limit":100}}}
```

```json
{"jsonrpc":"2.0","id":22,"method":"tools/call","params":{"name":"list_tool_catalog","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":23,"method":"tools/call","params":{"name":"list_operation_types","arguments":{}}}
```

Utilisez un nom réel du catalogue pour une fraise qui entre dans la poche. L'opération affichée **2D Pocket** utilise le type **Pocket**. Confirmez ses paramètres actuels dans la liste des opérations renvoyée.

```json
{"jsonrpc":"2.0","id":24,"method":"tools/call","params":{"name":"add_tool","arguments":{"catalog":"<catalog end mill name>","name":"Pocket cutter"}}}
```

```json
{"jsonrpc":"2.0","id":25,"method":"tools/call","params":{"name":"add_operation","arguments":{"kind":"Pocket","tool":"Pocket cutter","name":"Pocket floor","source":"bracket"}}}
```

Copiez le **model** et le **id** de la face sélectionnée depuis **geometry_picks**. Vous pouvez aussi utiliser la ligne de la face correspondante dans `list_features`. Remplacez l'identifiant ci-dessous ; n'en devinez jamais un. Ne copiez pas un **name** d'affichage dans le champ de l'identifiant. Le mode sans interface graphique n'a pas de sélection dans la fenêtre graphique : utilisez donc la liste des fonctions et examinez la géométrie visée avant la génération.

```json
{"jsonrpc":"2.0","id":26,"method":"tools/call","params":{"name":"set_operation_geometry","arguments":{"operation":"Pocket floor","picks":[{"model":"bracket","id":"<face ID from this session>"}]}}}
```

```json
{"jsonrpc":"2.0","id":27,"method":"tools/call","params":{"name":"generate","arguments":{"name":"Pocket floor"}}}
```

```json
{"jsonrpc":"2.0","id":28,"method":"tools/call","params":{"name":"verify","arguments":{"name":"Pocket floor"}}}
```

Lisez chaque entrée de **findings** : **op**, **move**, **kind**, **message** et **blocks_post**. Les constats au niveau du programme peuvent n'avoir ni opération ni mouvement. Un appel d'outil qui s'est terminé avec succès ne prouve pas que le programme est sûr. Résolvez les constats bloquants et examinez la trajectoire générée sur la pièce. Consultez [Lire un refus](@/guide/reference/refusals.md).

## 3. Modifier un paramètre et annuler le tour

Lisez d'abord `get_job` et le schéma des paramètres du type. Notez l'avance actuelle. Dans un tour distinct du panneau, demandez : « Passez l'avance de l'opération Pocket floor (fond de poche) à 300 mm/min. Ne faites aucune autre modification. Indiquez-moi l'ancienne et la nouvelle valeur. »

```json
{"jsonrpc":"2.0","id":30,"method":"tools/call","params":{"name":"edit_operation","arguments":{"name":"Pocket floor","params":{"feed":300}}}}
```

```json
{"jsonrpc":"2.0","id":31,"method":"tools/call","params":{"name":"get_job","arguments":{}}}
```

Vérifiez la nouvelle valeur et l'état périmé. Sélectionnez **Undo Turn** sur ce tour terminé pour annuler toutes ses modifications en une fois. Ce bouton n'est disponible que tant que les modifications du tour restent les dernières entrées de l'historique. Une modification manuelle ultérieure le désactive ; ne vous attendez pas à ce qu'il écrase un travail ultérieur. Relisez la tâche d'usinage pour confirmer l'avance d'origine.

Pour un agent externe, `undo` annule la dernière commande, et non un tour de conversation désigné. Dans cet exemple à une seule modification, un seul appel rétablit l'avance :

```json
{"jsonrpc":"2.0","id":32,"method":"tools/call","params":{"name":"undo","arguments":{}}}
```

N'envoyez pas aussi cet appel après avoir utilisé **Undo Turn**. Il annulerait une commande antérieure. Après une modification de paramètre ou une annulation, régénérez et vérifiez chaque fois que l'opération est périmée.

## 4. Vérifier un programme et post-traiter le G-code avec confirmation dans le panneau

Choisissez d'abord la machine et le post-processeur corrects pour la commande réelle. Utilisez les pages de réglage et de machine pour examiner les courses, les outils, les porte-outils, les montages, le décalage d'origine et les limites. Les modifications de la machine exigent aussi une approbation. N'utilisez pas un post-processeur commode simplement pour faire disparaître un refus.

Demande dans le panneau : « Régénérez la tâche d'usinage et vérifiez le programme entier. Expliquez chaque constat. S'il réussit la vérification, proposez d'écrire bracket.nc avec le post-processeur que j'ai sélectionné. Attendez ma confirmation. »

```json
{"jsonrpc":"2.0","id":40,"method":"tools/call","params":{"name":"generate","arguments":{}}}
```

```json
{"jsonrpc":"2.0","id":41,"method":"tools/call","params":{"name":"verify","arguments":{}}}
```

Vérifiez le résultat **ok** du programme entier, les problèmes **gate** et les **findings**. Résolvez d'abord tous les constats bloquants. L'exemple suivant n'utilise Fanuc que s'il correspond à la machine et à la commande choisies ; sinon, remplacez-le par le nom correct de votre post-processeur intégré ou par le chemin d'un fichier .cps.

```json
{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{"name":"post","arguments":{"output":"/absolute/output/bracket.nc","post":"Fanuc"}}}
```

Le panneau affiche **Confirmation required**, l'outil et ses arguments. Examinez la destination et le post-processeur. **Allow** autorise cette requête ; **Deny** la refuse. Dans l'application ouverte, le post-traitement exige toujours une approbation. L'approbation ne contourne pas le contrôle avant post-traitement. Une opération périmée, un gougeage, une collision ou un dépassement d'une limite de la machine entraîne toujours le refus de la sortie.

Vérifiez les chemins de fichiers renvoyés. Examinez le programme CN dans la visionneuse de G-code et validez-le sur la machine selon la procédure habituelle de l'atelier avant d'usiner. Consultez [Post-traitement](@/guide/check-and-post/posting.md).

## Confidentialité et dépannage

Les requêtes vers le cloud envoient la demande, les descriptions des outils, la conversation et les résultats des outils au fournisseur sélectionné. Un modèle peut lire des détails du document au moyen de ses outils. N'utilisez un fournisseur cloud que pour des données que vous avez le droit de lui envoyer. **Attach selection** est facultatif et doit être activé. **Attach screenshot** est désactivé, car la capture de la fenêtre graphique n'est pas disponible. Le mode strictement hors ligne régit le transport intégré à l'application, pas les autres programmes ni leur activité réseau.

| Symptôme | Ce qu'il faut vérifier |
|---|---|
| Un modèle ne peut pas appeler d'outils | Pour un modèle Ollama sans outils, CamCraft utilise des modifications proposées, et vous confirmez chacune d'elles. Choisissez un modèle avec outils pour les exécuter directement. |
| Une petite fenêtre de contexte perd les détails anciens | Travaillez par tours courts avec une seule tâche. Redemandez la tâche d'usinage actuelle et examinez les réponses des outils. Ne considérez pas une réponse incomplète comme une modification effectuée. |
| Une erreur de connexion refusée ou « could not be reached » (impossible à joindre) | Démarrez d'abord l'environnement d'exécution local ou l'écouteur de l'application. Vérifiez l'hôte et le port exacts. Les préréglages locaux du panneau nécessitent Ollama sur le port 11434. Le pont MCP utilise le port distinct de l'application, 7777 dans ce guide. |
| HTTP 401 ou 403, ou clé rejetée | Vérifiez la variable d'environnement ou le compte du trousseau indiqués, l'accès au fournisseur et l'identifiant du modèle. Une clé d'environnement périmée a priorité sur le trousseau. Redémarrez après avoir modifié l'environnement de lancement. Ne collez pas la clé dans la conversation. |
| « offline-only mode blocks cloud provider » (le mode strictement hors ligne bloque le fournisseur cloud) | Choisissez un préréglage local, ou ne désactivez Offline only que si l'utilisation du cloud est voulue. |
| Un outil est refusé | Lisez le motif indiqué et examinez le document actuel. Un appel d'outil qui a échoué n'est pas une modification réussie. |
| Un agent connecté à l'application ne peut pas ouvrir un projet | Ouvrez-le vous-même avec File > Open. Les sessions sur l'application ouverte refusent le remplacement du document par `open_project`. |

Certains outils de lecture, tels que `list_features`, acceptent `compact` pour que les réponses restent courtes, et les modèles locaux reçoivent un jeu d'outils de base plus restreint. Ce guide décrit les commandes de l'interface, les options et les outils qui ont été livrés.

<a id="first-check"></a>

## Première vérification

Pour un client externe, examinez d'abord l'état de son serveur CamCraft et sa liste d'outils. Le listage des outils (`tools/list`) ne nécessite aucune requête au modèle ni aucun appel payant au fournisseur. Si vous utilisez une demande à l'agent, son fournisseur peut facturer cette conversation :

> Utilisez uniquement le serveur CamCraft. Listez ses outils, puis appelez `list_operation_types` avec `{}`. Indiquez les types d'opération disponibles. N'importez, ne modifiez, ne générez, n'enregistrez et ne post-traitez rien.

La réussite se traduit par une liste d'outils non vide et un résultat contenant les types d'opération, les paramètres et les valeurs par défaut, et pas seulement par le modèle qui dit s'être connecté. En mode attaché, appelez aussi `get_job` et comparez son réglage avec la fenêtre ouverte. Cet appel est en lecture seule. En mode sans interface graphique, une tâche d'usinage indépendante et vide est normale. Aucune de ces deux vérifications ne prouve qu'un programme d'usinage est sûr. En cas d'échec, utilisez [Diagnostic de connexion](@/guide/automate/mcp.md#connection-diagnostics). Pour le panneau intégré à l'application, utilisez la demande en lecture seule sur la tâche actuelle dans la configuration de son fournisseur ci-dessus ; la configuration du client externe ne configure pas AI Chat.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fai.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fai.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

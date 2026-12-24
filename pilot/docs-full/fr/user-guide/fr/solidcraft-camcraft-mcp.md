> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Piloter SolidCraft et CamCraft avec un seul agent externe

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Un client MCP externe, comme Claude Code, peut se connecter aux deux applications de bureau dans une seule conversation. SolidCraft crée la pièce. CamCraft importe la géométrie enregistrée et programme ses coupes. Ce n'est pas l'AI Chat intégré de CamCraft agissant comme client de SolidCraft.

Ce guide utilise des fichiers locaux et deux fenêtres de bureau visibles. Il s'arrête à la vérification logicielle. Il ne fait pas fonctionner de machine et n'établit pas la sécurité de la machine. Les exemples de commandes ont été vérifiés par rapport au code source et à l'aide, mais pas exercés dans une session complète à deux applications. Utilisez les schémas d'outils de vos versions installées.

## Connecter les deux fenêtres

Installez d'abord les deux applications de bureau et leurs CLI correspondantes. Mettez les CLI dans `PATH`, ou utilisez ci-dessous leurs chemins d'exécutable complets. Créez un dossier local dédié pour cet exemple. Le dossier doit exister avant le démarrage de SolidCraft. Remplacez `/home/USER/cad-cam-demo` par son chemin absolu partout ci-dessous. Ne donnez pas à un agent l'accès à tout votre dossier personnel.

Démarrez les applications dans des terminaux séparés :

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Ce sont deux ports de bouclage local différents, et non des URL HTTP. Gardez-les locaux ; ne les transférez pas vers un autre ordinateur et ne les exposez pas publiquement. SolidCraft lit le jeton de contrôle dans le fichier que son application écrit pour ce port. Ne copiez pas le jeton dans un chat ni dans une configuration de client. Voir sa [documentation MCP](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) publique pour les paquets en bac à sable et la découverte du fichier de jeton.

Pour Claude Code, fusionnez ces entrées dans le `.mcp.json` du projet. Conservez les entrées existantes. Remplacez les noms d'exécutables par des chemins complets si nécessaire. Sous Windows, échappez les barres obliques inverses dans les chemins JSON sous la forme `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Redémarrez le client et approuvez les deux entrées de serveur. Chaque serveur orienté client parle MCP via stdio. Chaque CLI fait le pont vers sa propre fenêtre d'application. Pour un autre client MCP, utilisez son format de configuration de serveur stdio avec les mêmes commandes et tableaux d'arguments ; `.mcp.json` est propre à Claude Code. N'enregistrez pas ces ports comme points de terminaison Streamable HTTP.

Utilisez la liste d'outils du client pour confirmer les deux connexions. Demandez `version {}` et `inspect_design {}` à SolidCraft. Demandez `get_job {}` à CamCraft. Confirmez que les réponses décrivent les fenêtres voulues avant d'apporter des modifications. Le client peut préfixer les noms d'outils par un nom de serveur. Dans ce guide, **SolidCraft** et **CamCraft** identifient le serveur ; les noms en code sont les outils que chaque serveur publie, avant les préfixes propres au client.

Sans `--connect`, CamCraft crée un document séparé sans interface. Sa fenêtre n'affichera pas ces modifications. Son serveur sans interface enregistre les liens de modèle mais n'exécute pas l'observateur de fichiers de la fenêtre.

## Exemple : une plaque avec un trou traversant

Utilisez des documents d'exemple vides, pas un job existant. Enregistrez tout travail existant avant de commencer. Dites à l'agent :

> Utilisez SolidCraft pour créer une plaque en millimètres, de 40 par 30 par 10, avec un trou traversant de 6 mm en X20 Y15. Enregistrez-la localement. Importez-la dans CamCraft et préparez une opération de perçage au foret sur un flan prédimensionné. Générez et vérifiez, mais ne postez pas. Demandez avant toute modification de machine ou de post. Arrêtez-vous à chaque erreur ou cote inattendue. N'envoyez pas de captures d'écran ni de données CAO à un fournisseur cloud sans mon autorisation explicite.

### 1. Créer et enregistrer la pièce dans SolidCraft

Vérifiez que les unités du document de SolidCraft sont des millimètres. Utilisez son outil `describe_command` avec `{"id":"solid.box"}` et `{"id":"solid.hole"}` pour vérifier les contrats de commande installés. La [référence de modélisation](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) publique documente ces formes de commande. Envoyez chaque ligne à **SolidCraft**, dans l'ordre :

| Outil | Arguments |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

La boîte commence à son coin inférieur, pas à son centre. Un trou sans `depth` traverse tout. Vérifiez qu'il y a un seul corps final, des limites de [0,0,0] à [40,30,10] et le trou à travers la face du dessus. Examinez les erreurs de fonction avant d'enregistrer. Gardez le cache de modèle natif activé lors de l'enregistrement de `.sc`. Ne considérez pas le message de réussite d'un outil comme une preuve de la forme.

CamCraft lit les conteneurs `.sc` et `.solidcraft`, mais seulement leur géométrie finale en cache. Il ne rejoue pas les paramètres, les croquis ni l'historique des fonctions de SolidCraft. Le lecteur actuel exige :

- un seul corps B-rep final, et non plusieurs corps, un corps de maillage ou une instance d'assemblage ;
- un corps de la racine du design, et non un corps dans un composant. CamCraft refuse un corps d'un design lié, une copie placée ou un composant déplacé, en indiquant son nom. Il n'applique pas encore le placement du composant (#6707).
- unités de document `mm`, `cm`, `m`, `in` ou `ft` (le modèle a sa taille réelle dans chacune) ;
- un cache valide dont les empreintes SHA-256 du document et de la charge utile correspondent ;
- une disposition de conteneur/cache prise en charge et un encodage de corps `SCBREP05`.

Les dispositions de cache actuelles sont `solidcraft-model-cache/8` et `solidcraft-model-cache/10`, avec le producteur `solidcraft-truck-adapter/4`. Un enregistrement SolidCraft plus récent peut être incompatible même si son extension est `.sc`. Lisez le refus ; ne le contournez pas et ne renommez pas l'extension.

Si l'import natif est refusé, utilisez `export` de **SolidCraft** avec `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Utilisez ensuite ce chemin STEP pour l'import et le lien CamCraft ci-dessous. Exportez seulement la pièce voulue quand le design contient d'autres corps ; utilisez le filtre d'export `bodies` de SolidCraft avec les noms réels des corps. STEP est un transfert de géométrie, et non un transfert paramétrique ou d'historique entre applications. Une copie STEP d'un design avec composants (un design lié, une copie placée ou un composant déplacé) est un fichier STEP d'assemblage. CamCraft le refuse en indiquant son nom quand l'assemblage déplace, tourne ou répète une pièce, parce qu'il n'applique pas encore les placements d'assemblage (#6707).

### 2. Importer et inspecter le lien dans CamCraft

Envoyez ces appels à **CamCraft**. Autorisez la lecture de ce fichier précis uniquement dans la fenêtre quand elle le demande :

| Outil | Arguments |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Un import depuis un fichier crée déjà le lien du modèle. Dans `get_job`, inspectez `models[].source` : il enregistre `path` et `sha256`. Confirmez les cotes et l'orientation dans la fenêtre. Un nom déjà utilisé par un modèle met à jour ce modèle ; ne réutilisez donc pas `Plate` pour une pièce sans rapport.

Pour créer explicitement le lien d'un modèle existant, utilisez `set_model_link` de **CamCraft** avec `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Cela enregistre l'empreinte actuelle du fichier ; cela n'importe **pas** le fichier. Utilisez `import_model` pour synchroniser une géométrie différente avant de définir un lien. Pour arrêter la surveillance, utilisez `{"model":"Plate","path":null}` avec le même outil. `set_model_link` figure dans le registre assemblé par `tools.rs::all()`. `LinkWatch` est un service interne de la fenêtre, et non un outil MCP à appeler.

### 3. Créer l'opération de perçage au foret dans CamCraft

Cet exemple commence avec un flan déjà dimensionné sur le volume extérieur de la plaque. Il ne dresse pas le brut et ne fraise pas son extérieur. Inspectez et approuvez manuellement d'abord la sélection de machine de l'exemple. C'est un modèle logiciel, et non une définition confirmée de votre machine physique.

| Outil | Arguments |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Confirmez que `DR-0600` est un foret de 6 mm dans le catalogue installé. Vérifiez sa portée, son porte-outil, ses avances, sa vitesse de broche, les coordonnées des trous, les profondeurs, le dépassement de sortie, le brut et le système de coordonnées de travail (WCS) avant la génération. Ce WCS est ici le coin supérieur de la plaque. `detect_holes` remplit une opération existante de foret, d'alésage ou de filetage ; son argument est le `name` de l'opération, et non du modèle. Vérifiez qu'elle a trouvé exactement le trou voulu. Ne continuez pas avec une liste de trous vide ou inattendue.

Pour une pièce avec des poches à la place, `detect_pockets` de **CamCraft** avec `{"model":"Plate"}` liste les poches et les rainures reconnues sans créer d'opération. Après inspection, appelez-le avec l'`index` de la fonction renvoyée comme `create`, un `tool` de document compatible et un `name` d'opération. Par exemple, `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` n'est valide qu'après l'ajout de cet outil et la confirmation de la fonction 0. La plaque à trou traversant n'exige pas d'opération de poche. La reconnaissance utilise la géométrie, et ne promet pas que chaque fonction CAO correspond à une opération FAO.

### 4. Générer, vérifier et enregistrer dans CamCraft

| Outil | Arguments |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Lisez chaque note de génération et chaque constat de vérification. `verify` renvoie `ok`, `held_by`, les constats par opération et un `gate` au niveau du programme. Un échange MCP réussi n'est pas une vérification réussie. Arrêtez-vous sur un refus, une trajectoire périmée, un avertissement bloquant ou un contrôle échoué. Corrigez la cause et vérifiez de nouveau ; ne retirez pas un contrôle de sécurité pour obtenir un succès. Approuvez l'écriture du projet quand elle est demandée. Gardez le projet `.cc` enregistré séparé du fichier CAO.

## Modifier le fichier CAO sans changer le programme en silence

Enregistrez une modification volontaire de la géométrie dans SolidCraft vers le même chemin `.sc`. Pour le repli STEP, exportez de nouveau le STEP vers le même chemin STEP lié ; l'enregistrement de `.sc` seul ne change pas ce fichier STEP.

Tant que le projet de CamCraft est ouvert dans la fenêtre de bureau, `LinkWatch` vérifie les fichiers liés environ une fois par seconde. Il vérifie l'empreinte après un changement de taille ou d'heure de modification. Un nouveau SHA-256 met en file un nouvel import sous le même nom de modèle via `UpdateModel`. Les opérations concernées passent à **Stale** ; le brut créé à partir de ce modèle est aussi mis à jour. Rien ne se régénère ni ne se poste de soi-même. Une source manquante ou illisible laisse l'ancien modèle en place et signale le problème. Attendez la fin de l'import et inspectez l'état du modèle et des opérations avec `get_job` avant de continuer.

Revérifiez les sélections de fonctions et relancez `detect_holes` après une modification de trou. Pour une modification de poche, inspectez de nouveau `detect_pockets` et revoyez la géométrie et les profondeurs de son opération. Puis régénérez et vérifiez de nouveau explicitement. CamCraft sans interface n'a pas d'observateur automatique : répétez vous-même `import_model` avec le même nom de modèle. Les chemins absolus évitent l'ambiguïté ; les liens relatifs à la fenêtre se résolvent par rapport au dossier du projet enregistré.

## La sélection de faces suit les noms de SolidCraft

Un design SolidCraft `.sc` (format de cache de modèle 10) conserve le nom SolidCraft de chaque face à côté des facettes du modèle. Un fichier au format 10 dont les noms ne correspondent pas aux facettes s'importe comme avant, avec une note.

À un nouvel import du modèle, la sélection d'une face ou d'un patch par une opération suit sa face d'après le nom SolidCraft. Une sélection ne suit que si les noms ne laissent aucun doute : exactement une nouvelle face du même type a les mêmes noms. Le suivi fait partie de l'étape d'annulation de la mise à jour.

Une opération avec une sélection suivie reçoit une ligne de revue. La ligne de revue retient le post jusqu'à ce que vous marquiez l'opération comme revue. Chaque sélection qui ne peut pas suivre est nommée dans le message de nouvel import et dans la clé `picks` du résultat `import_model`. Sélectionnez de nouveau ces faces. Le fichier de projet enregistre l'enregistrement des faces source du modèle sous la clé facultative `source_faces`.

## Annulation, approbation et limites de confidentialité

- **Deux piles d'annulation :** `undo {}` de CamCraft ne change que l'historique de CamCraft. `undo {}` de SolidCraft ne change que l'historique de SolidCraft. Une conversation n'est pas une transaction distribuée. **Undo Turn** de l'AI Chat de CamCraft n'annule pas les modifications SolidCraft d'un client externe. Inspectez les deux applications avant d'annuler ; une personne peut avoir fait des modifications entre les appels de l'agent.
- **Les fichiers sont séparés :** annuler un import n'annule pas un enregistrement SolidCraft. L'observateur de la fenêtre ne réapplique pas immédiatement la même empreinte de fichier après une annulation ; un autre changement de fichier peut déclencher un autre import. Enregistrez explicitement la géométrie CAO restaurée si c'est l'état partagé voulu.
- **Confirmation manuelle :** gardez activées les demandes d'approbation du client externe. Exigez une confirmation explicite pour `post`, `load_machine` et `edit_machine`, avec les arguments exacts visibles. Le verrou d'approbation en direct de la fenêtre de CamCraft n'approuve jamais automatiquement ces appels. Les changements de fichier et de limites peuvent aussi demander une confirmation. Lorsqu'un appel soumis à ce verrou s'exécute sur la fenêtre en direct, CamCraft ouvre une boîte de dialogue `"Approve <tool>?"` dans la fenêtre de CamCraft et refuse l'appel tant que vous ne l'y avez pas approuvé ; le client doit ensuite renvoyer le même appel avec les mêmes arguments (si une autre boîte de dialogue de CamCraft est ouverte, fermez-la d'abord et réessayez). Un serveur sans interface graphique ne fournit pas cette interface d'approbation de fenêtre ; ne comptez pas sur lui pour la fournir. Cette démonstration ne fait aucun appel `post`. Avant tout post ultérieur, une personne doit confirmer la machine, la commande, le post, le dispositif de serrage, les outils, les décalages et correcteurs et le chemin de sortie. La vérification logicielle ne peut pas certifier une machine.
- **Confidentialité cloud :** une connexion MCP locale ne rend pas l'agent externe local. Les arguments et les réponses des outils peuvent envoyer des paramètres CAO, des noms, des cotes, des chemins de fichiers et des captures d'écran à son fournisseur de modèle. Obtenez une autorisation explicite pour ces données avant d'utiliser un modèle cloud. Sinon, utilisez un agent et un modèle réellement locaux/hors ligne. Vérifiez les réglages réseau, de journalisation et de conservation de ce client. Gardez les fichiers de transfert CAO sur le disque local ; ne collez pas leurs octets bruts dans la conversation.
- **Pas de verrou de confidentialité hérité :** `ai_offline_only` intégré de CamCraft, les commutateurs de sélection/capture d'écran et les limites de réponse du fournisseur ne contrôlent pas un client externe. Ne supposez pas qu'il retire les blocs d'image ni qu'il applique une politique cloud par serveur proposée. Désactivez les outils qui renvoient des images dans le client externe sauf approbation. Examinez aussi les appels en lecture seule : lire un design peut le divulguer même si aucun fichier ne change.

## Sources et lectures complémentaires

Contrats de CamCraft vérifiés à `034e91b8b78fa64989d18e1d5d17344531c4762c` :

- [Registre et schémas des outils](../../crates/app/src/mcp/tools.rs), son [outil de lien de modèle](../../crates/app/src/mcp/model_link_tools.rs) et la [référence générée des outils](../agents/mcp-tools.md).
- [Pont CLI](../../crates/app/src/mcp/bridge.rs), [options de démarrage](start-options.md) et [verrou d'approbation en direct](../../crates/app/src/mcp/live.rs).
- [Lecteur SolidCraft natif](../../crates/kernel/src/solidcraft/mod.rs), [restrictions du cache](../../crates/kernel/src/solidcraft/cache.rs) et [observateur de liens de la fenêtre](../../crates/ui/src/model_link_watch.rs).

Les documents MCP publics et la référence de modélisation de SolidCraft sont liés plus haut à `69ac4646de58dc64befd804157e95120a1622803`. Lisez-les pour les changements de version installée. Ce sont des références d'interface, et non la preuve que cette démonstration a été exécutée sur les deux applications.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

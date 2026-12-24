+++
title = "Tout régénérer depuis un agent"
description = "Reconstruire toutes les trajectoires d'outil du programme via MCP, en une seule étape d'annulation."
weight = 4
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

Un agent connecté au [serveur MCP](@/guide/automate/mcp.md) peut reconstruire tout le programme, comme **Regenerate all** dans l'application :

```
generate { "all": true }
```

- Chaque opération du programme est régénérée dans l'ordre du programme, qu'elle soit à jour ou non.
- L'appel entier constitue une seule étape d'annulation : un seul `undo` rétablit tous les résultats précédents.
- Une opération refusée n'arrête pas l'appel. L'erreur nomme chaque opération refusée, à raison d'une par ligne, puis indique `generated: A, B` avec les opérations qui ont été générées.
- `all` ne peut pas être fourni avec `name`. `all: false` équivaut à un simple `generate`, qui ignore les opérations déjà à jour.

En mode **sans interface** (`camcraft-cli mcp`), l'appel s'exécute dans le processus de travail en arrière-plan, une opération à la fois, et n'écrit rien tant que la dernière n'est pas terminée :

- Un `notifications/cancelled` pour l'appel laisse le document tel qu'il était.
- Une modification ou une annulation pendant son exécution abandonne tout l'appel (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Un second `generate` est refusé tant que le premier appel est en cours d'exécution.

En mode rattaché (`--connect`), l'appel s'exécute de manière synchrone.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

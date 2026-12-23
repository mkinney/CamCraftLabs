+++
title = "Commandes et annulation"
description = "Chaque modification du document est une commande annulable."
weight = 2
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## Tout est commande

Une modification du document n'est jamais une écriture directe dans un champ depuis l'interface. C'est une **commande** : une valeur qui sait s'appliquer au monde ECS et s'inverser exactement.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

L'historique (`History` dans `crates/app/src/commands/mod.rs`) est une pile linéaire d'annulation et de rétablissement des commandes exécutées, et c'est la seule source de vérité sur ce que peuvent faire l'annulation (Ctrl+Z, Cmd+Z sous macOS) et le rétablissement (Ctrl+Y, Cmd+Y sous macOS). L'exécution d'une nouvelle commande vide la pile de rétablissement. L'historique mémorise aussi la profondeur au dernier enregistrement, de sorte qu'annuler jusqu'au point enregistré rend le document à nouveau non modifié.

Exemples : `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. L'état d'affichage éphémère (survol, caméra, aperçus de glisser, position de lecture de la simulation) est géré en mode immédiat et n'est pas annulable.

## Valider à la création

Une commande vérifie ses données d'entrée quand elle est créée, pas quand elle s'exécute. Un brut mal formé, un nom de réglage vide ou une modification sans effet sont refusés avec une `CommandError` qui nomme le problème, de sorte qu'une mauvaise donnée n'entre jamais dans l'historique, et `apply` / `invert` sont de simples écritures qui ne peuvent pas échouer à mi-chemin.

## Les commandes sont livrées avec un outil MCP

`camcraft-cli mcp` lance un serveur Model Context Protocol qui permet à un agent IA de piloter CamCraft ; ses outils (dans `crates/app/src/mcp/`) appellent les mêmes commandes annulables que l'interface graphique. Le [guide des agents IA (MCP)](@/guide/automate/mcp.md) explique comment le lancer et l'utiliser. Une pull request qui ajoute une commande destinée à l'utilisateur ajoute aussi son outil MCP, ou crée une issue de suivi pour cet outil.

## La suppression libère tout

La suppression d'une entité libère toutes les ressources qui lui sont rattachées, par exemple la trajectoire d'outil et les maillages de matière restante mis en cache d'une opération supprimée. Une fuite est traitée comme un bogue critique.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=fr&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).

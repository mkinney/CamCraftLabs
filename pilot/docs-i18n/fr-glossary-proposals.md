<!-- provenance: glossary changes proposed by the French final pass (CamCraftLabs#923); our own text. -->
# French: proposed glossary changes (not applied)

The final pass of the fr pilot ([fr-final-pass.md](fr-final-pass.md)) found glossary rows that do not fit French in
these pages. **None of them is applied**: `data/glossary` is unchanged. Someone who reads French decides each one;
until then, the pages work around them as the "Now in the pages" column says.

| # | Term | Now in the glossary | Proposed | Why | Now in the pages |
|---:|---|---|---|---|---|
| 1 | `air` | passe à vide (tool moving at feed in empty space; an air-cutting pass) | add the literal sense l'air / dans l'air (the place where the wire or the tool moves) | The pages say the post extends the cut 4 mm into air (dans l'air), the post checks the air tails (queues dans l'air), and the program may cut in the air above the part. passe à vide names a pass, not a place; three segments keep the violation. | dans l'air (3 violations) |
| 2 | `exit` | sortie (how the tool leaves the material; the noun) | add the verb sense quitter (the program exits after printing) | The command-line option descriptions say "Print the help text and exit" (Affiche le texte d'aide et quitte); sortie is the noun. The ro final pass decided the same two segments the same way (#883). | quitte (2 violations) |
| 3 | `WCS` | système de coordonnées de travail, système de coordonnées pièce | add a note: the app's page name stays WCS; the expansion is given at first use | "page WCS" is the name of the app page, kept as the app shows it; the work-origin page gives the expansion where WCS is first explained. Forcing the expansion in every mention would not match the screen. | page WCS (2 violations) |
| 4 | `table` | table; table de la machine (the machine table the work is mounted on) | add the data-table sense tableau | A table of command-line options in a source file is un tableau; table would name the machine worktable. The review model's flag there was disagreed. | tableau (kept; no violation) |
| 5 | `control` | commande; commande numérique | add a note for "approval controls" (safeguards that require confirmation), kept as contrôles d'approbation | The MCP page means safeguards, not UI widgets or the CNC control; the review model's flag there was disagreed. | contrôles d'approbation (kept; no violation) |
| 6 | `tool library` | tableau d'outils | ask: *bibliothèque d'outils*? | The source of the row is the tool table page of a control. In the app it is a stored list of tools with their data. | *tableau d'outils* (the glossary word) |

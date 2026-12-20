> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# Créer un thème

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

`assets/themes/theme.json.example` liste chaque réglage qu'un fichier de thème peut définir. Chaque réglage a sa valeur par défaut (le thème sombre).

1. Copiez `theme.json.example` sous un nouveau nom qui se termine par `.json`, dans le même dossier. L'application ne liste que les fichiers `.json`, elle ne liste donc jamais l'exemple.
2. Modifiez `descriptor.name`. Réglez `base` sur `dark` ou `light`.
3. Modifiez les valeurs voulues. Supprimez les réglages que vous ne voulez pas changer : un réglage que le fichier omet garde la valeur de `base`. Il y a une exception : les couleurs du cube de vue, des repères, des axes et du survol (`cube_edge` à `viewport_hover`) suivent `viewport`. Si `viewport` rend la vue 3D claire sur une base sombre, ou sombre sur une base claire, chacune de ces couleurs que le fichier omet prend la valeur de l'autre thème intégré.
4. Sélectionnez le thème dans le sélecteur de thème.

Le chargeur refuse un fichier en le nommant quand une couleur n'est ni `#rrggbb` ni `#rrggbbaa`, quand un nom de réglage n'est pas connu, ou quand le texte n'est pas lisible sur son fond. Une valeur de géométrie hors de sa plage est ramenée dans la plage.

## Couleurs (`colors`)

| Réglage | Ce qu'il change |
|---|---|
| `ink` | Fond de la fenêtre et des panneaux |
| `ink_alt` | Fond du ruban, de l'explorateur et des en-têtes |
| `well` | Champs de saisie et creux vides |
| `text` | Texte courant |
| `text_dim` | Texte secondaire |
| `text_faint` | Texte désactivé et texte d'aide |
| `border` | Lignes entre les zones |
| `accent` | Accent de sélection et de survol |
| `accent_hover` | Accent quand le pointeur est dessus |
| `field_bg` | Fond d'un champ de saisie |
| `field_hover` | Fond d'un champ de saisie sous le pointeur |
| `field_active` | Fond d'un champ de saisie pendant sa modification |
| `selection_bg` | Sélection de texte et surbrillance d'une liste ouverte |
| `selection_stroke` | Contour d'une sélection |
| `viewport` | Fond de la vue 3D |
| `ribbon_ink` | Encre d'un glyphe de ruban simple |
| `handle_shade` | Ombre sous une poignée de déplacement ou de rotation, son affichage et les triades d'origine |
| `handle_text` | Texte d'affichage d'une poignée de déplacement ou de rotation dans la vue 3D |
| `pick_rim` | Bord d'un point choisi dans la vue 3D |
| `cube_edge` | Contour d'une face du cube de vue et d'un bouton de navigation |
| `cube_label` | Étiquette d'une face du cube de vue |
| `cube_glyph_on` | Glyphe d'un bouton de navigation activé |
| `cube_glyph_off` | Glyphe d'un bouton de navigation désactivé |
| `viewport_hint` | Aide de pilotage dans le coin de la vue 3D |
| `marker_stem` | Tige du repère d'outil pendant la lecture |
| `marker_ring` | Anneau du repère d'outil pendant la lecture |
| `marker_dot` | Point central du repère d'outil pendant la lecture |
| `axis_x` | Axe X du bouton Axes et d'une poignée |
| `axis_y` | Axe Y du bouton Axes et d'une poignée |
| `axis_z` | Axe Z du bouton Axes et d'une poignée |
| `viewport_hover` | Point de survol sur le cube de vue et facette survolée de la pièce usinée |
| `overlay_panel` | Fond du panneau de progression de la génération sur la vue 3D |
| `overlay_edge` | Contour du panneau de progression de la génération |
| `overlay_text` | Texte du panneau de progression de la génération, et cadre et texte de l'indication de dépôt de fichier |
| `overlay_track` | Piste de la barre de progression de la génération |
| `drop_veil` | Voile sur la vue 3D pendant qu'un fichier est glissé sur la fenêtre |
| `empty_hint` | Texte de la vue 3D vide |
| `pick_halo` | Halo sombre sous une arête choisie et sous le survol d'une ligne de la liste Geometry |
| `plate_hole` | Croix des trous et noms des lignes et des colonnes d'une plaque de montage |
| `plate_dowel` | Losanges de goujon d'une plaque de montage |
| `gcode_line` | Le mouvement de la ligne de G-code sélectionnée, dans la vue 3D |
| `tool_ground` | Fond des aperçus d'outil, de porte-outil et de profil |
| `tool_axis` | Ligne centrale d'un aperçu d'outil |
| `tool_grid` | Lignes de niveau de l'aperçu du profil d'outil |
| `tool_flute` | Bande de coupe d'un aperçu d'outil |
| `tool_shank` | Queue d'un aperçu d'outil et d'une vignette de bibliothèque |
| `tool_body` | Corps du porte-outil dans un aperçu d'outil ou de porte-outil |
| `tool_edge` | Contour d'un aperçu d'outil ou de porte-outil |
| `tool_holder` | Contour du porte-outil dans l'aperçu du profil d'outil et de l'outil ; son remplissage est cette couleur, en partie transparente |
| `tool_note` | Notes et étiquettes dans les aperçus d'outil et de porte-outil |
| `tool_dim` | Lignes de cote du porte-outil et des vues de côté |
| `thumb_flute` | Partie coupante d'une vignette du tableau d'outils |
| `tool_model_flute` | Partie coupante (goujures) de l'aperçu d'outil 3D, ombrée par la lumière |
| `tool_model_shank` | Queue de l'aperçu d'outil 3D, ombrée par la lumière |
| `tool_model_holder` | Porte-outil de l'aperçu d'outil 3D, ombré par la lumière |
| `bad_ink` | Une valeur refusée ou une fraise qui ne peut pas travailler : texte et contour |
| `warn_ink` | Un avertissement de l'ensemble outil |
| `mount_axis` | Axe de la broche de la page du corps de l'outil, et flèche longitudinale de tournage |
| `mount_radial` | Flèche radiale de tournage de la page du corps de l'outil |
| `mount_tip` | Point de la pointe d'outil de la page du corps de l'outil |
| `mount_origin` | Anneau d'origine du modèle de la page du corps de l'outil |
| `mount_hint` | Texte d'aide de sélection de la page du corps de l'outil |
| `close_hover` | Remplissage au survol du bouton de fermeture d'une fenêtre flottante |
| `close_ink` | La croix d'un bouton de fermeture survolé |

Un thème ne définit pas les couleurs qui portent un sens : les couleurs de verdict d'une simulation (propre, reste, gougeage, non jugé), les types de mouvement (avance, mouvement rapide, plongée), la sélection, les rôles de limite, et le texte d'avertissement, d'erreur et d'élément manquant des pages. Chaque mode de vision des couleurs (préférences d'affichage) a son propre jeu fixe, et chaque jeu est testé pour que ces couleurs restent distinctes pour cet œil. Un fichier de thème avec une telle clé est refusé avec "unknown token" (jeton inconnu).

## Géométrie (`geometry`, en points)

Pour agrandir ou réduire toute l'interface, ne changez pas ces tailles. Utilisez **Settings > Appearance > UI scale** (75 % à 250 %), ou Ctrl+Plus, Ctrl+Minus et Ctrl+0. L'échelle de l'interface change ensemble le texte, les icônes et l'espacement, et l'application la conserve pour le prochain démarrage.

| Réglage | Ce qu'il change | Plage |
|---|---|---|
| `radius_widget` | Rayon des coins des commandes et des cellules du ruban | 0 à 12 |
| `radius_window` | Rayon des coins des fenêtres | 0 à 24 |
| `radius_menu` | Rayon des coins des menus et des listes | 0 à 24 |
| `item_spacing_x`, `item_spacing_y` | Écart entre les éléments | 0 à 32 |
| `button_padding_x`, `button_padding_y` | Marge intérieure des boutons | 0 à 32 |
| `control_height` | Hauteur minimale d'un champ de saisie | 12 à 64 |
| `row_height` | Hauteur d'une ligne de l'arborescence de l'explorateur | 12 à 64 |
| `cell_h` | Hauteur d'une cellule du ruban | 24 à 96 |
| `cell_w` | Largeur maximale d'une cellule du ruban | 24 à 96 |
| `glyph_px` | Bord d'un glyphe du ruban | 8 à 64 |
| `font_label` | Légende sous un glyphe du ruban | 6 à 32 |
| `font_label_min` | Plus petite taille d'une légende de ruban trop longue pour sa cellule. Elle n'est jamais plus grande que `font_label` | 6 à 32 |
| `font_caption` | Légende de groupe du ruban | 6 à 32 |
| `font_row` | Libellé de ligne de l'explorateur | 6 à 32 |
| `font_row_suffix` | Suffixe de ligne de l'explorateur | 6 à 32 |
| `ribbon_tab_h` | Hauteur de la ligne des onglets du ruban | 12 à 48 |
| `ribbon_cell_top_gap` | Écart entre la ligne des onglets et les cellules | 0 à 24 |
| `ribbon_caption_gap` | Écart entre le cadre de la cellule et la ligne de légende | 0 à 24 |
| `ribbon_caption_row_h` | Hauteur de la ligne de légende | 12 à 48 |
| `ribbon_bottom_gap` | Écart sous la ligne de légende | 0 à 24 |
| `tree_glyph_px` | Bord d'un glyphe de l'arborescence de l'explorateur | 8 à 64 |
| `tree_inset_x` | Retrait gauche de la racine de l'arborescence de l'explorateur | 0 à 32 |
| `tree_indent` | Retrait pour chaque niveau de l'arborescence de l'explorateur | 0 à 32 |
| `tree_eye_reserve` | Largeur réservée à l'œil de visibilité d'une ligne de l'explorateur | 12 à 64 |
| `tree_pad_x`, `tree_pad_y` | Marge intérieure d'un en-tête et d'une ligne de l'explorateur | 0 à 32 |
| `tree_suffix_gap` | Écart entre le libellé d'une ligne de l'explorateur et son suffixe | 0 à 32 |
| `tree_header_boost` | Taille supplémentaire de la police d'un en-tête de l'explorateur | 0 à 12 |
| `highlight_stroke_px` | Épaisseur de ligne d'une règle active, d'une surbrillance de ligne et d'une cible de dépôt | 0.5 à 8 |
| `window_margin` | Espace entre le bord d'une fenêtre flottante et son contenu | 0 à 24 |
| `status_h` | Hauteur de la bande d'état du bas | 16 à 64 |
| `ribbon_tab_pad_x` | Espace de chaque côté du nom d'un onglet du ruban | 2 à 32 |
| `ribbon_tab_gap` | Écart entre deux onglets du ruban | 0 à 24 |
| `ribbon_tab_stroke` | Épaisseur du soulignement de l'onglet actif du ruban | 1 à 8 |

Les boutons et les libellés de groupe du ruban utilisent les tailles du ruban du kit SolidCraft (#5889). Les réglages `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h` et `ribbon_bottom_gap` se chargent toujours depuis un fichier de thème, mais le ruban ne les utilise pas.

Les réglages d'onglet d'opération `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius` et `font_op_tab` n'existent plus (#5962). Un fichier de thème qui les contient se charge toujours. CamCraft les ignore et signale chacun d'eux.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28fr%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28fr%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=fr&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).

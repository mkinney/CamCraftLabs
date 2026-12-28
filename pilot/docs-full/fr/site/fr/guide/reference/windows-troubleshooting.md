+++
title = "Dépannage sous Windows"
description = "Essayer un autre backend graphique, contrôler un PC qui se fige et rassembler un rapport de problème utile."
weight = 6
+++

> **Travail en cours.** Ceci est un aperçu de la traduction, pas la documentation officielle. Pour la documentation officielle, consultez <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> Cette page est une traduction automatique. Aucun locuteur natif ne l'a encore relue. En cas de différence avec la page anglaise, la page anglaise fait foi.

## L'application ne démarre pas ou se ferme aussitôt

Essayez un autre backend graphique : la voie que CamCraft utilise pour dessiner sa fenêtre. Fermez CamCraft, faites un clic droit sur son raccourci Windows, sélectionnez **Properties** et modifiez **Target**. Gardez le chemin de l'exécutable entre guillemets et ajoutez l'option après le guillemet fermant. Par exemple, en remplaçant le chemin par celui de votre installation :

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Cliquez sur **Apply** et lancez ce raccourci. Essayez un seul backend à la fois :

- `--gpu-backend vulkan` utilise Vulkan. Sur une carte AMD intégrée, CamCraft essaie déjà Vulkan avant Direct3D 12. Si l'écran devient noir avec la sélection automatique, commencez par cette option.
- `--gpu-backend dx12` utilise Direct3D 12, l'interface graphique native de Windows. Une carte dédiée, et un ordinateur portable hybride, essaient toujours ce moteur en premier.
- `--gpu-backend gl` utilise OpenGL, une autre interface graphique qui peut aider lorsqu'un pilote a des difficultés avec les autres backends.

Ces options ne réparent pas un pilote et ne garantissent pas qu'un backend fonctionne sur votre PC. Notez lesquels démarrent correctement. Retirez l'option pour revenir à la sélection automatique. Pour un message d'erreur précis, voir [Dépannage](@/guide/reference/troubleshooting.md).

## Tout le PC se fige ou l'écran affiche de la « neige »

Un bureau figé ou un affichage corrompu peut indiquer un blocage du pilote graphique ou du matériel, déclenché pendant que CamCraft dessine sa vue 3D. Cela diffère de la fermeture de la seule fenêtre de CamCraft. Le symptôme seul ne permet pas d'identifier le composant défaillant. Un signalement concernait un Ryzen 5 de bureau avec une puce graphique Radeon intégrée ; il n'établit pas que tous les PC similaires ont le même problème.

Enregistrez votre travail avant de faire des essais. Essayez ces vérifications dans l'ordre, en ne changeant qu'une chose à la fois :

1. Installez le dernier pilote graphique adapté depuis [AMD](https://www.amd.com/en/support/download/drivers.html), [Intel](https://www.intel.com/content/www/us/en/download-center/home.html) ou [NVIDIA](https://www.nvidia.com/en-us/drivers/), correspondant à votre matériel graphique et à votre version de Windows. Redémarrez et réessayez.
2. La puce graphique intégrée partage la RAM principale du PC. Si un profil mémoire **XMP** ou **EXPO** est activé dans votre BIOS, essayez de le désactiver pour faire un essai avec les réglages standard de la RAM. Notez le réglage d'origine pour pouvoir le rétablir. Si la carte mère propose **UMA Frame Buffer Size**, son réglage habituel **Auto** est le point de départ. N'essayez une allocation manuelle de 2–4 GB que si le fabricant de la carte la prend en charge et si vous avez assez de RAM ; les options disponibles et les tailles adaptées dépendent de la RAM installée. Il s'agit d'un essai de diagnostic, et non d'une solution éprouvée contre les blocages. Cela réserve de la RAM pour le graphisme et en laisse moins à Windows. Voir [les conseils d'AMD sur l'UMA](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html).
3. Consultez la page d'assistance du fabricant du PC ou de la carte mère pour une mise à jour du BIOS. Suivez les instructions de ce fabricant pour votre modèle exact et maintenez l'alimentation électrique pendant toute la mise à jour.
4. Comparez les températures du processeur et de la puce graphique aux limites indiquées par le fabricant du matériel. Arrêtez les essais si les températures dépassent ces limites. Vérifiez le refroidissement et faites appel à une assistance matérielle si le PC reste instable.

## Tester le PC lui-même

Enregistrez votre travail et fermez d'abord les autres applications. Les tests de charge peuvent figer ou redémarrer un PC instable. Ces outils proposent des éditions gratuites pour un usage personnel ; ils sont cités comme moyens de diagnostic possibles, sans être recommandés par CamCraft :

| Outil | Ce qu'il vérifie |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | Teste la RAM après un démarrage depuis une clé USB. Suivez ses instructions de préparation de la clé USB ; l'écriture de l'image de test efface la clé USB sélectionnée. |
| [OCCT](https://www.ocbase.com/occt) | Teste la stabilité du processeur, de la RAM et de la partie graphique, avec surveillance des températures. Lancez un seul test à la fois. |
| [HWiNFO64](https://www.hwinfo.com/) | Affiche les capteurs matériels, y compris les températures du processeur et de la puce graphique ; il ne les soumet pas lui-même à un test de charge. |

Un test réussi ne prouve pas que chaque composant ou pilote est sain. Notez les erreurs et les températures au lieu d'imposer à plusieurs reprises le même test à un PC qui se fige.

## Ce qu'il faut nous envoyer

Indiquez la **version** de CamCraft, votre version de Windows, le backend que vous avez essayé et l'étape exacte où l'échec s'est produit. Précisez si seul CamCraft s'est fermé ou si tout le PC a cessé de répondre. Joignez le texte de l'erreur et un petit projet qui la reproduit, si vous pouvez en partager un.

Appuyez sur **Windows+R**, tapez `dxdiag`, appuyez sur **Enter**, puis choisissez **Save All Information**. Le rapport décrit votre matériel graphique et vos pilotes. Il contient le **PC name**. Lisez le rapport avant de le partager et supprimez les informations personnelles que vous ne souhaitez pas publier.

CamCraft tient un fichier journal, `%APPDATA%\camcraft\camcraft.log`, et écrit les mêmes diagnostics dans le terminal qui l'a lancé. Chaque démarrage ajoute des lignes au fichier. Pour le trouver, appuyez sur **Windows+R**, tapez `%APPDATA%\camcraft` et appuyez sur **Enter**.

Pour essayer un autre backend graphique, ouvrez **Command Prompt** (`cmd.exe`) et exécutez la commande suivante, avec le chemin de votre exécutable :

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

Reproduisez le problème et fermez CamCraft. Vérifiez que le journal ne contient pas d'informations personnelles avant de le partager. Un blocage de tout le PC peut empêcher l'écriture des derniers messages.

Envoyez le rapport et le journal disponible dans un [ticket GitHub](https://github.com/NeoTech/Camcraft/issues) ou sur le [Discord CamCraft](https://discord.gg/bBWjkAgX5). Les signalements qui s'y trouvent peuvent être publics.

## Windows sur ARM et machines virtuelles

La version Windows est une compilation x64. Windows 11 sur ARM l'exécute au moyen de l'émulation x64, ce qui ajoute une surcharge. Les machines virtuelles dépendent aussi des cartes graphiques et des pilotes qu'elles présentent à Windows.

Une machine virtuelle Parallels ARM signalée a exécuté CamCraft avec un moteur de rendu logiciel, qui dessine sur le processeur et était plus lent. Il s'agit d'un résultat rapporté pour cette configuration, et non d'une garantie de compatibilité pour d'autres machines virtuelles ou des PC ARM. Indiquez dans votre rapport le produit de virtualisation, la version de Windows et la carte graphique.

---

**Proposer une modification :** [corriger la traduction](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28fr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corriger le texte anglais](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28fr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=fr&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).

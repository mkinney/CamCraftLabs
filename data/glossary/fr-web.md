<!-- provenance: result of the web check of the doubtful French words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: French

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/fr.md](questions/fr.md).

| Terms looked up | 72 |
|---|---|
| have a word from two publishers (`high`) | 23 |
| from one publisher (`medium`) | 12 |
| only a translated page, a near sense or a weak page (`low`) | 33 |
| nothing found | 4 |
| pages and documents cited | 60 |

## What changed in the older rows

These rows are now `low`, with the reason in their note. The word and its source stay in the file.

| Rank | Term | Word | Source | Was | Word to use |
|---|---|---|---|---|---|
| 70 | land | saillie | ROUTLEDGE-FTD-1994 p. 2961 | high | listel |
| 88 | sketch | croquis | ROUTLEDGE-FTD-1994 p. 4917 | high | esquisse |
| 168 | bend | cintrage | ROUTLEDGE-FTD-1994 p. 501 | high | pli |
| 203 | retract | rétracter | HAAS-FR-LATHE-2023 p. 21 | medium | retrait |
| 300 | deburr | bavures | FR-GUICHARD-2013 PDF p. 88 | medium | ébavurer |

Both readers think that these words are wrong too, but the rows stay as they are:

- flute, *cannelure*: no other word with two publishers
- flute, *cannelures*: no other word with two publishers
- flutes, *cannelures*: no other word with two publishers
- component, *organe*: two sources of its own: IATE, ROUTLEDGE-FTD-1994
- collet, *mandrin à pince*: no other word with two publishers
- trunnion, *tourillon*: no other word with two publishers
- peck, *perçage profond universel*: no other word with two publishers
- dowel, *goujon*: two sources of its own: IATE, ROUTLEDGE-FTD-1994
- chamfer mill, *fraise conique*: no other word with two publishers
- bend radius, *rayon de cintrage*: no other word with two publishers

Every new word is in `fr-web.tsv`.

## The hints of the second model

51 hints: 29 right, 18 partly right, 0 wrong, 4 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Open*: no usable page. The verdict is that of the second reader.
In the last column "I" is the first reader, who may name a page that was dropped later (see the notes).

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| setup | configuration de la pièce | posage (medium), sous-phase (medium), configuration (low), phase (low) | French sources say posage (TopSolid) or phase and sous-phase (Lille, éduscol), but Onshape CAM calls a setup configuration, without de la pièce. |
| jaw | mâchoire | mors (high) | The chuck manual of Röhm and the vise pages of Hoffmann and Schunk say only mors. **Second reader:** Mors is confirmed for chuck and vise, but nothing read shows that mâchoire is wrong: it rests on not meeting the word. Two reference sources in the items file have it, and a search listed French vise pages with mâchoire fixe and mâchoire mobile (Haas, refused with 403; Insize, not opened). |
| jaws | mâchoires | mors (high) | Röhm, Hoffmann, Schunk and Tivoly say mors for chuck and vise jaws. **Second reader:** Mors is confirmed for chuck and vise, but nothing read shows that mâchoire is wrong: it rests on not meeting the word. Two reference sources in the items file have it, and a search listed French vise pages with mâchoire fixe and mâchoire mobile (Haas, refused with 403; Insize, not opened). |
| jaws | mâchoire | mors (high) | Röhm, Hoffmann, Schunk and Tivoly say mors, which is the same in singular and plural. **Second reader:** Mors is confirmed for chuck and vise, but nothing read shows that mâchoire is wrong: it rests on not meeting the word. Two reference sources in the items file have it, and a search listed French vise pages with mâchoire fixe and mâchoire mobile (Haas, refused with 403; Insize, not opened). |
| roughing | dégrossissage | ébauche (high), dégrossissage (low) | Ébauche is the usual word on the pages read, but the PFERD milling catalogue also writes dégrossissage de l'aluminium. |
| gauge length | longueur d'outil | jauge (low), jauge outil (low) | Éduscol and Cetim say jauge or jauge outil for length and radius together; longueur de jauge was not found, and nothing read shows that longueur d'outil is wrong. |
| parallels | cale | cales de précision (low), cales parallèles (low) | Hoffmann sells cales parallèles for vises, and cale alone was not met for this; éduscol says cales de fraisage. **Second reader:** Éduscol says cales de fraisage and EPFL cales de précision for spacers under the work, so cale is the right base word and only too bare alone. |
| pattern | motif | répétition (high), motif (low) | The command is Répétition in TopSolid and Onshape, but TopSolid uses motif for the layout that the copies follow; réseau was not met. |
| job | tâche d'usinage | gamme d'usinage (low), tâche d'usinage (low) | Onshape CAM does call a job tâche d'usinage, but TopSolid and the University of Lille say gamme d'usinage for the ordered operations of a part. |
| tool library | tableau d'outils | bibliothèque d'outils (low) | Onshape CAM says bibliothèque d'outils for the library; the table in a machine control is a different thing, called table d'outils in the LinuxCNC manual. |
| spot drill | foret à centrer | foret à pointer (high), foret à centrer CN (low) | The drilling course of Constantine (`FR-UMC-PERCAGE`) and Janin say foret à pointer, but Hoffmann sells its 90 degree spotting drill as foret à centrer CN. |
| compensation | compensation de fraise | correction de rayon (low), compensation de rayon d'outil (low) | HEIDENHAIN says correction de rayon and the LinuxCNC manual compensation de rayon d'outil, both translated; compensation de fraise was not met. **Second reader:** Rests on never meeting the word; the Haas manual in the items file uses it. |
| counterbore | chambrage | chambrage (low), lamage (low) | HEIDENHAIN and Gühring say lamage, but Onshape names and defines its counterbore type as Chambrage. |
| surface speed | vitesse de surface | vitesse de coupe (high) | Vitesse de coupe is the word in PFERD and éduscol, but our Haas lathe manual has vitesse de surface constante, the constant surface speed. |
| core pin | broche de noyau | broche (low), tige noyau (low) | Protolabs defines broche for this pin and Meusburger sells tiges noyau; broche de noyau was not met. **Second reader:** Broche is defined by one translated glossary, and tige noyau is the same kind of compound; broche de noyau was only not met. |
| void | vide | retassure interne (low), vides (low), vides internes (low) | Protolabs writes vides internes and also bare vides for this defect in the plural; the ENS casting course says retassure interne. |
| mist coolant | brouillard de coupe | arrosage par brouillard (low), micro-lubrification (low), microlubrification (low) | The LinuxCNC manual says arrosage par brouillard for M7, and brouillard de coupe was not met. **Second reader:** One community translation says arrosage par brouillard; brouillard de coupe was only not met. |
| control dialect | dialecte de commande numérique | dialecte (low) | The LinuxCNC manual does speak of dialectes, but of the language RS274 and not of the control. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| bar | Plat | barre (high) | The 2022 bar-turning exam paper calls round stock Barre Ø 3; plat was not met for it. |
| flute | cannelure | goujure (low), goujures (low) | PFERD, Hoffmann and Gühring all say goujure for the flute of a cutter; the Röhm manual uses cannelures for a serrated bar. |
| flute | cannelures | goujure (low), goujures (low) | PFERD, Hoffmann and Gühring all say goujures in the plural. |
| flutes | cannelures | goujures (low) | The Hoffmann tool table has Nombre de goujures, and PFERD and Gühring also say goujures. |
| home | "home" | origine machine (low) | The LinuxCNC manual, a translation, says origine machine, and the Cetim programme lists it among the origines. |
| mate | Coïncidence | contrainte (high) | EPFL and Onshape call the general relation contrainte; the EPFL text has coïncidente as one kind of it. |
| land | saillie | listel (high) | Gühring and the drilling course of Constantine (`FR-UMC-PERCAGE`) say listel; saillie was not met on any tool page. |
| finishing | finissage | finition (high) | TopSolid and PFERD say finition; finissage was not met. |
| infeed | mise en position radiale | prise de passe (low), pénétration (low) | Sandvik Coromant and the LinuxCNC manual say pénétration for thread infeed. |
| sketch | croquis | esquisse (high) | TopSolid, Onshape and the EPFL SOLIDWORKS guide all say esquisse. |
| component | organe | composant (high) | TopSolid, Onshape and the EPFL guide all say composant for a part placed in an assembly. |
| collet | mandrin à pince | pince de serrage (medium), pince (low) | The Hoffmann sheet uses mandrin à pinces for the chuck and pince de serrage for the collet itself. |
| trunnion | tourillon | berceau (medium), table roto-basculante sur berceau (medium) | Huron and Machines Production say berceau for the tilting support of a rotary table; tourillon was not met. |
| mesh | maille | maillage (low) | The Onshape help says maillage for an imported triangle mesh. |
| bend | cintrage | pli (high), pliage (low) | TopSolid, EPFL and Cetim say pli for the bend and pliage for the operation; TopSolid uses cintré for profiles. |
| probe | sonde | palpeur (high), palpeur 3D (low) | HEIDENHAIN, the LinuxCNC manual and the éduscol syllabus all say palpeur. |
| hub | moyeu du rotor | moyeu (low) | SPIROL and Protolabs say just moyeu for a hub on a shaft. |
| retract | rétracter | retrait (high), dégagement (low) | HEIDENHAIN says dégager and dégagement, TopSolid and LinuxCNC retrait; rétracter was met only for a probe tip. |
| blind | aveugle | borgne (low) | Onshape says borgne. **Second reader:** Right: the Maurin page says trous borgnes too. |
| peck | perçage profond universel | débourrage (low) | That is the name of HEIDENHAIN cycle 205, while the LinuxCNC manual and our Haas mill manual say débourrage. Both are translations. |
| dowel | goujon | goupille (high), goupille cylindrique (medium) | Maurin, Meusburger and the drawing course of Constantine (`FR-UMC-ASSEMBLAGES`) say goupille cylindrique for the locating pin, and Maurin lists goujons apart with screws and bolts. |
| workpiece | pièce à travailler | pièce à usiner (low) | HEIDENHAIN, Hoffmann and Röhm all say pièce à usiner. |
| fixed jaw | bec fixe | mors fixe (medium) | The éduscol milling course says mors fixe for the fixed jaw of the vise. **Second reader:** Agree, but it rests on one page. |
| chamfer mill | fraise conique | fraise à chanfreiner (low) | Hoffmann and PFERD both sell it as fraise à chanfreiner. |
| cross hole | perçage en croix | perçage transversal (low) | Two Gühring catalogues say perçage transversal, one of them with a drawing of the crossing holes. **Second reader:** Agree, but both catalogues are one publisher. Tivoly uses en croix for a cross-shaped drill point, which supports the hint. |
| bend radius | rayon de cintrage | rayon intérieur de pliage (medium), rayon de courbure (low) | EPFL says rayon intérieur de pliage and Dassault Systèmes rayon de pliage; cintrage was not met for sheet metal, but translated Onshape help has rayon de courbure. |
| deburr | bavures | ébavurer (high), ébavurage (low) | Sandvik uses bavures for the burrs themselves, while TopSolid and PFERD say ébavurer and ébavurage for removing them. |
| arc | trajectoire circulaire | arc de cercle (low) | HEIDENHAIN itself says arc de cercle for the shape. |
| feature control frame | Tolérancement géométrique (GPS) | cadre (high) | TopSolid and Onshape call the box cadre and use tolérance géométrique for the whole callout. |

### Open

lead (*hauteur du pas*), neck (*collet*), center mark (*Repère central*), sprue plate (*plaque de carotte*).

## Texts of the guides to redo

Segments of the translated guides (`pilot/*/memory/fr`) whose English text has the term and whose translation still has the old
word. A list only, nothing in the guides was changed. The word can stand there in another sense: read each one.

| Term | Old word | New word | Segments | Pages |
|---|---|---|---|---|
| bar | Plat | barre | 2 | guide/multi-axis/operations-multiaxis, guide/operations/operations-turning |
| mate | Coïncidence | contrainte | 1 | vendor-fixtures |
| finishing | finissage | finition | 1 | guide/design-approach |
| sketch | croquis | esquisse | 8 | guide/operations/operations-2d, solidcraft-camcraft-mcp |
| collet | mandrin à pince | pince de serrage | 1 | guide/set-up/workholding |
| trunnion | tourillon | berceau / table roto-basculante sur berceau | 15 | guide/automate/mcp, guide/check-and-post/machines, guide/check-and-post/posting, guide/multi-axis/_index, guide/multi-axis/indexed, guide/multi-axis/machines-and-tcp, and 2 more |
| retract | rétracter | retrait | 11 | guide/check-and-post/posting, guide/fundamentals/chips-and-coolant, guide/multi-axis/checks, guide/multi-axis/operations-multiaxis, guide/operations/operations-2d, guide/operations/operations-3d, and 1 more |

## Nothing found

chain, skin, spring pass, sprue plate.

This says that the readers found no usable page, not that no word exists.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- PDF files over 10 MB, encrypted files, and sites that refuse automated readers or answered 403 were not read.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second publisher beside a page written in the language.
- Left out for its passages of Wikipedia: *Polycopié de cours* (`Polycopié_fedaoui.pdf`), Université Frères Mentouri Constantine, Institut des sciences et techniques appliquées. Its PDF pages 32 and 36 have text of the articles *Perçage* and *Perceuse*. It is not one of the two Constantine documents that are cited, `FR-UMC-PERCAGE` and `FR-UMC-ASSEMBLAGES`, and no word rests on it.
- Left out because a third party put it online: *Production par commande numérique*, chapters 2 and 3, a course of ISET Siliana on the site Technologue Pro. Without it *origine machine*, *débourrage* and *correction de rayon* are `low`, and *arc* and *compensation de rayon* have no page.
- Left out for their style: two pages of Dassault Systèmes read as machine-translated, and a page of Elephorm and one of Huyghe as machine-written.
- *feature control frame*: the pages say `cadre` alone.

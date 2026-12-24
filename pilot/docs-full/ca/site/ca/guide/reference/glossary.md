+++
title = "Glossari"
description = "Què signifiquen els termes de CamCraft, amb les paraules que fa servir l'aplicació, i la pàgina de la guia que tracta cadascun."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Cada entrada explica com CamCraft utilitza el terme i enllaça amb la pàgina de la guia que el tracta a fons. Els termes estan ordenats alfabèticament.

**Adaptive.** Un tipus d'operació de fresatge 2D que fa el desbast d'una àrea amb passades adaptatives, i també una de les estratègies de caixera 3D. Consulteu [Operacions](@/guide/operations/_index.md).

**Capacitats.** La màscara que un postprocessador `.cps` declara al seu manifest: 1 per a fresatge i 2 per a tornejat. Un postprocessador que no declara cap màscara es considera que no torneja, de manera que CamCraft mai no endevina què parla un dialecte. Consulteu [Postprocessament](@/guide/check-and-post/posting.md#post-processors).

**Material en brut heretat.** El material que deixa una estacada. Una estacada posterior el pot prendre com a origen del seu material en brut en lloc del material en brut inicial, de manera que la verificació i el mecanitzat del material restant veuen el material ja eliminat. Les estacades noves també poden heretar de l'estacada activa el material en brut i el decalatge d'origen. Consulteu [Estacades](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Col·lisió.** Un moviment que colpeja un utillatge. El postprocessador comprova tot el programa per detectar col·lisions i es nega a escriure'l quan un moviment en toca un. Consulteu [Postprocessament](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Dades CL.** Dades de posició de l'eina de tall (cutter location): la llista neutra de posicions de l'eina que el CAM produeix abans que cap postprocessador la converteixi en codi G. Consulteu [Del model a la màquina](@/guide/model-to-machine.md#the-five-steps).

**Dialecte.** La variant pròpia del codi G de cada control numèric, que escriu un script de postprocessador. La pàgina Post ofereix els dialectes pel seu nom. Consulteu [Postprocessament](@/guide/check-and-post/posting.md#post-processors).

**Prova en buit.** Executar un programa sense tallar (un tall en buit), per trobar alarmes i moviments erronis de manera segura. Consulteu [Del model a la màquina](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Un convertidor independent de fitxers CAD natius a dissenys de SolidCraft (`.sc`). No forma part de CamCraft. Consulteu [Del model a la màquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Calcula la trajectòria de l'eina d'una operació i la comprova. Una generació que no pot crear una trajectòria segura s'atura amb un missatge que indica el paràmetre o la geometria que falla, i mai no deixa una trajectòria parcial. Consulteu [Operacions](@/guide/operations/_index.md#generating).

**Tall no desitjat (gouge).** Material eliminat de la peça allà on el programa talla dins del model. El postprocessador rebutja un programa amb un tall no desitjat, i Deviate mostra on és. Consulteu [Interpretar un rebuig](@/guide/reference/refusals.md#common-post-refusals).

**Portaeines.** El portaeines que subjecta l'eina de tall. El perfil del portaeines es dibuixa a l'editor d'eines o s'agafa de la biblioteca de portaeines, i un portaeines que toca la peça es marca com a avís a l'operació. La guia en dona els detalls a [Eines i biblioteques d'eines](@/guide/set-up/tools.md#holders-and-profiles).

**Cos del portaeines.** El cos del portaeines, la secció situada per sobre de la seva punta que dibuixa la pestanya Body de l'editor d'eines. Es comprova contra la peça igual que la resta del portaeines. Consulteu [Eines i biblioteques d'eines](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Eines motoritzades.** Una eina accionada a la torreta d'un torn o d'una màquina de tornejat i fresat. Quan una trajectòria indica angles C del capçal, és treball amb eines motoritzades: la paraula S acciona l'eina motoritzada, i la peça només gira en C. Consulteu [Estacades](@/guide/set-up/setups.md#machines).

**MCP.** El Model Context Protocol. `camcraft-cli mcp` ofereix CamCraft com a servidor MCP, de manera que un agent d'IA el pot controlar sense interfície gràfica mitjançant les mateixes ordres que es poden desfer i que fa servir la finestra. Consulteu [Postprocessament](@/guide/check-and-post/posting.md#headless-posting).

**Tornejat i fresat (mill-turn).** A CamCraft, un torn (un centre de tornejat multitasca) que també fresa amb eines motoritzades, normalment en un eix C, de manera que fresa i torneja en una sola estacada. Mill-turning al grup Setup mostra tant els grups d'operacions de fresatge com els de tornejat. La màquina integrada és `millturn.mch` (Multitasking 5-axis). De vegades s'utilitza el mateix terme per al tornejat en una fresadora, que és una estacada diferent: consulteu aquella entrada. Consulteu [Estacades](@/guide/set-up/setups.md#machines).

**Model.** Una malla 3D, un fitxer STEP o un disseny de SolidCraft importats (STL, OBJ, STEP, `.sc` o `.solidcraft`) que descriuen la peça. Importeu-lo amb **Model** al grup File. Consulteu [Primera execució](@/guide/getting-started/first-run.md#a-first-toolpath).

**Fitxer natiu.** El fitxer propi d'un programa CAD (`.f3d`, `.sldprt`), amb el seu historial d'operacions editable. CamCraft no l'obre: exporteu-lo a STEP o convertiu-lo amb Dutchman. Consulteu [Del model a la màquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operació.** Un pas de mecanitzat: una eina, una àrea per tallar i com fer-hi el tall, definits a les seves pestanyes Geometry, Heights, Passes (passades), Lead in / Lead out, Feeds (avanços) i (en alguns tipus) Machine. Consulteu [Operacions](@/guide/operations/_index.md).

**Peça.** L'objecte físic que es mecanitza. Els models la descriuen, el tall es fa al material en brut per obtenir-la, i Deviate hi compara el material en brut mecanitzat. Consulteu [Primera execució](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocessador.** Un script `.cps` que converteix les operacions en el programa NC d'un control numèric concret. Una estacada tria el seu postprocessador a la pàgina Post, o en carrega un de propi amb **Load post (.cps)**. Consulteu [Postprocessament](@/guide/check-and-post/posting.md#post-processors).

**Fidelitat reduïda.** Un model STEP importat amb una malla més grollera que la que promet l'importador. La pàgina del model ho assenyala, i el filtre del programa no permet el postprocessament, perquè dependria de veredictes que el filtre no pot garantir, fins que el model es torni a importar amb un pressupost de passos més alt. Consulteu [Primera execució](@/guide/getting-started/first-run.md#a-first-toolpath).

**Rebuig.** CamCraft declina una acció que no pot fer de manera segura. Un postprocessament, un canvi o una generació rebutjats no escriuen res i n'indiquen el motiu; no és una fallada del postprocessador ni de l'aplicació. Consulteu [Interpretar un rebuig](@/guide/reference/refusals.md).

**Material restant.** El material que encara queda sense tallar després de les operacions anteriors, a partir del qual treballen les operacions posteriors i el mecanitzat del material restant. **Frame rest** porta la vista al pitjor punt sense tallar. Consulteu [Operacions](@/guide/operations/_index.md#checking).

**Estacada.** Una manera de subjectar la peça en una màquina: el seu material en brut, decalatge d'origen, màquina, postprocessador, utillatges, eines i operacions. Consulteu [Estacades](@/guide/set-up/setups.md).

**Full d'estacada.** Una pàgina de text per a una estacada que enumera les seves eines en l'ordre de canvi, amb les longituds de tall i de moviment ràpid i el temps estimat. **Export setup sheets…** els escriu; el postprocessament no. Consulteu [Estacades](@/guide/set-up/setups.md#setup-sheets).

**Bloc a bloc.** Un mode del control numèric que executa una línia i després espera. És la manera segura de recórrer pas a pas un programa nou. Consulteu [Validació del programa](@/guide/fundamentals/proving-out.md).

**Obsoleta.** Una operació la trajectòria de l'eina de la qual ja no correspon a les seves dades d'entrada: el model, el material en brut, l'eina, el decalatge d'origen o els seus propis paràmetres han canviat després de generar-la. Una operació obsoleta impedeix el postprocessament fins que es torna a generar. Consulteu [Operacions](@/guide/operations/_index.md#generating).

**Profunditat de passada.** La profunditat de tall per passada al llarg de l'eix de l'eina, un paràmetre de la pestanya Passes. Consulteu [Operacions](@/guide/operations/_index.md#the-settings-tabs).

**Ample de tall (stepover).** La distància lateral entre passades adjacents, un paràmetre de la pestanya Passes. Auto aplica la llei de l'escaló entre passades (scallop) quan el tipus d'operació l'ofereix. Consulteu [Operacions](@/guide/operations/_index.md#the-settings-tabs).

**Voladís.** La longitud des de la punta de l'eina fins a la cara de la punta del portaeines: els canals més el mànec, tal com es mostra al perfil del portaeines de l'eina. Consulteu [Eines i biblioteques d'eines](@/guide/set-up/tools.md#holders-and-profiles).

**Material en brut.** El bloc en brut del qual es talla la peça: un prisma, un cilindre o una còpia d'un model, definit amb **Stock** al grup Setup (estacada). Verify i la simulació hi fan el tall. Consulteu [Estacades](@/guide/set-up/setups.md).

**Sobregruix.** Material que es deixa a la peça perquè l'elimini una operació posterior, definit com a **Stock to leave** a la pestanya Passes (passades). Consulteu [Operacions](@/guide/operations/_index.md#the-settings-tabs).

**Número d'eina.** El número `T` que crida un programa (també anomenat número de posició al magatzem). Ha de coincidir amb l'eina carregada en aquell lloc de la màquina i amb la fila de l'eina a la taula d'eines del control numèric. Consulteu [Eines i biblioteques d'eines](@/guide/set-up/tools.md).

**Corrector d'eina.** La longitud (`H`) i el radi (`D`) mesurats d'una eina, desats al control numèric amb el seu número d'eina. Consulteu [Del model a la màquina](@/guide/model-to-machine.md#at-the-machine).

**Capçal de l'eina.** El capçal que fa girar l'eina de tall, a diferència del capçal de la peça, que porta el plat. La S d'un postprocessador de fresatge l'acciona. Vegeu [Estacades](@/guide/set-up/setups.md#machines).

**Trajectòria de l'eina.** Els moviments de l'eina de tall que una operació genera i desa en memòria cau a la mateixa operació. **Paths** mostra alhora totes les trajectòries de l'eina desades en memòria cau. Vegeu [Operacions](@/guide/operations/_index.md#generating).

**Tornejat en una fresadora.** Una fresadora utilitzada com a torn: la peça gira al capçal de la fresadora, les eines de torn estan fixes a la taula i cada eina té el seu propi decalatge d'origen. Alguns tallers també en diuen "mill-turn", però no és el tipus Mill-turn de CamCraft (eines motoritzades en un torn). CamCraft té per a això un mode de peça al capçal en una estacada de fresadora, que només es pot configurar a través d'MCP. Encara no es comproven les col·lisions de la punta de la pinça ni de les eines veïnes de la taula: comproveu vosaltres mateixos aquestes separacions.

**Verify.** La comprovació de tot el programa abans d'escriure'l: el material en brut simulat no té cap tall no desitjat dins de la peça, cap moviment topa amb un utillatge i cap moviment supera un límit que declari la màquina muntada. Vegeu [Postprocessament](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** El sistema de coordenades de treball en què està escrit el programa. Cada estacada en té un de propi, i el postprocessador l'etiqueta de G54 a G59. Vegeu [Estacades](@/guide/set-up/setups.md#work-offset).

**Decalatge d'origen.** La col·locació del WCS sobre el material en brut, que es defineix amb **Origin** al grup Setup. Les altures mesurades des del decalatge d'origen llegeixen el decalatge de l'estacada. Vegeu [Estacades](@/guide/set-up/setups.md#work-offset).

**Capçal de la peça.** El capçal que porta el plat en un torn o en una màquina de tornejat i fresat. Un tram de tornejat s'obre en aquest capçal, i una velocitat a rpm constants (G97) superior al règim admès pel plat de l'estacada es rebutja, en lloc de limitar-se. Vegeu [Estacades](@/guide/set-up/setups.md#machines).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

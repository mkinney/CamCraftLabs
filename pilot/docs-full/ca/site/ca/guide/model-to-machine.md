+++
title = "Del model a la màquina"
description = "Com passa una peça d'un model 3D a una màquina en moviment: CAD, CAM, postprocessador, control numèric i màquina, i on encaixen el fitxer de màquina (.mch) i el postprocessador (.cps)."
weight = 0
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina respon les preguntes que els usuaris nous fan primer. Què és un postprocessador? En què es diferencia del fitxer de màquina? Quin postprocessador s'ajusta al meu control? Quin fitxer porto des del meu programa de CAD? On encaixa la impressió 3D? Cada secció enllaça amb la pàgina que en dona els detalls.

<a id="the-five-steps"></a>

## Els cinc passos

Una peça recorre cinc passos. Cada pas lliura una cosa al següent.

| Pas | Què fa | Exemples | Lliura |
|---|---|---|---|
| 1. **CAD** | Dibuixa la forma. No sap res d'eines ni de màquines. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Defineix el material en brut, la subjecció de la peça, les eines i les operacions. Genera la trajectòria de l'eina i després comprova que no hi hagi talls no desitjats dins de la peça ni col·lisions. | CamCraft | Dades CL (dins del projecte), desades com a `.cc` |
| 3. **Post** | Converteix la trajectòria de l'eina neutra al dialecte de codi G d'un control concret: paraules, format numèric, capçalera, canvi d'eina, refrigerant. | Els postprocessadors `.cps` que inclou CamCraft | Codi G (`.nc` i altres extensions) |
| 4. **Control** | Llegeix el codi G línia per línia i acciona els motors. Cada marca parla el seu propi dialecte i rebutja el que no coneix. | PathPilot, Mach3 i Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | El programa en execució, amb els decalatges d'origen i els correctors d'eina de l'operari |
| 5. **Machine** | Eixos, capçal o fil, canviador d'eines, taula giratòria. La seva mida i els seus límits decideixen què és possible. | Tormach, Sienci AltMill, Haas | Encenalls (o espurnes) |

CamCraft cobreix els passos 2 i 3. Un programa de CAD cobreix el pas 1. Els passos 4 i 5 pertanyen al taller: el control ve amb la màquina.

El postprocessador és un traductor i res més. Si la trajectòria de l'eina és errònia, el postprocessador escriu fidelment un codi erroni. Per això CamCraft comprova el programa abans de postprocessar-lo. Consulteu [Postprocessament](@/guide/check-and-post/posting.md) i [Particularitats del postprocessador i de la màquina](@/guide/fundamentals/post-and-machine.md).

## Programació conversacional: la drecera a peu de màquina

La **programació conversacional** se salta els passos de l'1 al 3. Al control, l'operari omple un formulari per a una feina senzilla (fer el refrontat d'un bloc, fer una caixera rectangular, fer el trepatge d'un cercle de forats per a cargols, tallar una rosca) i el control mateix escriu el codi G. No hi ha cap model CAD, ni CAM, ni postprocessador.

- **Va bé per a:** peces úniques ràpides i formes senzilles. És ràpid a peu de màquina i no cal cap ordinador.
- **Feu servir CAD i CAM en lloc seu per a:** formes 3D reals, moltes operacions, peces repetitives i tot allò que vulgueu simular, i on vulgueu comprovar que no hi hagi talls no desitjats dins de la peça, abans de tallar.

Són exemples de controls conversacionals el PathPilot conversacional (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS i la part conversacional d'un control de fil Sodick. Molts tallers fan servir totes dues coses: la programació conversacional per a les feines ràpides i el CAM per a la resta. CamCraft no substitueix un control conversacional.

## Tipus de màquines CNC

Els cinc passos són els mateixos per a qualsevol tipus de màquina. El que canvia és com la màquina arrenca el material i, per tant, quines operacions, quin fitxer de descripció de la màquina i quin postprocessador necessiteu. [Tipus de màquines](@/guide/check-and-post/machines.md) indica què permet cada tipus.

| Tipus | Arrenca material amb | Màquines d'exemple | A CamCraft |
|---|---|---|---|
| Fresadora (3 eixos) | una eina de tall giratòria, amb la peça fixa | Tormach 770MX i 1100MX, Haas VF-2, Makera Carvera, fresadores LinuxCNC | Sí |
| Fresadora amb un 4t o 5è eix | una eina de tall més una taula giratòria o un capçal basculant | Tormach amb un microARC 4 | Sí: 3+1, 4 eixos i 5 eixos (vegeu [Multieix](@/guide/multi-axis/_index.md)) |
| Router | un capçal ràpid sobre una taula plana gran | Sienci AltMill, Tormach 24R | Sí |
| Torn | una eina fixa, amb la peça girant | Tormach 8L, 15L, 15LX | Sí: tornejat (vegeu [Tornejat](@/guide/operations/operations-turning.md)) |
| Plasma | un arc elèctric que travessa la xapa | Tormach 1300PL | Sí (vegeu [Plasma](@/guide/operations/operations-plasma.md)) |
| Raig d'aigua | un raig d'aigua i abrasiu a alta pressió | Fitxers de màquina de raig d'aigua que escriviu vosaltres | L'operació Waterjet Profile i el postprocessador `waterjet-iso.cps`. No s'inclou cap fitxer de màquina de raig d'aigua. Vegeu [Raig d'aigua](@/guide/operations/operations-waterjet.md). |
| Electroerosió per fil | espurnes d'un fil prim, amb la peça dins l'aigua | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Sí: Wire Contour. Els postprocessadors de fil es llisten a [Postprocessament](@/guide/check-and-post/posting.md#post-processors). Vegeu [EDM](@/guide/operations/operations-edm.md). |
| Electroerosió per penetració | espurnes d'un elèctrode amb forma | Qualsevol màquina de penetració amb paraules d'estil ISO | Una plantilla genèrica `sinker-edm.mch` i el postprocessador `sinker-iso.cps`. Vosaltres hi ompliu els codis EDM de la màquina. |

## La impressió 3D és un camí diferent

Per **imprimir** una peça en lloc de tallar-la, la cadena és **CAD, després STL (o 3MF), després un laminador i després la impressora**. El laminador talla el model en capes i escriu el codi G de la impressora. Això queda **fora de l'abast de CamCraft**. CamCraft genera trajectòries d'eina per tallar, no capes per imprimir.

- **Laminadors de codi obert:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Laminadors comercials:** Simplify3D. Per a impressores de resina: Lychee Slicer i Chitubox.

La majoria de fabricants d'impressores us recomanen un d'aquests. Feu servir el que tingui un perfil per a la vostra impressora.

<a id="design-files-native-and-neutral"></a>

## Fitxers de disseny: natius i neutres

Cada programa de CAD desa el seu propi fitxer **natiu**. Conté l'historial complet d'operacions de modelatge (croquis, sòlids extrudits i arrodoniments que encara podeu editar). Un fitxer **neutre**, com ara STEP, només conté la forma final, de manera que qualsevol programa el pot llegir.

| Fitxer | Origen | Tipus | S'obre a CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natiu | Sí, directament |
| `.step`, `.stp` | Qualsevol programa de CAD (exportació) | Neutre, només la forma | Sí, directament |
| `.f3d` | Fusion | Natiu | No. CamCraft el rebutja amb un missatge que l'anomena. Exporteu a STEP o convertiu-lo amb Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Natiu | No. Exporteu a STEP o convertiu-lo amb Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natiu | No. Exporteu a STEP o convertiu-lo amb Dutchman. |
| `.stl`, `.obj` | Impressió 3D, escanejos | Només triangles | Sí, però no hi ha corbes ni cares reals. Vegeu [Primera execució](@/guide/getting-started/first-run.md). |
| `.dxf` | Dibuixos 2D | Perfils 2D | Sí, com a perfil sobre el material en brut. Vegeu [Col·locar un perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotips, rètols | Gràfics vectorials 2D | Sí, com a perfil sobre el material en brut, mitjançant les ordres `import_svg` de l'MCP i dels scripts. La finestra d'escriptori encara no té cap element de menú per a SVG. |

Hi ha dues vies des del programa de CAD d'una altra persona:

- **Exporteu a STEP.** Només conserva la forma, i funciona a tot arreu.
- **Convertiu amb Dutchman.** Conserva un historial editable a SolidCraft.

**Dutchman** és un convertidor independent de fitxers CAD natius a dissenys de SolidCraft. Llegeix fitxers natius de diversos programes de CAD i escriu un disseny de SolidCraft (`.sc`). Conserva les operacions de modelatge editables quan tenen correspondència, i conserva la forma final quan no en tenen. Després, SolidCraft edita el disseny i CamCraft mecanitza la peça. Dutchman està en una fase inicial de desenvolupament: comproveu en el resultat què s'ha transferit. No forma part de CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Qui cobreix cada pas

| Conjunt de programari | CAD | CAM | Postprocessador | Control | Màquina | Nota |
|---|---|---|---|---|---|---|
| SolidCraft i CamCraft | Sí | Sí | Sí | | | Dues aplicacions. CamCraft obre `.sc` i STEP directament i inclou els seus propis postprocessadors. |
| Fusion | Sí | Sí | Sí | | | Una sola aplicació per al disseny, el CAM i els postprocessadors. |
| SolidWorks i un complement de CAM | Sí | Sí | Sí | | | El CAD és de SolidWorks. El CAM i els postprocessadors són del complement. |
| Tormach i PathPilot | | | | Sí | Sí | El fabricant de la màquina subministra el control. PathPilot es basa en LinuxCNC. |
| Mach3 o Mach4 | | | | Sí | | Un programa de control per a PC per a moltes màquines d'aficionat i màquines reconvertides. Necessita una placa de control de moviment. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Fitxer de màquina i postprocessador: a què respon cadascun

Tots dos fitxers descriuen la banda de la màquina, però per a lectors diferents. El **fitxer de màquina** és per a CamCraft. El **postprocessador** és per al control.

**Fitxer de màquina (`.mch`): «Què pot fer físicament aquesta màquina?»**

- Curses i límits dels eixos (X, Y, Z, eixos rotatius A i B, U i V del fil).
- Cinemàtica: on es troba un eix rotatiu i en quin sentit gira.
- Gamma de velocitats de gir i potència del capçal, i límits d'avanç.
- Capacitat del canviador d'eines.
- Per a l'electroerosió per fil: els seus codis EDM i les dades del fil.
- Quin postprocessador ofereix CamCraft per a la màquina, quan el fitxer n'indica un.

CamCraft el fa servir per planificar i per comprovar. Rebutja una trajectòria que la màquina no pot assolir. **Show work envelope** dibuixa la cursa de la màquina com un contorn a la vista. Un exemple és `assets/machines/tormach-770mx-microarc4.mch`. Vegeu [Tipus de màquines](@/guide/check-and-post/machines.md).

**Postprocessador (`.cps`): «Com vol aquest control que estigui escrit?»**

- Paraules G, M i T, i quines accepta el control.
- Format dels nombres (punt decimal, xifres, polzades o mm).
- Capçalera del programa, canvi d'eina, refrigerant i final de programa.
- Arcs (I/J o R), cicles fixos i decalatges d'origen.
- Detalls del dialecte, com ara Heidenhain Klartext enfront de DIN/ISO.

Un exemple és `assets/posts/tormach.cps`. Vegeu [Postprocessament](@/guide/check-and-post/posting.md#post-processors).

Un mateix postprocessador pot servir per a moltes màquines. Diversos fitxers de màquina comparteixen el postprocessador Tormach PathPilot, per exemple. Una màquina necessita el postprocessador que parla el seu control. Un fitxer de màquina per si sol no vol dir que existeixi un postprocessador que hi correspongui.

## Eines: la tercera cosa que necessita el postprocessador

A més de la peça i la màquina, el CAM necessita les vostres **eines de tall**: diàmetre, llavis, radi de cantonada, longitud i portaeines. El control té la seva pròpia **taula d'eines**: números de posició, i les longituds i els diàmetres que ha mesurat. El **número** d'eina relaciona totes dues coses. El postprocessador escriu `T5 M6`, i el control cerca l'eina 5.

| A CamCraft | Importació i exportació |
|---|---|
| Un **catàleg** integrat d'eines habituals per triar | `.camtools`: la biblioteca pròpia de CamCraft, amb portaeines |
| La vostra **biblioteca**: deseu eines i reutilitzeu-les en diferents projectes | `.csv`: la taula d'eines de Tormach PathPilot |
| **Portaeines**: trieu-ne de la biblioteca de portaeines o dibuixeu el perfil d'un portaeines | `.TCM`: la biblioteca d'eines de Hurco WinMax |
| **Números d'eina** que definiu perquè coincideixin amb les posicions d'eina de la vostra màquina | |

En importar la taula d'un control numèric també s'importen els seus números d'eina, de manera que els programes postprocessats criden les eines correctes. Vegeu [Eines i biblioteques d'eines](@/guide/set-up/tools.md) per conèixer els passos, els modes d'importació i els límits.

## Què entra i què surt de CamCraft

| | Importa | Exporta |
|---|---|---|
| **Model de la peça** | STEP, `.sc`, STL, OBJ | Es queda dins del projecte |
| **Perfils** | DXF, SVG | Es queda dins del projecte |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, models de cos d'eina | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | Fitxers de màquina `.mch` | S'editen i es desen dins del projecte |
| **Fixtures** | Models de mordasses i d'utillatges. Vegeu [Subjecció de la peça](@/guide/set-up/workholding.md). | |
| **Program** | | Codi G mitjançant el postprocessador triat, i fulls de fase |
| **Projecte** | `.cc` (fitxers antics: `.camproj`) | `.cc` (tot l'anterior en un sol fitxer; un fitxer `.camproj` encara s'obre) |

## Parelles de màquina i postprocessador

Aquests fitxers de màquina i postprocessadors s'inclouen amb CamCraft. Un fitxer de màquina és un punt de partida: comproveu-ne la cursa, les eines i la distància de seguretat amb la vostra màquina. [Postprocessament](@/guide/check-and-post/posting.md#post-processors) en té la llista completa.

| Màquina | Control | Fitxer de màquina | Postprocessador | Estat |
|---|---|---|---|---|
| Tormach 770MX amb microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Inclòs |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Inclòs |
| Sienci AltMill 2x4, 4x4 i 4x8 | grblHAL | `sienci-altmill-4x4.mch` i les altres dues mides | `grblhal.cps` | Inclòs |
| Fresadores Haas | Haas | `haas-vf2.mch` i d'altres | `haas.cps` | Inclòs |
| Fresadora amb un control Heidenhain | Heidenhain TNC (DIN/ISO) | Cap d'específic | `heidenhain.cps` | Inclòs |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Inclòs |
| Fresadora LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Inclòs |
| Fresadora Mach3 | Mach3 | Plantilles de l'època de Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Inclòs. Seleccioneu el postprocessador manualment i comproveu el control instal·lat. |
| Fresadora Mach4 | Mach4 | Cap d'específic | `mach4.cps` | Inclòs |
| Electroerosió per fil Sodick ALC400G | **No confirmat.** El postprocessador està escrit per a Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Inclòs. Seleccioneu el postprocessador manualment. No s'ha confirmat que el control de l'ALC400G correspongui al postprocessador Mark 21. |
| Electroerosió per fil Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Inclòs. Només mil·límetres. Substituïu els valors tecnològics d'exemple (condicions, altures de les guies) pels valors del vostre control abans de tallar. |
| Electroerosió per fil Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Esborrany, no verificat en cap control. Introduïu les curses i substituïu les condicions d'exemple. Llegiu `docs/user-guide/brother-hs70a-first-test.md` abans del primer tall. |

## Quin postprocessador trio?

1. **Identifiqueu el vostre control numèric.** Mireu la pantalla d'inici o la placa de característiques del control per saber-ne la marca i el model: per exemple Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL o Sodick LN2W. La marca de la màquina no és suficient: un mateix model de router es pot subministrar amb controls diferents.
2. **Feu servir una coincidència exacta.** Si CamCraft té un postprocessador per a aquest control, feu-lo servir. Feu servir el fitxer de màquina corresponent quan n'hi hagi.
3. **Si no, trieu el dialecte més proper.** La majoria de fresadores d'estil Fanuc llegeixen el postprocessador Fanuc. LinuxCNC i PathPilot són parents propers. Siemens i Heidenhain tenen els seus propis postprocessadors.
4. **Primer, un tall en buit.** La primera vegada que proveu un postprocessador, feu un tall en buit (capçal aturat, Z elevada). Anoteu cada línia que el control numèric rebutgi o sobre la qual avisi.
5. **Encara no hi ha cap bon ajust?** Pregunteu al [Discord de CamCraft](https://discord.gg/bBWjkAgX5) o obriu una incidència. Indiqueu el model del control numèric i els seus missatges. Descriviu què vol el control. No envieu programes fets amb un altre programari CAM.

<a id="at-the-machine"></a>

## A la màquina

El programa ja està escrit. Al control numèric passen tres coses abans de fer cap tall al metall.

1. **Carregueu el programa.** Feu servir una memòria USB, un recurs compartit de xarxa o DNC. Algunes màquines admeten una targeta SD. PathPilot, Mach4 i LinuxCNC obren el fitxer directament. Els controls industrials poden necessitar un número de programa o un nom de fitxer determinat.
2. **Establiu el decalatge d'origen i les longituds d'eina.**
   - El **decalatge d'origen** (`G54` i els altres) indica on és el zero peça. Trobeu-lo amb un cercador d'arestes o un palpador.
   - Les **longituds d'eina** es prenen per contacte, o es mesuren amb un mesurador d'eines, i es desen a la taula d'eines del control numèric sota cada número d'eina.
   - El full de fase de CamCraft indica quin zero i quines eines espera el programa. Vegeu [Fulls de fase](@/guide/set-up/setups.md#setup-sheets).
3. **Verifiqueu-lo.** Feu un **tall en buit** per sobre de la peça (una prova en buit). Després executeu-lo **bloc a bloc** amb el comandament de la **correcció d'avanç** posat a un percentatge baix durant els primers moviments, i tingueu una mà a prop de l'aturada d'avanç. Comproveu la primera penetració i cada canvi d'eina abans de deixar que el programa s'executi. Vegeu [Verificació a la màquina](@/guide/fundamentals/proving-out.md).

## Com podeu ajudar CamCraft a donar suport a la vostra màquina

La majoria de màquines i postprocessadors nous provenen de propietaris que ens expliquen què fa el seu control numèric. Les comprovacions en màquines reals són la millor evidència que podem obtenir.

**Compartiu amb nosaltres:**

- **La vostra màquina i el vostre control numèric:** marca, model, model del control i versió del programari, de la pantalla d'inici o de la placa de característiques.
- **Els manuals del fabricant:** manuals de programació o d'operació i llistes de codis G, M i T del fabricant de la màquina o del control numèric, en PDF o amb un enllaç.
- **Què accepta el vostre control numèric**, amb les vostres paraules. Per exemple: "fa saltar una alarma amb G21", "vol Z0 abans del roscatge", "els arcs necessiten R, no I/J".
- **Els missatges d'alarma exactes**, i la línia que ha causat cadascun.
- **Els resultats dels talls en buit i de les proves en buit** dels programes de CamCraft que us enviem.
- **Les xifres de la vostra màquina:** curses, gamma de velocitats del capçal, capacitat del canviador d'eines, disposició dels eixos rotatius, alçades de les guies.

**No compartiu, si us plau:**

- Programes fets amb un altre programari CAM.
- Fitxers de postprocessador d'altres productes CAM.
- Captures de pantalla o documents d'un altre programari CAM.
- Res que estigui sota un acord de confidencialitat (NDA), ni fitxers que no tingueu permís per transmetre a tercers.

CamCraft es desenvolupa amb el mètode de sala neta (clean-room). Pot aprendre dels documents del fabricant de la màquina i de la manera com es comporta la vostra màquina. No aprèn mai del codi ni de la sortida d'un altre producte CAM.

Envieu-ho al [Discord de CamCraft](https://discord.gg/bBWjkAgX5), o obriu una incidència a [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Paraules que sentireu

Aquests termes també són al [glossari](@/guide/reference/glossary.md).

| Terme | Significat |
|---|---|
| **STEP** (`.step`, `.stp`) | El format neutre de model 3D que llegeixen la majoria de programes CAD i CAM. |
| **Fitxer natiu** (`.f3d`, `.sldprt`) | El fitxer propi d'un programa CAD, amb el seu historial d'operacions editable. |
| **Dutchman** | Un convertidor de fitxers CAD natius a dissenys de SolidCraft. |
| **`.sc`** | Un fitxer de disseny de SolidCraft. CamCraft l'obre directament. |
| **Dades CL** | Posició de la fresa (cutter location): la llista neutra de posicions de l'eina que el CAM genera abans de qualsevol postprocessador. |
| **Codi G** | El programa de text que executa el control numèric, amb un moviment o una ordre per línia. |
| **Dialecte** | La variant de codi G d'un control numèric concret. Dos controls poden no coincidir en el significat d'una mateixa paraula. |
| **Work offset** (`G54` i altres) | On és el zero peça a la taula, establert per l'operari a la màquina. |
| **Corrector d'eina** (`H`, `D`) | La longitud i el radi mesurats d'una eina, desats al control numèric sota el seu número d'eina. |
| **Número de posició o d'eina** | El número `T` que crida el programa. Ha de coincidir amb l'eina carregada en aquesta posició de la màquina. |
| **Bloc a bloc** | El control numèric executa una línia i després s'espera. És la manera segura de recórrer pas a pas un programa nou. |
| **Prova en buit o tall en buit** | Executar el programa sense tallar, per trobar alarmes i moviments erronis de manera segura. |

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).

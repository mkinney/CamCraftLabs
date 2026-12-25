<!-- provenance: result of the web check of the doubtful Spanish words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Spanish

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/es.md](questions/es.md)
(25 cards).

| Terms looked up | 96 |
|---|---|
| have a word from two publishers (`high`) | 12 |
| from one publisher (`medium`) | 25 |
| only a translated page, a near sense or a weak page (`low`) | 52 |
| nothing found | 7 |
| pages and documents cited | 108 |

## What changed in the older rows

These rows are now `low`, with the reason in their note. The word and its source stay in the file.

| Rank | Term | Word | Source | Was | Word to use |
|---|---|---|---|---|---|
| 234 | cycle | ciclo de taladrado | ES-KRAR-2002 p. 597 | medium | ciclo fijo |

Both readers think that these words are wrong too, but the rows stay as they are:

- offset, *compensación de longitud*: no other word with two publishers
- clearance, *juego*: no other word with two publishers
- index, *cabezal divisor*: more than one source of its own: ES-GERLING-1984, ES-KRAR-2002
- compensation, *compensación del radio*: more than one source of its own: ES-KRAR-2002, HAAS-ES-MILL-2023
- spindle speed, *revoluciones por minuto*: more than one source of its own: ES-GERLING-1984, ES-KRAR-2002, ES-RUBIO-2011
- deburr, *rebaba*: more than one source of its own: ES-GERLING-1984, ES-KRAR-2002

Every new word is in `es-web.tsv`.

## The hints of the second model

64 hints: 20 right, 26 partly right, 5 wrong, 13 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Wrong*: the pages use our word. *Open*: no usable page.
The verdict is that of the second reader; where the first one saw it in another way, the last column says so.

### Wrong: the hint, not our word

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| setup | CONFIGURACIÓN | amarre (medium), configuración (low), puesta a punto (low), sujeción (low) | The hint is wrong for CAM: the Onshape help uses 'configuración' for the setup that fixes the WCS. For the clamping on the machine the pages have 'amarre' and 'sujeción'; 'puesta a punto' is the set-up work. |
| vise | tornillo de banco | mordaza (medium), tornillo de banco (low) | HEIDENHAIN uses it for the vise fixed in the machine working space ('real vise' in English) and Röhm heads its machine vises 'TORNILLOS DE BANCO' ('VISES'). Both are translations; a Spanish vise maker's author says 'mordaza'. |
| plunge | profundizar | profundización (low), profundización vertical (low) | HEIDENHAIN uses it for this move: 'Avance al profundizar' is 'Feed rate for plunging', and 'se debe profundizar' vertically is 'you must always plunge vertically'. It is one maker's translated use; in its manuals 'penetración' also names grooving cycles in turning. |
| center mark | Marca central | marca central (low), marca de centro (low) | Onshape's Spanish help uses 'Marca central' as the name of exactly this mark at circle and arc centres. 'Marca de centro' is used by Bricsys; both are translations and both serve. |
| side action | acción lateral | corredera (medium), acción lateral (low), tiro lateral (low) | Protolabs uses 'acción lateral' for exactly this mold part, in its text and as a glossary entry; it is translated text, and 'corredera' is the word on the Spanish-written page. |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| feed | velocidad de alimentación | velocidad de avance (medium), avance (low) | The pages read have 'avance' and 'velocidad de avance', and 'alimentación' only as power supply. The full phrase was not met, so nothing read proves the 'never' in the hint. (First reader: right.) |
| work offset | corrector de trabajo | origen pieza (low), punto de referencia de la pieza (low) | The Zaragoza text uses 'corrector' only for tools and 'origen pieza' for the work zero. 'Corrector de trabajo' was not met, so nothing read shows that it is wrong. |
| allowance | exceso para mecanizar | demasía (medium), sobrante (medium), sobreespesor (low), sobremedida (low) | The pages have 'sobremedida', 'sobrante' and 'demasía' for stock left on purpose, and 'exceso' for unwanted material. The full phrase was not met, so nothing read shows that it is wrong. 'Creces' was not met either, and 'sobreespesor' only as a defect. |
| stepover | anchura de fresado | paso lateral (medium), distancia de pasada (low), incremento lateral (low) | The pages have 'pasos laterales' and 'incremento lateral' for the stepover. 'Anchura de fresado' was not met, so nothing read shows what it means or that it is wrong. |
| undercut | contra despulla | contrasalida (medium), destalonamiento (low), entalladura (low) | The pages have 'contrasalida' (mold), 'destalonamiento' (reach) and 'entalladura' (relief groove). 'Contra despulla' was not met, and no page read says that it is regional or wrong. 'Socavado' was not met either. |
| gauge length | longitud de la herramienta | longitud de la herramienta (low), longitud total de la herramienta (low) | HEIDENHAIN uses it for exactly this measure, but adds 'con respecto al punto de referencia del portaherramientas'. The bare phrase does not state the reference. The proposed 'longitud de calibre' and 'longitud de reglaje' were not met. (First reader: wrong.) |
| mesh | retícula | malla (low), retícula (low) | HEIDENHAIN calls its STL mesh function 'Retícula 3D' ('3D mesh' in English), so the word is used in this field. The same page and Formlabs call the mesh itself 'malla', which is the better main word. |
| dogbone | Hueso de perro | dogbone (low), hueso de perro (low) | One private page gives it as the translation of 'dogbone' for exactly this relief, so nothing read shows it is wrong. The page itself goes on using 'dogbone', and the evidence is weak. (First reader: wrong.) |
| peck | peck | taladrado por picoteo (low), taladrado profundo (low) | No Spanish page opened uses bare 'peck'; Onshape says 'taladrado por picoteo', and Zaragoza calls G83 'taladrado profundo'. That supports a Spanish word but does not prove that shops never say 'peck'. |
| spot drill | broca de centrar | broca NC (low), broca de puntear (low) | Magafor heads its NC spotting drills 'Brocas de puntear', which supports the better word. No page opened uses 'broca de centrar', so the claim that it means only a DIN 333 drill is not shown. |
| spot drill | broca de centros | broca NC (low), broca de puntear (low) | The phrase was not met on any page opened, so its sense is not shown. 'Broca de puntear' is supported by Magafor. |
| overlap | recubrimiento | recubrimiento (low), solapamiento (low), solape (low) | HEIDENHAIN uses it for an overlap (dressing roll, Q1028), so the reason that it only means coating does not hold. For toolpaths the same manual says 'solapamiento' or 'solape', which are the better words. |
| cosmetic thread | representación convencional de las roscas | rosca cosmética (low) | The phrase was not met on the pages opened, so it is not shown to be wrong. Onshape uses 'rosca cosmética' for the CAD item, which is the better word. |
| chamfer mill | fresa de avellanar | fresa de biselar (low) | HEIDENHAIN says 'Fresa de biselar' for the chamfer mill, which supports another word. 'Fresa de avellanar' itself was on no page opened; 'achaflanar' was not met either. |
| flute length | largo de la acanaladura | longitud de corte (high), longitud de la cuchilla (low) | The phrase was not met for cutters. Interempresas and HEIDENHAIN say 'longitud de corte', and HEIDENHAIN also 'longitud de la cuchilla'; 'longitud de hélice' was not met. |
| cut-off | cortar | trocear (low), tronzado (low) | Mexico Industry and Dassault both name the operation 'tronzado', which is clearly better. 'Cortar' was not met for parting, but nothing read shows that it is wrong. |
| mill-turn | centro de torneado | máquina multifunción (medium), centro de mecanizado multitarea (low), centro de torneado (low) | The EU text classes 'centros de torneado' as lathes and does not mention milling, so it is too wide or beside the point. But the Interempresas article calls the multifunction VTC-6000 a 'centro de torneado', so it is not plainly wrong; 'máquina multifunción' says it better. (First reader: right.) |
| core pin | pin de núcleo | macho (low), núcleo (low) | No page opened has 'pin de núcleo', but none shows it is wrong; Moldblade says 'macho' and the Protolabs glossary 'Pivote del núcleo'. |
| lifter | levantador | expulsor inclinado (medium), elevador (low) | 'Never used' does not hold: ZWSOFT uses it in this sense, though on a weak page; 'expulsor inclinado' has the better support. (First reader: wrong.) |
| void | vacío | hueco (low), vacuola (low) | GTPOL uses 'vacío' for this defect, but in a poor text that also uses it for vacuum; Protolabs says 'hueco'. Nothing read shows it is wrong. (First reader: wrong.) |
| snap fit | unión a presión | cierre a presión (low), clip (low), unión mediante presilla (low) | No page opened has 'unión a presión' in either sense; Formlabs says 'cierre a presión' and 'unión mediante presilla'. The clash with press fit was not shown. |
| vent land | labio del respiradero | longitud de la salida de gases (low), longitud del canal de ventilación (low), respiradero (low) | The two trade articles have no 'labio' and say 'longitud de la salida de gases' or 'del canal de ventilación' for land length; nothing read shows 'labio' is wrong. |
| thread engagement | longitud de rosca engranada | longitud de acoplamiento de la rosca (low), longitud roscada de enganche (low) | The pages opened say 'longitud de acoplamiento de la rosca' and 'longitud roscada de enganche'; none has 'engranada' or shows it is wrong. |
| finding | hallazgo | aviso (low), hallazgo (low) | The page opened does use 'hallazgo' for formal audits, as the hint says, but it still means the result of a check; HEIDENHAIN's 'aviso' is a warning, which is narrower. |
| bend relief | alivio de plegado | alivio de curvatura (low), desahogo (low), liberación de pliegue (low) | 'Alivio' is in use for this (Xometry: 'alivio de curvatura'), so that reason fails; TRG says 'desahogos' and Onshape 'liberación de pliegue'. The exact phrase 'alivio de plegado' was not met. |
| overburn | sobrerrecorrido de cierre | - | LinuxCNC says 'sobrecorte' for a neighbouring function; no page opened has 'sobrerrecorrido de cierre' or shows it is wrong. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| post | postprocesado | postprocesador (high), posprocesador (low) | The hint is right: the UEX article uses 'postprocesado' for the step and 'postprocesador' for the program. HEIDENHAIN has 'postprocesador' and 'posprocesador'. (First reader: partly.) |
| offset | compensación de longitud | corrector (medium), compensación de la longitud de la herramienta (low), corrección (low), desfase (low) | The hint is right: the Zaragoza text uses length compensation only for G43/G44, one kind of offset. The stored record is 'corrector' there. |
| clearance | juego | altura de seguridad (low), distancia de seguridad (low), área de holgura (low) | The hint is right: HEIDENHAIN uses 'juego' for play (backlash), and 'altura de seguridad' and 'distancia de seguridad' for the safe height and gap. |
| index | cabezal divisor | indexado (medium), divisor (low), fresado indexado (low) | The exact phrase was not met, but the pages use 'plato divisor' and 'equipos divisores' for the device and 'indexado' for the action. |
| mate | Coincidente | relación (low), restricción de ensamblaje (low) | The hint is right: ZWSOFT lists 'Coincidente' as one type of 'restricción de ensamblaje', and Onshape calls the mate 'relación'. |
| burn | descarga eléctrica | erosionar (low), erosión (low), operación (low) | The hint is right on the main point: the sinker EDM articles use 'descarga' for the spark event, not for the whole operation. The 'electric shock' sense was not met. |
| true | descentramiento | centrar (medium), concentricidad (low), marcha concéntrica (low) | The hint is right as far as the pages go: Suyme lists the related 'descentrado' as a deviation, next to 'salto', and uses 'centrar' for making a part run true. The exact word 'descentramiento' was not met. (First reader: partly.) |
| fillet | filete | redondeo (low) | The hint is right: the HEIDENHAIN manuals use 'filete' for threads ('roscas de uno o varios filetes', 'filete de rosca'), and Onshape, HEIDENHAIN and Zaragoza all have 'redondeo' for the rounding. 'Empalme' was not met in this sense. (First reader: partly.) |
| flush | dieléctrico | lavado (medium), limpieza (medium) | The hint is right: every EDM page read uses 'dieléctrico' for the fluid itself, and 'lavado' or 'presión de limpieza' for the flushing. |
| bend | ángulo de plegado | plegado (low), pliegue (low) | The Interempresas article uses 'ángulo de plegado' for the angle in degrees, and Onshape keeps 'ángulo de pliegue' apart from 'pliegue'. It is the bend angle, not the bend. (First reader: partly.) |
| cycle | ciclo de taladrado | ciclo fijo (high), ciclo (low) | The Zaragoza course defines 'ciclo fijo' for roughing, deep drilling, threading and grooving alike. A drilling cycle is only one kind. |
| compensation | compensación del radio | compensación (medium), compensación de la herramienta (medium), compensación de la longitud de la herramienta (low) | The Zaragoza course uses it for the radius only (G41/G42) and has 'compensación de la longitud de la herramienta' for G43. The heading over both is 'compensación de la herramienta'. |
| spindle speed | revoluciones por minuto | velocidad del husillo (high), velocidad de giro del cabezal (medium), velocidad del cabezal (low) | HEIDENHAIN writes 'Velocidad del cabezal en revoluciones por minuto (rpm)' and Zaragoza programs the 'velocidad del cabezal' in 'revoluciones/minuto'. It is the unit, not the name. |
| center mark | línea de centro | marca central (low), marca de centro (low) | Bricsys names 'marcas de centro' and 'líneas de centro' as two things with separate commands, and Onshape keeps 'marca central' apart from 'línea central'. |
| multi-axis | cuatro ejes | mecanizado con múltiples ejes (low), mecanizado multieje (low) | The words name one number of axes. HEIDENHAIN uses 'mecanizado multieje' and 'mecanizado con múltiples ejes' for the general term. |
| verify | simulación | comparar modelos (low), verificación (low), verificar (low) | Onshape lists 'Verificar' and 'Simular' as separate functions, and the Interempresas article uses simulation as the means and 'verificación' as the check. The fault is the sense, not only noun against verb. |
| deburr | rebaba | desbarbado (high), rebabado (medium), desbarbar (low) | The CFAA page uses 'rebaba' only for the burr that is removed; the process is 'desbarbado' or 'rebabado'. |
| arc | trayectoria circular | arco (low), arco de círculo (low) | The TNC7 manual uses it for the circular path of the tool (English: 'circular path') and 'arco' or 'arco de círculo' for the arc. |
| feature control frame | GD&T | marco de control (medium), marco de control de características (low), marco de tolerancia (low) | The pages opened use GD&T for the whole system and 'marco de control (de características)' or 'marco de tolerancia' for the box. |
| slug | pieza recortada | retal (low) | Bystronic uses 'piezas recortadas' for the cut workpieces, while the punching article calls the slug from a hole 'retal'. |

### Open

joint (*junta deslizante*), taper (*cono Morse*), climb (*fresado ascendente*), core (*noyo*), entry (*longitud de entrada*), climb milling (*fresado ascendente*), clamp (*palanca de sujeción*), hub (*Moyo*), sheet metal (*chapistería*), conventional (*fresado descendente*), pitch circle (*diámetro primitivo*), hinge land (*longitud de la bisagra entre paneles*), verdict (*veredicto*).

## Texts of the guides to redo

Segments of the translated guides (`pilot/*/memory/es`) whose English text has the term and whose translation still has the old
word. A list only, nothing in the guides was changed. The word can stand there in another sense: read each one.

| Term | Old word | New word | Segments | Pages |
|---|---|---|---|---|
| offset | compensación de longitud | corrector | 7 | guide/check-and-post/posting, guide/fundamentals/post-and-machine, guide/operations/operations-2d, guide/operations/operations-plasma, guide/set-up/tools, milling-machine-simulator-2 |
| index | cabezal divisor | indexado | 21 | guide/check-and-post/posting, guide/getting-started/first-4axis-part, guide/getting-started/first-continuous-4axis-part, guide/multi-axis/_index, guide/multi-axis/continuous-4-axis, guide/multi-axis/indexed, and 1 more |
| flush | dieléctrico | lavado / limpieza | 1 | guide/check-and-post/machines |
| cycle | ciclo de taladrado | ciclo fijo | 8 | guide/automate/mcp, guide/check-and-post/machines, guide/check-and-post/posting, guide/getting-started/first-4axis-part, guide/multi-axis/indexed, guide/operations/operations-2d |

## Nothing found

chain, skin, feature, loft, pitch circle, hinge land, overburn.

These terms have no row: no usable page, or only a word that the page uses in another sense. A word can still exist.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- Rows that are `low` because the word is narrower than the term, or one spelling of it, and would be the only word that the
  check accepts: condition *régimen* (one article), core pin *macho*
  (perhaps too wide), tab *pestaña de sujeción* and tabs *pestañas de sujeción* (the bare word would be an error), vent land
  *longitud de la salida de gases*, *longitud del canal de ventilación* (the length of the land, not the land).
- No row rests on a site that refuses automated readers. The robots.txt files were compared after the reading: some pages of
  such sites had been opened by then. Their claims were removed, and the sites are named below.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second
  publisher beside a page written in the language. This holds for the free HEIDENHAIN and RÖHM manuals too, which were read
  beside their English editions.
- Claims of the first reader without a row, because the second one did not find the word there or could not open the page: 1.
- Left out: `cad.onshape.com`, *Solevación (ayuda de Onshape)*: the page shows signs of machine writing: 'operación de desván' for loft feature, typo 'esatablezca'.
- Left out: `cncprofesional.com`, *Guía completa del control Fanuc: funciones y modos clave*: the page shows signs of machine writing.
- Left out: `concepto-grafico.com.mx`, *Corte y fresado de ACM y acrílico con router CNC: parámetros*: the page shows signs of machine writing.
- Left out: `kdglatam.com`, *Partes de un molde de inyección de plástico y su función*: the page shows signs of machine writing: wrong article 'El cavidad', English leftovers, filler text.
- Left out: `patents.google.com`, *Molde para piezas inyectadas con contrasalidas internas*: put online by a third party, or a site for anybody's posts.
- Left out: `www.gtpol.com`, *Burbujas*: the page shows signs of machine writing.
- Left out: `www.mecvil.com`, *Electroerosion por hilo: tolerancias, materiales y aplicaciones*: the page shows signs of machine writing.
- Left out: `www.siemens.com`, *Kineo 2D Nesting*: the page shows signs of machine writing.
- Left out: `www.zwsoft.com`, *Diseño de Moldes 2026: Guía Completa y Herramientas Clave*: the page shows signs of machine writing.
- The Spanish guide of PlasmaC (LinuxCNC) is under the GPL. Its word for a neighbouring function (*sobrecorte*, for *overburn*) is named in the table of hints only and has no row.

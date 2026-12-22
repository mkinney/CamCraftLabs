<!-- provenance: English sense notes from our product texts and public project plans in CamCraftLabs#756; definitions are our own words. -->
# Plugin and cutting-process terms

English sense companion for translators working on [#756](https://github.com/mkinney/CamCraftLabs/issues/756).
Read the meaning before choosing a native word. **High** marks a sense easily confused
with an everyday word or another technical term; **normal** still needs technical review.
Guide marks can ask for more care than the TSV risk fields; the TSV records decide
exported risk. These are sense notes, not approved translations or manufacturing instructions.
Existing entries in [terms.tsv](terms.tsv), [terms-more.tsv](terms-more.tsv) and
[terms-products.tsv](terms-products.tsv) supply the ranked/id-based records and
translations. A repeated word here adds product context, not a new rank. This document
is read directly; the TSV exporter does not include it. Agent translations already
exist for 23 languages; this guide adds no native-language choices or source checks.

Products: **Mold** = Moldability; **Mach** = Machinability; **Param** = Make Parametric;
**NC** = nc2sc. **Planned** means the source is a product issue, not implemented support.
Each section names its extraction sources. Definitions and distinctions are our own
wording; source links establish product context, not independent handbook verification.

## Molding

Sources: [Mold rules](../mold/rules), [English finding texts](../../crates/mold/src/catalog/en.rs)
and their [A–E](../../crates/mold/src/catalog/en/a_to_e.rs),
[F–G](../../crates/mold/src/catalog/en/f_to_g.rs),
[H–L](../../crates/mold/src/catalog/en/h_to_l.rs),
[M](../../crates/mold/src/catalog/en/m.rs) and
[N–R](../../crates/mold/src/catalog/en/n_to_r.rs) sections.

| Term | English meaning | Product | Risk and distinction |
|---|---|---|---|
| draft | Taper that lets a molded surface release along the pull direction. | Mold | High: not a preliminary drawing. |
| undercut | Shape that obstructs withdrawal along the chosen pull direction. | Mold, NC | High: NC uses it for material beneath an overhang too. |
| parting line | Trace on the part where mold sections meet. | Mold | High: distinguish the parting surface in the mold. |
| gate | Restricted passage where melt enters the part cavity. | Mold | High: not the runner feeding it. |
| edge gate | Gate entering at an edge of the part. | Mold | High: distinguish the fan gate. |
| fan gate | Gate that broadens toward the part to spread flow. | Mold | High: not a cooling fan. |
| tab gate | Gate entering a sacrificial tab attached to the part. | Mold | High: tab is extra material, not a UI tab. |
| tunnel gate | Gate passing beneath a parting surface to the cavity. | Mold | High: not a cooling tunnel; also called a submarine gate. |
| pin gate | Small gate entering through a localized pin-sized opening. | Mold | High: distinguish a core pin and an ejector pin. |
| runner | Passage carrying melt from the sprue toward gates. | Mold | High: not the gate or a software runner. |
| sprue | Main inlet passage from the injection nozzle into the mold. | Mold | High: distinguish downstream runners. |
| three-plate mold | Mold with an additional separating plate for the feed system. | Mold | High: not a three-part mold that splits the cavity into three pieces. |
| core | Mold element forming internal or recessed surfaces of the part. | Mold | High: not the cavity or a processor core. |
| cavity | Mold space that receives material to form the part. | Mold | High: can also name the female mold half; check context. |
| core pin | Slender core that forms a hole or recess. | Mold | High: does not eject the part. |
| side action / slider | Mold element that withdraws sideways to release an undercut. | Mold | High: not a UI slider; confirm mechanism before using synonyms. |
| lifter | Moving mold element that releases an undercut while helping lift the part. | Mold | High: not any side action. |
| ejector pin | Pin that pushes a cooled part out of the mold. | Mold | High: does not form a hole like a core pin. |
| sink mark | Surface depression caused by local shrinkage beneath the surface. | Mold | High: not a hole or general warp. |
| weld line | Meeting line of melt fronts during filling. | Mold | High: not a welded metal joint. |
| short shot | Molded part left incomplete because the cavity did not fill. | Mold | High: not a short injection time alone. |
| warp (TSV: warpage) | Distortion of the part from its intended shape. | Mold | High: not uniform shrinkage. |
| shrinkage | Reduction in size as material cools or cures. | Mold | High: distinguish along-flow and across-flow values. |
| wall thickness | Distance across a part wall between opposing surfaces. | Mold, Mach | High: not the height or width of a wall or the overall bounding-box size. |
| rib | Thin projecting wall used to stiffen or support a part. | Mold, Mach | High: not a remaining strip of machining stock. |
| boss | Raised local feature, often around a hole or fastener seat. | Mold, Mach | High: not a person. |
| gusset | Brace joining a wall or boss to another section. | Mold | High: distinguish a general rib. |
| snap fit | Joint held by elastic deflection and recovery of a retaining feature. | Mold | Normal: not a press fit. |
| living hinge | Thin flexible region molded as part of the joined pieces. | Mold | High: not a separate pinned hinge. |
| texture | Surface pattern formed on a molded part. | Mold | High: not a rendering image; texture can require additional draft. |
| draft per texture | Additional release taper associated with a specified surface texture. | Mold | High: not a universal numeric allowance; no separate TSV record, see draft and texture. |

## Casting

Sources: [CAST rule texts](../mold/rules) and the Mold English catalog above.

| Term | English meaning | Product | Risk and distinction |
|---|---|---|---|
| hot spot | Local region that stays molten longer than adjacent sections. | Mold | High: not simply a hot external surface. |
| junction | Region where walls or ribs meet. | Mold | Normal: L, T and X describe the meeting geometry. |
| riser | Reservoir of molten metal that feeds a casting as it solidifies. | Mold | High: not the gate that fills it. |
| chill | Heat-removing insert or contact used to promote local solidification. | Mold | High: not a cooling pause. |
| porosity | Voids within the casting material. | Mold | Normal: distinguish shrinkage porosity from gas porosity. |

## Machining checks

Sources: [Mach rule data](../machinability) and [Mach source](../../crates/machinability/src).

| Term | English meaning | Product | Risk and distinction |
|---|---|---|---|
| tap drill | Drill or hole size used before cutting an internal thread with a tap. | Mach | High: not the tap itself. |
| thread engagement | Length or proportion of mating thread contact, as qualified by context. | Mach | High: axial engagement length and thread percentage differ. |
| counterbore | Cylindrical enlargement at a hole entrance, usually with a flat seat. | Mach | High: not a conical countersink. |
| countersink | Conical enlargement at a hole entrance. | Mach | High: not a counterbore. |
| spot face | Local flat seating surface machined around a hole. | Mach | High: not necessarily a deep counterbore. |
| web | Thin material connecting or separating features. | Mach | High: not an internet page. |
| deep-narrow pocket (TSV: deep pocket) | Recess whose depth is large relative to tool access width. | Mach | Normal: not a universal ratio or threshold. |
| corner radius | Radius of the rounded transition at a corner. | Mach, Mold | Normal: distinguish inside from outside corners. |
| setup | One clamping and coordinate arrangement for machining operations. | Mach | High: not installing software. |
| fixture | Device that locates and holds the work during machining. | Mach, NC | High: not a test-data fixture. |

## Sheet metal

Sources: MACH-SHEET rules in [Mach rule data](../machinability).

| Term | English meaning | Product | Risk and distinction |
|---|---|---|---|
| bend | Formed change in direction of a sheet section. | Mach | Normal: not any curved CAD surface. |
| bend relief | Cutout allowing material near a bend end to deform without tearing. | Mach | High: not springback compensation. |
| flange | Projecting sheet section, commonly formed by bending. | Mach | High: distinguish a pipe flange in other products. |
| punch | Tool that presses through or forms sheet against a die. | Mach | High: not the hole it produces. |

## Parameters and CAD

Sources: [Make Parametric plan](https://github.com/mkinney/CamCraftLabs/issues/742),
[plugin texts](../../crates/make-parametric-plugin/src/text.rs) and
[scan](../../crates/make-parametric-plugin/src/scan.rs).

| Term | English meaning | Product | Risk and distinction |
|---|---|---|---|
| parameter | Named value that design expressions can refer to. | Param | High: distinguish a machine-control parameter in NC text. |
| expression | Formula used to calculate a feature value. | Param | High: not an arbitrary descriptive label. |
| feature | Modeling operation with editable inputs in the design history. | Param, NC planned | High: not any recognizable shape in an imported mesh. |
| sketch | Planar geometry used as input to modeling operations. | Param, NC planned | High: not an informal drawing. |
| dimension | Geometric size or angle, sometimes controlled by a constraint. | Param | High: not the number of spatial axes. |
| constraint | Relation restricting sketch geometry or its degrees of freedom. | Param | Normal: not a manufacturing limit. |
| body | Model entity representing a piece of geometry. | Param | High: not a feature or the document itself. |
| mesh | Geometry represented by connected surface facets. | Param, NC | High: does not imply editable modeling features or a watertight solid. |
| solid | Geometry representing a bounded volume. | Param, NC | High: not merely a visible surface mesh. |

## G-code and cutting processes

Sources: nc2sc [README](https://github.com/mkinney/nc2sc/blob/main/README.md),
[reporting guide](https://github.com/mkinney/nc2sc/blob/main/docs/REPORTING.md), and planned
[shared cutting model](https://github.com/mkinney/nc2sc/issues/24),
[laser](https://github.com/mkinney/nc2sc/issues/25),
[waterjet](https://github.com/mkinney/nc2sc/issues/26),
[plasma](https://github.com/mkinney/nc2sc/issues/27) and
[wire EDM](https://github.com/mkinney/nc2sc/issues/28).
These senses describe terminology, not which codes a controller accepts.

| Term | English meaning | Product | Risk and distinction |
|---|---|---|---|
| toolpath | Path followed by the programmed tool reference point. | NC | High: distinguish the resulting cut boundary. |
| rapid | Positioning move using the control's rapid motion mode. | NC | High: not just any fast feed move. |
| feed move | Motion commanded in a feed mode for cutting or controlled approach. | NC | High: not rapid motion or material infeed; does not guarantee material is removed. |
| canned cycle | Control operation that expands a compact command into a repeated motion sequence. | NC | High: not a general program loop. |
| stock | Starting material from which the part is cut. | NC | High: not inventory or the finished part. |
| work offset | Coordinate displacement locating the work origin relative to machine coordinates. | NC | High: not a tool-length offset. |
| cutter compensation | Control adjustment from the programmed contour for cutter radius. | NC | High: not a tool-length correction. |
| kerf | Width of material removed by a through-cutting process. | NC planned | High: not the full part clearance or wire diameter alone. |
| pierce | Establish a through-opening before continuing a sheet cut. | NC planned | High: not a drilled start hole for wire threading. |
| lead-in | Approach path joining the intended cutting contour. | NC planned | High: distinguish the contour itself. |
| lead-out | Departure path leaving the cutting contour. | NC planned | High: not the next positioning move alone. |
| torch height control | System adjusting torch height during plasma cutting. | NC planned | High: not work height or tool length offset; THC is the abbreviation. |
| abrasive | Hard particles carried by the waterjet to remove material. | NC planned | High: not the water stream itself. |
| wire offset | Displacement of the wire path from the intended finished contour. | NC planned | High: includes the process allowance, not just wire radius. |
| skim pass (TSV: skim) | Finishing wire-EDM cut after the initial rough cut. | NC planned | High: not a milling facing pass. |
| taper | Change in contour through thickness, such as differing upper and lower wire contours. | NC planned | High: not molding draft in this context. |
| start hole | Opening used to thread the EDM wire before cutting an internal contour. | NC planned | High: not the finished internal contour. |
| slug | Piece separated from the surrounding material by a cut. | NC planned | High: not chips or the remaining sheet skeleton. |

## Next reference passes

Sourced and native-checked product terms remain on #756: sense-check references for every glossary language,
starting with books and vendor manuals, then Wikidata, then explicitly marked agent
translations where no stronger source is available. Record the sense and evidence
before promoting any candidate to the ranked TSV files. A shared English spelling
does not justify reusing a translation across the distinct senses above.

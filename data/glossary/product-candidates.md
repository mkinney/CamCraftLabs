<!-- provenance: English translation candidates from Labs product texts and nc2sc's public plans; definitions and sense notes are our own (#756). -->
# Product glossary candidates

English sense sheet for translators of Moldability (M), Machinability (C),
Make Parametric (P), and nc2sc (N). This is step 1 of #756, usable alongside
[the existing glossary](README.md). Existing terms are included deliberately:
match by meaning before adding a second entry. This document assigns no ranks
and changes no translation-memory keys or native terms.

**High risk** means a near-synonym or everyday meaning can change the instruction;
it is a translation flag, not a machine-safety assessment. “No” still requires
a technical sense check. Definitions explain words, not design limits.

## Source map and status

Labs paths below refer to main at `6dccd0e2`.

- **M:** `data/mold/rules/` (MOLD-DRAFT, MOLD-UNDERCUT, MOLD-PARTING,
  MOLD-GATE and MOLD-GATE-{FAN,TAB,TUNNEL,PIN}, MOLD-RUNNER, MOLD-CORE-PIN,
  MOLD-EJECT, MOLD-THICK, MOLD-WELD, MOLD-SHRINK, MOLD-SHRINK-ANISO, MOLD-WALL,
  MOLD-RIB, MOLD-BOSS and the hinge/snap/texture rules), plus the actions in
  `crates/mold/src/`. These are product-use evidence, not new book verification.
- **Casting M:** `data/mold/rules/CAST-{JUNCTION,RISER,GATING,SHRINK}.json`.
- **C:** `data/machinability/rules/` (MACH-HOLE-*, MACH-CBORE,
  MACH-DEEP-NARROW, MACH-DEEP-RADIUS, MACH-SHEET-*, MACH-HOLD),
  `crates/machinability/src/` and `docs/machinability-plugin.md`.
- **P:** `release/solidcraft-make-parametric/repo/README.md`,
  `crates/make-parametric-plugin/locales/en.json` and the scan/apply code.
- **N now:** [README at 37bf8c94](https://github.com/mkinney/nc2sc/blob/37bf8c9489009592e7dc11ad012a1c83afa91c44/README.md).
- **N planned:** public issues [24](https://github.com/mkinney/nc2sc/issues/24),
  [25](https://github.com/mkinney/nc2sc/issues/25),
  [26](https://github.com/mkinney/nc2sc/issues/26),
  [27](https://github.com/mkinney/nc2sc/issues/27) and
  [28](https://github.com/mkinney/nc2sc/issues/28). Their cutting terms below
  describe planned support, not a claim that those processes work today.

Also checked nc2sc's `src/issue.rs` and [docs/REPORTING.md](https://github.com/mkinney/nc2sc/blob/37bf8c9489009592e7dc11ad012a1c83afa91c44/docs/REPORTING.md)
for warning/report vocabulary. This is a curated sense sheet, not an exhaustive
string-frequency extraction. Terms requested in #756 are retained even when
the current product uses a variant (for example sink / sink mark).

## Molding

| Term | English meaning | Product | High risk / distinction |
|---|---|---|---|
| draft | Slope of a molded face that helps the part leave the mold. | M | Yes: not an unfinished document. |
| undercut | Geometry that catches on the mold during the chosen withdrawal. | M | Yes: depends on withdrawal direction. |
| parting line | Trace on the part where mold sections meet. | M | Yes: not the whole parting surface. |
| gate | Restricted entrance from the feed system into the part cavity. | M | Yes: not the runner. |
| edge gate | Gate entering the part at its edge. | M | Yes: a location/type, not any sharp edge. |
| fan gate | Gate that spreads wider toward the part to distribute flow. | M | Yes: not a cooling fan. |
| tab gate | Gate feeding through a sacrificial tab attached to the part. | M | Yes: distinguish the tab from the gate. |
| tunnel gate | Gate approaching below the parting surface through an angled passage. | M | Yes: not any drilled passage. |
| pin gate | Small gate leaving a small entry mark on the part. | M | Yes: not a core pin. |
| runner | Channel carrying molding material toward one or more gates. | M | Yes: not the gate or sprue. |
| sprue | Main entry passage supplying the mold feed system. | M | Yes: distinguish runner branches. |
| three-plate mold | Mold with an additional separating plate for the feed system. | M | Yes: not three part cavities. |
| core | Mold element that shapes an internal or recessed part surface. | M | Yes: not the cavity or a CAD body. |
| cavity | Space that receives material to form the part; also the mold side shaping its outside. | M | Yes: choose the space or mold-side sense in context. |
| core pin | Slender mold element forming a hole or recess. | M | Yes: not an ejector pin. |
| side action / slider | Mold mechanism that withdraws sideways to release trapped geometry. | M | Yes: not a UI slider; retain mechanism sense. |
| lifter | Moving mold element that releases an undercut while lifting the part. | M | Yes: not a general lifting device. |
| ejector pin | Pin that pushes a formed part out of its mold. | M | Yes: does not form the hole as a core pin does. |
| sink mark | Surface depression caused by local contraction during cooling. | M | Yes: not internal porosity. |
| weld line | Meeting trace of separate flow fronts in a molded part. | M | Yes: not a welded metal joint. |
| short shot | Molded part left incomplete because material did not fill it. | M | Yes: not a short machining stroke. |
| warp | Shape distortion from uneven contraction or other strain. | M | Yes: not uniform shrinkage. |
| shrinkage | Reduction in size as material cools or cures. | M | Yes: distinguish a linear fraction from a volume fraction. |
| wall thickness | Distance across the material of a wall. | M, C | No. |
| rib | Thin reinforcing projection attached to a wall. | M, P | Yes: not a separate wall or support fixture. |
| boss | Raised local feature often used around a hole or fastener. | M | Yes: not a person or any protrusion. |
| gusset | Reinforcing web joining adjacent features. | M | Yes: distinguish rib and web in context. |
| snap fit | Joint retained by a feature that deflects during assembly. | M | Yes: not a press fit. |
| living hinge | Thin flexible region joining portions of a single molded part. | M | Yes: not a pinned hinge assembly. |
| texture | Deliberate surface pattern on the part or mold. | M | Yes: not a rendering image. |
| draft per texture depth | Additional withdrawal slope associated with surface-pattern depth. | M | Yes: preserve which depth the slope refers to; no universal ratio implied. |

## Casting

| Term | English meaning | Product | High risk / distinction |
|---|---|---|---|
| hot spot | Local region that remains hot longer than its surroundings. | M | Yes: not simply a high temperature reading. |
| junction | Region where walls or ribs join. | M | Yes: distinguish L, T and X arrangements. |
| riser / feeder | Reservoir supplying liquid metal as the casting contracts. | M | Yes: not the entrance gate; regional synonyms need review. |
| chill | Insert or contact used to extract heat locally from a casting. | M | Yes: not just lower ambient temperature. |
| porosity | Voids distributed within a casting. | M | Yes: distinguish gas and shrinkage causes when named. |

## Machining and sheet metal

| Term | English meaning | Product | High risk / distinction |
|---|---|---|---|
| tap drill | Drill or drilled hole sized for subsequently tapping a thread. | C | Yes: not the tap itself. |
| thread engagement | Length or proportion of mating thread contact, as specified in context. | C | Yes: axial length and percentage are different quantities. |
| counterbore | Cylindrical enlargement at a hole entrance with a flat seating shoulder. | C | Yes: not a countersink. |
| countersink | Conical enlargement at a hole entrance. | C | Yes: not a counterbore. |
| spot face | Small flat seat machined around a hole. | C | Yes: a seat, not necessarily a deep counterbore. |
| web | Thin material joining features or remaining between openings. | C, M | Yes: not a website. |
| deep-narrow pocket | Recess whose depth is large relative to its accessible width. | C | Yes: qualitative term; use the rule's own limit. |
| corner radius | Radius of a rounded corner. | C, P | Yes: distinguish internal part corner from cutter radius. |
| setup | Workholding and machine orientation used for an operation group. | C | Yes: not software installation. |
| fixture | Device locating and holding a workpiece. | C | Yes: not a test data fixture. |
| bend | Region where sheet changes direction through deformation. | C | Yes: not a model's rounded edge. |
| bend relief | Local opening preventing unwanted tearing or distortion at a bend end. | C | Yes: not bend radius. |
| flange | Projecting sheet portion formed along a bend. | C | Yes: distinguish a bolted pipe flange. |
| punch | Tool pressing into sheet to cut or form it. | C | Yes: tool sense; a punched hole is the result. |

## Parameters and CAD

| Term | English meaning | Product | High risk / distinction |
|---|---|---|---|
| parameter | Named value referenced by design inputs. | P | Yes: not every typed number is already a parameter. |
| expression | Formula evaluated to obtain an input value. | P | Yes: not just a parameter name. |
| feature | Design-history operation that creates or changes geometry. | P | Yes: not any visible shape detail. |
| sketch | Planar design geometry used to define features. | P | Yes: not a rough picture. |
| dimension | Specified geometric size or relation. | P | Yes: not the count of spatial axes. |
| constraint | Relation restricting sketch geometry or its motion. | P | Yes: not a manufacturing limit. |
| body | Distinct geometric object within a design. | P, M | Yes: not the whole document. |
| mesh | Geometry represented by connected surface elements. | P, N now | Yes: not necessarily an editable solid model. |
| solid | Geometric representation of a bounded volume. | P, N now | Yes: not merely the material's physical state. |

## G-code and cutting processes

| Term | English meaning | Product | High risk / distinction |
|---|---|---|---|
| origin | Point at which the coordinate values are zero in a chosen frame. | N now | Yes: distinguish work and machine origins. |
| over-cut | Material removed beyond the reference part surface. | N now | Yes: not merely a wider toolpath. |
| material left | Stock remaining outside the intended part surface after simulation. | N now | Yes: not the whole finished part volume. |
| deviation | Difference between the simulated part and the reference model. | N now | Yes: preserve sign, units and tolerance context. |
| toolpath | Ordered trajectory of a tool or cutting process. | N now | Yes: not the resulting part outline. |
| rapid | Positioning move at the control's rapid mode. | N now | Yes: does not mean safe to cross stock. |
| feed move | Motion at a programmed feed mode and rate. | N now | Yes: not necessarily cutting material. |
| canned cycle | Control-defined sequence invoked by a cycle command. | N now | Yes: not a general repeated program section. |
| stock | Starting work material from which the part is cut. | N now, C | Yes: not inventory or finished part. |
| work offset | Coordinate displacement locating the work frame relative to the machine frame. | N now | Yes: not a tool-length offset. |
| cutter compensation | Control adjustment of the tool trajectory for cutter size. | N now | Yes: not work offset or tool-length compensation. |
| kerf | Width of material removed by a cut. | N planned 24–28 | Yes: not tool radius or finished slot size. |
| pierce | Initial penetration through material before profile cutting. | N planned 25–27 | Yes: not an EDM start hole drilled separately. |
| lead-in / lead-out | Entry or departure path connecting to a cutting contour. | N planned 24–28 | Yes: not electrical leads. |
| torch height control | Regulation of torch distance from the work during cutting. | N planned 27 | Yes: not generic machine Z positioning. |
| abrasive | Hard particles carried by a jet to remove material. | N planned 26 | Yes: distinguish abrasive waterjet from pure-water cutting. |
| wire offset | Displacement between the programmed contour and wire path. | N planned 28 | Yes: includes the process allowance, not just wire radius. |
| skim pass | Finishing EDM cut after an earlier rough cut. | N planned 28 | Yes: not a milling face skim. |
| taper | Change of section or wall angle through the work height. | N planned 28 | Yes: distinguish taper angle from a tool's taper. |
| start hole | Opening allowing wire threading before an internal EDM cut. | N planned 28 | Yes: not a center-drilled locating mark. |
| slug | Detached portion released by a profile cut. | N planned 28 | Yes: not chips or remaining stock. |

## Remaining reference passes (#756 step 2)

For each language in the glossary README, check these senses before choosing
terms: native technical books and vendor manuals first, then matching Wikidata
entries, then explicitly identified agent translations. Record the actual
source and page and any uncertainty under the existing glossary conventions.
Do not infer a native term from this English sheet. Gate/runner/sprue,
core/cavity, countersink/counterbore, and parameter/expression particularly need
separate sense checks. No new book, manual, termbase or native-language review
has been performed for these candidates yet.

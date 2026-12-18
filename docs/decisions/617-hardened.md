## CamCraftLabs#617 - MACH-HARDEN: a part hardened after machining

**Decided.** A new setting `hardened` (off by default; CLI `--hardened`, MCP `hardened`, the web page's "Hardened after machining" box, the plugin's rate dialog and the design's machining intent as `hardened`) turns on MACH-HARDEN for a steel (ISO group P of `materials.json`: carbon, alloy and tool steels). For any other material the check does not run. It gives at most three findings, one for each cause, each with its own fix and the air-hardening steel fix:

- every concave straight edge between two planes, floor edges included (MACH-SHARP-CORNER leaves floor edges out because a square end mill cuts them; in the quench they matter): costly;
- the blind holes (`holes::is_blind`, every hole not proved through): a note;
- the faces whose section is less than a quarter of the section of a face they share an edge with: costly. The section at a surface sample is the material behind it along the normal, or less where an axis chord through the middle of that material is shorter; a face's section is the area-weighted median of its samples. The issue's example gives 3.0 mm against 30.0 mm (fails) and 10 mm against 30 mm (passes).

**Why.** The issue asks for these three causes and its example. The section measure is our own: a plain plate (all faces 5 mm) and the block of the issue with 10 mm walls pass, and a 3 mm wall beside the solid 30 mm block fails, as the issue wants.

**The source is not yet checked.** The issue names MIL-HDBK-727 p. 4-37 and Leed, Tool and Die Making Troubleshooter pp. 92-93. The job that wrote the rule had neither book, and `docs/machinability.md` ("Checking the sources") says a page must be read from the book itself. So the rule is an own rule (`"source": "Own rule: ..."`, no pages) that names the two books and their pages from the issue, as MACH-DRAFT does for its catalogue (CamCraftLabs#426). When a person reads the pages, the source becomes the two books with their pages and a row in the checklist, and `the_table_cites_books_for_twenty_five_rules` goes to 26.

**Dropped.** Book pages marked checked from the issue text alone: that would say a page was read when it was not. A setting that refuses a non-steel material: the page and the plugin offer it for steels in words; the CLI and MCP accept it and the check stays silent, as the other material rules do. One finding per sharp edge: a pocket would give dozens of the same finding; one finding names the count and all the faces.

**Cost to change.** The 4 x ratio is `harden::SECTION_RATIO`. The steel group is `harden::STEEL_GROUP`. A new intent field changes `docs/schemas/machinability-plugin/intent.schema.json` (closed object), the plugin's `intent::FIELDS` and the page's `intent.js` together.

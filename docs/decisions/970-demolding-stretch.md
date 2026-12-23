---
issue: 970
summary: "mold stretch gives the least stretch that lets a part out of a one-piece silicone mold, from convex hulls of its sections, beside the maker's elongation at break and with no margin; the example parts store it as a known answer"
---

## CamCraftLabs#970 - Demolding stretch of a silicone mold, and the second look at the example parts

**Decided.** `mold stretch` (rule `RESIN-STRETCH`) checks a mold of one piece that is not cut open.

1. The part is cut across its way out. A loop of silicone round the part at one height must let every section behind it pass. A closed curve round a section is never shorter than the section's convex hull, and the shortest loop at that height is the hull there. So the stretch is at least the ratio of the two hull lengths, less one. For round sections on one axis it is (D - d) / d exactly.
2. The number is called "at least" everywhere. A hook on one side, a sharp edge or friction asks for more.
3. The stretch stands beside the maker's elongation at break. At or over it the finding is `will_fail`; below it a note. No source gives a safe share of that value, so none is used.
4. A silicone with no elongation in `materials.json` gives no comparison: the finding says that the value is missing, and `--elongation` takes the user's own.
5. Faces that hold silicone in a hole, a pocket or a hollow are a costly finding of their own, "not measured". Without it, "no undercut round the outside" would read as "the part comes out".
6. `data/mold/examples/expected.json` has a new key `stretch` for the parts that fit it: the way out, and each undercut with its stretch, depth and faces.

**Why.** The grooved ring of CamCraftLabs#970 has the known answer 25 %, and CamCraftLabs#961 asks for the stretch and the elongation as two numbers. A bound that can be proved is better than an estimate that looks exact.

**Dropped.** The ratio of the outline lengths: silicone in a flute can unfold, so a fluted outline is longer than the shortest loop and the ratio would be too small. The per cent undercut of MOLD-UNDERCUT: it is a share of the part's width, not the growth of a loop. A stress from the 100 % modulus: it stays with CamCraftLabs#961.

**Limits.** The mesh lies up to 0.1 mm off a round surface, so an undercut under 0.4 mm may not be seen. An undercut that the hull hides (a groove inside a flute) has no number and is reported as not measured.

**Cost to change.** The plugin's silicone process can call `stretch::stretch` and show its report. A face coat and a backing with their own elongations need one comparison for each layer.

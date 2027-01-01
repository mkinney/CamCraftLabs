---
issue: 970
summary: "mold stretch gives the least stretch that lets a one-piece silicone mold come straight off a part (one that is peeled over one side first can need less), from convex hulls of its sections, each leg of the part on its own, beside the maker's elongation at break and with no margin; the example parts store it as a known answer"
---

## CamCraftLabs#970 - Demolding stretch of a silicone mold, and the second look at the example parts

**Decided.** `mold stretch` (rule `RESIN-STRETCH`) checks a mold of one piece that is not cut open and that comes straight off, with no side peeled first.

1. The part is cut across its way out. A loop of silicone round the part at one height must let every section behind it pass. A closed curve round a section is never shorter than the section's convex hull, and the shortest loop at that height is the hull there. So the stretch of a loop that stays level is at least the ratio of the two hull lengths, less one. A loop that rolls off over one side first leans, and this bound does not cover it: over a thin flange it can be shorter. For round sections on one axis it is (D - d) / d exactly.
2. The number is called "at least", and always for a mold that comes straight off. A hook on one side, a sharp edge or friction asks for more.
3. The stretch stands beside the maker's elongation at break. At or over it the finding is `will_fail`, for the mold that comes straight off; below it a note. No source gives a safe share of that value, so none is used.
4. A silicone with no elongation in `materials.json` gives no comparison: the finding says that the value is missing, and `--elongation` takes the user's own.
5. Faces that hold silicone in a hole, a pocket or a hollow are a costly finding of their own, "not measured". Without it, "no undercut round the outside" would read as "the part comes out". A face belongs to an outside undercut only when it lies on the outside: a level face outside the hull of the section, any other face with a free way out of that hull. An undercut in a bore stays costly beside a deeper one outside.
6. Separate pieces of a section do not get one hull round all of them. The pieces that hang together behind a cut are one leg of the part, and a loop round a leg must let that leg pass. A loop round one post that stands on a plate, and runs on to the opening, must let the whole plate pass. Legs that join nearer the opening are also measured together, and the greater stretch counts. A loop through a closed hole never comes off, so it gets no number: its faces are not measured.
7. `data/mold/examples/expected.json` has a new key `stretch` for the parts that fit it: the way out, and each undercut with its stretch, depth and faces.
8. The face at the opening is made level before the part is cut. The part stands on it, so no silicone lies there, and a sliver of it is not a loop. A face is at the opening when it looks out of the mold, leans by no more than 5 degrees (a draft, not a rounded edge), reaches the last height, and falls away from there by no more than 0.12 mm and 0.01 mm for each mm of its width. The second part is 0.57 degrees, which covers what a direction typed with two decimals can be off. Other faces on the same plane, such as a second foot, are at the opening too. An end that is round or comes to an edge has no such face. An edge or a step close to the opening is not touched, so its undercut stays.
9. A level step on the outside that stands out by no more than 0.24 mm (twice the least depth) and has no number is no finding, as was already so for faces that are not level. In a bore or a hollow it stays "not measured".

**Why.** The grooved ring of CamCraftLabs#970 has the known answer 25 %, and CamCraftLabs#961 asks for the stretch and the elongation as two numbers. A bound that can be proved for one named way off is better than an estimate that looks exact.

**Dropped.** Leaving out all cuts in the last 0.12 mm: the 1 mm rounded edge of the fluted cup lies there with a good part of its 3.3 %. Turning the way out until it is square to the opening: a long straight wall would then lean and become an undercut. One hull round a whole section: two posts 60 mm apart, each with a 100 % groove, gave 11.6 %. Giving level faces to an undercut by their height alone: a groove in the bore was lost. The ratio of the outline lengths: silicone in a flute can unfold, so a fluted outline is longer than the shortest loop and the ratio would be too small. The per cent undercut of MOLD-UNDERCUT: it is a share of the part's width, not the growth of a loop. A stress from the 100 % modulus: it stays with CamCraftLabs#961.

**Limits.** The stretch of a mold that is peeled over one side is not worked out. On a face at the opening that leans more than point 8 allows, and on a round end or an edge, the last point or line alone is the opening, and the stretch comes out much too large. The mesh lies up to 0.1 mm off a round surface, so an undercut under 0.4 mm may not be seen. An undercut that the hull hides (a groove inside a flute) has no number and is reported as not measured.

**Cost to change.** The plugin's silicone process can call `stretch::stretch` and show its report. A face coat and a backing with their own elongations need one comparison for each layer.

## After a review (2026-12-29)

**Decided**, for the rest of CamCraftLabs#961.

1. A mold can have two layers: a face coat on the part (`silicone`) and a backing behind it (`backing`). Both stretch by the same per cent. Each is compared with its own elongation at break. The finding is `will_fail` at or over the value of either layer, names both with their numbers, and says which one has the lower value and so sets the limit. A layer with no value is said to be missing and does not hide the other.
2. The maker's stress at 100 % stretch is one point of the curve. Under 100 % stretch the finding says that the stress is under that value, and that this takes for granted that the stress rises with the stretch. At 100 % it is the value. Over 100 % no stress is given. It is never scaled: [961-silicone-grade-data.md](961-silicone-grade-data.md) forbids reading it as a linear modulus. No margin is added, because no source gives one.
3. The stretch is also shown as a share of the elongation at break. It is a plain number, with no threshold and no word such as "safe".
4. A value of the material table is read only in its own unit: the elongation in per cent, the stress in psi or MPa, the tear strength in pli. In any other unit it counts as missing.
5. The tear strength is shown beside the name of the silicone and compared with nothing.
6. A neck that asks for no stretch has a sentence of its own: the silicone is held on one side, and a level loop gets past by moving sideways. Its numbers stay in the JSON.
7. A value with no source says "no source is named".

**What the number leaves out**, now said in the output and the guide. The per cent is the mean stretch of the innermost loop; at a corner, an edge or where the silicone rubs it is more in that place. The thickness of the silicone is left out: the inner surface must reach the same length whatever the wall, but a thick block needs far more force than a thin skin. Elongation at break is measured on a smooth strip pulled one way; a mold with a nick or a sharp inside corner tears at far less.

**Dropped.** A stress worked out for the stretch of the neck: one point of the curve does not give it. A force to open the mold: it needs the wall thickness and the whole curve. A verdict from the tear strength: it is a force for each length of a torn edge, and the tool does not know the edge.

**Cost to change.** `Silicone`, `StretchSettings`, `Neck` and `Stretch` have new fields, so code that builds them names the new ones or takes the defaults. The texts of the finding changed in all languages.

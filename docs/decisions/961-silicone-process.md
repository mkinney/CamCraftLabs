---
issue: 961
summary: "the silicone mold is the process resin-silicone of mold check and of the Moldability dialog: trapped air and stretch as findings, the bubble estimate as lines; check-part takes its fields and check-mold measures a built mold for another plugin"
---

## CamCraftLabs#961 - The silicone mold as a process, and the two entries for MoldCraft

**Decided.**

1. **One process, `resin-silicone`.** `mold check --process resin-silicone` and the plugin's dialog run `air`, `stretch` and `bubbles` together. The id is the one that `mold make` already has for the block of silicone, so one name means one kind of mold.
2. **Findings stay what they were.** RESIN-AIR (costly) and RESIN-STRETCH keep their severities and texts. The bubble estimate stays an estimate with no finding: it is lines in the details and numbers in the reply.
3. **The pull is the way the mold lifts off the master**, which is up while the silicone is poured. The stretch is measured the other way, out through the opening, and the mold is turned over for the casting unless the user says that it is not. So the defaults of the dialog are those of the three commands.
4. **The master stands on a board** unless the user says that it is held off it. Then a pocket that faces down on the board is no trapped air: no silicone gets in, and a line says that the mold does not form that part of the shape.
5. **A missing value is named and typed.** Nothing is taken from another product. The density may come from the net weight and the volume of a label, and the line names that as its source.
6. **What is cast** is a resin of the table, the user's own resin, or a filled mix. A filled mix (Jesmonite AC100 and AC830, the user's own) gets the checks of the shape and no bubble size, and says so, as the issue asks until step 2 of its plan is done.
7. **Vibration and the room temperature add a line and change no number.** No source that we read gives a number for vibration. For the temperature the only published points are one maker's leaflet; they are in the advice of the tab Pour, attributed to it, and no pot life is worked out from them.
8. **The advice of the tab Pour** is the makers' own advice in our own words: BBDINO's printed leaflet and comparison chart, and Smooth-On's bulletins. The leaflet was not read by the author of the texts: its facts are those that the owner gave on the issue from the leaflet, and its source entry says so. They are shown as advice and never as a finding.
9. **`check-part` takes the fields of a silicone mold** for the process `resin-silicone`, and its reply has `silicone`. For every other process the fields are not read.
10. **`check-mold` is a new entry** for the plugin that built a mold: bodies by name in, the measures of `mold finished` and `mold shell` out. It reads SolidCraft's lists as `check-part` does. The volumes are of meshes, so the scale of the master is judged with the wider limit of `mold finished`.

**Why.** The issue asks for a silicone process in the Moldability dialog with material, pour direction and process, and the findings in the panel. The owner of the request builds silicone molds with the MoldCraft plugin, so the checks must be reachable from it: of the part before it builds, and of the bodies after.

**Dropped.** A pot life worked out from the room temperature: it needs published points for each silicone, and only one leaflet has them. A viscosity for the BBDINO grades: the maker gives none; a bench measurement by the user is planned and follows later. Offering the family rows (`mold-star`, `smooth-sil`) as a silicone: they mix the values of several grades. Building the mold from the plugin: MoldCraft does that.

12. **Asked for by the owner of the request on 2026-12-29, after a first look:** the trapped air for one way up or for all six (the findings stay those of the pull; the best way up is the one that loses the least of the shape, counting what the board closes); the backing silicone's own bubble estimate, at the same depth as the face coat because the split between the two layers is not known; the thinnest wall of the part, by the part check's own measure of a wall (the median of each face), beside the gap that what is cast runs through, as a line and not a finding, because the gap width is an estimate; the amounts, for a block mold in a box of the user's length and width; and the highest point of each pocket as a list of vents in the reply, for the plugin that places the ports.
13. **A silicone that carries filler is not modelled.** The owner of the request casts molds of fresh silicone with about half recycled, cured silicone in it, and said that pigments, fillers and additives should not be given numbers. A switch says that the silicone carries filler: then no bubble size is given for it or its backing, the stretch finding keeps its severity and says that the elongation at break is the fresh silicone's and more than the mix can reach, and the amount is a volume without a weight. An elongation that the user typed is taken as it is. Loading against viscosity, a yield stress and a thickening curve were considered and dropped: no source that we read gives them for these mixes.
11. **For this process the panel's check reads the part from SolidCraft's lists, not from the STEP export.** The first run in SolidCraft headless refused the fluted cup as "not one closed surface": the STEP reader meshes each face alone and leaves cracks between round faces, and the trapped air needs one closed mesh. `check-part` already read the lists, so the panel's check now does the same for this process. The cost: a part in a moved or turned component is refused for it, with the reason.

**Tried.** SolidCraft 0.76.0 headless runs the process, `check-part` with the fields and `check-mold` in the plugin's own cases (61 of 61 on 2026-12-29, Windows). **Not tried:** the dialog in the app window, a call from MoldCraft, and the listener's fuel with the longer lists of materials: the fuel check fails on that Windows machine for unchanged `main` too, so only CI can say.

**Cost to change.** The reply fields under `silicone` and the reply of `check-mold` are a contract ([moldability-reply.md](../tools/moldability-reply.md)): a caller reads them. New fields may be added; a renamed one breaks MoldCraft. A new silicone needs a row with `elongation_break` to be offered.

**Fold-in.** With the mold tool, as the other mold decisions.

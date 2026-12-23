---
issue: 589
summary: "Machinability: a pierced sheet hole is 2 t in alloy steel 4140 and the stainless steels (Bralla Fig. 3.2.16), t elsewhere, by a pierce_k per material; the Machinery's Handbook 29th and Fitzpatrick 3rd pages next to Bralla read; the finishing pass loses its unsourced higher speed; honing and polishing 0.1 µm marked as general figures"
---

## CamCraftLabs#589 - the follow-ups of the citation check: pierced holes in alloy and stainless steel, and the pages next to Bralla

**Decided.**

1. **The pierced-hole limit of MACH-SHEET-HOLE follows the material.** Bralla (ed.), *Design for Manufacturability Handbook*, 2nd ed., McGraw-Hill, 1999, Fig. 3.2.16, p. 3.29 asks for a pierced hole of t or more, and 2 t or more for alloy or stainless steel. A material in `data/machinability/materials.json` may carry `pierce_k`, the least hole in sheet thicknesses; with none it is 1. It is 2 for the materials that our list names alloy or stainless steel: `steel-4140`, `stainless-303`, `stainless-304`, `stainless-316` and `stainless-17-4ph`. A hole between t and 2 t in them is now a costly finding that names the material and the 2 t limit. Every other material, and every other limit of the rule, is as before.
2. **The tool steels O1 and A2 keep t.** They are alloyed, but no page read in this work puts tool steels under the book's "alloy steel", so "no source found" for them, and they get no new finding.
3. **Machinery's Handbook 29th ed. (Industrial Press, 2012) pages read and holding:** p. 737 (Ra, µin to µm), p. 739 (Table 1, roughness of common production methods: milling's average range ends at 0.8 µm; grinding 1.6 to 0.1, honing 0.8 to 0.1, polishing 0.4 to 0.1 µm as average application), p. 743 (Fig. 8, a drawing note that sets 3.2 for all surfaces), p. 746 (Table 6, a single rating is the maximum and any lesser value is accepted), p. 1064 (peck the drill in holes deeper than three diameters), pp. 387-388 (wood: interlocked grain and mineral deposits; Table 3 of domestic hardwoods, the same pages in the 28th ed.).
4. **Fitzpatrick, *Machining and CNC Technology*, 3rd ed., McGraw-Hill, 2014, pages read and holding:** p. 206 (a callout is a maximum, 125 µin is the standard finish when none is given), p. 208 (better finish from sharp cutters, the right speed and feed, a slower feed), p. 210 (the standard finishes 125 to 4 µin with how each is made and where it is used; shine is not smoothness).
5. **Corrections from those pages. No threshold, reach or severity changes.**
   - Finishing pass (the 1.6 µm band and its MACH-FINISH fix): the text asked for "a light last cut ... a higher speed and a slower feed". Pages 208 and 210 give one extra cut, a sharp tool and a slower feed. No page found gives a higher speed, and p. 210 names a reduced cutter speed as the main control of a poor finish from vibration. The text now says one extra cut, a sharp tool and a slower feed.
   - Honing 0.1 µm (steel, stainless, cast iron, aluminium and copper alloys, plastics): it is the fine end of Machinery's Handbook p. 739's average range for honing in general, which names no material, while Bralla p. 4.190 finds finer than 0.25 µm easy only in hardened steel. The value stays; the text marks it as that general figure, our own reading.
   - Polishing 0.1 µm (steel and stainless mould faces): the same p. 739 range for polishing in general; Fitzpatrick p. 210 puts plastic mould surfaces at 16 µin. The value stays, marked the same way.
6. **Sandvik Coromant, *Modern Metal Cutting* (1994), seen on the way:** pp. X-51 and X-54 carry the wiper insert, p. X-58 the vibration, overhang and machine-condition points, and p. X-59 the ball-nose end mill that the texts cite. The rest of those pages was not re-read.

**Why.** The citation check of CamCraftLabs#589 (PR CamCraftLabs#743) left these two follow-ups. The 2 t limit is on the cited page and only adds findings that the page asks for; leaving it out let a too-small punched hole in stainless pass. The texts next to Bralla had not been read against their pages.

**Dropped.**
- *2 t for the tool steels, titanium or the nickel alloys.* No page read here names them. A library hit in a stamping design book suggests titanium too; it was not read, so it is not cited and is left for a later issue.
- *Changing the honing or polishing reach to 0.25 µm.* It would change findings, and Machinery's Handbook does give 0.1 µm as average practice; the text says what the figure is instead.
- *Editions on every bare "Machinery's Handbook p. N" in materials.json.* The wood pages read here are the same in the 28th and 29th eds.; the other materials' pages are outside this issue.

**Cost to change.** Another material's pierced-hole limit is a `pierce_k` in its entry of `materials.json`. The 2 t test is `a_hole_of_one_thickness_is_too_small_in_alloy_and_stainless_steel` in `crates/machinability/tests/sheet_holes.rs`.

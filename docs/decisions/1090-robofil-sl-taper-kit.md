---
issue: 1090
summary: "wire EDM limits: the 45 deg taper kit is not listed for the ROBOFIL 240SL and 440SL, because the options manual disagrees with itself; the 30 and 45 deg entries of the Sodick LN models name the guides as well as the nozzle"
---

## CamCraftLabs#1090 - the 45 deg kit of the ROBOFIL SL models, and the guides of the Sodick LN models

**Decided.**

- `robofil-240sl.toml` and `robofil-440sl.toml` do not list the 45 deg taper extension kit. Their comment gives both pages.
- In `sodick-aq400l.toml`, `sodick-aq600l.toml` and `sodick-ad360l.toml`, the `setup` of the 30 and 45 deg entries asks for the larger nozzle and for guides other than the standard ones. Before, only the `note` spoke of the guides.

**Why.** The later taper check (CamCraftLabs#1086) matches on `taper.other[].setup`, so an entry there can let a program pass.

- ROBOFIL: the option table of the options manual 140 000 392 (p. 0.6) marks the kit as available for the 240SL and 440SL. The title page of the kit's own section (p. 1) names only the 240, 440, 240cc and 440cc. With the kit left out, a steep program on an SL machine is not passed, and a person has to look. With the kit listed, a wrong table would pass a program that the machine cannot cut.
- Sodick: the standard guides stop at 15 deg whatever the nozzle (LN1W/LN2W manual, p. 65). A match on the nozzle alone would allow 30 deg with the standard guides fitted.

The page readings are those of the triage in CamCraftLabs#1090 and of `590-wedm-limits-sources.md`; the manuals were not opened again for this change.

**Dropped.** The kit in `taper.other` with p. 0.6 and a note on the disagreement: a check reads the angle and the setup, not the note.

**Cost to change.** One `other` entry in each of the two SL files, and the test `the_sl_models_do_not_claim_the_45_deg_kit`, when a second document of the maker confirms the kit for them.

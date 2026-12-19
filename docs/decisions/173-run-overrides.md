---
issue: 173
summary: "a 770MX run record states its feed and maxvel override; only an air-cut time with both at 100 percent is compared or can calibrate a value; the run sheet's first run slows the rapids too (the feed override does not, UM10587 0626A p. 158)"
---

## CamCraftLabs#173 - a run record states its overrides, and the first run slows the rapids too

**Decided.**
- A run record has two optional fields, `feed_override_percent` and
  `maxvel_override_percent`: where the two sliders were in the timed run.
- `nc-sim runs` and its test compare an air-cut time only when both are 100. A time at
  another value, or with a slider not stated, fails. A `cycle_time_difference` does not
  excuse it, and a `[motion]` value cannot name such a run as its source.
- The run sheet's first run of each program has both sliders at 25 percent, not only the
  feed override. Each accepted air cut then runs again at 100 percent, and that run is
  the one to record.

**Why.**
- The 770MX manual (UM10587 0626A) says that the feed rate override has no effect on G0
  (p. 158) and that the maxvel override affects G0 and G1 (p. 160). Programs 02 to 04 make
  their travel move by rapid. With the old text, the operator's slow first run made those
  moves at full rapid speed.
- The estimate of nc-sim is for the programmed feeds and full rapids. The old sheet asked
  for a run at 25 percent feed and for a cycle time, and the record had no place for the
  override. Such a time would look like a wrong acceleration, and could be fitted into the
  machine file as one.
- 25 percent for maxvel is the number the sheet already had for the feed override. It is
  not a number from the manual, and the owner can choose a lower one.

**Dropped.**
- Scaling the estimate by the override: the manual does not say how the maxvel slider
  acts on a move that mixes axes, so the scaled time would be a guess.
- Making the fields required in every record: a refused run has no timed run, and the
  time of a part program is not compared.

**Cost to change.** Low. No real record exists yet. The rule is
`RunRecord::time_not_comparable`; the run sheet has the fields in each blank record.

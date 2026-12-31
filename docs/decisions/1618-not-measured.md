---
issue: 1618
summary: "What a check met and could not measure is a list of sentences, not_measured, in the analysis and in the reply of rate: no finding and no points, but the part is not ready"
---

<!-- provenance: decision record for CamCraftLabs#1618; our own text. -->
## CamCraftLabs#1618 - What a check could not measure

**Decided.**

- *The data format.* `Analysis.not_measured` is a list of whole sentences, each with the place and the reason; in the
  JSON of the command line it is left out when it is empty. The reply of the plugin's `rate` always has `not_measured`,
  empty when everything was measured (`docs/schemas/machinability-plugin/rate.schema.json`). A new field does not raise
  `reply_format`.
- *No finding.* Such a sentence has no rule id and no severity and takes no points. In the panel it is one of the
  reasons for "Not ready: check incomplete", as the checks that could not run already are.
- *Only what was met.* The list names a wall that was seen and could not be measured well enough, not every face of a
  kind that the check does not know. MACH-HOLE-EDGE is the first check that fills it.

**Why.** A part with a wall of 0.50 mm got "No problems found." and nothing else. An agent or a person takes that for a
checked part. A number from the mesh can be off by 0.1 mm, so it is said as "about" and not judged against the limit.

**Dropped.** A finding for an unmeasured wall: it would take points for a wall that may be thick enough. A field that
is there only when it has something to say, in the reply to an agent: a missing field does not show that the plugin
looks for this at all.

**Cost to change.** Another check adds its sentence to the list, with one text in each language. To give an agent the
face and the web as numbers, a second field can stand beside this one.

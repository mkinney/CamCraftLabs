---
issue: 1733
summary: "machinability and moldability plugins: the design's shape also has each body's centre of mass, to 1e-7 mm, so a hole, a slot or a pocket that is moved inside the part takes \"Ready to make\" away; an even move (two equal holes that go apart by the same amount, a bolt circle turned around its middle) is still not seen, and the guide says so"
---

## CamCraftLabs#1733 - A moved hole makes the check old

**Decided.** The fingerprint of the design (`rated::fingerprint`, [310](310-plugin-rating-shape.md)) gets each body's `center_of_mass` beside its name, volume, area and bounding box. It is rounded to 1e-7 mm. Moldability uses the same function, so its check gets old in the same cases.

**Why.** The panel said "Ready to make" for a part that was no longer the checked one: a hole that moves inside a plate keeps volume, area and bounding box. It always moves the centre of mass. The listener already gets the centre in the reply of `inspect.measure`, so it needs no new command and no new permission, and it reads three more numbers for each body.

**Why 1e-7 mm.** With the 1e-4 mm of the other measures, a D2 hole that goes 1 mm aside in a plate of 200 x 200 mm can pass unseen (the centre moves by 8e-5 mm). Relative to the size of a part, 1e-7 mm is no finer than what the volume is compared to already.

**What is still not seen.** A move that is even, so that the centre stays: two equal holes that go apart or together by the same amount, a bolt circle that is turned or made larger around its own middle. The guide, the READMEs and the changelogs name it, with what to do.

**Dropped.**

- The inertia of each body would show most even moves. `component.properties` gives it for each body, but SolidCraft 0.79.0 does not mark that command as read-only, and a listener may call read-only commands only. `assembly.mass_properties` gives one sum for all bodies of a component, the drawn jaws included, so **Show jaws** would make the check old.
- The places of all faces (`model.faces`) would show every move. The reply grows with the number of faces, and the listener has 1,000,000 fuel and 100 ms. What it costs was not measured.
- The revision of the design: a row click and **Check part** give a new one too ([310](310-plugin-rating-shape.md)).

**Cost to change.** A rating that an older version kept has no centre in its fingerprint, so it is old once after the update. The same happens when a measure is added or a rounding changes.

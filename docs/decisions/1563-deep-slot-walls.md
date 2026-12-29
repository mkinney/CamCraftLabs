---
issue: 1563
summary: "The MACH-DEEP-NARROW finding names the walls of the slot beside its floor, in the place line and in the mark, so the place is seen without a change of the Visual Style"
---

## CamCraftLabs#1563 - a deep narrow slot names its walls as well as its floor

**Decided.** The finding of a deep and narrow pocket or slot (MACH-DEEP-NARROW) says where the slot is by its floor and its walls. The place line is the text of MACH-SLOT-DEPTH, the key `place.slot`: `floor face <f> and walls [<a>, <b>]`. The mark carries the floor first and then the two walls, so the picture, the close-up and the panel select and name all three faces.

**Why.** The issue: a person should see the place without changing the Visual Style. Before, the finding named only its floor and its mark selected only the floor; in a normal view the floor cannot be seen, and with Wireframe on only the floor is blue. The walls of the slot stayed unnamed and unselected. MACH-SLOT-DEPTH already names its walls the same way, so the two slot rules now speak alike, and the key is one that is already there.

**Dropped.** A new text key for the place: `place.slot` is the rule's own place already, and a new key would ask for a translation for nothing. Keeping the point in the place line (`near face <f> at (...)`): the mark still carries the point, and the place of MACH-SLOT-DEPTH carries none. The walls before the floor in the mark, as `slot_depth` lists its faces: that rule's consumers read no first face, while the fixes of this rule do (`saw_slot::helps`, `slotfix::widen` and the reply's point all read the first face as the floor).

**Cost to change.** A caller that read one face of a MACH-DEEP-NARROW mark now reads three; the first is still the floor, so the fixes and the saw advice stand, and the plugin's row names more faces (at most 32). A place line of another form would need a new key in every language.

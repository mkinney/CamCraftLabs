---
issue: 635
summary: "MACH-THREAD-ENGAGE (costly): a named or confirmed thread (not a pipe thread) shorter than a steel screw needs, 1 x D hard, 1.5 x D steel or iron, 1.5 x D + 1.6 mm light alloy (Walsh p. 9.1); a `thread_engage` class per metal in materials.json, copper alloys `light` (our own choice), plastics, wood and composites unchecked; pages from the CamCraftLabs#647 library pass; no second deep-thread note (MACH-THREAD has one)"
---

## CamCraftLabs#635 - machinability: a tapped thread too short to hold (MACH-THREAD-ENGAGE)

**Decided.**

1. **A new costly rule, MACH-THREAD-ENGAGE.** It applies to each named or confirmed thread (settings `SPEC:DEPTH`, a confirmed tap drill match, a hole feature's thread), except pipe threads. The thread depth must be at least the length a steel screw needs in the material: 1 x D in a hard material, 1.5 x D in steel or iron, and 1.5 x D + 1.6 mm in a light alloy (Walsh, *Handbook of Machining and Metalworking Calculations*, p. 9.1). A finding names the thread, the material, the length needed and the depth given ("M6x1 in Aluminium 6061-T6 needs about 10.6 mm of thread; 4.0 mm is given"). It says that it holds only if the screw carries load.
2. **A hole's thread is compared with what the hole allows, not with an assumed depth.** For a confirmed tap drill match or a hole feature's thread nobody gives a depth; MACH-THREAD assumes a full thread of 2 x D, and that assumption is not judged here (it made M3, M2 and #4-40 fail in every light alloy, in any hole). The rule compares the needed length with the longest thread the hole allows: a through hole's depth, or in a blind hole the deepest full thread with a bottoming tap (`taproom::deepest`, not capped at 2 x D). The text then says "the hole allows 3.2 mm" instead of "is given". A depth typed in the settings is still compared as given.
3. **Each metal in `materials.json` has `thread_engage`.** Aluminium is `light`. Brass C360, bearing bronze C932 and copper C110 are `light` too: this is our own choice. The page names aluminium and magnesium, and "strong bronze" as hard, and these three copper alloys are soft. Steels, stainless steels, gray cast iron, titanium and the nickel alloys are `steel`. No material in the list is `hard` yet: the tool steels are annealed. Plastics, wood and composites have no class and are not checked, as the issue says.
4. **The sources are checked from the library pass.** The rule cites Walsh p. 9.1 and Machinery's Handbook 27th ed. p. 1924, with `source_checked: true`. Those pages were read in the library pass of CamCraftLabs#647, which filed this issue and says that every page was read. The job that wrote this rule had no copy of either book and did not read them again.

**Why.** The issue's rule and examples: M6 4 mm deep in 6061 is too short (10.6 mm needed), 12 mm holds, mild steel 9 mm holds (9 >= 9).

**Dropped.** The issue also proposes a note when the depth is more than 3 x D. MACH-THREAD already reports a thread deeper than 2 x D (a note) and 3 x D (costly) for the same reason, so a second finding on the same thread would count it twice. The M6x1:25 example gets MACH-THREAD's deep-thread finding and no MACH-THREAD-ENGAGE finding. A per-thread switch to turn the rule off is left for later, as the issue says.

**Cost to change.** Another class for a material: one field in `materials.json`. A switch per thread: a field in `ThreadSpec` and the plugin's thread setting.

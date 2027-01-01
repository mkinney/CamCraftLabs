# MACH-HOLE-SMALL

**Check.** hole diameter under `min_drill` (2.5 mm), or under the smallest tool's diameter when that is smaller (CamCraftLabs#637, CamCraftLabs#1617). Tap drill holes count too, with the thread named

**Limits.** Our own: nothing down to 2.5 mm, a note under 2.5 mm, costly under 1 mm. The published one beside them: about 3 mm (1/8 in) is a convenient lower limit for production, because small drills break easily (Bralla, Design for Manufacturability Handbook, 2nd ed., p. 4.50). It is advice for production in numbers; the fix names it, and a hole of 2.5 to 3 mm gets no finding

**Severity.** note; costly under 1 mm. The depth and the material do not change it: a hole deeper than `max_hole_ratio` x its diameter is MACH-HOLE-DEEP, and the material has its own factor (MACH-MATERIAL)

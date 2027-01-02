# MACH-DRAFT

**Check.** drafted walls (CamCraftLabs#426): plane faces tilted from a tool direction of the settings by more than 0.5 and at most 15 degrees (`drafts::MAX_DEG`, our own bound), about one axis only (a compound tilt is no draft), leaning towards that tool, at the angle of a stock tapered end mill (`draft_angles` within `draft_tolerance`). An upright wall that only stands at an angle in plan is no draft seen from a side (CamCraftLabs#1639). The walls of one angle and one tool direction are one finding with all their faces and the number of sides they face: "Drafted walls: 3.0 deg, 4 sides, 12 faces: a tapered end mill of 3 deg per side from the top". They are cut from that direction in its setup; any other draft angle is MACH-ODD-ANGLE

**Severity.** note

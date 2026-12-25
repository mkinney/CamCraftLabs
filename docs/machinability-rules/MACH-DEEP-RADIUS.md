# MACH-DEEP-RADIUS

**Check.** inside radius: depth to diameter over `max_depth_ratio`

An upright corner (its axis within 45 degrees of the tool direction) is as deep as it is long, and the tool is one of its own radius. A round that lies along a floor is a rounded floor edge (CamCraftLabs#1287): its depth is the height of the wall over it, never its length. A bull-nose end mill makes it with its corner, so the tool may be as thick as the pocket has room for; a round under `tool_min_radius` is measured as cut by a ball end mill of its own radius. A floor edge with no finding is a tool line: "bull-nose or ball end mill with an R3.00 corner: rounded floor edge".

**Severity.** costly

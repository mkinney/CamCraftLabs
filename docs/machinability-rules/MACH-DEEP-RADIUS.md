# MACH-DEEP-RADIUS

**Check.** inside radius: depth to diameter over `max_depth_ratio`

An upright corner (its axis within 45 degrees of the tool direction) is as deep as it is long, and the tool is one of its own radius. A round that lies along a floor is a rounded floor edge (CamCraftLabs#1287): its depth is the height of the wall over it, never its length. A ledge in that wall that is narrower than the shank counts as wall, because the shank has no room on it; the shank is taken as thick as the smallest tool of the settings, or as twice the radius when that is more. A bull-nose end mill makes it with its corner, so the tool may be as thick as the pocket has room for; a round under `tool_min_radius` is measured as cut by a ball end mill of its own radius, and the finding says when a thicker bull-nose with the same corner has room too. Where material parts a round into stretches (the web between a pocket from the top and one from the bottom, a rib across a pocket), each stretch is measured on its own and the worst one counts, for upright corners too. A floor edge with no finding is a tool line: "bull-nose or ball end mill with an R3.00 corner: rounded floor edge".

**Severity.** costly

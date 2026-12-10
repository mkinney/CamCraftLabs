(09-g83-peck-gap.nc - 770MX test set, CamCraftLabs#99, G83 re-entry gap)
(EXPECT accepted)
(AIR - the hole bottom is Z1.2, 1.2 in above the stock top, spindle on, nothing is cut)
(WHAT - G83 with R1.5 Z1.2 Q0.1: three pecks, full retract to R, rapid back to the gap)
(WATCH - Z DRO where the rapid down stops before each next peck. rs274 stops 0.010 above)
(WATCH - the last depth. The PathPilot facts give no number for the gap)
(RECORD - accepted or alarm text, the Z where each rapid stops, the gap in inch, cycle time)
(SOURCE - 0.010 gap: machines/tormach-770mx.toml, from LinuxCNC rs274 2.9.4, not confirmed)
(SOURCE - 9500 rpm, F34: support/testpart/part.toml, first real run CamCraftLabs#107)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0 Y0
S9500 M3
G99
G83 X0.75 Y0.75 Z1.2 R1.5 Q0.1 F34
G80
M5
G53 G0 Z0
M30

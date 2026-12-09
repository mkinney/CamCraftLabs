(08-g73-peck-gap.nc - 770MX test set, CamCraftLabs#99, G73 rise between pecks)
(EXPECT accepted)
(AIR - the hole bottom is Z1.2, 1.2 in above the stock top, spindle on, nothing is cut)
(WHAT - G73 with R1.5 Z1.2 Q0.1: three pecks, rise after each peck, retract to R)
(WATCH - Z DRO after each peck. The rise after peck 1 is the gap that rs274 sets to 0.010)
(WATCH - the PathPilot facts give no number. Read the Z at the top of each rise)
(RECORD - accepted or alarm text, the Z after each rise, the peck gap in inch, cycle time)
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
G73 X0.75 Y0.75 Z1.2 R1.5 Q0.1 F34
G80
M5
G53 G0 Z0
M30

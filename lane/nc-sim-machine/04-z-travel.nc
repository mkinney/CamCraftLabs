(04-z-travel.nc - 770MX test set, CamCraftLabs#99, Z axis)
(EXPECT accepted)
(AIR - Z never goes below 2 in above the stock top, no spindle, no cutting)
(WHAT - one Z move up to 3 in by rapid, one back to 2 in at F34, then the retract)
(WATCH - Z DRO reads 3.0000 at the top and 2.0000 after. Hand on feed hold)
(RECORD - accepted or alarm text, Z at the top, cycle time)
(SOURCE - F34: support/testpart/part.toml, first real run CamCraftLabs#107)
(SOURCE - travel: machines/tormach-770mx.toml gives Z 13.25 in, from the operator manual)
(SOURCE - travel: 3 in is well inside 6.625 in, the half of that value)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0 Y0
G0 Z3
G1 Z2 F34
G53 G0 Z0
M30

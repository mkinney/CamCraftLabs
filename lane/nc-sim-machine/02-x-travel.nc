(02-x-travel.nc - 770MX test set, CamCraftLabs#99, X axis)
(EXPECT accepted)
(AIR - Z stays at 2 in above the stock top, no spindle, no cutting)
(WHAT - one X move out to 3 in by rapid, one back at F34, then the retract)
(WATCH - X DRO reads 3.0000 at the far end and 0.0000 at the end. Hand on feed hold)
(RECORD - accepted or alarm text, X at the far end, cycle time)
(SOURCE - F34: support/testpart/part.toml, first real run CamCraftLabs#107)
(SOURCE - travel: machines/tormach-770mx.toml gives X 14 in, from the operator manual)
(SOURCE - travel: 3 in is well inside 7 in, the half of that value)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0 Y0
G0 X3
G1 X0 F34
G53 G0 Z0
M30

(11-part-b-round-pocket.nc - 770MX test set, CamCraftLabs#99, part B)
(EXPECT accepted)
(PART - 6061 stock 1.5 x 1.5 x 0.75 in in the vise, top face already flat)
(PART - G54 at the stock top, front-left corner. Stock reaches +X, +Y and down from there)
(WHAT - one round pocket 0.8 in across, 0.100 in deep, centred, tool T31 0.25 in end mill)
(WHAT - ramp in along X, back to the centre at full depth, then two full circles by centre format)
(WATCH - run the air cut programs and part A first. Start at 25 percent feed and maxvel override)
(RECORD - accepted or alarm text, cycle time; measure pocket diameter, depth, centre X and Y)
(SOURCE - T31, 9500 rpm, F34, plunge and ramp F17: support/testpart/part.toml, first run CamCraftLabs#107)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0.55 Y0.75
S9500 M3
G0 Z0.1
G1 Z0 F17
G1 X0.95 Z-0.1 F17
G1 X0.75
G1 X0.95
G3 X0.95 Y0.75 I-0.2 J0 F34
G1 X1.025
G3 X1.025 Y0.75 I-0.275 J0
G0 Z2
M5
G53 G0 Z0
M30

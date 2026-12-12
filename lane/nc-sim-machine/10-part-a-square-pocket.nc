(10-part-a-square-pocket.nc - 770MX test set, CamCraftLabs#99, part A)
(EXPECT accepted)
(PART - 6061 stock 1.5 x 1.5 x 0.75 in in the vise, top face already flat)
(PART - G54 at the stock top, front-left corner. Stock reaches +X, +Y and down from there)
(WHAT - one square pocket 0.9 x 0.9 in, 0.100 in deep, centred, tool T31 0.25 in end mill)
(WHAT - ramp in along the first row, raster rows 0.15 in apart, one wall pass)
(WATCH - run the air cut programs first. Start at 25 percent feed and maxvel override)
(RECORD - accepted or alarm text, cycle time; measure pocket X, pocket Y, depth, wall)
(SOURCE - T31, 9500 rpm, F34, plunge and ramp F17: support/testpart/part.toml, first run CamCraftLabs#107)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0.425 Y0.425
S9500 M3
G0 Z0.1
G1 Z0 F17
G1 X0.925 Z-0.1 F17
G1 X1.075 F34
G1 Y0.575
G1 X0.425
G1 Y0.725
G1 X1.075
G1 Y0.875
G1 X0.425
G1 Y1.025
G1 X1.075
G1 Y1.075
G1 X0.425
G1 Y0.425
G1 X1.075
G1 Y1.075
G1 X0.425
G0 Z2
M5
G53 G0 Z0
M30

(01-retract-spindle.nc - 770MX test set, CamCraftLabs#99, run first)
(EXPECT accepted)
(AIR - the only motion is the safe retract)
(WHAT - retract, load T31, spindle on 3 s at 9500 rpm, spindle off, retract)
(WATCH - Z must go UP on the first line. If it goes down, feed hold and stop)
(RECORD - accepted or alarm text, the tool change prompt text, cycle time)
(SOURCE - T31 and 9500 rpm: support/testpart/part.toml, first real run CamCraftLabs#107)
(SOURCE - rpm limits: machines/tormach-770mx.toml, 175 to 10000 rpm from the MF operator manual)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
S9500 M3
G4 P3
M5
G53 G0 Z0
M30

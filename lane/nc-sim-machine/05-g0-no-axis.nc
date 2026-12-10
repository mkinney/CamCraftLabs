(05-g0-no-axis.nc - 770MX test set, CamCraftLabs#99, disputed case G0 with no axis word)
(EXPECT refused NS-AXIS-MISSING)
(AIR - Z stays at 2 in above the stock top, no spindle, no cutting)
(WHAT - a G0 block with no axis word. The PathPilot fact says alarm, LinuxCNC rs274 accepts)
(WATCH - on the G0 line: an alarm, or the program runs on. Nothing moves either way)
(RECORD - accepted, or the exact alarm text and the line it names)
(SOURCE - rule and page: docs/nc-sim.md, Result on CamCraft main; data/ncfacts/tormach-pathpilot.jsonl)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0 Y0
G0
G53 G0 Z0
M30

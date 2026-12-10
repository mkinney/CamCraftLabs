(06-g41-d0.nc - 770MX test set, CamCraftLabs#99, disputed case G41 D0)
(EXPECT refused NS-COMP-D)
(AIR - Z stays at 2 in above the stock top, no spindle, no cutting)
(WHAT - G41 D0, then G40 at once with no move between. The PathPilot fact says alarm)
(WATCH - on the G41 line: an alarm, or the program runs on. Nothing moves either way)
(RECORD - accepted, or the exact alarm text and the line it names)
(SOURCE - rule and page: docs/nc-sim.md, Result on CamCraft main; data/ncfacts/tormach-pathpilot.jsonl)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0 Y0
G41 D0
G40
G53 G0 Z0
M30

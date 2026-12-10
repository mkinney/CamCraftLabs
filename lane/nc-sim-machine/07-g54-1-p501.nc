(07-g54-1-p501.nc - 770MX test set, CamCraftLabs#99, disputed case G54.1 P501)
(EXPECT refused NS-G541-P)
(AIR - Z stays at 2 in above the stock top, no spindle, no cutting)
(WHAT - G54.1 P501, then G54 at once with no move between. The fact gives P1 to P500)
(WATCH - on the G54.1 line: an alarm, or the program runs on. Nothing moves either way)
(RECORD - accepted, or the exact alarm text and the line it names)
(SOURCE - rule and page: docs/nc-sim.md, Result on CamCraft main; data/ncfacts/tormach-pathpilot.jsonl)
G20 G17 G90 G94 G40 G49 G80 G54
G53 G0 Z0
T31 M6
G43 H31
G0 Z2
G0 X0 Y0
G54.1 P501
G54
G53 G0 Z0
M30

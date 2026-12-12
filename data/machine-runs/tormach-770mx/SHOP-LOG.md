# 770MX first runs: shop log (CamCraftLabs#173)

**Empty: no run on the real machine is recorded here yet.** Print this page and fill it
in at the machine. The instructions, the safety notes and the order are in
`lane/nc-sim-machine/RUN-SHEET.md`; read them first. Then copy each row into the blank
record for that program (end of the run sheet). The `.toml` record is the source; this
page is only for writing on.

PathPilot version: ________  Date: ________  Serial plate starts with MF: yes / no (no: stop)

## Runs

Slow = Feed Rate Override and Maxvel Override both at 25 percent. Full = both at 100
percent, only for an accepted air cut (01 to 09), after its slow run went as expected.

| # | Slow run as expected? | Accepted, or the exact alarm text and its line | Full run done? | Cycle time (s) | Control or stopwatch | Feed % / Maxvel % of the timed run |
|---|---|---|---|---|---|---|
| 01 | | | | | | |
| 02 | | | | | | |
| 03 | | | | | | |
| 04 | | | | | | |
| 05 | | | | | | |
| 06 | | | | | | |
| 07 | | | | | | |
| 08 | | | | | | |
| 09 | | | | | | |
| 10 | | | not needed | | | |
| 11 | | | not needed | | | |

Tool change prompt of 01, word for word: ________________

If you stopped a program: which one, at which line, and why: ________________

## Measurements

Nominal values are from the blank records of the run sheet. Resolution is the smallest
step that the instrument reads.

| # | Feature | Nominal (in) | Read (in) | Instrument | Resolution (in) |
|---|---|---|---|---|---|
| 02 | X DRO at the far end | 3.0000 | | | |
| 03 | Y DRO at the far end | 2.5000 | | | |
| 04 | Z DRO at the top | 3.0000 | | | |
| 08 | G73 peck gap | 0.010 | | | |
| 09 | G83 re-entry gap | 0.010 | | | |
| 10 | pocket X | 0.900 | | | |
| 10 | pocket Y | 0.900 | | | |
| 10 | pocket depth | 0.100 | | | |
| 10 | wall, stock edge to pocket wall | 0.300 per side | | | |
| 11 | pocket diameter | 0.800 | | | |
| 11 | pocket depth | 0.100 | | | |
| 11 | pocket centre X from the G54 edge | 0.750 | | | |
| 11 | pocket centre Y from the G54 edge | 0.750 | | | |

The 0.010 in of 08 and 09 is what nc-sim expects, not a PathPilot fact: write what the
DRO shows.

# The cast iron pipe spool (CamCraftLabs#970)

A worked sand-casting example with a published answer to compare against: the cast iron pipe spool
of the US Navy *Patternmaker 3 & 2* course (NAVTRA 10578-C, 1973), figure 14-2, printed pp. 368-369.
It stands next to `flanged-pipe` as the sand casting part.

`make_pipe_spool.py` writes three SolidCraft command scripts:

| Script | What it is | Built volume |
|---|---|---|
| `casting.json` | the casting, turned from the drawing profile with its fillets and bore | 983.6 cm3, the same as by hand |
| `mold.json` | the split pattern with core prints, the core, the sand halves, and a drag and cope flask with three pins | the mold halves, flasks and core do not overlap |
| `corebox.json` | one half of the core box; its cavity is the size of the core in `mold.json` | — |

Build them with the SolidCraft headless CLI:

```sh
python3 make_pipe_spool.py                      # rewrite the three scripts
solidcraft-cli run casting.json --out casting.step
solidcraft-cli run mold.json --out mold.step
solidcraft-cli run corebox.json --out corebox.step
```

The three scripts are checked in every CI: `crates/mold/tests/pipe_spool_970.rs` compares them
byte for byte with what `make_pipe_spool.py` writes and keeps them within the known SolidCraft
commands. With SolidCraft headless (`MOLD_SOLIDCRAFT_TESTS=1`, the lane of the eight example parts
of CamCraftLabs#970), the same test builds all three and checks the casting against the published
983.6 cm3.

**Sources.** Dimensions: NAVTRA 10578-C figure 14-2. Pattern shrinkage (gray iron, 1/8 in per ft up
to 24 in) and core-print lengths (2 in for a core up to 1 1/2 in dia): Foundry Manual, US Navy
NAVSHIPS 250-0334 (1958), tables 3 and 4, PDF pp. 27-28. Both books are US Navy works; the
dimensions are used with the citation. The Foundry Manual says it has no fixed rules for core
prints, so the script shows them as defaults the user can change. The 2 in of sand round the
pattern and the flask's wall and pins are our own choices, not from the course.

The core is 0.004 in smaller in radius than its prints, and 0.01 in shorter at each end, so that it
goes into the sand. This play is our own choice. It makes the cast bore 0.008 in (0.2 mm) smaller
than the 2 1/2 in of the drawing.

**Left out, and still needed:** sprue, runner, gates and risers; the course's crush strip and cope
overhang on the core prints; vents. A core that can go in the wrong way round should have a locating
lug, which this example does not have yet.

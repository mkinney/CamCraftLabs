"""Writes two more mold test parts of CamCraftLabs#625 (boss gaps) as STEP and as reader JSON,
with the Python standard library only (no CAD kernel, no network).

Our own script, built on make_parts_boss_gaps.py (the same plate 60 x 40 x 2 and round bosses).
Each part has a row of four round bosses D1.6 along Y at x = 0, 2.5 mm from centre to centre:
- boss_dots_low: 0.25 mm high, raised dots as in a label: lettering, not bosses.
- boss_pins_row: 10 mm high, pins with thin blades of steel between them.
The parts are test input for crates/mold/tests/boss_gaps.rs and are not cases of
data/mold/expected.json.
Usage: make_parts_boss_dots.py <out_dir>
"""

import sys

import make_parts_boss_gaps as bg  # (our own module, in this folder)

RADIUS, PITCH = 0.8, 2.5


def row(height):
    """Four bosses of one height; the shared builder reads the radius and the top from its module."""
    bg.RO, bg.ZT = RADIUS, bg.ZP + height
    return bg.build([PITCH * (i - 1.5) for i in range(4)], False, False)


bg.PARTS = (
    ("boss_dots_low", lambda: row(0.25)),
    ("boss_pins_row", lambda: row(10.0)),
)

if __name__ == "__main__":
    sys.exit(bg.main())

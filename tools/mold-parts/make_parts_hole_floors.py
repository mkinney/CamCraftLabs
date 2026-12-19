"""Provenance: own blind-hole floor fixtures for CamCraftLabs#627, using our core-pin writer.

Writes STEP and reader JSON; no CAD kernel or network required.
Usage: python3 tools/mold-parts/make_parts_hole_floors.py data/mold/test-parts
"""

import json
from pathlib import Path
import sys

from make_parts_core_pins import block_hole


def plate(diameter, depth):
    """The issue's 60 x 40 x 5 plate, with one centred blind or through hole."""
    return block_hole(20.0, 5.0, diameter, depth, half_x=30.0)


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, diameter, depth in [
        ("floor_thin", 10.0, 4.5), ("floor_note", 10.0, 2.5),
        ("floor_through", 10.0, 5.0), ("floor_small", 4.0, 3.0),
        ("floor_costly", 10.0, 3.5), ("floor_limit", 10.0, 3.0),
    ]:
        solid, volume = plate(diameter, depth)
        solid.check()
        assert abs(solid.mesh_volume() - volume) < 0.002 * volume
        (out / (name + ".brep.json")).write_text(
            json.dumps(solid.brep_json(volume), separators=(",", ":")) + "\n"
        )
        (out / (name + ".step")).write_text(solid.step(name))
    return 0


if __name__ == "__main__":
    sys.exit(main())

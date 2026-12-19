# Test fixtures of gcode-sim

## The rule

Every fixture (a G-code program, tool table, model or expected output that a test reads or holds) has its **source** and its **licence** recorded here, in the same PR that adds it.

A fixture may be only:

- G-code or a model that we wrote,
- CamCraft output, or
- output of an open-source CAM program with a licence compatible with this repository's Apache-2.0. A GPL or LGPL program is run only as an external program; its code is not copied here ([AGENTS.md](../../../AGENTS.md#clean-room-the-same-as-camcraft)).

Never add G-code or post files from Autodesk Fusion, HSMWorks or Inventor CAM, probing macros, or a user's file whose source or licence is not known. Problem reports follow [docs/nc2sc/REPORTING.md](../../../docs/nc2sc/REPORTING.md).

## Fixtures

| Fixture | Source | Licence |
|---|---|---|
| Programs, tool table and box models written in the `.rs` files of this folder | written by us for these tests | Apache-2.0 (this repository) |
| `support/testpart/reference/{linuxcnc,haas,fanuc}/*.nc` | CamCraft output: its posts at the commit in [manifest.toml](../../../support/testpart/reference/manifest.toml), test part LABS-TP1, made by [make.py](../../../support/testpart/make.py) | Apache-2.0 (NeoTech/Camcraft) |

# gcode-sim

[All tools](../../README.md#utilities)

gcode-sim, the G-code to SolidCraft converter (level 1 of CamCraftLabs#668), moved with its history to its own public repository: **[mkinney/nc2sc](https://github.com/mkinney/nc2sc)**. Its usage, known limits, problem reports and issues are there now.

It still uses three crates of this repository (`nc-lint`, `ncfacts` and, for STEP models, `machinability-web`) as git dependencies pinned to one commit, and copies of five `data/ncfacts` files. A change to those crates or files reaches nc2sc only when nc2sc moves its pin. The decisions are in [docs/decisions/668-gcode-sim.md](../decisions/668-gcode-sim.md) (the converter) and [docs/decisions/668-nc2sc-move.md](../decisions/668-nc2sc-move.md) (the move).

The editable 2.5D rebuild and its test harness moved too. From an nc2sc checkout, build with `cargo build --release --locked -p gcode-sim --features step`, then run `sh tools/gcode-rebuild/check.sh /tmp/nc2sc-rebuild`. The harness requires SolidCraft; follow [the destination harness](https://github.com/mkinney/nc2sc/tree/main/tools/gcode-rebuild) for setup.

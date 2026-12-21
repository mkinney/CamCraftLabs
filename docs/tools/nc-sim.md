# nc-sim

[All tools](../../README.md#utilities)

Reads an NC program the way a control does. It says whether the control accepts it, what path it moves, and which machine limits it touches. The rules come from `ncfacts`; the machine is a file in [`machines/`](../../machines) (first: `tormach-770mx`, PathPilot; second: `linuxcnc-3axis`, LinuxCNC). Step 1 is merged: the interpreter, the limits, a comparison with `rs274`, and seeded faults. The motion model is merged too: `--format json` gives the path and a cycle time (or "not simulated" with the missing value, and a lower bound), CamCraftLabs#175. The second control runs from its fact file and machine file only, with no engine change for it (CamCraftLabs#177). The collision check is merged, but the 770MX still needs sourced machine geometry and a tool envelope; the cycle-time comparison harness waits for the owner's real air-cut records (CamCraftLabs#121, #173, #176, #178). Details: [docs/nc-sim.md](../nc-sim.md).

```sh
cargo run --release -p nc-sim -- program.nc --machine tormach-770mx
cargo run --release -p nc-sim -- program.nc --machine tormach-770mx --format json   # path, cycle time, findings
cargo run --release -p nc-sim -- rules --machine tormach-770mx    # the codes that the facts refuse
cargo run --release -p nc-sim -- program.nc --machine linuxcnc-3axis   # the second control
```

The scripts `lane/nc-sim.sh` and `lane/nc-sim-rs274.sh` (with `nc-sim-lane.toml` and `nc-sim-faults.toml`) run it over CamCraft's goldens in Docker. The workflow is [`nightly.yml`](../../.github/workflows/nightly.yml) (the `nc_sim` job; CamCraftLabs#860 folded it from `nc-sim-lane.yml`).

# nc-lint

[All tools](../../README.md#utilities)

**Install.** Download the archive for your system from the [releases page](https://github.com/mkinney/CamCraftLabs/releases) (tags `nc-lint-v*`): `aarch64-apple-darwin` (Mac with Apple silicon), `x86_64-apple-darwin` (Intel Mac), `x86_64-unknown-linux-musl` (Linux, static) or `x86_64-pc-windows-msvc` (Windows, a `.zip`). Check it against `SHA256SUMS` (`shasum -a 256 -c SHA256SUMS --ignore-missing`; on Windows, `certutil -hashfile <file> SHA256`). The rule sets are inside the program; `nc-lint --list-controls` lists them.

```sh
tar -xzf nc-lint-aarch64-apple-darwin.tar.gz
chmod +x nc-lint-aarch64-apple-darwin/nc-lint
nc-lint-aarch64-apple-darwin/nc-lint lint --control fanuc-0if-mc --format text part.nc
```

On macOS, a downloaded program may be blocked the first time; run `xattr -d com.apple.quarantine nc-lint-aarch64-apple-darwin/nc-lint` once. `--control` takes the name of a file in [`rules/generated/`](../../rules/generated) without `.toml`, for example `haas-ngc-mill` or `sinumerik-one`. For `part.nc` with the lines `G21 G90`, `G01 X5.` and `M30`, the output is (exit code 1, because a rule of severity `will fail` fired):

```
part.nc:2: will fail [FANUC-0IF-MC-03] G01 without a F word in this or an earlier block
    block: G01 X5.
    why: A G01 cutting move needs a feed rate. F is modal, but the first G01 must have an F in it or earlier; otherwise the control stops with an alarm.
    source: D74F-0210-PB11-02.1-2018 p.99
    suggestion 1: Add an F word to this block or an earlier one.
        trade-off: The feed must suit the tool and the material; take it from your cutting data.
```

The [`plugin-release.yml`](../../.github/workflows/plugin-release.yml) workflow builds these on a tag `nc-lint-v*` (the `build` and `release` jobs; CamCraftLabs#860 folded them from `nclint-release.yml`); a manual run is a dry run that uploads nothing to a release (CamCraftLabs#27). It publishes only a tag on a commit of `main`, from the `release` environment (CamCraftLabs#376).

**Build from source.** Build it, then lint one or more programs with a rule set. Generated rule sets are TOML files, one for each control, in [`rules/generated/`](../../rules/generated). The files in [`rules/`](../../rules) remain as empty pointers that keep the family table stable.

```sh
cargo build --release -p nc-lint
target/release/nc-lint lint --rules rules/generated/haas-ngc-mill.toml program.nc
```

For a wire EDM program, `--machine`, `--thickness` and `--setup` add a check of the taper angle against the limit of that machine: [wire-taper-check.md](../wire-taper-check.md).

Each finding shows the file, the line, the rule, and the manual and page that the rule comes from. The command exits 1 when a rule of severity `error` fires.

**What was not checked is a result of its own.** A line `not checked: ...` names each part that the rules did not read: a macro statement (its G and M codes still count for the modal state), an address given twice in a block, a word that cannot be read (`X1.2.3`, `Y` with no number) when the rule set has no rule for it, line ends of CR alone, a program with no block. When no rule of severity `error` fires but such a part is there, the command exits 3, not 0. Exit status 2 is a usage or input error: no program given, or a rule file with no rule.

Rules can also be generated from verified `ncfacts` claims (CamCraftLabs#8, #125): `nc-lint gen rules/generated/spec/<control>.toml > rules/generated/<control>.toml` writes them, each rule keeps the claims it comes from, and `nc-lint drift --rules rules/generated/<control>.toml` fails when a claim is gone or changed. The generated sets now cover all 140 rules of the first 11 controls; the former hand-written files remain as empty pointers. See `docs/decisions/8-rules-from-ncfacts*.md` and `docs/decisions/125-generated-sets-beyond-pilot.md`.

**Regenerate the rule sets after a new ncfacts batch.** Each set is written from its spec in [`rules/generated/spec/`](../../rules/generated/spec) and the verified claims in `data/ncfacts/<control>.jsonl`. After a batch changes the data, one command rewrites every set and the fold-in JSON copies, then runs the generated-set tests (good and bad program of every rule, drift, parity):

```sh
sh scripts/nclint-regen.sh
```

It stops with the rule id when a claim that a spec names is gone, changed or no longer verified; fix the spec and run it again, then commit `rules/generated/` and `crates/camcraft-nclint/rules/`. A new control needs a spec file (its rules cite claims; see [docs/decisions/363-nclint-ten-more-controls.md](../decisions/363-nclint-ten-more-controls.md)); run the command once to write its rule and JSON files (the parity test then fails until the next step), then add its id in `crates/nc-lint/src/builtin.rs` and in `BUILTIN` of `crates/camcraft-nclint/src/builtin.rs`; the tests pick up every spec in the folder by themselves.

Read-back (independent check): LinuxCNC's `rs274` interpreter reads the program, and `nc-lint readback` compares its canonical moves (a `.canon` file: the `rs274` output for one program) with the program:

```sh
target/release/nc-lint readback --noise pilot/rs274-noise.toml program.nc program.canon
```

For all of CamCraft's posted programs, the pilot does this in two steps:

```sh
pilot/rs274-readback.sh <docker-host|-> <camcraft-commit> > rs274-output.txt   # rs274 in a throwaway Docker container
python3 -I pilot/run-pilot.py <camcraft-checkout> rs274-output.txt               # same commit as above; splits the output per program, runs lint and readback
```

`run-pilot.py` writes the results to `pilot/results/`. The noise list holds the known dialect differences that are not faults. Results: [docs/pilot-report.md](../pilot-report.md).

**Lane.** `nc-lint lane <camcraft-checkout> --partial --rules-dir rules/generated` lints every posted program and catalog example of a CamCraft checkout with the generated rule set of its post family (`lane/families.toml`). It exits 1 on an `error` finding, and 3 when there is none but a program has no family or has parts that were not checked; every generated rule also has a clean and faulty program in its spec, and tests check that the rule fires only on the faulty program. The [`nightly.yml`](../../.github/workflows/nightly.yml) workflow runs it every night (the `lint` job; CamCraftLabs#860 folded it from `nclint-lane.yml`). When a rule may be an `error`, and how to run the lane locally: [docs/nclint-lane.md](../nclint-lane.md).

```sh
target/release/nc-lint lane <camcraft-checkout> --partial --rules-dir rules/generated --report lane-report.md
```

**Grbl read-back.** The Grbl, grblHAL and TinyG rule sets are merged ([decision](../decisions/26-tinyg-rules.md)). FluidNC and Carvera have none: their facts name no required word and no exhaustive code list. The nightly lane has a non-blocking `grbl-readback` job: Grbl's own parser (the validator of `grbl-sim`, GPL, in a throwaway container) reads the 70 Grbl-family goldens, with 0 untriaged findings and a reviewed noise list ([decision](../decisions/26-grbl-readback-lane.md), CamCraftLabs#26). An earlier streamed simulator run was stopped because its output was not reliable ([decision](../decisions/26-grbl-readback.md)).

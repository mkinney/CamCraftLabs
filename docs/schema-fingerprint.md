# schema-fingerprint

`schema-fingerprint` watches the shape of Rust types that CamCraft saves to a
`.camproj`, caches or generator setting. It reads a CamCraft clone read-only,
computes one SHA-256 shape hash per saved type, compares two commits, and
reports a shape change that has no version bump or no migration fixture. It
does not build CamCraft, run it, or post anything on a CamCraft pull request.

The saved-type contract is data, not code buried in the command:
`lane/schema-fingerprint.toml` names the source roots, the version file and the
fixture roots. The default manifest follows CamCraft's project module:

```toml
version = 1
source_roots = ["crates/app/src/project"]
version_file = "crates/app/src/project/file.rs"
fixture_paths = [
  "crates/app/tests",
  "crates/gpu/tests",
  "crates/motion/tests",
  "crates/sim/tests",
  "crates/simview/tests",
  "examples",
]
fixture_markers = [".camproj", "fixture", "legacy", "migrat"]
replay_path = "crates/app/src/project"
```

## Commands

Compare two commits:

```sh
cargo run --release -p schema-fingerprint -- compare \
  --checkout <camcraft> \
  --old <base-ref> \
  --new <head-ref> \
  --format text
```

Replay the last 20 first-parent merge commits that touch the saved-type
sources:

```sh
cargo run --release -p schema-fingerprint -- replay \
  --checkout <camcraft> \
  --ref upstream/main \
  --count 20 \
  --format markdown \
  --output schema-fingerprint-out/replay.md
```

`--format` is `text`, `markdown` or `json`. `--output` writes the same report to
a file. `--allow-findings` makes a run with findings exit 0; without it, findings
exit 1. A usage or read error exits 2.

## What the hash covers

For every top-level `struct` or `enum` that derives `Serialize` or
`Deserialize`, the tool keeps the derive and serde attributes, the type kind and
name, the fields or variants with their types, and the serde field attributes.
It removes comments, visibility, insignificant whitespace and a trailing comma
before `}`, then hashes the normalised text with SHA-256. A rename, added or
removed field or variant, type change, serde attribute change, added type or
removed type changes the hash. A comment or formatting change does not.

The version check reads every `PROJECT_VERSION` and `*_PROJECT_VERSION` `u32`
constant from the manifest's version file. The fixture check looks for changed
files under one of the manifest's fixture roots whose name contains one of the
fixture markers. Both are deliberately simple: the tool flags a change for a
person to judge, it does not decide that a migration is wrong.

The extractor only reads top-level, column-0 items of non-test source files.
A serde derive it cannot read — no item header after it, or a body that is
never closed — is listed in the report's `skipped` field instead of being
dropped silently, so a type the tool cannot see is always visible.

Every finding uses the shared form of CamCraftLabs#34 (`what`, location, `why`,
measured value against limit, source, suggestions with trade-offs, severity and
a stable rule id). The two rules are:

- `SCHEMA-FP-SHAPE-NO-VERSION`: a saved shape changed while every version
  constant stayed the same.
- `SCHEMA-FP-NO-MIGRATION-FIXTURE`: a saved shape changed but no fixture under
  the configured fixture roots changed with it.

Example, rendered by the shared Markdown renderer:

```markdown
- **costly** `SCHEMA-FP-SHAPE-NO-VERSION` Saved type ParamsDto changed shape without a version bump
  - where: `crates/app/src/project/params.rs`, changed: 22fbeab0be3d -> 23513f64928c
  - why: A saved type is the contract between a file and a later build. An old reader can accept a new file and drop a key, or refuse it with a confusing error, because its version check still passes.
  - measured ParamsDto shape hash 23513f64928cb29de244b15cf33e2404de5939f50ee9d64f65fbbb717db0f19f, limit version must change; it stayed COARSE_CAUSE_PROJECT_VERSION=95, CONTOUR_FINISH_PROJECT_VERSION=90, MODEL_GROUP_PROJECT_VERSION=91, PART_IN_SPINDLE_PROJECT_VERSION=86, PREDRILLED_ONLY_PROJECT_VERSION=94, PROJECT_VERSION=88, RETRACT_FEED_PROJECT_VERSION=93, TIP_FORM_PROJECT_VERSION=79, TRUNNION_MOUNT_PROJECT_VERSION=89
  - source: CamCraftLabs#116
  - suggestion: Bump the project version and carry old files through an explicit load migration. (trade-off: Older builds then refuse the new file; the migration code and its test grow.)
  - suggestion: Keep the version only if the change is provably inert, and record that proof with a migration fixture. _(not sure)_ (trade-off: This relies on the default being exactly the old behaviour; a missed key can still load wrong.)
```

## Limits

- The extractor understands the top-level Rust item style used by the project
  module; it is not a full Rust parser. A type moved into another module or
  renamed appears as one removal and one addition.
- The manifest covers the saved project types under `crates/app/src/project`
  only. The cache keys and generator settings the issue names live outside
  that root (CamCraft keeps its carried-body cache under `crates/app/src/rest/`
  and its generators under `crates/app/src/operation/` and `crates/motion/`);
  they are not fingerprinted yet. Adding their source roots to
  `lane/schema-fingerprint.toml` covers them without a code change.
- The shape hash is syntactic. A change only in a referenced type outside the
  manifest roots is not covered until that root is added to the manifest.
- A fixture is recognised by one of the manifest fixture roots and its markers,
  not by reading its contents. A fixture that does not exercise the changed type
  still counts as present; the finding is a prompt for review, not a
  compatibility proof.
- Version constants and fixtures are heuristics. A conditional sub-format step
  can change a non-`PROJECT_VERSION` constant; that still counts as a version
  change, which is the safe direction for this check.

The replay over the last 20 CamCraft merge commits that touch the saved-type
sources is recorded in [schema-fingerprint-replay.md](schema-fingerprint-replay.md).
The CI lane is
[`.github/workflows/ci.yml`](../.github/workflows/ci.yml), the `schema_fingerprint` job (CamCraftLabs#860 folded it from `schema-fingerprint-lane.yml`).
Decision: [docs/decisions/116-schema-fingerprint.md](decisions/116-schema-fingerprint.md).

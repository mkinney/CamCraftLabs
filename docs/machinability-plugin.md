# machinability plugin for SolidCraft

A SolidCraft plugin that rates the open design the way the [machinability tool](machinability.md) does. It gives the same score, verdict, setups, deductions and findings as the CLI, the MCP server and the web page (CamCraftLabs#220). It runs inside SolidCraft, with no AI and no network. Its design decisions are in [decisions/220-machinability-plugin.md](decisions/220-machinability-plugin.md).

## Install

You need SolidCraft 0.60.2 or newer (desktop).

1. Get the release zip `machinability-<version>.zip`. Releases come from `mkinney/solidcraft-machinability` ([machinability-plugin-release.md](machinability-plugin-release.md), CamCraftLabs#222). Until the first release is published, the zip is the `machinability-plugin` artifact of the `machinability-plugin` CI workflow. You can also build it yourself (see **Build** below).
2. In SolidCraft, open **Preferences > Plugins**, choose **Install plugin…** and pick the zip.
3. The confirmation screen lists what the plugin asks for:
   - **Files: the `file` command group.** The plugin uses it for one command: it exports the open design to STEP.
   - **A folder `work`, read and write.** Use **Browse…** to choose an empty folder of your own. Each rating writes `machinability-plugin.step` there, replacing the last one. The plugin writes and reads no other file.
   - **Fuel 100,000,000,000 and memory 128 MiB.** These are SolidCraft's default ceilings, so this asks for no more than any plugin gets.
4. Choose **Install**.

The plugin calls only four SolidCraft commands: `inspect.measure` (the body names), `file.export_step`, `model.faces` (the face names) and `select.set` (selects the faces of a finding).

## Use

- **Rate machinability** in the **Machinability** group of the ribbon's **Inspect** tab (also in the Plugins menu) opens the settings dialog, then rates the open design. The **Machinability** panel docks on the right and shows:
  - **Summary:** score out of 100, setups, material, part (bodies, size and face count), and status.
  - **Deductions from 100:** each rule with its count and the points it takes off.
  - **Findings:** severity, rule, what was found, and the faces.
- **Click a finding** to select its faces in the model. The row also names the faces: by SolidCraft's face name when the face has one (with the body name first when the design has more than one body), else `<body> face <index>` with SolidCraft's face index. `face <n>` (no body) is a face SolidCraft's list did not match, numbered as in the exported STEP.
- **Rate again** (in the panel) rates the design again with the saved settings. **Settings** opens the dialog.
- **After an edit**, the panel says "The design has changed since this rating: press Rate again." The plugin cannot rate on its own when the design changes (see **Limits**).

### Settings

These are the same settings as the web page. 0 means no limit.

| Setting | Default | Meaning |
|---|---|---|
| material | aluminum-6061 | Material of the part; it sets the material factor of the score |
| directions | 6 | Directions a setup may face: six sides (±X, ±Y, ±Z), top only (+Z), or six sides and the 45 degree directions (3+2) |
| tool_min_radius | 1 mm | Smallest end mill radius you have (0 < r ≤ 100 mm) |
| stock_x/y/z | 0 | Stock size. Give all three or none |
| travel_x/y/z | 0 | Machine travel. Give all three or none |

The plugin keeps the settings for the next rating.

## Limits

- **The STEP file must be 1 MiB or smaller.** SolidCraft lets a plugin read at most 1 MiB of a file. A larger design gives SolidCraft's read error. To rate it, export it to STEP and use the CLI or the web page.
- **Time and memory.** A rating is a SolidCraft job, so it may run up to ten minutes. Each rating writes the memory it used to the plugin log (`machinability: N faces, usage {...}`) and to the reply's `usage`. The CI workflow prints that and the time of each test part. The largest test part, three_setups, is far below the 128 MiB and 30 s limits (the PR for CamCraftLabs#220 gives the measured figures). SolidCraft 0.60.2 does not let this plugin read its fuel.
- **No re-rating on change.** SolidCraft runs a `design.changed` listener as read-only, with a small fuel and time budget. A listener cannot export STEP, so it cannot rate. It only marks the panel as out of date.
- **Faces are matched, not passed through.** The plugin reads the STEP file, so it matches its faces to SolidCraft's by kind, area, normal, radius and position. A face with no match is still listed in the row by its STEP face number, but a click cannot select it.
- **Surfaces.** Planes and cylinders are exact. Other surfaces are meshed numerically, as on the web page.
- **One rating at a time.** The STEP file in `work` is replaced on each rating.

## Troubleshooting

| Message | What to do |
|---|---|
| permission denied (`file` group or `work` folder) | Install again and approve the `file` group and a `work` folder. |
| the design has no body to rate | The design is empty or holds only sketches. |
| material 'x': use one of … | Pick a material from the list. |
| stock: give X, Y and Z above 0 and at most 100000 mm, or all three 0 for none | Give all three sizes, or set all to 0 (machine travel likewise). |
| the design has changed since it was rated; rate it again | A body was removed after the rating; press **Rate again**. |
| SolidCraft found none of this finding's faces; its row names them instead | No face of that finding was matched, so read the faces in the row. |

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-tools --version 1.243.0 --locked
crates/machinability-plugin/package.sh target/machinability-plugin/machinability
solidcraft-cli plugin check target/machinability-plugin/machinability
solidcraft-cli plugin test target/machinability-plugin/machinability --require-cases
python3 crates/machinability-plugin/ci/plugin_ci.py zip target/machinability-plugin/machinability target/machinability-plugin/dist
```

`package.sh` builds the component, `plugin.json` and the plugin's own test cases. The CI workflow `.github/workflows/machinability-plugin.yml` also adds one case per test part of `data/machinability/expected.json`, whose expected reply is the CLI's result on the same SolidCraft design. It runs every case through SolidCraft headless, then installs the release zip into a scratch plugins folder and rates a design with it.

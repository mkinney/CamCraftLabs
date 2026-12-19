---
issue: 183
summary: "`camcraft-cli` has a headless render to PNG (MCP tool `render_stock`, checked on CamCraft main 7c5feac7); `collect.sh` (`COLLECT_RENDER=1`, on in record-set.sh) renders the stock after each operation through `cam.call`, `review-card build` pairs each changed operation's PNGs (`pictures.status = image`, optional `pictures.notes` for blank sides, schema stays 1); no renderer of our own"
---

## CamCraftLabs#183 - CamCraft's own render in the review card

Parent: CamCraftLabs#135.

**Checked.** CamCraft `main` at commit `7c5feac7c566e792af29b7924172656c3c1505e3` (2026-12-10), read from a scratch clone and built there.

- `camcraft-cli` has no `render` command: its commands are `script`, `process`, `mcp`, `export-agie-inspection`, `--ui` and `--skill` (`crates/app/src/cli.rs`, `USAGE`).
- It does have a headless render to PNG: the MCP tool `render_stock` (`crates/app/src/mcp/render.rs`, CamCraft #182, commits `3aa724078b` and `3458a7ac18`, 2026-11-08). It renders the program's simulated stock (the post gate's column simulation), painted by deviation class (clean, rest, gouge, unjudged), through CamCraft's CPU rasteriser (`crates/app/src/raster.rs`), with no window and no GPU. Arguments: `width`, `height`, `view` (`iso` or `top`), `toolpath`. The MCP server returns the PNG as an image content block; a job script gets the same answer from `cam.call("render_stock", ...)` with the PNG as base64 under `_png_base64` (`crates/app/src/script/call.rs` calls the same tool table).
- It refuses by name what its simulation does not judge: turning programs, posed (tilted-tool) moves and rotary programs, and a stock with nothing left above its floor.

So the answer of step 1 of the issue is yes, and steps 2 and the second done-means item apply. No renderer of our own was built.

**Decided.**
- `collect.sh` gets an opt-in render step (`COLLECT_RENDER=1`): for each catalog case that posted clean, the same `camcraft-cli` runs `scripts/render.camscript` from the case directory. The job loads the `<case>.camproj` that the case's own `build.camscript` saved, generates it, and renders the stock after each operation by deleting the operations after it, last first (`render_stock` has no operation filter). 640 x 480, `iso`, no toolpath overlay. Each operation's key, its `get_job` entry, and the PNG or the refusal are logged on tagged lines; `collect.sh` decodes them into `<out-dir>/renders/<case path>/<i>.{op,params,png,refused}`, and `error.txt` when the job did not reach its last line.
- `record-set.sh` turns the step on (`RECORD_RENDER=0` turns it off); its cache marker names the render mode.
- `review-card build` reads `renders/` beside each side's outputs on its own (no new flag). For each changed, added or removed catalog program it pairs the operations by key. An operation is changed when its PNG bytes, its refusal or its `get_job` entry differ, or when it is on one side only; each changed operation gets `images/<case>__<n>-<operation>.before.png` and `.after.png`. A side without a picture is a fixed one-pixel PNG in the render's background colour, and the reason goes to `pictures.notes`.
- Card format: `pictures.status` is `image` when the card has a PNG pair; `pictures.files` lists the text plot pairs first, then the PNG pairs; `pictures.notes` is new and optional (left out when empty), so the `schema` stays 1 and cards of earlier builds read the same. The TUI's `v` view keeps the block plots and lists the PNG pairs and notes under them.

**Why.**
- This is CamCraft's own picture, made by the build of the same revision, so the card shows what CamCraft itself computes for the change, as the issue asks.
- The stock after each operation answers "is it right?" for that operation: in the recorded run below, a pocket made 2 mm shallower shows as rest (amber) over the whole pocket floor in the after picture, and the operations before it get no pair.
- A job script instead of an MCP session: the whole render is one `camcraft-cli script` run with a file, as the build itself; an MCP session would need a JSON-RPC conversation driven from the shell.
- A refusal caught by the job still makes `camcraft-cli` exit 1 (its error list keeps it). The job's last line, not the exit status, tells a whole run from a stop.

**Recorded run.** On the commit above (release build, scratch clone, all 19 catalog cases, 37 s for the build and the render of every case): every operation of the ten milling, EDM sinker and probing cases rendered (26 pictures). The eight turning and multi-axis cases got `render_stock`'s own refusal for each operation (23), with the reason named; the refusal case `2d/drill-overfeed` posts nothing and is not rendered. A card over that commit and a local scratch commit that changes only `2d/first-part`'s pocket depth (-5 to -3 mm) got two PNG pairs, `2D Pocket1` and `Drill1` (the stock after the drill includes the pocket), and none for `Face1`.

**Dropped.**
- A renderer of our own: the issue forbids it, and the plots of CamCraftLabs#31 remain the text fallback.
- The `toolpath` overlay: it draws the moves of every operation up to the rendered one, so the changed operation's path is lost among the others; the stock shows its effect.
- The viewport's off-screen capture (CamCraft's `crates/ui/tests/catalog_render.rs`, over `headless_gpu`): it is a test harness of the UI crate that needs a wgpu device, not a `camcraft-cli` command.
- One picture per program instead of per operation: the issue asks for each changed operation, and a whole-program picture hides which operation moved the stock.
- Running the render in CI: CI has no CamCraft build. The stub-CLI test (`crates/review-card/tests/render.rs`) runs the scripts in CI; `tests/render_real.rs` is an opt-in lane over a real build.

**Cost to change.** Another view or size is one argument line in `scripts/render.camscript`. If CamCraft gives `render_stock` an operation filter or a `render` CLI command, only the job script and the decode step in `collect.sh` change; the `renders/` layout and the card stay. Turning and multi-axis pictures need `render_stock` to simulate them; nothing here changes when it does.

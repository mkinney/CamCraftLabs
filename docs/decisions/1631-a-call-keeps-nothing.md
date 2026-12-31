---
issue: 1631
summary: "The call of a script or an agent keeps nothing and uses only the settings it gives; it is known by the fields that SolidCraft's dialog always sends; a run rates only a STEP file with its own stamp"
---

## CamCraftLabs#1631 - A call keeps nothing

**Decided.** In Machinability and Moldability:

- The call of a program writes no user storage, no panel and no panel file (CamCraftLabs#1632). It uses the
  settings that it gives, the design's intent and the defaults, not the user's saved settings.
- A run is a program's when its parameters leave out a field that SolidCraft's dialog of the entry always
  sends (`crates/plugin-panel/src/call.rs`, `src/call.rs` of each plugin). A test holds the lists to the manifest.
- Each export asks for SolidCraft's stamp. A file whose length or design hash is not that of the export's
  reply is another run's: the run waits, exports again, at most 20 times, and then fails with the reason.
- A new design takes over the panel file of the one that it pushes out of the 8 kept ratings. The user-storage
  record `ratings` has the names in `files`; a record without it reads as before.
- `tools/solidcraft-cli/pin.env` has a sixth line, the sum of the Windows download, for the CI job that rates
  40 times on macOS and Windows.

**Why.** SolidCraft publishes a plugin's user storage after the run, and refuses it when the file changed since
the run read it, also for another key (its `docs/plugins.md`, "Per-user settings", v0.77.0). Every rating wrote
its result there, so of runs at the same time only one ended well. The stamp is a matter of safety: all runs
share one file name, and without it a run could rate the part of another design and call it its own.

**Dropped.** Trying a lost save again inside the plugin: SolidCraft saves after the plugin has ended, so the plugin
never sees the refusal. A STEP file name for each run: a plugin cannot delete a file, so they would pile up,
which is CamCraftLabs#1632. A new field that says "I am a script": the calls that exist would still fail.
Emptying the old panel files: a plugin cannot list the work folder, so it does not know their names.

**Cost to change.** A field that is added to a dialog goes into the list of `src/call.rs`; the test says so.
When SolidCraft tells a plugin who runs an entry, that takes the place of the lists.

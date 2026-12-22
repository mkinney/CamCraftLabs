---
issue: 989
summary: "Make Parametric: Tidy history, a preview then Apply tidy in one undo step; default names (`<Kind><n>`) become `<body>, <word> <n>` from the body a step makes or changes, given names stay; one folder per run of two or more steps of one body when the design has two or more bodies, existing folders kept, nothing reordered; warnings explained, never fixed; the plan is kept with a signature of the timeline and refused when it changed; Apply fails, and SolidCraft takes it back, when a body's volume or box moves; at most 230 steps read and 230 writes per run; no new dependency"
---

## CamCraftLabs#989 - Make Parametric: Tidy history

**Decided.** Two new entries and panel buttons. **Tidy history** (`tidy`) reads the design
(`document.inspect` with the summary timeline and the bodies; `timeline.inspect` for each step that
is not a sketch) and shows the plan in a new panel table: new names, new folders and the warnings.
It changes nothing in the design and keeps the plan in the plugin's user storage, with the
design's id and a signature of its timeline (each step's id, name and type, each folder's id,
name and steps). **Apply tidy** (`tidy_apply`) applies the kept plan when the signature still
matches, with `timeline.rename` and `timeline.group`, in one plugin run, which is one undo step.
It measures every body before and after (`document.inspect` with `measure`); a changed body
count, name, volume (relative 1e-9) or box (1e-6 mm) fails the run, so SolidCraft takes it back.

- **Which name is a default name:** letters then digits, where the letters are the step's type
  without `Feature` (`Extrude7` for `ExtrudeFeature`), or its start or end (`Plane1` for
  `ConstructionPlane`). SolidCraft names steps this way (`unique_name` of its document,
  v0.68.0). Every other name is the user's and stays.
- **The body of a step:** the body it made (`bodies[].feature`), else the first body its
  definition names (`body`, `target`, `targets`, `target_bodies`, `bodies`, `tool_bodies`,
  `body_names`); a sketch takes the body of the step that uses it. A set-up step with none
  (sketch, plane, axis, point) takes the next step's body; any other step the previous one's.
- **The new name:** `<body>, <word> <n>`, where the word is the type in words ("rectangular
  pattern"), or "cut" for a cutting extrude or revolve, and `n` counts the steps of that body
  and word in timeline order. A name another step has, in any letter case, takes the next
  number.
- **Folders:** one per run of two or more steps of one body that follow each other at the top
  level; a step in a folder, after the marker or of a linked or imported part ends a run. A
  body's second run is "<body> (2)". A one-body design gets no folder (one folder of everything
  helps nobody).
- **Warnings:** listed with the step. SolidCraft's "the joined piece doesn't touch `X`" gets
  advice in our words: make the piece a body of its own, or move it until it touches. Nothing
  is changed for a warning.
- **Limits:** a preview reads at most 230 steps and an Apply makes at most 230 renames and
  folders, so a run stays below SolidCraft's 256 host calls. A larger design is refused with the
  count. The kept plan is at most 24 KiB, inside the 64 KiB of user storage with the scan's
  record.

**Why.** The issue asks for names, folders and explained warnings in one click, with a preview,
one undo, no change of geometry, and existing folders and given names kept. Keeping the plan
between the two runs lets each stay within the call limit: a design of 117 steps needs 117
reads and up to 126 writes, more than one run may make. The signature refuses a plan for a
history that changed after the preview. The body check is the issue's "the plugin checks it".

**Dropped.** One entry that reads and writes in the same run: over the call limit at about 120
steps. Moving steps to make longer runs: the issue says never reorder in this version. Changing
a joined piece into its own body: the issue says only offer. Folders per browser group of
bodies: `document.inspect` gives no browser groups, so a body is the unit.

**Cost to change.** The plan and the checks are plain Rust (`tidy.rs`, `tidy_check.rs`) with
native tests; a new rule for names or folders changes those and their tests. The kept record is
the plugin's own, so its format can change in any release (an old record fails the signature
and asks for a new preview).

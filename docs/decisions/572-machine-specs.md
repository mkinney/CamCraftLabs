---
issue: 572
summary: "machinability takes the limits of a picked machine from its machine file in `machines/` when the travel there is a manual fact with a page (today the Tormach 770MX): the travel wins over a typed one, MACH-TRAVEL and MACH-NEAR-TRAVEL cite the fact, a new note MACH-SPINDLE-SPEED checks the smallest tool's rpm against the top spindle speed; read with `toml` 0.8 (already in the workspace); taper and tool limits are not in the files and are not checked"
---

## CamCraftLabs#572 - Machinability takes machine limits from the machine spec facts

**Decided.** A machine has specs when its machine file in `machines/` gives the X, Y and Z travel as manual facts (`basis = "manual"` with a page in `[sources]`); today only the Tormach 770MX. machinability reads those files (built in) with `toml` 0.8, takes the travel and the spindle speed range of a picked machine with the page of each, and:

- the picked machine's travel always wins over a typed one, so a cited page belongs to the number checked;
- MACH-TRAVEL and MACH-NEAR-TRAVEL name the travel fact and its source in their reason; MACH-TRAVEL, our own rule with no book, takes the fact as its source; MACH-NEAR-TRAVEL keeps its books;
- a new own rule MACH-SPINDLE-SPEED (note) compares the rpm that the smallest tool needs for the material's catalogue starting surface speed (`freeform.json`) with the top spindle speed, and cites the manual page;
- the SolidCraft dialog lists machines with specs first, marked; the CLI marks them `[specs]`, and the JSON list and MCP `list_machines` add `has_specs` and `specs`.

Without a pick (or with a typed travel) the rating is unchanged.

**Why.** The issue asks for limits from the machine facts with their source page. The machine files are the facts in this repository that carry a manual page for each value, and nc-sim already reads them. `toml` (MIT OR Apache-2.0) is not new to the workspace: nc-sim and nc-lint use the same version. Copying the numbers into JSON would make a second copy that can drift from the facts.

**Dropped.** Depending on the nc-sim crate for its reader: it would pull ncfacts and nc-lint into the WebAssembly builds of the page and the plugins. Checks for spindle taper, longest tool and largest tool diameter: no machine file has a fact for them, so they are listed as missing and not guessed. A check of the lowest spindle speed: the settings name no largest tool to check it against. Severity costly for MACH-SPINDLE-SPEED: a slower spindle makes the cut slower, it does not stop it.

**Cost to change.** A new machine with specs is a new machine file with manual sources plus one line in `specs::FILES`. A taper or tool limit needs the fact in the machine file first (and nc-sim's reader then allows the new key), then a check in `specs.rs`.

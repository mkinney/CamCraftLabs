# nc2sc G-code Importer for SolidCraft

A SolidCraft plugin that opens a 3-axis milling program (`.nc`, `.tap`, `.ngc`) as the part that it
cuts. You have an old program and no model, or you want to see what a program makes before you run
it again. Open the file, choose the control, and you get the machined part, the toolpath and a list
of what is wrong in the program.

**It is not a safety check.** A program with no finding can still be wrong. Check every program with
the control's own graphics and an air cut before you cut a part.

It runs inside SolidCraft's plugin sandbox, needs no account, asks for no permission and sends
nothing over the network.

![A machined plate with pockets, holes and engraved text, opened from the G-code program that cuts it](docs/cover.png)

This repository holds only the release: the workflow that builds the plugin from
[nc2sc](https://github.com/mkinney/nc2sc) at the commit named in `source.toml`, tests it with
SolidCraft headless and publishes it, plus this README, the changelog and the license. The code
(`plugin/`) is in nc2sc. The release tools are in
[CamCraftLabs](https://github.com/mkinney/CamCraftLabs).

## Three steps

1. **Open.** Use **File > Open** and pick a `.nc`, `.tap` or `.ngc` file.
2. **Choose the control.** There is no default, because the same G-code can cut differently on
   another control. Give the stock size and the tools if you know them.
3. **Read the report.** The errors come first, each with its line where it has one. Then look at the
   part and the toolpath.

![A bracket with a pocket, a bore and four holes, opened from its program, with the loose stock corners beside it](docs/images/01-program-as-part.png)

The part is what the tools leave of the stock. Loose pieces, such as the corners here, stay in view.

![The toolpath of a part with 26 operations and a list of the tools with their colours](docs/images/02-toolpath-by-tool.png)

The toolpath, coloured by tool. The rapid moves are hidden in this picture.

![A part with a rapid move through the stock in red, and the report's message for line 15](docs/images/03-fault-and-message.png)

A program with errors is opened too, so that you can see where it goes wrong.

The four pictures are renders of designs that the plugin made, with a caption added. They are not
pictures of SolidCraft's window.

## Install

You need SolidCraft 0.77.0 or later (the release names its own minimum in `plugin.json`).

1. In SolidCraft open **Preferences > Plugins**.
2. Choose **Install from URL…** and paste `mkinney/solidcraft-nc2sc`.
   To pin a version, add its tag: `mkinney/solidcraft-nc2sc@v0.3.0`.
3. Choose **Review package**. SolidCraft downloads the release's one `.zip`, checks it against the
   SHA-256 that GitHub lists for it, and shows what the plugin asks for. This one asks for no
   command group and no folder: it reads only the file that you open, and hands SolidCraft one
   design.
4. Choose **Install**. From then on **File > Open** takes `.nc`, `.tap` and `.ngc` files.

Or download `nc2sc-<version>.zip` from the
[latest release](https://github.com/mkinney/solidcraft-nc2sc/releases/latest) (do not unzip it) and
use **Install plugin…** on the same page. The Mac App Store build of SolidCraft installs only this
way, from the `.zip`.

## What it asks

| Field | |
|---|---|
| Control | Required. FANUC (ISO), Haas, LinuxCNC, Tormach PathPilot, Centroid CNC12, Grbl, grblHAL, Mach3, Mach4, Mazak EIA/ISO, Okuma OSP or SINUMERIK. |
| Unit before G20 or G21 | Used only when the program moves before it gives its unit. "Not known" reads mm and reports an error. |
| Stock in mm | `X,Y,Z` is a block of that size, with X0 Y0 at its centre and Z0 on its top. `xmin,ymin,zmin,xmax,ymax,zmax` gives its corners. Empty: a guess from the toolpath, and the report says so. |
| Tools | Those that the program does not describe, with `;` between them: `T2 flat 6; T3 ball 10`. nc2sc reads the tool comments that CamCraft writes; for most other programs, type the tools here. Put `units mm;` or `units inch;` first to say their unit. A tool with no shape cuts nothing, and that is an error. |
| Drill and spot drill angle | 118 and 90 degrees, used only for a plain drill whose comment gives no angle. The report lists each such tool. 0 assumes nothing. |
| Grid cell | 0.1 mm. A smaller cell shows more detail and takes longer. For a large stock it is made larger, and the report says so. |

## What you get

- **The machined part** as one mesh body.
- **The toolpath** as sketches, coloured by tool, with rapid moves in red. There are ten colours, so
  an eleventh tool gets the first colour again. The names of the sketches tell them apart.
- **A timeline group for each operation.**
- **An import report** with what nc2sc found wrong and what it assumed, for example a rapid move that
  cuts stock, a code that it does not follow, a missing unit or a guessed stock. Its last item says
  that this is not a safety check.

## Limits

- 3-axis milling with a vertical tool only: no lathe, no 4th or 5th axis, no undercuts.
- The part is a mesh. It has no features or sketches that you can edit.
- Macro variables with `+ - * /` and brackets are run for LinuxCNC, PathPilot, FANUC, Haas and Centroid
  only. IF, WHILE, GOTO and functions such as SQRT are run on FANUC and Haas, and G65 on FANUC, Haas
  and Centroid when the macro is in the same program; then only the lines that the run comes to are
  checked. Each other use of a variable, of these statements, probing, and calls to a program in
  another file are errors.
- A call with `/` that sets a variable is run as with the block delete switch off, with a warning. A
  use of that variable later, in a line without `/`, is an error: with the switch on it has another
  value. What else such a call changes with the switch on is not checked.
- For Okuma OSP no fixed cycles are read yet, for SINUMERIK only a first part of the language, and for
  Mazak only EIA/ISO programs. A program for a control that is not in the list may give errors or be
  read wrongly.
- The holder, the vise and the clamps, the machine's travel, and the size of a feed or a speed are not
  checked, apart from a shank or a holder that you describe in **Tools**.
- A guessed stock contains the whole toolpath, so rapid moves beside the real stock can show as
  errors, and it hides that the real stock is larger. Give the stock when you know it.
- A program over 16 MiB is refused with a message. After 1,000,000 moves the program is cut short, and
  that is the first line of the report.
- For a very long program the design shows a coarser part and fewer points of the path, so that
  SolidCraft can open it. The report says so, and the checks use every move.
- A long program can take a minute or more. **Cancel** works during the cut too. A cut that would take
  hours ends with an error that says so.
- An M code that nc2sc does not know, such as one that the builder of your machine added, is an error,
  also in a right program: look it up in the manual of the machine.
- A rapid in two or more axes is also looked at as if each axis ran at the same rate. A machine with
  other rates takes another way.

The full list is in
[nc2sc's README](https://github.com/mkinney/nc2sc#what-the-converter-does-not-do-not-bugs).

## Report a problem

[Open an issue](https://github.com/mkinney/solidcraft-nc2sc/issues/new/choose) with a small program
that you wrote by hand. Please never attach G-code made by Autodesk Fusion, HSMWorks or Inventor CAM,
a `.cps` post file or a probing macro: this project may not read them
([why, and what is good to attach](https://github.com/mkinney/nc2sc/blob/main/docs/REPORTING.md)).

## Updates

The plugin names this repository in `updates.github`. SolidCraft shows **Update to x.y.z** on the
plugin's card in **Preferences > Plugins** when a newer stable release is out (unless you turned
update checks off). **Remove** on the same card removes the plugin. The designs that it made stay as
they are.

## About

nc2sc is part of the CamCraft Labs work around [CamCraft](https://github.com/NeoTech/Camcraft), the
open-source CAM program. It runs in [SolidCraft](https://solidcraft.io/)
([GitHub: tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft)), the CAD program.
This plugin is independent: it is not made, reviewed or endorsed by SolidCraft's makers, Tangency
Labs. The same converter runs in your browser on the
[nc2sc web page](https://labs.craftydevs.org/nc2sc/), with nothing uploaded.

## Releasing (maintainers)

Each change to this repository's files is made in CamCraftLabs (`release/solidcraft-nc2sc/`) and
reviewed there; nothing is pushed to `main` here by hand. The steps are in CamCraftLabs'
`docs/nc2sc-plugin-release.md`.

## License

Apache-2.0, the same as nc2sc and CamCraftLabs. See `LICENSE`.

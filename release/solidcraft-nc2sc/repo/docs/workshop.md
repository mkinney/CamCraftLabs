# nc2sc G-code Importer

You have an old `.nc` file and no model. nc2sc opens the program in SolidCraft as the part that it
cuts, so you can see what the program makes before you run it again. It reads 3-axis milling
programs. Once installed, use **File > Open** and pick a `.nc`, `.tap` or `.ngc` file.

![A machined plate with pockets, holes and engraved text, opened from the G-code program that cuts it](docs/cover.png)

## The program as a part

Choose the control that the program is for, because the same G-code can cut differently on another
control. Give the stock size, or leave it empty: nc2sc then guesses it from the toolpath and says so.
What the tools leave of the stock becomes one mesh body. It has no editable features.

![A bracket with a pocket, a bore and four holes, opened from its program, with the loose stock corners beside it](docs/images/01-program-as-part.png)

## The toolpath by tool

The toolpath comes in as sketches, coloured by tool (the ten colours repeat after ten tools), with
rapid moves in red. Each operation has its own group in the timeline, so you can hide what you do
not want to see. nc2sc reads the tool comments that CamCraft writes. For most other programs, type
the tools into the dialog, for example `T2 flat 6; T3 ball 10`.

![The toolpath of a part with 26 operations and a list of the tools with their colours](docs/images/02-toolpath-by-tool.png)

## Errors, with their line

A program with errors still opens, so you can see where it goes wrong. The import report lists what
nc2sc found, with the line: a rapid move that cuts stock, a tool with no shape, a missing unit, a
code that it does not follow. It also lists what it assumed. **It is not a safety check.** A program
with no finding can still be wrong: check it with the control's own graphics and an air cut.

![A part with a rapid move through the stock in red, and the report's message for line 15](docs/images/03-fault-and-message.png)

## Install

You need SolidCraft 0.67.0 or later on the desktop. Use **Open in SolidCraft** on this page, or in
SolidCraft open **Preferences > Plugins > Install from URL…** and paste
`mkinney/solidcraft-nc2sc`. It asks for no permission at all: no command group, no folder and no
network, and it needs no account. It reads only the file that you open.

## More

- The full manual, with the controls it knows and every limit: the
  [README](https://github.com/mkinney/solidcraft-nc2sc#readme).
- The other CamCraft Labs plugins:
  [Machinability](https://github.com/mkinney/solidcraft-machinability) rates a part for 3-axis
  milling, [Moldability](https://github.com/mkinney/solidcraft-moldability) checks it for molding
  and casting, and [Make Parametric](https://github.com/mkinney/solidcraft-make-parametric) turns a
  design's fixed numbers into named parameters.
- Questions, bugs and ideas:
  [open an issue](https://github.com/mkinney/solidcraft-nc2sc/issues/new/choose).

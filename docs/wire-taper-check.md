# Wire EDM taper check

A wire EDM control accepts a larger taper than the machine can cut. A ROBOFIL control takes 45 deg; a ROBOFIL 240 as delivered cuts under 10 deg. `nc-lint lint` and the [nc-lint web page](nclint-web.md) compare the largest taper angle of a program with the limit of your machine (CamCraftLabs#1086).

## What you give

| Input | Command line | Example |
|---|---|---|
| Machine | `--machine <id>` | `robofil-240`; `nc-lint --list-machines` shows them all |
| Part thickness | `--thickness <length>` | `40mm`, `1.5in`, or a number in the unit of the machine's file |
| Guides, nozzle or kit fitted | `--setup <text>` | `standard` (the machine as delivered), or the first words of a setup in the list, such as `13 mm` |

```sh
nc-lint --list-machines
nc-lint lint --control charmilles-wedm --machine robofil-240 --thickness 50mm --setup standard part.nc
```

All three are needed. With one missing, the check is skipped and a note says which. Nothing is guessed. On the web page the three fields show when a wire EDM control is picked.

## What it says

| Result | Meaning | Exit code |
|---|---|---|
| `error[WIRE-TAPER]` | The angle is over the limit. The message has the limit, the document and the page. | 1 |
| `warning[WIRE-TAPER]` | You asked for the check, and it could not be completed. The message says why. | 0 |
| `note[WIRE-TAPER]` | The check was skipped, because an input is missing. | 0 |
| a line on stderr | The largest angle is within the limit, with its page, or the program has no taper word. | 0 |

**A warning is not a pass.** You get one when:

- no source gives a limit for the model, the setup or the thickness (the Sodick AQ400L, AQ600L and AD360L always, because no source gives their U travel);
- no source says how a program of that machine gives the angle (every machine without `taper_word` in its file: Mitsubishi, FANUC, AgieCharmilles CUT, Agiecut, the large Sodick models and the ROBOFIL F models);
- the angle is a variable, an expression or a macro argument;
- the angle has no decimal point, its scale is not known, and it would be over the limit as whole degrees;
- the upper guide moves on its own (U and V words, `G74`, `G141` and `G142` on a Sodick, `G32` on a ROBOFIL 190 to 510P);
- an arc has a different centre on the upper and lower surface (`K` and `L` with `G02` or `G03`, on a ROBOFIL that gives its angle with `T` and on the FI X40);
- the program cuts the attachment of a slug with `G48` or `G49` on a ROBOFIL 190 to 510P. These lean the wire (NC manual 205 952 110, parts 2 and 3, PDF pp. 120 and 122), and no source here says how the program gives that angle;
- the program has a taper with `G29` or `G30` on a ROBOFIL 190 to 510P. These tilt the wire more in a corner than the programmed angle (NC manual 205 952 110, part 2, p. 7.2.9);
- the part is thicker than the machine takes.

## How the limit is found

1. The angle of the setup that you gave, from [`machines/wire-edm/`](../machines/wire-edm). When the source gives an angle at a part height, it holds for parts up to that height. A Mitsubishi MV1200R has 15 deg at 200 mm and 30 deg at 87 mm, so an 88 mm part has the 15 deg.
2. On the Sodick models with a formula, atan(U travel each way / (thickness + 0.800 in)) too. The smaller of the two is the limit.

## What it does not see

- **Corners.** It compares the programmed angle. Except for the `G29` and `G30` warning, it does not work out how far the wire leans in a corner.
- **Other files.** A subprogram or a Q routine in a file of its own is not read.
- **Tapers that are switched off.** Every angle word counts, also one that the control would not use.

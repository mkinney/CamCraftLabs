# LABS-TP1 - support test part: setup sheet

One standard part for every machine (CamCraftLabs#105): three operations with one
end mill, about one to two minutes of cutting. Generated from CamCraft commit
`bd18d80c2221` by `support/testpart/make.py`; the post file hashes are the ones
`data/support/posts.toml` pins.

## Stock, tool, setup

- Stock: 2 x 1.5 x 0.375 in / 50.8 x 38.1 x 9.525 mm nominal; at least 1.8 x 1.3 x 0.375 in. Aluminium 6061.
- **G54 at the stock's front-left top corner.** A larger stock only leaves more
  material beyond +X/+Y; the part is cut with its margins from that corner.
- Tool **T31**: 0.25 in / 6.35 mm 3-flute carbide end mill. A machine whose table has no T31 moves the tool to T31 or renumbers the program.
- Speeds and feeds of the first real run (CamCraftLabs#107): 9500 rpm, F34 in/min (863.6 mm/min), plunge half of it.
- The post writes `G30` before each tool change: set G30 to a safe height above the
  stock before the first run, or the change moves Z to the stored G30 position.

## The four measurements

Measure with calipers (a depth gauge for the bore). A report gives its tier from the
bands below without extra judgment: every measurement in its band proposes Gold, any
out of band proposes Silver and the deviations are listed.

| # | Measurement | Nominal | Band | How |
|---|---|---|---|---|
| 1 | length X | 1.250 in / 31.750 mm | +/-0.005 in / +/-0.127 mm | the pad's length, calipers across the two cut sides (X) |
| 2 | width Y | 0.750 in / 19.050 mm | +/-0.005 in / +/-0.127 mm | the pad's width, calipers across the two cut sides (Y) |
| 3 | bore diameter | 0.375 in / 9.525 mm | +/-0.005 in / +/-0.127 mm | the bore's diameter, calipers in the bore |
| 4 | bore depth | 0.100 in / 2.540 mm | +/-0.005 in / +/-0.127 mm | the faced top to the bore floor, depth gauge or calipers |

The part: face 0.010 in; outside profile 1.250 x 0.750 in (R0.125 corners) 0.100 in deep from the faced top; one helical bore 0.375 in diameter, 0.100 in deep from the faced top.

## The programs of this run

| Post | Program | Units | Status |
|---|---|---|---|
| Fanuc | fanuc.nc | inch | posted |
| Haas | haas.nc | inch | posted |
| Siemens 840D | siemens-840d.nc | inch | posted |
| Siemens 810M | siemens-810m.nc | mm | posted |
| Heidenhain | heidenhain.nc | mm | posted |
| Mazak | mazak.nc | inch | posted |
| Tormach PathPilot | tormach-pathpilot.nc | inch | posted |
| grblHAL | grblhal.nc | inch | posted |
| TinyG | tinyg.nc | inch | posted |
| LinuxCNC | linuxcnc.nc | inch | posted |
| Grbl 1.1 | grbl-1-1.nc | inch | posted |
| FluidNC | fluidnc.nc | inch | posted |
| Doosan DNM | doosan-dnm.nc | inch | posted |
| Makera Carvera | makera-carvera.nc | mm | posted |
| Mach4 | mach4.nc | inch | posted |
| RichAuto DSP A11 | richauto-dsp-a11.nc | mm | posted |
| Mach3 | mach3.nc | inch | posted |
| Centroid CNC12 Mill | centroid-cnc12-mill.nc | inch | posted |
| Heidenhain Klartext | - | mm | refused: post: post engine: post script: [script message] Error: Heidenhain Klartext: unsupported or missing controller profile; select iTNC 530 NC 340490-03 (user.cps:31:9)     at refuse (user.cps:31:9)     at onOpen (user.cps:75:11)     at <main> (unknown at :1:7) (nothing was written to heidenhain-klartex |
| Fanuc Lathe | - | inch | refused: post: Face: a Face operation would be posted on the work spindle - a lathe post turns the work at the tool's speed while the cutter stands still, so nothing is milled; cut it as C-axis live tooling (a rotary operation), or move it to a setup that posts through a mill post, or suppress the operation  |
| Haas Lathe | - | inch | refused: post: Face: a Face operation would be posted on the work spindle - a lathe post turns the work at the tool's speed while the cutter stands still, so nothing is milled; cut it as C-axis live tooling (a rotary operation), or move it to a setup that posts through a mill post, or suppress the operation  |
| Tormach PathPilot Lathe | - | inch | refused: post: Face: a Face operation would be posted on the work spindle - a lathe post turns the work at the tool's speed while the cutter stands still, so nothing is milled; cut it as C-axis live tooling (a rotary operation), or move it to a setup that posts through a mill post, or suppress the operation  |
| Siemens Sinumerik Lathe | - | inch | refused: post: Face: a Face operation would be posted on the work spindle - a lathe post turns the work at the tool's speed while the cutter stands still, so nothing is milled; cut it as C-axis live tooling (a rotary operation), or move it to a setup that posts through a mill post, or suppress the operation  |
| Centroid CNC12 Lathe | - | inch | refused: post: Face: a Face operation would be posted on the work spindle - a lathe post turns the work at the tool's speed while the cutter stands still, so nothing is milled; cut it as C-axis live tooling (a rotary operation), or move it to a setup that posts through a mill post, or suppress the operation  |
| Doosan Puma Lathe | - | inch | refused: post: Face: a Face operation would be posted on the work spindle - a lathe post turns the work at the tool's speed while the cutter stands still, so nothing is milled; cut it as C-axis live tooling (a rotary operation), or move it to a setup that posts through a mill post, or suppress the operation  |
| Tormach PathPilot Plasma | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post Tormach PathPilot Plasma does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to tormach-pathpilot-plasma. |
| Generic ISO Wire EDM | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post Generic ISO Wire EDM does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to generic-iso-wire-edm.nc) |
| Sodick Wire EDM (Mark 21) | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post Sodick Wire EDM (Mark 21) does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to sodick-wire-edm-mark-21. |
| Sodick Wire EDM (LN2W) | - | mm | refused: post: post blocked - the setup (Face, Profile, Bore): post Sodick Wire EDM (LN2W) does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to sodick-wire-edm-ln2w.nc) |
| Agie Wire EDM (AgieVision) | - | mm | refused: post: post blocked - the setup (Face, Profile, Bore): post Agie Wire EDM (AgieVision) does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to agie-wire-edm-agievisio |
| G-EDM Wire EDM | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post G-EDM Wire EDM does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to g-edm-wire-edm.nc) |
| Brother HS Wire EDM | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post Brother HS Wire EDM does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to brother-hs-wire-edm.nc) |
| Sinker EDM (ISO) | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post Sinker EDM (ISO) does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to sinker-edm-iso.nc) |
| Grbl 1.1 Laser | - | inch | refused: post: post blocked - the setup (Face, Profile, Bore): post Grbl 1.1 Laser does not serve no machine, a milling machine - it would write a program that machine cannot run; give the setup a post that serves milling, or suppress its operations (nothing was written to grbl-1-1-laser.nc) |

## Report it

Cut the part, measure the four numbers, and send them:

```
/report <post> <machine> <x> <y> <bore> <depth> [notes]
```

in Discord, or use the four-field form on the Labs evaluation page. The report fills
the form fields it can know (post file hash, CamCraft release, evidence, the proposed
tier); you add the NC software version and tick the box. A person accepts each report:
the accepted row goes into the support record through `support/intake.py` in a pull
request.

**A tier is not a safety certificate.** Check every program in a simulator and with an
air cut before you cut a part. If the output of a post is unsafe, file a bug on
NeoTech/Camcraft first and say so in the report's first line.

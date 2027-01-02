//! The texts of the look at the rigid shell of a silicone mold (shell.rs, shell_cli.rs;
//! CamCraftLabs#961). Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // A half is one rigid piece of the shell round the silicone. `{file}` and `{other}` are file
    // names; `{pull}` is a direction such as `+Z`; `{faces}` is a list such as `F3, F7`.
    ("cli.shell.free", "{file}: comes off along {pull}"),
    ("cli.shell.free_chosen", "{file}: comes off along {pull} (no --pull was given for it, so this is the best of X, Y and Z)"),
    ("cli.shell.held", "{file}: something is in its way along {pull}, see below"),
    ("cli.shell.held_chosen", "{file}: something is in its way along X, Y and Z, the least along {pull}, see below. Give it another way with --pull"),
    ("cli.shell.limits", "Each half moves in a straight line, in the order in which the halves are given; a half that is off is in nobody's way. Less than {touch} mm in the way is not told from the mesh of a round face, so it is not reported. No source gives a draft for the shell, or an undercut that the silicone lets go, so no limit is applied to them."),
    ("cli.shell.pull", "--pull belongs after the --shell that it is for, once for each"),
    ("cli.shell.straight", "    {pct} % of its surface on the silicone has less than {least} degree of draft"),
    ("cli.shell.straight_faces", "    {pct} % of its surface on the silicone has less than {least} degree of draft: {faces}. The half rubs along these faces until it is off, and catches on one that leans the wrong way"),
    ("cli.shell.usage", "  mold shell --silicone FILE [--silicone FILE]... --shell FILE [--pull DIR]
             [--shell FILE [--pull DIR]]... [--format text|json]
      Whether the rigid shell round a silicone mold (the mother mold) comes off: what is in the
      way of each half (RESIN-SHELL), and which of its faces have no draft. Each body is a file
      of its own, all in the same coordinates. Give the halves in the order in which they come
      off. --pull is the way off of the half before it (+z, -x or X,Y,Z); without it the best
      of X, Y and Z is taken."),
    ("shell.apart", "mold shell: {file} does not lie on the silicone. The files do not have the same coordinates, or there is a gap between the two"),
    ("shell.limit", "nothing in the way; up to {touch} mm is not reported"),
    ("shell.measure", "{depth} mm in the way, measured to the side"),
    ("shell.not_closed", "mold shell: the mesh of {file} is not one closed surface, so nothing can be measured on it. Repair the body and save it again"),
    ("shell.rigid.extra", "Both are rigid, so this half does not come off this way while the other one is in place."),
    // Follows the title of the rule and a colon; `{other}` is another half of the shell.
    ("shell.rigid.what", "{other}, which comes off later, is in the way of this half along {pull}"),
    ("shell.soft.extra", "The silicone must give way to the side by that much before this half comes off."),
    // Follows the title of the rule and a colon; `{other}` is a piece of silicone.
    ("shell.soft.what", "the silicone {other} is in the way of this half along {pull}"),
];

//! The texts of the demolding stretch of silicone molds (stretch.rs, stretch_cli.rs;
//! CamCraftLabs#961). Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{out}` is a direction (`-Z`), `{silicone}` the name of a material (in `stretch.stress.*`
    // also `stretch.layer.*`), `{source}` its data sheet and page, `cli.stretch.typed` or
    // `stretch.source.none`. `{layer}` is one of `cli.stretch.layer.*`, `{face}` and `{backing}`
    // one of `stretch.limit`, `.over` or `.missing*`, `{sets}` one of `stretch.sets.*`, `{share}`
    // the stretch as a share of the elongation at break, with no verdict in it. Options
    // (`--backing`), psi, MPa and pli stay as they are.
    ("cli.stretch.backing_alone", "--backing: give the face coat too (--silicone or --elongation); for a mold of one silicone give --silicone alone"),
    ("cli.stretch.elongation", "--elongation: a number of per cent above 0"),
    ("cli.stretch.layer.backing", "backing"),
    ("cli.stretch.layer.face", "face coat"),
    ("cli.stretch.layer.one", "silicone"),
    ("cli.stretch.limits", "The shape alone is checked, for a mold in one piece that is not cut open and comes straight off, level all round. For such a mold the stretch is the least one: a hook on one side, a sharp edge or friction asks for more. A mold that is peeled off over one side first can need less, above all over a thin flange. The per cent is the mean stretch of the innermost loop of silicone, the one that lies on the part: at a corner, at an edge and where the silicone rubs on the part it is more in that place. The thickness of the silicone is left out. The inner surface must reach the same length whatever the wall, so the per cent holds there; but a thick block needs far more force than a thin skin, and may not open by hand at all. The way out must be square to the face at the opening, to about half a degree: on a face that leans clearly more, and on a round end or an edge, the stretch is not measured and no number is given. An undercut under 0.4 mm deep may not be seen. Elongation at break is where a smooth test strip tears when it is pulled one way, not a safe stretch; no source gives a margin, so none is added. A mold with a nick or a sharp inside corner tears at far less: that is what the tear strength of the data sheet is about, and it is shown as it is, with no verdict. The stress at 100 % stretch is the maker's, also from a strip pulled one way; it is never scaled to another stretch."),
    ("cli.stretch.line", "{layer}: {silicone}"),
    ("cli.stretch.line.tear", "{layer}: {silicone}; tear strength (die B) {pli} pli ({source})"),
    ("cli.stretch.positive", "{option}: a number above 0"),
    ("cli.stretch.silicone", "silicone {id}: not a silicone of materials.json (one of {list}); for another one type its elongation at break (--elongation, or --backing-elongation for a backing)"),
    ("cli.stretch.summary", "{file}: out of a one-piece silicone mold along {out}: {n} undercut(s) round the outside, stretch at least {pct} % to come straight off"),
    ("cli.stretch.summary.unsquare", "{file}: the stretch is not measured along {out}: the part has no flat face at the opening for the way out to be square to"),
    ("cli.stretch.typed", "your value"),
    ("cli.stretch.usage", "  mold stretch <part.step|part.solidcraft|part.sc|part.json> [--out -z|+x|..|X,Y,Z]
               [--silicone ID] [--elongation PCT] [--modulus PSI]
               [--backing ID] [--backing-elongation PCT] [--backing-modulus PSI]
               [--format text|json]
      Finds how far a one-piece silicone mold must stretch to come straight off the part
      (RESIN-STRETCH).
      --out is the way the part leaves, through the opening (default -z: the master stood on
      the board). Each undercut round the outside has its faces, depth and least stretch, beside
      the elongation at break of --silicone (such as mold-star-30) or of --elongation.
      --modulus is your silicone's stress at 100 % stretch in psi, in place of the table's.
      --backing is the soft silicone behind a face coat; --silicone is then the face coat. Both
      stretch together, and each is compared with its own values (--backing-elongation,
      --backing-modulus for your own).
      The master is always taken as standing on the board, which closes the part at its lowest
      level: a pocket that faces the board takes no silicone and counts for no stretch. The check
      of the Moldability plugin has a switch for a master that is held off the board."),
    ("cli.stretch.your_backing", "your backing silicone"),
    ("cli.stretch.your_silicone", "your silicone"),
    ("stretch.inside.what", "in a hole, a pocket or a hollow these faces hold the silicone when the part leaves along {out}"),
    ("stretch.inside.why", "How far the silicone must give way there is not measured."),
    ("stretch.layer.backing", "the backing ({silicone})"),
    ("stretch.layer.face", "the face coat ({silicone})"),
    ("stretch.limit", "elongation at break {pct} % ({silicone}; {source}), and the stretch is {share} % of it"),
    ("stretch.limit.layers", "face coat: {face}; backing: {backing}. {sets}"),
    ("stretch.limit.missing", "no elongation at break is known for {silicone}, so the stretch is compared with nothing"),
    ("stretch.limit.missing.backing", "no elongation at break is known for {silicone}, so its stretch is compared with nothing"),
    ("stretch.limit.none", "not compared: neither a silicone nor an elongation at break is given"),
    ("stretch.limit.over", "elongation at break {pct} % ({silicone}; {source}), and the stretch is {share} % of it: at or over where it breaks"),
    ("stretch.measure", "at least {pct} % (a loop of {from} mm must let {to} mm pass)"),
    ("stretch.no_mesh", "mold stretch: the part has no surface mesh"),
    ("stretch.sets.backing", "Both layers stretch together, so the backing sets the limit: its elongation at break is the lower one"),
    ("stretch.sets.face", "Both layers stretch together, so the face coat sets the limit: its elongation at break is the lower one"),
    ("stretch.sets.same", "Both layers stretch together, and they have the same elongation at break"),
    ("stretch.sets.unknown", "Both layers stretch together, and the one with the lower elongation at break sets the limit: which one that is, is not known while a value is missing"),
    ("stretch.source.none", "no source is named"),
    ("stretch.stress.at", "The stress of {silicone} at 100 % stretch is {psi} psi ({mpa} MPa; {source}), and that is the stretch here."),
    ("stretch.stress.beyond", "The stress of {silicone} is known at 100 % stretch only: {psi} psi ({mpa} MPa; {source}). The data sheet's value does not reach as far as {pct} %, so no stress is given."),
    ("stretch.stress.under", "The stress of {silicone} at 100 % stretch is {psi} psi ({mpa} MPa; {source}). At {pct} % the stress is under that value, as long as the stress rises with the stretch, which is assumed here. How far under is not worked out."),
    ("stretch.unsquare.what", "the stretch is not measured along {out}: the way out is not square to a flat face at the opening"),
    ("stretch.unsquare.why", "The part has no flat face to stand on at the opening, as on a round end or a sharp edge: only the last point or line counts as the opening, and the number for the stretch is not to be used. Let the part stand on a flat face, or type the way out square to it. On a round end or an edge the list of faces is not complete: only the faces where the silicone stands between two walls of the part are named."),
    ("stretch.what", "to come straight off along {out}, with no side peeled first, the silicone must stretch by at least {pct} % over an undercut {depth} mm deep"),
    ("stretch.what.none", "along {out} an undercut {depth} mm deep holds the silicone on one side only, and the silicone need not stretch to come straight off: a level loop gets past by moving sideways, without getting longer"),
];

//! The texts of the demolding stretch of silicone molds (stretch.rs, stretch_cli.rs;
//! CamCraftLabs#961). Provenance: our own wording.

use findings::catalog::Entries;

#[rustfmt::skip]
pub const ENTRIES: Entries = &[
    // `{out}` is a direction (`-Z`), `{silicone}` the name of a material, `{source}` its data sheet
    // and page or `cli.stretch.typed`.
    ("cli.stretch.elongation", "--elongation: a number of per cent above 0"),
    ("cli.stretch.limits", "The shape alone is checked, for a mold in one piece that is not cut open and comes straight off, level all round. For such a mold the stretch is the least one: a hook on one side, a sharp edge or friction asks for more. A mold that is peeled off over one side first can need less, above all over a thin flange. The way out must be square to the face at the opening, to about half a degree: on a face that leans clearly more, and on a round end or an edge, the stretch is not measured and no number is given. An undercut under 0.4 mm deep may not be seen. Elongation at break is where a test strip tears, not a safe stretch; no source gives a margin, so none is added."),
    ("cli.stretch.silicone", "--silicone {id}: not a silicone of materials.json (one of {list}); for another one give --elongation PCT"),
    ("cli.stretch.summary", "{file}: out of a one-piece silicone mold along {out}: {n} undercut(s) round the outside, stretch at least {pct} % to come straight off"),
    ("cli.stretch.summary.unsquare", "{file}: the stretch is not measured along {out}: the part has no flat face at the opening for the way out to be square to"),
    ("cli.stretch.typed", "your value"),
    ("cli.stretch.usage", "  mold stretch <part.step|part.solidcraft|part.sc|part.json> [--out -z|+x|..|X,Y,Z]
               [--silicone ID] [--elongation PCT] [--format text|json]
      Finds how far a one-piece silicone mold must stretch to come straight off the part
      (RESIN-STRETCH).
      --out is the way the part leaves, through the opening (default -z: the master stood on
      the board). Each undercut round the outside has its faces, depth and least stretch, beside
      the elongation at break of --silicone (such as mold-star-30) or of --elongation."),
    ("cli.stretch.your_silicone", "your silicone"),
    ("stretch.inside.what", "in a hole, a pocket or a hollow these faces hold the silicone when the part leaves along {out}"),
    ("stretch.inside.why", "How far the silicone must give way there is not measured."),
    ("stretch.inside.why.unmeasured", "How far the silicone must give way there is not measured. On a round end or an edge the list of faces is not complete: only the faces where the silicone stands between two walls of the part are named."),
    ("stretch.limit", "elongation at break {pct} % ({silicone}; {source})"),
    ("stretch.limit.missing", "no elongation at break is known for {silicone}: give --elongation"),
    ("stretch.limit.none", "not compared: give the silicone (--silicone) or its elongation at break (--elongation)"),
    ("stretch.measure", "at least {pct} % (a loop of {from} mm must let {to} mm pass)"),
    ("stretch.no_mesh", "mold stretch: the part has no surface mesh"),
    ("stretch.unsquare.why", "The part has no flat face to stand on at the opening, as on a round end or a sharp edge: only the last point or line counts as the opening, and the number for the stretch is not to be used. Let the part stand on a flat face, or type the way out square to it."),
    ("stretch.unsquare.what", "the stretch is not measured along {out}: the way out is not square to a flat face at the opening"),
    ("stretch.what", "to come straight off along {out}, with no side peeled first, the silicone must stretch by at least {pct} % over an undercut {depth} mm deep"),
];

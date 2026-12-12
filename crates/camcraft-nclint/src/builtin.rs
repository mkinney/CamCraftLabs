//! The rule files that ship with the crate. Source: our own rule files, written from the Labs
//! `rules/generated/*.toml` (the `foldin_parity` test of `nc-lint` keeps the two the same).

/// `(control id, JSON text)` of each built-in rule set.
pub(crate) const BUILTIN: &[(&str, &str)] = &[
    (
        "brother-speedio",
        include_str!("../rules/brother-speedio.json"),
    ),
    (
        "centroid-cnc12",
        include_str!("../rules/centroid-cnc12.json"),
    ),
    ("fadal-cnc88", include_str!("../rules/fadal-cnc88.json")),
    ("fanuc-0if-mc", include_str!("../rules/fanuc-0if-mc.json")),
    (
        "fanuc-16i-18i-mb",
        include_str!("../rules/fanuc-16i-18i-mb.json"),
    ),
    ("fanuc-21i-mb", include_str!("../rules/fanuc-21i-mb.json")),
    ("fanuc-macro-b", include_str!("../rules/fanuc-macro-b.json")),
    ("g2core", include_str!("../rules/g2core.json")),
    ("grbl", include_str!("../rules/grbl.json")),
    ("grblhal", include_str!("../rules/grblhal.json")),
    ("gsk-218m", include_str!("../rules/gsk-218m.json")),
    ("gsk-980tb", include_str!("../rules/gsk-980tb.json")),
    (
        "haas-classic-lathe",
        include_str!("../rules/haas-classic-lathe.json"),
    ),
    (
        "haas-classic-mill",
        include_str!("../rules/haas-classic-mill.json"),
    ),
    (
        "haas-ngc-lathe",
        include_str!("../rules/haas-ngc-lathe.json"),
    ),
    ("haas-ngc-mill", include_str!("../rules/haas-ngc-mill.json")),
    (
        "heidenhain-itnc530",
        include_str!("../rules/heidenhain-itnc530.json"),
    ),
    (
        "heidenhain-tnc640",
        include_str!("../rules/heidenhain-tnc640.json"),
    ),
    ("linuxcnc", include_str!("../rules/linuxcnc.json")),
    ("mach3", include_str!("../rules/mach3.json")),
    ("mach4", include_str!("../rules/mach4.json")),
    (
        "sinumerik-808d-mill",
        include_str!("../rules/sinumerik-808d-mill.json"),
    ),
    (
        "sinumerik-808d-turn",
        include_str!("../rules/sinumerik-808d-turn.json"),
    ),
    (
        "sinumerik-810m",
        include_str!("../rules/sinumerik-810m.json"),
    ),
    (
        "sinumerik-828d-mill",
        include_str!("../rules/sinumerik-828d-mill.json"),
    ),
    (
        "sinumerik-840d",
        include_str!("../rules/sinumerik-840d.json"),
    ),
    ("sinumerik-one", include_str!("../rules/sinumerik-one.json")),
    ("sodick-edm", include_str!("../rules/sodick-edm.json")),
    ("tinyg", include_str!("../rules/tinyg.json")),
    (
        "tormach-pathpilot",
        include_str!("../rules/tormach-pathpilot.json"),
    ),
    ("uccnc", include_str!("../rules/uccnc.json")),
    ("winpcnc", include_str!("../rules/winpcnc.json")),
    ("yasnac-lx3", include_str!("../rules/yasnac-lx3.json")),
];

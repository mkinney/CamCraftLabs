//! The rule files that ship with the crate, built into the binary. Source: this repository's own
//! rule files in `rules/` (CamCraftLabs#10).

/// `(control id, JSON text)` of each built-in rule set.
pub(crate) const BUILTIN: &[(&str, &str)] = &[
    ("fanuc-0if-mc", include_str!("../rules/fanuc-0if-mc.json")),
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
    ("haas-ngc-mill", include_str!("../rules/haas-ngc-mill.json")),
    (
        "heidenhain-itnc530",
        include_str!("../rules/heidenhain-itnc530.json"),
    ),
    (
        "heidenhain-tnc640",
        include_str!("../rules/heidenhain-tnc640.json"),
    ),
    (
        "heidenhain-tnc7",
        include_str!("../rules/heidenhain-tnc7.json"),
    ),
    ("hurco-winmax", include_str!("../rules/hurco-winmax.json")),
    ("knd-10m", include_str!("../rules/knd-10m.json")),
    ("knd-k0t", include_str!("../rules/knd-k0t.json")),
    ("linuxcnc", include_str!("../rules/linuxcnc.json")),
    ("mach4", include_str!("../rules/mach4.json")),
    ("masso-g3", include_str!("../rules/masso-g3.json")),
    ("mazak-eia-iso", include_str!("../rules/mazak-eia-iso.json")),
    (
        "mazak-eia-iso-lathe",
        include_str!("../rules/mazak-eia-iso-lathe.json"),
    ),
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
];

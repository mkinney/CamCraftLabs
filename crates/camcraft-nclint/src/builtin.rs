//! The rule files that ship with the crate, one entry per control. The rules are facts from
//! control manuals in our own words, cited by manual and page in each file (CamCraftLabs#10).

/// The rule files that ship with the crate: `(control id, JSON text)`.
pub(crate) const BUILTIN: &[(&str, &str)] = &[
    (
        "brother-tc-s2d",
        include_str!("../rules/brother-tc-s2d.json"),
    ),
    (
        "charmilles-wedm",
        include_str!("../rules/charmilles-wedm.json"),
    ),
    (
        "cincinnati-a2100di",
        include_str!("../rules/cincinnati-a2100di.json"),
    ),
    (
        "cincinnati-cl-laser",
        include_str!("../rules/cincinnati-cl-laser.json"),
    ),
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
    ("linuxcnc", include_str!("../rules/linuxcnc.json")),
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
];

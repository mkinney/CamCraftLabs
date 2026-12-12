//! The table of rule files built into the crate. Source: this repository's own generated rules
//! (CamCraftLabs#10).

/// The rule files that ship with the crate: `(control id, JSON text)`.
pub(crate) const BUILTIN: &[(&str, &str)] = &[
    ("fagor-8055t", include_str!("../rules/fagor-8055t.json")),
    ("fagor-8065", include_str!("../rules/fagor-8065.json")),
    ("fagor-8070", include_str!("../rules/fagor-8070.json")),
    ("fanuc-0id", include_str!("../rules/fanuc-0id.json")),
    (
        "fanuc-0if-lathe",
        include_str!("../rules/fanuc-0if-lathe.json"),
    ),
    ("fanuc-0if-mc", include_str!("../rules/fanuc-0if-mc.json")),
    ("fanuc-15b-mc", include_str!("../rules/fanuc-15b-mc.json")),
    (
        "fanuc-30i-lathe",
        include_str!("../rules/fanuc-30i-lathe.json"),
    ),
    ("fanuc-30i-mc", include_str!("../rules/fanuc-30i-mc.json")),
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

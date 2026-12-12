//! The rule files that ship with the crate, embedded as JSON text. Our own design
//! (CamCraftLabs#10); the rules cite their control manuals.

/// `(control id, JSON text)`, one entry for each file in `rules/`.
pub(crate) const BUILTIN: &[(&str, &str)] = &[
    (
        "cincinnati-hawk-fanuc",
        include_str!("../rules/cincinnati-hawk-fanuc.json"),
    ),
    (
        "cnc46208-lathe",
        include_str!("../rules/cnc46208-lathe.json"),
    ),
    (
        "emco-winnc-fanuc0-mc",
        include_str!("../rules/emco-winnc-fanuc0-mc.json"),
    ),
    (
        "emco-winnc-fanuc0-tc",
        include_str!("../rules/emco-winnc-fanuc0-tc.json"),
    ),
    (
        "emco-winnc-fanuc21-mb",
        include_str!("../rules/emco-winnc-fanuc21-mb.json"),
    ),
    (
        "emco-winnc-fanuc21-tb",
        include_str!("../rules/emco-winnc-fanuc21-tb.json"),
    ),
    ("fagor-8035t", include_str!("../rules/fagor-8035t.json")),
    ("fagor-8037m", include_str!("../rules/fagor-8037m.json")),
    ("fagor-8037t", include_str!("../rules/fagor-8037t.json")),
    ("fagor-8055m", include_str!("../rules/fagor-8055m.json")),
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

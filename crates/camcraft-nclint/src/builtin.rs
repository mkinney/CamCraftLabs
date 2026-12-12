//! The rule files that ship with the crate, embedded as JSON text. Our own design
//! (CamCraftLabs#10); the rules cite their control manuals.

/// The rule files as `(control id, JSON text)`: one line for each.
macro_rules! builtin {
    ($($name:literal,)*) => {
        &[$(($name, include_str!(concat!("../rules/", $name, ".json")))),*]
    };
}

/// `(control id, JSON text)`, one entry for each file in `rules/`.
pub(crate) const BUILTIN: &[(&str, &str)] = builtin!(
    "cincinnati-hawk-fanuc",
    "cnc46208-lathe",
    "emco-winnc-fanuc0-mc",
    "emco-winnc-fanuc0-tc",
    "emco-winnc-fanuc21-mb",
    "emco-winnc-fanuc21-tb",
    "fagor-8035t",
    "fagor-8037m",
    "fagor-8037t",
    "fagor-8055m",
    "fagor-8055t",
    "fagor-8065",
    "fagor-8070",
    "fanuc-0id",
    "fanuc-0if-lathe",
    "fanuc-0if-mc",
    "fanuc-15b-mc",
    "fanuc-30i-lathe",
    "fanuc-30i-mc",
    "fanuc-macro-b",
    "g2core",
    "grbl",
    "grblhal",
    "gsk-218m",
    "gsk-980tb",
    "haas-classic-lathe",
    "haas-classic-mill",
    "haas-ngc-mill",
    "heidenhain-itnc530",
    "heidenhain-tnc640",
    "linuxcnc",
    "mach4",
    "mitsubishi-m800",
    "mitsubishi-m800-lathe",
    "miyano-fanuc-lathe",
    "okuma-osp-7000l",
    "okuma-osp-e100l",
    "okuma-osp-e100m",
    "okuma-osp-p200l",
    "okuma-osp-p200m",
    "sinumerik-808d-mill",
    "sinumerik-808d-turn",
    "sinumerik-810m",
    "sinumerik-828d-mill",
    "sinumerik-840d",
    "sinumerik-one",
    "sodick-edm",
    "tinyg",
    "tormach-pathpilot",
    "uccnc",
    "winpcnc",
);

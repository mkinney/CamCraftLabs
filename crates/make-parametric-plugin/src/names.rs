//! Parameter names: what a number is called from the feature type and field it sits in
//! (`hole_dia`, `pocket_depth`, `wall`, `plate_length`), a hole named for the screw whose
//! clearance or tap drill it is (`m6_clearance`, `m5_tap`), and the rules that keep a name a
//! valid, unused identifier.
//! Provenance: the naming is our own (CamCraftLabs#742). The clearance and tap drill sizes are
//! the machinability crate's cited tables: Machinery's Handbook 31st ed. p. 1744
//! (data/machinability/counterbores.json) and Starrett Bulletin 1317 (tapdrills.rs). SolidCraft's
//! name rule (letters, digits and `_`, not starting with a digit, at most 64 UTF-8 bytes) is its
//! docs/book/src/guide/parameters.md, v0.67.0.

use crate::scan::{Input, Source};

/// The longest name SolidCraft takes, in bytes.
pub const MAX_NAME: usize = 64;

/// Names a parameter may not take: each unit, constant and function of SolidCraft's expressions
/// that is otherwise a valid name (listed in its parameters guide; names are case-sensitive).
pub const RESERVED: &[&str] = &[
    "mm", "cm", "m", "um", "in", "inch", "ft", "yd", "km", "mil", "nm", "deg", "rad", "g", "kg",
    "lb", "ml", "pi", "PI", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sqrt", "abs",
    "min", "max", "floor", "ceil", "round", "if", "lt", "le", "gt", "ge", "eq", "ne", "exp",
    "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "ln", "log", "log10", "sign", "hypot",
    "pow", "trunc", "mod",
];

/// True for `e`, `E` and a name that starts with either and a digit (`e1`, `E3x`)
/// (CamCraftLabs#751). SolidCraft reads a name written after a number as a product (`2 x` and
/// `2x` are 2 times x), but reads `e` or `E` after a number as an exponent when a digit or a sign
/// and a digit follow: with a parameter `e` of 5, `2e+1` is 20 where `2x+1` is 11, and with `e1`,
/// `2e1` is 20, not twice `e1` (its `crates/doc/src/expr.rs` number reader, v0.67.0, and the
/// headless probe of CamCraftLabs#800). Such a name would not mean one thing in an expression.
fn reads_as_exponent(name: &str) -> bool {
    let mut c = name.chars();
    matches!(c.next(), Some('e' | 'E')) && c.next().is_none_or(|d| d.is_ascii_digit())
}

/// What a number is, for grouping: its class (equal values of one class make one group) and the
/// name proposed for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Stem {
    /// The kind of number (`hole_dia`, `fillet_radius`).
    pub class: String,
    /// The proposed name (`m6_clearance`, `hole_dia`).
    pub name: String,
    /// A main size of the part (a box's length, a plate's thickness): proposed even when used once.
    pub main: bool,
}

/// True for a name SolidCraft takes: ASCII letters, digits and `_`, not starting with a digit,
/// at most [`MAX_NAME`] bytes, and not reserved; and one that cannot read as an exponent.
pub fn is_valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && !RESERVED.contains(&name)
        && !reads_as_exponent(name)
}

/// `text` as a name part: lowercase ASCII words joined by `_` (`PlateSketch 2` gives
/// `plate_sketch_2`).
pub fn snake(text: &str) -> String {
    let mut out = String::new();
    let mut lower_before = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            if c.is_ascii_uppercase() && lower_before {
                out.push('_');
            }
            lower_before = c.is_ascii_lowercase() || c.is_ascii_digit();
            out.push(c.to_ascii_lowercase());
        } else {
            lower_before = false;
            if !out.is_empty() && !out.ends_with('_') {
                out.push('_');
            }
        }
    }
    out.trim_end_matches('_').to_string()
}

/// The name part a feature or sketch gives: its own name when the user gave it one (`Plate`
/// gives `plate`), else `default` (a `Box3` or `Sketch1` keeps SolidCraft's numbered name).
pub fn base(owner: &str, owner_type: &str, default: &str) -> String {
    let bare = owner.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ');
    let numbered = bare.eq_ignore_ascii_case(owner_type)
        || snake(bare) == snake(owner_type)
        || bare.is_empty();
    let s = snake(owner);
    if numbered || s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) {
        default.to_string()
    } else {
        s
    }
}

/// The metric screw whose clearance hole (close to normal fit, the table's slack) or tap drill a
/// hole of `dia` mm is: `m6_clearance`, `m5_tap`. None when it is neither, or both.
pub fn screw_name(dia: f64) -> Option<String> {
    let clearance: Vec<String> = machinability::cbore_table::screws()
        .map(|s| {
            s.for_hole(dia)
                .iter()
                .filter(|w| w.name.starts_with('M'))
                .map(|w| format!("{}_clearance", snake(&w.name)))
                .collect()
        })
        .unwrap_or_default();
    let tap = machinability::tapdrills::thread_for(dia)
        .filter(|t| t.starts_with('M'))
        .and_then(|t| t.split(" x ").next().map(|m| format!("{}_tap", snake(m))));
    match (clearance.as_slice(), tap) {
        ([one], None) => Some(one.clone()),
        ([], Some(t)) => Some(t),
        _ => None,
    }
}

fn stem(class: &str, name: impl Into<String>, main: bool) -> Stem {
    Stem {
        class: class.to_string(),
        name: name.into(),
        main,
    }
}

/// What `input` is called.
pub fn stem_of(input: &Input) -> Stem {
    match input.source {
        Source::Sketch => sketch_stem(input),
        Source::Feature => feature_stem(input),
    }
}

fn feature_stem(i: &Input) -> Stem {
    let t = i.owner_type.to_ascii_lowercase();
    let f = i.field.to_ascii_lowercase();
    let generic = || {
        let n = format!("{}_{}", snake(&i.owner_type), snake(&i.field));
        stem(&n, n.clone(), false)
    };
    if t.contains("hole") {
        return match f.as_str() {
            "diameter" => stem(
                "hole_dia",
                screw_name(i.value).unwrap_or("hole_dia".into()),
                false,
            ),
            "depth" => stem("hole_depth", "hole_depth", false),
            _ => generic(),
        };
    }
    if t.contains("fillet") && f.contains("radius") {
        return stem("fillet_radius", "fillet_radius", false);
    }
    if t.contains("chamfer") {
        return match f.as_str() {
            "distance" | "distance 2" => stem("chamfer", "chamfer", false),
            "angle" => stem("chamfer_angle", "chamfer_angle", false),
            _ => generic(),
        };
    }
    if t.contains("shell") && f.contains("thickness") {
        return stem("wall", "wall", false);
    }
    if crate::scan::is_extrude(&t) && f.starts_with("distance") {
        return match i.operation.as_str() {
            "cut" => stem("pocket_depth", "pocket_depth", false),
            "join" => stem("boss_height", "boss_height", false),
            // Not read, in a large design: no guess whether it is a pocket or a plate.
            crate::scan::UNREAD => generic(),
            _ => {
                let n = format!("{}_thickness", base(&i.owner, &i.owner_type, "plate"));
                stem(&n, n.clone(), true)
            }
        };
    }
    let primitive = ["box", "cylinder", "cone", "sphere", "torus"]
        .iter()
        .find(|p| t == **p);
    if let Some(p) = primitive {
        let part = match f.as_str() {
            "length" | "width" | "height" | "radius" => f.clone(),
            "diameter" => "dia".to_string(),
            _ => return generic(),
        };
        let n = format!("{}_{part}", base(&i.owner, &i.owner_type, p));
        return stem(&n, n.clone(), true);
    }
    generic()
}

fn sketch_stem(i: &Input) -> Stem {
    // `PlateSketch` names the plate: its dimensions are `plate_length` and `plate_width`.
    let b = base(&i.owner, "Sketch", "sketch");
    let b = match b.strip_suffix("_sketch") {
        Some(part) if !part.is_empty() => part.to_string(),
        _ => b,
    };
    let sub = i.sub.to_ascii_lowercase().replace('_', "");
    let (class, part) = match i.field.as_str() {
        "DiameterDimension" | "LinearDiameterDimension" => match screw_name(i.value) {
            Some(n) => return stem("sketch_dia", n, false),
            None => ("sketch_dia", "dia"),
        },
        "RadialDimension" => ("sketch_radius", "radius"),
        "AngularDimension" => ("sketch_angle", "angle"),
        "LinearDimension" if sub == "distancex" => ("sketch_length", "length"),
        "LinearDimension" if sub == "distancey" => ("sketch_width", "width"),
        _ => ("sketch_dim", "dim"),
    };
    stem(class, format!("{b}_{part}"), false)
}

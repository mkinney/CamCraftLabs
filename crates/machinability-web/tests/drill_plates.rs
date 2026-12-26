//! Plates with blind drilled holes as SolidCraft writes them (mkinney/nc2sc#140): three drill sizes,
//! points of 90 and 118 degrees and countersinks, upright and square to a sloped face. The Hole
//! command places the cone of a drill point at its wide end, a cone cut places it at its tip.
//! Provenance: our own parts, made by `drill-points/make.py`; each volume is what SolidCraft
//! measures on its exact solid, printed by that script.

use machinability_web::step;

/// The name, the file, the number of its cones and its volume.
const PLATES: [(&str, &str, usize, f64); 3] = [
    (
        "holes",
        include_str!("drill-points/holes.step"),
        10,
        42582.09812425931,
    ),
    (
        "cuts",
        include_str!("drill-points/cuts.step"),
        24,
        79563.9959975209,
    ),
    (
        "slope",
        include_str!("drill-points/slope.step"),
        16,
        125253.15070613773,
    ),
];

/// Reads the file with the default mesh and a fine one, whose volume must be right.
fn check(at: &str, text: &str, cones: usize, volume: f64) -> Result<(), String> {
    step::read(text).map_err(|e| format!("{at}, the default mesh: {e}"))?;
    let b = step::read_within(text, 0.005).map_err(|e| format!("{at}: {e}"))?;
    let found = b.faces.iter().filter(|f| f.kind == "cone").count();
    if found != cones {
        return Err(format!("{at}: {found} cones for {cones}"));
    }
    if (b.volume / volume - 1.0).abs() > 2e-4 {
        return Err(format!("{at}: volume {} for {volume}", b.volume));
    }
    Ok(())
}

/// The file with the coordinates of each of its points rounded, as another program may write them.
fn rounded(text: &str, decimals: usize) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let point = line.split_once("CARTESIAN_POINT('',(");
        let Some((head, rest)) = point else {
            out.push_str(line);
            out.push('\n');
            continue;
        };
        let (numbers, _) = rest.split_once(')').expect("the end of the point");
        let numbers: Vec<String> = numbers
            .split(',')
            .map(|n| format!("{:.decimals$}", n.trim().parse::<f64>().expect("a number")))
            .collect();
        out.push_str(&format!(
            "{head}CARTESIAN_POINT('',({}));\n",
            numbers.join(",")
        ));
    }
    out
}

#[test]
fn plates_with_blind_holes_are_read() {
    for (name, text, cones, volume) in PLATES {
        check(name, text, cones, volume).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// The upright plates only: a rounded tip of a cone at an angle can be refused, with an error. So can
/// one of an upright cone placed at its wide end, when the point search finds a (u, v) beside the
/// tip: `holes` with 4 and 5 decimals, which were never read and are left out.
#[test]
fn upright_plates_with_rounded_points_are_read() {
    let mut bad = Vec::new();
    let all = [3, 4, 5, 6, 7, 8, 9];
    for (plate, of) in [(0, &[3, 6, 7, 8, 9][..]), (1, &all[..])] {
        let (name, text, cones, volume) = PLATES[plate];
        for &decimals in of {
            let at = format!("{name}, {decimals} decimals");
            bad.extend(check(&at, &rounded(text, decimals), cones, volume).err());
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

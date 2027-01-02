//! The length unit of a STEP file, from its unit entities (ISO 10303-21), in our words.
//! Provenance: our own code; the entity names are those of ISO 10303-21.

/// Millimetres per model unit: millimetre files are 1, inch files 25.4, metre files 1000.
/// Any other length unit (centimetre, foot, ...) is refused: reading it as mm would make every
/// size, and every finding that depends on size, wrong by that factor.
pub fn unit_scale(text: &str) -> Result<f64, String> {
    let up = text.to_ascii_uppercase();
    let compact: String = up.chars().filter(|c| !c.is_whitespace()).collect();
    // A conversion-based unit (inch) names the unit; its factor is itself given in mm, so the
    // SI unit inside it must not be read as the file's unit. Only a conversion-based unit in a
    // LENGTH_UNIT entity counts: a degree angle unit (PLANE_ANGLE_UNIT) is not a length unit.
    for (at, _) in compact.match_indices("CONVERSION_BASED_UNIT(") {
        let start = compact[..at].rfind(';').map_or(0, |i| i + 1);
        let end = compact[at..].find(';').map_or(compact.len(), |i| at + i);
        if !compact[start..end].contains("LENGTH_UNIT(") {
            continue;
        }
        let rest = &compact[at + "CONVERSION_BASED_UNIT(".len()..];
        return if rest.starts_with("'INCH'") {
            Ok(25.4)
        } else {
            let name: String = rest.chars().skip(1).take_while(|c| *c != '\'').collect();
            Err(format!(
                "the length unit '{}' is not supported; the page reads millimetre, inch and metre files",
                name.to_lowercase()
            ))
        };
    }
    let mut found: Vec<f64> = Vec::new();
    for part in compact.split("SI_UNIT(").skip(1) {
        let args = part.split(')').next().unwrap_or("");
        let Some((prefix, unit)) = args.split_once(',') else {
            continue;
        };
        if unit != ".METRE." {
            continue; // an angle, area or volume unit
        }
        let k = match prefix {
            ".MILLI." => 1.0,
            "$" => 1000.0,
            other => {
                return Err(format!(
                    "the length unit SI_UNIT({other},.METRE.) is not supported; the page reads millimetre, inch and metre files"
                ));
            }
        };
        if !found.contains(&k) {
            found.push(k);
        }
    }
    match found.as_slice() {
        [k] => Ok(*k),
        [] => Err("the STEP file names no length unit".into()),
        _ => Err("the STEP file names more than one length unit".into()),
    }
}

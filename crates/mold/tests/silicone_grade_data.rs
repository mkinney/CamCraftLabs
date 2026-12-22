//! Grade association and units from Smooth-On Mold Star technical bulletin, PDF p. 1.

#[test]
fn grade_reference_keeps_working_time_with_its_own_mechanical_properties() {
    let table = mold::data::materials().expect("material table");
    for (id, pot, modulus, elongation, gravity) in [
        ("mold-star-15-slow", 50.0, 55.0, 440.0, 1.18),
        ("mold-star-16-fast", 6.0, 55.0, 440.0, 1.18),
        ("mold-star-30", 45.0, 96.0, 339.0, 1.12),
    ] {
        let row = &table.rows[id];
        for (key, point, unit) in [
            ("pot_life", pot, "min"),
            ("modulus_100", modulus, "psi"),
            ("elongation_break", elongation, "%"),
            ("mixed_viscosity", 12500.0, "cP"),
            ("specific_gravity", gravity, "relative to water"),
        ] {
            let value = &row.values[key];
            assert_eq!(value.min, Some(point), "{id}.{key}");
            assert_eq!(value.max, Some(point), "{id}.{key}");
            assert_eq!(value.unit.as_deref(), Some(unit));
            assert_eq!(value.src.as_deref(), Some("moldstar"));
            assert!(value.checked);
        }
    }
    let processes = mold::data::processes().expect("process table");
    // Reference properties alone must not opt a grade into mold generation.
    for process in processes.rows.values() {
        assert!(!process.mold_materials.iter().any(|id| {
            matches!(
                id.as_str(),
                "mold-star-15-slow" | "mold-star-16-fast" | "mold-star-30"
            )
        }));
    }
}

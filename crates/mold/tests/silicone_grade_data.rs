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

/// The grades of the Dragon Skin, Dragon Skin NV, Smooth-Sil and Mold Max bulletins, each row read from the
/// technical table of PDF p. 1 (2026-12-29): viscosity cP, specific gravity, pot life min,
/// tensile psi, 100 % modulus psi, elongation %, Die B tear pli.
#[test]
fn each_grade_of_the_other_bulletins_has_the_values_of_its_own_row() {
    let table = mold::data::materials().expect("material table");
    let rows = [
        (
            "dragon-skin-10-very-fast",
            "dragonskin",
            [23000.0, 1.07, 4.0, 475.0, 22.0, 1000.0, 102.0],
        ),
        (
            "dragon-skin-10-fast",
            "dragonskin",
            [23000.0, 1.07, 8.0, 475.0, 22.0, 1000.0, 102.0],
        ),
        (
            "dragon-skin-10-medium",
            "dragonskin",
            [23000.0, 1.07, 20.0, 475.0, 22.0, 1000.0, 102.0],
        ),
        (
            "dragon-skin-10-slow",
            "dragonskin",
            [23000.0, 1.07, 45.0, 475.0, 22.0, 1000.0, 102.0],
        ),
        (
            "dragon-skin-10-af",
            "dragonskin",
            [23000.0, 1.07, 20.0, 475.0, 22.0, 1000.0, 102.0],
        ),
        (
            "dragon-skin-15",
            "dragonskin",
            [21000.0, 1.07, 40.0, 537.0, 40.0, 771.0, 112.0],
        ),
        (
            "dragon-skin-20",
            "dragonskin",
            [20000.0, 1.08, 25.0, 550.0, 49.0, 620.0, 120.0],
        ),
        (
            "dragon-skin-30",
            "dragonskin",
            [20000.0, 1.08, 45.0, 500.0, 86.0, 364.0, 108.0],
        ),
        (
            "dragon-skin-10-nv",
            "dragonskin-nv",
            [6000.0, 1.07, 15.0, 400.0, 27.0, 663.0, 90.0],
        ),
        (
            "dragon-skin-20-nv",
            "dragonskin-nv",
            [4000.0, 1.09, 6.0, 440.0, 41.0, 672.0, 138.0],
        ),
        (
            "dragon-skin-25-nv",
            "dragonskin-nv",
            [5000.0, 1.10, 10.0, 490.0, 66.0, 616.0, 139.0],
        ),
        (
            "smooth-sil-935",
            "smoothsil",
            [40000.0, 1.18, 45.0, 650.0, 170.0, 300.0, 115.0],
        ),
        (
            "smooth-sil-936",
            "smoothsil",
            [21000.0, 1.21, 60.0, 550.0, 180.0, 500.0, 110.0],
        ),
        (
            "smooth-sil-940",
            "smoothsil",
            [35000.0, 1.18, 30.0, 600.0, 200.0, 300.0, 100.0],
        ),
        (
            "smooth-sil-945",
            "smoothsil",
            [30000.0, 1.24, 25.0, 700.0, 260.0, 320.0, 120.0],
        ),
        (
            "smooth-sil-950",
            "smoothsil",
            [35000.0, 1.24, 45.0, 725.0, 272.0, 320.0, 155.0],
        ),
        (
            "smooth-sil-960",
            "smoothsil",
            [30000.0, 1.25, 45.0, 650.0, 280.0, 270.0, 110.0],
        ),
        (
            "mold-max-10",
            "moldmax",
            [15000.0, 1.15, 45.0, 473.0, 35.0, 529.0, 100.0],
        ),
        (
            "mold-max-20",
            "moldmax",
            [25000.0, 1.18, 45.0, 555.0, 49.0, 512.0, 110.0],
        ),
        (
            "mold-max-25",
            "moldmax",
            [25000.0, 1.18, 60.0, 577.0, 80.0, 375.0, 130.0],
        ),
        (
            "mold-max-30",
            "moldmax",
            [25000.0, 1.18, 45.0, 577.0, 110.0, 300.0, 125.0],
        ),
        (
            "mold-max-40",
            "moldmax",
            [45000.0, 1.14, 45.0, 550.0, 190.0, 250.0, 120.0],
        ),
    ];
    let keys = [
        ("mixed_viscosity", "cP"),
        ("specific_gravity", "relative to water"),
        ("pot_life", "min"),
        ("tensile_strength", "psi"),
        ("modulus_100", "psi"),
        ("elongation_break", "%"),
        ("tear_die_b", "pli"),
    ];
    let processes = mold::data::processes().expect("process table");
    for (id, src, points) in rows {
        let row = &table.rows[id];
        assert_eq!(row.kind, "silicone", "{id}");
        for ((key, unit), point) in keys.iter().zip(points) {
            let value = &row.values[*key];
            assert_eq!(value.min, Some(point), "{id}.{key}");
            assert_eq!(value.max, Some(point), "{id}.{key}");
            assert_eq!(value.unit.as_deref(), Some(*unit), "{id}.{key}");
            assert_eq!(value.src.as_deref(), Some(src), "{id}.{key}");
            assert!(value.checked, "{id}.{key}");
        }
        // A reference row alone makes no mold: no process takes it as a mold material.
        for process in processes.rows.values() {
            assert!(!process.mold_materials.iter().any(|m| m == id), "{id}");
        }
    }
}

/// The new rows work in the two commands that read a grade, with no change to their code: the
/// softest and the thinnest of them, by hand. Dragon Skin 20 NV, 50 mm: the bubble that leaves is
/// sqrt(18 x 4 x 0.05 / (1090 x 9.80665 x 360)) = sqrt(3.6 / 3848130) = 0.967 mm.
#[test]
fn a_new_grade_is_read_by_the_bubble_and_the_stretch_commands() {
    let args = |line: &str| {
        line.split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    let text = mold::bubbles_cli::run(&args("--silicone dragon-skin-20-nv --depth 50"));
    let text = text.expect("runs");
    assert!(
        text.contains("4000 cP, pot life 6 min, 1.09 g/cm3"),
        "{text}"
    );
    assert!(text.contains("larger than about 0.97 mm"), "{text}");
    assert!(
        text.contains("Dragon Skin NV series technical bulletin, PDF p. 1"),
        "{text}"
    );
    let rules = mold::rules::rules().expect("rules");
    let soft = mold::stretch_cli::silicone(&rules, "dragon-skin-10-slow").expect("a row");
    assert_eq!(soft.elongation_pct, Some(1000.0));
    assert!(
        soft.source
            .contains("Dragon Skin series technical bulletin"),
        "{}",
        soft.source
    );
}

/// Siraya's user manuals and its technical data page give different elongations at break, and not
/// in one direction (CamCraftLabs#961). The row has both, and the stretch check takes the lower.
#[test]
fn the_lower_of_two_published_elongations_is_the_one_that_is_used() {
    let table = mold::data::materials().expect("material table");
    let rules = mold::rules::rules().expect("rules");
    for (id, low, high, viscosity) in [
        ("siraya-defiant-10", 650.0, 800.0, 6000.0),
        ("siraya-defiant-15", 550.0, 650.0, 9000.0),
        ("siraya-defiant-25", 550.0, 850.0, 12000.0),
    ] {
        let row = &table.rows[id];
        let e = &row.values["elongation_break"];
        assert_eq!((e.min, e.max), (Some(low), Some(high)), "{id}");
        assert!(
            e.text.as_deref().is_some_and(|t| t.contains("lower")),
            "{id}"
        );
        assert_eq!(row.values["mixed_viscosity"].min, Some(viscosity), "{id}");
        assert_eq!(row.values["mixed_viscosity"].unit.as_deref(), Some("cP"));
        assert_eq!(row.values["pot_life"].min, Some(15.0));
        let silicone = mold::stretch_cli::silicone(&rules, id).expect("a row");
        assert_eq!(silicone.elongation_pct, Some(low), "{id}");
        // A tear strength in kN/m is not read as if it were pli.
        assert_eq!(silicone.tear_die_b_pli, None, "{id}");
        assert_eq!(row.values["tear_die_b"].unit.as_deref(), Some("kN/m"));
    }
    // The bubbles of Defiant 10, 50 mm deep, by hand:
    // sqrt(18 x 6 x 0.05 / (1100 x 9.80665 x 900)) = sqrt(5.4 / 9708584) = 0.746 mm.
    let args: Vec<String> = "--silicone siraya-defiant-10 --depth 50"
        .split_whitespace()
        .map(String::from)
        .collect();
    let text = mold::bubbles_cli::run(&args).expect("runs");
    assert!(
        text.contains("6000 cP, pot life 15 min, 1.1 g/cm3"),
        "{text}"
    );
    assert!(text.contains("larger than about 0.75 mm"), "{text}");
}

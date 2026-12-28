//! The refusal of a material the list does not know names the materials of the list as the rating
//! dialog shows them, with no file name, field name, id or command in it (CamCraftLabs#1503).
//! A material is taken by its id, its shown name or a shop name; a shop name that two materials
//! share is refused with both. Every offered name is typed back in
//! moldability-plugin/tests/offered_names.rs.
//! Provenance: our own tests against data/machinability/.

use machinability::material;

#[test]
fn an_unknown_material_is_refused_with_the_names_of_the_list() {
    let e = material::lookup("unobtainium").expect_err("no such material");
    assert!(e.contains("No material 'unobtainium'"), "{e}");
    // The materials that do go with it, as the rating dialog shows them.
    assert!(e.contains("Aluminium 6061-T6"), "{e}");
    assert!(e.contains("Mild steel 1018 (cold-rolled / CRS)"), "{e}");
    // No file name, field name, id or command of the list is in the refusal.
    for hidden in [
        "aluminum-6061",
        "machinability",
        "material_list",
        "materials.json",
    ] {
        assert!(!e.contains(hidden), "{e}");
    }
}

/// The id that `asked` finds, or the refusal.
fn id(asked: &str) -> Result<String, String> {
    material::lookup(asked).map(|(id, _)| id)
}

#[test]
fn a_material_is_found_by_its_id_its_shown_name_or_a_shop_name() {
    for (asked, want) in [
        ("aluminum-6061", "aluminum-6061"),
        (" Aluminum 6061 ", "aluminum-6061"),
        ("titanium_6al4v", "titanium-6al4v"),
        ("Aluminium 6061-T6", "aluminum-6061"),
        ("aluminium 2024-t3", "aluminum-2024"),
        ("t351", "aluminum-2024"),
        // The shown name of one material wins over a shop name.
        ("Polycarbonate", "polycarbonate"),
    ] {
        assert_eq!(id(asked).as_deref(), Ok(want), "{asked}");
    }
    assert!(id("").is_err());
}

#[test]
fn a_shop_name_that_materials_share_is_refused_with_all_their_names() {
    let list = machinability::material_list::list().expect("list");
    let mut shared = Vec::new();
    for word in list.iter().flat_map(|e| &e.material.also) {
        let has = |e: &&machinability::material_list::Entry| e.material.also.contains(word);
        let own: Vec<_> = list.iter().filter(has).collect();
        let read = id(word);
        if own.len() == 1 {
            assert_eq!(read.as_ref(), Ok(&own[0].id), "{word}");
            continue;
        }
        let e = read.expect_err(word);
        assert!(e.contains(word.as_str()), "{e}");
        for m in own {
            assert!(e.contains(&m.material.name), "{e}");
            assert_eq!(id(&m.material.name).as_ref(), Ok(&m.id));
        }
        // Only the materials that have the name are offered.
        assert!(!e.contains("Aluminium 6061-T6"), "{e}");
        shared.push(word.as_str());
    }
    shared.sort_unstable();
    shared.dedup();
    assert_eq!(shared, ["garolite", "sheet metal"]);
    assert_eq!(
        id("Sheet Metal").expect_err("two materials"),
        "More than one material has the name 'Sheet Metal': use one of \
         Aluminium 1050-H14 sheet, Low-carbon steel sheet (half-hard)."
    );
}

/// The program itself: the rating is the same by the name as by the id.
#[test]
fn the_command_line_takes_the_name_and_refuses_a_shared_one() {
    let part = format!(
        "{}/../../data/machinability/parts/clean.brep.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let run = |material: &str| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .args(["analyze", &part, "--material", material])
            .output()
            .expect("run machinability");
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        (o.status.success(), text(&o.stdout), text(&o.stderr))
    };
    let by_name = run("Stainless steel 304");
    assert!(by_name.0, "{}", by_name.2);
    assert_eq!(by_name, run("stainless-304"));
    let (ok, _, err) = run("garolite");
    assert!(!ok);
    assert!(
        err.contains("G10 / FR4 (glass-epoxy), Phenolic laminate (paper or canvas)"),
        "{err}"
    );
}

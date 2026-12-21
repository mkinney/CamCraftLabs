//! Material diagnostic regressions for #711; provenance: our own validator and test rows.
use mold::{data, material};

#[test]
fn material_errors_fill_the_catalog_placeholders() {
    let mut table = data::materials().expect("materials");
    let row = table.rows.get_mut("pp").expect("polypropylene");
    row.values.remove("wall");
    assert_eq!(
        material::from_row("sample", row).unwrap_err(),
        "material 'sample': no wall in materials.json"
    );

    let mut table = data::materials().expect("materials");
    let row = table.rows.get_mut("pp").expect("polypropylene");
    row.values.get_mut("wall").expect("wall").checked = false;
    assert_eq!(
        material::from_row("sample", row).unwrap_err(),
        "material 'sample': wall is not from a checked source"
    );

    let mut table = data::materials().expect("materials");
    let row = table.rows.get_mut("pp").expect("polypropylene");
    row.values.get_mut("wall").expect("wall").unit = Some("in".into());
    assert_eq!(
        material::from_row("sample", row).unwrap_err(),
        "material 'sample': wall is not in mm"
    );

    let mut table = data::materials().expect("materials");
    let row = table.rows.get_mut("pp").expect("polypropylene");
    row.family = None;
    assert_eq!(
        material::from_row("sample", row).unwrap_err(),
        "material 'sample': family (none) is not amorphous, semicrystalline or filled"
    );
    row.family = Some("unknown".into());
    assert_eq!(
        material::from_row("sample", row).unwrap_err(),
        "material 'sample': family unknown is not amorphous, semicrystalline or filled"
    );
}

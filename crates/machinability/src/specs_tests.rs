//! Tests of the reader of the machine files.

use super::*;

#[test]
fn a_file_without_manual_pages_has_no_spec() {
    let text = "name = \"M\"\nunits = \"mm\"\n[travel]\nx = 1.0\ny = 2.0\nz = 3.0\n[sources]\n\"travel.x\" = \"a text alone\"\n";
    assert_eq!(read("m", text), Ok(None));
}

#[test]
fn a_bad_unit_or_speed_range_is_an_error() {
    let base = "name = \"M\"\n[travel]\nx = 1.0\ny = 2.0\nz = 3.0\n[sources]\n\"travel.x\" = { basis = \"manual\", page = 1, source = \"s\" }\n\"travel.y\" = { basis = \"manual\", page = 1, source = \"s\" }\n\"travel.z\" = { basis = \"manual\", page = 1, source = \"s\" }\n\"spindle.min_rpm\" = { basis = \"manual\", page = 2, source = \"s\" }\n\"spindle.max_rpm\" = { basis = \"manual\", page = 2, source = \"s\" }\n";
    assert!(read("m", &format!("units = \"ft\"\n{base}")).is_err());
    let swapped = format!("units = \"mm\"\n{base}[spindle]\nmin_rpm = 900.0\nmax_rpm = 100.0\n");
    assert!(read("m", &swapped).is_err());
    let ok = format!("units = \"mm\"\n{base}[spindle]\nmin_rpm = 100.0\nmax_rpm = 900.0\n");
    let Ok(Some(m)) = read("m", &ok) else {
        panic!("a spec")
    };
    assert_eq!(m.travel_mm(), [1.0, 2.0, 3.0]);
    assert_eq!(m.max_rpm.map(|f| (f.value, f.page)), Some((900.0, 2)));
}

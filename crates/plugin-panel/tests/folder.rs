//! The message of an export names the whole file (CamCraftLabs#1498). Provenance: our own tests.

use plugin_panel::folder::{full, of};
use serde_json::json;

#[test]
fn a_file_is_named_with_its_folder() {
    let reply = json!({"bytes": 12, "format": "step", "path": "/work/shop files/part.step"});
    let folder = of(&reply);
    assert_eq!(folder, Some("/work/shop files/"));
    assert_eq!(full(folder, "report.html"), "/work/shop files/report.html");
    let windows = json!({"path": "C:\\work\\part.step"});
    assert_eq!(full(of(&windows), "report.html"), "C:\\work\\report.html");
}

#[test]
fn without_a_folder_the_bare_name_stays() {
    let replies = [
        json!({}),
        json!({"path": null}),
        json!({"path": "part.step"}),
    ];
    for reply in replies {
        assert_eq!(of(&reply), None, "{reply}");
    }
    assert_eq!(full(None, "report.html"), "report.html");
}

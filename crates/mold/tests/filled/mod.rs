//! Looks for a placeholder that the code did not fill, for the tests of the text catalog
//! (CamCraftLabs#711). Provenance: our own code.

use mold::catalog::CATALOGS;

/// No placeholder of any text of the catalog stands in `texts`.
pub fn assert_filled(texts: &[String]) {
    for (_, english) in CATALOGS.english {
        for name in findings::catalog::placeholders(english) {
            for text in texts {
                assert!(!text.contains(&format!("{{{name}}}")), "{name}: {text}");
            }
        }
    }
}

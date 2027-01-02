//! The number that the command's help gives as the default of `--min-drill` is the program's own
//! default, in every language (CamCraftLabs#1617). Provenance: our own test.

use machinability::Settings;
use machinability::text::CATALOGS;

/// The first number in the brackets after the option `option` of a help text.
fn default_of(usage: &str, option: &str) -> Option<f64> {
    let after = usage.split(option).nth(1)?;
    let note = after.split(['(', '（']).nth(1)?;
    let digit = |c: char| c.is_ascii_digit();
    let start = note.find(digit)?;
    let number = note[start..]
        .split(|c: char| !digit(c) && c != '.')
        .next()?;
    number.trim_end_matches('.').parse().ok()
}

#[test]
fn the_help_names_the_default_smallest_drill() {
    let english = CATALOGS.english.iter().find(|(id, _)| *id == "cli.usage");
    let mut texts = vec![("en".to_string(), english.expect("the help").1.to_string())];
    let locales = concat!(env!("CARGO_MANIFEST_DIR"), "/locales");
    for dir in std::fs::read_dir(locales).expect("the languages") {
        let dir = dir.expect("a language").path();
        let json = std::fs::read_to_string(dir.join("a_to_f.json")).expect("its texts");
        let all: serde_json::Value = serde_json::from_str(&json).expect("JSON");
        let usage = all["cli.usage"].as_str().expect("the help").to_string();
        texts.push((dir.display().to_string(), usage));
    }
    assert_eq!(texts.len(), 24);
    for (language, usage) in &texts {
        let said = default_of(usage, "--min-drill MM]");
        assert_eq!(said, Some(Settings::default().min_drill), "{language}");
    }
}

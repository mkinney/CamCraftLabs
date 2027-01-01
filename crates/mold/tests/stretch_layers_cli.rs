//! `mold stretch` with a face coat and a backing, a typed stress and the units of the material
//! table (CamCraftLabs#961), on the grooved ring of CamCraftLabs#970 (25 %).
//! Provenance: our own sums; the values of the named silicones are those of
//! data/mold/materials.json.

mod common;
mod filled;

use common::data;

fn run(args: &[&str]) -> Result<String, String> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    mold::stretch_cli::run(&args)
}

#[test]
fn the_command_takes_a_face_coat_and_a_backing() {
    // The grooved ring: 40 / 32 - 1 = 25 %.
    let ring = data("examples/grooved-ring.brep.json");
    let mut texts = Vec::new();
    for (options, wants) in [
        (
            // Smooth-Sil 940: 300 %, 200 psi, 100 pli. Dragon Skin 10 Slow: 1000 %, 22 psi, 102 pli.
            &[
                "--silicone",
                "smooth-sil-940",
                "--backing",
                "dragon-skin-10-slow",
            ][..],
            &[
                "note [RESIN-STRETCH]",
                "face coat: elongation at break 300.0 % (Smooth-On Smooth-Sil 940",
                "backing: elongation at break 1000.0 % (Smooth-On Dragon Skin 10 Slow",
                "so the face coat sets the limit",
                "200.0 psi (1.38 MPa; Smooth-On, Smooth-Sil series technical bulletin, PDF p. 1",
                "22.0 psi (0.15 MPa; Smooth-On, Dragon Skin series technical bulletin, PDF p. 1",
                "(grade reference); tear strength (die B) 100.0 pli (Smooth-On, Smooth-Sil",
                "(grade reference); tear strength (die B) 102.0 pli (Smooth-On, Dragon Skin",
            ][..],
        ),
        (
            &["--elongation", "20", "--backing-elongation", "500"],
            &[
                "will fail [RESIN-STRETCH]",
                "so the face coat sets the limit",
            ],
        ),
        (
            &["--elongation", "500", "--backing-elongation", "20"],
            &["will fail [RESIN-STRETCH]", "so the backing sets the limit"],
        ),
        (
            &["--elongation", "500", "--backing-elongation", "20"],
            &[
                "face coat: your silicone\n",
                "backing: your backing silicone\n",
            ],
        ),
        (
            // A typed stress takes the place of the 96 psi of the table: 150 psi = 1.03 MPa.
            &["--silicone", "mold-star-30", "--modulus", "150"],
            &[
                "150.0 psi (1.03 MPa; your value)",
                "339.0 % (Smooth-On Mold Star 30",
            ],
        ),
        (
            &["--silicone", "mold-star-30"],
            &[
                "96.0 psi (0.66 MPa; Smooth-On, Mold Star",
                "silicone: Smooth-On Mold Star 30 (grade reference); tear strength (die B) 88.0 pli",
                "the stretch is 7.4 % of it",
                "mean stretch of the innermost loop",
                "The thickness of the silicone is left out",
                "a nick or a sharp inside corner",
            ],
        ),
        (
            // No row has these values: the line of the silicone has its name alone.
            &["--silicone", "mold-max-60"],
            &["silicone: Smooth-On Mold Max 60 (high-temperature tin silicone)\n"],
        ),
    ] {
        let text = run(&[&[ring.as_str()], options].concat()).expect("text");
        for want in wants {
            assert!(text.contains(want), "{options:?}: no `{want}` in {text}");
        }
        texts.push(text);
    }
    for (args, want) in [
        (
            &[ring.as_str(), "--modulus", "0"][..],
            "--modulus: a number above 0",
        ),
        (
            &[&ring, "--backing-modulus", "x"],
            "--backing-modulus: a number above 0",
        ),
        (
            &[&ring, "--backing-elongation", "-3"],
            "--backing-elongation: a number above 0",
        ),
        (&[&ring, "--backing", "pp"], "silicone pp: not a silicone"),
        (
            &[&ring, "--backing", "mold-star-30"],
            "--backing: give the face coat too",
        ),
        (&[&ring, "--backing"], "--backing needs a value"),
    ] {
        let e = run(args).expect_err("refused");
        assert!(e.contains(want), "{args:?}: {e}");
        texts.push(e);
    }
    filled::assert_filled(&texts);
    let json = run(&[
        &ring,
        "--silicone",
        "smooth-sil-940",
        "--backing",
        "dragon-skin-10-slow",
        "--format",
        "json",
    ]);
    let v: serde_json::Value = serde_json::from_str(&json.expect("json")).expect("JSON");
    assert_eq!(v["silicone"]["modulus_100_psi"], 200.0);
    assert_eq!(v["silicone"]["tear_die_b_pli"], 100.0);
    assert_eq!(v["backing"]["elongation_pct"], 1000.0);
    assert_eq!(v["necks"][0]["stress_under_psi"], 200.0);
    assert_eq!(v["necks"][0]["backing_stress_under_psi"], 22.0);
}

#[test]
fn a_value_in_another_unit_is_left_out_and_megapascals_are_turned_to_psi() {
    let value = |x: f64, unit: &str| {
        serde_json::json!({"min": x, "max": x, "unit": unit, "src": "moldstar",
            "page": "p. 1", "checked": true})
    };
    let row = |elongation: &str, modulus: (f64, &str), tear: &str| {
        serde_json::json!({"name": "a silicone", "kind": "silicone", "values": {
            "elongation_break": value(300.0, elongation),
            "modulus_100": value(modulus.0, modulus.1),
            "tear_die_b": value(100.0, tear),
        }})
    };
    let table = serde_json::json!({"version": 1, "note": "", "rows": {
        "as-it-should": row("%", (200.0, "psi"), "pli"),
        "metric": row("%", (1.0, "MPa"), "kN/m"),
        "other": row("mm", (2.0, "N"), "N/mm"),
    }});
    let table = mold::data::parse_table("test.json", &table.to_string()).expect("a table");
    let rules = mold::rules::rules().expect("rules");
    let read = |id: &str| mold::stretch_cli::silicone_in(&rules, &table, id).expect("a row");
    let k = read("as-it-should");
    assert_eq!(
        (k.elongation_pct, k.modulus_100_psi),
        (Some(300.0), Some(200.0))
    );
    assert_eq!(k.tear_die_b_pli, Some(100.0));
    assert!(k.modulus_source.ends_with(", p. 1"), "{}", k.modulus_source);
    // 1 MPa / 0.00689476 = 145.04 psi; a tear strength in kN/m is not read as pli.
    let k = read("metric");
    let psi = k.modulus_100_psi.expect("a stress");
    assert!((psi - 145.04).abs() < 0.01, "{psi}");
    assert_eq!((k.elongation_pct, k.tear_die_b_pli), (Some(300.0), None));
    let k = read("other");
    assert_eq!(
        (k.elongation_pct, k.modulus_100_psi, k.tear_die_b_pli),
        (None, None, None)
    );
    assert!(k.source.is_empty() && k.modulus_source.is_empty(), "{k:?}");
}

//! The property lane: random inputs to each target. The case count is
//! `PROPTEST_CASES` (short lane default 48; nightly sets thousands). A
//! failure prints the shrunk input as hex: save it with `run.sh keep`.
//!
//! Provenance: our own harness; proptest strategies.

use never_crash::guard::{default_limit, run};
use never_crash::target;
use proptest::prelude::*;

/// How long a failure is shrunk before it is reported, in ms (our own choice).
/// Each step on a slow input can take the whole time limit, so without a bound
/// a finding of the nightly run is not printed for hours (CamCraftLabs#1383).
const MAX_SHRINK_MS: u32 = 300_000;

fn config() -> ProptestConfig {
    let cases = std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(48);
    let max_shrink_time = std::env::var("PROPTEST_MAX_SHRINK_TIME")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(MAX_SHRINK_MS);
    ProptestConfig {
        cases,
        max_shrink_time,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn check(name: &str, data: &[u8]) -> Result<(), TestCaseError> {
    let Some(f) = target(name) else {
        return Err(TestCaseError::fail(format!("no target {name}")));
    };
    run(f, data, default_limit())
        .map_err(|e| TestCaseError::fail(format!("{name}: {e}\ninput hex: {}", hex(data))))
}

/// Bytes with a bias to short inputs.
fn raw() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![3 => proptest::collection::vec(any::<u8>(), 0..64), 1 => proptest::collection::vec(any::<u8>(), 0..512)]
}

/// A binary STL: 80-byte header, a facet count that may lie, then facets
/// whose floats are mostly small and sometimes NaN, infinity or zero.
fn binary_stl() -> impl Strategy<Value = Vec<u8>> {
    let float = prop_oneof![
        8 => (-100i16..100).prop_map(|v| f32::from(v) / 4.0),
        1 => Just(f32::NAN),
        1 => Just(f32::INFINITY),
        1 => Just(0.0f32),
        1 => Just(f32::MAX),
    ];
    let facet = proptest::collection::vec(float, 12).prop_map(|f| {
        let mut v: Vec<u8> = f.iter().flat_map(|x| x.to_le_bytes()).collect();
        v.extend_from_slice(&[0, 0]);
        v
    });
    (
        proptest::collection::vec(facet, 0..6),
        proptest::option::of(any::<u32>()),
    )
        .prop_map(|(facets, lie)| {
            let mut v = vec![0u8; 80];
            let n = lie.unwrap_or(facets.len() as u32);
            v.extend_from_slice(&n.to_le_bytes());
            for f in facets {
                v.extend_from_slice(&f);
            }
            v
        })
}

fn ascii_stl() -> impl Strategy<Value = Vec<u8>> {
    let num = prop_oneof![8 => (-50i32..50).prop_map(|v| format!("{}", f64::from(v) / 4.0)), 1 => Just("nan".to_string()),
        1 => Just("inf".to_string()), 1 => Just("1e999".to_string()), 1 => Just("-0".to_string())];
    let facet = proptest::collection::vec(num, 9).prop_map(|n| {
        format!(
            "facet normal 0 0 1\nouter loop\nvertex {} {} {}\nvertex {} {} {}\nvertex {} {} {}\nendloop\nendfacet\n",
            n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7], n[8]
        )
    });
    (proptest::collection::vec(facet, 0..5), any::<bool>()).prop_map(|(f, end)| {
        let mut s = String::from("solid t\n");
        for x in f {
            s.push_str(&x);
        }
        if end {
            s.push_str("endsolid t\n");
        }
        s.into_bytes()
    })
}

fn obj() -> impl Strategy<Value = Vec<u8>> {
    let v = (-20i32..20, -20i32..20, -20i32..20).prop_map(|(x, y, z)| format!("v {x} {y} {z}\n"));
    let f = proptest::collection::vec(-6i32..8, 3..6).prop_map(|i| {
        let t: Vec<String> = i.iter().map(ToString::to_string).collect();
        format!("f {}\n", t.join(" "))
    });
    (
        proptest::collection::vec(v, 0..8),
        proptest::collection::vec(f, 0..6),
    )
        .prop_map(|(v, f)| {
            v.concat()
                .into_bytes()
                .into_iter()
                .chain(f.concat().into_bytes())
                .collect()
        })
}

fn step() -> impl Strategy<Value = Vec<u8>> {
    let line = prop_oneof![
        Just("#1=CARTESIAN_POINT('',(0.,0.,0.));".to_string()),
        Just("#2=DIRECTION('',(0.,0.,1.));".to_string()),
        Just("#3=AXIS2_PLACEMENT_3D('',#1,#2,$);".to_string()),
        Just("#4=PLANE('',#3);".to_string()),
        (0u32..9).prop_map(|n| format!("#{n}=ADVANCED_FACE('',(#{}),#4,.T.);", n + 1)),
        Just("#9=CLOSED_SHELL('',(#4,#4,#9));".to_string()),
        Just("#10=SI_UNIT(.MILLI.,.METRE.);".to_string()),
    ];
    (proptest::collection::vec(line, 0..10), any::<bool>()).prop_map(|(l, header)| {
        let mut s = String::new();
        if header {
            s.push_str(
                "ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n",
            );
        }
        s.push_str(&l.join("\n"));
        s.push_str("\nENDSEC;\nEND-ISO-10303-21;\n");
        s.into_bytes()
    })
}

fn stream() -> impl Strategy<Value = Vec<u8>> {
    let word = prop_oneof![
        "HSMW-CNC",
        "PARAM",
        "SECTION",
        "ENDSECTION",
        "TOOL",
        "RAPID",
        "FEED",
        "ARC",
        "CYCLE",
        "WARN",
        "START"
    ];
    let num = prop_oneof![8 => (-500i32..500).prop_map(|v| format!("{}", f64::from(v) / 8.0)), 1 => Just("nan".to_string()),
        1 => Just("inf".to_string()), 1 => Just("1e400".to_string())];
    let line = (word, proptest::collection::vec(num, 0..6))
        .prop_map(|(w, n)| format!("{w} {}\n", n.join(" ")));
    proptest::collection::vec(line, 0..12).prop_map(|l| l.concat().into_bytes())
}

proptest! {
    #![proptest_config(config())]
    #[test] fn stl_binary(d in binary_stl()) { check("stl_read", &d)?; }
    #[test] fn stl_ascii(d in ascii_stl()) { check("stl_read", &d)?; }
    #[test] fn stl_raw(d in raw()) { check("stl_read", &d)?; }
    #[test] fn obj_text(d in obj()) { check("obj_read", &d)?; }
    #[test] fn obj_raw(d in raw()) { check("obj_read", &d)?; }
    #[test] fn step_text(d in step()) { check("step_read", &d)?; }
    #[test] fn step_raw(d in raw()) { check("step_read", &d)?; }
    #[test] fn region_ops(d in raw()) { check("region_ops", &d)?; }
    #[test] fn kernel_region(d in raw()) { check("kernel_region", &d)?; }
    #[test] fn pocket_gen(d in raw()) { check("pocket_gen", &d)?; }
    #[test] fn contour_valid(d in raw()) { check("contour_valid", &d)?; }
    #[test] fn contour_gen(d in raw()) { check("contour_gen", &d)?; }
    #[test] fn params_validate(d in raw()) { check("params_validate", &d)?; }
    #[test] fn post_stream_text(d in stream()) { check("post_stream", &d)?; }
    #[test] fn post_stream_raw(d in raw()) { check("post_stream", &d)?; }
    #[test] fn pocket_to_nc(d in raw()) { check("pocket_to_nc", &d)?; }
}

/// `contour_valid` must reach a checked path for most inputs; if it drifts
/// back to refusals, the property would check nothing (the finding of the
/// review of PR #48). A fixed pseudo-random sequence, so the count is stable.
#[test]
fn contour_valid_reaches_paths() {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut reached = 0;
    for _ in 0..200 {
        let data: Vec<u8> = (0..40)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x >> 24) as u8
            })
            .collect();
        if never_crash::gen2d::contour_valid_path(&data) == Ok(true) {
            reached += 1;
        }
    }
    assert!(
        reached >= 100,
        "only {reached} of 200 inputs reached a path"
    );
}

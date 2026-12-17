//! `mold make --cavities 2|4` (CamCraftLabs#579): shot and clamp count every cavity and the
//! whole runner, and a layout whose shot, clamp or block does not fit the machine is refused
//! with the reason.

mod make_common;

use make_common::{part, settings};
use mold::fit::{Feed, Job, Tables};
use mold::make::{Made, make};

fn made_n(p: &str, machine: &str, material: &str, n: u32) -> Result<Made, String> {
    let mut s = settings(p, machine, material, false);
    s.cavities = n;
    make(&format!("{p}.brep.json"), &part(p), &s)
}

fn ok(p: &str, machine: &str, material: &str, n: u32) -> Made {
    made_n(p, machine, material, n).unwrap_or_else(|e| panic!("{p} x{n} on {machine}: {e}"))
}

#[test]
fn shot_and_clamp_count_every_cavity_and_the_runner() {
    let t = Tables::shipped().expect("tables");
    let tris = mold::make_checks::tris(&part("clean"));
    let mut shots = Vec::new();
    // LDPE needs 1.5-2 t/in2 (Rees and Catoen): two clean parts and their runner stay under
    // the Morgan's 20 t.
    for n in [1, 2] {
        let m = ok("clean", "morgan-g100t", "ldpe", n);
        let p = &m.plan;
        let feed_area: f64 = p
            .cuts
            .iter()
            .filter(|c| ["MOLD-SPRUE", "MOLD-RUNNER", "MOLD-GATE"].contains(&c.rule.as_str()))
            .filter(|c| c.piece != "Nozzle seat")
            .map(|c| c.shape.shadow_z())
            .sum();
        let job = Job {
            process: "injection".into(),
            material: "ldpe".into(),
            machine: "morgan-g100t".into(),
            pull: [0.0, 0.0, 1.0],
            cavities: n,
            feed: Feed {
                volume_mm3: p.feed_volume_mm3,
                projected_mm2: feed_area,
            },
            block_mm: None,
            flow: None,
        };
        let f = mold::fit::check(&tris, &job, &t).expect("fit");
        let nn = f64::from(n);
        assert!((f.shot_mm3 - (nn * f.part_volume_mm3 + p.feed_volume_mm3)).abs() < 1e-6);
        assert!((f.projected_mm2 - (nn * f.part_projected_mm2 + feed_area)).abs() < 1e-6);
        // clean is a 60 x 40 x 3 mm plate with rounded edges: about 7169 mm3 a part.
        assert!(
            (f.part_volume_mm3 - 7168.6).abs() < 1.0,
            "{}",
            f.part_volume_mm3
        );
        // The Morgan's 6 in3 holds the shot (Bryce vol. I p. 61), and its 20 t the clamp.
        assert!(f.shot_fraction.expect("share") < 0.8 && !f.shot_over);
        assert!(f.clamp_needed_t.expect("clamp").1 <= 20.0, "x{n}");
        shots.push((p.feed_volume_mm3, f.shot_mm3));
        // The fit of `make` itself finds no shot, clamp or size that will fail.
        assert!(
            !m.report.findings.iter().any(|x| {
                ["MOLD-CLAMP", "MOLD-SIZE"].contains(&x.rule_id.as_str())
                    && x.severity == findings::Severity::WillFail
            }),
            "x{n}"
        );
    }
    // Two cavities: a larger shot.
    assert!(shots[0].1 < shots[1].1, "{shots:?}");
    // Four: more runner than two.
    let (two, four) = (
        ok("clean", "tormach", "pp", 2),
        ok("clean", "tormach", "pp", 4),
    );
    assert!(two.plan.feed_volume_mm3 < four.plan.feed_volume_mm3);
}

#[test]
fn a_layout_that_does_not_fit_the_machine_is_refused_with_the_reason() {
    // The PIM-Shooter's 1.1 in3 barrel does not hold four clean parts (4 x 7.2 cm3).
    let e = made_n("clean", "pim-150a", "pp", 4).expect_err("shot");
    assert!(e.contains("does not fit") && e.contains("MOLD-SHOT"), "{e}");
    assert!(e.contains("use fewer cavities"), "{e}");
    // Two clean parts in PP need up to 3 t/in2 on 7.9 in2, above the Morgan's 20 t; in LDPE
    // four do.
    let e = made_n("clean", "morgan-g100t", "pp", 2).expect_err("clamp");
    assert!(
        e.contains("does not fit") && e.contains("MOLD-CLAMP"),
        "{e}"
    );
    let e = made_n("clean", "morgan-g100t", "ldpe", 4).expect_err("clamp");
    assert!(e.contains("MOLD-CLAMP"), "{e}");
    // A block larger than the machine's mold space refuses; a shot below the barrel's share
    // (a finding of its own) does not.
    let t = Tables::shipped().expect("tables");
    let tris = mold::make_checks::tris(&part("clean"));
    let mut job = Job {
        process: "injection".into(),
        material: "ldpe".into(),
        machine: "morgan-g100t".into(),
        pull: [0.0, 0.0, 1.0],
        cavities: 2,
        feed: Feed::default(),
        block_mm: Some([300.0, 150.0, 80.0]),
        flow: None,
    };
    let f = mold::fit::check(&tris, &job, &t).expect("fit");
    let why = mold::fit::refusal(&f).expect("size");
    assert!(why.contains("MOLD-SIZE"), "{why}");
    job.block_mm = Some([150.0, 100.0, 80.0]);
    let f = mold::fit::check(&tris, &job, &t).expect("fit");
    assert!(f.findings.iter().any(|x| x.rule_id == "MOLD-SHOT"));
    assert_eq!(mold::fit::refusal(&f), None);
    // A count other than 1, 2 or 4, and several cavities of a gravity mold, are refused.
    let e = made_n("clean", "morgan-g100t", "pp", 3).expect_err("three");
    assert!(e.contains("use 1, 2 or 4"), "{e}");
    let mut s = settings("thick", "gravity-permanent", "aluminium-a356", false);
    s.cavities = 2;
    let e = make("thick.brep.json", &part("thick"), &s).expect_err("gravity");
    assert!(e.contains("injection mold"), "{e}");
}

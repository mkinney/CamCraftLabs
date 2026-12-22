//! The triangle cap stops the STEP reader while it meshes, not after (CamCraftLabs#760): a small
//! file of many large faces must not use up the memory first.

#[allow(dead_code)]
mod stepgen;

use machinability_web::step::{self, DEFLECTION, ReadError, read_capped};
use std::path::Path;
use stepgen::{domes, saddle_block};

#[test]
fn the_reader_stops_at_the_first_face_over_the_cap() {
    let one = step::triangle_count(&step::read(&domes(1, 400.0, 200.0, false)).expect("one"));
    assert!(one > 500, "{one}");
    // Three good domes, then one that cannot be meshed: the reader that meshes every face first
    // ends on the broken one.
    let text = domes(3, 400.0, 200.0, true);
    let e = read_capped(&text, DEFLECTION, 3 * one).expect_err("a broken face");
    assert!(
        matches!(&e, ReadError::Other(e) if e.starts_with("face 6 ")),
        "{e:?}"
    );
    let most = 2 * one;
    let e = read_capped(&text, DEFLECTION, most).expect_err("over the cap");
    assert_eq!(e, ReadError::TooLarge { most });
    assert!(
        e.to_string()
            .contains(&format!("more than {most} mesh triangles")),
        "{e}"
    );
}

#[test]
fn edges_with_too_many_steps_stop_before_a_face_is_meshed() {
    // 12 straight edges, and a first face that cannot be meshed.
    let text = saddle_block([8.0, 12.0, 8.0, 12.0], 3.0);
    let e = read_capped(&text, DEFLECTION, 8).expect_err("a broken face");
    assert!(matches!(e, ReadError::Other(_)), "{e:?}");
    let e = read_capped(&text, DEFLECTION, 7).expect_err("over the cap");
    assert_eq!(e, ReadError::TooLarge { most: 7 });
}

#[test]
fn a_part_at_the_cap_is_read_and_one_triangle_less_refuses_it() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut read = 0;
    for dir in [
        "machinability/parts",
        "machinability/solidcraft",
        "mold/parts",
    ] {
        for e in std::fs::read_dir(data.join(dir)).expect(dir) {
            let path = e.expect("entry").path();
            if path.extension().is_none_or(|x| x != "step") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("text");
            let Ok(b) = step::read(&text) else {
                continue; // a part that the reader does not take
            };
            let n = step::triangle_count(&b);
            let name = path.display();
            assert!(read_capped(&text, DEFLECTION, n).is_ok(), "{name}: {n}");
            let e = read_capped(&text, DEFLECTION, n - 1).err();
            assert_eq!(e, Some(ReadError::TooLarge { most: n - 1 }), "{name}");
            read += 1;
        }
    }
    assert!(read > 40, "{read}");
}

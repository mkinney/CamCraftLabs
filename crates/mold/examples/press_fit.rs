//! Provenance: our own command wrapper around the sourced mold::fit rules.

use mold::fit::{Feed, Job, Tables, check};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 6 {
        return Err(
            "usage: press_fit PART.brep.json MACHINE MATERIAL CAVITIES FEED_MM3 FEED_AREA_MM2 (pull +Z)"
                .into(),
        );
    }
    let job = Job {
        process: "injection".into(),
        material: args[2].clone(),
        machine: args[1].clone(),
        pull: [0.0, 0.0, 1.0],
        cavities: args[3].parse().map_err(|_| "CAVITIES must be an integer")?,
        feed: Feed {
            volume_mm3: args[4].parse().map_err(|_| "FEED_MM3 must be a number")?,
            projected_mm2: args[5]
                .parse()
                .map_err(|_| "FEED_AREA_MM2 must be a number")?,
        },
        block_mm: None,
        flow: None,
    };
    let text = std::fs::read_to_string(&args[0]).map_err(|e| format!("{}: {e}", args[0]))?;
    let (tris, _) = mold::mesh::from_reader_json(&text)?;
    let fit = check(&tris, &job, &Tables::shipped()?)?;
    println!("Shot including feed: {:.2} mm3", fit.shot_mm3);
    print!("{}", findings::render_markdown(&fit.findings));
    for note in fit.notes {
        println!("Missing-data note: {note}");
    }
    Ok(())
}

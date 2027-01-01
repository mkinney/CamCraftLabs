//! The advice for the pour (CamCraftLabs#1406, part B): which processes have it, the safety lines
//! first and each with a public page, one person's practice with its place in the video, and no
//! pouring temperature. Provenance: our own tests.

use mold::pour::{Advice, Pour, advice};

const PROCESSES: [&str; 3] = ["gravity-sand", "gravity-permanent", "zamak-gravity"];

fn pour(process: &str) -> Pour {
    advice(process).expect("advice").expect("a process with it")
}

fn is_video(url: &str) -> bool {
    url.starts_with("https://youtu.be/") && url.contains("?t=")
}

fn urls(a: &Advice) -> Vec<&str> {
    a.sources.iter().filter_map(|s| s.url.as_deref()).collect()
}

#[test]
fn only_sand_and_metal_molds_have_advice() {
    for id in mold::data::processes().expect("processes").rows.keys() {
        let has = advice(id).expect("advice").is_some();
        // A silicone mold has advice of its own (CamCraftLabs#961, tests/silicone_check.rs).
        let wanted = PROCESSES.contains(&&**id) || id == mold::silicone_check::PROCESS;
        assert_eq!(has, wanted, "{id}");
    }
}

#[test]
fn the_safety_lines_stand_first_and_each_has_a_public_page() {
    for process in PROCESSES {
        let steps = pour(process).steps;
        let safe = steps.iter().take_while(|s| s.safety).count();
        assert_eq!(safe, 6, "{process}");
        assert!(steps[safe..].iter().all(|s| !s.safety), "{process}");
        for s in &steps[..safe] {
            assert!(urls(s).iter().any(|u| !is_video(u)), "{}", s.line);
        }
        let lines: Vec<&str> = steps[..safe].iter().map(|s| s.line.as_str()).collect();
        for (line, word) in lines.iter().zip([
            "must be dry",
            "never over bare concrete",
            "face shield",
            "Nobody stands in line",
            "Never bring water",
            "ventilation",
        ]) {
            assert!(line.contains(word), "{line}");
        }
    }
}

#[test]
fn every_step_has_a_source_and_one_persons_practice_names_the_place_in_the_video() {
    for process in PROCESSES {
        for s in pour(process).steps {
            assert!(!s.sources.is_empty(), "{}", s.line);
            if s.more.contains("founder") {
                assert!(urls(&s).into_iter().any(is_video), "{}", s.line);
            }
            // A step with no source but the videos says that it is one founder's practice.
            if s.sources
                .iter()
                .all(|x| x.url.as_deref().is_some_and(is_video))
            {
                assert!(s.more.contains("founder"), "{}", s.line);
            }
        }
    }
}

#[test]
fn a_step_where_sources_differ_has_both_sides() {
    for process in PROCESSES {
        let steps = pour(process).steps;
        let differ: Vec<_> = steps
            .iter()
            .filter(|s| s.line.contains("Sources differ"))
            .collect();
        assert!(!differ.is_empty(), "{process}");
        for s in differ {
            assert!(
                s.more.contains("For ") && s.more.contains("Against it"),
                "{}",
                s.more
            );
            assert!(s.sources.len() >= 2, "{}", s.line);
        }
    }
}

#[test]
fn no_text_gives_a_temperature() {
    for process in PROCESSES {
        for s in pour(process).steps {
            let text = format!(" {} {} ", s.line, s.more);
            for unit in [
                "°",
                " deg ",
                " C ",
                " F ",
                " C.",
                " F.",
                "Celsius",
                "Fahrenheit",
            ] {
                assert!(!text.contains(unit), "{unit}: {text}");
            }
        }
    }
}

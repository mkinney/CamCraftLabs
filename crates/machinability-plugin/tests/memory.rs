//! The memory a rating takes (CamCraftLabs#315): the largest stored SolidCraft part, rated the
//! plugin's way, stays under a bound well below the old peak. The peak is counted by a global
//! allocator of this test binary only; the wasm build's own peak is measured in CI (the
//! `machinability: N faces, usage {...}` lines of `plugin test`, checked by `plugin_ci.py usage`).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator unchanged; the counters only add up sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let n = NOW.fetch_add(l.size(), Ordering::SeqCst) + l.size();
        PEAK.fetch_max(n, Ordering::SeqCst);
        // SAFETY: the caller's layout, passed on.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Ordering::SeqCst);
        // SAFETY: `p` came from `alloc` above with the same layout.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

/// Bytes above the start that the rating of `rel` (a STEP file of data/machinability) peaks at.
fn peak_of(rel: &str) -> usize {
    let path = format!(
        "{}/../../data/machinability/{rel}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("STEP file");
    // Six sides, the most grids of the plugin's settings but 3+2.
    let s = machinability::Settings {
        directions: machinability::settings::six_axes(),
        ..Default::default()
    };
    let start = NOW.load(Ordering::SeqCst);
    PEAK.store(start, Ordering::SeqCst);
    let rated = machinability_plugin::rate(&text, &s, &["Plate".into()], &[]).expect("rate");
    let peak = PEAK.load(Ordering::SeqCst) - start;
    drop(rated);
    peak
}

#[test]
fn rating_the_slot_plate_stays_under_the_bound() {
    // slot_plate (78 faces, 220,604 surface samples) peaked at 25.3 MB before CamCraftLabs#315,
    // when the sample list grew by doubling and the grids of all directions were held at once.
    let peak = peak_of("solidcraft/slot_plate.step");
    let bound = 20_000_000;
    eprintln!("slot_plate: rating peaked at {:.1} MB", peak as f64 / 1e6);
    assert!(
        peak < bound,
        "rating slot_plate peaked at {:.1} MB, over the {:.1} MB bound",
        peak as f64 / 1e6,
        bound as f64 / 1e6
    );
}

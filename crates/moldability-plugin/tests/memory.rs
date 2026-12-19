//! The memory a check takes (CamCraftLabs#760): the estimate is above the measured peak, a design
//! that does not fit is refused before the check or the mold's plan. The peak is counted by a
//! global allocator of this test binary only, so this file has one test.

#[allow(dead_code)]
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use machinability_plugin::Memory;
use moldability_plugin::{check_within, make_mold, memory, read_step};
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

/// The result of `f` and the bytes above the start that it peaks at.
fn peak<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let start = NOW.load(Ordering::SeqCst);
    PEAK.store(start, Ordering::SeqCst);
    let out = f();
    (out, PEAK.load(Ordering::SeqCst) - start)
}

fn part(rel: &str) -> String {
    let path = format!("{}/../../data/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).expect("STEP file")
}

#[test]
fn the_estimate_covers_the_measured_peak_and_refuses_before_the_check() {
    let s = mold::Settings::default();
    let bodies = ["Part".to_string()];
    let parts = [
        ("boss", part("mold/solidcraft/boss.step")),
        ("filleted", part("mold/solidcraft/filleted.step")),
        (
            "slot_plate",
            part("machinability/solidcraft/slot_plate.step"),
        ),
        ("dome", stepgen::domes(1, 400.0, 200.0, false)),
    ];
    let choice = (Some("morgan-g100t"), None);
    for (name, text) in &parts {
        let need = memory::need(&read_step(text).expect("read"), &s);
        let room = |free: usize| {
            let limit = 512 << 20;
            Some(Memory { free, limit })
        };
        let (checked, used) = peak(|| check_within(text, &s, &[], &bodies, &[], room(need)));
        assert!(checked.is_ok(), "{name}: {:?}", checked.err());
        let (made, making) =
            peak(|| make_mold::plan_within(text, &s, &[], choice, &bodies, &[], room(need)));
        assert!(made.is_ok(), "{name}: {:?}", made.err());
        let most = used.max(making);
        eprintln!("{name}: the check took {used}, the mold's plan {making}, estimate {need}");
        assert!(most < need && need < 6 * most, "{name}: {most} and {need}");

        let (checked, reading) = peak(|| check_within(text, &s, &[], &bodies, &[], room(need - 1)));
        let e = checked.err().expect("refused");
        assert!(e.contains("too large for the plugin's memory"), "{e}");
        assert!(e.contains("of the 512 MiB"), "{e}");
        assert!(reading < used, "{name}: {reading} before the refusal");
        let made = make_mold::plan_within(text, &s, &[], choice, &bodies, &[], room(need - 1));
        assert_eq!(made.err(), Some(e), "{name}");
    }
}

//! Sort independently collected fragments at compile time. Provenance: our own insertion sort.

const fn greater(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
        i += 1;
    }
    a.len() > b.len()
}

pub(super) const fn sorted<const N: usize>(
    mut entries: [(&'static str, &'static str); N],
) -> [(&'static str, &'static str); N] {
    let mut i = 1;
    while i < N {
        let mut j = i;
        while j > 0 && greater(entries[j - 1].0, entries[j].0) {
            entries.swap(j - 1, j);
            j -= 1;
        }
        i += 1;
    }
    entries
}

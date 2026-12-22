//! Sort independently collected fragments at compile time. Provenance: our own stable bottom-up merge sort.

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
    let mut buffer = entries;
    let mut width = 1;
    while width < N {
        let mut start = 0;
        while start < N {
            let middle = if N - start < width { N } else { start + width };
            let end = if N - middle < width {
                N
            } else {
                middle + width
            };
            let (mut left, mut right, mut dest) = (start, middle, start);
            while dest < end {
                if left < middle && (right == end || !greater(entries[left].0, entries[right].0)) {
                    buffer[dest] = entries[left];
                    left += 1;
                } else {
                    buffer[dest] = entries[right];
                    right += 1;
                }
                dest += 1;
            }
            start = end;
        }
        entries = buffer;
        if width > N / 2 {
            break;
        }
        width *= 2;
    }
    entries
}

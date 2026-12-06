//! Turns fuzz bytes into the awkward numbers and shapes that the targets use.
//! Provenance: our own harness code. The special values are the usual
//! floating-point edge cases (IEEE 754): zero, negative zero, NaN, infinity,
//! subnormal, huge.

/// A cursor over the input. Past the end it yields zeros, so a short input is
/// still a complete input.
pub struct Bytes<'a> {
    data: &'a [u8],
    at: usize,
}

const SPECIAL: [f64; 14] = [
    0.0,
    -0.0,
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::MIN_POSITIVE,
    1e-12,
    -1.0,
    1e6,
    1e9,
    -1e9,
    1e300,
    -1e300,
    f64::MAX,
];

impl<'a> Bytes<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Bytes { data, at: 0 }
    }

    pub fn u8(&mut self) -> u8 {
        let b = self.data.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        b
    }

    /// A count in `0..=max`.
    pub fn count(&mut self, max: usize) -> usize {
        usize::from(self.u8()) % (max + 1)
    }

    pub fn flag(&mut self) -> bool {
        self.u8() & 1 == 1
    }

    /// A coordinate in mm: mostly a small value on a 0.25 mm grid (so loops
    /// touch and cross), sometimes a special value, sometimes raw bits.
    pub fn coord(&mut self) -> f64 {
        match self.u8() {
            0..=199 => f64::from(i8::from_ne_bytes([self.u8()])) / 4.0,
            200..=239 => SPECIAL[usize::from(self.u8()) % SPECIAL.len()],
            _ => {
                let mut raw = [0u8; 8];
                for b in &mut raw {
                    *b = self.u8();
                }
                f64::from_bits(u64::from_le_bytes(raw))
            }
        }
    }

    /// A positive-leaning dimension in mm (a diameter, a step): usually
    /// 0.1 to 25, sometimes a special value.
    pub fn dim(&mut self) -> f64 {
        match self.u8() {
            0..=219 => (f64::from(self.u8()) + 1.0) / 10.0,
            _ => self.coord(),
        }
    }

    /// Everything that is left.
    pub fn rest(&mut self) -> &'a [u8] {
        let r = self.data.get(self.at..).unwrap_or(&[]);
        self.at = self.data.len();
        r
    }
}

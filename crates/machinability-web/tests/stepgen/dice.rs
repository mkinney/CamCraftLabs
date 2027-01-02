//! Random numbers that are the same on each machine, for the random parts of CamCraftLabs#1617.
//! Provenance: our own code after the published SplitMix64.

/// SplitMix64 (Steele, Lea and Flood, 2014): the same numbers on each machine.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn from(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.roll()
    }
    /// As many between 0.01 and 0.1 as between 0.1 and 1.
    pub fn scale(&mut self, a: f64, b: f64) -> f64 {
        (self.from(a.ln(), b.ln())).exp()
    }
    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.roll() * of.len() as f64) as usize % of.len()]
    }
}

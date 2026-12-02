//! Deterministic RNG (SplitMix64) + FNV-1a hashing helpers.
//!
//! No `rand` crate, no `HashMap` iteration: everything here is seeded purely
//! from the world seed and tick, guaranteeing bit-exact replays
//! (`SPEC.md` §1 tenet 2).

/// SplitMix64 — tiny, fast, fully deterministic 64-bit PRNG.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform `0.0..=1.0`.
    pub fn next_f32(&mut self) -> f32 {
        // Top 24 bits for a clean f32 mantissa.
        (self.next_u64() >> 40) as f32 / ((1u64 << 24) - 1) as f32
    }

    /// Uniform `min..=max` (inclusive) integer.
    pub fn next_range(&mut self, min: i64, max: i64) -> i64 {
        if max <= min {
            return min;
        }
        min + (self.next_u64() % ((max - min + 1) as u64)) as i64
    }

    /// Current raw stream position (for state hashing / determinism checks).
    pub fn state(&self) -> u64 {
        self.state
    }
}

/// FNV-1a 64-bit incremental hasher for deterministic state hashing.
#[derive(Debug, Clone)]
pub struct Fnv1a {
    pub hash: u64,
}

impl Fnv1a {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01B3;

    pub fn new() -> Self {
        Fnv1a { hash: Self::OFFSET }
    }

    pub fn write_u64(&mut self, v: u64) {
        for byte in v.to_le_bytes() {
            self.hash ^= byte as u64;
            self.hash = self.hash.wrapping_mul(Self::PRIME);
        }
    }

    pub fn write_u32(&mut self, v: u32) {
        self.write_u64(v as u64);
    }

    pub fn write_i32(&mut self, v: i32) {
        self.write_u64(v as u32 as u64);
    }

    pub fn write_u16(&mut self, v: u16) {
        self.write_u64(v as u64);
    }

    pub fn write_u8(&mut self, v: u8) {
        self.write_u64(v as u64);
    }

    pub fn write_f32(&mut self, v: f32) {
        // Deterministic bit pattern (canonicalizes -0.0).
        self.write_u64(v.to_bits() as u64);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.write_u64(v as u64);
    }

    pub fn write_str(&mut self, s: &str) {
        self.write_u64(s.len() as u64);
        for byte in s.bytes() {
            self.hash ^= byte as u64;
            self.hash = self.hash.wrapping_mul(Self::PRIME);
        }
    }
}

impl Default for Fnv1a {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic_for_seed() {
        let mut a = Rng::new(12345);
        let mut b = Rng::new(12345);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn rng_streams_differ_across_seeds() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn fnv_is_deterministic() {
        let mut a = Fnv1a::new();
        let mut b = Fnv1a::new();
        a.write_str("hello");
        b.write_str("hello");
        a.write_f32(3.5);
        b.write_f32(3.5);
        assert_eq!(a.hash, b.hash);
    }
}

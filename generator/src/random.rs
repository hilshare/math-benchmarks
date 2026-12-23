//! The random inputs: xorshift32, seeded from the task name, so every task draws its own fixed
//! sequence.

pub struct Random {
    state: u32,
}

impl Random {
    /// Seeds from the FNV-1a 32-bit hash of `name`.
    pub fn for_task(name: &str) -> Random {
        let mut hash: u32 = 0x811C_9DC5;
        for byte in name.bytes() {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(0x0100_0193);
        }
        Random { state: hash }
    }

    /// xorshift32: `x ^= x << 13; x ^= x >> 17; x ^= x << 5`.
    pub fn next(&mut self) -> u32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        self.state
    }

    /// `low + (high − low) × (next() >> 8) / 2²⁴`, in [low, high).
    pub fn uniform(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.next() >> 8) / 16_777_216.0
    }
}

//! Length counter: silences a channel after a given duration
//!
//! Loaded from a table when the channel last register is written, and decremented
//! on every half frame unless halted. See https://www.nesdev.org/wiki/APU_Length_Counter

const LENGTH_TABLE: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];

#[derive(Default)]
pub struct LengthCounter {
    enabled: bool,
    pub halted: bool,
    counter: u8,
}

impl LengthCounter {
    /// Enable flag from $4015. Disabling a channel clears its counter immediately
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.counter = 0;
        }
    }

    /// Load from the 5-bit index (bits 3-7 of the channel last register). Ignored when disabled
    pub fn load(&mut self, index: u8) {
        if self.enabled {
            self.counter = LENGTH_TABLE[(index & 0x1f) as usize];
        }
    }

    /// Clocked on every half frame
    pub fn clock(&mut self) {
        if !self.halted && self.counter > 0 {
            self.counter -= 1;
        }
    }

    pub fn is_active(&self) -> bool {
        self.counter > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_is_ignored_when_disabled() {
        let mut length = LengthCounter::default();
        length.load(1);
        assert!(!length.is_active());
        length.set_enabled(true);
        length.load(1); // 254
        assert!(length.is_active());
        length.set_enabled(false);
        assert!(!length.is_active());
    }

    #[test]
    fn counts_down_unless_halted() {
        let mut length = LengthCounter::default();
        length.set_enabled(true);
        length.load(3); // 2
        length.halted = true;
        length.clock();
        assert!(length.is_active());
        length.halted = false;
        length.clock();
        length.clock();
        assert!(!length.is_active());
    }
}

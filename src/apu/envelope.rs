//! Envelope generator, shared by the pulse and noise channels
//!
//! Gives either a constant volume, or a decaying volume (15 down to 0, optionally looping)
//! clocked by the frame counter quarter frames. See https://www.nesdev.org/wiki/APU_Envelope

#[derive(Default)]
pub struct Envelope {
    /// Set by a write to the channel 4th register: restarts the decay on next quarter frame
    start: bool,
    /// Loop flag, also the length counter halt flag
    pub looping: bool,
    constant_volume: bool,
    /// Constant volume, or decay period
    volume: u8,
    divider: u8,
    decay_level: u8,
}

impl Envelope {
    /// Write of bits --LC VVVV of the channel first register
    pub fn write(&mut self, value: u8) {
        self.looping = value & 0x20 != 0;
        self.constant_volume = value & 0x10 != 0;
        self.volume = value & 0x0f;
    }

    pub fn restart(&mut self) {
        self.start = true;
    }

    /// Clocked on every quarter frame
    pub fn clock(&mut self) {
        if self.start {
            self.start = false;
            self.decay_level = 15;
            self.divider = self.volume;
        } else if self.divider == 0 {
            self.divider = self.volume;
            if self.decay_level > 0 {
                self.decay_level -= 1;
            } else if self.looping {
                self.decay_level = 15;
            }
        } else {
            self.divider -= 1;
        }
    }

    /// Current volume, 0 to 15
    pub fn output(&self) -> u8 {
        if self.constant_volume {
            self.volume
        } else {
            self.decay_level
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decays_from_15_and_stops_at_0() {
        let mut envelope = Envelope::default();
        envelope.write(0x00); // Decay, period 0: one step per quarter frame
        envelope.restart();
        envelope.clock();
        assert_eq!(envelope.output(), 15);
        for _ in 0..20 {
            envelope.clock();
        }
        assert_eq!(envelope.output(), 0);
    }

    #[test]
    fn loops_back_to_15() {
        let mut envelope = Envelope::default();
        envelope.write(0x20); // Loop
        envelope.restart();
        for _ in 0..17 {
            envelope.clock();
        }
        assert_eq!(envelope.output(), 15);
    }

    #[test]
    fn constant_volume() {
        let mut envelope = Envelope::default();
        envelope.write(0x1a);
        envelope.clock();
        assert_eq!(envelope.output(), 10);
    }
}

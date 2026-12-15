//! Noise channel at $400C-$400F
//!
//! A 15-bit linear feedback shift register gives pseudo-random bits, either a long
//! sequence (white noise) or a short one (metallic tone).
//! See https://www.nesdev.org/wiki/APU_Noise
use super::envelope::Envelope;
use super::length_counter::LengthCounter;

/// Timer periods in CPU cycles (NTSC)
const PERIOD_TABLE: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

pub struct Noise {
    pub envelope: Envelope,
    pub length_counter: LengthCounter,
    short_mode: bool,
    timer_period: u16,
    timer: u16,
    shift_register: u16,
}

impl Noise {
    pub fn new() -> Noise {
        Noise {
            envelope: Envelope::default(),
            length_counter: LengthCounter::default(),
            short_mode: false,
            timer_period: PERIOD_TABLE[0],
            timer: 0,
            shift_register: 1, // Loaded with 1 at power on
        }
    }

    /// Register write, `register` from 0 to 3
    pub fn write(&mut self, register: u16, value: u8) {
        match register {
            // --LC VVVV: length counter halt / envelope loop, constant volume, volume
            0 => {
                self.length_counter.halted = value & 0x20 != 0;
                self.envelope.write(value);
            }
            1 => (), // Unused
            // M--- PPPP: mode, period index
            2 => {
                self.short_mode = value & 0x80 != 0;
                self.timer_period = PERIOD_TABLE[(value & 0x0f) as usize];
            }
            // LLLL L---: length counter load
            _ => {
                self.length_counter.load(value >> 3);
                self.envelope.restart();
            }
        }
    }

    /// Clocked every CPU cycle (periods are given in CPU cycles)
    pub fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.timer_period - 1;
            let other_bit = if self.short_mode { 6 } else { 1 };
            let feedback = (self.shift_register ^ (self.shift_register >> other_bit)) & 1;
            self.shift_register = (self.shift_register >> 1) | (feedback << 14);
        } else {
            self.timer -= 1;
        }
    }

    /// Current output level, 0 to 15
    pub fn output(&self) -> u8 {
        if !self.length_counter.is_active() || self.shift_register & 1 != 0 {
            0
        } else {
            self.envelope.output()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Number of steps before the shift register comes back to its initial value
    fn sequence_length(short_mode: bool) -> usize {
        let mut noise = Noise::new();
        noise.write(2, if short_mode { 0x80 } else { 0x00 });
        let mut steps = 0;
        loop {
            for _ in 0..4 {
                noise.clock_timer();
            }
            steps += 1;
            if noise.shift_register == 1 || steps > 40000 {
                return steps;
            }
        }
    }

    #[test]
    fn long_and_short_sequences() {
        assert_eq!(sequence_length(false), 32767);
        assert!(sequence_length(true) <= 93);
    }
}

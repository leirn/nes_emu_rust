//! Triangle channel at $4008-$400B
//!
//! No volume control: a 32-step sequencer outputs 15..0 then 0..15. A linear counter
//! adds a finer duration control on top of the length counter.
//! See https://www.nesdev.org/wiki/APU_Triangle
use super::length_counter::LengthCounter;

const SEQUENCE: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
    13, 14, 15,
];

#[derive(Default)]
pub struct Triangle {
    pub length_counter: LengthCounter,

    /// Also the length counter halt flag
    control: bool,
    linear_counter_period: u8,
    linear_counter: u8,
    linear_counter_reload: bool,

    timer_period: u16,
    timer: u16,
    sequence_step: u8,
}

impl Triangle {
    /// Register write, `register` from 0 to 3
    pub fn write(&mut self, register: u16, value: u8) {
        match register {
            // CRRR RRRR: control / length counter halt, linear counter reload value
            0 => {
                self.control = value & 0x80 != 0;
                self.length_counter.halted = self.control;
                self.linear_counter_period = value & 0x7f;
            }
            1 => (), // Unused
            // Timer low bits
            2 => self.timer_period = (self.timer_period & 0x0700) | value as u16,
            // LLLL LTTT: length counter load, timer high bits
            _ => {
                self.timer_period = (self.timer_period & 0x00ff) | ((value as u16 & 0x07) << 8);
                self.length_counter.load(value >> 3);
                self.linear_counter_reload = true;
            }
        }
    }

    /// Clocked every CPU cycle (twice as fast as the other channels)
    pub fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.timer_period;
            // The sequencer only moves when both counters are running
            if self.length_counter.is_active() && self.linear_counter > 0 {
                self.sequence_step = (self.sequence_step + 1) & 0x1f;
            }
        } else {
            self.timer -= 1;
        }
    }

    /// Clocked on every quarter frame
    pub fn clock_linear_counter(&mut self) {
        if self.linear_counter_reload {
            self.linear_counter = self.linear_counter_period;
        } else if self.linear_counter > 0 {
            self.linear_counter -= 1;
        }
        if !self.control {
            self.linear_counter_reload = false;
        }
    }

    /// Current output level, 0 to 15
    pub fn output(&self) -> u8 {
        // Ultrasonic periods are inaudible on hardware but would sound like a click here:
        // output the middle level instead
        if self.timer_period < 2 {
            return 7;
        }
        // When stopped, the channel holds its last level (it is not silenced)
        SEQUENCE[self.sequence_step as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequencer_needs_both_counters() {
        let mut triangle = Triangle::default();
        triangle.length_counter.set_enabled(true);
        triangle.write(0, 0x00); // Linear counter reload value 0
        triangle.write(2, 0x10);
        triangle.write(3, 0x08);
        triangle.clock_linear_counter();
        let level = triangle.output();
        for _ in 0..100 {
            triangle.clock_timer();
        }
        assert_eq!(triangle.output(), level);

        triangle.write(0, 0x7f);
        triangle.write(3, 0x08); // Sets the reload flag
        triangle.clock_linear_counter();
        for _ in 0..=0x10 {
            triangle.clock_timer();
        }
        assert_ne!(triangle.output(), level);
    }
}

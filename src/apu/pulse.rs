//! Pulse (square wave) channels at $4000-$4003 and $4004-$4007
//!
//! A timer divides the clock to set the pitch, an 8-step sequencer outputs the
//! duty cycle, the envelope gives the volume and the sweep unit bends the pitch.
//! See https://www.nesdev.org/wiki/APU_Pulse
use super::envelope::Envelope;
use super::length_counter::LengthCounter;

const DUTY_TABLE: [[u8; 8]; 4] = [
    [0, 1, 0, 0, 0, 0, 0, 0], // 12.5%
    [0, 1, 1, 0, 0, 0, 0, 0], // 25%
    [0, 1, 1, 1, 1, 0, 0, 0], // 50%
    [1, 0, 0, 1, 1, 1, 1, 1], // 25% negated
];

pub struct Pulse {
    /// Pulse 1 negates with one's complement, pulse 2 with two's complement
    is_pulse_1: bool,
    pub envelope: Envelope,
    pub length_counter: LengthCounter,

    duty: u8,
    sequence_step: u8,
    timer_period: u16,
    timer: u16,

    sweep_enabled: bool,
    sweep_period: u8,
    sweep_negate: bool,
    sweep_shift: u8,
    sweep_divider: u8,
    sweep_reload: bool,
}

impl Pulse {
    pub fn new(is_pulse_1: bool) -> Pulse {
        Pulse {
            is_pulse_1,
            envelope: Envelope::default(),
            length_counter: LengthCounter::default(),
            duty: 0,
            sequence_step: 0,
            timer_period: 0,
            timer: 0,
            sweep_enabled: false,
            sweep_period: 0,
            sweep_negate: false,
            sweep_shift: 0,
            sweep_divider: 0,
            sweep_reload: false,
        }
    }

    /// Register write, `register` from 0 to 3
    pub fn write(&mut self, register: u16, value: u8) {
        match register {
            // DDLC VVVV: duty, length counter halt / envelope loop, constant volume, volume
            0 => {
                self.duty = value >> 6;
                self.length_counter.halted = value & 0x20 != 0;
                self.envelope.write(value);
            }
            // EPPP NSSS: sweep enabled, period, negate, shift
            1 => {
                self.sweep_enabled = value & 0x80 != 0;
                self.sweep_period = (value >> 4) & 0x07;
                self.sweep_negate = value & 0x08 != 0;
                self.sweep_shift = value & 0x07;
                self.sweep_reload = true;
            }
            // Timer low bits
            2 => self.timer_period = (self.timer_period & 0x0700) | value as u16,
            // LLLL LTTT: length counter load, timer high bits. Restarts the note
            _ => {
                self.timer_period = (self.timer_period & 0x00ff) | ((value as u16 & 0x07) << 8);
                self.length_counter.load(value >> 3);
                self.sequence_step = 0;
                self.envelope.restart();
            }
        }
    }

    /// Clocked every APU cycle (2 CPU cycles)
    pub fn clock_timer(&mut self) {
        if self.timer == 0 {
            self.timer = self.timer_period;
            self.sequence_step = (self.sequence_step + 1) & 0x07;
        } else {
            self.timer -= 1;
        }
    }

    /// Period the sweep unit is aiming at
    fn sweep_target_period(&self) -> u16 {
        let change = self.timer_period >> self.sweep_shift;
        if self.sweep_negate {
            let change = if self.is_pulse_1 { change + 1 } else { change };
            self.timer_period.saturating_sub(change)
        } else {
            self.timer_period + change
        }
    }

    /// The channel is silenced for too low or too high periods, even when the sweep is disabled
    fn is_muted(&self) -> bool {
        self.timer_period < 8 || self.sweep_target_period() > 0x7ff
    }

    /// Clocked on every half frame
    pub fn clock_sweep(&mut self) {
        if self.sweep_divider == 0 && self.sweep_enabled && self.sweep_shift > 0 && !self.is_muted()
        {
            self.timer_period = self.sweep_target_period();
        }
        if self.sweep_divider == 0 || self.sweep_reload {
            self.sweep_divider = self.sweep_period;
            self.sweep_reload = false;
        } else {
            self.sweep_divider -= 1;
        }
    }

    /// Current output level, 0 to 15
    pub fn output(&self) -> u8 {
        if !self.length_counter.is_active()
            || self.is_muted()
            || DUTY_TABLE[self.duty as usize][self.sequence_step as usize] == 0
        {
            0
        } else {
            self.envelope.output()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing_pulse(is_pulse_1: bool) -> Pulse {
        let mut pulse = Pulse::new(is_pulse_1);
        pulse.length_counter.set_enabled(true);
        pulse.write(0, 0b1011_1111); // 50% duty, constant volume 15
        pulse.write(2, 0x00);
        pulse.write(3, 0x09); // Period $100
        pulse
    }

    #[test]
    fn square_wave_alternates() {
        let mut pulse = playing_pulse(false);
        let mut levels = Vec::new();
        for _ in 0..8 {
            levels.push(pulse.output());
            for _ in 0..=0x100 {
                pulse.clock_timer();
            }
        }
        assert_eq!(levels.iter().filter(|&&level| level == 15).count(), 4);
        assert_eq!(levels.iter().filter(|&&level| level == 0).count(), 4);
    }

    #[test]
    fn low_period_is_muted() {
        let mut pulse = playing_pulse(false);
        pulse.write(2, 0x05);
        pulse.write(3, 0x08);
        for _ in 0..16 {
            assert_eq!(pulse.output(), 0);
            pulse.clock_timer();
        }
    }

    #[test]
    fn sweep_negate_differs_between_pulse_1_and_2() {
        let mut pulse_1 = playing_pulse(true);
        let mut pulse_2 = playing_pulse(false);
        for pulse in [&mut pulse_1, &mut pulse_2] {
            pulse.write(1, 0b1000_1001); // Enabled, period 0, negate, shift 1
        }
        assert_eq!(pulse_1.sweep_target_period(), 0x100 - 0x80 - 1);
        assert_eq!(pulse_2.sweep_target_period(), 0x100 - 0x80);
    }
}

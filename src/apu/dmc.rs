//! Delta modulation channel (DMC) at $4010-$4013
//!
//! Plays 1-bit delta encoded samples read directly from the cartridge: each bit moves
//! the 7-bit output level up or down by 2. The APU cannot read memory itself, so the
//! bus fetches the bytes requested by `needs_sample` and hands them over with `load_sample`.
//! See https://www.nesdev.org/wiki/APU_DMC

/// Timer periods in CPU cycles (NTSC)
const RATE_TABLE: [u16; 16] = [
    428, 380, 340, 320, 286, 254, 226, 214, 190, 160, 142, 128, 106, 84, 72, 54,
];

pub struct Dmc {
    irq_enabled: bool,
    pub irq_flag: bool,
    looping: bool,
    timer_period: u16,
    timer: u16,

    sample_address: u16,
    sample_length: u16,
    current_address: u16,
    bytes_remaining: u16,
    sample_buffer: Option<u8>,

    shift_register: u8,
    bits_remaining: u8,
    silence: bool,
    output_level: u8,
}

impl Dmc {
    pub fn new() -> Dmc {
        Dmc {
            irq_enabled: false,
            irq_flag: false,
            looping: false,
            timer_period: RATE_TABLE[0],
            timer: 0,
            sample_address: 0xc000,
            sample_length: 1,
            current_address: 0xc000,
            bytes_remaining: 0,
            sample_buffer: None,
            shift_register: 0,
            bits_remaining: 8,
            silence: true,
            output_level: 0,
        }
    }

    /// Register write, `register` from 0 to 3
    pub fn write(&mut self, register: u16, value: u8) {
        match register {
            // IL-- RRRR: IRQ enabled, loop, rate index
            0 => {
                self.irq_enabled = value & 0x80 != 0;
                if !self.irq_enabled {
                    self.irq_flag = false;
                }
                self.looping = value & 0x40 != 0;
                self.timer_period = RATE_TABLE[(value & 0x0f) as usize];
            }
            // -DDD DDDD: direct load of the output level
            1 => self.output_level = value & 0x7f,
            // Sample address = $C000 + A * 64
            2 => self.sample_address = 0xc000 | ((value as u16) << 6),
            // Sample length = L * 16 + 1 bytes
            _ => self.sample_length = ((value as u16) << 4) | 1,
        }
    }

    /// Enable flag from $4015
    pub fn set_enabled(&mut self, enabled: bool) {
        self.irq_flag = false;
        if !enabled {
            self.bytes_remaining = 0;
        } else if self.bytes_remaining == 0 {
            self.restart();
        }
    }

    fn restart(&mut self) {
        self.current_address = self.sample_address;
        self.bytes_remaining = self.sample_length;
    }

    pub fn is_active(&self) -> bool {
        self.bytes_remaining > 0
    }

    /// Address of the next sample byte when the buffer needs one
    pub fn needs_sample(&self) -> Option<u16> {
        if self.sample_buffer.is_none() && self.bytes_remaining > 0 {
            Some(self.current_address)
        } else {
            None
        }
    }

    /// Sample byte read by the bus at the address given by `needs_sample`
    pub fn load_sample(&mut self, value: u8) {
        self.sample_buffer = Some(value);
        // Address wraps from $FFFF to $8000
        self.current_address = self.current_address.checked_add(1).unwrap_or(0x8000);
        self.bytes_remaining -= 1;
        if self.bytes_remaining == 0 {
            if self.looping {
                self.restart();
            } else if self.irq_enabled {
                self.irq_flag = true;
            }
        }
    }

    /// Clocked every CPU cycle (periods are given in CPU cycles)
    pub fn clock_timer(&mut self) {
        if self.timer > 0 {
            self.timer -= 1;
            return;
        }
        self.timer = self.timer_period - 1;

        if !self.silence {
            if self.shift_register & 1 != 0 {
                if self.output_level <= 125 {
                    self.output_level += 2;
                }
            } else if self.output_level >= 2 {
                self.output_level -= 2;
            }
        }
        self.shift_register >>= 1;
        self.bits_remaining -= 1;

        if self.bits_remaining == 0 {
            // New output cycle: take the next byte from the sample buffer
            self.bits_remaining = 8;
            match self.sample_buffer.take() {
                Some(byte) => {
                    self.silence = false;
                    self.shift_register = byte;
                }
                None => self.silence = true,
            }
        }
    }

    /// Current output level, 0 to 127
    pub fn output(&self) -> u8 {
        self.output_level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_sample_then_raises_irq() {
        let mut dmc = Dmc::new();
        dmc.write(0, 0x8f); // IRQ, fastest rate
        dmc.write(3, 0x00); // 1 byte
        dmc.set_enabled(true);
        assert_eq!(dmc.needs_sample(), Some(0xc000));
        dmc.load_sample(0xff);
        assert!(dmc.irq_flag);
        assert_eq!(dmc.needs_sample(), None);

        // All bits set: the level goes up by 2 per bit once the byte is in the shift register
        for _ in 0..(54 * 17) {
            dmc.clock_timer();
        }
        assert_eq!(dmc.output(), 16);
    }

    #[test]
    fn address_wraps_to_8000() {
        let mut dmc = Dmc::new();
        dmc.write(2, 0xff); // $FFC0
        dmc.write(3, 0x10); // 257 bytes
        dmc.set_enabled(true);
        for _ in 0..0x40 {
            let address = dmc.needs_sample().unwrap();
            dmc.load_sample(0);
            dmc.sample_buffer = None;
            let _ = address;
        }
        assert_eq!(dmc.needs_sample(), Some(0x8000));
    }
}

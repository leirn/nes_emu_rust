//! Mapper 1 (MMC1, boards SxROM): Zelda, Metroid, Final Fantasy...
//!
//! Registers are written one bit at a time through a 5-bit shift register.
//! See https://www.nesdev.org/wiki/MMC1
use super::{Mapper, Mirroring};

const PRG_BANK_SIZE: usize = 0x4000; // 16KB
const CHR_BANK_SIZE: usize = 0x1000; // 4KB

pub struct Mmc1 {
    shift_register: u8,
    shift_count: u8,

    /// $8000-$9FFF: CPPMM (C: CHR mode, PP: PRG mode, MM: mirroring)
    control: u8,
    /// $A000-$BFFF: CHR bank for $0000 (or 8KB bank). Bit 4 also selects the
    /// 256KB PRG half on 512KB boards (SUROM)
    chr_bank_0: u8,
    /// $C000-$DFFF: CHR bank for $1000 in 4KB mode
    chr_bank_1: u8,
    /// $E000-$FFFF: PRG bank (bits 0-3) and PRG RAM disable (bit 4)
    prg_bank: u8,

    prg_bank_count: usize,
    chr_size: usize,
}

impl Mmc1 {
    pub fn new(prg_rom_size: usize, chr_size: usize) -> Mmc1 {
        Mmc1 {
            shift_register: 0,
            shift_count: 0,
            // Power on state: last PRG bank fixed at $C000, so that the reset vector is reachable
            control: 0x0c,
            chr_bank_0: 0,
            chr_bank_1: 0,
            prg_bank: 0,
            prg_bank_count: (prg_rom_size / PRG_BANK_SIZE).max(1),
            chr_size: chr_size.max(1),
        }
    }

    fn write_internal_register(&mut self, offset: u16, value: u8) {
        match offset >> 13 {
            0 => self.control = value,
            1 => self.chr_bank_0 = value,
            2 => self.chr_bank_1 = value,
            _ => self.prg_bank = value,
        }
    }
}

impl Mapper for Mmc1 {
    fn prg_rom_index(&self, offset: u16) -> usize {
        // 512KB boards: bit 4 of the CHR bank register selects the 256KB half
        let outer_bank = if self.prg_bank_count > 16 {
            (self.chr_bank_0 & 0x10) as usize
        } else {
            0
        };
        let last_bank = self.prg_bank_count.min(16) - 1;
        let bank = (self.prg_bank & 0x0f) as usize;
        let is_upper_half = offset >= 0x4000;

        let selected_bank = match (self.control >> 2) & 0b11 {
            // 32KB mode: low bit of the bank number is ignored
            0 | 1 => (bank & 0x0e) | is_upper_half as usize,
            // First bank fixed at $8000, switchable bank at $C000
            2 => {
                if is_upper_half {
                    bank
                } else {
                    0
                }
            }
            // Switchable bank at $8000, last bank fixed at $C000
            _ => {
                if is_upper_half {
                    last_bank
                } else {
                    bank
                }
            }
        };

        let bank_index = (outer_bank + selected_bank) % self.prg_bank_count;
        bank_index * PRG_BANK_SIZE + (offset as usize & (PRG_BANK_SIZE - 1))
    }

    fn chr_index(&self, address: u16) -> usize {
        let index = if self.control & 0x10 == 0 {
            // One 8KB bank: low bit of the bank number is ignored
            (self.chr_bank_0 & 0x1e) as usize * CHR_BANK_SIZE + address as usize
        } else {
            // Two independent 4KB banks
            let bank = if address < 0x1000 {
                self.chr_bank_0
            } else {
                self.chr_bank_1
            };
            bank as usize * CHR_BANK_SIZE + (address as usize & (CHR_BANK_SIZE - 1))
        };
        index % self.chr_size
    }

    fn write_register(&mut self, offset: u16, value: u8) {
        if value & 0x80 != 0 {
            // Reset the shift register and go back to PRG mode 3
            self.shift_register = 0;
            self.shift_count = 0;
            self.control |= 0x0c;
            return;
        }
        // Bits are sent LSB first
        self.shift_register |= (value & 1) << self.shift_count;
        self.shift_count += 1;
        if self.shift_count == 5 {
            // The fifth write selects the register with address bits 13-14
            self.write_internal_register(offset, self.shift_register);
            self.shift_register = 0;
            self.shift_count = 0;
        }
    }

    fn mirroring(&self) -> Option<Mirroring> {
        Some(match self.control & 0b11 {
            0 => Mirroring::SingleScreenLower,
            1 => Mirroring::SingleScreenUpper,
            2 => Mirroring::Vertical,
            _ => Mirroring::Horizontal,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write a 5-bit value through the serial port, as a game does
    fn write(mapper: &mut Mmc1, offset: u16, value: u8) {
        for bit in 0..5 {
            mapper.write_register(offset, (value >> bit) & 1);
        }
    }

    #[test]
    fn power_on_fixes_last_bank_at_c000() {
        let mapper = Mmc1::new(8 * PRG_BANK_SIZE, 0x2000);
        assert_eq!(mapper.prg_rom_index(0x4000), 7 * PRG_BANK_SIZE);
        assert_eq!(mapper.prg_rom_index(0x0000), 0);
    }

    #[test]
    fn switchable_bank_at_8000() {
        let mut mapper = Mmc1::new(8 * PRG_BANK_SIZE, 0x2000);
        write(&mut mapper, 0x6000, 3); // $E000: PRG bank 3
        assert_eq!(mapper.prg_rom_index(0x0010), 3 * PRG_BANK_SIZE + 0x10);
        assert_eq!(mapper.prg_rom_index(0x4010), 7 * PRG_BANK_SIZE + 0x10);
    }

    #[test]
    fn prg_mode_2_fixes_first_bank() {
        let mut mapper = Mmc1::new(8 * PRG_BANK_SIZE, 0x2000);
        write(&mut mapper, 0x0000, 0b01000); // $8000: PRG mode 2
        write(&mut mapper, 0x6000, 5);
        assert_eq!(mapper.prg_rom_index(0x0000), 0);
        assert_eq!(mapper.prg_rom_index(0x4000), 5 * PRG_BANK_SIZE);
    }

    #[test]
    fn prg_32k_mode_ignores_low_bit() {
        let mut mapper = Mmc1::new(8 * PRG_BANK_SIZE, 0x2000);
        write(&mut mapper, 0x0000, 0b00000); // PRG mode 0
        write(&mut mapper, 0x6000, 5); // Bank 5 -> 32KB bank 4/5
        assert_eq!(mapper.prg_rom_index(0x0000), 4 * PRG_BANK_SIZE);
        assert_eq!(mapper.prg_rom_index(0x4000), 5 * PRG_BANK_SIZE);
    }

    #[test]
    fn reset_bit_restores_prg_mode_3() {
        let mut mapper = Mmc1::new(8 * PRG_BANK_SIZE, 0x2000);
        write(&mut mapper, 0x0000, 0b01000); // PRG mode 2
        mapper.write_register(0x0000, 1); // Partial write...
        mapper.write_register(0x0000, 0x80); // ...cancelled by a reset
        assert_eq!((mapper.control >> 2) & 0b11, 3);
        assert_eq!(mapper.shift_count, 0);
    }

    #[test]
    fn chr_4k_banks() {
        let mut mapper = Mmc1::new(2 * PRG_BANK_SIZE, 8 * CHR_BANK_SIZE);
        write(&mut mapper, 0x0000, 0b11100); // CHR 4KB mode
        write(&mut mapper, 0x2000, 3); // $A000: bank 3 at $0000
        write(&mut mapper, 0x4000, 6); // $C000: bank 6 at $1000
        assert_eq!(mapper.chr_index(0x0005), 3 * CHR_BANK_SIZE + 5);
        assert_eq!(mapper.chr_index(0x1005), 6 * CHR_BANK_SIZE + 5);
    }

    #[test]
    fn mirroring_from_control() {
        let mut mapper = Mmc1::new(2 * PRG_BANK_SIZE, 0x2000);
        write(&mut mapper, 0x0000, 0b01110);
        assert_eq!(mapper.mirroring(), Some(Mirroring::Vertical));
        write(&mut mapper, 0x0000, 0b01101);
        assert_eq!(mapper.mirroring(), Some(Mirroring::SingleScreenUpper));
    }

    #[test]
    fn surom_selects_256k_half_with_chr_register() {
        let mut mapper = Mmc1::new(32 * PRG_BANK_SIZE, 0x2000);
        write(&mut mapper, 0x2000, 0x10); // Upper 256KB
        write(&mut mapper, 0x6000, 2);
        assert_eq!(mapper.prg_rom_index(0x0000), 18 * PRG_BANK_SIZE);
        assert_eq!(mapper.prg_rom_index(0x4000), 31 * PRG_BANK_SIZE);
    }
}

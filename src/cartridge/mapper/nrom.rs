//! Mapper 0 (NROM): no bank switching. 16KB PRG ROM is mirrored at $C000
use super::Mapper;

pub struct Nrom {
    prg_rom_size: usize,
}

impl Nrom {
    pub fn new(prg_rom_size: usize) -> Nrom {
        Nrom { prg_rom_size }
    }
}

impl Mapper for Nrom {
    fn prg_rom_index(&self, offset: u16) -> usize {
        offset as usize % self.prg_rom_size
    }

    fn chr_index(&self, address: u16) -> usize {
        address as usize
    }

    /// No register: PRG ROM is read only
    fn write_register(&mut self, _offset: u16, _value: u8) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prg_16k_is_mirrored() {
        let mapper = Nrom::new(0x4000);
        assert_eq!(mapper.prg_rom_index(0x0000), 0);
        assert_eq!(mapper.prg_rom_index(0x4000), 0);
        assert_eq!(mapper.prg_rom_index(0x7fff), 0x3fff);
    }

    #[test]
    fn prg_32k_is_linear() {
        let mapper = Nrom::new(0x8000);
        assert_eq!(mapper.prg_rom_index(0x4000), 0x4000);
        assert_eq!(mapper.prg_rom_index(0x7fff), 0x7fff);
    }
}

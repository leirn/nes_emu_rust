//! Mappers: address translation and bank switching hardware on the cartridge
use super::Mirroring;
use log::warn;

mod mmc1;
mod nrom;

/// Cartridge hardware between the console and the ROM/RAM chips
pub trait Mapper {
    /// Index in PRG ROM of a CPU address, given as an offset from $8000 (0..=$7FFF)
    fn prg_rom_index(&self, offset: u16) -> usize;

    /// Index in CHR ROM/RAM of a PPU address in $0000-$1FFF
    fn chr_index(&self, address: u16) -> usize;

    /// CPU write in $8000-$FFFF, given as an offset from $8000
    fn write_register(&mut self, offset: u16, value: u8);

    /// Mirroring set by the mapper, `None` when it is the one from the iNES header
    fn mirroring(&self) -> Option<Mirroring> {
        None
    }
}

/// Build the mapper given by the iNES header
pub fn build_mapper(mapper_id: u16, prg_rom_size: usize, chr_size: usize) -> Box<dyn Mapper> {
    match mapper_id {
        0 => Box::new(nrom::Nrom::new(prg_rom_size)),
        1 => Box::new(mmc1::Mmc1::new(prg_rom_size, chr_size)),
        _ => {
            warn!(
                "Mapper {} is not supported, falling back to mapper 0 (NROM)",
                mapper_id
            );
            Box::new(nrom::Nrom::new(prg_rom_size))
        }
    }
}

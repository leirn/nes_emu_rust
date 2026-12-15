//! Signals between components that are not plain memory accesses
//!
//! NMI comes directly from the PPU (`Ppu::nmi_line`) and the APU IRQ from the APU
//! (`Apu::irq_line`): the CPU samples those lines on every cycle.
pub struct Interrupt {
    /// Cartridge IRQ line (mappers with an IRQ counter, e.g. MMC3)
    is_irq: bool,
    is_frame_updated: bool,
}

impl Interrupt {
    // Create new interrupt object
    pub fn new() -> Interrupt {
        Interrupt {
            is_irq: false,
            is_frame_updated: false,
        }
    }

    /// Level of the cartridge IRQ line
    pub fn is_irq_active(&self) -> bool {
        self.is_irq
    }

    /// Set the cartridge IRQ line (level triggered: it stays active until acknowledged)
    pub fn _set_irq(&mut self, is_active: bool) {
        self.is_irq = is_active;
    }

    /// Set is_frame_updated to true
    pub fn set_frame_updated(&mut self) {
        self.is_frame_updated = true;
    }

    /// Returns true once per completed frame
    pub fn check_and_clear_frame_updated(&mut self) -> bool {
        let ret = self.is_frame_updated;
        self.is_frame_updated = false;
        ret
    }
}

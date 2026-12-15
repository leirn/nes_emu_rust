//! Bus and CPU RAM component
use crate::apu::Apu;
use crate::bus::controller::Controller;
use crate::cartridge::Cartridge;
use crate::ppu::Ppu;
use std::cell::RefCell;
use std::rc::Rc;

use super::interrupt::Interrupt;

pub struct Bus {
    internal_ram: [u8; 0x800],
    pub apu: Apu,
    pub ppu: Ppu,
    pub controller_1: Controller,
    pub controller_2: Controller,
    controller_1_status: u8,
    controller_2_status: u8,
    cartridge: Rc<RefCell<Cartridge>>,
    pub interrupt: Rc<RefCell<Interrupt>>,

    /// CPU cycles since power on
    cycles: u64,
    /// Master clock (21.477MHz): a CPU cycle is 12 ticks, a PPU dot is 4
    master_clock: u64,
    ppu_clock: u64,
    /// Page written to $4014, copied to OAM on the next CPU read cycle
    oam_dma_page: Option<u8>,
    /// The DMC needs a sample byte, fetched on the next CPU read cycle
    is_dmc_dma_pending: bool,
}

/// Master clock ticks of a CPU cycle spent before the memory access (read, write)
const CYCLE_START_READ: u64 = 9;
const CYCLE_START_WRITE: u64 = 7;
const CPU_CYCLE: u64 = 12;
const PPU_DOT: u64 = 4;

impl Bus {
    /// Instantiate new Memory component
    pub fn new(_sdl_context: Rc<RefCell<sdl2::Sdl>>, _cartridge: Rc<RefCell<Cartridge>>) -> Bus {
        let _interrupt = Rc::new(RefCell::new(Interrupt::new()));
        Bus {
            internal_ram: [0; 0x800], // 2kB or internal RAM
            apu: Apu::new(_sdl_context.clone()),
            ppu: Ppu::new(_sdl_context.clone(), _cartridge.clone(), _interrupt.clone()),
            cartridge: _cartridge,
            controller_1: Controller::new(),
            controller_2: Controller::new(),
            controller_1_status: 0,
            controller_2_status: 0,
            interrupt: _interrupt,
            cycles: 0,
            master_clock: 0,
            ppu_clock: 0,
            oam_dma_page: None,
            is_dmc_dma_pending: false,
        }
    }

    /// One CPU read cycle. Pending DMA transfers happen first: they halt the CPU on reads
    pub fn cpu_read(&mut self, address: u16) -> u8 {
        if self.oam_dma_page.is_some() || self.is_dmc_dma_pending {
            self.process_dma();
        }
        self.start_cycle(CYCLE_START_READ);
        let value = self.read_rom(address);
        self.end_cycle(CYCLE_START_READ);
        value
    }

    /// One CPU write cycle
    pub fn cpu_write(&mut self, address: u16, value: u8) {
        self.start_cycle(CYCLE_START_WRITE);
        self.write_rom(address, value);
        self.end_cycle(CYCLE_START_WRITE);
    }

    /// First part of a CPU cycle, before the memory access: the APU is clocked and
    /// the PPU runs until the access
    fn start_cycle(&mut self, master_ticks: u64) {
        self.cycles += 1;
        self.apu.next();
        if self.apu.dmc.needs_sample().is_some() {
            self.is_dmc_dma_pending = true;
        }
        self.master_clock += master_ticks;
        self.run_ppu();
    }

    /// Second part of a CPU cycle, after the memory access
    fn end_cycle(&mut self, start_master_ticks: u64) {
        self.master_clock += CPU_CYCLE - start_master_ticks;
        self.run_ppu();
    }

    /// Run the PPU up to the master clock
    fn run_ppu(&mut self) {
        while self.ppu_clock + PPU_DOT <= self.master_clock {
            self.ppu.next();
            self.ppu_clock += PPU_DOT;
        }
    }

    /// A CPU cycle with no memory access, while the CPU is halted by a DMA
    fn idle_cycle(&mut self) {
        self.start_cycle(CYCLE_START_READ);
        self.end_cycle(CYCLE_START_READ);
    }

    /// DMA transfers: the CPU is halted while the APU/PPU keep running
    fn process_dma(&mut self) {
        // Halt cycle
        self.idle_cycle();

        if let Some(page) = self.oam_dma_page.take() {
            // Reads happen on even cycles, writes on odd ones: align first
            if self.cycles.is_multiple_of(2) {
                self.idle_cycle();
            }
            let start = (page as u16) << 8;
            for offset in 0..0x100u16 {
                self.start_cycle(CYCLE_START_READ);
                let value = self.read_rom(start | offset);
                self.end_cycle(CYCLE_START_READ);
                self.start_cycle(CYCLE_START_WRITE);
                self.ppu.write_0x2004(value);
                self.end_cycle(CYCLE_START_WRITE);
            }
        }

        if self.is_dmc_dma_pending {
            self.is_dmc_dma_pending = false;
            if let Some(address) = self.apu.dmc.needs_sample() {
                // Dummy and alignment cycles, then the sample read: 4 cycles in total
                self.idle_cycle();
                self.idle_cycle();
                self.start_cycle(CYCLE_START_READ);
                let value = self.read_rom(address);
                self.end_cycle(CYCLE_START_READ);
                self.apu.dmc.load_sample(value);
            }
        }
    }

    /// CPU cycles since power on
    pub fn get_cycles(&self) -> u64 {
        self.cycles
    }

    /// NMI line, driven by the PPU
    pub fn nmi_line(&self) -> bool {
        self.ppu.nmi_line()
    }

    /// IRQ line: APU (frame counter, DMC) or cartridge
    pub fn irq_line(&self) -> bool {
        self.apu.irq_line() || self.interrupt.borrow().is_irq_active()
    }

    /// Read memory without any side effect, for logs and debugging.
    ///
    /// PPU, APU and controller registers are not read: their read has side effects.
    pub fn peek(&self, address: u16) -> u8 {
        match address {
            0..=0x1fff => self.internal_ram[(address % 0x800) as usize],
            0x2000..=0x3fff => self.ppu.peek_register(0x2000 + (address % 8)),
            0x4000..=0x5fff => 0,
            0x6000..=0x7fff => self.cartridge.borrow().read_ram(address - 0x6000),
            0x8000..=0xffff => self.cartridge.borrow().read_prg_rom(address - 0x8000),
        }
    }

    /// Lecture de la mémoire, à restucturer comme suit:
    /// 0x0000 to 0x1fff : internal ram
    /// 0x2000 to 0x3fff : PPU registers
    /// 0x4000 to 0x4017 : APU and I/O registers
    /// 0x4018 to 0x401f : APU and I/O funcitonality normally disabled
    /// 0x4020 to 0x5fff : Cartridge space but for what ??
    /// 0x6000 to 0x7fff : Cartridge ram
    /// 0x8000 to 0xffff : Cartridge prg_rom
    fn read_rom(&mut self, address: u16) -> u8 {
        match address {
            0..=0x1fff => self.internal_ram[(address % 0x800) as usize],
            0x2000..=0x3fff => {
                let local_address = 0x2000 + (address % 8);
                match local_address {
                    0x2002 => self.ppu.read_0x2002(),
                    0x2004 => self.ppu.read_0x2004(),
                    0x2007 => self.ppu.read_0x2007(),
                    _ => 0, // Write only registers: open bus, not emulated
                }
            }
            0x4000..=0x4017 => {
                match address {
                    // Read input 1
                    // After 8 reads, official controllers return 1. Bit 6 comes from open bus.
                    0x4016 => {
                        let value = self.controller_1_status & 1;
                        self.controller_1_status = (self.controller_1_status >> 1) | 0x80;
                        value | 0x40
                    }
                    // Read input 2
                    0x4017 => {
                        let value = self.controller_2_status & 1;
                        self.controller_2_status = (self.controller_2_status >> 1) | 0x80;
                        value | 0x40
                    }
                    // Read APU
                    _ => self.apu.read_registers(address),
                }
            }
            0x4018..=0x401f => 0, // Normally disabled
            0x4020..=0x5fff => 0, // Cartridge space, but for what ?
            0x6000..=0x7fff => self.cartridge.borrow_mut().read_ram(address - 0x6000),
            0x8000..=0xffff => self.cartridge.borrow_mut().read_prg_rom(address - 0x8000),
        }
    }

    /// Ecriture de la mémoire, à restucturer comme suit:
    /// 0x0000 to 0x1fff : internal ram
    /// 0x2000 to 0x3fff : PPU registers
    /// 0x4000 to 0x4017 : APU and I/O registers
    /// 0x4018 to 0x401f : APU and I/O funcitonality normally disabled
    /// 0x4020 to 0x5fff : Cartridge space but for what ??
    /// 0x6000 to 0x7fff : Cartridge ram
    /// 0x8000 to 0xffff : Cartridge prg_rom
    fn write_rom(&mut self, address: u16, value: u8) {
        match address {
            0..=0x1fff => self.internal_ram[(address % 0x800) as usize] = value,
            0x2000..=0x3fff => {
                let local_address = 0x2000 + (address % 8);
                match local_address {
                    0x2000 => self.ppu.write_0x2000(value),
                    0x2001 => self.ppu.write_0x2001(value),
                    0x2002 => (), // Read-only register: write is ignored
                    0x2003 => self.ppu.write_0x2003(value),
                    0x2004 => self.ppu.write_0x2004(value),
                    0x2005 => self.ppu.write_0x2005(value),
                    0x2006 => self.ppu.write_0x2006(value),
                    0x2007 => self.ppu.write_0x2007(value),
                    _ => (), // won"t happen based on local_address computation
                }
            }
            0x4000..=0x4017 => {
                match address {
                    // OAMDMA
                    0x4014 => self.oam_dma_page = Some(value),
                    // Save inputs 1 and 2
                    0x4016 => {
                        if value & 1 == 0 {
                            self.controller_1_status = self.controller_1.get_status();
                            self.controller_2_status = self.controller_2.get_status();
                        }
                    }
                    // Read APU
                    _ => self.apu.write_registers(address, value),
                }
            }
            0x4018..=0x401f => (), // Normally disabled
            0x4020..=0x5fff => (), // Cartridge space, but for what ?
            0x6000..=0x7fff => self
                .cartridge
                .borrow_mut()
                .write_ram(address - 0x6000, value),
            0x8000..=0xffff => self
                .cartridge
                .borrow_mut()
                .write_prg_rom(address - 0x8000, value),
        }
    }

    /// Get xor CRC of zero page memory
    pub fn xor_zero_page(&self) -> u8 {
        let mut xor = 0;
        for i in self.internal_ram[0..=255].iter() {
            xor ^= i;
        }
        xor
    }

    /// Print 0x20 long memory chunk
    pub fn _get_memory_as_string(&self, address: u16) -> String {
        let address = address as usize;
        format!("{:04x}:{:04x}    {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x} {:02x}",
            address,
            address + 0x1f,
            self.internal_ram[address],
            self.internal_ram[address+1],
            self.internal_ram[address+2],
            self.internal_ram[address+3],
            self.internal_ram[address+4],
            self.internal_ram[address+5],
            self.internal_ram[address+6],
            self.internal_ram[address+7],
            self.internal_ram[address+8],
            self.internal_ram[address+9],
            self.internal_ram[address+10],
            self.internal_ram[address+11],
            self.internal_ram[address+12],
            self.internal_ram[address+13],
            self.internal_ram[address+14],
            self.internal_ram[address+15],
            self.internal_ram[address+16],
            self.internal_ram[address+17],
            self.internal_ram[address+18],
            self.internal_ram[address+19],
            self.internal_ram[address+20],
            self.internal_ram[address+21],
            self.internal_ram[address+22],
            self.internal_ram[address+23],
            self.internal_ram[address+24],
            self.internal_ram[address+25],
            self.internal_ram[address+26],
            self.internal_ram[address+27],
            self.internal_ram[address+28],
            self.internal_ram[address+29],
            self.internal_ram[address+30],
            self.internal_ram[address+31],
        )
    }
}

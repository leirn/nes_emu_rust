//! CPU component: a cycle accurate 6502 (Ricoh 2A03, without decimal mode)
//!
//! The core itself lives in the cpu-6502 crate (https://github.com/leirn/cpu-6502).
//! This module plugs it into the NES bus: every CPU cycle is one `cpu_read` or
//! `cpu_write`, during which the bus runs the PPU and the APU, and the NMI and IRQ
//! lines are sampled at the end of each cycle.

use crate::bus::memory::Bus;
use crate::cartridge::Cartridge;
use cpu_6502::cpu_bus::Bus8;
use cpu_6502::Variant;
use std::cell::RefCell;
use std::rc::Rc;

pub struct Status {
    pub program_counter: u16,
    pub stack_pointer: u8,
    pub accumulator: u8,
    pub x_register: u8,
    pub y_register: u8,
    pub status_register: u8,
    pub total_cycles: u64,
}

pub struct Cpu {
    // Access to BUS
    pub bus: Bus,
    core: cpu_6502::Cpu,
}

impl Cpu {
    pub fn new(_sdl_context: Rc<RefCell<sdl2::Sdl>>, _cartridge: Rc<RefCell<Cartridge>>) -> Cpu {
        Cpu {
            bus: Bus::new(_sdl_context, _cartridge),
            core: cpu_6502::Cpu::new(Variant::Ricoh2A03),
        }
    }

    /// Power on: runs the 7-cycle reset sequence. `entry_point` overrides the reset vector
    pub fn start(&mut self, entry_point: Option<u16>) {
        self.core.power_on(&mut self.bus);
        if let Some(address) = entry_point {
            self.core.set_program_counter(address);
        }
    }

    /// Reset button: same sequence as power on, registers other than SP and I are kept
    pub fn reset(&mut self) {
        self.core.reset(&mut self.bus);
    }

    /// Execute one instruction, then the pending interrupt if any
    pub fn step(&mut self) {
        let was_jammed = self.core.is_jammed();
        self.core.step(&mut self.bus);
        if !was_jammed && self.core.is_jammed() {
            let address = self.core.registers().pc.wrapping_sub(1);
            log::error!(
                "CPU jammed by opcode 0x{:02x} at 0x{:04x}",
                self.bus.peek(address),
                address
            );
        }
    }

    // ---------------------------------------------------------------- Debug

    pub fn get_status(&self) -> Status {
        let registers = self.core.registers();
        Status {
            program_counter: registers.pc,
            stack_pointer: registers.s,
            accumulator: registers.a,
            x_register: registers.x,
            y_register: registers.y,
            status_register: registers.p,
            total_cycles: self.bus.get_cycles(),
        }
    }

    /// Disassembly of the instruction at PC, for logs
    pub fn disassemble(&self) -> String {
        let mut line = String::new();
        self.core
            .disassemble(&self.bus, &mut line)
            .expect("writing to a String cannot fail");
        line
    }

    /// Length in bytes of the instruction at PC, for logs
    pub fn instruction_length(&self) -> u16 {
        self.core.instruction_length(&self.bus)
    }
}

// ---------------------------------------------------------------- Bus glue

impl Bus8 for Bus {
    fn read(&mut self, addr: u16) -> u8 {
        self.cpu_read(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.cpu_write(addr, value);
    }

    fn peek(&self, addr: u16) -> u8 {
        Bus::peek(self, addr)
    }
}

impl cpu_6502::Bus for Bus {
    fn nmi_line(&self) -> bool {
        Bus::nmi_line(self)
    }

    fn irq_line(&self) -> bool {
        Bus::irq_line(self)
    }
}

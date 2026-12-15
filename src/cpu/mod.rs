//! CPU component: a cycle accurate 6502 (Ricoh 2A03, without decimal mode)
//!
//! Every memory access takes exactly one CPU cycle, and the bus runs the PPU and the
//! APU during that cycle. Instructions are written as the sequence of bus accesses the
//! real CPU performs (including dummy reads and writes), so that cycle counts, timing
//! of register accesses and interrupt latency come out naturally.
//! See https://www.nesdev.org/wiki/CPU and https://www.nesdev.org/6502_cpu.txt

use crate::bus::memory::Bus;
use crate::cartridge::Cartridge;
use std::cell::RefCell;
use std::rc::Rc;

pub mod addressing;
pub mod opcodes;
mod operations;

use addressing::Mode;
use opcodes::{Operation, OPCODES};

const NMI_VECTOR: u16 = 0xfffa;
const RESET_VECTOR: u16 = 0xfffc;
const IRQ_VECTOR: u16 = 0xfffe;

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

    // Registers
    accumulator: u8,
    x_register: u8,
    y_register: u8,
    program_counter: u16,
    stack_pointer: u8,

    // Flags
    negative: bool,
    overflow: bool,
    decimal: bool,
    interrupt: bool,
    zero: bool,
    carry: bool,

    // Interrupt polling, updated at the end of every cycle.
    // The decision to take an interrupt is made on the second to last cycle of an
    // instruction, hence the `previous_*` values.
    previous_nmi_line: bool,
    need_nmi: bool,
    previous_need_nmi: bool,
    run_irq: bool,
    previous_run_irq: bool,

    /// Set by the JAM opcodes, which freeze the CPU until reset
    is_jammed: bool,
}

impl Cpu {
    pub fn new(_sdl_context: Rc<RefCell<sdl2::Sdl>>, _cartridge: Rc<RefCell<Cartridge>>) -> Cpu {
        Cpu {
            bus: Bus::new(_sdl_context, _cartridge),
            accumulator: 0,
            x_register: 0,
            y_register: 0,
            program_counter: 0,
            stack_pointer: 0,
            negative: false,
            overflow: false,
            decimal: false,
            interrupt: true,
            zero: false,
            carry: false,
            previous_nmi_line: false,
            need_nmi: false,
            previous_need_nmi: false,
            run_irq: false,
            previous_run_irq: false,
            is_jammed: false,
        }
    }

    /// Power on: runs the 7-cycle reset sequence. `entry_point` overrides the reset vector
    pub fn start(&mut self, entry_point: Option<u16>) {
        self.stack_pointer = 0;
        self.reset_sequence();
        if let Some(address) = entry_point {
            self.program_counter = address;
        }
    }

    /// Reset button: same sequence as power on, registers other than SP and I are kept
    pub fn reset(&mut self) {
        self.is_jammed = false;
        self.reset_sequence();
    }

    /// Like an interrupt, but the 3 stack writes are turned into reads
    fn reset_sequence(&mut self) {
        self.dummy_read(self.program_counter);
        self.dummy_read(self.program_counter);
        for _ in 0..3 {
            self.dummy_read(0x0100 | self.stack_pointer as u16);
            self.stack_pointer = self.stack_pointer.wrapping_sub(1);
        }
        self.interrupt = true;
        self.program_counter = self.read_16(RESET_VECTOR);
    }

    /// Execute one instruction, then the pending interrupt if any
    pub fn step(&mut self) {
        if self.is_jammed {
            // The CPU is stuck, but the rest of the console keeps running
            self.dummy_read(self.program_counter);
            return;
        }
        let opcode = self.fetch();
        self.execute(opcode);

        if self.previous_run_irq || self.previous_need_nmi {
            self.interrupt_sequence();
        }
    }

    fn execute(&mut self, opcode: u8) {
        let instruction = &OPCODES[opcode as usize];
        let mode = instruction.mode;
        match instruction.operation {
            Operation::Read(operation) => {
                let value = if mode == Mode::Immediate {
                    self.fetch()
                } else {
                    let address = self.operand_address(mode, false);
                    self.read(address)
                };
                operation(self, value);
            }
            Operation::Write(operation) => {
                let address = self.operand_address(mode, true);
                let value = operation(self);
                self.write(address, value);
            }
            Operation::ReadModifyWrite(operation) => {
                if mode == Mode::Accumulator {
                    self.dummy_read(self.program_counter);
                    self.accumulator = operation(self, self.accumulator);
                } else {
                    let address = self.operand_address(mode, true);
                    let value = self.read(address);
                    // The original value is written back while the result is computed
                    self.write(address, value);
                    let result = operation(self, value);
                    self.write(address, result);
                }
            }
            Operation::Implied(operation) => {
                self.dummy_read(self.program_counter);
                operation(self);
            }
            Operation::Branch(condition) => self.branch(condition(self)),
            Operation::UnstableStore(operation) => self.unstable_store(mode, operation),
            Operation::Jmp => {
                let address = self.fetch_16();
                self.program_counter = if mode == Mode::Indirect {
                    self.read_16_in_page(address)
                } else {
                    address
                };
            }
            Operation::Jsr => {
                let low = self.fetch();
                self.dummy_read(0x0100 | self.stack_pointer as u16);
                self.push((self.program_counter >> 8) as u8);
                self.push(self.program_counter as u8);
                let high = self.read(self.program_counter);
                self.program_counter = u16::from_le_bytes([low, high]);
            }
            Operation::Rts => {
                self.dummy_read(self.program_counter);
                self.dummy_read(0x0100 | self.stack_pointer as u16);
                let low = self.pull();
                let high = self.pull();
                self.program_counter = u16::from_le_bytes([low, high]);
                self.dummy_read(self.program_counter);
                self.program_counter = self.program_counter.wrapping_add(1);
            }
            Operation::Rti => {
                self.dummy_read(self.program_counter);
                self.dummy_read(0x0100 | self.stack_pointer as u16);
                let status = self.pull();
                self.set_status_register(status);
                let low = self.pull();
                let high = self.pull();
                self.program_counter = u16::from_le_bytes([low, high]);
            }
            Operation::Brk => {
                self.fetch(); // Padding byte
                self.push((self.program_counter >> 8) as u8);
                self.push(self.program_counter as u8);
                // An NMI occurring now hijacks the BRK: its vector is used instead
                let vector = if self.need_nmi {
                    self.need_nmi = false;
                    NMI_VECTOR
                } else {
                    IRQ_VECTOR
                };
                self.push(self.get_status_register() | 0x10); // B flag set
                self.interrupt = true;
                self.program_counter = self.read_16(vector);
                // The first instruction of the handler always runs before another interrupt
                self.previous_need_nmi = false;
            }
            Operation::Push(operation) => {
                self.dummy_read(self.program_counter);
                let value = operation(self);
                self.push(value);
            }
            Operation::Pull(operation) => {
                self.dummy_read(self.program_counter);
                self.dummy_read(0x0100 | self.stack_pointer as u16);
                let value = self.pull();
                operation(self, value);
            }
            Operation::Jam => {
                log::error!(
                    "CPU jammed by opcode 0x{:02x} at 0x{:04x}",
                    opcode,
                    self.program_counter.wrapping_sub(1)
                );
                self.is_jammed = true;
            }
        }
    }

    /// Relative branch: 2 cycles, +1 if taken, +1 more if the target is on another page
    fn branch(&mut self, is_taken: bool) {
        let offset = self.fetch() as i8;
        if !is_taken {
            return;
        }
        // A taken branch that does not cross a page delays an IRQ by one instruction
        if self.run_irq && !self.previous_run_irq {
            self.run_irq = false;
        }
        self.dummy_read(self.program_counter);
        let target = self.program_counter.wrapping_add(offset as u16);
        if target & 0xff00 != self.program_counter & 0xff00 {
            self.dummy_read((self.program_counter & 0xff00) | (target & 0x00ff));
        }
        self.program_counter = target;
    }

    /// SHA, SHX, SHY, TAS: store a register ANDed with the high byte of the address + 1.
    /// When the indexing crosses a page, the stored value also replaces the high byte
    /// of the address (unstable on hardware, this is the commonly observed behaviour).
    fn unstable_store(&mut self, mode: Mode, operation: fn(&mut Cpu) -> u8) {
        let (base, index) = match mode {
            Mode::AbsoluteX => (self.fetch_16(), self.x_register),
            Mode::AbsoluteY => (self.fetch_16(), self.y_register),
            _ => {
                // (Indirect),Y
                let pointer = self.fetch();
                (self.read_16_zero_page(pointer), self.y_register)
            }
        };
        let address = base.wrapping_add(index as u16);
        self.dummy_read((base & 0xff00) | (address & 0x00ff));
        let value = operation(self) & ((base >> 8) as u8).wrapping_add(1);
        let address = if address & 0xff00 != base & 0xff00 {
            ((value as u16) << 8) | (address & 0x00ff)
        } else {
            address
        };
        self.write(address, value);
    }

    /// IRQ and NMI sequence, 7 cycles
    fn interrupt_sequence(&mut self) {
        self.dummy_read(self.program_counter);
        self.dummy_read(self.program_counter);
        self.push((self.program_counter >> 8) as u8);
        self.push(self.program_counter as u8);
        // The vector is chosen after pushing PC: an NMI can still hijack an IRQ
        let vector = if self.need_nmi {
            self.need_nmi = false;
            NMI_VECTOR
        } else {
            IRQ_VECTOR
        };
        self.push(self.get_status_register()); // B flag clear
        self.interrupt = true;
        self.program_counter = self.read_16(vector);
    }

    /// End of every CPU cycle: sample the interrupt lines
    fn poll_interrupts(&mut self) {
        self.previous_need_nmi = self.need_nmi;
        // NMI is edge triggered
        let nmi_line = self.bus.nmi_line();
        if nmi_line && !self.previous_nmi_line {
            self.need_nmi = true;
        }
        self.previous_nmi_line = nmi_line;

        // IRQ is level triggered and masked by the I flag
        self.previous_run_irq = self.run_irq;
        self.run_irq = self.bus.irq_line() && !self.interrupt;
    }

    // ---------------------------------------------------------------- Bus accesses
    // Each one is a CPU cycle.

    fn read(&mut self, address: u16) -> u8 {
        let value = self.bus.cpu_read(address);
        self.poll_interrupts();
        value
    }

    /// Read whose value is ignored, but which still happens on the bus (with side effects)
    fn dummy_read(&mut self, address: u16) {
        self.read(address);
    }

    fn write(&mut self, address: u16, value: u8) {
        self.bus.cpu_write(address, value);
        self.poll_interrupts();
    }

    /// Read the byte at PC and move PC forward
    fn fetch(&mut self) -> u8 {
        let value = self.read(self.program_counter);
        self.program_counter = self.program_counter.wrapping_add(1);
        value
    }

    fn fetch_16(&mut self) -> u16 {
        let low = self.fetch();
        let high = self.fetch();
        u16::from_le_bytes([low, high])
    }

    fn read_16(&mut self, address: u16) -> u16 {
        let low = self.read(address);
        let high = self.read(address.wrapping_add(1));
        u16::from_le_bytes([low, high])
    }

    /// 16-bit read where the high byte does not cross the page ($xxFF -> $xx00)
    fn read_16_in_page(&mut self, address: u16) -> u16 {
        let low = self.read(address);
        let high = self.read((address & 0xff00) | (address.wrapping_add(1) & 0x00ff));
        u16::from_le_bytes([low, high])
    }

    fn read_16_zero_page(&mut self, pointer: u8) -> u16 {
        self.read_16_in_page(pointer as u16)
    }

    fn push(&mut self, value: u8) {
        self.write(0x0100 | self.stack_pointer as u16, value);
        self.stack_pointer = self.stack_pointer.wrapping_sub(1);
    }

    fn pull(&mut self) -> u8 {
        self.stack_pointer = self.stack_pointer.wrapping_add(1);
        self.read(0x0100 | self.stack_pointer as u16)
    }

    // ---------------------------------------------------------------- Flags

    /// P register. Bit 5 is always set, the B flag only exists on the stack
    fn get_status_register(&self) -> u8 {
        ((self.negative as u8) << 7)
            | ((self.overflow as u8) << 6)
            | (1 << 5)
            | ((self.decimal as u8) << 3)
            | ((self.interrupt as u8) << 2)
            | ((self.zero as u8) << 1)
            | (self.carry as u8)
    }

    fn set_status_register(&mut self, value: u8) {
        self.carry = value & 0x01 != 0;
        self.zero = value & 0x02 != 0;
        self.interrupt = value & 0x04 != 0;
        self.decimal = value & 0x08 != 0;
        self.overflow = value & 0x40 != 0;
        self.negative = value & 0x80 != 0;
    }

    fn set_flags_nz(&mut self, value: u8) {
        self.zero = value == 0;
        self.negative = value & 0x80 != 0;
    }

    // ---------------------------------------------------------------- Debug

    pub fn get_status(&self) -> Status {
        Status {
            program_counter: self.program_counter,
            stack_pointer: self.stack_pointer,
            accumulator: self.accumulator,
            x_register: self.x_register,
            y_register: self.y_register,
            status_register: self.get_status_register(),
            total_cycles: self.bus.get_cycles(),
        }
    }

    /// Disassembly of the instruction at PC, for logs
    pub fn disassemble(&self) -> String {
        addressing::disassemble(self)
    }

    /// Length in bytes of the instruction at PC, for logs
    pub fn instruction_length(&self) -> u16 {
        OPCODES[self.bus.peek(self.program_counter) as usize]
            .mode
            .length()
    }
}

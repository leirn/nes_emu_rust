//! Addressing modes: how an instruction finds its operand, cycle by cycle
use super::opcodes::OPCODES;
use super::Cpu;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Implied,
    Accumulator,
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    Indirect,
    IndirectX,
    IndirectY,
    Relative,
}

impl Mode {
    /// Instruction length in bytes, opcode included
    pub fn length(self) -> u16 {
        match self {
            Mode::Implied | Mode::Accumulator => 1,
            Mode::Absolute | Mode::AbsoluteX | Mode::AbsoluteY | Mode::Indirect => 3,
            _ => 2,
        }
    }
}

impl Cpu {
    /// Fetch the operand bytes and compute the effective address.
    ///
    /// Indexed modes first access the address before the high byte is fixed. For reads
    /// this dummy read only happens when a page is crossed (the "+1 cycle"), for writes
    /// and read-modify-write instructions it always happens.
    pub(super) fn operand_address(&mut self, mode: Mode, is_write: bool) -> u16 {
        match mode {
            Mode::ZeroPage => self.fetch() as u16,
            Mode::ZeroPageX | Mode::ZeroPageY => {
                let base = self.fetch();
                self.dummy_read(base as u16);
                let index = if mode == Mode::ZeroPageX {
                    self.x_register
                } else {
                    self.y_register
                };
                base.wrapping_add(index) as u16 // Wraps within the zero page
            }
            Mode::Absolute => self.fetch_16(),
            Mode::AbsoluteX | Mode::AbsoluteY => {
                let base = self.fetch_16();
                let index = if mode == Mode::AbsoluteX {
                    self.x_register
                } else {
                    self.y_register
                };
                self.indexed(base, index, is_write)
            }
            Mode::IndirectX => {
                let pointer = self.fetch();
                self.dummy_read(pointer as u16);
                self.read_16_zero_page(pointer.wrapping_add(self.x_register))
            }
            Mode::IndirectY => {
                let pointer = self.fetch();
                let base = self.read_16_zero_page(pointer);
                self.indexed(base, self.y_register, is_write)
            }
            _ => unreachable!("{:?} has no operand address", mode),
        }
    }

    fn indexed(&mut self, base: u16, index: u8, is_write: bool) -> u16 {
        let address = base.wrapping_add(index as u16);
        let is_page_crossed = address & 0xff00 != base & 0xff00;
        if is_page_crossed || is_write {
            self.dummy_read((base & 0xff00) | (address & 0x00ff));
        }
        address
    }
}

/// Disassemble the instruction at PC, nestest log style.
///
/// Uses `Bus::peek` so that logging never changes the emulation state.
pub fn disassemble(cpu: &Cpu) -> String {
    let bus = &cpu.bus;
    let pc = cpu.program_counter;
    let instruction = &OPCODES[bus.peek(pc) as usize];
    let byte = bus.peek(pc.wrapping_add(1));
    let word = u16::from_le_bytes([byte, bus.peek(pc.wrapping_add(2))]);
    let x = cpu.x_register;
    let y = cpu.y_register;
    let peek_16_in_page = |address: u16| {
        let high_address = (address & 0xff00) | (address.wrapping_add(1) & 0x00ff);
        u16::from_le_bytes([bus.peek(address), bus.peek(high_address)])
    };

    let argument = match instruction.mode {
        Mode::Implied => String::new(),
        Mode::Accumulator => String::from("A"),
        Mode::Immediate => format!("#${:02X}", byte),
        Mode::ZeroPage => format!("${:02X} = {:02X}", byte, bus.peek(byte as u16)),
        Mode::ZeroPageX => {
            let address = byte.wrapping_add(x);
            format!(
                "${:02X},X @ {:02X} = {:02X}",
                byte,
                address,
                bus.peek(address as u16)
            )
        }
        Mode::ZeroPageY => {
            let address = byte.wrapping_add(y);
            format!(
                "${:02X},Y @ {:02X} = {:02X}",
                byte,
                address,
                bus.peek(address as u16)
            )
        }
        Mode::Absolute => format!("${:04X} = {:02X}", word, bus.peek(word)),
        Mode::AbsoluteX => {
            let address = word.wrapping_add(x as u16);
            format!(
                "${:04X},X @ {:04X} = {:02X}",
                word,
                address,
                bus.peek(address)
            )
        }
        Mode::AbsoluteY => {
            let address = word.wrapping_add(y as u16);
            format!(
                "${:04X},Y @ {:04X} = {:02X}",
                word,
                address,
                bus.peek(address)
            )
        }
        Mode::Relative => {
            let target = pc.wrapping_add(2).wrapping_add(byte as i8 as u16);
            format!("${:04X}", target)
        }
        Mode::Indirect => format!("(${:04X}) = {:04X}", word, peek_16_in_page(word)),
        Mode::IndirectX => {
            let pointer = byte.wrapping_add(x);
            let address = peek_16_in_page(pointer as u16);
            format!(
                "(${:02X},X) @ {:02X} = {:04X} = {:02X}",
                byte,
                pointer,
                address,
                bus.peek(address)
            )
        }
        Mode::IndirectY => {
            let base = peek_16_in_page(byte as u16);
            let address = base.wrapping_add(y as u16);
            format!(
                "(${:02X}),Y = {:04X} @ {:04X} = {:02X}",
                byte,
                base,
                address,
                bus.peek(address)
            )
        }
    };
    format!("{} {}", instruction.mnemonic, argument)
}

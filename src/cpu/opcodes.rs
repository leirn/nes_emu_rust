//! The 256 opcodes of the 6502, as data: mnemonic, addressing mode and operation.
//!
//! Generated from a compact specification. Unofficial opcodes have their mnemonic
//! prefixed with `*`, as in nestest logs.
//! See https://www.nesdev.org/wiki/CPU_unofficial_opcodes
use super::addressing::Mode;
use super::operations::*;
use super::Cpu;

/// Kind of instruction, which decides the sequence of bus accesses
#[derive(Clone, Copy)]
pub enum Operation {
    /// Reads its operand: LDA, ADC, CMP...
    Read(fn(&mut Cpu, u8)),
    /// Writes a register: STA, STX...
    Write(fn(&mut Cpu) -> u8),
    /// Reads, writes back the value, then writes the result: ASL, INC...
    ReadModifyWrite(fn(&mut Cpu, u8) -> u8),
    /// 2 cycles, no operand: CLC, TAX, INX...
    Implied(fn(&mut Cpu)),
    Branch(fn(&Cpu) -> bool),
    Push(fn(&mut Cpu) -> u8),
    Pull(fn(&mut Cpu, u8)),
    /// SHA, SHX, SHY, TAS
    UnstableStore(fn(&mut Cpu) -> u8),
    Jmp,
    Jsr,
    Rts,
    Rti,
    Brk,
    Jam,
}

pub struct Opcode {
    pub mnemonic: &'static str,
    pub mode: Mode,
    pub operation: Operation,
}

pub static OPCODES: [Opcode; 256] = [
    /* 0x00 */
    Opcode {
        mnemonic: "BRK",
        mode: Mode::Implied,
        operation: Operation::Brk,
    },
    /* 0x01 */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::IndirectX,
        operation: Operation::Read(ora),
    },
    /* 0x02 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x03 */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::IndirectX,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x04 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPage,
        operation: Operation::Read(nop_read),
    },
    /* 0x05 */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::ZeroPage,
        operation: Operation::Read(ora),
    },
    /* 0x06 */
    Opcode {
        mnemonic: "ASL",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(asl),
    },
    /* 0x07 */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x08 */
    Opcode {
        mnemonic: "PHP",
        mode: Mode::Implied,
        operation: Operation::Push(php),
    },
    /* 0x09 */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::Immediate,
        operation: Operation::Read(ora),
    },
    /* 0x0A */
    Opcode {
        mnemonic: "ASL",
        mode: Mode::Accumulator,
        operation: Operation::ReadModifyWrite(asl),
    },
    /* 0x0B */
    Opcode {
        mnemonic: "*ANC",
        mode: Mode::Immediate,
        operation: Operation::Read(anc),
    },
    /* 0x0C */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Absolute,
        operation: Operation::Read(nop_read),
    },
    /* 0x0D */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::Absolute,
        operation: Operation::Read(ora),
    },
    /* 0x0E */
    Opcode {
        mnemonic: "ASL",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(asl),
    },
    /* 0x0F */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x10 */
    Opcode {
        mnemonic: "BPL",
        mode: Mode::Relative,
        operation: Operation::Branch(bpl),
    },
    /* 0x11 */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::IndirectY,
        operation: Operation::Read(ora),
    },
    /* 0x12 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x13 */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::IndirectY,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x14 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(nop_read),
    },
    /* 0x15 */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(ora),
    },
    /* 0x16 */
    Opcode {
        mnemonic: "ASL",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(asl),
    },
    /* 0x17 */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x18 */
    Opcode {
        mnemonic: "CLC",
        mode: Mode::Implied,
        operation: Operation::Implied(clc),
    },
    /* 0x19 */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(ora),
    },
    /* 0x1A */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0x1B */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::AbsoluteY,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x1C */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(nop_read),
    },
    /* 0x1D */
    Opcode {
        mnemonic: "ORA",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(ora),
    },
    /* 0x1E */
    Opcode {
        mnemonic: "ASL",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(asl),
    },
    /* 0x1F */
    Opcode {
        mnemonic: "*SLO",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(slo),
    },
    /* 0x20 */
    Opcode {
        mnemonic: "JSR",
        mode: Mode::Absolute,
        operation: Operation::Jsr,
    },
    /* 0x21 */
    Opcode {
        mnemonic: "AND",
        mode: Mode::IndirectX,
        operation: Operation::Read(and),
    },
    /* 0x22 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x23 */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::IndirectX,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x24 */
    Opcode {
        mnemonic: "BIT",
        mode: Mode::ZeroPage,
        operation: Operation::Read(bit),
    },
    /* 0x25 */
    Opcode {
        mnemonic: "AND",
        mode: Mode::ZeroPage,
        operation: Operation::Read(and),
    },
    /* 0x26 */
    Opcode {
        mnemonic: "ROL",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(rol),
    },
    /* 0x27 */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x28 */
    Opcode {
        mnemonic: "PLP",
        mode: Mode::Implied,
        operation: Operation::Pull(plp),
    },
    /* 0x29 */
    Opcode {
        mnemonic: "AND",
        mode: Mode::Immediate,
        operation: Operation::Read(and),
    },
    /* 0x2A */
    Opcode {
        mnemonic: "ROL",
        mode: Mode::Accumulator,
        operation: Operation::ReadModifyWrite(rol),
    },
    /* 0x2B */
    Opcode {
        mnemonic: "*ANC",
        mode: Mode::Immediate,
        operation: Operation::Read(anc),
    },
    /* 0x2C */
    Opcode {
        mnemonic: "BIT",
        mode: Mode::Absolute,
        operation: Operation::Read(bit),
    },
    /* 0x2D */
    Opcode {
        mnemonic: "AND",
        mode: Mode::Absolute,
        operation: Operation::Read(and),
    },
    /* 0x2E */
    Opcode {
        mnemonic: "ROL",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(rol),
    },
    /* 0x2F */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x30 */
    Opcode {
        mnemonic: "BMI",
        mode: Mode::Relative,
        operation: Operation::Branch(bmi),
    },
    /* 0x31 */
    Opcode {
        mnemonic: "AND",
        mode: Mode::IndirectY,
        operation: Operation::Read(and),
    },
    /* 0x32 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x33 */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::IndirectY,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x34 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(nop_read),
    },
    /* 0x35 */
    Opcode {
        mnemonic: "AND",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(and),
    },
    /* 0x36 */
    Opcode {
        mnemonic: "ROL",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(rol),
    },
    /* 0x37 */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x38 */
    Opcode {
        mnemonic: "SEC",
        mode: Mode::Implied,
        operation: Operation::Implied(sec),
    },
    /* 0x39 */
    Opcode {
        mnemonic: "AND",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(and),
    },
    /* 0x3A */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0x3B */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::AbsoluteY,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x3C */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(nop_read),
    },
    /* 0x3D */
    Opcode {
        mnemonic: "AND",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(and),
    },
    /* 0x3E */
    Opcode {
        mnemonic: "ROL",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(rol),
    },
    /* 0x3F */
    Opcode {
        mnemonic: "*RLA",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(rla),
    },
    /* 0x40 */
    Opcode {
        mnemonic: "RTI",
        mode: Mode::Implied,
        operation: Operation::Rti,
    },
    /* 0x41 */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::IndirectX,
        operation: Operation::Read(eor),
    },
    /* 0x42 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x43 */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::IndirectX,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x44 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPage,
        operation: Operation::Read(nop_read),
    },
    /* 0x45 */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::ZeroPage,
        operation: Operation::Read(eor),
    },
    /* 0x46 */
    Opcode {
        mnemonic: "LSR",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(lsr),
    },
    /* 0x47 */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x48 */
    Opcode {
        mnemonic: "PHA",
        mode: Mode::Implied,
        operation: Operation::Push(pha),
    },
    /* 0x49 */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::Immediate,
        operation: Operation::Read(eor),
    },
    /* 0x4A */
    Opcode {
        mnemonic: "LSR",
        mode: Mode::Accumulator,
        operation: Operation::ReadModifyWrite(lsr),
    },
    /* 0x4B */
    Opcode {
        mnemonic: "*ALR",
        mode: Mode::Immediate,
        operation: Operation::Read(alr),
    },
    /* 0x4C */
    Opcode {
        mnemonic: "JMP",
        mode: Mode::Absolute,
        operation: Operation::Jmp,
    },
    /* 0x4D */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::Absolute,
        operation: Operation::Read(eor),
    },
    /* 0x4E */
    Opcode {
        mnemonic: "LSR",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(lsr),
    },
    /* 0x4F */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x50 */
    Opcode {
        mnemonic: "BVC",
        mode: Mode::Relative,
        operation: Operation::Branch(bvc),
    },
    /* 0x51 */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::IndirectY,
        operation: Operation::Read(eor),
    },
    /* 0x52 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x53 */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::IndirectY,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x54 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(nop_read),
    },
    /* 0x55 */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(eor),
    },
    /* 0x56 */
    Opcode {
        mnemonic: "LSR",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(lsr),
    },
    /* 0x57 */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x58 */
    Opcode {
        mnemonic: "CLI",
        mode: Mode::Implied,
        operation: Operation::Implied(cli),
    },
    /* 0x59 */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(eor),
    },
    /* 0x5A */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0x5B */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::AbsoluteY,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x5C */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(nop_read),
    },
    /* 0x5D */
    Opcode {
        mnemonic: "EOR",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(eor),
    },
    /* 0x5E */
    Opcode {
        mnemonic: "LSR",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(lsr),
    },
    /* 0x5F */
    Opcode {
        mnemonic: "*SRE",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(sre),
    },
    /* 0x60 */
    Opcode {
        mnemonic: "RTS",
        mode: Mode::Implied,
        operation: Operation::Rts,
    },
    /* 0x61 */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::IndirectX,
        operation: Operation::Read(adc),
    },
    /* 0x62 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x63 */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::IndirectX,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x64 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPage,
        operation: Operation::Read(nop_read),
    },
    /* 0x65 */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::ZeroPage,
        operation: Operation::Read(adc),
    },
    /* 0x66 */
    Opcode {
        mnemonic: "ROR",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(ror),
    },
    /* 0x67 */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x68 */
    Opcode {
        mnemonic: "PLA",
        mode: Mode::Implied,
        operation: Operation::Pull(pla),
    },
    /* 0x69 */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::Immediate,
        operation: Operation::Read(adc),
    },
    /* 0x6A */
    Opcode {
        mnemonic: "ROR",
        mode: Mode::Accumulator,
        operation: Operation::ReadModifyWrite(ror),
    },
    /* 0x6B */
    Opcode {
        mnemonic: "*ARR",
        mode: Mode::Immediate,
        operation: Operation::Read(arr),
    },
    /* 0x6C */
    Opcode {
        mnemonic: "JMP",
        mode: Mode::Indirect,
        operation: Operation::Jmp,
    },
    /* 0x6D */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::Absolute,
        operation: Operation::Read(adc),
    },
    /* 0x6E */
    Opcode {
        mnemonic: "ROR",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(ror),
    },
    /* 0x6F */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x70 */
    Opcode {
        mnemonic: "BVS",
        mode: Mode::Relative,
        operation: Operation::Branch(bvs),
    },
    /* 0x71 */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::IndirectY,
        operation: Operation::Read(adc),
    },
    /* 0x72 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x73 */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::IndirectY,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x74 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(nop_read),
    },
    /* 0x75 */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(adc),
    },
    /* 0x76 */
    Opcode {
        mnemonic: "ROR",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(ror),
    },
    /* 0x77 */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x78 */
    Opcode {
        mnemonic: "SEI",
        mode: Mode::Implied,
        operation: Operation::Implied(sei),
    },
    /* 0x79 */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(adc),
    },
    /* 0x7A */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0x7B */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::AbsoluteY,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x7C */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(nop_read),
    },
    /* 0x7D */
    Opcode {
        mnemonic: "ADC",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(adc),
    },
    /* 0x7E */
    Opcode {
        mnemonic: "ROR",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(ror),
    },
    /* 0x7F */
    Opcode {
        mnemonic: "*RRA",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(rra),
    },
    /* 0x80 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Immediate,
        operation: Operation::Read(nop_read),
    },
    /* 0x81 */
    Opcode {
        mnemonic: "STA",
        mode: Mode::IndirectX,
        operation: Operation::Write(sta),
    },
    /* 0x82 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Immediate,
        operation: Operation::Read(nop_read),
    },
    /* 0x83 */
    Opcode {
        mnemonic: "*SAX",
        mode: Mode::IndirectX,
        operation: Operation::Write(sax),
    },
    /* 0x84 */
    Opcode {
        mnemonic: "STY",
        mode: Mode::ZeroPage,
        operation: Operation::Write(sty),
    },
    /* 0x85 */
    Opcode {
        mnemonic: "STA",
        mode: Mode::ZeroPage,
        operation: Operation::Write(sta),
    },
    /* 0x86 */
    Opcode {
        mnemonic: "STX",
        mode: Mode::ZeroPage,
        operation: Operation::Write(stx),
    },
    /* 0x87 */
    Opcode {
        mnemonic: "*SAX",
        mode: Mode::ZeroPage,
        operation: Operation::Write(sax),
    },
    /* 0x88 */
    Opcode {
        mnemonic: "DEY",
        mode: Mode::Implied,
        operation: Operation::Implied(dey),
    },
    /* 0x89 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Immediate,
        operation: Operation::Read(nop_read),
    },
    /* 0x8A */
    Opcode {
        mnemonic: "TXA",
        mode: Mode::Implied,
        operation: Operation::Implied(txa),
    },
    /* 0x8B */
    Opcode {
        mnemonic: "*ANE",
        mode: Mode::Immediate,
        operation: Operation::Read(ane),
    },
    /* 0x8C */
    Opcode {
        mnemonic: "STY",
        mode: Mode::Absolute,
        operation: Operation::Write(sty),
    },
    /* 0x8D */
    Opcode {
        mnemonic: "STA",
        mode: Mode::Absolute,
        operation: Operation::Write(sta),
    },
    /* 0x8E */
    Opcode {
        mnemonic: "STX",
        mode: Mode::Absolute,
        operation: Operation::Write(stx),
    },
    /* 0x8F */
    Opcode {
        mnemonic: "*SAX",
        mode: Mode::Absolute,
        operation: Operation::Write(sax),
    },
    /* 0x90 */
    Opcode {
        mnemonic: "BCC",
        mode: Mode::Relative,
        operation: Operation::Branch(bcc),
    },
    /* 0x91 */
    Opcode {
        mnemonic: "STA",
        mode: Mode::IndirectY,
        operation: Operation::Write(sta),
    },
    /* 0x92 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0x93 */
    Opcode {
        mnemonic: "*SHA",
        mode: Mode::IndirectY,
        operation: Operation::UnstableStore(sha),
    },
    /* 0x94 */
    Opcode {
        mnemonic: "STY",
        mode: Mode::ZeroPageX,
        operation: Operation::Write(sty),
    },
    /* 0x95 */
    Opcode {
        mnemonic: "STA",
        mode: Mode::ZeroPageX,
        operation: Operation::Write(sta),
    },
    /* 0x96 */
    Opcode {
        mnemonic: "STX",
        mode: Mode::ZeroPageY,
        operation: Operation::Write(stx),
    },
    /* 0x97 */
    Opcode {
        mnemonic: "*SAX",
        mode: Mode::ZeroPageY,
        operation: Operation::Write(sax),
    },
    /* 0x98 */
    Opcode {
        mnemonic: "TYA",
        mode: Mode::Implied,
        operation: Operation::Implied(tya),
    },
    /* 0x99 */
    Opcode {
        mnemonic: "STA",
        mode: Mode::AbsoluteY,
        operation: Operation::Write(sta),
    },
    /* 0x9A */
    Opcode {
        mnemonic: "TXS",
        mode: Mode::Implied,
        operation: Operation::Implied(txs),
    },
    /* 0x9B */
    Opcode {
        mnemonic: "*TAS",
        mode: Mode::AbsoluteY,
        operation: Operation::UnstableStore(tas),
    },
    /* 0x9C */
    Opcode {
        mnemonic: "*SHY",
        mode: Mode::AbsoluteX,
        operation: Operation::UnstableStore(shy),
    },
    /* 0x9D */
    Opcode {
        mnemonic: "STA",
        mode: Mode::AbsoluteX,
        operation: Operation::Write(sta),
    },
    /* 0x9E */
    Opcode {
        mnemonic: "*SHX",
        mode: Mode::AbsoluteY,
        operation: Operation::UnstableStore(shx),
    },
    /* 0x9F */
    Opcode {
        mnemonic: "*SHA",
        mode: Mode::AbsoluteY,
        operation: Operation::UnstableStore(sha),
    },
    /* 0xA0 */
    Opcode {
        mnemonic: "LDY",
        mode: Mode::Immediate,
        operation: Operation::Read(ldy),
    },
    /* 0xA1 */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::IndirectX,
        operation: Operation::Read(lda),
    },
    /* 0xA2 */
    Opcode {
        mnemonic: "LDX",
        mode: Mode::Immediate,
        operation: Operation::Read(ldx),
    },
    /* 0xA3 */
    Opcode {
        mnemonic: "*LAX",
        mode: Mode::IndirectX,
        operation: Operation::Read(lax),
    },
    /* 0xA4 */
    Opcode {
        mnemonic: "LDY",
        mode: Mode::ZeroPage,
        operation: Operation::Read(ldy),
    },
    /* 0xA5 */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::ZeroPage,
        operation: Operation::Read(lda),
    },
    /* 0xA6 */
    Opcode {
        mnemonic: "LDX",
        mode: Mode::ZeroPage,
        operation: Operation::Read(ldx),
    },
    /* 0xA7 */
    Opcode {
        mnemonic: "*LAX",
        mode: Mode::ZeroPage,
        operation: Operation::Read(lax),
    },
    /* 0xA8 */
    Opcode {
        mnemonic: "TAY",
        mode: Mode::Implied,
        operation: Operation::Implied(tay),
    },
    /* 0xA9 */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::Immediate,
        operation: Operation::Read(lda),
    },
    /* 0xAA */
    Opcode {
        mnemonic: "TAX",
        mode: Mode::Implied,
        operation: Operation::Implied(tax),
    },
    /* 0xAB */
    Opcode {
        mnemonic: "*LXA",
        mode: Mode::Immediate,
        operation: Operation::Read(lxa),
    },
    /* 0xAC */
    Opcode {
        mnemonic: "LDY",
        mode: Mode::Absolute,
        operation: Operation::Read(ldy),
    },
    /* 0xAD */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::Absolute,
        operation: Operation::Read(lda),
    },
    /* 0xAE */
    Opcode {
        mnemonic: "LDX",
        mode: Mode::Absolute,
        operation: Operation::Read(ldx),
    },
    /* 0xAF */
    Opcode {
        mnemonic: "*LAX",
        mode: Mode::Absolute,
        operation: Operation::Read(lax),
    },
    /* 0xB0 */
    Opcode {
        mnemonic: "BCS",
        mode: Mode::Relative,
        operation: Operation::Branch(bcs),
    },
    /* 0xB1 */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::IndirectY,
        operation: Operation::Read(lda),
    },
    /* 0xB2 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0xB3 */
    Opcode {
        mnemonic: "*LAX",
        mode: Mode::IndirectY,
        operation: Operation::Read(lax),
    },
    /* 0xB4 */
    Opcode {
        mnemonic: "LDY",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(ldy),
    },
    /* 0xB5 */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(lda),
    },
    /* 0xB6 */
    Opcode {
        mnemonic: "LDX",
        mode: Mode::ZeroPageY,
        operation: Operation::Read(ldx),
    },
    /* 0xB7 */
    Opcode {
        mnemonic: "*LAX",
        mode: Mode::ZeroPageY,
        operation: Operation::Read(lax),
    },
    /* 0xB8 */
    Opcode {
        mnemonic: "CLV",
        mode: Mode::Implied,
        operation: Operation::Implied(clv),
    },
    /* 0xB9 */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(lda),
    },
    /* 0xBA */
    Opcode {
        mnemonic: "TSX",
        mode: Mode::Implied,
        operation: Operation::Implied(tsx),
    },
    /* 0xBB */
    Opcode {
        mnemonic: "*LAS",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(las),
    },
    /* 0xBC */
    Opcode {
        mnemonic: "LDY",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(ldy),
    },
    /* 0xBD */
    Opcode {
        mnemonic: "LDA",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(lda),
    },
    /* 0xBE */
    Opcode {
        mnemonic: "LDX",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(ldx),
    },
    /* 0xBF */
    Opcode {
        mnemonic: "*LAX",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(lax),
    },
    /* 0xC0 */
    Opcode {
        mnemonic: "CPY",
        mode: Mode::Immediate,
        operation: Operation::Read(cpy),
    },
    /* 0xC1 */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::IndirectX,
        operation: Operation::Read(cmp),
    },
    /* 0xC2 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Immediate,
        operation: Operation::Read(nop_read),
    },
    /* 0xC3 */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::IndirectX,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xC4 */
    Opcode {
        mnemonic: "CPY",
        mode: Mode::ZeroPage,
        operation: Operation::Read(cpy),
    },
    /* 0xC5 */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::ZeroPage,
        operation: Operation::Read(cmp),
    },
    /* 0xC6 */
    Opcode {
        mnemonic: "DEC",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(dec),
    },
    /* 0xC7 */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xC8 */
    Opcode {
        mnemonic: "INY",
        mode: Mode::Implied,
        operation: Operation::Implied(iny),
    },
    /* 0xC9 */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::Immediate,
        operation: Operation::Read(cmp),
    },
    /* 0xCA */
    Opcode {
        mnemonic: "DEX",
        mode: Mode::Implied,
        operation: Operation::Implied(dex),
    },
    /* 0xCB */
    Opcode {
        mnemonic: "*AXS",
        mode: Mode::Immediate,
        operation: Operation::Read(axs),
    },
    /* 0xCC */
    Opcode {
        mnemonic: "CPY",
        mode: Mode::Absolute,
        operation: Operation::Read(cpy),
    },
    /* 0xCD */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::Absolute,
        operation: Operation::Read(cmp),
    },
    /* 0xCE */
    Opcode {
        mnemonic: "DEC",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(dec),
    },
    /* 0xCF */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xD0 */
    Opcode {
        mnemonic: "BNE",
        mode: Mode::Relative,
        operation: Operation::Branch(bne),
    },
    /* 0xD1 */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::IndirectY,
        operation: Operation::Read(cmp),
    },
    /* 0xD2 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0xD3 */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::IndirectY,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xD4 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(nop_read),
    },
    /* 0xD5 */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(cmp),
    },
    /* 0xD6 */
    Opcode {
        mnemonic: "DEC",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(dec),
    },
    /* 0xD7 */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xD8 */
    Opcode {
        mnemonic: "CLD",
        mode: Mode::Implied,
        operation: Operation::Implied(cld),
    },
    /* 0xD9 */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(cmp),
    },
    /* 0xDA */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0xDB */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::AbsoluteY,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xDC */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(nop_read),
    },
    /* 0xDD */
    Opcode {
        mnemonic: "CMP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(cmp),
    },
    /* 0xDE */
    Opcode {
        mnemonic: "DEC",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(dec),
    },
    /* 0xDF */
    Opcode {
        mnemonic: "*DCP",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(dcp),
    },
    /* 0xE0 */
    Opcode {
        mnemonic: "CPX",
        mode: Mode::Immediate,
        operation: Operation::Read(cpx),
    },
    /* 0xE1 */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::IndirectX,
        operation: Operation::Read(sbc),
    },
    /* 0xE2 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Immediate,
        operation: Operation::Read(nop_read),
    },
    /* 0xE3 */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::IndirectX,
        operation: Operation::ReadModifyWrite(isc),
    },
    /* 0xE4 */
    Opcode {
        mnemonic: "CPX",
        mode: Mode::ZeroPage,
        operation: Operation::Read(cpx),
    },
    /* 0xE5 */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::ZeroPage,
        operation: Operation::Read(sbc),
    },
    /* 0xE6 */
    Opcode {
        mnemonic: "INC",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(inc),
    },
    /* 0xE7 */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::ZeroPage,
        operation: Operation::ReadModifyWrite(isc),
    },
    /* 0xE8 */
    Opcode {
        mnemonic: "INX",
        mode: Mode::Implied,
        operation: Operation::Implied(inx),
    },
    /* 0xE9 */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::Immediate,
        operation: Operation::Read(sbc),
    },
    /* 0xEA */
    Opcode {
        mnemonic: "NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0xEB */
    Opcode {
        mnemonic: "*SBC",
        mode: Mode::Immediate,
        operation: Operation::Read(sbc),
    },
    /* 0xEC */
    Opcode {
        mnemonic: "CPX",
        mode: Mode::Absolute,
        operation: Operation::Read(cpx),
    },
    /* 0xED */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::Absolute,
        operation: Operation::Read(sbc),
    },
    /* 0xEE */
    Opcode {
        mnemonic: "INC",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(inc),
    },
    /* 0xEF */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::Absolute,
        operation: Operation::ReadModifyWrite(isc),
    },
    /* 0xF0 */
    Opcode {
        mnemonic: "BEQ",
        mode: Mode::Relative,
        operation: Operation::Branch(beq),
    },
    /* 0xF1 */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::IndirectY,
        operation: Operation::Read(sbc),
    },
    /* 0xF2 */
    Opcode {
        mnemonic: "*JAM",
        mode: Mode::Implied,
        operation: Operation::Jam,
    },
    /* 0xF3 */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::IndirectY,
        operation: Operation::ReadModifyWrite(isc),
    },
    /* 0xF4 */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(nop_read),
    },
    /* 0xF5 */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::ZeroPageX,
        operation: Operation::Read(sbc),
    },
    /* 0xF6 */
    Opcode {
        mnemonic: "INC",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(inc),
    },
    /* 0xF7 */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::ZeroPageX,
        operation: Operation::ReadModifyWrite(isc),
    },
    /* 0xF8 */
    Opcode {
        mnemonic: "SED",
        mode: Mode::Implied,
        operation: Operation::Implied(sed),
    },
    /* 0xF9 */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::AbsoluteY,
        operation: Operation::Read(sbc),
    },
    /* 0xFA */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::Implied,
        operation: Operation::Implied(nop),
    },
    /* 0xFB */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::AbsoluteY,
        operation: Operation::ReadModifyWrite(isc),
    },
    /* 0xFC */
    Opcode {
        mnemonic: "*NOP",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(nop_read),
    },
    /* 0xFD */
    Opcode {
        mnemonic: "SBC",
        mode: Mode::AbsoluteX,
        operation: Operation::Read(sbc),
    },
    /* 0xFE */
    Opcode {
        mnemonic: "INC",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(inc),
    },
    /* 0xFF */
    Opcode {
        mnemonic: "*ISB",
        mode: Mode::AbsoluteX,
        operation: Operation::ReadModifyWrite(isc),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_opcodes_count() {
        let official = OPCODES
            .iter()
            .filter(|o| !o.mnemonic.starts_with('*'))
            .count();
        assert_eq!(official, 151);
    }

    #[test]
    fn known_entries() {
        assert_eq!(OPCODES[0xa4].mnemonic, "LDY");
        assert_eq!(OPCODES[0xa4].mode, Mode::ZeroPage);
        assert_eq!(OPCODES[0xf0].mnemonic, "BEQ");
        assert_eq!(OPCODES[0x6c].mode, Mode::Indirect);
        assert_eq!(OPCODES[0xe6].mnemonic, "INC");
        assert_eq!(OPCODES[0x0b].mnemonic, "*ANC");
    }
}

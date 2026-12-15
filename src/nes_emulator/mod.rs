//! Emulator main engine
mod clock;
use log::{debug, info};
use regex::Regex;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use std::cell::RefCell;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::io::BufWriter;
use std::io::Write;
use std::rc::Rc;
use std::sync::LazyLock;

use crate::cartridge::Cartridge;
use crate::cpu::instructions::INSTRUCTION_TABLE;
use crate::cpu::opcodes::OPCODES;
use crate::cpu::Cpu;

pub struct NesEmulator {
    pause: bool,
    is_test_mode: bool,
    pub sdl_context: Rc<RefCell<sdl2::Sdl>>,
    clock: clock::Clock,
    _cartridge: Rc<RefCell<Cartridge>>,
    cpu: Cpu,
    lines: Vec<String>,
    line_index: usize,
    log_file: Option<std::io::BufWriter<std::fs::File>>,
    is_test_finished: bool,
}

impl NesEmulator {
    /// Instantiate the Emulator
    pub fn new(rom_file: String) -> NesEmulator {
        let _sdl_context = Rc::new(RefCell::new(sdl2::init().unwrap()));
        info!("SDL Context initialized");

        let _cartridge = Rc::new(RefCell::new(Cartridge::new(rom_file)));
        let _cpu = Cpu::new(_sdl_context.clone(), _cartridge.clone());

        NesEmulator {
            pause: false,
            is_test_mode: false,
            sdl_context: _sdl_context,
            clock: clock::Clock::new(60), // 60 fps target
            _cartridge,
            cpu: _cpu,
            lines: vec![],
            line_index: 0,
            log_file: None,
            is_test_finished: false,
        }
    }

    /// Power on: initialise every component. Must be called before `step`
    pub fn power_on(&mut self, entry_point: Option<u16>) {
        self.cpu.bus.apu.start();
        self.cpu.bus.ppu.start();
        self.cpu.start(entry_point);
        self.cpu.bus.ppu.next();
        self.cpu.bus.ppu.next();
        self.cpu.bus.ppu.next();
    }

    /// Execute one CPU cycle (and the matching 3 PPU cycles).
    ///
    /// Returns true when a frame has just been completed.
    pub fn step(&mut self) -> bool {
        // Interrupts are taken between two instructions
        if self.cpu.get_remaining_cycles() == 0 {
            if self.cpu.bus.interrupt.borrow_mut().check_and_clear_nmi() {
                self.cpu.nmi();
            } else if !self.cpu.get_interrupt_flag() && self.is_irq_line_active() {
                self.cpu.irq();
            }
        }
        let stall_cycles = self.cpu.bus.tick_apu();
        if stall_cycles > 0 {
            self.cpu.stall(stall_cycles);
        }
        self.cpu.next();
        self.cpu.bus.ppu.next();
        self.cpu.bus.ppu.next();
        self.cpu.bus.ppu.next();

        if self.is_test_mode && self.cpu.get_remaining_cycles() == 0 {
            let cpu_status = self.cpu.get_status();
            let ppu_status = self.cpu.bus.ppu.get_status();
            self.check_test(cpu_status, ppu_status);
        }

        if self.log_file.is_some() && self.cpu.get_remaining_cycles() == 0 {
            let log = self.get_status_log();
            if let Some(log_file) = self.log_file.as_mut() {
                writeln!(log_file, "{}", log).expect("Cannot write execution log");
            }
        }

        self.cpu
            .bus
            .interrupt
            .borrow_mut()
            .check_and_clear_frame_updated()
    }

    /// IRQ is level triggered: it stays active until the APU or the mapper acknowledges it
    fn is_irq_line_active(&mut self) -> bool {
        self.cpu.bus.apu.irq_line() || self.cpu.bus.interrupt.borrow_mut().check_and_clear_irq()
    }

    /// Run until the end of the current frame. Returns false if the reference log test ended
    pub fn run_frame(&mut self) -> bool {
        while !self.step() {
            if self.is_test_finished {
                return false;
            }
        }
        !self.is_test_finished
    }

    /// Runs a test ROM following blargg's convention and returns its result.
    ///
    /// The ROM writes its status at $6000 (0x80 = running, 0x81 = reset needed,
    /// other = final result code, 0 meaning success), the signature DE B0 61 at
    /// $6001-$6003 and a zero terminated message from $6004.
    pub fn run_test_rom(&mut self, max_frames: u32) -> Result<String, String> {
        self.power_on(None);
        let mut reset_countdown: Option<u32> = None;
        for _ in 0..max_frames {
            self.run_frame();
            let bus = &self.cpu.bus;
            let has_signature =
                bus.peek(0x6001) == 0xde && bus.peek(0x6002) == 0xb0 && bus.peek(0x6003) == 0x61;
            if !has_signature {
                continue;
            }
            match bus.peek(0x6000) {
                0x80 => (),
                0x81 => {
                    // The ROM asks for a reset, pressed after at least 100ms
                    match reset_countdown {
                        None => reset_countdown = Some(6),
                        Some(0) => {
                            self.cpu.reset();
                            reset_countdown = None;
                        }
                        Some(n) => reset_countdown = Some(n - 1),
                    }
                }
                code => {
                    let message = self.read_test_message();
                    return if code == 0 {
                        Ok(message)
                    } else {
                        Err(format!("result code {}: {}", code, message))
                    };
                }
            }
        }
        Err(format!(
            "no result after {} frames: {}",
            max_frames,
            self.read_test_message()
        ))
    }

    /// Zero terminated text written by a test ROM from $6004
    fn read_test_message(&self) -> String {
        (0x6004..0x7000u16)
            .map(|address| self.cpu.bus.peek(address))
            .take_while(|&byte| byte != 0)
            .map(|byte| byte as char)
            .collect::<String>()
            .trim()
            .to_string()
    }

    /// Keep the emulation at the NES speed.
    ///
    /// With sound, the audio device sets the pace: wait while more than ~2 frames of
    /// audio are queued. This keeps sound and image in sync without drift.
    /// Without sound, the clock targets 60 frames per second.
    fn wait_for_next_frame(&mut self) {
        const MAX_QUEUED_SAMPLES: u32 = 2 * 735; // 2 frames at 44.1kHz
        const MAX_WAIT_MS: u32 = 100; // In case the audio device stops consuming
        if self.cpu.bus.apu.queued_samples().is_some() {
            let mut waited = 0;
            while self.cpu.bus.apu.queued_samples().unwrap_or(0) > MAX_QUEUED_SAMPLES
                && waited < MAX_WAIT_MS
            {
                std::thread::sleep(std::time::Duration::from_millis(1));
                waited += 1;
            }
        } else {
            self.clock.tick();
        }
    }

    /// Starts and runs the Emulator execution
    pub fn start(&mut self, entry_point: Option<u16>) {
        self.power_on(entry_point);

        let mut continuer: bool = true;

        while continuer {
            if self.pause {
                std::thread::sleep(std::time::Duration::from_millis(16));
            } else {
                if !self.run_frame() {
                    break; // Reference log test is over
                }
                self.wait_for_next_frame();
                debug!("FPS : {}", self.clock.get_fps());
            }

            // Inputs are polled once per frame, as games read the controllers once per frame
            let mut event_pump = self.sdl_context.borrow_mut().event_pump().unwrap();
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Keycode::Q),
                        ..
                    } => continuer = false,
                    Event::KeyDown {
                        keycode: Some(Keycode::P),
                        ..
                    } => self.toggle_pause(),
                    Event::KeyDown {
                        keycode: Some(Keycode::S),
                        ..
                    } => println!("{}", self.get_status_log()),
                    Event::KeyDown {
                        keycode: Some(Keycode::Up),
                        ..
                    } => self.cpu.bus.controller_1.set_up(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Up),
                        ..
                    } => self.cpu.bus.controller_1.clear_up(),
                    Event::KeyDown {
                        keycode: Some(Keycode::Down),
                        ..
                    } => self.cpu.bus.controller_1.set_down(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Down),
                        ..
                    } => self.cpu.bus.controller_1.clear_down(),
                    Event::KeyDown {
                        keycode: Some(Keycode::Left),
                        ..
                    } => self.cpu.bus.controller_1.set_left(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Left),
                        ..
                    } => self.cpu.bus.controller_1.clear_left(),
                    Event::KeyDown {
                        keycode: Some(Keycode::Right),
                        ..
                    } => self.cpu.bus.controller_1.set_right(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Right),
                        ..
                    } => self.cpu.bus.controller_1.clear_right(),
                    Event::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    } => self.cpu.bus.controller_1.set_select(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Escape),
                        ..
                    } => self.cpu.bus.controller_1.clear_select(),
                    Event::KeyDown {
                        keycode: Some(Keycode::Return),
                        ..
                    } => self.cpu.bus.controller_1.set_start(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Return),
                        ..
                    } => self.cpu.bus.controller_1.clear_start(),
                    Event::KeyDown {
                        keycode: Some(Keycode::Space),
                        ..
                    } => self.cpu.bus.controller_1.set_a(),
                    Event::KeyUp {
                        keycode: Some(Keycode::Space),
                        ..
                    } => self.cpu.bus.controller_1.clear_a(),
                    Event::KeyDown {
                        keycode: Some(Keycode::LCtrl),
                        ..
                    } => self.cpu.bus.controller_1.set_b(),
                    Event::KeyUp {
                        keycode: Some(Keycode::LCtrl),
                        ..
                    } => self.cpu.bus.controller_1.clear_b(),
                    _ => (),
                }
            }
        }
    }

    fn get_status_log(&mut self) -> String {
        let cpu_status = self.cpu.get_status();
        let ppu_status = self.cpu.bus.ppu.get_status();
        let ppu_full_status = self.cpu.bus.ppu.get_ppustatus_as_string();
        let opcode = self.cpu.bus.peek(cpu_status.program_counter);
        let mut opcode_arg_1 = "  ".to_string();
        let mut opcode_arg_2 = "  ".to_string();
        if OPCODES[&opcode].len > 1 {
            opcode_arg_1 = format!(
                "{:02x}",
                self.cpu
                    .bus
                    .peek(cpu_status.program_counter.wrapping_add(1))
            );
        }
        if OPCODES[&opcode].len > 2 {
            opcode_arg_2 = format!(
                "{:02x}",
                self.cpu
                    .bus
                    .peek(cpu_status.program_counter.wrapping_add(2))
            );
        }

        let zero_page_xor = self.cpu.bus.xor_zero_page();

        format!("{:x}  {:02x} {} {}  {:30}  A:{:02x} X:{:02x} Y:{:02x} P:{:02x} SP:{:02x} PPU:{},{} CYC:{}, ZeroPage:{:02x},{}",
            cpu_status.program_counter,
            opcode,
            opcode_arg_1,
            opcode_arg_2,
            INSTRUCTION_TABLE[opcode as usize].get_syntax(&self.cpu),
            cpu_status.accumulator,
            cpu_status.x_register,
            cpu_status.y_register,
            cpu_status.status_register,
            cpu_status.stack_pointer,
            ppu_status.line,
            ppu_status.col,
            cpu_status.total_cycles,
            zero_page_xor,
            ppu_full_status,
        )
    }

    /// Write the CPU execution log (one line per instruction) into the given file
    pub fn set_log_file(&mut self, file_name: &str) {
        let file = File::create(file_name).expect("Cannot create log file");
        self.log_file = Some(BufWriter::new(file));
    }

    /// Toggles pause on the emulator execution
    pub fn toggle_pause(&mut self) {
        self.pause = !self.pause;
    }

    /// True when the whole reference log has been checked without discrepancy
    pub fn is_test_successful(&self) -> bool {
        self.is_test_finished && self.line_index == self.lines.len()
    }

    /// Activate test mode and set the execution reference file
    pub fn set_test_mode(&mut self, file_name: &str) {
        self.is_test_mode = true;
        let test_file = File::open(file_name).unwrap();
        let buffer = BufReader::new(test_file);
        for line in buffer.lines() {
            self.lines.push(line.unwrap());
        }
    }

    /// Performs test execution against reference execution log to find descrepancies
    fn check_test(&mut self, cpu_status: crate::cpu::Status, ppu_status: crate::ppu::Status) {
        if self.is_test_finished {
            return;
        }
        if self.line_index == self.lines.len() {
            info!("Test déroulé sans erreur ! SUCCESS !!!");
            self.is_test_finished = true;
            return;
        }
        let current_line = self.lines[self.line_index].clone();
        self.line_index += 1;

        let opcode = self.cpu.bus.peek(cpu_status.program_counter);
        let mut opcode_arg_1 = "  ".to_string();
        let mut opcode_arg_2 = "  ".to_string();
        if OPCODES[&opcode].len > 1 {
            opcode_arg_1 = format!(
                "{:02x}",
                self.cpu
                    .bus
                    .peek(cpu_status.program_counter.wrapping_add(1))
            );
        }
        if OPCODES[&opcode].len > 2 {
            opcode_arg_2 = format!(
                "{:02x}",
                self.cpu
                    .bus
                    .peek(cpu_status.program_counter.wrapping_add(2))
            );
        }

        let log_status = LogFileLine::new(current_line.as_str());
        debug!("{}", current_line);
        debug!("{:x}  {:02x} {} {}  {:30}  A:{:02x} X:{:02x} Y:{:02x} P:{:02x} SP:{:02x} PPU:{},{} CYC:{}",
            cpu_status.program_counter,
            opcode,
            opcode_arg_1,
            opcode_arg_2,
            INSTRUCTION_TABLE[opcode as usize].get_syntax(&self.cpu),
            cpu_status.accumulator,
            cpu_status.x_register,
            cpu_status.y_register,
            cpu_status.status_register,
            cpu_status.stack_pointer,
            ppu_status.line,
            ppu_status.col,
            cpu_status.total_cycles,
        );

        assert_eq!(cpu_status.program_counter, log_status.program_counter);
        //assert_eq!(opcode, log_status.opcode);
        assert_eq!(cpu_status.stack_pointer, log_status.stack_pointer);
        assert_eq!(cpu_status.accumulator, log_status.accumulator);
        assert_eq!(cpu_status.x_register, log_status.x_register);
        assert_eq!(cpu_status.y_register, log_status.y_register);
        assert_eq!(cpu_status.status_register, log_status.status_register);
        assert_eq!(cpu_status.total_cycles, log_status.total_cycles);
        assert_eq!(ppu_status.col, log_status.col);
        assert_eq!(ppu_status.line, log_status.line);
    }
}

struct LogFileLine {
    pub program_counter: u16,
    pub _opcode: u8,
    pub stack_pointer: u8,
    pub accumulator: u8,
    pub x_register: u8,
    pub y_register: u8,
    pub status_register: u8,
    pub total_cycles: u32,
    pub col: u16,
    pub line: u16,
}

// Regexes used to parse reference logs, compiled once
static REGISTERS_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"A:(?P<A>[0-9A-Fa-f]{2}) X:(?P<X>[0-9A-Fa-f]{2}) Y:(?P<Y>[0-9A-Fa-f]{2}) P:(?P<P>[0-9A-Fa-f]{2}) SP:(?P<SP>[0-9A-Fa-f]{2})").unwrap()
});
static CYCLES_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"CYC:(?P<CYC>[0-9A-Fa-f]+)").unwrap());
static PPU_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"PPU:[ ]*([0-9]+),[ ]*([0-9]+)").unwrap());

impl LogFileLine {
    fn new(line: &str) -> LogFileLine {
        let result1 = REGISTERS_REGEX.captures(line).unwrap();
        let result2 = CYCLES_REGEX.captures(line).unwrap();
        let result3 = PPU_REGEX.captures(line).unwrap();

        LogFileLine {
            _opcode: 0,
            program_counter: u16::from_str_radix(&line[0..4], 16).unwrap(),
            stack_pointer: u8::from_str_radix(&result1["SP"], 16).unwrap(),
            accumulator: u8::from_str_radix(&result1["A"], 16).unwrap(),
            x_register: u8::from_str_radix(&result1["X"], 16).unwrap(),
            y_register: u8::from_str_radix(&result1["Y"], 16).unwrap(),
            status_register: u8::from_str_radix(&result1["P"], 16).unwrap(),
            total_cycles: result2["CYC"].parse::<u32>().unwrap(),
            line: result3[1].parse::<u16>().unwrap(),
            col: result3[2].parse::<u16>().unwrap(),
        }
    }
}

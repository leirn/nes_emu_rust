//! APU (Audio Processing Unit) component
//!
//! Five channels (2 pulses, triangle, noise, DMC) produce levels that are mixed
//! non-linearly. A frame counter clocks the envelopes, sweeps and length counters
//! at ~240Hz and can raise an IRQ.
//! See https://www.nesdev.org/wiki/APU
mod audio;
mod dmc;
mod envelope;
mod length_counter;
mod noise;
mod pulse;
mod triangle;

use audio::AudioOutput;
use dmc::Dmc;
use noise::Noise;
use pulse::Pulse;
use std::cell::RefCell;
use std::rc::Rc;
use triangle::Triangle;

/// Frame counter steps, in CPU cycles since the last reset (NTSC)
const FOUR_STEP_SEQUENCE: [u32; 6] = [7457, 14913, 22371, 29828, 29829, 29830];
const FIVE_STEP_SEQUENCE: [u32; 6] = [7457, 14913, 22371, 29829, 37281, 37282];

pub struct Apu {
    pulse_1: Pulse,
    pulse_2: Pulse,
    triangle: Triangle,
    noise: Noise,
    pub dmc: Dmc,

    /// CPU cycles since the last frame counter reset
    frame_cycle: u32,
    five_step_mode: bool,
    irq_inhibit: bool,
    frame_irq: bool,
    /// Write to $4017 waiting to take effect (value, remaining CPU cycles)
    pending_frame_counter_write: Option<(u8, u8)>,
    /// The pulse timers are clocked every other CPU cycle
    is_odd_cycle: bool,

    pulse_table: [f32; 31],
    tnd_table: [f32; 203],
    output: AudioOutput,
}

impl Apu {
    /// Instantiate APU component
    pub fn new(_sdl_context: Rc<RefCell<sdl2::Sdl>>) -> Apu {
        let audio = _sdl_context.borrow().audio().ok();
        Apu {
            pulse_1: Pulse::new(true),
            pulse_2: Pulse::new(false),
            triangle: Triangle::default(),
            noise: Noise::new(),
            dmc: Dmc::new(),
            frame_cycle: 0,
            five_step_mode: false,
            irq_inhibit: false,
            frame_irq: false,
            pending_frame_counter_write: None,
            is_odd_cycle: false,
            // Non-linear mixer approximations, see https://www.nesdev.org/wiki/APU_Mixer
            pulse_table: std::array::from_fn(|n| {
                if n == 0 {
                    0.0
                } else {
                    95.52 / (8128.0 / n as f32 + 100.0)
                }
            }),
            tnd_table: std::array::from_fn(|n| {
                if n == 0 {
                    0.0
                } else {
                    163.67 / (24329.0 / n as f32 + 100.0)
                }
            }),
            output: AudioOutput::new(audio),
        }
    }

    pub fn start(&mut self) {}

    /// Next APU step, called on every CPU cycle
    pub fn next(&mut self) {
        // Triangle, noise and DMC periods are in CPU cycles, pulses in APU cycles
        self.triangle.clock_timer();
        self.noise.clock_timer();
        self.dmc.clock_timer();
        if self.is_odd_cycle {
            self.pulse_1.clock_timer();
            self.pulse_2.clock_timer();
        }
        self.is_odd_cycle = !self.is_odd_cycle;

        self.clock_frame_counter();
        let sample = self.mix();
        self.output.push(sample);
    }

    fn clock_frame_counter(&mut self) {
        if let Some((value, delay)) = self.pending_frame_counter_write {
            if delay > 1 {
                self.pending_frame_counter_write = Some((value, delay - 1));
            } else {
                self.pending_frame_counter_write = None;
                self.five_step_mode = value & 0x80 != 0;
                self.frame_cycle = 0;
                // Switching to 5-step mode clocks the units immediately
                if self.five_step_mode {
                    self.clock_quarter_frame();
                    self.clock_half_frame();
                }
                // The sequence starts counting on the next cycle
                return;
            }
        }

        self.frame_cycle += 1;
        let sequence = if self.five_step_mode {
            &FIVE_STEP_SEQUENCE
        } else {
            &FOUR_STEP_SEQUENCE
        };
        let step = sequence.iter().position(|&cycle| cycle == self.frame_cycle);
        let is_four_step = !self.five_step_mode;
        match step {
            Some(0) | Some(2) => self.clock_quarter_frame(),
            Some(1) => {
                self.clock_quarter_frame();
                self.clock_half_frame();
            }
            Some(3) => self.raise_frame_irq(is_four_step),
            Some(4) => {
                self.clock_quarter_frame();
                self.clock_half_frame();
                self.raise_frame_irq(is_four_step);
            }
            Some(5) => {
                self.raise_frame_irq(is_four_step);
                self.frame_cycle = 0;
            }
            _ => (),
        }
    }

    /// The IRQ is only raised in 4-step mode, unless inhibited
    fn raise_frame_irq(&mut self, is_four_step: bool) {
        if is_four_step && !self.irq_inhibit {
            self.frame_irq = true;
        }
    }

    /// ~240Hz: envelopes and triangle linear counter
    fn clock_quarter_frame(&mut self) {
        self.pulse_1.envelope.clock();
        self.pulse_2.envelope.clock();
        self.noise.envelope.clock();
        self.triangle.clock_linear_counter();
    }

    /// ~120Hz: length counters and sweeps
    fn clock_half_frame(&mut self) {
        self.pulse_1.length_counter.clock();
        self.pulse_2.length_counter.clock();
        self.triangle.length_counter.clock();
        self.noise.length_counter.clock();
        self.pulse_1.clock_sweep();
        self.pulse_2.clock_sweep();
    }

    /// Mixer output, between 0 and 1
    fn mix(&self) -> f32 {
        let pulse = self.pulse_1.output() + self.pulse_2.output();
        let tnd = 3 * self.triangle.output() as usize
            + 2 * self.noise.output() as usize
            + self.dmc.output() as usize;
        self.pulse_table[pulse as usize] + self.tnd_table[tnd]
    }

    /// IRQ line of the APU: frame counter or end of DMC sample
    pub fn irq_line(&self) -> bool {
        self.frame_irq || self.dmc.irq_flag
    }

    /// Samples waiting to be played, None without audio device. Used to pace the emulation
    pub fn queued_samples(&self) -> Option<u32> {
        self.output.queued_samples()
    }

    /// Read APU registers: only $4015 is readable
    pub fn read_registers(&mut self, address: u16) -> u8 {
        match address {
            0x4015 => {
                let status = (self.pulse_1.length_counter.is_active() as u8)
                    | (self.pulse_2.length_counter.is_active() as u8) << 1
                    | (self.triangle.length_counter.is_active() as u8) << 2
                    | (self.noise.length_counter.is_active() as u8) << 3
                    | (self.dmc.is_active() as u8) << 4
                    | (self.frame_irq as u8) << 6
                    | (self.dmc.irq_flag as u8) << 7;
                // Reading the status acknowledges the frame IRQ
                self.frame_irq = false;
                status
            }
            _ => 0, // Write only registers (open bus, not emulated)
        }
    }

    /// Write APU registers
    pub fn write_registers(&mut self, address: u16, value: u8) {
        match address {
            0x4000..=0x4003 => self.pulse_1.write(address & 3, value),
            0x4004..=0x4007 => self.pulse_2.write(address & 3, value),
            0x4008..=0x400b => self.triangle.write(address & 3, value),
            0x400c..=0x400f => self.noise.write(address & 3, value),
            0x4010..=0x4013 => self.dmc.write(address & 3, value),
            // ---D NT21: channel enable flags
            0x4015 => {
                self.pulse_1.length_counter.set_enabled(value & 0x01 != 0);
                self.pulse_2.length_counter.set_enabled(value & 0x02 != 0);
                self.triangle.length_counter.set_enabled(value & 0x04 != 0);
                self.noise.length_counter.set_enabled(value & 0x08 != 0);
                self.dmc.set_enabled(value & 0x10 != 0);
            }
            // MI-- ----: frame counter mode and IRQ inhibit
            0x4017 => {
                self.irq_inhibit = value & 0x40 != 0;
                if self.irq_inhibit {
                    self.frame_irq = false;
                }
                // The new mode takes effect 3 or 4 CPU cycles later depending on the APU cycle
                let delay = if self.is_odd_cycle { 3 } else { 4 };
                self.pending_frame_counter_write = Some((value, delay));
            }
            _ => (),
        }
    }
}

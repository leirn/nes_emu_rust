//! Audio output: turns the APU output, produced at the CPU frequency, into 44.1kHz
//! samples queued to the SDL audio device.
use log::warn;
use sdl2::audio::{AudioQueue, AudioSpecDesired};

pub const SAMPLE_RATE: u32 = 44_100;
const CPU_FREQUENCY: f64 = 1_789_773.0; // NTSC
/// Samples sent to SDL at once
const BATCH_SIZE: usize = 512;
/// The mixer output peaks around 1.0 with every channel at full volume, but a single
/// channel is much lower: amplify to a comfortable level
const GAIN: f32 = 2.0;
/// Above this amount of queued audio, new samples are dropped instead of adding latency
/// (the emulator runs faster than real time, e.g. in tests)
const MAX_QUEUED_SAMPLES: u32 = SAMPLE_RATE / 10;

/// First-order filter, as found on the NES audio output
struct Filter {
    is_high_pass: bool,
    alpha: f32,
    previous_input: f32,
    previous_output: f32,
}

impl Filter {
    fn new(is_high_pass: bool, cutoff_frequency: f32) -> Filter {
        let rc = 1.0 / (2.0 * std::f32::consts::PI * cutoff_frequency);
        let dt = 1.0 / SAMPLE_RATE as f32;
        let alpha = if is_high_pass {
            rc / (rc + dt)
        } else {
            dt / (rc + dt)
        };
        Filter {
            is_high_pass,
            alpha,
            previous_input: 0.0,
            previous_output: 0.0,
        }
    }

    fn apply(&mut self, input: f32) -> f32 {
        let output = if self.is_high_pass {
            self.alpha * (self.previous_output + input - self.previous_input)
        } else {
            self.previous_output + self.alpha * (input - self.previous_output)
        };
        self.previous_input = input;
        self.previous_output = output;
        output
    }
}

pub struct AudioOutput {
    queue: Option<AudioQueue<f32>>,
    cycles_per_sample: f64,
    cycle_accumulator: f64,
    sum: f32,
    count: u32,
    filters: [Filter; 3],
    buffer: Vec<f32>,
}

impl AudioOutput {
    /// Open the audio device. Without one, the emulator runs silently
    pub fn new(audio: Option<sdl2::AudioSubsystem>) -> AudioOutput {
        let desired_spec = AudioSpecDesired {
            freq: Some(SAMPLE_RATE as i32),
            channels: Some(1),
            samples: Some(1024),
        };
        let queue = audio.and_then(
            |audio| match audio.open_queue::<f32, _>(None, &desired_spec) {
                Ok(queue) => {
                    queue.resume();
                    Some(queue)
                }
                Err(error) => {
                    warn!("No audio output: {}", error);
                    None
                }
            },
        );
        AudioOutput {
            queue,
            cycles_per_sample: CPU_FREQUENCY / SAMPLE_RATE as f64,
            cycle_accumulator: 0.0,
            sum: 0.0,
            count: 0,
            // NES: high-pass at 90Hz and 440Hz, low-pass at 14kHz
            filters: [
                Filter::new(true, 90.0),
                Filter::new(true, 440.0),
                Filter::new(false, 14_000.0),
            ],
            buffer: Vec::with_capacity(BATCH_SIZE),
        }
    }

    /// Add the APU output of one CPU cycle. Every ~40.6 cycles, their average becomes a sample
    pub fn push(&mut self, value: f32) {
        self.sum += value;
        self.count += 1;
        self.cycle_accumulator += 1.0;
        if self.cycle_accumulator < self.cycles_per_sample {
            return;
        }
        self.cycle_accumulator -= self.cycles_per_sample;

        let mut sample = self.sum / self.count as f32;
        self.sum = 0.0;
        self.count = 0;
        for filter in self.filters.iter_mut() {
            sample = filter.apply(sample);
        }
        self.buffer.push((sample * GAIN).clamp(-1.0, 1.0));
        if self.buffer.len() >= BATCH_SIZE {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if let Some(queue) = &self.queue {
            if self.queued_samples().unwrap_or(0) < MAX_QUEUED_SAMPLES {
                if let Err(error) = queue.queue_audio(&self.buffer) {
                    warn!("Cannot queue audio: {}", error);
                }
            }
        }
        self.buffer.clear();
    }

    /// Samples waiting to be played, None without audio device
    pub fn queued_samples(&self) -> Option<u32> {
        self.queue
            .as_ref()
            .map(|queue| queue.size() / std::mem::size_of::<f32>() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_pass_removes_dc() {
        let mut filter = Filter::new(true, 90.0);
        let mut output = 1.0;
        for _ in 0..SAMPLE_RATE {
            output = filter.apply(1.0);
        }
        assert!(output.abs() < 0.01);
    }

    #[test]
    fn low_pass_keeps_dc() {
        let mut filter = Filter::new(false, 14_000.0);
        let mut output = 0.0;
        for _ in 0..100 {
            output = filter.apply(1.0);
        }
        assert!((output - 1.0).abs() < 0.01);
    }

    #[test]
    fn one_sample_every_40_cycles() {
        let mut output = AudioOutput::new(None);
        for _ in 0..(CPU_FREQUENCY as u32 / 100) {
            output.push(0.5);
        }
        // 1/100 second: 441 samples, of which the last ones are still in the buffer
        assert!((440..=442).contains(&output.buffer.len()));
    }
}

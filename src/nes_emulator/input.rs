//! Inputs: keyboard and game controllers (PS4, PS5, Xbox, Switch Pro...).
//!
//! SDL's game controller API gives every supported pad the same layout, so
//! the mapping below works for all of them. The first pad plugged in is
//! player 1, the second player 2; the keyboard is always player 1.
//!
//! | NES    | Keyboard    | PS4 pad                 |
//! |--------|-------------|-------------------------|
//! | D-pad  | arrows      | D-pad or left stick     |
//! | A      | Space       | Circle (or Triangle)    |
//! | B      | Left Ctrl   | Cross (or Square)       |
//! | Select | Escape      | Share                   |
//! | Start  | Return      | Options                 |

use log::{info, warn};
use sdl2::controller::{Axis, Button, GameController};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::GameControllerSubsystem;

pub const A: u8 = 0x01;
pub const B: u8 = 0x02;
pub const SELECT: u8 = 0x04;
pub const START: u8 = 0x08;
pub const UP: u8 = 0x10;
pub const DOWN: u8 = 0x20;
pub const LEFT: u8 = 0x40;
pub const RIGHT: u8 = 0x80;

/// Stick position beyond which it counts as a direction (out of 32767).
const STICK_THRESHOLD: i16 = 16000;

struct Pad {
    controller: GameController,
    /// Buttons held, NES bits
    buttons: u8,
    /// Directions given by the left stick, NES bits
    stick: u8,
}

pub struct Input {
    subsystem: GameControllerSubsystem,
    /// Index = player
    pads: Vec<Pad>,
    keyboard: u8,
}

impl Input {
    pub fn new(sdl: &sdl2::Sdl) -> Input {
        let subsystem = sdl
            .game_controller()
            .expect("Cannot start game controller support");
        // Pads already plugged in are reported as ControllerDeviceAdded events
        Input {
            subsystem,
            pads: Vec::new(),
            keyboard: 0,
        }
    }

    fn button(button: Button) -> u8 {
        match button {
            Button::B | Button::Y => A,
            Button::A | Button::X => B,
            Button::Back => SELECT,
            Button::Start => START,
            Button::DPadUp => UP,
            Button::DPadDown => DOWN,
            Button::DPadLeft => LEFT,
            Button::DPadRight => RIGHT,
            _ => 0,
        }
    }

    fn key(key: Keycode) -> u8 {
        match key {
            Keycode::Space => A,
            Keycode::LCtrl => B,
            Keycode::Escape => SELECT,
            Keycode::Return => START,
            Keycode::Up => UP,
            Keycode::Down => DOWN,
            Keycode::Left => LEFT,
            Keycode::Right => RIGHT,
            _ => 0,
        }
    }

    fn pad(&mut self, instance: u32) -> Option<&mut Pad> {
        self.pads
            .iter_mut()
            .find(|pad| pad.controller.instance_id() == instance)
    }

    /// Takes the events it knows; returns false for the others.
    pub fn handle(&mut self, event: &Event) -> bool {
        match *event {
            Event::KeyDown {
                keycode: Some(key),
                repeat: false,
                ..
            } if Self::key(key) != 0 => {
                self.keyboard |= Self::key(key);
            }
            Event::KeyUp {
                keycode: Some(key), ..
            } if Self::key(key) != 0 => {
                self.keyboard &= !Self::key(key);
            }
            Event::ControllerDeviceAdded { which, .. } => match self.subsystem.open(which) {
                Ok(controller) => {
                    info!(
                        "Controller {} for player {}",
                        controller.name(),
                        self.pads.len() + 1
                    );
                    self.pads.push(Pad {
                        controller,
                        buttons: 0,
                        stick: 0,
                    });
                }
                Err(err) => warn!("Cannot open controller {}: {}", which, err),
            },
            Event::ControllerDeviceRemoved { which, .. } => {
                self.pads
                    .retain(|pad| pad.controller.instance_id() != which);
            }
            Event::ControllerButtonDown { which, button, .. } => {
                if let Some(pad) = self.pad(which) {
                    pad.buttons |= Self::button(button);
                }
            }
            Event::ControllerButtonUp { which, button, .. } => {
                if let Some(pad) = self.pad(which) {
                    pad.buttons &= !Self::button(button);
                }
            }
            Event::ControllerAxisMotion {
                which, axis, value, ..
            } => {
                if let Some(pad) = self.pad(which) {
                    let (negative, positive) = match axis {
                        Axis::LeftX => (LEFT, RIGHT),
                        Axis::LeftY => (UP, DOWN),
                        _ => return true,
                    };
                    pad.stick &= !(negative | positive);
                    if value < -STICK_THRESHOLD {
                        pad.stick |= negative;
                    } else if value > STICK_THRESHOLD {
                        pad.stick |= positive;
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// Buttons of player 1 (0) or 2 (1), NES bits. Opposite directions are
    /// filtered out, as a real D-pad cannot press both.
    pub fn state(&self, player: usize) -> u8 {
        let mut state = self
            .pads
            .get(player)
            .map_or(0, |pad| pad.buttons | pad.stick);
        if player == 0 {
            state |= self.keyboard;
        }
        if state & (UP | DOWN) == UP | DOWN {
            state &= !(UP | DOWN);
        }
        if state & (LEFT | RIGHT) == LEFT | RIGHT {
            state &= !(LEFT | RIGHT);
        }
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ps4_layout() {
        // SDL names the PS4 buttons by position: A = Cross, B = Circle,
        // X = Square, Y = Triangle, Back = Share, Start = Options
        assert_eq!(Input::button(Button::B), A);
        assert_eq!(Input::button(Button::A), B);
        assert_eq!(Input::button(Button::Back), SELECT);
        assert_eq!(Input::button(Button::Start), START);
        assert_eq!(Input::button(Button::Guide), 0);
    }
}

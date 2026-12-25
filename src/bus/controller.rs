/// A standard controller: 8 buttons, read one bit at a time by the game.
pub struct Controller {
    status: u8,
}

impl Controller {
    /// Instanciate new controller
    pub fn new() -> Controller {
        Controller { status: 0 }
    }

    /// Set every button at once (bit 0 A, B, Select, Start, Up, Down,
    /// Left, bit 7 Right)
    pub fn set_status(&mut self, status: u8) {
        self.status = status;
    }

    /// Get controller status
    pub fn get_status(&self) -> u8 {
        self.status
    }
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Display {
    buffer: [bool; 64 * 32],
}

impl Display {
    pub fn new() -> Self {
        Display { buffer: [false; 64 * 32]}
    }

    pub fn clear(&mut self) {
        self.buffer = [false; 64 * 32]
    }

    pub fn read_pixel(&self, x: usize, y: usize) -> bool {
        self.buffer[y * 64 + x]
    }

    pub fn write_pixel(&mut self, x: usize, y: usize, value: bool) {
        self.buffer[y * 64 + x] = value
    }
}

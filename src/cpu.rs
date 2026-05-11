use crate::memory::Memory;

pub struct Cpu {
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub sp: u16,
    pub stack: [u16; 16],
    pub delay_timer: u16,
    pub sound_timer: u16,
}

impl Cpu {
    pub fn new() -> Self {
        Cpu {
            v: [0; 16],
            i: 0,
            pc: 0x200,
            sp: 0,
            stack: [0; 16],
            delay_timer: 0,
            sound_timer: 0,
        }
    }

    pub fn fetch(&mut self, memory: &Memory) -> u16 {
        if self.pc as usize + 1 >= memory.data.len() {
            panic!("PC Out of bounds: {:04X}", self.pc);
        }

        let high = memory.read(self.pc) as u16;
        let low = memory.read(self.pc + 1) as u16;

        self.pc += 2;
        (high << 8) | low
    }
}

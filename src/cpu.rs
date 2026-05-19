use crate::memory::Memory;
use crate::display::Display;

pub struct Cpu {
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u8,
    pub sp: u8,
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

    pub fn decode_execute(&mut self, memory: &Memory, display: &mut Display, opcode: u16) {
        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;

        let n = (opcode & 0x000F) as u8;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        match opcode & 0xF000 {
            0x0000 => {
                match opcode & 0x00FF {
                    0x00E0 => {
                      display.clear();
                    },
                    0x00EE => {
                        self.sp -= 1;
                        self.pc = self.stack[self.sp]
                    },
                }
            },
            0x1000 => {
                self.pc = nnn;
            },
            0x2000 => {
                self.stack[self.sp] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            },
            0x3000 => {
                if self.v[x] == nnn {
                    self.pc += 2;
                }
            },
            0x4000 => {
                if self.v[x] != nn {
                    self.pc += 2;
                }
            },
            0x5000 => {
                if self.v[x] == self.v[y] {
                    self.pc += 2;
                }
            }
            0x6000 => {
                self.v[x] = nn;
            },
            0x7000 => {
                self.v[x] = self.v[x].wrapping_add(nn);
            },
            0x8000 => {
                self.v[x] = self.v[y];
            },
            0xA000 => {
                self.i = nnn;
            },
            0xD000 => {
                // drawing the sprite
                self.v[0xF] = 0;

                for row in 0..n {
                    let byte = memory.read(self.i + row as u16);

                    for bit in 0..8 {
                        let pixel = (byte >> (7 - bit)) & 1;

                        if pixel == 1 {
                            let x_pos = (self.v[x].wrapping_add(bit) % 64) as usize;
                            let y_pos = (self.v[y].wrapping_add(row) % 32) as usize;

                            let current = display.read_pixel(x_pos, y_pos);

                            if current == true {
                                self.v[0xF] = 1; // collision
                            }

                            display.write_pixel(x_pos, y_pos, current ^ true);
                        }
                    }
                }
            },
            _ => println!("Unknown opcode: {:04X}", opcode),

        }
    }
}

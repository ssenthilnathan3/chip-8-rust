mod memory;
mod cpu;
mod display;

use memory::Memory;
use cpu::Cpu;
use display::Display;
use raylib::prelude::*;

fn main() {
    let mut memory = Memory::new();
    memory.load_rom("/home/senthilnathan/Documents/chip-8-rust/roms/ibm.ch8").expect("Failed to load ROM");
    let mut cpu = Cpu::new();
    let mut display = Display::new();

    let (mut rl, thread) = raylib::init()
        .size(640, 320)
        .title("CHIP-8")
        .build();

    while !rl.window_should_close() {
        let opcode = cpu.fetch(&memory);
        cpu.decode_execute(&memory, &mut display, opcode);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        for y in 0..32 {
            for x in 0..64 {
                if display.read_pixel(x, y) {
                    d.draw_rectangle(
                        (x * 10) as i32,
                        (y * 10) as i32,
                        10,
                        10,
                        Color::WHITE,
                    )
                }
            }
        }
    }
}

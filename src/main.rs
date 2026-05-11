mod memory;
mod cpu;
use memory::Memory;
use cpu::Cpu;
fn main() {
    let mut memory = Memory::new();
    let mut cpu = Cpu::new();

    let rom_size = memory
        .load_rom("/home/senthilnathan/Documents/chip-8-rust/roms/ibm.ch8")
        .unwrap();

    let end = 0x200 + rom_size;

    while (cpu.pc as usize) < end {
        let opcode = cpu.fetch(&memory);
        println!("{:04X}", opcode);
    }
}
